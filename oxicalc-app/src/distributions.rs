//! Validated statistical distributions — the math behind the TI-84's
//! DISTR menu: `normalpdf`, `normalcdf`, `binompdf`, `binomcdf`,
//! `poissonpdf`, `poissoncdf`, `tpdf`, `tcdf`. Thin wrappers over
//! `statrs` 0.18 (D-025) with input validation so no call can panic:
//! every parameter is checked before statrs sees it, and every failure
//! is a [`DistError::InvalidParam`].
//!
//! Golden values replicate published TI-84/table results (research doc
//! `docs/superpowers/specs/2026-12-19-v0.3-ti84-research.md` §5: Devore
//! 7th ed. appendices, NIST eda3671–72, UH Poisson table). Internal
//! algorithms are statrs's, which supersede TI's where they differ
//! (research §5 ruling: agreement with printed table values is the
//! contract, TI internals are not).
//!
//! Non-finite inputs (NaN, ±inf) are rejected as [`DistError::InvalidParam`]
//! even where statrs would accept them (its constructors allow infinite
//! sigma/lambda/dof with silently degenerate results). Discrete supports
//! (binomial/trial counts, Poisson counts) must be integer-valued
//! (research §5 ruling 4): a non-integer k is an error, never truncated.
//! Binomial `k > n` passes through to statrs, which returns the
//! mathematically correct `pmf = 0` / `cdf = 1` (verified in statrs 0.18
//! source: short-circuit branches, no special case needed here).

// The math lands (task 5) before its consumers: the Stat-mode UI wires it
// in task 6b. `oxicalc-app` is a binary crate, so unused `pub` items trip
// `dead_code` under `-D warnings` until then. Remove this allowance in the
// task that wires the distributions into `main.rs` (reason recorded in
// D-029; D-015 precedent, same pattern as D-026/D-027/D-028 for
// `lists.rs`/`stats.rs`/`regression.rs`).
#![allow(dead_code)]

use statrs::distribution::{
    Binomial, Continuous, ContinuousCDF, Discrete, DiscreteCDF, Normal, Poisson, StudentsT,
};

/// Why a distribution computation failed: a parameter outside the valid
/// domain. The payload is a short, UI-ready reason (never user input).
#[derive(Debug)]
pub enum DistError {
    /// A parameter is outside the valid domain (non-finite, out of range,
    /// or non-integer where the support is discrete).
    InvalidParam(&'static str),
}

impl std::fmt::Display for DistError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidParam(msg) => write!(f, "distributions error: {msg}"),
        }
    }
}

impl std::error::Error for DistError {}

/// Finiteness gate shared by every entry point: NaN/±inf inputs are
/// rejected before statrs sees them. statrs's constructors accept several
/// non-finite values with silently degenerate results (infinite sigma,
/// lambda or dof), so the wrapper enforces finiteness on every parameter
/// (module doc).
fn require_finite(message: &'static str, v: f64) -> Result<(), DistError> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(DistError::InvalidParam(message))
    }
}

/// Discrete-support gate for binomial n/k and Poisson k: finite, ≥ 0,
/// integer-valued (ruling 4 — a non-integer is an error, never truncated)
/// and below 2^64, the bound of statrs's `u64` support. The cast is exact
/// for every value that passes (integer-valued f64 within u64 range).
fn require_count(message: &'static str, v: f64) -> Result<u64, DistError> {
    if !v.is_finite() || v < 0.0 || v.fract() != 0.0 || v >= u64::MAX as f64 {
        Err(DistError::InvalidParam(message))
    } else {
        Ok(v as u64)
    }
}

/// Shared gate for the normal pdf/cdf: validates μ and σ, then builds the
/// statrs distribution.
fn validated_normal(mu: f64, sigma: f64) -> Result<Normal, DistError> {
    require_finite("mu must be finite", mu)?;
    require_finite("sigma must be finite", sigma)?;
    if sigma <= 0.0 {
        return Err(DistError::InvalidParam("sigma must be > 0"));
    }
    // Unreachable after the checks above (statrs only rejects NaN μ and
    // NaN/≤0 σ); the map_err is a backstop so this wrapper never unwraps.
    Normal::new(mu, sigma).map_err(|_| DistError::InvalidParam("normal parameters invalid"))
}

/// Shared gate for the binomial pdf/cdf: validates n, p, k, then builds
/// the statrs distribution and casts k to its `u64` support.
fn validated_binomial(n: f64, p: f64, k: f64) -> Result<(Binomial, u64), DistError> {
    let trials = require_count("n must be a non-negative integer", n)?;
    require_finite("p must be finite", p)?;
    if !(0.0..=1.0).contains(&p) {
        return Err(DistError::InvalidParam("p must be within [0, 1]"));
    }
    let successes = require_count("k must be a non-negative integer", k)?;
    // statrs takes (p, n): probability first, trials second, n as u64
    // (R4, verified in the statrs 0.18 source); the public API stays
    // trials-first like the TI's, and golden_binomial pins the mapping.
    // The Err branch is unreachable after the checks above; map_err is a
    // backstop so this wrapper never unwraps.
    let binom = Binomial::new(p, trials)
        .map_err(|_| DistError::InvalidParam("binomial parameters invalid"))?;
    Ok((binom, successes))
}

/// Shared gate for the Poisson pdf/cdf: validates λ and k, then builds
/// the statrs distribution and casts k to its `u64` support.
fn validated_poisson(lambda: f64, k: f64) -> Result<(Poisson, u64), DistError> {
    require_finite("lambda must be finite", lambda)?;
    if lambda <= 0.0 {
        return Err(DistError::InvalidParam("lambda must be > 0"));
    }
    let count = require_count("k must be a non-negative integer", k)?;
    // Unreachable after the checks above; map_err is a backstop.
    let poisson =
        Poisson::new(lambda).map_err(|_| DistError::InvalidParam("poisson parameters invalid"))?;
    Ok((poisson, count))
}

/// Shared gate for the t pdf/cdf: validates dof, then builds the standard
/// t (location 0, scale 1 — ruling 2; statrs's constructor takes
/// `(location, scale, freedom)`).
fn validated_students_t(dof: f64) -> Result<StudentsT, DistError> {
    require_finite("dof must be finite", dof)?;
    if dof < 1.0 {
        return Err(DistError::InvalidParam("dof must be >= 1"));
    }
    // Unreachable after the checks above; map_err is a backstop.
    StudentsT::new(0.0, 1.0, dof)
        .map_err(|_| DistError::InvalidParam("t-distribution parameters invalid"))
}

/// Standard normal density φ(x; μ, σ) — TI `normalpdf(`μ,σ,x`)`.
pub fn normal_pdf(mu: f64, sigma: f64, x: f64) -> Result<f64, DistError> {
    let normal = validated_normal(mu, sigma)?;
    require_finite("x must be finite", x)?;
    Ok(normal.pdf(x))
}

/// Standard normal cumulative distribution Φ(x; μ, σ) — TI `normalcdf(`.
pub fn normal_cdf(mu: f64, sigma: f64, x: f64) -> Result<f64, DistError> {
    let normal = validated_normal(mu, sigma)?;
    require_finite("x must be finite", x)?;
    Ok(normal.cdf(x))
}

/// Binomial probability mass P(X = k) for X ~ B(n, p) — TI `binompdf(`.
///
/// Note the argument order: trials first, like the TI's `binompdf(n, p, x)`.
/// statrs's constructor takes `(p, n)` with `n: u64` (verified in statrs
/// 0.18 source); [`validated_binomial`] owns the mapping and the
/// integer/range validation. `k > n` passes through to statrs's
/// short-circuit (pmf 0.0), the mathematically correct value.
pub fn binom_pdf(n: f64, p: f64, k: f64) -> Result<f64, DistError> {
    let (binom, successes) = validated_binomial(n, p, k)?;
    Ok(binom.pmf(successes))
}

/// Binomial cumulative distribution P(X ≤ k) for X ~ B(n, p) — TI
/// `binomcdf(`. Same argument order and statrs mapping as [`binom_pdf`];
/// `k > n` passes through to statrs's short-circuit (cdf 1.0).
pub fn binom_cdf(n: f64, p: f64, k: f64) -> Result<f64, DistError> {
    let (binom, successes) = validated_binomial(n, p, k)?;
    Ok(binom.cdf(successes))
}

/// Poisson probability mass P(X = k) for X ~ Poisson(λ) — TI
/// `poissonpdf(`.
pub fn poisson_pdf(lambda: f64, k: f64) -> Result<f64, DistError> {
    let (poisson, count) = validated_poisson(lambda, k)?;
    Ok(poisson.pmf(count))
}

/// Poisson cumulative distribution P(X ≤ k) for X ~ Poisson(λ) — TI
/// `poissoncdf(`.
pub fn poisson_cdf(lambda: f64, k: f64) -> Result<f64, DistError> {
    let (poisson, count) = validated_poisson(lambda, k)?;
    Ok(poisson.cdf(count))
}

/// Student's t density with `dof` degrees of freedom — TI `tpdf(`.
/// statrs's type is `StudentsT`, constructed as `StudentsT::new(location,
/// scale, freedom)`; the standard t is location 0, scale 1 (research §5
/// ruling 2).
pub fn t_pdf(dof: f64, x: f64) -> Result<f64, DistError> {
    let t = validated_students_t(dof)?;
    require_finite("x must be finite", x)?;
    Ok(t.pdf(x))
}

/// Student's t cumulative distribution with `dof` degrees of freedom — TI
/// `tcdf(`. Same statrs mapping as [`t_pdf`].
pub fn t_cdf(dof: f64, x: f64) -> Result<f64, DistError> {
    let t = validated_students_t(dof)?;
    require_finite("x must be finite", x)?;
    Ok(t.cdf(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Absolute tolerance for golden rows whose statrs computation path is
    /// not bit-exact against the reference value (log-space pmf/cdf,
    /// incomplete beta/gamma, statrs's own erf and constants — e.g. its
    /// `SQRT_2PI` literal is 1 ulp above the correctly-rounded √(2π), so
    /// `normal_pdf(0,1,0)` lands 5.6e-17 from the reference). The table
    /// contract is 4 printed digits (research §5); 1e-9 is five orders
    /// tighter and still catches real regressions. Provably exact rows
    /// (erfc(0) = 1.0 − 0.0, statrs's literal `p == 0` / `k > n`
    /// short-circuits, `FCACHE[0] = 1.0` making ln_binomial(0,0) = 0.0)
    /// are compared exactly with `assert_eq!`.
    const TOL: f64 = 1e-9;

    #[test]
    fn golden_normal() {
        // φ(0; 0, 1) = 1/√(2π) = 0.3989422804014327 (NIST standard normal
        // density / Devore appendix; table prints 0.3989). Reference:
        // 1.0/math.sqrt(2*math.pi), verified in Python (S8 pattern).
        let got = normal_pdf(0.0, 1.0, 0.0).expect("valid params");
        assert!((got - 0.3989422804014327).abs() < TOL, "got {got}");
        // Φ(0; 0, 1) = 0.5 exactly (Devore p. 668: table 0.5000; exact by
        // symmetry — statrs computes 0.5·erfc(0) and erfc(0) = 1.0 − 0.0
        // exactly, so this row is bit-exact, not just within tolerance).
        assert_eq!(normal_cdf(0.0, 1.0, 0.0).expect("valid params"), 0.5);
        // Φ(1; 0, 1) = 0.8413447460685429 (Devore table A.2: 0.8413;
        // reference 0.5*(1+math.erf(1/math.sqrt(2))), verified in Python).
        let got = normal_cdf(0.0, 1.0, 1.0).expect("valid params");
        assert!((got - 0.8413447460685429).abs() < TOL, "got {got}");
    }

    #[test]
    fn golden_binomial() {
        // P(X=5 | n=10, p=0.5) = C(10,5)/2^10 = 252/1024 = 0.24609375
        // exactly (NIST eda3671 / Devore p. 664 example; table 0.2461).
        // statrs's pmf runs through ln_binomial + logs, so the row is
        // compared within TOL, not bit-exact (reference: math.comb(10,5)
        // / 2**10, verified in Python).
        let got = binom_pdf(10.0, 0.5, 5.0).expect("valid params");
        assert!((got - 0.24609375).abs() < TOL, "got {got}");
        // P(X≤4 | n=10, p=0.5) = 386/1024 = 0.376953125 exactly
        // (Devore p. 664: P(X≤4) = 0.377; reference: sum of
        // math.comb(10,k)/2**10 for k ≤ 4, verified in Python). statrs's
        // cdf runs through the regularized incomplete beta.
        let got = binom_cdf(10.0, 0.5, 4.0).expect("valid params");
        assert!((got - 0.376953125).abs() < TOL, "got {got}");
    }

    #[test]
    fn golden_poisson() {
        // P(X=0 | λ=3) = e^-3 = 0.049787068367863944 (UH Poisson table:
        // 0.0498; reference: math.exp(-3.0), verified in Python).
        let got = poisson_pdf(3.0, 0.0).expect("valid params");
        assert!((got - 0.049787068367863944).abs() < TOL, "got {got}");
        // P(X≤2 | λ=3) = e^-3(1 + 3 + 9/2) = 0.42319008112684353
        // (UH Poisson table: 0.4232; reference: exact term sum in Python,
        // verified in Python). statrs's cdf runs through the regularized
        // upper incomplete gamma.
        let got = poisson_cdf(3.0, 2.0).expect("valid params");
        assert!((got - 0.42319008112684353).abs() < TOL, "got {got}");
    }

    #[test]
    fn golden_student_t() {
        // t density at 0 with dof=10: Γ(5.5)/(√(10π)·Γ(5)) = 63√10/512
        // = 0.3891083839660310 via the Γ recurrence
        // Γ(5.5) = 4.5·3.5·2.5·1.5·0.5·√π, Γ(5) = 24 (cross-checked
        // against math.gamma in Python; the closed form 63√10/512 agrees
        // to 1 ulp — operation-order difference only).
        let got = t_pdf(10.0, 0.0).expect("valid params");
        assert!((got - 0.389_108_383_966_031).abs() < TOL, "got {got}");
        // F(2.228; dof=10) = 0.9749941140914444 — composite Simpson
        // (n=200k, converged to 1e-16 against n=50k) on the t density
        // with the exact recurrence constant above; independent of
        // statrs. Devore A.5: t_{0.975,10} = 2.228, so the value sits
        // ~5.9e-6 below 0.975 (density 0.0424 × Δt 1.39e-4 to the true
        // 97.5th percentile 2.228138852 — sanity-checked). The research
        // doc prints 0.9749941137, 3.9e-10 below this reference; both
        // pass TOL.
        let got = t_cdf(10.0, 2.228).expect("valid params");
        assert!((got - 0.9749941140914444).abs() < TOL, "got {got}");
        // F(12.706; dof=1) = 0.9749995988209335 via the exact Cauchy
        // identity CDF(t) = 1/2 + atan(t)/π (dof=1 is the Cauchy
        // distribution), verified two ways in Python (atan and the
        // atan(1/u) series). Devore A.5: t_{0.975,1} = 12.706, the
        // 4-digit rounding of 12.7062047 — hence ~4.0e-7 below 0.975,
        // not 0.975 exactly (ruling 3: anchor the computed value, cite
        // the identity + the Devore row).
        let got = t_cdf(1.0, 12.706).expect("valid params");
        assert!((got - 0.9749995988209335).abs() < TOL, "got {got}");
    }

    #[test]
    fn exact_rows_and_degenerate_cases() {
        // Provably exact rows (no tolerance): statrs short-circuits or
        // hits a literal branch whose f64 result is exact.
        // n=0 (degenerate: all probability at k=0). ln_binomial(0,0) = 0.0
        // because FCACHE[0] = 1.0 exactly (statrs source), so pmf =
        // exp(0.0 + 0·ln p + 0·ln(1−p)) = exp(0.0) = 1.0; cdf short-
        // circuits x ≥ n → 1.0.
        assert_eq!(binom_pdf(0.0, 0.5, 0.0).expect("valid params"), 1.0);
        assert_eq!(binom_cdf(0.0, 0.5, 0.0).expect("valid params"), 1.0);
        // p = 0: statrs returns the literals 1.0 at x=0 and 0.0 otherwise.
        assert_eq!(binom_pdf(5.0, 0.0, 0.0).expect("valid params"), 1.0);
        assert_eq!(binom_pdf(5.0, 0.0, 3.0).expect("valid params"), 0.0);
        // k > n passes through (module doc): statrs returns pmf 0.0 /
        // cdf 1.0 — the mathematically correct values, no special case.
        assert_eq!(binom_pdf(10.0, 0.5, 12.0).expect("valid params"), 0.0);
        assert_eq!(binom_cdf(10.0, 0.5, 12.0).expect("valid params"), 1.0);
    }

    #[test]
    fn invalid_normal_params_rejected() {
        // σ must be > 0 and finite; μ, x must be finite. Never panics.
        assert!(matches!(
            normal_pdf(0.0, 0.0, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            normal_pdf(0.0, -1.0, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            normal_pdf(f64::NAN, 1.0, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            normal_pdf(0.0, 1.0, f64::NAN),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            normal_pdf(f64::INFINITY, 1.0, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        // Same gates on the cdf.
        assert!(matches!(
            normal_cdf(0.0, 0.0, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            normal_cdf(0.0, 1.0, f64::INFINITY),
            Err(DistError::InvalidParam(_))
        ));
    }

    #[test]
    fn invalid_binomial_params_rejected() {
        // p must be finite and within [0, 1].
        assert!(matches!(
            binom_pdf(10.0, 1.5, 5.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            binom_pdf(10.0, -0.1, 5.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            binom_pdf(10.0, f64::NAN, 5.0),
            Err(DistError::InvalidParam(_))
        ));
        // n and k must be finite, ≥ 0, integer-valued (ruling 4), and
        // within u64 range for statrs's support.
        assert!(matches!(
            binom_pdf(-1.0, 0.5, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            binom_pdf(2.5, 0.5, 1.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            binom_pdf(10.0, 0.5, -1.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            binom_pdf(10.0, 0.5, 2.5),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            binom_pdf(f64::INFINITY, 0.5, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        // Same gates on the cdf.
        assert!(matches!(
            binom_cdf(10.0, 1.5, 5.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            binom_cdf(10.0, 0.5, 2.5),
            Err(DistError::InvalidParam(_))
        ));
    }

    #[test]
    fn invalid_poisson_params_rejected() {
        // λ must be finite and > 0.
        assert!(matches!(
            poisson_pdf(0.0, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            poisson_pdf(-2.0, 1.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            poisson_pdf(f64::NAN, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            poisson_pdf(f64::INFINITY, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        // k must be finite, ≥ 0, integer-valued (ruling 4).
        assert!(matches!(
            poisson_pdf(3.0, -1.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            poisson_pdf(3.0, 1.5),
            Err(DistError::InvalidParam(_))
        ));
        // Same gates on the cdf.
        assert!(matches!(
            poisson_cdf(0.0, 0.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            poisson_cdf(3.0, 1.5),
            Err(DistError::InvalidParam(_))
        ));
    }

    #[test]
    fn invalid_t_params_rejected() {
        // dof must be finite and ≥ 1; x must be finite. Note x = ±inf is
        // rejected here even though statrs would return the limiting
        // pdf 0.0 / cdf 1.0 — OxiCalc rejects every non-finite input
        // (module doc), so the UI never has to reason about infinities.
        assert!(matches!(t_pdf(0.0, 0.0), Err(DistError::InvalidParam(_))));
        assert!(matches!(t_pdf(-3.0, 1.0), Err(DistError::InvalidParam(_))));
        assert!(matches!(
            t_pdf(f64::NAN, 1.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            t_pdf(f64::INFINITY, 1.0),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            t_pdf(1.0, f64::NAN),
            Err(DistError::InvalidParam(_))
        ));
        assert!(matches!(
            t_pdf(1.0, f64::INFINITY),
            Err(DistError::InvalidParam(_))
        ));
        // Same gates on the cdf.
        assert!(matches!(t_cdf(0.0, 0.0), Err(DistError::InvalidParam(_))));
        assert!(matches!(
            t_cdf(1.0, f64::NAN),
            Err(DistError::InvalidParam(_))
        ));
    }
}
