//! Matrix arithmetic. Results are exact where all entries are, and floats otherwise:
//! the operations here try [`exact`] first and fall back to [`float`].

mod exact;
mod float;

use std::fmt;

use nalgebra::DMatrix;
use oxicalc_core::{Number, Rational};

pub type Matrix = DMatrix<Number>;

/// Most rows or columns a matrix may have (D-048).
pub const MAX_SIZE: usize = 10;

/// Largest exact entry, in bits of all its parts: about 400 digits, which is also the
/// longest number shown in full. Longer ones are floats.
const MAX_ENTRY_BITS: usize = 1_330;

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

/// `value` as an entry, which is a float if it is too long.
pub fn entry(value: Number) -> Number {
    if value.bits() > MAX_ENTRY_BITS {
        Number::Float(value.to_f64())
    } else {
        value
    }
}

pub fn add(a: &Matrix, b: &Matrix) -> Result<Matrix, MatrixError> {
    require(a.shape() == b.shape(), MatrixError::SizeMismatch)?;
    of_two(a, b, exact::add, float::add)
}

pub fn subtract(a: &Matrix, b: &Matrix) -> Result<Matrix, MatrixError> {
    require(a.shape() == b.shape(), MatrixError::SizeMismatch)?;
    of_two(a, b, exact::subtract, float::subtract)
}

pub fn multiply(a: &Matrix, b: &Matrix) -> Result<Matrix, MatrixError> {
    require(a.ncols() == b.nrows(), MatrixError::SizeMismatch)?;
    of_two(a, b, exact::multiply, float::multiply)
}

/// `a·b⁻¹`.
pub fn divide(a: &Matrix, b: &Matrix) -> Result<Matrix, MatrixError> {
    require(b.is_square(), MatrixError::NotSquare)?;
    require(a.ncols() == b.nrows(), MatrixError::SizeMismatch)?;
    if is_exact(a) && is_exact(b) {
        match exact::divide(a, b) {
            Some(Ok(quotient)) if has_short_entries(&quotient) => return Ok(quotient),
            Some(Err(error)) => return Err(error),
            _ => {}
        }
    }
    float::divide(&to_floats(a), &to_floats(b)).map(from_floats)
}

pub fn inverse(a: &Matrix) -> Result<Matrix, MatrixError> {
    require(a.is_square(), MatrixError::NotSquare)?;
    if is_exact(a) {
        divide(&identity(a.nrows()), a)
    } else {
        float::inverse(&to_floats(a)).map(from_floats)
    }
}

/// Zero exactly for a matrix that [`inverse`] reports as singular.
pub fn determinant(a: &Matrix) -> Result<Number, MatrixError> {
    require(a.is_square(), MatrixError::NotSquare)?;
    if is_exact(a)
        && let Some(determinant) = exact::determinant(a)
    {
        return Ok(determinant);
    }
    float::determinant(&to_floats(a)).map(Number::Float)
}

/// Reduced row echelon form.
pub fn rref(a: &Matrix) -> Result<Matrix, MatrixError> {
    if is_exact(a)
        && let Some(reduced) = exact::rref(a).filter(has_short_entries)
    {
        return Ok(reduced);
    }
    float::rref(&to_floats(a)).map(from_floats)
}

pub fn transpose(a: &Matrix) -> Matrix {
    a.transpose()
}

pub fn identity(size: usize) -> Matrix {
    Matrix::from_fn(size, size, |i, j| {
        Number::Exact(if i == j {
            Rational::ONE
        } else {
            Rational::ZERO
        })
    })
}

fn of_two(
    a: &Matrix,
    b: &Matrix,
    exact: fn(&Matrix, &Matrix) -> Option<Matrix>,
    float: fn(&float::Matrix, &float::Matrix) -> Result<float::Matrix, MatrixError>,
) -> Result<Matrix, MatrixError> {
    if is_exact(a)
        && is_exact(b)
        && let Some(result) = exact(a, b).filter(has_short_entries)
    {
        return Ok(result);
    }
    float(&to_floats(a), &to_floats(b)).map(from_floats)
}

fn is_exact(m: &Matrix) -> bool {
    !m.iter().any(|entry| matches!(entry, Number::Float(_)))
}

fn has_short_entries(m: &Matrix) -> bool {
    m.iter().all(|entry| entry.bits() <= MAX_ENTRY_BITS)
}

fn to_floats(m: &Matrix) -> float::Matrix {
    m.map(|entry| entry.to_f64())
}

fn from_floats(m: float::Matrix) -> Matrix {
    m.map(Number::Float)
}

fn require(condition: bool, error: MatrixError) -> Result<(), MatrixError> {
    if condition { Ok(()) } else { Err(error) }
}

#[cfg(test)]
mod tests {
    //! Expected values come from closed forms, published tables or hand arithmetic,
    //! never from the code under test.

    use oxicalc_core::{BinaryOp, Domain as _, ExactDomain, Integer, Settings, evaluate};

    use super::*;

    fn number(text: &str) -> Number {
        evaluate::<ExactDomain>(text, Settings::default(), &|_| None).unwrap()
    }

    /// Rows separated by semicolons.
    fn matrix(text: &str) -> Matrix {
        let rows = text.split(';').map(|row| row.split_whitespace());
        let entries = rows.clone().flatten().map(number);
        Matrix::from_row_iterator(
            rows.count(),
            text.split_whitespace().count() / text.split(';').count(),
            entries,
        )
    }

    fn whole(n: i64) -> Number {
        Number::Exact(n.into())
    }

    /// The Hilbert matrix 1/(i+j−1).
    fn hilbert(n: usize) -> Matrix {
        Matrix::from_fn(n, n, |i, j| {
            Rational::new(1.into(), (i as i64 + j as i64 + 1).into())
                .unwrap()
                .into()
        })
    }

    /// Its inverse: M.-D. Choi, "Tricks or Treats with the Hilbert Matrix", Amer.
    /// Math. Monthly 90 (1983) 301–312.
    fn hilbert_inverse(n: usize) -> Matrix {
        let choose =
            |n: usize, k: usize| (0..k).fold(1_i64, |c, i| c * (n - i) as i64 / (i + 1) as i64);
        Matrix::from_fn(n, n, |i, j| {
            let (i, j) = (i + 1, j + 1);
            let sign = if (i + j) % 2 == 0 { 1 } else { -1 };
            whole(
                sign * (i + j - 1) as i64
                    * choose(n + i - 1, n - j)
                    * choose(n + j - 1, n - i)
                    * choose(i + j - 2, i - 1).pow(2),
            )
        })
    }

    /// Floats lose all digits of these from n = 12 or so, and most at 10.
    #[test]
    fn hilbert_matrices() {
        // 1/det: OEIS A005249.
        let reciprocals = [
            "1",
            "12",
            "2160",
            "6048000",
            "266716800000",
            "186313420339200000",
            "2067909047925770649600000",
            "365356847125734485878112256000000",
            "1028781784378569697887052962909388800000000",
            "46206893947914691316295628839036278726983680000000000",
        ];
        for (n, reciprocal) in (1..).zip(reciprocals) {
            let h = hilbert(n);
            assert_eq!(determinant(&h), Ok(number(&format!("1/{reciprocal}"))));
            assert_eq!(inverse(&h), Ok(hilbert_inverse(n)));
            assert_eq!(divide(&h, &h), Ok(identity(n)));
            assert_eq!(multiply(&h, &hilbert_inverse(n)), Ok(identity(n)));
            assert_eq!(rref(&h), Ok(identity(n)));
        }
    }

    #[test]
    fn determinants() {
        for (entries, expected, source) in [
            ("6 1 1; 4 -2 5; 2 8 7", "-306", "cofactor expansion"),
            ("0 1; 1 0", "-1", "one exchange"),
            ("0 0 1; 1 0 0; 0 1 0", "1", "two exchanges"),
            ("1/2 1/3; 1/4 1/5", "1/60", "1/10 - 1/12"),
            ("1 2 3; 4 5 6; 7 8 9", "0", "rows in arithmetic progression"),
            (
                "0.1 0.2; 0.3 0.6",
                "0",
                "the second row is thrice the first",
            ),
            ("1 1 1; 1 2 4; 1 3 9", "2", "Vandermonde: (2-1)(3-1)(3-2)"),
            ("√3/2 -1/2; 1/2 √3/2", "1", "a rotation"),
            ("√2 √3; √3 √2", "-1", "2 - 3"),
            ("√2 2; 1 √2", "0", "2 - 2"),
            (
                "1 √2 √3; √2 2 √6; √3 √6 3",
                "0",
                "rank 1: the product of a column and itself",
            ),
            ("π 0; 5 1/2", "π/2", "triangular"),
        ] {
            assert_eq!(
                determinant(&matrix(entries)),
                Ok(number(expected)),
                "{source}"
            );
        }
    }

    #[test]
    fn arithmetic() {
        let a = matrix("1 2 3; 4 5 6");
        let b = matrix("1/2 1/3 -1; 0 √2 π");
        assert_eq!(add(&a, &a), Ok(matrix("2 4 6; 8 10 12")));
        assert_eq!(subtract(&b, &b), Ok(matrix("0 0 0; 0 0 0")));
        assert_eq!(
            multiply(&a, &matrix("1/7 8; 1/9 10; 1/11 12")).map(|m| m[(0, 0)].clone()),
            Ok(number("442/693")),
            "1/7 + 2/9 + 3/11"
        );
        assert_eq!(
            multiply(&a, &matrix("7 8; 9 10; 11 12")),
            Ok(matrix("58 64; 139 154"))
        );
        assert_eq!(transpose(&a), matrix("1 4; 2 5; 3 6"));
        assert_eq!(identity(2), matrix("1 0; 0 1"));
    }

    #[test]
    fn inverse_and_division() {
        // The 2×2 adjugate formula.
        assert_eq!(
            inverse(&matrix("4 7; 2 6")),
            Ok(matrix("3/5 -7/10; -1/5 2/5"))
        );
        assert_eq!(inverse(&matrix("1 √2; √2 1")), Ok(matrix("-1 √2; √2 -1")));
        let turn = matrix("(√6+√2)/4 (√2-√6)/4; (√6-√2)/4 (√6+√2)/4");
        assert_eq!(inverse(&turn), Ok(transpose(&turn)), "a rotation by 15°");
        // A·B⁻¹, not B⁻¹·A, for a divisor that needs an exchange.
        let b = matrix("0 2 1; 1 0 0; 3 1 1");
        let x = matrix("1/2 2 3; -4 5/3 -6");
        assert_eq!(divide(&multiply(&x, &b).unwrap(), &b), Ok(x));
        for singular in ["1 2 3; 4 5 6; 7 8 9", "0", "0.1 0.2; 0.3 0.6", "√2 2; 1 √2"] {
            assert_eq!(
                inverse(&matrix(singular)),
                Err(MatrixError::Singular),
                "{singular}"
            );
        }
        // Floats take this for singular (D-049), but its determinant is 1E-20.
        let near = matrix("1 1; 1 1+1E-20");
        assert_eq!(determinant(&near), Ok(number("1E-20")));
        assert_eq!(inverse(&near), Ok(matrix("1E20+1 -1E20; -1E20 1E20")));
    }

    #[test]
    fn row_reduction() {
        for (entries, expected, source) in [
            (
                "16 2 3 13; 5 11 10 8; 9 7 6 12; 4 14 15 1",
                "1 0 0 1; 0 1 0 3; 0 0 1 -3; 0 0 0 0",
                "magic(4) in MATLAB's documentation of rref",
            ),
            (
                "1 2 3; 2 4 7",
                "1 2 0; 0 0 1",
                "no pivot in the second column",
            ),
            (
                "0 0 2 4; 0 3 6 9; 0 3 8 13",
                "0 1 0 -1; 0 0 1 2; 0 0 0 0",
                "by hand",
            ),
            (
                "2 1 5 0 1; 4 2 9 0 3; 6 3 8 1 1",
                "1 1/2 0 0 3; 0 0 1 0 -1; 0 0 0 1 -9",
                "by hand",
            ),
            ("0 0; 0 0", "0 0; 0 0", "nothing to reduce"),
            ("1E-300 1; 0 1E-300", "1 0; 0 1", "no tolerance"),
            (
                "√2 2 0; 1 √2 1",
                "1 √2 0; 0 0 1",
                "the second column is √2 times the first",
            ),
        ] {
            assert_eq!(rref(&matrix(entries)), Ok(matrix(expected)), "{source}");
        }
    }

    /// One float makes a result float, with the values and rules of D-049.
    #[test]
    fn a_float_entry_makes_a_result_float() {
        let mut a = matrix("1 2 3; 4 5 6; 7 8 9");
        a[(2, 2)] = Number::Float(9.0);
        let floats = to_floats(&a);
        assert_eq!(determinant(&a), Ok(Number::Float(0.0)));
        assert_eq!(inverse(&a), Err(MatrixError::Singular));
        for (got, want) in [
            (rref(&a), float::rref(&floats)),
            (add(&a, &a), float::add(&floats, &floats)),
            (multiply(&identity(3), &a), Ok(floats.clone())),
        ] {
            assert_eq!(got, want.map(from_floats));
        }
        assert_eq!(transpose(&a)[(0, 1)], whole(4), "nothing is calculated");
        // So does a result that is not exact by nature: 1/π, and five roots.
        let inverse = inverse(&matrix("π 0; 0 1")).unwrap();
        assert_eq!(inverse[(0, 0)], Number::Float(1.0 / std::f64::consts::PI));
        let sum = multiply(&matrix("1 1 1 1 1"), &matrix("√2; √3; √5; √7; √11"));
        assert!(matches!(sum.unwrap()[(0, 0)], Number::Float(_)));
    }

    #[test]
    fn long_entries_become_floats() {
        assert_eq!(entry(number("2^600/3^400")), number("2^600/3^400"));
        assert!(matches!(entry(number("3^900/2^900")), Number::Float(_)));
        let long = matrix("3^300/2^400 1; 1 3^300/2^400");
        let square = multiply(&long, &long).unwrap();
        assert!(!is_exact(&square) && is_exact(&add(&long, &long).unwrap()));
    }

    #[test]
    fn size_errors_come_first() {
        let wide = matrix("1 2 3; 4 5 6");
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
    }

    /// Times of the slowest operations on 10×10 matrices, for the entries that take
    /// longest within the limits: `cargo test --release -p oxicalc-app slowest --
    /// --ignored --nocapture`.
    #[test]
    #[ignore = "measures instead of testing"]
    fn slowest_matrices() {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut random = |bits: usize| {
            let digits = (0..bits.div_ceil(32)).fold(Integer::ONE, |number, _| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                &number.shifted_left(32) + &Integer::from((state >> 32) as i64)
            });
            digits.div_mod(&Integer::ONE.shifted_left(bits)).1
        };
        let mut square = |above: usize, below: usize, roots: &[i64]| {
            Matrix::from_fn(MAX_SIZE, MAX_SIZE, |_, _| {
                let mut part = || {
                    let denominator = &random(below) + &Integer::ONE;
                    Rational::new(random(above), denominator).unwrap()
                };
                let mut entry = whole(0);
                for &root in roots {
                    let root = oxicalc_core::Surd::sqrt(&root.into()).unwrap();
                    let term = Number::from(root.times(&part()));
                    entry = ExactDomain::binary(BinaryOp::Add, &entry, &term).unwrap();
                }
                entry
            })
        };
        // One root among large fractions takes the slower method through all sizes.
        let with_root = |mut m: Matrix| {
            m[(MAX_SIZE - 1, MAX_SIZE - 1)] = number("√2");
            m
        };
        let kinds = [
            ("3 digits", square(10, 0, &[1])),
            ("20-digit fractions", square(66, 66, &[1])),
            ("100 digits", square(330, 0, &[1])),
            ("180-digit fractions", square(600, 600, &[1])),
            ("300 digits", square(1000, 0, &[1])),
            ("100 digits, one √2", with_root(square(330, 0, &[1]))),
            ("300 digits, one √2", with_root(square(1000, 0, &[1]))),
            (
                "20-digit fractions, one √2",
                with_root(square(66, 66, &[1])),
            ),
            ("a+b√2, 1 digit", square(3, 0, &[1, 2])),
            ("a+b√2, 6 digits", square(20, 0, &[1, 2])),
            ("a+b√2, 90 digits", square(300, 0, &[1, 2])),
            ("a+b√2+c√3+d√6, 1 digit", square(3, 0, &[1, 2, 3, 6])),
            ("a+b√2+c√3+d√6, 90 digits", square(300, 0, &[1, 2, 3, 6])),
            (
                "floats",
                square(10, 0, &[1]).map(|x| Number::Float(x.to_f64() + 0.1)),
            ),
        ];
        for (name, m) in &kinds {
            let time = |run: &dyn Fn() -> bool| {
                let runs = (0..15).map(|_| {
                    let start = std::time::Instant::now();
                    let exact = run();
                    (start.elapsed(), if exact { "exact" } else { "float" })
                });
                runs.min().unwrap()
            };
            println!("{name}");
            println!(
                "  inverse     {:?}",
                time(&|| inverse(m).is_ok_and(|m| is_exact(&m)))
            );
            println!(
                "  rref        {:?}",
                time(&|| rref(m).is_ok_and(|m| is_exact(&m)))
            );
            println!(
                "  product     {:?}",
                time(&|| multiply(m, m).is_ok_and(|m| is_exact(&m)))
            );
            println!(
                "  determinant {:?}",
                time(&|| { determinant(m).is_ok_and(|x| !matches!(x, Number::Float(_))) })
            );
        }
    }
}
