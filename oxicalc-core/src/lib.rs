//! OxiCalc core: the expression engine.
//!
//! Pure-logic crate with no UI or platform dependencies. The v0.1 milestone
//! fills this crate with the tokenizer, Pratt parser, and domain-generic
//! evaluator for Basic mode; see `ROADMAP.md`.

mod error;
mod parser;
mod tokenizer;

pub use error::CalcError;
pub use parser::{BinOp, Expr, parse};
pub use tokenizer::{Token, tokenize};

/// Placeholder test proving the test harness is wired up.
/// Replaced by golden-file math tests in v0.1.
#[test]
fn scaffold_wired() {}
