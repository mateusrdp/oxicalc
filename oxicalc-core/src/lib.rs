//! OxiCalc core: the expression engine.
//!
//! Pure-logic crate with no UI or platform dependencies. The v0.1 milestone
//! fills this crate with the tokenizer, Pratt parser, and domain-generic
//! evaluator for Basic mode; see `ROADMAP.md`.

mod domain;
mod error;
mod eval;
mod parser;
mod tokenizer;

pub use domain::{Domain, FloatDomain};
pub use error::CalcError;
pub use eval::eval;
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
    let expr = parse_with_limits(input, limits)?;
    eval::<FloatDomain, _>(&expr, vars)
}
