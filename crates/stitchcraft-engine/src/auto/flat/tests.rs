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
