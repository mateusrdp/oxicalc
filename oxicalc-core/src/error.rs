//! Error type for the expression engine.

use std::fmt;

/// Every failure mode of tokenize → parse → eval, in one enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    /// The input contained no expression at all.
    EmptyExpression,
    /// A character outside the grammar was found at `position` (byte offset).
    InvalidCharacter { ch: char, position: usize },
    /// A malformed numeric literal (e.g. `1.2.3`) at `position` (byte offset).
    InvalidNumber { text: String, position: usize },
    /// The expression ended while the parser still expected input.
    UnexpectedEnd,
    /// An unexpected token was found at `position` (byte offset).
    Unexpected { found: String, position: usize },
    /// An identifier is neither a known constant nor a known variable.
    UnknownIdentifier { name: String, position: usize },
    /// A function was called with the wrong number of arguments (TI-84:
    /// `ERR:ARGUMENT`; OxiCalc maps it to `ERR: SYNTAX`). `expected` is the
    /// inclusive range of accepted argument counts (`(1, 2)` for `round`).
    WrongArgumentCount {
        /// The function name.
        name: String,
        /// Inclusive range of accepted argument counts.
        expected: (usize, usize),
        /// The argument count actually found.
        found: usize,
    },
    /// Division by zero (TI-84: `ERR:DIVIDE BY 0`).
    DivideByZero,
    /// A function received an operand outside its domain (TI-84:
    /// `ERR:DOMAIN`): ln/log of x ≤ 0, asin/acos outside [-1, 1],
    /// factorial or nPr/nCr of a non-integer or negative value
    /// (research items 3–5). Mapped to "ERR: DOMAIN" by the format layer.
    DomainError,
    /// A domain declined to provide a constant (e.g. exact domains and `pi`).
    UnsupportedConstant { name: &'static str },
    /// Expression nesting exceeded the parser's configured depth limit
    /// (see `parser::Limits`); `depth` is the depth reached when the limit
    /// was hit.
    ExpressionTooDeep { depth: usize },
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
                name,
                expected,
                found,
            } => {
                if expected.0 == expected.1 {
                    let plural = if expected.0 == 1 {
                        "argument"
                    } else {
                        "arguments"
                    };
                    write!(
                        f,
                        "function '{name}' expects {} {plural}, found {found}",
                        expected.0
                    )
                } else {
                    write!(
                        f,
                        "function '{name}' expects {}–{} arguments, found {found}",
                        expected.0, expected.1
                    )
                }
            }
            Self::DivideByZero => write!(f, "divide by zero"),
            Self::DomainError => write!(f, "domain error"),
            Self::UnsupportedConstant { name } => write!(f, "unsupported constant '{name}'"),
            Self::ExpressionTooDeep { depth } => write!(f, "expression too deep (depth {depth})"),
        }
    }
}

impl std::error::Error for CalcError {}
