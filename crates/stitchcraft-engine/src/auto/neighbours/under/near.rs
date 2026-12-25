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

use stitchcraft_core::{Budget, Meter, Point};
use stitchcraft_plan::thickness::WINDOW;

use super::{Failed, Found, KnownAreas, Reach, Rim, Shapes, Splits, attached, beside_once};
use crate::auto::neighbours::{envelope, joined, near};
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops::{difference, intersection, union};

/// The spots a design sews too thick at, as it is drawn, and the share of its reach that an area keeps near them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Thick {
    /// The middles of the spots.
    pub(crate) spots: Vec<Point>,
    /// The share of its reach.
    pub(crate) share: f64,
}

/// `whole`, what became of the area `index` of `shapes` with its whole `reach`, with a share of that reach near the
/// spots of `thick`, with `budget`'s work: a unit for each spot. `split` and `known` are as [`beside_once`] has them, for
/// the area taken with that share, which has the work to itself.
pub(super) fn nearer(
    shapes: &mut Shapes,
    index: usize,
    (reach, whole, thick): (Reach, Found, &Thick),
    split: &mut Splits,
    (budget, known): (&Budget, Option<&mut KnownAreas>),
) -> Result<Found, Failed> {
    // An area beside no shape sewn after it reaches under none.
    let Some(shown) = whole.rim.as_ref().map(|rim| rim.shown.clone()) else { return Ok(whole) };
    let meter = &mut budget.meter();
    let by = WINDOW / 2.0 + reach.along;
    let round_them = round(&whole.parts, &thick.spots, by, meter)?;
    let Some(region) = shapes.region(index).map(<[Polygon]>::to_vec).filter(|_| !round_them.is_empty()) else { return Ok(whole) };
    // Only the part of the area round the spots is taken again: a large area beside hundreds of others costs seconds.
    let clipped = joined(intersection(&region, &round(&whole.parts, &thick.spots, by + MARGIN, meter)?, meter))?;
    if clipped.is_empty() {
        return Ok(whole);
    }
    shapes.set_region(index, clipped);
    let less = beside_once(shapes, index, reach.less(thick.share), split, (budget, known));
    shapes.set_region(index, region);
    // None of it is left where other areas cover all of it.
    let (near, cut) = less?.map_or((Vec::new(), true), |less| (less.parts, less.cut));
    let far = joined(difference(&whole.parts, &round_them, meter))?;
    let there = joined(intersection(&near, &round_them, meter))?;
    // A piece of the reach that the square cuts off from what shows of the area is left out, as ever.
    let parts = attached(joined(union([far.as_slice(), there.as_slice()], meter))?, &shown, meter)?;
    let under = joined(difference(&parts, &shown, meter))?;
    Ok(Found { parts, reaching: whole.reaching, cut: whole.cut || cut, rim: Some(Rim { shown, under }) })
}

/// How much further than near a spot an area is taken again, in millimetres: more than it reaches, so that the edge it is
/// clipped at changes nothing near the spot.
const MARGIN: f64 = 2.0;

/// The squares round those of `spots` that come near `parts`, `by` to each side, as one region.
fn round(parts: &[Polygon], spots: &[Point], by: f64, meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    meter.charge(spots.len() as u64)?;
    let Some(bounds) = envelope(parts) else { return Ok(Vec::new()) };
    let squares: Vec<Polygon> =
        spots.iter().map(|spot| square(*spot, by)).filter(|square| near(&bounds, 0.0, &Envelope::of(&square.outline))).collect();
    joined(union([squares.as_slice()], meter))
}

/// The square round `spot`, `by` to each side.
fn square(spot: Point, by: f64) -> Polygon {
    let (left, right, top, bottom) = (spot.x() - by, spot.x() + by, spot.y() - by, spot.y() + by);
    let corner = |(x, y)| Point::new(x, y).unwrap_or(spot);
    Polygon { outline: [(left, top), (right, top), (right, bottom), (left, bottom)].map(corner).to_vec(), holes: Vec::new() }
}

#[cfg(test)]
mod tests;
