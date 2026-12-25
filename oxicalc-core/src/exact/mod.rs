//! The exact domain: rational numbers of any size and rational multiples of π.
//! Whatever is neither falls back to `f64`, computed by [`FloatDomain`].

mod integer;
mod natural;
mod rational;

use std::fmt;

pub use integer::Integer;
pub use rational::Rational;

use crate::domain::{AngleUnit, Domain, FloatDomain};
use crate::error::CalcError;
use crate::function::Function;
use crate::parser::{BinaryOp, UnaryOp};
use Number::{Exact, Float, Pi};

/// Largest numerator or denominator kept exact, in bits: about 3000 digits, so
/// 1000! fits. It bounds the time an operation can take; beyond it, results are
/// floats.
pub const MAX_BITS: usize = 10_000;

/// A value, exact where possible.
#[derive(Debug, Clone, PartialEq)]
pub enum Number {
    Exact(Rational),
    /// A multiple of π; never zero.
    Pi(Rational),
    Float(f64),
}

impl Number {
    /// `value`, or its nearest float if it is too large to compute with.
    fn bounded(value: Rational) -> Self {
        if value.bits() > MAX_BITS {
            Self::Float(value.to_f64())
        } else {
            Self::Exact(value)
        }
    }

    fn multiple_of_pi(factor: Rational) -> Self {
        match Self::bounded(factor) {
            Self::Exact(factor) if !factor.is_zero() => Self::Pi(factor),
            Self::Float(factor) => Self::Float(factor * std::f64::consts::PI),
            zero => zero,
        }
    }

    /// The nearest `f64`; infinite beyond its range.
    pub fn to_f64(&self) -> f64 {
        match self {
            Self::Exact(value) => value.to_f64(),
            Self::Pi(factor) => factor.to_f64() * std::f64::consts::PI,
            Self::Float(value) => *value,
        }
    }

    /// Whether this is a number at all, neither an overflow nor non-real. An
    /// exact one is, even beyond the range of `f64`.
    pub fn is_finite(&self) -> bool {
        match self {
            Self::Float(value) => value.is_finite(),
            _ => true,
        }
    }
}

impl From<f64> for Number {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<Rational> for Number {
    fn from(value: Rational) -> Self {
        Self::bounded(value)
    }
}

/// Text that evaluates back to the value: `2/3`, `2π/3`, or a decimal.
impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let factor = match self {
            Self::Exact(value) => return value.fmt(f),
            Self::Float(value) => return value.fmt(f),
            Self::Pi(factor) => factor,
        };
        let numerator = factor.numerator();
        if numerator.abs().is_one() {
            f.write_str(if factor.is_negative() { "-π" } else { "π" })?;
        } else {
            write!(f, "{numerator}π")?;
        }
        match factor.denominator() {
            one if one.is_one() => Ok(()),
            denominator => write!(f, "/{denominator}"),
        }
    }
}

/// The exact backend.
pub struct ExactDomain;

impl Domain for ExactDomain {
    type Value = Number;

    fn literal(text: &str) -> Option<Number> {
        match Rational::from_decimal(text) {
            Some(value) => Some(value.into()),
            None => FloatDomain::literal(text).map(Number::Float),
        }
    }

    fn pi() -> Option<Number> {
        Some(Number::Pi(Rational::ONE))
    }

    fn e() -> Option<Number> {
        FloatDomain::e().map(Number::Float)
    }

    fn unary(op: UnaryOp, x: &Number) -> Result<Number, CalcError> {
        match exact_unary(op, x) {
            Some(value) => Ok(value),
            None => FloatDomain::unary(op, &x.to_f64()).map(Number::Float),
        }
    }

    fn binary(op: BinaryOp, a: &Number, b: &Number) -> Result<Number, CalcError> {
        match exact_binary(op, a, b) {
            Some(value) => Ok(value),
            None => FloatDomain::binary(op, &a.to_f64(), &b.to_f64()).map(Number::Float),
        }
    }

    fn call(function: Function, args: &[Number], angle: AngleUnit) -> Result<Number, CalcError> {
        function.check_arity(args.len())?;
        let exact = match function {
            Function::Sin | Function::Cos | Function::Tan => {
                if let Some(degrees) = reduced_degrees(&args[0], angle) {
                    return trigonometric(function, &degrees);
                }
                None
            }
            Function::Asin | Function::Acos | Function::Atan => {
                inverse_trigonometric(function, &args[0], angle)
            }
            _ => exact_call(function, args),
        };
        if let Some(value) = exact {
            return Ok(value);
        }
        // No function takes more than two arguments, so none needs the heap.
        let result = match args {
            [x, y] => FloatDomain::call(function, &[x.to_f64(), y.to_f64()], angle),
            _ => FloatDomain::call(function, &[args[0].to_f64()], angle),
        };
        result.map(Number::Float)
    }
}

// The functions below return `None` where the result is not exact, or an error:
// both are then the floats' business.

fn exact_unary(op: UnaryOp, x: &Number) -> Option<Number> {
    Some(match (op, x) {
        (UnaryOp::Neg, Exact(x)) => Exact(-x),
        (UnaryOp::Neg, Pi(factor)) => Pi(-factor),
        (UnaryOp::Percent, Exact(x)) => x.checked_div(&100.into())?.into(),
        (UnaryOp::Percent, Pi(factor)) => Number::multiple_of_pi(factor.checked_div(&100.into())?),
        (UnaryOp::Factorial, Exact(x)) => product((2..=count(x)?.to_i64()?).map(Integer::from))?,
        (UnaryOp::Factorial, Pi(_)) | (_, Float(_)) => return None,
    })
}

fn exact_binary(op: BinaryOp, a: &Number, b: &Number) -> Option<Number> {
    Some(match (op, a, b) {
        (BinaryOp::Add, Exact(a), Exact(b)) => (a + b).into(),
        (BinaryOp::Sub, Exact(a), Exact(b)) => (a - b).into(),
        (BinaryOp::Mul, Exact(a), Exact(b)) => (a * b).into(),
        (BinaryOp::Div, Exact(a), Exact(b)) | (BinaryOp::Div, Pi(a), Pi(b)) => {
            a.checked_div(b)?.into()
        }
        (BinaryOp::Pow, Exact(a), Exact(b)) => power(a, b)?,
        (BinaryOp::Permutations, Exact(n), Exact(r)) => permutations(count(n)?, count(r)?)?,
        (BinaryOp::Combinations, Exact(n), Exact(r)) => combinations(count(n)?, count(r)?)?,
        (BinaryOp::Add, Pi(a), Pi(b)) => Number::multiple_of_pi(a + b),
        (BinaryOp::Sub, Pi(a), Pi(b)) => Number::multiple_of_pi(a - b),
        (BinaryOp::Mul, Pi(a), Exact(b)) | (BinaryOp::Mul, Exact(a), Pi(b)) => {
            Number::multiple_of_pi(a * b)
        }
        (BinaryOp::Div, Pi(a), Exact(b)) => Number::multiple_of_pi(a.checked_div(b)?),
        (BinaryOp::Add | BinaryOp::Sub, Pi(_), Exact(zero)) if zero.is_zero() => a.clone(),
        (BinaryOp::Add, Exact(zero), Pi(_)) if zero.is_zero() => b.clone(),
        (BinaryOp::Sub, Exact(zero), Pi(b)) if zero.is_zero() => Pi(-b),
        (BinaryOp::Div, Exact(zero), Pi(_)) if zero.is_zero() => a.clone(),
        (BinaryOp::Pow, Pi(_), Exact(one)) if *one == Rational::ONE => a.clone(),
        _ => return None,
    })
}

/// `x` if it can count something: a whole number that is not negative.
fn count(x: &Rational) -> Option<&Integer> {
    x.to_integer().filter(|n| !n.is_negative())
}

/// The product of positive factors within the size limit. At most one of them may
/// be 1, so that even an endless product reaches the limit soon.
fn product(factors: impl Iterator<Item = Integer>) -> Option<Number> {
    let mut product = Integer::ONE;
    // Collecting factors while they fit in 64 bits saves most of the long
    // multiplications.
    let mut pending = Integer::ONE;
    for factor in factors {
        let next = &pending * &factor;
        if next.to_i64().is_some() {
            pending = next;
        } else {
            product = within_limit(&product * &pending)?;
            pending = factor;
        }
    }
    Some(Exact(within_limit(&product * &pending)?.into()))
}

fn within_limit(value: Integer) -> Option<Integer> {
    (value.bits() <= MAX_BITS).then_some(value)
}

fn power(base: &Rational, exponent: &Rational) -> Option<Number> {
    let times = u32::try_from(exponent.numerator().to_i64()?.unsigned_abs()).ok()?;
    let root = if exponent.to_integer().is_some() {
        base.clone()
    } else if base.is_negative() {
        // Non-real, as for floats; `nthroot` has the real odd roots.
        return None;
    } else {
        base.exact_root(u32::try_from(exponent.denominator().to_i64()?).ok()?)?
    };
    // A number of n bits is at least 2^(n−1). Checking first saves computing a
    // power that would be thrown away.
    let least_bits = root.bits().saturating_sub(1).checked_mul(times as usize)?;
    if least_bits > MAX_BITS {
        return None;
    }
    let power = root.pow(times);
    Some(if exponent.is_negative() {
        power.recip()?.into()
    } else {
        power.into()
    })
}

fn permutations(n: &Integer, r: &Integer) -> Option<Number> {
    if n < r {
        return Some(Exact(Rational::ZERO));
    }
    product((0..r.to_i64()?).map(|k| n - &k.into()))
}

fn combinations(n: &Integer, r: &Integer) -> Option<Number> {
    if n < r {
        return Some(Exact(Rational::ZERO));
    }
    // C(n, r) = C(n, n−r). On the smaller side every step at least doubles the
    // result, so the size limit ends the loop.
    let rest = n - r;
    let steps = r.min(&rest).to_i64()?;
    let base = n - &steps.into();
    let mut result = Integer::ONE;
    // As in `product`. The result is a binomial coefficient whenever the pending
    // factors are applied, so the division is exact.
    let (mut above, mut below) = (Integer::ONE, Integer::ONE);
    for step in 1..=steps {
        let step = Integer::from(step);
        let factor = &base + &step;
        let (next_above, next_below) = (&above * &factor, &below * &step);
        if next_above.to_i64().is_some() {
            (above, below) = (next_above, next_below);
        } else {
            result = within_limit((&result * &above).div_exact(&below)?)?;
            (above, below) = (factor, step);
        }
    }
    let result = (&result * &above).div_exact(&below)?;
    Some(Exact(within_limit(result)?.into()))
}

/// Functions other than the trigonometric ones.
fn exact_call(function: Function, args: &[Number]) -> Option<Number> {
    Some(match (function, args) {
        (Function::Abs, [Exact(x)]) => Exact(x.abs()),
        (Function::Abs, [Pi(factor)]) => Pi(factor.abs()),
        (Function::Int, [Exact(x)]) => Exact(x.floor().into()),
        (Function::Round, [Exact(x)]) => round(x, 0)?.into(),
        (Function::Round, [Exact(x), Exact(digits)]) => {
            round(x, digits.to_integer()?.to_i64()?)?.into()
        }
        (Function::Min | Function::Max, [a, b]) => {
            let ordering = match (a, b) {
                (Exact(a), Exact(b)) | (Pi(a), Pi(b)) => a.cmp(b),
                (Float(_), _) | (_, Float(_)) => return None,
                _ => a.to_f64().total_cmp(&b.to_f64()),
            };
            let a_is_chosen = ordering.is_le() == (function == Function::Min);
            if a_is_chosen { a.clone() } else { b.clone() }
        }
        (Function::Sqrt, [Exact(x)]) => Exact(x.exact_root(2)?),
        (Function::NthRoot, [Exact(index), Exact(x)]) => {
            let degree = u32::try_from(index.to_integer()?.to_i64()?.unsigned_abs()).ok()?;
            let root = x.exact_root(degree)?;
            Exact(if index.is_negative() {
                root.recip()?
            } else {
                root
            })
        }
        (Function::Log, [Exact(x)]) => Exact(exponent_of_ten(x)?.into()),
        (Function::Ln, [Exact(x)]) if *x == Rational::ONE => Exact(Rational::ZERO),
        (Function::Exp, [Exact(x)]) if x.is_zero() => Exact(Rational::ONE),
        _ => return None,
    })
}

/// Round to `digits` after the point, halves away from zero. The range is that of
/// [`FloatDomain`], which reports what is outside.
fn round(x: &Rational, digits: i64) -> Option<Rational> {
    if !(-15..=15).contains(&digits) {
        return None;
    }
    let power = Rational::from(10_i64.pow(digits.unsigned_abs() as u32));
    let scale = if digits < 0 { power.recip()? } else { power };
    let half = Rational::new(1.into(), 2.into())?;
    let rounded = Rational::from((&(&x.abs() * &scale) + &half).floor()).checked_div(&scale)?;
    Some(if x.is_negative() { -&rounded } else { rounded })
}

/// `n` if `x` is `10^n`.
fn exponent_of_ten(x: &Rational) -> Option<i64> {
    let (power, sign) = match x.to_integer() {
        Some(numerator) => (numerator, 1),
        None => (x.denominator(), -1),
    };
    // 10^n has ⌊n·log₂10⌋ + 1 bits, from which rounding up recovers n.
    let exponent = (power.bits().saturating_sub(1) as f64 * std::f64::consts::LOG10_2).ceil();
    let candidate = Rational::from(Integer::from(10).pow(exponent as u32));
    let candidate = if sign < 0 {
        candidate.recip()?
    } else {
        candidate
    };
    (candidate == *x).then_some(sign * exponent as i64)
}

/// An angle known exactly in degrees, reduced to within half a turn of zero.
fn reduced_degrees(x: &Number, angle: AngleUnit) -> Option<Rational> {
    let degrees = match (angle, x) {
        (AngleUnit::Deg, Exact(x)) => x.clone(),
        (AngleUnit::Rad, Exact(zero)) if zero.is_zero() => zero.clone(),
        (AngleUnit::Rad, Pi(factor)) => factor * &180.into(),
        _ => return None,
    };
    let turns = &degrees.checked_div(&360.into())? + &Rational::new(1.into(), 2.into())?;
    Some(&degrees - &(&Rational::from(turns.floor()) * &360.into()))
}

/// By Niven's theorem and its corollary for the tangent, the only rational values
/// at rational degrees are 0, ±1/2 and ±1, all of them at multiples of 15°. The
/// floats get those right, so they serve as the table.
fn trigonometric(function: Function, degrees: &Rational) -> Result<Number, CalcError> {
    let value = FloatDomain::call(function, &[degrees.to_f64()], AngleUnit::Deg)?;
    let listed = degrees
        .to_integer()
        .is_some_and(|d| d.div_exact(&15.into()).is_some());
    let halves = 2.0 * value;
    if listed && halves.fract() == 0.0 {
        let exact = Rational::new((halves as i64).into(), 2.into());
        return Ok(exact.map_or(Float(value), Exact));
    }
    Ok(Float(value))
}

/// The angles of the values above. They are whole degrees, which the floats miss
/// by less than a rounding.
fn inverse_trigonometric(function: Function, x: &Number, angle: AngleUnit) -> Option<Number> {
    let Exact(x) = x else { return None };
    let halves = (x + x).to_integer()?.to_i64()?;
    let listed = match function {
        Function::Atan => [-2, 0, 2].contains(&halves),
        _ => (-2..=2).contains(&halves),
    };
    if !listed {
        return None;
    }
    let degrees = FloatDomain::call(function, &[x.to_f64()], AngleUnit::Deg).ok()?;
    let degrees = Rational::from(degrees.round() as i64);
    Some(match angle {
        AngleUnit::Deg => Exact(degrees),
        AngleUnit::Rad => Number::multiple_of_pi(degrees.checked_div(&180.into())?),
    })
}
