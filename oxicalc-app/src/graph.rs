//! Graph functions Y1–Y10, the window and the table settings, stored in
//! `graph.toml`.

use serde::{Deserialize, Serialize};

use crate::math::window::Window;

/// Names of the functions, in order.
pub const NAMES: [&str; 10] = ["Y1", "Y2", "Y3", "Y4", "Y5", "Y6", "Y7", "Y8", "Y9", "Y10"];

/// A function as typed. An empty expression is an unused slot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Function {
    pub expression: String,
    pub enabled: bool,
}

/// Enabled, so that a function shows as soon as it is typed.
impl Default for Function {
    fn default() -> Self {
        Self {
            expression: String::new(),
            enabled: true,
        }
    }
}

pub type Functions = [Function; NAMES.len()];

/// Where the table starts and how far apart its rows are.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableSetup {
    pub start: f64,
    pub step: f64,
}

impl Default for TableSetup {
    fn default() -> Self {
        Self {
            start: 0.0,
            step: 1.0,
        }
    }
}

impl TableSetup {
    /// Whether every row has an x of its own.
    pub fn is_valid(&self) -> bool {
        self.start.is_finite() && self.step.is_finite() && self.step != 0.0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "File")]
pub struct Graph {
    pub functions: Functions,
    /// The window as last set. Panning and zooming do not change it.
    pub window: Window,
    pub table: TableSetup,
}

/// What a file may hold: any number of functions and any table settings.
#[derive(Deserialize, Default)]
#[serde(default)]
struct File {
    functions: Vec<Function>,
    window: Window,
    table: TableSetup,
}

impl TryFrom<File> for Graph {
    type Error = String;

    fn try_from(file: File) -> Result<Self, String> {
        if file.functions.len() > NAMES.len() {
            return Err(format!("more than {} functions", NAMES.len()));
        }
        if !file.table.is_valid() {
            return Err("invalid table settings".into());
        }
        let mut functions = Functions::default();
        for (slot, function) in functions.iter_mut().zip(file.functions) {
            *slot = function;
        }
        Ok(Self {
            functions,
            window: file.window,
            table: file.table,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::window::Span;

    #[test]
    fn file_format() {
        let mut graph = Graph::default();
        graph.functions[0].expression = "x^2".into();
        graph.functions[9] = Function {
            expression: "sin(x)".into(),
            enabled: false,
        };
        graph.window.x = Span::new(-1.5, 3.0).unwrap();
        graph.table.step = 0.1;
        let text = toml::to_string_pretty(&graph).unwrap();
        assert!(
            text.contains("expression = \"x^2\"\nenabled = true"),
            "{text}"
        );
        assert_eq!(toml::from_str::<Graph>(&text).unwrap(), graph);
    }

    #[test]
    fn a_shortened_file_is_completed() {
        let graph: Graph = toml::from_str("[[functions]]\nexpression = \"x\"\n").unwrap();
        assert_eq!(graph.functions[0].expression, "x");
        assert!(graph.functions[0].enabled);
        assert_eq!(graph.functions[9], Function::default());
        assert_eq!(graph.window, Window::default());
        assert_eq!(toml::from_str::<Graph>("").unwrap(), Graph::default());
    }

    #[test]
    fn malformed_files_are_rejected() {
        let too_many = "[[functions]]\nexpression = \"x\"\n".repeat(NAMES.len() + 1);
        for text in [
            "[window]\nx = [1.0, 1.0]\ny = [0.0, 1.0]",
            "[table]\nstep = 0.0",
            "[table]\nstart = inf",
            too_many.as_str(),
        ] {
            assert!(toml::from_str::<Graph>(text).is_err(), "{text}");
        }
    }
}
