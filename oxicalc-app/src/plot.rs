//! What graph mode shows and how keys and gestures change it. Nothing here is
//! saved, so that dragging never waits for the disk.

use std::cell::Cell;
use std::fmt::Write as _;

use oxicalc_core::{
    AngleUnit, CalcError, Effort, Expr, FloatDomain, Number, Operation, Order, Scope, Settings,
};

use crate::Command;
use crate::format::exact;
use crate::graph::{Functions, Graph, NAMES, TableSetup};
use crate::math::curve;
use crate::math::window::{Span, Window, nth, round_step};
use crate::storage::Stored;
use crate::variables::Variables;

/// How much a zoom key shows compared with before.
const ZOOM_OUT: f64 = 2.0;
/// Fraction of the window an arrow key pans by.
const PAN: f64 = 0.1;
/// Steps the trace cursor needs to cross the window, about.
const TRACE_STEPS: f64 = 200.0;
/// Steps the range above the plot is rounded to, per window width.
const RANGE_STEPS: f64 = 2000.0;
/// Rows that Page Up and Page Down move the table by.
const PAGE: i64 = 10;
/// Smallest distance between grid lines, in pixels.
const GRID: f64 = 48.0;
/// Size of a character of a grid label, in pixels.
const LABEL_WIDTH: f64 = 7.0;
const LABEL_HEIGHT: f64 = 14.0;

/// Steps that integrals may take while the plot is drawn, shared by the curves. That is
/// less than a tenth of a second. See [`Effort`].
const DRAWING_STEPS: u64 = 24_000_000;
/// No pixel shows more.
const DRAWING_TOLERANCE: f64 = 1e-6;
/// Steps for a number that is shown with ten digits, about a millisecond.
const VALUE_STEPS: u64 = 250_000;
const VALUE_TOLERANCE: f64 = 1e-11;

/// The names of the limits in [`Formulas::integral`]. No function has them: `x` is all
/// that is left open there.
const FROM: &str = "from";
const TO: &str = "to";

/// A function and what trace says about it.
#[derive(Debug)]
struct Formulas {
    value: Expr<f64>,
    slope: Expr<f64>,
    integral: Expr<f64>,
}

impl Formulas {
    fn new(function: Expr<f64>) -> Self {
        let slope = Operation::Derivative {
            order: Order::First,
            at: Expr::variable("x"),
        };
        let integral = Operation::Integral {
            from: Expr::variable(FROM),
            to: Expr::variable(TO),
        };
        Self {
            slope: Expr::calculus(function.clone(), "x", slope),
            integral: Expr::calculus(function.clone(), "x", integral),
            value: function,
        }
    }
}

/// A function that is on, ready to evaluate.
#[derive(Debug)]
pub struct Curve {
    /// Its place among Y1–Y10.
    slot: usize,
    /// The message to show instead if it cannot be drawn.
    formulas: Result<Formulas, String>,
    angle: AngleUnit,
}

impl Curve {
    pub fn new(slot: usize, function: Result<Expr<f64>, String>, angle: AngleUnit) -> Self {
        Self {
            slot,
            formulas: function.map(Formulas::new),
            angle,
        }
    }

    /// A finite value of one of the formulas.
    fn evaluate(
        &self,
        formula: fn(&Formulas) -> &Expr<f64>,
        variables: &dyn Fn(&str) -> Option<f64>,
        effort: &Effort,
    ) -> Result<f64, CalcError> {
        let formulas = self.formulas.as_ref().map_err(|_| CalcError::DomainError)?;
        let value = formula(formulas).eval::<FloatDomain>(&Scope {
            angle: self.angle,
            variables,
            effort,
        })?;
        value.is_finite().then_some(value).ok_or(CalcError::NonReal)
    }

    fn value(&self, x: f64, effort: &Effort) -> Result<f64, CalcError> {
        self.evaluate(|formulas| &formulas.value, &|_| Some(x), effort)
    }

    /// The value with all digits.
    fn at(&self, x: f64) -> Result<f64, CalcError> {
        self.value(x, &precise())
    }

    fn slope(&self, x: f64) -> Result<f64, CalcError> {
        self.evaluate(|formulas| &formulas.slope, &|_| Some(x), &precise())
    }

    fn integral(&self, from: f64, to: f64) -> Result<f64, CalcError> {
        let limits = |name: &str| Some(if name == FROM { from } else { to });
        self.evaluate(|formulas| &formulas.integral, &limits, &precise())
    }
}

fn precise() -> Effort {
    Effort::new(VALUE_STEPS, VALUE_TOLERANCE)
}

/// A value as text. An integral that takes too long may well exist.
fn describe(value: Result<f64, CalcError>, format: &dyn Fn(f64) -> String) -> String {
    match value {
        Ok(value) => format(value),
        Err(CalcError::NoConvergence) => "no convergence".into(),
        Err(_) => "undefined".into(),
    }
}

/// Everything the curves were made from: functions, evaluation settings, variables, `ans`,
/// and whether `i` is hidden.
pub type Sources = (Functions, Settings, Variables, Option<Number>, bool);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Trace {
    slot: usize,
    x: f64,
}

/// The two lines of text above the plot.
#[derive(Debug, Default, PartialEq)]
pub struct Readout {
    pub title: String,
    pub detail: String,
    /// The function the title names.
    pub slot: Option<usize>,
    pub is_error: bool,
    /// Lines of text on the plot: the slope and the area.
    pub note: String,
}

/// The curves as SVG path commands, each with its slot.
#[derive(Debug, Default)]
pub struct Drawing {
    pub lines: Vec<(usize, String)>,
    /// The area between the traced function and the axis.
    pub area: Option<(usize, String)>,
    /// Names a function of which parts are missing because an integral does not converge.
    pub warning: String,
}

/// A grid line, at a fraction of the plot's size.
#[derive(Debug, PartialEq)]
pub struct GridLine {
    pub fraction: f64,
    /// Empty where it would be cut off or run into its neighbours.
    pub label: String,
}

#[derive(Debug, Default)]
pub struct Plot {
    view: Window,
    curves: Vec<Curve>,
    sources: Option<Sources>,
    trace: Option<Trace>,
    /// The x from which the area to the trace cursor is measured.
    area_from: Option<f64>,
    table_open: bool,
    first_row: i64,
    first_column: usize,
    revision: i32,
}

impl Plot {
    pub fn new(window: Window) -> Self {
        Self {
            view: window,
            ..Self::default()
        }
    }

    /// Changes whenever the plot or the table looks different.
    pub fn revision(&self) -> i32 {
        self.revision
    }

    pub fn view(&self) -> Window {
        self.view
    }

    pub fn table_open(&self) -> bool {
        self.table_open
    }

    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn is_made_from(&self, sources: &Sources) -> bool {
        self.sources.as_ref() == Some(sources)
    }

    pub fn set_curves(&mut self, curves: Vec<Curve>, sources: Sources) {
        self.curves = curves;
        self.sources = Some(sources);
        self.first_column = self.first_column.min(self.last_column());
        self.trace = self.trace.and_then(|trace| {
            let still_on = self.curve(trace.slot).is_some();
            let slot = if still_on {
                trace.slot
            } else {
                self.curves.first()?.slot
            };
            Some(Trace { slot, ..trace })
        });
        self.area_from = self.area_from.filter(|_| self.trace.is_some());
        self.changed();
    }

    /// Show the plot with `window`.
    pub fn show_window(&mut self, window: Window) {
        self.view = window;
        self.table_open = false;
        self.changed();
    }

    /// Show the table from its first row.
    pub fn show_table(&mut self) {
        self.table_open = true;
        self.first_row = 0;
        self.changed();
    }

    /// Carry out a graph command. Others are ignored.
    pub fn run(&mut self, command: Command, graph: &mut Stored<Graph>) {
        match command {
            Command::Table => self.table_open = !self.table_open,
            Command::Clear if self.table_open => self.table_open = false,
            Command::Clear if self.area_from.is_some() => self.area_from = None,
            Command::Clear => self.trace = None,
            Command::Trace if self.table_open => {
                self.table_open = false;
                self.trace = self.trace.or_else(|| self.start_trace());
            }
            Command::Trace if self.trace.is_some() => {
                self.trace = None;
                self.area_from = None;
            }
            Command::Trace => self.trace = self.start_trace(),
            Command::Area => {
                self.table_open = false;
                self.trace = self.trace.or_else(|| self.start_trace());
                self.area_from = match self.area_from {
                    None => self.trace.map(|trace| trace.x),
                    Some(_) => None,
                };
            }
            Command::ZoomIn => self.show_window(self.view.zoomed(self.anchor(), 1.0 / ZOOM_OUT)),
            Command::ZoomOut => self.show_window(self.view.zoomed(self.anchor(), ZOOM_OUT)),
            Command::ZoomReset => self.show_window(graph.window),
            Command::ZoomStandard => {
                graph.update(|graph| graph.window = Window::default());
                self.show_window(graph.window);
            }
            Command::PageUp => self.scroll_table(-PAGE, 0),
            Command::PageDown => self.scroll_table(PAGE, 0),
            Command::Older => self.arrow(0, -1),
            Command::Newer => self.arrow(0, 1),
            Command::Left => self.arrow(-1, 0),
            Command::Right => self.arrow(1, 0),
            _ => return,
        }
        self.changed();
    }

    /// An arrow key: scrolls the table, moves the trace cursor or pans.
    fn arrow(&mut self, right: i64, down: i64) {
        if self.table_open {
            self.scroll_table(down, right as isize);
        } else if self.trace.is_none() {
            let (right, down) = (right as f64 * PAN, down as f64 * PAN);
            self.view = self.view.dragged(-right, -down);
        } else if right != 0 {
            self.step_trace(right);
        } else {
            self.switch_trace(down as isize);
        }
    }

    pub fn scroll_table(&mut self, rows: i64, columns: isize) {
        self.first_row = self.first_row.saturating_add(rows);
        self.first_column = self
            .first_column
            .saturating_add_signed(columns)
            .min(self.last_column());
        self.changed();
    }

    fn last_column(&self) -> usize {
        self.curves.len().saturating_sub(1)
    }

    /// The content follows the pointer by these fractions of the plot.
    pub fn drag(&mut self, right: f64, down: f64) {
        self.view = self.view.dragged(right, down);
        self.changed();
    }

    /// Zoom around the pointer.
    pub fn zoom_at(&mut self, right: f64, down: f64, factor: f64) {
        self.view = self.view.zoomed(self.view.point_at(right, down), factor);
        self.changed();
    }

    /// Trace the function closest to where the plot was tapped.
    pub fn trace_at(&mut self, right: f64, down: f64) {
        let x = self.snap(self.view.x.at(right));
        let distance = |curve: &Curve| {
            let y = curve.at(x).ok()?;
            Some((self.view.down(y) - down).abs())
        };
        let nearest = self
            .curves
            .iter()
            .filter_map(|curve| Some((distance(curve)?, curve.slot)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, slot)) = nearest {
            self.trace = Some(Trace { slot, x });
            self.changed();
        }
    }

    fn start_trace(&self) -> Option<Trace> {
        Some(Trace {
            slot: self.curves.first()?.slot,
            x: self.snap(self.view.x.at(0.5)),
        })
    }

    fn trace_step(&self) -> f64 {
        round_step(self.view.x.width() / TRACE_STEPS)
    }

    /// The closest place the trace cursor stops at.
    fn snap(&self, x: f64) -> f64 {
        let step = self.trace_step();
        nth(0.0, step, (x / step).round() as i64)
    }

    fn step_trace(&mut self, steps: i64) {
        let step = self.trace_step();
        if let Some(trace) = &mut self.trace {
            trace.x = nth(0.0, step, (trace.x / step).round() as i64 + steps);
            self.view.x = self.view.x.revealing(trace.x);
        }
    }

    /// Move the trace cursor to the next or previous function, wrapping around.
    fn switch_trace(&mut self, delta: isize) {
        if let Some(trace) = &mut self.trace
            && let Some(index) = self.curves.iter().position(|c| c.slot == trace.slot)
        {
            let next = (index as isize + delta).rem_euclid(self.curves.len() as isize);
            trace.slot = self.curves[next as usize].slot;
        }
    }

    fn curve(&self, slot: usize) -> Option<&Curve> {
        self.curves.iter().find(|curve| curve.slot == slot)
    }

    /// The trace cursor, unless it is off screen or its function is undefined.
    fn cursor(&self) -> Option<(f64, f64)> {
        let trace = self.trace?;
        let y = self.curve(trace.slot)?.at(trace.x).ok()?;
        let visible = self.view.x.contains(trace.x) && self.view.y.contains(y);
        visible.then_some((trace.x, y))
    }

    /// The trace cursor's place in the plot, as fractions.
    pub fn marker(&self) -> Option<(f64, f64)> {
        let (x, y) = self.cursor()?;
        Some((self.view.x.fraction(x), self.view.down(y)))
    }

    /// The point zooming keeps in place.
    fn anchor(&self) -> (f64, f64) {
        self.cursor()
            .unwrap_or_else(|| self.view.point_at(0.5, 0.5))
    }

    pub fn readout(&self, graph: &Graph, format: &dyn Fn(f64) -> String) -> Readout {
        let title = |slot: usize| format!("{} = {}", NAMES[slot], graph.functions[slot].expression);
        if self.curves.is_empty() {
            return Readout {
                title: "No function is switched on".into(),
                detail: "Press Y= to enter one".into(),
                ..Readout::default()
            };
        }
        let failed = self.curves.iter().find_map(|curve| {
            let message = curve.formulas.as_ref().err()?;
            Some((curve.slot, message))
        });
        if let Some((slot, message)) = failed {
            return Readout {
                title: title(slot),
                detail: message.clone(),
                slot: Some(slot),
                is_error: true,
                ..Readout::default()
            };
        }
        if self.table_open {
            return Readout {
                title: format!("TblStart = {}", format(graph.table.start)),
                detail: format!("ΔTbl = {}", format(graph.table.step)),
                ..Readout::default()
            };
        }
        if let Some(trace) = self.trace
            && let Some(curve) = self.curve(trace.slot)
        {
            let y = describe(curve.at(trace.x), format);
            return Readout {
                title: title(trace.slot),
                detail: format!("x = {}   y = {y}", format(trace.x)),
                slot: Some(trace.slot),
                is_error: false,
                note: self.note(curve, trace.x, format),
            };
        }
        // Digits finer than a pixel say nothing here; WINDOW shows them all.
        let range = |span: Span| {
            let step = round_step(span.width() / RANGE_STEPS);
            let rounded = |bound: f64| format(nth(0.0, step, (bound / step).round() as i64));
            format!("{} … {}", rounded(span.min()), rounded(span.max()))
        };
        Readout {
            title: format!("x: {}", range(self.view.x)),
            detail: format!("y: {}", range(self.view.y)),
            ..Readout::default()
        }
    }

    /// The slope at the trace cursor and the area up to it.
    fn note(&self, curve: &Curve, x: f64, format: &dyn Fn(f64) -> String) -> String {
        let slope = match curve.slope(x) {
            // It may well have one, but not one that can be calculated.
            Err(CalcError::NestedDerivative) => None,
            slope => Some(format!("dy/dx = {}", describe(slope, format))),
        };
        let area = self.area_from.map(|start| {
            let (from, to) = (start.min(x), start.max(x));
            let area = describe(curve.integral(from, to), format);
            format!("area {} … {} = {area}", format(from), format(to))
        });
        let lines: Vec<String> = slope.into_iter().chain(area).collect();
        lines.join("\n")
    }

    /// Everything that is drawn from the functions.
    pub fn draw(&self, width: f64, height: f64) -> Drawing {
        let mut drawing = Drawing::default();
        let shaded = self.trace.zip(self.area_from);
        let shares = self.curves.len() + usize::from(shaded.is_some());
        let share = DRAWING_STEPS / shares.max(1) as u64;
        for curve in self.curves.iter().filter(|curve| curve.formulas.is_ok()) {
            let sampler = Sampler::new(curve, share, width);
            let lines = curve::lines(&|x| sampler.at(x), &self.view, width, height);
            drawing.lines.push((curve.slot, path_commands(&lines)));
            if sampler.gave_up.get() && drawing.warning.is_empty() {
                drawing.warning = format!("{}: no convergence in parts", NAMES[curve.slot]);
            }
        }
        if let Some((trace, start)) = shaded
            && let Some(curve) = self.curve(trace.slot)
        {
            let sampler = Sampler::new(curve, share, width);
            let size = (width, height);
            let outlines = curve::area(&|x| sampler.at(x), &self.view, size, start, trace.x);
            drawing.area = Some((curve.slot, path_commands(&outlines)));
        }
        drawing
    }

    /// The vertical grid lines, from the left.
    pub fn grid_columns(&self, width: f64) -> Vec<GridLine> {
        let span = self.view.x;
        let step = round_step(span.width() * GRID / width);
        let label_width = |index| {
            let characters = exact(nth(0.0, step, index)).chars().count();
            characters as f64 * LABEL_WIDTH
        };
        let widest = span.multiples(step).map(label_width).fold(0.0, f64::max);
        let distance = step / span.width() * width;
        let every = ((widest + LABEL_WIDTH) / distance).ceil().max(1.0) as i64;
        grid(span, step, |index, fraction| {
            index % every == 0 && fits(fraction, width, label_width(index))
        })
    }

    /// The horizontal grid lines, from the bottom.
    pub fn grid_rows(&self, height: f64) -> Vec<GridLine> {
        let step = round_step(self.view.y.width() * GRID / height);
        let mut lines = grid(self.view.y, step, |_, fraction| {
            fits(fraction, height, LABEL_HEIGHT)
        });
        for line in &mut lines {
            line.fraction = 1.0 - line.fraction;
        }
        lines
    }

    /// The table's columns: x, then the functions from the first one shown on.
    /// Cells are separated by line breaks.
    pub fn table(
        &self,
        setup: TableSetup,
        rows: usize,
        format: &dyn Fn(f64) -> String,
    ) -> Vec<(Option<usize>, String)> {
        let xs: Vec<f64> = (0..rows as i64)
            .map(|row| nth(setup.start, setup.step, self.first_row.saturating_add(row)))
            .collect();
        let column = |cell: &dyn Fn(f64) -> String| {
            let cells: Vec<String> = xs.iter().map(|&x| cell(x)).collect();
            cells.join("\n")
        };
        let mut columns = vec![(None, column(format))];
        let shown = &self.curves[self.first_column..];
        let cells = (rows * shown.len()).max(1) as u64;
        let steps = VALUE_STEPS.min(DRAWING_STEPS / cells);
        columns.extend(shown.iter().map(|curve| {
            let value = |x| curve.value(x, &Effort::new(steps, VALUE_TOLERANCE));
            let cells = column(&|x| describe(value(x), format));
            (Some(curve.slot), cells)
        }));
        columns
    }
}

/// Evaluates a function for drawing. Integrals get a limited number of steps, so that no
/// function can hold up the window.
struct Sampler<'a> {
    curve: &'a Curve,
    steps_left: Cell<u64>,
    /// What one point may take of them. A part of the curve that does not converge must
    /// not use up what the rest needs.
    steps_per_point: u64,
    /// Whether an integral ran out of steps, or is infinite.
    gave_up: Cell<bool>,
}

impl<'a> Sampler<'a> {
    fn new(curve: &'a Curve, steps: u64, width: f64) -> Self {
        Self {
            curve,
            steps_left: Cell::new(steps),
            // A third remains for looking at breaks between the columns.
            steps_per_point: steps * 2 / 3 / (width as u64 + 2),
            gave_up: Cell::new(false),
        }
    }

    fn at(&self, x: f64) -> Option<f64> {
        let left = self.steps_left.get();
        let granted = left.min(self.steps_per_point);
        let effort = Effort::new(granted, DRAWING_TOLERANCE);
        let value = self.curve.value(x, &effort);
        self.steps_left.set(left - (granted - effort.steps_left()));
        if value == Err(CalcError::NoConvergence) {
            self.gave_up.set(true);
        }
        value.ok()
    }
}

/// Lines at the multiples of `step`, with a label where `labelled` allows it.
fn grid(span: Span, step: f64, labelled: impl Fn(i64, f64) -> bool) -> Vec<GridLine> {
    span.multiples(step)
        .map(|index| {
            let value = nth(0.0, step, index);
            let fraction = span.fraction(value);
            let label = if labelled(index, fraction) {
                exact(value)
            } else {
                String::new()
            };
            GridLine { fraction, label }
        })
        .collect()
}

/// Whether a label of `size` centred at `fraction` of `length` is all visible.
fn fits(fraction: f64, length: f64, size: f64) -> bool {
    fraction.min(1.0 - fraction) * length >= size / 2.0
}

fn path_commands(lines: &[Vec<curve::Point>]) -> String {
    let mut commands = String::new();
    for line in lines {
        for (index, point) in line.iter().enumerate() {
            let command = if index == 0 { 'M' } else { 'L' };
            // Writing to a string cannot fail.
            let _ = write!(commands, "{command}{:.2} {:.2}", point.x, point.y);
        }
    }
    commands
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxicalc_core::parse;

    /// A plot of these functions in radians, as Y1, Y2, …
    fn plot(functions: &[&str]) -> Plot {
        let settings = Settings::default();
        let curves = functions.iter().enumerate().map(|(slot, text)| {
            let function = parse::<FloatDomain>(text, settings.max_depth);
            Curve::new(slot, function.map_err(|e| e.to_string()), settings.angle)
        });
        let mut plot = Plot::default();
        plot.set_curves(
            curves.collect(),
            (
                Functions::default(),
                settings,
                Variables::default(),
                None,
                false,
            ),
        );
        plot
    }

    fn run(plot: &mut Plot, commands: &[Command]) {
        let mut graph = Stored::in_memory(Graph::default());
        for &command in commands {
            plot.run(command, &mut graph);
        }
    }

    fn cursor(plot: &Plot) -> (f64, f64) {
        plot.cursor().unwrap()
    }

    /// Standard window: 20 / 200 gives steps of 0.1.
    #[test]
    fn trace_steps_through_round_values() {
        let mut plot = plot(&["x^2", "sin(x)"]);
        run(&mut plot, &[Command::Trace]);
        assert_eq!(cursor(&plot), (0.0, 0.0));
        run(&mut plot, &[Command::Right; 3]);
        // 0.3² = 0.09; the double closest to 0.3 squares to exactly that.
        assert_eq!(cursor(&plot), (0.3, 0.09));
        run(&mut plot, &[Command::Newer]);
        let (x, y) = cursor(&plot);
        // sin(0.3) from mpmath at 30 digits.
        assert_eq!((x, y), (0.3, 0.295_520_206_661_339_57));
        run(&mut plot, &[Command::Newer]);
        assert_eq!(cursor(&plot), (0.3, 0.09), "wraps to the first function");
        run(&mut plot, &[Command::Left; 5]);
        assert_eq!(cursor(&plot).0, -0.2);
    }

    #[test]
    fn trace_scrolls_the_window_at_its_edge() {
        let mut plot = plot(&["x/4"]);
        run(&mut plot, &[Command::Trace]);
        run(&mut plot, &[Command::Right; 105]);
        assert_eq!(cursor(&plot), (10.5, 2.625));
        assert!((plot.view.x.max() - 10.5).abs() < 1e-12);
        assert!((plot.view.x.min() + 9.5).abs() < 1e-12);
    }

    #[test]
    fn a_tap_traces_the_nearest_function() {
        let mut plot = plot(&["x", "-x", "ln(x)"]);
        // A quarter from the left x is −5; near the top, −x = 5 is closest.
        plot.trace_at(0.2502, 0.2);
        assert_eq!(plot.trace, Some(Trace { slot: 1, x: -5.0 }));
        assert_eq!(plot.marker(), Some((0.25, 0.25)));
        plot.trace_at(0.2502, 0.9);
        assert_eq!(plot.trace.unwrap().slot, 0);
    }

    #[test]
    fn zoom_keeps_the_trace_cursor_or_the_centre_in_place() {
        let mut plot = plot(&["x"]);
        run(&mut plot, &[Command::ZoomIn]);
        assert_eq!((plot.view.x.min(), plot.view.x.max()), (-5.0, 5.0));
        run(&mut plot, &[Command::ZoomReset]);
        plot.trace_at(0.75, 0.25);
        run(&mut plot, &[Command::ZoomIn]);
        // By hand: 5 ± 15/2 and 5 ± 5/2.
        assert_eq!((plot.view.x.min(), plot.view.x.max()), (-2.5, 7.5));
        assert_eq!((plot.view.y.min(), plot.view.y.max()), (-2.5, 7.5));
        assert_eq!(plot.marker(), Some((0.75, 0.25)));
    }

    #[test]
    fn a_traced_function_that_is_switched_off_hands_over() {
        let mut plot = plot(&["x", "2x"]);
        run(&mut plot, &[Command::Trace, Command::Newer]);
        assert_eq!(plot.trace.unwrap().slot, 1);
        let sources = plot.sources.clone().unwrap();
        plot.curves.truncate(1);
        let curves = std::mem::take(&mut plot.curves);
        plot.set_curves(curves, sources.clone());
        assert_eq!(plot.trace.unwrap().slot, 0);
        plot.set_curves(Vec::new(), sources);
        assert_eq!(plot.trace, None);
    }

    /// e^x from Abramowitz & Stegun, table 4.4: e^0.1 = 1.10517 09181,
    /// e^0.2 = 1.22140 27582, e^0.3 = 1.34985 88076.
    #[test]
    fn table_values() {
        let mut plot = plot(&["e^x", "1/x", "x-0.3"]);
        let setup = TableSetup {
            start: 0.0,
            step: 0.1,
        };
        let format = |v: f64| format!("{}", (v * 1e10).round() / 1e10);
        assert_eq!(
            plot.table(setup, 4, &format),
            [
                (None, "0\n0.1\n0.2\n0.3".to_string()),
                (
                    Some(0),
                    "1\n1.1051709181\n1.2214027582\n1.3498588076".into()
                ),
                (Some(1), "undefined\n10\n5\n3.3333333333".into()),
                (Some(2), "-0.3\n-0.2\n-0.1\n0".into()),
            ]
        );
        // The difference is exactly zero, not 5.6E-17.
        assert!(plot.table(setup, 4, &exact)[3].1.ends_with("\n0"));
        run(
            &mut plot,
            &[Command::Table, Command::PageUp, Command::Newer],
        );
        plot.scroll_table(0, 5);
        assert_eq!(
            plot.table(setup, 2, &format),
            [
                (None, "-0.9\n-0.8".to_string()),
                (Some(2), "-1.2\n-1.1".into())
            ]
        );
    }

    fn labels(lines: &[GridLine]) -> Vec<&str> {
        lines.iter().map(|line| line.label.as_str()).collect()
    }

    /// On 400 pixels, 48 pixels are 2.4 units, so lines are 5 apart.
    #[test]
    fn grid_lines_and_labels() {
        let plot = Plot::default();
        let columns = plot.grid_columns(400.0);
        let places: Vec<f64> = columns.iter().map(|line| line.fraction).collect();
        assert_eq!(places, [0.0, 0.25, 0.5, 0.75, 1.0]);
        assert_eq!(labels(&columns), ["", "-5", "0", "5", ""], "none is cut");
        let rows = plot.grid_rows(400.0);
        assert_eq!((rows[1].fraction, rows[1].label.as_str()), (0.75, "-5"));
    }

    #[test]
    fn long_labels_skip_grid_lines() {
        let window = Window {
            x: Span::new(1.0, 1.00001).unwrap(),
            ..Window::default()
        };
        let columns = Plot::new(window).grid_columns(400.0);
        // Labels such as 1.000002 need 63 pixels; the lines are 80 apart.
        assert_eq!(labels(&columns)[1..3], ["1.000002", "1.000004"]);
        let columns = Plot::new(window).grid_columns(300.0);
        // Now lines are 60 apart, so every other one has a label.
        let shown: Vec<_> = labels(&columns)
            .into_iter()
            .filter(|l| !l.is_empty())
            .collect();
        assert_eq!(shown, ["1.000004", "1.000008"]);
    }
}
