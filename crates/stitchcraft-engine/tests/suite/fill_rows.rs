//! The rows of a tatami fill (`REQ-FILL-TAT-002`, `REQ-FILL-TAT-010`): at the fill's angle, a whole number
//! of row spacings from the design's origin, graded towards the end row spacing when one is set, and cut
//! where they meet the outline, as Ink/Stitch lays them.
//!
//! The rows are laid before they are routed and sewn (`tests/suite/fill_routing.rs`), and their settings are
//! read and checked.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, ElementId, Point, math};
use stitchcraft_engine::design::{Element, FillRule, Path, Segment, Shape, Subpath};
use stitchcraft_engine::generators::tatami::TatamiParams;
use stitchcraft_engine::generators::tatami::rows::{Grid, Row, rows};
use stitchcraft_engine::normalize::region::{Polygon, build};
use stitchcraft_params::ParamSet;
use stitchcraft_testkit::designs::{RED, line, messages, p, planned};

/// The region's one part, of the closed polygon through `corners`.
fn part(corners: &[(f64, f64)]) -> Polygon {
    let (&(x, y), rest) = corners.split_first().unwrap();
    let path =
        Path { subpaths: vec![Subpath { start: p(x, y), segments: rest.iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(), closed: true }] };
    build(&path, FillRule::NonZero, &mut Budget::DEFAULT.meter()).unwrap().region.parts.remove(0)
}

fn laid(part: &Polygon, grid: Grid) -> Vec<Row> {
    rows(part, &grid, &mut Budget::DEFAULT.meter()).unwrap()
}

/// A regular polygon of 60 corners round (`cx`, `cy`), as near a circle of `radius` as rows need.
fn round(cx: f64, cy: f64, radius: f64) -> Vec<(f64, f64)> {
    (0..60)
        .map(|k| {
            let (sin, cos) = math::sin_cos(f64::from(k) * std::f64::consts::TAU / 60.0);
            (cx + radius * cos, cy + radius * sin)
        })
        .collect()
}

#[test]
fn req_fill_tat_002_rows_are_the_row_spacing_apart_and_a_whole_number_of_spacings_from_the_origin() {
    // A disc at 30°, rows 0.4 apart: each row lies a whole number of spacings from the origin, measured
    // across the rows, and every segment's ends lie on its row.
    let disc = part(&round(12.3, 7.9, 5.0));
    let found = laid(&disc, Grid { angle: 30.0, spacing: 0.4, end_spacing: None });
    assert_eq!(found.len(), 25);
    let across = |q: Point| q.x() * 0.5 + q.y() * 3f64.sqrt() / 2.0;
    for (row, next) in found.iter().zip(&found[1..]) {
        assert!((next.across - row.across - 0.4).abs() < 1e-9);
    }
    for row in &found {
        assert!(((row.across / 0.4) - (row.across / 0.4).round()).abs() < 1e-9, "{}", row.across);
        for segment in &row.segments {
            assert!((across(segment.start) - row.across).abs() < 1e-9 && (across(segment.end) - row.across).abs() < 1e-9);
        }
    }
    // Two fills side by side at the same angle and spacing share their rows: where they meet, their rows
    // lie on the same lines.
    let left = laid(&part(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]), Grid { angle: 15.0, spacing: 0.5, end_spacing: None });
    let right = laid(&part(&[(10.0, 0.0), (20.0, 0.0), (20.0, 10.0), (10.0, 10.0)]), Grid { angle: 15.0, spacing: 0.5, end_spacing: None });
    let shared = left.iter().filter(|row| right.iter().any(|other| (other.across - row.across).abs() < 1e-9)).count();
    assert!(shared > 10, "{shared}");
}

#[test]
fn req_fill_tat_002_a_part_s_rows_run_from_its_near_side_to_before_its_far_side() {
    // A square 10 mm wide from `start` on both axes, at 0° and at 90°: its rows are those a whole number of
    // spacings from the origin that lie on its near side or past it, and before its far side. That holds
    // however the spacing rounds in binary, and wherever the region puts the corners on its grid, a hair
    // off the rows on the sides.
    let cases = [
        // start, spacing, rows, first row
        (5.0, 0.1, 100, 5.0),
        (5.0, 0.2, 50, 5.0),
        (5.0, 0.25, 40, 5.0),
        (5.0, 0.3, 33, 5.1),
        (5.1, 0.1, 100, 5.1),
        (5.1, 0.2, 50, 5.2),
        (5.1, 0.3, 34, 5.1),
        (5.3, 0.3, 33, 5.4),
    ];
    for (start, spacing, count, first) in cases {
        let end = start + 10.0;
        let square = part(&[(start, start), (end, start), (end, end), (start, end)]);
        for angle in [0.0, 90.0] {
            let found = laid(&square, Grid { angle, spacing, end_spacing: None });
            let at = |row: &Row| row.across;
            let said = format!("{start} mm, {angle}°, {spacing} mm: {} rows, {:?} to {:?}", found.len(), found.first().map(at), found.last().map(at));
            assert_eq!(found.len(), count, "{said}");
            let last = first + f64::from(u32::try_from(count - 1).unwrap()) * spacing;
            assert!((found[0].across - first).abs() < 1e-9 && (found[count - 1].across - last).abs() < 1e-9, "{said}");
            // Every row runs across the whole square, a first row on the near side along it.
            for row in &found {
                assert!(row.segments.len() == 1 && (row.segments[0].start.distance(row.segments[0].end) - 10.0).abs() < 1e-9, "{said}");
            }
        }
    }
}

#[test]
fn req_fill_tat_002_a_row_ends_exactly_on_an_upright_or_level_side() {
    // Where a row crosses a side along y or along x, its end lies on the side exactly, as GEOS cuts it,
    // whatever the angle of the rows: segments ending on one side then compare as equal.
    let frame = part(&[(0.0, 0.0), (6.0, 0.0), (6.0, 10.0), (0.0, 10.0)]);
    for angle in [0.0, 30.0, 60.0, 90.0, 135.0] {
        for row in laid(&frame, Grid { angle, spacing: 0.25, end_spacing: None }) {
            for end in row.segments.iter().flat_map(|segment| [segment.start, segment.end]) {
                let on_side = [end.x() == 0.0, end.x() == 6.0, end.y() == 0.0, end.y() == 10.0].contains(&true);
                assert!(on_side, "{angle}°: {end:?} is a hair off the side it ends on");
            }
        }
    }
}

#[test]
fn req_fill_tat_002_graded_rows_change_from_the_row_spacing_to_the_end_spacing_over_the_height() {
    // A strip 20 mm tall, rows from 0.25 to 1 mm apart: the steps grow with the distance from the first
    // row, reach 1 mm at the height and stay there.
    let strip = part(&[(0.0, 0.0), (5.0, 0.0), (5.0, 20.0), (0.0, 20.0)]);
    let found = laid(&strip, Grid { angle: 0.0, spacing: 0.25, end_spacing: Some(1.0) });
    let steps: Vec<f64> = found.iter().zip(&found[1..]).map(|(row, next)| next.across - row.across).collect();
    assert!((steps[0] - 0.25).abs() < 1e-12);
    for (step, row) in steps.iter().zip(&found) {
        assert!((step - (0.25 + 0.75 * (row.across / 20.0).min(1.0))).abs() < 1e-9, "{step} after {}", row.across);
    }
    assert!(steps.windows(2).all(|pair| pair[1] > pair[0]), "growing");
    assert!(*steps.last().unwrap() > 0.9);
}

#[test]
fn req_fill_tat_010_rows_are_cut_where_they_meet_the_outline() {
    // A notch from the top down to the row at y = 5, its floor 2 mm wide: the row is 3 segments, the
    // floor among them, and the row along the top edge at y = 0 is one.
    let notch = part(&[(0.0, 0.0), (6.0, 0.0), (6.0, 10.0), (4.0, 10.0), (4.0, 5.0), (2.0, 5.0), (2.0, 10.0), (0.0, 10.0)]);
    let found = laid(&notch, Grid { angle: 0.0, spacing: 5.0, end_spacing: None });
    let ends = |row: &Row| row.segments.iter().map(|s| (s.start.x(), s.end.x())).collect::<Vec<_>>();
    assert_eq!(found.iter().map(|row| row.across).collect::<Vec<_>>(), [0.0, 5.0]);
    assert_eq!(ends(&found[0]), [(0.0, 6.0)]);
    assert_eq!(ends(&found[1]), [(0.0, 2.0), (2.0, 4.0), (4.0, 6.0)]);
    // A V notch whose tip touches the row: 2 segments meeting at the tip.
    let vee = part(&[(0.0, 0.0), (6.0, 0.0), (6.0, 10.0), (4.0, 10.0), (3.0, 5.0), (2.0, 10.0), (0.0, 10.0)]);
    assert_eq!(ends(&laid(&vee, Grid { angle: 0.0, spacing: 5.0, end_spacing: None })[1]), [(0.0, 3.0), (3.0, 6.0)]);
    // A triangle whose apex only touches a row: no segment there.
    let triangle = part(&[(3.0, 0.0), (6.0, 6.0), (0.0, 6.0)]);
    assert_eq!(laid(&triangle, Grid { angle: 0.0, spacing: 3.0, end_spacing: None }).iter().map(|row| row.across).collect::<Vec<_>>(), [3.0]);
}

#[test]
fn req_fill_tat_010_a_side_drawn_on_a_row_is_cut_as_one_on_it() {
    // A U whose notch has its top and sides drawn on rows 0.1 mm apart: its top from 10.1 to 10.9 mm up,
    // and its sides as far in from 6 and 14 mm. The region puts the corners on its grid, and the rows'
    // places round in binary, a hair apart. At 0° the row along the notch's top is still cut in 3, at the
    // top's ends, and at 90° each row along a side in 2, at the side's end inside the U.
    for tenths in 1..10 {
        let d = f64::from(tenths) / 10.0;
        let (left, right, top) = (6.0 + d, 14.0 - d, 10.0 + d);
        let u = part(&[(0.0, 0.0), (left, 0.0), (left, top), (right, top), (right, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)]);
        let cut_along = |angle, across: f64| {
            let found = laid(&u, Grid { angle, spacing: 0.1, end_spacing: None });
            found.iter().find(|row| (row.across - across).abs() < 1e-6).map(|row| row.segments.len())
        };
        assert_eq!([cut_along(0.0, top), cut_along(90.0, left), cut_along(90.0, right)], [Some(3), Some(2), Some(2)], "{d} mm");
    }
}

#[test]
fn req_fill_tat_002_the_settings_are_ink_stitch_s() {
    let read = TatamiParams::from_set(&ParamSet::default()).unwrap().params;
    assert_eq!(read.grid(), Grid { angle: 0.0, spacing: 0.25, end_spacing: None });
    let set: ParamSet = [("angle", "-30"), ("row_spacing_mm", "0.4"), ("end_row_spacing_mm", "0.8")].into_iter().collect();
    assert_eq!(TatamiParams::from_set(&set).unwrap().params.grid(), Grid { angle: -30.0, spacing: 0.4, end_spacing: Some(0.8) });
    // An end row spacing of 0 is none, as Ink/Stitch reads it.
    let none: ParamSet = [("end_row_spacing_mm", "0")].into_iter().collect();
    assert_eq!(TatamiParams::from_set(&none).unwrap().params.end_row_spacing_mm, None);
}

#[test]
fn a_fill_s_settings_are_checked_before_fills_are_sewn() {
    let square = Path {
        subpaths: vec![Subpath {
            start: p(0.0, 0.0),
            segments: vec![Segment::Line(p(10.0, 0.0)), Segment::Line(p(10.0, 10.0)), Segment::Line(p(0.0, 10.0))],
            closed: true,
        }],
    };
    let params: ParamSet = [("row_spacing_mm", "0.05")].into_iter().collect();
    let fill = Element {
        id: ElementId::new("dense").unwrap(),
        name: None,
        shape: Shape::Fill { path: square, rule: FillRule::NonZero, gradient: None },
        thread: RED,
        params,
        automatic: false,
        lettered: None,
        hints: Default::default(),
        clips: Vec::new(),
    };
    let said = messages(&planned(vec![fill, line("ok", (0.0, 40.0), 10.0, &RED, &[])]));
    assert!(said[0].starts_with("warning SC-W0102:") && said[0].contains("row_spacing_mm"), "{said:?}");
}
