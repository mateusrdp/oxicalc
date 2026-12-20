//! Polynomial real-root finder (Task 11, DC-6): sign-change scan over a
//! bounded interval + bisection refinement, with an honest `inconclusive`
//! flag so the UI can disclose "roots may be approximate". Coefficients are
//! HIGHEST-degree-first (carry A): `x²−4` → `[1.0, 0.0, -4.0]`. No degree
//! cap; real roots only — complex roots are out of scope (DC-6).
//!
//! Method (carry C): Cauchy bound `K = 1 + max|a_i/a_n|` over the
//! non-leading coefficients; scan `[-K, K]` on a 20 000-interval grid for
//! sign changes of `f` (and exact grid zeros), then refine each bracket
//! with a local bisection. A pure sign-change scan cannot see even-
//! multiplicity roots (`(x−1)²` touches zero without crossing — DFZERO
//! case 4), so the analytic derivative `f′` is scanned too (carry D): an
//! extremum `r` with `|f(r)| ≤ 1e-8` is a root, and the result is flagged
//! `inconclusive` — the note IS the honest disclosure.

/// The outcome of [`poly_real_roots`]: real roots sorted ascending and
/// deduplicated, plus the DC-6 honesty flag (true when the scan may have
/// missed something — the UI appends "roots may be approximate").
pub struct PolyRoots {
    /// Real roots, sorted ascending, deduplicated within
    /// `1e-9 · max(1, |a|, |b|)` (carry B).
    pub roots: Vec<f64>,
    /// True when any inconclusive condition of carry C fired: degenerate
    /// input, `K > 1e4` (scan capped at ±1e4), a failed refinement, or a
    /// root contributed by the repeated-root path.
    pub inconclusive: bool,
}

/// Scan cap (carry C): roots beyond ±1e4 may exist when the Cauchy bound
/// exceeds it, hence `inconclusive`.
const SCAN_CAP: f64 = 1e4;

/// Number of grid intervals for the sign-change scan (carry C).
const GRID_INTERVALS: usize = 20_000;

/// Absolute tolerance for the repeated-root test `|f(r)| ≤ 1e-8` (carry D;
/// the golden anchors are small-scale).
const REPEAT_TOL: f64 = 1e-8;

/// Real roots of the polynomial with the given HIGHEST-degree-first
/// coefficients (carry A), real roots only (DC-6, no degree cap).
pub fn poly_real_roots(coeffs: &[f64]) -> PolyRoots {
    // Degenerate input (carry A/B): empty slice or all-zero coefficients.
    if coeffs.is_empty() || coeffs.iter().all(|c| *c == 0.0) {
        return PolyRoots {
            roots: vec![],
            inconclusive: true,
        };
    }
    // Leading coefficient: the first non-zero one (carry A — leading zeros
    // do not change f, only the effective degree).
    let a_n = coeffs.iter().copied().find(|c| *c != 0.0).unwrap();
    // Cauchy bound K = 1 + max|a_i/a_n| over the non-leading coefficients
    // (carry C). Leading zeros contribute 0 to the max and are harmless.
    let lead_at = coeffs.iter().position(|c| *c != 0.0).unwrap();
    let max_ratio = coeffs
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != lead_at)
        .map(|(_, c)| (c / a_n).abs())
        .fold(0.0, f64::max);
    let k = 1.0 + max_ratio;
    // Carry C.1: a bound beyond the cap means the scan may have missed
    // roots — cap the scan and flag inconclusive.
    let mut inconclusive = k > SCAN_CAP;
    let scan = k.min(SCAN_CAP);

    // Evaluate f and f′ by Horner over the full slice (highest-first).
    let f = |x: f64| horner(coeffs, x);
    // Derivative coefficients: b_i = (m−1−i)·a_i for i < m−1. A constant
    // polynomial has an empty derivative list → f′ ≡ 0 → the repeated-root
    // path is skipped (its "zeros" would be meaningless).
    let deriv: Vec<f64> = coeffs
        .iter()
        .enumerate()
        .take(coeffs.len().saturating_sub(1))
        .map(|(i, c)| c * (coeffs.len() - 1 - i) as f64)
        .collect();
    let deriv_nonzero = deriv.iter().any(|c| *c != 0.0);
    let fp = |x: f64| horner(&deriv, x);

    let step = 2.0 * scan / GRID_INTERVALS as f64;
    let mut roots: Vec<f64> = Vec::new();

    // Pass 1: sign changes of f (and exact grid zeros) over [-scan, scan].
    let mut prev_x = -scan;
    let mut prev_f = f(prev_x);
    if prev_f == 0.0 {
        roots.push(prev_x);
    }
    for i in 1..=GRID_INTERVALS {
        let x = -scan + i as f64 * step;
        let fx = f(x);
        if fx == 0.0 {
            roots.push(x);
        } else if prev_f * fx < 0.0 {
            // Bracket [prev_x, x] straddles a simple root: refine.
            match bisect(&f, prev_x, x) {
                Some(r) => roots.push(r),
                // Carry C.2: refinement failed its budget.
                None => inconclusive = true,
            }
        }
        prev_x = x;
        prev_f = fx;
    }

    // Pass 2 (carry D): even-multiplicity roots. Scan the analytic
    // derivative for sign changes (and exact grid zeros), refine each
    // bracket to an extremum r; |f(r)| ≤ REPEAT_TOL ⇒ r is a root and the
    // result is inconclusive by nature.
    if deriv_nonzero {
        let mut prev_x = -scan;
        let mut prev_fp = fp(prev_x);
        let consider = |r: f64, roots: &mut Vec<f64>, inconclusive: &mut bool| {
            if f(r).abs() <= REPEAT_TOL {
                roots.push(r);
                *inconclusive = true;
            }
        };
        if prev_fp == 0.0 {
            consider(prev_x, &mut roots, &mut inconclusive);
        }
        for i in 1..=GRID_INTERVALS {
            let x = -scan + i as f64 * step;
            let fpx = fp(x);
            if fpx == 0.0 {
                consider(x, &mut roots, &mut inconclusive);
            } else if prev_fp * fpx < 0.0 {
                if let Some(r) = bisect(&fp, prev_x, x) {
                    consider(r, &mut roots, &mut inconclusive);
                } else {
                    inconclusive = true;
                }
            }
            prev_x = x;
            prev_fp = fpx;
        }
    }

    roots.sort_by(f64::total_cmp);
    PolyRoots {
        roots: dedup(roots),
        inconclusive,
    }
}

/// Horner evaluation, HIGHEST-degree-first (carry A):
/// `a_0·x^(m−1) + a_1·x^(m−2) + … + a_{m−1}`.
fn horner(coeffs: &[f64], x: f64) -> f64 {
    let mut acc = 0.0;
    for &c in coeffs {
        acc = acc * x + c;
    }
    acc
}

/// Bisection on a sign-changing bracket `[lo, hi]` (f(lo)·f(hi) < 0):
/// ≤100 halvings or width < 1e-12 (carry C). Returns `None` when the
/// budget fails — the caller then flags the result inconclusive. Local
/// helper per carry C: solver.rs exposes no standalone bisection and is
/// closed (no refactor).
fn bisect(f: &dyn Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> Option<f64> {
    let mut flo = f(lo);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if hi - lo < 1e-12 {
            return Some(mid);
        }
        let fm = f(mid);
        if fm == 0.0 {
            return Some(mid);
        }
        if flo * fm < 0.0 {
            hi = mid;
        } else {
            lo = mid;
            flo = fm;
        }
    }
    None
}

/// Merge roots within `1e-9 · max(1, |a|, |b|)` (carry B), keeping the
/// first of each cluster. Input must be sorted.
fn dedup(roots: Vec<f64>) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::with_capacity(roots.len());
    for r in roots {
        match out.last() {
            Some(&last) if (r - last).abs() <= 1e-9 * 1.0f64.max(last.abs()).max(r.abs()) => {}
            _ => out.push(r),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compare roots with the Value 1e-9 policy (carry E): roots are
    /// bisection-approximated, so assert |got − expected| ≤ 1e-9 rather
    /// than exact equality (the `oxicalc-core/tests/golden.rs` convention).
    fn assert_roots(coeffs: &[f64], expected: &[f64]) {
        let out = poly_real_roots(coeffs);
        assert_eq!(out.roots.len(), expected.len(), "roots: {:?}", out.roots);
        for (got, want) in out.roots.iter().zip(expected) {
            assert!(
                (got - want).abs() <= 1e-9,
                "root {} differs from expected {}",
                got,
                want
            );
        }
    }

    /// Row 1 (carry E): `x²−4` → `[-2, 2]`. Exact factorization (x−2)(x+2);
    /// S8 numpy.roots cross-check.
    #[test]
    fn golden_quadratic_two_roots() {
        assert_roots(&[1.0, 0.0, -4.0], &[-2.0, 2.0]);
    }

    /// Row 2 (carry E): `x³−x` → `[-1, 0, 1]`. Exact factorization
    /// x(x−1)(x+1); S8.
    #[test]
    fn golden_cubic_x3_minus_x() {
        assert_roots(&[1.0, 0.0, -1.0, 0.0], &[-1.0, 0.0, 1.0]);
    }

    /// Row 3 (carry E): the cited cubic with 3 real roots: `x³−7x+6` →
    /// `[-3, 1, 2]`. Exact factorization (x−1)(x−2)(x+3); S8.
    #[test]
    fn golden_cubic_three_real_roots() {
        assert_roots(&[1.0, 0.0, -7.0, 6.0], &[-3.0, 1.0, 2.0]);
    }

    /// Row 4 (carry E; Review Focus #5): `x²+1` has NO real roots →
    /// empty list, NOT an error. Discriminant −4; TI framing S1 pp.
    /// 295–296 ("does not cross the x-axis … complex solution"); DC-6
    /// real-only.
    #[test]
    fn no_real_roots() {
        let out = poly_real_roots(&[1.0, 0.0, 1.0]);
        assert!(out.roots.is_empty(), "roots: {:?}", out.roots);
        // Pin the flag's signal value: a definitive "no roots in range"
        // result must NOT be inconclusive (review minor 1).
        assert!(!out.inconclusive);
    }

    /// Carry C.1: a Cauchy bound beyond the scan cap means roots may lie
    /// outside [-1e4, 1e4] — the scan is capped and the result flagged
    /// inconclusive rather than silently wrong (review minor 2). x − 1e5
    /// has its only root at 1e5, beyond the cap.
    #[test]
    fn scan_cap_beyond_bound_is_inconclusive() {
        let out = poly_real_roots(&[1.0, -1e5]);
        assert!(out.roots.is_empty(), "roots: {:?}", out.roots);
        assert!(out.inconclusive);
    }

    /// Row 5 (carry E; Review Focus #5): `(x−1)²` → `[1]`, ONE root, not
    /// two spurious ones — a pure sign-change scan cannot see the double
    /// root (DFZERO case 4, S7), so the carry-D derivative path finds it
    /// and sets `inconclusive = true` (the UI's "roots may be approximate"
    /// note IS the honest disclosure).
    #[test]
    fn repeated_root() {
        let out = poly_real_roots(&[1.0, -2.0, 1.0]);
        assert_eq!(out.roots.len(), 1, "roots: {:?}", out.roots);
        assert!((out.roots[0] - 1.0).abs() <= 1e-9, "{}", out.roots[0]);
        assert!(out.inconclusive);
    }

    /// Carry A/B: degenerate input (empty slice or all-zero coefficients)
    /// → empty roots + `inconclusive = true`.
    #[test]
    fn degenerate_input() {
        let empty = poly_real_roots(&[]);
        assert!(empty.roots.is_empty());
        assert!(empty.inconclusive);
        let zero = poly_real_roots(&[0.0, 0.0, 0.0]);
        assert!(zero.roots.is_empty());
        assert!(zero.inconclusive);
    }
}
