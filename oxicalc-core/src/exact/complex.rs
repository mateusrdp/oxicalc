//! Complex numbers and the domain that calculates with them.
//!
//! Both parts are real [`Number`]s, each exact as long as it can be. Real numbers
//! are left to [`ExactDomain`]; what is here starts where it has no answer.
//! Functions of several values give the principal one, with the branch cuts of
//! Mathematica, mpmath and the DLMF.

use std::cmp::Ordering;
use std::f64::consts::{E, LN_10};
use std::fmt;

use super::Number::{self, Exact, Float, Pi, Root};
use super::rational::Rational;
use super::{ExactDomain, compare, real_calculus};
use crate::calculus::Calculus;
use crate::domain::{AngleUnit, Domain};
use crate::error::CalcError;
use crate::eval::Scope;
use crate::function::Function;
use crate::parser::{BinaryOp, UnaryOp};

const ZERO: Number = Exact(Rational::ZERO);
const ONE: Number = Exact(Rational::ONE);

type Result<T = Number> = std::result::Result<T, CalcError>;

/// A number that is not real. Made by [`Number::complex`], so both parts are real and
/// finite, and the imaginary one is not zero.
#[derive(Debug, Clone, PartialEq)]
pub struct Complex {
    real: Number,
    imaginary: Number,
}

impl Complex {
    pub fn real(&self) -> &Number {
        &self.real
    }

    pub fn imaginary(&self) -> &Number {
        &self.imaginary
    }
}

impl Number {
    /// `real + imaginary · i` for two real numbers. Without an imaginary part that is
    /// real, and with a part beyond all bounds an overflow like any other.
    pub fn complex(real: Self, imaginary: Self) -> Self {
        if !real.is_finite() || !imaginary.is_finite() {
            return Float(f64::INFINITY);
        }
        if is_zero(&imaginary) {
            return real;
        }
        Self::Complex(Box::new(Complex { real, imaginary }))
    }
}

/// The complex backend. Real calculations give what [`ExactDomain`] gives, except where
/// that is no real number.
pub struct ComplexDomain;

impl Domain for ComplexDomain {
    type Constant = Number;
    type Value = Number;

    fn literal(text: &str) -> Option<Number> {
        ExactDomain::literal(text)
    }

    fn pi() -> Option<Number> {
        ExactDomain::pi()
    }

    fn e() -> Option<Number> {
        ExactDomain::e()
    }

    fn imaginary_unit() -> Option<Number> {
        Some(Number::complex(ZERO, ONE))
    }

    fn constant(constant: &Number) -> Number {
        constant.clone()
    }

    fn integer(value: i32) -> Number {
        ExactDomain::integer(value)
    }

    fn sign(x: &Number) -> Result<Ordering> {
        ExactDomain::sign(x)
    }

    fn unary(op: UnaryOp, x: &Number) -> Result {
        let Number::Complex(z) = x else {
            return ExactDomain::unary(op, x);
        };
        if op == UnaryOp::Factorial {
            return Err(CalcError::DomainError);
        }
        let part = |part| ExactDomain::unary(op, part);
        Ok(Number::complex(part(&z.real)?, part(&z.imaginary)?))
    }

    fn binary(op: BinaryOp, a: &Number, b: &Number) -> Result {
        let is_real = !matches!(a, Number::Complex(_)) && !matches!(b, Number::Complex(_));
        if is_real && !(op == BinaryOp::Pow && is_negative(a) && whole(b).is_none()) {
            return ExactDomain::binary(op, a, b);
        }
        let (z, w) = (parts(a), parts(b));
        match op {
            BinaryOp::Add => Ok(Number::complex(plus(z.0, w.0)?, plus(z.1, w.1)?)),
            BinaryOp::Sub => Ok(Number::complex(minus(z.0, w.0)?, minus(z.1, w.1)?)),
            BinaryOp::Mul => product(z, w),
            BinaryOp::Div => quotient(z, w),
            BinaryOp::Pow => power(a, b),
            BinaryOp::Permutations | BinaryOp::Combinations => Err(CalcError::DomainError),
        }
    }

    fn call(function: Function, args: &[Number], angle: AngleUnit) -> Result {
        function.check_arity(args.len())?;
        let has_complex = args.iter().any(|arg| matches!(arg, Number::Complex(_)));
        if !has_complex && !leaves_the_reals(function, args) {
            return ExactDomain::call(function, args, angle);
        }
        let z = parts(&args[0]);
        match function {
            Function::Sin | Function::Cos | Function::Tan => trigonometric(function, z, angle),
            Function::Asin | Function::Acos | Function::Atan => inverse(function, z, angle),
            Function::Exp => exponential(z),
            Function::Ln => Ok(Number::complex(
                log_of_modulus(z, Function::Ln)?,
                argument(z, AngleUnit::Rad)?,
            )),
            Function::Log => Ok(Number::complex(
                log_of_modulus(z, Function::Log)?,
                over(&argument(z, AngleUnit::Rad)?, &Float(LN_10))?,
            )),
            Function::Sqrt => square_root(z),
            Function::NthRoot => {
                let exponent = Self::binary(BinaryOp::Div, &ONE, &args[0]);
                // As for real numbers, where there is no zeroth root either.
                let exponent = exponent.map_err(|_| CalcError::DomainError)?;
                Self::binary(BinaryOp::Pow, &args[1], &exponent)
            }
            Function::Abs => modulus(z),
            Function::Conj => Ok(Number::complex(z.0.clone(), negated(z.1)?)),
            Function::Real => Ok(z.0.clone()),
            Function::Imag => Ok(z.1.clone()),
            Function::Arg => argument(z, angle),
            Function::Int | Function::Round | Function::Min | Function::Max => {
                Err(CalcError::DomainError)
            }
        }
    }

    /// Of real functions only: a complex value on the way is refused with `NonReal`.
    fn calculus(calculus: &Calculus<Number>, scope: &Scope<Number>) -> Result {
        real_calculus::<Self>(calculus, scope)
    }
}

/// Whether a function of real numbers has a value that is not real. The arguments tell
/// it more reliably than a failed attempt: floats round √(-1E-400) to 0.
fn leaves_the_reals(function: Function, args: &[Number]) -> bool {
    match (function, args) {
        (Function::Sqrt | Function::Ln | Function::Log, [x]) => is_negative(x),
        (Function::Asin | Function::Acos, [x]) => {
            x.is_finite() && (order(x, &ONE).is_gt() || order(x, &Exact((-1).into())).is_lt())
        }
        // An odd root of a negative number is real, and stays so.
        (Function::NthRoot, [index, x]) => {
            is_negative(x) && !is_zero(index) && whole(index).is_none_or(|n| n % 2 == 0)
        }
        _ => false,
    }
}

/// Real and imaginary part.
type Parts<'a> = (&'a Number, &'a Number);

fn parts(x: &Number) -> Parts<'_> {
    match x {
        Number::Complex(z) => (&z.real, &z.imaginary),
        x => (x, &ZERO),
    }
}

// Arithmetic with parts. An exact zero is nothing rather than a rounded number, so it
// must not make the other part a float: 1/2 + 0.7·i keeps its 1/2.

fn is_nothing(x: &Number) -> bool {
    matches!(x, Exact(x) if x.is_zero())
}

fn plus(a: &Number, b: &Number) -> Result {
    match (is_nothing(a), is_nothing(b)) {
        (true, _) => Ok(b.clone()),
        (_, true) => Ok(a.clone()),
        _ => ExactDomain::binary(BinaryOp::Add, a, b),
    }
}

fn minus(a: &Number, b: &Number) -> Result {
    if is_nothing(b) {
        return Ok(a.clone());
    }
    if is_nothing(a) {
        return negated(b);
    }
    ExactDomain::binary(BinaryOp::Sub, a, b)
}

fn times(a: &Number, b: &Number) -> Result {
    if is_nothing(a) || is_nothing(b) {
        return Ok(ZERO);
    }
    ExactDomain::binary(BinaryOp::Mul, a, b)
}

fn over(a: &Number, b: &Number) -> Result {
    if is_nothing(a) && !is_zero(b) {
        return Ok(ZERO);
    }
    ExactDomain::binary(BinaryOp::Div, a, b)
}

fn negated(x: &Number) -> Result {
    ExactDomain::unary(UnaryOp::Neg, x)
}

/// A function of a real number, in radians if it has an angle.
fn real(function: Function, x: &Number) -> Result {
    ExactDomain::call(function, std::slice::from_ref(x), AngleUnit::Rad)
}

fn is_zero(x: &Number) -> bool {
    is_nothing(x) || matches!(x, Float(0.0))
}

/// The order of two real numbers.
fn order(a: &Number, b: &Number) -> Ordering {
    let floats = || a.to_f64().total_cmp(&b.to_f64());
    compare(a, b).unwrap_or_else(floats)
}

/// Whether `x` is a real number below zero, and not an overflow.
fn is_negative(x: &Number) -> bool {
    match x {
        Exact(x) | Pi(x) => x.is_negative(),
        Root(x) => x.sign().is_lt(),
        Float(x) => *x < 0.0 && x.is_finite(),
        Number::Complex(_) => false,
    }
}

/// The value as a whole number, if it is one of a sensible size.
fn whole(x: &Number) -> Option<i64> {
    match x {
        Exact(x) => x.to_integer()?.to_i64(),
        // Above 2^53 floats skip whole numbers.
        Float(x) if x.fract() == 0.0 && x.abs() < 9_007_199_254_740_992.0 => Some(*x as i64),
        _ => None,
    }
}

fn product(z: Parts, w: Parts) -> Result {
    Ok(Number::complex(
        minus(&times(z.0, w.0)?, &times(z.1, w.1)?)?,
        plus(&times(z.0, w.1)?, &times(z.1, w.0)?)?,
    ))
}

/// Squares of fractions need no reducing, and `^` sees in advance which ones become too
/// long, so this is much faster than a product.
fn squared(part: &Number) -> Result {
    ExactDomain::binary(BinaryOp::Pow, part, &Exact(2.into()))
}

fn sum_of_squares(z: Parts) -> Result {
    plus(&squared(z.0)?, &squared(z.1)?)
}

/// `(a+bi)² = a²−b² + 2ab·i`.
fn square(z: Parts) -> Result {
    Ok(Number::complex(
        minus(&squared(z.0)?, &squared(z.1)?)?,
        times(&Exact(2.into()), &times(z.0, z.1)?)?,
    ))
}

/// Smith's method: dividing by the larger part of `w` first keeps floats from
/// overflowing on the way, and exact numbers small.
fn quotient(z: Parts, w: Parts) -> Result {
    if is_nothing(w.1) {
        return Ok(Number::complex(over(z.0, w.0)?, over(z.1, w.0)?));
    }
    if is_zero(w.0) || w.0.to_f64().abs() < w.1.to_f64().abs() {
        // z/w = (z/i)/(w/i), which exchanges the parts.
        return quotient_by_real_part((z.1, &negated(z.0)?), (w.1, &negated(w.0)?));
    }
    quotient_by_real_part(z, w)
}

fn quotient_by_real_part(z: Parts, w: Parts) -> Result {
    let ratio = over(w.1, w.0)?;
    let divisor = plus(w.0, &times(w.1, &ratio)?)?;
    let real = plus(z.0, &times(z.1, &ratio)?)?;
    let imaginary = minus(z.1, &times(z.0, &ratio)?)?;
    Ok(Number::complex(
        over(&real, &divisor)?,
        over(&imaginary, &divisor)?,
    ))
}

/// `base^exponent`, at least one of which is complex, or the base negative and the
/// exponent not whole.
fn power(base: &Number, exponent: &Number) -> Result {
    if let Some(n) = whole(exponent) {
        return whole_power(base, n);
    }
    let (c, d) = parts(exponent);
    // Halves are common, and square roots can be exact where the angle is not.
    if let Some(n) = whole(&times(c, &Exact(2.into()))?)
        && is_nothing(d)
    {
        return whole_power(&square_root(parts(base))?, n);
    }
    // The number e is known as a float only. Taken as that, e^(iπ) would miss -1.
    if matches!(base, Float(E)) {
        return exponential((c, d));
    }
    if is_zero(base) {
        return match order(c, &ZERO) {
            Ordering::Greater => Ok(ZERO),
            Ordering::Equal => Err(CalcError::DomainError),
            Ordering::Less => Err(CalcError::DivideByZero),
        };
    }
    // (r·e^(iθ))^(c+di) = r^c·e^(-dθ) · e^(i(cθ + d·ln r))
    let z = parts(base);
    let theta = argument(z, AngleUnit::Rad)?;
    if is_nothing(d) {
        let size = ExactDomain::binary(BinaryOp::Pow, &modulus(z)?, c)?;
        return polar(&size, &times(c, &theta)?);
    }
    let ln = log_of_modulus(z, Function::Ln)?;
    let size = minus(&times(c, &ln)?, &times(d, &theta)?)?;
    let angle = plus(&times(c, &theta)?, &times(d, &ln)?)?;
    polar(&real(Function::Exp, &size)?, &angle)
}

/// Repeated squaring. Unlike the polar form it stays exact, and gives a real result
/// where there is one.
fn whole_power(base: &Number, exponent: i64) -> Result {
    let times = exponent.unsigned_abs();
    let mut power = ONE;
    for bit in (0..u64::BITS - times.leading_zeros()).rev() {
        power = square(parts(&power))?;
        if times >> bit & 1 == 1 {
            power = product(parts(&power), parts(base))?;
        }
    }
    if exponent < 0 {
        quotient(parts(&ONE), parts(&power))
    } else {
        Ok(power)
    }
}

/// `size · e^(i·angle)`, in radians.
fn polar(size: &Number, angle: &Number) -> Result {
    Ok(Number::complex(
        times(size, &real(Function::Cos, angle)?)?,
        times(size, &real(Function::Sin, angle)?)?,
    ))
}

fn exponential(z: Parts) -> Result {
    polar(&real(Function::Exp, z.0)?, z.1)
}

/// Exact if the square root of the sum of squares is. Otherwise `hypot` avoids the
/// squares, which could overflow.
fn modulus(z: Parts) -> Result {
    for (part, other) in [z, (z.1, z.0)] {
        if is_nothing(other) {
            return real(Function::Abs, part);
        }
    }
    let squares = sum_of_squares(z)?;
    if !matches!(squares, Float(_)) {
        let root = real(Function::Sqrt, &squares)?;
        if !matches!(root, Float(_)) {
            return Ok(root);
        }
    }
    Ok(Float(z.0.to_f64().hypot(z.1.to_f64())))
}

/// The angle in (−π, π]; 0 for zero.
fn argument(z: Parts, angle: AngleUnit) -> Result {
    if is_zero(z.1) {
        return ExactDomain::call(Function::Arg, std::slice::from_ref(z.0), angle);
    }
    let half_turn = ExactDomain::call(Function::Arg, &[Exact((-1).into())], angle)?;
    let half_turn = if is_negative(z.1) {
        negated(&half_turn)?
    } else {
        half_turn
    };
    if is_zero(z.0) {
        return over(&half_turn, &Exact(2.into()));
    }
    let slope = over(z.1, z.0)?;
    if matches!(slope, Float(_)) {
        let radians = z.1.to_f64().atan2(z.0.to_f64());
        return Ok(Float(in_unit(radians, angle)));
    }
    let nearest = ExactDomain::call(Function::Atan, &[slope], angle)?;
    if is_negative(z.0) {
        plus(&nearest, &half_turn)
    } else {
        Ok(nearest)
    }
}

/// `ln` or `log` of |z|.
fn log_of_modulus(z: Parts, function: Function) -> Result {
    let size = modulus(z)?;
    if !matches!(size, Float(size) if (0.5..2.0).contains(&size)) {
        return real(function, &size);
    }
    // Close to 1, rounding |z| would lose the digits of its logarithm:
    // ln|z| = ln(1 + (|z|² − 1)) / 2.
    let squares = sum_of_squares(z)?;
    let excess = if matches!(squares, Float(_)) {
        let (x, y) = (z.0.to_f64().abs(), z.1.to_f64().abs());
        let (large, small) = (x.max(y), x.min(y));
        (large - 1.0) * (large + 1.0) + small * small
    } else {
        minus(&squares, &ONE)?.to_f64()
    };
    let ln = excess.ln_1p() / 2.0;
    Ok(Float(if function == Function::Log {
        ln / LN_10
    } else {
        ln
    }))
}

/// The root with a real part that is not negative; on the imaginary axis, the upper one.
fn square_root(z: Parts) -> Result {
    let distance = real(Function::Abs, z.0)?;
    let half = over(&plus(&modulus(z)?, &distance)?, &Exact(2.into()))?;
    // The larger part, where nothing cancels, gives the other one.
    let large = real(Function::Sqrt, &half)?;
    let small = over(z.1, &times(&large, &Exact(2.into()))?)?;
    Ok(if !is_negative(z.0) {
        Number::complex(large, small)
    } else if is_negative(z.1) {
        Number::complex(negated(&small)?, negated(&large)?)
    } else {
        Number::complex(small, large)
    })
}

fn in_unit(radians: f64, angle: AngleUnit) -> f64 {
    match angle {
        AngleUnit::Rad => radians,
        AngleUnit::Deg => radians.to_degrees(),
    }
}

/// The unit applies to both parts, so that a sine and its inverse undo each other.
fn trigonometric(function: Function, z: Parts, angle: AngleUnit) -> Result {
    let of_real = |function| ExactDomain::call(function, std::slice::from_ref(z.0), angle);
    let (sin, cos) = (of_real(Function::Sin)?, of_real(Function::Cos)?);
    let y = match angle {
        AngleUnit::Rad => z.1.to_f64(),
        AngleUnit::Deg => z.1.to_f64().to_radians(),
    };
    let (real, imaginary) = match function {
        Function::Sin => (
            times(&sin, &Float(y.cosh()))?,
            times(&cos, &Float(y.sinh()))?,
        ),
        Function::Cos => (
            times(&cos, &Float(y.cosh()))?,
            times(&sin, &Float(-y.sinh()))?,
        ),
        _ => {
            // (sin x·cos x + i·sinh y·cosh y) / (cos²x + sinh²y), divided by cosh²y,
            // which could overflow.
            let (scale, tanh) = (y.cosh().powi(-2), y.tanh());
            let divisor = cos.to_f64().powi(2) * scale + tanh * tanh;
            (
                times(&times(&sin, &cos)?, &Float(scale / divisor))?,
                Float(tanh / divisor),
            )
        }
    };
    Ok(Number::complex(real, imaginary))
}

/// Kahan's formulas ("Branch Cuts for Complex Elementary Functions", 1987), which keep
/// their digits near the branch points, where those with logarithms cancel.
fn inverse(function: Function, z: Parts, angle: AngleUnit) -> Result {
    let (x, y) = (z.0.to_f64(), z.1.to_f64());
    // 0 − y and not −y: on a cut, a negative zero would lead to its other side.
    let below = || float_square_root(1.0 - x, 0.0 - y);
    let above = || float_square_root(1.0 + x, y);
    // The imaginary part of conj(a)·b.
    let cross = |a: (f64, f64), b: (f64, f64)| a.0 * b.1 - a.1 * b.0;
    let (real, imaginary) = match function {
        Function::Asin => {
            let (below, above) = (below(), above());
            let real_part = below.0 * above.0 - below.1 * above.1;
            (x.atan2(real_part), cross(below, above).asinh())
        }
        Function::Acos => {
            let (below, above) = (below(), above());
            (2.0 * below.0.atan2(above.0), cross(above, below).asinh())
        }
        _ => {
            if x == 0.0 && y.abs() == 1.0 {
                return Err(CalcError::DomainError);
            }
            let real = (x.atan2(1.0 - y) - (0.0 - x).atan2(1.0 + y)) / 2.0;
            let distance = x * x + (1.0 - y.abs()).powi(2);
            let imaginary = (4.0 * y.abs() / distance).ln_1p() / 4.0;
            (real, imaginary.copysign(y))
        }
    };
    let part = |radians| Float(in_unit(radians, angle));
    Ok(Number::complex(part(real), part(imaginary)))
}

/// [`square_root`] of floats, whose exact counterpart would gain nothing here.
fn float_square_root(x: f64, y: f64) -> (f64, f64) {
    let large = ((x.hypot(y) + x.abs()) / 2.0).sqrt();
    if large == 0.0 {
        return (0.0, 0.0);
    }
    let small = y / (2.0 * large);
    if x >= 0.0 {
        (large, small)
    } else if y < 0.0 {
        (-small, -large)
    } else {
        (small, large)
    }
}

/// A real number times i, as it is written by hand: `3i/4`, `(1+√5)i/2`, `-i`.
pub struct Imaginary<'a>(pub &'a Number);

impl fmt::Display for Imaginary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (numerator, denominator) = match self.0 {
            Exact(x) | Pi(x) => {
                let pi = if matches!(self.0, Pi(_)) { "π" } else { "" };
                let numerator = x.numerator();
                if !numerator.abs().is_one() {
                    write!(f, "{numerator}{pi}")?;
                } else if numerator.is_negative() {
                    write!(f, "-{pi}")?;
                } else {
                    f.write_str(pi)?;
                }
                return match x.denominator() {
                    one if one.is_one() => f.write_str("i"),
                    denominator => write!(f, "i/{denominator}"),
                };
            }
            Root(x) => (x.numerator(), x.denominator()),
            other => return write!(f, "{}i", Part(other)),
        };
        if numerator.terms().len() > 1 {
            write!(f, "({numerator})i")?;
        } else {
            write!(f, "{numerator}i")?;
        }
        if denominator.is_one() {
            Ok(())
        } else {
            write!(f, "/{denominator}")
        }
    }
}

/// One part as text. Floats always get a point or an exponent, which is how
/// [`Number::from_str`] tells them from exact numbers.
struct Part<'a>(&'a Number);

impl fmt::Display for Part<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Float(x) => write!(f, "{x:?}"),
            x => x.fmt(f),
        }
    }
}

/// `3+4i`, `1/2-√3i/2`, `-2i`.
impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let imaginary = Imaginary(&self.imaginary).to_string();
        if !is_nothing(&self.real) {
            Part(&self.real).fmt(f)?;
            if !imaginary.starts_with('-') {
                f.write_str("+")?;
            }
        }
        f.write_str(&imaginary)
    }
}
