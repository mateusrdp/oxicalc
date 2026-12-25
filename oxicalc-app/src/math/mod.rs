//! Numerical methods behind the calculator modes. Pure functions: no UI, no
//! storage, no shared state.

pub mod camera;
pub mod complex_roots;
pub mod curve;
pub mod distributions;
pub mod factor;
pub mod finance;
pub mod fit;
pub mod frame;
pub mod matrix;
mod modular;
pub mod points;
pub mod poly;
pub mod polynomial;
pub mod radicals;
pub mod raster;

pub mod regression;
mod roots;
pub mod solver;
pub mod stats;
pub mod surface;
pub mod window;

use std::fmt;

/// Why a computation has no answer. The display form is ready for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathError {
    /// An input outside the method's domain, with the violated rule.
    InvalidInput(&'static str),
    EmptyList,
    LengthMismatch,
    /// Fewer points (or fewer distinct x values) than the model has
    /// coefficients, so no unique fit exists.
    TooFewPoints,
    /// No root was found, or none exists.
    NoSolution,
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(rule) => write!(f, "ERR: {rule}"),
            Self::EmptyList => write!(f, "ERR: EMPTY LIST"),
            Self::LengthMismatch => write!(f, "ERR: LISTS DIFFER IN LENGTH"),
            Self::TooFewPoints => write!(f, "ERR: TOO FEW DISTINCT POINTS"),
            Self::NoSolution => write!(f, "ERR: NO SOLUTION FOUND"),
        }
    }
}

impl std::error::Error for MathError {}

/// Neumaier summation: the error does not grow with the number of terms, and
/// large terms that cancel do not wipe out small ones.
fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    let (mut total, mut lost) = (0.0_f64, 0.0);
    for value in values {
        let next = total + value;
        lost += if total.abs() >= value.abs() {
            (total - next) + value
        } else {
            (value - next) + total
        };
        total = next;
    }
    // `lost` is NaN once the total overflows; the total is then the answer.
    if lost.is_finite() {
        total + lost
    } else {
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_survives_cancellation_and_overflow() {
        assert_eq!(sum([1e16, 1.0, -1e16]), 1.0);
        assert_eq!(sum([0.1; 10]), 1.0);
        assert_eq!(sum([f64::MAX, f64::MAX]), f64::INFINITY);
        assert_eq!(sum([]), 0.0);
    }
}
