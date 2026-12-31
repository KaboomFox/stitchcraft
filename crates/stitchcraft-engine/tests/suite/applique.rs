//! Appliqué's conformance cases (`REQ-SAT-039`): a border that sews the line which places the fabric, stops, tacks the fabric down, stops, and covers
//! both. `SC-W0220` and `SC-I0221` too.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Mm, Point};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_engine::patch::{Patch, PatchShape};
use stitchcraft_engine::{PlanOutcome, plan};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{StitchKind, StitchPlan};
use stitchcraft_testkit::designs::{BLUE, RED, along, planned, polylines, rings, widened};

/// The corners of a square 40 mm a side.
const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0)];
const ON: (&str, &str) = ("applique", "true");

/// A border 4 mm wide round the square, with `params`.
fn border(params: &[(&str, &str)]) -> Element {
    widened(along("badge", rings(&[&SQUARE]), &RED, &[&[("satin_column", "true")], params].concat()), 4.0)
}

/// The needle points of `plan` between its stops.
fn steps(plan: &StitchPlan) -> Vec<Vec<Point>> {
    let mut steps = vec![Vec::new()];
    for stitch in plan.stitches() {
        match stitch.kind {
            StitchKind::Normal => steps.last_mut().unwrap().push(stitch.at),
            StitchKind::Stop => steps.push(Vec::new()),
            StitchKind::Jump | StitchKind::Trim => {}
        }
    }
    steps
}

/// How far `p` lies outside the square, less than 0 inside it.
fn outside(p: Point) -> f64 {
    let middle = |side: f64| (side - 20.0).abs() - 20.0;
    middle(p.x()).max(middle(p.y()))
}

/// How far outside the square the points nearest its middle and farthest from it lie.
fn reach(points: &[Point]) -> [f64; 2] {
    let all = || points.iter().map(|p| outside(*p));
    [all().fold(f64::INFINITY, f64::min), all().fold(f64::NEG_INFINITY, f64::max)]
}

fn said(outcome: &PlanOutcome, code: Code) -> Vec<String> {
    outcome.diagnostics.iter().filter(|said| said.code == code).map(|said| said.element.as_ref().unwrap().to_string()).collect()
}

#[test]
fn req_sat_039_an_applique_sews_its_line_twice_with_a_stop_after_each_and_then_its_border() {
    let outcome = planned(vec![border(&[ON])]);
    let plan = outcome.plan.as_ref().unwrap();
    let steps = steps(plan);
    assert_eq!((steps.len(), plan.stats().stops, plan.stats().color_changes), (3, 2, 0), "the thread stays on");
    // Both lines run a quarter of the border's width inside the edge, all the way round.
    for line in &steps[..2] {
        let [least, most] = reach(line);
        assert!((least + 1.0).abs() < 0.06 && (most + 1.0).abs() < 0.06, "{least} to {most}");
        for corner in [(1.0, 1.0), (39.0, 1.0), (39.0, 39.0), (1.0, 39.0)] {
            assert!(line.iter().any(|p| p.distance(Point::new(corner.0, corner.1).unwrap()) < 0.1), "{corner:?}");
        }
    }
    // The border covers them, as it does without them.
    let [least, most] = reach(&steps[2]);
    assert!(least < -1.9 && most > 1.9, "{least} to {most}");
    let alone = planned(vec![border(&[])]).plan.unwrap();
    assert_eq!(self::steps(&alone)[0].len(), steps[2].len());
}

#[test]
fn req_sat_039_the_lines_lie_as_far_inside_as_the_border_says() {
    for (inset, far) in [("0.1", 0.1), ("0.5", 0.5), ("1.8", 1.8)] {
        let plan = planned(vec![border(&[ON, ("applique_inset_mm", inset)])]).plan.unwrap();
        let [least, most] = reach(&steps(&plan)[0]);
        assert!((least + far).abs() < 0.06 && (most + far).abs() < 0.06, "{inset}: {least} to {most}");
    }
}

#[test]
fn req_sat_039_every_border_keeps_its_place_and_an_e_stitch_is_one_too() {
    let beside = SQUARE.map(|(x, y)| (x - 45.0, y));
    let e_stitch = [("satin_column", "true"), ON, ("satin_method", "e_stitch"), ("zigzag_spacing_mm", "2")];
    let second = widened(along("second", rings(&[&beside]), &RED, &e_stitch), 4.0);
    let line = along("line", polylines(&[&[(5.0, 20.0), (35.0, 20.0)]]), &BLUE, &[]);
    let outcome = planned(vec![border(&[ON]), line, second]);
    let plan = outcome.plan.as_ref().unwrap();
    let elements: Vec<&str> = plan.elements.iter().map(|id| id.as_str()).collect();
    assert_eq!(elements, ["badge/placement", "badge/tack-down", "badge", "line", "second/placement", "second/tack-down", "second"]);
    assert_eq!(plan.stats().stops, 4);
    assert_eq!(said(&outcome, Code::AppliqueStops), ["badge", "second"]);
}

#[test]
fn req_sat_039_the_fabric_is_laid_before_what_is_drawn_on_it_and_after_what_it_lies_on() {
    let on = |id: &str, from: f64, to: f64| along(id, polylines(&[&[(from, 20.0), (to, 20.0)]]), &BLUE, &[]);
    let order = |elements: Vec<Element>| -> Vec<String> { planned(elements).plan.unwrap().elements.iter().map(|id| id.to_string()).collect() };
    // The ground reaches past the border's outer edge at 42 mm, the first detail ends just inside it.
    let sewn = order(vec![on("ground", -10.0, 30.0), on("detail", 5.0, 41.9), on("other", 5.0, 30.0), border(&[ON])]);
    assert_eq!(sewn, ["ground", "badge/placement", "badge/tack-down", "detail", "other", "badge"]);
    let sewn = order(vec![on("ground", 5.0, 42.1), border(&[ON]), on("detail", 5.0, 30.0)]);
    assert_eq!(sewn, ["ground", "badge/placement", "badge/tack-down", "badge", "detail"]);
}

#[test]
fn diag_sc_i0221_an_applique_says_what_to_do_at_its_stops() {
    let outcome = planned(vec![border(&[ON])]);
    let told = outcome.diagnostics.iter().find(|said| said.code == Code::AppliqueStops).unwrap();
    assert!(told.message.contains("lay the fabric over the line") && told.message.contains("cut it"), "{told}");
    assert!(said(&planned(vec![border(&[("applique", "false")])]), Code::AppliqueStops).is_empty());
}

#[test]
fn diag_sc_w0220_a_border_that_is_no_closed_line_sews_without_its_lines() {
    let open = widened(along("open", polylines(&[&SQUARE]), &RED, &[("satin_column", "true"), ON]), 4.0);
    let rails = along("rails", rings(&[&SQUARE, &[(4.0, 4.0), (36.0, 4.0), (36.0, 36.0), (4.0, 36.0)]]), &RED, &[("satin_column", "true"), ON]);
    // No line fits 20 mm inside a square 40 mm a side.
    let small = border(&[ON, ("applique_inset_mm", "20")]);
    for element in [open, rails, small] {
        let id = element.id.to_string();
        let outcome = planned(vec![element]);
        assert_eq!((said(&outcome, Code::AppliqueNeedsClosedLine), said(&outcome, Code::AppliqueStops)), (vec![id.clone()], Vec::new()));
        assert_eq!(outcome.plan.unwrap().stats().stops, 0, "{id}");
    }
}

#[test]
fn req_sat_039_the_settings_read_as_an_ink_stitch_file_writes_them() {
    let written = widened(along("badge", rings(&[&SQUARE]), &RED, &[("satin_column", "True"), ("applique", "True")]), 4.0);
    assert_eq!(planned(vec![written]).plan, planned(vec![border(&[ON])]).plan);
}

#[test]
fn req_sat_039_a_design_without_an_applique_sews_as_it_did() {
    // A stroke that isn't a satin column doesn't read it.
    let stroke = |params: &[(&str, &str)]| planned(vec![widened(along("line", rings(&[&SQUARE]), &RED, params), 4.0)]);
    assert_eq!(stroke(&[ON]).plan, stroke(&[]).plan);
}

#[test]
fn req_sat_039_a_shape_with_the_name_of_a_line_keeps_it_and_both_sew() {
    let other = along("badge/placement", polylines(&[&[(45.0, 0.0), (60.0, 0.0)]]), &RED, &[]);
    let outcome = planned(vec![border(&[ON]), other]);
    assert!(outcome.diagnostics.iter().all(|said| said.code != Code::InternalCheckFailed), "{:?}", outcome.diagnostics);
    assert_eq!(outcome.plan.unwrap().stats().stops, 2);
}

#[test]
fn req_sat_039_an_applique_too_large_for_the_work_it_may_take_says_so() {
    let mut design = Design::new(vec![border(&[ON])], DesignSettings::default()).unwrap();
    let stopped = |design: &Design| {
        let outcome = plan(design, REFERENCE, &Budget { max_work: 3, ..Budget::DEFAULT });
        outcome.diagnostics.into_iter().filter(|said| said.code == Code::BudgetExhausted).map(|said| said.element).collect::<Vec<_>>()
    };
    assert_eq!(stopped(&design)[0].as_ref().map(|id| id.as_str()), Some("badge"));
    // A patch's border is no element of the design.
    design = Design::new(vec![border(&[])], DesignSettings::default()).unwrap();
    let before = stopped(&design).iter().filter(|element| element.is_none()).count();
    design.patch =
        Some(Patch { shape: PatchShape::Circle, width: Mm::new(4.0).unwrap(), gap: Mm::new(1.5).unwrap(), thread: None, fabric: false, least: None });
    assert_eq!(stopped(&design).iter().filter(|element| element.is_none()).count(), before + 1);
}
