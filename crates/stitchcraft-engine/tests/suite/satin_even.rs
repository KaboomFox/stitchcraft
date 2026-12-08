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
use stitchcraft_testkit::designs::rings;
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
fn req_sat_033_each_section_is_divided_into_the_fewest_equal_steps_no_longer_than_the_spacing() {
    // A rung at 1 mm: the first section of 1 mm takes 3 steps of 0.333 mm at a spacing of 0.4 mm, and the
    // second of 3 mm takes 8 of 0.375 mm.
    let mut all = vec![("even_zigzag", "true"), ("zigzag_spacing_mm", "0.4"), NO_SHORT_STITCHES];
    all.push(("satin_method", "satin_column"));
    let (points, _) = sewn_satin(&ladder(4.0, 2.0, &[1.0]), &all);
    let gaps = gaps(&points);
    assert_eq!(gaps.len(), 22, "{gaps:?}");
    assert!(gaps[..6].iter().all(|gap| (gap - 1.0 / 6.0).abs() < 1e-9), "{gaps:?}");
    assert!(gaps[6..].iter().all(|gap| (gap - 3.0 / 16.0).abs() < 1e-9), "{gaps:?}");
}

#[test]
fn req_sat_033_a_ring_has_no_stitch_straight_across_its_ends() {
    // A square ring 2 mm wide: it starts on the first rail, goes on to the second half a step along, and
    // comes back to where it began, an odd count of needle points; an open column's 2 stitches straight
    // across make it even.
    let ring = rings(&[&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)], &[(2.0, 2.0), (18.0, 2.0), (18.0, 18.0), (2.0, 18.0)]]);
    let params = [("even_zigzag", "true"), ("zigzag_spacing_mm", "0.4"), NO_SHORT_STITCHES];
    let (points, _) = sewn_satin(&ring, &params);
    let (first, second) = (points[0], points[1]);
    assert!(first.distance(Point::new(0.0, 0.0).unwrap()) < 1e-9, "{first:?}");
    assert!(second.distance(Point::new(2.0, 2.0).unwrap()) > 0.1, "half a step along: {second:?}");
    assert!(first.distance(*points.last().unwrap()) < 1e-9, "closed");
    assert_eq!(points.len() % 2, 1, "{} points", points.len());
    let open = even(20.0, 2.0, "0.4", &[]);
    assert_eq!(open.len() % 2, 0, "{} points", open.len());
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
fn zz_debug_print() {
    let points = even(2.0, 2.0, "0.28", &[]);
    for p in &points {
        println!("P {:.4} {:.4}", p.x(), p.y());
    }
    let ring = rings(&[&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)], &[(2.0, 2.0), (18.0, 2.0), (18.0, 18.0), (2.0, 18.0)]]);
    let (points, _) = sewn_satin(&ring, &[("even_zigzag", "true"), ("zigzag_spacing_mm", "0.4"), NO_SHORT_STITCHES]);
    for p in points.iter().take(12) {
        println!("R {:.4} {:.4}", p.x(), p.y());
    }
    for p in points.iter().rev().take(4) {
        println!("R- {:.4} {:.4}", p.x(), p.y());
    }
    for w in points.windows(2) {
        let (dx, dy) = (w[1].x() - w[0].x(), w[1].y() - w[0].y());
        if dx.abs() < 1e-6 || dy.abs() < 1e-6 {
            println!("S {:?} {:?}", (w[0].x(), w[0].y()), (w[1].x(), w[1].y()));
        }
    }
}
