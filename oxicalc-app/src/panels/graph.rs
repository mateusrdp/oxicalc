//! Graph mode: the function editor, the window and the table settings.

use super::{Outcome, Panel, has_form, labelled, numbers};
use crate::form::{Field, Form};
use crate::format::{err_message, exact};
use crate::graph::{Function, Functions, NAMES, TableSetup};
use crate::math::window::{Span, Window};
use crate::model::Model;

/// Edit Y1–Y10.
pub struct FunctionEditor {
    form: Form,
}

impl Default for FunctionEditor {
    fn default() -> Self {
        Self {
            form: Form::new(function_fields(&Functions::default())),
        }
    }
}

fn function_fields(functions: &Functions) -> Vec<Field> {
    NAMES
        .iter()
        .zip(functions)
        .map(|(name, function)| Field::switched(name, &function.expression, function.enabled))
        .collect()
}

impl Panel for FunctionEditor {
    has_form!();

    fn title(&self) -> &'static str {
        "Y="
    }

    fn hint(&self) -> &'static str {
        "Functions of x, e.g. 2sin(x). ←/→ switches one on or off"
    }

    fn action(&self) -> &'static str {
        "PLOT"
    }

    fn takes_functions(&self) -> bool {
        true
    }

    fn open(&mut self, model: &Model) {
        self.form = Form::new(function_fields(&model.graph.functions));
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let functions: Functions = std::array::from_fn(|slot| {
            let field = &self.form.fields()[slot];
            Function {
                expression: field.value().trim().to_string(),
                enabled: field.switch().unwrap_or(true),
            }
        });
        // Checked here, where the mistake can be corrected, and not on the plot.
        for (name, function) in NAMES.iter().zip(&functions) {
            if !function.expression.is_empty() {
                let parsed = model.function(&function.expression);
                labelled(name, parsed.map_err(|e| err_message(&e).to_string()))?;
            }
        }
        if functions != model.graph.functions {
            model.graph.update(|graph| graph.functions = functions);
        }
        Ok(Outcome::Close)
    }
}

/// Set the part of the plane to show.
pub struct WindowPanel {
    form: Form,
}

impl Default for WindowPanel {
    fn default() -> Self {
        Self {
            form: Form::new(window_fields(&Window::default())),
        }
    }
}

fn window_fields(window: &Window) -> Vec<Field> {
    vec![
        Field::number("Xmin", &exact(window.x.min())),
        Field::number("Xmax", &exact(window.x.max())),
        Field::number("Ymin", &exact(window.y.min())),
        Field::number("Ymax", &exact(window.y.max())),
    ]
}

impl Panel for WindowPanel {
    has_form!();

    fn title(&self) -> &'static str {
        "WINDOW"
    }

    fn action(&self) -> &'static str {
        "PLOT"
    }

    /// Starts from what is on screen, which panning may have changed.
    fn open(&mut self, model: &Model) {
        self.form = Form::new(window_fields(&model.plot.view()));
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let bounds = numbers(&self.form, 0, model)?;
        let span = |axis, min, max| {
            labelled(
                axis,
                Span::new(min, max).ok_or_else(|| "ERR: WINDOW RANGE".to_string()),
            )
        };
        let window = Window {
            x: span("X", bounds[0], bounds[1])?,
            y: span("Y", bounds[2], bounds[3])?,
        };
        model.graph.update(|graph| graph.window = window);
        model.plot.show_window(window);
        Ok(Outcome::Close)
    }
}

/// Set the table's first x and the distance between its rows.
pub struct TablePanel {
    form: Form,
}

impl Default for TablePanel {
    fn default() -> Self {
        Self {
            form: Form::new(table_fields(&TableSetup::default())),
        }
    }
}

fn table_fields(setup: &TableSetup) -> Vec<Field> {
    vec![
        Field::number("TblStart", &exact(setup.start)),
        Field::number("ΔTbl", &exact(setup.step)),
    ]
}

impl Panel for TablePanel {
    has_form!();

    fn title(&self) -> &'static str {
        "TABLE SETUP"
    }

    fn action(&self) -> &'static str {
        "TABLE"
    }

    fn open(&mut self, model: &Model) {
        self.form = Form::new(table_fields(&model.graph.table));
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let values = numbers(&self.form, 0, model)?;
        let setup = TableSetup {
            start: values[0],
            step: values[1],
        };
        if !setup.is_valid() {
            return Err("ΔTbl: ERR: MUST NOT BE 0".into());
        }
        model.graph.update(|graph| graph.table = setup);
        model.plot.show_table();
        Ok(Outcome::Close)
    }
}
