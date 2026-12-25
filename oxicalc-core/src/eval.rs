//! Evaluator: walks an expression tree in a numeric domain.

use std::cell::Cell;

use crate::domain::{AngleUnit, Domain};
use crate::error::CalcError;
use crate::function::Function;
use crate::parser::Expr;

/// Resolves a variable name (lowercase) or a constant's `{name}` to its value.
pub type Variables<'a, V> = &'a dyn Fn(&str) -> Option<V>;

/// How long derivatives and integrals may take, and how exact integrals have to be.
///
/// Integrals inside of each other multiply their work, so everything that is calculated
/// together shares one of these. The work is counted and not timed: the same input gives
/// the same result on every device.
#[derive(Debug)]
pub struct Effort {
    /// Steps left, each about as long as adding two floats of a tree.
    steps: Cell<u64>,
    tolerance: f64,
}

impl Effort {
    /// `tolerance` is the error an integral may have, relative to that of |f|.
    pub fn new(steps: u64, tolerance: f64) -> Self {
        Self {
            steps: Cell::new(steps),
            tolerance,
        }
    }

    pub fn tolerance(&self) -> f64 {
        self.tolerance
    }

    pub fn steps_left(&self) -> u64 {
        self.steps.get()
    }

    pub(crate) fn spend(&self, steps: u64) -> Result<(), CalcError> {
        let left = self.steps.get().saturating_sub(steps);
        self.steps.set(left);
        if left == 0 {
            Err(CalcError::NoConvergence)
        } else {
            Ok(())
        }
    }
}

/// For one input line: a third of a second at most, and an error too small to be seen in
/// the ten digits that are shown.
impl Default for Effort {
    fn default() -> Self {
        Self::new(50_000_000, 1e-11)
    }
}

/// What an expression refers to while it is evaluated.
pub struct Scope<'a, V> {
    pub angle: AngleUnit,
    pub variables: Variables<'a, V>,
    pub effort: &'a Effort,
}

impl<'a, V> Scope<'a, V> {
    /// The same with other variables, for the inside of a derivative or an integral.
    pub(crate) fn with_variables<'b, W>(&self, variables: Variables<'b, W>) -> Scope<'b, W>
    where
        'a: 'b,
    {
        Scope {
            angle: self.angle,
            variables,
            effort: self.effort,
        }
    }
}

impl<C> Expr<C> {
    /// Evaluate the tree in domain `D`.
    pub fn eval<D: Domain<Constant = C>>(
        &self,
        scope: &Scope<D::Value>,
    ) -> Result<D::Value, CalcError> {
        match self {
            Self::Value(value) => Ok(D::constant(value)),
            Self::Variable { name, position } => {
                (scope.variables)(name).ok_or_else(|| CalcError::UnknownIdentifier {
                    name: name.clone(),
                    position: *position,
                })
            }
            Self::Unary { op, operand } => D::unary(*op, &operand.eval::<D>(scope)?),
            Self::Binary { op, lhs, rhs } => {
                D::binary(*op, &lhs.eval::<D>(scope)?, &rhs.eval::<D>(scope)?)
            }
            // Most functions take one argument; keeping that case off the
            // heap matters to callers that evaluate a tree thousands of times.
            Self::Call { function, args } => match args.as_slice() {
                [arg] => D::call(*function, &[arg.eval::<D>(scope)?], scope.angle),
                args => eval_call::<D>(*function, args, scope),
            },
            Self::Calculus(calculus) => D::calculus(calculus, scope),
        }
    }
}

/// Kept out of the evaluator, whose recursion would pay for its stack frame.
#[inline(never)]
fn eval_call<D: Domain>(
    function: Function,
    args: &[Expr<D::Constant>],
    scope: &Scope<D::Value>,
) -> Result<D::Value, CalcError> {
    let values: Vec<D::Value> = args
        .iter()
        .map(|arg| arg.eval::<D>(scope))
        .collect::<Result<_, _>>()?;
    D::call(function, &values, scope.angle)
}
