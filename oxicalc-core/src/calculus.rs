//! Derivatives and integrals: functions of an expression rather than of values.

use crate::domain::{Domain, FloatDomain};
use crate::dual::{Dual, DualNumber};
use crate::error::CalcError;
use crate::eval::Scope;
use crate::function::Function as BuiltIn;
use crate::parser::{BinaryOp, Expr, UnaryOp};
use crate::quadrature;

/// `deriv(body, variable, at)`, with an order, or `integral(body, variable, from, to)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Calculus<V> {
    pub(crate) function: Function<V>,
    pub(crate) operation: Operation<V>,
}

/// An expression with a variable that has its meaning only there. It hides others of the
/// same name.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Function<V> {
    pub body: Expr<V>,
    pub variable: String,
    /// Steps that evaluating the body once takes, see [`crate::Effort`].
    steps: u64,
}

/// What is wanted of the function. The expressions here do not see its variable.
#[derive(Debug, Clone, PartialEq)]
pub enum Operation<V> {
    Derivative { order: Order, at: Expr<V> },
    Integral { from: Expr<V>, to: Expr<V> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    First,
    Second,
}

type Lookup<'a, V> = &'a dyn Fn(&str) -> Option<V>;
type Convert<'a, V, W> = &'a dyn Fn(&V) -> Result<W, CalcError>;

impl<V> Calculus<V> {
    pub(crate) fn new(body: Expr<V>, variable: &str, operation: Operation<V>) -> Self {
        Self {
            function: Function {
                steps: body.steps(),
                body,
                variable: variable.to_string(),
            },
            operation,
        }
    }

    /// See [`Expr::bind`].
    pub(crate) fn bind(&mut self, value: Lookup<V>) {
        self.function.bind(value);
        match &mut self.operation {
            Operation::Derivative { at, .. } => at.bind(value),
            Operation::Integral { from, to } => {
                from.bind(value);
                to.bind(value);
            }
        }
    }

    /// See [`Expr::check_variables`].
    pub(crate) fn check_variables(&self, known: &dyn Fn(&str) -> bool) -> Result<(), CalcError> {
        let Function { body, variable, .. } = &self.function;
        body.check_variables(&|name| name == variable || known(name))?;
        match &self.operation {
            Operation::Derivative { at, .. } => at.check_variables(known),
            Operation::Integral { from, to } => {
                from.check_variables(known)?;
                to.check_variables(known)
            }
        }
    }

    /// See [`Expr::try_map`].
    pub(crate) fn try_map<W>(&self, convert: Convert<V, W>) -> Result<Calculus<W>, CalcError> {
        Ok(Calculus {
            function: self.function.try_map(convert)?,
            operation: match &self.operation {
                Operation::Derivative { order, at } => Operation::Derivative {
                    order: *order,
                    at: at.try_map(convert)?,
                },
                Operation::Integral { from, to } => Operation::Integral {
                    from: from.try_map(convert)?,
                    to: to.try_map(convert)?,
                },
            },
        })
    }
}

impl<V> Function<V> {
    pub fn bind(&mut self, value: Lookup<V>) {
        let variable = &self.variable;
        self.body
            .bind(&|name| (name != variable).then(|| value(name)).flatten());
    }

    pub fn try_map<W>(&self, convert: Convert<V, W>) -> Result<Function<W>, CalcError> {
        Ok(Function {
            body: self.body.try_map(convert)?,
            variable: self.variable.clone(),
            steps: self.steps,
        })
    }

    /// The value of the body in domain `D`, with `x` for its variable.
    fn eval<D: Domain<Constant = V>>(
        &self,
        x: &D::Value,
        scope: &Scope<D::Value>,
    ) -> Result<D::Value, CalcError> {
        let variables = |name: &str| {
            if name == self.variable {
                Some(x.clone())
            } else {
                (scope.variables)(name)
            }
        };
        self.body.eval::<D>(&scope.with_variables(&variables))
    }
}

impl<V> Expr<V> {
    /// Steps that evaluating the tree takes at most, see [`crate::Effort`]. Derivatives and
    /// integrals in it count their own while they are calculated.
    pub fn steps(&self) -> u64 {
        match self {
            Self::Value(_) | Self::Variable { .. } => 1,
            // The longest product before floats overflow, 170!, is as long as 40 operations.
            Self::Unary { op, operand } => {
                operand.steps() + if *op == UnaryOp::Factorial { 40 } else { 1 }
            }
            Self::Binary { op, lhs, rhs } => {
                let own = match op {
                    BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => 1,
                    BinaryOp::Pow => 8,
                    BinaryOp::Permutations => 40,
                    BinaryOp::Combinations => 800,
                };
                own + lhs.steps() + rhs.steps()
            }
            Self::Call { function, args } => {
                let own = if *function == BuiltIn::NthRoot { 16 } else { 4 };
                own + args.iter().map(Self::steps).sum::<u64>()
            }
            Self::Calculus(calculus) => match &calculus.operation {
                Operation::Derivative { at, .. } => 1 + at.steps(),
                Operation::Integral { from, to } => 1 + from.steps() + to.steps(),
            },
        }
    }
}

/// The slope of `function` where its variable is `at`, or the slope of the slope.
///
/// Kept out of the evaluator, whose recursion would pay for its stack frame.
#[inline(never)]
pub(crate) fn derivative<D: Domain>(
    function: &Function<D::Constant>,
    order: Order,
    at: D::Value,
    scope: &Scope<D::Value>,
) -> Result<D::Value, CalcError> {
    // Refuses what is no real number, before it gets into the calculation.
    D::sign(&at)?;
    let slope = match order {
        Order::First => slope::<D>(function, DualNumber::variable::<D>(at), scope)?,
        Order::Second => {
            let at = DualNumber::variable::<Dual<D>>(DualNumber::variable::<D>(at));
            let constants = |name: &str| (scope.variables)(name).map(DualNumber::constant);
            let slope = slope::<Dual<D>>(function, at, &scope.with_variables(&constants))?;
            slope.slope.unwrap_or_else(|| D::integer(0))
        }
    };
    // What is left of an overflow is no slope.
    D::sign(&slope).map_err(|_| CalcError::NoDerivative)?;
    Ok(slope)
}

fn slope<D: Domain>(
    function: &Function<D::Constant>,
    at: DualNumber<D::Value>,
    scope: &Scope<D::Value>,
) -> Result<D::Value, CalcError> {
    // The rules for products and powers take several operations each.
    scope.effort.spend(function.steps.saturating_mul(8))?;
    let constants = |name: &str| (scope.variables)(name).map(DualNumber::constant);
    let result = function.eval::<Dual<D>>(&at, &scope.with_variables(&constants))?;
    // Not every rule notices that there is no real value.
    D::sign(&result.value)?;
    Ok(result.slope.unwrap_or_else(|| D::integer(0)))
}

#[inline(never)]
pub(crate) fn integral(
    function: &Function<f64>,
    from: f64,
    to: f64,
    scope: &Scope<f64>,
) -> Result<f64, CalcError> {
    let steps = function.steps + quadrature::STEPS_PER_POINT;
    let integrand = |x: f64| {
        scope.effort.spend(steps)?;
        function.eval::<FloatDomain>(&x, scope)
    };
    quadrature::integrate(integrand, from, to, scope.effort.tolerance())
}
