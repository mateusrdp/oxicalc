use super::{Outcome, Panel, has_form, labelled};
use crate::config::{
    AngleUnit, ColorTheme, Cycle, KeypadLayout, Mode, Notation, NumberFormat, Topic,
};
use crate::form::{Field, Form};
use crate::model::Model;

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
            choice("Keypad", config.keypad_layout),
            choice("Theme", config.theme),
            Field::number("Max input length", &config.max_input_length().to_string()),
            Field::number("Max nesting", &config.max_expression_depth().to_string()),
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
            config.keypad_layout = KeypadLayout::ALL[form.chosen(5)];
            config.theme = ColorTheme::ALL[form.chosen(6)];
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
        let (length, depth) = (limit(7)?, limit(8)?);
        model
            .config
            .update(|config| config.set_limits(length, depth));
        Ok(Outcome::Close)
    }
}
