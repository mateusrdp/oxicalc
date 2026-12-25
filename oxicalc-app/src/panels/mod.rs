//! Panels: forms that take over the display area, compute something, and leave
//! a result card behind.

mod finance;
mod graph;
mod matrix;
mod poly;
mod settings;
mod solver;
mod stats;

use oxicalc_core::Number;

use crate::form::Form;
use crate::math::matrix::Matrix;
use crate::model::Model;

/// What Enter leads to. All but `Link` close the panel.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Close,
    /// Show `card`; a single-valued result also becomes `ans`.
    Result {
        card: String,
        value: Option<Number>,
    },
    /// Show `name = value`, which also becomes `ans`.
    Value {
        name: String,
        value: Number,
    },
    /// Show a card holding a table: a heading over columns of values, one per
    /// line.
    Grid {
        heading: String,
        columns: Vec<String>,
    },
    /// Show a card holding a matrix.
    Matrix {
        heading: String,
        matrix: Matrix,
    },
    /// Open this web page.
    Link(&'static str),
}

/// A form with a purpose. Panels live as long as the app, so their entries
/// are still there when they are opened again.
pub trait Panel {
    fn title(&self) -> &'static str;

    /// One line of help, shown while there is no error.
    fn hint(&self) -> &'static str {
        "Values can be expressions, e.g. 30*12 or ans/2"
    }

    /// Label of the key that submits the form.
    fn action(&self) -> &'static str {
        "CALCULATE"
    }

    /// The variables of the functions that its rows hold, which need the function keys.
    /// There are none if they hold numbers.
    fn variables(&self) -> &'static [&'static str] {
        &[]
    }

    fn form(&self) -> &Form;

    fn form_mut(&mut self) -> &mut Form;

    /// Bring the form up to date with the model before it is shown.
    fn open(&mut self, _model: &Model) {}

    /// React to a changed choice.
    fn choice_changed(&mut self, _model: &mut Model) {}

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelKind {
    Settings,
    Solver,
    Poly,
    Lists,
    OneVar,
    Regression,
    Distribution,
    Tvm,
    Interest,
    CashFlow,
    Amortization,
    Depreciation,
    Pricing,
    MatrixEdit,
    MatrixMath,
    Functions,
    Window,
    TableSetup,
    Surfaces,
    Space,
}

/// Every panel, plus which one is open and what went wrong in it.
pub struct Panels {
    panels: [(PanelKind, Box<dyn Panel>); 20],
    open: Option<usize>,
    error: String,
}

impl Default for Panels {
    fn default() -> Self {
        use PanelKind::*;
        Self {
            panels: [
                (Settings, Box::<settings::Settings>::default()),
                (Solver, Box::<solver::Solver>::default()),
                (Poly, Box::<poly::Poly>::default()),
                (Lists, Box::<stats::ListEditor>::default()),
                (OneVar, Box::<stats::OneVar>::default()),
                (Regression, Box::<stats::Regression>::default()),
                (Distribution, Box::<stats::DistributionPanel>::default()),
                (Tvm, Box::<finance::TvmPanel>::default()),
                (Interest, Box::<finance::Interest>::default()),
                (CashFlow, Box::<finance::CashFlow>::default()),
                (Amortization, Box::<finance::Amortization>::default()),
                (Depreciation, Box::<finance::DepreciationPanel>::default()),
                (Pricing, Box::<finance::Pricing>::default()),
                (MatrixEdit, Box::<matrix::Editor>::default()),
                (MatrixMath, Box::<matrix::Operations>::default()),
                (Functions, Box::<graph::FunctionEditor>::default()),
                (Window, Box::<graph::WindowPanel>::default()),
                (TableSetup, Box::<graph::TablePanel>::default()),
                (Surfaces, Box::<graph::SurfaceEditor>::default()),
                (Space, Box::<graph::SpacePanel>::default()),
            ],
            open: None,
            error: String::new(),
        }
    }
}

impl Panels {
    pub fn open(&mut self, kind: PanelKind, model: &Model) {
        self.error.clear();
        self.open = self.panels.iter().position(|(k, _)| *k == kind);
        if let Some(panel) = self.current_mut() {
            panel.form_mut().select(0);
            panel.open(model);
        }
    }

    pub fn close(&mut self) {
        self.open = None;
    }

    /// The open panel.
    pub fn current(&self) -> Option<&dyn Panel> {
        self.open.map(|index| &*self.panels[index].1)
    }

    fn current_mut(&mut self) -> Option<&mut Box<dyn Panel>> {
        self.open.map(|index| &mut self.panels[index].1)
    }

    pub fn error(&self) -> &str {
        &self.error
    }

    /// Say in the open panel what went wrong.
    pub fn fail(&mut self, error: String) {
        self.error = error;
    }

    /// Edit the open panel's form; any edit dismisses the error.
    pub fn edit(&mut self, change: impl FnOnce(&mut Form)) {
        self.error.clear();
        if let Some(panel) = self.current_mut() {
            change(panel.form_mut());
        }
    }

    pub fn cycle(&mut self, row: usize, delta: isize, model: &mut Model) {
        self.error.clear();
        if let Some(panel) = self.current_mut()
            && panel.form_mut().cycle(row, delta)
        {
            panel.choice_changed(model);
        }
    }

    /// Enter: follow the selected link, go to the first missing value, or submit once
    /// all are there.
    pub fn enter(&mut self, model: &mut Model) -> Option<Outcome> {
        let panel = self.current_mut()?;
        if let Some(url) = panel.form().selected_url() {
            self.error.clear();
            return Some(Outcome::Link(url));
        }
        if panel.form_mut().select_missing() {
            self.error.clear();
            return None;
        }
        match panel.submit(model) {
            Ok(outcome) => {
                self.close();
                Some(outcome)
            }
            Err(error) => {
                self.error = error;
                None
            }
        }
    }
}

/// `label=value` pairs, as echoed on result cards.
fn echo<'a>(pairs: impl IntoIterator<Item = (&'a str, String)>) -> String {
    pairs
        .into_iter()
        .map(|(label, value)| format!("{label}={value}"))
        .collect::<Vec<_>>()
        .join("  ")
}

/// Evaluate every text row from `start` on, naming the row that fails.
fn numbers(form: &Form, start: usize, model: &Model) -> Result<Vec<f64>, String> {
    form.fields()[start..]
        .iter()
        .map(|field| labelled(field.label(), model.number(field.value())))
        .collect()
}

fn labelled<T>(label: &str, result: Result<T, String>) -> Result<T, String> {
    result.map_err(|error| format!("{label}: {error}"))
}

/// The parts of a text that are separated by commas or spaces.
fn items(text: &str) -> impl Iterator<Item = &str> {
    text.split([',', ' ']).filter(|item| !item.is_empty())
}

/// A value for each of the [`items`], which may be expressions such as `1/3`.
fn value_list(text: &str, model: &Model) -> Result<Vec<Number>, String> {
    items(text).map(|item| model.value(item)).collect()
}

/// [`value_list`] for numerical methods.
fn number_list(text: &str, model: &Model) -> Result<Vec<f64>, String> {
    let values = value_list(text, model)?;
    Ok(values.iter().map(Number::to_f64).collect())
}

/// Implements the form accessors for a panel with a `form` field.
macro_rules! has_form {
    () => {
        fn form(&self) -> &Form {
            &self.form
        }

        fn form_mut(&mut self) -> &mut Form {
            &mut self.form
        }
    };
}
use has_form;
