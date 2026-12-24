//! Probability distributions, computed by `statrs` and `libm`.
//!
//! `statrs` accepts some non-finite parameters and returns degenerate results
//! for them, so every parameter is validated here first.

use std::f64::consts::SQRT_2;

use statrs::distribution::{
    Binomial, Continuous, ContinuousCDF, Discrete, DiscreteCDF, Normal, Poisson, StudentsT,
};

use super::MathError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distribution {
    Normal,
    Binomial,
    Poisson,
    StudentT,
}

/// Which function of the distribution to compute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Density, or probability of exactly x for discrete distributions.
    Pdf,
    /// Probability of at most x.
    Cdf,
}

impl Kind {
    pub const ALL: [Self; 2] = [Self::Pdf, Self::Cdf];

    pub fn name(self) -> &'static str {
        match self {
            Self::Pdf => "PDF",
            Self::Cdf => "CDF",
        }
    }
}

impl Distribution {
    pub const ALL: [Self; 4] = [Self::Normal, Self::Binomial, Self::Poisson, Self::StudentT];

    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Binomial => "Binomial",
            Self::Poisson => "Poisson",
            Self::StudentT => "Student t",
        }
    }

    /// Parameter names, in the order [`Distribution::evaluate`] takes them.
    pub fn parameters(self) -> &'static [&'static str] {
        match self {
            Self::Normal => &["μ", "σ", "x"],
            Self::Binomial => &["n", "p", "k"],
            Self::Poisson => &["λ", "k"],
            Self::StudentT => &["df", "x"],
        }
    }

    /// Evaluate at the given parameters, one per [`Distribution::parameters`].
    pub fn evaluate(self, kind: Kind, parameters: &[f64]) -> Result<f64, MathError> {
        const INVALID: MathError = MathError::InvalidInput("INVALID PARAMETERS");
        if !parameters.iter().all(|p| p.is_finite()) {
            return Err(MathError::InvalidInput("VALUES MUST BE FINITE"));
        }
        match (self, parameters) {
            (Self::Normal, &[mu, sigma, x]) => {
                require(sigma > 0.0, "σ MUST BE > 0")?;
                match kind {
                    Kind::Pdf => Normal::new(mu, sigma)
                        .map(|d| d.pdf(x))
                        .map_err(|_| INVALID),
                    // `statrs` is only good to about 1e-11 here.
                    Kind::Cdf => Ok(0.5 * libm::erfc((mu - x) / (sigma * SQRT_2))),
                }
            }
            (Self::Binomial, &[n, p, k]) => {
                let n = count(n, "n MUST BE A WHOLE NUMBER ≥ 0")?;
                require((0.0..=1.0).contains(&p), "p MUST BE IN [0, 1]")?;
                let k = count(k, "k MUST BE A WHOLE NUMBER ≥ 0")?;
                let d = Binomial::new(p, n).map_err(|_| INVALID)?;
                Ok(discrete(&d, kind, k))
            }
            (Self::Poisson, &[lambda, k]) => {
                require(lambda > 0.0, "λ MUST BE > 0")?;
                let k = count(k, "k MUST BE A WHOLE NUMBER ≥ 0")?;
                let d = Poisson::new(lambda).map_err(|_| INVALID)?;
                Ok(discrete(&d, kind, k))
            }
            (Self::StudentT, &[df, x]) => {
                require(df >= 1.0, "df MUST BE ≥ 1")?;
                let d = StudentsT::new(0.0, 1.0, df).map_err(|_| INVALID)?;
                Ok(match kind {
                    Kind::Pdf => d.pdf(x),
                    Kind::Cdf => d.cdf(x),
                })
            }
            _ => Err(INVALID),
        }
    }
}

fn discrete(d: &(impl Discrete<u64, f64> + DiscreteCDF<u64, f64>), kind: Kind, k: u64) -> f64 {
    match kind {
        Kind::Pdf => d.pmf(k),
        Kind::Cdf => d.cdf(k),
    }
}

fn require(condition: bool, rule: &'static str) -> Result<(), MathError> {
    condition.then_some(()).ok_or(MathError::InvalidInput(rule))
}

/// A whole number that converts to `u64` exactly.
fn count(value: f64, rule: &'static str) -> Result<u64, MathError> {
    require(
        value >= 0.0 && value.fract() == 0.0 && value < u64::MAX as f64,
        rule,
    )?;
    Ok(value as u64)
}

#[cfg(test)]
mod tests {
    use super::Distribution::*;
    use super::Kind::*;
    use super::*;

    /// Sources: Devore, "Probability and Statistics" 7th ed. appendix tables;
    /// NIST/SEMATECH e-Handbook eda3671–eda3672; exact binomial fractions.
    /// Tail values are from SciPy 1.x.
    #[test]
    fn published_values() {
        for (distribution, kind, parameters, want) in [
            (Normal, Pdf, &[0.0, 1.0, 0.0][..], 0.3989422804014327),
            (Normal, Cdf, &[0.0, 1.0, 0.0], 0.5),
            (Normal, Cdf, &[0.0, 1.0, 1.0], 0.8413447460685429),
            (Normal, Cdf, &[100.0, 15.0, 55.0], 0.0013498980316300957),
            (Normal, Cdf, &[0.0, 1.0, -10.0], 7.619853024160527e-24),
            (Binomial, Pdf, &[10.0, 0.5, 5.0], 0.24609375),
            (Binomial, Cdf, &[10.0, 0.5, 4.0], 0.376953125),
            (Binomial, Pdf, &[0.0, 0.5, 0.0], 1.0),
            (Binomial, Cdf, &[0.0, 0.5, 0.0], 1.0),
            (Binomial, Pdf, &[5.0, 0.0, 0.0], 1.0),
            (Binomial, Pdf, &[5.0, 0.0, 3.0], 0.0),
            (Binomial, Pdf, &[10.0, 0.5, 12.0], 0.0),
            (Binomial, Cdf, &[10.0, 0.5, 12.0], 1.0),
            (Poisson, Pdf, &[3.0, 0.0], 0.049787068367863944),
            (Poisson, Cdf, &[3.0, 2.0], 0.42319008112684353),
            (StudentT, Pdf, &[10.0, 0.0], 0.389108383966031),
            (StudentT, Cdf, &[10.0, 2.228], 0.9749941140914444),
            (StudentT, Cdf, &[1.0, 12.706], 0.9749995988209335),
        ] {
            let got = distribution.evaluate(kind, parameters).unwrap();
            assert!(
                (got - want).abs() <= 1e-9 * want,
                "{distribution:?} {kind:?} {parameters:?}: got {got}, want {want}"
            );
        }
    }

    #[test]
    fn invalid_parameters_are_rejected() {
        for (distribution, parameters) in [
            (Normal, &[0.0, 0.0, 0.0][..]),
            (Normal, &[f64::NAN, 1.0, 0.0]),
            (Normal, &[0.0, 1.0, f64::INFINITY]),
            (Normal, &[0.0, 1.0]),
            (Binomial, &[10.0, 1.5, 5.0]),
            (Binomial, &[-1.0, 0.5, 0.0]),
            (Binomial, &[2.5, 0.5, 1.0]),
            (Binomial, &[10.0, 0.5, 2.5]),
            (Poisson, &[0.0, 0.0]),
            (Poisson, &[3.0, -1.0]),
            (Poisson, &[3.0, 1.5]),
            (StudentT, &[0.0, 0.0]),
            (StudentT, &[f64::INFINITY, 1.0]),
        ] {
            for kind in Kind::ALL {
                assert!(
                    matches!(
                        distribution.evaluate(kind, parameters),
                        Err(MathError::InvalidInput(_))
                    ),
                    "{distribution:?} {parameters:?}"
                );
            }
        }
    }
}
