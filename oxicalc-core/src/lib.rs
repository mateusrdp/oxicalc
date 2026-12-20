//! OxiCalc core: the expression engine.
//!
//! Pure-logic crate with no UI or platform dependencies. v0.1 provided the
//! tokenizer, Pratt parser, and domain-generic evaluator for Basic mode;
//! v0.2 adds the scientific function set, angle units, implicit
//! multiplication, and scientific literals (see `ROADMAP.md`).

mod domain;
mod error;
mod eval;
mod parser;
mod tokenizer;

pub use domain::{Domain, FloatDomain};
pub use error::CalcError;
pub use eval::{AngleUnit, eval, eval_with_angle};
pub use parser::{BinOp, DEFAULT_MAX_DEPTH, Expr, Limits, parse, parse_with_limits};
pub use tokenizer::{Token, tokenize};

/// Evaluate `input` in the float domain with no variables.
pub fn evaluate(input: &str) -> Result<f64, CalcError> {
    evaluate_with_vars(input, |_| None)
}

/// Evaluate `input` in the float domain, resolving identifiers through
/// `vars` (the app supplies `ans` here).
pub fn evaluate_with_vars(
    input: &str,
    vars: impl Fn(&str) -> Option<f64>,
) -> Result<f64, CalcError> {
    evaluate_with_vars_and_limits(input, vars, Limits::default())
}

/// Like [`evaluate_with_vars`], but enforcing parser `limits` (the app wires
/// its configured depth limit through here; see [`Limits`]).
pub fn evaluate_with_vars_and_limits(
    input: &str,
    vars: impl Fn(&str) -> Option<f64>,
    limits: Limits,
) -> Result<f64, CalcError> {
    evaluate_with_settings(input, vars, limits, AngleUnit::Rad)
}

/// Full v0.2 entry point: parser `limits` plus the trigonometric angle unit.
///
/// This is the function the app should call once a mode menu exists; the
/// v0.1 wrappers above delegate here with [`AngleUnit::Rad`].
pub fn evaluate_with_settings(
    input: &str,
    vars: impl Fn(&str) -> Option<f64>,
    limits: Limits,
    angle: AngleUnit,
) -> Result<f64, CalcError> {
    let expr = parse_with_limits(input, limits)?;
    eval_with_angle::<FloatDomain, _>(&expr, vars, angle)
}
