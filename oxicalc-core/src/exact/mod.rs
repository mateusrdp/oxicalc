//! The exact domain: rational numbers of any size, sums of their square roots, and
//! rational multiples of π. Whatever is none of these falls back to `f64`, computed by
//! [`FloatDomain`]. The complex domain on top of it is in [`complex`].

mod complex;
mod enclosure;
mod integer;
mod natural;
mod rational;
mod surd;
mod trigonometry;
mod written;

use std::borrow::Cow;
use std::cmp::Ordering;
use std::fmt;

pub use complex::{Complex, ComplexDomain, Imaginary};
pub use integer::Integer;
pub use rational::Rational;
pub use surd::{Surd, Term};

use crate::calculus::{self, Calculus, Operation};
use crate::domain::{AngleUnit, Domain, FloatDomain};
use crate::error::CalcError;
use crate::eval::Scope;
use crate::function::Function;
use crate::parser::{BinaryOp, UnaryOp};
use Number::{Exact, Float, Pi, Root};
use enclosure::{enclose_pi, scaled, settle};

/// Largest numerator or denominator kept exact, in bits: about 3000 digits, so
/// 1000! fits. It bounds the time an operation can take; beyond it, results are
/// floats.
pub const MAX_BITS: usize = 10_000;

/// Largest coefficient or denominator of a number with roots, in bits: about 300
/// digits. Such numbers take many operations on their parts for each of their own.
pub const MAX_ROOT_BITS: usize = 1_000;

/// Largest number under a root, in bits.
const MAX_RADICAND_BITS: usize = 64;

/// Most terms of a number with roots. Two different roots, their product and a
/// rational part are four, so calculating with any two roots never exceeds it. The
/// tangents of the multiples of 7.5° need as many.
pub const MAX_TERMS: usize = 4;

/// A value, exact where possible.
#[derive(Debug, Clone, PartialEq)]
pub enum Number {
    Exact(Rational),
    /// Irrational. Boxed to keep values small for the recursive evaluator.
    Root(Box<Surd>),
    /// A multiple of π; never zero.
    Pi(Rational),
    Float(f64),
    /// Not real. Boxed like `Root`, and only the [`ComplexDomain`] makes and takes it.
    Complex(Box<Complex>),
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

    /// The nearest `f64`; infinite beyond its range, and NaN if the number is not real.
    pub fn to_f64(&self) -> f64 {
        match self {
            Self::Exact(value) => value.to_f64(),
            Self::Root(value) => value.to_f64(),
            Self::Pi(factor) => factor.to_f64() * std::f64::consts::PI,
            Self::Float(value) => *value,
            Self::Complex(_) => f64::NAN,
        }
    }

    /// Bits of all parts of an exact number together, which is what its length in
    /// writing follows; 0 for a float.
    pub fn bits(&self) -> usize {
        match self {
            Self::Exact(x) | Self::Pi(x) => x.numerator().bits() + x.denominator().bits(),
            Self::Root(x) => {
                let terms = x.terms().iter();
                let bits = terms.map(|term| term.coefficient.bits() + term.radicand.bits());
                bits.sum::<usize>() + x.denominator().bits()
            }
            Self::Float(_) => 0,
            Self::Complex(z) => z.real().bits() + z.imaginary().bits(),
        }
    }

    /// The binary logarithm of the magnitude, give or take 2, also where the number
    /// is beyond the range of `f64`. Meaningless for zero.
    pub fn log2(&self) -> i64 {
        let of = |x: &Rational| x.numerator().bits() as i64 - x.denominator().bits() as i64;
        match self {
            Self::Exact(value) => of(value),
            Self::Root(value) => value.log2(),
            Self::Pi(factor) => of(factor) + 1,
            Self::Float(value) => value.abs().log2() as i64,
            Self::Complex(z) => z.real().log2().max(z.imaginary().log2()),
        }
    }

    /// Whether this is a number at all, neither an overflow nor the NaN of a missing
    /// real result. An exact one is, even beyond the range of `f64`, and so is every
    /// complex one.
    pub fn is_finite(&self) -> bool {
        match self {
            Self::Float(value) => value.is_finite(),
            _ => true,
        }
    }
}

impl From<Surd> for Number {
    fn from(value: Surd) -> Self {
        match value.to_rational() {
            Some(value) => Self::bounded(value),
            None if value.is_within_limits() => Self::Root(Box::new(value)),
            None => Self::Float(value.to_f64()),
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

/// Text that evaluates back to the value: `2/3`, `(1+√5)/2`, `2π/3`, or a decimal.
impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let factor = match self {
            Self::Exact(value) => return value.fmt(f),
            Self::Root(value) => return value.fmt(f),
            Self::Float(value) => return value.fmt(f),
            Self::Complex(value) => return value.fmt(f),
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
    type Constant = Number;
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

    fn constant(constant: &Number) -> Number {
        constant.clone()
    }

    fn integer(value: i32) -> Number {
        Exact(i64::from(value).into())
    }

    fn sign(x: &Number) -> Result<Ordering, CalcError> {
        match x {
            Exact(x) | Pi(x) => Ok(x.cmp(&Rational::ZERO)),
            Root(x) => Ok(x.sign()),
            Float(x) => FloatDomain::sign(x),
            Number::Complex(_) => Err(CalcError::NonReal),
        }
    }

    fn unary(op: UnaryOp, x: &Number) -> Result<Number, CalcError> {
        match exact_unary(op, x) {
            Some(value) => Ok(value),
            None => FloatDomain::unary(op, &real(x)?).map(Number::Float),
        }
    }

    fn binary(op: BinaryOp, a: &Number, b: &Number) -> Result<Number, CalcError> {
        match exact_binary(op, a, b) {
            Some(value) => Ok(value),
            None => FloatDomain::binary(op, &real(a)?, &real(b)?).map(Number::Float),
        }
    }

    fn call(function: Function, args: &[Number], angle: AngleUnit) -> Result<Number, CalcError> {
        function.check_arity(args.len())?;
        let exact = match function {
            Function::Sin | Function::Cos | Function::Tan => {
                if let Some(degrees) = trigonometry::reduced_degrees(&args[0], angle) {
                    return trigonometry::of_degrees(function, &degrees);
                }
                None
            }
            Function::Asin | Function::Acos | Function::Atan => {
                trigonometry::inverse(function, &args[0], angle)
            }
            Function::Arg => argument(&args[0], angle),
            _ => exact_call(function, args),
        };
        if let Some(value) = exact {
            return Ok(value);
        }
        // No function takes more than two arguments, so none needs the heap.
        let result = match args {
            [x, y] => FloatDomain::call(function, &[real(x)?, real(y)?], angle),
            _ => FloatDomain::call(function, &[real(&args[0])?], angle),
        };
        result.map(Number::Float)
    }

    fn calculus(calculus: &Calculus<Number>, scope: &Scope<Number>) -> Result<Number, CalcError> {
        real_calculus::<Self>(calculus, scope)
    }
}

/// Derivatives and integrals of real functions. Only where they are taken, or from where
/// to where, is evaluated in `D`.
fn real_calculus<D: Domain<Constant = Number, Value = Number>>(
    calculus: &Calculus<Number>,
    scope: &Scope<Number>,
) -> Result<Number, CalcError> {
    match &calculus.operation {
        Operation::Derivative { order, at } => {
            let at = at.eval::<D>(scope)?;
            calculus::derivative::<ExactDomain>(&calculus.function, *order, at, scope)
        }
        // Thousands of values are only fit for floats.
        Operation::Integral { from, to } => {
            let from = real(&from.eval::<D>(scope)?)?;
            let to = real(&to.eval::<D>(scope)?)?;
            let mut function = calculus.function.clone();
            function.bind(scope.variables);
            let scope = scope.with_variables(&|_| None);
            calculus::integral(&function.try_map(&real)?, from, to, &scope).map(Float)
        }
    }
}

/// The nearest float to a real number, for where the result is not exact.
fn real(x: &Number) -> Result<f64, CalcError> {
    match x {
        Number::Complex(_) => Err(CalcError::NonReal),
        x => Ok(x.to_f64()),
    }
}

// The functions below return `None` where the result is not exact, or an error:
// both are then the floats' business.

fn exact_unary(op: UnaryOp, x: &Number) -> Option<Number> {
    Some(match (op, x) {
        (UnaryOp::Neg, Exact(x)) => Exact(-x),
        (UnaryOp::Neg, Root(x)) => Root(Box::new(-&**x)),
        (UnaryOp::Neg, Pi(factor)) => Pi(-factor),
        (UnaryOp::Percent, Exact(x)) => x.checked_div(&100.into())?.into(),
        (UnaryOp::Percent, Root(x)) => x.times(&Rational::new(1.into(), 100.into())?).into(),
        (UnaryOp::Percent, Pi(factor)) => Number::multiple_of_pi(factor.checked_div(&100.into())?),
        (UnaryOp::Factorial, Exact(x)) => product((2..=count(x)?.to_i64()?).map(Integer::from))?,
        (UnaryOp::Factorial, Root(_) | Pi(_)) | (_, Float(_) | Number::Complex(_)) => return None,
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
        (BinaryOp::Pow, Root(a), Exact(b)) => surd_power(a, b.to_integer()?.to_i64()?)?,
        (BinaryOp::Add, _, _) => (&*as_surd(a)? + &*as_surd(b)?).into(),
        (BinaryOp::Sub, _, _) => (&*as_surd(a)? - &*as_surd(b)?).into(),
        (BinaryOp::Mul, _, _) => (&*as_surd(a)? * &*as_surd(b)?).into(),
        (BinaryOp::Div, _, _) => as_surd(a)?.checked_div(&*as_surd(b)?)?.into(),
        _ => return None,
    })
}

/// `x`, unless it is a multiple of π or a float.
fn as_surd(x: &Number) -> Option<Cow<'_, Surd>> {
    match x {
        Exact(x) => Some(Cow::Owned(x.clone().into())),
        Root(x) => Some(Cow::Borrowed(x)),
        Pi(_) | Float(_) | Number::Complex(_) => None,
    }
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
        match nth_root(base, exponent.denominator())? {
            Exact(root) => root,
            Root(root) => return surd_power(&root, exponent.numerator().to_i64()?),
            _ => return None,
        }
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

/// Repeated squaring, which stops at the first power that is not exact. Every
/// squaring doubles the digits, so that is soon even for huge exponents.
fn surd_power(base: &Surd, exponent: i64) -> Option<Number> {
    let times = exponent.unsigned_abs();
    let mut power = Surd::from(Rational::ONE);
    for bit in (0..u64::BITS - times.leading_zeros()).rev() {
        power = &power * &power;
        if times >> bit & 1 == 1 {
            power = &power * base;
        }
        if matches!(Number::from(power.clone()), Float(_)) {
            return None;
        }
    }
    Some(if exponent < 0 {
        Surd::from(Rational::ONE).checked_div(&power)?.into()
    } else {
        power.into()
    })
}

/// The root of `x` that has its sign, if a rational number or a square root is.
fn nth_root(x: &Rational, index: &Integer) -> Option<Number> {
    let index = u32::try_from(index.to_i64()?).ok()?;
    if let Some(root) = x.exact_root(index) {
        return Some(Exact(root));
    }
    if !index.is_multiple_of(2) {
        return None;
    }
    Some(Surd::sqrt(&x.exact_root(index / 2)?)?.into())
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
        (Function::Abs, [Root(x)]) if x.sign().is_lt() => Root(Box::new(-&**x)),
        (Function::Abs, [Root(_)]) => args[0].clone(),
        (Function::Int, [x]) => Number::from(Rational::from(floor(x, &Rational::ONE)?)),
        (Function::Round, [x]) => round(x, 0)?.into(),
        (Function::Round, [x, Exact(digits)]) => round(x, digits.to_integer()?.to_i64()?)?.into(),
        (Function::Min | Function::Max, [a, b]) => {
            let a_is_chosen = compare(a, b)?.is_le() == (function == Function::Min);
            if a_is_chosen { a.clone() } else { b.clone() }
        }
        (Function::Sqrt, [Exact(x)]) => Surd::sqrt(x)?.into(),
        (Function::NthRoot, [Exact(index), Exact(x)]) => {
            let index = index.to_integer()?;
            let root = nth_root(x, &index.abs())?;
            if index.is_negative() {
                exact_binary(BinaryOp::Div, &Exact(Rational::ONE), &root)?
            } else {
                root
            }
        }
        (Function::Log, [Exact(x)]) => Exact(exponent_of_ten(x)?.into()),
        (Function::Ln, [Exact(x)]) if *x == Rational::ONE => Exact(Rational::ZERO),
        (Function::Conj | Function::Real, [Exact(_) | Root(_) | Pi(_)]) => args[0].clone(),
        (Function::Imag, [Exact(_) | Root(_) | Pi(_)]) => Exact(Rational::ZERO),
        (Function::Exp, [Exact(x)]) if x.is_zero() => Exact(Rational::ONE),
        _ => return None,
    })
}

/// The angle of a real number in the complex plane: half a turn for a negative one.
fn argument(x: &Number, angle: AngleUnit) -> Option<Number> {
    Some(if compare(x, &Exact(Rational::ZERO))?.is_ge() {
        Exact(Rational::ZERO)
    } else {
        match angle {
            AngleUnit::Deg => Exact(180.into()),
            AngleUnit::Rad => Pi(Rational::ONE),
        }
    })
}

/// The order of two exact numbers. Floats could tell them wrong where they are
/// close to each other.
fn compare(a: &Number, b: &Number) -> Option<Ordering> {
    match (a, b) {
        (Exact(a), Exact(b)) | (Pi(a), Pi(b)) => Some(a.cmp(b)),
        (Pi(factor), other) => compare_to_pi(&*as_surd(other)?, factor).map(Ordering::reverse),
        (other, Pi(factor)) => compare_to_pi(&*as_surd(other)?, factor),
        _ => Some((&*as_surd(a)? - &*as_surd(b)?).sign()),
    }
}

/// The order of `x` relative to `factor · π`.
fn compare_to_pi(x: &Surd, factor: &Rational) -> Option<Ordering> {
    let enclose = |precision| {
        let x_bounds = scaled(x.enclose(precision), factor.denominator());
        let pi_bounds = scaled(enclose_pi(factor.numerator(), precision)?, x.denominator());
        Some((&x_bounds.0 - &pi_bounds.1, &x_bounds.1 - &pi_bounds.0))
    };
    settle(&Integer::ONE, enclose, |difference, _| {
        difference.cmp(&Integer::ZERO)
    })
}

/// The greatest integer that is not above `scale · x`.
fn floor(x: &Number, scale: &Rational) -> Option<Integer> {
    match x {
        Exact(x) => Some((x * scale).floor()),
        Root(x) => Some(x.times(scale).floor()),
        Pi(factor) => {
            let factor = factor * scale;
            settle(
                factor.denominator(),
                |precision| enclose_pi(factor.numerator(), precision),
                |n, d| n.div_mod(d).0,
            )
        }
        Float(_) | Number::Complex(_) => None,
    }
}

/// Round to `digits` after the point, halves away from zero. The range is that of
/// [`FloatDomain`], which reports what is outside.
fn round(x: &Number, digits: i64) -> Option<Rational> {
    if !(-15..=15).contains(&digits) {
        return None;
    }
    let power = Rational::from(10_i64.pow(digits.unsigned_abs() as u32));
    let scale = if digits < 0 { power.recip()? } else { power };
    let magnitude = exact_call(Function::Abs, std::slice::from_ref(x))?;
    // ⌊y + 1/2⌋ = ⌊(⌊2y⌋ + 1) / 2⌋ needs no sum of π and a fraction.
    let doubled = &floor(&magnitude, &(&scale * &2.into()))? + &Integer::ONE;
    let rounded = Rational::from(doubled.div_mod(&2.into()).0).checked_div(&scale)?;
    let negative = compare(x, &Exact(Rational::ZERO))?.is_lt();
    Some(if negative { -&rounded } else { rounded })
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
