//! Matrix mode: an editor with one text row per matrix row, and the operations.

use oxicalc_core::Number;

use super::{Outcome, Panel, has_form, items, labelled};
use crate::form::{Field, Form};
use crate::format::exact;
use crate::math::matrix::{self, MAX_SIZE, Matrix, MatrixError};
use crate::matrices::{ANS, NAMES};
use crate::model::Model;

const SIZES: [&str; MAX_SIZE] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];
const ROW_LABELS: [&str; MAX_SIZE] = [
    "Row 1", "Row 2", "Row 3", "Row 4", "Row 5", "Row 6", "Row 7", "Row 8", "Row 9", "Row 10",
];

/// The editor's rows: which matrix, its size, then one row of values each.
const MATRIX: usize = 0;
const ROWS: usize = 1;
const COLUMNS: usize = 2;
const VALUES: usize = 3;

/// A matrix as typed.
#[derive(Debug, Clone, PartialEq)]
struct Draft {
    columns: usize,
    rows: Vec<String>,
}

impl Draft {
    /// The stored matrix, or an empty 2×2 one.
    fn stored(model: &Model, index: usize) -> Self {
        match model.matrices.get(index) {
            Some(m) => Self {
                columns: m.ncols(),
                rows: m
                    .row_iter()
                    .map(|row| row.iter().map(entry_text).collect::<Vec<_>>().join(", "))
                    .collect(),
            },
            None => Self {
                columns: 2,
                rows: vec![String::new(); 2],
            },
        }
    }

    /// The matrix as typed. An entry that still reads like the `stored` one is that
    /// one: a float must not become exact because another entry was edited.
    fn parse(&self, stored: Option<&Matrix>, model: &Model) -> Result<Matrix, String> {
        let mut entries = Vec::with_capacity(self.rows.len() * self.columns);
        for (i, text) in self.rows.iter().enumerate() {
            let entry = |(j, text): (usize, &str)| {
                let known = stored.and_then(|m| m.get((i, j)));
                match known.filter(|known| entry_text(known) == text) {
                    Some(known) => Ok(known.clone()),
                    None => model.value(text).map(matrix::entry),
                }
            };
            let row = items(text).enumerate().map(entry);
            let row: Vec<Number> = labelled(ROW_LABELS[i], row.collect())?;
            if row.len() != self.columns {
                return Err(format!(
                    "{}: ERR: NEEDS {} VALUES",
                    ROW_LABELS[i], self.columns
                ));
            }
            entries.extend(row);
        }
        Ok(Matrix::from_row_iterator(
            self.rows.len(),
            self.columns,
            entries,
        ))
    }
}

/// Text that evaluates back to the entry.
fn entry_text(entry: &Number) -> String {
    match entry {
        Number::Float(value) => exact(*value),
        value => value.to_string(),
    }
}

/// Edit the matrices. Changes to every matrix visited are kept while the editor
/// is open and stored together once all of them are valid.
pub struct Editor {
    form: Form,
    shown: usize,
    drafts: [Option<Draft>; NAMES.len()],
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            form: Form::new(vec![Field::choice("Matrix", NAMES, 0)]),
            shown: 0,
            drafts: Default::default(),
        }
    }
}

fn value_fields(rows: usize) -> Vec<Field> {
    ROW_LABELS[..rows]
        .iter()
        .map(|label| Field::expression(label))
        .collect()
}

impl Editor {
    /// Fill the form below the matrix choice with `draft`.
    fn load(&mut self, draft: Draft) {
        let mut fields = vec![
            Field::choice("Rows", SIZES, draft.rows.len() - 1),
            Field::choice("Columns", SIZES, draft.columns - 1),
        ];
        fields.extend(value_fields(draft.rows.len()));
        // Emptied first: rows of the previous matrix must not be carried over.
        self.form.replace_from(ROWS, Vec::new());
        self.form.replace_from(ROWS, fields);
        for (row, text) in draft.rows.into_iter().enumerate() {
            self.form.set_text(VALUES + row, text);
        }
    }

    /// Set aside the matrix on screen, if it differs from the stored one.
    fn keep(&mut self, model: &Model) {
        let draft = Draft {
            columns: self.form.chosen(COLUMNS) + 1,
            rows: self.form.fields()[VALUES..]
                .iter()
                .map(|field| field.value().to_string())
                .collect(),
        };
        self.drafts[self.shown] = (draft != Draft::stored(model, self.shown)).then_some(draft);
    }
}

impl Panel for Editor {
    has_form!();

    fn title(&self) -> &'static str {
        "EDIT MATRIX"
    }

    fn hint(&self) -> &'static str {
        "One row per line, e.g. 1, 2, 3"
    }

    fn action(&self) -> &'static str {
        "SAVE"
    }

    fn open(&mut self, model: &Model) {
        self.drafts = Default::default();
        self.load(Draft::stored(model, self.shown));
    }

    fn choice_changed(&mut self, model: &mut Model) {
        let chosen = self.form.chosen(MATRIX);
        if chosen == self.shown {
            let rows = self.form.chosen(ROWS) + 1;
            self.form.replace_from(VALUES, value_fields(rows));
            return;
        }
        self.keep(model);
        self.shown = chosen;
        let draft = self.drafts[chosen]
            .take()
            .unwrap_or_else(|| Draft::stored(model, chosen));
        self.load(draft);
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        self.keep(model);
        let parsed = self
            .drafts
            .iter()
            .enumerate()
            .filter_map(|(index, draft)| Some((index, draft.as_ref()?)))
            .map(|(index, draft)| {
                let matrix = draft.parse(model.matrices.get(index), model);
                Ok((index, matrix.map_err(|e| format!("{} {e}", NAMES[index]))?))
            })
            .collect::<Result<Vec<_>, String>>()?;
        if !parsed.is_empty() {
            model.matrices.update(|stored| {
                for (index, matrix) in parsed {
                    stored.set(index, matrix);
                }
            });
        }
        Ok(Outcome::Close)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Transpose,
    Determinant,
    Inverse,
    Rref,
    Identity,
}

impl Operation {
    const ALL: [Self; 9] = [
        Self::Add,
        Self::Subtract,
        Self::Multiply,
        Self::Divide,
        Self::Transpose,
        Self::Determinant,
        Self::Inverse,
        Self::Rref,
        Self::Identity,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Add => "L + R",
            Self::Subtract => "L − R",
            Self::Multiply => "L × R",
            Self::Divide => "L ÷ R",
            Self::Transpose => "Transpose",
            Self::Determinant => "Determinant",
            Self::Inverse => "Inverse",
            Self::Rref => "RREF",
            Self::Identity => "Identity",
        }
    }

    /// The rows that follow the operation's own.
    fn fields(self) -> Vec<Field> {
        let operand = |label, index| Field::choice(label, NAMES, index);
        let mut fields = match self {
            Self::Add | Self::Subtract | Self::Multiply | Self::Divide => {
                vec![operand("Left", 0), operand("Right", 1)]
            }
            Self::Transpose | Self::Determinant | Self::Inverse | Self::Rref => {
                vec![operand("Matrix", 0)]
            }
            Self::Identity => vec![Field::choice("Size", SIZES, 2)],
        };
        // A determinant is a number, which becomes `ans`.
        if self != Self::Determinant {
            // [Ans] comes first: a result is always kept there.
            let targets = std::iter::once(NAMES[ANS]).chain(NAMES[..ANS].iter().copied());
            fields.push(Field::choice("Store in", targets, 0));
        }
        fields
    }
}

/// Calculate with the stored matrices.
pub struct Operations {
    form: Form,
}

impl Default for Operations {
    fn default() -> Self {
        let names = Operation::ALL.map(Operation::name);
        let mut fields = vec![Field::choice("Operation", names, 0)];
        fields.extend(Operation::ALL[0].fields());
        Self {
            form: Form::new(fields),
        }
    }
}

impl Operations {
    /// The matrix chosen in `row`, with its name.
    fn operand<'a>(&self, model: &'a Model, row: usize) -> Result<(&'a Matrix, &str), String> {
        let index = self.form.chosen(row);
        let name = NAMES[index];
        let matrix = model.matrices.get(index);
        Ok((matrix.ok_or(format!("ERR: {name} IS EMPTY"))?, name))
    }
}

/// An error with the sizes of the matrices at fault, which usually explain it.
fn explain(error: MatrixError, operands: &[(&Matrix, &str)]) -> String {
    let at_fault = match error {
        // Only the divisor, listed last, has to be square and regular.
        MatrixError::Singular | MatrixError::NotSquare => &operands[operands.len() - 1..],
        MatrixError::SizeMismatch | MatrixError::Overflow => operands,
    };
    let mut sizes: Vec<String> = at_fault
        .iter()
        .map(|(m, name)| format!("{name} is {}×{}", m.nrows(), m.ncols()))
        .collect();
    // Both sides can be the same matrix.
    sizes.dedup();
    format!("{error} ({})", sizes.join(", "))
}

impl Panel for Operations {
    has_form!();

    fn title(&self) -> &'static str {
        "MATRIX MATH"
    }

    fn hint(&self) -> &'static str {
        "L ÷ R is L·R⁻¹. Enter the matrices with EDIT first."
    }

    fn choice_changed(&mut self, _model: &mut Model) {
        let operation = Operation::ALL[self.form.chosen(0)];
        self.form.replace_from(1, operation.fields());
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        use Operation::*;
        let operation = Operation::ALL[self.form.chosen(0)];
        let (result, title) = match operation {
            Add | Subtract | Multiply | Divide => {
                let (left, right) = (self.operand(model, 1)?, self.operand(model, 2)?);
                let (apply, sign): (fn(&Matrix, &Matrix) -> _, _) = match operation {
                    Add => (matrix::add, "+"),
                    Subtract => (matrix::subtract, "−"),
                    Multiply => (matrix::multiply, "×"),
                    _ => (matrix::divide, "÷"),
                };
                let result = apply(left.0, right.0).map_err(|e| explain(e, &[left, right]))?;
                (result, format!("{} {sign} {}", left.1, right.1))
            }
            Determinant => {
                let operand = self.operand(model, 1)?;
                let value = matrix::determinant(operand.0).map_err(|e| explain(e, &[operand]))?;
                return Ok(Outcome::Value {
                    name: format!("det {}", operand.1),
                    value,
                });
            }
            Transpose | Inverse | Rref => {
                let operand = self.operand(model, 1)?;
                let (result, verb) = match operation {
                    Transpose => (Ok(matrix::transpose(operand.0)), "transpose"),
                    Inverse => (matrix::inverse(operand.0), "inverse"),
                    _ => (matrix::rref(operand.0), "rref"),
                };
                let result = result.map_err(|e| explain(e, &[operand]))?;
                (result, format!("{verb} {}", operand.1))
            }
            Identity => {
                let size = self.form.chosen(1) + 1;
                (matrix::identity(size), format!("identity {size}"))
            }
        };

        // The last row is "Store in": [Ans] alone, or a matrix besides it.
        let target = self
            .form
            .chosen(self.form.fields().len() - 1)
            .checked_sub(1);
        let mut stored_in = NAMES[ANS].to_string();
        if let Some(index) = target {
            stored_in = format!("{stored_in}, {}", NAMES[index]);
        }
        let heading = format!(
            "{title} → {stored_in}  ({}×{})",
            result.nrows(),
            result.ncols()
        );
        model.matrices.update(|matrices| {
            if let Some(index) = target {
                matrices.set(index, result.clone());
            }
            matrices.set(ANS, result.clone());
        });
        Ok(Outcome::Matrix {
            heading,
            matrix: result,
        })
    }
}
