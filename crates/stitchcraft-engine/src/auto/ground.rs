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

use stitchcraft_core::{Budget, ElementId, Exhausted, Meter, Point};

use crate::design::{Element, Shape};
use crate::generators::satin::{BEND_OPEN, CLOSED_BENDS};
use crate::normalize::along::Along;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::{self, Polygon};
use crate::normalize::satin::{Shape as Recognized, recognize};

/// How much farther apart than the spacing the stitches of a line over a fill may lie outside a bend, in percent: 0.46 mm at
/// the automatic columns' 0.4 mm, with thread 0.4 mm wide.
const OPENED: &str = "15";

/// How far apart an edge is looked at, in millimetres.
const STEP: f64 = 0.5;

/// Opens the bends of the lines among `elements`, in the order they sew, that digitizing `made` with closed bends and that
/// lie over a fill sewn before them, unless they say themselves how far theirs open. The pieces of the base layer,
/// `base`, are no fill: they lie under everything. Each line has `budget`'s work, and so has each fill's area. A line
/// that needs more keeps its bends closed.
pub(super) fn opened(elements: &mut [Element], made: &BTreeSet<ElementId>, base: &[ElementId], budget: &Budget) {
    let asks =
        |element: &Element| made.contains(&element.id) && element.params.get(CLOSED_BENDS) == Some("true") && element.params.get(BEND_OPEN).is_none();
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

/// Whether one of the 2 edges of the line `element` lies on `fills` along half of its length or more: a border lies on its
/// patch with its inner edge alone. A unit of work for
/// each side of a fill's area that a place on an edge is compared with.
fn over(element: &Element, fills: &[(Envelope, Polygon)], meter: &mut Meter) -> Result<bool, Exhausted> {
    for edge in edges(element, meter)? {
        let mut covered = 0;
        let half = edge.len().div_ceil(2).max(1);
        for &place in &edge {
            for (_, part) in fills.iter().filter(|(bounds, _)| bounds.holds(place)) {
                meter.charge(u64::try_from(part.rings().map(<[_]>::len).sum::<usize>()).unwrap_or(u64::MAX))?;
                if part.covers(place) {
                    covered += 1;
                    break;
                }
            }
            if covered >= half {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Places [`STEP`] apart along each edge of the line `element`, at a unit of work each: its rails where its corners are
/// mitred, and otherwise half its width to each side of it, for making its rails again costs as much as making the column.
fn edges(element: &Element, meter: &mut Meter) -> Result<[Vec<Point>; 2], Exhausted> {
    let mut found = [Vec::new(), Vec::new()];
    let Shape::Stroke { path, width, .. } = &element.shape else { return Ok(found) };
    let shape = recognize(path, meter)?.shape;
    if let Ok(Recognized::Rails(satin)) = &shape {
        for (rail, found) in satin.rails.iter().zip(&mut found) {
            let rail = Along::new(rail, meter)?;
            let mut at = 0.0;
            while at <= rail.length() {
                meter.charge(1)?;
                found.push(rail.point(at));
                at += STEP;
            }
        }
    } else if let Ok(Recognized::CentreLine { line, .. }) = &shape {
        found = sides(&Along::new(line, meter)?, width.get(), meter)?;
    }
    Ok(found)
}

/// Places [`STEP`] apart along both edges of `line`, drawn `width` wide.
fn sides(line: &Along, width: f64, meter: &mut Meter) -> Result<[Vec<Point>; 2], Exhausted> {
    let mut found = [Vec::new(), Vec::new()];
    let (half, mut at) = (width / 2.0, 0.0);
    while let Some((x, y)) = line.way(at) {
        meter.charge(1)?;
        let on = line.point(at);
        for (by, found) in [half, -half].into_iter().zip(&mut found) {
            found.extend(Point::new(on.x() - y * by, on.y() + x * by));
        }
        at += STEP;
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_auto_236_a_line_s_edges_lie_half_its_width_to_each_side() {
        let p = |x: f64, y: f64| Point::new(x, y).unwrap();
        let points = [p(1.0, 2.0), p(1.72, 2.96), p(1.0, 2.96)];
        let mut meter = Budget::DEFAULT.meter();
        let line = Along::new(&points, &mut meter).unwrap();
        // Up a slope for 1.2 mm, and back along x for 0.72 mm.
        let wanted = [[(-0.2, 2.9), (0.1, 3.3), (0.4, 3.7), (1.42, 1.46)], [(2.2, 1.1), (2.5, 1.5), (2.8, 1.9), (1.42, 4.46)]];
        for (found, wanted) in sides(&line, 3.0, &mut meter).unwrap().iter().zip(wanted) {
            assert_eq!(found.len(), 4, "{found:?}");
            assert!(found.iter().zip(wanted).all(|(q, (x, y))| q.distance(p(x, y)) < 1e-9), "{found:?}, not {wanted:?}");
        }
    }
}
