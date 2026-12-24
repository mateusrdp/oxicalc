//! Session history: past calculations and recall of their expressions.

use oxicalc_core::Number;

use crate::config::{Notation, NumberFormat};
use crate::format::format_number;

/// One calculation. The value is kept next to its text, so the display can follow
/// a change of notation.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub expression: String,
    pub result: String,
    value: Number,
}

/// Past entries plus a recall cursor that walks them like a shell's history.
#[derive(Debug, Default)]
pub struct History {
    entries: Vec<Entry>,
    /// Index of the recalled entry, and the unfinished line it replaced.
    recalled: Option<(usize, String)>,
    /// How the results are written.
    display: (Notation, NumberFormat),
}

impl History {
    pub fn push(&mut self, expression: &str, value: Number) {
        let (notation, number_format) = self.display;
        self.entries.push(Entry {
            expression: expression.to_string(),
            result: format_number(&value, notation, number_format),
            value,
        });
        self.recalled = None;
    }

    /// Write the results in this notation. Does nothing if they already are, because
    /// writing long exact ones again with every key press would be felt.
    pub fn set_display(&mut self, notation: Notation, number_format: NumberFormat) {
        if self.display == (notation, number_format) {
            return;
        }
        self.display = (notation, number_format);
        for entry in &mut self.entries {
            entry.result = format_number(&entry.value, notation, number_format);
        }
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The expression before the recalled one, or the newest. `line` is
    /// remembered so that [`History::newer`] can return to it.
    pub fn older(&mut self, line: &str) -> Option<&str> {
        let (index, draft) = match self.recalled.take() {
            None => (self.entries.len().checked_sub(1)?, line.to_string()),
            Some((index, draft)) => (index.saturating_sub(1), draft),
        };
        self.recalled = Some((index, draft));
        Some(&self.entries[index].expression)
    }

    /// The expression after the recalled one; past the newest, the line that
    /// was being typed when recall started.
    pub fn newer(&mut self) -> Option<String> {
        let (index, draft) = self.recalled.take()?;
        let Some(entry) = self.entries.get(index + 1) else {
            return Some(draft);
        };
        self.recalled = Some((index + 1, draft));
        Some(entry.expression.clone())
    }

    /// Forget the recall position, because the line was edited.
    pub fn stop_recall(&mut self) {
        self.recalled = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recall_walks_both_ways_and_restores_the_draft() {
        let mut history = History::default();
        assert_eq!(history.older("draft"), None);
        assert_eq!(history.newer(), None);
        history.push("1+1", 2.0.into());
        history.push("2+2", 4.0.into());
        assert_eq!(history.older("draft"), Some("2+2"));
        assert_eq!(history.older("2+2"), Some("1+1"));
        assert_eq!(history.older("1+1"), Some("1+1"));
        assert_eq!(history.newer().as_deref(), Some("2+2"));
        assert_eq!(history.newer().as_deref(), Some("draft"));
        assert_eq!(history.newer(), None);
    }

    #[test]
    fn results_follow_the_notation() {
        let mut history = History::default();
        history.push("1000", 1000.0.into());
        assert_eq!(history.entries()[0].result, "1000");
        history.set_display(Notation::Sci, NumberFormat::Float);
        history.push("20", 20.0.into());
        let results: Vec<_> = history.entries().iter().map(|e| &e.result).collect();
        assert_eq!(results, ["1E3", "2E1"]);
    }

    #[test]
    fn a_new_entry_or_an_edit_restarts_recall() {
        let mut history = History::default();
        history.push("1", 1.0.into());
        history.push("2", 2.0.into());
        history.older("");
        history.older("");
        history.push("3", 3.0.into());
        assert_eq!(history.older(""), Some("3"));
        history.older("");
        history.stop_recall();
        assert_eq!(history.older(""), Some("3"));
    }
}
