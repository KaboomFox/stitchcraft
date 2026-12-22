//! The lines that lie over a fill (`REQ-AUTO-236`, `docs/src/design/image-to-embroidery.md` › A line's corners).
//!
//! A line's satin column keeps the outside of its bends closed (`REQ-AUTO-235`). Over a fill the thread of the column
//! and of the fill add up, and on a tight bend, whose needle points inside lie much closer than outside, they add up to
//! more than sews well. There the outside may open a little, too little to see: [`opened`] sets `bend_open_percent` on
//! the lines with a fill under them. Every stitch still reaches both edges. Stitches that stop short of the inside were
//! tried, and the fill showed between them along a patch's rounded corners.
//!
//! What lies under a line is known only once the shapes are in their order and cut to what they sew, so this comes last.

use std::collections::BTreeSet;

use stitchcraft_core::units::at_least;
use stitchcraft_core::{Budget, ElementId, Exhausted, Meter};

use crate::design::{Element, Shape};
use crate::generators::satin::{self, BEND_OPEN, CLOSED_BENDS};
use crate::normalize::along::Along;
use crate::normalize::region::{self, Polygon};

/// How much farther apart than the spacing the stitches of a line over a fill may lie outside a bend, in percent: 0.44 mm at
/// the automatic columns' 0.4 mm, with thread 0.4 mm wide.
const OPENED: &str = "10";

/// How much of one of a line's 2 edges must have a fill under it. A border lies on its patch with its inner edge alone.
const COVERED: f64 = 0.5;

/// How far apart an edge is looked at, in millimetres.
const STEP: f64 = 0.5;

/// Opens the bends of the lines among `elements`, in the order they sew, that digitizing `made` with closed bends and that
/// lie over a fill sewn before them, unless they say themselves how far theirs open. The pieces of the base layer,
/// `base`, are no fill: they lie under everything. Each line has `budget`'s work, and so has each fill's area. A line
/// that needs more keeps its bends closed.
pub(super) fn opened(elements: &mut [Element], made: &BTreeSet<ElementId>, base: &[ElementId], budget: &Budget) {
    let mut fills: Vec<Vec<Polygon>> = Vec::new();
    for element in elements {
        if let Shape::Fill { path, rule, .. } = &element.shape {
            if !base.contains(&element.id) {
                fills.extend(region::build_clipped(path, *rule, &element.clips, &mut budget.meter()).map(|built| built.region.parts));
            }
        } else if made.contains(&element.id)
            && element.params.get(CLOSED_BENDS) == Some("true")
            && element.params.get(BEND_OPEN).is_none()
            && over(element, &fills, &mut budget.meter()).unwrap_or(false)
        {
            element.params.set(BEND_OPEN, OPENED);
        }
    }
}

/// Whether one of the 2 edges of the line `element` lies on `fills` along [`COVERED`] of its length. A unit of work for
/// each side of a fill's area that a place on an edge is compared with.
fn over(element: &Element, fills: &[Vec<Polygon>], meter: &mut Meter) -> Result<bool, Exhausted> {
    let Shape::Stroke { path, width, join, .. } = &element.shape else { return Ok(false) };
    let Some(column) = satin::rails(path, *width, *join, &mut Vec::new(), meter)? else { return Ok(false) };
    let parts: Vec<&Polygon> = fills.iter().flatten().collect();
    let sides: usize = parts.iter().flat_map(|part| part.rings()).map(<[_]>::len).sum();
    for rail in &column.rails {
        let edge = Along::new(rail, meter)?;
        let (mut at, mut places, mut covered) = (STEP / 2.0, 0.0, 0.0);
        while at < edge.length() {
            meter.charge(u64::try_from(sides).unwrap_or(u64::MAX).saturating_add(1))?;
            places += 1.0;
            if parts.iter().any(|part| part.covers(edge.point(at))) {
                covered += 1.0;
            }
            at += STEP;
        }
        if places > 0.0 && at_least(covered, COVERED * places) {
            return Ok(true);
        }
    }
    Ok(false)
}
