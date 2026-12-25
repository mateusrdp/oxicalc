//! Exact values of the trigonometric functions and their inverses.
//!
//! At rational degrees, a sine or cosine is a sum of square roots only at the
//! multiples of 15° and of 18° listed here, and a tangent only at the multiples of
//! 7.5° (D-072). The cosine of 18° or the tangent of 9° need nested roots.

use crate::domain::{AngleUnit, Domain, FloatDomain};
use crate::error::CalcError;
use crate::function::Function;

use super::Number::{self, Exact, Float, Pi};
use super::integer::Integer;
use super::rational::Rational;
use super::surd::Surd;

/// Angle in halves of a degree, numerator as `(coefficient, radicand)`, denominator.
type Listed = (i64, &'static [(i64, i64)], i64);

const SINES: &[Listed] = &[
    (0, &[(0, 1)], 1),
    (30, &[(-1, 2), (1, 6)], 4),
    (36, &[(-1, 1), (1, 5)], 4),
    (60, &[(1, 1)], 2),
    (90, &[(1, 2)], 2),
    (108, &[(1, 1), (1, 5)], 4),
    (120, &[(1, 3)], 2),
    (150, &[(1, 2), (1, 6)], 4),
    (180, &[(1, 1)], 1),
];

const TANGENTS: &[Listed] = &[
    (0, &[(0, 1)], 1),
    (15, &[(-2, 1), (1, 2), (-1, 3), (1, 6)], 1),
    (30, &[(2, 1), (-1, 3)], 1),
    (45, &[(-1, 1), (1, 2)], 1),
    (60, &[(1, 3)], 3),
    (75, &[(-2, 1), (-1, 2), (1, 3), (1, 6)], 1),
    (90, &[(1, 1)], 1),
    (105, &[(2, 1), (-1, 2), (-1, 3), (1, 6)], 1),
    (120, &[(1, 3)], 1),
    (135, &[(1, 1), (1, 2)], 1),
    (150, &[(2, 1), (1, 3)], 1),
    (165, &[(2, 1), (1, 2), (1, 3), (1, 6)], 1),
];

/// Halves of a degree in half a turn.
const HALF_TURN: i64 = 360;

/// An angle known exactly in degrees, reduced to within half a turn of zero.
pub(super) fn reduced_degrees(x: &Number, angle: AngleUnit) -> Option<Rational> {
    let degrees = match (angle, x) {
        (AngleUnit::Deg, Exact(x)) => x.clone(),
        (AngleUnit::Rad, Exact(zero)) if zero.is_zero() => zero.clone(),
        (AngleUnit::Rad, Pi(factor)) => factor * &180.into(),
        _ => return None,
    };
    let turns = &degrees.checked_div(&360.into())? + &Rational::new(1.into(), 2.into())?;
    Some(&degrees - &(&Rational::from(turns.floor()) * &360.into()))
}

/// Sine, cosine or tangent of a reduced angle.
pub(super) fn of_degrees(function: Function, degrees: &Rational) -> Result<Number, CalcError> {
    let halves = (degrees + degrees).to_integer().and_then(Integer::to_i64);
    match halves.and_then(|halves| listed(function, halves)) {
        Some(value) => Ok(value),
        None => FloatDomain::call(function, &[degrees.to_f64()], AngleUnit::Deg).map(Float),
    }
}

/// The value at an angle in halves of a degree, if it is in the tables.
fn listed(function: Function, halves: i64) -> Option<Number> {
    let (table, period, halves) = match function {
        Function::Sin => (SINES, 2 * HALF_TURN, halves),
        // cos x = sin(90° − x)
        Function::Cos => (SINES, 2 * HALF_TURN, HALF_TURN / 2 - halves),
        _ => (TANGENTS, HALF_TURN, halves),
    };
    // Both functions are odd, so the first half of the period tells the rest.
    let angle = halves.rem_euclid(period);
    let (negative, angle) = if angle > period / 2 {
        (true, period - angle)
    } else {
        (false, angle)
    };
    // A sine is symmetric about 90° as well.
    let angle = if period > HALF_TURN {
        angle.min(HALF_TURN - angle)
    } else {
        angle
    };
    let index = table.binary_search_by_key(&angle, |entry| entry.0).ok()?;
    let (_, parts, denominator) = table[index];
    let sign = if negative { -1 } else { 1 };
    Some(match *parts {
        [(numerator, 1)] => Exact(Rational::new(
            (sign * numerator).into(),
            denominator.into(),
        )?),
        _ => Surd::from_parts(parts, denominator)
            .times(&sign.into())
            .into(),
    })
}

/// The angles of the values above. The floats miss them by far less than half a
/// degree, so the nearest one is the only candidate.
pub(super) fn inverse(function: Function, x: &Number, angle: AngleUnit) -> Option<Number> {
    if matches!(x, Pi(_) | Float(_) | Number::Complex(_)) {
        return None;
    }
    let forward = match function {
        Function::Asin => Function::Sin,
        Function::Acos => Function::Cos,
        _ => Function::Tan,
    };
    let degrees = FloatDomain::call(function, &[x.to_f64()], AngleUnit::Deg).ok()?;
    let halves = (2.0 * degrees).round() as i64;
    if listed(forward, halves)? != *x {
        return None;
    }
    Some(match angle {
        AngleUnit::Deg => Exact(Rational::new(halves.into(), 2.into())?),
        AngleUnit::Rad => Number::multiple_of_pi(Rational::new(halves.into(), HALF_TURN.into())?),
    })
}
