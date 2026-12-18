//! Pratt parser: turns tokens into an expression tree.
//!
//! Precedence and associativity match the TI-84 (verified against the
//! TI-84 guidebook order-of-operations table and toolbox365):
//! `+ -` lowest (left-assoc), `* /` (left-assoc), `^` (right-assoc),
//! postfix `%` tightest, unary minus looser than `^`.

use crate::error::CalcError;
use crate::tokenizer::{Token, tokenize_with_positions};

/// A binary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `^`
    Pow,
}

/// An expression tree. Number literals stay as source text so any numeric
/// domain can interpret them (D-008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// A numeric literal, e.g. `"1.5"`.
    Number(String),
    /// An identifier, e.g. `"pi"`, `"e"`, `"ans"` (already lowercased).
    Ident(String),
    /// Unary minus applied to an expression.
    Neg(Box<Expr>),
    /// Postfix percent: the operand divided by 100 (TI-84 semantics).
    Percent(Box<Expr>),
    /// A binary operation.
    Bin {
        /// The operator.
        op: BinOp,
        /// Left operand.
        lhs: Box<Expr>,
        /// Right operand.
        rhs: Box<Expr>,
    },
}

/// Minimum binding power for the operand of unary minus. Chosen so `^`
/// (lbp 3) binds inside the operand (`-2^2` = -(2^2) = -4) while postfix
/// `%` (lbp 4) also binds inside (`-50%` = -(50%)).
const UNARY_MINUS_OPERAND_MIN_BP: u8 = 2;

/// Binding powers: (lbp, rbp). Left-associative ops use rbp = lbp + 1;
/// right-associative `^` uses rbp = lbp.
fn infix(token: &Token) -> Option<(BinOp, u8, u8)> {
    match token {
        Token::Plus => Some((BinOp::Add, 1, 2)),
        Token::Minus => Some((BinOp::Sub, 1, 2)),
        Token::Star => Some((BinOp::Mul, 2, 3)),
        Token::Slash => Some((BinOp::Div, 2, 3)),
        Token::Caret => Some((BinOp::Pow, 3, 3)),
        _ => None,
    }
}

/// Binding power of postfix `%`.
const PERCENT_LBP: u8 = 4;

/// Default cap on parser recursion depth (see [`Limits`]).
pub const DEFAULT_MAX_DEPTH: usize = 256;

/// Parser limits. v0.1 has a single limit: expression nesting depth.
///
/// Depth counts nested `parse_expr` frames: parenthesised sub-expressions,
/// unary-minus chains and right-associative `^` chains each nest one frame
/// per level, so the guard bounds stack usage regardless of input size.
/// Flat operator chains (`1+1+1+...`) iterate within one frame and are
/// unaffected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Maximum parser recursion depth. Expressions nesting deeper are
    /// rejected with [`CalcError::ExpressionTooDeep`].
    pub max_depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_depth: DEFAULT_MAX_DEPTH,
        }
    }
}

struct Parser<'a> {
    tokens: &'a [(Token, usize)],
    pos: usize,
    /// Current `parse_expr` recursion depth.
    depth: usize,
    /// Depth cap, from [`Limits`].
    max_depth: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&(Token, usize)> {
        self.tokens.get(self.pos)
    }

    fn parse_expr(&mut self, min_bp: u8) -> Result<Expr, CalcError> {
        // Depth guard (D-013): every recursive descent — parenthesised
        // sub-expressions, unary chains, right-associative `^` chains —
        // enters here, so one check covers all of them.
        if self.depth >= self.max_depth {
            return Err(CalcError::ExpressionTooDeep { depth: self.depth });
        }
        self.depth += 1;
        let result = self.parse_expr_inner(min_bp);
        self.depth -= 1;
        result
    }

    fn parse_expr_inner(&mut self, min_bp: u8) -> Result<Expr, CalcError> {
        let mut lhs = self.parse_prefix()?;
        while let Some((token, _)) = self.peek() {
            if matches!(token, Token::Percent) {
                if PERCENT_LBP < min_bp {
                    break;
                }
                // Postfix `%` applies to the result so far, so chained
                // percents nest: `50%%` is (50/100)/100 = 0.005 (D-014).
                // The TI-84's behaviour for repeated percents is not
                // documented and was not verified; kept as-is pending a
                // citable reference.
                self.pos += 1;
                lhs = Expr::Percent(Box::new(lhs));
                continue;
            }
            let Some((op, lbp, rbp)) = infix(token) else {
                break;
            };
            if lbp < min_bp {
                break;
            }
            self.pos += 1;
            let rhs = self.parse_expr(rbp)?;
            lhs = Expr::Bin {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_prefix(&mut self) -> Result<Expr, CalcError> {
        let Some((token, position)) = self.peek() else {
            return Err(CalcError::UnexpectedEnd);
        };
        // Clone so the borrow of `self` ends before we advance `self.pos`.
        let token = token.clone();
        let position = *position;
        match token {
            Token::Number(text) => {
                self.pos += 1;
                Ok(Expr::Number(text))
            }
            Token::Ident(name) => {
                self.pos += 1;
                Ok(Expr::Ident(name))
            }
            Token::Minus => {
                self.pos += 1;
                let operand = self.parse_expr(UNARY_MINUS_OPERAND_MIN_BP)?;
                Ok(Expr::Neg(Box::new(operand)))
            }
            Token::LParen => {
                self.pos += 1;
                let inner = self.parse_expr(0)?;
                // Clone so no borrow of `self` is held across `self.pos += 1`.
                match self.peek().cloned() {
                    Some((Token::RParen, _)) => {
                        self.pos += 1;
                        Ok(inner)
                    }
                    Some((token, position)) => Err(CalcError::Unexpected {
                        found: token.describe(),
                        position,
                    }),
                    None => Err(CalcError::UnexpectedEnd),
                }
            }
            _ => Err(CalcError::Unexpected {
                found: token.describe(),
                position,
            }),
        }
    }
}

/// Parse `input` into an expression tree with the default limits.
pub fn parse(input: &str) -> Result<Expr, CalcError> {
    parse_with_limits(input, Limits::default())
}

/// Parse `input` into an expression tree, enforcing `limits`.
pub fn parse_with_limits(input: &str, limits: Limits) -> Result<Expr, CalcError> {
    let tokens = tokenize_with_positions(input)?;
    if tokens.is_empty() {
        return Err(CalcError::EmptyExpression);
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        depth: 0,
        max_depth: limits.max_depth,
    };
    let expr = parser.parse_expr(0)?;
    if let Some((token, position)) = parser.peek() {
        return Err(CalcError::Unexpected {
            found: token.describe(),
            position: *position,
        });
    }
    Ok(expr)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(text: &str) -> Expr {
        Expr::Number(text.into())
    }

    fn bin(op: BinOp, lhs: Expr, rhs: Expr) -> Expr {
        Expr::Bin {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        }
    }

    #[test]
    fn precedence_mul_over_add() {
        assert_eq!(
            parse("2+3*4").unwrap(),
            bin(BinOp::Add, n("2"), bin(BinOp::Mul, n("3"), n("4")))
        );
    }

    #[test]
    fn parentheses_group() {
        assert_eq!(
            parse("(2+3)*4").unwrap(),
            bin(BinOp::Mul, bin(BinOp::Add, n("2"), n("3")), n("4"))
        );
    }

    #[test]
    fn mul_div_left_associative() {
        assert_eq!(
            parse("8/2*4").unwrap(),
            bin(BinOp::Mul, bin(BinOp::Div, n("8"), n("2")), n("4"))
        );
    }

    #[test]
    fn pow_right_associative() {
        assert_eq!(
            parse("2^3^2").unwrap(),
            bin(BinOp::Pow, n("2"), bin(BinOp::Pow, n("3"), n("2")))
        );
    }

    #[test]
    fn unary_minus_looser_than_pow() {
        // TI-84: -2^2 = -4, i.e. -(2^2)
        assert_eq!(
            parse("-2^2").unwrap(),
            Expr::Neg(Box::new(bin(BinOp::Pow, n("2"), n("2"))))
        );
    }

    #[test]
    fn unary_minus_in_pow_exponent() {
        assert_eq!(
            parse("2^-3").unwrap(),
            bin(BinOp::Pow, n("2"), Expr::Neg(Box::new(n("3"))))
        );
    }

    #[test]
    fn percent_postfix() {
        assert_eq!(parse("50%").unwrap(), Expr::Percent(Box::new(n("50"))));
    }

    #[test]
    fn percent_in_addition() {
        // TI-84: 200+10% = 200.1, i.e. 200 + (10%)
        assert_eq!(
            parse("200+10%").unwrap(),
            bin(BinOp::Add, n("200"), Expr::Percent(Box::new(n("10"))))
        );
    }

    #[test]
    fn percent_binds_tighter_than_pow() {
        // TI-84: 4^50% = 4^(0.5) = 2
        assert_eq!(
            parse("4^50%").unwrap(),
            bin(BinOp::Pow, n("4"), Expr::Percent(Box::new(n("50"))))
        );
    }

    #[test]
    fn unary_minus_applies_to_percent() {
        assert_eq!(
            parse("-50%").unwrap(),
            Expr::Neg(Box::new(Expr::Percent(Box::new(n("50")))))
        );
    }

    #[test]
    fn identifier() {
        assert_eq!(parse("pi").unwrap(), Expr::Ident("pi".into()));
    }

    #[test]
    fn empty_expression() {
        assert_eq!(parse(""), Err(CalcError::EmptyExpression));
        assert_eq!(parse("   "), Err(CalcError::EmptyExpression));
    }

    #[test]
    fn incomplete_expression() {
        assert_eq!(parse("2+"), Err(CalcError::UnexpectedEnd));
        assert_eq!(parse("(2+3"), Err(CalcError::UnexpectedEnd));
    }

    #[test]
    fn trailing_tokens_rejected() {
        // No implicit multiplication in v0.1.
        assert_eq!(
            parse("2 3"),
            Err(CalcError::Unexpected {
                found: "3".into(),
                position: 2
            })
        );
    }

    #[test]
    fn leading_rparen_rejected() {
        assert_eq!(
            parse(")"),
            Err(CalcError::Unexpected {
                found: ")".into(),
                position: 0
            })
        );
    }

    #[test]
    fn depth_limit_rejects_nested_parens() {
        // A `max_depth` of 2 allows the top-level frame plus one nesting
        // level; a second nesting level is rejected.
        let limits = Limits { max_depth: 2 };
        assert!(parse_with_limits("(1)", limits).is_ok());
        assert_eq!(
            parse_with_limits("((1))", limits),
            Err(CalcError::ExpressionTooDeep { depth: 2 })
        );
    }

    #[test]
    fn depth_limit_rejects_long_pow_chains() {
        // Right-associative `^` nests one parser frame per operand, so a
        // 302-operand chain overflows the default limit.
        let mut chain = String::from("2");
        for _ in 0..301 {
            chain.push_str("^2");
        }
        assert!(matches!(
            parse_with_limits(&chain, Limits::default()),
            Err(CalcError::ExpressionTooDeep {
                depth: DEFAULT_MAX_DEPTH
            })
        ));
        // A chain within the limit still parses.
        let mut ok_chain = String::from("2");
        for _ in 0..100 {
            ok_chain.push_str("^2");
        }
        assert!(parse_with_limits(&ok_chain, Limits::default()).is_ok());
    }

    #[test]
    fn depth_limit_rejects_unary_chains() {
        // Each unary minus nests one parser frame via its operand.
        let deep = format!("{}1", "-".repeat(300));
        assert!(matches!(
            parse_with_limits(&deep, Limits { max_depth: 100 }),
            Err(CalcError::ExpressionTooDeep { .. })
        ));
        let shallow = format!("{}1", "-".repeat(50));
        assert!(parse_with_limits(&shallow, Limits { max_depth: 100 }).is_ok());
    }

    #[test]
    fn depth_guard_does_not_punish_flat_expressions() {
        // Left-associative chains iterate within one frame, so breadth is
        // not bounded by the depth guard (input length is capped by the app).
        let mut input = String::from("1");
        for _ in 0..500 {
            input.push_str("+1");
        }
        assert!(parse_with_limits(&input, Limits::default()).is_ok());
    }
}
