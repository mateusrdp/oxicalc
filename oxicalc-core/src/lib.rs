//! OxiCalc core: the expression engine.
//!
//! Pure logic with no UI, platform or third-party dependencies. [`parse`]
//! turns text into an [`Expr`] in any [`Domain`]; [`Expr::eval`] computes it.
//! [`evaluate`] does both for one-shot `f64` calculations.

mod domain;
mod error;
mod eval;
mod function;
mod parser;
mod tokenizer;

pub use domain::{AngleUnit, Domain, FloatDomain};
pub use error::CalcError;
pub use eval::Variables;
pub use function::Function;
pub use parser::{BinaryOp, DEFAULT_MAX_DEPTH, Expr, MAX_DEPTH_LIMIT, UnaryOp, parse};

/// How to interpret an expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub angle: AngleUnit,
    /// Nesting limit, capped at [`MAX_DEPTH_LIMIT`].
    pub max_depth: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            angle: AngleUnit::Rad,
            max_depth: DEFAULT_MAX_DEPTH,
        }
    }
}

/// Parse and evaluate `input` as `f64`, resolving names through `variables`.
pub fn evaluate(
    input: &str,
    settings: Settings,
    variables: Variables<f64>,
) -> Result<f64, CalcError> {
    parse::<FloatDomain>(input, settings.max_depth)?.eval::<FloatDomain>(settings.angle, variables)
}
