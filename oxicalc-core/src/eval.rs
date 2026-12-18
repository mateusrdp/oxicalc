//! Evaluator: walks an expression tree in a numeric domain.

use crate::domain::Domain;
use crate::error::CalcError;
use crate::parser::{BinOp, Expr};

/// Evaluate `expr` in domain `D`, resolving identifiers through `vars`.
///
/// Identifier resolution order: constants (`pi`, `e`) via the domain first,
/// then `vars` (the app supplies `ans` here), else `UnknownIdentifier`.
pub fn eval<D: Domain, V>(expr: &Expr, vars: V) -> Result<D::Value, CalcError>
where
    V: Fn(&str) -> Option<D::Value>,
{
    eval_dyn::<D>(expr, &vars)
}

// Recursion goes through `&dyn Fn` so the closure type does not grow a
// reference per level (which would hit the compiler recursion limit).
fn eval_dyn<D: Domain>(
    expr: &Expr,
    vars: &dyn Fn(&str) -> Option<D::Value>,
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
            let a = eval_dyn::<D>(inner, vars)?;
            Ok(D::neg(&a))
        }
        Expr::Percent(inner) => {
            let a = eval_dyn::<D>(inner, vars)?;
            Ok(D::percent(&a))
        }
        Expr::Bin { op, lhs, rhs } => {
            let a = eval_dyn::<D>(lhs, vars)?;
            let b = eval_dyn::<D>(rhs, vars)?;
            match op {
                BinOp::Add => Ok(D::add(&a, &b)),
                BinOp::Sub => Ok(D::sub(&a, &b)),
                BinOp::Mul => Ok(D::mul(&a, &b)),
                BinOp::Div => D::div(&a, &b).ok_or(CalcError::DivideByZero),
                BinOp::Pow => Ok(D::pow(&a, &b)),
            }
        }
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
}
