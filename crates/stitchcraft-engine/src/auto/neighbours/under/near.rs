//! Areas reaching less far under the shapes sewn after them near the spots where a design sews too thick
//! (`REQ-AUTO-244`).
//!
//! An area's overlap is there for what the thread pulls in at its edges, so an area gives it up only where it does
//! harm. Shapes about as thin as the overlap, side by side, each reach their whole overlap under the next, and
//! their thread stacks whichever is sewn first. So near such a spot, and nowhere else, every area is taken as with a
//! share of its reach: it reaches only as far, and is cut away as near to the edge of what covers it.
//!
//! **How near.** A spot is read in a square of [`WINDOW`], and thread in it comes from shapes whose edge lies up to
//! their reach outside it. So near is a square round the spot's middle, half the window and the area's own reach to
//! each side: 1.5 mm with the overlap at its default.

use stitchcraft_core::{Meter, Point};
use stitchcraft_plan::thickness::WINDOW;

use super::{Failed, Found, Reach, Rim, Shapes, Split, attached, beside};
use crate::auto::neighbours::{envelope, joined, near};
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops::{area_of, difference, intersection, union};

/// The spots a design sews too thick at, as it is drawn, and the share of its reach that an area keeps near them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Thick {
    /// The middles of the spots.
    pub(crate) spots: Vec<Point>,
    /// The share of its reach.
    pub(crate) share: f64,
}

/// `whole`, what became of the area `index` of `shapes` with its whole `reach`, with a share of that reach near the
/// spots of `thick`, with `meter`'s work: a unit for each spot. `split` is as [`beside`] has it.
pub(super) fn nearer(
    shapes: &mut Shapes,
    index: usize,
    (reach, whole, thick): (Reach, Found, &Thick),
    split: &mut [Option<Split>],
    meter: &mut Meter,
) -> Result<Found, Failed> {
    // An area beside no shape sewn after it reaches under none.
    let Some(shown) = whole.rim.as_ref().map(|rim| rim.shown.clone()) else { return Ok(whole) };
    let round = round(&whole.parts, &thick.spots, WINDOW / 2.0 + reach.along, meter)?;
    if round.is_empty() {
        return Ok(whole);
    }
    let Some(less) = beside(shapes, index, reach.less(thick.share), split, meter)? else { return Ok(whole) };
    let far = joined(difference(&whole.parts, &round, meter))?;
    let there = joined(intersection(&less.parts, &round, meter))?;
    // A piece of the reach that the square cuts off from what shows of the area is left out, as ever.
    let parts = attached(joined(union([far.as_slice(), there.as_slice()], meter))?, &shown, meter)?;
    let under = joined(difference(&parts, &shown, meter))?;
    Ok(Found { parts, reaching: whole.reaching, cut: whole.cut || less.cut, rim: Some(Rim { shown, under }) })
}

/// The squares round those of `spots` that come near `parts`, `by` to each side, as one region.
fn round(parts: &[Polygon], spots: &[Point], by: f64, meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    meter.charge(spots.len() as u64)?;
    let Some(bounds) = envelope(parts) else { return Ok(Vec::new()) };
    let squares: Vec<Polygon> =
        spots.iter().map(|spot| square(*spot, by)).filter(|square| near(&bounds, 0.0, &Envelope::of(&square.outline))).collect();
    let round = joined(union([squares.as_slice()], meter))?;
    Ok(if area_of(&round) > 0.0 { round } else { Vec::new() })
}

/// The square round `spot`, `by` to each side.
fn square(spot: Point, by: f64) -> Polygon {
    let corner = |x: f64, y: f64| Point::new(spot.x() + x, spot.y() + y).unwrap_or(spot);
    Polygon { outline: vec![corner(-by, -by), corner(by, -by), corner(by, by), corner(-by, by)], holes: Vec::new() }
}

#[cfg(test)]
mod tests;
