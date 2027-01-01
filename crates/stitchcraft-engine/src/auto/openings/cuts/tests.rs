//! The steps of the rule that has the machine cut the thread between letters (`REQ-AUTO-286`): the 2 places, and an outline
//! turned to end at one.

use stitchcraft_params::ParamSet;
use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{FillRule, Hints};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// The box from `(x, y)`, `wide` and `high`.
fn block(x: f64, y: f64, wide: f64, high: f64) -> Polygon {
    Polygon { outline: vec![p(x, y), p(x + wide, y), p(x + wide, y + high), p(x, y + high), p(x, y)], holes: Vec::new() }
}

/// A closed ring through `corners`.
fn ring(corners: &[(f64, f64)]) -> Subpath {
    let segments = corners.iter().skip(1).map(|&(x, y)| Segment::Line(p(x, y))).collect();
    Subpath { start: p(corners[0].0, corners[0].1), segments, closed: true }
}

/// Where each side of `ring` ends, from its start on.
fn points(ring: &Subpath) -> Vec<(f64, f64)> {
    corners(ring).unwrap().iter().map(|at| (at.x(), at.y())).collect()
}

#[test]
fn req_auto_286_the_places_are_the_nearest_beyond_the_length() {
    let budget = Budget::DEFAULT;
    let places = |gap: f64, least: f64, nearest: f64| {
        let (a, b) = (block(0.0, 0.0, 1.0, 8.0), block(1.0 + gap, 0.0, 1.0, 8.0));
        far(&[&a], &[&b], least, nearest, &mut budget.meter()).unwrap().map(|[from, to]| from.distance(to))
    };
    let found = places(1.5, 6.0, TOUCHING).unwrap();
    assert!(found > 6.0 && found < 6.05, "{found}");
    // Nearer than is asked, and with no places so far apart.
    assert_eq!((places(0.5, 6.0, TOUCHING), places(1.5, 9.0, TOUCHING)), (None, None));
    assert!(places(1.5, 6.0, 1.6).is_none() && places(1.7, 6.0, 1.6).is_some());
    // Neither is a distance of exactly the length beyond it, nor letters exactly as near as asked nearer.
    assert!(places(1.5, 1.5, TOUCHING).unwrap() > 1.5 && places(1.5, 6.0, 1.5).is_some());
    // Each 2 places are a unit of work.
    let (a, b) = (block(0.0, 0.0, 1.0, 8.0), block(3.0, 0.0, 1.0, 8.0));
    let work = u64::try_from(along(&[&a]).len() * along(&[&b]).len()).unwrap();
    let within = |max_work: u64| far(&[&a], &[&b], 6.0, TOUCHING, &mut Budget { max_work, ..budget }.meter()).is_ok();
    assert!(within(work) && !within(work - 1));
}

#[test]
fn req_auto_286_the_places_are_the_first_of_the_nearest() {
    for least in [2.0, 3.0, 5.0, 6.0] {
        // The second letter hangs lower, so the first places beyond the length aren't the nearest of them.
        let (a, b) = (block(0.0, 0.0, 1.0, 8.0), block(2.5, 1.0, 1.0, 8.0));
        let (from, to) = (along(&[&a]), along(&[&b]));
        let beyond = from.iter().flat_map(|from| to.iter().map(|to| [*from, *to])).filter(|[from, to]| from.distance(*to) > least);
        let first = beyond.min_by(|a, b| a[0].distance(a[1]).total_cmp(&b[0].distance(b[1])));
        assert_eq!(far(&[&a], &[&b], least, TOUCHING, &mut Budget::DEFAULT.meter()).unwrap(), first, "{least}");
    }
}

#[test]
fn req_auto_286_an_outline_is_turned_to_end_at_the_place() {
    let small = [(20.0, 0.0), (22.0, 0.0), (22.0, 2.0), (20.0, 2.0)];
    let mut path = Path { subpaths: vec![ring(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]), ring(&small)] };
    assert!(turned(&mut path, p(11.0, 4.0)));
    assert_eq!(points(&path.subpaths[0]), small);
    assert_eq!(points(&path.subpaths[1]), [(10.0, 4.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0), (10.0, 0.0)]);
    assert!(path.subpaths.iter().all(|ring| ring.closed));
    // At a corner, which isn't there twice, and on the side that closes the ring.
    for (place, first, next, sides) in [((10.5, 10.5), (10.0, 10.0), (0.0, 10.0), 4), ((-1.0, 4.0), (0.0, 4.0), (0.0, 0.0), 5)] {
        let mut path = Path { subpaths: vec![ring(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)])] };
        assert!(turned(&mut path, p(place.0, place.1)));
        let found = points(&path.subpaths[0]);
        assert_eq!((found[0], found[1], found.len()), (first, next, sides));
    }
    // A ring that comes back to its start has that corner once.
    let mut back = Path { subpaths: vec![ring(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 0.0)])] };
    assert!(turned(&mut back, p(4.0, 0.0)));
    assert_eq!(points(&back.subpaths[0]), [(4.0, 0.0), (4.0, 4.0), (0.0, 0.0)]);
}

#[test]
fn req_auto_286_the_nearest_point_of_a_side_is_square_to_it_or_an_end() {
    let on = |x: f64, y: f64| nearest(p(x, y), p(2.0, 3.0), p(6.0, 6.0));
    assert!(on(5.0, 4.0).distance(p(4.4, 4.8)) < 1e-9);
    assert_eq!((on(0.0, 0.0), on(9.0, 9.0)), (p(2.0, 3.0), p(6.0, 6.0)));
    // A side of a fifth of a millimetre, and one of no length.
    assert!(nearest(p(0.1, 1.0), p(0.0, 0.0), p(0.2, 0.0)).distance(p(0.1, 0.0)) < 1e-9);
    assert_eq!(nearest(p(1.0, 1.0), p(4.0, 4.0), p(4.0, 4.0)), p(4.0, 4.0));
}

#[test]
fn req_auto_286_the_ring_nearest_the_place_is_turned() {
    let small = [(20.0, 0.0), (22.0, 0.0), (22.0, 2.0), (20.0, 2.0)];
    let large = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
    // The nearest one comes second, and of 2 as near the first is turned, which puts it last.
    for (place, last) in [(p(11.0, 1.0), p(10.0, 1.0)), (p(15.0, 1.0), p(20.0, 1.0))] {
        let mut path = Path { subpaths: vec![ring(&small), ring(&large)] };
        assert!(turned(&mut path, place));
        assert_eq!(path.subpaths[1].start, last);
    }
}

#[test]
fn req_auto_286_a_line_that_is_no_ring_isnt_turned() {
    let mut open = Path { subpaths: vec![Subpath { closed: false, ..ring(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)]) }] };
    let before = open.clone();
    assert!(!turned(&mut open, p(4.0, 1.0)) && open == before);
}

#[test]
fn req_auto_286_a_piece_lies_under_the_letter_that_holds_it() {
    let letter = Letter { first: 0, last: 0, parts: Vec::new(), bounds: Envelope { min_x: 0.0, min_y: 0.0, max_x: 4.0, max_y: 6.0 } };
    assert!((letter.high() - 6.0).abs() < 1e-9);
    let holds = |min_x: f64, min_y: f64, max_x: f64, max_y: f64| letter.holds(&Envelope { min_x, min_y, max_x, max_y });
    assert!(holds(0.0, 0.0, 4.0, 6.0) && holds(1.0, 1.0, 3.0, 5.0));
    // No nearer than rounding.
    assert!(!holds(-SAME, 1.0, 3.0, 5.0) && !holds(1.0, -SAME, 3.0, 5.0));
    assert!(!holds(1.0, 1.0, 4.0 + SAME, 5.0) && !holds(1.0, 1.0, 3.0, 6.0 + SAME));
    assert!(!holds(-0.1, 1.0, 3.0, 5.0) && !holds(1.0, -0.1, 3.0, 5.0) && !holds(1.0, 1.0, 4.1, 5.0) && !holds(1.0, 1.0, 3.0, 6.1));
}

/// The element `id` along the box from `(x, 0)`, 2 mm wide and `high`: a fill, or its outline where `line`.
fn element(id: &str, x: f64, high: f64, line: bool) -> Element {
    let path = Path { subpaths: vec![ring(&[(x, 0.0), (x + 2.0, 0.0), (x + 2.0, high), (x, high)])] };
    let shape = if line { Shape::stroke(path) } else { Shape::Fill { path, rule: FillRule::NonZero, gradient: None } };
    Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape,
        thread: Thread::new(Rgb::new(29, 53, 87)),
        params: ParamSet::default(),
        automatic: true,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

#[test]
fn req_auto_286_a_letter_goes_on_to_the_last_of_its_outlines() {
    let elements = [
        element("a", 0.0, 6.0, false),
        element("b", 4.0, 6.0, false),
        element("b#1", 4.0, 6.0, true),
        element("b#2", 4.0, 6.0, true),
        element("c", 8.0, 6.0, false),
    ];
    let ends = |at: usize| (read(&elements, at, &[]).first, read(&elements, at, &[]).last);
    assert_eq!((ends(0), ends(1), ends(4)), ((0, 0), (1, 3), (4, 4)));
}

#[test]
fn req_auto_286_a_thread_is_cut_from_4_mm_on() {
    // 1 mm apart, a thread between lower letters is sewn on.
    let parted = |high: f64| {
        let mut elements = [element("a", 0.0, high, false), element("b", 3.0, high, false)];
        let (a, b) = (block(0.0, 0.0, 2.0, high), block(3.0, 0.0, 2.0, high));
        let letter =
            |at: usize, part| Letter { first: at, last: at, parts: vec![part], bounds: Envelope { min_x: 0.0, min_y: 0.0, max_x: 2.0, max_y: high } };
        super::parted(&mut elements, &letter(0, &a), &letter(1, &b), 4.5, &mut Budget::DEFAULT.meter())
    };
    assert!(parted(LEAST) && !parted(LEAST - 0.1));
}

#[test]
fn req_auto_286_a_letter_that_cant_be_told_where_to_end_leaves_the_next_as_it_is() {
    let part = |at: usize, x: f64| {
        let area = block(x, 0.0, 2.0, 6.0);
        Part { at, colour: Rgb::new(29, 53, 87), bounds: Envelope::of(&area.outline), area }
    };
    // The first letter with an outline, a ring or an open line, that may be told already where to end, and the next one, that
    // may be told where to start.
    let parted = |closed: bool, end: Option<Point>, start: Option<Point>| {
        let mut elements = [element("a", 0.0, 6.0, false), element("a#1", 0.0, 6.0, true), element("b", 3.0, 6.0, false)];
        if let Shape::Stroke { path, .. } = &mut elements[1].shape {
            path.subpaths[0].closed = closed;
        }
        elements[1].hints.end = end;
        elements[2].hints.start = start;
        let (a, b) = ([part(0, 0.0)], [part(2, 3.0)]);
        let letters = [read(&elements, 0, &a), read(&elements, 2, &b)];
        let is = super::parted(&mut elements, &letters[0], &letters[1], 4.5, &mut Budget::DEFAULT.meter());
        (is, elements[2].hints.start == start)
    };
    let told = Some(p(0.0, 0.0));
    assert_eq!(parted(true, None, None), (true, false));
    assert_eq!([parted(false, None, None), parted(true, told, None), parted(true, None, told)], [(false, true); 3]);
}
