//! Unit tests of the frames sewn as satin, on their measures; the conformance cases are in
//! `tests/suite/auto_frames.rs`.

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

/// The closed ring round the rectangle from (`x`, `y`), `w` wide and `h` high, as an outline runs.
fn rect((x, y): (f64, f64), (w, h): (f64, f64)) -> Vec<Point> {
    vec![p(x, y), p(x, y + h), p(x + w, y + h), p(x + w, y), p(x, y)]
}

/// A rectangle 60 mm wide and 40 high with the hole `hole`, given as an outline runs.
fn round(mut hole: Vec<Point>) -> Polygon {
    hole.reverse();
    Polygon { outline: rect((0.0, 0.0), (60.0, 40.0)), holes: vec![hole] }
}

#[test]
fn req_auto_250_places_lie_in_the_middle_of_equal_stretches_half_a_millimetre_long_at_most() {
    let found: Vec<(Point, f64)> = steps(&[p(0.0, 0.0), p(1.2, 0.0), p(1.2, 0.4)]).collect();
    let expected = [(0.2, 0.0, 0.4), (0.6, 0.0, 0.4), (1.0, 0.0, 0.4), (1.2, 0.2, 0.4)];
    assert_eq!(found.len(), expected.len());
    for ((place, long), (x, y, length)) in found.into_iter().zip(expected) {
        assert!(place.distance(p(x, y)) < 1e-9 && (long - length).abs() < 1e-9, "{place:?} {long}");
    }
}

#[test]
fn req_auto_250_a_ring_is_as_wide_as_its_area_over_the_length_of_its_middle() {
    let frame = round(rect((3.0, 3.0), (54.0, 34.0)));
    assert!((thickness(std::slice::from_ref(&frame)) - 3.0).abs() < 1e-9);
    assert_eq!(across(&frame.outline), 40.0);
    assert_eq!(across(&rect((1.0, 2.0), (3.0, 9.0))), 3.0);
}

#[test]
fn req_auto_250_a_ring_has_its_middle_and_how_far_its_inner_edge_lies_past_its_column() {
    let square = ring(&round(rect((3.0, 3.0), (54.0, 34.0))), &mut meter()).unwrap().unwrap();
    assert!((square.width - 3.0).abs() < 1e-9 && square.miss.abs() < 1e-6, "{}", square.miss);
    let bounds = Envelope::of(&square.middle);
    assert!((bounds.min_x - 1.5).abs() < 1e-3 && (bounds.max_y - 38.5).abs() < 1e-3);
    // The corners of the hole cut by 2 mm: the middle of a cut lies 1 mm farther in on both sides.
    let [l, t, r, b] = [3.0, 3.0, 57.0, 37.0];
    let mut cut = vec![p(l + 2.0, t), p(r - 2.0, t), p(r, t + 2.0), p(r, b - 2.0), p(r - 2.0, b), p(l + 2.0, b), p(l, b - 2.0), p(l, t + 2.0)];
    cut.push(cut[0]);
    cut.reverse();
    let cut = ring(&round(cut), &mut meter()).unwrap().unwrap();
    // The hole's edge lies 3 mm from the outline, and up to 4 at a cut; the middle lies half the width from it.
    assert!((cut.miss - (4.0 - cut.width)).abs() < 0.2, "{} {}", cut.miss, cut.width);
}

#[test]
fn req_auto_250_a_ring_is_even_along_most_of_its_middle() {
    // One side `more` wider than the other 3, which are 3 mm wide: too much, and the ring isn't even anywhere.
    let uneven = |more: f64| ring(&round(rect((3.0, 3.0 + more), (54.0, 34.0 - more))), &mut meter()).unwrap().is_some();
    assert!(uneven(0.0) && uneven(0.8));
    assert!(!uneven(6.0));
    // 3 places of 5 are 60 % of them.
    assert!(mostly(3, 5) && !mostly(2, 5) && mostly(6, 10) && !mostly(5, 10));
}

#[test]
fn req_auto_252_2_rings_touch_when_one_fills_the_hole_of_the_other_to_a_millimetre() {
    let outer = round(rect((3.0, 3.0), (54.0, 34.0)));
    let inner = |gap: f64| Polygon {
        outline: rect((3.0 + gap, 3.0 + gap), (54.0 - 2.0 * gap, 34.0 - 2.0 * gap)),
        holes: vec![rect((8.0, 8.0), (44.0, 24.0))],
    };
    assert!(nested(&outer, &inner(0.0)) && nested(&inner(0.0), &outer));
    assert!(nested(&outer, &inner(1.0)) && nested(&outer, &inner(-1.0)));
    assert!(!nested(&outer, &inner(1.01)) && !nested(&outer, &inner(-1.01)));
    // One as large beside it.
    assert!(!nested(&outer, &outer));
}

#[test]
fn req_auto_252_looking_for_frames_costs_work_by_the_length_of_the_rings() {
    // A place asks 9 sides for 2 units of work, and 7 for one.
    let line = |sides: usize| (0..=sides).map(|at| p(at as f64, 0.0)).collect::<Vec<_>>();
    let least = |ring: &[Point]| (0..9).find(|work| away(p(0.0, 1.0), ring, &mut Budget { max_work: *work, ..Budget::DEFAULT }.meter()).is_ok());
    assert_eq!((least(&line(6)), least(&line(8))), (Some(1), Some(2)));
    assert_eq!(away(p(2.0, 3.0), &line(4), &mut meter()).unwrap(), 3.0);
}

#[test]
fn req_auto_251_an_area_narrower_than_a_frame_to_the_micrometre_is_a_line() {
    // As wide on average as it is drawn, but for its ends, which a ring doesn't have.
    let width = |wide: f64| line(&[round(rect((wide, wide), (60.0 - 2.0 * wide, 40.0 - 2.0 * wide)))]);
    assert_eq!([width(NARROWEST), width(NARROWEST - 0.0004), width(3.0)], [None; 3]);
    assert!((width(NARROWEST - 0.002).unwrap() - 0.798).abs() < 1e-9);
}

#[test]
fn req_auto_252_a_ring_whose_middle_no_column_follows_is_not_sound() {
    let made = |shape: Shape| Element {
        id: ElementId::new("frame").unwrap(),
        name: None,
        shape,
        thread: stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(200, 0, 0)),
        params: [("satin_column", "true")].into_iter().collect(),
        automatic: false,
        lettered: None,
        hints: Default::default(),
        clips: Vec::new(),
    };
    let sound = |made: &[Element]| sound(made, &DesignSettings::default(), (&Budget::DEFAULT, &mut meter())).unwrap();
    let path = closed(&rect((0.0, 0.0), (30.0, 20.0))).unwrap();
    let width = Mm::new(2.0).unwrap();
    let column = made(Shape::Stroke { path: path.clone(), width, join: Join::Miter { limit: MITER }, cap: Cap::Butt });
    // A line that a column can't follow is filled.
    let filled = made(Shape::Fill { path, rule: FillRule::NonZero, gradient: None });
    assert!(sound(std::slice::from_ref(&column)));
    assert!(!sound(std::slice::from_ref(&filled)) && !sound(&[column, filled]));
}
