// Test data: small counts of rows, from sizes given in whole steps.
#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]

use stitchcraft_core::{Code, Diagnostic, ElementId, Point};
use stitchcraft_plan::{PlanBuilder, Provenance, Rgb, Role, StitchPlan, Thread};

use super::{threadings, under};
use crate::PlanOutcome;
use crate::names::Names;

const NAVY: Rgb = Rgb::new(29, 53, 87);
const CREAM: Rgb = Rgb::new(244, 232, 201);

/// A plan of a zigzag 4 mm across, its needle points `apart` above each other, of `0.25 / apart` fills, in
/// each of `threads` in turn, one block each, 10 mm to the right of the one before.
fn zigzag(apart: f64, threads: &[Rgb]) -> StitchPlan {
    let mut builder = PlanBuilder::new(Thread::new(threads[0]));
    let element = builder.element(ElementId::new("shape").unwrap()).unwrap();
    for (at, color) in threads.iter().enumerate() {
        if at > 0 {
            builder.change_thread(Thread::new(*color));
        }
        let count = (4.0 / apart).round() as usize;
        let left = at as f64 * 10.0;
        builder.jump(Point::new(left, 0.0).unwrap(), Provenance::new(element, Role::Travel));
        for k in 0..=count {
            let x = left + if k % 2 == 0 { 0.0 } else { 4.0 };
            builder.stitch(Point::new(x, k as f64 * apart).unwrap(), Provenance::new(element, Role::Top));
        }
    }
    builder.finish()
}

/// `plan` as planning gives it back.
fn outcome(plan: StitchPlan) -> PlanOutcome {
    PlanOutcome { plan: Some(plan), diagnostics: vec![Diagnostic::new(Code::AutoThick, "thick")], names: Names::default(), laid: None }
}

/// The strict plan `made` gives back, or a panic when it is planned again without one. Every case plans
/// through this one closure type, so the guard has one build in the unit tests and coverage counts its lines
/// together.
fn again(made: Option<(PlanOutcome, Option<f64>)>) -> impl FnOnce() -> Option<(PlanOutcome, f64)> {
    move || {
        let (outcome, most) = made.expect("planned again");
        most.map(|most| (outcome, most))
    }
}

fn codes(outcome: &PlanOutcome) -> Vec<Code> {
    outcome.diagnostics.iter().map(|said| said.code).collect()
}

#[test]
fn req_auto_189_a_design_threaded_once_above_the_limit_sews_strictly_when_that_is_under_it() {
    // Threaded once: 6.08 fills in navy. With each line after its fills: 1.34 fills, navy threaded twice.
    let once = || outcome(zigzag(0.05, &[NAVY]));
    let strict = || (outcome(zigzag(0.25, &[NAVY, CREAM, NAVY])), Some(1.34));
    let kept = under(once(), (4.0, 0.25, 6.08), again(Some(strict())));
    assert_eq!(kept.plan, strict().0.plan);
    assert_eq!(codes(&kept), [Code::AutoThick, Code::AutoThreadedForThickness]);
    // A strict plan at the limit is at the limit or under it.
    assert_eq!(
        codes(&under(once(), (4.0, 0.25, 6.08), again(Some((outcome(zigzag(0.25, &[NAVY, CREAM])), Some(4.0)))))),
        [Code::AutoThick, Code::AutoThreadedForThickness]
    );
    // Both above the limit, or the strict plan not made or not measured: the plan threaded once comes back.
    // Each plan's thickest spot is the one the cap measured, which the guard reads and doesn't measure again:
    // a plan of 1.34 fills that the cap measured at 4.5 is above the limit.
    assert_eq!(under(once(), (4.0, 0.25, 6.08), again(Some((outcome(zigzag(0.25, &[NAVY, CREAM])), Some(4.5))))), once());
    assert_eq!(under(once(), (4.0, 0.25, 6.08), again(Some((PlanOutcome { plan: None, ..once() }, Some(1.0))))), once());
    assert_eq!(under(once(), (4.0, 0.25, 6.08), again(Some((outcome(zigzag(0.25, &[NAVY])), None)))), once());
    // At the limit or under it, or without the thickness warning (a spot above the limit too small to warn of),
    // the design isn't planned again.
    let quiet = || PlanOutcome { diagnostics: Vec::new(), ..once() };
    assert_eq!(under(quiet(), (4.0, 0.25, 6.08), again(None)), quiet());
    assert_eq!(under(once(), (4.0, 0.25, 4.0), again(None)), once());
    assert_eq!(under(PlanOutcome { plan: None, ..once() }, (4.0, 0.25, 6.08), again(None)), PlanOutcome { plan: None, ..once() });
}

#[test]
fn diag_sc_w0927_says_how_many_more_times_the_threads_are_threaded() {
    let kept = under(outcome(zigzag(0.05, &[NAVY])), (4.0, 0.25, 6.08), again(Some((outcome(zigzag(0.25, &[NAVY, CREAM, NAVY])), Some(1.34)))));
    let said = kept.diagnostics.iter().find(|said| said.code == Code::AutoThreadedForThickness).unwrap();
    assert_eq!(
        said.message,
        "Threaded once, a spot of the design sews 6.08 fills, above the limit of 4. Sewn with each line after the fills it borders, the \
         design sews 1.34 fills at the most, so it sews that way: its threads are threaded 2 more times, 3 times in all."
    );
}

#[test]
fn req_auto_215_a_design_threaded_once_within_the_tolerance_stays_threaded_once_without_a_second_plan() {
    // Threaded once a little above the limit: the plan comes back as it is, and the strict plan is never made
    // (`again(None)` panics if it is). 4.25 fills is at the limit and the tolerance together.
    let once = || outcome(zigzag(0.05, &[NAVY]));
    let kept = under(once(), (4.0, 0.25, 4.25), again(None));
    assert_eq!(kept.plan, once().plan);
    assert_eq!(codes(&kept), [Code::AutoThick, Code::AutoThreadedOnceAbove]);
    assert_eq!(codes(&under(once(), (4.0, 0.25, 4.01), again(None))), [Code::AutoThick, Code::AutoThreadedOnceAbove]);
    assert_eq!(codes(&under(once(), (4.0, 0.5, 4.26), again(None))), [Code::AutoThick, Code::AutoThreadedOnceAbove]);
    // Above the tolerance, thickness comes first: the strict plan under the limit comes back.
    let strict = || Some((outcome(zigzag(0.25, &[NAVY, CREAM, NAVY])), Some(3.99)));
    assert_eq!(codes(&under(once(), (4.0, 0.25, 4.26), again(strict()))), [Code::AutoThick, Code::AutoThreadedForThickness]);
    // The tolerance is above the warning's limit, whatever the limit: 3.26 is above 3 and 0.25.
    let thinner = Some((outcome(zigzag(0.25, &[NAVY, CREAM, NAVY])), Some(2.5)));
    assert_eq!(codes(&under(once(), (3.0, 0.25, 3.26), again(thinner))), [Code::AutoThick, Code::AutoThreadedForThickness]);
    assert_eq!(codes(&under(once(), (3.0, 0.25, 3.25), again(None))), [Code::AutoThick, Code::AutoThreadedOnceAbove]);
    // At 0 the guard is as REQ-AUTO-189 alone has it: any spot above the limit pays for the strict plan.
    assert_eq!(codes(&under(once(), (4.0, 0.0, 4.01), again(strict()))), [Code::AutoThick, Code::AutoThreadedForThickness]);
    // At the limit, or without the thickness warning, nothing is said.
    assert_eq!(under(once(), (4.0, 0.0, 4.0), again(None)), once());
    let quiet = PlanOutcome { diagnostics: Vec::new(), ..once() };
    assert_eq!(under(quiet.clone(), (4.0, 0.25, 4.1), again(None)), quiet);
}

#[test]
fn diag_sc_w0928_says_how_far_above_the_limit_the_design_stays_threaded_once() {
    let kept = under(outcome(zigzag(0.05, &[NAVY])), (4.0, 0.25, 4.21), again(None));
    let said = kept.diagnostics.iter().find(|said| said.code == Code::AutoThreadedOnceAbove).unwrap();
    assert_eq!(
        said.message,
        "Threaded once, a spot of the design sews 4.21 fills, 0.21 above the limit of 4, within the 0.25 fills that \
         `auto_thread_once_tolerance_fills` allows, so each thread is threaded once. The thickness warning says where. With the \
         setting at 0 the design is planned again with each line after the fills it borders, which may sew it at the limit or \
         under it, with more threadings."
    );
}

#[test]
fn req_auto_216_sc_w0928_is_said_once_with_the_setting_that_plans_the_design_again() {
    let kept = under(outcome(zigzag(0.05, &[NAVY])), (4.0, 0.25, 4.1), again(None));
    let said: Vec<&Diagnostic> = kept.diagnostics.iter().filter(|said| said.code == Code::AutoThreadedOnceAbove).collect();
    assert_eq!(said.len(), 1);
    assert!(said[0].message.contains("4.10 fills, 0.10 above the limit of 4, within the 0.25 fills"), "{}", said[0].message);
    assert!(said[0].message.contains("The thickness warning says where. With the setting at 0"), "{}", said[0].message);
    assert_eq!(said[0].element, None);
}

#[test]
fn a_stop_is_no_threading() {
    assert_eq!(threadings(&zigzag(0.25, &[NAVY, NAVY, CREAM, NAVY])), 3);
    assert_eq!(threadings(&StitchPlan::default()), 0);
}
