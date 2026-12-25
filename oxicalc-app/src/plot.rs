//! What graph mode shows and how keys and gestures change it. Nothing here is
//! saved, so that dragging never waits for the disk.

use std::fmt::Write as _;

use oxicalc_core::{AngleUnit, CalcError, Effort, Expr, Operation, Order, Scope};

use crate::Command;
use crate::format::exact;
use crate::graph::{Functions, Graph, NAMES, TableSetup};
use crate::graphing::{
    self, DRAWING_STEPS, FIT_SAMPLES, GRID, LABEL_HEIGHT, LABEL_WIDTH, Readout, Sampler,
    VALUE_STEPS, VALUE_TOLERANCE, ZOOM_OUT, affordable_samples, describe, describe_range,
    describe_slope, precise,
};
use crate::math::curve::{self, Subject};
use crate::math::fit;
use crate::math::points::{self, Curves, Feature};
use crate::math::window::{Span, Window, nth, round_step};
use crate::storage::Stored;

/// Fraction of the window an arrow key pans by.
const PAN: f64 = 0.1;
/// Samples across the window for finding points of interest. Two that are closer to each
/// other can be missed.
const POINT_SAMPLES: usize = 500;
/// Rows that Page Up and Page Down move the table by.
const PAGE: i64 = 10;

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
        let scope = Scope {
            angle: self.angle,
            variables,
            effort,
        };
        graphing::evaluate(formula(formulas), &scope)
    }

    fn value(&self, x: f64, effort: &Effort) -> Result<f64, CalcError> {
        self.evaluate(|formulas| &formulas.value, &|_| Some(x), effort)
    }

    /// The value with all digits.
    fn at(&self, x: f64) -> Result<f64, CalcError> {
        self.value(x, &precise())
    }

    /// Steps that a value takes without the integrals in it.
    fn steps(&self) -> u64 {
        let formulas = self.formulas.as_ref();
        formulas.map_or(1, |formulas| formulas.value.steps())
    }

    /// How to sample the function on this many columns with a share of the steps.
    fn sampler(&self, steps: u64, columns: usize) -> (Sampler, usize) {
        let columns = affordable_samples(steps, self.steps(), columns);
        (
            Sampler::new(steps, columns as u64 + 2, self.steps()),
            columns,
        )
    }

    fn slope(&self, x: f64) -> Result<f64, CalcError> {
        self.evaluate(|formulas| &formulas.slope, &|_| Some(x), &precise())
    }

    fn integral(&self, from: f64, to: f64) -> Result<f64, CalcError> {
        let limits = |name: &str| Some(if name == FROM { from } else { to });
        self.evaluate(|formulas| &formulas.integral, &limits, &precise())
    }
}

pub type Sources = graphing::Sources<Functions>;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Trace {
    slot: usize,
    x: f64,
    /// What the search for points of interest has led to, until the cursor moves on.
    finding: Option<Finding>,
}

impl Trace {
    fn new(slot: usize, x: f64) -> Self {
        Self {
            slot,
            x,
            finding: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Finding {
    /// The cursor is there. A curve that is met is given by its slot.
    Point(Feature),
    Nothing,
}

impl Finding {
    fn describe(self) -> String {
        match self {
            Self::Point(Feature::Zero) => "zero".into(),
            Self::Point(Feature::Minimum) => "minimum".into(),
            Self::Point(Feature::Maximum) => "maximum".into(),
            Self::Point(Feature::Meets(slot)) => format!("meets {}", NAMES[slot]),
            Self::Nothing => "nothing special in view".into(),
        }
    }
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
        // What was special about the cursor's place need not be any more.
        if let Some(trace) = &mut self.trace {
            trace.finding = None;
        }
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
            Command::NextPoint => {
                self.table_open = false;
                self.trace_next_point();
            }
            Command::ZoomFit => {
                if let Some(y) = self.fitting_range() {
                    self.show_window(Window { y, ..self.view });
                }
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
        let x = self.view.x.stepped(self.view.x.at(right), 0);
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
            self.trace = Some(Trace::new(slot, x));
            self.changed();
        }
    }

    fn start_trace(&self) -> Option<Trace> {
        let x = self.view.x.stepped(self.view.x.at(0.5), 0);
        Some(Trace::new(self.curves.first()?.slot, x))
    }

    /// Move the trace cursor to the next zero, extreme or intersection in view, or to the
    /// first one if there is no cursor.
    fn trace_next_point(&mut self) {
        let Some(trace) = self.trace.or_else(|| self.start_trace()) else {
            return;
        };
        let start = self.trace.map(|trace| {
            let found = match trace.finding {
                Some(Finding::Point(feature)) => Some(feature),
                Some(Finding::Nothing) | None => None,
            };
            (trace.x, found)
        });
        self.trace = Some(match self.next_point(trace.slot, start) {
            Some(point) => Trace {
                x: point.x,
                finding: Some(Finding::Point(point.feature)),
                ..trace
            },
            None => Trace {
                finding: Some(Finding::Nothing),
                ..trace
            },
        });
    }

    fn next_point(
        &self,
        slot: usize,
        start: Option<(f64, Option<Feature>)>,
    ) -> Option<points::Point> {
        let curve = self.curve(slot)?;
        // Every curve gets the same share, and the slopes of this one another.
        let share = DRAWING_STEPS / (self.curves.len() as u64 + 1);
        // A slope takes about nine times as long as its function.
        let longest = self.curves.iter().map(Curve::steps).max()?;
        let samples = affordable_samples(share, 9 * longest, POINT_SAMPLES);
        let sampler =
            |curve: &Curve| Sampler::new(share, samples as u64 + 1, curve.steps()).precise();
        let (values, slopes) = (sampler(curve), sampler(curve));
        let value = |x| values.limited(|effort| curve.value(x, effort));
        let slope = |x| {
            let slope =
                |effort: &Effort| curve.evaluate(|formulas| &formulas.slope, &|_| Some(x), effort);
            slopes.limited(slope)
        };
        let others = self.curves.iter().filter(|other| other.slot != slot);
        let others: Vec<_> = others
            .map(|other| {
                let sampler = sampler(other);
                let value = move |x| sampler.limited(|effort| other.value(x, effort));
                (other.slot, value)
            })
            .collect();
        let others: Vec<(usize, curve::Function)> = others
            .iter()
            .map(|(slot, value)| (*slot, value as curve::Function))
            .collect();
        let curves = Curves {
            value: &value,
            slope: &slope,
            others: &others,
        };
        points::next(&curves, self.view.x, samples, start)
    }

    /// The y axis that suits the functions over the x axis in view.
    fn fitting_range(&self) -> Option<Span> {
        let share = DRAWING_STEPS / self.curves.len().max(1) as u64;
        fit::axis(self.curves.iter().filter_map(|curve| {
            let (sampler, samples) = curve.sampler(share, FIT_SAMPLES);
            let function = |(x, _): fit::Place| sampler.limited(|effort| curve.value(x, effort));
            let places = (0..=samples).map(|i| (self.view.x.at(i as f64 / samples as f64), 0.0));
            let samples = fit::Samples {
                values: places
                    .filter_map(|place| Some((place, function(place)?)))
                    .collect(),
                function: &function,
                distance: (self.view.x.width() / samples as f64, 0.0),
            };
            samples.range()
        }))
    }

    fn step_trace(&mut self, steps: i64) {
        if let Some(trace) = &mut self.trace {
            *trace = Trace::new(trace.slot, self.view.x.stepped(trace.x, steps));
            self.view.x = self.view.x.revealing(trace.x);
        }
    }

    /// Move the trace cursor to the next or previous function, wrapping around.
    fn switch_trace(&mut self, delta: isize) {
        if let Some(trace) = &mut self.trace
            && let Some(index) = self.curves.iter().position(|c| c.slot == trace.slot)
        {
            let next = (index as isize + delta).rem_euclid(self.curves.len() as isize);
            *trace = Trace::new(self.curves[next as usize].slot, trace.x);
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
            let y = match trace.finding {
                // Not what rounding has left of it.
                Some(Finding::Point(Feature::Zero)) => Ok(0.0),
                _ => curve.at(trace.x),
            };
            let y = describe(y, format);
            return Readout {
                title: title(trace.slot),
                detail: format!("x = {}   y = {y}", format(trace.x)),
                slot: Some(trace.slot),
                is_error: false,
                note: self.note(curve, trace, format),
            };
        }
        Readout {
            title: describe_range("x", self.view.x, format),
            detail: describe_range("y", self.view.y, format),
            ..Readout::default()
        }
    }

    /// What is special about the trace cursor's place, the slope there and the area up to it.
    fn note(&self, curve: &Curve, trace: Trace, format: &dyn Fn(f64) -> String) -> String {
        let x = trace.x;
        let slope = match (trace.finding, curve.slope(x)) {
            // Not what rounding has left of it. At a kink there is none.
            (Some(Finding::Point(Feature::Minimum | Feature::Maximum)), Ok(_)) => Ok(0.0),
            (_, slope) => slope,
        };
        let slope = describe_slope("dy/dx", slope, format);
        let area = self.area_from.map(|start| {
            let (from, to) = (start.min(x), start.max(x));
            let area = describe(curve.integral(from, to), format);
            format!("area {} … {} = {area}", format(from), format(to))
        });
        let finding = trace.finding.map(Finding::describe);
        let lines: Vec<String> = finding.into_iter().chain(slope).chain(area).collect();
        lines.join("\n")
    }

    /// Everything that is drawn from the functions.
    pub fn draw(&self, width: f64, height: f64) -> Drawing {
        let mut drawing = Drawing::default();
        let shaded = self.trace.zip(self.area_from);
        let shares = self.curves.len() + usize::from(shaded.is_some());
        let share = DRAWING_STEPS / shares.max(1) as u64;
        let wanted = width.ceil() as usize;
        for curve in self.curves.iter().filter(|curve| curve.formulas.is_ok()) {
            let (sampler, columns) = curve.sampler(share, wanted);
            let subject = Subject {
                value: &|x| sampler.value(|effort| curve.value(x, effort)),
                columns,
                may_refine: &|| sampler.has_steps(),
            };
            let lines = curve::lines(&subject, &self.view, width, height);
            drawing.lines.push((curve.slot, path_commands(&lines)));
            if sampler.gave_up() && drawing.warning.is_empty() {
                drawing.warning = format!("{}: no convergence in parts", NAMES[curve.slot]);
            }
        }
        if let Some((trace, start)) = shaded
            && let Some(curve) = self.curve(trace.slot)
        {
            let (sampler, columns) = curve.sampler(share, wanted);
            let subject = Subject {
                value: &|x| sampler.value(|effort| curve.value(x, effort)),
                columns,
                may_refine: &|| sampler.has_steps(),
            };
            let size = (width, height);
            let outlines = curve::area(&subject, &self.view, size, start, trace.x);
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
    use crate::variables::Variables;
    use oxicalc_core::{FloatDomain, Settings, parse};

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
        assert_eq!(plot.trace, Some(Trace::new(1, -5.0)));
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

    /// Press POINT this often, and collect where it leads to.
    fn points(plot: &mut Plot, times: usize) -> Vec<(f64, String)> {
        let point = |_| {
            run(plot, &[Command::NextPoint]);
            let trace = plot.trace.unwrap();
            (trace.x, trace.finding.unwrap().describe())
        };
        (0..times).map(point).collect()
    }

    fn found(x: f64, what: &str) -> (f64, String) {
        (x, what.to_string())
    }

    /// x³ − 3x by hand: zeros at 0 and ±√3, extremes at ±1. It meets x at 0 and ±2.
    #[test]
    fn points_of_interest_come_one_after_the_other() {
        let mut plot = plot(&["x^3-3x", "x"]);
        let root = 3_f64.sqrt();
        let once = [
            found(-2.0, "meets Y2"),
            found(-root, "zero"),
            found(-1.0, "maximum"),
            found(0.0, "zero"),
            found(0.0, "meets Y2"),
            found(1.0, "minimum"),
            found(root, "zero"),
            found(2.0, "meets Y2"),
        ];
        let twice = points(&mut plot, 16);
        for (index, (got, want)) in twice.iter().zip(once.iter().cycle()).enumerate() {
            assert!((got.0 - want.0).abs() < 4e-16, "{index}: {got:?} {want:?}");
            assert_eq!(got.1, want.1, "{index}");
        }
        // From a cursor in between, on.
        run(&mut plot, &[Command::Trace, Command::Trace, Command::Right]);
        assert_eq!(plot.trace, Some(Trace::new(0, 0.1)));
        assert_eq!(points(&mut plot, 1), [found(1.0, "minimum")]);
        // The other function has its own.
        run(&mut plot, &[Command::Newer]);
        assert_eq!(plot.trace, Some(Trace::new(1, 1.0)));
        assert_eq!(points(&mut plot, 1), [found(2.0, "meets Y1")]);
    }

    #[test]
    fn points_are_described_without_what_rounding_has_left() {
        let mut plot = plot(&["x^2-2", "cos(x)"]);
        let graph = Graph::default();
        let format = |v: f64| format!("{v}");
        run(&mut plot, &[Command::Trace, Command::NextPoint]);
        assert_eq!(plot.readout(&graph, &format).note, "minimum\ndy/dx = 0");
        let mut readout = plot.readout(&graph, &format);
        while !readout.note.starts_with("zero") {
            run(&mut plot, &[Command::NextPoint]);
            readout = plot.readout(&graph, &format);
        }
        assert!(readout.detail.ends_with("y = 0"), "{}", readout.detail);
        run(&mut plot, &[Command::Right]);
        assert!(plot.readout(&graph, &format).note.starts_with("dy/dx"));
    }

    #[test]
    fn a_search_can_end_without_a_point() {
        let mut empty = plot(&[]);
        run(&mut empty, &[Command::NextPoint]);
        assert_eq!(empty.trace, None);
        let mut plot = plot(&["e^x"]);
        assert_eq!(
            points(&mut plot, 1),
            [found(0.0, "nothing special in view")]
        );
    }

    #[test]
    fn fit_shows_all_functions() {
        let mut plot = plot(&["x^2", "1/x"]);
        run(&mut plot, &[Command::ZoomFit]);
        // 1/x is −4 to 4, but for its pole. With 4 % beyond, in steps of 5:
        assert_eq!((plot.view.y.min(), plot.view.y.max()), (-10.0, 105.0));
        assert_eq!((plot.view.x.min(), plot.view.x.max()), (-10.0, 10.0));
        run(&mut plot, &[Command::ZoomReset]);
        assert_eq!(plot.view, Window::default(), "the stored window stays");
        let mut plot = self::plot(&["sqrt(x-20)"]);
        run(&mut plot, &[Command::ZoomFit]);
        assert_eq!(plot.view, Window::default(), "there is nothing to fit");
    }

    /// Functions that take long get fewer samples, and none less than a shape.
    #[test]
    fn long_functions_are_sampled_less_often() {
        let samples = |text: &str, count: usize| {
            let plot = plot(&vec![text; count]);
            plot.curves[0].sampler(DRAWING_STEPS / count as u64, 1800).1
        };
        assert_eq!(samples("sin(x)/x+cos(2x)", 10), 1800);
        let long = format!("({}0)/9E9", "x*x+".repeat(400));
        assert_eq!(samples(&long, 1), 1800);
        assert!((600..1800).contains(&samples(&long, 10)));
        let choices = format!("({}0)*0+x", "999nCr499/1E300+".repeat(300));
        assert_eq!(samples(&choices, 10), 16);
        // It is still the line it should be.
        let drawing = plot(&[&choices]).draw(400.0, 400.0);
        assert_eq!(drawing.lines[0].1, "M0.00 400.00L400.00 0.00");
    }

    /// Times for docs/journal/018: `cargo test --release -p oxicalc-app plot -- --ignored
    /// --nocapture`.
    #[test]
    #[ignore = "measures instead of testing"]
    fn times() {
        let time = |run: &mut dyn FnMut()| {
            let once = |_| {
                let start = std::time::Instant::now();
                run();
                start.elapsed()
            };
            (0..5).map(once).min().unwrap()
        };
        let choices = format!("({}0)*0+x", "999nCr499/1E300+".repeat(500));
        let endless = "integral(integral(integral(sin(9x*s*t*u),s,0,9),t,0,9),u,0,9)";
        let area = "integral(sin(t),t,0,x)";
        for function in ["x^3-3x", "sin(50x)", "tan(9x)", area, endless, &choices] {
            println!("{}", &function[..function.len().min(50)]);
            for count in [1, 10] {
                let mut plot = plot(&vec![function; count]);
                let drawing = time(&mut || drop(plot.draw(1800.0, 900.0)));
                let point = time(&mut || run(&mut plot, &[Command::NextPoint]));
                let fit = time(&mut || run(&mut plot, &[Command::ZoomFit]));
                let table = time(&mut || drop(plot.table(TableSetup::default(), 20, &exact)));
                println!(
                    "  {count}: drawn {drawing:.2?}, point {point:.2?}, fit {fit:.2?}, table {table:.2?}"
                );
            }
        }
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
