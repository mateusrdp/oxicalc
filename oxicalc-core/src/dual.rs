//! Automatic differentiation: every value carries its slope along, and every operation
//! follows the rule for the slope of its result. That is exact wherever the domain is,
//! and has no step size to choose.

use std::cmp::Ordering;
use std::marker::PhantomData;

use crate::calculus::Calculus;
use crate::domain::{AngleUnit, Domain};
use crate::error::CalcError;
use crate::eval::Scope;
use crate::function::Function;
use crate::parser::{BinaryOp, UnaryOp};

/// A value and its slope.
#[derive(Debug, Clone)]
pub struct DualNumber<V> {
    pub value: V,
    /// `None` if the value does not depend on the variable. Unlike a slope of 0, that
    /// lets functions without a derivative be used on it.
    pub slope: Option<V>,
}

impl<V> DualNumber<V> {
    pub fn constant(value: V) -> Self {
        Self { value, slope: None }
    }

    /// The variable itself, whose slope is 1.
    pub fn variable<D: Domain<Value = V>>(value: V) -> Self {
        let slope = Some(D::integer(1));
        Self { value, slope }
    }
}

/// Domain `D` with slopes. Applied twice, it gives second derivatives.
pub struct Dual<D>(PhantomData<D>);

type Slope<D> = Option<<D as Domain>::Value>;
type Result<T> = std::result::Result<T, CalcError>;

fn add<D: Domain>(a: &D::Value, b: &D::Value) -> Result<D::Value> {
    D::binary(BinaryOp::Add, a, b)
}

fn subtract<D: Domain>(a: &D::Value, b: &D::Value) -> Result<D::Value> {
    D::binary(BinaryOp::Sub, a, b)
}

fn multiply<D: Domain>(a: &D::Value, b: &D::Value) -> Result<D::Value> {
    D::binary(BinaryOp::Mul, a, b)
}

fn divide<D: Domain>(a: &D::Value, b: &D::Value) -> Result<D::Value> {
    D::binary(BinaryOp::Div, a, b)
}

fn negate<D: Domain>(x: &D::Value) -> Result<D::Value> {
    D::unary(UnaryOp::Neg, x)
}

/// A function in which angles, if any, are in radians.
fn apply<D: Domain>(function: Function, x: &D::Value) -> Result<D::Value> {
    D::call(function, std::slice::from_ref(x), AngleUnit::Rad)
}

/// The sum of two slopes, of which one that is missing counts nothing.
fn total<D: Domain>(a: Slope<D>, b: Slope<D>) -> Result<Slope<D>> {
    Ok(match (a, b) {
        (Some(a), Some(b)) => Some(add::<D>(&a, &b)?),
        (a, b) => a.or(b),
    })
}

fn difference<D: Domain>(a: Slope<D>, b: Slope<D>) -> Result<Slope<D>> {
    Ok(match (a, b) {
        (Some(a), Some(b)) => Some(subtract::<D>(&a, &b)?),
        (None, Some(b)) => Some(negate::<D>(&b)?),
        (a, None) => a,
    })
}

fn scaled<D: Domain>(slope: &Slope<D>, factor: &D::Value) -> Result<Slope<D>> {
    slope
        .as_ref()
        .map(|slope| multiply::<D>(slope, factor))
        .transpose()
}

impl<D: Domain> Domain for Dual<D> {
    type Constant = D::Constant;
    type Value = DualNumber<D::Value>;

    fn literal(text: &str) -> Option<D::Constant> {
        D::literal(text)
    }

    fn pi() -> Option<D::Constant> {
        D::pi()
    }

    fn e() -> Option<D::Constant> {
        D::e()
    }

    fn imaginary_unit() -> Option<D::Constant> {
        D::imaginary_unit()
    }

    fn constant(constant: &D::Constant) -> Self::Value {
        DualNumber::constant(D::constant(constant))
    }

    fn integer(value: i32) -> Self::Value {
        DualNumber::constant(D::integer(value))
    }

    fn sign(x: &Self::Value) -> Result<Ordering> {
        D::sign(&x.value)
    }

    fn unary(op: UnaryOp, x: &Self::Value) -> Result<Self::Value> {
        let value = D::unary(op, &x.value)?;
        let slope = match (&x.slope, op) {
            (None, _) => None,
            (Some(_), UnaryOp::Factorial) => return Err(CalcError::NoDerivative),
            (Some(slope), UnaryOp::Neg | UnaryOp::Percent) => Some(D::unary(op, slope)?),
        };
        Ok(DualNumber { value, slope })
    }

    fn binary(op: BinaryOp, a: &Self::Value, b: &Self::Value) -> Result<Self::Value> {
        let value = D::binary(op, &a.value, &b.value)?;
        if a.slope.is_none() && b.slope.is_none() {
            return Ok(DualNumber::constant(value));
        }
        let slope = slope_of_binary::<D>(op, a, b, &value).map_err(no_slope)?;
        Ok(DualNumber { value, slope })
    }

    fn call(function: Function, args: &[Self::Value], angle: AngleUnit) -> Result<Self::Value> {
        function.check_arity(args.len())?;
        let (value, slope) = match args {
            [a, b] => {
                let value = D::call(function, &[a.value.clone(), b.value.clone()], angle)?;
                if a.slope.is_none() && b.slope.is_none() {
                    return Ok(DualNumber::constant(value));
                }
                let slope = slope_of_two::<D>(function, a, b, &value);
                (value, slope)
            }
            _ => {
                let x = &args[0];
                let value = D::call(function, std::slice::from_ref(&x.value), angle)?;
                let Some(slope) = &x.slope else {
                    return Ok(DualNumber::constant(value));
                };
                let slope = slope_of_one::<D>(function, &x.value, slope, &value, angle);
                (value, slope)
            }
        };
        let slope = slope.map_err(no_slope)?;
        Ok(DualNumber { value, slope })
    }

    /// Slopes of slopes would need `Dual<Dual<D>>` here, and that the next one, without
    /// end. What does not depend on the variable needs none and is left to `D`.
    fn calculus(
        calculus: &Calculus<D::Constant>,
        scope: &Scope<Self::Value>,
    ) -> Result<Self::Value> {
        let known = |name: &str| (scope.variables)(name);
        calculus
            .check_variables(&|name| known(name).is_none_or(|x| x.slope.is_none()))
            .map_err(|_| CalcError::NestedDerivative)?;
        let values = |name: &str| known(name).map(|x| x.value);
        D::calculus(calculus, &scope.with_variables(&values)).map(DualNumber::constant)
    }
}

/// Where a function has a value, a rule that fails means that there is no slope: that of
/// √x at 0 divides by zero.
fn no_slope(error: CalcError) -> CalcError {
    if error.is_local() {
        CalcError::NoDerivative
    } else {
        error
    }
}

// The rules. Each gets the value of the operation, which many of them need, and at least
// one operand with a slope. `None` is the slope of a constant.

fn slope_of_binary<D: Domain>(
    op: BinaryOp,
    a: &DualNumber<D::Value>,
    b: &DualNumber<D::Value>,
    value: &D::Value,
) -> Result<Slope<D>> {
    match op {
        BinaryOp::Add => total::<D>(a.slope.clone(), b.slope.clone()),
        BinaryOp::Sub => difference::<D>(a.slope.clone(), b.slope.clone()),
        BinaryOp::Mul => total::<D>(
            scaled::<D>(&a.slope, &b.value)?,
            scaled::<D>(&b.slope, &a.value)?,
        ),
        // (a/b)' = (a' − (a/b)·b') / b
        BinaryOp::Div => difference::<D>(a.slope.clone(), scaled::<D>(&b.slope, value)?)?
            .map(|change| divide::<D>(&change, &b.value))
            .transpose(),
        BinaryOp::Pow => slope_of_power::<D>(a, b, value).map(Some),
        BinaryOp::Permutations | BinaryOp::Combinations => Err(CalcError::NoDerivative),
    }
}

fn slope_of_power<D: Domain>(
    base: &DualNumber<D::Value>,
    exponent: &DualNumber<D::Value>,
    power: &D::Value,
) -> Result<D::Value> {
    match (&base.slope, &exponent.slope) {
        // (a^n)' = n·a^(n−1)·a'. Dividing the power by a would fail at 0.
        (Some(slope), None) => {
            if D::sign(&exponent.value)?.is_eq() {
                return Ok(D::integer(0));
            }
            let lower = subtract::<D>(&exponent.value, &D::integer(1))?;
            let power = D::binary(BinaryOp::Pow, &base.value, &lower)?;
            multiply::<D>(&multiply::<D>(&exponent.value, &power)?, slope)
        }
        // 0^b is 0 around every positive b.
        (None, Some(_)) if D::sign(&base.value)?.is_eq() => {
            if D::sign(&exponent.value)?.is_gt() {
                Ok(D::integer(0))
            } else {
                Err(CalcError::NoDerivative)
            }
        }
        // (a^b)' = a^b·(b'·ln a + b·a'/a)
        _ => {
            let ln = apply::<D>(Function::Ln, &base.value)?;
            let from_exponent = scaled::<D>(&exponent.slope, &ln)?;
            let from_base = scaled::<D>(&base.slope, &exponent.value)?
                .map(|slope| divide::<D>(&slope, &base.value))
                .transpose()?;
            let change = total::<D>(from_exponent, from_base)?;
            multiply::<D>(power, &change.unwrap_or_else(|| D::integer(0)))
        }
    }
}

fn slope_of_one<D: Domain>(
    function: Function,
    x: &D::Value,
    slope: &D::Value,
    value: &D::Value,
    angle: AngleUnit,
) -> Result<Slope<D>> {
    let one = D::integer(1);
    let times = |factor: &D::Value| multiply::<D>(slope, factor);
    let over = |divisor: &D::Value| divide::<D>(slope, divisor);
    let slope = match function {
        Function::Sin => {
            let cosine = D::call(Function::Cos, std::slice::from_ref(x), angle)?;
            to_radians::<D>(times(&cosine)?, angle)?
        }
        Function::Cos => {
            let sine = D::call(Function::Sin, std::slice::from_ref(x), angle)?;
            to_radians::<D>(times(&negate::<D>(&sine)?)?, angle)?
        }
        Function::Tan => {
            let factor = add::<D>(&one, &multiply::<D>(value, value)?)?;
            to_radians::<D>(times(&factor)?, angle)?
        }
        Function::Asin | Function::Acos => {
            // (1−x)(1+x) keeps the digits that 1−x² loses near 1.
            let below = subtract::<D>(&one, x)?;
            let above = add::<D>(&one, x)?;
            let root = apply::<D>(Function::Sqrt, &multiply::<D>(&below, &above)?)?;
            let slope = from_radians::<D>(over(&root)?, angle)?;
            if function == Function::Acos {
                negate::<D>(&slope)?
            } else {
                slope
            }
        }
        Function::Atan => {
            let divisor = add::<D>(&one, &multiply::<D>(x, x)?)?;
            from_radians::<D>(over(&divisor)?, angle)?
        }
        Function::Ln => over(x)?,
        Function::Log => {
            let ln = apply::<D>(Function::Ln, &D::integer(10))?;
            divide::<D>(&over(x)?, &ln)?
        }
        Function::Exp => times(value)?,
        Function::Sqrt => over(&multiply::<D>(&D::integer(2), value)?)?,
        Function::Abs => match D::sign(x)? {
            Ordering::Greater => slope.clone(),
            Ordering::Less => negate::<D>(slope)?,
            Ordering::Equal => return Err(CalcError::NoDerivative),
        },
        Function::Conj | Function::Real => slope.clone(),
        // The rest is constant between the places where it jumps.
        Function::Int if !same::<D>(value, x)? => return Ok(None),
        Function::Round if !is_halfway::<D>(x, &D::integer(0))? => {
            return Ok(None);
        }
        Function::Imag => return Ok(None),
        Function::Arg if D::sign(x)?.is_ne() => return Ok(None),
        Function::Int
        | Function::Round
        | Function::Arg
        | Function::Min
        | Function::Max
        | Function::NthRoot => return Err(CalcError::NoDerivative),
    };
    Ok(Some(slope))
}

fn slope_of_two<D: Domain>(
    function: Function,
    a: &DualNumber<D::Value>,
    b: &DualNumber<D::Value>,
    value: &D::Value,
) -> Result<Slope<D>> {
    match function {
        // Without a value there is none to choose. The caller reports what is missing.
        Function::Min | Function::Max if D::sign(value).is_err() => Ok(None),
        Function::Min | Function::Max => {
            let order = D::sign(&subtract::<D>(&a.value, &b.value)?)?;
            match (order, function) {
                // The slope can differ from one side to the other.
                (Ordering::Equal, _) => Err(CalcError::NoDerivative),
                (Ordering::Less, Function::Min) | (Ordering::Greater, Function::Max) => {
                    Ok(a.slope.clone())
                }
                _ => Ok(b.slope.clone()),
            }
        }
        Function::Round if b.slope.is_none() && !is_halfway::<D>(&a.value, &b.value)? => Ok(None),
        // With r the n-th root of x: r' = r·(x'/(n·x) − n'·ln(x)/n²)
        Function::NthRoot => {
            let from_index = match &a.slope {
                None => None,
                Some(slope) => {
                    let ln = apply::<D>(Function::Ln, &b.value)?;
                    let square = multiply::<D>(&a.value, &a.value)?;
                    Some(divide::<D>(&multiply::<D>(slope, &ln)?, &square)?)
                }
            };
            let from_radicand = match &b.slope {
                None => None,
                Some(slope) => Some(divide::<D>(slope, &multiply::<D>(&a.value, &b.value)?)?),
            };
            scaled::<D>(&difference::<D>(from_radicand, from_index)?, value)
        }
        _ => Err(CalcError::NoDerivative),
    }
}

/// The slope of a function of an angle: per degree, it is π/180 of that per radian.
fn to_radians<D: Domain>(slope: D::Value, angle: AngleUnit) -> Result<D::Value> {
    match angle {
        AngleUnit::Rad => Ok(slope),
        AngleUnit::Deg => multiply::<D>(&slope, &radians_per_degree::<D>()?),
    }
}

/// The slope of an angle in the angle unit.
fn from_radians<D: Domain>(slope: D::Value, angle: AngleUnit) -> Result<D::Value> {
    match angle {
        AngleUnit::Rad => Ok(slope),
        AngleUnit::Deg => divide::<D>(&slope, &radians_per_degree::<D>()?),
    }
}

fn radians_per_degree<D: Domain>() -> Result<D::Value> {
    let pi = D::pi().ok_or(CalcError::UnsupportedConstant { name: "pi" })?;
    divide::<D>(&D::constant(&pi), &D::integer(180))
}

fn same<D: Domain>(a: &D::Value, b: &D::Value) -> Result<bool> {
    Ok(D::sign(&subtract::<D>(a, b)?)?.is_eq())
}

/// Whether `x` is halfway between two numbers with this many digits, where rounding
/// jumps.
fn is_halfway<D: Domain>(x: &D::Value, digits: &D::Value) -> Result<bool> {
    let scale = D::binary(BinaryOp::Pow, &D::integer(10), digits)?;
    let scaled = multiply::<D>(x, &scale)?;
    let rest = subtract::<D>(&scaled, &apply::<D>(Function::Round, &scaled)?)?;
    let doubled = multiply::<D>(&rest, &D::integer(2))?;
    Ok(same::<D>(&doubled, &D::integer(1))? || same::<D>(&doubled, &D::integer(-1))?)
}
