use super::{Outcome, Panel, echo, has_form, labelled, number_list, numbers};
use crate::form::{Field, Form};
use crate::format::exact;
use crate::lists::NAMES;
use crate::math::distributions::{Distribution, Kind};
use crate::math::regression::Model as RegressionModel;
use crate::math::stats::one_var_stats;
use crate::model::Model;

/// Edit the lists L1–L6. Nothing is stored until every list is valid.
pub struct ListEditor {
    form: Form,
}

impl Default for ListEditor {
    fn default() -> Self {
        Self {
            form: Form::new(NAMES.map(Field::list).to_vec()),
        }
    }
}

impl Panel for ListEditor {
    has_form!();

    fn title(&self) -> &'static str {
        "LISTS"
    }

    fn hint(&self) -> &'static str {
        "Separate values with commas or spaces. AC empties a list."
    }

    fn action(&self) -> &'static str {
        "SAVE"
    }

    fn open(&mut self, model: &Model) {
        for row in 0..NAMES.len() {
            let values: Vec<String> = model.lists.get(row).iter().map(|&v| exact(v)).collect();
            self.form.set_text(row, values.join(", "));
        }
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let lists: Vec<Vec<f64>> = self
            .form
            .fields()
            .iter()
            .map(|field| labelled(field.label(), number_list(field.value(), model)))
            .collect::<Result<_, _>>()?;
        model.lists.update(|stored| {
            for (index, values) in lists.into_iter().enumerate() {
                stored.set(index, values);
            }
        });
        Ok(Outcome::Close)
    }
}

/// Summary statistics of one list.
pub struct OneVar {
    form: Form,
}

impl Default for OneVar {
    fn default() -> Self {
        Self {
            form: Form::new(vec![Field::choice("List", NAMES, 0)]),
        }
    }
}

impl Panel for OneVar {
    has_form!();

    fn title(&self) -> &'static str {
        "1-VAR STATS"
    }

    fn hint(&self) -> &'static str {
        "Enter the data with LIST first"
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let list = self.form.chosen(0);
        let s = one_var_stats(model.lists.get(list)).map_err(|error| error.to_string())?;
        // A deviation of a single value is undefined rather than an error.
        let f = |v: f64| {
            if v.is_nan() {
                "—".to_string()
            } else {
                model.format(v)
            }
        };
        let lines = [
            format!("{} 1-Var Stats  n={}", NAMES[list], s.n),
            echo([("x̄", f(s.mean)), ("Med", f(s.median))]),
            echo([("Sx", f(s.sample_sd)), ("σx", f(s.population_sd))]),
            echo([("Σx", f(s.sum)), ("Σx²", f(s.sum_sq))]),
            echo([("Min", f(s.min)), ("Max", f(s.max))]),
        ];
        Ok(Outcome::Result {
            card: lines.join("\n"),
            value: None,
        })
    }
}

/// Fit a model to two lists.
pub struct Regression {
    form: Form,
}

impl Default for Regression {
    fn default() -> Self {
        let models = RegressionModel::ALL.map(|m| format!("{}  {}", m.name(), m.equation()));
        Self {
            form: Form::new(vec![
                Field::choice("Model", models, 0),
                Field::choice("X list", NAMES, 0),
                Field::choice("Y list", NAMES, 1),
            ]),
        }
    }
}

impl Panel for Regression {
    has_form!();

    fn title(&self) -> &'static str {
        "REGRESSION"
    }

    fn hint(&self) -> &'static str {
        "Enter the data with LIST first"
    }

    fn action(&self) -> &'static str {
        "FIT"
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let kind = RegressionModel::ALL[self.form.chosen(0)];
        let (x, y) = (self.form.chosen(1), self.form.chosen(2));
        let fit = kind
            .fit(model.lists.get(x), model.lists.get(y))
            .map_err(|error| error.to_string())?;
        let coefficients = ["a", "b", "c"].into_iter().zip(&fit.coefficients);
        // Correlation is undefined, not an error, when every y is equal.
        let quality = [("r", fit.r), ("r²", Some(fit.r2))]
            .into_iter()
            .filter_map(|(label, value)| Some((label, value?)))
            .filter(|(_, value)| value.is_finite())
            .map(|(label, value)| (label, model.format(value)));
        let mut lines = vec![format!(
            "{}  {}  ({}, {})",
            kind.name(),
            kind.equation(),
            NAMES[x],
            NAMES[y]
        )];
        lines.extend(
            coefficients.map(|(label, &value)| format!("{label} = {}", model.format(value))),
        );
        lines.push(echo(quality));
        Ok(Outcome::Result {
            card: lines.join("\n").trim_end().to_string(),
            value: None,
        })
    }
}

/// Evaluate a probability distribution.
pub struct DistributionPanel {
    form: Form,
}

/// Rows before the distribution's own parameters.
const PARAMETERS_START: usize = 2;

fn parameter_fields(distribution: Distribution) -> Vec<Field> {
    distribution
        .parameters()
        .iter()
        .map(|name| Field::number(name, ""))
        .collect()
}

impl Default for DistributionPanel {
    fn default() -> Self {
        let mut fields = vec![
            Field::choice("Distribution", Distribution::ALL.map(Distribution::name), 0),
            Field::choice("Function", Kind::ALL.map(Kind::name), 0),
        ];
        fields.extend(parameter_fields(Distribution::ALL[0]));
        Self {
            form: Form::new(fields),
        }
    }
}

impl Panel for DistributionPanel {
    has_form!();

    fn title(&self) -> &'static str {
        "DISTRIBUTIONS"
    }

    fn hint(&self) -> &'static str {
        "PDF: density or P(X = x). CDF: P(X ≤ x)."
    }

    fn choice_changed(&mut self, _model: &mut Model) {
        let distribution = Distribution::ALL[self.form.chosen(0)];
        self.form
            .replace_from(PARAMETERS_START, parameter_fields(distribution));
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let distribution = Distribution::ALL[self.form.chosen(0)];
        let kind = Kind::ALL[self.form.chosen(1)];
        let parameters = numbers(&self.form, PARAMETERS_START, model)?;
        let value = distribution
            .evaluate(kind, &parameters)
            .map_err(|error| error.to_string())?;
        let given = distribution
            .parameters()
            .iter()
            .zip(&parameters)
            .map(|(&name, &value)| (name, model.format(value)));
        Ok(Outcome::Result {
            card: format!(
                "{} {}\n{}\n= {}",
                distribution.name(),
                kind.name(),
                echo(given),
                model.format(value)
            ),
            value: Some(value.into()),
        })
    }
}
