//! Least-squares fits of the TI-84 regression models.

use super::{MathError, sum};

/// A regression model. Coefficients are reported in the order they appear in
/// [`Model::equation`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    Linear,
    Quadratic,
    Exponential,
    Logarithmic,
}

/// A fitted model.
#[derive(Debug, Clone, PartialEq)]
pub struct Fit {
    /// a, b (and c) of the model's equation.
    pub coefficients: Vec<f64>,
    /// Correlation; only the models that are linear after a transform have one.
    pub r: Option<f64>,
    /// Coefficient of determination. Like `r`, NaN when every y is equal.
    pub r2: f64,
}

impl Model {
    pub const ALL: [Self; 4] = [
        Self::Linear,
        Self::Quadratic,
        Self::Exponential,
        Self::Logarithmic,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Linear => "LinReg",
            Self::Quadratic => "QuadReg",
            Self::Exponential => "ExpReg",
            Self::Logarithmic => "LnReg",
        }
    }

    pub fn equation(self) -> &'static str {
        match self {
            Self::Linear => "y=ax+b",
            Self::Quadratic => "y=ax²+bx+c",
            Self::Exponential => "y=a·b^x",
            Self::Logarithmic => "y=a+b·ln(x)",
        }
    }

    /// Fit the model to the points. The exponential and logarithmic models
    /// minimise the error of the transformed data, as the TI-84 does.
    pub fn fit(self, xs: &[f64], ys: &[f64]) -> Result<Fit, MathError> {
        if xs.is_empty() || ys.is_empty() {
            return Err(MathError::EmptyList);
        }
        if xs.len() != ys.len() {
            return Err(MathError::LengthMismatch);
        }
        match self {
            Self::Linear => line(xs, ys, |slope, intercept| [slope, intercept]),
            Self::Quadratic => parabola(xs, ys),
            Self::Exponential => {
                let logs = logarithms(ys, "Y VALUES MUST BE > 0")?;
                line(xs, &logs, |slope, intercept| [intercept.exp(), slope.exp()])
            }
            Self::Logarithmic => {
                let logs = logarithms(xs, "X VALUES MUST BE > 0")?;
                line(&logs, ys, |slope, intercept| [intercept, slope])
            }
        }
    }
}

fn logarithms(values: &[f64], rule: &'static str) -> Result<Vec<f64>, MathError> {
    if values.iter().any(|&v| v <= 0.0) {
        return Err(MathError::InvalidInput(rule));
    }
    Ok(values.iter().map(|v| v.ln()).collect())
}

fn mean(values: &[f64]) -> f64 {
    sum(values.iter().copied()) / values.len() as f64
}

/// Σ aᵢ·bᵢ.
fn dot(a: &[f64], b: &[f64]) -> f64 {
    sum(a.iter().zip(b).map(|(a, b)| a * b))
}

fn centered(values: &[f64]) -> (f64, Vec<f64>) {
    let mean = mean(values);
    (mean, values.iter().map(|v| v - mean).collect())
}

/// Distinct values are counted on the data itself: the computed variance of
/// equal values can come out as rounding noise instead of zero.
fn require_distinct(xs: &[f64], minimum: usize) -> Result<(), MathError> {
    let mut sorted = xs.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted.dedup();
    if sorted.len() < minimum {
        Err(MathError::TooFewPoints)
    } else {
        Ok(())
    }
}

/// Straight-line fit; `coefficients` maps slope and intercept to the model's.
fn line(xs: &[f64], ys: &[f64], coefficients: fn(f64, f64) -> [f64; 2]) -> Result<Fit, MathError> {
    require_distinct(xs, 2)?;
    let (x_mean, dx) = centered(xs);
    let (y_mean, dy) = centered(ys);
    let (sxx, sxy, syy) = (dot(&dx, &dx), dot(&dx, &dy), dot(&dy, &dy));
    let slope = sxy / sxx;
    let r = sxy / (sxx.sqrt() * syy.sqrt());
    Ok(Fit {
        coefficients: coefficients(slope, y_mean - slope * x_mean).to_vec(),
        r: Some(r),
        r2: r * r,
    })
}

/// Quadratic fit through orthogonal polynomials of the centred, scaled x.
/// The textbook normal equations need Σx⁴ and lose every digit of `c` when x
/// is far from zero, e.g. for years.
fn parabola(xs: &[f64], ys: &[f64]) -> Result<Fit, MathError> {
    require_distinct(xs, 3)?;
    let n = xs.len() as f64;
    let (x_mean, dx) = centered(xs);
    let scale = dx.iter().fold(0.0_f64, |max, d| max.max(d.abs()));
    let u: Vec<f64> = dx.iter().map(|d| d / scale).collect();
    let (y_mean, dy) = centered(ys);

    // Basis 1, u, q = u² − αu − β, orthogonal over the data.
    let uu = dot(&u, &u);
    let alpha = sum(u.iter().map(|u| u * u * u)) / uu;
    let beta = uu / n;
    let q: Vec<f64> = u.iter().map(|u| u * u - alpha * u - beta).collect();
    let linear = dot(&u, &dy) / uu;
    let quadratic = dot(&q, &dy) / dot(&q, &q);

    // Rewrite y_mean + linear·u + quadratic·q in powers of x − x_mean, then x.
    let a = quadratic / (scale * scale);
    let slope = (linear - quadratic * alpha) / scale;
    let height = y_mean - quadratic * beta;
    let residuals: Vec<f64> = u
        .iter()
        .zip(&q)
        .zip(&dy)
        .map(|((u, q), dy)| dy - linear * u - quadratic * q)
        .collect();
    Ok(Fit {
        coefficients: vec![
            a,
            slope - 2.0 * a * x_mean,
            height + (a * x_mean - slope) * x_mean,
        ],
        r: None,
        r2: 1.0 - dot(&residuals, &residuals) / dot(&dy, &dy),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn check(model: Model, xs: &[f64], ys: &[f64], want: &[f64], r2: f64) {
        let fit = model.fit(xs, ys).unwrap();
        assert_eq!(fit.coefficients.len(), want.len());
        for (got, want) in fit
            .coefficients
            .iter()
            .chain([&fit.r2])
            .zip(want.iter().chain([&r2]))
        {
            assert!(
                (got - want).abs() <= 1e-12 * want.abs().max(1.0),
                "{model:?}: got {fit:?}, want {want:?}"
            );
        }
    }

    const FIVE: [f64; 5] = [1.0, 2.0, 3.0, 4.0, 5.0];

    #[test]
    fn exact_fits() {
        check(
            Model::Linear,
            &FIVE[..3],
            &[2.0, 4.0, 6.0],
            &[2.0, 0.0],
            1.0,
        );
        check(
            Model::Linear,
            &FIVE[..3],
            &[3.0, 5.0, 7.0],
            &[2.0, 1.0],
            1.0,
        );
        // y = x² + 2x + 3 and y = 2·3ˣ.
        check(
            Model::Quadratic,
            &FIVE,
            &[6.0, 11.0, 18.0, 27.0, 38.0],
            &[1.0, 2.0, 3.0],
            1.0,
        );
        check(
            Model::Exponential,
            &FIVE[..4],
            &[6.0, 18.0, 54.0, 162.0],
            &[2.0, 3.0],
            1.0,
        );
        // y = 1 + 2·ln x.
        let e = std::f64::consts::E;
        check(
            Model::Logarithmic,
            &[1.0, e, e * e],
            &[1.0, 3.0, 5.0],
            &[1.0, 2.0],
            1.0,
        );
    }

    /// TI-84 LinReg(ax+b) on L1={1..5}, L2={6,11,18,27,38}.
    #[test]
    fn inexact_linear_fit() {
        let ys = [6.0, 11.0, 18.0, 27.0, 38.0];
        check(Model::Linear, &FIVE, &ys, &[8.0, -4.0], 0.9785932721712537);
        let r = Model::Linear.fit(&FIVE, &ys).unwrap().r.unwrap();
        assert!((r - 0.9892387336589958).abs() < 1e-15);
    }

    #[test]
    fn quadratic_far_from_the_origin() {
        // y = 3(x − 2010)² + 2 over 2000..=2020.
        let xs: Vec<f64> = (2000..=2020).map(f64::from).collect();
        let ys: Vec<f64> = xs
            .iter()
            .map(|x| 3.0 * (x - 2010.0).powi(2) + 2.0)
            .collect();
        check(
            Model::Quadratic,
            &xs,
            &ys,
            &[3.0, -12060.0, 12_120_302.0],
            1.0,
        );
    }

    #[test]
    fn constant_y_has_no_correlation() {
        let fit = Model::Linear.fit(&FIVE[..3], &[4.0; 3]).unwrap();
        assert_eq!(fit.coefficients, [0.0, 4.0]);
        assert!(fit.r.unwrap().is_nan() && fit.r2.is_nan());
    }

    #[test]
    fn unusable_data_is_rejected() {
        use MathError::*;
        for (model, xs, ys, want) in [
            (Model::Linear, &[][..], &[][..], EmptyList),
            (Model::Linear, &[1.0], &[1.0, 2.0], LengthMismatch),
            (Model::Linear, &[1.0], &[2.0], TooFewPoints),
            // 0.1 three times has a computed variance slightly above zero.
            (Model::Linear, &[0.1; 3], &[1.0, 2.0, 3.0], TooFewPoints),
            (
                Model::Quadratic,
                &[1.0, 1.0, 2.0, 2.0],
                &[1.0, 2.0, 3.0, 4.0],
                TooFewPoints,
            ),
            (
                Model::Exponential,
                &[1.0, 2.0],
                &[1.0, 0.0],
                InvalidInput("Y VALUES MUST BE > 0"),
            ),
            (
                Model::Logarithmic,
                &[-1.0, 1.0],
                &[1.0, 2.0],
                InvalidInput("X VALUES MUST BE > 0"),
            ),
        ] {
            assert_eq!(model.fit(xs, ys), Err(want), "{model:?} {xs:?}");
        }
    }
}
