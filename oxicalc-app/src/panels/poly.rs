use oxicalc_core::{BinaryOp, ComplexDomain, Domain as _, Function, Number, Rational};

use super::{Outcome, Panel, has_form, value_list};
use crate::config::{NumberFormat, Style};
use crate::form::{Field, Form};
use crate::format::format_number;
use crate::math::complex_roots::{MAX_DEGREE, upper_roots};
use crate::math::factor::{Factorization, factor};
use crate::math::poly;
use crate::math::radicals::{Form as RootForm, Root, Roots, real_roots};
use crate::model::Model;

/// Longest root shown with radicals, in characters.
const LONGEST_RADICAL: usize = 60;

/// Roots and factors of a polynomial given by its coefficients. The roots are the real
/// ones, unless the setting allows complex results.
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
        let complex = if model.config.is_complex() {
            complex_roots(&coefficients, factorization.as_ref())
        } else {
            ComplexRoots::default()
        };
        let real = found.roots.iter().map(|root| describe(root, model));
        let not_real = complex.roots.iter();
        let not_real = not_real.map(|root| describe_complex(root, model.config.display()));
        let mut lines: Vec<String> = real
            .chain(not_real)
            .enumerate()
            .map(|(i, root)| format!("x{} {root}", subscript(i + 1)))
            .collect();
        if lines.is_empty() {
            lines.push("No real roots".into());
        }
        if complex.too_many {
            lines.push(format!("Complex roots only up to degree {MAX_DEGREE}"));
        }
        if found.approximate || complex.approximate {
            lines.push("Repeated or very close roots are approximate".into());
        }
        lines.extend(factorization.as_ref().and_then(factor_line));
        Ok(Outcome::Result {
            card: lines.join("\n"),
            value: match &found.roots[..] {
                [root] if complex.roots.is_empty() => Some(match &root.form {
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

/// The roots that are not real.
#[derive(Debug, Default)]
struct ComplexRoots {
    /// In pairs of conjugates.
    roots: Vec<Number>,
    approximate: bool,
    /// The degree is too high to look for them.
    too_many: bool,
}

/// The factors' roots are simple, so they are found with all digits. Without factors,
/// the polynomial has to do.
fn complex_roots(coefficients: &[Number], factorization: Option<&Factorization>) -> ComplexRoots {
    let mut found = ComplexRoots::default();
    let Some(factorization) = factorization else {
        found.add(coefficients);
        return found;
    };
    for (factor, _) in &factorization.factors {
        let coefficients = factor.coefficients().iter().rev();
        let coefficients: Vec<Number> = coefficients
            .map(|c| Number::from(Rational::from(c.clone())))
            .collect();
        found.add(&coefficients);
    }
    found
}

impl ComplexRoots {
    /// Add the roots of the polynomial with `coefficients`, highest degree first.
    fn add(&mut self, coefficients: &[Number]) {
        let exact = !coefficients.iter().any(|c| matches!(c, Number::Float(_)));
        if let [a, b, c] = coefficients
            && exact
            && a.to_f64() != 0.0
        {
            self.roots.extend(quadratic(a, b, c).into_iter().flatten());
            return;
        }
        let coefficients: Vec<f64> = coefficients.iter().map(Number::to_f64).collect();
        let Some(found) = upper_roots(&coefficients) else {
            self.too_many = true;
            return;
        };
        self.approximate |= found.approximate;
        self.roots.extend(found.roots.iter().flat_map(|root| {
            [root.im, -root.im].map(|im| Number::complex(root.re.into(), im.into()))
        }));
    }
}

/// The roots of ax² + bx + c if they are not real. Exact wherever the engine is.
fn quadratic(a: &Number, b: &Number, c: &Number) -> Option<[Number; 2]> {
    let compute = |op, a: &Number, b: &Number| ComplexDomain::binary(op, a, b).ok();
    // x = m ± √(m² − c/a) with m = −b/2a
    let middle = compute(
        BinaryOp::Div,
        b,
        &compute(BinaryOp::Mul, a, &Number::Exact((-2).into()))?,
    )?;
    let square = compute(BinaryOp::Mul, &middle, &middle)?;
    let square = compute(BinaryOp::Sub, &square, &compute(BinaryOp::Div, c, a)?)?;
    let angle = oxicalc_core::AngleUnit::Rad;
    let distance = ComplexDomain::call(Function::Sqrt, &[square], angle).ok()?;
    let is_complex = matches!(distance, Number::Complex(_));
    is_complex.then_some([
        compute(BinaryOp::Add, &middle, &distance)?,
        compute(BinaryOp::Sub, &middle, &distance)?,
    ])
}

/// As [`describe`]. A decimal is not exact, unless both parts are fractions.
fn describe_complex(root: &Number, style: Style) -> String {
    let is_rational = match root {
        Number::Complex(z) => [z.real(), z.imaginary()]
            .iter()
            .all(|part| matches!(part, Number::Exact(_))),
        _ => false,
    };
    let text = format_number(root, style);
    if is_rational && style.polar.is_none() {
        return format!("= {text}");
    }
    let decimal = format_number(
        root,
        Style {
            number_format: NumberFormat::Float,
            ..style
        },
    );
    if text != decimal && text.chars().count() <= LONGEST_RADICAL {
        format!("= {text} ≈ {decimal}")
    } else {
        format!("≈ {decimal}")
    }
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
