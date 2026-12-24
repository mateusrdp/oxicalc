//! Tokenizer: turns input text into a token stream for the parser.
//!
//! Numeric literals stay as text: each numeric domain parses them its own way.

use crate::error::CalcError;

/// One lexical element of an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Token {
    /// A numeric literal, kept as its source text (e.g. `"1.5"`, `".5"`, `"1."`).
    Number(String),
    /// An identifier (e.g. `pi`, `e`, `ans`), lowercased at lex time, or a
    /// constant's name with its braces (e.g. `{kB}`), where case matters.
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
    /// `!` (postfix factorial)
    Fact,
    /// `√`, a prefix operator
    Root,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `,` (function-call argument separator)
    Comma,
}

impl Token {
    /// The source text this token represents, for error messages.
    pub(crate) fn describe(&self) -> String {
        match self {
            Self::Number(text) | Self::Ident(text) => text.clone(),
            Self::Plus => "+".into(),
            Self::Minus => "-".into(),
            Self::Star => "*".into(),
            Self::Slash => "/".into(),
            Self::Caret => "^".into(),
            Self::Percent => "%".into(),
            Self::Fact => "!".into(),
            Self::Root => "√".into(),
            Self::LParen => "(".into(),
            Self::RParen => ")".into(),
            Self::Comma => ",".into(),
        }
    }
}

/// A token and the byte offset it starts at.
pub(crate) type Spanned = (Token, usize);

/// Split `input` into tokens. The typographic operators `×`, `÷` and `−` are
/// accepted so expressions copied from elsewhere work.
pub(crate) fn tokenize(input: &str) -> Result<Vec<Spanned>, CalcError> {
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();
    while let Some(&(start, ch)) = chars.peek() {
        let rest = &input[start..];
        let (token, len) = match ch {
            _ if ch.is_whitespace() => {
                chars.next();
                continue;
            }
            '0'..='9' | '.' => {
                let len = number_len(rest, start)?;
                (Token::Number(rest[..len].to_string()), len)
            }
            'a'..='z' | 'A'..='Z' => {
                let len = prefix_len(rest, |b| b.is_ascii_alphabetic());
                (Token::Ident(rest[..len].to_ascii_lowercase()), len)
            }
            '{' => {
                let len = rest.find('}').ok_or(CalcError::UnexpectedEnd)? + 1;
                (Token::Ident(rest[..len].to_string()), len)
            }
            'π' => (Token::Ident("pi".into()), ch.len_utf8()),
            '+' => (Token::Plus, 1),
            '-' | '−' => (Token::Minus, ch.len_utf8()),
            '*' | '×' => (Token::Star, ch.len_utf8()),
            '/' | '÷' => (Token::Slash, ch.len_utf8()),
            '^' => (Token::Caret, 1),
            '%' => (Token::Percent, 1),
            '!' => (Token::Fact, 1),
            '√' => (Token::Root, ch.len_utf8()),
            '(' => (Token::LParen, 1),
            ')' => (Token::RParen, 1),
            ',' => (Token::Comma, 1),
            _ => {
                return Err(CalcError::InvalidCharacter {
                    ch,
                    position: start,
                });
            }
        };
        tokens.push((token, start));
        while chars.next_if(|&(i, _)| i < start + len).is_some() {}
    }
    Ok(tokens)
}

/// Length of the leading run of bytes matching `accept`.
fn prefix_len(text: &str, accept: impl Fn(u8) -> bool) -> usize {
    text.bytes().take_while(|&b| accept(b)).count()
}

/// Length of the numeric literal that `text` starts with. An exponent counts
/// only when digits follow, so `1E` is the number 1 times the constant e.
fn number_len(text: &str, position: usize) -> Result<usize, CalcError> {
    let mantissa_len = prefix_len(text, |b| b.is_ascii_digit() || b == b'.');
    let mantissa = &text[..mantissa_len];
    if mantissa == "." || mantissa.matches('.').count() > 1 {
        return Err(CalcError::InvalidNumber {
            text: mantissa.to_string(),
            position,
        });
    }
    let after = &text[mantissa_len..];
    let Some(exponent) = after.strip_prefix(['e', 'E']) else {
        return Ok(mantissa_len);
    };
    let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
    let digit_count = prefix_len(digits, |b| b.is_ascii_digit());
    Ok(if digit_count == 0 {
        mantissa_len
    } else {
        text.len() - digits.len() + digit_count
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The token stream without positions.
    fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
        Ok(super::tokenize(input)?
            .into_iter()
            .map(|(t, _)| t)
            .collect())
    }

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
    fn constants_keep_their_braces_and_case() {
        assert_eq!(
            tokenize("2{kB}x").unwrap(),
            vec![
                Token::Number("2".into()),
                Token::Ident("{kB}".into()),
                Token::Ident("x".into()),
            ]
        );
        assert_eq!(tokenize("2{kB"), Err(CalcError::UnexpectedEnd));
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

    #[test]
    fn scientific_literals() {
        assert_eq!(
            tokenize("1E5 1e5 2.5E-3 1.").unwrap(),
            vec![
                Token::Number("1E5".into()),
                Token::Number("1e5".into()),
                Token::Number("2.5E-3".into()),
                Token::Number("1.".into()),
            ]
        );
    }

    #[test]
    fn e_without_digits_is_identifier() {
        // No digit after E/e (with or without sign): the letter falls through
        // to identifier lexing instead of being consumed as an exponent.
        assert_eq!(
            tokenize("1E").unwrap(),
            vec![Token::Number("1".into()), Token::Ident("e".into())]
        );
        assert_eq!(
            tokenize("1E+").unwrap(),
            vec![
                Token::Number("1".into()),
                Token::Ident("e".into()),
                Token::Plus,
            ]
        );
        assert_eq!(
            tokenize("1E-").unwrap(),
            vec![
                Token::Number("1".into()),
                Token::Ident("e".into()),
                Token::Minus,
            ]
        );
    }

    #[test]
    fn pi_glyph_is_pi_identifier() {
        assert_eq!(tokenize("π").unwrap(), vec![Token::Ident("pi".into())]);
        assert_eq!(
            tokenize("2π").unwrap(),
            vec![Token::Number("2".into()), Token::Ident("pi".into())]
        );
    }

    #[test]
    fn factorial_token() {
        assert_eq!(
            tokenize("3!").unwrap(),
            vec![Token::Number("3".into()), Token::Fact]
        );
        assert_eq!(Token::Fact.describe(), "!");
    }

    #[test]
    fn comma_token() {
        assert_eq!(
            tokenize("sin(1,2)").unwrap(),
            vec![
                Token::Ident("sin".into()),
                Token::LParen,
                Token::Number("1".into()),
                Token::Comma,
                Token::Number("2".into()),
                Token::RParen,
            ]
        );
        assert_eq!(Token::Comma.describe(), ",");
    }

    #[test]
    fn typographic_operators_and_offsets() {
        assert_eq!(
            super::tokenize("6÷2×π").unwrap(),
            vec![
                (Token::Number("6".into()), 0),
                (Token::Slash, 1),
                (Token::Number("2".into()), 3),
                (Token::Star, 4),
                (Token::Ident("pi".into()), 6),
            ]
        );
        assert_eq!(tokenize("−1").unwrap()[0], Token::Minus);
    }
}
