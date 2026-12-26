//! A tatami fill's rows with `open_gaps_mm` (`REQ-FILL-TAT-026`): where 2 stretches of one row end on a gap between
//! them, a hole or a slot, their ends reach out only as far as leaves that much cloth open between the threads. Every
//! other end reaches as far as the pull compensation takes it.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_plan::Role;
use stitchcraft_testkit::designs::{RED, fill, planned};

/// Where the level rows of a block 6 mm high end round a slot `gap` mm wide, the slot from x = 4 to 4 + `gap` and open
/// at the top: the farthest needle points left and right of the block and those nearest the middle of the slot, as how
/// far each lies past the edge. The rows between 1 and 3 mm down, clear of the slot's foot at 4 mm.
fn past(gap: f64, order: &str, params: &[(&str, &str)]) -> [f64; 4] {
    let (left, right, wide) = (4.0, 4.0 + gap, 8.0 + gap);
    let block = [(0.0, 0.0), (left, 0.0), (left, 4.0), (right, 4.0), (right, 0.0), (wide, 0.0), (wide, 6.0), (0.0, 6.0)];
    let mut all = vec![("fill_underlay", "false"), ("rows_order", order)];
    all.extend(params);
    let plan = planned(vec![fill("block", &[&block], &RED, &all)]).plan.unwrap();
    let top = plan.blocks.iter().flat_map(|block| &block.stitches).filter(|stitch| stitch.origin.role == Role::Top);
    let xs: Vec<f64> = top.map(|stitch| stitch.at).filter(|at| (1.0..3.0).contains(&at.y())).map(|at| at.x()).collect();
    let middle = left + gap / 2.0;
    let most = |of: &dyn Fn(f64) -> Option<f64>| xs.iter().filter_map(|&x| of(x)).fold(f64::NEG_INFINITY, f64::max);
    [most(&|x| Some(-x)), most(&|x| (x < middle).then_some(x - left)), most(&|x| (x > middle).then_some(right - x)), most(&|x| Some(x - wide))]
}

/// Checks that each of `found` is the one of `wanted` in its place.
fn near(found: [f64; 4], wanted: [f64; 4]) {
    assert!(found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-6), "{found:?}, not {wanted:?}");
}

#[test]
fn req_fill_tat_026_ends_on_a_gap_leave_the_cloth_asked_for() {
    let (pull, open) = (("pull_compensation_mm", "0.2"), ("open_gaps_mm", "0.2"));
    for order in ["route", "sections"] {
        // Off, and at 0, every end reaches 0.2 mm past the edge.
        near(past(0.9, order, &[pull]), [0.2; 4]);
        near(past(0.9, order, &[pull, ("open_gaps_mm", "0")]), [0.2; 4]);
        near(past(0.7, order, &[pull, ("open_gaps_mm", "0")]), [0.2; 4]);
        // 0.9 mm less a thread, 0.4, and 0.2 of cloth leaves 0.15 to each end. The outer ends reach as before.
        near(past(0.9, order, &[pull, open]), [0.2, 0.15, 0.15, 0.2]);
        // More cloth asked for, less reach.
        near(past(0.9, order, &[pull, ("open_gaps_mm", "0.4")]), [0.2, 0.05, 0.05, 0.2]);
        // Too narrow for both: the ends stay on the edge, and are never drawn back.
        near(past(0.5, order, &[pull, open]), [0.2, 0.0, 0.0, 0.2]);
        // With room to spare every end reaches as far as it would.
        near(past(1.2, order, &[pull, open]), [0.2; 4]);
    }
}

#[test]
fn req_fill_tat_026_a_share_of_the_row_s_length_counts_too() {
    // The rows beside the slot are 4 mm long: 5 % is 0.2 mm more, 0.25 with the 0.05 in millimetres.
    let pull = [("pull_compensation_mm", "0.05"), ("pull_compensation_percent", "5")];
    near(past(0.9, "route", &pull), [0.25; 4]);
    near(past(0.9, "route", &[pull[0], pull[1], ("open_gaps_mm", "0.2")]), [0.25, 0.15, 0.15, 0.25]);
    // 2 values set the 2 ends, and the slot limits each by itself: the start's 0.1 mm fits, the end's 0.3 doesn't.
    near(past(0.9, "route", &[("pull_compensation_mm", "0.1 0.3"), ("open_gaps_mm", "0.2")]), [0.1, 0.15, 0.1, 0.3]);
}
