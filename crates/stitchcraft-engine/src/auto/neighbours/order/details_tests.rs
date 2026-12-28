//! Which shapes sew before the area round them with `auto_details_first` on (`REQ-AUTO-274`), of shapes as the order gets them:
//! each area with the holes that its details fill.

use stitchcraft_plan::Thread;

use super::tests::{BLUE, GREEN, RED, column, element, ordered_by, running, square, through};
use super::*;
use crate::auto::neighbours::Sewn;
use crate::design::{FillRule, Path};

type Corner = (f64, f64);

/// An automatic area `id` of `rings`, those after the first its holes, 50 mm from the origin both ways.
fn area(id: &str, rings: &[&[Corner]], thread: &Thread) -> Sewn {
    let subpaths =
        rings.iter().flat_map(|ring| through(&ring.iter().map(|(x, y)| (x + 50.0, y + 50.0)).collect::<Vec<_>>(), true).subpaths).collect();
    let shape = Shape::Fill { path: Path { subpaths }, rule: FillRule::EvenOdd, gradient: None };
    Sewn { element: element(id, shape, thread), ..square(id, (0.0, 0.0), 1.0, thread) }
}

fn corners((x0, y0): Corner, (x1, y1): Corner) -> [Corner; 4] {
    [(x0, y0), (x0, y1), (x1, y1), (x1, y0)]
}

/// Whether each `detail` sews before the shape `ground`, with the setting `on` or off.
fn first(sewn: Vec<Sewn>, on: bool) -> bool {
    let rules = Rules { last: !on, details_first: on, once: true, whole: false };
    let (ids, said, _) = ordered_by(sewn, &Budget::DEFAULT, &Budget::DEFAULT, None, rules);
    assert!(said.iter().all(|said| said.code == stitchcraft_core::Code::AutoOrder), "{said:?}");
    let ground = ids.iter().position(|id| id == "ground").unwrap();
    let details: Vec<bool> = ids.iter().enumerate().filter(|(_, id)| id.starts_with("detail")).map(|(at, _)| at < ground).collect();
    assert!(!details.is_empty() && details.iter().all(|before| *before == details[0]), "{ids:?}");
    details[0]
}

/// A red ground from (0, 0) to `size`, with a hole that a blue detail fills.
fn holed(size: Corner, (from, to): (Corner, Corner)) -> Vec<Sewn> {
    let hole = corners(from, to);
    vec![area("ground", &[&corners((0.0, 0.0), size), &hole], &RED), area("detail", &[&hole], &BLUE)]
}

#[test]
fn req_auto_274_a_detail_in_a_hole_of_a_larger_area_sews_first() {
    let eye = || holed((20.0, 20.0), ((8.0, 8.0), (12.0, 12.0)));
    assert!(first(eye(), true) && !first(eye(), false));
    // 36 mm² in a hole of 36 mm² is no smaller, and a hair less is.
    assert!(!first(holed((12.0, 6.0), ((1.5, 1.0), (10.5, 5.0))), true));
    assert!(first(holed((12.0, 6.0), ((1.5, 1.0), (10.4, 5.0))), true));
}

#[test]
fn req_auto_274_a_detail_drawn_under_the_area_sews_first_too_and_a_thin_one_stays_on_top() {
    let mut under = holed((20.0, 20.0), ((8.0, 8.0), (12.0, 12.0)));
    under.reverse();
    assert!(first(under, true));
    let wide = |wide: f64| first(holed((20.0, 20.0), ((8.0, 5.0), (8.0 + wide, 15.0))), true);
    assert!(!wide(0.875) && wide(1.125));
}

#[test]
fn req_auto_274_a_detail_at_a_side_of_the_area_is_not_in_it() {
    // A ground with a notch at one side, which the detail fills flush, in a green frame that closes the notch.
    let turned = |points: &[Corner], turns: u32| -> Vec<Corner> {
        let turn = |(x, y): Corner| (20.0 - y, x);
        points.iter().map(|&point| (0..turns).fold(point, |point, _| turn(point))).collect()
    };
    for turns in 0..4 {
        let ground = [(0.0, 0.0), (0.0, 20.0), (20.0, 20.0), (20.0, 0.0), (12.0, 0.0), (12.0, 4.0), (8.0, 4.0), (8.0, 0.0)];
        let sewn = vec![
            area("frame", &[&corners((-2.0, -2.0), (22.0, 22.0)), &corners((0.0, 0.0), (20.0, 20.0))], &GREEN),
            area("ground", &[&turned(&ground, turns)], &RED),
            area("detail", &[&turned(&corners((8.0, 0.0), (12.0, 4.0)), turns)], &BLUE),
        ];
        assert!(!first(sewn, true), "turned {turns} times");
    }
}

#[test]
fn req_auto_274_an_area_that_fills_little_of_its_box_is_no_ground() {
    // Frames of 20 mm by 20 mm, whose hole 4 details share.
    let ring = |(x0, y0): Corner| {
        let (wide, high) = (10.0 - x0, 10.0 - y0);
        let mut sewn = vec![area("ground", &[&corners((0.0, 0.0), (20.0, 20.0)), &corners((x0, y0), (20.0 - x0, 20.0 - y0))], &RED)];
        for (k, (x, y)) in [(x0, y0), (10.0, y0), (x0, 10.0), (10.0, 10.0)].into_iter().enumerate() {
            sewn.push(area(&format!("detail{k}"), &[&corners((x, y), (x + wide, y + high))], &BLUE));
        }
        sewn
    };
    // They fill 0.28 and 0.44 of their box.
    assert!(!first(ring((1.5, 1.5)), true) && first(ring((2.5, 2.5)), true));
    // 140 of 400 mm² is 0.35, which isn't more than that, and a hair more is.
    assert!(!first(ring((1.875, 2.0)), true) && first(ring((1.9375, 2.0)), true));
}

#[test]
fn req_auto_274_a_satin_column_in_a_hole_sews_first_and_a_running_line_stays_on_top() {
    let hole = corners((8.0, 5.0), (11.0, 15.0));
    let moved = hole.map(|(x, y)| (x + 50.0, y + 50.0));
    let ground = || area("ground", &[&corners((0.0, 0.0), (20.0, 20.0)), &hole], &RED);
    let sides = [moved[0], moved[1], moved[2], moved[3]];
    assert!(first(vec![ground(), column("detail", &sides, &BLUE)], true));
    assert!(!first(vec![ground(), column("detail", &sides, &BLUE)], false));
    let line = || running("detail", &[(59.5, 55.0), (59.5, 65.0)], 3.0, &BLUE);
    assert!(!first(vec![ground(), line()], true));
}
