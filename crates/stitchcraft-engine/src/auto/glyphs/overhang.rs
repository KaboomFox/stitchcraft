//! Where a glyph's route adds no thread: near the parts of its outline a neighbour's thread can lie on (M15.8,
//! `REQ-FONT-055`; `docs/src/design/fonts.md` › Routing inside a glyph).
//!
//! **Why.** Script letters reach into their neighbours: a joining stroke runs left of the glyph's pen point or
//! right of its advance, where the letter before it or after it sews too. Measured on Pacifico at capitals
//! 25 mm tall, 38 of the 47 spots a route raised to the cap's level in a line lay where 2 glyphs overlap. A
//! glyph's route is decided from the glyph alone, which has no neighbour, so the place is told from the glyph
//! alone too: the glyph then still sews the same wherever it stands.
//!
//! **The rule.** A piece the route adds, a run joining 2 groups or a stretch it runs under, is refused when a
//! stitch of it comes within [`REACH`] of the glyph's outline where that lies left of the pen point (x below 0
//! in the glyph's frame) or right of the advance. A glyph whose frame carries no advance is checked on its
//! left only. And a route that sews more thread than the glyph as digitized there, near those parts of its
//! outline, where it re-cuts a column that reaches past the advance, is not kept (`super::kept`).

use std::collections::BTreeSet;

use stitchcraft_core::{ElementId, Exhausted, Meter, Point};
use stitchcraft_plan::StitchPlan;
use stitchcraft_plan::plan::SewnStitch;

use super::inside::Join;
use crate::auto::corners::crosses;
use crate::design::{Frame, Path};
use crate::normalize::stroke::{distance_to_segment, flattened};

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
        if apart(stitch, a, b) < REACH {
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

/// The least distance between `stitch` and the stretch from `a` to `b`: 0 where they cross.
fn apart(stitch: &SewnStitch, a: Point, b: Point) -> f64 {
    let (p, q) = (stitch.from, stitch.to);
    if crosses(a, b, p, q) {
        return 0.0;
    }
    [distance_to_segment(p, a, b), distance_to_segment(q, a, b), distance_to_segment(a, p, q), distance_to_segment(b, p, q)]
        .into_iter()
        .fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use stitchcraft_core::Budget;
    use stitchcraft_plan::plan::Role;

    use super::*;
    use crate::design::{Segment, Subpath};

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    fn stitch(from: Point, to: Point) -> SewnStitch {
        SewnStitch { block: 0, index: 0, from, to, role: Role::Top, from_role: Role::Top }
    }

    /// A stretch's 2 ends, each its x and y.
    type Ends = ((f64, f64), (f64, f64));

    fn near_each(got: &[(Point, Point)], want: &[Ends]) {
        assert_eq!(got.len(), want.len(), "{got:?}");
        for (&(a, b), &((ax, ay), (bx, by))) in got.iter().zip(want) {
            for (have, (x, y)) in [(a, (ax, ay)), (b, (bx, by))] {
                assert!((have.x() - x).abs() < 1e-9 && (have.y() - y).abs() < 1e-9, "{got:?} against {want:?}");
            }
        }
    }

    /// A glyph's outline, a triangle from (-1.5, -4) to (3.5, -6) to (6.5, -1): it reaches left of its pen
    /// point and right of an advance of 5.
    fn frame() -> Frame {
        let segments = vec![Segment::Line(p(3.5, -6.0)), Segment::Line(p(6.5, -1.0))];
        let outline = Path { subpaths: vec![Subpath { start: p(-1.5, -4.0), segments, closed: true }] };
        Frame::at(p(40.0, 30.0), Arc::new(outline))
    }

    #[test]
    fn req_font_055_the_stretches_left_of_the_pen_point_and_right_of_the_advance_move_with_the_middle() {
        let mut meter = Budget::DEFAULT.meter();
        let middle = p(2.5, -3.25);
        // Left of x = 0: A to (0, -4.6) and (0, -3.4375) back to A. Right of 5: (5, -3.5) to C and C to
        // (5, -1.5625). Each moved by the middle.
        let both = stretches(&frame().with_advance(5.0), middle, &mut meter).unwrap();
        // The flattened ring ends on its start, so its closing stretch is that point alone, left of x = 0.
        let left = [((-4.0, -0.75), (-2.5, -1.35)), ((-2.5, -0.1875), (-4.0, -0.75)), ((-4.0, -0.75), (-4.0, -0.75))];
        let right = [((2.5, -0.25), (4.0, 2.25)), ((4.0, 2.25), (2.5, 1.6875))];
        near_each(&both, &[left[0], right[0], left[1], right[1], left[2]]);
        near_each(&stretches(&frame(), middle, &mut meter).unwrap(), &left);
    }

    #[test]
    fn req_font_055_a_stretch_is_clipped_to_the_side_of_its_bound_and_dropped_on_it() {
        let (a, b) = (p(-3.0, 5.0), p(5.0, 9.0));
        // Below 0: up to a 3/8 of the way. Above 3: from 3/4 of the way. Both: the stretch between.
        near_each(&[clipped(a, b, None, Some(0.0)).unwrap()], &[((-3.0, 5.0), (0.0, 6.5))]);
        near_each(&[clipped(a, b, Some(3.0), None).unwrap()], &[((3.0, 8.0), (5.0, 9.0))]);
        near_each(&[clipped(b, a, None, Some(0.0)).unwrap()], &[((0.0, 6.5), (-3.0, 5.0))]);
        near_each(&[clipped(b, a, Some(3.0), None).unwrap()], &[((5.0, 9.0), (3.0, 8.0))]);
        near_each(&[clipped(a, b, Some(-1.0), Some(3.0)).unwrap()], &[((-1.0, 6.0), (3.0, 8.0))]);
        near_each(&[clipped(a, b, Some(-7.0), None).unwrap()], &[((-3.0, 5.0), (5.0, 9.0))]);
        assert_eq!(clipped(a, b, Some(5.0), None), None, "its end on the bound");
        assert_eq!(clipped(a, b, None, Some(-3.0)), None, "its start on the bound");
        assert_eq!(clipped(a, b, Some(3.0), Some(-1.0)), None, "bounds that leave nothing");
        near_each(&[clipped(a, b, Some(1.0), Some(1.0)).unwrap()], &[((1.0, 7.0), (1.0, 7.0))]);
        // An edge lying on the bound is not past it.
        assert_eq!(clipped(p(0.0, 3.0), p(0.0, 7.0), None, Some(0.0)), None);
        near_each(&[clipped(p(-0.5, 3.0), p(-0.5, 7.0), None, Some(0.0)).unwrap()], &[((-0.5, 3.0), (-0.5, 7.0))]);
    }

    #[test]
    fn req_font_055_a_stitch_lies_from_a_stretch_by_its_nearest_points_and_none_where_they_cross() {
        let (a, b) = (p(4.0, 8.25), p(9.0, 8.25));
        // Its start nearest, then its end, then the stretch's start, then its end.
        let close = |got: f64, want: f64| assert!((got - want).abs() < 1e-12, "{got} against {want}");
        close(apart(&stitch(p(5.5, 6.75), p(3.25, 3.5)), a, b), 1.5);
        close(apart(&stitch(p(3.25, 3.5), p(5.5, 6.75)), a, b), 1.5);
        close(apart(&stitch(p(2.75, 9.5), p(2.75, 3.0)), a, b), 1.25);
        close(apart(&stitch(p(10.75, 9.5), p(10.75, 3.0)), a, b), 1.75);
        assert_eq!(apart(&stitch(p(6.0, 5.5), p(7.0, 10.0)), a, b), 0.0, "crossing");
    }

    #[test]
    fn req_font_055_a_stitch_is_near_a_stretch_under_the_reach_only() {
        let mut meter = Budget::DEFAULT.meter();
        let far = (p(-6.0, -3.0), p(-4.0, -7.0));
        let stretch = (p(4.0, 8.25), p(9.0, 8.25));
        // The stitch's start lies straight under the stretch's middle, y below it.
        let at = |y: f64| stitch(p(6.5, y), p(6.5, y - 5.25));
        assert!(!within(&at(7.25), &[far, stretch], &mut meter).unwrap(), "at the reach");
        assert!(within(&at(7.5), &[far, stretch], &mut meter).unwrap(), "under it");
        assert!(!within(&at(7.0), &[far, stretch], &mut meter).unwrap(), "past it");
        assert!(!within(&at(7.5), &[far], &mut meter).unwrap());
        assert!(!within(&at(7.5), &[], &mut meter).unwrap());
    }
}
