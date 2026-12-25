//! Matrices [A]–[J] and [Ans], stored in `matrices.toml`.

use std::collections::BTreeMap;

use oxicalc_core::Number;
use serde::{Deserialize, Serialize};

use crate::math::matrix::{self, MAX_SIZE, Matrix};
use crate::storage::Entry;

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
type Table = BTreeMap<String, Vec<Vec<Entry>>>;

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
            {
                return Err(format!("invalid matrix {name:?}"));
            }
            let height = rows.len();
            let entries = rows.into_iter().flatten().map(|entry| {
                let value = matrix::entry(entry.try_into()?);
                let finite = value.to_f64().is_finite();
                finite
                    .then_some(value)
                    .ok_or(format!("invalid matrix {name:?}"))
            });
            let entries = entries.collect::<Result<Vec<Number>, String>>()?;
            matrices.0[index] = Some(Matrix::from_row_iterator(height, columns, entries));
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
                    .map(|row| row.iter().cloned().map(Entry::from).collect())
                    .collect();
                Some((key(name), rows))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use oxicalc_core::{ExactDomain, Settings, evaluate};

    use super::*;

    fn exact(text: &str) -> Number {
        evaluate::<ExactDomain>(text, Settings::default(), &|_| None).unwrap()
    }

    #[test]
    fn file_format() {
        let mut matrices = Matrices::default();
        let entries = ["1", "-2/3", "(1+√5)/2", "π/6"].map(exact);
        let entries = entries.into_iter().chain([1.0, 0.1].map(Number::Float));
        matrices.set(0, Matrix::from_row_iterator(2, 3, entries));
        matrices.set(ANS, Matrix::from_element(1, 1, exact("-2")));
        let text = toml::to_string(&matrices).unwrap();
        assert_eq!(
            text,
            "a = [[1, \"-2/3\", \"(1+√5)/2\"], [\"π/6\", 1.0, 0.1]]\nans = [[-2]]\n"
        );
        assert_eq!(toml::from_str::<Matrices>(&text).unwrap(), matrices);
    }

    /// Written by v0.9.
    #[test]
    fn files_of_earlier_versions_stay_as_they_are() {
        let text = "a = [[1.0, 2.0, 3.0], [4.0, 5.0, 0.1]]\nans = [[-2.0]]\n";
        let matrices = toml::from_str::<Matrices>(text).unwrap();
        assert_eq!(matrices.get(0).unwrap()[(1, 2)], Number::Float(0.1));
        assert_eq!(toml::to_string(&matrices).unwrap(), text);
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
            "a = [[\"1/\"]]",
            "a = [[\"b\"]]",
            "a = [[\"1E400\"]]",
            too_long.as_str(),
        ] {
            assert!(toml::from_str::<Matrices>(text).is_err(), "{text}");
        }
    }
}
