//! One-variable summary statistics.

use super::{MathError, sum};

/// The TI-84 `1-Var Stats` output set.
#[derive(Debug, Clone, PartialEq)]
pub struct OneVarStats {
    pub n: usize,
    pub sum: f64,
    pub sum_sq: f64,
    pub mean: f64,
    pub median: f64,
    /// Sample standard deviation (divisor n−1); NaN for a single value.
    pub sample_sd: f64,
    /// Population standard deviation (divisor n).
    pub population_sd: f64,
    pub min: f64,
    pub max: f64,
}

pub fn one_var_stats(data: &[f64]) -> Result<OneVarStats, MathError> {
    if data.is_empty() {
        return Err(MathError::EmptyList);
    }
    let n = data.len();
    let total = sum(data.iter().copied());
    let mean = total / n as f64;
    let mut sorted = data.to_vec();
    sorted.sort_by(f64::total_cmp);
    let median = if n % 2 == 1 {
        sorted[n / 2]
    } else {
        sorted[n / 2 - 1].midpoint(sorted[n / 2])
    };
    // Squared deviations rather than Σx² − n·x̄², which cancels when the
    // spread is small next to the mean.
    let squares = sum(data.iter().map(|x| (x - mean) * (x - mean)));
    Ok(OneVarStats {
        n,
        sum: total,
        sum_sq: sum(data.iter().map(|x| x * x)),
        mean,
        median,
        sample_sd: (squares / (n - 1) as f64).sqrt(),
        population_sd: (squares / n as f64).sqrt(),
        min: sorted[0],
        max: sorted[n - 1],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_lists() {
        for (data, want) in [
            (
                &[2.0, 3.0, 5.0, 1.0, 4.0][..],
                [
                    15.0,
                    55.0,
                    3.0,
                    3.0,
                    2.5_f64.sqrt(),
                    2.0_f64.sqrt(),
                    1.0,
                    5.0,
                ],
            ),
            (
                &[4.0, 6.0, 8.0, 8.0, 9.0],
                [35.0, 261.0, 7.0, 8.0, 2.0, 3.2_f64.sqrt(), 4.0, 9.0],
            ),
            (
                &[4.0, 1.0, 3.0, 2.0],
                [
                    10.0,
                    30.0,
                    2.5,
                    2.5,
                    (5.0_f64 / 3.0).sqrt(),
                    1.25_f64.sqrt(),
                    1.0,
                    4.0,
                ],
            ),
        ] {
            let s = one_var_stats(data).unwrap();
            assert_eq!(s.n, data.len());
            let got = [
                s.sum,
                s.sum_sq,
                s.mean,
                s.median,
                s.sample_sd,
                s.population_sd,
                s.min,
                s.max,
            ];
            assert_eq!(got, want, "{data:?}");
        }
    }

    #[test]
    fn empty_and_single() {
        assert_eq!(one_var_stats(&[]), Err(MathError::EmptyList));
        let s = one_var_stats(&[42.0]).unwrap();
        assert!(s.sample_sd.is_nan());
        assert_eq!((s.mean, s.median, s.population_sd), (42.0, 42.0, 0.0));
    }

    #[test]
    fn small_spread_on_a_large_mean() {
        // NIST StRD "NumAcc4": sample standard deviation is exactly 0.1.
        let mut data = vec![10_000_000.2];
        for _ in 0..500 {
            data.extend([10_000_000.1, 10_000_000.3]);
        }
        let s = one_var_stats(&data).unwrap();
        assert!((s.sample_sd - 0.1).abs() < 1e-8, "{}", s.sample_sd);
        assert!((s.mean - 10_000_000.2).abs() < 1e-8);
    }
}
