//! The stops before the longest jump threads (`REQ-AUTO-231`, `REQ-AUTO-232`), through planning: small squares of one
//! thread in a row, far apart. `src/stops/tests.rs` has the measure's cases on stitches laid by hand.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::auto::{STOP_JUMP, STOPS, expand};
use stitchcraft_engine::common::STOP_AFTER;
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_engine::{PlanOutcome, plan};
use stitchcraft_plan::invariants;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{MachineProfile, Stitch, StitchKind, StitchPlan, TrimSupport};
use stitchcraft_testkit::designs::{BLUE, RED, automatic, fill, in_place, p, unbased};

/// The gaps between the squares of [`row`], in millimetres: 4 of them longer than 10 mm.
const GAPS: [f64; 5] = [12.0, 30.0, 5.0, 14.0, 20.0];

/// The red square `id` 4 mm wide whose left edge is at `left`.
fn square(id: &str, left: f64) -> Element {
    fill(id, &[&[(left, 0.0), (left + 4.0, 0.0), (left + 4.0, 4.0), (left, 4.0)]], &RED, &[])
}

/// 6 red squares `a` to `f` in a row with [`GAPS`] between them, shapes without settings, the lowest with
/// `settings`.
fn row(settings: &[(&str, &str)]) -> Design {
    let mut left = -52.0;
    let mut elements = Vec::new();
    for (id, gap) in ["a", "b", "c", "d", "e", "f"].into_iter().zip(GAPS.into_iter().chain([0.0])) {
        elements.push(automatic(square(id, left)));
        left += 4.0 + gap;
    }
    let mut elements = unbased(elements);
    for (key, value) in settings {
        elements[0].params.set(*key, *value);
    }
    at_origin(elements)
}

/// `elements` as a design that sews where they are drawn.
fn at_origin(elements: Vec<Element>) -> Design {
    Design::new(elements, DesignSettings { origin: Some(p(0.0, 0.0)), ..DesignSettings::default() }).unwrap()
}

/// `design` planned for the reference machine as if it had `trims`.
fn trimming(design: &Design, trims: TrimSupport) -> PlanOutcome {
    plan(design, &MachineProfile { trims, ..REFERENCE.clone() }, &Budget::DEFAULT)
}

/// `design` planned for the reference machine, which cuts no jump.
fn sewn(design: &Design) -> PlanOutcome {
    trimming(design, TrimSupport::None)
}

/// The length of the jump that follows each stop of `plan`, to a tenth, in the order they sew.
fn stopped(plan: &StitchPlan) -> Vec<f64> {
    let stitches: Vec<&Stitch> = plan.stitches().collect();
    let stops = stitches.windows(2).filter(|pair| pair[0].kind == StitchKind::Stop);
    stops.map(|pair| (pair[0].at.distance(pair[1].at) * 10.0).round() / 10.0).collect()
}

/// The entries of `plan` but its stops.
fn stitches(plan: &StitchPlan) -> Vec<Stitch> {
    plan.stitches().filter(|stitch| stitch.kind != StitchKind::Stop).copied().collect()
}

/// What `outcome` says of its stops.
fn said(outcome: &PlanOutcome) -> Vec<String> {
    outcome.diagnostics.iter().filter(|said| said.code == Code::AutoStops).map(ToString::to_string).collect()
}

#[test]
fn req_auto_231_the_3_longest_jump_threads_have_a_stop_before_them() {
    let outcome = sewn(&row(&[]));
    let plan = outcome.plan.as_ref().unwrap();
    // The jumps of 12, 14, 20 and 30 mm are long enough: the 3 longest get a stop, in the order they sew.
    let stops = stopped(plan);
    assert_eq!(stops.len(), 3, "{stops:?}");
    assert!((26.0..=38.0).contains(&stops[0]) && (14.0..20.0).contains(&stops[1]) && (20.0..26.0).contains(&stops[2]), "{stops:?}");
    // Each is where the thread is tied off, right before the jump, and the stitches are those of the plan
    // without stops, tie-ins and tie-offs too.
    let entries: Vec<&Stitch> = plan.stitches().collect();
    for i in (0..entries.len()).filter(|&i| entries[i].kind == StitchKind::Stop) {
        assert_eq!((entries[i - 1].kind, entries[i + 1].kind), (StitchKind::Normal, StitchKind::Jump));
        assert_eq!(entries[i - 1].at, entries[i].at);
        assert_eq!(entries[i - 1].origin.element, entries[i].origin.element);
    }
    let without = sewn(&row(&[(STOPS, "0")]));
    assert_eq!(stitches(plan), stitches(without.plan.as_ref().unwrap()));
    assert_eq!(plan.blocks.len(), 1);
    assert_eq!(invariants::check(plan, REFERENCE), Vec::new());
    // The same design sews the same.
    assert_eq!(sewn(&row(&[])).plan.as_ref(), Some(plan));
}

#[test]
fn req_auto_231_a_machine_that_cuts_jumps_gets_no_stop() {
    let off = sewn(&row(&[(STOPS, "0")]));
    let far = TrimSupport::LongJumps(stitchcraft_core::Mm::new(5.0).unwrap());
    for trims in [TrimSupport::Command, far] {
        let outcome = trimming(&row(&[]), trims);
        assert_eq!((said(&outcome), &outcome.plan), (vec![], &off.plan), "{trims:?}");
    }
}

#[test]
fn req_auto_231_a_jump_that_later_stitches_cover_gets_no_stop() {
    // A blue bar over the 30 mm gap, sewn after the red squares: 5 mm of the way stays bare, less than 10. The run
    // under a bar that touches both squares would leave no jump at all.
    let ends = [(-36.0, -2.0), (-6.0, -2.0), (-6.0, 6.0), (-36.0, 6.0)];
    let squares = |bar: bool| {
        let mut elements = vec![automatic(square("a", -45.0)), automatic(square("b", -6.0 + 3.0))];
        if bar {
            elements.push(automatic(fill("bar", &[&ends], &BLUE, &[])));
        }
        at_origin(unbased(elements))
    };
    let (bare, covered) = (sewn(&squares(false)), sewn(&squares(true)));
    assert_eq!((stopped(bare.plan.as_ref().unwrap()).len(), said(&bare).len()), (1, 1));
    assert_eq!((stopped(covered.plan.as_ref().unwrap()).len(), said(&covered).len()), (0, 0));
}

#[test]
fn req_auto_231_only_jumps_between_elements_that_digitizing_made_get_a_stop() {
    // With `b` drawn with settings of its own, the jumps to it and from it stay: those of 12 and 30 mm.
    let design = row(&[]);
    let mut elements = design.elements().to_vec();
    elements[1] = square("b", -36.0);
    let stops = stopped(sewn(&at_origin(elements.clone())).plan.as_ref().unwrap());
    assert!(stops.len() == 2 && stops.iter().all(|&jump| jump < 26.0), "{stops:?}");
    // And a design of such elements alone gets none.
    let by_hand = elements.iter().zip([-52.0, -36.0, -2.0, 7.0, 25.0, 49.0]).map(|(element, left)| square(element.id.as_str(), left));
    let outcome = sewn(&at_origin(by_hand.collect()));
    assert_eq!(outcome.plan.unwrap().stats().stops, 0);
}

#[test]
fn req_auto_231_a_stop_of_the_design_s_own_counts_as_cut() {
    // `b` stops the machine after it, before the longest jump: that thread is cut, and the 3 next get the stops.
    let design = row(&[]);
    let mut elements = design.elements().to_vec();
    elements[1].params.set(STOP_AFTER, "true");
    let outcome = sewn(&at_origin(elements));
    let plan = outcome.plan.as_ref().unwrap();
    let stops = stopped(plan);
    assert_eq!((stops.len(), plan.stats().stops), (4, 4), "{stops:?}");
    assert!(said(&outcome)[0].contains("3 stops"), "{:?}", said(&outcome));
}

#[test]
fn req_auto_232_the_settings_say_how_long_a_jump_and_how_many_stops() {
    let count = |settings: &[(&str, &str)]| sewn(&row(settings)).plan.unwrap().stats().stops;
    assert_eq!(count(&[(STOPS, "1")]), 1);
    assert_eq!(count(&[(STOPS, "20")]), 4);
    assert_eq!(count(&[(STOPS, "20"), (STOP_JUMP, "1")]), 5);
    assert_eq!(count(&[(STOP_JUMP, "26")]), 1);
    assert_eq!(count(&[(STOP_JUMP, "60")]), 0);
    let off = sewn(&row(&[(STOPS, "0")]));
    assert_eq!((said(&off), off.plan.unwrap().stats().stops), (vec![], 0));
}

#[test]
fn req_auto_232_an_expanded_design_keeps_the_stops() {
    let design = row(&[(STOPS, "2"), (STOP_JUMP, "11")]);
    let (parts, _) = expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    let cap = parts.settings.cap.unwrap();
    assert_eq!((cap.stops, cap.stop_jump), (2, 11.0));
    let (whole, parts) = (in_place(&design).plan.unwrap(), in_place(&parts).plan.unwrap());
    assert_eq!((stopped(&whole).len(), stopped(&parts)), (2, stopped(&whole)));
}

#[test]
fn diag_sc_i0931_the_stops_are_told_with_their_places_and_why() {
    let outcome = sewn(&row(&[(STOPS, "2")]));
    let message = "info SC-I0931: 2 stops in the same thread, since this machine cuts the thread at a thread change but at no jump: \
                   it cuts there and waits for the start button. Each is before a jump whose thread would lie on top of the design: \
                   at (-32.0, 4.0) before \"Fill 4, #c80000\", c, 29.8 mm; at (29.0, 4.0) before \"Fill 1, #c80000\", f, 19.8 mm. \
                   Places are in mm from the design's centre.";
    assert_eq!(said(&outcome), [message]);
    // One stop is told so.
    let one = &said(&sewn(&row(&[(STOPS, "1")])))[0];
    assert!(one.starts_with("info SC-I0931: 1 stop in the same thread, ") && one.contains(" button. It is before a jump "), "{one}");
}
