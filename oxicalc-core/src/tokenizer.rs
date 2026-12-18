//! Tokenizer: turns input text into a token stream for the parser.
//!
//! Numeric literals stay as text (never parsed to floats here) so the engine
//! stays domain-generic: an exact/rational backend can parse the same
//! literals its own way (D-008).

use crate::error::CalcError;

/// One lexical element of an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    /// A numeric literal, kept as its source text (e.g. `"1.5"`, `".5"`, `"1."`).
    Number(String),
    /// An identifier (e.g. `pi`, `e`, `ans`), lowercased at lex time.
    Ident(String),
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `^`
    Caret,
    /// `%` (postfix percent, TI-84 semantics: value / 100)
    Percent,
    /// `(`
    LParen,
    /// `)`
    RParen,
}

impl Token {
    /// The source text this token represents, for error messages.
    pub fn describe(&self) -> String {
        match self {
            Self::Number(text) | Self::Ident(text) => text.clone(),
            Self::Plus => "+".into(),
            Self::Minus => "-".into(),
            Self::Star => "*".into(),
            Self::Slash => "/".into(),
            Self::Caret => "^".into(),
            Self::Percent => "%".into(),
            Self::LParen => "(".into(),
            Self::RParen => ")".into(),
        }
    }
}

/// Split `input` into tokens. Positions in errors are byte offsets.
pub fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    Ok(tokenize_with_positions(input)?
        .into_iter()
        .map(|(token, _)| token)
        .collect())
}

/// Like [`tokenize`], but each token carries its start byte offset. The
/// parser uses this for positioned error messages.
pub(crate) fn tokenize_with_positions(input: &str) -> Result<Vec<(Token, usize)>, CalcError> {
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < input.len() {
        let ch = input[i..].chars().next().expect("i is a char boundary");
        if ch.is_whitespace() {
            i += ch.len_utf8();
            continue;
        }
        if ch.is_ascii_digit() || ch == '.' {
            let (token, next) = scan_number(input, i)?;
            tokens.push((token, i));
            i = next;
            continue;
        }
        if ch.is_ascii_alphabetic() {
            let start = i;
            while i < input.len()
                && input[i..]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic())
            {
                i += 1;
            }
            tokens.push((Token::Ident(input[start..i].to_ascii_lowercase()), start));
            continue;
        }
        let token = match ch {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '^' => Token::Caret,
            '%' => Token::Percent,
            '(' => Token::LParen,
            ')' => Token::RParen,
            _ => return Err(CalcError::InvalidCharacter { ch, position: i }),
        };
        tokens.push((token, i));
        i += ch.len_utf8();
    }
    Ok(tokens)
}

/// Scan a numeric literal starting at `start`; returns the token and the
/// byte index just past the literal.
fn scan_number(input: &str, start: usize) -> Result<(Token, usize), CalcError> {
    let mut i = start;
    let mut dots = 0;
    let mut digits = 0;
    while i < input.len() {
        let c = input[i..].chars().next().expect("i is a char boundary");
        if c.is_ascii_digit() {
            digits += 1;
            i += 1;
        } else if c == '.' {
            dots += 1;
            i += 1;
        } else {
            break;
        }
    }
    let text = &input[start..i];
    if dots > 1 || digits == 0 {
        return Err(CalcError::InvalidNumber {
            text: text.to_string(),
            position: start,
        });
    }
    Ok((Token::Number(text.to_string()), i))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::CalcError;

    #[test]
    fn simple_expression() {
        assert_eq!(
            tokenize("2+3").unwrap(),
            vec![
                Token::Number("2".into()),
                Token::Plus,
                Token::Number("3".into())
            ]
        );
    }

    #[test]
    fn whitespace_and_ident() {
        assert_eq!(
            tokenize("  1.5 * pi ").unwrap(),
            vec![
                Token::Number("1.5".into()),
                Token::Star,
                Token::Ident("pi".into())
            ]
        );
    }

    #[test]
    fn number_shapes() {
        assert_eq!(
            tokenize(".5 1. 12").unwrap(),
            vec![
                Token::Number(".5".into()),
                Token::Number("1.".into()),
                Token::Number("12".into()),
            ]
        );
    }

    #[test]
    fn idents_are_case_folded() {
        assert_eq!(tokenize("ANS").unwrap(), vec![Token::Ident("ans".into())]);
        assert_eq!(tokenize("Pi").unwrap(), vec![Token::Ident("pi".into())]);
    }

    #[test]
    fn all_operators() {
        assert_eq!(
            tokenize("2^-3%").unwrap(),
            vec![
                Token::Number("2".into()),
                Token::Caret,
                Token::Minus,
                Token::Number("3".into()),
                Token::Percent,
            ]
        );
    }

    #[test]
    fn parentheses() {
        assert_eq!(
            tokenize("(2)").unwrap(),
            vec![Token::LParen, Token::Number("2".into()), Token::RParen]
        );
    }

    #[test]
    fn divide_and_plus() {
        assert_eq!(
            tokenize("8/2+1").unwrap(),
            vec![
                Token::Number("8".into()),
                Token::Slash,
                Token::Number("2".into()),
                Token::Plus,
                Token::Number("1".into()),
            ]
        );
    }

    #[test]
    fn reject_double_dot_number() {
        assert_eq!(
            tokenize("1.2.3"),
            Err(CalcError::InvalidNumber {
                text: "1.2.3".into(),
                position: 0
            })
        );
    }

    #[test]
    fn reject_bare_dot() {
        assert_eq!(
            tokenize("."),
            Err(CalcError::InvalidNumber {
                text: ".".into(),
                position: 0
            })
        );
    }

    #[test]
    fn reject_invalid_character() {
        assert_eq!(
            tokenize("2 @ 3"),
            Err(CalcError::InvalidCharacter {
                ch: '@',
                position: 2
            })
        );
    }

    #[test]
    fn empty_input_is_empty_tokens() {
        assert_eq!(tokenize("").unwrap(), Vec::<Token>::new());
        assert_eq!(tokenize("   ").unwrap(), Vec::<Token>::new());
    }
}
