//! A glyph's outline as closed contours in font units, with its curves kept as the font draws them.
//!
//! The engine's paths take lines, quadratic and cubic Bézier curves (`stitchcraft_engine::design::Segment`)
//! and flatten them at the tolerance of the size they sew at. So the outline keeps a TrueType font's
//! quadratic curves and a CFF font's cubic ones as they are: flattening here would fix a tolerance before
//! the text has a height. The points are skrifa's, unhinted, in font units with y up, and a composite
//! glyph's components are placed.
//!
//! skrifa draws through a sink that can't stop it, so the pen counts the commands and stops recording past
//! [`MAX_GLYPH_COMMANDS`]. The line then reports the glyph as not drawn (`SC-W1123`).

use skrifa::font::glyph::outline::PathSink;

/// The most outline commands a glyph may have: a move, a line, a curve or a close each count. The
/// glyphs of the corpus's fonts have a few hundred at most.
pub const MAX_GLYPH_COMMANDS: usize = 10_000;

/// A point in font units, y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontPoint {
    /// Across, to the right.
    pub x: f32,
    /// Up.
    pub y: f32,
}

/// A piece of a contour, from where the one before it ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    /// A straight line to the point.
    Line(FontPoint),
    /// A quadratic Bézier curve: control point, end point.
    Quad(FontPoint, FontPoint),
    /// A cubic Bézier curve: first control point, second control point, end point.
    Cubic(FontPoint, FontPoint, FontPoint),
}

/// A closed contour: from `start` along its segments, and back to `start`.
#[derive(Clone, Debug, PartialEq)]
pub struct Contour {
    /// Where it starts.
    pub start: FontPoint,
    /// Its segments, in order. The last may end at `start` or short of it: the contour closes either way.
    pub segments: Vec<Segment>,
}

/// A glyph's outline: its contours, filled by the nonzero rule.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    /// The contours, in the font's order.
    pub contours: Vec<Contour>,
}

/// Records what skrifa draws: a contour for each move, ended by a close or by the next move. A contour
/// without a segment draws nothing and isn't kept.
#[derive(Default)]
pub(crate) struct Pen {
    contours: Vec<Contour>,
    current: Option<Contour>,
    commands: usize,
    /// Whether the glyph had more than [`MAX_GLYPH_COMMANDS`].
    pub(crate) over: bool,
}

impl Pen {
    /// Counts a command, and whether there is room to record it.
    fn room(&mut self) -> bool {
        self.commands += 1;
        self.over |= self.commands > MAX_GLYPH_COMMANDS;
        !self.over
    }

    fn end(&mut self) {
        if let Some(contour) = self.current.take().filter(|c| !c.segments.is_empty()) {
            self.contours.push(contour);
        }
    }

    fn push(&mut self, segment: Segment) {
        if !self.room() {
            return;
        }
        // skrifa moves before it draws: a segment without a move starts where it ends.
        let contour = self.current.get_or_insert(Contour { start: end_of(segment), segments: Vec::new() });
        contour.segments.push(segment);
    }

    /// The commands drawn, and the outline recorded.
    pub(crate) fn finish(mut self) -> (usize, Outline) {
        self.end();
        (self.commands, Outline { contours: self.contours })
    }
}

fn end_of(segment: Segment) -> FontPoint {
    match segment {
        Segment::Line(end) | Segment::Quad(_, end) | Segment::Cubic(_, _, end) => end,
    }
}

fn at(x: f32, y: f32) -> FontPoint {
    FontPoint { x, y }
}

impl PathSink for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.room() {
            self.end();
            self.current = Some(Contour { start: at(x, y), segments: Vec::new() });
        }
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.push(Segment::Line(at(x, y)));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.push(Segment::Quad(at(cx0, cy0), at(x, y)));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.push(Segment::Cubic(at(cx0, cy0), at(cx1, cy1), at(x, y)));
    }

    fn close(&mut self) {
        if self.room() {
            self.end();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contour_ends_at_a_close_or_the_next_move_and_an_empty_one_is_dropped() {
        let mut pen = Pen::default();
        pen.move_to(0.0, 0.0);
        pen.line_to(1.0, 0.0);
        pen.move_to(5.0, 5.0);
        pen.move_to(2.0, 2.0);
        pen.quad_to(3.0, 3.0, 4.0, 2.0);
        pen.close();
        pen.curve_to(1.0, 1.0, 2.0, 2.0, 3.0, 3.0);
        let (commands, outline) = pen.finish();
        assert_eq!(commands, 7);
        assert_eq!(
            outline.contours,
            vec![
                Contour { start: at(0.0, 0.0), segments: vec![Segment::Line(at(1.0, 0.0))] },
                Contour { start: at(2.0, 2.0), segments: vec![Segment::Quad(at(3.0, 3.0), at(4.0, 2.0))] },
                Contour { start: at(3.0, 3.0), segments: vec![Segment::Cubic(at(1.0, 1.0), at(2.0, 2.0), at(3.0, 3.0))] },
            ]
        );
    }

    #[test]
    fn the_pen_records_up_to_the_cap_and_no_further() {
        let mut pen = Pen::default();
        pen.move_to(0.0, 0.0);
        (1..MAX_GLYPH_COMMANDS).for_each(|i| pen.line_to(i as f32, 0.0));
        assert!(!pen.over);
        pen.line_to(-1.0, 0.0);
        pen.close();
        pen.move_to(9.0, 9.0);
        assert!(pen.over);
        let (commands, outline) = pen.finish();
        assert_eq!(commands, MAX_GLYPH_COMMANDS + 3);
        assert_eq!(outline.contours.len(), 1);
        assert_eq!(outline.contours[0].segments.len(), MAX_GLYPH_COMMANDS - 1);
    }
}
