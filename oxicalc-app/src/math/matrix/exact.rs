//! Matrices of exact numbers. Every function returns `None` where a result is not
//! exact, or takes numbers beyond [`WORK_BITS`] on the way.

use oxicalc_core::{BinaryOp, Domain as _, ExactDomain, Integer, Number, Rational};

use super::{Matrix, MatrixError};

/// Largest number computed with, in bits, which bounds the time.
const WORK_BITS: usize = 10_000;

type Rows<T> = Vec<Vec<T>>;

/// A matrix after Gauss–Jordan elimination.
struct Reduced {
    /// In reduced row echelon form.
    rows: Rows<Number>,
    /// The column of each pivot. There is one per row, from the top.
    pivots: Vec<usize>,
    /// The determinant of the pivots' columns before the elimination, if as many as
    /// there are rows.
    determinant: Number,
}

pub fn add(a: &Matrix, b: &Matrix) -> Option<Matrix> {
    entrywise(BinaryOp::Add, a, b)
}

pub fn subtract(a: &Matrix, b: &Matrix) -> Option<Matrix> {
    entrywise(BinaryOp::Sub, a, b)
}

fn entrywise(op: BinaryOp, a: &Matrix, b: &Matrix) -> Option<Matrix> {
    let entries: Option<Vec<Number>> = a
        .iter()
        .zip(b.iter())
        .map(|(a, b)| apply(op, a, b))
        .collect();
    Some(Matrix::from_vec(a.nrows(), a.ncols(), entries?))
}

pub fn multiply(a: &Matrix, b: &Matrix) -> Option<Matrix> {
    let mut entries = Vec::with_capacity(a.nrows() * b.ncols());
    for column in b.column_iter() {
        for row in a.row_iter() {
            let products = row
                .iter()
                .zip(column.iter())
                .map(|(x, y)| apply(BinaryOp::Mul, x, y));
            let zero = Number::Exact(Rational::ZERO);
            entries.push(
                products
                    .into_iter()
                    .try_fold(zero, |sum, product| apply(BinaryOp::Add, &sum, &product?))?,
            );
        }
    }
    Some(Matrix::from_vec(a.nrows(), b.ncols(), entries))
}

/// The exact result of an operation, if it has one of reasonable size.
fn apply(op: BinaryOp, a: &Number, b: &Number) -> Option<Number> {
    ExactDomain::binary(op, a, b)
        .ok()
        .filter(|value| !matches!(value, Number::Float(_)) && value.bits() <= WORK_BITS)
}

/// `a·b⁻¹`, for a square `b`.
pub fn divide(a: &Matrix, b: &Matrix) -> Option<Result<Matrix, MatrixError>> {
    // x·b = a transposes to bᵀ·xᵀ = aᵀ, which elimination solves for xᵀ.
    let size = b.nrows();
    let rows = (0..size).map(|i| {
        let columns = b.column(i).into_iter().chain(a.column(i));
        columns.cloned().collect()
    });
    let reduced = reduce(rows.collect())?;
    // A pivot missing in bᵀ is found to the right of it instead.
    if !reduced.pivots.iter().copied().eq(0..size) {
        return Some(Err(MatrixError::Singular));
    }
    Some(Ok(Matrix::from_fn(a.nrows(), size, |i, j| {
        reduced.rows[j][size + i].clone()
    })))
}

/// The determinant of a square matrix.
pub fn determinant(m: &Matrix) -> Option<Number> {
    let reduced = reduce(rows(m))?;
    Some(if reduced.pivots.len() == m.nrows() {
        reduced.determinant
    } else {
        zero()
    })
}

pub fn rref(m: &Matrix) -> Option<Matrix> {
    let reduced = reduce(rows(m))?.rows.into_iter().flatten();
    Some(Matrix::from_row_iterator(m.nrows(), m.ncols(), reduced))
}

fn rows(m: &Matrix) -> Rows<Number> {
    m.row_iter()
        .map(|row| row.iter().cloned().collect())
        .collect()
}

fn zero() -> Number {
    Number::Exact(Rational::ZERO)
}

fn one() -> Number {
    Number::Exact(Rational::ONE)
}

fn is_zero(x: &Number) -> bool {
    matches!(x, Number::Exact(x) if x.is_zero())
}

fn reduce(rows: Rows<Number>) -> Option<Reduced> {
    let fraction = |entry: &Number| match entry {
        Number::Exact(entry) => Some(entry.clone()),
        _ => None,
    };
    let fractions: Option<Rows<Rational>> = rows
        .iter()
        .map(|row| row.iter().map(fraction).collect())
        .collect();
    match fractions {
        Some(fractions) => reduce_fractions(&fractions),
        None => reduce_numbers(rows),
    }
}

/// Bareiss' elimination, which stays within whole numbers: every entry is a minor of
/// the matrix, so dividing by the previous pivot leaves no remainder. Reducing
/// fractions in every step makes it about five times slower.
fn reduce_fractions(fractions: &Rows<Rational>) -> Option<Reduced> {
    let columns = fractions[0].len();
    // Multiplying a row by a number changes the determinant alone.
    let mut scale = Rational::ONE;
    let mut rows = Vec::with_capacity(fractions.len());
    for row in fractions {
        let factor = common_factor(row)?;
        let scaled = row.iter().map(|x| (x * &factor).to_integer().cloned());
        rows.push(scaled.collect::<Option<Vec<Integer>>>()?);
        scale = &scale * &factor;
    }
    let mut pivots = Vec::new();
    let mut previous = Integer::ONE;
    let mut negative = false;
    for column in 0..columns {
        let top = pivots.len();
        let Some(found) = (top..rows.len()).find(|&row| !rows[row][column].is_zero()) else {
            continue;
        };
        rows.swap(top, found);
        negative ^= top != found;
        let lead = std::mem::take(&mut rows[top]);
        let pivot = &lead[column];
        for (i, row) in rows.iter_mut().enumerate().filter(|&(i, _)| i != top) {
            let factor = row[column].clone();
            // The rows below are zero up to here, and those above up to their pivot,
            // which the formula would replace by the new one.
            let start = match pivots.get(i) {
                Some(&above) => {
                    row[above] = pivot.clone();
                    above + 1
                }
                None => column,
            };
            for (entry, lead) in row[start..].iter_mut().zip(&lead[start..]) {
                let minor = &(pivot * &*entry) - &(&factor * lead);
                *entry = minor.div_exact(&previous)?;
                if entry.bits() > WORK_BITS {
                    return None;
                }
            }
        }
        previous = pivot.clone();
        rows[top] = lead;
        pivots.push(column);
    }
    let entry = |x: Integer| Rational::new(x, previous.clone()).map(Number::from);
    let determinant = Rational::from(if negative {
        -&previous
    } else {
        previous.clone()
    });
    Some(Reduced {
        determinant: determinant.checked_div(&scale)?.into(),
        rows: rows
            .into_iter()
            .map(|row| row.into_iter().map(entry).collect())
            .collect::<Option<_>>()?,
        pivots,
    })
}

/// The number that turns the entries of a row into whole numbers without a common
/// divisor.
fn common_factor(row: &[Rational]) -> Option<Rational> {
    let mut multiple = Integer::ONE;
    let mut divisor = Integer::ZERO;
    for entry in row {
        let denominator = entry.denominator();
        let rest = denominator.div_exact(&multiple.gcd(denominator))?;
        multiple = &multiple * &rest;
        divisor = divisor.gcd(entry.numerator());
        if multiple.bits() > WORK_BITS {
            return None;
        }
    }
    Some(Rational::new(multiple, divisor).unwrap_or(Rational::ONE))
}

/// Gauss–Jordan elimination of entries with roots or π.
fn reduce_numbers(mut rows: Rows<Number>) -> Option<Reduced> {
    let columns = rows[0].len();
    let mut pivots = Vec::new();
    let mut determinant = one();
    for column in 0..columns {
        let top = pivots.len();
        let Some(found) = (top..rows.len()).find(|&row| !is_zero(&rows[row][column])) else {
            continue;
        };
        rows.swap(top, found);
        let mut lead = std::mem::take(&mut rows[top]);
        let pivot = lead[column].clone();
        determinant = apply(BinaryOp::Mul, &determinant, &pivot)?;
        if top != found {
            determinant = apply(BinaryOp::Sub, &zero(), &determinant)?;
        }
        for entry in &mut lead[column..] {
            *entry = apply(BinaryOp::Div, entry, &pivot)?;
        }
        for row in rows.iter_mut().filter(|row| !row.is_empty()) {
            let factor = row[column].clone();
            if is_zero(&factor) {
                continue;
            }
            for (entry, lead) in row[column..].iter_mut().zip(&lead[column..]) {
                let product = apply(BinaryOp::Mul, &factor, lead)?;
                *entry = apply(BinaryOp::Sub, entry, &product)?;
            }
        }
        rows[top] = lead;
        pivots.push(column);
    }
    Some(Reduced {
        rows,
        pivots,
        determinant,
    })
}
