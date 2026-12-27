//! Drawings of our own and how a sewn design differs from the drawing it was made from: what the gate
//! `cargo xtask likeness` measures (`docs/src/design/likeness-gate.md`).
//!
//! A [`Drawing`] is a list of shapes. It writes itself as an SVG file, which automatic digitizing sews, and
//! draws itself on a grid ([`Drawing::truth`]), which the sewn thread is laid on ([`measure`]). Both come
//! from the same shapes, so no other program draws the truth the sewing is judged by. [`set`] holds the drawings,
//! one for each kind of thing a picture can lose, and [`letters`] the letters they are lettered with,
//! since no font file is in the repository.
//!
//! [`crate::fabric`] measures a design as digitizing reads it, so what the reader drops or colours wrong
//! is no fault there. Here the drawing is what was drawn, before anything read it.

use std::fmt::Write;

use stitchcraft_core::math;
use stitchcraft_plan::Rgb;

pub mod letters;
pub mod map;
pub mod measure;
pub mod set;

use map::{PX, Size};

/// A place on a drawing, in millimetres from its top left corner.
pub type At = (f64, f64);

/// The label of a pixel where nothing is drawn.
pub const PAPER: u8 = u8::MAX;
/// How far the grid reaches past the drawing on every side, in millimetres, for thread sewn beside it.
pub const MARGIN: f64 = 3.0;

/// Where a shape is.
#[derive(Clone, Debug, PartialEq)]
pub enum Outline {
    /// Inside an odd number of closed outlines.
    Area(Vec<Vec<At>>),
    /// A disc, by its middle and its radius.
    Disc(At, f64),
    /// A line through points, with its width: with round ends, or in dashes with straight ends.
    Line {
        /// The points.
        through: Vec<At>,
        /// Whether it runs back to its first point.
        closed: bool,
        /// Its width.
        width: f64,
        /// How long each dash and each gap between two is.
        dashes: Option<(f64, f64)>,
    },
}

/// What a shape is painted with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    /// One colour.
    Flat(Rgb),
    /// A fade from the left of the shape to its right. It may sew in one thread, so it asks for the colour
    /// midway, the mean of a shape that is alike left and right.
    Fade(Rgb, Rgb),
    /// White that stands for the paper the picture is drawn on: written to the file, and nothing to sew.
    Paper,
}

/// A shape and its paint. A shape covers what the shapes before it drew.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    /// Where it is.
    pub outline: Outline,
    /// What it is painted with.
    pub paint: Paint,
}

/// A drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    /// Its name, which its record has too.
    pub name: &'static str,
    /// Its width and height, in millimetres.
    pub size: (f64, f64),
    /// Its shapes, from the lowest to the highest.
    pub shapes: Vec<Shape>,
}

/// A drawing on the grid: what each pixel should show.
#[derive(Clone, Debug, PartialEq)]
pub struct Truth {
    /// The grid, [`MARGIN`] larger than the drawing on every side.
    pub size: Size,
    /// The place of each pixel's colour in `colours`, or [`PAPER`].
    pub labels: Vec<u8>,
    /// The colours drawn.
    pub colours: Vec<Rgb>,
}

/// The column and row, as fractions, of a place on the drawing.
pub(crate) fn on_grid((x, y): At) -> At {
    ((x + MARGIN) * PX, (y + MARGIN) * PX)
}

/// The pixels whose centres lie from `from` to `to`, held to a grid's side of `side` pixels.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)] // Held to 0 to `side`.
fn span(from: f64, to: f64, side: usize) -> std::ops::Range<usize> {
    let held = |v: f64| v.clamp(0.0, side as f64) as usize;
    held((from - 0.5).ceil())..held((to - 0.5).floor() + 1.0)
}

/// The middle of pixel `i` of a row or a column.
#[allow(clippy::cast_precision_loss)] // A grid's side is short.
fn middle(i: usize) -> f64 {
    i as f64 + 0.5
}

/// Gives `paint` each pixel of `size` within `width / 2` of the line from `from` to `to`, with round ends or
/// with straight ones.
pub(crate) fn stroke(size: Size, (from, to): (At, At), width: f64, round: bool, mut paint: impl FnMut(usize)) {
    let ((ax, ay), (bx, by), reach) = (on_grid(from), on_grid(to), width / 2.0 * PX);
    let (dx, dy) = (bx - ax, by - ay);
    let length = dx * dx + dy * dy;
    for y in span(ay.min(by) - reach, ay.max(by) + reach, size.height) {
        for x in span(ax.min(bx) - reach, ax.max(bx) + reach, size.width) {
            let (px, py) = (middle(x) - ax, middle(y) - ay);
            let along = if length > 0.0 { (px * dx + py * dy) / length } else { 0.0 };
            if !round && !(0.0..=1.0).contains(&along) {
                continue;
            }
            let along = along.clamp(0.0, 1.0);
            let (ex, ey) = (px - along * dx, py - along * dy);
            if ex * ex + ey * ey <= reach * reach {
                paint(size.at(x, y));
            }
        }
    }
}

/// The straight pieces of a line, cut into its dashes.
fn pieces(through: &[At], closed: bool, dashes: Option<(f64, f64)>) -> Vec<(At, At)> {
    let back = closed.then(|| through[0]);
    let points: Vec<At> = through.iter().copied().chain(back).collect();
    let mut out = Vec::new();
    // How far along the line the piece starts.
    let mut start = 0.0;
    for ends in points.windows(2) {
        let ((ax, ay), (bx, by)) = (ends[0], ends[1]);
        let Some((dash, gap)) = dashes else {
            out.push((ends[0], ends[1]));
            continue;
        };
        let length = math::hypot(bx - ax, by - ay);
        let at = |along: f64| (ax + (bx - ax) * along / length, ay + (by - ay) * along / length);
        let mut on = (start / (dash + gap)).floor() * (dash + gap);
        while on < start + length {
            let (first, last) = ((on - start).max(0.0), (on + dash - start).min(length));
            if last > first {
                out.push((at(first), at(last)));
            }
            on += dash + gap;
        }
        start += length;
    }
    out
}

impl Outline {
    /// Gives `paint` each pixel of `size` whose centre it holds, some more than once.
    fn draw(&self, size: Size, mut paint: impl FnMut(usize)) {
        match self {
            Outline::Area(outlines) => {
                for y in 0..size.height {
                    let mut crossings: Vec<f64> = Vec::new();
                    for outline in outlines {
                        for (i, from) in outline.iter().enumerate() {
                            let ((ax, ay), (bx, by)) = (on_grid(*from), on_grid(outline[(i + 1) % outline.len()]));
                            if (ay <= middle(y)) != (by <= middle(y)) {
                                crossings.push(ax + (middle(y) - ay) / (by - ay) * (bx - ax));
                            }
                        }
                    }
                    crossings.sort_by(f64::total_cmp);
                    for inside in crossings.chunks_exact(2) {
                        span(inside[0], inside[1], size.width).for_each(|x| paint(size.at(x, y)));
                    }
                }
            }
            Outline::Disc(at, radius) => stroke(size, (*at, *at), 2.0 * radius, true, paint),
            Outline::Line { through, closed, width, dashes } => {
                for piece in pieces(through, *closed, *dashes) {
                    stroke(size, piece, *width, dashes.is_none(), &mut paint);
                }
            }
        }
    }

    /// Its SVG element without its paint, up to the attributes' end.
    fn svg(&self) -> String {
        let path = |points: &[At], closed: bool| {
            let mut d = String::new();
            for (i, (x, y)) in points.iter().enumerate() {
                let _ = write!(d, "{}{x:.4} {y:.4}", if i == 0 { "M" } else { " L" });
            }
            d + if closed { " Z" } else { "" }
        };
        match self {
            Outline::Area(outlines) => {
                let d: Vec<String> = outlines.iter().map(|outline| path(outline, true)).collect();
                format!("<path fill-rule=\"evenodd\" d=\"{}\"", d.join(" "))
            }
            Outline::Disc((x, y), radius) => format!("<circle cx=\"{x:.4}\" cy=\"{y:.4}\" r=\"{radius:.4}\""),
            Outline::Line { through, closed, width, dashes } => {
                let ends = dashes.map_or_else(
                    || "stroke-linecap=\"round\" stroke-linejoin=\"round\"".to_string(),
                    |(dash, gap)| format!("stroke-linejoin=\"round\" stroke-dasharray=\"{dash} {gap}\""),
                );
                format!("<path fill=\"none\" stroke-width=\"{width:.4}\" {ends} d=\"{}\"", path(through, *closed))
            }
        }
    }
}

/// `colour` as SVG writes it.
fn hex(Rgb { r, g, b }: Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

impl Paint {
    /// The colour it asks for, `None` for none.
    fn colour(self) -> Option<Rgb> {
        match self {
            Paint::Flat(colour) => Some(colour),
            Paint::Fade(from, to) => {
                let mid = |a: u8, b: u8| a.midpoint(b);
                Some(Rgb::new(mid(from.r, to.r), mid(from.g, to.g), mid(from.b, to.b)))
            }
            Paint::Paper => None,
        }
    }
}

impl Drawing {
    /// The drawing as an SVG file in millimetres.
    pub fn svg(&self) -> String {
        let (w, h) = self.size;
        let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">\n");
        for (i, shape) in self.shapes.iter().enumerate() {
            let paint = match shape.paint {
                Paint::Flat(colour) => hex(colour),
                Paint::Paper => "#ffffff".to_string(),
                Paint::Fade(from, to) => {
                    let stops = format!("<stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/>", hex(from), hex(to));
                    let _ = writeln!(out, "<linearGradient id=\"fade{i}\">{stops}</linearGradient>");
                    format!("url(#fade{i})")
                }
            };
            let with = if matches!(shape.outline, Outline::Line { .. }) { "stroke" } else { "fill" };
            let _ = writeln!(out, "{} id=\"shape{i}\" {with}=\"{paint}\"/>", shape.outline.svg());
        }
        out + "</svg>\n"
    }

    /// The drawing on the grid.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A drawing is a few centimetres.
    pub fn truth(&self) -> Truth {
        let side = |mm: f64| ((mm + 2.0 * MARGIN) * PX).round() as usize;
        let size = Size { width: side(self.size.0), height: side(self.size.1) };
        let (mut labels, mut colours) = (vec![PAPER; size.len()], Vec::new());
        for shape in &self.shapes {
            let label = shape.paint.colour().map_or(PAPER, |colour| {
                let at = colours.iter().position(|known| *known == colour).unwrap_or_else(|| {
                    colours.push(colour);
                    colours.len() - 1
                });
                u8::try_from(at).unwrap()
            });
            shape.outline.draw(size, |pixel| labels[pixel] = label);
        }
        Truth { size, labels, colours }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = Rgb::new(200, 30, 30);
    const BLUE: Rgb = Rgb::new(30, 60, 200);

    fn drawn(shapes: Vec<Shape>) -> Drawing {
        Drawing { name: "test", size: (10.0, 6.0), shapes }
    }

    fn rect(x: f64, y: f64, w: f64, h: f64) -> Vec<At> {
        vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
    }

    /// The square millimetres of each colour of `drawing`, and of the paper last.
    fn areas(drawing: &Drawing) -> Vec<f64> {
        let truth = drawing.truth();
        let of = |label: u8| map::area(truth.labels.iter().filter(|l| **l == label).count());
        (0..u8::try_from(truth.colours.len()).unwrap()).map(of).chain([of(PAPER)]).collect()
    }

    #[test]
    fn a_drawing_on_the_grid_has_the_areas_drawn() {
        let ring = Shape { outline: Outline::Area(vec![rect(1.0, 1.0, 8.0, 4.0), rect(2.0, 2.0, 2.0, 2.0)]), paint: Paint::Flat(RED) };
        let paper = Shape { outline: Outline::Area(vec![rect(5.0, 2.0, 1.0, 1.0)]), paint: Paint::Paper };
        let disc = Shape { outline: Outline::Disc((7.5, 3.0), 1.0), paint: Paint::Flat(BLUE) };
        let found = areas(&drawn(vec![ring, paper, disc]));
        let pi = std::f64::consts::PI;
        for (found, expected) in found.iter().zip([32.0 - 4.0 - 1.0 - pi, pi, 16.0 * 12.0 - 27.0]) {
            assert!((found - expected).abs() < 0.05, "{found} against {expected}");
        }
    }

    #[test]
    fn a_line_has_round_ends_and_its_dashes_straight_ones() {
        let line = |dashes, closed| {
            let outline = Outline::Line { through: vec![(1.0, 1.0), (7.0, 1.0), (7.0, 5.0)], closed, width: 1.0, dashes };
            areas(&drawn(vec![Shape { outline, paint: Paint::Flat(RED) }]))[0]
        };
        // Each end adds half a disc, and the round corner makes up what the bend overlaps.
        assert!((line(None, false) - (10.0 + 0.785 - 0.25 + 0.196)).abs() < 0.06, "{}", line(None, false));
        assert!(line(None, true) > line(None, false) + 5.0);
        // Dashes of 1 mm with gaps of 1 mm: 5 in 10 mm.
        assert!((line(Some((1.0, 1.0)), false) - 5.0).abs() < 0.06, "{}", line(Some((1.0, 1.0)), false));
        // A dash runs on round the corner.
        let ends = pieces(&[(0.0, 0.0), (3.0, 0.0), (3.0, 3.0)], false, Some((2.0, 0.5)));
        assert_eq!(ends, [((0.0, 0.0), (2.0, 0.0)), ((2.5, 0.0), (3.0, 0.0)), ((3.0, 0.0), (3.0, 1.5)), ((3.0, 2.0), (3.0, 3.0))]);
    }

    #[test]
    fn the_file_says_what_the_grid_shows() {
        let fade = Shape { outline: Outline::Disc((5.0, 3.0), 2.0), paint: Paint::Fade(RED, BLUE) };
        let paper = Shape { outline: Outline::Area(vec![rect(0.0, 0.0, 10.0, 6.0)]), paint: Paint::Paper };
        let line = Outline::Line { through: vec![(1.0, 1.0), (2.0, 1.0)], closed: true, width: 0.5, dashes: Some((1.0, 0.5)) };
        let drawing = drawn(vec![paper, fade, Shape { outline: line, paint: Paint::Flat(BLUE) }]);
        let svg = drawing.svg();
        for part in [
            "width=\"10mm\" height=\"6mm\" viewBox=\"0 0 10 6\"",
            "d=\"M0.0000 0.0000 L10.0000 0.0000 L10.0000 6.0000 L0.0000 6.0000 Z\" id=\"shape0\" fill=\"#ffffff\"/>",
            "<linearGradient id=\"fade1\"><stop offset=\"0\" stop-color=\"#c81e1e\"/><stop offset=\"1\" stop-color=\"#1e3cc8\"/>",
            "<circle cx=\"5.0000\" cy=\"3.0000\" r=\"2.0000\" id=\"shape1\" fill=\"url(#fade1)\"/>",
            "stroke-dasharray=\"1 0.5\" d=\"M1.0000 1.0000 L2.0000 1.0000 Z\" id=\"shape2\" stroke=\"#1e3cc8\"/>",
        ] {
            assert!(svg.contains(part), "{part} in {svg}");
        }
        assert_eq!(drawing.truth().colours, [Rgb::new(115, 45, 115), BLUE], "a fade asks for the colour midway");
    }
}
