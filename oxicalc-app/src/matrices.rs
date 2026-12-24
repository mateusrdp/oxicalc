//! Matrices [A]–[J] and [Ans], stored in `matrices.toml`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::math::matrix::{MAX_SIZE, Matrix};

/// Display names, in order. The last one holds the last matrix result.
pub const NAMES: [&str; 11] = [
    "[A]", "[B]", "[C]", "[D]", "[E]", "[F]", "[G]", "[H]", "[I]", "[J]", "[Ans]",
];
/// Index of [Ans].
pub const ANS: usize = NAMES.len() - 1;

/// The stored matrices, addressed by index. One that was never set is `None`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Table", into = "Table")]
pub struct Matrices([Option<Matrix>; NAMES.len()]);

impl Matrices {
    pub fn get(&self, index: usize) -> Option<&Matrix> {
        self.0[index].as_ref()
    }

    pub fn set(&mut self, index: usize, matrix: Matrix) {
        self.0[index] = Some(matrix);
    }
}

/// The file's form: lists of rows under `a`–`j` and `ans`.
type Table = BTreeMap<String, Vec<Vec<f64>>>;

/// The key of a name in the file, e.g. `ans` for [Ans].
fn key(name: &str) -> String {
    name.trim_matches(['[', ']']).to_ascii_lowercase()
}

// A hand-edited file can hold anything, so the shape is checked here once and
// the arithmetic can rely on it. Errors keep the file from being half read.
impl TryFrom<Table> for Matrices {
    type Error = String;

    fn try_from(table: Table) -> Result<Self, String> {
        let mut matrices = Self::default();
        for (name, rows) in table {
            let index = NAMES
                .iter()
                .position(|n| key(n).eq_ignore_ascii_case(&name))
                .ok_or_else(|| format!("invalid matrix name {name:?}"))?;
            let columns = rows.first().map_or(0, Vec::len);
            let size_ok = |n| (1..=MAX_SIZE).contains(&n);
            if !size_ok(rows.len())
                || !size_ok(columns)
                || rows.iter().any(|row| row.len() != columns)
                || rows.iter().flatten().any(|v| !v.is_finite())
            {
                return Err(format!("invalid matrix {name:?}"));
            }
            matrices.0[index] = Some(Matrix::from_fn(rows.len(), columns, |i, j| rows[i][j]));
        }
        Ok(matrices)
    }
}

impl From<Matrices> for Table {
    fn from(matrices: Matrices) -> Self {
        NAMES
            .iter()
            .zip(matrices.0)
            .filter_map(|(name, matrix)| {
                let rows = matrix?
                    .row_iter()
                    .map(|row| row.iter().copied().collect())
                    .collect();
                Some((key(name), rows))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_format() {
        let mut matrices = Matrices::default();
        matrices.set(
            0,
            Matrix::from_row_slice(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 0.1]),
        );
        matrices.set(ANS, Matrix::from_element(1, 1, -2.0));
        let text = toml::to_string(&matrices).unwrap();
        assert_eq!(
            text,
            "a = [[1.0, 2.0, 3.0], [4.0, 5.0, 0.1]]\nans = [[-2.0]]\n"
        );
        assert_eq!(toml::from_str::<Matrices>(&text).unwrap(), matrices);
    }

    #[test]
    fn malformed_files_are_rejected() {
        let too_long = format!("a = [{:?}]", [1.0; MAX_SIZE + 1]);
        for text in [
            "k = [[1.0]]",
            "a = []",
            "a = [[]]",
            "a = [[1.0], [1.0, 2.0]]",
            "a = [[inf]]",
            "a = [[nan]]",
            too_long.as_str(),
        ] {
            assert!(toml::from_str::<Matrices>(text).is_err(), "{text}");
        }
    }
}
