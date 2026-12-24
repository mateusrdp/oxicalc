//! Calculator state shared by the main view and the panels.

use oxicalc_core::CalcError;

use crate::config::Config;
use crate::format::{err_message, format_result};
use crate::history::History;
use crate::lists::Lists;
use crate::matrices::Matrices;
use crate::storage::Stored;
use crate::variables::Variables;

pub struct Model {
    pub config: Stored<Config>,
    pub variables: Stored<Variables>,
    pub lists: Stored<Lists>,
    pub matrices: Stored<Matrices>,
    pub history: History,
    /// The last finite result, which expressions refer to as `ans`.
    pub ans: Option<f64>,
}

impl Model {
    pub fn load() -> Self {
        Self {
            config: Stored::load("config.toml"),
            variables: Stored::load("variables.toml"),
            lists: Stored::load("lists.toml"),
            matrices: Stored::load("matrices.toml"),
            history: History::default(),
            ans: None,
        }
    }

    /// Evaluate with the current settings, `ans` and the stored variables.
    pub fn evaluate(&self, expression: &str) -> Result<f64, CalcError> {
        oxicalc_core::evaluate(expression, self.config.evaluation(), &|name| {
            if name == "ans" {
                self.ans
            } else {
                self.variables.get(name)
            }
        })
    }

    /// Evaluate a form field, which must come out as a finite number.
    pub fn number(&self, expression: &str) -> Result<f64, String> {
        match self.evaluate(expression) {
            Ok(value) if value.is_finite() => Ok(value),
            Ok(value) => Err(self.format(value)),
            Err(error) => Err(err_message(&error).to_string()),
        }
    }

    /// Render a value in the configured notation.
    pub fn format(&self, value: f64) -> String {
        format_result(value, self.config.notation, self.config.number_format)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::INPUT_LENGTH_LIMIT;

    fn model() -> Model {
        let mut config = Config::default();
        config.set_limits(usize::MAX, usize::MAX);
        Model {
            config: Stored::in_memory(config),
            variables: Stored::in_memory(Variables::default()),
            lists: Stored::in_memory(Lists::default()),
            matrices: Stored::in_memory(Matrices::default()),
            history: History::default(),
            ans: Some(2.0),
        }
    }

    #[test]
    fn names_resolve_to_ans_and_variables() {
        let mut model = model();
        model.variables.update(|v| {
            v.set("x", 5.0);
        });
        assert_eq!(model.evaluate("Ans*X"), Ok(10.0));
        assert_eq!(model.number("y"), Err("ERR: UNDEFINED".into()));
        assert_eq!(model.number("1E300*1E300"), Err("ERR: OVERFLOW".into()));
    }

    /// The largest limits must not let any input overflow the stack.
    #[test]
    fn longest_inputs_fit_the_stack() {
        let model = model();
        let sum = format!("1{}", "+1".repeat(INPUT_LENGTH_LIMIT / 2 - 1));
        assert_eq!(model.evaluate(&sum), Ok((INPUT_LENGTH_LIMIT / 2) as f64));
        let postfix = format!("1{}", "%".repeat(INPUT_LENGTH_LIMIT - 1));
        assert_eq!(model.evaluate(&postfix), Ok(0.0));
        let nested = "sin(".repeat(INPUT_LENGTH_LIMIT / 4);
        assert!(model.evaluate(&nested).is_err());
    }
}
