use super::{Outcome, Panel, has_form, labelled};
use crate::config::{
    AngleUnit, ColorTheme, ComplexResults, Cycle, KeypadLayout, Mode, Notation, NumberFormat, Topic,
};
use crate::form::{Field, Form};
use crate::model::Model;

/// The manual on the default branch, which has the pages of the latest release.
const MANUAL: &str = concat!(
    env!("CARGO_PKG_REPOSITORY"),
    "/blob/main/docs/manual/README.md"
);

/// Preferences. Choices apply at once; the limits apply on submit.
pub struct Settings {
    form: Form,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            form: Form::new(vec![Field::expression("")]),
        }
    }
}

fn choice<T: Cycle>(label: &'static str, current: T) -> Field {
    Field::choice(label, T::ALL.iter().map(|v| v.label()), current.index())
}

impl Panel for Settings {
    has_form!();

    fn title(&self) -> &'static str {
        "SETUP"
    }

    fn hint(&self) -> &'static str {
        "Tap a choice or press ←/→ to change it"
    }

    fn action(&self) -> &'static str {
        "DONE"
    }

    fn open(&mut self, model: &Model) {
        let config = &model.config;
        self.form = Form::new(vec![
            choice("Mode", config.mode),
            choice("Scientific topic", config.topic),
            choice("Angle", config.angle_unit),
            choice("Numbers", config.number_format),
            choice("Notation", config.notation),
            choice("Complex results", config.complex_results),
            choice("Keypad", config.keypad_layout),
            choice("Theme", config.theme),
            Field::number("Max input length", &config.max_input_length().to_string()),
            Field::number("Max nesting", &config.max_expression_depth().to_string()),
            Field::link("Manual", "Open in the browser", MANUAL),
        ]);
    }

    fn choice_changed(&mut self, model: &mut Model) {
        let form = &self.form;
        model.config.update(|config| {
            config.mode = Mode::ALL[form.chosen(0)];
            config.topic = Topic::ALL[form.chosen(1)];
            config.angle_unit = AngleUnit::ALL[form.chosen(2)];
            config.number_format = NumberFormat::ALL[form.chosen(3)];
            config.notation = Notation::ALL[form.chosen(4)];
            config.complex_results = ComplexResults::ALL[form.chosen(5)];
            config.keypad_layout = KeypadLayout::ALL[form.chosen(6)];
            config.theme = ColorTheme::ALL[form.chosen(7)];
        });
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let limit = |row: usize| {
            let whole = self.form.value(row).trim().parse::<usize>();
            labelled(
                self.form.fields()[row].label(),
                whole.map_err(|_| "ERR: WHOLE NUMBER NEEDED".into()),
            )
        };
        let (length, depth) = (limit(8)?, limit(9)?);
        model
            .config
            .update(|config| config.set_limits(length, depth));
        Ok(Outcome::Close)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::{PanelKind, Panels};

    #[test]
    fn enter_on_the_manual_opens_it_and_keeps_setup_open() {
        let mut model = Model::load(None);
        let mut panels = Panels::default();
        panels.open(PanelKind::Settings, &model);
        panels.edit(|form| form.step(-1));
        assert_eq!(panels.enter(&mut model), Some(Outcome::Link(MANUAL)));
        assert!(panels.current().is_some());
        panels.edit(|form| form.step(-1));
        assert_eq!(panels.enter(&mut model), Some(Outcome::Close));
    }
}
