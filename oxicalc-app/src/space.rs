//! What the graph topic shows in 3D, and how keys and gestures change it. The counterpart
//! of [`crate::plot`]; nothing here is saved either.

use std::cell::RefCell;
use std::fmt::Write as _;

use oxicalc_core::{AngleUnit, CalcError, Effort, Expr, Operation, Order, Scope};

use crate::Command;
use crate::format::exact;
use crate::graph::{Graph, SURFACE_NAMES, Surfaces};
use crate::graphing::{
    self, DRAWING_STEPS, GRID, LABEL_HEIGHT, LABEL_WIDTH, Readout, Sampler, ZOOM_OUT, describe,
    describe_range, describe_slope, precise,
};
use crate::math::camera::Camera;
use crate::math::fit;
use crate::math::frame::{Frame, Label, Metrics};
use crate::math::raster::{Ink, Pixel, Renderer};
use crate::math::surface::{Space, Surface};
use crate::math::window::Span;
use crate::storage::Stored;

/// Fraction of a full drag that an arrow key turns the plot by: 10 degrees.
const TURN: f64 = 1.0 / 18.0;
/// Cells of the grid a function is sampled on, per axis. A cell is about ten pixels wide in
/// a large window.
const CELLS: usize = 64;
/// The same for choosing a range of z.
const FIT_CELLS: usize = 32;
/// What is left of them for functions that take too long.
const FEWEST_CELLS: usize = 4;
/// Pixels a picture may have. Beyond that, the window enlarges it: handing over more would
/// take too long to turn it smoothly (D-094).
const MOST_PIXELS: f64 = 1_620_000.0;
/// A point is hidden if the surface in front of it is this much nearer to the viewer.
const HIDDEN: f32 = 0.02;

/// A function and what trace says about it.
#[derive(Debug)]
struct Formulas {
    value: Expr<f64>,
    slopes: [Expr<f64>; 2],
}

/// The variables of the functions, and the names of the slopes along them.
const VARIABLES: [&str; 2] = ["x", "y"];
const SLOPES: [&str; 2] = ["dz/dx", "dz/dy"];

/// A function that is on, ready to evaluate.
#[derive(Debug)]
pub struct Sheet {
    /// Its place among Z1–Z4.
    slot: usize,
    /// The message to show instead if it cannot be drawn.
    formulas: Result<Formulas, String>,
    angle: AngleUnit,
}

impl Sheet {
    pub fn new(slot: usize, function: Result<Expr<f64>, String>, angle: AngleUnit) -> Self {
        let slope = |function: &Expr<f64>, variable| {
            let slope = Operation::Derivative {
                order: Order::First,
                at: Expr::variable(variable),
            };
            Expr::calculus(function.clone(), variable, slope)
        };
        Self {
            slot,
            formulas: function.map(|function| Formulas {
                slopes: VARIABLES.map(|variable| slope(&function, variable)),
                value: function,
            }),
            angle,
        }
    }

    fn evaluate(
        &self,
        formula: impl Fn(&Formulas) -> &Expr<f64>,
        (x, y): (f64, f64),
        effort: &Effort,
    ) -> Result<f64, CalcError> {
        let formulas = self.formulas.as_ref().map_err(|_| CalcError::DomainError)?;
        let scope = Scope {
            angle: self.angle,
            variables: &|name| Some(if name == VARIABLES[0] { x } else { y }),
            effort,
        };
        graphing::evaluate(formula(formulas), &scope)
    }

    /// The value with all digits.
    fn at(&self, place: (f64, f64)) -> Result<f64, CalcError> {
        self.evaluate(|formulas| &formulas.value, place, &precise())
    }

    fn slope(&self, axis: usize, place: (f64, f64)) -> Result<f64, CalcError> {
        self.evaluate(|formulas| &formulas.slopes[axis], place, &precise())
    }

    /// How to sample the function on a grid of this many cells with a share of the steps,
    /// or of fewer if it takes too long.
    fn sampler(&self, steps: u64, mut cells: usize) -> Option<(Sampler, usize)> {
        let formulas = self.formulas.as_ref().ok()?;
        let steps_per_value = formulas.value.steps();
        let corners = |cells: usize| (cells as u64 + 1).pow(2);
        while cells > FEWEST_CELLS && corners(cells).saturating_mul(steps_per_value) > steps * 2 / 3
        {
            cells /= 2;
        }
        let sampler = Sampler::new(steps, corners(cells), steps_per_value);
        Some((sampler, cells))
    }

    /// The surface in `space`, for which its function may take this many steps.
    fn sample(&self, space: &Space, steps: u64) -> Option<Sampled> {
        let (sampler, cells) = self.sampler(steps, CELLS)?;
        let value = |x, y| {
            sampler.value(|effort| self.evaluate(|formulas| &formulas.value, (x, y), effort))
        };
        let surface = Surface::new(&value, &|| sampler.has_steps(), space, cells);
        Some(Sampled {
            slot: self.slot,
            surface,
            gave_up: sampler.gave_up(),
        })
    }
}

/// A function as triangles. Turning the plot does not change them.
#[derive(Debug)]
struct Sampled {
    slot: usize,
    surface: Surface,
    /// Whether an integral ran out of steps, or is infinite.
    gave_up: bool,
}

pub type Sources = graphing::Sources<Surfaces>;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Trace {
    slot: usize,
    x: f64,
    y: f64,
}

/// What is drawn around and on the surfaces, in pixels.
#[derive(Debug, Default)]
pub struct Scenery {
    /// The far sides of the box, as SVG path commands.
    pub grid: String,
    pub numbers: Vec<Label>,
    pub names: Vec<Label>,
    /// The trace cursor.
    pub marker: Option<Marker>,
    /// Names a function of which parts are missing because an integral does not converge.
    pub warning: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marker {
    pub x: f32,
    pub y: f32,
    /// A surface is in front of it.
    pub is_hidden: bool,
}

#[derive(Debug, Default)]
pub struct SpacePlot {
    space: Space,
    camera: Camera,
    sheets: Vec<Sheet>,
    sources: Option<Sources>,
    trace: Option<Trace>,
    revision: i32,
    /// Made when it is drawn, and kept until the functions or the space change.
    sampled: RefCell<Option<Vec<Sampled>>>,
    renderer: RefCell<Renderer>,
}

impl SpacePlot {
    pub fn new(space: Space) -> Self {
        Self {
            space,
            ..Self::default()
        }
    }

    /// Changes whenever the plot looks different.
    pub fn revision(&self) -> i32 {
        self.revision
    }

    pub fn space(&self) -> Space {
        self.space
    }

    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn is_made_from(&self, sources: &Sources) -> bool {
        self.sources.as_ref() == Some(sources)
    }

    pub fn set_sheets(&mut self, sheets: Vec<Sheet>, sources: Sources) {
        self.sheets = sheets;
        self.sources = Some(sources);
        self.trace = self.trace.and_then(|trace| {
            let still_on = self.sheet(trace.slot).is_some();
            let slot = if still_on {
                trace.slot
            } else {
                self.sheets.first()?.slot
            };
            Some(Trace { slot, ..trace })
        });
        self.sampled.take();
        self.changed();
    }

    /// Show this part of space.
    pub fn show_space(&mut self, space: Space) {
        if space != self.space {
            self.space = space;
            self.sampled.take();
            self.changed();
        }
    }

    /// Carry out a graph command. Others are ignored.
    pub fn run(&mut self, command: Command, graph: &mut Stored<Graph>) {
        match command {
            Command::Clear => self.trace = None,
            Command::Trace => {
                self.trace = match self.trace {
                    None => self.start_trace(),
                    Some(_) => None,
                }
            }
            Command::NextSurface => self.trace_next(),
            Command::ZoomFit => {
                if let Some(z) = self.fitting_range() {
                    self.show_space(Space { z, ..self.space });
                }
            }
            Command::ZoomIn => self.zoom(1.0 / ZOOM_OUT),
            Command::ZoomOut => self.zoom(ZOOM_OUT),
            Command::ZoomReset => {
                self.camera = Camera::default();
                self.show_space(graph.space);
            }
            Command::ZoomStandard => {
                graph.update(|graph| graph.space = Space::default());
                self.camera = Camera::default();
                self.show_space(graph.space);
            }
            Command::Older => self.arrow(0, -1),
            Command::Newer => self.arrow(0, 1),
            Command::Left => self.arrow(-1, 0),
            Command::Right => self.arrow(1, 0),
            _ => return,
        }
        self.changed();
    }

    /// An arrow key: moves the trace cursor, as closely in its direction as an axis allows,
    /// or turns the plot.
    fn arrow(&mut self, right: i64, down: i64) {
        let Some(trace) = &mut self.trace else {
            return self.turn(right as f64 * TURN, down as f64 * TURN);
        };
        let [sideways, away] = self.camera.axes();
        let along_x = sideways.0 * right - away.0 * down;
        let along_y = sideways.1 * right - away.1 * down;
        trace.x = self.space.x.stepped(trace.x, along_x);
        trace.y = self.space.y.stepped(trace.y, along_y);
        let revealed = Space {
            x: self.space.x.revealing(trace.x),
            y: self.space.y.revealing(trace.y),
            ..self.space
        };
        self.show_space(revealed);
    }

    /// The front of the plot follows the pointer by these fractions of its size.
    pub fn turn(&mut self, right: f64, down: f64) {
        self.camera = self.camera.dragged(right, down);
        self.changed();
    }

    /// Show `factor` times as much around the trace cursor or the middle.
    pub fn zoom(&mut self, factor: f64) {
        let middle = |fraction| {
            let Space { x, y, z } = self.space;
            (x.at(fraction), y.at(fraction), z.at(fraction))
        };
        let anchor = self.cursor().unwrap_or_else(|| middle(0.5));
        self.show_space(self.space.zoomed(anchor, factor));
    }

    /// The z axis that suits the functions over the ground in view.
    fn fitting_range(&self) -> Option<Span> {
        let share = self.steps_per_sheet();
        let Space { x: xs, y: ys, .. } = self.space;
        fit::axis(self.sheets.iter().filter_map(|sheet| {
            let (sampler, cells) = sheet.sampler(share, FIT_CELLS)?;
            let part = |index: usize| index as f64 / cells as f64;
            let places = (0..=cells).flat_map(|row| {
                (0..=cells).map(move |column| (xs.at(part(column)), ys.at(part(row))))
            });
            let function = |place| {
                sampler.limited(|effort| sheet.evaluate(|formulas| &formulas.value, place, effort))
            };
            let samples = fit::Samples {
                values: places
                    .filter_map(|place| Some((place, function(place)?)))
                    .collect(),
                function: &function,
                distance: (xs.width() / cells as f64, ys.width() / cells as f64),
            };
            samples.range()
        }))
    }

    fn steps_per_sheet(&self) -> u64 {
        DRAWING_STEPS / self.sheets.len().max(1) as u64
    }

    /// Trace what is seen at this place of a plot of this size, in pixels.
    pub fn trace_at(&mut self, (x, y): (f64, f64), (width, height): (f64, f64)) {
        let view = self.camera.view(width, height, 1.0);
        let hit = self.with_surfaces(|surfaces| {
            let hits = surfaces.iter().filter_map(|sampled| {
                let hit = view.pick(&sampled.surface, x as f32, y as f32)?;
                Some((sampled.slot, hit))
            });
            hits.max_by(|a, b| a.1.nearness.total_cmp(&b.1.nearness))
        });
        if let Some((slot, hit)) = hit {
            let value =
                |span: Span, place: f32| span.stepped(span.at((f64::from(place) + 1.0) / 2.0), 0);
            self.trace = Some(Trace {
                slot,
                x: value(self.space.x, hit.place[0]),
                y: value(self.space.y, hit.place[1]),
            });
            self.changed();
        }
    }

    fn start_trace(&self) -> Option<Trace> {
        Some(Trace {
            slot: self.sheets.first()?.slot,
            x: self.space.x.stepped(self.space.x.at(0.5), 0),
            y: self.space.y.stepped(self.space.y.at(0.5), 0),
        })
    }

    /// Move the trace cursor to the next surface, or start with the first.
    fn trace_next(&mut self) {
        let Some(trace) = &mut self.trace else {
            self.trace = self.start_trace();
            return;
        };
        if let Some(index) = self.sheets.iter().position(|s| s.slot == trace.slot) {
            trace.slot = self.sheets[(index + 1) % self.sheets.len()].slot;
        }
    }

    fn sheet(&self, slot: usize) -> Option<&Sheet> {
        self.sheets.iter().find(|sheet| sheet.slot == slot)
    }

    /// The trace cursor, unless it is outside of the plot or its function is undefined.
    fn cursor(&self) -> Option<(f64, f64, f64)> {
        let Trace { slot, x, y } = self.trace?;
        let z = self.sheet(slot)?.at((x, y)).ok()?;
        let Space {
            x: xs,
            y: ys,
            z: zs,
        } = self.space;
        let is_shown = xs.contains(x) && ys.contains(y) && zs.contains(z);
        is_shown.then_some((x, y, z))
    }

    pub fn readout(&self, graph: &Graph, format: &dyn Fn(f64) -> String) -> Readout {
        let title = |slot: usize| {
            let function = &graph.surfaces[slot].expression;
            format!("{} = {function}", SURFACE_NAMES[slot])
        };
        if self.sheets.is_empty() {
            return Readout {
                title: "No function is switched on".into(),
                detail: "Press Z= to enter one".into(),
                ..Readout::default()
            };
        }
        let failed = self.sheets.iter().find_map(|sheet| {
            let message = sheet.formulas.as_ref().err()?;
            Some((sheet.slot, message))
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
        if let Some(trace) = self.trace
            && let Some(sheet) = self.sheet(trace.slot)
        {
            let place = (trace.x, trace.y);
            let value = format!("z = {}", describe(sheet.at(place), format));
            let slope =
                |axis: usize| describe_slope(SLOPES[axis], sheet.slope(axis, place), format);
            let lines: Vec<String> = [Some(value), slope(0), slope(1)]
                .into_iter()
                .flatten()
                .collect();
            return Readout {
                title: title(trace.slot),
                detail: format!("x = {}   y = {}", format(trace.x), format(trace.y)),
                slot: Some(trace.slot),
                is_error: false,
                note: lines.join("\n"),
            };
        }
        let range = |axis, span| describe_range(axis, span, format);
        Readout {
            title: format!(
                "{}   {}",
                range("x", self.space.x),
                range("y", self.space.y)
            ),
            detail: range("z", self.space.z),
            ..Readout::default()
        }
    }

    /// Sample the functions if that has not been done yet.
    fn with_surfaces<T>(&self, work: impl FnOnce(&[Sampled]) -> T) -> T {
        let mut sampled = self.sampled.borrow_mut();
        work(sampled.get_or_insert_with(|| {
            let steps = self.steps_per_sheet();
            let sheets = self.sheets.iter();
            sheets
                .filter_map(|sheet| sheet.sample(&self.space, steps))
                .collect()
        }))
    }

    /// Everything but the surfaces, for a plot of this size.
    pub fn scenery(&self, width: f64, height: f64) -> Scenery {
        let view = self.camera.view(width, height, 1.0);
        let metrics = Metrics {
            grid: GRID,
            label_width: LABEL_WIDTH,
            label_height: LABEL_HEIGHT,
        };
        let frame = Frame::new(&self.space, &view, metrics, &exact);
        let mut grid = String::new();
        for [(x0, y0), (x1, y1)] in &frame.lines {
            // Writing to a string cannot fail.
            let _ = write!(grid, "M{x0:.2} {y0:.2}L{x1:.2} {y1:.2}");
        }
        self.with_surfaces(|surfaces| Scenery {
            grid,
            numbers: frame.numbers,
            names: frame.names,
            marker: self.cursor().map(|(x, y, z)| {
                let [x, y, nearness] = view.project(self.space.place(x, y, z));
                let mut hits = surfaces
                    .iter()
                    .filter_map(|sampled| view.pick(&sampled.surface, x, y));
                Marker {
                    x,
                    y,
                    is_hidden: hits.any(|hit| hit.nearness > nearness + HIDDEN),
                }
            }),
            warning: surfaces
                .iter()
                .find(|sampled| sampled.gave_up)
                .map(|sampled| {
                    let name = SURFACE_NAMES[sampled.slot];
                    format!("{name}: no convergence in parts")
                })
                .unwrap_or_default(),
        })
    }

    /// The size of the picture for a plot of this size on a screen with `scale` pixels per
    /// logical one, and how many of its pixels make a logical one.
    pub fn picture_size(width: f64, height: f64, scale: f64) -> (u32, u32, f64) {
        let scale = scale.min((MOST_PIXELS / (width * height)).sqrt());
        let pixels = |length: f64| (length * scale).round().max(1.0) as u32;
        (pixels(width), pixels(height), scale)
    }

    /// Draw the surfaces into a picture of this width, in these colours by slot.
    pub fn draw(
        &self,
        width: u32,
        scale: f64,
        color: impl Fn(usize) -> [u8; 3],
        pixels: &mut [Pixel],
    ) {
        let height = pixels.len() / width as usize;
        let view = self.camera.view(f64::from(width), height as f64, scale);
        self.with_surfaces(|surfaces| {
            let inked: Vec<(&Surface, Ink)> = surfaces
                .iter()
                .map(|sampled| (&sampled.surface, Ink::new(color(sampled.slot))))
                .collect();
            let mut renderer = self.renderer.borrow_mut();
            renderer.draw(&inked, &view, width as usize, scale as f32, pixels);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::variables::Variables;
    use oxicalc_core::{FloatDomain, Settings, parse};

    const SIZE: (f64, f64) = (400.0, 300.0);

    /// A plot of these functions in radians, as Z1, Z2, …
    fn plot(functions: &[&str]) -> SpacePlot {
        let settings = Settings::default();
        let sheets = functions.iter().enumerate().map(|(slot, text)| {
            let function = parse::<FloatDomain>(text, settings.max_depth);
            Sheet::new(slot, function.map_err(|e| e.to_string()), settings.angle)
        });
        let mut plot = SpacePlot::default();
        let sources = (
            Surfaces::default(),
            settings,
            Variables::default(),
            None,
            false,
        );
        plot.set_sheets(sheets.collect(), sources);
        plot
    }

    fn run(plot: &mut SpacePlot, commands: &[Command]) {
        let mut graph = Stored::in_memory(Graph::default());
        for &command in commands {
            plot.run(command, &mut graph);
        }
    }

    /// The slot, x and y of the trace cursor.
    fn traced(plot: &SpacePlot) -> (usize, f64, f64) {
        let trace = plot.trace.unwrap();
        (trace.slot, trace.x, trace.y)
    }

    #[test]
    fn trace_steps_through_round_values() {
        let mut plot = plot(&["x*y", "x+y"]);
        run(&mut plot, &[Command::Trace]);
        run(&mut plot, &[Command::Right; 3]);
        run(&mut plot, &[Command::Older; 7]);
        assert_eq!(traced(&plot), (0, 0.3, 0.7));
        assert_eq!(plot.cursor(), Some((0.3, 0.7, 0.21)));
        run(&mut plot, &[Command::NextSurface]);
        assert_eq!(plot.cursor(), Some((0.3, 0.7, 1.0)));
        run(&mut plot, &[Command::NextSurface]);
        assert_eq!(traced(&plot).0, 0, "after the last comes the first");
        run(&mut plot, &[Command::Clear]);
        assert_eq!(plot.trace, None);
        run(&mut plot, &[Command::NextSurface]);
        assert_eq!(traced(&plot), (0, 0.0, 0.0), "starts the trace");
    }

    /// Seen from the other side, right on the screen is towards smaller x.
    #[test]
    fn arrows_follow_the_screen() {
        let mut plot = plot(&["0"]);
        plot.turn(1.0, 0.0);
        run(&mut plot, &[Command::Trace, Command::Right, Command::Older]);
        assert_eq!(traced(&plot), (0, -0.1, -0.1));
        plot.turn(-0.5, 0.0);
        run(&mut plot, &[Command::Right]);
        assert_eq!(traced(&plot), (0, -0.1, -0.2));
    }

    #[test]
    fn trace_moves_the_space_along() {
        let mut plot = plot(&["x/4"]);
        run(&mut plot, &[Command::Trace]);
        run(&mut plot, &[Command::Right; 105]);
        assert_eq!(traced(&plot).1, 10.5);
        assert!((plot.space.x.max() - 10.5).abs() < 1e-12);
        assert_eq!(plot.space.y.max(), 10.0);
    }

    #[test]
    fn a_tap_traces_what_is_seen() {
        let mut plot = plot(&["-5", "5", "20"]);
        // Where a point of each surface is on the screen.
        let on_screen = |plot: &SpacePlot, x, y, z| {
            let view = plot.camera.view(SIZE.0, SIZE.1, 1.0);
            let [right, down, _] = view.project(plot.space.place(x, y, z));
            (f64::from(right), f64::from(down))
        };
        plot.trace_at(on_screen(&plot, 3.0, -4.0, 5.0), SIZE);
        assert_eq!(traced(&plot), (1, 3.0, -4.0));
        // The lower one can be seen at its front corner only.
        plot.trace_at(on_screen(&plot, 9.0, -9.0, -5.0), SIZE);
        assert_eq!(traced(&plot), (0, 9.0, -9.0));
        let before = plot.trace;
        plot.trace_at((1.0, 1.0), SIZE);
        assert_eq!(plot.trace, before, "nothing is there");
        // From below it is the other way round.
        plot.turn(0.0, -0.5);
        plot.trace_at(on_screen(&plot, 3.0, -4.0, -5.0), SIZE);
        assert_eq!(traced(&plot), (0, 3.0, -4.0));
    }

    #[test]
    fn a_cursor_behind_a_surface_is_marked() {
        let mut plot = plot(&["-5", "5"]);
        run(&mut plot, &[Command::Trace, Command::NextSurface]);
        let marker = plot.scenery(SIZE.0, SIZE.1).marker.unwrap();
        assert!(!marker.is_hidden, "a surface does not hide its own points");
        // In the middle of the plot, 5 of 10 above it: 0.375 · cos 30° units.
        assert_eq!(marker.x, 200.0);
        let up = 0.375 * 0.75_f32.sqrt() * plot.camera.view(SIZE.0, SIZE.1, 1.0).scale();
        assert!((150.0 - marker.y - up).abs() < 0.01);
        run(&mut plot, &[Command::NextSurface]);
        let is_hidden = |plot: &SpacePlot| plot.scenery(SIZE.0, SIZE.1).marker.unwrap().is_hidden;
        assert!(!is_hidden(&plot), "below the edge of the upper one");
        plot.turn(0.0, 0.3);
        assert!(is_hidden(&plot));
    }

    #[test]
    fn zoom_keeps_the_trace_cursor_or_the_centre_in_place() {
        let mut plot = plot(&["x"]);
        run(&mut plot, &[Command::ZoomIn]);
        assert_eq!((plot.space.z.min(), plot.space.z.max()), (-5.0, 5.0));
        run(&mut plot, &[Command::ZoomReset, Command::Trace]);
        run(&mut plot, &[Command::Right; 50]);
        run(&mut plot, &[Command::ZoomIn]);
        // By hand: 5 ± 15/2 and 5 ± 5/2, and z = x.
        assert_eq!((plot.space.x.min(), plot.space.x.max()), (-2.5, 7.5));
        assert_eq!((plot.space.y.min(), plot.space.y.max()), (-5.0, 5.0));
        assert_eq!((plot.space.z.min(), plot.space.z.max()), (-2.5, 7.5));
    }

    #[test]
    fn fit_shows_the_whole_height() {
        let mut plot = plot(&["x^2+y^2", "50/(x*y)"]);
        run(&mut plot, &[Command::ZoomFit]);
        let z = plot.space.z;
        // The bowl is 200 high at its corners. The poles over the axes are cut.
        assert!((200.0..230.0).contains(&z.max()), "{z:?}");
        assert!((-200.0..0.0).contains(&z.min()), "{z:?}");
        assert_eq!(plot.space.x, Space::default().x);
        run(&mut plot, &[Command::ZoomReset]);
        assert_eq!(plot.space, Space::default());
    }

    #[test]
    fn turning_does_not_sample_again() {
        let mut plot = plot(&["x*y"]);
        let made = |plot: &SpacePlot| plot.with_surfaces(|s| s[0].surface.vertices.as_ptr());
        let first = made(&plot);
        run(&mut plot, &[Command::Left, Command::Older]);
        plot.turn(0.3, 0.1);
        assert!(plot.sampled.borrow().is_some());
        assert_eq!(made(&plot), first);
        run(&mut plot, &[Command::Trace, Command::Right]);
        assert!(plot.sampled.borrow().is_some(), "nor does tracing");
        run(&mut plot, &[Command::ZoomIn]);
        assert!(plot.sampled.borrow().is_none());
    }

    #[test]
    fn a_traced_function_that_is_switched_off_hands_over() {
        let mut plot = plot(&["x", "y"]);
        run(&mut plot, &[Command::Trace, Command::NextSurface]);
        let sources = plot.sources.clone().unwrap();
        plot.sheets.truncate(1);
        let sheets = std::mem::take(&mut plot.sheets);
        plot.set_sheets(sheets, sources.clone());
        assert_eq!(traced(&plot).0, 0);
        plot.set_sheets(Vec::new(), sources);
        assert_eq!(plot.trace, None);
        assert_eq!(plot.scenery(SIZE.0, SIZE.1).marker, None);
    }

    /// 1800 × 900 is the most. Beyond that, the shape stays and the size does not grow.
    #[test]
    fn pictures_have_a_greatest_size() {
        assert_eq!(SpacePlot::picture_size(400.0, 500.0, 1.0), (400, 500, 1.0));
        assert_eq!(SpacePlot::picture_size(360.0, 300.0, 3.0), (1080, 900, 3.0));
        assert_eq!(
            SpacePlot::picture_size(1800.0, 900.0, 2.0),
            (1800, 900, 1.0)
        );
        assert_eq!(SpacePlot::picture_size(0.2, 500.0, 1.0).0, 1);
    }

    /// The longest formulas get a coarser grid, and none is left without one.
    #[test]
    fn long_functions_are_sampled_on_fewer_cells() {
        let cells = |text: &str| {
            let plot = plot(&[text; 4]);
            plot.with_surfaces(|surfaces| {
                assert_eq!(surfaces.len(), 4);
                (surfaces[0].surface.triangles.len() as f64 / 2.0).sqrt()
            })
        };
        assert_eq!(cells("(x+y)/9"), 64.0);
        let terms = |count: usize| format!("({}0)/9E9", "x*y+".repeat(count));
        assert_eq!(cells(&terms(400)), 32.0);
        let choices = format!("({}0)*0", "999nCr499/1E300+".repeat(200));
        assert_eq!(cells(&choices), 4.0);
    }

    /// Times for docs/journal/017: `cargo test --release -p oxicalc-app space -- --ignored
    /// --nocapture`.
    #[test]
    #[ignore = "measures instead of testing"]
    fn times() {
        let best = |run: &mut dyn FnMut()| {
            let time = |_| {
                let start = std::time::Instant::now();
                run();
                start.elapsed()
            };
            (0..9).map(time).min().unwrap()
        };
        let choices = format!("({}0)*0", "999nCr499/1E300+".repeat(500));
        let long = format!("({}0)/1000", "x*y+".repeat(1000));
        let nested = "integral(integral(sin(9x*s*t+y),s,0,9),t,0,9)";
        for function in [
            "x/4+y/3",
            "10sin(sqrt(x^2+y^2))/sqrt(x^2+y^2)",
            "tan(x)+y",
            "4sin(5x)*cos(5y)",
            "integral(sin(t*x),t,0,y)",
            nested,
            &long,
            &choices,
        ] {
            println!("{}", &function[..function.len().min(50)]);
            for count in [1, 4] {
                let plot = plot(&vec![function; count]);
                let sampling = best(&mut || {
                    plot.sampled.take();
                    plot.with_surfaces(|_| ());
                });
                print!("  {count}: sampled in {sampling:.2?}, drawn");
                for (width, height) in [(400, 500), (1200, 700), (1800, 900)] {
                    let mut pixels = vec![[0; 4]; width as usize * height];
                    let drawing = best(&mut || {
                        plot.draw(width, 1.0, |_| [137, 180, 250], &mut pixels);
                    });
                    print!(" {drawing:.2?}");
                }
                let scenery = best(&mut || drop(plot.scenery(1200.0, 700.0)));
                println!(", around it {scenery:.2?}");
            }
        }
    }
}
