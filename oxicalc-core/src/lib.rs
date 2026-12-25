//! OxiCalc core: the expression engine.
//!
//! Pure logic with no UI, platform or third-party dependencies. [`parse`]
//! turns text into an [`Expr`] in any [`Domain`]; [`Expr::eval`] computes it.
//! [`evaluate`] does both for one-shot calculations.
//!
//! [`FloatDomain`] computes with `f64` and suits methods that evaluate a tree
//! thousands of times. [`ExactDomain`] keeps fractions, square roots and multiples of π
//! exact. [`ComplexDomain`] adds complex numbers to it.

mod domain;
mod error;
mod eval;
mod exact;
mod function;
mod parser;
mod tokenizer;

pub use domain::{AngleUnit, Domain, FloatDomain};
pub use error::CalcError;
pub use eval::Variables;
pub use exact::{
    Complex, ComplexDomain, ExactDomain, Imaginary, Integer, MAX_BITS, MAX_ROOT_BITS, MAX_TERMS,
    Number, Rational, Surd, Term,
};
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

/// Parse and evaluate `input` in domain `D`, resolving names through `variables`.
pub fn evaluate<D: Domain>(
    input: &str,
    settings: Settings,
    variables: Variables<D::Value>,
) -> Result<D::Value, CalcError> {
    parse::<D>(input, settings.max_depth)?.eval::<D>(settings.angle, variables)
}
