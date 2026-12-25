//! Pratt parser: turns tokens into an expression tree.
//!
//! Precedence follows the TI-84: `+ -`, then `* /` (including implied
//! multiplication), then `nPr nCr`, then right-associative `^`, then postfix
//! `% !`. Unary minus sits between `* /` and `nPr nCr`, so `-2^2` is −4. `√` binds
//! tighter than `^`, as its bar would end there: `√2^2` is 2 and `√4!` is √24.

use crate::calculus::{Calculus, Operation, Order};
use crate::domain::Domain;
use crate::error::CalcError;
use crate::function::Function;
use crate::tokenizer::{Spanned, Token, tokenize};

/// A prefix or postfix operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    /// Divides by 100: `200+10%` is 200.1.
    Percent,
    Factorial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    /// `nPr`
    Permutations,
    /// `nCr`
    Combinations,
}

/// An expression tree over a domain's values. Literals and constants are
/// already converted, so evaluating a tree repeatedly never re-parses text.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr<V> {
    Value(V),
    /// A name to resolve at evaluation time: lowercase, or a constant's `{name}`.
    Variable {
        name: String,
        position: usize,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expr<V>>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<Expr<V>>,
        rhs: Box<Expr<V>>,
    },
    Call {
        function: Function,
        args: Vec<Expr<V>>,
    },
    /// Boxed to keep the others small.
    Calculus(Box<Calculus<V>>),
}

impl<V> Expr<V> {
    pub fn binary(op: BinaryOp, lhs: Self, rhs: Self) -> Self {
        Self::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        }
    }

    fn unary(op: UnaryOp, operand: Self) -> Self {
        Self::Unary {
            op,
            operand: Box::new(operand),
        }
    }

    /// A variable that is not from the input.
    pub fn variable(name: &str) -> Self {
        Self::Variable {
            name: name.to_string(),
            position: 0,
        }
    }

    pub fn calculus(body: Self, variable: &str, operation: Operation<V>) -> Self {
        Self::Calculus(Box::new(Calculus::new(body, variable, operation)))
    }

    /// Replace every variable that `value` knows by its value, so evaluating
    /// the tree many times does not look the name up again.
    pub fn bind(&mut self, value: &dyn Fn(&str) -> Option<V>) {
        match self {
            Self::Value(_) => {}
            Self::Variable { name, .. } => {
                if let Some(value) = value(name) {
                    *self = Self::Value(value);
                }
            }
            Self::Unary { operand, .. } => operand.bind(value),
            Self::Binary { lhs, rhs, .. } => {
                lhs.bind(value);
                rhs.bind(value);
            }
            Self::Call { args, .. } => args.iter_mut().for_each(|arg| arg.bind(value)),
            Self::Calculus(calculus) => calculus.bind(value),
        }
    }

    /// Fail on the first variable that `known` does not accept.
    pub fn check_variables(&self, known: &dyn Fn(&str) -> bool) -> Result<(), CalcError> {
        match self {
            Self::Value(_) => Ok(()),
            Self::Variable { name, .. } if known(name) => Ok(()),
            Self::Variable { name, position } => Err(CalcError::UnknownIdentifier {
                name: name.clone(),
                position: *position,
            }),
            Self::Unary { operand, .. } => operand.check_variables(known),
            Self::Binary { lhs, rhs, .. } => {
                lhs.check_variables(known)?;
                rhs.check_variables(known)
            }
            Self::Call { args, .. } => args.iter().try_for_each(|arg| arg.check_variables(known)),
            Self::Calculus(calculus) => calculus.check_variables(known),
        }
    }

    /// The same tree with other values.
    pub(crate) fn try_map<W>(
        &self,
        convert: &dyn Fn(&V) -> Result<W, CalcError>,
    ) -> Result<Expr<W>, CalcError> {
        Ok(match self {
            Self::Value(value) => Expr::Value(convert(value)?),
            Self::Variable { name, position } => Expr::Variable {
                name: name.clone(),
                position: *position,
            },
            Self::Unary { op, operand } => Expr::unary(*op, operand.try_map(convert)?),
            Self::Binary { op, lhs, rhs } => {
                Expr::binary(*op, lhs.try_map(convert)?, rhs.try_map(convert)?)
            }
            Self::Call { function, args } => Expr::Call {
                function: *function,
                args: args
                    .iter()
                    .map(|arg| arg.try_map(convert))
                    .collect::<Result<_, _>>()?,
            },
            Self::Calculus(calculus) => Expr::Calculus(Box::new(calculus.try_map(convert)?)),
        })
    }
}

/// Default limit on expression nesting.
pub const DEFAULT_MAX_DEPTH: usize = 256;

/// Largest nesting limit honoured. Parsing and evaluation recurse, so an
/// unbounded limit would let a long input overflow the stack.
pub const MAX_DEPTH_LIMIT: usize = 512;

/// Highest tree accepted. Flat chains such as `1+1+1` are no nesting to a reader, but
/// evaluating them recurses all the same. This is enough for the longest input line.
const MAX_HEIGHT: usize = 1024;

/// Highest function in a derivative or an integral, whose values are larger. Only a chain
/// of postfix operators could get there within an input line.
const MAX_FUNCTION_HEIGHT: usize = MAX_HEIGHT / 2;

/// Levels of a tree that take as much of the stack as one derivative or integral.
const CALCULUS_HEIGHT: usize = 8;

/// Binding power of unary minus's operand.
const NEG_OPERAND_POWER: u8 = 2;

/// Binding power of the operand of `√`, above every infix operator.
const ROOT_OPERAND_POWER: u8 = 5;

/// Operator with its left and right binding powers. Equal powers make `^`
/// right-associative.
fn infix(token: &Token) -> Option<(BinaryOp, u8, u8)> {
    Some(match token {
        Token::Plus => (BinaryOp::Add, 1, 2),
        Token::Minus => (BinaryOp::Sub, 1, 2),
        Token::Star => (BinaryOp::Mul, 2, 3),
        Token::Slash => (BinaryOp::Div, 2, 3),
        Token::Ident(name) if name == "npr" => (BinaryOp::Permutations, 3, 4),
        Token::Ident(name) if name == "ncr" => (BinaryOp::Combinations, 3, 4),
        Token::Caret => (BinaryOp::Pow, 4, 4),
        _ => return None,
    })
}

/// Parse `input` in domain `D`. Parentheses left open at the end of the input
/// are closed implicitly, as on the TI-84.
pub fn parse<D: Domain>(input: &str, max_depth: usize) -> Result<Expr<D::Constant>, CalcError> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Err(CalcError::EmptyExpression);
    }
    let mut parser = Parser::<D> {
        tokens: &tokens,
        next: 0,
        depth: 0,
        height: 0,
        max_depth: max_depth.min(MAX_DEPTH_LIMIT),
        domain: std::marker::PhantomData,
    };
    let expr = parser.expression(0)?;
    match parser.peek() {
        None => Ok(expr),
        Some(_) => Err(parser.unexpected()),
    }
}

struct Parser<'a, D> {
    tokens: &'a [Spanned],
    next: usize,
    depth: usize,
    /// The height of the tree that was parsed last.
    height: usize,
    max_depth: usize,
    domain: std::marker::PhantomData<D>,
}

impl<'a, D: Domain> Parser<'a, D> {
    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.next).map(|(token, _)| token)
    }

    /// Consume the next token if it is `expected`.
    fn accept(&mut self, expected: &Token) -> bool {
        let found = self.peek() == Some(expected);
        self.next += usize::from(found);
        found
    }

    /// The error for the next token not fitting here.
    fn unexpected(&self) -> CalcError {
        match self.tokens.get(self.next) {
            Some((token, position)) => CalcError::Unexpected {
                found: token.describe(),
                position: *position,
            },
            None => CalcError::UnexpectedEnd,
        }
    }

    /// Consume a `)`, which the end of the input stands in for.
    fn close_paren(&mut self) -> Result<(), CalcError> {
        if self.accept(&Token::RParen) || self.peek().is_none() {
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    /// Parse operators binding at least as tightly as `min_power`. All
    /// recursion passes through here, so one check bounds the depth.
    fn expression(&mut self, min_power: u8) -> Result<Expr<D::Constant>, CalcError> {
        if self.depth >= self.max_depth {
            return Err(CalcError::ExpressionTooDeep {
                max_depth: self.max_depth,
            });
        }
        self.depth += 1;
        self.height = 0;
        let mut lhs = self.operand()?;
        while let Some(token) = self.peek() {
            // Nothing binds tighter than the postfix operators.
            let postfix = match token {
                Token::Percent => Some(UnaryOp::Percent),
                Token::Fact => Some(UnaryOp::Factorial),
                _ => None,
            };
            if let Some(op) = postfix {
                self.next += 1;
                lhs = Expr::unary(op, lhs);
                self.grow(self.height)?;
                continue;
            }
            let explicit = infix(token);
            let Some((op, left_power, right_power)) =
                explicit.or_else(|| self.implied_multiplication(token))
            else {
                break;
            };
            if left_power < min_power {
                break;
            }
            self.next += usize::from(explicit.is_some());
            let height = self.height;
            lhs = Expr::binary(op, lhs, self.expression(right_power)?);
            self.grow(height)?;
        }
        self.depth -= 1;
        Ok(lhs)
    }

    /// The tree parsed last is now next to another one, below the same operation.
    fn grow(&mut self, height: usize) -> Result<(), CalcError> {
        self.height = self.height.max(height) + 1;
        if self.height > MAX_HEIGHT {
            return Err(CalcError::ExpressionTooDeep {
                max_depth: MAX_HEIGHT,
            });
        }
        Ok(())
    }

    /// Two adjacent operands multiply: `2π`, `2(3+4)`, `x(x+1)`. A name
    /// followed by a number does not, so `x2` stays an error instead of
    /// silently meaning 2x.
    fn implied_multiplication(&self, token: &Token) -> Option<(BinaryOp, u8, u8)> {
        let multiplies = match token {
            Token::LParen | Token::Root | Token::Ident(_) => true,
            Token::Number(_) => !matches!(self.tokens[self.next - 1].0, Token::Ident(_)),
            _ => false,
        };
        if multiplies {
            infix(&Token::Star)
        } else {
            None
        }
    }

    fn operand(&mut self) -> Result<Expr<D::Constant>, CalcError> {
        let Some((token, position)) = self.tokens.get(self.next) else {
            return Err(CalcError::UnexpectedEnd);
        };
        if infix(token).is_some() && *token != Token::Minus {
            return Err(self.unexpected());
        }
        match token {
            Token::Number(text) => {
                self.next += 1;
                Self::number(text, *position)
            }
            Token::Ident(name) => {
                self.next += 1;
                self.named(name, *position)
            }
            Token::Minus => {
                self.next += 1;
                let operand = self.expression(NEG_OPERAND_POWER)?;
                self.grow(0)?;
                Ok(Expr::unary(UnaryOp::Neg, operand))
            }
            Token::Root => {
                self.next += 1;
                let radicand = self.expression(ROOT_OPERAND_POWER)?;
                self.grow(0)?;
                Ok(Expr::Call {
                    function: Function::Sqrt,
                    args: vec![radicand],
                })
            }
            Token::LParen => {
                self.next += 1;
                let inner = self.expression(0)?;
                self.close_paren()?;
                Ok(inner)
            }
            _ => Err(self.unexpected()),
        }
    }

    // The next two are functions of their own to keep the stack frames of the ones that
    // recurse small.

    fn number(text: &str, position: usize) -> Result<Expr<D::Constant>, CalcError> {
        D::literal(text)
            .map(Expr::Value)
            .ok_or_else(|| CalcError::InvalidNumber {
                text: text.to_string(),
                position,
            })
    }

    fn constant(name: &str) -> Option<Result<Expr<D::Constant>, CalcError>> {
        let (value, name) = match name {
            "pi" => (D::pi(), "pi"),
            "e" => (D::e(), "e"),
            // Without an imaginary unit it is a variable.
            "i" => return D::imaginary_unit().map(|unit| Ok(Expr::Value(unit))),
            _ => return None,
        };
        let value = value.map(Expr::Value);
        Some(value.ok_or(CalcError::UnsupportedConstant { name }))
    }

    /// A constant, a function call, or a variable.
    fn named(&mut self, name: &str, position: usize) -> Result<Expr<D::Constant>, CalcError> {
        if let Some(constant) = Self::constant(name) {
            return constant;
        }
        if let Some(function) = Function::from_name(name)
            && self.accept(&Token::LParen)
        {
            let args = self.arguments()?;
            function.check_arity(args.len())?;
            return Ok(Expr::Call { function, args });
        }
        if matches!(name, "deriv" | "integral") && self.accept(&Token::LParen) {
            return self.calculus(name == "integral");
        }
        Ok(Expr::Variable {
            name: name.to_string(),
            position,
        })
    }

    /// What follows `deriv(` or `integral(`. The second argument is a name and not a
    /// value, so every mistake here has a place in the input.
    fn calculus(&mut self, is_integral: bool) -> Result<Expr<D::Constant>, CalcError> {
        let body = self.expression(0)?;
        let mut height = self.height;
        if height > MAX_FUNCTION_HEIGHT {
            return Err(CalcError::ExpressionTooDeep {
                max_depth: MAX_FUNCTION_HEIGHT,
            });
        }
        self.comma()?;
        let place = self.next;
        let name = match self.operand()? {
            Expr::Variable { name, .. } if !name.starts_with('{') => name,
            _ => {
                self.next = place;
                return Err(self.unexpected());
            }
        };
        self.comma()?;
        let first = self.expression(0)?;
        height = height.max(self.height);
        let operation = if is_integral {
            self.comma()?;
            Operation::Integral {
                from: first,
                to: self.expression(0)?,
            }
        } else {
            Operation::Derivative {
                order: self.order()?,
                at: first,
            }
        };
        self.close_paren()?;
        self.grow(height + CALCULUS_HEIGHT)?;
        Ok(Expr::calculus(body, &name, operation))
    }

    /// `, 2` for a second derivative, or nothing.
    fn order(&mut self) -> Result<Order, CalcError> {
        if !self.accept(&Token::Comma) {
            return Ok(Order::First);
        }
        for (text, order) in [("1", Order::First), ("2", Order::Second)] {
            if self.accept(&Token::Number(text.to_string())) {
                return Ok(order);
            }
        }
        Err(self.unexpected())
    }

    fn comma(&mut self) -> Result<(), CalcError> {
        if self.accept(&Token::Comma) {
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    /// Comma-separated arguments up to the closing `)`.
    fn arguments(&mut self) -> Result<Vec<Expr<D::Constant>>, CalcError> {
        let mut args = Vec::new();
        if self.accept(&Token::RParen) {
            return Ok(args);
        }
        let mut height = 0;
        loop {
            args.push(self.expression(0)?);
            self.grow(height)?;
            height = self.height - 1;
            if !self.accept(&Token::Comma) {
                self.close_paren()?;
                return Ok(args);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::FloatDomain;

    /// Render a tree as an s-expression, so expected trees stay readable.
    fn show(expr: &Expr<f64>) -> String {
        match expr {
            Expr::Value(v) => v.to_string(),
            Expr::Variable { name, .. } => name.clone(),
            Expr::Unary { op, operand } => format!("({op:?} {})", show(operand)),
            Expr::Binary { op, lhs, rhs } => format!("({op:?} {} {})", show(lhs), show(rhs)),
            Expr::Call { function, args } => {
                let args: Vec<_> = args.iter().map(show).collect();
                format!("({function:?} {})", args.join(" "))
            }
            Expr::Calculus(calculus) => {
                let (body, variable) = (show(&calculus.function.body), &calculus.function.variable);
                match &calculus.operation {
                    Operation::Derivative { order, at } => {
                        format!("({order:?} {body} {variable} {})", show(at))
                    }
                    Operation::Integral { from, to } => {
                        format!("(Integral {body} {variable} {} {})", show(from), show(to))
                    }
                }
            }
        }
    }

    fn tree(input: &str) -> String {
        show(&parse::<FloatDomain>(input, DEFAULT_MAX_DEPTH).unwrap())
    }

    fn error(input: &str) -> CalcError {
        parse::<FloatDomain>(input, DEFAULT_MAX_DEPTH).unwrap_err()
    }

    #[track_caller]
    fn check(cases: &[(&str, &str)]) {
        for (input, expected) in cases {
            assert_eq!(tree(input), *expected, "{input}");
        }
    }

    #[test]
    fn precedence_and_associativity() {
        check(&[
            ("2+3*4", "(Add 2 (Mul 3 4))"),
            ("(2+3)*4", "(Mul (Add 2 3) 4)"),
            ("8/2*4", "(Mul (Div 8 2) 4)"),
            ("2^3^2", "(Pow 2 (Pow 3 2))"),
            ("2+3nPr4", "(Add 2 (Permutations 3 4))"),
            ("2*3nPr4", "(Mul 2 (Permutations 3 4))"),
            ("2^3nPr4", "(Permutations (Pow 2 3) 4)"),
            ("5 nCr 2 NPR 1", "(Permutations (Combinations 5 2) 1)"),
        ]);
    }

    #[test]
    fn unary_operators() {
        check(&[
            ("-2^2", "(Neg (Pow 2 2))"),
            ("2^-3", "(Pow 2 (Neg 3))"),
            ("-50%", "(Neg (Percent 50))"),
            ("-3!", "(Neg (Factorial 3))"),
            ("200+10%", "(Add 200 (Percent 10))"),
            ("4^50%", "(Pow 4 (Percent 50))"),
            ("5!%", "(Percent (Factorial 5))"),
        ]);
    }

    #[test]
    fn root_signs() {
        check(&[
            ("√8", "(Sqrt 8)"),
            ("2√2/3", "(Div (Mul 2 (Sqrt 2)) 3)"),
            ("(1+√5)/2", "(Div (Add 1 (Sqrt 5)) 2)"),
            ("-√(2/3)", "(Neg (Sqrt (Div 2 3)))"),
            ("√2^2", "(Pow (Sqrt 2) 2)"),
            ("√2√3", "(Mul (Sqrt 2) (Sqrt 3))"),
            ("√√16", "(Sqrt (Sqrt 16))"),
            ("x√2x", "(Mul (Mul x (Sqrt 2)) x)"),
            ("√4!", "(Sqrt (Factorial 4))"),
            ("√sin(1)", "(Sqrt (Sin 1))"),
        ]);
        assert_eq!(error("√"), CalcError::UnexpectedEnd);
        assert_eq!(error("√*2").position(), Some(3));
    }

    #[test]
    fn calls() {
        check(&[
            ("sin (30)", "(Sin 30)"),
            ("sin(cos(0))", "(Sin (Cos 0))"),
            ("nthroot(3, 8)", "(NthRoot 3 8)"),
            ("round(2)", "(Round 2)"),
            ("round(2,3)", "(Round 2 3)"),
        ]);
        for (input, function, expected, found) in [
            ("sin(1,2)", Function::Sin, (1, 1), 2),
            ("sin()", Function::Sin, (1, 1), 0),
            ("min(1)", Function::Min, (2, 2), 1),
            ("round(1,2,3)", Function::Round, (1, 2), 3),
        ] {
            assert_eq!(
                error(input),
                CalcError::WrongArgumentCount {
                    function,
                    expected,
                    found
                }
            );
        }
    }

    #[test]
    fn implied_multiplication() {
        check(&[
            ("2ans", "(Mul 2 ans)"),
            ("2(3+4)", "(Mul 2 (Add 3 4))"),
            ("(2)(3)", "(Mul 2 3)"),
            ("3sin(30)", "(Mul 3 (Sin 30))"),
            ("5!2", "(Mul (Factorial 5) 2)"),
            ("2 3", "(Mul 2 3)"),
            ("x(x+1)", "(Mul x (Add x 1))"),
            ("2x^2", "(Mul 2 (Pow x 2))"),
            ("a b", "(Mul a b)"),
        ]);
        // A name followed by a number is a typo, not a product.
        assert_eq!(
            error("x2"),
            CalcError::Unexpected {
                found: "2".into(),
                position: 1
            }
        );
    }

    #[test]
    fn open_parentheses_close_at_the_end() {
        check(&[
            ("(2+3", "(Add 2 3)"),
            ("2*(3+(4", "(Mul 2 (Add 3 4))"),
            ("max(1,sin(2", "(Max 1 (Sin 2))"),
        ]);
        assert_eq!(error("sin("), CalcError::UnexpectedEnd);
        assert_eq!(error("(2+"), CalcError::UnexpectedEnd);
    }

    #[test]
    fn errors_carry_positions() {
        for (input, position) in [("2 )", 2), (")", 0), ("npr", 0), ("2+*3", 2), ("2π)", 3)] {
            assert_eq!(error(input).position(), Some(position), "{input}");
        }
        assert_eq!(error("2npr"), CalcError::UnexpectedEnd);
        assert_eq!(error("  "), CalcError::EmptyExpression);
    }

    #[test]
    fn bind_replaces_only_known_variables() {
        let mut expr = parse::<FloatDomain>("a*sin(x+a)-max(a,-b)", DEFAULT_MAX_DEPTH).unwrap();
        expr.bind(&|name| (name == "a").then_some(2.0));
        assert_eq!(show(&expr), "(Sub (Mul 2 (Sin (Add x 2))) (Max 2 (Neg b)))");
    }

    #[test]
    fn check_variables_reports_the_first_unknown() {
        let expr = parse::<FloatDomain>("sin(x)+pi*y!", 256).unwrap();
        assert_eq!(expr.check_variables(&|_| true), Ok(()));
        assert_eq!(
            expr.check_variables(&|name| name == "x"),
            Err(CalcError::UnknownIdentifier {
                name: "y".into(),
                position: 10
            })
        );
    }

    #[test]
    fn derivatives_and_integrals() {
        check(&[
            ("deriv(x^2,x,3)", "(First (Pow x 2) x 3)"),
            ("DERIV(x^2,X,3,1)", "(First (Pow x 2) x 3)"),
            ("2deriv(t,t,a,2", "(Mul 2 (Second t t a))"),
            ("integral(b,b,0,b)", "(Integral b b 0 b)"),
            // Without a parenthesis, they are names like any other.
            ("deriv*2", "(Mul deriv 2)"),
        ]);
        for (input, position) in [
            ("deriv(x)", 7),
            ("deriv(x,2,3)", 8),
            ("deriv(x,e,3)", 8),
            ("deriv(x,{c},3)", 8),
            ("deriv(x,x+1,3)", 9),
            ("deriv(x,x,3,3)", 12),
            ("deriv(x,x,3,2,1)", 13),
            ("integral(x,x,0)", 14),
            ("integral(x,x,0,1,2)", 16),
        ] {
            assert_eq!(error(input).position(), Some(position), "{input}");
        }
        assert_eq!(error("integral(x,x,0"), CalcError::UnexpectedEnd);
    }

    #[test]
    fn a_bound_variable_is_left_alone() {
        let mut expr = parse::<FloatDomain>("x+deriv(a*x,x,x)+integral(a*t,t,t,a)", 256).unwrap();
        expr.bind(&|name| ["a", "x"].contains(&name).then_some(2.0));
        assert_eq!(
            show(&expr),
            "(Add (Add 2 (First (Mul 2 x) x 2)) (Integral (Mul 2 t) t t 2))"
        );
        let unknown = expr.check_variables(&|_| false).unwrap_err();
        assert_eq!(
            unknown.position(),
            Some(32),
            "the limit t is not the inner one"
        );
    }

    /// The main thread of iOS has 1 MB. Without optimization, stack frames are three to
    /// four times as large.
    #[test]
    fn depth_is_limited() {
        let stack = 1 << 22;
        let thread = std::thread::Builder::new().stack_size(stack);
        thread.spawn(check_depth).unwrap().join().unwrap();
    }

    fn check_depth() {
        let nested = |input: &str, max_depth| parse::<FloatDomain>(input, max_depth);
        let too_deep = Err(CalcError::ExpressionTooDeep { max_depth: 2 });
        for (shallow, deep) in [
            ("(1)", "((1))"),
            ("-1", "--1"),
            ("2^2", "2^2^2"),
            ("sin(1)", "sin(sin(1))"),
            ("√1", "√√1"),
            ("deriv(1,x,1)", "deriv(1,x,(1))"),
            ("integral(1,x,1,1)", "integral((1),x,1,1)"),
        ] {
            assert!(nested(shallow, 2).is_ok(), "{shallow}");
            assert_eq!(nested(deep, 2), too_deep, "{deep}");
        }
        // Flat chains do not nest, but they have a limit too.
        let chain = |length| nested(&format!("1{}", "+1".repeat(length)), 2);
        assert!(chain(MAX_HEIGHT).is_ok());
        let too_high = Err(CalcError::ExpressionTooDeep {
            max_depth: MAX_HEIGHT,
        });
        assert_eq!(chain(MAX_HEIGHT + 1), too_high);
        // Added up along the deepest path, wherever it runs.
        let part = "+1".repeat(MAX_HEIGHT / 2);
        for input in [
            format!("(1{part}){part}+1"),
            format!("max(1,2{part}){part}"),
            format!("deriv(1,x,1{part}){part}"),
            format!("integral(1,x,1{part},2){part}"),
        ] {
            assert_eq!(nested(&input, 9), too_high, "{input}");
        }
        assert!(nested(&format!("deriv(1{part},x,1)"), 9).is_ok());
        assert!(nested(&format!("deriv(1{part}+1,x,1)"), 9).is_err());
        assert!(nested(&format!("1{}", "+1".repeat(500)), 2).is_ok());
        // The configured limit cannot exceed what the stack can hold.
        assert_eq!(
            nested(&"sin(".repeat(5000), usize::MAX),
            Err(CalcError::ExpressionTooDeep {
                max_depth: MAX_DEPTH_LIMIT
            })
        );
    }
}
