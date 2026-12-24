//! The open list of the constants combo box: which rows it shows for the text
//! typed so far, and which one is selected.

use crate::config::Mode;
use crate::constants::{Constant, Group, groups};

pub enum Row {
    Heading(&'static str),
    Constant(&'static Constant),
}

pub struct Picker {
    groups: &'static [&'static Group],
    filter: String,
    rows: Vec<Row>,
    selected: usize,
}

impl Picker {
    pub fn new(mode: Mode) -> Self {
        let mut picker = Self {
            groups: groups(mode),
            filter: String::new(),
            rows: Vec::new(),
            selected: 0,
        };
        picker.update();
        picker
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// Index of the selected row.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Name of the selected constant, unless the filter matches none.
    pub fn choice(&self) -> Option<&'static str> {
        match self.rows.get(self.selected)? {
            Row::Constant(constant) => Some(constant.name),
            Row::Heading(_) => None,
        }
    }

    pub fn type_text(&mut self, text: &str) {
        self.filter.push_str(text);
        self.update();
    }

    pub fn backspace(&mut self) {
        self.filter.pop();
        self.update();
    }

    /// Move the selection by `delta` constants, stopping at the ends.
    pub fn step(&mut self, delta: isize) {
        let constants: Vec<usize> = self.constants().map(|(row, _)| row).collect();
        let Some(place) = constants.iter().position(|&row| row == self.selected) else {
            return;
        };
        let last = constants.len() - 1;
        self.selected = constants[place.saturating_add_signed(delta).min(last)];
    }

    fn constants(&self) -> impl Iterator<Item = (usize, &'static Constant)> {
        self.rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| match row {
                Row::Constant(constant) => Some((index, *constant)),
                Row::Heading(_) => None,
            })
    }

    /// List the constants whose name or label contains every word typed, or all
    /// of a group whose heading does. An exact name is selected first, so that
    /// `c` or `G` can be entered without looking at the list.
    fn update(&mut self) {
        let filter = self.filter.to_lowercase();
        let matches = |text: &str| {
            let text = text.to_lowercase();
            filter.split_whitespace().all(|word| text.contains(word))
        };
        self.rows.clear();
        for group in self.groups {
            let whole = matches(group.heading);
            let mut found = group
                .constants
                .iter()
                .filter(|constant| {
                    whole || matches(&format!("{} {}", constant.name, constant.label))
                })
                .peekable();
            if found.peek().is_some() {
                self.rows.push(Row::Heading(group.heading));
                self.rows.extend(found.map(Row::Constant));
            }
        }
        let name = self.filter.trim();
        let exact = self
            .constants()
            .find(|(_, constant)| constant.name == name)
            .or_else(|| {
                self.constants()
                    .find(|(_, constant)| constant.name.eq_ignore_ascii_case(name))
            });
        self.selected = exact
            .or_else(|| self.constants().next())
            .map_or(0, |(row, _)| row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(mode: Mode, text: &str) -> Picker {
        let mut picker = Picker::new(mode);
        picker.type_text(text);
        picker
    }

    #[test]
    fn typing_narrows_the_list() {
        assert_eq!(typed(Mode::Scientific, "PLANCK red").choice(), Some("hbar"));
        assert_eq!(typed(Mode::Scientific, "universal").rows().len(), 13);
        let mut picker = typed(Mode::Scientific, "nothing like it");
        assert_eq!((picker.rows().len(), picker.choice()), (0, None));
        picker.step(1);
        for _ in 0.."nothing like it".len() {
            picker.backspace();
        }
        assert_eq!(picker.choice(), Some("pi"));
    }

    #[test]
    fn an_exact_name_is_selected_first() {
        for name in ["c", "G", "g", "me", "R"] {
            assert_eq!(typed(Mode::Scientific, name).choice(), Some(name));
        }
        assert_eq!(typed(Mode::Scientific, "HBAR").choice(), Some("hbar"));
    }

    #[test]
    fn steps_skip_headings_and_stop_at_the_ends() {
        let mut picker = Picker::new(Mode::Finance);
        picker.step(-1);
        assert_eq!((picker.selected(), picker.choice()), (1, Some("d360")));
        picker.step(15);
        assert_eq!(picker.choice(), Some("bp"));
        picker.step(1000);
        assert_eq!(picker.choice(), Some("z999"));
    }
}
