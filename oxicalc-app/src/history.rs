//! Session history with TI-84-style ANS and arrow-key recall.

use crate::format::format_result;

/// One submitted expression and its formatted result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub expr: String,
    pub result: String,
}

/// Position of the Up/Down recall cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Recall {
    /// Not recalling; Up starts from the newest entry.
    #[default]
    Fresh,
    /// Recalling the entry at this index.
    At(usize),
}

/// Session history: submitted expressions, `ANS`, and arrow-key recall.
///
/// Recall walks the history like a shell (readline): Up moves toward older
/// entries, Down toward newer; at either end the key is a no-op (`None`),
/// and Down past the newest clears recall so Up restarts from the newest.
#[derive(Debug, Clone, Default)]
pub struct History {
    entries: Vec<Entry>,
    ans: Option<f64>,
    recall: Recall,
}

impl History {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a submitted expression and its numeric result; updates `ANS`
    /// and resets recall.
    pub fn push(&mut self, expr: &str, result: f64) {
        self.entries.push(Entry {
            expr: expr.to_string(),
            result: format_result(result),
        });
        self.ans = Some(result);
        self.recall = Recall::Fresh;
    }

    /// The most recent numeric result (TI-84 `ANS`), if anything was
    /// submitted successfully yet.
    pub fn ans(&self) -> Option<f64> {
        self.ans
    }

    /// Recall toward older entries (Up). The first call returns the newest
    /// entry; `None` once the oldest has been reached (Up is then a no-op).
    pub fn recall_prev(&mut self) -> Option<String> {
        match self.recall {
            Recall::Fresh => {
                let last = self.entries.len().checked_sub(1)?;
                self.recall = Recall::At(last);
                Some(self.entries[last].expr.clone())
            }
            Recall::At(i) => {
                if i > 0 {
                    self.recall = Recall::At(i - 1);
                    Some(self.entries[i - 1].expr.clone())
                } else {
                    None
                }
            }
        }
    }

    /// Recall toward newer entries (Down). `None` when there is nothing to
    /// recall downward; past the newest it clears recall so Up restarts from
    /// the newest.
    pub fn recall_next(&mut self) -> Option<String> {
        match self.recall {
            Recall::At(i) if i + 1 < self.entries.len() => {
                self.recall = Recall::At(i + 1);
                Some(self.entries[i + 1].expr.clone())
            }
            // Fresh, or already at the newest: clear any recall state.
            _ => {
                self.recall = Recall::Fresh;
                None
            }
        }
    }

    /// The expr of entry *i*, for click-to-recall; `None` when *i* is out
    /// of range.
    // No wired consumer yet: v0.4 Task 3 wires `on_history_recall`
    // (`history-recall`) onto this accessor. Scoped allowance per D-038
    // (D-026's scoped-allow style); removed when Task 3 lands.
    #[allow(dead_code)]
    pub fn entry_expr(&self, i: usize) -> Option<&str> {
        self.entries.get(i).map(|e| e.expr.as_str())
    }

    /// History as display text: per entry, the expression on one line and
    /// `= <result>` on the next; entries joined by newlines. An empty
    /// history gives an empty string.
    pub fn history_text(&self) -> String {
        self.entries
            .iter()
            .map(|e| format!("{}\n= {}", e.expr, e.result))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// One display string per entry, in the same per-entry format as
    /// [`history_text`]: `"{expr}\n= {result}"`. An empty history gives an
    /// empty vector.
    // No wired consumer yet: v0.4 Task 3's `refresh_history` fills the
    // `history-entries` property from this accessor. Scoped allowance per
    // D-038 (D-026's scoped-allow style); removed when Task 3 lands.
    #[allow(dead_code)]
    pub fn entry_texts(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|e| format!("{}\n= {}", e.expr, e.result))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_stores_formatted_result_and_ans() {
        let mut h = History::new();
        h.push("2+3", 5.0);
        assert_eq!(h.ans(), Some(5.0));
        assert_eq!(h.history_text(), "2+3\n= 5");
    }

    #[test]
    fn empty_history_text_is_empty() {
        let h = History::new();
        assert_eq!(h.history_text(), "");
        assert_eq!(h.ans(), None);
    }

    #[test]
    fn recall_navigation_and_boundaries() {
        let mut h = History::new();
        h.push("1+1", 2.0);
        h.push("2+2", 4.0);

        // Up: newest first, then older; no-op once the oldest is reached.
        assert_eq!(h.recall_prev(), Some("2+2".to_string()));
        assert_eq!(h.recall_prev(), Some("1+1".to_string()));
        assert_eq!(h.recall_prev(), None);

        // Down: back toward newest; past the newest clears recall.
        assert_eq!(h.recall_next(), Some("2+2".to_string()));
        assert_eq!(h.recall_next(), None);

        // After clearing, Up starts from the newest again.
        assert_eq!(h.recall_prev(), Some("2+2".to_string()));
    }

    #[test]
    fn recall_on_empty_history() {
        let mut h = History::new();
        assert_eq!(h.recall_prev(), None);
        assert_eq!(h.recall_next(), None);
    }

    #[test]
    fn push_resets_recall() {
        let mut h = History::new();
        h.push("1+1", 2.0);
        assert_eq!(h.recall_prev(), Some("1+1".to_string())); // mid-recall
        h.push("9*9", 81.0);
        // Recall restarted: newest first.
        assert_eq!(h.recall_prev(), Some("9*9".to_string()));
        assert_eq!(h.ans(), Some(81.0));
    }

    #[test]
    fn history_text_joins_entries() {
        let mut h = History::new();
        h.push("1+1", 2.0);
        h.push("2+2", 4.0);
        assert_eq!(h.history_text(), "1+1\n= 2\n2+2\n= 4");
    }

    #[test]
    fn entry_texts_one_per_entry() {
        let mut h = History::new();
        h.push("1+1", 2.0);
        h.push("2+2", 4.0);
        assert_eq!(
            h.entry_texts(),
            vec!["1+1\n= 2".to_string(), "2+2\n= 4".to_string()]
        );
    }

    #[test]
    fn entry_texts_empty() {
        let h = History::new();
        assert!(h.entry_texts().is_empty());
    }

    #[test]
    fn entry_expr_bounds() {
        let mut h = History::new();
        h.push("1+1", 2.0);
        h.push("2+2", 4.0);
        assert_eq!(h.entry_expr(0), Some("1+1"));
        assert_eq!(h.entry_expr(1), Some("2+2"));
        assert_eq!(h.entry_expr(2), None);
        assert_eq!(h.entry_expr(99), None);
    }

    #[test]
    fn entry_texts_matches_history_text_split() {
        let mut h = History::new();
        h.push("1+1", 2.0);
        h.push("2+2", 4.0);
        // The per-entry strings join back into history_text() exactly.
        assert_eq!(h.history_text(), h.entry_texts().join("\n"));
        // Pair-wise split of history_text() yields the same entry strings.
        let text = h.history_text();
        let lines: Vec<&str> = text.split('\n').collect();
        let pairs: Vec<String> = lines
            .chunks(2)
            .map(|c| format!("{}\n{}", c[0], c[1]))
            .collect();
        assert_eq!(pairs, h.entry_texts());
    }
}
