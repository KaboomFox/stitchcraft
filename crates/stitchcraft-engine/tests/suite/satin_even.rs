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
fn req_sat_033_a_section_counts_its_longer_part_and_lays_its_steps_at_one_fraction_of_both() {
    // Both rails run 4 mm, cut by a rung that leans from 1 mm along the first to 2 mm along the second. The
    // first section counts its second rail's 2 mm and the next its first rail's 3 mm: 5 mm in 10 steps of
    // 0.5 mm, 20 half steps, the 8th at the rung. The open column takes the second rail's points at the even
    // half steps and the first rail's at the odd ones, each at its fraction of the section.
    let rails: [&[(f64, f64)]; 3] = [&[(0.0, 0.0), (4.0, 0.0)], &[(0.0, 2.0), (4.0, 2.0)], &[(0.75, -0.5), (2.25, 2.5)]];
    let params = [("even_zigzag", "true"), ("zigzag_spacing_mm", "0.5"), NO_SHORT_STITCHES];
    let (points, _) = sewn_satin(&polylines(&rails), &params);
    let at = |x: f64, y: f64| points.iter().any(|q| (q.x() - x).abs() < 1e-9 && (q.y() - y).abs() < 1e-9);
    assert!(at(1.0, 2.0) && at(2.0, 2.0), "the 4th and 8th half steps: {points:?}");
    assert!(at(0.375, 0.0) && at(1.25, 0.0), "the 3rd and 9th: {points:?}");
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

