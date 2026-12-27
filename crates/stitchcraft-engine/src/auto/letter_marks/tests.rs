//! Unit tests of the marks of letters paired with their letters, on their bounds. The conformance cases of whole designs are in
//! `tests/suite/auto_keep_letters.rs`.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::common::STOP_AFTER;
use crate::design::{FillRule, Hints, Segment, Subpath};

const NAVY: Thread = Thread::new(Rgb::new(20, 40, 120));
const RED: Thread = Thread::new(Rgb::new(200, 0, 0));

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn id(name: &str) -> ElementId {
    ElementId::new(name).unwrap()
}

/// The fill `name` through `points`.
fn fill(name: &str, points: &[(f64, f64)]) -> Element {
    let start = p(points[0].0, points[0].1);
    let segments = points[1..].iter().map(|&(x, y)| Segment::Line(p(x, y))).collect();
    Element {
        id: id(name),
        name: None,
        shape: Shape::Fill { path: Path { subpaths: vec![Subpath { start, segments, closed: true }] }, rule: FillRule::NonZero, gradient: None },
        thread: NAVY,
        params: Default::default(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// A rectangle from (`x`, `y`), `w` wide and `h` high.
fn rect(name: &str, (x, y): (f64, f64), (w, h): (f64, f64)) -> Element {
    fill(name, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)])
}

fn bounds(element: &Element) -> Envelope {
    Sewn::of(element, &Budget::DEFAULT).unwrap().bounds
}

/// The mark and the letter of each pair among `elements`, and whether the mark lies above it. The elements named `dot` are kept
/// specks, and all others letters they may go with.
fn paired(elements: &[Element]) -> Vec<(usize, usize, bool)> {
    let of = |dots: bool| elements.iter().filter(|element| element.id.as_str().starts_with("dot") == dots).map(bounds).collect();
    let letters = Letters { kept: of(true), beside: of(false), ..Letters::default() };
    let all: Vec<Option<&Element>> = elements.iter().map(Some).collect();
    pairs(&all, &letters, &Budget::DEFAULT).iter().map(|pair| (pair.mark, pair.letter, pair.above.is_some())).collect()
}

/// 3 stems, 1 mm wide and 4 mm high, 1 mm apart.
fn stems() -> Vec<Element> {
    ["a", "i", "b"].iter().enumerate().map(|(at, name)| rect(name, (2.0 * at as f64, 0.0), (1.0, 4.0))).collect()
}

/// The [`stems`] and then `mark`.
fn with(mark: Element) -> Vec<Element> {
    let mut all = stems();
    all.push(mark);
    all
}

#[test]
fn req_auto_256_a_mark_goes_with_the_letter_under_it() {
    // Each of the 3 lies 1 mm or so from the dot, and it stands over the middle one.
    assert_eq!(paired(&with(rect("dot", (2.2, -1.6), (0.6, 0.6)))), [(3, 1, true)]);
    // Between 2 columns, it goes with the nearer one.
    assert_eq!(paired(&with(rect("dot", (1.0, -1.6), (0.6, 0.6)))), [(3, 0, true)]);
    assert_eq!(paired(&with(rect("dot", (1.4, -1.6), (0.6, 0.6)))), [(3, 1, true)]);
    // Of 2 letters one over the other, the one it stands on.
    let lines = [rect("a", (0.0, 0.0), (1.0, 4.0)), rect("b", (0.0, -5.5), (1.0, 4.0)), rect("dot", (0.2, -1.0), (0.6, 0.6))];
    assert_eq!(paired(&lines), [(2, 0, true)]);
    // A full stop goes with the letter it lies nearest, and above none.
    assert_eq!(paired(&with(rect("dot", (5.5, 3.4), (0.6, 0.6)))), [(3, 2, false)]);
}

#[test]
fn req_auto_256_a_mark_is_smaller_than_half_its_letter_and_as_near() {
    let dot = |gap: f64, side: f64| paired(&with(rect("dot", (2.0, -gap - side), (side, 0.6)))).len();
    assert_eq!((dot(1.9, 0.6), dot(2.1, 0.6)), (1, 0));
    let wide = |side: f64| paired(&with(rect("dot", (2.0, -1.0), (side, 0.6)))).len();
    assert_eq!((wide(1.95), wide(2.05)), (1, 0));
    // In another thread, or across a stop, it has no letter.
    let red = Element { thread: RED, ..rect("dot", (2.2, -1.6), (0.6, 0.6)) };
    assert!(paired(&with(red)).is_empty());
    let mut stopped = with(rect("dot", (2.2, -1.6), (0.6, 0.6)));
    stopped[2].params.set(STOP_AFTER, "true");
    assert_eq!(paired(&stopped), []);
    // Only a letter that the mark was kept beside is its letter, though another lies nearer.
    let elements = [rect("a", (0.0, 0.0), (1.0, 4.0)), rect("b", (0.0, -5.5), (1.0, 4.0)), rect("dot", (0.2, -1.4), (0.6, 0.6))];
    let of = |beside: &[Element]| {
        let letters = Letters { kept: vec![bounds(&elements[2])], beside: beside.iter().map(bounds).collect(), ..Letters::default() };
        pairs(&elements.iter().map(Some).collect::<Vec<_>>(), &letters, &Budget::DEFAULT).iter().map(|pair| pair.letter).collect::<Vec<_>>()
    };
    assert_eq!((of(&elements[..1]), of(&elements[1..2])), (vec![0], vec![1]));
    // Without letters nothing is looked at, and without the work for it nothing is found.
    let (elements, none) = (stems(), Budget { max_work: 3, ..Budget::DEFAULT });
    let all: Vec<Option<&Element>> = elements.iter().map(Some).collect();
    assert!(pairs(&all, &Letters::default(), &Budget::DEFAULT).is_empty());
    let kept = Letters { kept: vec![bounds(&elements[0])], beside: vec![bounds(&elements[1])], ..Letters::default() };
    assert!(pairs(&all, &kept, &none).is_empty());
}

#[test]
fn req_auto_256_the_letter_of_a_mark_is_no_mark() {
    // A kept accent goes with the stem under it, and a kept scrap past the accent's end is near the accent alone.
    let elements = [rect("a", (0.0, 0.0), (1.0, 6.0)), rect("dot1", (0.0, -1.4), (2.9, 0.4)), rect("dot2", (3.9, -1.4), (0.5, 0.5))];
    let letters = Letters { kept: elements[1..].iter().map(bounds).collect(), beside: elements.iter().map(bounds).collect(), ..Letters::default() };
    let all: Vec<Option<&Element>> = elements.iter().map(Some).collect();
    let found: Vec<(usize, usize)> = pairs(&all, &letters, &Budget::DEFAULT).iter().map(|pair| (pair.mark, pair.letter)).collect();
    assert_eq!(found, [(1, 0)]);
}

#[test]
fn req_auto_256_on_an_arc_a_mark_lies_above_its_turned_letter() {
    // A letter lying on its side, its head to the right, and the dot right of that.
    let elements = [rect("a", (0.0, 10.0), (4.0, 1.0)), rect("dot", (5.0, 10.2), (0.6, 0.6))];
    assert_eq!(paired(&elements), [(1, 0, true)]);
    let frame = frame(&Sewn::of(&elements[1], &Budget::DEFAULT).unwrap(), &Sewn::of(&elements[0], &Budget::DEFAULT).unwrap()).unwrap();
    // Up in it is to the right in the design.
    assert!(frame.local(p(5.0, 10.5)).y() < frame.local(p(0.0, 10.5)).y() - 4.9);
    // Halfway round, the mark lies up and to the right of its letter, and the 2 middles over each other in the frame.
    let slanted = fill("s", &[(10.0, 24.0), (13.0, 21.0), (13.7, 21.7), (10.7, 24.7)]);
    let [letter, mark] = [&slanted, &rect("dot", (14.2, 19.9), (0.6, 0.6))].map(|element| Sewn::of(element, &Budget::DEFAULT).unwrap());
    let turned = super::frame(&mark, &letter).unwrap();
    let [low, high] = [turned.local(p(11.85, 22.85)), turned.local(p(14.5, 20.2))];
    assert!((low.x() - high.x()).abs() < 1e-9 && high.y() < low.y() - 3.0, "{low:?} {high:?}");
    // A line, a dot run round its outline, has the box of its points there.
    let line = Sewn { area: Vec::new(), bounds: bounds(&elements[1]) };
    let (round, filled) = (line.within(&frame), Sewn::of(&elements[1], &Budget::DEFAULT).unwrap().within(&frame));
    assert!(round.like(&filled, 1e-6), "{round:?} {filled:?}");
}

#[test]
fn req_auto_256_how_far_bounds_lie_apart() {
    let env = |x: f64, y: f64| Envelope { min_x: x, min_y: y, max_x: x + 2.0, max_y: y + 1.0 };
    let at = env(10.0, 20.0);
    for (other, away) in [(env(15.0, 25.0), 5.0), (env(5.0, 25.0), 5.0), (env(15.0, 15.0), 5.0), (env(11.0, 24.0), 3.0), (env(11.0, 20.5), 0.0)] {
        assert!((gap(&at, &other) - away).abs() < 1e-9, "{other:?}");
        assert_eq!(gap(&at, &other), gap(&other, &at));
    }
    // The middle of the mark at 11, beside a letter from 13 on, one up to 7, and over one.
    let beside = |x: f64| beside(&at, &env(x, 30.0));
    assert_eq!((beside(13.0), beside(5.0), beside(10.5)), (2.0, 4.0, 0.0));
}

#[test]
fn req_auto_256_a_mark_above_sews_before_its_letter_and_any_other_after_it() {
    let frame = || Some(Frame::at(Point::ORIGIN, Arc::new(Path { subpaths: Vec::new() })));
    let pair = |mark, letter, above| Pair { mark, letter, above };
    let mut order = vec![5, 1, 3];
    placed(&mut order, &[pair(0, 1, frame()), pair(2, 1, frame()), pair(4, 3, None), pair(6, 5, None)]);
    assert_eq!(order, [5, 6, 0, 2, 1, 3, 4]);
    // One whose letter doesn't sew comes last.
    placed(&mut order, &[pair(7, 9, frame())]);
    assert_eq!(order.last(), Some(&7));
}

/// Whether the thread is led from the first of `elements` to the mark `dot` up the letter `i`, and that one told to end there.
/// Each element digitizing made but one named `own`.
fn led(mut elements: Vec<Element>, dots: &[&str]) -> bool {
    let above = || Some(Frame::at(Point::ORIGIN, Arc::new(Path { subpaths: Vec::new() })));
    let pairs: Vec<Pair<ElementId>> = dots.iter().map(|dot| Pair { mark: id(dot), letter: id("i"), above: above() }).collect();
    let made = elements.iter().map(|element| element.id.clone()).filter(|id| id.as_str() != "own").collect();
    let ways = tied(&mut elements, &pairs, &made, &Budget::DEFAULT);
    let first = elements[0].id.clone();
    assert_eq!(elements[0].hints.end, ways.told(&first)[1]);
    // No mark is told a place itself.
    assert!(elements.iter().filter(|element| element.id.as_str().starts_with("dot")).all(|element| element.hints.end.is_none()));
    let sewn = ways.sewn([&first, &id("dot")]);
    // Out at the foot, across to the i, and up it to under the dot.
    sewn.iter().for_each(|way| assert!(way[0].y() > 3.8 && way.last().unwrap().y() < 0.5, "{way:?}"));
    sewn.is_some()
}

#[test]
fn req_auto_256_the_thread_goes_up_the_letter_to_its_marks() {
    let a = |name: &str| rect(name, (0.0, 0.0), (1.0, 4.0));
    let (dot, i) = (|| rect("dot", (2.2, -1.6), (0.6, 0.6)), || rect("i", (2.0, 0.0), (1.0, 4.0)));
    let set = |mut element: Element, key: &str, value: &str| {
        element.params.set(key, value);
        element
    };
    assert!(led(vec![a("a"), dot(), i()], &["dot"]));
    // 2 dots after each other, the way to the first alone.
    let second = || rect("dot2", (2.9, -1.6), (0.5, 0.6));
    assert!(led(vec![a("a"), dot(), second(), i()], &["dot", "dot2"]));
    // Something else between them and the letter, a letter in another thread, one with settings of its own or with a stop
    // after it, letters not joined, and letters too wide for a small word.
    assert!(!led(vec![a("a"), dot(), second(), i()], &["dot"]));
    assert!(!led(vec![Element { thread: RED, ..a("a") }, dot(), i()], &["dot"]));
    assert!(!led(vec![a("a"), dot(), Element { thread: RED, ..i() }], &["dot"]));
    assert!(!led(vec![a("own"), dot(), i()], &["dot"]));
    assert!(!led(vec![set(a("a"), STOP_AFTER, "true"), dot(), i()], &["dot"]));
    assert!(!led(vec![set(a("a"), "auto_join_letters", "false"), dot(), i()], &["dot"]));
    assert!(!led(vec![a("a"), dot(), set(i(), "auto_join_letters", "false")], &["dot"]));
    assert!(!led(vec![rect("a", (-7.0, 0.0), (8.0, 8.0)), dot(), i()], &["dot"]));
    // Farther away than a jump is led.
    assert!(!led(vec![rect("a", (-12.0, 0.0), (1.0, 4.0)), dot(), i()], &["dot"]));
    // Nothing before the mark, or its letter before it.
    assert!(!led(vec![dot(), i()], &["dot"]));
    assert!(!led(vec![i(), a("a"), dot()], &["dot"]));
}
