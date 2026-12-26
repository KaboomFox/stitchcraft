//! Unit tests of the joins between letters, on their bounds. The conformance cases are in `tests/suite/auto_joins.rs` and
//! `auto/glyphs/feet_tests.rs`.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::sync::Arc;

use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{FillRule, Hints, Path, Shape};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

/// The area with the closed outline through `points`.
fn part(points: &[(f64, f64)]) -> Polygon {
    Polygon { outline: points.iter().chain(points.first()).map(|&(x, y)| p(x, y)).collect(), holes: Vec::new() }
}

/// A rectangle from (`x`, `y`), `w` wide and `h` high.
fn rect((x, y): (f64, f64), (w, h): (f64, f64)) -> Polygon {
    part(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)])
}

/// The places by which `a` and `b` are joined, y down.
fn joined(a: &Polygon, b: &Polygon, longest: f64, touching: f64) -> Option<[Point; 2]> {
    join(&[a], &[b], Reach { longest, touching }, &|at| at.y(), &mut meter()).unwrap()
}

#[test]
fn req_auto_253_the_join_lies_at_the_foot_and_then_is_short() {
    let stem = rect((0.0, 0.0), (1.0, 5.0));
    // 0.7 mm apart: at the foot, straight across.
    let [from, to] = joined(&stem, &rect((1.7, 0.0), (1.0, 5.0)), 1.5, 0.0).unwrap();
    assert!(from.distance(p(0.95, 5.0)) < 0.01 && to.distance(p(1.75, 5.0)) < 0.01, "{from:?} {to:?}");
    // A letter that leans away toward its foot is still joined there, though nearer at its head.
    let [from, to] = joined(&stem, &part(&[(1.5, 0.0), (3.0, 0.0), (3.0, 5.0), (2.2, 5.0)]), 1.5, 0.0).unwrap();
    assert!(from.y() > 4.8 && to.y() > 4.8, "{from:?} {to:?}");
    // One too far away at the foot is joined at the head, the lower of the 2 heads, and at the foot where a longer
    // thread may go.
    let far = part(&[(1.5, 1.0), (4.0, 1.0), (4.0, 5.0), (3.4, 5.0)]);
    let [from, to] = joined(&stem, &far, 1.5, 0.0).unwrap();
    assert!((from.y() - 1.0).abs() < 0.2 && (to.y() - 1.0).abs() < 0.2, "{from:?} {to:?}");
    let [from, to] = joined(&stem, &far, SEWN, 0.0).unwrap();
    assert!(from.y() > 4.8 && to.y() > 4.8, "{from:?} {to:?}");
    // The foot of a letter that hangs lower is the other's.
    let [from, to] = joined(&stem, &rect((1.7, 1.0), (1.0, 6.0)), 1.5, 0.0).unwrap();
    assert!(from.y() > 4.8 && (to.y() - 5.0).abs() < 0.2, "{from:?} {to:?}");
    // Turned on its side, the foot is where the frame says.
    let [from, to] =
        join(&[&rect((0.0, 0.0), (5.0, 1.0))], &[&rect((0.0, 1.7), (5.0, 1.0))], Reach { longest: 1.5, touching: 0.0 }, &|at| -at.x(), &mut meter())
            .unwrap()
            .unwrap();
    assert!(from.x() < 0.2 && to.x() < 0.2, "{from:?} {to:?}");
}

#[test]
fn req_auto_253_letters_are_joined_between_two_distances() {
    let stem = rect((0.0, 0.0), (1.0, 5.0));
    let at = |gap: f64| rect((1.0 + gap, 0.0), (1.0, 5.0));
    // Farther than the longest they aren't joined.
    assert!(joined(&stem, &at(1.45), 1.5, 0.0).is_some() && joined(&stem, &at(1.55), 1.5, 0.0).is_none());
    assert!(joined(&stem, &at(2.45), SEWN, 0.0).is_some() && joined(&stem, &at(2.55), SEWN, 0.0).is_none());
    // Nor where they come nearer than half a thread shows, anywhere.
    assert!(joined(&stem, &at(0.62), SEWN, TOUCHING).is_some() && joined(&stem, &at(0.58), SEWN, TOUCHING).is_none());
    let nose = part(&[(1.4, 2.0), (3.0, 0.0), (3.0, 5.0), (2.0, 5.0)]);
    assert!(joined(&stem, &nose, SEWN, 0.0).is_some() && joined(&stem, &nose, SEWN, TOUCHING).is_none());
}

#[test]
fn req_font_071_a_jump_across_a_word_space_goes_from_foot_to_foot() {
    let stem = rect((0.0, 0.0), (1.0, 5.0));
    // The next letter comes nearest at its head, 4 mm away, and stands 6 mm away.
    let far = part(&[(5.0, 0.0), (9.0, 0.0), (9.0, 5.0), (7.0, 5.0)]);
    let jump = |b: &Polygon| across(&[&stem], &[b], &|at| at.y(), &mut meter()).unwrap();
    let [from, to] = jump(&far).unwrap();
    assert!(from.y() > 4.7 && to.y() > 4.7, "{from:?} {to:?}");
    assert!(jump(&rect((10.8, 0.0), (1.0, 5.0))).is_some() && jump(&rect((11.0, 0.0), (1.0, 5.0))).is_none());
}

#[test]
fn req_font_071_a_join_needs_the_work_it_takes() {
    let (a, b) = (rect((0.0, 0.0), (1.0, 5.0)), rect((2.0, 0.0), (1.0, 5.0)));
    let short = &mut Budget { max_work: 200, ..Budget::DEFAULT }.meter();
    assert!(join(&[&a], &[&b], Reach { longest: SEWN, touching: TOUCHING }, &|at| at.y(), short).is_err());
    let short = &mut Budget { max_work: 3, ..Budget::DEFAULT }.meter();
    assert!(!reaches(std::slice::from_ref(&a), p(0.5, 4.0), p(0.5, 5.0), short));
}

#[test]
fn req_font_071_a_letter_reaches_its_place_over_itself() {
    // A U 4 mm wide with stems of 1 mm.
    let u = [part(&[(0.0, 0.0), (1.0, 0.0), (1.0, 4.0), (3.0, 4.0), (3.0, 0.0), (4.0, 0.0), (4.0, 5.0), (0.0, 5.0)])];
    let from = |x: f64, y: f64, place: Point| reaches(&u, p(x, y), place, &mut meter());
    assert!(from(0.5, 3.1, p(0.5, 5.0)) && !from(0.5, 2.9, p(0.5, 5.0)), "2 mm at the most");
    assert!(from(1.5, 4.5, p(3.4, 4.5)), "along its foot");
    assert!(!from(1.0, 1.0, p(2.9, 1.0)), "across its opening");
    // A hair past the edge is still on its thread.
    assert!(from(1.2, 1.0, p(1.2, 2.5)) && !from(1.4, 1.0, p(1.4, 2.5)));
}

#[test]
fn req_auto_249_a_side_is_looked_at_in_equal_pieces() {
    assert_eq!(places(1.0, 0.5).collect::<Vec<_>>(), [0.25, 0.75]);
    assert_eq!(places(0.4, 0.5).collect::<Vec<_>>(), [0.5]);
    assert_eq!(places(1.75, 0.5).collect::<Vec<_>>(), [0.125, 0.375, 0.625, 0.875]);
    assert_eq!(places(0.0, 0.5).count(), 0);
}

/// An element with the id `id`, of nothing in particular.
fn element(id: &str) -> Element {
    Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape: Shape::Fill { path: Path { subpaths: Vec::new() }, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        params: Default::default(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// A part of a letter, by 2 corners of its box.
type Part = ((f64, f64), (f64, f64));

/// The marks of the letter of `parts`, each a box in its frame, put before it: whether they are marks, and the order.
fn marked(parts: &[Part], trimmed: Option<usize>) -> (bool, Vec<usize>) {
    let mut elements: Vec<Element> = (0..parts.len()).map(|k| element(&format!("e{k}"))).collect();
    if let Some(at) = trimmed {
        elements[at].params.set(TRIM_AFTER, "true");
    }
    let frame = Frame::at(p(0.0, 0.0), Arc::new(Path { subpaths: Vec::new() }));
    let mut pieces: Vec<Piece<'_>> = parts
        .iter()
        .zip(&elements)
        .enumerate()
        .map(|(at, (&(corner, size), element))| {
            let area = vec![rect(corner, size)];
            let bounds = Envelope::of(&area[0].outline);
            Piece { at, element, frame: &frame, area, bounds }
        })
        .collect();
    let marks = marks_first(&mut pieces);
    (marks, pieces.iter().map(|piece| piece.at).collect())
}

#[test]
fn req_font_071_marks_above_a_letter_sew_before_it() {
    let (stem, dot) = (((0.0, 0.0), (1.0, 5.0)), ((0.0, -2.0), (1.0, 1.0)));
    assert_eq!(marked(&[stem, dot], None), (true, vec![1, 0]));
    assert_eq!(marked(&[dot, stem], None), (true, vec![0, 1]));
    // 2 dots keep their order.
    let wide = ((0.0, 0.0), (3.0, 5.0));
    let dots = [((0.0, -2.0), (1.0, 1.0)), ((2.0, -2.0), (1.0, 1.0))];
    assert_eq!(marked(&[dots[0], wide, dots[1]], None), (true, vec![0, 2, 1]));
    // A letter in one piece has none, and neither has one with a dot under it or a cedilla.
    assert_eq!(marked(&[stem], None), (false, vec![0]));
    assert_eq!(marked(&[stem, ((0.0, 6.0), (1.0, 1.0))], None), (false, vec![0, 1]));
    // Half as high as the letter is no mark, nor is what reaches into it or stands beside it.
    assert_eq!(marked(&[stem, ((0.0, -3.0), (1.0, 2.4))], None).1, [1, 0]);
    assert_eq!(marked(&[stem, ((0.0, -3.0), (1.0, 2.6))], None).1, [0, 1]);
    assert_eq!(marked(&[stem, ((0.0, -0.9), (1.0, 1.0))], None).1, [0, 1]);
    assert_eq!((marked(&[stem, ((1.4, -2.0), (1.0, 1.0))], None).1, marked(&[stem, ((1.6, -2.0), (1.0, 1.0))], None).1), (vec![1, 0], vec![0, 1]));
    assert_eq!((marked(&[stem, ((-1.4, -2.0), (1.0, 1.0))], None).1, marked(&[stem, ((-1.6, -2.0), (1.0, 1.0))], None).1), (vec![1, 0], vec![0, 1]));
    // A trim after either piece comes after the letter's last, so the order stays.
    assert_eq!((marked(&[stem, dot], Some(1)), marked(&[stem, dot], Some(0))), ((false, vec![0, 1]), (false, vec![0, 1])));
}

/// A lead from `a` into `b` by the places (1, 5) and (3, 5), up to `up`.
fn lead(up: Option<Point>, jumped: bool) -> Ways {
    let (a, b) = (ElementId::new("a").unwrap(), ElementId::new("b").unwrap());
    let lead = Lead { before: a.clone(), places: [p(1.0, 5.0), p(3.0, 5.0)], up, jumped };
    Ways { order: Vec::new(), leads: [(b.clone(), lead)].into(), after: [(a, b)].into() }
}

#[test]
fn req_font_071_each_letter_is_told_its_place_until_it_misses_it() {
    let (a, b) = (&ElementId::new("a").unwrap(), &ElementId::new("b").unwrap());
    let mut ways = lead(None, false);
    assert_eq!((ways.told(a), ways.told(b)), ([None, Some(p(1.0, 5.0))], [Some(p(3.0, 5.0)), None]));
    assert_eq!(ways.sewn([a, b]), Some(vec![p(1.0, 5.0), p(3.0, 5.0)]));
    assert_eq!((ways.sewn([b, a]), ways.sewn([b, b]), ways.climbed([a, b])), (None, None, Vec::new()));
    ways.missed(a);
    assert_eq!((ways.told(a), ways.told(b), ways.sewn([a, b])), ([None; 2], [None; 2], None));
    let mut ways = lead(None, false);
    ways.unmet(b);
    assert_eq!((ways.told(b), ways.sewn([a, b])), ([None; 2], None));
    // Too far apart to sew, the letters start and end there all the same, and the thread jumps.
    let far = lead(None, true);
    assert_eq!((far.told(a)[1], far.told(b)[0], far.sewn([a, b]), far.climbed([a, b])), (Some(p(1.0, 5.0)), Some(p(3.0, 5.0)), None, Vec::new()));
}

#[test]
fn req_font_071_a_mark_is_reached_up_its_letter() {
    let (a, b) = (&ElementId::new("a").unwrap(), &ElementId::new("b").unwrap());
    // 4 mm up in 2 stitches: none is longer than a run's.
    let up = Some(p(3.0, 1.0));
    let climb = [p(3.0, 5.0), p(3.0, 3.0), p(3.0, 1.0)];
    let sewn = lead(up, false);
    assert_eq!(sewn.sewn([a, b]).unwrap(), [&[p(1.0, 5.0)], &climb[..]].concat());
    // The mark itself starts where it likes.
    assert_eq!((sewn.told(b)[0], sewn.climbed([a, b])), (None, Vec::new()));
    let jumped = lead(up, true);
    assert_eq!((jumped.sewn([a, b]), jumped.climbed([a, b]), jumped.climbed([b, b])), (None, climb.to_vec(), Vec::new()));
}
