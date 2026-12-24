//! The callable function set: one enum shared by the parser and the domains.

use crate::error::CalcError;

/// A built-in function, called as `name(args)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Function {
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Ln,
    /// Base-10 logarithm.
    Log,
    Exp,
    Sqrt,
    Abs,
    /// Greatest integer ≤ x, so `int(-2.5)` is −3.
    Int,
    /// `round(x)` or `round(x, digits)`.
    Round,
    Min,
    Max,
    /// `nthroot(index, x)`.
    NthRoot,
}

impl Function {
    /// The function spelled `name` (lowercase), if there is one.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "sin" => Self::Sin,
            "cos" => Self::Cos,
            "tan" => Self::Tan,
            "asin" => Self::Asin,
            "acos" => Self::Acos,
            "atan" => Self::Atan,
            "ln" => Self::Ln,
            "log" => Self::Log,
            "exp" => Self::Exp,
            "sqrt" => Self::Sqrt,
            "abs" => Self::Abs,
            "int" => Self::Int,
            "round" => Self::Round,
            "min" => Self::Min,
            "max" => Self::Max,
            "nthroot" => Self::NthRoot,
            _ => return None,
        })
    }

    /// Fail unless the function accepts `count` arguments.
    pub fn check_arity(self, count: usize) -> Result<(), CalcError> {
        let expected = match self {
            Self::Round => (1, 2),
            Self::Min | Self::Max | Self::NthRoot => (2, 2),
            _ => (1, 1),
        };
        if (expected.0..=expected.1).contains(&count) {
            Ok(())
        } else {
            Err(CalcError::WrongArgumentCount {
                function: self,
                expected,
                found: count,
            })
        }
    }
}
