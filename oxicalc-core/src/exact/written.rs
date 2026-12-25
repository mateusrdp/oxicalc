//! Reading numbers in the form in which they are written.

use std::cmp::Ordering;
use std::str::FromStr;

use super::{ComplexDomain, Number};
use crate::calculus::Calculus;
use crate::domain::{AngleUnit, Domain, FloatDomain};
use crate::error::CalcError;
use crate::eval::Scope;
use crate::function::Function;
use crate::parser::{BinaryOp, UnaryOp};
use crate::{Settings, evaluate};

/// The complex domain with other literals: exact numbers are written without points and
/// exponents, so whatever has one is a float.
struct WrittenDomain;

impl Domain for WrittenDomain {
    type Constant = Number;
    type Value = Number;

    fn literal(text: &str) -> Option<Number> {
        if text.contains(['.', 'e', 'E']) {
            FloatDomain::literal(text).map(Number::Float)
        } else {
            ComplexDomain::literal(text)
        }
    }

    fn pi() -> Option<Number> {
        ComplexDomain::pi()
    }

    fn e() -> Option<Number> {
        ComplexDomain::e()
    }

    fn imaginary_unit() -> Option<Number> {
        ComplexDomain::imaginary_unit()
    }

    fn constant(constant: &Number) -> Number {
        constant.clone()
    }

    fn integer(value: i32) -> Number {
        ComplexDomain::integer(value)
    }

    fn sign(x: &Number) -> Result<Ordering, CalcError> {
        ComplexDomain::sign(x)
    }

    fn unary(op: UnaryOp, x: &Number) -> Result<Number, CalcError> {
        ComplexDomain::unary(op, x)
    }

    fn binary(op: BinaryOp, a: &Number, b: &Number) -> Result<Number, CalcError> {
        ComplexDomain::binary(op, a, b)
    }

    fn call(function: Function, args: &[Number], angle: AngleUnit) -> Result<Number, CalcError> {
        ComplexDomain::call(function, args, angle)
    }

    /// No number is written as one, and reading a file must not take long.
    fn calculus(_: &Calculus<Number>, _: &Scope<Number>) -> Result<Number, CalcError> {
        Err(CalcError::DomainError)
    }
}

/// Reads what `Display` writes, such as `2/3`, `√2/2` or `0.5+3i/4`. Exact parts stay
/// exact and floats stay floats.
impl FromStr for Number {
    type Err = CalcError;

    fn from_str(text: &str) -> Result<Self, CalcError> {
        evaluate::<WrittenDomain>(text, Settings::default(), &|_| None)
    }
}
