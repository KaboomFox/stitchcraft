//! The lines of a stroke of several subpaths sew as shapes do, the nearest next, where that moves less than
//! the order they were drawn in (`REQ-AUTO-218`).
//!
//! The failing case is a sun drawn in code: a disc 17.6 mm in radius in one thread and 8 rays round it in
//! another, lines 5.6 mm wide with round ends, each from 21 to 35 mm from the middle. Drawn as one path
//! whose subpaths cross the disc, top, bottom, left, right and then the diagonals, the rays sewed in that
//! order and their thread moved across the disc again and again. A rule here names no picture: the sun is a test case.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Point, math};
use stitchcraft_engine::auto::digitized;
use stitchcraft_engine::design::{Cap, Design, DesignSettings, Element, Shape};
use stitchcraft_plan::{StitchKind, StitchPlan, Thread};
use stitchcraft_testkit::designs::{RED, along, capped, fill, in_place, outlined, polylines, stroke, whole_lines, widened};
use stitchcraft_testkit::pictures::GOLD;

/// The middle of the sun.
const MIDDLE: (f64, f64) = (50.0, 50.0);

/// The rays' directions in degrees, y down, in the order of a drawing that crosses the disc: top, bottom,
/// left, right, then the diagonals.
const CROSSING: [f64; 8] = [270.0, 90.0, 180.0, 0.0, 225.0, 45.0, 315.0, 135.0];

/// The same rays drawn in order round the disc.
const AROUND: [f64; 8] = [270.0, 315.0, 0.0, 45.0, 90.0, 135.0, 180.0, 225.0];

/// The 3 drawings of the sun: the rays as one path crossing the disc, as one path round it, and as a path
/// each crossing it.
const DRAWINGS: [([f64; 8], bool); 3] = [(CROSSING, true), (AROUND, true), (CROSSING, false)];

/// The point `radius` mm from the middle in the direction `degrees`.
fn at(degrees: f64, radius: f64) -> (f64, f64) {
    let (sin, cos) = math::sin_cos(degrees.to_radians());
    (MIDDLE.0 + radius * cos, MIDDLE.1 + radius * sin)
}

/// The ray in the direction `degrees`, its 2 ends: drawn outwards or inwards by turns round the disc, as a
/// hand draws lines either way, and each the same way in every drawing.
fn ray(degrees: f64) -> [(f64, f64); 2] {
    let (inner, outer) = (at(degrees, 21.0), at(degrees, 35.0));
    if AROUND.iter().position(|&around| around == degrees).unwrap() % 2 == 0 { [inner, outer] } else { [outer, inner] }
}

/// A line without settings along `rays`, 5.6 mm wide with round ends, in red.
fn rays(id: &str, rays: &[[(f64, f64); 2]]) -> Element {
    let lines: Vec<&[(f64, f64)]> = rays.iter().map(<[(f64, f64); 2]>::as_slice).collect();
    whole_lines(outlined(capped(widened(along(id, polylines(&lines), &RED, &[]), 5.6), Cap::Round)))
}

/// The disc, 17.6 mm in radius, in gold, as a ring of 64 points.
fn disc() -> Element {
    let ring: Vec<(f64, f64)> = (0..64).map(|k| at(f64::from(k) * 360.0 / 64.0, 17.6)).collect();
    whole_lines(outlined(fill("disc", &[&ring], &GOLD, &[])))
}

/// The sun with its rays in the directions `order`, as one path when `one`, and as a path each otherwise.
fn sun(order: &[f64], one: bool) -> Design {
    let drawn: Vec<[(f64, f64); 2]> = order.iter().map(|&degrees| ray(degrees)).collect();
    let shapes = if one { vec![rays("rays", &drawn)] } else { drawn.iter().enumerate().map(|(n, ray)| rays(&format!("ray-{n}"), &[*ray])).collect() };
    Design::new([disc()].into_iter().chain(shapes).collect(), DesignSettings::default()).unwrap()
}

/// The direction of the middle of `element`'s points from the sun's middle, in whole degrees, y down; `None`
/// for a piece round the middle.
#[allow(clippy::cast_possible_truncation)]
fn direction(element: &Element) -> Option<i64> {
    let points: Vec<Point> = element.shape.path().points().collect();
    let count = points.len() as f64;
    let (x, y) = points.iter().fold((0.0, 0.0), |(x, y), point| (x + point.x() / count, y + point.y() / count));
    let (dx, dy) = (x - MIDDLE.0, y - MIDDLE.1);
    (math::hypot(dx, dy) > 5.0).then_some((math::atan2(dy, dx).to_degrees().rem_euclid(360.0)).round() as i64 % 360)
}

/// The directions of the elements of `design` as digitizing sews them, of the thread `thread`, that are
/// strokes.
fn sewn(design: &Design, thread: &Thread) -> Vec<Option<i64>> {
    let (elements, _) = digitized(design, &Budget::DEFAULT);
    let picked = |element: &&Element| element.thread == *thread && matches!(element.shape, Shape::Stroke { .. });
    elements.iter().filter(picked).map(direction).collect()
}

/// The moves of `plan` between 2 stitches of the thread `thread`, and how long they are together, in tenths
/// of a millimetre.
#[allow(clippy::cast_possible_truncation)]
fn travel(plan: &StitchPlan, thread: &Thread) -> (usize, i64) {
    let (mut moves, mut length) = (0, 0.0);
    for block in plan.blocks.iter().filter(|block| block.thread == *thread) {
        let (mut last, mut jumping) = (None, false);
        for stitch in &block.stitches {
            match stitch.kind {
                StitchKind::Normal => {
                    if let (true, Some(from)) = (jumping, last) {
                        moves += 1;
                        length += stitch.at.distance(from);
                    }
                    (jumping, last) = (false, Some(stitch.at));
                }
                StitchKind::Jump => jumping = true,
                StitchKind::Trim | StitchKind::Stop => {}
            }
        }
    }
    (moves, (length * 10.0).round() as i64)
}

#[test]
fn req_auto_218_the_lines_of_a_stroke_sew_in_the_order_of_a_tour_whatever_order_they_are_drawn_in() {
    // Drawn either way, the rays sew round the disc, and their thread moves 7 times, 148.7 or 149.1 mm in
    // all: the needle comes to one ray at its middle or at an end, as the ray was drawn, and the 2 tours go
    // round the disc either way. Before M13.78 the rays drawn as one path crossing the disc sewed as drawn.
    let (clockwise, anticlockwise) = ([270, 225, 180, 135, 90, 45, 0, 315], [270, 315, 0, 45, 90, 135, 180, 225]);
    let found: Vec<_> = DRAWINGS
        .iter()
        .map(|&(order, one)| {
            let design = sun(&order, one);
            (sewn(&design, &RED), travel(&in_place(&design).plan.unwrap(), &RED))
        })
        .collect();
    // Since M13.83 each ray starts and ends at its nearer end its run under itself allows (`REQ-AUTO-223`):
    // 131.0 mm either way, where main travelled 149.1, 148.7 and 149.1. With the disc and the rays as wide as drawn
    // (M13.137) the gaps between them are wider: 133.7 mm. With their ends round (M13.81) a move starts at a ray's tip, and no
    // more at the corner of a square end, which stuck out towards the next ray: 146.4 mm.
    let expected = [(clockwise, (7, 1464)), (anticlockwise, (7, 1464)), (clockwise, (7, 1464))];
    assert_eq!(found, expected.map(|(order, moved)| (order.map(Some).to_vec(), moved)));
}

#[test]
fn req_auto_218_a_part_with_a_trim_after_it_sews_after_the_other_parts_of_its_shape() {
    // 3 columns in a row, drawn left, right, middle: the tour sews left, middle, right.
    let columns = |params: &[(&str, &str)]| {
        let drawn = stroke("bars", &[((0.0, 0.0), 10.0), ((40.0, 0.0), 10.0), ((20.0, 0.0), 10.0)], &RED, params);
        Design::new(vec![outlined(widened(drawn, 3.0))], DesignSettings::default()).unwrap()
    };
    let ids = |design: &Design| digitized(design, &Budget::DEFAULT).0.iter().map(|element| element.id.to_string()).collect::<Vec<_>>();
    assert_eq!(ids(&columns(&[])), ["bars", "bars#3", "bars#2"]);
    // The last part drawn has the trim after the shape, and sews last.
    let trimmed = columns(&[("trim_after", "true")]);
    let (elements, _) = digitized(&trimmed, &Budget::DEFAULT);
    let trims: Vec<(String, Option<&str>)> = elements.iter().map(|element| (element.id.to_string(), element.params.get("trim_after"))).collect();
    let expected = [("bars", None), ("bars#2", None), ("bars#3", Some("true"))];
    assert_eq!(trims, expected.map(|(id, trim)| (id.to_string(), trim)));
}
