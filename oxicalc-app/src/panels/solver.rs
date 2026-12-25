use super::{Outcome, Panel, has_form, labelled};
use crate::form::{Field, Form};
use crate::format::err_message;
use crate::math::MathError;
use crate::math::solver::{parse_equation, solve_equation};
use crate::model::Model;

/// Solve an equation for x near a guess.
pub struct Solver {
    form: Form,
}

impl Default for Solver {
    fn default() -> Self {
        Self {
            form: Form::new(vec![
                Field::expression("Equation in x"),
                Field::number("Guess", "1"),
                Field::optional("Lowest x"),
                Field::optional("Highest x"),
            ]),
        }
    }
}

impl Panel for Solver {
    has_form!();

    fn title(&self) -> &'static str {
        "SOLVER"
    }

    fn hint(&self) -> &'static str {
        "e.g. x^2=2, or x^2-2 for = 0. The limits are optional."
    }

    fn action(&self) -> &'static str {
        "SOLVE"
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let settings = model.config.evaluation();
        let text = self.form.value(0).trim();
        let equation =
            parse_equation(text, settings).map_err(|error| err_message(&error).to_string())?;
        let number = |row: usize| {
            labelled(
                self.form.fields()[row].label(),
                model.number(self.form.value(row)),
            )
        };
        let limit = |row: usize, unlimited: f64| {
            if self.form.value(row).trim().is_empty() {
                Ok(unlimited)
            } else {
                number(row)
            }
        };
        let guess = number(1)?;
        let (low, high) = (limit(2, f64::NEG_INFINITY)?, limit(3, f64::INFINITY)?);
        if !(low..=high).contains(&guess) {
            return Err("ERR: GUESS OUTSIDE THE LIMITS".into());
        }
        let root = solve_equation(&equation, settings.angle, guess, (low, high), &model.effort)
            .ok_or_else(|| MathError::NoSolution.to_string())?;
        Ok(Outcome::Result {
            card: format!(
                "{text}\nx = {}\n{} iterations",
                model.format(root.x),
                root.iterations
            ),
            value: Some(root.x.into()),
        })
    }
}
