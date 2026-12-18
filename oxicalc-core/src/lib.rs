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
pub use parser::{BinOp, Expr, parse};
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
    let expr = parse(input)?;
    eval::<FloatDomain, _>(&expr, vars)
}

/// Placeholder test proving the test harness is wired up.
/// Replaced by golden-file math tests in v0.1.
#[test]
fn scaffold_wired() {}
