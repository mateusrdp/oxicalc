//! The part of the plane a plot shows: scaling, panning, zooming, grid lines.
//!
//! Places in the plot are fractions of its size, measured from the left and
//! the top, so nothing here depends on pixels.

use serde::{Deserialize, Serialize};

/// Bounds stay below this, so that no arithmetic on them overflows.
const MAX_BOUND: f64 = 1e100;
/// Narrowest span relative to its bounds. Closer in, neighbouring pixels start
/// to share the same `f64`.
const MIN_RELATIVE_WIDTH: f64 = 1e-10;
/// Steps the trace cursor needs to cross the window, about.
const TRACE_STEPS: f64 = 200.0;

/// An interval of one axis.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "[f64; 2]", into = "[f64; 2]")]
pub struct Span {
    min: f64,
    max: f64,
}

impl Span {
    /// `None` unless the bounds are in order and a plot can resolve them.
    pub fn new(min: f64, max: f64) -> Option<Self> {
        let largest = min.abs().max(max.abs());
        let valid =
            largest <= MAX_BOUND && max - min >= largest * MIN_RELATIVE_WIDTH && max - min > 1e-100;
        valid.then_some(Self { min, max })
    }

    pub fn min(&self) -> f64 {
        self.min
    }

    pub fn max(&self) -> f64 {
        self.max
    }

    pub fn width(&self) -> f64 {
        self.max - self.min
    }

    pub fn contains(&self, value: f64) -> bool {
        (self.min..=self.max).contains(&value)
    }

    /// The value `fraction` of the way from `min` to `max`.
    pub fn at(&self, fraction: f64) -> f64 {
        self.min * (1.0 - fraction) + self.max * fraction
    }

    /// Where `value` lies: 0 at `min`, 1 at `max`.
    pub fn fraction(&self, value: f64) -> f64 {
        (value - self.min) / self.width()
    }

    /// Moved by `fraction` of the width, or unchanged at the limits.
    pub fn moved(self, fraction: f64) -> Self {
        self.offset(self.width() * fraction)
    }

    /// Moved just far enough to contain `value`.
    pub fn revealing(self, value: f64) -> Self {
        self.offset(value - value.clamp(self.min, self.max))
    }

    fn offset(self, by: f64) -> Self {
        Self::new(self.min + by, self.max + by).unwrap_or(self)
    }

    /// `factor` times as wide with `anchor` staying in place, or unchanged at
    /// the limits.
    pub fn scaled(self, anchor: f64, factor: f64) -> Self {
        let scale = |bound: f64| anchor + (bound - anchor) * factor;
        Self::new(scale(self.min), scale(self.max)).unwrap_or(self)
    }

    /// The place `steps` further than the one closest to `value` where a trace cursor stops.
    pub fn stepped(&self, value: f64, steps: i64) -> f64 {
        let step = round_step(self.width() / TRACE_STEPS);
        nth(0.0, step, (value / step).round() as i64 + steps)
    }

    /// Multiples of `step` inside the span, as multipliers.
    pub fn multiples(&self, step: f64) -> std::ops::RangeInclusive<i64> {
        (self.min / step).ceil() as i64..=(self.max / step).floor() as i64
    }
}

impl TryFrom<[f64; 2]> for Span {
    type Error = String;

    fn try_from([min, max]: [f64; 2]) -> Result<Self, String> {
        Self::new(min, max).ok_or_else(|| format!("invalid window range [{min}, {max}]"))
    }
}

impl From<Span> for [f64; 2] {
    fn from(span: Span) -> Self {
        [span.min, span.max]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Window {
    pub x: Span,
    pub y: Span,
}

/// The standard window, −10 to 10 on both axes.
impl Default for Window {
    fn default() -> Self {
        let span = Span {
            min: -10.0,
            max: 10.0,
        };
        Self { x: span, y: span }
    }
}

impl Window {
    /// Follow a drag: the content moves by these fractions, right and down.
    pub fn dragged(self, right: f64, down: f64) -> Self {
        Self {
            x: self.x.moved(-right),
            y: self.y.moved(down),
        }
    }

    /// Show `factor` times as much on both axes, keeping `anchor` in place.
    /// Unchanged if either axis is at its limit, so the proportions stay.
    pub fn zoomed(self, (x, y): (f64, f64), factor: f64) -> Self {
        let zoomed = Self {
            x: self.x.scaled(x, factor),
            y: self.y.scaled(y, factor),
        };
        if zoomed.x == self.x || zoomed.y == self.y {
            self
        } else {
            zoomed
        }
    }

    /// The point shown at these fractions.
    pub fn point_at(&self, right: f64, down: f64) -> (f64, f64) {
        (self.x.at(right), self.y.at(1.0 - down))
    }

    /// How far down `y` is shown, as a fraction. Outside 0–1 it is off screen.
    pub fn down(&self, y: f64) -> f64 {
        (self.y.max - y) / self.y.width()
    }
}

/// The smallest 1, 2 or 5 × 10ⁿ that is at least `minimum`, which must be
/// positive.
pub fn round_step(minimum: f64) -> f64 {
    let exponent = minimum.log10().floor() as i32;
    // Parsing gives the closest `f64` to the decimal; powers of ten do not.
    [(1, exponent), (2, exponent), (5, exponent)]
        .iter()
        .map(|(digit, exponent)| format!("{digit}e{exponent}").parse().unwrap_or(minimum))
        .find(|&step: &f64| step >= minimum)
        .unwrap_or_else(|| format!("1e{}", exponent + 1).parse().unwrap_or(minimum))
}

/// `start + index·step`. If a decimal of 15 digits lies within the rounding
/// error it is the intended value: 3 steps of 0.1 are 0.3, and not
/// 0.30000000000000004.
pub fn nth(start: f64, step: f64, index: i64) -> f64 {
    let offset = index as f64 * step;
    let value = start + offset;
    let largest = start.abs().max(offset.abs());
    if largest == 0.0 || !largest.is_finite() {
        return value;
    }
    let decimals = (14 - largest.log10().floor() as i32).max(0) as usize;
    let decimal: f64 = format!("{value:.decimals$}").parse().unwrap_or(value);
    if (decimal - value).abs() <= 2.0 * f64::EPSILON * largest {
        decimal + 0.0 // turns −0 into 0
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(min: f64, max: f64) -> Span {
        Span::new(min, max).unwrap()
    }

    #[test]
    fn values_and_fractions_convert_both_ways() {
        let axis = span(-10.0, 10.0);
        // (value, fraction) by hand: (value + 10) / 20.
        for (value, fraction) in [(-10.0, 0.0), (-5.0, 0.25), (0.0, 0.5), (10.0, 1.0)] {
            assert_eq!(axis.at(fraction), value);
            assert_eq!(axis.fraction(value), fraction);
        }
        let window = Window {
            x: span(0.0, 4.0),
            y: span(-1.0, 1.0),
        };
        assert_eq!(window.point_at(0.25, 0.25), (1.0, 0.5), "y points up");
        assert_eq!((window.down(1.0), window.down(-1.0)), (0.0, 1.0));
        assert_eq!(window.down(2.0), -0.5, "above the plot");
    }

    #[test]
    fn dragging_moves_the_content_with_the_pointer() {
        let window = Window::default().dragged(0.25, 0.1);
        assert_eq!((window.x.min, window.x.max), (-15.0, 5.0));
        assert_eq!((window.y.min, window.y.max), (-8.0, 12.0));
    }

    #[test]
    fn zooming_keeps_the_anchor_in_place() {
        // By hand: 4 + (−10 − 4)/2 = −3 and 4 + (10 − 4)/2 = 7.
        let window = Window::default().zoomed((4.0, 0.0), 0.5);
        assert_eq!((window.x.min, window.x.max), (-3.0, 7.0));
        assert_eq!((window.y.min, window.y.max), (-5.0, 5.0));
        assert_eq!(window.zoomed((4.0, 0.0), 2.0), Window::default());
    }

    #[test]
    fn zooming_stops_at_what_can_be_resolved() {
        let mut window = Window::default();
        for _ in 0..1000 {
            window = window.zoomed((1.0, 1.0), 0.5);
        }
        assert!(window.x.width() >= 1e-10 && window.x.width() < 3e-10);
        assert!((window.x.width() / window.y.width() - 1.0).abs() < 1e-5);
        for _ in 0..1000 {
            window = window.zoomed((1.0, 1.0), 2.0);
        }
        assert!(window.x.max <= MAX_BOUND && window.x.width() > 1e99);
    }

    #[test]
    fn unusable_spans_are_rejected() {
        for (min, max) in [
            (1.0, 1.0),
            (2.0, 1.0),
            (f64::NAN, 1.0),
            (0.0, f64::INFINITY),
            (1e9, 1e9 + 0.01),
        ] {
            assert_eq!(Span::new(min, max), None, "{min} {max}");
        }
    }

    #[test]
    fn revealing_moves_only_as_far_as_needed() {
        assert_eq!(span(0.0, 10.0).revealing(4.0), span(0.0, 10.0));
        assert_eq!(span(0.0, 10.0).revealing(12.0), span(2.0, 12.0));
        assert_eq!(span(0.0, 10.0).revealing(-1.0), span(-1.0, 9.0));
    }

    #[test]
    fn steps_are_round_numbers() {
        for (minimum, step) in [
            (1.0, 1.0),
            (1.01, 2.0),
            (2.5, 5.0),
            (5.1, 10.0),
            (0.1, 0.1),
            (0.03, 0.05),
            (0.0007, 0.001),
            (3e-9, 5e-9),
            (6e40, 1e41),
        ] {
            assert_eq!(round_step(minimum), step, "{minimum}");
        }
    }

    #[test]
    fn grid_lines_are_the_multiples_inside() {
        assert_eq!(span(-10.0, 10.0).multiples(5.0), -2..=2);
        assert_eq!(span(-0.35, 0.29).multiples(0.1), -3..=2);
        assert!(span(1.1, 1.9).multiples(5.0).is_empty());
    }

    #[test]
    fn steps_add_up_to_the_decimal_value() {
        assert_eq!(nth(0.0, 0.1, 3), 0.3);
        assert_eq!(nth(0.0, 0.1, 7), 0.7);
        assert_eq!(nth(1.0, 0.1, 1), 1.1);
        // Cancellation: −0.3 + 0.3 in binary leaves 5.6E-17.
        assert_eq!(nth(-0.3, 0.1, 3).to_bits(), 0.0_f64.to_bits());
        assert_eq!(nth(1e20, 1e19, 5), 1.5e20);
        assert_eq!(nth(-5.0, 1.0, 2), -3.0);
    }

    #[test]
    fn steps_that_are_not_decimal_keep_their_precision() {
        let third = 1.0 / 3.0;
        assert_eq!(nth(0.0, third, 1), third);
        assert_eq!(nth(0.0, third, 3), 1.0);
        let pi = std::f64::consts::PI;
        assert_eq!(nth(0.0, pi, 2), 2.0 * pi);
    }
}
