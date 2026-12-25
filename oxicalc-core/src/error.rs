//! Error type for the expression engine.

use std::fmt;

use crate::function::Function;

/// Every failure mode of tokenize → parse → eval. Positions are byte offsets
/// into the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    /// The input contained no expression at all.
    EmptyExpression,
    /// A character outside the grammar.
    InvalidCharacter { ch: char, position: usize },
    /// A malformed numeric literal, e.g. `1.2.3`.
    InvalidNumber { text: String, position: usize },
    /// The input ended while an operand was still expected.
    UnexpectedEnd,
    /// A token that cannot appear where it was found.
    Unexpected { found: String, position: usize },
    /// An identifier that is neither a constant nor a known variable.
    UnknownIdentifier { name: String, position: usize },
    /// A function called with an argument count outside `expected` (inclusive).
    WrongArgumentCount {
        function: Function,
        expected: (usize, usize),
        found: usize,
    },
    /// Division by zero, including `0^-1`.
    DivideByZero,
    /// An operand outside the function's domain, e.g. `ln(0)` or `2.5!`.
    DomainError,
    /// A complex number where the domain only has real ones.
    NonReal,
    /// The function has a value there, but no slope: a kink, a jump or a vertical tangent.
    NoDerivative,
    /// The derivative of a derivative or of an integral.
    NestedDerivative,
    /// An integral that is infinite, or needs more work than is allowed.
    NoConvergence,
    /// The numeric domain cannot represent this constant.
    UnsupportedConstant { name: &'static str },
    /// Nesting exceeded the configured limit.
    ExpressionTooDeep { max_depth: usize },
}

impl CalcError {
    /// Whether the error is about the numbers at one place, so that a function can still
    /// have values next to it.
    pub(crate) fn is_local(&self) -> bool {
        matches!(
            self,
            Self::DivideByZero | Self::DomainError | Self::NonReal | Self::NoDerivative
        )
    }

    /// Where in the input the error was detected, when it is tied to a place.
    pub fn position(&self) -> Option<usize> {
        match self {
            Self::InvalidCharacter { position, .. }
            | Self::InvalidNumber { position, .. }
            | Self::Unexpected { position, .. }
            | Self::UnknownIdentifier { position, .. } => Some(*position),
            _ => None,
        }
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyExpression => write!(f, "empty expression"),
            Self::InvalidCharacter { ch, position } => {
                write!(f, "invalid character '{ch}' at position {position}")
            }
            Self::InvalidNumber { text, position } => {
                write!(f, "invalid number '{text}' at position {position}")
            }
            Self::UnexpectedEnd => write!(f, "unexpected end of expression"),
            Self::Unexpected { found, position } => {
                write!(f, "unexpected '{found}' at position {position}")
            }
            Self::UnknownIdentifier { name, position } => {
                write!(f, "unknown identifier '{name}' at position {position}")
            }
            Self::WrongArgumentCount {
                function,
                expected: (min, max),
                found,
            } => write!(
                f,
                "{function:?} takes {min} to {max} arguments, found {found}"
            ),
            Self::DivideByZero => write!(f, "divide by zero"),
            Self::DomainError => write!(f, "domain error"),
            Self::NonReal => write!(f, "not a real number"),
            Self::NoDerivative => write!(f, "no derivative"),
            Self::NestedDerivative => write!(f, "derivative of a derivative or an integral"),
            Self::NoConvergence => write!(f, "integral does not converge"),
            Self::UnsupportedConstant { name } => write!(f, "unsupported constant '{name}'"),
            Self::ExpressionTooDeep { max_depth } => {
                write!(f, "expression nested deeper than {max_depth} levels")
            }
        }
    }
}

impl std::error::Error for CalcError {}
