//! The even zigzag's conformance cases (`REQ-SAT-033`): a satin column whose `even_zigzag` is on sews each
//! stitch over and each stitch back slanted by half a step, with one stitch straight across each end of an
//! open column and none at a ring's, its gaps equal along each section.
//!
//! The cases sew straight columns along x, the first rail at y = 0 and the second at the column's width, with
//! no pull compensation and no short stitches unless a case says so.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::Point;
use stitchcraft_core::math::{atan2, to_degrees};
use stitchcraft_testkit::designs::{polylines, rings};
use stitchcraft_testkit::satins::{NO_SHORT_STITCHES, ladder, sewn_satin};

/// The needle points of a column `length` long and `width` wide, `spacing` apart, sewn as an even zigzag
/// with `params` more.
fn even(length: f64, width: f64, spacing: &str, params: &[(&str, &str)]) -> Vec<Point> {
    let mut all = vec![("even_zigzag", "true"), ("zigzag_spacing_mm", spacing), NO_SHORT_STITCHES];
    all.extend_from_slice(params);
    let (points, warnings) = sewn_satin(&ladder(length, width, &[]), &all);
    assert!(warnings.is_empty(), "{warnings:?}");
    points
}

/// How far each stitch of `points` slants from straight across the column, in degrees.
fn slants(points: &[Point]) -> Vec<f64> {
    points.windows(2).map(|w| to_degrees(atan2((w[1].x() - w[0].x()).abs(), (w[1].y() - w[0].y()).abs()))).collect()
}

/// The distances along x between the needle points of `points` that lie apart, sorted along the column.
fn gaps(points: &[Point]) -> Vec<f64> {
    let mut x: Vec<f64> = points.iter().map(|point| point.x()).collect();
    x.sort_by(f64::total_cmp);
    x.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    x.windows(2).map(|w| w[1] - w[0]).collect()
}

#[test]
fn req_sat_033_every_stitch_over_and_back_slants_half_a_step() {
    // A column 2.0 by 20 mm at a spacing of 0.28 mm: the needle moves 0.14 mm along at each stitch, a slant
    // of atan(0.14 / 2) = 4.0°, but for the stitch straight across each end.
    let points = even(20.0, 2.0, "0.28", &[]);
    let slant = slants(&points);
    let (first, inner, last) = (slant[0], &slant[1..slant.len() - 1], slant[slant.len() - 1]);
    assert!(inner.iter().all(|s| (s - 4.0).abs() <= 1.0), "{slant:?}");
    assert!(first <= 1.0 && last <= 1.0, "the ends straight across: {first}°, {last}°");
}

#[test]
fn req_sat_033_an_open_column_reaches_its_ends_with_a_stitch_straight_across() {
    let points = even(20.0, 2.0, "0.28", &[]);
    let (first, second) = (points[0], points[1]);
    let (last, before) = (points[points.len() - 1], points[points.len() - 2]);
    assert!(first.x().abs() <= 0.05 && second.x().abs() <= 0.05, "{first:?} {second:?}");
    assert!((last.x() - 20.0).abs() <= 0.05 && (before.x() - 20.0).abs() <= 0.05, "{before:?} {last:?}");
    assert!((first.y() - second.y()).abs() > 1.9 && (last.y() - before.y()).abs() > 1.9, "across the column");
}

#[test]
fn req_sat_033_the_gaps_along_an_open_column_are_equal() {
    // 20.1 mm at 0.28 mm: 72 equal steps of 0.279 mm, and 144 half steps of 0.140 mm between the needle
    // points, where the pairs of Ink/Stitch's placing leave a last gap of 0.1 mm.
    let gaps = gaps(&even(20.1, 2.0, "0.28", &[]));
    let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
    assert!(gaps.iter().all(|gap| (gap - mean).abs() <= 0.01), "mean {mean}: {gaps:?}");
    assert_eq!(gaps.len(), 144, "{gaps:?}");
}

#[test]
fn req_sat_033_the_whole_column_is_divided_and_its_rungs_only_map_the_steps() {
    // Rungs at 0.1 and 1 mm on a column 4.1 mm long, at a spacing of 0.4 mm: 11 steps of 0.373 mm along the
    // whole column, 22 half steps between the needle points, wherever the rungs cut it.
    let params = [("even_zigzag", "true"), ("zigzag_spacing_mm", "0.4"), NO_SHORT_STITCHES];
    let (points, _) = sewn_satin(&ladder(4.1, 2.0, &[0.1, 1.0]), &params);
    let gaps = gaps(&points);
    assert_eq!(gaps.len(), 22, "{gaps:?}");
    assert!(gaps.iter().all(|gap| (gap - 4.1 / 22.0).abs() < 1e-9), "{gaps:?}");
}

#[test]
fn req_sat_033_the_steps_are_measured_across_the_column() {
    // Rails 20 mm long whose pairs lean at 45°, from (x, 0) to (x + 2, 2): the column is 20 × 0.707 = 14.14
    // mm long across its pairs, 36 steps no longer than 0.4 mm, so a rail's needle holes lie 20 / 36 = 0.556
    // mm apart along it.
    let rails: [&[(f64, f64)]; 2] = [&[(0.0, 0.0), (20.0, 0.0)], &[(2.0, 2.0), (22.0, 2.0)]];
    let params = [("even_zigzag", "true"), ("zigzag_spacing_mm", "0.4"), NO_SHORT_STITCHES];
    let (points, _) = sewn_satin(&polylines(&rails), &params);
    assert_eq!(points.len(), 2 * 36 + 3);
    let first: Vec<f64> = points.iter().filter(|q| q.y() < 1.0).map(|q| q.x()).collect();
    let holes: Vec<f64> = first.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(holes[1..holes.len() - 1].iter().all(|hole| (hole - 20.0 / 36.0).abs() < 1e-6), "{holes:?}");
}

#[test]
fn req_sat_033_a_ring_has_no_stitch_straight_across_its_ends() {
    // A square ring 2 mm wide: it starts on the first rail, goes on to the second half a step along, and
    // comes back to where it began.
    let ring = rings(&[&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)], &[(2.0, 2.0), (18.0, 2.0), (18.0, 18.0), (2.0, 18.0)]]);
    let params = [("even_zigzag", "true"), ("zigzag_spacing_mm", "0.4"), NO_SHORT_STITCHES];
    let (points, _) = sewn_satin(&ring, &params);
    let (first, second) = (points[0], points[1]);
    assert!(first.distance(Point::new(0.0, 0.0).unwrap()) < 1e-9, "{first:?}");
    assert!(second.distance(Point::new(2.0, 2.0).unwrap()) > 0.1, "half a step along: {second:?}");
    assert!(first.distance(*points.last().unwrap()) < 1e-9, "closed");
}

#[test]
fn req_sat_033_off_and_other_methods_sew_as_before() {
    let (on, _) = sewn_satin(&ladder(5.0, 2.0, &[]), &[("even_zigzag", "false"), NO_SHORT_STITCHES]);
    let (off, _) = sewn_satin(&ladder(5.0, 2.0, &[]), &[NO_SHORT_STITCHES]);
    assert_eq!(on, off);
    for method in ["e_stitch", "s_stitch", "zigzag"] {
        let with = [("even_zigzag", "true"), ("satin_method", method), NO_SHORT_STITCHES];
        let (even, _) = sewn_satin(&ladder(5.0, 2.0, &[]), &with);
        let (plain, _) = sewn_satin(&ladder(5.0, 2.0, &[]), &[("satin_method", method), NO_SHORT_STITCHES]);
        assert_eq!(even, plain, "{method}");
    }
}

#[test]
fn req_sat_033_a_stitch_over_splits_from_the_first_rail_and_a_stitch_back_from_its_end() {
    // A column 6 mm wide, split simply every 2.5 mm: the first stitch, straight across from (0, 0) to (0, 6),
    // splits 2.5 and 5 mm from its start. The stitch back after it splits from its end on the first rail, so
    // its splits lie as far from the first rail.
    let points = even(2.0, 6.0, "0.4", &[("max_stitch_length_mm", "2.5"), ("split_method", "simple")]);
    let near = |q: Point, x: f64, y: f64| (q.x() - x).abs() < 1e-9 && (q.y() - y).abs() < 1e-9;
    assert!(near(points[0], 0.0, 0.0) && near(points[1], 0.0, 2.5) && near(points[2], 0.0, 5.0) && near(points[3], 0.0, 6.0), "{points:?}");
    // The stitch back from (0, 6) to the first rail's next point, points[6], splits 5 and 2.5 mm from it.
    let from_end = |q: Point| q.distance(points[6]);
    assert!((from_end(points[4]) - 5.0).abs() < 1e-9 && (from_end(points[5]) - 2.5).abs() < 1e-9, "{points:?}");
}

#[test]
fn req_sat_033_a_staggered_split_starts_from_the_stitch_s_own_number() {
    // Staggered every 2.5 mm over 4 stitches: the first stitch, number 0, splits where the simple method
    // does, 2.5 and 5 mm from its start; the next starts a quarter of 2.5 mm on.
    let points = even(2.0, 6.0, "0.4", &[("max_stitch_length_mm", "2.5"), ("split_method", "staggered")]);
    let near = |q: Point, x: f64, y: f64| (q.x() - x).abs() < 1e-9 && (q.y() - y).abs() < 1e-9;
    assert!(near(points[1], 0.0, 2.5) && near(points[2], 0.0, 5.0), "{points:?}");
}
