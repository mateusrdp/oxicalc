//! Matrix arithmetic. Every result is finite: a computation that leaves the
//! range of `f64` is an error, so `inf` and `NaN` never reach the screen.

use std::fmt;

use nalgebra::DMatrix;
use nalgebra::linalg::LU;

pub type Matrix = DMatrix<f64>;

/// Most rows or columns a matrix may have (D-048).
pub const MAX_SIZE: usize = 10;

/// Why a matrix computation has no answer. The display form is ready for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixError {
    Singular,
    NotSquare,
    SizeMismatch,
    Overflow,
}

impl fmt::Display for MatrixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Singular => "ERR: SINGULAR",
            Self::NotSquare => "ERR: NOT SQUARE",
            Self::SizeMismatch => "ERR: SIZE MISMATCH",
            Self::Overflow => "ERR: OVERFLOW",
        })
    }
}

impl std::error::Error for MatrixError {}

pub fn add(a: &Matrix, b: &Matrix) -> Result<Matrix, MatrixError> {
    require(a.shape() == b.shape(), MatrixError::SizeMismatch)?;
    finite(a + b)
}

pub fn subtract(a: &Matrix, b: &Matrix) -> Result<Matrix, MatrixError> {
    require(a.shape() == b.shape(), MatrixError::SizeMismatch)?;
    finite(a - b)
}

pub fn multiply(a: &Matrix, b: &Matrix) -> Result<Matrix, MatrixError> {
    require(a.ncols() == b.nrows(), MatrixError::SizeMismatch)?;
    finite(a * b)
}

/// `a·b⁻¹`, solved from the factors of `b` without forming the inverse.
pub fn divide(a: &Matrix, b: &Matrix) -> Result<Matrix, MatrixError> {
    require(b.is_square(), MatrixError::NotSquare)?;
    require(a.ncols() == b.nrows(), MatrixError::SizeMismatch)?;
    let factors = Factors::new(b);
    require(!factors.is_singular(b), MatrixError::Singular)?;
    finite(factors.solve(a).ok_or(MatrixError::Singular)?)
}

pub fn inverse(a: &Matrix) -> Result<Matrix, MatrixError> {
    require(a.is_square(), MatrixError::NotSquare)?;
    divide(&identity(a.nrows()), a)
}

/// Zero for a matrix that [`inverse`] reports as singular.
pub fn determinant(a: &Matrix) -> Result<f64, MatrixError> {
    require(a.is_square(), MatrixError::NotSquare)?;
    let factors = Factors::new(a);
    if factors.is_singular(a) {
        return Ok(0.0);
    }
    // The exponent is carried separately: the product of the first few pivots
    // can overflow even when the determinant itself is in range.
    let mut mantissa: f64 = factors.lu.p().determinant();
    let mut exponent = 0;
    for &pivot in factors.lu.u().diagonal().iter() {
        let (pivot_mantissa, pivot_exponent) = libm::frexp(pivot);
        let (product, carry) = libm::frexp(mantissa * pivot_mantissa);
        mantissa = product;
        exponent += pivot_exponent + carry;
    }
    let value = libm::ldexp(mantissa, exponent);
    require(value.is_finite(), MatrixError::Overflow)?;
    Ok(value)
}

pub fn transpose(a: &Matrix) -> Matrix {
    a.transpose()
}

pub fn identity(size: usize) -> Matrix {
    Matrix::identity(size, size)
}

/// Reduced row echelon form, by Gauss–Jordan elimination with partial pivoting.
pub fn rref(a: &Matrix) -> Result<Matrix, MatrixError> {
    let mut m = a.clone();
    let (rows, columns) = m.shape();
    // MATLAB's default, max(rows, columns)·ε·‖a‖∞. ε is applied before summing
    // so that the norm of huge entries cannot overflow.
    let norm = a
        .row_iter()
        .map(|row| row.iter().map(|v| v.abs() * f64::EPSILON).sum::<f64>())
        .fold(0.0, f64::max);
    let tolerance = rows.max(columns) as f64 * norm;

    let mut row = 0;
    for column in 0..columns {
        if row == rows {
            break;
        }
        let pivot = row + m.view((row, column), (rows - row, 1)).column(0).iamax();
        if m[(pivot, column)].abs() <= tolerance {
            m.view_mut((row, column), (rows - row, 1)).fill(0.0);
            continue;
        }
        m.swap_rows(row, pivot);
        let lead = m[(row, column)];
        m.row_mut(row).iter_mut().for_each(|v| *v /= lead);
        for other in (0..rows).filter(|&other| other != row) {
            let factor = m[(other, column)];
            for j in column + 1..columns {
                m[(other, j)] -= factor * m[(row, j)];
            }
            m[(other, column)] = 0.0;
        }
        row += 1;
    }
    finite(m)
}

/// The LU factorization behind determinant, inverse and division.
struct Factors {
    lu: LU<f64, nalgebra::Dyn, nalgebra::Dyn>,
}

impl Factors {
    /// `a` must be square.
    fn new(a: &Matrix) -> Self {
        Self {
            lu: LU::new(a.clone()),
        }
    }

    /// `x` with `x·a = b`, unless a pivot is exactly zero.
    fn solve(&self, b: &Matrix) -> Option<Matrix> {
        // With P·a = L·U, x·a = b transposes to Uᵀ·Lᵀ·(P·xᵀ) = bᵀ.
        let mut x = self
            .lu
            .u()
            .tr_solve_upper_triangular(&b.transpose())
            .and_then(|y| self.lu.l().tr_solve_lower_triangular(&y))?;
        self.lu.p().inv_permute_rows(&mut x);
        Some(x.transpose())
    }

    /// Whether rounding alone could explain the difference between `a` and a
    /// singular matrix: the condition number `‖|a⁻¹|·|a|‖∞` reaches 1/(n·ε).
    /// Rounding noise hides in the pivots of many rank-deficient matrices, so
    /// testing the pivots is not enough; unlike `‖a‖·‖a⁻¹‖`, this condition
    /// number also ignores how the rows are scaled.
    fn is_singular(&self, a: &Matrix) -> bool {
        let Some(inverse) = self.solve(&identity(a.nrows())) else {
            return true;
        };
        let product = inverse.abs() * a.abs();
        let condition = product.row_iter().map(|row| row.sum()).fold(0.0, f64::max);
        // An infinite value means the inverse overflows, which is reported as
        // such rather than as singular.
        condition.is_finite() && condition * a.nrows() as f64 * f64::EPSILON >= 1.0
    }
}

fn require(condition: bool, error: MatrixError) -> Result<(), MatrixError> {
    if condition { Ok(()) } else { Err(error) }
}

fn finite(m: Matrix) -> Result<Matrix, MatrixError> {
    require(m.iter().all(|v| v.is_finite()), MatrixError::Overflow)?;
    Ok(m)
}

#[cfg(test)]
mod tests {
    //! Expected values come from closed forms or exact hand arithmetic, never
    //! from the code under test.

    use super::*;

    fn matrix(rows: &[&[f64]]) -> Matrix {
        Matrix::from_fn(rows.len(), rows[0].len(), |i, j| rows[i][j])
    }

    /// Every entry agrees to `tolerance`, relative to the largest one wanted.
    #[track_caller]
    fn close(got: Result<Matrix, MatrixError>, want: &Matrix, tolerance: f64) {
        let got = got.unwrap();
        assert_eq!(got.shape(), want.shape());
        let error = (&got - want).amax();
        assert!(
            error <= tolerance * want.amax().max(1.0),
            "error {error}: got {got}want {want}"
        );
    }

    /// The Hilbert matrix 1/(i+j−1), condition number about 4.8E5 for n = 5
    /// and 1.5E10 for n = 8.
    fn hilbert(n: usize) -> Matrix {
        Matrix::from_fn(n, n, |i, j| 1.0 / (i + j + 1) as f64)
    }

    /// Its exact inverse, all integers: M.-D. Choi, "Tricks or Treats with the
    /// Hilbert Matrix", Amer. Math. Monthly 90 (1983) 301–312.
    fn hilbert_inverse(n: usize) -> Matrix {
        let choose =
            |n: usize, k: usize| (0..k).fold(1.0, |c, i| c * (n - i) as f64 / (i + 1) as f64);
        Matrix::from_fn(n, n, |i, j| {
            let (i, j) = (i + 1, j + 1);
            let sign = if (i + j) % 2 == 0 { 1.0 } else { -1.0 };
            sign * (i + j - 1) as f64
                * choose(n + i - 1, n - j)
                * choose(n + j - 1, n - i)
                * choose(i + j - 2, i - 1).powi(2)
        })
    }

    #[test]
    fn elementwise_and_products() {
        let a = matrix(&[&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]]);
        let b = matrix(&[&[6.0, 5.0, 4.0], &[3.0, 2.0, 1.0]]);
        close(add(&a, &b), &matrix(&[&[7.0; 3], &[7.0; 3]]), 0.0);
        close(
            subtract(&a, &b),
            &matrix(&[&[-5.0, -3.0, -1.0], &[1.0, 3.0, 5.0]]),
            0.0,
        );
        let c = matrix(&[&[7.0, 8.0], &[9.0, 10.0], &[11.0, 12.0]]);
        close(
            multiply(&a, &c),
            &matrix(&[&[58.0, 64.0], &[139.0, 154.0]]),
            0.0,
        );
        assert_eq!(
            transpose(&a),
            matrix(&[&[1.0, 4.0], &[2.0, 5.0], &[3.0, 6.0]])
        );
        assert_eq!(identity(2), matrix(&[&[1.0, 0.0], &[0.0, 1.0]]));
    }

    #[test]
    fn determinants() {
        // Cofactor expansion by hand.
        let a = matrix(&[&[6.0, 1.0, 1.0], &[4.0, -2.0, 5.0], &[2.0, 8.0, 7.0]]);
        assert!((determinant(&a).unwrap() + 306.0).abs() < 1e-12);
        // A row swap changes the sign.
        assert_eq!(determinant(&matrix(&[&[0.0, 1.0], &[1.0, 0.0]])), Ok(-1.0));
        // 1/det H(n) is OEIS A005249: 6048000, 266716800000 for n = 4, 5.
        for (n, reciprocal) in [(4, 6_048_000.0), (5, 266_716_800_000.0)] {
            let det = determinant(&hilbert(n)).unwrap();
            assert!((det * reciprocal - 1.0).abs() < 1e-10, "n={n}: {det}");
        }
    }

    #[test]
    fn determinants_at_the_edges_of_the_range() {
        let diagonal = |v: &[f64]| Matrix::from_diagonal(&nalgebra::DVector::from_column_slice(v));
        let spread = determinant(&diagonal(&[1e200, 1e200, 1e-300])).unwrap();
        assert!((spread / 1e100 - 1.0).abs() < 1e-14, "{spread}");
        assert_eq!(
            determinant(&diagonal(&[1e200, 1e200])),
            Err(MatrixError::Overflow)
        );
    }

    #[test]
    fn inverse_and_division() {
        // The 2×2 adjugate formula.
        let a = matrix(&[&[4.0, 7.0], &[2.0, 6.0]]);
        close(inverse(&a), &matrix(&[&[0.6, -0.7], &[-0.2, 0.4]]), 1e-15);
        close(inverse(&hilbert(5)), &hilbert_inverse(5), 1e-10);
        close(inverse(&hilbert(8)), &hilbert_inverse(8), 1e-5);
        // A·B⁻¹, not B⁻¹·A, for a non-symmetric divisor that needs pivoting.
        let b = matrix(&[&[0.0, 2.0, 1.0], &[1.0, 0.0, 0.0], &[3.0, 1.0, 1.0]]);
        let x = matrix(&[&[1.0, 2.0, 3.0], &[-4.0, 5.0, -6.0]]);
        close(divide(&multiply(&x, &b).unwrap(), &b), &x, 1e-14);
    }

    #[test]
    fn singular_and_nearly_singular() {
        let singular = [
            // Rank 2, but elimination leaves rounding noise instead of zero.
            matrix(&[&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0], &[7.0, 8.0, 9.0]]),
            // Dependent rows written in decimals.
            matrix(&[&[0.1, 0.2], &[0.3, 0.6]]),
            matrix(&[&[1.0, 1.0], &[1.0, 1.0 + f64::EPSILON]]),
            matrix(&[&[0.0]]),
        ];
        for a in singular {
            assert_eq!(inverse(&a), Err(MatrixError::Singular), "{a}");
            assert_eq!(divide(&a, &a), Err(MatrixError::Singular), "{a}");
            assert_eq!(determinant(&a), Ok(0.0), "{a}");
        }
        // Close to singular is still invertible: det is exactly d.
        let d = (1.0 + 1e-10) - 1.0;
        let near = matrix(&[&[1.0, 1.0], &[1.0, 1.0 + d]]);
        assert_eq!(determinant(&near), Ok(d));
        let want = matrix(&[&[(1.0 + d) / d, -1.0 / d], &[-1.0 / d, 1.0 / d]]);
        close(inverse(&near), &want, 1e-6);
        // Scaling alone does not make a matrix singular.
        let scaled = matrix(&[&[1e20, 0.0], &[0.0, 1.0]]);
        close(
            inverse(&scaled),
            &matrix(&[&[1e-20, 0.0], &[0.0, 1.0]]),
            0.0,
        );
    }

    /// Products of an n×k and a k×n integer matrix have rank at most k < n.
    #[test]
    fn rank_deficient_matrices_are_never_inverted() {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut digit = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % 19) as f64 - 9.0
        };
        for trial in 0..2000 {
            let n = 2 + trial % (MAX_SIZE - 1);
            let rank = 1 + trial / 9 % (n - 1);
            // Every other case is inexact in binary.
            let scale = if trial % 2 == 0 { 1.0 } else { 0.1 };
            let left = Matrix::from_fn(n, rank, |_, _| digit() * scale);
            let right = Matrix::from_fn(rank, n, |_, _| digit());
            let a = left * right;
            assert_eq!(inverse(&a), Err(MatrixError::Singular), "{a}");
        }
    }

    #[test]
    fn row_reduction() {
        // The magic-square examples of MATLAB's `rref` documentation.
        let magic3 = matrix(&[&[8.0, 1.0, 6.0], &[3.0, 5.0, 7.0], &[4.0, 9.0, 2.0]]);
        close(rref(&magic3), &identity(3), 1e-15);
        let magic4 = matrix(&[
            &[16.0, 2.0, 3.0, 13.0],
            &[5.0, 11.0, 10.0, 8.0],
            &[9.0, 7.0, 6.0, 12.0],
            &[4.0, 14.0, 15.0, 1.0],
        ]);
        let want = matrix(&[
            &[1.0, 0.0, 0.0, 1.0],
            &[0.0, 1.0, 0.0, 3.0],
            &[0.0, 0.0, 1.0, -3.0],
            &[0.0, 0.0, 0.0, 0.0],
        ]);
        let reduced = rref(&magic4).unwrap();
        assert_eq!(reduced.row(3).amax(), 0.0, "noise is cleared, not shown");
        close(Ok(reduced), &want, 1e-14);
        // Non-square, with a column that has no pivot: by hand.
        let wide = matrix(&[&[1.0, 2.0, 3.0], &[2.0, 4.0, 7.0]]);
        let want = matrix(&[&[1.0, 2.0, 0.0], &[0.0, 0.0, 1.0]]);
        close(rref(&wide), &want, 1e-15);
        close(rref(&hilbert(8)), &identity(8), 1e-5);
        assert_eq!(rref(&Matrix::zeros(2, 3)), Ok(Matrix::zeros(2, 3)));
    }

    #[test]
    fn one_by_one() {
        let (two, four) = (matrix(&[&[2.0]]), matrix(&[&[4.0]]));
        assert_eq!(add(&two, &four), Ok(matrix(&[&[6.0]])));
        assert_eq!(subtract(&two, &four), Ok(matrix(&[&[-2.0]])));
        assert_eq!(multiply(&two, &four), Ok(matrix(&[&[8.0]])));
        assert_eq!(divide(&two, &four), Ok(matrix(&[&[0.5]])));
        assert_eq!(determinant(&four), Ok(4.0));
        assert_eq!(inverse(&four), Ok(matrix(&[&[0.25]])));
        assert_eq!(rref(&four), Ok(identity(1)));
        assert_eq!(transpose(&four), four);
    }

    #[test]
    fn size_errors_and_overflow() {
        let wide = matrix(&[&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]]);
        assert_eq!(add(&wide, &identity(2)), Err(MatrixError::SizeMismatch));
        assert_eq!(
            subtract(&wide, &identity(3)),
            Err(MatrixError::SizeMismatch)
        );
        assert_eq!(multiply(&wide, &wide), Err(MatrixError::SizeMismatch));
        assert_eq!(divide(&wide, &identity(2)), Err(MatrixError::SizeMismatch));
        assert_eq!(divide(&wide, &wide), Err(MatrixError::NotSquare));
        assert_eq!(inverse(&wide), Err(MatrixError::NotSquare));
        assert_eq!(determinant(&wide), Err(MatrixError::NotSquare));
        let huge = matrix(&[&[f64::MAX]]);
        assert_eq!(add(&huge, &huge), Err(MatrixError::Overflow));
        assert_eq!(multiply(&huge, &huge), Err(MatrixError::Overflow));
        assert_eq!(
            inverse(&matrix(&[&[f64::MIN_POSITIVE * f64::EPSILON]])),
            Err(MatrixError::Overflow)
        );
    }
}
