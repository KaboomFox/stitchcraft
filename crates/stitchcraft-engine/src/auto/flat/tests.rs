//! A glyph's stroke cut on a slant ends flat along its cut (`REQ-FONT-065`).

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use super::*;
use crate::auto::narrow::piece;
use crate::normalize::region::Polygon;
use crate::normalize::strips;
use stitchcraft_core::Budget;
use stitchcraft_core::math::{tan, to_radians};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// A band 2 mm wide along x, its left end square and its right end cut `slant` degrees from square.
fn band(slant: f64) -> Column {
    let run = 2.0 * tan(to_radians(slant));
    let part = Polygon { outline: vec![p(0.0, 0.0), p(20.0, 0.0), p(20.0 + run, 2.0), p(0.0, 2.0)], holes: Vec::new() };
    let found = strips::columns(&part, piece(&part), &[], 0.4, &mut Budget::DEFAULT.meter()).unwrap().unwrap().unwrap();
    let [column] = found.as_slice() else { panic!("{} columns", found.len()) };
    column.clone()
}

/// How far apart the rails of `column` end at its start, then at its finish.
fn ends(column: &Column) -> [f64; 2] {
    let [one, other] = &column.rails;
    [one[0].distance(other[0]), one.last().unwrap().distance(*other.last().unwrap())]
}

#[test]
fn req_font_065_a_band_cut_40_degrees_from_square_ends_flat_along_its_cut() {
    let column = band(40.0);
    // Ended at the cut's far corner, the rails meet there.
    assert!(ends(&column).iter().any(|&apart| apart < 1e-6), "{:?}", ends(&column));
    let (made, flats) = flattened(vec![column], &[2.0], &mut Budget::DEFAULT.meter()).unwrap();
    let apart = ends(&made[0]);
    // The cut end ends along all of the cut, 2 / cos 40° long.
    let cut = 2.0 / stitchcraft_core::math::cos(to_radians(40.0));
    assert!(apart.iter().any(|&a| (a - cut).abs() < 1e-6), "{apart:?}");
    assert!(flats[0].iter().any(|&flat| flat));
    // No rung lies past where the stitches turn: none reaches into the last 1.5 cut-lengths but at the band's
    // middle line.
    let rungs = &made[0].rungs;
    assert!(rungs.iter().all(|rung| rung.iter().all(|q| q.x() <= 20.0 + 1e-6)), "{rungs:?}");
}

#[test]
fn req_font_065_a_band_cut_60_degrees_or_under_another_column_keeps_its_end() {
    let steep = band(60.0);
    let (made, _) = flattened(vec![steep], &[2.0], &mut Budget::DEFAULT.meter()).unwrap();
    // The rails still meet at the cut's far corner.
    let tip = p(20.0 + 2.0 * tan(to_radians(60.0)), 2.0);
    let [one, other] = &made[0].rails;
    let at_tip = |rail: &Vec<Point>| [rail[0], *rail.last().unwrap()].into_iter().any(|q| q.distance(tip) < 1e-6);
    assert!(at_tip(one) && at_tip(other), "{:?}", made[0].rails);
    // A column's end under another isn't its own.
    let slanted = band(40.0);
    let ((rails, rungs), flat) = flat(slanted.rails.clone(), slanted.rungs.clone(), [true, true], 2.0, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!((rails, rungs, flat), (slanted.rails, slanted.rungs, [false, false]));
}

#[test]
fn req_font_065_flattening_charges_the_budget() {
    let mut meter = Budget { max_stitches: 1, max_work: 5 }.meter();
    assert!(flattened(vec![band(40.0)], &[2.0], &mut meter).is_err());
}

#[test]
fn req_font_065_rails_are_shortened_and_followed() {
    let rail = vec![p(0.0, 0.0), p(2.0, 0.0), p(4.0, 0.0), p(6.0, 2.0)];
    // Without its last 2.83 mm, the cut, the rail ends at its corner.
    assert_eq!(shortened(&rail, 8f64.sqrt(), p(4.0, 0.0)), vec![p(0.0, 0.0), p(2.0, 0.0), p(4.0, 0.0)]);
    // From a point on its first segment to its end.
    assert_eq!(tail(&rail, p(1.0, 0.0)), vec![p(1.0, 0.0), p(2.0, 0.0), p(4.0, 0.0), p(6.0, 2.0)]);
    assert_eq!(at_share(&[p(0.0, 0.0), p(4.0, 0.0)], 0.25), Some(p(1.0, 0.0)));
    assert_eq!(at_share(&[p(0.0, 0.0), p(4.0, 0.0)], 2.0), Some(p(4.0, 0.0)));
    let mut meter = Budget::DEFAULT.meter();
    assert!(straight(&rail, (p(4.0, 0.0), p(6.0, 2.0)), 8f64.sqrt(), 0.01, &mut meter).unwrap());
    assert!(!straight(&rail, (p(4.0, 0.0), p(6.0, 2.0)), 5.0, 0.01, &mut meter).unwrap());
}

#[test]
fn req_font_065_turned_stitches_must_stay_inside() {
    let mut meter = Budget::DEFAULT.meter();
    // 2 parallel rails: every stitch turned between them stays inside.
    let rails = [vec![p(0.0, 0.0), p(10.0, 0.0)], vec![p(0.0, 2.0), p(12.0, 2.0)]];
    assert!(inside(&rails, [p(5.0, 0.0), p(5.0, 2.0)], &mut meter).unwrap());
    // A rail that turns up across the column and back is crossed by the stitches turned to it.
    let crossing = [vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 3.0), p(6.0, 3.0)], vec![p(0.0, 2.0), p(12.0, 2.0)]];
    assert!(!inside(&crossing, [p(5.0, 0.0), p(5.0, 2.0)], &mut meter).unwrap());
    // A rung whose points aren't on the rails has no tail.
    assert!(!inside(&rails, [p(5.0, 1.0), p(5.0, 2.0)], &mut meter).unwrap());
}

/// A column 2 mm wide along x whose rails meet at (12, 0), the second rail folded into the cut from (10, 2),
/// through (11, `kink`): a straight cut 45° from square when `kink` is 1.
fn folded_end(kink: f64) -> [Vec<Point>; 2] {
    [vec![p(0.0, 0.0), p(12.0, 0.0)], vec![p(0.0, 2.0), p(10.0, 2.0), p(11.0, kink), p(12.0, 0.0)]]
}

#[test]
fn req_font_065_a_folded_cut_ends_flat_only_when_straight() {
    let mut meter = Budget::DEFAULT.meter();
    // A folded edge bent 0.14 mm off its chord is no straight cut: the end stays as it is.
    assert!(end(&mut folded_end(1.2), &[], 2.0, &mut meter).unwrap().is_none());
    // Straight, it ends flat. The stitches turn from the column's last rung at or before 1.5 cut-lengths back
    // from the cut's middle, station 11 - 1.5 × 2.83 = 6.76: the rung at x = 4, not the one at x = 8.
    let rungs = [[p(4.0, 0.0), p(4.0, 2.0)], [p(8.0, 0.0), p(8.0, 2.0)]];
    let mut rails = folded_end(1.0);
    let ended = end(&mut rails, &rungs, 2.0, &mut meter).unwrap().unwrap();
    assert!((ended.from - 4.0).abs() < 1e-9, "{}", ended.from);
    // The folded rail stops at the cut's near corner.
    assert_eq!(rails[1].last(), Some(&p(10.0, 2.0)));
    // With no rung of the column, the stitches turn from the cut's near corner, at station 10.
    let ended = end(&mut folded_end(1.0), &[], 2.0, &mut meter).unwrap().unwrap();
    assert!((ended.from - (10.0 - 0.05)).abs() < 1e-9, "{}", ended.from);
}

#[test]
fn req_font_065_a_column_without_rails_or_width_keeps_its_ends() {
    let mut meter = Budget::DEFAULT.meter();
    let short = [vec![p(0.0, 0.0)], vec![p(0.0, 2.0), p(12.0, 0.0)]];
    let ((rails, _), flat_ends) = flat(short.clone(), Vec::new(), [false, false], 2.0, &mut meter).unwrap();
    assert_eq!((rails, flat_ends), (short, [false, false]));
    let slanted = folded_end(1.0);
    let ((rails, _), flat_ends) = flat(slanted.clone(), Vec::new(), [false, false], 0.0, &mut meter).unwrap();
    assert_eq!((rails, flat_ends), (slanted.clone(), [false, false]));
    // With a width, the same column ends flat at its finish.
    let (_, flat_ends) = flat(slanted, Vec::new(), [false, false], 2.0, &mut meter).unwrap();
    assert_eq!(flat_ends, [false, true]);
}

/// [`folded_end`] with its cut running from (10, 2) to (10 + `run`, 0), straight.
fn folded_to(run: f64) -> [Vec<Point>; 2] {
    [vec![p(0.0, 0.0), p(10.0 + run, 0.0)], vec![p(0.0, 2.0), p(10.0, 2.0), p(10.0 + run, 0.0)]]
}

#[test]
fn req_font_065_the_cut_s_slant_length_and_straightness_bound_the_flat_end() {
    let mut meter = Budget::DEFAULT.meter();
    let ends = |mut rails: [Vec<Point>; 2], width: f64, meter: &mut Meter| end(&mut rails, &[], width, meter).unwrap().is_some();
    // 45° from square ends flat, 60° doesn't.
    assert!(ends(folded_to(2.0), 2.1, &mut meter));
    assert!(!ends(folded_to(2.0 * tan(to_radians(60.0))), 2.1, &mut meter));
    // A cut no longer than twice the width ends flat, to the last bit; a longer one doesn't.
    let long = p(10.0, 2.0).distance(p(12.0, 0.0));
    assert!(ends(folded_to(2.0), long / 2.0, &mut meter));
    assert!(!ends(folded_to(2.0), 1.2, &mut meter));
    // A square end with its rails apart stays as it is.
    assert!(!ends([vec![p(0.0, 0.0), p(12.0, 0.0)], vec![p(0.0, 2.0), p(12.0, 2.0)]], 2.0, &mut meter));
    // A folded cut 0.04 mm off its chord is straight, within a twentieth of the width; 0.14 mm isn't.
    assert!(ends(folded_end(1.06), 2.0, &mut meter));
    assert!(!ends(folded_end(1.2), 2.0, &mut meter));
}

#[test]
fn req_font_065_the_turn_starts_at_a_rung_near_the_cut() {
    let mut meter = Budget::DEFAULT.meter();
    // The column's rungs at most a cut, 1.5 cut-lengths and a width, 9.07 mm, from the cut's far corner count:
    // one 9.12 mm away doesn't, and the stitches turn from the cut's near corner.
    let far = [[p(3.1, 0.0), p(3.1, 2.0)]];
    let ended = end(&mut folded_end(1.0), &far, 2.0, &mut meter).unwrap().unwrap();
    assert!((ended.from - 9.95).abs() < 1e-9, "{}", ended.from);
    // A rung near the cut whose ends aren't on the rails isn't one the stitches can turn from: every try passes
    // it by, and they turn from the cut's near corner too.
    let off = [[p(5.0, 0.5), p(5.0, 1.5)]];
    let ended = end(&mut folded_end(1.0), &off, 2.0, &mut meter).unwrap().unwrap();
    assert!((ended.from - 9.95).abs() < 1e-9, "{}", ended.from);
}

#[test]
fn req_font_065_the_rungs_past_the_turn_are_left_out_near_the_end_only() {
    let mut meter = Budget::DEFAULT.meter();
    // The turn starts at the rung at x = 4. The rung at x = 8 lies past it, near the end, and is left out. Rungs
    // as far along but farther from the end than the turn's reach, 8 mm and 3 widths, 14 mm, belong to another
    // stretch of the column: the one 13.5 mm away is left out, the one 15.1 mm away kept.
    let near = [p(9.0, -13.2), p(9.0, -13.4)];
    let away = [p(9.0, -14.8), p(9.0, -15.0)];
    // A rung with one end near the end and the other far is near it.
    let half = [p(9.0, -13.2), p(9.0, -30.0)];
    let rungs = vec![[p(4.0, 0.0), p(4.0, 2.0)], [p(8.0, 0.0), p(8.0, 2.0)], near, away, half];
    let ((_, kept), flat_ends) = flat(folded_end(1.0), rungs, [false, false], 2.0, &mut meter).unwrap();
    assert_eq!(flat_ends, [false, true]);
    assert_eq!(kept, vec![[p(4.0, 0.0), p(4.0, 2.0)], away]);
}

#[test]
fn req_font_065_a_share_of_a_line_is_measured_along_it() {
    let line = [p(0.0, 0.0), p(2.0, 0.0), p(2.0, 2.0)];
    assert_eq!(at_share(&line, 0.75), Some(p(2.0, 1.0)));
}

#[test]
fn req_font_065_an_end_cut_more_than_55_degrees_from_square_stays_as_it_is() {
    let mut meter = Budget::DEFAULT.meter();
    // The rails end apart, along a cut from (12, 0) to (12 + run, 2).
    let apart = |deg: f64| [vec![p(0.0, 0.0), p(12.0, 0.0)], vec![p(0.0, 2.0), p(12.0 + 2.0 * tan(to_radians(deg)), 2.0)]];
    assert!(end(&mut apart(50.0), &[], 2.1, &mut meter).unwrap().is_some());
    assert!(end(&mut apart(60.0), &[], 2.1, &mut meter).unwrap().is_none());
}

// Each case below sits exactly on one of the bounds of `flat`, `end` and their helpers, next to its neighbour
// just past it, so that a bound moved by one value shows.

/// The value nearest `start` for which `f` holds, looked for over 4,000 steps of one value each way.
fn nearest_where(start: f64, f: impl Fn(f64) -> bool) -> f64 {
    let (mut up, mut down) = (start, start);
    for _ in 0..4_000 {
        if f(up) {
            return up;
        }
        if f(down) {
            return down;
        }
        (up, down) = (up.next_up(), down.next_down());
    }
    panic!("no value near {start} holds");
}

#[test]
fn req_font_065_rails_a_nanometre_apart_meet() {
    let mut meter = Budget::DEFAULT.meter();
    // The folded rail ends `gap` from the other: a nanometre is still the 2 rails meeting, and the folded rail
    // stops at the cut's near corner; a hair more is a cut of its own, and the rail stays as it was.
    let last = |gap: f64, meter: &mut Meter| {
        let mut rails = folded_end(1.0);
        rails[1].pop();
        rails[1].push(p(12.0, gap));
        end(&mut rails, &[], 2.0, meter).unwrap();
        rails[1].last().copied().unwrap()
    };
    assert!(last(1e-9, &mut meter).distance(p(10.0, 2.0)) < 1e-6);
    assert_eq!(last(1e-9_f64.next_up(), &mut meter), p(12.0, 1e-9_f64.next_up()));
}

#[test]
fn req_font_065_a_cut_exactly_55_degrees_from_square_ends_flat() {
    let mut meter = Budget::DEFAULT.meter();
    let across = |run: f64| unit(p(12.0, 0.0), p(12.0 + run, 2.0)).unwrap().0;
    let run = nearest_where(2.0 * tan(to_radians(55.0)), |run| across(run) == FLAT);
    let ended = |run: f64, meter: &mut Meter| {
        let mut rails = [vec![p(0.0, 0.0), p(12.0, 0.0)], vec![p(0.0, 2.0), p(12.0 + run, 2.0)]];
        end(&mut rails, &[], 2.1, meter).unwrap().is_some()
    };
    assert!(ended(run, &mut meter));
    let past = nearest_where(run.next_up(), |run| across(run) > FLAT);
    assert!(!ended(past, &mut meter));
}

#[test]
fn req_font_065_a_folded_cut_exactly_its_tolerance_off_straight_is_straight() {
    let mut meter = Budget::DEFAULT.meter();
    let rail = [p(0.0, 2.0), p(0.1, 1.0), p(0.0, 0.0)];
    assert!(straight(&rail, (p(0.0, 2.0), p(0.0, 0.0)), 10.0, 0.1, &mut meter).unwrap());
    assert!(!straight(&rail, (p(0.0, 2.0), p(0.0, 0.0)), 10.0, 0.1_f64.next_down(), &mut meter).unwrap());
}

#[test]
fn req_font_065_a_rail_shortened_to_a_point_exactly_on_its_bound_leaves_it_out() {
    let rail = [p(0.0, 0.0), p(4.0, 0.0), p(10.0, 0.0)];
    let reach = nearest_where(6.0 - 1e-9, |reach| 10.0 - reach - 1e-9 == 4.0);
    assert_eq!(shortened(&rail, reach, p(5.0, 0.0)), vec![p(0.0, 0.0), p(5.0, 0.0)]);
    assert_eq!(shortened(&rail, reach.next_down(), p(5.0, 0.0)), vec![p(0.0, 0.0), p(4.0, 0.0), p(5.0, 0.0)]);
}

#[test]
fn req_font_065_a_point_a_micrometre_off_a_rail_is_not_on_it() {
    let rail = [p(0.0, 0.0), p(10.0, 0.0)];
    assert_eq!(tail(&rail, p(5.0, 1e-6)), vec![p(10.0, 0.0)]);
    let near = 1e-6_f64.next_down();
    assert_eq!(tail(&rail, p(5.0, near)), vec![p(5.0, near), p(10.0, 0.0)]);
}

#[test]
fn req_font_065_a_rung_a_micrometre_from_its_tail_still_starts_it() {
    let mut meter = Budget::DEFAULT.meter();
    // The first rail comes up to the column from below: a rung a micrometre to its left is off both its
    // segments, so its tail starts at the corner, a micrometre from the rung.
    let rails = [vec![p(0.0, -5.0), p(0.0, 0.0), p(10.0, 0.0)], vec![p(0.0, 2.0), p(10.0, 2.0)]];
    assert!(inside(&rails, [p(-1e-6, 0.0), p(0.0, 2.0)], &mut meter).unwrap());
    assert!(!inside(&rails, [p(-1e-6_f64.next_up(), 0.0), p(0.0, 2.0)], &mut meter).unwrap());
}

/// Rails between which the middle stitch turned from the rung at their start, from (4, -`below`) to (5, 2),
/// crosses the floor of a notch in the second rail, `below` above the first: of the 7 stitches turned, only that
/// one crosses a rail. The rails are 8 and 16 mm long, so that every stitch ends exactly where it is planned.
fn notched(below: f64) -> [Vec<Point>; 2] {
    [vec![p(0.0, -below), p(8.0, -below)], vec![p(1.0, 2.0), p(3.0, 2.0), p(3.0, 0.0), p(5.0, 0.0), p(5.0, 2.0), p(13.0, 2.0)]]
}

#[test]
fn req_font_065_a_stitch_a_nanometre_across_a_rail_leaves_the_column() {
    let mut meter = Budget::DEFAULT.meter();
    let rung = |below: f64| [p(0.0, -below), p(1.0, 2.0)];
    // The stitch's first end a nanometre below the floor crosses it; a hair nearer it only touches it.
    let near = 1e-9_f64.next_down();
    assert!(!inside(&notched(1e-9), rung(1e-9), &mut meter).unwrap());
    assert!(inside(&notched(near), rung(near), &mut meter).unwrap());
    // The same with the rails the other way round: the stitch's second end lies below the floor.
    let swapped = |below: f64, meter: &mut Meter| {
        let [first, second] = notched(below);
        let [a, b] = rung(below);
        inside(&[second, first], [b, a], meter).unwrap()
    };
    assert!(!swapped(1e-9, &mut meter));
    assert!(swapped(near, &mut meter));
}

#[test]
fn req_font_065_a_rung_exactly_its_reach_from_the_end_stays() {
    let mut meter = Budget::DEFAULT.meter();
    // The turn starts at the rung at x = 4, 8 mm before the tip at (12, 0): rungs past it within 8 mm and 3
    // widths of the tip are left out, and one exactly that far away stays.
    let kept = |far: f64, meter: &mut Meter| {
        let rungs = vec![[p(4.0, 0.0), p(4.0, 2.0)], [p(12.0, -far), p(12.0, -far)]];
        let ((_, kept), _) = flat(folded_end(1.0), rungs, [false, false], 2.0, meter).unwrap();
        kept.len()
    };
    assert_eq!(kept(14.0, &mut meter), 2);
    assert_eq!(kept(14.0_f64.next_down(), &mut meter), 1);
}
