//! Pratt parser: turns tokens into an expression tree.
//!
//! Precedence and associativity match the TI-84 (verified against the
//! TI-84 guidebook order-of-operations table, the CE EOS webhelp, and
//! toolbox365): `+ -` lowest (left-assoc), `* /` (left-assoc), `nPr`/`nCr`
//! (left-assoc, research item 4), `^` (right-assoc), postfix `%`/`!`
//! tightest, unary minus looser than `^`. Implied multiplication
//! (`2pi`, `2(3+4)`, research item 11) is inserted as explicit `*` by a
//! token-stream pre-pass.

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
    /// `nPr` (permutations, TI-84 infix operator)
    NPr,
    /// `nCr` (combinations, TI-84 infix operator)
    NCr,
}

/// An expression tree. Number literals stay as source text so any numeric
/// domain can interpret them (D-008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// A numeric literal, e.g. `"1.5"`.
    Number(String),
    /// An identifier, e.g. `"pi"`, `"e"`, `"ans"` (already lowercased).
    Ident(String),
    /// A function call, e.g. `sin(30)`, `nthroot(3, 8)`. The name is
    /// already lowercased; arity was checked at parse time.
    Call {
        /// The function name.
        name: String,
        /// The argument expressions, left to right.
        args: Vec<Expr>,
    },
    /// Postfix factorial: `3!`.
    Fact(Box<Expr>),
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
/// (lbp 4), `nPr`/`nCr` (lbp 3) and `*`/`/` (lbp 2) bind inside the
/// operand (`-2^2` = -(2^2) = -4, `-2nPr3` = -(2nPr3)) while postfix
/// `%`/`!` (lbp 5) also bind inside (`-50%` = -(50%), `-3!` = -(3!)).
const UNARY_MINUS_OPERAND_MIN_BP: u8 = 2;

/// Binding powers: (lbp, rbp). Left-associative ops use rbp = lbp + 1;
/// right-associative `^` uses rbp = lbp. `nPr`/`nCr` sit between `^` and
/// `*` per the TI-84 EOS order-of-operations table (research item 4).
fn infix(token: &Token) -> Option<(BinOp, u8, u8)> {
    match token {
        Token::Plus => Some((BinOp::Add, 1, 2)),
        Token::Minus => Some((BinOp::Sub, 1, 2)),
        Token::Star => Some((BinOp::Mul, 2, 3)),
        Token::Slash => Some((BinOp::Div, 2, 3)),
        // `npr`/`ncr` are reserved identifiers (never variables), so they
        // are recognised here by name rather than as dedicated tokens.
        Token::Ident(name) if name == "npr" => Some((BinOp::NPr, 3, 4)),
        Token::Ident(name) if name == "ncr" => Some((BinOp::NCr, 3, 4)),
        Token::Caret => Some((BinOp::Pow, 4, 4)),
        _ => None,
    }
}

/// Binding power of the postfix tier: `%` and `!`, tightest of all.
const POSTFIX_LBP: u8 = 5;

/// Inclusive (min, max) argument counts for callable function names. A
/// known name immediately followed by `(` is a call; any other identifier
/// is a value. `npr`/`ncr` are infix operators, not calls, and `round`
/// accepts one or two arguments (research item 9).
fn arity(name: &str) -> Option<(usize, usize)> {
    Some(match name {
        "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "ln" | "log" | "exp" | "sqrt"
        | "abs" | "int" => (1, 1),
        "round" => (1, 2),
        "min" | "max" | "nthroot" => (2, 2),
        _ => return None,
    })
}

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
            // Postfix tier (tightest): `%` and `!` chain left-to-right at
            // the same level, so `5!%` is (5!)%.
            if matches!(token, Token::Percent | Token::Fact) {
                // Tier guard, currently unreachable (review M-1): no infix op
                // binds at or above POSTFIX_LBP, so `min_bp` never reaches 5.
                // Kept because it mirrors the infix path's `lbp < min_bp`
                // check — a future tighter-binding op must not swallow the
                // postfix operators.
                if POSTFIX_LBP < min_bp {
                    break;
                }
                // Postfix ops apply to the result so far, so chained
                // percents nest: `50%%` is (50/100)/100 = 0.005 (D-014).
                // The TI-84's behaviour for repeated percents is not
                // documented and was not verified; kept as-is pending a
                // citable reference.
                // Read the token kind before advancing so the borrow from
                // `peek()` ends before `self.pos` is mutated.
                let is_fact = matches!(token, Token::Fact);
                self.pos += 1;
                lhs = if is_fact {
                    Expr::Fact(Box::new(lhs))
                } else {
                    Expr::Percent(Box::new(lhs))
                };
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
                // `npr`/`ncr` are reserved operator names (research item
                // 4), never values or variables: using one where an operand
                // is expected is a syntax error.
                if name == "npr" || name == "ncr" {
                    return Err(CalcError::Unexpected {
                        found: name,
                        position,
                    });
                }
                self.pos += 1;
                // A known function name followed by `(` is a call (TI-84
                // prefix syntax). Unknown names stay identifiers, so
                // `foo(2)` is a syntax error (trailing `(`) rather than a
                // call to something undefined.
                if let Some((lo, hi)) = arity(&name)
                    && matches!(self.peek(), Some((Token::LParen, _)))
                {
                    self.pos += 1;
                    let args = self.parse_call_args()?;
                    if args.len() < lo || args.len() > hi {
                        return Err(CalcError::WrongArgumentCount {
                            name,
                            expected: (lo, hi),
                            found: args.len(),
                        });
                    }
                    return Ok(Expr::Call { name, args });
                }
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

    /// Parse the argument list of a call: the opening `(` is already
    /// consumed. Expressions are separated by commas; an empty list is
    /// allowed (the arity check in [`Parser::parse_prefix`] then rejects
    /// it for functions that need arguments). Each argument recurses
    /// through [`Parser::parse_expr`], so the depth guard covers nested
    /// calls.
    fn parse_call_args(&mut self) -> Result<Vec<Expr>, CalcError> {
        let mut args = Vec::new();
        if matches!(self.peek(), Some((Token::RParen, _))) {
            self.pos += 1;
            return Ok(args);
        }
        loop {
            args.push(self.parse_expr(0)?);
            match self.peek().cloned() {
                Some((Token::Comma, _)) => self.pos += 1,
                Some((Token::RParen, _)) => {
                    self.pos += 1;
                    break;
                }
                Some((token, position)) => {
                    return Err(CalcError::Unexpected {
                        found: token.describe(),
                        position,
                    });
                }
                None => return Err(CalcError::UnexpectedEnd),
            }
        }
        Ok(args)
    }
}

/// Insert explicit `*` tokens for implied multiplication (research item
/// 11) into the token stream. The comparison is always between adjacent
/// *original* tokens, so inserted stars never chain or interact.
fn insert_implicit_multiplication(tokens: &[(Token, usize)]) -> Vec<(Token, usize)> {
    let mut out: Vec<(Token, usize)> = Vec::with_capacity(tokens.len());
    for (index, (token, position)) in tokens.iter().enumerate() {
        if index > 0 && implicit_mult_between(&tokens[index - 1].0, token) {
            // The inserted `*` carries the right-hand token's position.
            out.push((Token::Star, *position));
        }
        out.push((token.clone(), *position));
    }
    out
}

/// Whether an implied `*` belongs between the adjacent tokens `left` and
/// `right`. The left side must be a complete value — number, `)`, or a
/// postfix `%`/`!` result — and the right side the start of an operand:
/// `(`, a number, or an identifier that is not the reserved operator
/// name. Identifier → number deliberately does not fire: `e5` stays a
/// syntax error, which is what keeps `2e5` unambiguously one scientific
/// literal (design call 6).
fn implicit_mult_between(left: &Token, right: &Token) -> bool {
    let left_is_value = matches!(
        left,
        Token::Number(_) | Token::RParen | Token::Percent | Token::Fact
    );
    let right_starts_operand = match right {
        Token::LParen | Token::Number(_) => true,
        Token::Ident(name) => name != "npr" && name != "ncr",
        _ => false,
    };
    left_is_value && right_starts_operand
}

/// Parse `input` into an expression tree with the default limits.
pub fn parse(input: &str) -> Result<Expr, CalcError> {
    parse_with_limits(input, Limits::default())
}

/// Parse `input` into an expression tree, enforcing `limits`.
pub fn parse_with_limits(input: &str, limits: Limits) -> Result<Expr, CalcError> {
    let raw_tokens = tokenize_with_positions(input)?;
    if raw_tokens.is_empty() {
        return Err(CalcError::EmptyExpression);
    }
    let tokens = insert_implicit_multiplication(&raw_tokens);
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
        // A `)` cannot follow a complete expression (no implicit mult with
        // `)`, which is not an operand start).
        assert_eq!(
            parse("2 )"),
            Err(CalcError::Unexpected {
                found: ")".into(),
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

    // --- v0.2: function calls, factorial, nPr/nCr, implicit mult ---

    fn call(name: &str, args: Vec<Expr>) -> Expr {
        Expr::Call {
            name: name.into(),
            args,
        }
    }

    #[test]
    fn function_call_parses() {
        assert_eq!(parse("sin(30)").unwrap(), call("sin", vec![n("30")]));
        assert_eq!(
            parse("sin (30)").unwrap(),
            call("sin", vec![n("30")]),
            "space between name and `(` is still a call"
        );
    }

    #[test]
    fn function_call_two_args() {
        assert_eq!(
            parse("min(1,2)").unwrap(),
            call("min", vec![n("1"), n("2")])
        );
        assert_eq!(
            parse("nthroot(3, 8)").unwrap(),
            call("nthroot", vec![n("3"), n("8")])
        );
    }

    #[test]
    fn nested_calls() {
        assert_eq!(
            parse("sin(cos(0))").unwrap(),
            call("sin", vec![call("cos", vec![n("0")])])
        );
    }

    #[test]
    fn unknown_ident_before_lparen_is_not_a_call() {
        // `a(2)` is not implicit multiplication (design call 6: the left
        // side of implied `*` is a complete value — number, `)`, postfix —
        // never an identifier), so the `(` is trailing and rejected.
        assert_eq!(
            parse("a(2)"),
            Err(CalcError::Unexpected {
                found: "(".into(),
                position: 1
            })
        );
    }

    #[test]
    fn function_arity_enforced() {
        assert_eq!(
            parse("sin(1,2)"),
            Err(CalcError::WrongArgumentCount {
                name: "sin".into(),
                expected: (1, 1),
                found: 2
            })
        );
        assert_eq!(
            parse("min(1)"),
            Err(CalcError::WrongArgumentCount {
                name: "min".into(),
                expected: (2, 2),
                found: 1
            })
        );
        assert_eq!(
            parse("round(1,2,3)"),
            Err(CalcError::WrongArgumentCount {
                name: "round".into(),
                expected: (1, 2),
                found: 3
            })
        );
        assert_eq!(
            parse("sin()"),
            Err(CalcError::WrongArgumentCount {
                name: "sin".into(),
                expected: (1, 1),
                found: 0
            })
        );
        // `round` accepts 1 or 2 arguments.
        assert!(parse("round(2)").is_ok());
        assert!(parse("round(2,3)").is_ok());
    }

    #[test]
    fn factorial_postfix() {
        assert_eq!(parse("3!").unwrap(), Expr::Fact(Box::new(n("3"))));
    }

    #[test]
    fn factorial_percent_chain() {
        // Postfix ops chain left-to-right at the same tier: (5!)%.
        assert_eq!(
            parse("5!%").unwrap(),
            Expr::Percent(Box::new(Expr::Fact(Box::new(n("5")))))
        );
        assert_eq!(
            parse("50%2").unwrap(),
            bin(BinOp::Mul, Expr::Percent(Box::new(n("50"))), n("2"),),
            "implicit mult after postfix % (design call 6)"
        );
    }

    #[test]
    fn negative_factorial_is_neg_of_fact() {
        // TI-84: -3! = -(3!) = -6.
        assert_eq!(
            parse("-3!").unwrap(),
            Expr::Neg(Box::new(Expr::Fact(Box::new(n("3")))))
        );
    }

    #[test]
    fn npr_ncr_precedence_between_pow_and_mul() {
        // TI-84 EOS (research S4): nPr/nCr sit between ^ and * (÷).
        // 2+3nPr4 = 2 + (3nPr4)
        assert_eq!(
            parse("2+3nPr4").unwrap(),
            bin(BinOp::Add, n("2"), bin(BinOp::NPr, n("3"), n("4")),)
        );
        // 2*3nPr4 = 2 * (3nPr4)
        assert_eq!(
            parse("2*3nPr4").unwrap(),
            bin(BinOp::Mul, n("2"), bin(BinOp::NPr, n("3"), n("4")),)
        );
        // 2^3nPr4 = (2^3) nPr 4
        assert_eq!(
            parse("2^3nPr4").unwrap(),
            bin(BinOp::NPr, bin(BinOp::Pow, n("2"), n("3")), n("4"),)
        );
    }

    #[test]
    fn npr_ncr_case_and_spaces() {
        // Identifiers are lowercased at lex time, so nPr/NPR/npr agree, and
        // surrounding whitespace is irrelevant.
        assert_eq!(parse("5 nCr 2").unwrap(), bin(BinOp::NCr, n("5"), n("2")));
        assert_eq!(parse("5NPR2").unwrap(), bin(BinOp::NPr, n("5"), n("2")));
        assert_eq!(
            parse("2nPr3nPr4").unwrap(),
            bin(BinOp::NPr, bin(BinOp::NPr, n("2"), n("3")), n("4"),),
            "left-associative within the tier"
        );
    }

    #[test]
    fn npr_is_not_an_operand() {
        // `2npr` does not become `2 * npr`: npr/ncr are reserved operator
        // names, excluded from the implicit-mult right-hand set, so the
        // parser expects an operand after the operator and hits end of input.
        assert_eq!(parse("2npr"), Err(CalcError::UnexpectedEnd));
        // A bare reserved name where an operand is expected is a syntax
        // error, never a variable lookup or value.
        assert_eq!(
            parse("npr"),
            Err(CalcError::Unexpected {
                found: "npr".into(),
                position: 0
            })
        );
    }

    #[test]
    fn implicit_mul_number_ident() {
        // ROADMAP example: 2π.
        assert_eq!(
            parse("2π").unwrap(),
            bin(BinOp::Mul, n("2"), Expr::Ident("pi".into()))
        );
        assert_eq!(
            parse("2pi").unwrap(),
            bin(BinOp::Mul, n("2"), Expr::Ident("pi".into()))
        );
        // 3 sin(30): the call binds, then implicit mult.
        assert_eq!(
            parse("3sin(30)").unwrap(),
            bin(BinOp::Mul, n("3"), call("sin", vec![n("30")]))
        );
        // 2Ans (TI-84 implied multiplication with Ans).
        assert_eq!(
            parse("2Ans").unwrap(),
            bin(BinOp::Mul, n("2"), Expr::Ident("ans".into()))
        );
    }

    #[test]
    fn implicit_mul_number_paren() {
        // ROADMAP example: 2(3+4).
        assert_eq!(
            parse("2(3+4)").unwrap(),
            bin(BinOp::Mul, n("2"), bin(BinOp::Add, n("3"), n("4")))
        );
        assert_eq!(parse("2(3)").unwrap(), bin(BinOp::Mul, n("2"), n("3")));
    }

    #[test]
    fn implicit_mul_rparen_ident() {
        // sin(30)cos(45) chains via implied mult after `)`.
        assert_eq!(
            parse("(2+1)pi").unwrap(),
            bin(
                BinOp::Mul,
                bin(BinOp::Add, n("2"), n("1")),
                Expr::Ident("pi".into())
            )
        );
        assert_eq!(parse("(2)(3)").unwrap(), bin(BinOp::Mul, n("2"), n("3")));
    }

    #[test]
    fn implicit_mul_postfix_operand() {
        // A postfix result is a complete value: 5!2 = (5!) * 2.
        assert_eq!(
            parse("5!2").unwrap(),
            bin(BinOp::Mul, Expr::Fact(Box::new(n("5"))), n("2"))
        );
    }

    #[test]
    fn implicit_mul_number_number() {
        // Design call 6: number followed by number is implied multiplication
        // (supersedes v0.1's no-implicit-mult pin on "2 3").
        assert_eq!(parse("2 3").unwrap(), bin(BinOp::Mul, n("2"), n("3")));
    }

    #[test]
    fn implicit_mul_skips_ident_to_number() {
        // Design call 6: identifier → number does NOT fire. `e5` lexes as
        // Ident("e") + Number("5") (idents consume letters only), and the
        // stray number is a syntax error — this is what keeps `2e5` (one
        // scientific literal) unambiguous.
        assert_eq!(
            parse("e5"),
            Err(CalcError::Unexpected {
                found: "5".into(),
                position: 1
            })
        );
    }

    #[test]
    fn call_depth_counted() {
        // Call arguments recurse through parse_expr, so the depth guard
        // covers nested calls like every other construct.
        let limits = Limits { max_depth: 2 };
        assert!(parse_with_limits("sin(1)", limits).is_ok());
        assert_eq!(
            parse_with_limits("sin(sin(1))", limits),
            Err(CalcError::ExpressionTooDeep { depth: 2 })
        );
    }
}
