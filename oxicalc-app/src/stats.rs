//! Pure 1-Var statistics over `&[f64]` — the math behind the TI-84's
//! `1-Var Stats` command (STAT ▸ CALC ▸ 1). No UI, no store coupling:
//! tasks 5/6b wire the Stat-mode UI on top of [`one_var_stats`].
//!
//! Outputs replicate TI-84 (research doc
//! `docs/superpowers/specs/2026-12-19-v0.3-ti84-research.md` §3): n, Σx,
//! Σx², x̄, Med, Sx (sample, n−1), σx (population, n), MinX, MaxX — the
//! S1 p. 206 statistical-variables table plus Med/MinX/MaxX (pp. 206–207).
//! Q1/Q3 are deliberately omitted (research §3: reference only).

// The math lands (task 3) before its consumers: the Stat-mode UI wires it
// in tasks 5/6b. `oxicalc-app` is a binary crate, so unused `pub` items
// trip `dead_code` under `-D warnings` until then. Remove this allowance in
// the task that wires `one_var_stats` into `main.rs` (D-015 precedent; the
// reason — binary crate + module landing before its consumers — is
// recorded there and re-applied for lists in D-026).
#![allow(dead_code)]

/// One-variable summary statistics: the TI-84 `1-Var Stats` output set
/// (S1 p. 206 statistical-variables table, plus Med/MinX/MaxX, pp. 206–207).
#[derive(Debug, Clone, PartialEq)]
pub struct OneVarStats {
    /// Number of data points (TI: `n`).
    pub n: usize,
    /// Σx — sum of the data values (TI: `Σx`).
    pub sum: f64,
    /// Σx² — sum of the squared data values (TI: `Σx²`).
    pub sum_sq: f64,
    /// Arithmetic mean x̄ = Σx / n (TI: `x̄`).
    pub mean: f64,
    /// Median (TI: `Med`): the middle of the sorted values; for even `n`,
    /// the mean of the two middle values (S1 p. 207).
    pub median: f64,
    /// Sample standard deviation, divisor (n−1) (TI: `Sx`; S5 formula
    /// s_(N−1)). NaN for `n == 1` — the R2 ruling in the module tests.
    pub sx: f64,
    /// Population standard deviation, divisor n (TI: `σx`; S5 formula
    /// s_N). 0.0 for `n == 1` (√(0/1)).
    pub sigma_x: f64,
    /// Smallest data value (TI: `minX`).
    pub min: f64,
    /// Largest data value (TI: `maxX`).
    pub max: f64,
}

/// Why a statistics computation failed.
#[derive(Debug)]
pub enum StatsError {
    /// The input list is empty; 1-Var statistics are undefined. An OxiCalc
    /// convention — the TI-84 guidebook does not document empty-list
    /// behavior (research §3, R2 ruling).
    Empty,
}

impl std::fmt::Display for StatsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "stats error: empty list"),
        }
    }
}

impl std::error::Error for StatsError {}

/// Compute the full 1-Var statistics of `data`. Never panics: an empty
/// slice yields [`StatsError::Empty`]; a singleton yields `sx = NaN`
/// (undefined sample std dev, R2 ruling) and `sigma_x = 0.0`. NaN inputs
/// propagate as NaN without panicking (`total_cmp` keeps the sort total).
pub fn one_var_stats(data: &[f64]) -> Result<OneVarStats, StatsError> {
    if data.is_empty() {
        return Err(StatsError::Empty);
    }
    let n = data.len();
    let sum: f64 = data.iter().sum();
    let sum_sq: f64 = data.iter().map(|x| x * x).sum();
    let mean = sum / n as f64;

    // Sort a copy: the caller's slice is never mutated, and only the
    // ordering of median/min/max depends on it. `total_cmp` is a total
    // order, so the sort cannot panic even on NaN input.
    let mut sorted = data.to_vec();
    sorted.sort_by(f64::total_cmp);
    let median = if n % 2 == 1 {
        sorted[n / 2]
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    };

    // Two-pass variance (sum of squared deviations from the mean): the
    // one-pass identity Σ(xᵢ−x̄)² = Σx² − n·x̄² risks catastrophic
    // cancellation at large mean / small variance (research §3, S8).
    let ss: f64 = data.iter().map(|x| (x - mean) * (x - mean)).sum();
    // n == 1: mean == x exactly, so ss is exactly 0 and 0/0 yields NaN —
    // the R2 ruling's undefined sample std dev, with no special case and
    // no panic. The population divisor n == 1 is defined: √(0/1) = 0.
    let sx = (ss / (n as f64 - 1.0)).sqrt();
    let sigma_x = (ss / n as f64).sqrt();

    Ok(OneVarStats {
        n,
        sum,
        sum_sq,
        mean,
        median,
        sx,
        sigma_x,
        min: sorted[0],
        max: sorted[n - 1],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Absolute tolerance for sqrt-derived values (task-3 constraint:
    /// ~1e-12). The research doc §3 cites 17-digit decimals for √2.5, √2
    /// and √3.2, whose last bits are implementation-defined. Integer-valued
    /// results here are provably exact (small IEEE integers, exact
    /// divisions/perfect-square roots) and are compared exactly — the
    /// golden convention of `oxicalc-core/tests/golden.rs`.
    const TOL: f64 = 1e-12;

    #[test]
    fn golden_unsorted_one_to_five() {
        // Dataset + citations: research doc §3 worked dataset {2,3,5,1,4}
        // (unsorted input; ≡ sorted {1,2,3,4,5}), "verified against TI-84
        // 1-Var Stats", independently reproduced in S8:
        // n=5, Σx=15, Σx²=55, x̄=3, Med=3, Sx=√2.5=1.5811388300841898,
        // σx=√2=1.4142135623730951, minX=1, maxX=5.
        let data = [2.0, 3.0, 5.0, 1.0, 4.0];
        let stats = one_var_stats(&data).expect("non-empty list");
        assert_eq!(stats.n, 5);
        assert_eq!(stats.sum, 15.0);
        assert_eq!(stats.sum_sq, 55.0);
        assert_eq!(stats.mean, 3.0);
        assert_eq!(stats.median, 3.0);
        assert!((stats.sx - 1.5811388300841898).abs() < TOL);
        // Cited decimal 1.4142135623730951 is exactly f64::consts::SQRT_2
        // (the f64 nearest √2); the constant avoids clippy::approx_constant.
        assert!((stats.sigma_x - std::f64::consts::SQRT_2).abs() < TOL);
        assert_eq!(stats.min, 1.0);
        assert_eq!(stats.max, 5.0);
        // The caller's slice is never mutated (median/min/max sort a copy).
        assert_eq!(data, [2.0, 3.0, 5.0, 1.0, 4.0]);
    }

    #[test]
    fn golden_repeated_values() {
        // Dataset + citations: research doc §3 second dataset {4,6,8,8,9}
        // (S8): x̄=7, Sx=2.0, σx=1.7888543819998317; Σx²=261 and the
        // deviation sum 16 appear in §3's one-pass identity line
        // ("261 − 5·49 = 16"). Sx=2.0 is exact (√4, perfect square).
        let data = [4.0, 6.0, 8.0, 8.0, 9.0];
        let stats = one_var_stats(&data).expect("non-empty list");
        assert_eq!(stats.n, 5);
        assert_eq!(stats.sum, 35.0);
        assert_eq!(stats.sum_sq, 261.0);
        assert_eq!(stats.mean, 7.0);
        // Definitional middle of sorted {4,6,8,8,9} (§3 median definition).
        assert_eq!(stats.median, 8.0);
        assert_eq!(stats.sx, 2.0);
        assert!((stats.sigma_x - 1.7888543819998317).abs() < TOL);
        assert_eq!(stats.min, 4.0);
        assert_eq!(stats.max, 9.0);
    }

    #[test]
    fn median_even_and_odd() {
        // Median cases (research §3, S8; task-3 goldens): even n averages
        // the two middle values ({1,2,3,4} → 2.5), odd n takes the middle
        // ({5,1,3} → 3, which also pins unsorted handling). Both results
        // are exact (halves / integers).
        let even = one_var_stats(&[1.0, 2.0, 3.0, 4.0]).expect("non-empty list");
        assert_eq!(even.median, 2.5);
        let odd_unsorted = one_var_stats(&[5.0, 1.0, 3.0]).expect("non-empty list");
        assert_eq!(odd_unsorted.median, 3.0);
        assert_eq!(odd_unsorted.n, 3);
    }

    #[test]
    fn empty_and_singleton() {
        // R2 ruling (research §3): empty list → Err(Empty) (OxiCalc
        // convention; TI behavior for empty lists is undocumented).
        // Singleton [x]: this test asserts the **NaN convention** for sx —
        // sample std dev divides by (n−1) = 0, undefined per the TI-84
        // guidebook p. 200 freqlist precedent ("Sx and Sy are undefined;
        // values are not displayed") and the ROM's divide-by-(n−1)
        // structure (S6); NaN is OxiCalc's representation of undefined.
        // sigma_x = 0.0 (population divisor n = 1 is defined: √(0/1) = 0).
        // No panics anywhere.
        assert!(matches!(one_var_stats(&[]), Err(StatsError::Empty)));

        let x = 42.0;
        let stats = one_var_stats(&[x]).expect("singleton list");
        assert_eq!(stats.n, 1);
        assert_eq!(stats.sum, x);
        assert_eq!(stats.sum_sq, x * x);
        assert_eq!(stats.mean, x);
        assert_eq!(stats.median, x);
        assert!(
            stats.sx.is_nan(),
            "singleton Sx is undefined (NaN), per the R2 ruling"
        );
        assert_eq!(stats.sigma_x, 0.0);
        assert_eq!(stats.min, x);
        assert_eq!(stats.max, x);
    }
}
