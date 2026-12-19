//! Numeric domains: the evaluator computes in any `Domain`, never in a
//! hardcoded float (D-008). v0.1 ships only the float backend; a future
//! exact/rational backend drops in without touching parser or evaluator.

/// A numeric domain the expression evaluator can compute in.
///
/// The domain's value representation is the associated type [`Domain::Value`];
/// the evaluator only ever sees `Value`, never a concrete numeric type.
pub trait Domain {
    /// The numeric value type of this domain.
    type Value;

    /// Parse a numeric literal (tokenizer-validated shape) into a value.
    fn from_decimal(text: &str) -> Option<Self::Value>;

    /// π, or `None` if this domain cannot represent it (e.g. exact rationals).
    fn pi() -> Option<Self::Value>;

    /// Euler's number *e*, or `None` if this domain cannot represent it.
    fn e() -> Option<Self::Value>;

    /// Unary minus.
    fn neg(a: &Self::Value) -> Self::Value;

    /// Addition.
    fn add(a: &Self::Value, b: &Self::Value) -> Self::Value;

    /// Subtraction.
    fn sub(a: &Self::Value, b: &Self::Value) -> Self::Value;

    /// Multiplication.
    fn mul(a: &Self::Value, b: &Self::Value) -> Self::Value;

    /// Division; `None` means divide by zero (TI-84: `ERR:DIVIDE BY 0`).
    fn div(a: &Self::Value, b: &Self::Value) -> Option<Self::Value>;

    /// Exponentiation.
    fn pow(a: &Self::Value, b: &Self::Value) -> Self::Value;

    /// Postfix percent: the value divided by 100 (TI-84 semantics).
    fn percent(a: &Self::Value) -> Self::Value;

    // --- v0.2 scientific function set (research items 3–5, 9, 10) ---
    //
    // `None` means domain error → `CalcError::DomainError` → "ERR: DOMAIN".
    // Legitimate ±inf/NaN results pass through as `Some(_)`; the format
    // layer maps them (v0.1 behavior). Trig takes/returns radians; DEG
    // conversion happens in the evaluator, not here (plan Task 4).

    /// sin(x), x in radians.
    fn sin(a: &Self::Value) -> Option<Self::Value>;

    /// cos(x), x in radians.
    fn cos(a: &Self::Value) -> Option<Self::Value>;

    /// tan(x), x in radians.
    fn tan(a: &Self::Value) -> Option<Self::Value>;

    /// asin(x), result in radians; `None` when |x| > 1 (research item 3).
    fn asin(a: &Self::Value) -> Option<Self::Value>;

    /// acos(x), result in radians; `None` when |x| > 1 (research item 3).
    fn acos(a: &Self::Value) -> Option<Self::Value>;

    /// atan(x), result in radians.
    fn atan(a: &Self::Value) -> Option<Self::Value>;

    /// Natural log; `None` when x ≤ 0 (research item 5: ERR:DOMAIN).
    fn ln(a: &Self::Value) -> Option<Self::Value>;

    /// Base-10 log; `None` when x ≤ 0 (research item 5: ERR:DOMAIN).
    fn log(a: &Self::Value) -> Option<Self::Value>;

    /// eˣ; overflow passes through as ±inf (research item 10 DEVIATE:
    /// f64 range, not TI's display-range cap).
    fn exp(a: &Self::Value) -> Option<Self::Value>;

    /// Square root; negative input passes through as NaN (research item 5:
    /// TI Real mode ERR:NONREAL ANS, which the format layer maps from NaN).
    fn sqrt(a: &Self::Value) -> Option<Self::Value>;

    /// Absolute value.
    fn abs(a: &Self::Value) -> Option<Self::Value>;

    /// `int(`: greatest integer ≤ x (floor; TI-30X Pro family, research
    /// item 9): int(−2.5) = −3.
    fn int(a: &Self::Value) -> Option<Self::Value>;

    /// Postfix factorial `!`; `None` unless x is a non-negative integer
    /// (research items 4–5). Overflow passes through as inf (research
    /// item 10 DEVIATE: 170! fits f64, 171! overflows).
    fn fact(a: &Self::Value) -> Option<Self::Value>;

    /// `round(x)`: round to the nearest integer. Tie behavior is
    /// unverified (research item 9); the float backend rounds half away
    /// from zero.
    fn round1(a: &Self::Value) -> Option<Self::Value>;

    /// min(a, b) (TI-30X Pro family, research item 9).
    fn min(a: &Self::Value, b: &Self::Value) -> Option<Self::Value>;

    /// max(a, b) (TI-30X Pro family, research item 9).
    fn max(a: &Self::Value, b: &Self::Value) -> Option<Self::Value>;

    /// nPr (permutations). `None` unless both operands are non-negative
    /// integers (research item 4); n < r → 0 (S7); overflow → inf.
    fn npr(a: &Self::Value, b: &Self::Value) -> Option<Self::Value>;

    /// nCr (combinations); same operand rules as [`Domain::npr`].
    fn ncr(a: &Self::Value, b: &Self::Value) -> Option<Self::Value>;

    /// nthroot(n, x): the n-th root of x. `None` when n = 0. An odd
    /// integer index of a negative x gives the real root (S11); an even
    /// or non-integer index of a negative gives NaN (research item 5).
    fn nthroot(n: &Self::Value, x: &Self::Value) -> Option<Self::Value>;

    /// `round(x, digits)`: round to `digits` decimal places; `None` when
    /// digits is not an integer in [-15, 15] (research item 9).
    fn round(a: &Self::Value, digits: &Self::Value) -> Option<Self::Value>;
}

/// True when `a` is a non-negative integer value — the operand requirement
/// for factorial and nPr/nCr (research items 4–5). NaN fails.
fn nonneg_int(a: f64) -> bool {
    a >= 0.0 && a.fract() == 0.0
}

/// True when `a` is an odd integer (selects the real-root branch of
/// `nthroot` for negative radicands, S11).
fn is_odd_int(a: f64) -> bool {
    a.fract() == 0.0 && (a % 2.0).abs() == 1.0
}

/// The float backend: `f64` values with IEEE 754 semantics.
pub struct FloatDomain;

impl Domain for FloatDomain {
    type Value = f64;

    fn from_decimal(text: &str) -> Option<f64> {
        text.parse::<f64>().ok()
    }

    fn pi() -> Option<f64> {
        Some(std::f64::consts::PI)
    }

    fn e() -> Option<f64> {
        Some(std::f64::consts::E)
    }

    fn neg(a: &f64) -> f64 {
        -a
    }

    fn add(a: &f64, b: &f64) -> f64 {
        a + b
    }

    fn sub(a: &f64, b: &f64) -> f64 {
        a - b
    }

    fn mul(a: &f64, b: &f64) -> f64 {
        a * b
    }

    fn div(a: &f64, b: &f64) -> Option<f64> {
        // IEEE 754 would yield inf/NaN here; the TI-84 reports an error
        // instead, so any zero divisor (including -0.0) is None.
        if *b == 0.0 { None } else { Some(a / b) }
    }

    fn pow(a: &f64, b: &f64) -> f64 {
        a.powf(*b)
    }

    fn percent(a: &f64) -> f64 {
        a / 100.0
    }

    fn sin(a: &f64) -> Option<f64> {
        Some(a.sin())
    }

    fn cos(a: &f64) -> Option<f64> {
        Some(a.cos())
    }

    fn tan(a: &f64) -> Option<f64> {
        Some(a.tan())
    }

    fn asin(a: &f64) -> Option<f64> {
        // Out-of-range is a domain error, not NaN (research item 3).
        if a.abs() <= 1.0 { Some(a.asin()) } else { None }
    }

    fn acos(a: &f64) -> Option<f64> {
        if a.abs() <= 1.0 { Some(a.acos()) } else { None }
    }

    fn atan(a: &f64) -> Option<f64> {
        Some(a.atan())
    }

    fn ln(a: &f64) -> Option<f64> {
        if *a > 0.0 { Some(a.ln()) } else { None }
    }

    fn log(a: &f64) -> Option<f64> {
        if *a > 0.0 { Some(a.log10()) } else { None }
    }

    fn exp(a: &f64) -> Option<f64> {
        // Overflow → inf pass-through (research item 10).
        Some(a.exp())
    }

    fn sqrt(a: &f64) -> Option<f64> {
        // Negative → NaN pass-through (research item 5).
        Some(a.sqrt())
    }

    fn abs(a: &f64) -> Option<f64> {
        Some(a.abs())
    }

    fn int(a: &f64) -> Option<f64> {
        // int( = floor, greatest integer ≤ x (research item 9).
        Some(a.floor())
    }

    fn fact(a: &f64) -> Option<f64> {
        if !nonneg_int(*a) {
            return None;
        }
        // Loop multiplication with an early break on inf: huge integer-valued
        // inputs (e.g. 1e300) overflow within ~171 factors, so the loop
        // never runs to the input value.
        let mut result = 1.0;
        let mut i = 2.0;
        while i <= *a {
            result *= i;
            if result.is_infinite() {
                break;
            }
            i += 1.0;
        }
        Some(result)
    }

    fn round1(a: &f64) -> Option<f64> {
        // Rust's f64::round is half away from zero; TI tie behavior is
        // unverified (research item 9), so golden tests avoid ties.
        Some(a.round())
    }

    fn min(a: &f64, b: &f64) -> Option<f64> {
        Some(a.min(*b))
    }

    fn max(a: &f64, b: &f64) -> Option<f64> {
        Some(a.max(*b))
    }

    fn npr(a: &f64, b: &f64) -> Option<f64> {
        if !nonneg_int(*a) || !nonneg_int(*b) {
            return None;
        }
        // n < r → 0 (S7 CalcPlex, research item 4).
        if a < b {
            return Some(0.0);
        }
        // nPr = n · (n−1) · … · (n−r+1): r factors, early break on inf.
        let mut result = 1.0;
        let mut k = 0.0;
        while k < *b {
            result *= a - k;
            if result.is_infinite() {
                break;
            }
            k += 1.0;
        }
        Some(result)
    }

    fn ncr(a: &f64, b: &f64) -> Option<f64> {
        if !nonneg_int(*a) || !nonneg_int(*b) {
            return None;
        }
        if a < b {
            return Some(0.0);
        }
        // Symmetry C(n, r) = C(n, n−r): reduce r to k = min(r, n−r). The
        // loop then runs ≤ n/2 times and C(n, n) is immediate — without it,
        // a huge r stalls `i += 1.0` once i reaches 2^53 (f64 ulp ≥ 2) and
        // the UI thread hangs forever (review C1). With k ≤ n−r, the first
        // partial factor is ≥ k+1, so any k ≥ 2^53 overflows to inf within
        // ~20 iterations: the loop can no longer stall.
        let k = (*b).min(*a - *b);
        // Interleaved C(n−k+i, i) accumulation: every partial product is a
        // binomial coefficient, monotone increasing and exact while < 2^53.
        let mut result = 1.0;
        let mut i = 1.0;
        while i <= k {
            result *= a - k + i;
            result /= i;
            if result.is_infinite() {
                break;
            }
            i += 1.0;
        }
        Some(result)
    }

    fn nthroot(n: &f64, x: &f64) -> Option<f64> {
        if *n == 0.0 {
            return None;
        }
        if *x < 0.0 {
            // Odd integer index → real root (S11); even or non-integer
            // index → NaN pass-through → ERR:NONREAL ANS (research item 5).
            if is_odd_int(*n) {
                Some(-((-x).powf(1.0 / n)))
            } else {
                Some(f64::NAN)
            }
        } else {
            Some(x.powf(1.0 / n))
        }
    }

    fn round(a: &f64, digits: &f64) -> Option<f64> {
        if digits.fract() != 0.0 || !(-15.0..=15.0).contains(digits) {
            return None;
        }
        let scale = 10f64.powf(*digits);
        Some((a * scale).round() / scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_decimal_accepts_tokenizer_shapes() {
        assert_eq!(FloatDomain::from_decimal("2"), Some(2.0));
        assert_eq!(FloatDomain::from_decimal(".5"), Some(0.5));
        assert_eq!(FloatDomain::from_decimal("1."), Some(1.0));
        assert_eq!(FloatDomain::from_decimal("1.5"), Some(1.5));
        assert_eq!(FloatDomain::from_decimal("0"), Some(0.0));
    }

    #[test]
    fn from_decimal_rejects_garbage() {
        assert_eq!(FloatDomain::from_decimal("abc"), None);
        assert_eq!(FloatDomain::from_decimal(""), None);
    }

    #[test]
    fn constants() {
        assert_eq!(FloatDomain::pi(), Some(std::f64::consts::PI));
        assert_eq!(FloatDomain::e(), Some(std::f64::consts::E));
    }

    #[test]
    fn div_by_zero_is_none() {
        assert_eq!(FloatDomain::div(&1.0, &0.0), None);
        assert_eq!(FloatDomain::div(&1.0, &-0.0), None);
        assert_eq!(FloatDomain::div(&0.0, &0.0), None);
        assert_eq!(FloatDomain::div(&6.0, &2.0), Some(3.0));
    }

    #[test]
    fn percent_divides_by_100() {
        assert_eq!(FloatDomain::percent(&50.0), 0.5);
        assert_eq!(FloatDomain::percent(&0.0), 0.0);
    }

    #[test]
    fn pow_matches_ieee() {
        assert_eq!(FloatDomain::pow(&2.0, &10.0), 1024.0);
        // IEEE 754 / Wolfram Alpha: 0^0 = 1
        assert_eq!(FloatDomain::pow(&0.0, &0.0), 1.0);
        assert_eq!(FloatDomain::pow(&4.0, &0.5), 2.0);
    }

    #[test]
    fn basic_ops() {
        assert_eq!(FloatDomain::neg(&5.0), -5.0);
        assert_eq!(FloatDomain::add(&2.0, &3.0), 5.0);
        assert_eq!(FloatDomain::sub(&5.0, &3.0), 2.0);
        assert_eq!(FloatDomain::mul(&3.0, &4.0), 12.0);
    }

    // --- v0.2 scientific function set (research items 3–5, 9, 10) ---

    #[test]
    fn trig_passthrough() {
        assert_eq!(FloatDomain::sin(&0.0), Some(0.0));
        assert_eq!(FloatDomain::cos(&0.0), Some(1.0));
        assert_eq!(FloatDomain::tan(&0.0), Some(0.0));
        assert_eq!(FloatDomain::atan(&0.0), Some(0.0));
    }

    #[test]
    fn inverse_trig_domain_errors() {
        // Research item 3: |x| > 1 is ERR:DOMAIN, not NaN.
        assert_eq!(FloatDomain::asin(&1.0), Some(std::f64::consts::FRAC_PI_2));
        assert_eq!(FloatDomain::asin(&-1.0), Some(-std::f64::consts::FRAC_PI_2));
        assert_eq!(FloatDomain::asin(&2.0), None);
        assert_eq!(FloatDomain::asin(&-1.5), None);
        assert_eq!(FloatDomain::acos(&1.0), Some(0.0));
        assert_eq!(FloatDomain::acos(&2.0), None);
    }

    #[test]
    fn log_domain_errors() {
        // Research item 5: ln/log of x ≤ 0 → ERR:DOMAIN.
        assert_eq!(FloatDomain::ln(&1.0), Some(0.0));
        assert_eq!(FloatDomain::ln(&0.0), None);
        assert_eq!(FloatDomain::ln(&-1.0), None);
        // libm last-bit behavior is implementation-defined, so tolerance.
        assert!((FloatDomain::log(&1000.0).unwrap() - 3.0).abs() < 1e-12);
        assert_eq!(FloatDomain::log(&0.0), None);
        assert_eq!(FloatDomain::log(&-5.0), None);
    }

    #[test]
    fn sqrt_negative_is_nan_passthrough() {
        // Research item 5: NaN pass-through → ERR:NONREAL ANS mapping.
        assert_eq!(FloatDomain::sqrt(&4.0), Some(2.0));
        assert!(FloatDomain::sqrt(&-2.0).unwrap().is_nan());
    }

    #[test]
    fn int_is_floor() {
        // Research item 9 pin: int(−2.5) = −3.
        assert_eq!(FloatDomain::int(&-2.5), Some(-3.0));
        assert_eq!(FloatDomain::int(&2.5), Some(2.0));
        assert_eq!(FloatDomain::int(&3.0), Some(3.0));
    }

    #[test]
    fn fact_nonneg_integers_only() {
        assert_eq!(FloatDomain::fact(&0.0), Some(1.0));
        assert_eq!(FloatDomain::fact(&1.0), Some(1.0));
        assert_eq!(FloatDomain::fact(&5.0), Some(120.0));
        // Research item 5: non-integer or negative → ERR:DOMAIN.
        assert_eq!(FloatDomain::fact(&2.5), None);
        assert_eq!(FloatDomain::fact(&-2.0), None);
        // Research item 10 DEVIATE: f64 range — 170! fits, 171! overflows.
        assert!(FloatDomain::fact(&170.0).unwrap().is_finite());
        assert!(FloatDomain::fact(&171.0).unwrap().is_infinite());
        // Huge integer-valued inputs must not hang: the loop breaks on inf.
        assert!(FloatDomain::fact(&1e300).unwrap().is_infinite());
    }

    #[test]
    fn npr_ncr_rules() {
        // Research item 4 pins.
        assert_eq!(FloatDomain::npr(&8.0, &4.0), Some(1680.0));
        assert_eq!(FloatDomain::npr(&3.0, &4.0), Some(0.0)); // n < r → 0 (S7)
        assert_eq!(FloatDomain::ncr(&5.0, &2.0), Some(10.0));
        assert_eq!(FloatDomain::ncr(&5.0, &0.0), Some(1.0));
        assert_eq!(FloatDomain::ncr(&10.0, &10.0), Some(1.0));
        // Non-negative integer operands required.
        assert_eq!(FloatDomain::npr(&2.5, &2.0), None);
        assert_eq!(FloatDomain::ncr(&-2.0, &2.0), None);
        assert_eq!(FloatDomain::npr(&5.0, &2.5), None);
    }

    #[test]
    fn ncr_huge_operands_do_not_hang() {
        // Review C1 (session 03): once the loop index reaches 2^53 the f64
        // ulp is ≥ 2, so `i += 1.0` stops advancing — `1e300 nCr 1e300`
        // used to spin forever on the UI thread. Symmetry reduction
        // C(n, r) = C(n, n−r) bounds the loop and makes C(n, n) immediate.
        assert_eq!(FloatDomain::ncr(&1e300, &1e300), Some(1.0));
        assert_eq!(FloatDomain::ncr(&1e16, &1e16), Some(1.0));
        // Symmetry branch: C(100, 99) = 100 with k = min(r, n−r) = 1.
        assert_eq!(FloatDomain::ncr(&100.0, &99.0), Some(100.0));
        // Overflow still passes through as inf (D-020): the loop breaks.
        assert!(FloatDomain::ncr(&10000.0, &5000.0).unwrap().is_infinite());
        assert!(FloatDomain::npr(&1e300, &1e300).unwrap().is_infinite());
    }

    #[test]
    fn nthroot_rules() {
        assert_eq!(FloatDomain::nthroot(&3.0, &8.0), Some(2.0));
        // S11: odd index of a negative → real root.
        assert_eq!(FloatDomain::nthroot(&3.0, &-8.0), Some(-2.0));
        // Research item 5: even index of a negative → NaN pass-through.
        assert!(FloatDomain::nthroot(&2.0, &-8.0).unwrap().is_nan());
        // Index 0 → domain error.
        assert_eq!(FloatDomain::nthroot(&0.0, &8.0), None);
        // Non-integer index of a negative → NaN (no real root).
        assert!(FloatDomain::nthroot(&2.5, &-8.0).unwrap().is_nan());
    }

    #[test]
    fn round_rules() {
        // Research item 9: TI-30X Pro family semantics; ties avoided.
        assert_eq!(FloatDomain::round1(&3.7), Some(4.0));
        assert_eq!(FloatDomain::round1(&-3.2), Some(-3.0));
        assert_eq!(FloatDomain::round(&7.891, &2.0), Some(7.89));
        assert_eq!(FloatDomain::round(&1234.5, &-2.0), Some(1200.0));
        // Digits must be an integer in [-15, 15].
        assert_eq!(FloatDomain::round(&1.0, &2.5), None);
        assert_eq!(FloatDomain::round(&1.0, &16.0), None);
        assert_eq!(FloatDomain::round(&1.0, &-16.0), None);
    }

    #[test]
    fn min_max() {
        assert_eq!(FloatDomain::min(&3.0, &7.0), Some(3.0));
        assert_eq!(FloatDomain::max(&3.0, &7.0), Some(7.0));
        assert_eq!(FloatDomain::min(&-2.0, &-5.0), Some(-5.0));
    }
}
