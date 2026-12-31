//! Manual stitch's conformance cases (`REQ-RUN-006`, `REQ-RUN-008`, `REQ-RUN-014`, `REQ-FIN-004`), `SC-W0403` and `SC-W0404`, through
//! the engine's public API.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used)]

use proptest::prelude::*;
use stitchcraft_core::{Budget, Code, Mm, Point};
use stitchcraft_engine::common::CommonParams;
use stitchcraft_engine::design::{Path, Segment, Subpath};
use stitchcraft_engine::generators::Stitched;
use stitchcraft_engine::generators::manual::manual_stitch;
use stitchcraft_engine::generators::passes::RepeatParams;
use stitchcraft_params::ParamSet;
use stitchcraft_plan::Role;
use stitchcraft_testkit::designs::{RED, along, line, messages as said, planned, planned_with, polylines, shape_of};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// `path` sewn by hand with `settings` (Ink/Stitch keys and values) and the shortest stitch `min`.
fn sew(path: &Path, settings: &[(&str, &str)], min: f64) -> Stitched {
    let set: ParamSet = settings.iter().copied().collect();
    let longest = CommonParams::from_set(&set).unwrap().params.max_stitch_length_mm;
    let passes = RepeatParams::from_set(&set).unwrap().params;
    manual_stitch(path, longest, &passes, Mm::new(min).unwrap(), &mut Budget::DEFAULT.meter()).unwrap()
}

/// One open subpath of straight lines through `points`.
fn lines(points: &[(f64, f64)]) -> Path {
    let (first, rest) = points.split_first().unwrap();
    Path {
        subpaths: vec![Subpath { start: p(first.0, first.1), segments: rest.iter().map(|q| Segment::Line(p(q.0, q.1))).collect(), closed: false }],
    }
}

fn messages(stitched: &Stitched) -> Vec<String> {
    stitched.warnings.iter().map(ToString::to_string).collect()
}

#[test]
fn req_run_006_manual_stitch_puts_a_needle_on_every_node() {
    // Lines and a curve: the curve's control points are not stitched. Closed: back to the start.
    let path = Path {
        subpaths: vec![Subpath {
            start: p(0.0, 0.0),
            segments: vec![Segment::Line(p(3.0, 0.0)), Segment::Line(p(3.0, 0.0)), Segment::Cubic(p(9.0, 9.0), p(-9.0, 9.0), p(3.0, 4.0))],
            closed: true,
        }],
    };
    let sewn = sew(&path, &[], 0.3);
    assert_eq!(sewn.runs, [vec![p(0.0, 0.0), p(3.0, 0.0), p(3.0, 4.0), p(0.0, 0.0)]]);
    assert!(sewn.warnings.is_empty());
    // A stitch longer than the longest is split evenly; repeats do not apply; bean stitch does.
    let long = sew(&lines(&[(0.0, 0.0), (10.0, 0.0)]), &[("max_stitch_length_mm", "3"), ("repeats", "3")], 0.3);
    assert_eq!(long.runs, [vec![p(0.0, 0.0), p(2.5, 0.0), p(5.0, 0.0), p(7.5, 0.0), p(10.0, 0.0)]]);
    let bean = sew(&lines(&[(0.0, 0.0), (2.0, 0.0)]), &[("bean_stitch_repeats", "1")], 0.3);
    assert_eq!(bean.runs, [vec![p(0.0, 0.0), p(2.0, 0.0), p(0.0, 0.0), p(2.0, 0.0)]]);
}

/// The stretches between consecutive `marks` along the x axis that `run` sews 3 times: those a bean stitch
/// of 1 makes bold.
fn bold(run: &[Point], marks: &[f64]) -> Vec<(f64, f64)> {
    let times =
        |a: f64, b: f64| run.windows(2).filter(|s| (s[0].x().min(s[1].x()) - a).abs() < 1e-9 && (s[0].x().max(s[1].x()) - b).abs() < 1e-9).count();
    marks.windows(2).map(|w| (w[0], w[1])).filter(|&(a, b)| times(a, b) == 3).collect()
}

#[test]
fn req_run_006_every_node_ink_stitch_lists_takes_a_step_of_the_bean_list() {
    // Ink/Stitch lists the end of a split stitch twice, and its bean stitch takes a step of the list for
    // each node it lists, with no stitch where the needle already is. Nodes 0, 10 and 20 mm, a 3 mm longest
    // stitch and bean "1 0": 0 to 2.5, 5 to 7.5, 12.5 to 15 and 17.5 to 20 are bold.
    let marks: Vec<f64> = (0..=8).map(|k| 2.5 * f64::from(k)).collect();
    let split = sew(&lines(&[(0.0, 0.0), (10.0, 0.0), (20.0, 0.0)]), &[("max_stitch_length_mm", "3"), ("bean_stitch_repeats", "1 0")], 0.3);
    assert_eq!(bold(&split.runs[0], &marks), [(0.0, 2.5), (5.0, 7.5), (12.5, 15.0), (17.5, 20.0)]);
    // A node drawn twice is listed twice: both stitches are bold.
    let twice = Path {
        subpaths: vec![Subpath {
            start: p(0.0, 0.0),
            segments: vec![Segment::Line(p(10.0, 0.0)), Segment::Line(p(10.0, 0.0)), Segment::Line(p(20.0, 0.0))],
            closed: false,
        }],
    };
    let sewn = sew(&twice, &[("bean_stitch_repeats", "1 0")], 0.3);
    assert_eq!(bold(&sewn.runs[0], &[0.0, 10.0, 20.0]), [(0.0, 10.0), (10.0, 20.0)]);
    assert!(sewn.warnings.is_empty());
    // A node too near the one before is left out, and takes its step: the stitch after it is bold, as in
    // Ink/Stitch, whose plan leaves out the short stitches after its bean stitch.
    let near = sew(&lines(&[(0.0, 0.0), (0.1, 0.0), (5.0, 0.0), (10.0, 0.0)]), &[("bean_stitch_repeats", "1 0")], 0.3);
    assert_eq!(bold(&near.runs[0], &[0.0, 5.0, 10.0]), [(5.0, 10.0)]);
}

#[test]
fn req_run_006_a_longest_stitch_of_zero_or_less_sews_every_stitch_as_drawn() {
    // Ink/Stitch reads 0 and below as "no maximum", so a file that says so is not cut into short stitches.
    let path = lines(&[(0.0, 0.0), (10.0, 0.0), (10.0, 5.0)]);
    for raw in ["0", "-1", ""] {
        let sewn = sew(&path, &[("max_stitch_length_mm", raw)], 0.3);
        assert_eq!(sewn.runs, [vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 5.0)]], "{raw:?}");
        assert!(sewn.warnings.is_empty(), "{raw:?}");
    }
    let set: ParamSet = [("max_stitch_length_mm", "0")].into_iter().collect();
    let read = CommonParams::from_set(&set).unwrap();
    assert_eq!((read.params.max_stitch_length_mm, read.warnings.len()), (None, 0));
}

#[test]
fn req_run_008_no_hand_placed_stitch_is_shorter_than_the_shortest_stitch() {
    let sewn = sew(&lines(&[(0.0, 0.0), (0.1, 0.0), (5.0, 0.0), (5.2, 0.0)]), &[], 0.3);
    // (0.1, 0) is too close to the start; (5, 0) too close to the last point, which stays.
    assert_eq!(sewn.runs, [vec![p(0.0, 0.0), p(5.2, 0.0)]]);
    assert_eq!(sewn.warnings.len(), 1);
}

#[test]
fn req_run_014_a_finished_design_sews_every_stitch_it_is_drawn_with() {
    // A knot of 0.2 mm and 0.1 mm stitches, one in place, 3 long ones, and a second part 1 mm on.
    let knot = [(0.0, 0.0), (0.2, 0.0), (0.0, 0.0), (0.1, 0.0), (0.1, 0.0), (3.0, 0.0), (6.0, 1.0), (9.0, 0.0)];
    let part = [(10.0, 0.0), (10.1, 0.0), (12.0, 0.0)];
    let design = |more: &[(&str, &str)]| {
        let settings = [&[("stroke_method", "manual_stitch"), ("keep_stitches", "true")], more].concat();
        planned(vec![along("bought", polylines(&[&knot, &part]), &RED, &settings)])
    };
    let sewn = design(&[]);
    assert_eq!(shape_of(&sewn), "J S8 J S3", "{:?}", said(&sewn));
    assert!(sewn.diagnostics.is_empty(), "{:?}", said(&sewn));
    let plan = sewn.plan.unwrap();
    let places: Vec<Point> = plan.stitches().filter(|s| s.origin.role == Role::Kept).map(|s| s.at).collect();
    let moved = |points: &[(f64, f64)]| points.iter().map(|q| p(q.0 - points[0].0, q.1 - points[0].1)).collect::<Vec<_>>();
    let from = |points: &[Point]| points.iter().map(|q| p(q.x() - points[0].x(), q.y() - points[0].y())).collect::<Vec<_>>();
    let near = |a: &[Point], b: &[Point]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.distance(*b) < 1e-9);
    assert!(near(&from(&places[..8]), &moved(&knot)) && near(&from(&places[8..]), &moved(&part)), "{places:?}");
    // A bean stitch, a longest stitch and a shortest one change nothing. Lock stitches come only where they are forced.
    let set = design(&[("bean_stitch_repeats", "1"), ("max_stitch_length_mm", "1"), ("min_stitch_length_mm", "2")]);
    assert_eq!(set.plan.unwrap(), plan);
    assert_eq!(shape_of(&design(&[("force_lock_stitches", "true")])), "J L4 S8 L4 J L4 S3 L4");
    // Without it the short stitches go, and the second part is sewn straight on.
    let drawn = planned(vec![along("drawn", polylines(&[&knot, &part]), &RED, &[("stroke_method", "manual_stitch")])]);
    assert_eq!(shape_of(&drawn), "J S6");
    // Another stitch type has no such setting.
    let running = planned(vec![line("line", (0.0, 0.0), 10.0, &RED, &[("keep_stitches", "true")])]);
    assert_eq!(shape_of(&running), "J L4 S5 L4");
}

#[test]
fn req_run_014_the_needle_jumps_to_a_finished_design_and_from_it() {
    let kept = |id: &str, from: f64| {
        along(id, polylines(&[&[(from, 0.0), (from + 5.0, 0.0)]]), &RED, &[("stroke_method", "manual_stitch"), ("keep_stitches", "true")])
    };
    let sewn =
        planned(vec![line("a", (0.0, 0.0), 10.0, &RED, &[]), kept("bought", 11.0), kept("next", 16.5), line("b", (22.0, 0.0), 10.0, &RED, &[])]);
    assert_eq!(shape_of(&sewn), "J L4 S5 L4 J S2 J S2 J L4 S5 L4");
    // One longer than the machine sews is split, and stays the design's.
    let long = planned(vec![along(
        "bought",
        polylines(&[&[(0.0, 0.0), (20.0, 0.0)]]),
        &RED,
        &[("stroke_method", "manual_stitch"), ("keep_stitches", "true")],
    )]);
    assert_eq!(shape_of(&long), "J S3");
}

#[test]
fn req_fin_004_a_finished_design_keeps_its_stitches_to_the_last_tenth_wherever_it_lies() {
    // 7.1 by 4.3 mm in steps of 0.1 mm: its middle lies halfway between 2 steps both ways.
    let steps = [(0, 0), (3, 8), (2, 13), (-5, 22), (24, -40), (30, 1), (17, 29), (-8, -30), (8, 0)];
    let moves = |plan: &stitchcraft_plan::StitchPlan| {
        let at: Vec<(i32, i32)> = plan.stitches().filter(|s| s.origin.role == Role::Kept).map(|s| s.at.to_tenths().unwrap()).collect();
        at.windows(2).map(|w| (w[1].0 - w[0].0, w[1].1 - w[0].1)).collect::<Vec<_>>()
    };
    let centred = |elements| planned_with(elements, stitchcraft_engine::design::DesignSettings::default());
    for (x, y) in [(0.0, 0.0), (0.05, 0.05), (12.345, -7.89), (100.0 / 3.0, 25.4 / 72.0)] {
        let mut at = (0, 0);
        let points: Vec<(f64, f64)> = steps
            .iter()
            .map(|step| {
                at = (at.0 + step.0, at.1 + step.1);
                (x + f64::from(at.0) / 10.0, y + f64::from(at.1) / 10.0)
            })
            .collect();
        let bought = along("bought", polylines(&[&points]), &RED, &[("stroke_method", "manual_stitch"), ("keep_stitches", "true")]);
        let sewn = centred(vec![bought.clone()]).plan.unwrap();
        assert_eq!(moves(&sewn), steps[1..], "at {x}, {y}");
        let around = stitchcraft_core::Rect::around(sewn.stitches().map(|s| s.at)).unwrap();
        assert!(around.center().x().abs() <= 0.0501 && around.center().y().abs() <= 0.0501, "{around:?}");
        // Beside a line, which moves the middle.
        assert_eq!(moves(&centred(vec![line("a", (0.0, 40.0), 10.03, &RED, &[]), bought]).plan.unwrap()), steps[1..]);
    }
}

#[test]
fn diag_sc_w0403_hand_placed_stitches_shorter_than_the_shortest_stitch_are_named() {
    let one = sew(&lines(&[(0.0, 0.0), (0.1, 0.0), (5.0, 0.0)]), &[], 0.3);
    assert_eq!(
        messages(&one),
        ["warning SC-W0403: A hand-placed stitch is 0.1 mm long, shorter than the shortest stitch (0.3 mm), so a needle point is left out."]
    );
    let two = sew(&lines(&[(0.0, 0.0), (0.1, 0.0), (5.0, 0.0), (5.25, 0.0), (9.0, 0.0)]), &[], 0.3);
    assert_eq!(
        messages(&two),
        [
            "warning SC-W0403: 2 hand-placed stitches are shorter than the shortest stitch (0.3 mm), the shortest 0.1 mm long, so a needle point of each is left out."
        ]
    );
    assert_eq!(two.warnings[0].code, Code::HandStitchTooShort);
    // Too small for even one stitch, or a single point: SC-W0401, as for the running stitch.
    let tiny = sew(&lines(&[(0.0, 0.0), (0.2, 0.0)]), &[], 0.3);
    assert_eq!(
        messages(&tiny),
        ["warning SC-W0401: A part of the stroke is 0.2 mm long, shorter than the shortest stitch (0.3 mm), so it is not stitched."]
    );
    let point = sew(&lines(&[(4.0, 4.0), (4.0, 4.0)]), &[], 0.3);
    assert_eq!(messages(&point), ["warning SC-W0401: A part of the stroke is a single point, so it is not stitched."]);
    // Long enough, but curled up: a closed square 0.2 mm across.
    let square = Path {
        subpaths: vec![Subpath {
            start: p(0.0, 0.0),
            segments: vec![Segment::Line(p(0.2, 0.0)), Segment::Line(p(0.2, 0.2)), Segment::Line(p(0.0, 0.2))],
            closed: true,
        }],
    };
    assert_eq!(
        messages(&sew(&square, &[], 0.3)),
        [
            "warning SC-W0401: A part of the stroke is 0.8 mm long, but all of it lies within the shortest stitch (0.3 mm) of its ends, so it is not stitched."
        ]
    );
}

#[test]
fn diag_sc_w0404_hand_placed_stitches_kept_longer_than_the_longest_are_named() {
    // A longest stitch of 0.2 mm under a shortest of 0.3 mm: a 1 mm stitch is split into 3 parts of 0.33 mm,
    // not the 5 the longest asks for, and the warning says so.
    let hint = "Set `max_stitch_length_mm` to at least twice the shortest stitch, 0.6 mm.";
    let three = sew(&lines(&[(0.0, 0.0), (1.0, 0.0)]), &[("max_stitch_length_mm", "0.2")], 0.3);
    assert_eq!(three.runs[0].len(), 4, "3 stitches");
    assert_eq!(
        messages(&three),
        [
            "warning SC-W0404: 3 hand-placed stitches are sewn longer than `max_stitch_length_mm` (0.2 mm), up to 0.33 mm: splitting them would sew stitches shorter than the shortest stitch (0.3 mm)."
        ]
    );
    assert_eq!(three.warnings[0].fix.as_ref().map(|f| f.describe()).as_deref(), Some(hint));
    // A stitch just over the longest, which 2 parts would make too short, is sewn as drawn.
    let one = sew(&lines(&[(0.0, 0.0), (0.55, 0.0), (1.55, 0.0)]), &[("max_stitch_length_mm", "0.5")], 0.3);
    assert_eq!(
        messages(&one),
        [
            "warning SC-W0404: A hand-placed stitch is sewn 0.55 mm long, longer than `max_stitch_length_mm` (0.5 mm): splitting it would sew stitches shorter than the shortest stitch (0.3 mm)."
        ]
    );
    // Every subpath of the element counts in one warning.
    let path =
        Path { subpaths: [lines(&[(0.0, 0.0), (0.55, 0.0)]), lines(&[(0.0, 1.0), (0.58, 1.0)])].into_iter().flat_map(|l| l.subpaths).collect() };
    assert_eq!(
        messages(&sew(&path, &[("max_stitch_length_mm", "0.5")], 0.3)),
        [
            "warning SC-W0404: 2 hand-placed stitches are sewn longer than `max_stitch_length_mm` (0.5 mm), up to 0.58 mm: splitting them would sew stitches shorter than the shortest stitch (0.3 mm)."
        ]
    );
}

proptest! {
    #![proptest_config(stitchcraft_testkit::strategies::config(256))]

    /// Any hand-placed polyline: the stitches are at least the shortest stitch, the needle points are the
    /// polyline's nodes in order (the last one always), and each node left out is counted in the warning.
    #[test]
    fn req_run_008_points_are_nodes_in_order_and_far_enough_apart(
        steps in prop::collection::vec((-3.0..3.0_f64, -3.0..3.0_f64), 1..20),
        min in 0.05..1.0_f64,
    ) {
        let mut points = vec![(0.0, 0.0)];
        for (dx, dy) in &steps {
            let last = *points.last().unwrap();
            points.push((last.0 + dx, last.1 + dy));
        }
        let sewn = sew(&lines(&points), &[], min);
        let nodes: Vec<Point> = points.iter().map(|q| p(q.0, q.1)).collect();
        for run in &sewn.runs {
            for s in run.windows(2) {
                prop_assert!(s[0].distance(s[1]) >= min - 1e-9, "{} < {min}", s[0].distance(s[1]));
            }
            prop_assert_eq!(run.last(), nodes.last());
            // A subsequence of the nodes, in order.
            let mut next = nodes.iter();
            prop_assert!(run.iter().all(|q| next.any(|n| n == q)), "{run:?} is not a subsequence of the nodes");
        }
        prop_assert_eq!(sewn.runs.len() + sewn.warnings.iter().filter(|w| w.code == Code::StrokeTooSmall).count(), 1);
    }
}
