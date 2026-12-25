use super::{Outcome, Panel, echo, has_form, labelled, number_list, numbers};
use crate::form::{Field, Form};
use crate::format::exact;
use crate::math::finance::{
    Depreciation, Loan, Tvm, TvmVariable, compound_amount, continuous_amount, irr, npv, payback,
    simple_interest,
};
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
            value: Some(solved.into()),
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
            value: Some(total.into()),
        })
    }
}

/// An amount of money, to the cent.
fn money(value: f64) -> String {
    // Adding zero turns the -0 that rounding can leave into 0.
    format!("{:.2}", (value * 100.0).round() / 100.0 + 0.0)
}

/// Transpose table rows into the columns a result card shows.
fn columns<const N: usize>(headings: [&str; N], rows: &[[String; N]]) -> Vec<String> {
    let column = |index: usize| {
        std::iter::once(headings[index])
            .chain(rows.iter().map(|row| row[index].as_str()))
            .collect::<Vec<_>>()
            .join("\n")
    };
    (0..N).map(column).collect()
}

/// Net present value, internal rate of return and payback of uneven flows.
pub struct CashFlow {
    form: Form,
}

impl Default for CashFlow {
    fn default() -> Self {
        Self {
            form: Form::new(vec![
                Field::number("Rate % per period", ""),
                Field::number("Flow now", ""),
                Field::expression("Later flows"),
            ]),
        }
    }
}

impl Panel for CashFlow {
    has_form!();

    fn title(&self) -> &'static str {
        "NPV AND IRR"
    }

    fn hint(&self) -> &'static str {
        "One flow per period, separated by commas. Money paid is negative."
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let number = |row: usize| {
            let field = &self.form.fields()[row];
            labelled(field.label(), model.number(field.value()))
        };
        let (rate, first) = (number(0)?, number(1)?);
        let mut flows = vec![first];
        flows.extend(labelled(
            self.form.fields()[2].label(),
            number_list(self.form.value(2), model),
        )?);
        let value = npv(rate / 100.0, &flows).map_err(|error| error.to_string())?;
        if !value.is_finite() {
            return Err(model.format(value));
        }
        // Flows of one sign have no rate of return, which is not a mistake.
        let or_none = |value: Option<f64>, unit: &str| {
            value.map_or("none".to_string(), |v| format!("{}{unit}", model.format(v)))
        };
        Ok(Outcome::Result {
            card: format!(
                "NPV = {}\nIRR = {}\nPayback = {}",
                money(value),
                or_none(irr(&flows).map(|rate| rate * 100.0), " %"),
                or_none(payback(&flows), " periods"),
            ),
            value: Some(value.into()),
        })
    }
}

/// Repayment schedule of a loan with level payments.
pub struct Amortization {
    form: Form,
}

impl Default for Amortization {
    fn default() -> Self {
        Self {
            form: Form::new(vec![
                Field::number("Loan", ""),
                Field::number("I% per year", ""),
                Field::number("Payments", ""),
                Field::number("Payments a year", "12"),
                Field::number("From payment", "1"),
                Field::number("To payment", "12"),
            ]),
        }
    }
}

impl Panel for Amortization {
    has_form!();

    fn title(&self) -> &'static str {
        "AMORTIZATION"
    }

    fn hint(&self) -> &'static str {
        "Payments at the end of each period. Amounts are rounded for display only."
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let values = numbers(&self.form, 0, model)?;
        let loan = Loan::new(values[0], values[1], values[2], values[3])
            .map_err(|error| error.to_string())?;
        // The last payment asked for may lie beyond a short loan's end.
        let schedule = loan
            .schedule(values[4], values[5].min(values[2]))
            .map_err(|error| error.to_string())?;
        let interest: f64 = schedule.iter().map(|row| row.interest).sum();
        let principal: f64 = schedule.iter().map(|row| row.principal).sum();
        let rows: Vec<_> = schedule
            .iter()
            .map(|row| {
                [
                    row.number.to_string(),
                    money(row.interest),
                    money(row.principal),
                    money(row.balance),
                ]
            })
            .collect();
        Ok(Outcome::Grid {
            heading: format!(
                "Payment = {}\nInterest = {}\nPrincipal = {}",
                money(loan.payment()),
                money(interest),
                money(principal)
            ),
            columns: columns(["No.", "Interest", "Principal", "Balance"], &rows),
        })
    }
}

/// Yearly depreciation of an asset.
pub struct DepreciationPanel {
    form: Form,
}

const METHODS: [&str; 3] = ["Straight line", "Declining bal.", "Sum of years"];

fn depreciation_fields(method: usize) -> Vec<Field> {
    let mut fields = vec![
        Field::number("Cost", ""),
        Field::number("Salvage value", "0"),
        Field::number("Life in years", ""),
    ];
    if method == 1 {
        fields.push(Field::number("Rate, % of str. line", "200"));
    }
    fields
}

impl Default for DepreciationPanel {
    fn default() -> Self {
        let mut fields = vec![Field::choice("Method", METHODS, 0)];
        fields.extend(depreciation_fields(0));
        Self {
            form: Form::new(fields),
        }
    }
}

impl Panel for DepreciationPanel {
    has_form!();

    fn title(&self) -> &'static str {
        "DEPRECIATION"
    }

    fn choice_changed(&mut self, _model: &mut Model) {
        self.form
            .replace_from(1, depreciation_fields(self.form.chosen(0)));
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let values = numbers(&self.form, 1, model)?;
        let method = match self.form.chosen(0) {
            0 => Depreciation::StraightLine,
            1 => Depreciation::DecliningBalance {
                factor: values[3] / 100.0,
            },
            _ => Depreciation::SumOfYears,
        };
        let (cost, salvage) = (values[0], values[1]);
        let charges = method
            .charges(cost, salvage, values[2])
            .map_err(|error| error.to_string())?;
        let mut book = cost;
        let rows: Vec<_> = charges
            .iter()
            .enumerate()
            .map(|(year, charge)| {
                book -= charge;
                [
                    (year + 1).to_string(),
                    money(*charge),
                    money(cost - book),
                    money(book),
                ]
            })
            .collect();
        Ok(Outcome::Grid {
            heading: METHODS[self.form.chosen(0)].into(),
            columns: columns(["Year", "Charge", "Total", "Book value"], &rows),
        })
    }
}

/// Margins, markups and sales tax.
pub struct Pricing {
    form: Form,
}

/// Each question with the two values it starts from.
const QUESTIONS: [(&str, [&str; 2]); 5] = [
    ("Margin, markup", ["Cost", "Price"]),
    ("Price by margin", ["Cost", "Margin %"]),
    ("Price by markup", ["Cost", "Markup %"]),
    ("Add tax", ["Net", "Tax %"]),
    ("Take tax out", ["Gross", "Tax %"]),
];

fn pricing_fields(question: usize) -> Vec<Field> {
    let (_, names) = QUESTIONS[question];
    names.map(|name| Field::number(name, "")).to_vec()
}

impl Default for Pricing {
    fn default() -> Self {
        let names = QUESTIONS.map(|(name, _)| name);
        let mut fields = vec![Field::choice("Find", names, 0)];
        fields.extend(pricing_fields(0));
        Self {
            form: Form::new(fields),
        }
    }
}

impl Panel for Pricing {
    has_form!();

    fn title(&self) -> &'static str {
        "PRICING AND TAX"
    }

    fn hint(&self) -> &'static str {
        "Margin is the profit's share of the price, markup its share of the cost"
    }

    fn choice_changed(&mut self, _model: &mut Model) {
        self.form
            .replace_from(1, pricing_fields(self.form.chosen(0)));
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let values = numbers(&self.form, 1, model)?;
        let (first, second) = (values[0], values[1]);
        let share = second / 100.0;
        let question = self.form.chosen(0);
        let result = match question {
            0 => first,
            1 => first / (1.0 - share),
            2 | 3 => first * (1.0 + share),
            _ => first / (1.0 + share),
        };
        let price = if question == 0 { second } else { result };
        let percent = |part: f64, whole: f64| 100.0 * part / whole;
        let (card, value) = match question {
            0..=2 => {
                let profit = price - first;
                let (margin, markup) = (percent(profit, price), percent(profit, first));
                let card = format!(
                    "Price = {}\nProfit = {}\nMargin = {} %\nMarkup = {} %",
                    money(price),
                    money(profit),
                    model.format(margin),
                    model.format(markup)
                );
                (card, if question == 0 { margin } else { price })
            }
            3 => (
                format!("Gross = {}\nTax = {}", money(result), money(result - first)),
                result,
            ),
            _ => (
                format!("Net = {}\nTax = {}", money(result), money(first - result)),
                result,
            ),
        };
        // A price of 0 or a margin of 100 % leaves nothing to divide by.
        if [first, price, value].iter().any(|v| !v.is_finite())
            || (question <= 2 && first * price == 0.0)
        {
            return Err("ERR: DIVIDE BY 0".into());
        }
        Ok(Outcome::Result {
            card,
            value: Some(value.into()),
        })
    }
}
