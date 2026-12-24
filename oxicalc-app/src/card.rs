//! The card that a panel leaves behind. It keeps the values, so that it can follow a
//! change of notation, as the history does.

use oxicalc_core::Number;

use crate::config::{Notation, NumberFormat};
use crate::format::{format_entry, format_number};
use crate::math::matrix::Matrix;

#[derive(Debug, Default)]
pub struct Card {
    content: Content,
    /// How the values are written.
    display: (Notation, NumberFormat),
    text: String,
    columns: Vec<String>,
}

#[derive(Debug, Default)]
pub enum Content {
    #[default]
    Empty,
    Text(String),
    Value {
        name: String,
        value: Number,
    },
    /// A table of finished text, one entry per column.
    Grid {
        heading: String,
        columns: Vec<String>,
    },
    Matrix {
        heading: String,
        matrix: Matrix,
    },
}

impl Card {
    pub fn set(&mut self, content: Content) {
        self.content = content;
        self.write();
    }

    /// Write the values in this notation. Does nothing if they already are, because
    /// this is called with every key press.
    pub fn set_display(&mut self, notation: Notation, number_format: NumberFormat) {
        if self.display != (notation, number_format) {
            self.display = (notation, number_format);
            self.write();
        }
    }

    /// The text, or the heading of the table; empty without a card.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The table column by column, one entry per line. The view aligns each column,
    /// so the table does not depend on the font being monospace.
    pub fn columns(&self) -> &[String] {
        &self.columns
    }

    fn write(&mut self) {
        let (notation, number_format) = self.display;
        self.columns.clear();
        self.text = match &self.content {
            Content::Empty => String::new(),
            Content::Text(text) => text.clone(),
            Content::Value { name, value } => {
                format!("{name} = {}", format_number(value, notation, number_format))
            }
            Content::Grid { heading, columns } => {
                self.columns.clone_from(columns);
                heading.clone()
            }
            Content::Matrix { heading, matrix } => {
                self.columns.extend(matrix.column_iter().map(|column| {
                    let entries = column.iter();
                    let entries = entries.map(|v| format_entry(v, notation, number_format));
                    entries.collect::<Vec<_>>().join("\n")
                }));
                heading.clone()
            }
        };
    }
}
