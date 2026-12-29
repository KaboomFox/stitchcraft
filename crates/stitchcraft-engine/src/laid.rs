//! Where the design lies in the hoop: what takes a place on the design's canvas to the hoop, and back
//! (`REQ-ASM-011`).
//!
//! **Why.** A plan's stitches are measured from the hoop's centre, where finalize puts the design and turns
//! it (`REQ-ASM-005`). A diagnostic's place is where the design is drawn. The two are told apart by a move and a turn that only
//! planning knows, so a program that shows a problem beside the stitches there needs them from it.

use stitchcraft_core::Point;

use crate::design::Turn;

/// How finalize moved and turned a design: one needle point, where it is drawn and where it is in the hoop, and
/// the design's turn on export.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Laid {
    drawn: Point,
    fitted: Point,
    turn: Turn,
}

impl Laid {
    /// A design whose point `drawn`, on its canvas, is at `fitted` from the hoop's centre once it is turned by `turn`.
    pub(crate) const fn new(drawn: Point, fitted: Point, turn: Turn) -> Self {
        Laid { drawn, fitted, turn }
    }

    /// The turn of the design in the hoop.
    pub const fn turn(&self) -> Turn {
        self.turn
    }

    /// Where the place `at` from the hoop's centre is on the design's canvas; `None` past the data model's reach.
    pub fn on_canvas(&self, at: Point) -> Option<Point> {
        reach!("REQ-ASM-011");
        let back = Turn::new(-self.turn.degrees())?;
        let (at, pen) = (back.apply(at)?, back.apply(self.fitted)?);
        Point::new(at.x() - pen.x() + self.drawn.x(), at.y() - pen.y() + self.drawn.y()).ok()
    }

    /// Where the place `at` on the design's canvas is, from the hoop's centre; `None` past the data model's reach.
    pub fn in_hoop(&self, at: Point) -> Option<Point> {
        let moved = self.turn.apply(Point::new(at.x() - self.drawn.x(), at.y() - self.drawn.y()).ok()?)?;
        Point::new(moved.x() + self.fitted.x(), moved.y() + self.fitted.y()).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    #[test]
    fn req_asm_011_a_place_on_the_canvas_is_found_in_the_hoop_and_back() {
        // The design's point (30, 20) is 10 mm right of the hoop's centre and 3 mm above it, once it is turned a quarter to the
        // right.
        let laid = Laid::new(p(30.0, 20.0), p(10.0, -3.0), Turn::new(90.0).unwrap());
        let near = |at: Point, to: Point| assert!(at.distance(to) < 1e-9, "{at:?} is not {to:?}");
        // 5 mm further right on the canvas is 5 mm further down in the hoop, whose y runs down.
        near(laid.in_hoop(p(35.0, 20.0)).unwrap(), p(10.0, 2.0));
        near(laid.on_canvas(p(10.0, 2.0)).unwrap(), p(35.0, 20.0));
        for at in [p(0.0, 0.0), p(-7.5, 31.25), p(30.0, 20.0)] {
            near(laid.on_canvas(laid.in_hoop(at).unwrap()).unwrap(), at);
        }
    }
}
