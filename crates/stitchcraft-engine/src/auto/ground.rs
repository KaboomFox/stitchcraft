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
use stitchcraft_core::{Budget, ElementId, Exhausted, Meter, Point};

use super::ends::unit;
use crate::design::{Element, Shape};
use crate::generators::satin::{BEND_OPEN, CLOSED_BENDS};
use crate::normalize::along::Along;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::{self, Polygon};
use crate::normalize::satin::{Shape as Recognized, recognize};

/// How much farther apart than the spacing the stitches of a line over a fill may lie outside a bend, in percent: 0.46 mm at
/// the automatic columns' 0.4 mm, with thread 0.4 mm wide.
const OPENED: &str = "15";

/// How much of one of a line's 2 edges must have a fill under it. A border lies on its patch with its inner edge alone.
const COVERED: f64 = 0.5;

/// How far apart an edge is looked at, in millimetres.
const STEP: f64 = 0.5;

/// Opens the bends of the lines among `elements`, in the order they sew, that digitizing `made` with closed bends and that
/// lie over a fill sewn before them, unless they say themselves how far theirs open. The pieces of the base layer,
/// `base`, are no fill: they lie under everything. Each line has `budget`'s work, and so has each fill's area. A line
/// that needs more keeps its bends closed.
pub(super) fn opened(elements: &mut [Element], made: &BTreeSet<ElementId>, base: &[ElementId], budget: &Budget) {
    let asks = |element: &Element| {
        made.contains(&element.id) && element.params.get(CLOSED_BENDS) == Some("true") && element.params.get(BEND_OPEN).is_none()
    };
    // The fills' areas are only made for such a line.
    let Some(last) = elements.iter().rposition(asks) else { return };
    let mut fills: Vec<(Envelope, Polygon)> = Vec::new();
    for element in elements.iter_mut().take(last + 1) {
        if let Shape::Fill { path, rule, .. } = &element.shape {
            if !base.contains(&element.id) {
                let parts = region::build_clipped(path, *rule, &element.clips, &mut budget.meter()).map_or(Vec::new(), |built| built.region.parts);
                fills.extend(parts.into_iter().map(|part| (Envelope::of(&part.outline), part)));
            }
        } else if asks(element) && over(element, &fills, &mut budget.meter()).unwrap_or(false) {
            element.params.set(BEND_OPEN, OPENED);
        }
    }
}

/// Whether one of the 2 edges of the line `element` lies on `fills` along [`COVERED`] of its length. A unit of work for
/// each side of a fill's area that a place on an edge is compared with.
fn over(element: &Element, fills: &[(Envelope, Polygon)], meter: &mut Meter) -> Result<bool, Exhausted> {
    for edge in edges(element, meter)? {
        let (mut places, mut covered) = (0.0, 0.0);
        for place in edge {
            places += 1.0;
            for (_, part) in fills.iter().filter(|(bounds, _)| bounds.holds(place)) {
                let sides: usize = part.rings().map(<[_]>::len).sum();
                meter.charge(u64::try_from(sides).unwrap_or(u64::MAX))?;
                if part.covers(place) {
                    covered += 1.0;
                    break;
                }
            }
        }
        if places > 0.0 && at_least(covered, COVERED * places) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Places [`STEP`] apart along each edge of the line `element`: its rails where its corners are mitred, and otherwise half
/// its width to each side of it, for rails made from it again would cost as much as all the rest of its corners' work.
fn edges(element: &Element, meter: &mut Meter) -> Result<[Vec<Point>; 2], Exhausted> {
    let Shape::Stroke { path, width, .. } = &element.shape else { return Ok([Vec::new(), Vec::new()]) };
    let shape = recognize(path, meter)?.shape;
    let mut found = [Vec::new(), Vec::new()];
    if let Ok(Recognized::Rails(satin)) = &shape {
        for (rail, found) in satin.rails.iter().zip(&mut found) {
            let rail = Along::new(rail, meter)?;
            let mut at = STEP / 2.0;
            while at < rail.length() {
                meter.charge(1)?;
                found.push(rail.point(at));
                at += STEP;
            }
        }
    } else if let Ok(Recognized::CentreLine { line, .. }) = &shape {
        let line = Along::new(line, meter)?;
        let mut at = STEP / 2.0;
        while at < line.length() {
            meter.charge(1)?;
            let (on, ahead) = (line.point(at), line.point(at + STEP / 2.0));
            at += STEP;
            let Some((x, y)) = unit(on, ahead) else { continue };
            for (side, found) in [0.5, -0.5].into_iter().zip(&mut found) {
                let by = side * width.get();
                found.extend(Point::new(on.x() - y * by, on.y() + x * by));
            }
        }
    }
    Ok(found)
}
