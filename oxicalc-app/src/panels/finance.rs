use super::{Outcome, Panel, echo, has_form, labelled, numbers};
use crate::form::{Field, Form};
use crate::format::exact;
use crate::math::finance::{Tvm, TvmVariable, compound_amount, continuous_amount, simple_interest};
use crate::model::Model;

/// The time-value-of-money worksheet.
pub struct TvmPanel {
    form: Form,
}

/// The variables that can be solved for; they are also the first rows after
/// the "Solve for" row, in this order.
const VARIABLES: [(TvmVariable, &str); 5] = [
    (TvmVariable::N, "N"),
    (TvmVariable::Rate, "I%"),
    (TvmVariable::Pv, "PV"),
    (TvmVariable::Pmt, "PMT"),
    (TvmVariable::Fv, "FV"),
];

impl Default for TvmPanel {
    fn default() -> Self {
        let mut fields = vec![Field::choice(
            "Solve for",
            VARIABLES.map(|(_, name)| name),
            0,
        )];
        fields.extend(VARIABLES.map(|(_, name)| Field::number(name, "0")));
        fields.push(Field::number("P/Y", "1"));
        fields.push(Field::number("C/Y", "1"));
        Self {
            form: Form::new(fields),
        }
    }
}

impl Panel for TvmPanel {
    has_form!();

    fn title(&self) -> &'static str {
        "TVM SOLVER"
    }

    fn hint(&self) -> &'static str {
        "Money received is positive, money paid is negative"
    }

    fn action(&self) -> &'static str {
        "SOLVE"
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let target = self.form.chosen(0);
        let (variable, name) = VARIABLES[target];
        // The target's own row is not read: it is about to be replaced.
        let value = |row: usize| {
            if row == target {
                return Ok(0.0);
            }
            let field = &self.form.fields()[row + 1];
            labelled(field.label(), model.number(field.value()))
        };
        let tvm = Tvm {
            n: value(0)?,
            rate: value(1)?,
            pv: value(2)?,
            pmt: value(3)?,
            fv: value(4)?,
            ppy: value(5)?,
            cpy: value(6)?,
        };
        let solved = tvm.solve(variable).map_err(|error| error.to_string())?;
        if !solved.is_finite() {
            return Err(model.format(solved));
        }
        // The worksheet keeps the answer, ready for the next question.
        self.form.set_text(target + 1, exact(solved));
        let given = [
            ("N", tvm.n),
            ("I%", tvm.rate),
            ("PV", tvm.pv),
            ("PMT", tvm.pmt),
            ("FV", tvm.fv),
            ("P/Y", tvm.ppy),
            ("C/Y", tvm.cpy),
        ]
        .into_iter()
        .filter(|(label, _)| *label != name)
        .map(|(label, value)| (label, model.format(value)));
        Ok(Outcome::Result {
            card: format!("{name} = {}\n{}", model.format(solved), echo(given)),
            value: Some(solved),
        })
    }
}

/// Simple, compound and continuous interest.
pub struct Interest {
    form: Form,
}

const KINDS: [&str; 3] = ["Simple", "Compound", "Continuous"];

fn interest_fields(kind: usize) -> Vec<Field> {
    let names: &[&'static str] = match kind {
        1 => &["Principal", "I%", "Per year", "Years"],
        _ => &["Principal", "I%", "Years"],
    };
    names.iter().map(|name| Field::number(name, "")).collect()
}

impl Default for Interest {
    fn default() -> Self {
        let mut fields = vec![Field::choice("Interest", KINDS, 0)];
        fields.extend(interest_fields(0));
        Self {
            form: Form::new(fields),
        }
    }
}

impl Panel for Interest {
    has_form!();

    fn title(&self) -> &'static str {
        "INTEREST"
    }

    fn choice_changed(&mut self, _model: &mut Model) {
        self.form
            .replace_from(1, interest_fields(self.form.chosen(0)));
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let values = numbers(&self.form, 1, model)?;
        let (principal, rate) = (values[0], values[1] / 100.0);
        let years = values[values.len() - 1];
        let kind = self.form.chosen(0);
        let total = match kind {
            0 => principal + simple_interest(principal, rate, years),
            1 => compound_amount(principal, rate, values[2], years),
            _ => continuous_amount(principal, rate, years),
        };
        if !total.is_finite() {
            return Err(model.format(total));
        }
        Ok(Outcome::Result {
            card: format!(
                "{} interest\nInterest = {}\nTotal = {}",
                KINDS[kind],
                model.format(total - principal),
                model.format(total)
            ),
            value: Some(total),
        })
    }
}
