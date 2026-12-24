//! Real roots of polynomials.
//!
//! Between two neighbouring critical points a polynomial is monotonic, so it
//! crosses zero at most once there. Solving the derivative first (recursively,
//! down to a line) therefore isolates every real root, however close together
//! or far out they are.

use super::MathError;
use super::roots::brent;

/// Real roots, ascending and without repeats.
#[derive(Debug, Clone, PartialEq)]
pub struct PolyRoots {
    pub roots: Vec<f64>,
    /// A root was accepted where the curve only touches zero to within
    /// rounding error, which limits a repeated root to about half the digits.
    pub approximate: bool,
}

/// Real roots of the polynomial with `coefficients`, highest degree first.
pub fn real_roots(coefficients: &[f64]) -> Result<PolyRoots, MathError> {
    let lead = coefficients
        .iter()
        .position(|&c| c != 0.0)
        .ok_or(MathError::InvalidInput("ALL COEFFICIENTS ARE ZERO"))?;
    Ok(isolate(&coefficients[lead..]))
}

/// Roots of a polynomial whose leading coefficient is non-zero.
fn isolate(p: &[f64]) -> PolyRoots {
    let mut found = PolyRoots {
        roots: Vec::new(),
        approximate: false,
    };
    match p {
        [] | [_] => return found,
        [a, b] => {
            found.roots.push(-b / a);
            return found;
        }
        _ => {}
    }
    let degree = p.len() - 1;
    let derivative: Vec<f64> = p[..degree]
        .iter()
        .enumerate()
        .map(|(i, c)| c * (degree - i) as f64)
        .collect();
    let bound = root_bound(p);
    let mut points = vec![-bound];
    points.extend(isolate(&derivative).roots);
    points.push(bound);

    // A critical point where the value drowns in rounding error is a repeated
    // root. Its value counts as zero so it cannot also bracket a crossing.
    let mut previous: Option<(f64, f64)> = None;
    for x in points {
        let (value, uncertainty) = horner(p, x);
        let value = if value.abs() <= uncertainty {
            0.0
        } else {
            value
        };
        if value == 0.0 {
            found.roots.push(x);
            found.approximate |= horner(p, x).0 != 0.0;
        } else if let Some((left, left_value)) = previous
            && left_value * value.signum() < 0.0
            && let Some(root) = brent(&|x| Some(horner(p, x).0), left, x)
        {
            found.roots.push(root.x);
        }
        previous = Some((x, value));
    }
    found.roots.sort_by(f64::total_cmp);
    // Neighbouring critical points can both land on one high-order root.
    found
        .roots
        .dedup_by(|b, a| (*b - *a).abs() <= 4.0 * f64::EPSILON * a.abs());
    found
}

/// Fujiwara's bound: every root lies strictly inside ±bound. Unlike Cauchy's
/// it grows with the roots rather than the coefficients.
fn root_bound(p: &[f64]) -> f64 {
    let largest = p[1..]
        .iter()
        .enumerate()
        .map(|(i, c)| (c / p[0]).abs().powf(1.0 / (i + 1) as f64))
        .fold(0.0, f64::max);
    2.0 * largest + f64::MIN_POSITIVE
}

/// The value at `x`, with a bound on the rounding error of computing it.
fn horner(p: &[f64], x: f64) -> (f64, f64) {
    let (value, magnitude) = p.iter().fold((0.0, 0.0), |(value, magnitude), &c| {
        (value * x + c, magnitude * x.abs() + c.abs())
    });
    (value, 2.0 * p.len() as f64 * f64::EPSILON * magnitude)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn check(coefficients: &[f64], expected: &[f64]) {
        let got = real_roots(coefficients).unwrap().roots;
        assert_eq!(got.len(), expected.len(), "{coefficients:?} → {got:?}");
        for (got, want) in got.iter().zip(expected) {
            assert!(
                (got - want).abs() <= 1e-12 * want.abs().max(1e-3),
                "{coefficients:?}: got {got}, want {want}"
            );
        }
    }

    /// Expand Π(x − r), highest degree first.
    fn from_roots(roots: &[f64]) -> Vec<f64> {
        roots.iter().fold(vec![1.0], |p, r| {
            let mut next = vec![0.0; p.len() + 1];
            for (i, c) in p.iter().enumerate() {
                next[i] += c;
                next[i + 1] -= c * r;
            }
            next
        })
    }

    #[test]
    fn exact_factorizations() {
        check(&[1.0, 0.0, -4.0], &[-2.0, 2.0]);
        check(&[1.0, 0.0, -1.0, 0.0], &[-1.0, 0.0, 1.0]);
        check(&[1.0, 0.0, -7.0, 6.0], &[-3.0, 1.0, 2.0]);
        check(&[0.0, 0.0, 2.0, -3.0], &[1.5]);
        check(&[1.0, 0.0, 1.0], &[]);
        check(&[5.0], &[]);
        check(
            &from_roots(&[1.0, 2.0, 3.0, 4.0, 5.0]),
            &[1.0, 2.0, 3.0, 4.0, 5.0],
        );
    }

    #[test]
    fn close_distant_and_tiny_roots_are_all_found() {
        check(&[1.0, -20001.0, 20000.0], &[1.0, 20000.0]);
        check(&[1.0, -1e5], &[1e5]);
        check(
            &[1.0, 0.0, -2e-10],
            &[-1.414213562373095e-5, 1.414213562373095e-5],
        );
        let close = real_roots(&[1.0, -2.0001, 1.0001]).unwrap();
        assert!(!close.approximate);
        assert_eq!(close.roots.len(), 2, "{close:?}");
        assert!((close.roots[0] - 1.0).abs() < 1e-11, "{close:?}");
        assert!((close.roots[1] - 1.0001).abs() < 1e-11, "{close:?}");
    }

    #[test]
    fn repeated_roots() {
        let double = real_roots(&[1.0, -2.0, 1.0]).unwrap();
        assert_eq!(double.roots, [1.0]);
        assert!(!double.approximate);
        // (x−1)³ and (x−0.1)²(x−2): multiplicity costs digits, not roots.
        let triple = real_roots(&from_roots(&[1.0, 1.0, 1.0])).unwrap();
        assert_eq!(triple.roots, [1.0]);
        let mixed = real_roots(&from_roots(&[0.1, 0.1, 2.0])).unwrap();
        assert_eq!(mixed.roots.len(), 2, "{mixed:?}");
        assert!((mixed.roots[0] - 0.1).abs() < 1e-7, "{mixed:?}");
        assert!((mixed.roots[1] - 2.0).abs() < 1e-14, "{mixed:?}");
    }

    #[test]
    fn zero_polynomial_is_rejected() {
        assert!(real_roots(&[]).is_err());
        assert!(real_roots(&[0.0, 0.0]).is_err());
    }
}
