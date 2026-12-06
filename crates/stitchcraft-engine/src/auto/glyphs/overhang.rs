//! Where a glyph's route adds no thread: near the parts of its outline a neighbour's thread can lie on (M15.8,
//! `REQ-FONT-055`; `docs/src/design/fonts.md` › Routing inside a glyph).
//!
//! **Why.** Script letters reach into their neighbours: a joining stroke runs left of the glyph's pen point or
//! right of its advance, where the letter before it or after it sews too. Measured on Pacifico at capitals
//! 25 mm tall, 38 of the 47 spots a route raised to the cap's level in a line lay where 2 glyphs overlap. A
//! glyph's route is decided from the glyph alone, which has no neighbour, so the place is told from the glyph
//! alone too: the glyph then still sews the same wherever it stands.
//!
//! **The rule.** A piece the route adds, a run joining 2 groups or a stretch sewn twice, is refused when a
//! stitch of it comes within [`REACH`] of the glyph's outline where that lies left of the pen point (x below 0
//! in the glyph's frame) or right of the advance. A glyph whose frame carries no advance is checked on its
//! left only. And a route that sews more thread than the glyph as digitized there, near those parts of its
//! outline, where it re-cuts a column that reaches past the advance, is not kept (`super::kept`).

use std::collections::BTreeSet;

use stitchcraft_core::{ElementId, Exhausted, Meter, Point};
use stitchcraft_plan::StitchPlan;
use stitchcraft_plan::plan::SewnStitch;

use super::inside::Join;
use crate::design::{Frame, Path};
use crate::normalize::stroke::flattened;

/// How near to the outline outside the glyph's advance a piece's stitches may come, in millimetres.
pub(crate) const REACH: f64 = 1.0;

/// The stretches of the outline of the glyph whose `frame` the module's rule keeps thread away from, in a
/// plan of the glyph alone whose (0, 0) lies at `middle` in the frame. A unit of `meter`'s work for each
/// stretch of the outline, flattened.
pub(crate) fn stretches(frame: &Frame, middle: Point, meter: &mut Meter) -> Result<Vec<(Point, Point)>, Exhausted> {
    let moved = |p: Point| Point::new(p.x() - middle.x(), p.y() - middle.y()).unwrap_or(p);
    Ok(overhanging(frame.outline(), frame.advance(), meter)?.into_iter().map(|(a, b)| (moved(a), moved(b))).collect())
}

/// The pieces `joins` of `plan`, a glyph sewn alone, that the module's rule refuses for `stretches`, those of
/// [`stretches`], by their ids. A unit of `meter`'s work for each stitch and pair of a stitch and a stretch
/// looked at.
pub(crate) fn refused(plan: &StitchPlan, joins: &[Join], stretches: &[(Point, Point)], meter: &mut Meter) -> Result<BTreeSet<ElementId>, Exhausted> {
    let mut refused = BTreeSet::new();
    let ids: BTreeSet<&ElementId> = joins.iter().map(|join| &join.id).collect();
    for stitch in plan.sewn_stitches() {
        meter.charge(1)?;
        let id = plan
            .blocks
            .get(stitch.block)
            .and_then(|block| block.stitches.get(stitch.index))
            .and_then(|entry| entry.origin.element)
            .and_then(|element| plan.elements.get(element.index()));
        let Some(id) = id.filter(|id| ids.contains(id)) else { continue };
        if refused.contains(id) {
            continue;
        }
        if within(&stitch, stretches, meter)? {
            refused.insert(id.clone());
        }
    }
    Ok(refused)
}

/// The thread `plan`, a glyph sewn alone, lays within [`REACH`] of `stretches`, those of [`stretches`], in
/// millimetres: the length of each stitch that comes that near. A unit of `meter`'s work for each stitch and
/// pair of a stitch and a stretch looked at.
pub(crate) fn near(plan: &StitchPlan, stretches: &[(Point, Point)], meter: &mut Meter) -> Result<f64, Exhausted> {
    let mut thread = 0.0;
    if stretches.is_empty() {
        return Ok(thread);
    }
    for stitch in plan.sewn_stitches() {
        meter.charge(1)?;
        if within(&stitch, stretches, meter)? {
            thread += stitch.from.distance(stitch.to);
        }
    }
    Ok(thread)
}

/// Whether `stitch` comes within [`REACH`] of one of `stretches`, a unit of `meter`'s work for each.
fn within(stitch: &SewnStitch, stretches: &[(Point, Point)], meter: &mut Meter) -> Result<bool, Exhausted> {
    for &(a, b) in stretches {
        meter.charge(1)?;
        if apart(stitch, a, b) < REACH * REACH {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The stretches of `outline`, flattened, that lie left of x = 0 or right of `advance`.
fn overhanging(outline: &Path, advance: Option<f64>, meter: &mut Meter) -> Result<Vec<(Point, Point)>, Exhausted> {
    let mut stretches = Vec::new();
    for subpath in &outline.subpaths {
        let points = flattened(subpath, meter)?;
        let closing = points.last().zip(points.first()).map(|(&a, &b)| (a, b));
        for (a, b) in points.windows(2).filter_map(|pair| pair.first().zip(pair.get(1))).map(|(&a, &b)| (a, b)).chain(closing) {
            meter.charge(1)?;
            stretches.extend(clipped(a, b, None, Some(0.0)));
            if let Some(advance) = advance {
                stretches.extend(clipped(a, b, Some(advance), None));
            }
        }
    }
    Ok(stretches)
}

/// The part of the line from `a` to `b` whose x lies above `low` and below `high`, where they are given.
fn clipped(a: Point, b: Point, low: Option<f64>, high: Option<f64>) -> Option<(Point, Point)> {
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    let dx = b.x() - a.x();
    for (bound, above) in [(low, true), (high, false)] {
        let Some(bound) = bound else { continue };
        // The part on the side of `bound` the stretch keeps: x > bound when `above`, x < bound else.
        let keeps = |x: f64| if above { x > bound } else { x < bound };
        match (keeps(a.x()), keeps(b.x())) {
            (true, true) => {}
            (false, false) => return None,
            (inside, _) => {
                let t = (bound - a.x()) / dx;
                if inside { t1 = t1.min(t) } else { t0 = t0.max(t) }
            }
        }
    }
    let at = |t: f64| Point::new(a.x() + (b.x() - a.x()) * t, a.y() + (b.y() - a.y()) * t).ok();
    (t0 <= t1).then(|| at(t0).zip(at(t1))).flatten()
}

/// The square of the least distance between `stitch` and the stretch from `a` to `b`: 0 where they cross.
fn apart(stitch: &SewnStitch, a: Point, b: Point) -> f64 {
    let (p, q) = (stitch.from, stitch.to);
    if crosses(p, q, a, b) {
        return 0.0;
    }
    [to_line(p, a, b), to_line(q, a, b), to_line(a, p, q), to_line(b, p, q)].into_iter().fold(f64::INFINITY, f64::min)
}

/// The square of the distance from `p` to the line from `a` to `b`.
fn to_line(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 { (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (a.x() + dx * t - p.x(), a.y() + dy * t - p.y());
    x * x + y * y
}

/// Whether the lines from `p` to `q` and from `a` to `b` cross, their ends apart.
fn crosses(p: Point, q: Point, a: Point, b: Point) -> bool {
    let side = |o: Point, u: Point, v: Point| (u.x() - o.x()) * (v.y() - o.y()) - (u.y() - o.y()) * (v.x() - o.x());
    let (d1, d2, d3, d4) = (side(a, b, p), side(a, b, q), side(p, q, a), side(p, q, b));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}
