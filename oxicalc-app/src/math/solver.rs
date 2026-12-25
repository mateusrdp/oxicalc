//! Equation solver: find `x` with f(x) = 0 near a guess.
//!
//! Newton's method moves from the guess until f changes sign; Brent's method
//! then finishes inside that bracket. When Newton stalls, a widening search
//! around the guess looks for a sign change instead.

use oxicalc_core::{
    AngleUnit, BinaryOp, CalcError, Effort, Expr, FloatDomain, Scope, Settings, parse,
};

use super::roots::{Root, brent};

const MAX_NEWTON_STEPS: usize = 100;
/// Halvings of a Newton step before giving up on the direction.
const MAX_HALVINGS: usize = 40;
/// Doublings of the search radius around the guess, from 1e-3 of its size.
const MAX_WIDENINGS: usize = 60;
/// Accepted |f| relative to its size at the guess, for roots the curve only
/// touches.
const RESIDUAL_TOLERANCE: f64 = 1e-12;
/// Relative step at which Newton has settled.
const STEP_TOLERANCE: f64 = 1e-14;

type Function<'a> = &'a dyn Fn(f64) -> Option<f64>;

/// Parse an equation in `x`. `f=g` means f−g = 0 and a bare expression means
/// f = 0. Names other than `x` are rejected here, so a typo is not reported as
/// a failed search.
pub fn parse_equation(input: &str, settings: Settings) -> Result<Expr<f64>, CalcError> {
    let side = |text: &str| parse::<FloatDomain>(text, settings.max_depth);
    let equation = match input.split_once('=') {
        Some((lhs, rhs)) => Expr::binary(BinaryOp::Sub, side(lhs)?, side(rhs)?),
        None => side(input)?,
    };
    equation.check_variables(&|name| name == "x")?;
    Ok(equation)
}

/// Solve a parsed equation for `x`, starting at `guess`. The root always lies
/// inside `bounds`, which may be infinite.
pub fn solve_equation(
    equation: &Expr<f64>,
    angle: AngleUnit,
    guess: f64,
    bounds: (f64, f64),
    effort: &Effort,
) -> Option<Root> {
    let f = |x: f64| {
        equation
            .eval::<FloatDomain>(&Scope {
                angle,
                variables: &|_| Some(x),
                effort,
            })
            .ok()
            .filter(|y| y.is_finite())
    };
    solve(&f, guess, bounds)
}

fn solve(f: Function, guess: f64, (low, high): (f64, f64)) -> Option<Root> {
    if !(low..=high).contains(&guess) {
        return None;
    }
    let at_guess = f(guess)?;
    if at_guess == 0.0 {
        return Some(Root {
            x: guess,
            iterations: 0,
        });
    }
    // A finite limit across zero from the guess brackets a root; the nearer
    // one wins if both do.
    let mut limits = [low, high];
    limits.sort_by(|a, b| (a - guess).abs().total_cmp(&(b - guess).abs()));
    limits
        .iter()
        .filter(|limit| limit.is_finite())
        .find_map(|&limit| crossing(f, guess, limit))
        .or_else(|| newton(f, guess, at_guess, low, high))
        .or_else(|| widen(f, guess, low, high))
}

/// The root between `a` and `b` if f changes sign there. A sign change across
/// a pole such as 1/x at 0 is not a root: |f| grows towards it.
fn crossing(f: Function, a: f64, b: f64) -> Option<Root> {
    let largest = f(a)?.abs().max(f(b)?.abs());
    brent(f, a, b).filter(|root| f(root.x).is_some_and(|y| y.abs() <= largest))
}

fn newton(f: Function, guess: f64, at_guess: f64, low: f64, high: f64) -> Option<Root> {
    let accepted = RESIDUAL_TOLERANCE * at_guess.abs().max(1.0);
    let (mut x, mut y) = (guess, at_guess);
    for iterations in 1..=MAX_NEWTON_STEPS {
        // Halve the step until it stays in range and gets closer to zero.
        // This also walks back from places where f is undefined.
        let mut step = -y / slope(f, x)?;
        let next = (0..MAX_HALVINGS).find_map(|_| {
            let next = x + step;
            step *= 0.5;
            (low..=high)
                .contains(&next)
                .then(|| f(next))
                .flatten()
                .filter(|value| value.abs() < y.abs())
                .map(|value| (next, value))
        });
        let settled = |x| {
            (y.abs() <= accepted).then_some(Root {
                x,
                iterations: iterations - 1,
            })
        };
        let Some((next, value)) = next else {
            return settled(x);
        };
        if value == 0.0 {
            return Some(Root {
                x: next,
                iterations,
            });
        }
        if value.signum() != y.signum()
            && let Some(root) = crossing(f, x, next)
        {
            return Some(Root {
                x: root.x,
                iterations: iterations + root.iterations,
            });
        }
        let moved = (next - x).abs();
        (x, y) = (next, value);
        if moved <= STEP_TOLERANCE * x.abs().max(1.0) && y.abs() <= accepted {
            return Some(Root { x, iterations });
        }
    }
    None
}

/// Central-difference derivative, or `None` where it is zero or undefined.
fn slope(f: Function, x: f64) -> Option<f64> {
    let h = f64::EPSILON.cbrt() * x.abs().max(1.0);
    // Dividing by the realised spacing cancels the rounding of x ± h.
    let (left, right) = (x - h, x + h);
    let slope = (f(right)? - f(left)?) / (right - left);
    (slope.is_finite() && slope != 0.0).then_some(slope)
}

/// Search outwards from the guess in doubling steps for a sign change.
fn widen(f: Function, guess: f64, low: f64, high: f64) -> Option<Root> {
    let mut edges = [guess, guess];
    let mut radius = 1e-3 * guess.abs().max(1.0);
    for _ in 0..MAX_WIDENINGS {
        for (edge, direction) in edges.iter_mut().zip([1.0, -1.0]) {
            let next = (guess + direction * radius).clamp(low, high);
            // An exact zero is skipped rather than returned: functions like
            // e^x underflow to zero without having a root. A real root there
            // is bracketed by the following step.
            if f(next).is_some_and(|y| y != 0.0) {
                if let Some(root) = crossing(f, *edge, next) {
                    return Some(root);
                }
                *edge = next;
            }
        }
        radius *= 2.0;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solve_text(input: &str, guess: f64, bounds: Option<(f64, f64)>) -> Option<Root> {
        let equation = parse_equation(input, Settings::default()).unwrap();
        solve_equation(
            &equation,
            AngleUnit::Rad,
            guess,
            bounds.unwrap_or((f64::NEG_INFINITY, f64::INFINITY)),
            &Effort::default(),
        )
    }

    #[track_caller]
    fn check(input: &str, guess: f64, want: f64) {
        let got = solve_text(input, guess, None).unwrap_or_else(|| panic!("{input}: no root"));
        assert!(
            (got.x - want).abs() <= 1e-14 * want.abs().max(1.0),
            "{input}: got {got:?}, want {want}"
        );
    }

    #[test]
    fn known_roots() {
        check("x^2-4=0", 1.0, 2.0);
        check("x^2-4", -3.0, -2.0);
        check("x^3-x=0", 1.5, 1.0);
        check("x^3-x=0", -1.5, -1.0);
        check("x^3-x=0", 0.25, 0.0);
        // The omega constant W(1), OEIS A030178.
        check("x=e^(-x)", 1.0, 0.567_143_290_409_784);
    }

    #[test]
    fn hard_starts_still_converge() {
        // The first Newton step leaves the domain of ln.
        check("ln(x)=-5", 1.0, 0.006_737_946_999_085_467);
        // The guess sits on a flat point.
        check("x^3+1", 0.0, -1.0);
        // Values near 1e9 cannot reach an absolute tolerance of 1e-12.
        check("x^3=1000000007", 900.0, 1000.0000023333333);
    }

    #[test]
    fn touching_root_is_accepted() {
        let root = solve_text("(x-3)^2", 1.0, None).unwrap();
        assert!((root.x - 3.0).abs() < 1e-5, "{root:?}");
    }

    #[test]
    fn functions_without_roots_report_none() {
        for input in ["x^2+1", "1/x", "e^x", "sqrt(x)+1"] {
            assert_eq!(solve_text(input, 1.0, None), None, "{input}");
        }
    }

    #[test]
    fn bounds_are_a_hard_constraint() {
        let root = solve_text("x^2-4", 0.5, Some((-3.0, 1.0))).unwrap();
        assert!((root.x + 2.0).abs() < 1e-14);
        // Both ends have the same sign; the guess reveals the crossings.
        let root = solve_text("x^2-4", 0.5, Some((-9.0, 9.0))).unwrap();
        assert!((root.x.abs() - 2.0).abs() < 1e-14);
        assert_eq!(solve_text("x^2-25", 0.5, Some((-3.0, 1.0))), None);
        assert_eq!(solve_text("x^2-25", 5.0, Some((-3.0, 1.0))), None);
    }

    #[test]
    fn guess_on_a_root_takes_no_iterations() {
        assert_eq!(
            solve_text("x^2-4", 2.0, None),
            Some(Root {
                x: 2.0,
                iterations: 0
            })
        );
    }

    #[test]
    fn bad_equations_are_parse_errors() {
        for input in ["x=", "x $ 2", "y=x"] {
            assert!(
                parse_equation(input, Settings::default()).is_err(),
                "{input}"
            );
        }
    }
}
