//! Display-layer rational approximation (design call: approximate at
//! display; exact arithmetic lands in v0.8).
//!
//! Continued-fraction convergents give the best rational approximation of an
//! f64 within a denominator cap. The caller accepts a fraction only when it
//! round-trips to the original value within [`ROUND_TRIP_TOL`], so values
//! whose best in-cap fraction is too far off (e.g. √2) stay decimal.
//! Tolerance 1e-12 is the user's session-close decision (2026-12-19, D-016):
//! the TI-84 is inspiration only — prefer the most precise form, so π and e
//! display as their best in-cap fractions while simple rationals convert too.

/// Denominator cap for fraction display (research §8 deviates from the TI's
/// 9999 cap per the approved approximate-at-display design call).
pub const MAX_DENOM: u64 = 1_000_000;

/// Relative round-trip tolerance: a fraction (a, b) is only shown when
/// `a as f64 / b as f64` is within this relative error of the value.
/// 1e-12 per the user's session-close decision (D-016).
pub const ROUND_TRIP_TOL: f64 = 1e-12;

/// Best rational approximation of `v` with denominator ≤ `max_denom`, via
/// continued-fraction convergents.
///
/// Returns `None` for non-finite or zero values, and when the integer part
/// or a convergent numerator would overflow `i64`. The result is the last
/// convergent within the cap; faithfulness is the caller's decision (see
/// [`faithful_fraction`]).
pub fn rational_approx(v: f64, max_denom: u64) -> Option<(i64, u64)> {
    if !v.is_finite() || v == 0.0 {
        return None;
    }
    let sign = if v.is_sign_negative() { -1i64 } else { 1i64 };
    let x = v.abs();
    // Split off the integer part so the continued-fraction loop only deals
    // with frac ∈ [0, 1) — this also rejects magnitudes whose integer part
    // exceeds i64 up front. (`i64::MAX as f64` rounds up to 2^63; f64 spacing
    // there is ≥ 1024, so no representable value below it is lost.)
    let floor = x.floor();
    if floor >= i64::MAX as f64 {
        return None;
    }
    let int_part = floor as i64;
    let mut frac = x - int_part as f64;

    // Convergents h_n/k_n of frac, with h_{-1}/k_{-1} = 1/0 and h_0/k_0 = 0/1
    // (frac < 1). `best` tracks the last convergent within the cap; CF
    // convergents are best approximations, so it is the best in-cap fraction.
    let (mut h_prev, mut h) = (1i64, 0i64);
    let (mut k_prev, mut k) = (0i64, 1i64);
    let mut best = (h, k);
    while frac > 0.0 {
        let inv = 1.0 / frac;
        let a_f = inv.floor();
        // A partial quotient at i64 scale means the expansion is diverging
        // (e.g. a denormal frac); stop with what we have.
        if a_f >= i64::MAX as f64 {
            break;
        }
        let a = a_f as i64;
        let h_next = a.checked_mul(h)?.checked_add(h_prev)?;
        let k_next = a.checked_mul(k)?.checked_add(k_prev)?;
        if k_next > max_denom as i64 {
            break;
        }
        (h_prev, h) = (h, h_next);
        (k_prev, k) = (k, k_next);
        best = (h, k);
        frac = inv - a_f;
    }

    // Fold the integer part back in: int + num/den = (int·den + num)/den.
    let (num, den) = best;
    let num = int_part.checked_mul(den)?.checked_add(num)?;
    Some((sign * num, den as u64))
}

/// [`rational_approx`] restricted to fractions that round-trip to `v` within
/// [`ROUND_TRIP_TOL`] (relative). `None` when the best in-cap fraction does
/// not round-trip (e.g. √2 at 1e-12), plus zero, non-finite values and
/// magnitudes that cannot be represented.
pub fn faithful_fraction(v: f64) -> Option<(i64, u64)> {
    let (a, b) = rational_approx(v, MAX_DENOM)?;
    let q = a as f64 / b as f64;
    let rel_err = (q - v).abs() / v.abs();
    (rel_err <= ROUND_TRIP_TOL).then_some((a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_small_rationals() {
        assert_eq!(rational_approx(1.0 / 3.0, 1_000_000), Some((1, 3)));
        assert_eq!(rational_approx(0.5, 1_000_000), Some((1, 2)));
        assert_eq!(rational_approx(-0.25, 1_000_000), Some((-1, 4)));
        // 0.1 + 0.2 in f64 is 0.30000000000000004; the best in-cap fraction
        // is 3/10 (research §8: FRAC-APPROX converts it).
        assert_eq!(rational_approx(0.1 + 0.2, 1_000_000), Some((3, 10)));
    }

    #[test]
    fn pi_convergents_and_cap() {
        // Convergents of π: 3/1, 22/7, 333/106, 355/113, 103993/33102, ...
        assert_eq!(rational_approx(std::f64::consts::PI, 7), Some((22, 7)));
        assert_eq!(rational_approx(std::f64::consts::PI, 106), Some((333, 106)));
        assert_eq!(rational_approx(std::f64::consts::PI, 113), Some((355, 113)));
    }

    #[test]
    fn sqrt2_best_in_cap_matches_research() {
        // Research §8 (verified this session): √2's best rational within the
        // 10⁶ cap is 665857/470832.
        assert_eq!(
            rational_approx(std::f64::consts::SQRT_2, 1_000_000),
            Some((665857, 470832))
        );
    }

    #[test]
    fn integers_and_den_one() {
        assert_eq!(rational_approx(5.0, 1_000_000), Some((5, 1)));
        assert_eq!(rational_approx(-12.0, 1_000_000), Some((-12, 1)));
    }

    #[test]
    fn non_finite_and_zero_are_none() {
        assert_eq!(rational_approx(f64::NAN, 1_000_000), None);
        assert_eq!(rational_approx(f64::INFINITY, 1_000_000), None);
        assert_eq!(rational_approx(0.0, 1_000_000), None);
        // Integer part beyond i64 cannot be represented.
        assert_eq!(rational_approx(1e20, 1_000_000), None);
    }

    #[test]
    fn faithful_fraction_tolerance_gate() {
        // At the 1e-12 round-trip tolerance (user decision, session close),
        // π and e convert to their best in-cap fractions while √2's best
        // (rel err 1.13e-12, research §8) exceeds the tolerance and stays
        // decimal.
        assert_eq!(
            faithful_fraction(std::f64::consts::PI),
            Some((1146408, 364913))
        );
        assert_eq!(
            faithful_fraction(std::f64::consts::E),
            Some((1084483, 398959))
        );
        assert_eq!(faithful_fraction(std::f64::consts::SQRT_2), None);
        // Simple rationals pass.
        assert_eq!(faithful_fraction(1.0 / 3.0), Some((1, 3)));
        assert_eq!(faithful_fraction(0.1 + 0.2), Some((3, 10)));
        assert_eq!(faithful_fraction(2.5), Some((5, 2)));
        // 0, non-finite and un-representable magnitudes are None.
        assert_eq!(faithful_fraction(0.0), None);
        assert_eq!(faithful_fraction(f64::NAN), None);
        assert_eq!(faithful_fraction(1e20), None);
    }
}
