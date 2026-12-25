//! Real roots of factored polynomials, written with square and cube roots where
//! that is possible and reasonable:
//!
//! - always for degree 2;
//! - for degree 3 with one real root (Cardano). Three irrational ones cannot be
//!   written with real radicals at all (the casus irreducibilis);
//! - for degree 4 where the resolvent cubic has a rational root (Ferrari).
//!   Otherwise the square roots would contain Cardano's formula.

use std::cmp::Ordering;
use std::fmt;

use oxicalc_core::{Integer, Rational};

use super::factor::{self, Factorization};
use super::poly;
use super::polynomial::Polynomial;

/// Largest prime whose powers are taken out of a radical. The result is right with
/// any limit, only less simple.
const LARGEST_PRIME: i64 = 1000;

/// A real root.
#[derive(Debug, Clone, PartialEq)]
pub struct Root {
    pub value: f64,
    pub form: Form,
}

/// How a root can be written down.
#[derive(Debug, Clone, PartialEq)]
pub enum Form {
    Rational(Rational),
    /// Radicals, as text such as `(1+√5)/2`.
    Radical(String),
    /// Only as a decimal.
    Decimal,
}

/// The distinct real roots, ascending.
#[derive(Debug, Clone, PartialEq)]
pub struct Roots {
    pub roots: Vec<Root>,
    /// Some decimals are less precise than usual, because roots are very close.
    pub approximate: bool,
}

pub fn real_roots(factorization: &Factorization) -> Roots {
    let mut found = Roots {
        roots: Vec::new(),
        approximate: false,
    };
    for (factor, _) in &factorization.factors {
        match monic(factor)[..] {
            [ref c] => {
                let root = -c;
                found.roots.push(Root {
                    value: root.to_f64(),
                    form: Form::Rational(root),
                });
            }
            [ref b, ref c] => found.roots.extend(quadratic(b, c)),
            ref lower => {
                let numeric = decimals(factor);
                found.approximate |= numeric.approximate;
                let radicals = match lower {
                    [b, c, d] => cubic(b, c, d),
                    [b, c, d, e] => quartic(b, c, d, e),
                    _ => None,
                };
                // The formulas can lose digits by cancellation and the decimals
                // cannot, so each supplies what it is good at. Both are ascending.
                let radicals = radicals.filter(|r| r.len() == numeric.roots.len());
                let forms = radicals.into_iter().flatten().map(Form::Radical);
                let roots = numeric.roots.into_iter();
                found.roots.extend(
                    roots
                        .zip(forms.chain(std::iter::repeat(Form::Decimal)))
                        .map(|(value, form)| Root { value, form }),
                );
            }
        }
    }
    found.roots.sort_by(|a, b| a.value.total_cmp(&b.value));
    found
}

/// The coefficients below the leading one, highest first, divided by it.
fn monic(p: &Polynomial) -> Vec<Rational> {
    let below = p.coefficients().iter().rev().skip(1);
    below
        .filter_map(|c| Rational::new(c.clone(), p.leading().clone()))
        .collect()
}

fn decimals(p: &Polynomial) -> poly::PolyRoots {
    let coefficients: Vec<f64> = p.coefficients().iter().rev().map(Integer::to_f64).collect();
    poly::real_roots(&coefficients).unwrap_or(poly::PolyRoots {
        roots: Vec::new(),
        approximate: true,
    })
}

fn ratio(numerator: i64, denominator: i64) -> Rational {
    Rational::new(numerator.into(), denominator.into())
        .expect("the denominators in this file are not zero")
}

/// The polynomial with `coefficients`, highest degree first, at `x`.
fn horner(coefficients: &[&Rational], x: &Rational) -> Rational {
    let start = Rational::ZERO;
    coefficients.iter().fold(start, |sum, &c| &(&sum * x) + c)
}

/// `x² + bx + c`.
fn quadratic(b: &Rational, c: &Rational) -> Vec<Root> {
    let centre = b * &ratio(-1, 2);
    let Some(distance) = Surd::sqrt(&(&(&centre * &centre) - c)) else {
        return Vec::new();
    };
    [distance.negated(), distance]
        .into_iter()
        .map(|offset| offset.plus(&centre))
        .map(|root| Root {
            value: root.to_f64(),
            form: Form::Radical(root.to_string()),
        })
        .collect()
}

/// `x³ + bx² + cx + d`, by Cardano's formula.
fn cubic(b: &Rational, c: &Rational, d: &Rational) -> Option<Vec<String>> {
    // x = y + shift turns it into y³ + py + q. As in `quartic`, the coefficients
    // are the derivatives at `shift` (Taylor).
    let shift = b * &ratio(-1, 3);
    let p = horner(&[&3.into(), &(b * &2.into()), c], &shift);
    let q = horner(&[&Rational::ONE, b, c, d], &shift);
    let half = &q * &ratio(-1, 2);
    let third = &p * &ratio(1, 3);
    let inside = &(&half * &half) + &third.pow(3);
    let root = Surd::sqrt(&inside)?;
    let terms = [root.plus(&half), root.negated().plus(&half)].map(|s| Radical::new(3, &s));
    let [first, second] = terms;
    Some(vec![sum(&[&shift, &first, &second])])
}

/// `x⁴ + bx³ + cx² + dx + e`, by Ferrari's method: as a product of two quadratics
/// with coefficients that contain one square root.
fn quartic(b: &Rational, c: &Rational, d: &Rational, e: &Rational) -> Option<Vec<String>> {
    // x = y + shift turns it into y⁴ + py² + qy + r.
    let shift = b * &ratio(-1, 4);
    let times = |c: &Rational, n: i64| c * &n.into();
    let p = horner(&[&6.into(), &times(b, 3), c], &shift);
    let q = horner(&[&4.into(), &times(b, 3), &times(c, 2), d], &shift);
    let r = horner(&[&Rational::ONE, b, c, d, e], &shift);

    // (y² + sy + …)(y² − sy + …), where u = s² solves the resolvent cubic
    // u³ + 2pu² + (p² − 4r)u − q² = 0.
    let resolvent = [
        Rational::ONE,
        times(&p, 2),
        &(&p * &p) - &times(&r, 4),
        -&(&q * &q),
    ];
    let candidates = factor::factor(&resolvent)?.factors.into_iter();
    let u = candidates
        .filter(|(factor, _)| factor.degree() == 1)
        .flat_map(|(factor, _)| monic(&factor))
        .map(|constant| -&constant)
        .filter(|u| !u.is_negative())
        .max()?;

    let mut roots = Vec::new();
    let mut add = |centre: &Surd, inside: &Surd| {
        if inside.to_f64() > 0.0 {
            let centre = centre.plus(&shift);
            let distance = Radical::new(2, inside);
            for distance in [distance.negated(), distance] {
                let value = centre.to_f64() + distance.to_f64();
                roots.push((value, sum(&[&centre, &distance])));
            }
        }
    };
    if u.is_zero() {
        // Then q = 0, and this is a quadratic equation for y².
        let half = &p * &ratio(-1, 2);
        let root = Surd::sqrt(&(&(&half * &half) - &r))?;
        for square in [root.negated(), root] {
            add(&Surd::from(Rational::ZERO), &square.plus(&half));
        }
    } else {
        let s = Surd::sqrt(&u)?;
        let middle = &(&u + &times(&p, 2)) * &ratio(-1, 4);
        let skew = s.times(&(&q * &ratio(1, 2)).checked_div(&u)?);
        let centre = s.times(&ratio(1, 2));
        add(&centre.negated(), &skew.plus(&middle));
        add(&centre, &skew.negated().plus(&middle));
    }
    roots.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    Some(roots.into_iter().map(|(_, text)| text).collect())
}

/// `rational + factor·√radicand`, with an integer above 1 under the root, or with
/// neither.
#[derive(Debug, Clone, PartialEq)]
struct Surd {
    rational: Rational,
    factor: Rational,
    radicand: Integer,
}

impl From<Rational> for Surd {
    fn from(rational: Rational) -> Self {
        Self {
            rational,
            factor: Rational::ZERO,
            radicand: Integer::ONE,
        }
    }
}

impl Surd {
    /// `√x`, or `None` for a negative `x`.
    fn sqrt(x: &Rational) -> Option<Self> {
        if x.is_negative() {
            return None;
        }
        // √(a/b) = √(ab)/b
        let (outside, radicand) = split_power(&(x.numerator() * x.denominator()), 2);
        let factor = Rational::new(outside, x.denominator().clone())?;
        Some(if radicand.is_one() || radicand.is_zero() {
            factor.into()
        } else {
            Self {
                rational: Rational::ZERO,
                factor,
                radicand,
            }
        })
    }

    fn negated(&self) -> Self {
        self.times(&(-1).into())
    }

    fn times(&self, scale: &Rational) -> Self {
        if scale.is_zero() {
            return Rational::ZERO.into();
        }
        Self {
            rational: &self.rational * scale,
            factor: &self.factor * scale,
            radicand: self.radicand.clone(),
        }
    }

    fn plus(&self, offset: &Rational) -> Self {
        Self {
            rational: &self.rational + offset,
            ..self.clone()
        }
    }

    fn to_f64(&self) -> f64 {
        let irrational = self.factor.to_f64() * self.radicand.to_f64().sqrt();
        let rational = self.rational.to_f64();
        if irrational == 0.0 || self.rational.is_negative() == self.factor.is_negative() {
            return rational + irrational;
        }
        // The parts cancel. (r² − f²d) / (r − f√d) is the same without a loss.
        let squares = &(&self.rational * &self.rational)
            - &(&(&self.factor * &self.factor) * &self.radicand.clone().into());
        squares.to_f64() / (rational - irrational)
    }

    /// Integers a, b and c such that this is `(a + b√radicand) / c`.
    fn over_common_denominator(&self) -> (Integer, Integer, Integer) {
        let (first, second) = (self.rational.denominator(), self.factor.denominator());
        let common = first.gcd(second);
        let denominator = first * &second.div_mod(&common).0;
        let scale = Rational::from(denominator.clone());
        let numerator = |part: &Rational| (part * &scale).numerator().clone();
        (
            numerator(&self.rational),
            numerator(&self.factor),
            denominator,
        )
    }
}

impl fmt::Display for Surd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.factor.is_zero() {
            return self.rational.fmt(f);
        }
        let body = format!("√{}", self.radicand);
        if self.rational.is_zero() {
            return write_product(f, &self.factor, &body);
        }
        let (a, b, denominator) = self.over_common_denominator();
        let numerator = join(&[a.to_string(), Product(&b.into(), &body).to_string()]);
        if denominator.is_one() {
            f.write_str(&numerator)
        } else {
            write!(f, "({numerator})/{denominator}")
        }
    }
}

/// `factor` times the square or cube root of `inside`, which has integer parts.
#[derive(Debug, Clone, PartialEq)]
struct Radical {
    factor: Rational,
    index: u32,
    inside: Surd,
}

impl Radical {
    /// The root of `x`, simplified. A square root needs a positive `x`.
    fn new(index: u32, x: &Surd) -> Self {
        // Extend the fraction until its denominator is a power, whose root then
        // stands outside; so do the powers that the numerators share.
        let (a, b, denominator) = x.over_common_denominator();
        let (root, rest) = split_power(&denominator, index);
        let extension = rest.pow(index - 1);
        let (a, b) = (&a * &extension, &b * &extension);
        let (outside, _) = split_power(&a.gcd(&b), index);
        let shared = outside.pow(index);
        let part = |n: &Integer| {
            if shared.is_zero() {
                Rational::ZERO
            } else {
                n.div_mod(&shared).0.into()
            }
        };
        let mut factor = Rational::new(outside, &root * &rest).unwrap_or(Rational::ZERO);
        let mut inside = Surd {
            rational: part(&a),
            factor: part(&b),
            radicand: x.radicand.clone(),
        };
        if inside.factor.is_zero() && inside.rational.is_negative() {
            // The cube root of a negative number.
            factor = -&factor;
            inside = inside.negated();
        }
        Self {
            factor,
            index,
            inside,
        }
    }

    fn negated(&self) -> Self {
        Self {
            factor: -&self.factor,
            ..self.clone()
        }
    }

    fn to_f64(&self) -> f64 {
        let inside = self.inside.to_f64();
        let root = if self.index == 2 {
            inside.sqrt()
        } else {
            inside.cbrt()
        };
        self.factor.to_f64() * root
    }
}

impl fmt::Display for Radical {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.inside == Rational::ONE.into() || self.factor.is_zero() {
            return self.factor.fmt(f);
        }
        // Android's main font lacks ∛. A dot keeps the raised 3 from looking like
        // the exponent of a factor before it.
        let sign = match self.index {
            2 => "√",
            _ if self.factor.numerator().abs().is_one() => "³√",
            _ => "·³√",
        };
        let body = if self.inside.factor.is_zero() {
            format!("{sign}{}", self.inside)
        } else {
            format!("{sign}({})", self.inside)
        };
        write_product(f, &self.factor, &body)
    }
}

/// `factor · body`, written as `-3√2/2`.
struct Product<'a>(&'a Rational, &'a str);

impl fmt::Display for Product<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_product(f, self.0, self.1)
    }
}

fn write_product(f: &mut fmt::Formatter<'_>, factor: &Rational, body: &str) -> fmt::Result {
    let numerator = factor.numerator();
    if !numerator.abs().is_one() {
        write!(f, "{numerator}")?;
    } else if numerator.is_negative() {
        f.write_str("-")?;
    }
    f.write_str(body)?;
    if !factor.denominator().is_one() {
        write!(f, "/{}", factor.denominator())?;
    }
    Ok(())
}

fn sum(terms: &[&dyn fmt::Display]) -> String {
    let terms: Vec<String> = terms.iter().map(|term| term.to_string()).collect();
    join(&terms)
}

/// The sum of `terms`, without those that are 0.
fn join(terms: &[String]) -> String {
    let mut text = String::new();
    for term in terms.iter().filter(|term| *term != "0") {
        if !text.is_empty() && !term.starts_with('-') {
            text.push('+');
        }
        text.push_str(term);
    }
    text
}

/// Write a non-negative `n` as `outside^index · inside`, with `outside` as large as
/// trial division by small primes can make it.
fn split_power(n: &Integer, index: u32) -> (Integer, Integer) {
    if n.is_zero() {
        return (Integer::ZERO, Integer::ONE);
    }
    let (mut outside, mut inside, mut rest) = (Integer::ONE, Integer::ONE, n.clone());
    // Composite divisors never divide, as their primes are gone by then.
    for divisor in std::iter::once(2).chain((3..LARGEST_PRIME).step_by(2)) {
        let divisor = Integer::from(divisor);
        if rest.cmp(&divisor) == Ordering::Less {
            break;
        }
        let mut times = 0;
        while let Some(quotient) = rest.div_exact(&divisor) {
            rest = quotient;
            times += 1;
        }
        outside = &outside * &divisor.pow(times / index);
        inside = &inside * &divisor.pow(times % index);
    }
    match rest.exact_root(index) {
        Some(root) => (&outside * &root, inside),
        None => (outside, &inside * &rest),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The roots of the polynomial with these coefficients, highest degree first,
    /// as text, after checking the decimals against the radicals.
    fn roots(coefficients: &[i64]) -> Vec<String> {
        let coefficients: Vec<Rational> = coefficients.iter().map(|&c| c.into()).collect();
        let found = real_roots(&factor::factor(&coefficients).unwrap());
        assert!(!found.approximate);
        found
            .roots
            .into_iter()
            .map(|root| match root.form {
                Form::Rational(value) => {
                    assert_eq!(value.to_f64(), root.value);
                    value.to_string()
                }
                Form::Radical(text) => {
                    let value = evaluate(&text);
                    assert!(
                        (value - root.value).abs() < 1e-9,
                        "{text} is not {}",
                        root.value
                    );
                    text
                }
                Form::Decimal => format!("{:.9}", root.value),
            })
            .collect()
    }

    /// The value of radicals as text, computed by the calculator itself.
    fn evaluate(text: &str) -> f64 {
        let mut expression = String::new();
        let mut signs = text.chars().peekable();
        while let Some(sign) = signs.next() {
            let name = match sign {
                '√' => "sqrt(",
                '³' => "nthroot(3,",
                _ => {
                    expression.push(if sign == '·' { '*' } else { sign });
                    continue;
                }
            };
            expression.push_str(name);
            signs.next_if_eq(&'√');
            if signs.next_if_eq(&'(').is_none() {
                while let Some(digit) = signs.next_if(char::is_ascii_digit) {
                    expression.push(digit);
                }
                expression.push(')');
            }
        }
        oxicalc_core::evaluate::<oxicalc_core::FloatDomain>(
            &expression,
            Default::default(),
            &|_| None,
        )
        .unwrap()
    }

    /// Sources: MathWorld is mathworld.wolfram.com, OEIS the On-Line Encyclopedia
    /// of Integer Sequences; "square" rows follow from squaring the root.
    #[test]
    fn known_roots() {
        for (coefficients, expected, source) in [
            (&[1, 0, -4][..], &["-2", "2"][..], "square"),
            (
                &[4, 0, -4, 1],
                &["-1.107159872", "0.269594436", "0.837565435"],
                "sympy nroots",
            ),
            (
                &[1, -1, -1],
                &["(1-√5)/2", "(1+√5)/2"],
                "MathWorld, Golden Ratio",
            ),
            (&[1, 0, -8], &["-2√2", "2√2"], "square"),
            (&[2, 0, -1], &["-√2/2", "√2/2"], "square"),
            (&[1, -2, -1], &["1-√2", "1+√2"], "MathWorld, Silver Ratio"),
            (&[1, 0, 1], &[], "no real root"),
            (
                &[1, 0, 6, -20],
                &["2"],
                "Cardano, Ars Magna, chapter 11: x³ + 6x = 20",
            ),
            (&[1, 0, 0, -2], &["³√2"], "MathWorld, Delian Constant"),
            (&[8, 0, 0, 3], &["-³√3/2"], "cube"),
            (
                &[1, 0, -6, -6],
                &["³√4+³√2"],
                "cube: 4 + 2 + 3·2·(³√4 + ³√2)",
            ),
            (&[1, 0, 0, -54], &["3·³√2"], "cube"),
            (
                &[1, 0, -1, -1],
                &["³√(108+12√69)/6+³√(108-12√69)/6"],
                "MathWorld, Plastic Constant",
            ),
            (
                &[1, -1, -1, -1],
                &["1/3+³√(19+3√33)/3+³√(19-3√33)/3"],
                "MathWorld, Tribonacci Constant",
            ),
            (
                &[1, 0, -3, 1],
                &["-1.879385242", "0.347296355", "1.532088886"],
                "2cos 160°, 2cos 80°, 2cos 40°: OEIS A332437, A130880; casus irreducibilis",
            ),
            (&[1, 0, 0, 0, -2], &["-√(√2)", "√(√2)"], "square"),
            (
                &[1, 0, -10, 0, 1],
                &["-√3-√2", "-√3+√2", "√3-√2", "√3+√2"],
                "MathWorld, Swinnerton-Dyer Polynomial",
            ),
            (
                &[1, 0, -4, 0, 2],
                &["-√(2+√2)", "-√(2-√2)", "√(2-√2)", "√(2+√2)"],
                "2cos of odd multiples of 22.5°: MathWorld, Trigonometry Angles--Pi/8",
            ),
            (
                &[16, 0, -20, 0, 5],
                &["-√(10+2√5)/4", "-√(10-2√5)/4", "√(10-2√5)/4", "√(10+2√5)/4"],
                "sin 72° and sin 36°: MathWorld, Trigonometry Angles--Pi/5",
            ),
            (
                &[1, -4, -4, 16, -8],
                &["1-√3-√2", "1-√3+√2", "1+√3-√2", "1+√3+√2"],
                "the roots of x⁴-10x²+1, moved by 1",
            ),
            (
                &[1, 0, 0, -1, -1],
                &["-0.724491959", "1.220744085"],
                "OEIS A060007",
            ),
            (&[1, 0, 0, 0, -1, -1], &["1.167303978"], "OEIS A160155"),
        ] {
            assert_eq!(roots(coefficients), expected, "{coefficients:?} [{source}]");
        }
    }

    #[test]
    fn repeated_roots_are_exact() {
        // (x² − 2)²(3x − 1)³
        let coefficients = [27, -27, -99, 107, 72, -104, 36, -4];
        assert_eq!(roots(&coefficients), ["-√2", "1/3", "√2"]);
    }

    /// Wilkinson's polynomial, the product of x − k for k from 1 to 20, is the
    /// classic example of roots that floats cannot find.
    #[test]
    fn wilkinson_polynomial() {
        let product = (1..=20).fold(Polynomial::new(vec![Integer::ONE]), |product, k| {
            product.times(&Polynomial::new(vec![(-k).into(), Integer::ONE]))
        });
        let coefficients = product.coefficients().iter().rev();
        let coefficients: Vec<Rational> = coefficients.map(|c| c.clone().into()).collect();
        let found = real_roots(&factor::factor(&coefficients).unwrap());
        let values: Vec<f64> = found.roots.iter().map(|root| root.value).collect();
        assert_eq!(values, (1..=20).map(f64::from).collect::<Vec<_>>());
    }

    #[test]
    fn close_roots_keep_their_digits() {
        // x² − 2·10⁹x + 1, whose smaller root cancels nine digits.
        let coefficients = [1, -2_000_000_000, 1].map(Rational::from);
        let found = real_roots(&factor::factor(&coefficients).unwrap());
        assert!((found.roots[0].value / 5e-10 - 1.0).abs() < 1e-15);
    }
}
