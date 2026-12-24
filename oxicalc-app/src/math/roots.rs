//! Bracketed root finding shared by the solver, polynomials and finance.

/// Evaluations Brent's method may use. It needs about ten on smooth
/// functions; the cap only matters for pathological ones.
const MAX_ITERATIONS: usize = 200;

/// A root and the number of steps taken to reach it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Root {
    pub x: f64,
    pub iterations: usize,
}

/// Brent's method on `[a, b]`: bisection's guarantee with superlinear speed.
/// Needs `f(a)` and `f(b)` of opposite sign. Returns `None` when they are not,
/// or when `f` is undefined somewhere it had to look.
pub fn brent(f: &dyn Fn(f64) -> Option<f64>, a: f64, b: f64) -> Option<Root> {
    let (mut a, mut b) = (a, b);
    let (mut fa, mut fb) = (f(a)?, f(b)?);
    if fa == 0.0 {
        return Some(Root {
            x: a,
            iterations: 0,
        });
    }
    if fb == 0.0 {
        return Some(Root {
            x: b,
            iterations: 0,
        });
    }
    if fa.signum() == fb.signum() {
        return None;
    }
    // `b` is the best estimate, `a` the previous one, and [b, c] always
    // brackets the root.
    let (mut c, mut fc) = (a, fa);
    let mut step = b - a;
    let mut previous_step = step;
    for iterations in 1..=MAX_ITERATIONS {
        if fc.abs() < fb.abs() {
            (a, b, c) = (b, c, b);
            (fa, fb, fc) = (fb, fc, fb);
        }
        let tolerance = f64::EPSILON * b.abs() + f64::MIN_POSITIVE;
        let half = 0.5 * (c - b);
        if half.abs() <= tolerance || fb == 0.0 {
            return Some(Root { x: b, iterations });
        }
        let interpolated = if previous_step.abs() >= tolerance && fa.abs() > fb.abs() {
            interpolate(a, b, c, fa, fb, fc, half)
                .filter(|s| 2.0 * s.abs() < (3.0 * half.abs() - tolerance).min(previous_step.abs()))
                .filter(|s| s.signum() == half.signum())
        } else {
            None
        };
        (previous_step, step) = match interpolated {
            Some(s) => (step, s),
            None => (half, half),
        };
        (a, fa) = (b, fb);
        b += if step.abs() > tolerance {
            step
        } else {
            tolerance.copysign(half)
        };
        fb = f(b)?;
        if fb.signum() == fc.signum() {
            (c, fc) = (a, fa);
            step = b - a;
            previous_step = step;
        }
    }
    Some(Root {
        x: b,
        iterations: MAX_ITERATIONS,
    })
}

/// The step from `b` suggested by the secant (two distinct points) or inverse
/// quadratic interpolation (three).
fn interpolate(a: f64, b: f64, c: f64, fa: f64, fb: f64, fc: f64, half: f64) -> Option<f64> {
    let s = fb / fa;
    let (p, q) = if a == c {
        (2.0 * half * s, 1.0 - s)
    } else {
        let (q, r) = (fa / fc, fb / fc);
        (
            s * (2.0 * half * q * (q - r) - (b - a) * (r - 1.0)),
            (q - 1.0) * (r - 1.0) * (s - 1.0),
        )
    };
    let step = -p / q;
    step.is_finite().then_some(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converges_to_machine_precision() {
        let f = |x: f64| Some(x * x - 2.0);
        let root = brent(&f, 0.0, 2.0).unwrap();
        assert!(
            (root.x - std::f64::consts::SQRT_2).abs() < 1e-15,
            "{root:?}"
        );
        assert!(root.iterations <= 12, "{root:?}");
        // cos x = x, the Dottie number (OEIS A003957).
        let f = |x: f64| Some(x.cos() - x);
        let root = brent(&f, 0.0, 1.0).unwrap();
        assert!((root.x - 0.739_085_133_215_160_6).abs() < 1e-15);
    }

    #[test]
    fn endpoints_and_failures() {
        let f = |x: f64| Some(x);
        assert_eq!(brent(&f, 0.0, 1.0).unwrap().x, 0.0);
        assert_eq!(brent(&f, -1.0, 0.0).unwrap().x, 0.0);
        assert_eq!(brent(&f, 1.0, 2.0), None);
        assert_eq!(brent(&|_| None, 1.0, 2.0), None);
    }

    #[test]
    fn step_function_still_terminates() {
        let f = |x: f64| Some(if x < 0.3 { -1.0 } else { 1.0 });
        assert!((brent(&f, 0.0, 1.0).unwrap().x - 0.3).abs() < 1e-15);
    }
}
