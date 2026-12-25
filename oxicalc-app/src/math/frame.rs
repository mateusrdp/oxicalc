//! The box around a 3D plot: its far sides with grid lines, and the numbers at its edges.

use super::camera::View;
use super::surface::{HEIGHT, Place, Space};
use super::window::{Span, nth, round_step};

/// Pixels between an edge and what is written next to it.
const GAP: f32 = 5.0;
/// An edge that looks shorter than this gets no numbers.
const SHORTEST: f32 = 24.0;

/// How large text is and how close grid lines are, in pixels.
#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub grid: f64,
    pub label_width: f64,
    pub label_height: f64,
}

/// A text and the place of its centre, in pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub x: f32,
    pub y: f32,
    pub text: String,
}

#[derive(Debug, Default)]
pub struct Frame {
    /// Lines on the far sides, from one end to the other.
    pub lines: Vec<[(f32, f32); 2]>,
    pub numbers: Vec<Label>,
    /// The names of the axes.
    pub names: Vec<Label>,
}

const EXTENT: Place = [1.0, 1.0, HEIGHT];

impl Frame {
    pub fn new(
        space: &Space,
        view: &View,
        metrics: Metrics,
        format: &dyn Fn(f64) -> String,
    ) -> Self {
        let mut frame = Self::default();
        let spans = [space.x, space.y, space.z];
        for (axis, (span, name)) in spans.into_iter().zip(["x", "y", "z"]).enumerate() {
            // From the true length, so that the lines stay when the plot is turned.
            let length = f64::from(2.0 * EXTENT[axis] * view.scale());
            let step = round_step(span.width() * metrics.grid / length);
            let ticks: Vec<(i64, f64)> = span
                .multiples(step)
                .map(|index| (index, nth(0.0, step, index)))
                .collect();
            let place = |value: f64| (span.fraction(value) * 2.0 - 1.0) as f32 * EXTENT[axis];
            let ends = [span.min(), span.max()];
            for value in ticks.iter().map(|tick| tick.1).chain(ends) {
                frame.add_lines(view, axis, place(value));
            }
            let edge = Edge::new(view, axis);
            if edge.length < SHORTEST {
                continue;
            }
            let texts: Vec<(i64, f32, String)> = ticks
                .iter()
                .map(|&(index, value)| (index, place(value), format(value)))
                .collect();
            let widest = texts.iter().map(|(.., text)| text.chars().count()).max();
            let size = (
                (widest.unwrap_or(0) as f64 * metrics.label_width) as f32,
                metrics.label_height as f32,
            );
            let every = edge.numbers_apart(size, tick_distance(span, step) * edge.length);
            for (index, place, text) in texts {
                let (x, y) = edge.beside(view, place, size, GAP);
                let number = Label { x, y, text };
                // Two axes can have their ends at the same corner.
                if index % every == 0 && frame.has_room_for(&number, metrics) {
                    frame.numbers.push(number);
                }
            }
            let (x, y) = if axis == 2 {
                // On top, for there is no room next to the numbers in a narrow plot.
                edge.beyond(view, metrics.label_height as f32 / 2.0 + GAP)
            } else {
                // Beyond the numbers, in the middle.
                let own = (metrics.label_width as f32, metrics.label_height as f32);
                edge.beside(view, 0.0, own, 2.0 * GAP + edge.reach(size) * 2.0)
            };
            let text = name.into();
            frame.names.push(Label { x, y, text });
        }
        frame
    }

    /// Whether a number would be clear of those that are already there.
    fn has_room_for(&self, number: &Label, metrics: Metrics) -> bool {
        let width =
            |label: &Label| (label.text.chars().count() as f64 * metrics.label_width) as f32;
        self.numbers.iter().all(|other| {
            let beside = (width(number) + width(other)) / 2.0 + GAP;
            let above = metrics.label_height as f32;
            (number.x - other.x).abs() >= beside || (number.y - other.y).abs() >= above
        })
    }

    /// The lines at `value` of `axis` on the two far sides that it runs along.
    fn add_lines(&mut self, view: &View, axis: usize, value: f32) {
        let [first, second] = others(axis);
        for (side, along) in [(first, second), (second, first)] {
            let end = |end: f32| {
                let mut place = [0.0; 3];
                place[axis] = value;
                place[side] = -view.near_side(side) * EXTENT[side];
                place[along] = end * EXTENT[along];
                let [x, y, _] = view.project(place);
                (x, y)
            };
            self.lines.push([end(-1.0), end(1.0)]);
        }
    }
}

fn others(axis: usize) -> [usize; 2] {
    [(axis + 1) % 3, (axis + 2) % 3]
}

fn tick_distance(span: Span, step: f64) -> f32 {
    (step / span.width()) as f32
}

/// The edge of the box that has the numbers of an axis.
struct Edge {
    axis: usize,
    /// Its place on the other axes.
    corner: Place,
    /// Its length on the screen, and the direction away from the box there.
    length: f32,
    outwards: (f32, f32),
}

impl Edge {
    /// Of the two edges on the outline of the box, the lower one, and the left one for z.
    fn new(view: &View, axis: usize) -> Self {
        let [first, second] = others(axis);
        let corner = |side: f32| {
            let mut corner = [0.0; 3];
            corner[first] = side * view.near_side(first) * EXTENT[first];
            corner[second] = -side * view.near_side(second) * EXTENT[second];
            corner
        };
        let rank = |corner: Place| {
            let [x, y, _] = view.project(corner);
            if axis == 2 { -x } else { y }
        };
        let (one, other) = (corner(1.0), corner(-1.0));
        let corner = if rank(one) >= rank(other) { one } else { other };
        let end = |end: f32| {
            let mut place = corner;
            place[axis] = end * EXTENT[axis];
            view.project(place)
        };
        let ([x0, y0, _], [x1, y1, _]) = (end(-1.0), end(1.0));
        let length = (x1 - x0).hypot(y1 - y0);
        let (right, down) = ((y0 - y1) / length, (x1 - x0) / length);
        let ([x, y, _], [centre_x, centre_y, _]) = (view.project(corner), view.project([0.0; 3]));
        let away = (x - centre_x) * right + (y - centre_y) * down;
        let outwards = if away < 0.0 {
            (-right, -down)
        } else {
            (right, down)
        };
        Self {
            axis,
            corner,
            length,
            outwards,
        }
    }

    /// How far a text of this size extends from its centre towards the edge.
    fn reach(&self, (width, height): (f32, f32)) -> f32 {
        (self.outwards.0.abs() * width + self.outwards.1.abs() * height) / 2.0
    }

    /// The centre of a text that is `gap` away from the edge at `place`.
    fn beside(&self, view: &View, place: f32, size: (f32, f32), gap: f32) -> (f32, f32) {
        let mut point = self.corner;
        point[self.axis] = place;
        let [x, y, _] = view.project(point);
        let distance = gap + self.reach(size);
        (
            x + self.outwards.0 * distance,
            y + self.outwards.1 * distance,
        )
    }

    /// A place `gap` further than the greatest value.
    fn beyond(&self, view: &View, gap: f32) -> (f32, f32) {
        let mut point = self.corner;
        point[self.axis] = EXTENT[self.axis] + gap / view.scale();
        let [x, y, _] = view.project(point);
        (x, y)
    }

    /// Every how many ticks there is room for a number, with ticks `distance` apart.
    fn numbers_apart(&self, (width, height): (f32, f32), distance: f32) -> i64 {
        // The edge runs across the direction outwards. Texts must be clear of each other
        // either side by side or one above the other.
        let beside = (width + GAP) / (distance * self.outwards.1.abs());
        let above = height / (distance * self.outwards.0.abs());
        beside.min(above).ceil().max(1.0) as i64
    }
}

#[cfg(test)]
mod tests {
    use super::super::camera::Camera;
    use super::*;

    const METRICS: Metrics = Metrics {
        grid: 48.0,
        label_width: 7.0,
        label_height: 14.0,
    };

    fn frame(space: &Space, turn: f64, tilt: f64) -> Frame {
        frame_in((400.0, 400.0), space, turn, tilt)
    }

    fn frame_in(size: (f64, f64), space: &Space, turn: f64, tilt: f64) -> Frame {
        let view = Camera { turn, tilt }.view(size.0, size.1, 1.0);
        Frame::new(space, &view, METRICS, &|value| value.to_string())
    }

    fn texts(labels: &[Label]) -> Vec<&str> {
        labels.iter().map(|label| label.text.as_str()).collect()
    }

    /// From above, x runs along the lower edge, y along the left one, and z cannot be seen.
    #[test]
    fn from_above_it_is_a_map() {
        let frame = frame(&Space::default(), 0.0, 90.0);
        assert_eq!(texts(&frame.names), ["x", "y"]);
        // (200 − 40) / √(2 + 0.75²) are 100 pixels per unit, so lines are 5 apart and the
        // edges at 200 ± 100.
        let (across, along) = frame.numbers.split_at(5);
        assert_eq!(texts(across), ["-10", "-5", "0", "5", "10"]);
        assert!(across.is_sorted_by(|a, b| a.x < b.x));
        assert!(across.iter().all(|label| label.y > 300.0));
        assert_eq!(texts(along).last(), Some(&"10"));
        assert!(along.iter().all(|label| label.x < 100.0));
    }

    /// Lines are on the far sides only, so that they never cross the surface.
    #[test]
    fn lines_are_behind_the_middle() {
        for (turn, tilt) in [(-30.0, 30.0), (75.0, 5.0), (200.0, -40.0)] {
            let view = Camera { turn, tilt }.view(400.0, 400.0, 1.0);
            let far = |axis: usize| -view.near_side(axis);
            // The corner that all three far sides share is the farthest.
            let corner = [far(0), far(1), far(2) * HEIGHT];
            assert!(view.project(corner)[2] < -1.0, "{corner:?}");
            let [x, y, _] = view.project(corner);
            let meets = frame(&Space::default(), turn, tilt)
                .lines
                .iter()
                .flatten()
                .any(|end| (end.0 - x).hypot(end.1 - y) < 0.01);
            assert!(meets, "{turn} {tilt}");
        }
    }

    #[test]
    fn labels_stay_in_the_plot_and_clear_of_each_other() {
        let long = Space {
            x: Span::new(1000.0, 1000.5).unwrap(),
            y: Span::new(-1e6, 1e6).unwrap(),
            z: Span::new(0.0, 7.0).unwrap(),
        };
        // A phone upright and on its side, and a window.
        let sizes = [(328.0, 300.0), (280.0, 210.0), (1200.0, 300.0)];
        for (turn, tilt) in (0..360).step_by(10).zip((-90..=90).step_by(10).cycle()) {
            for tilt in [tilt, tilt / 2, 30] {
                let (turn, tilt) = (f64::from(turn), f64::from(tilt));
                for size in sizes {
                    let frame = frame_in(size, &Space::default(), turn, tilt);
                    for label in frame.numbers.iter().chain(&frame.names) {
                        let half = label.text.len() as f32 * 7.0 / 2.0;
                        let is_inside = |place: f32, half: f32, size: f64| {
                            place >= half && place <= size as f32 - half
                        };
                        assert!(
                            is_inside(label.x, half, size.0) && is_inside(label.y, 7.0, size.1),
                            "{label:?} at {turn} {tilt} on {size:?}"
                        );
                    }
                }
                let numbers = frame(&long, turn, tilt).numbers;
                for (index, a) in numbers.iter().enumerate() {
                    for b in &numbers[..index] {
                        let width = (a.text.len() + b.text.len()) as f32 * 7.0 / 2.0;
                        let is_clear = (a.x - b.x).abs() >= width || (a.y - b.y).abs() >= 14.0;
                        assert!(is_clear, "{a:?} {b:?} at {turn} {tilt}");
                    }
                }
            }
        }
    }
}
