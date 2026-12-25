use oxicalc_core::{Number, Rational};

use super::{Outcome, Panel, has_form, value_list};
use crate::config::NumberFormat;
use crate::form::{Field, Form};
use crate::math::factor::{Factorization, factor};
use crate::math::poly;
use crate::math::radicals::{Form as RootForm, Root, Roots, real_roots};
use crate::model::Model;

/// Longest root shown with radicals, in characters.
const LONGEST_RADICAL: usize = 60;

/// Real roots and factors of a polynomial given by its coefficients.
pub struct Poly {
    form: Form,
}

impl Default for Poly {
    fn default() -> Self {
        Self {
            form: Form::new(vec![Field::expression("Coefficients")]),
        }
    }
}

impl Panel for Poly {
    has_form!();

    fn title(&self) -> &'static str {
        "POLYNOMIAL ROOTS AND FACTORS"
    }

    fn hint(&self) -> &'static str {
        "Highest power first: 1, 0, -4 is x²-4"
    }

    fn action(&self) -> &'static str {
        "SOLVE"
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let coefficients = value_list(self.form.value(0), model)?;
        let factorization = rational(&coefficients).and_then(|c| factor(&c));
        let found = match &factorization {
            Some(factorization) => real_roots(factorization),
            None => numeric_roots(&coefficients)?,
        };
        let mut lines: Vec<String> = found
            .roots
            .iter()
            .enumerate()
            .map(|(i, root)| format!("x{} {}", subscript(i + 1), describe(root, model)))
            .collect();
        if lines.is_empty() {
            lines.push("No real roots".into());
        }
        if found.approximate {
            lines.push("Repeated or very close roots are approximate".into());
        }
        lines.extend(factorization.as_ref().and_then(factor_line));
        Ok(Outcome::Result {
            card: lines.join("\n"),
            value: match &found.roots[..] {
                [root] => Some(match &root.form {
                    RootForm::Rational(value) => Number::Exact(value.clone()),
                    _ => Number::Float(root.value),
                }),
                _ => None,
            },
        })
    }
}

/// The coefficients, if all of them are fractions.
fn rational(coefficients: &[Number]) -> Option<Vec<Rational>> {
    let fraction = |value: &Number| match value {
        Number::Exact(value) => Some(value.clone()),
        _ => None,
    };
    coefficients.iter().map(fraction).collect()
}

/// For irrational coefficients, and for polynomials too large to be factored.
fn numeric_roots(coefficients: &[Number]) -> Result<Roots, String> {
    let coefficients: Vec<f64> = coefficients.iter().map(Number::to_f64).collect();
    let found = poly::real_roots(&coefficients).map_err(|error| error.to_string())?;
    let decimal = |value| Root {
        value,
        form: RootForm::Decimal,
    };
    Ok(Roots {
        roots: found.roots.into_iter().map(decimal).collect(),
        approximate: found.approximate,
    })
}

/// `= 1/2`, `= √2 ≈ 1.414213562` or, when only decimals are wanted or possible,
/// `≈ 1.414213562`.
fn describe(root: &Root, model: &Model) -> String {
    let decimal = || model.format_number(&Number::Float(root.value));
    let exact = model.config.display().number_format == NumberFormat::Frac;
    match &root.form {
        RootForm::Rational(value) => {
            format!("= {}", model.format_number(&Number::Exact(value.clone())))
        }
        RootForm::Radical(text) if exact && text.chars().count() <= LONGEST_RADICAL => {
            format!("= {text} ≈ {}", decimal())
        }
        _ => format!("≈ {}", decimal()),
    }
}

/// What the polynomial is a product of, unless it is too simple to tell.
fn factor_line(factorization: &Factorization) -> Option<String> {
    match &factorization.factors[..] {
        [] => None,
        [(factor, 1)] if factor.degree() == 1 => None,
        [(_, 1)] if factorization.content == Rational::ONE => {
            Some("Irreducible over the rationals".into())
        }
        _ => Some(format!("Factored: {factorization}")),
    }
}

fn subscript(n: usize) -> String {
    n.to_string()
        .bytes()
        .filter_map(|digit| char::from_u32(0x2080 + u32::from(digit - b'0')))
        .collect()
}
