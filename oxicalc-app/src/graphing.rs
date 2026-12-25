//! What plots in the plane and in space have in common: how functions are evaluated and
//! how values are described.

use std::cell::Cell;

use oxicalc_core::{CalcError, Effort, Expr, FloatDomain, Number, Scope, Settings};

use crate::math::window::{Span, nth, round_step};
use crate::variables::Variables;

/// How much a zoom key shows compared with before.
pub const ZOOM_OUT: f64 = 2.0;
/// Smallest distance between grid lines, in pixels.
pub const GRID: f64 = 48.0;
/// Size of a character of a grid label, in pixels.
pub const LABEL_WIDTH: f64 = 7.0;
pub const LABEL_HEIGHT: f64 = 14.0;
/// Steps the range above the plot is rounded to, per window width.
const RANGE_STEPS: f64 = 2000.0;

/// Steps that evaluating may take while the plot is drawn, shared by the functions. That is
/// less than a tenth of a second. See [`Effort`].
pub const DRAWING_STEPS: u64 = 24_000_000;
/// No pixel shows more.
const DRAWING_TOLERANCE: f64 = 1e-6;
/// Samples across the plot for choosing a range that suits a function.
pub const FIT_SAMPLES: usize = 400;
/// Samples across a plot of a function that takes too long for more. Lines between them
/// still show its shape.
const LEAST_SAMPLES: u64 = 16;
/// Steps for a number that is shown with ten digits, about a millisecond.
pub const VALUE_STEPS: u64 = 250_000;
pub const VALUE_TOLERANCE: f64 = 1e-11;

/// Everything the plotted functions `F` were made from: they, evaluation settings,
/// variables, `ans`, and whether `i` is hidden.
pub type Sources<F> = (F, Settings, Variables, Option<Number>, bool);

/// The lines of text above and on the plot.
#[derive(Debug, Default, PartialEq)]
pub struct Readout {
    pub title: String,
    pub detail: String,
    /// The function the title names.
    pub slot: Option<usize>,
    pub is_error: bool,
    /// Lines of text on the plot, such as the slope and the area.
    pub note: String,
}

/// The effort for a value with all digits.
pub fn precise() -> Effort {
    Effort::new(VALUE_STEPS, VALUE_TOLERANCE)
}

/// A finite value of a formula.
#[inline]
pub fn evaluate(formula: &Expr<f64>, scope: &Scope<f64>) -> Result<f64, CalcError> {
    let value = formula.eval::<FloatDomain>(scope)?;
    value.is_finite().then_some(value).ok_or(CalcError::NonReal)
}

/// A value as text. An integral that takes too long may well exist.
pub fn describe(value: Result<f64, CalcError>, format: &dyn Fn(f64) -> String) -> String {
    match value {
        Ok(value) => format(value),
        Err(CalcError::NoConvergence) => "no convergence".into(),
        Err(_) => "undefined".into(),
    }
}

/// A slope as text, or `None` if it may well exist but cannot be calculated.
pub fn describe_slope(
    name: &str,
    slope: Result<f64, CalcError>,
    format: &dyn Fn(f64) -> String,
) -> Option<String> {
    match slope {
        Err(CalcError::NestedDerivative) => None,
        slope => Some(format!("{name} = {}", describe(slope, format))),
    }
}

/// The part of an axis that is shown. Digits finer than a pixel say nothing here; WINDOW
/// shows them all.
pub fn describe_range(axis: &str, span: Span, format: &dyn Fn(f64) -> String) -> String {
    let step = round_step(span.width() / RANGE_STEPS);
    let rounded = |bound: f64| format(nth(0.0, step, (bound / step).round() as i64));
    format!("{axis}: {} … {}", rounded(span.min()), rounded(span.max()))
}

/// Evaluates a function for drawing, and counts the steps, so that none can hold up the
/// window.
pub struct Sampler {
    steps_left: Cell<u64>,
    /// What one point may take of them. A part of the function that does not converge must
    /// not use up what the rest needs.
    steps_per_point: u64,
    /// What a value takes without the integrals in it.
    steps_per_value: u64,
    /// Whether an integral ran out of steps, or is infinite.
    gave_up: Cell<bool>,
    /// The error an integral may have.
    tolerance: f64,
}

/// How many of the `wanted` samples these steps are enough for, but at least a few.
pub fn affordable_samples(steps: u64, steps_per_sample: u64, wanted: usize) -> usize {
    let affordable = steps * 2 / 3 / steps_per_sample.max(1);
    wanted.min(affordable.max(LEAST_SAMPLES) as usize)
}

impl Sampler {
    /// Share `steps` between `points`. A third remains for looking between them.
    pub fn new(steps: u64, points: u64, steps_per_value: u64) -> Self {
        Self {
            tolerance: DRAWING_TOLERANCE,
            steps_left: Cell::new(steps),
            steps_per_point: steps * 2 / 3 / points,
            steps_per_value,
            gave_up: Cell::new(false),
        }
    }

    /// The same for finding places that are shown with all digits.
    pub fn precise(self) -> Self {
        Self {
            tolerance: VALUE_TOLERANCE,
            ..self
        }
    }

    #[inline]
    pub fn value(&self, evaluate: impl FnOnce(&Effort) -> Result<f64, CalcError>) -> Option<f64> {
        let left = self.steps_left.get();
        let granted = left.min(self.steps_per_point);
        let effort = Effort::new(granted, self.tolerance);
        let value = evaluate(&effort);
        let rest = left - (granted - effort.steps_left());
        self.steps_left
            .set(rest.saturating_sub(self.steps_per_value));
        match value {
            Ok(value) => Some(value),
            Err(error) => {
                if error == CalcError::NoConvergence {
                    self.gave_up.set(true);
                }
                None
            }
        }
    }

    /// The same, but nothing once the steps are used up.
    pub fn limited(&self, evaluate: impl FnOnce(&Effort) -> Result<f64, CalcError>) -> Option<f64> {
        self.has_steps().then(|| self.value(evaluate)).flatten()
    }

    /// Whether another point can still get its full share.
    pub fn has_steps(&self) -> bool {
        self.steps_left.get() >= self.steps_per_point.max(self.steps_per_value)
    }

    pub fn gave_up(&self) -> bool {
        self.gave_up.get()
    }
}
