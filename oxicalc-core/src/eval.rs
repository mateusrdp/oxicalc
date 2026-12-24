//! Evaluator: walks an expression tree in a numeric domain.

use crate::domain::{AngleUnit, Domain};
use crate::error::CalcError;
use crate::parser::Expr;

/// Resolves a variable name (lowercase) or a constant's `{name}` to its value.
pub type Variables<'a, V> = &'a dyn Fn(&str) -> Option<V>;

impl<V: Clone> Expr<V> {
    /// Evaluate the tree in domain `D`.
    pub fn eval<D: Domain<Value = V>>(
        &self,
        angle: AngleUnit,
        variables: Variables<V>,
    ) -> Result<V, CalcError> {
        match self {
            Self::Value(value) => Ok(value.clone()),
            Self::Variable { name, position } => {
                variables(name).ok_or_else(|| CalcError::UnknownIdentifier {
                    name: name.clone(),
                    position: *position,
                })
            }
            Self::Unary { op, operand } => D::unary(*op, &operand.eval::<D>(angle, variables)?),
            Self::Binary { op, lhs, rhs } => D::binary(
                *op,
                &lhs.eval::<D>(angle, variables)?,
                &rhs.eval::<D>(angle, variables)?,
            ),
            // Most functions take one argument; keeping that case off the
            // heap matters to callers that evaluate a tree thousands of times.
            Self::Call { function, args } => match args.as_slice() {
                [arg] => D::call(*function, &[arg.eval::<D>(angle, variables)?], angle),
                args => {
                    let values: Vec<V> = args
                        .iter()
                        .map(|arg| arg.eval::<D>(angle, variables))
                        .collect::<Result<_, _>>()?;
                    D::call(*function, &values, angle)
                }
            },
        }
    }
}
