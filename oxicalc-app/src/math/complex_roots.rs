//! Complex roots of polynomials, all at once, by the method of Aberth and Ehrlich:
//! Newton's method, in which the approximations repel each other. Starting points and
//! stopping rule follow Bini, "Numerical computation of polynomial zeros by means of
//! Aberth's method" (1996).

use std::f64::consts::TAU;

use nalgebra::Complex;

/// Highest degree accepted. The time grows with its square, to about 5 ms here.
pub const MAX_DEGREE: usize = 200;

/// Roots settle in about ten rounds. Repeated ones take longer and never quite do.
const MAX_ROUNDS: usize = 100;

/// Turns the starting points away from the real axis, about which the roots are
/// symmetric; points on it would never leave it.
const FIRST_ANGLE: f64 = 0.7;

/// The roots above the real axis. Those below are their mirror images.
#[derive(Debug, Clone, PartialEq)]
pub struct UpperRoots {
    /// Without repeats, ascending by real part.
    pub roots: Vec<Complex<f64>>,
    /// Some are repeated, or so close that they look like it, which costs digits.
    pub approximate: bool,
}

/// Roots of the polynomial with `coefficients`, highest degree first. `None` above
/// [`MAX_DEGREE`].
pub fn upper_roots(coefficients: &[f64]) -> Option<UpperRoots> {
    let first = coefficients.iter().position(|&c| c != 0.0);
    let last = coefficients.iter().rposition(|&c| c != 0.0);
    // Zeros at the end are roots at 0, which is real.
    let p = &coefficients[first.unwrap_or(0)..last.map_or(0, |last| last + 1)];
    if p.len() > MAX_DEGREE + 1 {
        return None;
    }
    let (all, mut approximate) = approach(p);
    let mut roots: Vec<Complex<f64>> = Vec::new();
    for root in all.into_iter().filter(|root| root.im > 0.0) {
        // Rounding moves roots off the axes.
        if at(p, Complex::new(root.re, 0.0)).is_root {
            continue;
        }
        let vertical = Complex::new(0.0, root.im);
        let root = if at(p, vertical).is_root {
            vertical
        } else {
            root
        };
        // It scatters the copies of a repeated root around it, too.
        let copy = roots
            .iter_mut()
            .find(|known| at(p, (**known + root) / 2.0).is_root);
        match copy {
            Some(known) => {
                *known = (*known + root) / 2.0;
                approximate = true;
            }
            None => roots.push(root),
        }
    }
    roots.sort_by(|a, b| a.re.total_cmp(&b.re).then(a.im.total_cmp(&b.im)));
    Some(UpperRoots { roots, approximate })
}

/// All roots, and whether some have not settled. The first and the last coefficient
/// are not zero.
fn approach(p: &[f64]) -> (Vec<Complex<f64>>, bool) {
    let mut roots = starting_points(p);
    let mut settled = vec![false; roots.len()];
    for _ in 0..MAX_ROUNDS {
        for i in 0..roots.len() {
            if settled[i] {
                continue;
            }
            let z = roots[i];
            let Value { newton, is_root } = at(p, z);
            let repulsion: Complex<f64> = roots
                .iter()
                .enumerate()
                .filter(|&(j, other)| j != i && *other != z)
                .map(|(_, other)| (z - other).inv())
                .sum();
            let step = newton / (Complex::new(1.0, 0.0) - newton * repulsion);
            if step.is_finite() {
                roots[i] = z - step;
            }
            // The last step still gains digits where the value drowns in rounding.
            settled[i] = is_root || step.norm() <= f64::EPSILON * z.norm();
        }
        if settled.iter().all(|&settled| settled) {
            return (roots, false);
        }
    }
    (roots, true)
}

/// A polynomial at one point.
struct Value {
    /// Its value divided by its derivative, which is the step of Newton's method.
    newton: Complex<f64>,
    /// The value is zero, or no larger than the rounding error of computing it.
    is_root: bool,
}

/// Outside of the unit circle this works with 1/z and the reversed coefficients, so
/// that no power overflows.
fn at(p: &[f64], z: Complex<f64>) -> Value {
    let degree = (p.len() - 1) as f64;
    let error = 4.0 * degree * f64::EPSILON;
    if z.norm_sqr() <= 1.0 {
        let (value, slope, magnitude) = horner(p.iter(), z);
        Value {
            newton: value / slope,
            is_root: value.norm() <= error * magnitude,
        }
    } else {
        let w = z.inv();
        let (value, slope, magnitude) = horner(p.iter().rev(), w);
        Value {
            // p(z) = zⁿ·q(1/z)
            newton: z * value / (value * degree - w * slope),
            is_root: value.norm() <= error * magnitude,
        }
    }
}

/// Value, derivative, and the sum of the magnitudes of all terms.
fn horner<'a>(
    p: impl Iterator<Item = &'a f64>,
    z: Complex<f64>,
) -> (Complex<f64>, Complex<f64>, f64) {
    let zero = Complex::new(0.0, 0.0);
    let size = z.norm();
    p.fold((zero, zero, 0.0), |(value, slope, magnitude), &c| {
        (value * z + c, slope * z + value, magnitude * size + c.abs())
    })
}

/// As many points as roots, on circles with about the radii of the roots. Those follow
/// from the corners of the upper convex hull of the points (k, ln|cₖ|).
fn starting_points(p: &[f64]) -> Vec<Complex<f64>> {
    let mut corners: Vec<(f64, f64)> = Vec::new();
    for (power, c) in p.iter().rev().enumerate().filter(|(_, c)| **c != 0.0) {
        let next = (power as f64, c.abs().ln());
        while let [.., a, b] = corners[..]
            && (b.1 - a.1) * (next.0 - a.0) <= (next.1 - a.1) * (b.0 - a.0)
        {
            corners.pop();
        }
        corners.push(next);
    }
    let circles = corners.windows(2).flat_map(|edge| {
        let (from, to) = (edge[0], edge[1]);
        let count = to.0 - from.0;
        let radius = ((from.1 - to.1) / count).exp();
        (0..count as usize).map(move |k| {
            Complex::from_polar(radius, TAU * k as f64 / count + from.0 + FIRST_ANGLE)
        })
    });
    circles.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn check(coefficients: &[f64], expected: &[(f64, f64)], tolerance: f64) {
        let found = upper_roots(coefficients).unwrap().roots;
        assert_eq!(found.len(), expected.len(), "{coefficients:?} → {found:?}");
        for (root, &(re, im)) in found.iter().zip(expected) {
            let error = (root - Complex::new(re, im)).norm();
            assert!(
                error <= tolerance * re.hypot(im),
                "{coefficients:?}: got {root}, want {re}+{im}i"
            );
        }
    }

    #[test]
    fn known_roots() {
        // The unit circle: cos and sin of 72° and 144°, DLMF 4.17.
        let turn = |degrees: f64| (degrees.to_radians().cos(), degrees.to_radians().sin());
        check(
            &[1.0, 0.0, 0.0, 0.0, 0.0, -1.0],
            &[turn(144.0), turn(72.0)],
            1e-15,
        );
        // Newton's example x³ − 2x − 5: Python's mpmath.
        check(
            &[1.0, 0.0, -2.0, -5.0],
            &[(-1.0472757407711633, 1.1359398890889285)],
            1e-15,
        );
        // Real roots, and roots at 0, are not among them.
        check(&[1.0, 0.0, -1.0, 0.0], &[], 0.0);
        check(&[2.0, 0.0, 2.0, 0.0, 0.0], &[(0.0, 1.0)], 0.0);
        check(&[3.0], &[], 0.0);
        check(&[], &[], 0.0);
    }

    #[test]
    fn roots_of_very_different_size() {
        // (x² + 1E-20)(x² + 1E20)
        let p = [1.0, 0.0, 1e20 + 1e-20, 0.0, 1.0];
        check(&p, &[(0.0, 1e-10), (0.0, 1e10)], 1e-15);
        // Its powers overflow.
        check(&[1.0, 0.0, 0.0, 0.0, 1e300], &corner(1e75), 1e-14);
    }

    /// The fourth roots of −size⁴ above the real axis.
    fn corner(size: f64) -> [(f64, f64); 2] {
        let part = size * std::f64::consts::FRAC_1_SQRT_2;
        [(-part, part), (part, part)]
    }

    #[test]
    fn repeated_roots_are_listed_once() {
        // (x² + 1)² and (x² + 1)²(x − 1)²
        for p in [
            &[1.0, 0.0, 2.0, 0.0, 1.0][..],
            &[1.0, -2.0, 3.0, -4.0, 3.0, -2.0, 1.0],
        ] {
            check(p, &[(0.0, 1.0)], 1e-7);
            assert!(upper_roots(p).unwrap().approximate);
        }
    }

    #[test]
    fn the_degree_is_limited() {
        let mut p = vec![0.0; MAX_DEGREE + 1];
        (p[0], p[MAX_DEGREE]) = (1.0, 1.0);
        assert_eq!(upper_roots(&p).unwrap().roots.len(), MAX_DEGREE / 2);
        p.insert(1, 0.0);
        assert_eq!(upper_roots(&p), None);
    }
}
