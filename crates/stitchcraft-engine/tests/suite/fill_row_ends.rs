//! A tatami fill's rows with `clear_row_ends` (`REQ-FILL-TAT-024`): the needle points of the stagger grid
//! keep a quarter of the longest stitch, and at most 0.5 mm, from both ends of each row, which still starts
//! and ends at its ends, and a first or last stitch longer than the longest stitch is split into equal parts.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use proptest::prelude::*;
use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::{Budget, Mm, Point, Rect, math};
use stitchcraft_engine::generators::running::RunningParams;
use stitchcraft_engine::generators::tatami::TatamiParams;
use stitchcraft_engine::generators::tatami::rows::Grid;
use stitchcraft_engine::generators::tatami::sew::{Pull, Travel};
use stitchcraft_engine::generators::tatami::stitches::{CLEAR_MOST, CLEAR_SHARE, Stitching, clearance, row_points};
use stitchcraft_params::ParamSet;
use stitchcraft_testkit::designs::{RED, fill, p, planned};

/// Rows at 0°, 0.25 mm apart, sewn in stitches of 4 mm staggered over 4 rows, their ends clear when `clear`.
fn stitching(clear: bool) -> Stitching {
    Stitching { grid: Grid { angle: 0.0, spacing: 0.25, end_spacing: None }, length: 4.0, staggers: 4.0, skip_last: false, jitter: None, clear_ends: clear }
}

fn sewn(start: Point, end: Point, how: &Stitching) -> Vec<Point> {
    row_points(start, end, how, &mut SplitMix64::new(1), &mut Budget::DEFAULT.meter()).unwrap()
}

/// The x of each point of a horizontal row, rounded to a nanometre.
fn xs(points: &[Point]) -> Vec<f64> {
    points.iter().map(|q| (q.x() * 1e9).round() / 1e9).collect()
}

/// The row at y = 0, whose grid points lie at whole multiples of 4 mm, from `from` to `to`, its ends clear.
fn row(from: f64, to: f64) -> Vec<f64> {
    xs(&sewn(p(from, 0.0), p(to, 0.0), &stitching(true)))
}

#[test]
fn req_fill_tat_024_the_clearance_is_a_quarter_stitch_and_at_most_half_a_millimetre() {
    assert_eq!((CLEAR_SHARE, CLEAR_MOST), (0.25, 0.5));
    // A quarter of a short stitch; half a millimetre from a stitch of 2 mm, where the two meet, and above.
    assert_eq!([clearance(1.0), clearance(2.0), clearance(4.0)], [0.25, 0.5, 0.5]);
}

#[test]
fn req_fill_tat_024_grid_points_keep_clear_of_both_ends_and_the_row_reaches_them() {
    // From -1.3 to 18.7 the grid's points past the start are 0, 4, 8, 12 and 16, all 0.5 mm or more from both
    // ends: the row is as without the switch.
    assert_eq!(row(-1.3, 18.7), xs(&sewn(p(-1.3, 0.0), p(18.7, 0.0), &stitching(false))));
    assert_eq!(row(-1.3, 18.7), [-1.3, 0.0, 4.0, 8.0, 12.0, 16.0, 18.7]);
    // A point exactly 0.5 mm from an end stays, at the start and at the end.
    assert_eq!(row(-0.5, 4.5), [-0.5, 0.0, 4.0, 4.5]);
    // Nearer, it goes, and the start and the end stay where they are: the first and the last stitch, 4.06 and
    // 4.49 mm, are then split in 2 (below). Off, it stays.
    assert_eq!(row(-0.06, 8.49), [-0.06, 1.97, 4.0, 6.245, 8.49]);
    assert_eq!(xs(&sewn(p(-0.06, 0.0), p(8.49, 0.0), &stitching(false))), [-0.06, 0.0, 4.0, 8.0, 8.49]);
    // Sewn the other way, the same points, from the end.
    assert_eq!(xs(&sewn(p(8.49, 0.0), p(-0.06, 0.0), &stitching(true))), [8.49, 6.245, 4.0, 1.97, -0.06]);
    // With stitches of 1 mm the clearance is a quarter of one: a point 0.25 mm from the start stays, and one
    // 0.24 mm from it goes, and the first stitch, 1.24 mm, splits.
    let short = Stitching { length: 1.0, ..stitching(true) };
    assert_eq!(xs(&sewn(p(-0.25, 0.0), p(1.5, 0.0), &short)), [-0.25, 0.0, 1.0, 1.5]);
    assert_eq!(xs(&sewn(p(-0.24, 0.0), p(1.5, 0.0), &short)), [-0.24, 0.38, 1.0, 1.5]);
}

#[test]
fn req_fill_tat_024_a_long_end_stitch_splits_into_equal_parts() {
    // The point at 0 goes, 0.49 mm from the start, and so does 16, 0.49 mm from the end: the first and the last
    // stitch, 4.49 mm, are each split in 2 equal parts, and the stitches between stay a stitch long.
    assert_eq!(row(-0.49, 16.49), [-0.49, 1.755, 4.0, 8.0, 12.0, 14.245, 16.49]);
    // A stitch within a millionth of a millimetre of the longest stitch is not split; a longer one is.
    assert_eq!(row(-4.000_000_5, 2.0), [-4.000_000_5, 0.0, 2.0]);
    assert_eq!(row(-4.000_002, 2.0), [-4.000_002, -2.000_001, 0.0, 2.0]);
    // So too a row of one stitch: from -0.3 to 4.4 its only grid point, 0, goes, and so does 4, 0.4 mm from its
    // end. Its 4.7 mm are 2 stitches.
    assert_eq!(row(-0.3, 4.4), [-0.3, 2.05, 4.4]);
    // A split adds a stitch to the plan's count, as any needle point does.
    let mut meter = Budget::DEFAULT.meter();
    let points = row_points(p(-0.49, 0.0), p(16.49, 0.0), &stitching(true), &mut SplitMix64::new(1), &mut meter).unwrap();
    assert_eq!(Budget::DEFAULT.meter().stitches_left() - meter.stitches_left(), points.len() as u32);
    // With random lengths, a stitch between the ends longer than the longest stitch stays as it is: only the
    // first and the last are split.
    let random = Stitching { jitter: Some(0.5), ..stitching(true) };
    let points = sewn(p(0.0, 0.0), p(60.0, 0.0), &random);
    let lengths: Vec<f64> = points.windows(2).map(|pair| pair[0].distance(pair[1])).collect();
    assert!(lengths[1..lengths.len() - 1].iter().any(|&length| length > 4.0 + 1e-6), "{lengths:?}");
    assert!(lengths[0] <= 4.0 + 1e-6 && lengths[lengths.len() - 1] <= 4.0 + 1e-6, "{lengths:?}");
}

#[test]
fn req_fill_tat_024_short_rows() {
    // A row shorter than twice the clearance takes no grid point: from -0.4 to 0.4, the point at 0 goes.
    assert_eq!(row(-0.4, 0.4), [-0.4, 0.4]);
    // A row shorter than the longest stitch keeps a grid point clear of both ends, and is never split.
    assert_eq!(row(-1.5, 1.5), [-1.5, 0.0, 1.5]);
    assert_eq!(row(-0.2, 3.5), [-0.2, 3.5]);
    // A row with no length is its start.
    assert_eq!(row(2.0, 2.0), [2.0]);
}

#[test]
fn req_fill_tat_024_the_setting_clears_the_top_rows_alone() {
    let longest = Mm::new(4.0).unwrap();
    let running = RunningParams::from_set(&ParamSet::new()).unwrap().params;
    let read = |pairs: &[(&str, &str)]| TatamiParams::from_set(&pairs.iter().copied().collect::<ParamSet>()).unwrap().params;
    assert!(!read(&[]).stitching(longest, &running).clear_ends, "off by default");
    let travel = Travel { length: 2.0, tolerance: 0.2, min_stitch: 0.3, underpath: true, jump: 3.0 };
    let fill = read(&[("clear_row_ends", "true")]).fill(longest, &running, travel, Pull::default(), false);
    assert!(fill.top.stitching.clear_ends);
    assert!(fill.underlay.iter().all(|layer| !layer.stitching.clear_ends), "its underlay takes every grid point");
}

/// The box round the needle points of a fill of the rectangle from x = 0.94 to 20.94 and y = 0 to 10, its turns
/// kept as automatic digitizing keeps them, with `clear_row_ends` set to `clear`.
fn rectangle(clear: &str) -> Rect {
    let settings = [("turn_stitches", "true"), ("fill_underlay", "false"), ("clear_row_ends", clear)];
    let outcome = planned(vec![fill("stripe", &[&[(0.94, 0.0), (20.94, 0.0), (20.94, 10.0), (0.94, 10.0)]], &RED, &settings)]);
    let plan = outcome.plan.unwrap();
    // The plan is moved to the hoop's centre: its first needle point, the rectangle's corner, says where.
    let first = plan.stitches().next().unwrap().at;
    Rect::around(plan.stitches().map(|stitch| p(stitch.at.x() - first.x(), stitch.at.y() - first.y()))).unwrap()
}

#[test]
fn req_fill_tat_024_the_rows_still_reach_the_fill_s_sides() {
    // Every fourth row's grid has a point 0.06 mm inside the left side. Without the switch the turn rule
    // (`REQ-FILL-TAT-014`) moves the 2 points of that short stitch apart, and the row's first point lies past
    // the side: the fill is wider than the rectangle, and centred on the hoop it moves by half of that. With
    // the switch the point goes, and every row ends at the sides: the fill is the rectangle's 20 mm wide, no
    // narrower, inside the box it had, at the same place on the right, and as tall.
    let (off, on) = (rectangle("false"), rectangle("true"));
    let (left, right) = (|r: Rect| r.center().x() - r.width() / 2.0, |r: Rect| r.center().x() + r.width() / 2.0);
    assert!((on.width() - 20.0).abs() < 1e-9, "{on:?}");
    assert!(off.width() > 20.0 + 1e-3, "{off:?}");
    assert!((right(on) - right(off)).abs() < 1e-9 && left(on) > left(off), "the left side alone: {off:?} {on:?}");
    assert!((on.height() - off.height()).abs() < 1e-9 && (on.center().y() - off.center().y()).abs() < 1e-9, "as tall: {off:?} {on:?}");
}

proptest! {
    #![proptest_config(stitchcraft_testkit::strategies::config(256))]

    #[test]
    fn req_fill_tat_024_the_grid_between_the_clearances_is_the_stagger_grid(
        angle in -180.0..180.0_f64,
        x in -50.0..50.0_f64,
        y in -50.0..50.0_f64,
        length in 0.0..60.0_f64,
        stitch in 0.5..8.0_f64,
        staggers in 1.0..6.0_f64,
        backwards in any::<bool>(),
    ) {
        let how = |clear| Stitching { grid: Grid { angle, spacing: 0.25, end_spacing: None }, length: stitch, staggers, skip_last: false, jitter: None, clear_ends: clear };
        let (sin, cos) = math::sin_cos(math::to_radians(angle));
        let along = (cos, -sin);
        let (a, b) = (p(x, y), p(x + length * along.0, y + length * along.1));
        let (start, end) = if backwards { (b, a) } else { (a, b) };
        let (all, clear) = (sewn(start, end, &how(false)), sewn(start, end, &how(true)));
        let keep = clearance(stitch);
        // The same start and end.
        prop_assert_eq!(clear[0], start);
        prop_assert_eq!(*clear.last().unwrap(), if length > 0.0 { end } else { start });
        // Each grid point clear of both ends is sewn, and each other point is the start, the end, or on the
        // straight line between the 2 points next to it, which a split puts there.
        let far = |q: &Point| q.distance(start) >= keep - 1e-9 && q.distance(end) >= keep - 1e-9;
        let grid: Vec<Point> = all[1..all.len().saturating_sub(1)].iter().copied().filter(far).collect();
        for q in &grid {
            prop_assert!(clear.iter().any(|c| c.distance(*q) < 1e-9), "{:?} left out", q);
        }
        for (at, q) in clear.iter().enumerate().skip(1).take(clear.len().saturating_sub(2)) {
            let on_grid = all.iter().any(|g| g.distance(*q) < 1e-9);
            // A point that is not the grid's is the one a split adds, next to the start or the end.
            prop_assert!(on_grid || at == 1 || at + 2 == clear.len(), "{:?}", q);
            prop_assert!(!on_grid || far(q), "{:?} too near an end", q);
        }
        // No stitch longer than the longest stitch.
        for pair in clear.windows(2) {
            prop_assert!(pair[0].distance(pair[1]) <= stitch + 1e-6, "{:?}", pair);
        }
    }
}
