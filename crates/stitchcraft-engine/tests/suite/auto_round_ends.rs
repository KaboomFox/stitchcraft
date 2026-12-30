//! A line drawn with round caps ends round (`REQ-AUTO-282`, M13.81), and a satin column whose `round_ends` says so
//! (`REQ-SAT-038`), as they sew.
//!
//! Design: `docs/src/design/image-to-embroidery.md` › Lines, and `docs/src/design/algorithms/satin.md` › Round ends.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::math::{hypot, sin_cos};
use stitchcraft_core::{Budget, Code, Point};
use stitchcraft_engine::PlanOutcome;
use stitchcraft_engine::auto::{CORNERS_MITRED, digitized};
use stitchcraft_engine::design::{Cap, Design, DesignSettings, Element};
use stitchcraft_plan::Role;
use stitchcraft_testkit::designs::{BLUE, RED, along, capped, fill, on_the_edge, outlined, planned, polylines, widened};

type Pt = (f64, f64);

/// A satin column's setting that this file is about.
const ROUND_ENDS: &str = "round_ends";

/// An automatic line `wide` mm wide along `points`, with `cap` and `params`.
fn line(id: &str, points: &[Pt], wide: f64, cap: Cap, params: &[(&str, &str)]) -> Element {
    on_the_edge(outlined(capped(widened(along(id, polylines(&[points]), &RED, params), wide), cap)))
}

/// Which ends each column that digitizing makes of `elements` has round, in the order they sew.
fn round(elements: Vec<Element>) -> Vec<(String, Option<String>)> {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let (made, _) = digitized(&design, &Budget::DEFAULT);
    let columns = made.iter().filter(|element| element.params.get("satin_column") == Some("true"));
    columns.map(|element| (element.id.to_string(), element.params.get(ROUND_ENDS).map(str::to_string))).collect()
}

fn named(ends: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
    ends.iter().map(|(id, round)| ((*id).to_string(), round.map(str::to_string))).collect()
}

/// The needle points of `outcome`, those of the top stitches alone when `top`.
fn needles(outcome: &PlanOutcome, top: bool) -> Vec<Point> {
    let plan = outcome.plan.as_ref().unwrap_or_else(|| panic!("{:?}", outcome.diagnostics));
    plan.sewn_stitches().iter().filter(|stitch| !top || stitch.role == Role::Top).flat_map(|stitch| [stitch.from, stitch.to]).collect()
}

/// How far the farthest of `points` lies outside the line from `from` to `to`, `half` mm to each side with round ends.
fn past(points: &[Point], (from, to): (Pt, Pt), half: f64) -> f64 {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let out = |p: &Point| {
        let t = (((p.x() - from.0) * dx + (p.y() - from.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        hypot(p.x() - from.0 - t * dx, p.y() - from.1 - t * dy) - half
    };
    points.iter().map(out).fold(f64::MIN, f64::max)
}

#[test]
fn req_auto_282_a_line_with_round_caps_sews_no_needle_point_outside_its_half_circles() {
    let (from, to) = ((10.0, 10.0), (30.0, 18.0));
    for wide in [2.0, 3.5, 5.6] {
        let sewn = |cap: Cap| past(&needles(&planned(vec![line("line", &[from, to], wide, cap, &[])]), false), (from, to), wide / 2.0);
        // A corner of a square end lies 0.41 of half the width past the circle.
        assert!(sewn(Cap::Square) > 0.35 * wide / 2.0, "{wide} mm wide, square: {:.2}", sewn(Cap::Square));
        assert!(sewn(Cap::Round) < 0.08, "{wide} mm wide, round: {:.2} mm past", sewn(Cap::Round));
    }
}

#[test]
fn req_auto_282_a_round_end_reaches_as_far_as_its_cap_and_is_covered() {
    let outcome = planned(vec![line("line", &[(10.0, 10.0), (30.0, 10.0)], 4.0, Cap::Round, &[])]);
    let top = needles(&outcome, true);
    let (left, right) = (top.iter().map(|p| p.x()).fold(f64::MAX, f64::min), top.iter().map(|p| p.x()).fold(f64::MIN, f64::max));
    assert!((8.0..8.15).contains(&left) && (31.85..=32.0).contains(&right), "from {left:.2} to {right:.2}");
    // From the foot of the end to its tip, no 2 neighbouring needle points of one side lie farther apart along the line than the spacing.
    for side in [1.0, -1.0] {
        let mut end: Vec<f64> = top.iter().filter(|p| p.x() < 12.0 && (p.y() - 10.0) * side > 0.1).map(|p| p.x()).collect();
        end.sort_by(f64::total_cmp);
        assert!(end.windows(2).all(|pair| pair[1] - pair[0] < 0.9), "{end:?}");
    }
}

#[test]
fn req_auto_282_only_a_round_cap_that_shows_is_round() {
    let points = [(10.0, 10.0), (30.0, 10.0)];
    let one = |cap: Cap, params: &[(&str, &str)]| round(vec![line("line", &points, 3.0, cap, params)]);
    assert_eq!(one(Cap::Round, &[]), named(&[("line", Some("both"))]));
    assert_eq!((one(Cap::Square, &[]), one(Cap::Butt, &[])), (named(&[("line", None)]), named(&[("line", None)])));
    // The line's own setting goes before its caps, either way.
    assert_eq!(one(Cap::Round, &[(ROUND_ENDS, "none")]), named(&[("line", None)]));
    assert_eq!(one(Cap::Butt, &[(ROUND_ENDS, "end")]), named(&[("line", Some("end"))]));
    // An end cut away under a shape sewn after it has no cap.
    let box_over = |x: f64| on_the_edge(outlined(fill("box", &[&[(x, 0.0), (x + 20.0, 0.0), (x + 20.0, 20.0), (x, 20.0)]], &BLUE, &[])));
    let under = |x: f64| round(vec![line("line", &points, 3.0, Cap::Round, &[]), box_over(x)]);
    assert_eq!(under(24.0), named(&[("line", Some("start"))]));
    assert_eq!(under(-4.0), named(&[("line", Some("end"))]));
    // A closed line has no end.
    let mut ring = line("ring", &[(10.0, 10.0), (30.0, 10.0), (20.0, 25.0)], 3.0, Cap::Round, &[]);
    if let stitchcraft_engine::design::Shape::Stroke { path, .. } = &mut ring.shape {
        path.subpaths[0].closed = true;
    }
    assert_eq!(round(vec![ring]), named(&[("ring", None)]));
}

#[test]
fn req_auto_282_a_line_with_corners_is_round_at_its_own_ends_alone() {
    let points = [(5.0, 5.0), (25.0, 5.0), (25.0, 25.0), (45.0, 25.0)];
    // Its corners mitred, it is one column.
    assert_eq!(round(vec![line("line", &points, 3.0, Cap::Round, &[])]), named(&[("line", Some("both"))]));
    // With a column for each leg, the first starts the line and the last ends it.
    let legs =
        |wide: f64, round_ends: &str| round(vec![line("line", &points, wide, Cap::Butt, &[(CORNERS_MITRED, "false"), (ROUND_ENDS, round_ends)])]);
    assert_eq!(legs(3.0, "both"), named(&[("line~leg1", Some("start")), ("line~leg2", None), ("line~leg3", Some("end"))]));
    assert_eq!(legs(3.0, "end"), named(&[("line~leg1", None), ("line~leg2", None), ("line~leg3", Some("end"))]));
    // A narrower line's legs sew back from its far end, each turned round.
    assert_eq!(legs(1.4, "both"), named(&[("line~leg3", Some("start")), ("line~leg2", None), ("line~leg1", Some("end"))]));
    assert_eq!(legs(1.4, "start"), named(&[("line~leg3", None), ("line~leg2", None), ("line~leg1", Some("end"))]));
}

#[test]
fn req_auto_282_a_line_that_comes_back_to_its_start_stays_square_across() {
    // A loop drawn open, its last point on its first: the rungs of one end lie on the other end's rails too. In the
    // experiment a rung found the wrong one, and stitches ran along the line for 31 mm.
    let points: Vec<Pt> =
        (0..=48).map(|k| f64::from(k) * std::f64::consts::TAU / 48.0).map(sin_cos).map(|(sin, cos)| (25.0 + 12.0 * sin, 25.0 - 15.0 * cos)).collect();
    let outcome = planned(vec![line("loop", &points, 3.0, Cap::Round, &[])]);
    let lean: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::SatinStitchesLean).collect();
    assert!(lean.is_empty(), "{lean:?}");
    let longest =
        outcome.plan.as_ref().unwrap().sewn_stitches().iter().filter(|s| s.role == Role::Top).map(|s| s.from.distance(s.to)).fold(0.0, f64::max);
    assert!(longest < 3.6, "a stitch of {longest:.2} mm");
}

#[test]
fn req_sat_038_a_drawn_column_ends_round_where_its_setting_says_with_its_underlay_inside() {
    // 2 rails 4 mm apart, 24 mm long, with every underlay.
    let settings = [("satin_column", "true"), ("contour_underlay", "true"), ("zigzag_underlay", "true"), ("center_walk_underlay", "true")];
    let column = |round_ends: &str| {
        let params: Vec<(&str, &str)> = settings.into_iter().chain([(ROUND_ENDS, round_ends)]).collect();
        needles(&planned(vec![along("satin", polylines(&[&[(8.0, 8.0), (32.0, 8.0)], &[(8.0, 12.0), (32.0, 12.0)]]), &RED, &params)]), false)
    };
    let middle = ((10.0, 10.0), (30.0, 10.0));
    let outside = |points: &[Point], left: bool| {
        let end: Vec<Point> = points.iter().copied().filter(|p| (p.x() < 20.0) == left).collect();
        past(&end, middle, 2.0) > 0.08
    };
    for (round_ends, square) in [("none", [true, true]), ("start", [false, true]), ("end", [true, false]), ("both", [false, false])] {
        let points = column(round_ends);
        assert_eq!([outside(&points, true), outside(&points, false)], square, "{round_ends}");
    }
}

#[test]
fn req_sat_038_an_end_is_round_where_push_compensation_puts_it() {
    let params = [("satin_column", "true"), (ROUND_ENDS, "both"), ("push_compensation_mm", "2 -3")];
    let points =
        needles(&planned(vec![along("satin", polylines(&[&[(8.0, 8.0), (32.0, 8.0)], &[(8.0, 12.0), (32.0, 12.0)]]), &RED, &params)]), false);
    // 2 mm shorter at its start and 3 mm longer at its end.
    assert!(past(&points, ((12.0, 10.0), (33.0, 10.0)), 2.0) < 0.08);
    assert!(points.iter().any(|p| p.x() < 10.15) && points.iter().any(|p| p.x() > 34.85));
}
