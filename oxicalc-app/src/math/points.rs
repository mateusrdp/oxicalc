//! Finds the points of a curve that people look for: zeros, extremes, and where it meets
//! others.
//!
//! The functions are sampled over the window. A change of sign between two samples leads to
//! the point, by Brent's method. What only looks like one, a pole or a jump, is left out.

use super::curve::Function;
use super::roots::brent;
use super::window::{Span, nth, round_step};

/// A root is as good as exact if the function has shrunk to this part of what it was at the
/// samples next to it. At a pole or a jump it does not.
const ROOT: f64 = 1e-6;
/// Distances from an extreme, in parts of the samples', at which the function is compared.
/// Continuous ones come closer to its value.
const NEAR: (f64, f64) = (1e-2, 1e-5);
/// Rounding errors of values, compared with their size.
const NOISE: f64 = 1e-12;
/// Round numbers this close are taken instead of a point, as a part of the window.
const TIDY: f64 = 1e-12;
/// Points this close are the same, as a part of the window.
const SAME: f64 = 1e-9;

/// What is special about a point. Those at the same place come in this order.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Feature {
    Zero,
    Minimum,
    Maximum,
    /// The curve meets the other with this number.
    Meets(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub feature: Feature,
}

/// A curve, and the others that it can meet.
pub struct Curves<'a> {
    pub value: Function<'a>,
    /// `None` also at kinks.
    pub slope: Function<'a>,
    pub others: &'a [(usize, Function<'a>)],
}

/// Two samples with a point between them.
#[derive(Debug, Clone, Copy)]
struct Bracket {
    from: f64,
    to: f64,
    /// `Minimum` stands for either extreme: the slope at `from` tells which it is.
    feature: Feature,
}

/// The first point after `start`, which is an x and what was found there before. Behind the
/// last one comes the first again. Without a start, that is the first one.
pub fn next(
    curves: &Curves,
    span: Span,
    samples: usize,
    start: Option<(f64, Option<Feature>)>,
) -> Option<Point> {
    let xs: Vec<f64> = (0..=samples)
        .map(|index| span.at(index as f64 / samples as f64))
        .collect();
    let mut brackets = sign_changes(&xs, curves.value, Feature::Zero);
    brackets.extend(turns(&xs, curves.slope));
    for (number, other) in curves.others {
        let distance = |x| Some((curves.value)(x)? - other(x)?);
        brackets.extend(sign_changes(&xs, &distance, Feature::Meets(*number)));
    }
    brackets.sort_by(|a, b| a.from.total_cmp(&b.from));
    let same = span.width() * SAME;
    let is_after = |point: &Point| {
        start.is_none_or(|(x, feature)| {
            let is_same = (point.x - x).abs() <= same;
            point.x > x + same || (is_same && feature.is_none_or(|f| point.feature > f))
        })
    };
    let rest = brackets.iter().filter(|bracket| {
        let is_behind = |(x, _): (f64, _)| bracket.to >= x - same;
        start.is_none_or(is_behind)
    });
    first(curves, span, rest, is_after).or_else(|| first(curves, span, brackets.iter(), |_| true))
}

/// The leftmost point of those in the brackets, which are sorted, that is `wanted`.
fn first<'a>(
    curves: &Curves,
    span: Span,
    brackets: impl Iterator<Item = &'a Bracket>,
    wanted: impl Fn(&Point) -> bool,
) -> Option<Point> {
    let mut best: Option<Point> = None;
    for bracket in brackets {
        // The brackets of different features overlap.
        if best.is_some_and(|best| best.x < bracket.from) {
            break;
        }
        let is_better = |point: &Point| {
            best.is_none_or(|best| (point.x, point.feature) < (best.x, best.feature))
        };
        if let Some(point) = locate(curves, span, bracket)
            && wanted(&point)
            && is_better(&point)
        {
            best = Some(point);
        }
    }
    best
}

/// Where `f` passes 0. A sample that is exactly 0 is a bracket of its own, unless `f` is 0
/// next to it as well.
fn sign_changes(xs: &[f64], f: Function, feature: Feature) -> Vec<Bracket> {
    let values: Vec<Option<f64>> = xs.iter().map(|&x| f(x)).collect();
    let is_zero = |index: usize| values.get(index) == Some(&Some(0.0));
    let mut brackets = Vec::new();
    for (index, &x) in xs.iter().enumerate() {
        let bracket = |to| Bracket {
            from: x,
            to,
            feature,
        };
        if is_zero(index) {
            let is_alone = !is_zero(index + 1) && (index == 0 || !is_zero(index - 1));
            brackets.extend(is_alone.then(|| bracket(x)));
        } else if let Some(&Some(next)) = values.get(index + 1)
            && values[index].is_some_and(|value| value * next.signum() < 0.0)
            && next != 0.0
        {
            brackets.push(bracket(xs[index + 1]));
        }
    }
    brackets
}

/// Where the curve turns from up to down or back. Samples without a slope can be kinks.
fn turns(xs: &[f64], slope: Function) -> Vec<Bracket> {
    let slopes: Vec<(f64, f64)> = xs
        .iter()
        .filter_map(|&x| Some((x, slope(x).filter(|&slope| slope != 0.0)?)))
        .collect();
    slopes
        .windows(2)
        .filter(|pair| pair[0].1.signum() != pair[1].1.signum())
        .map(|pair| Bracket {
            from: pair[0].0,
            to: pair[1].0,
            feature: Feature::Minimum,
        })
        .collect()
}

/// The point in a bracket, if there is one.
fn locate(curves: &Curves, span: Span, bracket: &Bracket) -> Option<Point> {
    let feature = bracket.feature;
    let x = match feature {
        Feature::Zero => zero(curves.value, span, bracket),
        Feature::Meets(number) => {
            let (_, other) = curves.others.iter().find(|other| other.0 == number)?;
            zero(&|x| Some((curves.value)(x)? - other(x)?), span, bracket)
        }
        Feature::Minimum | Feature::Maximum => return extreme(curves, span, bracket),
    };
    Some(Point { x: x?, feature })
}

fn zero(f: Function, span: Span, bracket: &Bracket) -> Option<f64> {
    if bracket.from == bracket.to {
        return Some(bracket.from);
    }
    let size = f(bracket.from)?.abs() + f(bracket.to)?.abs();
    let x = brent(f, bracket.from, bracket.to)?.x;
    let rest = f(x)?.abs();
    let is_closer = |tidy: f64| f(tidy).is_some_and(|value| value.abs() <= rest);
    (rest <= size * ROOT).then(|| tidy(x, span, is_closer))
}

fn extreme(curves: &Curves, span: Span, bracket: &Bracket) -> Option<Point> {
    let Curves { value, slope, .. } = curves;
    // At a kink there is no slope, but a value.
    let slope_or_kink = |x: f64| slope(x).or_else(|| value(x).map(|_| 0.0));
    let x = brent(&slope_or_kink, bracket.from, bracket.to)?.x;
    let is_maximum = slope(bracket.from)? > 0.0;
    let height = value(x)?;
    let distance = (bracket.to - bracket.from) / 2.0;
    let change = |part: f64| {
        let beside = |x: f64| Some((value(x)? - height).abs());
        Some(beside(x - part * distance)?.max(beside(x + part * distance)?))
    };
    let size = height.abs() + value(bracket.from)?.abs() + value(bracket.to)?.abs();
    if change(NEAR.1)? > change(NEAR.0)? / 2.0 + size * NOISE {
        return None;
    }
    let rest = slope(x).map(f64::abs);
    let is_as_good = |tidy: f64| {
        let is_as_far_out = value(tidy).is_some_and(|value| {
            if is_maximum {
                value >= height
            } else {
                value <= height
            }
        });
        // Around an extreme, values are the same for a while. Slopes are not.
        let is_as_level = rest.is_none_or(|rest| slope(tidy).is_none_or(|s| s.abs() <= rest));
        is_as_far_out && is_as_level
    };
    Some(Point {
        x: tidy(x, span, is_as_good),
        feature: if is_maximum {
            Feature::Maximum
        } else {
            Feature::Minimum
        },
    })
}

/// The round number next to `x` if it is as good. A zero at 1 is not at 0.9999999999999999.
fn tidy(x: f64, span: Span, is_as_good: impl Fn(f64) -> bool) -> f64 {
    let step = round_step(span.width() * TIDY);
    let tidy = nth(0.0, step, (x / step).round() as i64);
    if is_as_good(tidy) { tidy } else { x }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    /// All points between −10 and 10, from left to right.
    fn points(
        value: impl Fn(f64) -> Option<f64>,
        slope: impl Fn(f64) -> Option<f64>,
    ) -> Vec<Point> {
        let finite = |x: f64| value(x).filter(|y| y.is_finite());
        let curves = Curves {
            value: &finite,
            slope: &slope,
            others: &[],
        };
        let span = Span::new(-10.0, 10.0).unwrap();
        let mut points: Vec<Point> = Vec::new();
        let mut start = None;
        while let Some(point) = next(&curves, span, 500, start) {
            if points
                .last()
                .is_some_and(|last| point.x <= last.x && point.feature <= last.feature)
                || points.first() == Some(&point)
            {
                break;
            }
            points.push(point);
            start = Some((point.x, Some(point.feature)));
        }
        points
    }

    #[track_caller]
    fn assert_points(got: &[Point], want: &[(f64, Feature)]) {
        assert_eq!(got.len(), want.len(), "{got:?}");
        for (got, want) in got.iter().zip(want) {
            assert!((got.x - want.0).abs() < 1e-12, "{got:?} {want:?}");
            assert_eq!(got.feature, want.1, "{got:?}");
        }
    }

    use Feature::{Maximum, Minimum, Zero};

    /// Abramowitz & Stegun, 4.3: sin is 0 at multiples of π and turns halfway between.
    #[test]
    fn a_sine_has_all_its_points() {
        let points = points(|x| Some(x.sin()), |x| Some(x.cos()));
        let want: Vec<_> = (-6..=6)
            .map(|quarter: i32| {
                let feature = match quarter.rem_euclid(4) {
                    1 => Maximum,
                    3 => Minimum,
                    _ => Zero,
                };
                (f64::from(quarter) * PI / 2.0, feature)
            })
            .collect();
        assert_points(&points, &want);
        assert_eq!(points[6].x, 0.0, "exactly");
    }

    #[test]
    fn kinks_are_extremes() {
        // |x − 1/3|, between two samples, and |x| on one.
        for place in [1.0 / 3.0, 0.0] {
            let slope = |x: f64| (x != place).then(|| (x - place).signum());
            let points = points(|x| Some((x - place).abs()), slope);
            let turn = points.iter().find(|point| point.feature == Minimum);
            assert!((turn.unwrap().x - place).abs() < 1e-15, "{points:?}");
        }
        // As steep as can be: the cusp of −√|x − 0.1|.
        let value = |x: f64| Some(-(x - 0.1).abs().sqrt());
        let slope = |x: f64| Some(-(x - 0.1).signum() / 2.0 / (x - 0.1).abs().sqrt());
        let points = points(value, slope);
        assert!(points.iter().any(|point| point.feature == Maximum));
    }

    #[test]
    fn poles_and_jumps_are_no_points() {
        assert_points(&points(|x| Some(1.0 / x), |x| Some(-1.0 / x / x)), &[]);
        for pole in [0.0, 0.13] {
            let square = move |x: f64| (x - pole) * (x - pole);
            let slope = move |x: f64| Some(-2.0 / square(x) / (x - pole)).filter(|s| s.is_finite());
            assert_points(&points(move |x| Some(1.0 / square(x)), slope), &[]);
        }
        let logarithm = |x: f64| Some((x - 0.13).abs().ln() - 20.0);
        assert_points(&points(logarithm, |x| Some(1.0 / (x - 0.13))), &[]);
        // From −0.5 to 0.5 without passing 0.
        assert_points(&points(|x| Some(x.floor() + 0.5), |_| Some(0.0)), &[]);
        // The zeros of tan are points, its poles are not.
        let tangent = points(|x| Some(x.tan()), |x| Some(1.0 + x.tan() * x.tan()));
        assert_eq!(tangent.len(), 7, "{tangent:?}");
    }

    #[test]
    fn gaps_and_flat_parts_are_no_points() {
        // √(x² − 4) falls to the left of its gap and rises to the right.
        let square = |x: f64| x * x - 4.0;
        let value = |x: f64| (square(x) >= 0.0).then(|| square(x).sqrt());
        let slope = |x: f64| (square(x) > 0.0).then(|| x / square(x).sqrt());
        assert_points(&points(value, slope), &[(-2.0, Zero), (2.0, Zero)]);
        // 0 up to 1, and then x − 1.
        let ramp = |x: f64| Some((x - 1.0).max(0.0));
        assert_points(&points(ramp, |x| Some(f64::from(u8::from(x > 1.0)))), &[]);
        // Level for a moment, but no extreme.
        let cube = points(|x| Some(x * x * x), |x| Some(3.0 * x * x));
        assert_points(&cube, &[(0.0, Zero)]);
    }

    #[test]
    fn round_numbers_are_found_exactly() {
        let value = |x: f64| Some((x - 0.1) * (x - 0.7));
        let points = points(value, |x| Some(2.0 * x - 0.8));
        let places: Vec<f64> = points.iter().map(|point| point.x).collect();
        assert_eq!(places, [0.1, 0.4, 0.7]);
    }
}
