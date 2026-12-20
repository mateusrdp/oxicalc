//! Evaluator: walks an expression tree in a numeric domain.

use crate::domain::Domain;
use crate::error::CalcError;
use crate::parser::{BinOp, Expr};

/// Angle unit for the trigonometric functions (TI-84 MODE: DEG / RAD).
/// Owned by the core with no serde derive (D-007); the app maps its
/// config enum onto this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleUnit {
    /// Degrees: trig arguments are degrees, inverse-trig results degrees.
    Deg,
    /// Radians (the v0.1 behavior and the default).
    Rad,
}

/// Evaluate `expr` in domain `D`, resolving identifiers through `vars`.
///
/// Identifier resolution order: constants (`pi`, `e`) via the domain first,
/// then `vars` (the app supplies `ans` here), else `UnknownIdentifier`.
/// Trig functions use [`AngleUnit::Rad`]; see [`eval_with_angle`] for
/// degree mode.
pub fn eval<D: Domain, V>(expr: &Expr, vars: V) -> Result<D::Value, CalcError>
where
    V: Fn(&str) -> Option<D::Value>,
{
    eval_with_angle::<D, V>(expr, vars, AngleUnit::Rad)
}

/// Like [`eval`], but trigonometric functions interpret their arguments —
/// and inverse-trig results — in `angle` (research item 2: DEG conversion
/// happens here, through domain operations, never in the domain backend).
pub fn eval_with_angle<D: Domain, V>(
    expr: &Expr,
    vars: V,
    angle: AngleUnit,
) -> Result<D::Value, CalcError>
where
    V: Fn(&str) -> Option<D::Value>,
{
    eval_dyn::<D>(expr, &vars, angle)
}

// Recursion goes through `&dyn Fn` so the closure type does not grow a
// reference per level (which would hit the compiler recursion limit).
fn eval_dyn<D: Domain>(
    expr: &Expr,
    vars: &dyn Fn(&str) -> Option<D::Value>,
    angle: AngleUnit,
) -> Result<D::Value, CalcError> {
    match expr {
        Expr::Number(text) => D::from_decimal(text).ok_or_else(|| CalcError::InvalidNumber {
            text: text.clone(),
            position: 0,
        }),
        Expr::Ident(name) => match name.as_str() {
            "pi" => D::pi().ok_or(CalcError::UnsupportedConstant { name: "pi" }),
            "e" => D::e().ok_or(CalcError::UnsupportedConstant { name: "e" }),
            _ => vars(name).ok_or_else(|| CalcError::UnknownIdentifier {
                name: name.clone(),
                position: 0,
            }),
        },
        Expr::Neg(inner) => {
            let a = eval_dyn::<D>(inner, vars, angle)?;
            Ok(D::neg(&a))
        }
        Expr::Percent(inner) => {
            let a = eval_dyn::<D>(inner, vars, angle)?;
            Ok(D::percent(&a))
        }
        Expr::Fact(inner) => {
            let a = eval_dyn::<D>(inner, vars, angle)?;
            D::fact(&a).ok_or(CalcError::DomainError)
        }
        Expr::Call { name, args } => call::<D>(name, args, vars, angle),
        Expr::Bin { op, lhs, rhs } => {
            let a = eval_dyn::<D>(lhs, vars, angle)?;
            let b = eval_dyn::<D>(rhs, vars, angle)?;
            match op {
                BinOp::Add => Ok(D::add(&a, &b)),
                BinOp::Sub => Ok(D::sub(&a, &b)),
                BinOp::Mul => Ok(D::mul(&a, &b)),
                BinOp::Div => D::div(&a, &b).ok_or(CalcError::DivideByZero),
                BinOp::Pow => Ok(D::pow(&a, &b)),
                BinOp::NPr => D::npr(&a, &b).ok_or(CalcError::DomainError),
                BinOp::NCr => D::ncr(&a, &b).ok_or(CalcError::DomainError),
            }
        }
    }
}

/// `x` degrees expressed in radians, using domain operations only
/// (research item 2): `x * π / 180`. A domain without `pi` yields
/// `UnsupportedConstant`.
fn deg_to_rad<D: Domain>(x: &D::Value) -> Result<D::Value, CalcError> {
    let pi = D::pi().ok_or(CalcError::UnsupportedConstant { name: "pi" })?;
    let hundred_eighty = D::from_decimal("180").ok_or(CalcError::InvalidNumber {
        text: "180".into(),
        position: 0,
    })?;
    let scaled = D::mul(x, &pi);
    // The divisor is the nonzero literal 180, so `None` is unreachable;
    // the error exists only to satisfy the domain-generic `div` contract.
    D::div(&scaled, &hundred_eighty).ok_or(CalcError::DivideByZero)
}

/// `x` radians expressed in degrees: `x * 180 / π` (inverse of
/// [`deg_to_rad`]).
fn rad_to_deg<D: Domain>(x: &D::Value) -> Result<D::Value, CalcError> {
    let pi = D::pi().ok_or(CalcError::UnsupportedConstant { name: "pi" })?;
    let hundred_eighty = D::from_decimal("180").ok_or(CalcError::InvalidNumber {
        text: "180".into(),
        position: 0,
    })?;
    let scaled = D::mul(x, &hundred_eighty);
    // The divisor is `pi`, never zero in a sane domain; unreachable `None`.
    D::div(&scaled, &pi).ok_or(CalcError::DivideByZero)
}

/// Apply a 1-argument domain function to `x`, converting the argument
/// degrees→radians first in DEG mode (research item 2). Taking the
/// function as a parameter (and the value by reference) keeps this free
/// of any `Value: Clone` bound.
fn with_angle<D, F>(x: &D::Value, angle: AngleUnit, f: F) -> Result<D::Value, CalcError>
where
    D: Domain,
    F: Fn(&D::Value) -> Option<D::Value>,
{
    match angle {
        AngleUnit::Rad => f(x).ok_or(CalcError::DomainError),
        AngleUnit::Deg => {
            let rad = deg_to_rad::<D>(x)?;
            f(&rad).ok_or(CalcError::DomainError)
        }
    }
}

/// Apply an inverse-trig domain function to `x`, converting the result
/// radians→degrees in DEG mode (research item 2: asin/acos/atan return
/// degrees when the calculator is in DEG mode).
fn invert_angle<D, F>(x: &D::Value, angle: AngleUnit, f: F) -> Result<D::Value, CalcError>
where
    D: Domain,
    F: Fn(&D::Value) -> Option<D::Value>,
{
    let result = f(x).ok_or(CalcError::DomainError)?;
    match angle {
        AngleUnit::Rad => Ok(result),
        AngleUnit::Deg => rad_to_deg::<D>(&result),
    }
}

/// Dispatch an `Expr::Call` to the domain function table. The parser has
/// already filtered names and argument counts (research items 4, 9), so
/// the catch-alls are defensive and unreachable.
fn call<D: Domain>(
    name: &str,
    args: &[Expr],
    vars: &dyn Fn(&str) -> Option<D::Value>,
    angle: AngleUnit,
) -> Result<D::Value, CalcError> {
    match args {
        [a] => {
            let a = eval_dyn::<D>(a, vars, angle)?;
            match name {
                "sin" => with_angle::<D, _>(&a, angle, D::sin),
                "cos" => with_angle::<D, _>(&a, angle, D::cos),
                "tan" => with_angle::<D, _>(&a, angle, D::tan),
                "asin" => invert_angle::<D, _>(&a, angle, D::asin),
                "acos" => invert_angle::<D, _>(&a, angle, D::acos),
                "atan" => invert_angle::<D, _>(&a, angle, D::atan),
                "ln" => D::ln(&a).ok_or(CalcError::DomainError),
                "log" => D::log(&a).ok_or(CalcError::DomainError),
                "exp" => D::exp(&a).ok_or(CalcError::DomainError),
                "sqrt" => D::sqrt(&a).ok_or(CalcError::DomainError),
                "abs" => D::abs(&a).ok_or(CalcError::DomainError),
                "int" => D::int(&a).ok_or(CalcError::DomainError),
                "round" => D::round1(&a).ok_or(CalcError::DomainError),
                _ => Err(CalcError::UnknownIdentifier {
                    name: name.to_string(),
                    position: 0,
                }),
            }
        }
        [a, b] => {
            let a = eval_dyn::<D>(a, vars, angle)?;
            let b = eval_dyn::<D>(b, vars, angle)?;
            match name {
                "min" => D::min(&a, &b).ok_or(CalcError::DomainError),
                "max" => D::max(&a, &b).ok_or(CalcError::DomainError),
                // nthroot(n, x): first argument is the index.
                "nthroot" => D::nthroot(&a, &b).ok_or(CalcError::DomainError),
                "round" => D::round(&a, &b).ok_or(CalcError::DomainError),
                _ => Err(CalcError::UnknownIdentifier {
                    name: name.to_string(),
                    position: 0,
                }),
            }
        }
        _ => Err(CalcError::UnknownIdentifier {
            name: name.to_string(),
            position: 0,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::FloatDomain;
    use crate::parser::parse;

    fn eval_f64(input: &str) -> Result<f64, CalcError> {
        let expr = parse(input)?;
        eval::<FloatDomain, _>(&expr, |_| None)
    }

    fn eval_f64_angle(input: &str, angle: AngleUnit) -> Result<f64, CalcError> {
        let expr = parse(input)?;
        eval_with_angle::<FloatDomain, _>(&expr, |_| None, angle)
    }

    fn eval_deg(input: &str) -> Result<f64, CalcError> {
        eval_f64_angle(input, AngleUnit::Deg)
    }

    #[test]
    fn arithmetic() {
        assert_eq!(eval_f64("2+3*4").unwrap(), 14.0);
        assert_eq!(eval_f64("6/2").unwrap(), 3.0);
        assert_eq!(eval_f64("2^10").unwrap(), 1024.0);
        assert_eq!(eval_f64("-5").unwrap(), -5.0);
    }

    #[test]
    fn divide_by_zero() {
        assert_eq!(eval_f64("1/0"), Err(CalcError::DivideByZero));
        assert_eq!(eval_f64("0/0"), Err(CalcError::DivideByZero));
    }

    #[test]
    fn percent_semantics() {
        assert_eq!(eval_f64("50%").unwrap(), 0.5);
        assert!((eval_f64("200+10%").unwrap() - 200.1).abs() < 1e-12);
        assert!((eval_f64("4^50%").unwrap() - 2.0).abs() < 1e-12);
    }

    #[test]
    fn constants() {
        assert!((eval_f64("pi").unwrap() - std::f64::consts::PI).abs() < 1e-15);
        assert!((eval_f64("e").unwrap() - std::f64::consts::E).abs() < 1e-15);
    }

    #[test]
    fn variables_resolve_via_hook() {
        let expr = parse("ans+1").unwrap();
        let result =
            eval::<FloatDomain, _>(&expr, |name| if name == "ans" { Some(41.0) } else { None })
                .unwrap();
        assert_eq!(result, 42.0);
    }

    #[test]
    fn unknown_identifier() {
        let expr = parse("foo").unwrap();
        assert_eq!(
            eval::<FloatDomain, _>(&expr, |_| None),
            Err(CalcError::UnknownIdentifier {
                name: "foo".into(),
                position: 0
            })
        );
    }

    #[test]
    fn convenience_api() {
        assert_eq!(crate::evaluate("2+3").unwrap(), 5.0);
        assert_eq!(crate::evaluate(""), Err(CalcError::EmptyExpression));
        assert_eq!(
            crate::evaluate_with_vars("ans*2", |name| {
                if name == "ans" { Some(21.0) } else { None }
            })
            .unwrap(),
            42.0
        );
    }

    #[test]
    fn convenience_api_with_limits() {
        // Within the limit: normal evaluation through the full pipeline.
        assert_eq!(
            crate::evaluate_with_vars_and_limits(
                "2+ans",
                |name| { if name == "ans" { Some(3.0) } else { None } },
                crate::Limits { max_depth: 64 }
            )
            .unwrap(),
            5.0
        );
        // Over the limit: rejected before evaluation.
        let deep = format!("{}1", "-".repeat(300));
        assert!(matches!(
            crate::evaluate_with_vars_and_limits(&deep, |_| None, crate::Limits::default()),
            Err(CalcError::ExpressionTooDeep { .. })
        ));
    }

    // --- v0.2 Task 4: scientific function set + angle units ---

    #[test]
    fn trig_radian_exact_pins() {
        // f64 reference values for this platform (research doc, item 2).
        assert_eq!(eval_f64("sin(pi)").unwrap(), 1.2246467991473532e-16);
        assert_eq!(eval_f64("cos(pi)").unwrap(), -1.0);
        assert_eq!(eval_f64("tan(pi/2)").unwrap(), 1.633123935319537e16);
        assert_eq!(eval_f64("sin(pi/2)").unwrap(), 1.0);
        assert_eq!(eval_f64("asin(-1)").unwrap(), -std::f64::consts::FRAC_PI_2);
    }

    #[test]
    fn trig_libm_sensitive_within_tolerance() {
        // sin(pi/6) is 0.5 mathematically; libm returns 0.49999999999999994.
        assert!((eval_f64("sin(pi/6)").unwrap() - 0.5).abs() < 1e-15);
    }

    #[test]
    fn trig_degree_mode() {
        // Well-conditioned DEG pins (research item 2).
        assert!((eval_deg("sin(30)").unwrap() - 0.5).abs() < 1e-12);
        assert!((eval_deg("cos(60)").unwrap() - 0.5).abs() < 1e-12);
        assert!((eval_deg("tan(45)").unwrap() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn trig_degree_singularities_are_qualitative() {
        // Near pi/2 the conversion order changes the last bits, so only
        // the qualitative behaviour is pinned.
        assert!(eval_deg("sin(180)").unwrap().abs() < 1e-15);
        assert!(eval_deg("cos(90)").unwrap().abs() < 1e-15);
        let tan90 = eval_deg("tan(90)").unwrap();
        assert!(tan90.is_finite() && tan90.abs() > 1e14);
    }

    #[test]
    fn inverse_trig_degree_mode_returns_degrees() {
        // Research item 2: inverse trig results are degrees in DEG mode.
        assert!((eval_deg("asin(0.5)").unwrap() - 30.0).abs() < 1e-12);
        assert!(eval_deg("acos(1)").unwrap().abs() < 1e-12);
        assert!((eval_deg("atan(1)").unwrap() - 45.0).abs() < 1e-12);
        assert_eq!(eval_deg("asin(2)"), Err(CalcError::DomainError));
    }

    #[test]
    fn angle_conversion_uses_domain_pi() {
        // Research item 2: DEG conversion must go through domain
        // operations, so eval_deg("sin(180)") bit-equals sin(180*pi/180)
        // computed with the same domain ops.
        let pi = FloatDomain::pi().unwrap();
        let hundred_eighty = FloatDomain::from_decimal("180").unwrap();
        let rad = FloatDomain::div(&FloatDomain::mul(&180.0, &pi), &hundred_eighty).unwrap();
        let expected = FloatDomain::sin(&rad).unwrap();
        assert_eq!(eval_deg("sin(180)").unwrap(), expected);
    }

    #[test]
    fn factorial_eval() {
        assert_eq!(eval_f64("5!").unwrap(), 120.0);
        assert_eq!(eval_f64("0!").unwrap(), 1.0);
        // Research item 10 DEVIATE: f64 range — 170! fits, 171! overflows.
        let fact170 = eval_f64("170!").unwrap();
        assert!((fact170 - 7.257415615307999e306).abs() / fact170 < 1e-12);
        assert!(eval_f64("171!").unwrap().is_infinite());
        // Research item 5: non-integer or negative → ERR:DOMAIN.
        assert_eq!(eval_f64("2.5!"), Err(CalcError::DomainError));
        assert_eq!(eval_f64("(-2)!"), Err(CalcError::DomainError));
    }

    #[test]
    fn permutations_combinations_eval() {
        // Research item 4 pins; nPr/nCr bind looser than `*` and `^`.
        assert_eq!(eval_f64("2+3nPr4").unwrap(), 2.0);
        assert_eq!(eval_f64("2*3nPr4").unwrap(), 0.0);
        assert_eq!(eval_f64("2^3nPr4").unwrap(), 1680.0);
        assert_eq!(eval_f64("5nPr2").unwrap(), 20.0);
        assert_eq!(eval_f64("5ncr2").unwrap(), 10.0);
        assert_eq!(eval_f64("10ncr10").unwrap(), 1.0);
        assert_eq!(eval_f64("2.5nPr2"), Err(CalcError::DomainError));
    }

    #[test]
    fn int_round_min_max_abs_eval() {
        // Research item 9: int( = floor; round ties avoided.
        assert_eq!(eval_f64("int(-2.5)").unwrap(), -3.0);
        assert_eq!(eval_f64("int(2.5)").unwrap(), 2.0);
        assert_eq!(eval_f64("round(3.7)").unwrap(), 4.0);
        assert_eq!(eval_f64("round(1234.5, -2)").unwrap(), 1200.0);
        assert_eq!(eval_f64("min(3, 7)").unwrap(), 3.0);
        assert_eq!(eval_f64("max(3, 7)").unwrap(), 7.0);
        assert_eq!(eval_f64("abs(-4)").unwrap(), 4.0);
    }

    #[test]
    fn nthroot_eval() {
        // nthroot(n, x): n is the index — the cube root of 8.
        assert_eq!(eval_f64("nthroot(3, 8)").unwrap(), 2.0);
        // S11: odd index of a negative → real root (8^(1/3) rounds to 2.0).
        assert_eq!(eval_f64("nthroot(3, -8)").unwrap(), -2.0);
        // Research item 5: even index of a negative → NaN pass-through.
        assert!(eval_f64("nthroot(2, -8)").unwrap().is_nan());
        // Index 0 → ERR:DOMAIN.
        assert_eq!(eval_f64("nthroot(0, 8)"), Err(CalcError::DomainError));
    }

    #[test]
    fn ln_log_exp_eval() {
        assert!((eval_f64("ln(e)").unwrap() - 1.0).abs() < 1e-15);
        // libm last-bit behaviour is implementation-defined: tolerance.
        assert!((eval_f64("log(1000)").unwrap() - 3.0).abs() < 1e-12);
        assert_eq!(eval_f64("exp(0)").unwrap(), 1.0);
        // Research item 10 DEVIATE: exp overflows to inf past 709.
        assert!(eval_f64("exp(709)").unwrap().is_finite());
        assert!(eval_f64("exp(710)").unwrap().is_infinite());
        // Research item 5: x <= 0 → ERR:DOMAIN.
        assert_eq!(eval_f64("ln(0)"), Err(CalcError::DomainError));
        assert_eq!(eval_f64("log(-1)"), Err(CalcError::DomainError));
    }

    #[test]
    fn inverse_trig_domain_errors() {
        // Research item 3: |x| > 1 → ERR:DOMAIN, not NaN.
        assert_eq!(eval_f64("asin(2)"), Err(CalcError::DomainError));
        assert_eq!(eval_f64("acos(-1.5)"), Err(CalcError::DomainError));
    }

    #[test]
    fn sqrt_negative_is_nonreal_passthrough() {
        // Research item 5: NaN pass-through → ERR:NONREAL ANS mapping.
        assert!(eval_f64("sqrt(-4)").unwrap().is_nan());
        assert_eq!(eval_f64("sqrt(9)").unwrap(), 3.0);
    }

    #[test]
    fn implicit_multiplication_eval() {
        // Research item 11 pins.
        assert_eq!(eval_f64("2(3+4)").unwrap(), 14.0);
        assert_eq!(eval_f64("2pi").unwrap(), 2.0 * std::f64::consts::PI);
        assert_eq!(eval_f64("3sin(pi/2)").unwrap(), 3.0);
        // Ident→Number never fires: `2e5` is one scientific literal.
        assert_eq!(eval_f64("2e5").unwrap(), 200000.0);
    }
}
