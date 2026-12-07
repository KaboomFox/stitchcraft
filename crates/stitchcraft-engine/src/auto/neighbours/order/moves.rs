//! The moves between the shapes of an order, as the order can know them before any stitch is made
//! (`REQ-AUTO-218`, `REQ-AUTO-219`).
//!
//! The order of the elements of a batch, and of the base layer's pieces, is a tour: the nearest next. A tour
//! is a guess, and sometimes the order the shapes were drawn or found in moves less, as where the nearest
//! next line leads away from the others. So the 2 are weighed, by one measure kept here. Each move is as long
//! as the gap between the boxes of the 2 shapes, the least the plan's move can be: each shape starts and ends
//! at its points nearest its neighbours. A move longer than the jump length of the shape it leaves leaves a
//! jump thread, as assembly sews on across a shorter one. What the order can't know is which moves later
//! stitching hides (the runs under the shapes sewn after them, `REQ-AUTO-053`), so the count is of the moves
//! that may leave one.

use stitchcraft_core::units::at_least;
use stitchcraft_core::{Exhausted, Meter};

use super::gap;
use crate::normalize::region::geom::Envelope;

/// The moves between shapes sewn one after the other, as the order can know them before any stitch is made: each
/// from the box of a shape to the box of the next, as long as the gap between them (`REQ-AUTO-218`). The
/// plan's moves are as long at least, since each shape starts and ends at its points nearest its neighbours.
/// Of 2 orders, the one that moves less has fewer moves that leave a jump thread, longer than the jump length
/// of the shape they leave, as assembly sews on across a shorter one; then, as many, the shorter travel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::auto::neighbours) struct Moves {
    /// The moves longer than the jump length of the shape they leave.
    pub(in crate::auto::neighbours) jumps: usize,
    /// The length of all the moves, in mm.
    pub(in crate::auto::neighbours) travel: f64,
}

impl Moves {
    /// The moves between the shapes of `legs`, each its box and its jump length, in the order they sew, with
    /// `meter`'s work: a unit for each shape. A shape with no box adds no move.
    pub(in crate::auto::neighbours) fn of(legs: impl IntoIterator<Item = (Option<Envelope>, f64)>, meter: &mut Meter) -> Result<Moves, Exhausted> {
        let mut moves = Moves { jumps: 0, travel: 0.0 };
        let mut from: Option<(Option<Envelope>, f64)> = None;
        for (reach, jump) in legs {
            meter.charge(1)?;
            if let Some((Some(left), limit)) = from
                && let Some(reached) = reach
            {
                let length = gap(&left, &reached).sqrt();
                moves.jumps += usize::from(!at_least(limit, length));
                moves.travel += length;
            }
            from = Some((reach, jump));
        }
        Ok(moves)
    }

    /// Whether these moves are less than `other`: fewer leave a jump thread, or as many and the travel is
    /// shorter. Equal moves are not less, so the order they are weighed against is kept.
    pub(in crate::auto::neighbours) fn fewer(&self, other: &Moves) -> bool {
        self.jumps.cmp(&other.jumps).then(self.travel.total_cmp(&other.travel)).is_lt()
    }
}

#[cfg(test)]
mod tests;
