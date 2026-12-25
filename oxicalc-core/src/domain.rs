//! Numeric domains: the parser and evaluator work in any [`Domain`]. This is the
//! float one; the exact and the complex one are in [`crate::exact`].

use std::cmp::Ordering;

use crate::calculus::{self, Calculus, Operation};
use crate::error::CalcError;
use crate::eval::Scope;
use crate::function::Function;
use crate::parser::{BinaryOp, UnaryOp};

/// Unit of trigonometric arguments and inverse-trigonometric results.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleUnit {
    Deg,
    Rad,
}

/// A numeric domain the engine can compute in.
pub trait Domain {
    /// What expression trees hold: a [`Self::Value`] that does not depend on a variable.
    type Constant: Clone;
    type Value: Clone;

    /// Parse a numeric literal in the shape the tokenizer produces.
    fn literal(text: &str) -> Option<Self::Constant>;

    /// π, or `None` if the domain cannot represent it.
    fn pi() -> Option<Self::Constant>;

    /// Euler's number, or `None` if the domain cannot represent it.
    fn e() -> Option<Self::Constant>;

    /// The imaginary unit. In a domain without one, `i` is a variable like any other.
    fn imaginary_unit() -> Option<Self::Constant> {
        None
    }

    fn constant(constant: &Self::Constant) -> Self::Value;

    fn integer(value: i32) -> Self::Value;

    /// How `x` compares with 0; [`CalcError::NonReal`] if it is no real number.
    fn sign(x: &Self::Value) -> Result<Ordering, CalcError>;

    fn unary(op: UnaryOp, x: &Self::Value) -> Result<Self::Value, CalcError>;

    fn binary(op: BinaryOp, a: &Self::Value, b: &Self::Value) -> Result<Self::Value, CalcError>;

    /// Apply `function`. The domain owns the angle conversion because only it
    /// knows how to reduce an angle without losing precision.
    fn call(
        function: Function,
        args: &[Self::Value],
        angle: AngleUnit,
    ) -> Result<Self::Value, CalcError>;

    /// A derivative or an integral. They get the expression and not its value.
    fn calculus(
        calculus: &Calculus<Self::Constant>,
        scope: &Scope<Self::Value>,
    ) -> Result<Self::Value, CalcError>;
}

/// The `f64` backend. Overflow yields ±inf and non-real results yield NaN;
/// callers decide how to present them.
pub struct FloatDomain;

impl Domain for FloatDomain {
    type Constant = f64;
    type Value = f64;

    fn literal(text: &str) -> Option<f64> {
        text.parse().ok()
    }

    fn pi() -> Option<f64> {
        Some(std::f64::consts::PI)
    }

    fn e() -> Option<f64> {
        Some(std::f64::consts::E)
    }

    fn constant(constant: &f64) -> f64 {
        *constant
    }

    fn integer(value: i32) -> f64 {
        value.into()
    }

    fn sign(x: &f64) -> Result<Ordering, CalcError> {
        x.partial_cmp(&0.0).ok_or(CalcError::NonReal)
    }

    #[inline]
    fn unary(op: UnaryOp, x: &f64) -> Result<f64, CalcError> {
        match op {
            UnaryOp::Neg => Ok(-x),
            UnaryOp::Percent => Ok(x / 100.0),
            UnaryOp::Factorial => factorial(*x),
        }
    }

    #[inline]
    fn binary(op: BinaryOp, a: &f64, b: &f64) -> Result<f64, CalcError> {
        let (a, b) = (*a, *b);
        match op {
            BinaryOp::Add => Ok(a + b),
            BinaryOp::Sub => Ok(a - b),
            BinaryOp::Mul => Ok(a * b),
            BinaryOp::Div if b == 0.0 => Err(CalcError::DivideByZero),
            BinaryOp::Div => Ok(a / b),
            BinaryOp::Pow if a == 0.0 && b < 0.0 => Err(CalcError::DivideByZero),
            // `powf` calls x^0 and 1^x 1, even where x is no real number.
            BinaryOp::Pow if a.is_nan() || b.is_nan() => Ok(f64::NAN),
            BinaryOp::Pow => Ok(a.powf(b)),
            BinaryOp::Permutations => permutations(a, b),
            BinaryOp::Combinations => combinations(a, b),
        }
    }

    #[inline]
    fn call(function: Function, args: &[f64], angle: AngleUnit) -> Result<f64, CalcError> {
        function.check_arity(args.len())?;
        let x = args[0];
        let from_radians = |result: f64| match angle {
            AngleUnit::Rad => result,
            AngleUnit::Deg => result.to_degrees(),
        };
        let within = |in_domain: bool, f: fn(f64) -> f64| {
            if in_domain {
                Ok(f(x))
            } else {
                Err(CalcError::DomainError)
            }
        };
        match function {
            Function::Sin => Ok(match angle {
                AngleUnit::Rad => x.sin(),
                AngleUnit::Deg => sin_degrees(x),
            }),
            Function::Cos => Ok(match angle {
                AngleUnit::Rad => x.cos(),
                AngleUnit::Deg => cos_degrees(x),
            }),
            Function::Tan => match angle {
                AngleUnit::Rad => Ok(x.tan()),
                AngleUnit::Deg => tan_degrees(x),
            },
            Function::Asin => within(x.abs() <= 1.0, f64::asin).map(from_radians),
            Function::Acos => within(x.abs() <= 1.0, f64::acos).map(from_radians),
            Function::Atan => Ok(from_radians(x.atan())),
            Function::Ln => within(x > 0.0, f64::ln),
            Function::Log => within(x > 0.0, f64::log10),
            Function::Exp => Ok(x.exp()),
            Function::Sqrt => Ok(x.sqrt()),
            Function::Abs => Ok(x.abs()),
            Function::Int => Ok(x.floor()),
            Function::Round => round_to(x, args.get(1).copied().unwrap_or(0.0)),
            // `f64::min` and `f64::max` would drop a missing value and return the other.
            Function::Min | Function::Max if x.is_nan() || args[1].is_nan() => Ok(f64::NAN),
            Function::Min => Ok(x.min(args[1])),
            Function::Max => Ok(x.max(args[1])),
            Function::NthRoot => nth_root(x, args[1]),
            Function::Conj | Function::Real => Ok(x),
            // Keeps the NaN of a missing real result.
            Function::Imag => Ok(if x.is_nan() { x } else { 0.0 }),
            Function::Arg if x < 0.0 => Ok(from_radians(std::f64::consts::PI)),
            Function::Arg => Ok(if x.is_nan() { x } else { 0.0 }),
        }
    }

    #[inline(never)]
    fn calculus(calculus: &Calculus<f64>, scope: &Scope<f64>) -> Result<f64, CalcError> {
        match &calculus.operation {
            Operation::Derivative { order, at } => {
                let at = at.eval::<Self>(scope)?;
                calculus::derivative::<Self>(&calculus.function, *order, at, scope)
            }
            Operation::Integral { from, to } => {
                let (from, to) = (from.eval::<Self>(scope)?, to.eval::<Self>(scope)?);
                calculus::integral(&calculus.function, from, to, scope)
            }
        }
    }
}

/// Split an angle in degrees into a quadrant (0–3) and a remainder in
/// [−45, 45]. Every step is exact in `f64`, unlike converting to radians
/// first, so `cos(90)` is 0 and huge angles keep their precision.
fn reduce_degrees(x: f64) -> (i32, f64) {
    let turn = x % 360.0;
    let quadrant = (turn / 90.0).round();
    ((quadrant as i32).rem_euclid(4), turn - quadrant * 90.0)
}

fn sin_degrees(x: f64) -> f64 {
    let (quadrant, rest) = reduce_degrees(x);
    match quadrant {
        0 => sin_small_degrees(rest),
        1 => rest.to_radians().cos(),
        2 => -sin_small_degrees(rest),
        _ => -rest.to_radians().cos(),
    }
}

fn cos_degrees(x: f64) -> f64 {
    let (quadrant, rest) = reduce_degrees(x);
    match quadrant {
        0 => rest.to_radians().cos(),
        1 => -sin_small_degrees(rest),
        2 => -rest.to_radians().cos(),
        _ => sin_small_degrees(rest),
    }
}

fn tan_degrees(x: f64) -> Result<f64, CalcError> {
    let (quadrant, rest) = reduce_degrees(x);
    // 45° is the only non-zero angle in range with a rational tangent.
    let tangent = if rest.abs() == 45.0 {
        rest.signum()
    } else {
        rest.to_radians().tan()
    };
    if quadrant % 2 == 0 {
        Ok(tangent)
    } else if tangent == 0.0 {
        Err(CalcError::DomainError)
    } else {
        Ok(-1.0 / tangent)
    }
}

/// Sine for |x| ≤ 45°. 30° is the only non-zero angle in range with a
/// rational sine, and its radian form is one ulp short of it.
fn sin_small_degrees(x: f64) -> f64 {
    if x.abs() == 30.0 {
        0.5_f64.copysign(x)
    } else {
        x.to_radians().sin()
    }
}

fn is_count(x: f64) -> bool {
    x >= 0.0 && x.fract() == 0.0
}

/// Product with a running error term, which keeps 170! correctly rounded.
/// Stops at overflow, so huge ranges terminate after a few factors.
fn product(factors: impl Iterator<Item = f64>) -> f64 {
    let (mut high, mut low) = (1.0_f64, 0.0);
    for factor in factors {
        let next = high * factor;
        if next.is_infinite() {
            return next;
        }
        low = low * factor + high.mul_add(factor, -next);
        high = next;
    }
    high + low
}

fn factorial(n: f64) -> Result<f64, CalcError> {
    if !is_count(n) {
        return Err(CalcError::DomainError);
    }
    Ok(product((2..=n as u64).map(|k| k as f64)))
}

fn permutations(n: f64, r: f64) -> Result<f64, CalcError> {
    if !is_count(n) || !is_count(r) {
        return Err(CalcError::DomainError);
    }
    if n < r {
        return Ok(0.0);
    }
    Ok(product((0..r as u64).map(|k| n - k as f64)))
}

fn combinations(n: f64, r: f64) -> Result<f64, CalcError> {
    if !is_count(n) || !is_count(r) {
        return Err(CalcError::DomainError);
    }
    if n < r {
        return Ok(0.0);
    }
    // C(n, r) = C(n, n−r). Using the smaller side bounds the loop: any side
    // large enough to stall it overflows within a few steps instead.
    let k = r.min(n - r);
    let mut result = 1.0_f64;
    let mut i = 1.0;
    while i <= k && result.is_finite() {
        let factor = n - k + i;
        let scaled = result * factor;
        // Every partial result is an integer, so rounding removes the error
        // of the division. The second form avoids overflowing midway when
        // the result itself still fits.
        result = if scaled.is_finite() {
            (scaled / i).round()
        } else {
            result * (factor / i)
        };
        i += 1.0;
    }
    Ok(result)
}

/// The `index`-th root of `x`. Odd indices have a real root for negative `x`;
/// other negative radicands yield NaN.
fn nth_root(index: f64, x: f64) -> Result<f64, CalcError> {
    if index == 0.0 {
        return Err(CalcError::DomainError);
    }
    if index.is_nan() || x.is_nan() {
        return Ok(f64::NAN);
    }
    if x == 0.0 && index < 0.0 {
        return Err(CalcError::DivideByZero);
    }
    if x < 0.0 && (index % 2.0).abs() != 1.0 {
        return Ok(f64::NAN);
    }
    let magnitude = x.abs();
    let root = magnitude.powf(index.recip());
    // 1/index is inexact, which leaves ∛64 at 3.9999999999999996; one Newton
    // step recovers it. The step is skipped where root^index over/underflows.
    let correction = root * (magnitude / root.powf(index) - 1.0) / index;
    let refined = if correction.abs() < root * 1e-9 {
        root + correction
    } else {
        root
    };
    Ok(refined.copysign(x))
}

fn round_to(x: f64, digits: f64) -> Result<f64, CalcError> {
    if digits.fract() != 0.0 || !(-15.0..=15.0).contains(&digits) {
        return Err(CalcError::DomainError);
    }
    // Scaling by a positive power of ten keeps the scale exact.
    let scale = 10_f64.powi(digits.abs() as i32);
    if digits < 0.0 {
        return Ok((x / scale).round() * scale);
    }
    let scaled = x * scale;
    // Past 2^53 there are no digits left to round, and scaling can overflow.
    Ok(if scaled.abs() < 9_007_199_254_740_992.0 {
        scaled.round() / scale
    } else {
        x
    })
}
