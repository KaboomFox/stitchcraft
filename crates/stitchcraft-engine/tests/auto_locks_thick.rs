//! A lock off a thick spot (`REQ-AUTO-212` to `REQ-AUTO-214`, M13.67): with `auto_lock_reach_mm` set, where a lock
//! of an automatic shape lays thread on a spot at the cap or above, it moves along its own run to a thinner place
//! near the run's end. At 0, the default, every lock stays at its run's end.
//!
//! Design: `docs/src/design/image-to-embroidery.md` › A lock off a thick spot. Automatic digitizing ties in and off
//! with a lock of 0.3 mm steps at each end of a run. Where the ends of several runs meet at one point over a
//! fill, their locks pile up there, and the cap can take none of them: it moves a row's end or joins 2 stitches.
//! Each case draws its shapes in code: a navy area, a cream and a red area whose tips meet at one point on it, and
//! 5 lines 0.5 mm wide in 2 threads that end at that point, as the sew-out piece of M13.67 draws them.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::Budget;
use stitchcraft_engine::PlanOutcome;
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{Rgb, Role, StitchKind, StitchPlan, Thread};
use stitchcraft_testkit::designs::{along, automatic, fill, in_place, polylines, widened};

type Pt = (f64, f64);

const NAVY: Thread = Thread::new(Rgb::new(29, 53, 87));
const CREAM: Thread = Thread::new(Rgb::new(244, 232, 201));
const RED: Thread = Thread::new(Rgb::new(193, 18, 31));
const BLACK: Thread = Thread::new(Rgb::new(17, 17, 17));
const GOLD: Thread = Thread::new(Rgb::new(232, 169, 0));

/// The point where the tips and the lines meet.
const MEET: Pt = (36.0, 28.0);

/// The sew-out piece, its automatic shapes given `params`: a navy area 60 by 44 mm, a cream and a red area whose
/// tips meet at [`MEET`], 3 black and 2 gold lines 0.5 mm wide from there, and a gold square apart.
fn piece(params: &[(&str, &str)]) -> Design {
    let area = |id: &str, ring: &[Pt], thread: &Thread| automatic(fill(id, &[ring], thread, params));
    let line = |id: &str, to: Pt, thread: &Thread| automatic(widened(along(id, polylines(&[&[MEET, to]]), thread, params), 0.5));
    let shapes: Vec<Element> = vec![
        area("navy", &[(6.0, 6.0), (66.0, 6.0), (66.0, 50.0), (6.0, 50.0)], &NAVY),
        area("cream", &[MEET, (14.0, 42.0), (14.0, 14.0)], &CREAM),
        area("red", &[MEET, (58.0, 16.0), (58.0, 40.0)], &RED),
        line("up", (36.0, 9.0), &BLACK),
        line("down", (36.0, 47.0), &BLACK),
        line("slant", (48.0, 10.0), &BLACK),
        line("left", (24.0, 46.0), &GOLD),
        line("right", (62.0, 30.0), &GOLD),
        area("square", &[(70.0, 44.0), (76.0, 44.0), (76.0, 50.0), (70.0, 50.0)], &GOLD),
    ];
    Design::new(shapes, DesignSettings::default()).unwrap()
}

fn plan_of(outcome: &PlanOutcome) -> &StitchPlan {
    outcome.plan.as_ref().unwrap_or_else(|| panic!("{:?}", outcome.diagnostics))
}

/// The thickest spot of `plan`, in fills.
fn thickest(plan: &StitchPlan) -> f64 {
    Thickness::of(plan, &mut Budget::DEFAULT.meter()).unwrap().unwrap().most(Measure::Fills).value
}

/// Each lock of `plan`: its block, its first and last entries.
fn locks(plan: &StitchPlan) -> Vec<(usize, usize, usize)> {
    let mut found = Vec::new();
    for (b, block) in plan.blocks.iter().enumerate() {
        let lock = |at: usize| block.stitches.get(at).is_some_and(|s| s.kind == StitchKind::Normal && s.origin.role == Role::Lock);
        let mut at = 0;
        while at < block.stitches.len() {
            if lock(at) {
                let first = at;
                while lock(at + 1) {
                    at += 1;
                }
                found.push((b, first, at));
            }
            at += 1;
        }
    }
    found
}

/// `REQ-AUTO-212`: with `auto_lock_reach_mm` 1.5 the locks of the 5 lines and the 2 tips that meet at one point move
/// along their runs, and the point sews at least 0.2 fill less than by default. On `main` at `0c1ed6d3` the piece sews 4.598
/// fills at the most, and the prototype of M13.67 took it to 3.910.
#[test]
#[ignore = "planned: M13.67 builds the lock that moves off a thick spot"]
fn req_auto_212_a_lock_on_a_thick_spot_moves_along_its_run() {
    let moved = plan_of(&in_place(&piece(&[("auto_lock_reach_mm", "1.5")]))).clone();
    let kept = plan_of(&in_place(&piece(&[]))).clone();
    assert!(thickest(&moved) <= thickest(&kept) - 0.2, "{} against {}", thickest(&moved), thickest(&kept));
}

/// `REQ-AUTO-213`: with `auto_lock_reach_mm` 0, the default, an automatic design sews as before M13.67: the piece
/// sews the stitches and the thickest spot recorded on `main` at `0c1ed6d3`, and setting 0 changes nothing.
#[test]
#[ignore = "planned: M13.67 builds the lock that moves off a thick spot"]
fn req_auto_213_a_reach_of_0_sews_every_lock_at_its_run_s_end() {
    let kept = plan_of(&in_place(&piece(&[]))).clone();
    assert_eq!((kept.stats().stitches, (thickest(&kept) * 1000.0).round()), (4820, 4598.0));
    assert_eq!(plan_of(&in_place(&piece(&[("auto_lock_reach_mm", "0")]))), &kept);
}

/// `REQ-AUTO-214`: a lock that moves stays on its own run, within the reach of the run's end, with its own
/// steps: every lock stitch lies along a stitch of its run, none is shorter than 0.2 mm, no other stitch is
/// shorter than the machine's shortest, and the plan passes the engine's check of locks (`REQ-PLAN-008`).
#[test]
#[ignore = "planned: M13.67 builds the lock that moves off a thick spot"]
fn req_auto_214_a_moved_lock_keeps_to_its_run_and_its_steps() {
    let outcome = in_place(&piece(&[("auto_lock_reach_mm", "1.5")]));
    let plan = plan_of(&outcome);
    let sewn = plan.sewn_stitches();
    assert!(sewn.iter().all(|s| s.length() >= if s.is_lock() { 0.2 - 1e-9 } else { 0.3 - 1e-9 }));
    // A lock that left its run's end lies inside the run: a needle point of the run comes after a tie-off's
    // lock and before a tie-in's, no farther along the run than the reach, 1.5 mm.
    let inside: Vec<_> = locks(plan)
        .into_iter()
        .filter(|&(b, first, last)| {
            let s = &plan.blocks[b].stitches;
            first > 0 && s[first - 1].kind == StitchKind::Normal && s.get(last + 1).is_some_and(|n| n.kind == StitchKind::Normal)
        })
        .collect();
    assert!(!inside.is_empty());
    for (b, first, last) in inside {
        let s = &plan.blocks[b].stitches;
        let run_end = (last + 1..s.len()).take_while(|&at| s[at].kind == StitchKind::Normal).last().unwrap();
        let along: f64 = (last + 1..run_end).map(|at| s[at].at.distance(s[at + 1].at)).sum();
        let back = (0..first).rev().take_while(|&at| s[at].kind == StitchKind::Normal).last().unwrap();
        let before: f64 = (back..first - 1).map(|at| s[at].at.distance(s[at + 1].at)).sum();
        assert!(along.min(before) <= 1.5 + 1e-9, "block {b}, entries {first} to {last}: {along} and {before} mm from the ends");
    }
}
