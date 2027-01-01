//! A basting line's conformance cases (`REQ-BASTE-001`): one line round a whole design, however it is planned, and the design as it was.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Rect};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_engine::{InTurn, PlanOutcome, plan, plan_tidy, plan_within};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{StitchKind, StitchPlan, invariants};
use stitchcraft_testkit::designs::{BLUE, RED, automatic, fill};

/// 2 squares `side` mm a side beside each other, digitized automatically, with a basting line or without.
fn design(side: f64, basting: bool) -> Design {
    let square =
        |id: &str, x: f64, thread| -> Element { automatic(fill(id, &[&[(x, 0.0), (x + side, 0.0), (x + side, side), (x, side)]], thread, &[])) };
    let elements = vec![square("a", 0.0, &RED), square("b", side + 2.0, &BLUE)];
    Design::new(elements, DesignSettings { basting, ..DesignSettings::default() }).unwrap()
}

fn sewn(plan: &StitchPlan) -> Rect {
    Rect::around(plan.stitches().filter(|entry| entry.kind == StitchKind::Normal).map(|entry| entry.at)).unwrap()
}

#[test]
fn req_baste_001_a_design_gets_one_line_however_it_is_planned_and_sews_as_it_did() {
    let budget = &Budget::DEFAULT;
    let ways: [&dyn Fn(&Design) -> PlanOutcome; 3] =
        [&|design| plan(design, REFERENCE, budget), &|design| plan_tidy(design, REFERENCE, budget, &InTurn), &|design| {
            plan_within(design, REFERENCE, budget, 99, &InTurn).unwrap()
        }];
    for (way, planned) in ways.iter().enumerate() {
        let [bare, basted] = [false, true].map(|basting| planned(&design(20.0, basting)).plan.unwrap());
        assert_eq!(invariants::check(&basted, REFERENCE), []);
        let more = basted.blocks[0].stitches.len() - bare.blocks[0].stitches.len();
        assert_eq!(basted.blocks[0].stitches[more..], bare.blocks[0].stitches, "{way}");
        assert_eq!(basted.blocks[1..], bare.blocks[1..], "{way}");
        assert_eq!(basted.elements.iter().filter(|id| id.as_str().starts_with("basting-line")).count(), 1, "{way}");
        assert!((sewn(&basted).width() - sewn(&bare).width() - 10.0).abs() < 1e-9, "{way}");
    }
}

#[test]
fn diag_sc_w0704_a_design_that_fills_the_hoop_sews_without_the_line() {
    let [bare, basted] = [false, true].map(|basting| plan(&design(63.4, basting), REFERENCE, &Budget::DEFAULT));
    assert!(basted.diagnostics.iter().any(|said| said.code == Code::BastingLeftOut), "{:?}", basted.diagnostics);
    assert_eq!(basted.plan.unwrap(), bare.plan.unwrap());
}
