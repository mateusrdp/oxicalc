//! The form every panel is made of: labelled rows of typed text, choices or links.

/// One row of a form.
#[derive(Debug, Clone)]
pub struct Field {
    label: &'static str,
    input: Input,
}

#[derive(Debug, Clone)]
enum Input {
    Text {
        value: String,
        /// The first key typed after selecting the row replaces the value.
        replace: bool,
        optional: bool,
        /// State of the row's on/off switch, if it has one.
        switch: Option<bool>,
    },
    Choice {
        options: Vec<String>,
        selected: usize,
    },
    Link {
        text: &'static str,
        url: &'static str,
    },
}

impl Field {
    /// A required value, replaced by typing.
    pub fn number(label: &'static str, value: &str) -> Self {
        Self::text(label, value, true, false)
    }

    /// A value that may be left empty.
    pub fn optional(label: &'static str) -> Self {
        Self::text(label, "", true, true)
    }

    /// A required longer text, extended by typing.
    pub fn expression(label: &'static str) -> Self {
        Self::text(label, "", false, false)
    }

    /// A list of values: extended by typing, and allowed to be empty.
    pub fn list(label: &'static str) -> Self {
        Self::text(label, "", false, true)
    }

    /// An optional longer text with an on/off switch next to it.
    pub fn switched(label: &'static str, value: &str, on: bool) -> Self {
        let mut field = Self::text(label, value, false, true);
        if let Input::Text { switch, .. } = &mut field.input {
            *switch = Some(on);
        }
        field
    }

    fn text(label: &'static str, value: &str, replace: bool, optional: bool) -> Self {
        Self {
            label,
            input: Input::Text {
                value: value.to_string(),
                replace,
                optional,
                switch: None,
            },
        }
    }

    pub fn choice<S: Into<String>>(
        label: &'static str,
        options: impl IntoIterator<Item = S>,
        selected: usize,
    ) -> Self {
        Self {
            label,
            input: Input::Choice {
                options: options.into_iter().map(Into::into).collect(),
                selected,
            },
        }
    }

    /// A row that opens a web page instead of holding a value.
    pub fn link(label: &'static str, text: &'static str, url: &'static str) -> Self {
        Self {
            label,
            input: Input::Link { text, url },
        }
    }

    pub fn label(&self) -> &'static str {
        self.label
    }

    pub fn is_choice(&self) -> bool {
        matches!(self.input, Input::Choice { .. })
    }

    /// The page the row opens; `None` if it holds a value.
    pub fn url(&self) -> Option<&'static str> {
        match self.input {
            Input::Link { url, .. } => Some(url),
            Input::Text { .. } | Input::Choice { .. } => None,
        }
    }

    /// Whether the row's switch is on; `None` if it has none.
    pub fn switch(&self) -> Option<bool> {
        match self.input {
            Input::Text { switch, .. } => switch,
            Input::Choice { .. } | Input::Link { .. } => None,
        }
    }

    /// The typed text, the chosen option or the link's text.
    pub fn value(&self) -> &str {
        match &self.input {
            Input::Text { value, .. } => value,
            Input::Choice { options, selected } => &options[*selected],
            Input::Link { text, .. } => text,
        }
    }

    fn needs_value(&self) -> bool {
        matches!(&self.input, Input::Text { value, optional: false, .. } if value.trim().is_empty())
    }
}

/// Fields plus the selected row.
#[derive(Debug, Clone)]
pub struct Form {
    fields: Vec<Field>,
    selected: usize,
    /// The selected row has not been typed into since it was selected.
    fresh: bool,
}

/// Longest text a field accepts, in bytes. A matrix row with the longest exact
/// entries has to stay below it, or it could not be edited.
pub const MAX_TEXT: usize = 8192;

impl Form {
    pub fn new(fields: Vec<Field>) -> Self {
        Self {
            fields,
            selected: 0,
            fresh: true,
        }
    }

    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn value(&self, row: usize) -> &str {
        self.fields[row].value()
    }

    /// The page the selected row opens, if it is a link.
    pub fn selected_url(&self) -> Option<&'static str> {
        self.fields[self.selected].url()
    }

    /// Index of the option chosen in a choice row, 0 for any other.
    pub fn chosen(&self, row: usize) -> usize {
        match self.fields[row].input {
            Input::Choice { selected, .. } => selected,
            Input::Text { .. } | Input::Link { .. } => 0,
        }
    }

    pub fn set_text(&mut self, row: usize, text: String) {
        if let Input::Text { value, .. } = &mut self.fields[row].input {
            *value = text;
        }
    }

    /// Replace the rows from `start` on, keeping the text or chosen option of
    /// rows whose label stays.
    pub fn replace_from(&mut self, start: usize, fields: Vec<Field>) {
        let old = self.fields.split_off(start);
        self.fields.extend(fields);
        for row in start..self.fields.len() {
            let label = self.fields[row].label;
            if let Some(kept) = old.iter().find(|field| field.label == label) {
                self.fields[row] = kept.clone();
            }
        }
        self.select(self.selected);
    }

    pub fn select(&mut self, row: usize) {
        self.selected = row.min(self.fields.len() - 1);
        self.fresh = true;
    }

    /// Move the selection by `delta` rows, wrapping around.
    pub fn step(&mut self, delta: isize) {
        let row = self.selected.checked_add_signed(delta);
        self.select(match row {
            None => self.fields.len() - 1,
            Some(row) if row >= self.fields.len() => 0,
            Some(row) => row,
        });
    }

    /// Select the first row still missing a value; false if there is none.
    pub fn select_missing(&mut self) -> bool {
        let missing = self.fields.iter().position(Field::needs_value);
        if let Some(row) = missing {
            self.select(row);
        }
        missing.is_some()
    }

    /// Select `row` and move its choice by `delta`, or flip its switch. True if
    /// a choice changed.
    pub fn cycle(&mut self, row: usize, delta: isize) -> bool {
        self.select(row);
        match &mut self.fields[self.selected].input {
            Input::Choice { options, selected } => {
                *selected =
                    (*selected as isize + delta).rem_euclid(options.len() as isize) as usize;
                true
            }
            Input::Text { switch, .. } => {
                *switch = switch.map(|on| !on);
                false
            }
            Input::Link { .. } => false,
        }
    }

    /// Enter text into the selected row.
    pub fn type_text(&mut self, text: &str) {
        self.edit(|value| {
            if value.len() + text.len() <= MAX_TEXT {
                value.push_str(text);
            }
        });
    }

    pub fn backspace(&mut self) {
        self.edit(|value| {
            value.pop();
        });
    }

    pub fn clear(&mut self) {
        self.edit(String::clear);
    }

    fn edit(&mut self, change: impl FnOnce(&mut String)) {
        if let Input::Text { value, replace, .. } = &mut self.fields[self.selected].input {
            if self.fresh && *replace {
                value.clear();
            }
            self.fresh = false;
            change(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form() -> Form {
        Form::new(vec![
            Field::choice("mode", ["a", "b", "c"], 0),
            Field::number("n", "12"),
            Field::expression("f"),
            Field::optional("limit"),
        ])
    }

    #[test]
    fn a_switch_flips_without_touching_the_text() {
        let mut form = Form::new(vec![Field::switched("Y1", "x", true)]);
        assert!(!form.cycle(0, 1));
        form.type_text("^2");
        assert_eq!(form.fields()[0].switch(), Some(false));
        assert_eq!(form.value(0), "x^2");
        assert!(!form.select_missing());
    }

    #[test]
    fn typing_replaces_numbers_and_extends_expressions() {
        let mut form = form();
        form.type_text("9");
        assert_eq!(form.value(0), "a", "choices ignore typing");
        form.select(1);
        form.type_text("3");
        form.type_text("4");
        assert_eq!(form.value(1), "34");
        form.select(1);
        form.backspace();
        assert_eq!(form.value(1), "", "backspace deletes a fresh value whole");
        form.set_text(2, "x".into());
        form.select(2);
        form.type_text("π");
        assert_eq!(form.value(2), "xπ");
        form.backspace();
        assert_eq!(form.value(2), "x");
        form.clear();
        assert_eq!(form.value(2), "");
    }

    #[test]
    fn selection_and_choices_wrap() {
        let mut form = form();
        form.step(-1);
        assert_eq!(form.selected(), 3);
        form.step(1);
        assert_eq!(form.selected(), 0);
        assert!(form.cycle(0, -1));
        assert_eq!((form.chosen(0), form.value(0)), (2, "c"));
        assert!(form.cycle(0, 1));
        assert_eq!(form.chosen(0), 0);
        assert!(!form.cycle(1, 1));
        assert_eq!(form.selected(), 1);
    }

    #[test]
    fn missing_values_are_found_and_kept_across_a_rebuild() {
        let mut form = form();
        assert!(form.select_missing());
        assert_eq!(form.selected(), 2);
        form.type_text("x");
        assert!(!form.select_missing(), "optional rows may stay empty");
        form.replace_from(1, vec![Field::number("n", ""), Field::number("k", "")]);
        assert_eq!((form.value(1), form.value(2)), ("12", ""));
        assert!(form.selected() < form.fields().len());
        assert!(form.cycle(0, 1));
        form.replace_from(0, vec![Field::choice("mode", ["a", "b", "c"], 0)]);
        assert_eq!(form.value(0), "b", "a chosen option is kept too");
    }
}
