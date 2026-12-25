//! Where the points of a 3D plot appear on the screen.
//!
//! The projection is parallel: equal lengths look equal wherever they are, and depth is
//! linear between two points, which the renderer relies on.

use super::surface::{HEIGHT, Place, Surface};

/// The direction a plot is seen from, in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// How far the plot is turned around the z axis. At 0, x points to the right.
    pub turn: f64,
    /// How far above the plot the viewer is: 0 is from the side and 90 from above.
    pub tilt: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            turn: -30.0,
            tilt: 30.0,
        }
    }
}

/// Dragging across the whole plot turns it by this many degrees.
const TURN_PER_WIDTH: f64 = 180.0;

impl Camera {
    /// Follow a drag by these fractions of the plot: its front goes along.
    pub fn dragged(self, right: f64, down: f64) -> Self {
        Self {
            turn: (self.turn + right * TURN_PER_WIDTH).rem_euclid(360.0),
            tilt: (self.tilt + down * TURN_PER_WIDTH).clamp(-90.0, 90.0),
        }
    }

    /// The steps along x and y that come closest to a step right and one away from the
    /// viewer, on the screen.
    pub fn axes(&self) -> [(i64, i64); 2] {
        match (self.turn / 90.0).round().rem_euclid(4.0) as u8 {
            0 => [(1, 0), (0, 1)],
            1 => [(0, -1), (1, 0)],
            2 => [(-1, 0), (0, -1)],
            _ => [(0, 1), (-1, 0)],
        }
    }

    /// The view of a plot of this size in pixels, of which `density` make a logical one.
    pub fn view(&self, width: f64, height: f64, density: f64) -> View {
        let (turn_sin, turn_cos) = self.turn.to_radians().sin_cos();
        let (tilt_sin, tilt_cos) = self.tilt.to_radians().sin_cos();
        let row = |row: [f64; 3]| row.map(|part| part as f32);
        // The size does not change while the plot is turned.
        let half = f64::from(HEIGHT);
        let widest = std::f64::consts::SQRT_2;
        let highest = (2.0 + half * half).sqrt();
        let room = |size: f64, margin: f64| {
            let half = size / 2.0;
            (half - margin * density).max(half * LEAST_PART)
        };
        let scale = (room(width, MARGIN.0) / widest).min(room(height, MARGIN.1) / highest);
        View {
            right: row([turn_cos, -turn_sin, 0.0]),
            up: row([turn_sin * tilt_sin, turn_cos * tilt_sin, tilt_cos]),
            towards: row([-turn_sin * tilt_cos, -turn_cos * tilt_cos, tilt_sin]),
            scale: scale as f32,
            centre: [(width / 2.0) as f32, (height / 2.0) as f32],
        }
    }
}

/// Logical pixels beside and below the plot for the numbers and names at its edges.
const MARGIN: (f64, f64) = (36.0, 40.0);
/// The part of a tiny window that the plot takes all the same.
const LEAST_PART: f64 = 0.6;

/// A camera, ready to project points onto a plot of a certain size.
#[derive(Debug, Clone, Copy)]
pub struct View {
    right: Place,
    up: Place,
    /// Points at the viewer.
    towards: Place,
    /// Pixels per unit.
    scale: f32,
    centre: [f32; 2],
}

/// A point of a surface that is not hidden by the rest of it.
#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub place: Place,
    /// Greater for what is closer to the viewer.
    pub nearness: f32,
}

fn dot(a: Place, b: Place) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl View {
    /// Pixels from the left and from the top, and how near the point is.
    pub fn project(&self, place: Place) -> [f32; 3] {
        [
            self.centre[0] + dot(self.right, place) * self.scale,
            self.centre[1] - dot(self.up, place) * self.scale,
            dot(self.towards, place),
        ]
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Which end of an axis is nearer to the viewer: 1 or −1.
    pub fn near_side(&self, axis: usize) -> f32 {
        if self.towards[axis] < 0.0 { -1.0 } else { 1.0 }
    }

    /// The point of `surface` that is seen at this place on the screen.
    pub fn pick(&self, surface: &Surface, x: f32, y: f32) -> Option<Hit> {
        let corners = |triangle: &[u32; 3]| triangle.map(|i| surface.vertices[i as usize].place);
        let hit = |places: [Place; 3]| {
            let [a, b, c] = places.map(|place| self.project(place));
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
            // How much each corner counts for the point.
            let of_b = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / area;
            let of_c = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / area;
            let of_a = 1.0 - of_b - of_c;
            // Not true for NaN, when the triangle is seen from its edge.
            let is_inside = of_a >= 0.0 && of_b >= 0.0 && of_c >= 0.0;
            let mix = |i: usize| of_a * places[0][i] + of_b * places[1][i] + of_c * places[2][i];
            is_inside.then(|| Hit {
                place: [mix(0), mix(1), mix(2)],
                nearness: of_a * a[2] + of_b * b[2] + of_c * c[2],
            })
        };
        let hits = surface.triangles.iter().filter_map(|t| hit(corners(t)));
        hits.max_by(|a, b| a.nearness.total_cmp(&b.nearness))
    }

    /// How bright a surface with this normal is, from 0 to 1. The light comes from the upper
    /// left behind the viewer. Both sides are lit, the lower one a little less.
    pub fn brightness(&self, normal: [f32; 3]) -> f32 {
        let light = [-0.45, 0.5, 0.74];
        let towards = dot(self.towards, normal);
        let seen = [dot(self.right, normal), dot(self.up, normal), towards];
        let side = if towards < 0.0 { 0.75 } else { 1.0 };
        ((0.3 + 0.7 * dot(light, seen).abs()) * side).min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::super::surface::Space;
    use super::*;

    fn view(turn: f64, tilt: f64) -> View {
        Camera { turn, tilt }.view(400.0, 400.0, 1.0)
    }

    /// Where a place is on the screen, in units right of the middle and above it.
    fn seen(view: &View, place: Place) -> (f32, f32) {
        let [x, y, _] = view.project(place);
        let round = |value: f32| (value * 1000.0).round() / 1000.0 + 0.0;
        (
            round((x - 200.0) / view.scale()),
            round((200.0 - y) / view.scale()),
        )
    }

    const X: Place = [1.0, 0.0, 0.0];
    const Y: Place = [0.0, 1.0, 0.0];
    const Z: Place = [0.0, 0.0, 1.0];

    #[test]
    fn axes_point_where_they_should() {
        let front = view(0.0, 0.0);
        assert_eq!(seen(&front, X), (1.0, 0.0));
        assert_eq!(seen(&front, Y), (0.0, 0.0), "away from the viewer");
        assert_eq!(seen(&front, Z), (0.0, 1.0));
        // From above it is a map.
        let above = view(0.0, 90.0);
        assert_eq!(seen(&above, X), (1.0, 0.0));
        assert_eq!(seen(&above, Y), (0.0, 1.0));
        assert_eq!(seen(&above, Z), (0.0, 0.0));
        // By hand: cos 30° = 0.866, and sin 30° · sin 30° = 0.25.
        let usual = view(-30.0, 30.0);
        assert_eq!(seen(&usual, X), (0.866, -0.25));
        assert_eq!(seen(&usual, Y), (0.5, 0.433));
        assert_eq!(seen(&usual, Z), (0.0, 0.866));
    }

    #[test]
    fn nearer_places_have_a_greater_depth() {
        assert!(view(0.0, 0.0).project(Y)[2] < 0.0);
        assert!(view(180.0, 0.0).project(Y)[2] > 0.0);
        assert!(view(0.0, 90.0).project(Z)[2] > 0.0);
        assert!(view(0.0, -90.0).project(Z)[2] < 0.0);
    }

    /// Nothing leaves the plot, however it is turned.
    #[test]
    fn the_box_always_fits() {
        for (width, height) in [(200.0, 700.0), (900.0, 150.0), (400.0, 400.0)] {
            for turn in (0..360).step_by(15) {
                for tilt in (-90..=90).step_by(15) {
                    let camera = Camera {
                        turn: f64::from(turn),
                        tilt: f64::from(tilt),
                    };
                    let view = camera.view(width, height, 1.0);
                    for corner in 0..8 {
                        let end = |axis: i32| if corner >> axis & 1 == 0 { -1.0 } else { 1.0 };
                        let [x, y, _] = view.project([end(0), end(1), end(2) * HEIGHT]);
                        assert!((0.0..=width as f32).contains(&x), "{x} at {camera:?}");
                        assert!((0.0..=height as f32).contains(&y), "{y} at {camera:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_front_follows_a_drag() {
        let front = [0.0, -1.0, 0.0];
        let start = Camera {
            turn: 0.0,
            tilt: 0.0,
        };
        let turned = start.dragged(0.1, 0.0);
        assert!(
            seen(&turned.view(400.0, 400.0, 1.0), front).0 > 0.0,
            "right"
        );
        let tilted = start.dragged(0.0, 0.1);
        assert!(seen(&tilted.view(400.0, 400.0, 1.0), front).1 < 0.0, "down");
        // Upside down would turn the wrong way.
        assert_eq!(start.dragged(0.0, 3.0).tilt, 90.0);
        assert_eq!(start.dragged(0.0, -3.0).tilt, -90.0);
        assert_eq!(start.dragged(-0.5, 0.0).turn, 270.0);
    }

    /// The step right goes right on the screen, and the step away up, seen from above.
    #[test]
    fn steps_go_where_the_arrows_point() {
        for turn in (0..360).step_by(5) {
            let camera = Camera {
                turn: f64::from(turn),
                tilt: 60.0,
            };
            let [right, away] = camera
                .axes()
                .map(|(x, y)| seen(&camera.view(400.0, 400.0, 1.0), [x as f32, y as f32, 0.0]));
            assert!(
                right.0 >= 0.7 && away.1 >= 0.6,
                "{turn}: {right:?} {away:?}"
            );
        }
    }

    #[test]
    fn a_ray_meets_the_nearest_part() {
        // A dome of radius 8 over z = 0, seen from the side: from the left edge inwards it
        // is hit on the near side, y < 0.
        let dome = |x: f64, y: f64| {
            let square = 64.0 - x * x - y * y;
            (square >= 0.0).then(|| square.sqrt())
        };
        let surface = Surface::new(&dome, &|| true, &Space::default(), 64);
        let view = view(0.0, 0.0);
        let [x, y, _] = view.project([0.3, 0.0, 0.2]);
        let hit = view.pick(&surface, x, y).unwrap();
        // z = 0.2 / 0.75 · 10, x = 3: y = −√(64 − 9 − 7.111) = −6.920.
        for (got, want) in hit.place.into_iter().zip([0.3, -0.692, 0.2]) {
            assert!((got - want).abs() < 0.003, "{hit:?}");
        }
        let [x, y, _] = view.project([0.9, 0.0, 0.2]);
        assert!(view.pick(&surface, x, y).is_none(), "beside it");
    }
}
