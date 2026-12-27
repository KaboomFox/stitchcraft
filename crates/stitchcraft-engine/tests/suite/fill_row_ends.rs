//! A tatami fill's rows with `clear_row_ends` (`REQ-FILL-TAT-024`): each row is sewn as without the setting,
//! its turns kept, and then the needle points nearer its first or last point than a quarter of the longest
//! stitch, and at most 0.5 mm, are left out, and a first or last stitch longer than the longest stitch is split
//! into equal parts. Its first and last point stay where they are, so the fill reaches as far as before.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use proptest::prelude::*;
use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::{Budget, Mm, Point, math};
use stitchcraft_engine::generators::running::RunningParams;
use stitchcraft_engine::generators::tatami::TatamiParams;
use stitchcraft_engine::generators::tatami::rows::Grid;
use stitchcraft_engine::generators::tatami::sew::{Pull, Travel};
use stitchcraft_engine::generators::tatami::stitches::{CLEAR_MOST, CLEAR_SHARE, Stitching, clear_row, clearance, row_points};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::StitchPlan;
use stitchcraft_testkit::designs::{RED, fill, p, planned};

/// Rows at 0°, 0.25 mm apart, sewn in stitches of `length` mm staggered over 4 rows.
fn stitching(length: f64) -> Stitching {
    Stitching {
        grid: Grid { angle: 0.0, spacing: 0.25, end_spacing: None },
        length,
        staggers: 4.0,
        skip_last: false,
        jitter: None,
        clear_ends: false,
        sections: false,
    }
}

/// The row from `start` to `end` as sewn with `how`, its ends cleared.
fn cleared(start: Point, end: Point, how: &Stitching) -> Vec<Point> {
    let sewn = row_points(start, end, how, &mut SplitMix64::new(1), &mut Budget::DEFAULT.meter()).unwrap();
    clear_row(&sewn, how.length, &mut Budget::DEFAULT.meter()).unwrap()
}

/// The x of each point of a horizontal row, rounded to a nanometre.
fn xs(points: &[Point]) -> Vec<f64> {
    points.iter().map(|q| (q.x() * 1e9).round() / 1e9).collect()
}

/// The row at y = 0, whose grid points lie at whole multiples of 4 mm, from `from` to `to`, its ends cleared.
fn row(from: f64, to: f64) -> Vec<f64> {
    xs(&cleared(p(from, 0.0), p(to, 0.0), &stitching(4.0)))
}

#[test]
fn req_fill_tat_024_the_clearance_is_a_quarter_stitch_and_at_most_half_a_millimetre() {
    assert_eq!((CLEAR_SHARE, CLEAR_MOST), (0.25, 0.5));
    // A quarter of a short stitch; half a millimetre from a stitch of 2 mm, where the two meet, and above.
    assert_eq!([clearance(1.0), clearance(2.0), clearance(4.0)], [0.25, 0.5, 0.5]);
}

#[test]
fn req_fill_tat_024_points_keep_clear_of_the_row_s_first_and_last() {
    // From -1.3 to 18.7 the grid's points are 0, 4, 8, 12 and 16, all 0.5 mm or more from both ends: the row is
    // as sewn.
    assert_eq!(row(-1.3, 18.7), [-1.3, 0.0, 4.0, 8.0, 12.0, 16.0, 18.7]);
    // A point exactly 0.5 mm from an end stays, at the start and at the end.
    assert_eq!(row(-0.5, 4.5), [-0.5, 0.0, 4.0, 4.5]);
    // Nearer, it goes, and the first and the last stay where they are: the first and the last stitch, 4.06 and
    // 4.49 mm, are then split in 2 (below).
    assert_eq!(row(-0.06, 8.49), [-0.06, 1.97, 4.0, 6.245, 8.49]);
    // Sewn the other way the row ends at 0, its last grid point, within 0.1 mm of its end (`REQ-FILL-TAT-003`):
    // the last point is 0, and 4 stays.
    assert_eq!(xs(&cleared(p(8.49, 0.0), p(-0.06, 0.0), &stitching(4.0))), [8.49, 6.245, 4.0, 0.0]);
    // With stitches of 1 mm the clearance is a quarter of one: a point 0.25 mm from the first stays, and one
    // 0.24 mm from it goes, and the first stitch, 1.24 mm, splits.
    assert_eq!(xs(&cleared(p(-0.25, 0.0), p(1.5, 0.0), &stitching(1.0))), [-0.25, 0.0, 1.0, 1.5]);
    assert_eq!(xs(&cleared(p(-0.24, 0.0), p(1.5, 0.0), &stitching(1.0))), [-0.24, 0.38, 1.0, 1.5]);
    // The ends are the row's own first and last points, wherever the turns put them: here the first lies 0.3
    // mm from the point after it, as a turn leaves it, and that point goes.
    let moved = [p(-0.438, 0.0), p(-0.138, 0.0), p(0.693, 0.0), p(1.706, 0.0)];
    assert_eq!(xs(&clear_row(&moved, 4.0, &mut Budget::DEFAULT.meter()).unwrap()), [-0.438, 0.693, 1.706]);
}

#[test]
fn req_fill_tat_024_a_long_end_stitch_splits_into_equal_parts() {
    // 0 goes, 0.49 mm from the first, and so does 16, 0.49 mm from the last: the first and the last stitch, 4.49
    // mm, are each split in 2 equal parts, and the stitches between stay a stitch long.
    assert_eq!(row(-0.49, 16.49), [-0.49, 1.755, 4.0, 8.0, 12.0, 14.245, 16.49]);
    // A stitch within a millionth of a millimetre of the longest stitch is not split; a longer one is.
    assert_eq!(row(-4.000_000_5, 2.0), [-4.000_000_5, 0.0, 2.0]);
    assert_eq!(row(-4.000_002, 2.0), [-4.000_002, -2.000_001, 0.0, 2.0]);
    // The millionth itself is within it: a stitch of the longest stitch and exactly a millionth stays whole.
    let at_most = [p(0.0, 0.0), p(4.0 + 1e-6, 0.0)];
    assert_eq!(clear_row(&at_most, 4.0, &mut Budget::DEFAULT.meter()).unwrap(), at_most);
    // So too a row of one stitch: from -0.3 to 4.4 both its grid points go, and its 4.7 mm are 2 stitches.
    assert_eq!(row(-0.3, 4.4), [-0.3, 2.05, 4.4]);
    // A split adds a stitch to the plan's count, as any needle point does: 2 here.
    let sewn = row_points(p(-0.49, 0.0), p(16.49, 0.0), &stitching(4.0), &mut SplitMix64::new(1), &mut Budget::DEFAULT.meter()).unwrap();
    let mut meter = Budget::DEFAULT.meter();
    clear_row(&sewn, 4.0, &mut meter).unwrap();
    assert_eq!(Budget::DEFAULT.meter().stitches_left() - meter.stitches_left(), 2);
    // With random lengths, a stitch between the ends longer than the longest stitch stays as it is: only the
    // first and the last are split.
    let random = Stitching { jitter: Some(0.5), ..stitching(4.0) };
    let points = cleared(p(0.0, 0.0), p(60.0, 0.0), &random);
    let lengths: Vec<f64> = points.windows(2).map(|pair| pair[0].distance(pair[1])).collect();
    assert!(lengths[1..lengths.len() - 1].iter().any(|&length| length > 4.0 + 1e-6), "{lengths:?}");
    assert!(lengths[0] <= 4.0 + 1e-6 && lengths[lengths.len() - 1] <= 4.0 + 1e-6, "{lengths:?}");
}

#[test]
fn req_fill_tat_024_short_rows() {
    // A row shorter than twice the clearance keeps no point between its ends: from -0.4 to 0.4, 0 goes.
    assert_eq!(row(-0.4, 0.4), [-0.4, 0.4]);
    // A row shorter than the longest stitch keeps a point clear of both ends, and is never split.
    assert_eq!(row(-1.5, 1.5), [-1.5, 0.0, 1.5]);
    assert_eq!(row(-0.2, 3.5), [-0.2, 3.5]);
    // A row of one point is that point, and a row of none is none.
    assert_eq!(row(2.0, 2.0), [2.0]);
    assert_eq!(clear_row(&[], 4.0, &mut Budget::DEFAULT.meter()).unwrap(), []);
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

/// A fill of `ring`, with its turns kept as automatic digitizing keeps them when `turns`, with `clear_row_ends`
/// set to `clear`, planned with the design's origin at (0, 0); with or without its underlay.
fn plan_of(ring: &[(f64, f64)], (turns, clear, underlay): (&str, &str, &str)) -> StitchPlan {
    let settings = [("turn_stitches", turns), ("fill_underlay", underlay), ("clear_row_ends", clear)];
    planned(vec![fill("shape", &[ring], &RED, &settings)]).plan.unwrap()
}

/// Checks that `on`, a plan with the setting, keeps the box of `off`, the plan without it, and every row's first
/// and last needle point: each of its needle points is one of `off`'s or lies on the straight line between the
/// 2 of `off`'s it lies between, as a split puts it, and each of `off`'s needle points that it leaves out lies
/// within the clearance of `stitch` of a point that both have.
fn keeps_the_row_ends(off: &StitchPlan, on: &StitchPlan, stitch: f64) {
    let (a, b) = (off.bounds().unwrap(), on.bounds().unwrap());
    let same = a.center().distance(b.center()) < 1e-9 && (a.width() - b.width()).abs() < 1e-9 && (a.height() - b.height()).abs() < 1e-9;
    assert!(same, "{a:?} {b:?}");
    let (main, rule): (Vec<Point>, Vec<Point>) = (off.stitches().map(|s| s.at).collect(), on.stitches().map(|s| s.at).collect());
    let has = |points: &[Point], q: Point| points.iter().any(|r| r.distance(q) < 1e-9);
    // A point that isn't one of `off`'s lies on the straight line between the points of `off` before and after it.
    for (at, &q) in rule.iter().enumerate().filter(|&(_, &q)| !has(&main, q)) {
        let before = rule[..at].iter().rev().find(|&&r| has(&main, r)).unwrap();
        let after = rule[at + 1..].iter().find(|&&r| has(&main, r)).unwrap();
        assert!((before.distance(q) + q.distance(*after) - before.distance(*after)).abs() < 1e-9, "{q:?} off the line");
    }
    let both: Vec<Point> = rule.iter().copied().filter(|&q| has(&main, q)).collect();
    let gone: Vec<Point> = main.iter().copied().filter(|&q| !has(&rule, q)).collect();
    assert_ne!(main, rule, "the setting changes the fill");
    for q in gone {
        assert!(both.iter().any(|r| r.distance(q) < clearance(stitch) + 1e-9), "{q:?} left out, far from a point kept");
    }
}

#[test]
fn req_fill_tat_024_the_rows_reach_as_far_as_without_the_setting() {
    // A rectangle 20 mm wide whose every fourth row has a grid point 0.06 mm inside its left side: the turn rule
    // moves a row's first point past the side there (`REQ-FILL-TAT-014`), and the fill is wider than 20 mm. With
    // the setting it is as wide, at the same place.
    let rectangle = [(0.94, 0.0), (20.94, 0.0), (20.94, 10.0), (0.94, 10.0)];
    let (off, on) = (plan_of(&rectangle, ("true", "false", "false")), plan_of(&rectangle, ("true", "true", "false")));
    assert!(off.bounds().unwrap().width() > 20.0 + 1e-3, "the turn rule moves a row's end out");
    assert_eq!(off.bounds(), on.bounds());
    // A rectangle whose rows have a grid point 0.4 mm inside a side, as long as the shortest stitch or longer:
    // it goes, with the turns kept and without.
    let rectangle = [(0.6, 0.0), (20.6, 0.0), (20.6, 10.0), (0.6, 10.0)];
    for turns in ["true", "false"] {
        keeps_the_row_ends(&plan_of(&rectangle, (turns, "false", "false")), &plan_of(&rectangle, (turns, "true", "false")), 4.0);
    }
    // A fill with curved edges and an underlay: a disc 12 mm across. Its first and last stitches that the turns
    // made longer than the longest stitch split.
    let disc: Vec<(f64, f64)> = (0..72)
        .map(|k| {
            let (sin, cos) = math::sin_cos(math::to_radians(f64::from(k) * 5.0));
            (10.0 + 6.0 * cos, 10.0 + 6.0 * sin)
        })
        .collect();
    keeps_the_row_ends(&plan_of(&disc, ("true", "false", "true")), &plan_of(&disc, ("true", "true", "true")), 4.0);
}

#[test]
fn req_fill_tat_027_a_run_goes_round_the_edge_after_the_rows() {
    let square = [(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (0.0, 10.0)];
    let points = |set: &[(&str, &str)]| -> Vec<Point> {
        let set = [&[("fill_underlay", "false")], set].concat();
        planned(vec![fill("shape", &[&square], &RED, &set)]).plan.unwrap().stitches().map(|s| s.at).collect()
    };
    // Off by default, and off it changes nothing.
    let off = points(&[]);
    assert_eq!(off, points(&[("edge_run", "false")]));
    let on = points(&[("edge_run", "true")]);
    // The rows come first, as without it: all but the lock stitches at their end.
    let rows = off.iter().zip(&on).take_while(|(a, b)| a == b).count();
    assert!(rows + 12 > off.len(), "{rows} of {}", off.len());
    // Then the run: it lies within 0.1 mm of the edge, and goes round all of it.
    let from_edge = |q: &Point| q.x().abs().min((q.x() - 20.0).abs()).min(q.y().abs()).min((q.y() - 10.0).abs());
    let run = &on[rows - 1..];
    assert!(run.iter().all(|q| from_edge(q) <= 0.1 + 1e-6), "{run:?}");
    let long: f64 = run.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    assert!(long >= 60.0 - 0.5, "{long}");
    for (x, y) in square {
        assert!(run.iter().any(|q| q.distance(p(x, y)) < 0.11), "{x} {y}");
    }
}

proptest! {
    #![proptest_config(stitchcraft_testkit::strategies::config(256))]

    #[test]
    fn req_fill_tat_024_the_points_between_the_clearances_are_the_row_s(
        angle in -180.0..180.0_f64,
        x in -50.0..50.0_f64,
        y in -50.0..50.0_f64,
        length in 0.0..60.0_f64,
        stitch in 0.5..8.0_f64,
        staggers in 1.0..6.0_f64,
        backwards in any::<bool>(),
    ) {
        let how = Stitching { grid: Grid { angle, spacing: 0.25, end_spacing: None }, length: stitch, staggers, skip_last: false, jitter: None, clear_ends: false, sections: false };
        let (sin, cos) = math::sin_cos(math::to_radians(angle));
        let along = (cos, -sin);
        let (a, b) = (p(x, y), p(x + length * along.0, y + length * along.1));
        let (start, end) = if backwards { (b, a) } else { (a, b) };
        let all = row_points(start, end, &how, &mut SplitMix64::new(1), &mut Budget::DEFAULT.meter()).unwrap();
        let clear = clear_row(&all, stitch, &mut Budget::DEFAULT.meter()).unwrap();
        let (first, last) = (all[0], all[all.len() - 1]);
        let keep = clearance(stitch);
        // The same first and last.
        prop_assert_eq!(clear[0], first);
        prop_assert_eq!(clear[clear.len() - 1], last);
        // Each point clear of both is kept, and each other point kept is one a split adds, next to an end.
        let far = |q: &Point| q.distance(first) >= keep && q.distance(last) >= keep;
        for q in all.iter().skip(1).take(all.len().saturating_sub(2)).filter(|q| far(q)) {
            prop_assert!(clear.contains(q), "{:?} left out", q);
        }
        for (at, q) in clear.iter().enumerate().skip(1).take(clear.len().saturating_sub(2)) {
            let sewn = all.contains(q);
            prop_assert!(sewn || at == 1 || at + 2 == clear.len(), "{:?}", q);
            prop_assert!(!sewn || far(q), "{:?} too near an end", q);
        }
        // No stitch longer than the longest stitch.
        for pair in clear.windows(2) {
            prop_assert!(pair[0].distance(pair[1]) <= stitch + 1e-6, "{:?}", pair);
        }
    }
}
