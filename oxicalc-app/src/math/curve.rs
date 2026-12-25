//! Turns a function into lines to draw.
//!
//! There is one sample per pixel column, or fewer if the function takes long. Where two neighbours are far apart, or
//! only one of them is defined, bisection finds out what happens in between:
//! see D-052.

use super::window::Window;

/// A function's value, or `None` where it has none.
pub type Function<'a> = &'a dyn Fn(f64) -> Option<f64>;

/// A place in the plot, in pixels from its top left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Neighbours further apart than this many pixels are checked for a break.
const STEEP: f64 = 2.0;
/// Halvings of a pixel column. After 40 a pole is far outside any window.
const MAX_HALVINGS: usize = 40;
/// How far lines run on past the top and bottom, to hide the stroke's end.
const MARGIN: f64 = 4.0;
/// Values are kept within this many pixels, so that differences stay finite.
const FAR: f64 = 1e9;
/// Points are left out while the line stays this close to them, in pixels. It
/// makes drawing several times faster (D-050) and cannot be seen.
const TOLERANCE: f64 = 0.1;

/// A function, and how closely it may be looked at.
pub struct Subject<'a> {
    pub value: Function<'a>,
    /// Samples across the whole plot. More than one per pixel would not be seen.
    pub columns: usize,
    /// Whether there is effort left for looking between them.
    pub may_refine: &'a dyn Fn() -> bool,
}

/// The lines that show a function in `window` on a plot of `width` × `height` pixels.
/// Each has at least two points, and none leaves the plot by more than a few
/// pixels.
pub fn lines(subject: &Subject, window: &Window, width: f64, height: f64) -> Vec<Vec<Point>> {
    let plot = Plot {
        subject,
        window,
        width,
        height,
    };
    let columns = subject.columns;
    // All columns come first: a function that limits its work can then run out of it only
    // for the details in between.
    let samples: Vec<Sample> = (0..=columns)
        .map(|column| plot.sample(column as f64 * width / columns as f64))
        .collect();
    let mut pen = Pen::new(height);
    for pair in samples.windows(2) {
        plot.connect(&mut pen, pair[0], pair[1]);
    }
    pen.finish()
}

/// The outlines of the area between a function and the x axis from one x to another.
pub fn area(
    subject: &Subject,
    window: &Window,
    (width, height): (f64, f64),
    from: f64,
    to: f64,
) -> Vec<Vec<Point>> {
    let plot = Plot {
        subject,
        window,
        width,
        height,
    };
    let edge = |x: f64| (window.x.fraction(x) * width).clamp(0.0, width);
    let (left, right) = (edge(from.min(to)), edge(from.max(to)));
    let inside = |y: f64| y.clamp(-MARGIN, height + MARGIN);
    let axis = inside(window.down(0.0) * height);
    let distance = width / subject.columns as f64;
    let first = (left / distance).floor() as usize + 1;
    let columns = (first..(right / distance).ceil() as usize).map(|i| i as f64 * distance);
    let samples: Vec<Sample> = std::iter::once(left)
        .chain(columns)
        .chain([right])
        .map(|x| plot.sample(x))
        .collect();
    samples
        .split(|sample| sample.y.is_none())
        .filter(|samples| samples.len() > 1)
        .map(|samples| {
            let points = samples.iter().filter_map(|sample| {
                let y = inside(sample.y?);
                Some(Point { x: sample.x, y })
            });
            let line = simplify(&points.collect::<Vec<_>>());
            let ground = |sample: &Sample| Point {
                x: sample.x,
                y: axis,
            };
            let mut outline = vec![ground(&samples[0])];
            outline.extend(line);
            outline.push(ground(&samples[samples.len() - 1]));
            outline
        })
        .collect()
}

/// A sampled column. `y` is `None` where the function is undefined.
#[derive(Debug, Clone, Copy)]
struct Sample {
    x: f64,
    y: Option<f64>,
}

struct Plot<'a> {
    subject: &'a Subject<'a>,
    window: &'a Window,
    width: f64,
    height: f64,
}

impl Plot<'_> {
    fn sample(&self, x: f64) -> Sample {
        let y = (self.subject.value)(self.window.x.at(x / self.width))
            .map(|value| (self.window.down(value) * self.height).clamp(-FAR, FAR));
        Sample { x, y }
    }

    fn connect(&self, pen: &mut Pen, a: Sample, b: Sample) {
        match (a.y, b.y) {
            (None, None) => {}
            (Some(_), None) => {
                pen.line(a, self.edge(a, b));
                pen.lift();
            }
            (None, Some(_)) => pen.line(self.edge(b, a), b),
            (Some(from), Some(to)) => match self.find_break(a, b, from, to) {
                Some((left, right)) => {
                    pen.line(a, left);
                    pen.lift();
                    pen.line(right, b);
                }
                None => pen.line(a, b),
            },
        }
    }

    /// The last defined point on the way from `inside` to the undefined
    /// `outside`.
    fn edge(&self, mut inside: Sample, mut outside: Sample) -> Sample {
        for _ in 0..MAX_HALVINGS {
            if !(self.subject.may_refine)() {
                break;
            }
            let middle = self.sample(inside.x.midpoint(outside.x));
            if middle.y.is_some() {
                inside = middle;
            } else {
                outside = middle;
            }
        }
        inside
    }

    /// The points on either side of a pole, jump or gap between `a` and `b`.
    fn find_break(
        &self,
        mut a: Sample,
        mut b: Sample,
        mut from: f64,
        mut to: f64,
    ) -> Option<(Sample, Sample)> {
        let off_screen = from.max(to) < 0.0 || from.min(to) > self.height;
        let change = (to - from).abs();
        if change <= STEEP || off_screen {
            return None;
        }
        // The change of a continuous function shrinks with the interval.
        for _ in 0..MAX_HALVINGS {
            if !(self.subject.may_refine)() {
                return None;
            }
            let middle = self.sample(a.x.midpoint(b.x));
            let Some(value) = middle.y else {
                return Some((self.edge(a, middle), self.edge(b, middle)));
            };
            if (value - from).abs() >= (to - value).abs() {
                (b, to) = (middle, value);
            } else {
                (a, from) = (middle, value);
            }
            if (to - from).abs() <= change / 2.0 {
                return None;
            }
        }
        Some((a, b))
    }
}

/// Collects lines, cut off above and below the plot.
struct Pen {
    top: f64,
    bottom: f64,
    lines: Vec<Vec<Point>>,
    line: Vec<Point>,
}

impl Pen {
    fn new(height: f64) -> Self {
        Self {
            top: -MARGIN,
            bottom: height + MARGIN,
            lines: Vec::new(),
            line: Vec::new(),
        }
    }

    /// Draw from `a` to `b`, continuing the current line if it ends at `a`.
    fn line(&mut self, a: Sample, b: Sample) {
        let (Some(from), Some(to)) = (a.y, b.y) else {
            return;
        };
        let inside = |y: f64| (self.top..=self.bottom).contains(&y);
        if from.max(to) < self.top || from.min(to) > self.bottom {
            return self.lift();
        }
        // The point where the segment crosses the limit that `y` is beyond.
        let cut = |x: f64, y: f64| {
            let limit = y.clamp(self.top, self.bottom);
            if limit == y {
                return Point { x, y };
            }
            let part = (limit - from) / (to - from);
            Point {
                x: a.x + (b.x - a.x) * part,
                y: limit,
            }
        };
        let (start, end) = (cut(a.x, from), cut(b.x, to));
        let leaves = !inside(to);
        if self.line.is_empty() {
            self.line.push(start);
        }
        self.line.push(end);
        if leaves {
            self.lift();
        }
    }

    fn lift(&mut self) {
        if self.line.len() > 1 {
            self.lines.push(simplify(&self.line));
        }
        self.line.clear();
    }

    fn finish(mut self) -> Vec<Vec<Point>> {
        self.lift();
        self.lines
    }
}

/// Leave out points that the line passes within [`TOLERANCE`]. The slopes that
/// do so for every point left out since `anchor` form a narrowing range; a
/// point outside of it starts a new segment.
fn simplify(points: &[Point]) -> Vec<Point> {
    let mut kept = vec![points[0]];
    let mut anchor = points[0];
    let mut slopes = (f64::NEG_INFINITY, f64::INFINITY);
    for pair in points.windows(2) {
        let (last, next) = (pair[0], pair[1]);
        let slope = (next.y - anchor.y) / (next.x - anchor.x);
        // Also true for NaN, the slope between two equal points.
        if !(slopes.0..=slopes.1).contains(&slope) {
            kept.push(last);
            anchor = last;
            slopes = (f64::NEG_INFINITY, f64::INFINITY);
        }
        let (dx, dy) = (next.x - anchor.x, next.y - anchor.y);
        slopes.0 = slopes.0.max((dy - TOLERANCE) / dx);
        slopes.1 = slopes.1.min((dy + TOLERANCE) / dx);
    }
    kept.push(points[points.len() - 1]);
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::window::Span;
    use oxicalc_core::{AngleUnit, Effort, FloatDomain, Scope, Settings, parse};

    const SIZE: f64 = 400.0;

    /// One sample per pixel, and as many between them as it takes.
    fn subject<'a>(value: Function<'a>) -> Subject<'a> {
        Subject {
            value,
            columns: SIZE as usize,
            may_refine: &|| true,
        }
    }

    /// Draw `text` in the standard window on 400×400 pixels, 20 per unit.
    fn lines(text: &str) -> Vec<Vec<Point>> {
        lines_in(text, &Window::default())
    }

    fn lines_in(text: &str, window: &Window) -> Vec<Vec<Point>> {
        let expr = parse::<FloatDomain>(text, Settings::default().max_depth).unwrap();
        let f = |x: f64| {
            expr.eval::<FloatDomain>(&Scope {
                angle: AngleUnit::Rad,
                variables: &|_| Some(x),
                effort: &Effort::default(),
            })
            .ok()
            .filter(|y| y.is_finite())
        };
        super::lines(&subject(&f), window, SIZE, SIZE)
    }

    /// The height at which the line passes pixel column `x`.
    fn height_at(line: &[Point], x: f64) -> f64 {
        let part = line.windows(2).find(|p| p[0].x <= x && x <= p[1].x);
        let [a, b] = part.unwrap() else {
            unreachable!()
        };
        a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x)
    }

    /// First and last point of every line, in the window's units.
    fn ends(text: &str) -> Vec<[(f64, f64); 2]> {
        let unit = |p: &Point| (p.x / 20.0 - 10.0, 10.0 - p.y / 20.0);
        lines(text)
            .iter()
            .map(|line| [unit(&line[0]), unit(&line[line.len() - 1])])
            .collect()
    }

    #[track_caller]
    fn assert_near(got: f64, want: f64, tolerance: f64) {
        assert!((got - want).abs() <= tolerance, "got {got}, want {want}");
    }

    /// y = 4·sin(x)·e^(−x/10), computed with mpmath at 30 digits.
    #[test]
    fn a_smooth_curve_passes_through_its_values() {
        let lines = lines("4sin(x)*e^(-x/10)");
        assert_eq!(lines.len(), 1);
        for (column, want) in [
            (0.0, 81.6957839977),
            (57.0, 324.657953222),
            (123.0, 123.506558454),
            (311.0, 230.735363052),
            (400.0, 216.010734581),
        ] {
            assert_near(height_at(&lines[0], column), want, TOLERANCE);
        }
        assert!(lines[0].len() < 240, "{} points", lines[0].len());
    }

    #[test]
    fn a_straight_line_needs_two_points() {
        let corner = |x, y| Point { x, y };
        assert_eq!(
            lines("x"),
            [[corner(0.0, SIZE), corner(SIZE, 0.0)]],
            "y points up"
        );
        assert_eq!(lines("3"), [[corner(0.0, 140.0), corner(SIZE, 140.0)]]);
        assert!(lines("30").is_empty(), "off screen");
    }

    /// tan has poles at odd multiples of π/2; six of them are within ±10.
    #[test]
    fn lines_break_at_poles_and_run_off_the_plot() {
        let ends = ends("tan(x)");
        assert_eq!(ends.len(), 7);
        for (index, pair) in ends.windows(2).enumerate() {
            let pole = (2.0 * index as f64 - 5.0) * std::f64::consts::FRAC_PI_2;
            let ([_, left], [right, _]) = (pair[0], pair[1]);
            // The lines are cut 4 pixels outside the plot, at ±10.2, which tan
            // reaches acot(10.2) = 0.0977 from its pole.
            assert_near(left.0, pole - 0.0977, 0.01);
            assert_near(right.0, pole + 0.0977, 0.01);
            assert!(left.1 > 10.0 && right.1 < -10.0, "{left:?} {right:?}");
        }
    }

    #[test]
    fn a_pole_on_a_sample_breaks_the_line_too() {
        for (text, left, right) in [("1/x", -1.0, 1.0), ("1/x^2", 1.0_f64, 1.0_f64)] {
            let ends = ends(text);
            assert_eq!(ends.len(), 2, "{text}");
            assert!(ends[0][1].1 * left > 10.0, "{text}: {ends:?}");
            assert!(ends[1][0].1 * right > 10.0, "{text}: {ends:?}");
        }
    }

    #[test]
    fn jumps_are_not_joined() {
        // One step from each integer to the next. At x = 10, the right edge,
        // there is only the start of another one.
        for (index, [from, to]) in ends("int(x)").iter().take(20).enumerate() {
            let floor = index as f64 - 10.0;
            assert_near(from.0, floor, 1e-9);
            assert_near(to.0, floor + 1.0, 1e-9);
            assert_near(from.1, floor, 1e-9);
            assert_near(to.1, floor, 1e-9);
        }
    }

    #[test]
    fn lines_reach_the_edge_of_the_domain() {
        // √(x−1/3) starts on the axis at x = 1/3, between two samples.
        let ends_of_root = ends("sqrt(x-1/3)");
        assert_eq!(ends_of_root.len(), 1);
        assert_near(ends_of_root[0][0].0, 1.0 / 3.0, 1e-9);
        assert_near(ends_of_root[0][0].1, 0.0, 1e-4);
        // ln falls without limit towards x = 0.
        let ends_of_ln = ends("ln(x)");
        assert_near(ends_of_ln[0][0].0, 0.0, 0.05);
        assert!(ends_of_ln[0][0].1 < -10.0);
        // √(x²−4) is undefined between −2 and 2.
        let ends_of_gap = ends("sqrt(x^2-4)");
        assert_eq!(ends_of_gap.len(), 2);
        assert_near(ends_of_gap[0][1].0, -2.0, 1e-9);
        assert_near(ends_of_gap[1][0].0, 2.0, 1e-9);
    }

    #[test]
    fn a_hole_leaves_no_visible_gap() {
        let ends = ends("sin(x)/x");
        assert_eq!(ends.len(), 2, "undefined at exactly 0");
        assert_near(ends[0][1].0, 0.0, 1e-9);
        assert_near(ends[1][0].0, 0.0, 1e-9);
        assert_near(ends[1][0].1, 1.0, 1e-9);
    }

    #[test]
    fn steep_but_continuous_lines_stay_whole() {
        for text in [
            "1000x",
            "5atan(1000000x)",
            "nthroot(3,x)",
            "x^3",
            "9sin(8x)",
        ] {
            let pieces = lines(text);
            let off_screen = |p: &Point| p.y < 0.0 || p.y > SIZE;
            for pair in pieces.windows(2) {
                let (end, start) = (pair[0][pair[0].len() - 1], pair[1][0]);
                assert!(off_screen(&end) && off_screen(&start), "{text}");
            }
            assert!(!pieces.is_empty(), "{text}");
        }
    }

    /// The area that is shaded, by the shoelace formula, in the window's units.
    fn area_of(text: &str, from: f64, to: f64) -> f64 {
        let expr = parse::<FloatDomain>(text, Settings::default().max_depth).unwrap();
        let f = |x: f64| {
            let scope = Scope {
                angle: AngleUnit::Rad,
                variables: &|_| Some(x),
                effort: &Effort::default(),
            };
            let value = expr.eval::<FloatDomain>(&scope).ok();
            value.filter(|y| y.is_finite())
        };
        let outlines = super::area(&subject(&f), &Window::default(), (SIZE, SIZE), from, to);
        let area = |outline: &Vec<Point>| {
            let next = outline.iter().cycle().skip(1);
            let sum: f64 = outline
                .iter()
                .zip(next)
                .map(|(a, b)| a.x * b.y - b.x * a.y)
                .sum();
            sum / 2.0 / 400.0
        };
        outlines.iter().map(area).sum()
    }

    /// 400 square pixels are one unit. What is below the axis counts negative.
    #[test]
    fn the_shaded_area_is_the_integral() {
        assert_near(area_of("x", 0.0, 4.0), 8.0, 0.02);
        assert_near(area_of("x", 4.0, 0.0), 8.0, 0.02);
        assert_near(area_of("sin(x)", 0.0, std::f64::consts::PI), 2.0, 0.03);
        assert_near(area_of("-2", 1.0, 3.5), -5.0, 0.02);
        // Without a value there is nothing to shade, and nothing beyond the window.
        assert_near(area_of("sqrt(x)", -4.0, 4.0), 16.0 / 3.0, 0.05);
        assert_near(area_of("1", 8.0, 50.0), 2.0, 0.02);
        assert_eq!(area_of("1", 20.0, 50.0), 0.0);
    }

    #[test]
    fn lines_stay_near_the_plot() {
        let narrow = Window {
            x: Span::new(-1e-6, 1e-6).unwrap(),
            y: Span::new(-1e-6, 1e-6).unwrap(),
        };
        for text in ["1E300*x", "1/x", "tan(x)", "e^(1/x)", "x!", "sin(1/x)"] {
            for window in [Window::default(), narrow] {
                for point in lines_in(text, &window).iter().flatten() {
                    assert!((0.0..=SIZE).contains(&point.x), "{text} {point:?}");
                    assert!((-MARGIN..=SIZE + MARGIN).contains(&point.y), "{text}");
                }
            }
        }
    }
}
