//! Graph functions Y1–Y10 and Z1–Z4, what part of the plane and of space they are shown
//! in, and the table settings, stored in `graph.toml`.

use serde::{Deserialize, Serialize};

use crate::math::surface::Space;
use crate::math::window::Window;

/// Names of the functions, in order.
pub const NAMES: [&str; 10] = ["Y1", "Y2", "Y3", "Y4", "Y5", "Y6", "Y7", "Y8", "Y9", "Y10"];

/// Names of the functions of x and y, in order.
pub const SURFACE_NAMES: [&str; 4] = ["Z1", "Z2", "Z3", "Z4"];

/// What the graph topic shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum View {
    #[default]
    #[serde(rename = "2d")]
    Plane,
    #[serde(rename = "3d")]
    Space,
}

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
pub type Surfaces = [Function; SURFACE_NAMES.len()];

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
    pub view: View,
    pub functions: Functions,
    pub surfaces: Surfaces,
    /// The window as last set. Panning and zooming do not change it.
    pub window: Window,
    /// The same for the plot in space.
    pub space: Space,
    pub table: TableSetup,
}

/// What a file may hold: any number of functions and any table settings.
#[derive(Deserialize, Default)]
#[serde(default)]
struct File {
    view: View,
    functions: Vec<Function>,
    surfaces: Vec<Function>,
    window: Window,
    space: Space,
    table: TableSetup,
}

impl TryFrom<File> for Graph {
    type Error = String;

    fn try_from(file: File) -> Result<Self, String> {
        if !file.table.is_valid() {
            return Err("invalid table settings".into());
        }
        Ok(Self {
            view: file.view,
            functions: slots(file.functions)?,
            surfaces: slots(file.surfaces)?,
            window: file.window,
            space: file.space,
            table: file.table,
        })
    }
}

/// The functions of a file in their slots. Those it leaves out are unused.
fn slots<const N: usize>(functions: Vec<Function>) -> Result<[Function; N], String> {
    if functions.len() > N {
        return Err(format!("more than {N} functions"));
    }
    let mut functions = functions.into_iter();
    Ok(std::array::from_fn(|_| {
        functions.next().unwrap_or_default()
    }))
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
        graph.view = View::Space;
        graph.surfaces[3].expression = "x*y".into();
        graph.space.z = Span::new(0.0, 0.5).unwrap();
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

    /// Written by v0.12.
    #[test]
    fn a_file_without_surfaces_loads() {
        let text = "\
[[functions]]
expression = \"a*x^2+y\"
enabled = false

[window]
x = [-3.0, 3.0]
y = [0.0, 9.5]

[table]
start = 1.0
step = 0.5
";
        let graph: Graph = toml::from_str(text).unwrap();
        assert_eq!(graph.functions[0].expression, "a*x^2+y");
        assert!(!graph.functions[0].enabled);
        assert_eq!((graph.window.y.max(), graph.table.step), (9.5, 0.5));
        assert_eq!(graph.view, View::Plane);
        assert_eq!(graph.surfaces, Surfaces::default());
        assert_eq!(graph.space, Space::default());
    }

    #[test]
    fn malformed_files_are_rejected() {
        let too_many = "[[functions]]\nexpression = \"x\"\n".repeat(NAMES.len() + 1);
        for text in [
            "[window]\nx = [1.0, 1.0]\ny = [0.0, 1.0]",
            "[table]\nstep = 0.0",
            "[table]\nstart = inf",
            too_many.as_str(),
            &"[[surfaces]]\nexpression = \"x\"\n".repeat(SURFACE_NAMES.len() + 1),
            "[space]\nx = [1.0, 0.0]\ny = [0.0, 1.0]\nz = [0.0, 1.0]",
            "view = \"4d\"",
        ] {
            assert!(toml::from_str::<Graph>(text).is_err(), "{text}");
        }
    }
}
