//! Chooses the range of an axis that shows a function well.

use super::window::{Span, round_step};

/// The middle of the values, without this part of them at either end, stands for what the
/// function is like in most places.
const TAIL: f64 = 0.05;
/// Only values that are further away than this many times the size of the middle can belong
/// to a pole.
const FAR: f64 = 3.0;
/// Close to a pole, a function grows by more than this.
const GROWTH: f64 = 100.0;
/// Halvings of the distance to a pole. After these, 1/√x has grown 30 000 times.
const HALVINGS: usize = 30;
/// How much of the middle's size is shown beyond it at a pole.
const BESIDE_POLE: f64 = 0.5;
/// Room above and below, as a part of the range.
const MARGIN: f64 = 0.04;
/// The range ends at round numbers, of which about this many fit into it.
const STEPS: f64 = 50.0;

/// A place on the axes that a function depends on. In the plane, the second part is 0.
pub type Place = (f64, f64);

/// Values of a function at places a certain distance apart.
pub struct Samples<'a> {
    pub function: &'a dyn Fn(Place) -> Option<f64>,
    pub values: Vec<(Place, f64)>,
    pub distance: Place,
}

impl Samples<'_> {
    /// The range of the values, without what they do at poles. `None` if there are none.
    pub fn range(mut self) -> Option<(f64, f64)> {
        self.values.sort_by(|a, b| a.1.total_cmp(&b.1));
        let (least, greatest) = (*self.values.first()?, *self.values.last()?);
        let tail = (self.values.len() as f64 * TAIL) as usize;
        let low = self.values[tail].1;
        let high = self.values[self.values.len() - 1 - tail].1;
        let size = high - low;
        let is_pole = |place, distance: f64, sign| {
            distance > FAR * size && self.growth(place, sign) > GROWTH * distance
        };
        let bottom = if is_pole(least.0, low - least.1, -1.0) {
            low - BESIDE_POLE * size
        } else {
            least.1
        };
        let top = if is_pole(greatest.0, greatest.1 - high, 1.0) {
            high + BESIDE_POLE * size
        } else {
            greatest.1
        };
        Some((bottom, top))
    }

    /// How much further up the function goes near `place`, or down for a negative sign.
    fn growth(&self, mut place: Place, sign: f64) -> f64 {
        let height = |place| (self.function)(place).map(|value| value * sign);
        let Some(start) = height(place) else {
            return 0.0;
        };
        let mut best = start;
        let (mut right, mut up) = self.distance;
        for _ in 0..HALVINGS {
            (right, up) = (right / 2.0, up / 2.0);
            let (x, y) = place;
            for (across, along) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let next = (x + across * right, y + along * up);
                if let Some(higher) = height(next).filter(|&height| height > best) {
                    (best, place) = (higher, next);
                }
            }
        }
        best - start
    }
}

/// An axis that has room for all of these ranges and ends at round numbers. `None` if there
/// are none, or if they are too large or too narrow to be shown.
pub fn axis(ranges: impl IntoIterator<Item = (f64, f64)>) -> Option<Span> {
    let (bottom, top) = ranges
        .into_iter()
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))?;
    let margin = if bottom == top {
        // A constant is shown in the middle.
        (bottom.abs() / 10.0).max(1.0)
    } else {
        (top - bottom) * MARGIN
    };
    let (bottom, top) = (bottom - margin, top + margin);
    if !(top - bottom).is_finite() {
        return None;
    }
    let step = round_step((top - bottom) / STEPS);
    let rounded = |steps: f64| super::window::nth(0.0, step, steps as i64);
    Span::new(
        rounded((bottom / step).floor()),
        rounded((top / step).ceil()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The axis for these functions over −10 to 10.
    fn fitted(functions: &[fn(f64) -> f64]) -> Option<(f64, f64)> {
        let values = |f: &fn(f64) -> f64| {
            let function = |(x, _): Place| Some(f(x)).filter(|y| y.is_finite());
            let places = (0..=400).map(|i| (f64::from(i) / 20.0 - 10.0, 0.0));
            let values = places.filter_map(|place| Some((place, function(place)?)));
            let samples = Samples {
                function: &function,
                values: values.collect(),
                distance: (0.05, 0.0),
            };
            samples.range()
        };
        axis(functions.iter().filter_map(values)).map(|span| (span.min(), span.max()))
    }

    /// By hand: 0 to 100 with 4 % beyond, in steps of 5 (108 / 50 is more than 2).
    #[test]
    fn all_of_a_smooth_function_is_shown() {
        assert_eq!(fitted(&[|x| x * x]), Some((-5.0, 105.0)));
        assert_eq!(fitted(&[|x| x / 1000.0]), Some((-0.011, 0.011)));
        let (bottom, top) = fitted(&[f64::exp]).unwrap();
        assert!(bottom < 0.0 && top > 10_f64.exp(), "{bottom} {top}");
        // Steep ends are no poles.
        assert!(fitted(&[|x| x.powi(20)]).unwrap().1 > 1e20);
        // Two functions share the axis.
        assert_eq!(fitted(&[|x| x, |_| 40.0]), Some((-12.0, 42.0)));
    }

    #[test]
    fn poles_do_not_flatten_the_rest() {
        for f in [(|x| 1.0 / x) as fn(f64) -> f64, f64::tan, |x| {
            x / (x - 1.03)
        }] {
            let (bottom, top) = fitted(&[f]).unwrap();
            assert!(bottom > -30.0 && top < 30.0, "{bottom} {top}");
            assert!(top - bottom > 2.0, "{bottom} {top}");
        }
        // The pole of one does not hide the other.
        let (_, top) = fitted(&[|x| 1.0 / x, |x| x * x]).unwrap();
        assert_eq!(top, 105.0);
    }

    #[test]
    fn constants_and_spikes_have_room() {
        assert_eq!(fitted(&[|_| 5.0]), Some((4.0, 6.0)));
        assert_eq!(fitted(&[|_| -300.0]), Some((-330.0, -270.0)));
        let (_, top) = fitted(&[|x| (-1000.0 * x * x).exp()]).unwrap();
        assert!(top > 1.0, "a spike is no pole");
    }

    #[test]
    fn there_is_no_axis_for_nothing() {
        assert_eq!(fitted(&[]), None);
        assert_eq!(
            fitted(&[f64::ln_1p, |_| f64::NAN]).map(|s| s.0 < 0.0),
            Some(true)
        );
        assert_eq!(fitted(&[|_| f64::NAN]), None);
        assert_eq!(fitted(&[|x| 1e300 * x]), None, "beyond what can be shown");
        assert_eq!(fitted(&[|x| 1e308 * x.signum()]), None);
    }
}
