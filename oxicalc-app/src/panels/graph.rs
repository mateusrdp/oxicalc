//! The graph topic: the functions, the window and the table settings.

use super::{Outcome, Panel, has_form, labelled, numbers};
use crate::form::{Field, Form};
use crate::format::{err_message, exact};
use crate::graph::{Function, Functions, NAMES, SURFACE_NAMES, Surfaces, TableSetup};
use crate::math::surface::Space;
use crate::math::window::{Span, Window};
use crate::model::{Model, PLANE_VARIABLES, SPACE_VARIABLES};

/// Edit Y1–Y10.
pub struct FunctionEditor {
    form: Form,
}

impl Default for FunctionEditor {
    fn default() -> Self {
        Self {
            form: Form::new(function_fields(&NAMES, &Functions::default())),
        }
    }
}

fn function_fields(names: &[&'static str], functions: &[Function]) -> Vec<Field> {
    names
        .iter()
        .zip(functions)
        .map(|(name, function)| Field::switched(name, &function.expression, function.enabled))
        .collect()
}

/// The functions as typed, unless there is a mistake in one. It is named here, where it can
/// be corrected, and not on the plot.
fn functions<const N: usize>(
    form: &Form,
    model: &Model,
    variables: &[&str],
) -> Result<[Function; N], String> {
    for field in form.fields() {
        let expression = field.value().trim();
        if !expression.is_empty() {
            let parsed = model.function(expression, variables);
            labelled(
                field.label(),
                parsed.map_err(|e| err_message(&e).to_string()),
            )?;
        }
    }
    Ok(std::array::from_fn(|slot| {
        let field = &form.fields()[slot];
        Function {
            expression: field.value().trim().to_string(),
            enabled: field.switch().unwrap_or(true),
        }
    }))
}

/// The part of an axis between two bounds.
fn span(axis: &str, min: f64, max: f64) -> Result<Span, String> {
    labelled(
        axis,
        Span::new(min, max).ok_or_else(|| "ERR: WINDOW RANGE".to_string()),
    )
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

    fn variables(&self) -> &'static [&'static str] {
        PLANE_VARIABLES
    }

    fn open(&mut self, model: &Model) {
        self.form = Form::new(function_fields(&NAMES, &model.graph.functions));
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let functions = functions(&self.form, model, PLANE_VARIABLES)?;
        if functions != model.graph.functions {
            model.graph.update(|graph| graph.functions = functions);
        }
        Ok(Outcome::Close)
    }
}

/// Edit Z1–Z4.
pub struct SurfaceEditor {
    form: Form,
}

impl Default for SurfaceEditor {
    fn default() -> Self {
        Self {
            form: Form::new(function_fields(&SURFACE_NAMES, &Surfaces::default())),
        }
    }
}

impl Panel for SurfaceEditor {
    has_form!();

    fn title(&self) -> &'static str {
        "Z="
    }

    fn hint(&self) -> &'static str {
        "Functions of x and y, e.g. x^2-y^2. ←/→ switches one on or off"
    }

    fn action(&self) -> &'static str {
        "PLOT"
    }

    fn variables(&self) -> &'static [&'static str] {
        SPACE_VARIABLES
    }

    fn open(&mut self, model: &Model) {
        self.form = Form::new(function_fields(&SURFACE_NAMES, &model.graph.surfaces));
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let surfaces = functions(&self.form, model, SPACE_VARIABLES)?;
        if surfaces != model.graph.surfaces {
            model.graph.update(|graph| graph.surfaces = surfaces);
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
        let window = Window {
            x: span("X", bounds[0], bounds[1])?,
            y: span("Y", bounds[2], bounds[3])?,
        };
        model.graph.update(|graph| graph.window = window);
        model.plot.show_window(window);
        Ok(Outcome::Close)
    }
}

/// Set the part of space to show.
pub struct SpacePanel {
    form: Form,
}

impl Default for SpacePanel {
    fn default() -> Self {
        Self {
            form: Form::new(space_fields(&Space::default())),
        }
    }
}

fn space_fields(space: &Space) -> Vec<Field> {
    vec![
        Field::number("Xmin", &exact(space.x.min())),
        Field::number("Xmax", &exact(space.x.max())),
        Field::number("Ymin", &exact(space.y.min())),
        Field::number("Ymax", &exact(space.y.max())),
        Field::number("Zmin", &exact(space.z.min())),
        Field::number("Zmax", &exact(space.z.max())),
    ]
}

impl Panel for SpacePanel {
    has_form!();

    fn title(&self) -> &'static str {
        "WINDOW"
    }

    fn action(&self) -> &'static str {
        "PLOT"
    }

    /// Starts from what is on screen, which zooming may have changed.
    fn open(&mut self, model: &Model) {
        self.form = Form::new(space_fields(&model.space.space()));
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let bounds = numbers(&self.form, 0, model)?;
        let space = Space {
            x: span("X", bounds[0], bounds[1])?,
            y: span("Y", bounds[2], bounds[3])?,
            z: span("Z", bounds[4], bounds[5])?,
        };
        model.graph.update(|graph| graph.space = space);
        model.space.show_space(space);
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
