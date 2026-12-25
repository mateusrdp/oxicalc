//! Turns a function of x and y into triangles to draw.
//!
//! The function is sampled at the corners of a grid. Between two corners that are far
//! apart, or of which one has no value, bisection finds out where the surface ends, as
//! for curves (D-052). What is above or below the plot is cut off the same way. The
//! triangles of a cell then connect the points around it, whatever they are.

use serde::{Deserialize, Serialize};

use super::window::Span;

/// A function's value at x and y, or `None` where it has none.
pub type Function<'a> = &'a dyn Fn(f64, f64) -> Option<f64>;

/// The part of space a plot shows.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Space {
    pub x: Span,
    pub y: Span,
    pub z: Span,
}

/// −10 to 10 on every axis, as in the plane.
impl Default for Space {
    fn default() -> Self {
        let window = super::window::Window::default();
        Self {
            x: window.x,
            y: window.y,
            z: window.y,
        }
    }
}

impl Space {
    /// Show `factor` times as much on every axis, keeping `anchor` in place. Unchanged if
    /// an axis is at its limit, so the proportions stay.
    pub fn zoomed(self, (x, y, z): (f64, f64, f64), factor: f64) -> Self {
        let zoomed = Self {
            x: self.x.scaled(x, factor),
            y: self.y.scaled(y, factor),
            z: self.z.scaled(z, factor),
        };
        if zoomed.x == self.x || zoomed.y == self.y || zoomed.z == self.z {
            self
        } else {
            zoomed
        }
    }

    /// Where a point is drawn. x and y go from −1 to 1, z from −[`HEIGHT`] to [`HEIGHT`].
    pub fn place(&self, x: f64, y: f64, z: f64) -> Place {
        [
            (self.x.fraction(x) * 2.0 - 1.0) as f32,
            (self.y.fraction(y) * 2.0 - 1.0) as f32,
            self.height(z) as f32,
        ]
    }

    fn height(&self, z: f64) -> f64 {
        ((self.z.fraction(z) * 2.0 - 1.0) * f64::from(HEIGHT)).clamp(-FAR, FAR)
    }
}

pub type Place = [f32; 3];

/// Half the height of the plot. Flatter than a cube, it fills a window better.
pub const HEIGHT: f32 = 0.75;
const TOP: f64 = HEIGHT as f64;

/// Heights are kept within this, so that differences stay finite.
const FAR: f64 = 1e9;
/// Corners further apart than this are checked for a break.
const STEEP: f64 = 0.04;
/// Halvings of the way between two corners. After 20, a pole is far outside of the plot.
const MAX_HALVINGS: usize = 20;
/// The same for where the surface leaves the plot, which only has to look straight.
const CROSSING_HALVINGS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub place: Place,
    /// Perpendicular to the surface, upwards, of length 1.
    pub normal: [f32; 3],
}

/// A surface as triangles between vertices.
#[derive(Debug, Default)]
pub struct Surface {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<[u32; 3]>,
}

impl Surface {
    /// Sample `function` on a grid of `cells` × `cells`. `may_refine` tells whether there
    /// is effort left for looking between the corners; without it, edges are coarser.
    pub fn new(
        function: Function,
        may_refine: &dyn Fn() -> bool,
        space: &Space,
        cells: usize,
    ) -> Self {
        let grid = Grid {
            function,
            may_refine,
            space,
        };
        let samples = Samples::new(&grid, cells);
        let vertices = samples.vertices();
        let triangles = samples.triangles(&vertices);
        Self {
            vertices,
            triangles,
        }
    }
}

/// What is known of the function: its values at the corners, and what lies between them.
struct Samples {
    /// Cells per axis.
    cells: usize,
    /// The corners row by row, from the lowest x and y on.
    corners: Vec<Point>,
    /// Points between the corners, each with the corner whose normal it shares.
    between: Vec<(Point, usize)>,
    /// The edges along x and along y, row by row.
    across: Vec<Edge>,
    along: Vec<Edge>,
}

impl Samples {
    fn new(grid: &Grid, cells: usize) -> Self {
        // All corners come first: a function that limits its work can then run out of it
        // only for the details in between.
        let part = |index: usize| index as f64 / cells as f64;
        let corners: Vec<Point> = places(cells + 1, cells + 1)
            .map(|(column, row)| grid.sample(part(column), part(row)))
            .collect();
        let mut between = Vec::new();
        let mut edges = |columns, rows, distance: usize| -> Vec<Edge> {
            places(columns, rows)
                .map(|(column, row)| {
                    let start = row * (cells + 1) + column;
                    grid.edge(&corners, start, start + distance, &mut between)
                })
                .collect()
        };
        let across = edges(cells, cells + 1, 1);
        let along = edges(cells + 1, cells, cells + 1);
        Self {
            cells,
            corners,
            between,
            across,
            along,
        }
    }

    /// The place of a corner in the list.
    fn corner(&self, column: usize, row: usize) -> usize {
        row * (self.cells + 1) + column
    }

    /// The edges that start at a corner.
    fn across(&self, column: usize, row: usize) -> &Edge {
        &self.across[row * self.cells + column]
    }

    fn along(&self, column: usize, row: usize) -> &Edge {
        &self.along[self.corner(column, row)]
    }

    /// The corners, followed by the points between them.
    fn vertices(&self) -> Vec<Vertex> {
        let corners = self.corners.iter().zip(0..);
        let between = self.between.iter().map(|(point, corner)| (point, *corner));
        corners
            .chain(between)
            .map(|(point, corner)| Vertex {
                place: point.place(),
                normal: self.normal(corner),
            })
            .collect()
    }

    /// The normal at a corner, from the neighbours that the surface connects it with.
    fn normal(&self, corner: usize) -> [f32; 3] {
        let (cells, width) = (self.cells, self.cells + 1);
        let (column, row) = (corner % width, corner / width);
        let is_whole = |edge: &Edge| edge.cut.is_none();
        let left = column > 0 && is_whole(self.across(column - 1, row));
        let right = column < cells && is_whole(self.across(column, row));
        let front = row > 0 && is_whole(self.along(column, row - 1));
        let back = row < cells && is_whole(self.along(column, row));
        let slope = |before: bool, after: bool, distance: usize| {
            let (before, after) = (usize::from(before), usize::from(after));
            let height = |index: usize| self.corners[index].height.unwrap_or(0.0);
            let rise = height(corner + after * distance) - height(corner - before * distance);
            let steps = (before + after).max(1);
            rise / (steps as f64 * 2.0 / cells as f64)
        };
        let (x, y) = (slope(left, right, 1), slope(front, back, width));
        let length = (x * x + y * y + 1.0).sqrt();
        [-x / length, -y / length, 1.0 / length].map(|part| part as f32)
    }

    fn triangles(&self, vertices: &[Vertex]) -> Vec<[u32; 3]> {
        let is_visible = |index: u32| vertices[index as usize].place[2].abs() <= HEIGHT;
        let mut triangles = Vec::with_capacity(2 * self.cells * self.cells);
        let mut outline = Vec::new();
        for (column, row) in places(self.cells, self.cells) {
            self.outline(column, row, &mut outline);
            for piece in outline.split(Option::is_none) {
                let mut points = piece.iter().flatten().copied().filter(|&i| is_visible(i));
                // The points lie around the cell, so their polygon is convex.
                if let (Some(first), Some(mut last)) = (points.next(), points.next()) {
                    for next in points {
                        triangles.push([first, last, next]);
                        last = next;
                    }
                }
            }
        }
        triangles
    }

    /// The vertices around a cell, with `None` where the surface is broken. If it is
    /// anywhere, they start there.
    fn outline(&self, column: usize, row: usize, outline: &mut Vec<Option<u32>>) {
        outline.clear();
        let (right, back) = (column + 1, row + 1);
        for (corner, edge, reversed) in [
            (self.corner(column, row), self.across(column, row), false),
            (self.corner(right, row), self.along(right, row), false),
            (self.corner(right, back), self.across(column, back), true),
            (self.corner(column, back), self.along(column, row), true),
        ] {
            let has_value = self.corners[corner].height.is_some();
            outline.extend(has_value.then_some(Some(corner as u32)));
            edge.walk(reversed, outline);
        }
        if let Some(cut) = outline.iter().position(Option::is_none) {
            outline.rotate_left(cut);
        }
    }
}

/// The columns and rows of a grid, row by row.
fn places(columns: usize, rows: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..rows).flat_map(move |row| (0..columns).map(move |column| (column, row)))
}

/// A place on the grid, as fractions of the plot, and the surface's height there.
#[derive(Debug, Clone, Copy)]
struct Point {
    across: f64,
    along: f64,
    height: Option<f64>,
}

impl Point {
    fn place(&self) -> Place {
        let height = self.height.unwrap_or(0.0);
        [self.across * 2.0 - 1.0, self.along * 2.0 - 1.0, height].map(|part| part as f32)
    }

    fn midpoint(&self, other: &Self) -> (f64, f64) {
        (
            self.across.midpoint(other.across),
            self.along.midpoint(other.along),
        )
    }
}

/// What lies between two neighbouring corners.
#[derive(Debug, Default)]
struct Edge {
    /// Vertices on the way.
    points: Vec<u32>,
    /// How many of them come before the place where the surface is broken.
    cut: Option<usize>,
}

impl Edge {
    /// Append the way along the edge, with `None` for the break.
    fn walk(&self, reversed: bool, outline: &mut Vec<Option<u32>>) {
        let start = outline.len();
        outline.extend(self.points.iter().copied().map(Some));
        if let Some(cut) = self.cut {
            outline.insert(start + cut, None);
        }
        if reversed {
            outline[start..].reverse();
        }
    }
}

struct Grid<'a> {
    function: Function<'a>,
    may_refine: &'a dyn Fn() -> bool,
    space: &'a Space,
}

impl Grid<'_> {
    fn sample(&self, across: f64, along: f64) -> Point {
        let value = (self.function)(self.space.x.at(across), self.space.y.at(along));
        Point {
            across,
            along,
            height: value.map(|z| self.space.height(z)),
        }
    }

    /// Look between the corners `a` and `b`. Points found there are added to `between`, each
    /// with the corner whose normal it shares.
    fn edge(
        &self,
        corners: &[Point],
        a: usize,
        b: usize,
        between: &mut Vec<(Point, usize)>,
    ) -> Edge {
        let (start, end) = (corners[a], corners[b]);
        let mut points = Vec::new();
        let mut add = |point, corner| {
            points.push((corners.len() + between.len()) as u32);
            between.push((point, corner));
        };
        let (last, first) = match (start.height, end.height) {
            (None, None) => (None, None),
            (Some(_), None) => (Some(self.end(start, end)), None),
            (None, Some(_)) => (None, Some(self.end(end, start))),
            (Some(from), Some(to)) => {
                let is_inside = from.abs().max(to.abs()) <= TOP;
                let is_outside = from.max(to) < -TOP || from.min(to) > TOP;
                let change = (to - from).abs();
                if is_outside || (is_inside && change <= STEEP) {
                    return Edge::default();
                }
                match self.find_break(start, end, change) {
                    Some((last, first)) => (Some(last), Some(first)),
                    None => {
                        self.crossings(start, end, |point| add(point, a));
                        return Edge { points, cut: None };
                    }
                }
            }
        };
        if let Some(last) = last {
            self.crossings(start, last, |point| add(point, a));
            add(last, a);
        }
        let mut after = Vec::new();
        if let Some(first) = first {
            after.push(first);
            self.crossings(first, end, |point| after.push(point));
        }
        let count = after.len();
        after.into_iter().for_each(|point| add(point, b));
        let cut = Some(points.len() - count);
        Edge { points, cut }
    }

    /// The last point with a value on the way from `inside` to `outside`, which has none.
    fn end(&self, mut inside: Point, mut outside: Point) -> Point {
        for _ in 0..MAX_HALVINGS {
            if !(self.may_refine)() {
                break;
            }
            let (across, along) = inside.midpoint(&outside);
            let middle = self.sample(across, along);
            if middle.height.is_some() {
                inside = middle;
            } else {
                outside = middle;
            }
        }
        inside
    }

    /// The points on either side of a pole, jump or gap between `a` and `b`. The change of
    /// a continuous function shrinks with the distance; that across a break does not.
    fn find_break(&self, mut a: Point, mut b: Point, change: f64) -> Option<(Point, Point)> {
        if change <= STEEP {
            return None;
        }
        for _ in 0..MAX_HALVINGS {
            if !(self.may_refine)() {
                return None;
            }
            let (across, along) = a.midpoint(&b);
            let middle = self.sample(across, along);
            let (Some(from), Some(value), Some(to)) = (a.height, middle.height, b.height) else {
                return Some((self.end(a, middle), self.end(b, middle)));
            };
            if (value - from).abs() >= (to - value).abs() {
                b = middle;
            } else {
                a = middle;
            }
            if (value - from).abs().max((to - value).abs()) <= change / 2.0 {
                return None;
            }
        }
        Some((a, b))
    }

    /// Where the surface passes the top or the bottom of the plot between two points that
    /// it connects, in this order.
    fn crossings(&self, a: Point, b: Point, mut found: impl FnMut(Point)) {
        let (Some(from), Some(to)) = (a.height, b.height) else {
            return;
        };
        let limits = if from < to { [-TOP, TOP] } else { [TOP, -TOP] };
        for limit in limits {
            if (from < limit) != (to < limit) && from != limit && to != limit {
                found(self.crossing(a, b, limit));
            }
        }
    }

    fn crossing(&self, mut a: Point, mut b: Point, limit: f64) -> Point {
        let is_below = |point: &Point| point.height.is_some_and(|height| height < limit);
        let starts_below = is_below(&a);
        for _ in 0..CROSSING_HALVINGS {
            if !(self.may_refine)() {
                break;
            }
            let (across, along) = a.midpoint(&b);
            let middle = self.sample(across, along);
            if middle.height.is_none() {
                break;
            }
            if is_below(&middle) == starts_below {
                a = middle;
            } else {
                b = middle;
            }
        }
        let height = |point: &Point| point.height.unwrap_or(limit);
        let part = (limit - height(&a)) / (height(&b) - height(&a));
        let part = if part.is_finite() { part } else { 0.5 };
        Point {
            across: a.across + (b.across - a.across) * part,
            along: a.along + (b.along - a.along) * part,
            height: Some(limit),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    const CELLS: usize = 64;

    /// The surface of `function` in the standard space.
    fn surface(function: impl Fn(f64, f64) -> f64) -> Surface {
        let value = |x: f64, y: f64| Some(function(x, y)).filter(|z| z.is_finite());
        Surface::new(&value, &|| true, &Space::default(), CELLS)
    }

    fn triangles(surface: &Surface) -> impl Iterator<Item = [Vertex; 3]> {
        let vertex = |index: u32| surface.vertices[index as usize];
        surface.triangles.iter().map(move |t| t.map(vertex))
    }

    /// How much of the ground the surface covers, in units of the axes. The whole ground
    /// has 400.
    fn covered(surface: &Surface) -> f64 {
        triangles(surface)
            .map(|corners| {
                let [a, b, c] = corners.map(|vertex| vertex.place.map(f64::from));
                let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
                // Always the same way round, so nothing is counted twice.
                assert!(area > -1e-9, "{corners:?}");
                area / 2.0 * 100.0
            })
            .sum()
    }

    #[track_caller]
    fn assert_near(got: f64, want: f64, tolerance: f64) {
        assert!((got - want).abs() <= tolerance, "got {got}, want {want}");
    }

    /// Every corner of every triangle is on the function and in the plot.
    #[track_caller]
    fn assert_on(surface: &Surface, function: impl Fn(f64, f64) -> f64, tolerance: f64) {
        for vertex in triangles(surface).flatten() {
            let [x, y, z] = vertex.place.map(f64::from);
            assert!(z.abs() <= TOP, "{vertex:?}");
            let want = function(x * 10.0, y * 10.0);
            assert_near(z / TOP * 10.0, want, tolerance);
        }
    }

    #[test]
    fn a_plane_covers_everything() {
        let plane = |x: f64, y: f64| x / 4.0 - y / 2.0 + 1.0;
        let surface = surface(plane);
        assert_near(covered(&surface), 400.0, 1e-3);
        assert_eq!(surface.triangles.len(), 2 * CELLS * CELLS);
        assert_on(&surface, plane, 1e-5);
    }

    /// z = x rises by 0.75 per unit: the normal is (−0.6, 0, 0.8).
    #[test]
    fn normals_are_perpendicular() {
        for vertex in surface(|x, _| x).vertices {
            for (got, want) in vertex.normal.into_iter().zip([-0.6, 0.0, 0.8]) {
                assert_near(f64::from(got), want, 1e-6);
            }
        }
        // A dome of radius 8: at x = 3, y = 4 it falls by (3, 4) / √39 per unit.
        let dome = surface(|x, y| (64.0 - x * x - y * y).sqrt());
        let slope = |part: f64| part / 39_f64.sqrt() * TOP;
        let nearest = triangles(&dome).flatten().min_by(|a, b| {
            let distance = |v: &Vertex| (v.place[0] - 0.3).hypot(v.place[1] - 0.4);
            distance(a).total_cmp(&distance(b))
        });
        let [x, y, z] = nearest.unwrap().normal.map(f64::from);
        assert_near(x / z, slope(3.0), 0.03);
        assert_near(y / z, slope(4.0), 0.03);
    }

    /// Where the function has no value, the surface ends at the edge of its domain.
    #[test]
    fn surfaces_reach_the_edge_of_the_domain() {
        let dome = surface(|x, y| (49.0 - x * x - y * y).sqrt());
        assert_near(covered(&dome), 49.0 * PI, 0.3);
        // Rounding can move a corner just beyond the edge.
        assert_on(&dome, |x, y| (49.0 - x * x - y * y).max(0.0).sqrt(), 1e-2);
        // Half of the ground, up to the diagonal.
        assert_near(covered(&surface(|x, y| (x + y).sqrt())), 200.0, 0.01);
    }

    /// Above and below, the surface ends where it leaves the plot.
    #[test]
    fn surfaces_are_cut_off_at_the_top_and_bottom() {
        let bowl = |x: f64, y: f64| x * x + y * y;
        assert_near(covered(&surface(bowl)), 10.0 * PI, 0.2);
        // Steeper than a cell: from −10 to 10 within 0.2 of x.
        let wall = |x: f64, y: f64| 100.0 * x + y + 15.0;
        assert_near(covered(&surface(wall)), 0.2 * 20.0, 0.02);
        assert_on(&surface(wall), wall, 0.02);
        assert!(surface(|_, _| 11.0).triangles.is_empty());
        assert_near(covered(&surface(|_, _| 10.0)), 400.0, 1e-3);
    }

    #[test]
    fn surfaces_break_at_poles() {
        // |1/x| is at most 10 where |x| is at least 0.1.
        let pole = surface(|x, _| 1.0 / x);
        assert_near(covered(&pole), 20.0 * 19.8, 0.1);
        for corners in triangles(&pole) {
            let is_left = corners.map(|vertex| vertex.place[0] < 0.0);
            assert!(is_left == [true; 3] || is_left == [false; 3], "{corners:?}");
        }
        // The same between two corners of the grid, and along a diagonal.
        for (function, want) in [
            ((|x, _| 1.0 / (x - 0.4)) as fn(f64, f64) -> f64, 20.0 * 19.8),
            (|x, y| 1.0 / (x + y), 400.0 - 20.0 * 0.2),
            // The chimney over the origin has a radius of √0.4.
            (|x, y| 4.0 / (x * x + y * y), 400.0 - 0.4 * PI),
        ] {
            assert_near(covered(&surface(function)), want, 0.1);
        }
    }

    #[test]
    fn jumps_are_not_joined() {
        let steps = surface(|x, y| x.floor() + (y / 5.0 + 0.1).floor());
        for corners in triangles(&steps) {
            let [a, b, c] = corners.map(|vertex| vertex.place[2]);
            assert!(a == b && b == c, "{corners:?}");
        }
        // It still covers what is not beyond the top or the bottom: x + y/5 in full steps
        // from −13 to 10. Below −10 are 8 + 6 + 4 + … units, which the grid cannot show
        // exactly at the places where two jumps meet.
        assert!(covered(&steps) > 350.0, "{}", covered(&steps));
    }

    #[test]
    fn a_hole_or_a_line_without_a_value_cannot_be_seen() {
        let ripple = |x: f64, y: f64| x.hypot(y).sin() / x.hypot(y);
        assert!(ripple(0.0, 0.0).is_nan());
        assert_near(covered(&surface(ripple)), 400.0, 1e-3);
        // 0/0 on a diagonal through the corners of the grid.
        let sum = |x: f64, y: f64| (x * x - y * y) / (x - y) / 2.0;
        assert_near(covered(&surface(sum)), 400.0, 1e-3);
    }

    #[test]
    fn steep_but_continuous_surfaces_stay_whole() {
        for function in [
            (|x, _| 5.0 * (1e4 * x).atan()) as fn(f64, f64) -> f64,
            |x, y| 9.0 * (3.0 * x).sin() * (3.0 * y).cos(),
            |x, y| x.abs() - y.abs(),
        ] {
            assert_near(covered(&surface(function)), 400.0, 1e-3);
        }
    }

    /// Without effort for a closer look, there is a coarser surface instead of none.
    #[test]
    fn surfaces_need_no_refinement() {
        let calls = std::cell::Cell::new(0);
        let bowl = |x: f64, y: f64| {
            calls.set(calls.get() + 1);
            Some(x * x + y * y)
        };
        let surface = Surface::new(&bowl, &|| false, &Space::default(), CELLS);
        assert_eq!(calls.get(), (CELLS + 1) * (CELLS + 1));
        assert_near(covered(&surface), 10.0 * PI, 0.5);
        let dome = |x: f64, y: f64| Some((49.0 - x * x - y * y).sqrt()).filter(|z| z.is_finite());
        let surface = Surface::new(&dome, &|| false, &Space::default(), CELLS);
        assert!((140.0..49.0 * PI).contains(&covered(&surface)));
    }

    #[test]
    fn values_beyond_all_bounds_do_no_harm() {
        let narrow = Space {
            z: Span::new(-1e-90, 1e-90).unwrap(),
            ..Space::default()
        };
        for function in [
            (|x, y| 1e300 * x * y) as fn(f64, f64) -> f64,
            |x, y| (1.0 / (x * y)).exp(),
            |x, y| (1.0 / (x - y)).sin(),
        ] {
            let value = |x: f64, y: f64| Some(function(x, y)).filter(|z| z.is_finite());
            for space in [Space::default(), narrow] {
                let surface = Surface::new(&value, &|| true, &space, CELLS);
                for vertex in triangles(&surface).flatten() {
                    let parts = vertex.place.into_iter().chain(vertex.normal);
                    assert!(parts.into_iter().all(f32::is_finite), "{vertex:?}");
                }
            }
        }
    }

    #[test]
    fn zooming_keeps_the_anchor_and_the_proportions() {
        // By hand: 4 + (−10 − 4)/2 = −3 and 4 + (10 − 4)/2 = 7.
        let space = Space::default().zoomed((4.0, 0.0, -10.0), 0.5);
        assert_eq!((space.x.min(), space.x.max()), (-3.0, 7.0));
        assert_eq!((space.y.min(), space.y.max()), (-5.0, 5.0));
        assert_eq!((space.z.min(), space.z.max()), (-10.0, 0.0));
        let mut deep = space;
        for _ in 0..1000 {
            deep = deep.zoomed((1.0, 1.0, 1.0), 0.5);
        }
        assert!((deep.x.width() / deep.z.width() - 1.0).abs() < 1e-5);
    }
}
