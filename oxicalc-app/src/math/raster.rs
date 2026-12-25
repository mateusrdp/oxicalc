//! Draws surfaces into a picture, with a depth buffer. There is one sample per pixel.

use std::ops::Range;

use super::camera::View;
use super::surface::{Surface, Vertex};

/// A pixel: red, green, blue and opacity.
pub type Pixel = [u8; 4];

/// Lines drawn on a surface per axis, not counting the one at its start.
const LINES: f32 = 16.0;
/// Brightness is looked up in a table of this many colours.
const SHADES: usize = 256;
/// More would wait for memory and not for each other's work.
const MAX_THREADS: usize = 8;

/// The colours of a surface by brightness, and those of the lines on it.
pub struct Ink {
    fill: [Pixel; SHADES],
    line: [Pixel; SHADES],
}

impl Ink {
    /// Shades around `color`, darker for what faces away from the light.
    pub fn new(color: [u8; 3]) -> Self {
        let shade = |brightness: f32| {
            let [red, green, blue] = color.map(|part| {
                let part = f32::from(part);
                let mixed = if brightness < 0.75 {
                    part * brightness / 0.75
                } else {
                    part + (255.0 - part) * (brightness - 0.75) * 0.8
                };
                mixed as u8
            });
            [red, green, blue, 255]
        };
        let brightness = |index: usize| index as f32 / (SHADES - 1) as f32;
        Self {
            fill: std::array::from_fn(|index| shade(brightness(index))),
            line: std::array::from_fn(|index| shade(brightness(index) * 0.55)),
        }
    }
}

/// Keeps its memory from frame to frame.
#[derive(Debug, Default)]
pub struct Renderer {
    depth: Vec<f32>,
    corners: Vec<Corner>,
}

/// A vertex on the screen.
#[derive(Debug, Clone, Copy)]
struct Corner {
    x: f32,
    y: f32,
    /// What changes linearly over a triangle.
    values: Values,
}

/// Depth, brightness, and the place among the surface's lines in both directions.
type Values = [f32; 4];

impl Renderer {
    /// Draw `surfaces` into `pixels`, which hold rows of `width`. Where there is no
    /// surface, the picture stays transparent. Lines are `line_width` pixels wide.
    pub fn draw(
        &mut self,
        surfaces: &[(&Surface, Ink)],
        view: &View,
        width: usize,
        line_width: f32,
        pixels: &mut [Pixel],
    ) {
        self.corners.clear();
        let mut parts = Vec::new();
        for (surface, ink) in surfaces {
            let start = self.corners.len();
            let vertices = surface.vertices.iter();
            self.corners
                .extend(vertices.map(|vertex| Corner::new(vertex, view)));
            parts.push((start, *surface, ink));
        }
        self.depth.resize(pixels.len(), 0.0);
        // Each core draws a band of the picture. They share nothing that changes.
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let rows = (pixels.len() / width).div_ceil(cores.min(MAX_THREADS));
        let bands = pixels.chunks_mut(rows * width);
        let bands = bands.zip(self.depth.chunks_mut(rows * width)).enumerate();
        let corners = &self.corners;
        std::thread::scope(|scope| {
            let mut draw = bands.map(|(index, (pixels, depth))| {
                let parts = &parts;
                move || {
                    pixels.fill([0; 4]);
                    depth.fill(f32::NEG_INFINITY);
                    for (start, surface, ink) in parts {
                        let corners = &corners[*start..];
                        let mut band = Band {
                            width,
                            rows: index * rows..index * rows + pixels.len() / width,
                            depth,
                            pixels,
                            ink,
                            line_width,
                        };
                        for triangle in &surface.triangles {
                            band.triangle(triangle.map(|index| corners[index as usize]));
                        }
                    }
                }
            });
            // One band is for this thread.
            let own = draw.next();
            for draw in draw {
                scope.spawn(draw);
            }
            if let Some(mut draw) = own {
                draw();
            }
        });
    }
}

impl Corner {
    fn new(vertex: &Vertex, view: &View) -> Self {
        let [x, y, depth] = view.project(vertex.place);
        let line = |place: f32| (place + 1.0) * LINES / 2.0;
        Self {
            x,
            y,
            values: [
                depth,
                view.brightness(vertex.normal) * (SHADES - 1) as f32,
                line(vertex.place[0]),
                line(vertex.place[1]),
            ],
        }
    }
}

/// Some rows of the picture, and how to draw on them.
struct Band<'a> {
    width: usize,
    rows: Range<usize>,
    depth: &'a mut [f32],
    pixels: &'a mut [Pixel],
    ink: &'a Ink,
    line_width: f32,
}

impl Band<'_> {
    fn triangle(&mut self, corners: [Corner; 3]) {
        let [a, b, c] = corners;
        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        let mut sorted = corners;
        sorted.sort_by(|a, b| a.y.total_cmp(&b.y));
        let [top, middle, bottom] = sorted;
        // A pixel belongs to the triangle that its centre is in. Neighbours calculate their
        // common edge alike, so there is neither a gap nor an overlap.
        let first = |place: f32| (place - 0.5).ceil().max(0.0) as usize;
        let rows = first(top.y).max(self.rows.start)..first(bottom.y).min(self.rows.end);
        // Seen from its edge, it has no area.
        if rows.is_empty() || area.abs() < 1e-6 {
            return;
        }
        // How the values change per pixel to the right and down.
        let change = |i: usize| {
            let (b_rise, c_rise) = (b.values[i] - a.values[i], c.values[i] - a.values[i]);
            (
                (b_rise * (c.y - a.y) - c_rise * (b.y - a.y)) / area,
                (c_rise * (b.x - a.x) - b_rise * (c.x - a.x)) / area,
            )
        };
        let changes: [(f32, f32); 4] = std::array::from_fn(change);
        // The distance to a line in pixels, per unit of its value.
        let pixels_per_line = |i: usize| 1.0 / changes[i].0.hypot(changes[i].1).max(1e-6);
        let spacing = [pixels_per_line(2), pixels_per_line(3)];
        let has_line = [2, 3].map(|i| {
            let values = corners.map(|corner| corner.values[i]);
            let least = values[0].min(values[1]).min(values[2]);
            let greatest = values[0].max(values[1]).max(values[2]);
            let reach = self.line_width / spacing[i - 2];
            (greatest + reach).floor() >= (least - reach).ceil()
        });

        let at = |from: Corner, to: Corner, y: f32| {
            from.x + (to.x - from.x) * ((y - from.y) / (to.y - from.y))
        };
        for row in rows {
            let y = row as f32 + 0.5;
            let long = at(top, bottom, y);
            let short = if y < middle.y {
                at(top, middle, y)
            } else {
                at(middle, bottom, y)
            };
            let start = first(long.min(short));
            let end = first(long.max(short)).min(self.width);
            if start >= end {
                continue;
            }
            let (right, down) = (start as f32 + 0.5 - a.x, y - a.y);
            let values: Values =
                std::array::from_fn(|i| a.values[i] + changes[i].0 * right + changes[i].1 * down);
            let steps: Values = std::array::from_fn(|i| changes[i].0);
            let offset = (row - self.rows.start) * self.width;
            let range = offset + start..offset + end;
            if has_line[0] || has_line[1] {
                self.lined_row(range, values, steps, spacing);
            } else {
                self.plain_row(range, values, steps);
            }
        }
    }

    fn plain_row(&mut self, range: Range<usize>, values: Values, steps: Values) {
        let [mut depth, mut brightness, ..] = values;
        let row = self.depth[range.clone()].iter_mut();
        for (nearest, pixel) in row.zip(&mut self.pixels[range]) {
            if depth > *nearest {
                *nearest = depth;
                *pixel = self.ink.fill[usize::from(brightness as u8)];
            }
            depth += steps[0];
            brightness += steps[1];
        }
    }

    fn lined_row(
        &mut self,
        range: Range<usize>,
        mut values: Values,
        steps: Values,
        spacing: [f32; 2],
    ) {
        let row = self.depth[range.clone()].iter_mut();
        for (nearest, pixel) in row.zip(&mut self.pixels[range]) {
            let [depth, brightness, across, along] = values;
            if depth > *nearest {
                *nearest = depth;
                let distance = |place: f32, spacing: f32| (place - place.round()).abs() * spacing;
                let distance = distance(across, spacing[0]).min(distance(along, spacing[1]));
                // How much of the pixel the line covers, which keeps it smooth.
                let covered = (self.line_width / 2.0 + 0.5 - distance).clamp(0.0, 1.0);
                let shade = usize::from(brightness as u8);
                *pixel = blend(self.ink.fill[shade], self.ink.line[shade], covered);
            }
            for (value, step) in values.iter_mut().zip(steps) {
                *value += step;
            }
        }
    }
}

fn blend(under: Pixel, over: Pixel, covered: f32) -> Pixel {
    let covered = (covered * 256.0) as u32;
    std::array::from_fn(|i| {
        ((u32::from(under[i]) * (256 - covered) + u32::from(over[i]) * covered) >> 8) as u8
    })
}

#[cfg(test)]
mod tests {
    use super::super::camera::Camera;
    use super::super::surface::Space;
    use super::*;

    const SIZE: usize = 300;
    const BLUE: [u8; 3] = [0, 0, 200];
    const RED: [u8; 3] = [200, 0, 0];

    fn surface(function: impl Fn(f64, f64) -> f64) -> Surface {
        let value = |x: f64, y: f64| Some(function(x, y)).filter(|z| z.is_finite());
        Surface::new(&value, &|| true, &Space::default(), 32)
    }

    /// Draw the surfaces without lines, seen from there.
    fn draw(surfaces: &[(&Surface, [u8; 3])], camera: Camera) -> (Vec<Pixel>, View) {
        let view = camera.view(SIZE as f64, SIZE as f64, 1.0);
        let inked: Vec<_> = surfaces.iter().map(|(s, c)| (*s, Ink::new(*c))).collect();
        // What an earlier frame has left must not show.
        let mut pixels = vec![[9; 4]; SIZE * SIZE];
        // Lines need more than half a pixel on either side to be seen.
        Renderer::default().draw(&inked, &view, SIZE, -1.0, &mut pixels);
        (pixels, view)
    }

    fn camera(turn: f64, tilt: f64) -> Camera {
        Camera { turn, tilt }
    }

    /// Whether a pixel shows red, blue or nothing.
    fn shown(pixel: Pixel) -> Option<[u8; 3]> {
        match pixel {
            [0, 0, 0, 0] => None,
            [red, _, blue, 255] => Some(if red > blue { RED } else { BLUE }),
            _ => panic!("half transparent: {pixel:?}"),
        }
    }

    /// From above, z = 0 is a square of 2 units: every pixel inside, and none outside.
    #[test]
    fn a_plane_from_above_is_a_square_without_gaps() {
        let plane = surface(|_, _| 0.0);
        let (pixels, view) = draw(&[(&plane, BLUE)], camera(0.0, 90.0));
        let (low, high) = (
            view.project([-1.0, 1.0, 0.0]),
            view.project([1.0, -1.0, 0.0]),
        );
        assert!((high[0] - low[0] - 2.0 * view.scale()).abs() < 1e-3);
        for (index, pixel) in pixels.iter().enumerate() {
            let (x, y) = ((index % SIZE) as f32 + 0.5, (index / SIZE) as f32 + 0.5);
            let is_inside = low[0] <= x && x < high[0] && low[1] <= y && y < high[1];
            assert_eq!(shown(*pixel).is_some(), is_inside, "{x} {y}");
        }
        // It is equally bright everywhere.
        let drawn: Vec<_> = pixels.iter().filter(|pixel| pixel[3] > 0).collect();
        assert!(drawn.iter().all(|pixel| *pixel == drawn[0]));
    }

    /// A slope of 45 degrees is seen from its edge when the viewer looks along it.
    #[test]
    fn what_is_seen_from_its_edge_has_no_area() {
        let height = f64::from(super::super::surface::HEIGHT);
        let slope = surface(|_, y| y / height);
        let count = |tilt| {
            let (pixels, _) = draw(&[(&slope, BLUE)], camera(0.0, tilt));
            pixels.iter().filter(|pixel| pixel[3] > 0).count()
        };
        assert!(count(-45.0) < 2 * SIZE, "{}", count(-45.0));
        assert!(count(45.0) > SIZE * SIZE / 5, "{}", count(45.0));
    }

    #[test]
    fn the_nearer_surface_hides_the_other_whatever_comes_first() {
        let (low, high) = (surface(|_, _| -5.0), surface(|_, _| 5.0));
        let centre = SIZE / 2 * SIZE + SIZE / 2;
        for (tilt, want) in [(90.0, RED), (-90.0, BLUE)] {
            for order in [[(&low, BLUE), (&high, RED)], [(&high, RED), (&low, BLUE)]] {
                let (pixels, _) = draw(&order, camera(20.0, tilt));
                assert_eq!(shown(pixels[centre]), Some(want), "{tilt}");
            }
        }
    }

    /// x and −x cross at x = 0, which is the middle of the picture from above.
    #[test]
    fn surfaces_cut_each_other_where_they_are_equal() {
        let (up, down) = (surface(|x, _| x), surface(|x, _| -x));
        let (pixels, _) = draw(&[(&up, RED), (&down, BLUE)], camera(0.0, 90.0));
        let row = &pixels[SIZE / 2 * SIZE..][..SIZE];
        for (x, pixel) in row.iter().enumerate() {
            let want = if x < SIZE / 2 { BLUE } else { RED };
            assert!(shown(*pixel).is_none_or(|color| color == want), "{x}");
        }
        assert!(row.iter().filter(|pixel| pixel[3] > 0).count() > SIZE / 3);
    }

    /// Compare pixels with the triangles that a ray through its centre meets, for
    /// surfaces that cover themselves and each other.
    #[test]
    fn pictures_agree_with_rays() {
        let dome = surface(|x, y| (64.0 - x * x - y * y).sqrt());
        let saddle = surface(|x, y| x * x / 6.0 - y * y / 6.0);
        for (turn, tilt) in [(-30.0, 30.0), (100.0, 10.0), (250.0, -50.0)] {
            let (pixels, view) = draw(&[(&dome, RED), (&saddle, BLUE)], camera(turn, tilt));
            let mut different = 0;
            // A prime step visits every column and every row.
            for (index, pixel) in pixels.iter().enumerate().step_by(23) {
                let (x, y) = ((index % SIZE) as f32 + 0.5, (index / SIZE) as f32 + 0.5);
                let near = |surface| view.pick(surface, x, y).map(|hit| hit.nearness);
                let want = match (near(&dome), near(&saddle)) {
                    (None, None) => None,
                    (dome, saddle) => Some(if dome > saddle { RED } else { BLUE }),
                };
                different += usize::from(shown(*pixel) != want);
            }
            // Rounding decides about a pixel on an edge or where they cross.
            assert!(different < 5, "{different} pixels at {turn} {tilt}");
        }
    }

    /// 16 squares per axis: from above, the first line inside is an eighth of a unit in.
    #[test]
    fn lines_are_drawn_on_the_surface() {
        let plane = surface(|_, _| 0.0);
        let view = camera(0.0, 90.0).view(SIZE as f64, SIZE as f64, 1.0);
        let mut pixels = vec![[0; 4]; SIZE * SIZE];
        let inked = [(&plane, Ink::new(BLUE))];
        Renderer::default().draw(&inked, &view, SIZE, 1.0, &mut pixels);
        let row = view.project([0.0, 0.0625, 0.0])[1] as usize;
        let blue = |x: f32| {
            let column = view.project([x, 0.0, 0.0])[0] as usize;
            // A line can lie between two pixels.
            let at = |column: usize| pixels[row * SIZE + column][2];
            at(column).min(at(column - 1))
        };
        let between = blue(0.0625);
        for line in [-0.875, -0.125, 0.0, 0.5] {
            assert!(blue(line) + 20 < between, "{line}");
        }
    }
}
