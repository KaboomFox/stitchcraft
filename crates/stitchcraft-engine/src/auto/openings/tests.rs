//! Unit tests of the openings of small letters, on their bounds; the conformance cases are in
//! `tests/suite/auto_openings.rs`.

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use stitchcraft_params::ParamSet;
use stitchcraft_plan::Thread;

use super::*;
use crate::auto::LINE_LETTERS;
use crate::design::{FillRule, Hints, Path, Segment, Subpath};

const BLUE: Rgb = Rgb::new(0, 0, 200);
const RED: Rgb = Rgb::new(200, 0, 0);
const GREEN: Rgb = Rgb::new(0, 200, 0);

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

/// The part of element `at` in `colour` with the closed outline through `points`.
fn part(at: usize, colour: Rgb, points: &[(f64, f64)]) -> Part {
    let outline: Vec<Point> = points.iter().chain(points.first()).map(|&(x, y)| p(x, y)).collect();
    Part { at, colour, bounds: Envelope::of(&outline), area: Polygon { outline, holes: Vec::new() } }
}

/// A rectangle from (`x`, `y`), `w` wide and `h` high.
fn rect(at: usize, colour: Rgb, (x, y): (f64, f64), (w, h): (f64, f64)) -> Part {
    part(at, colour, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)])
}

/// A fill of the shape `part` as digitizing makes a piece sewn as rows, or one filled whole, that never sews as a line.
fn element(part: &Part, piece: bool) -> Element {
    let ring: Vec<Point> = part.area.outline.clone();
    let path = Path { subpaths: vec![Subpath { start: ring[0], segments: ring[1..].iter().map(|&q| Segment::Line(q)).collect(), closed: true }] };
    let mut params = ParamSet::new();
    params.set(LINE_LETTERS, "0");
    if piece {
        params.set(CLEAR_ROW_ENDS, "true");
        params.set(FILL_UNDERLAY, "false");
    }
    Element {
        id: ElementId::new(format!("e{}", part.at)).unwrap(),
        name: None,
        shape: Shape::Fill { path, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(part.colour),
        params,
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

#[test]
fn req_auto_249_an_edge_is_looked_at_square_to_it() {
    // A side 5 mm long, 3 across and 4 down: a quarter of the way along, 1 mm out is 0.8 across and 0.6 up.
    let near = |found: Option<Point>, x: f64, y: f64| assert!(found.unwrap().distance(p(x, y)) < 1e-12, "{found:?}");
    let [one, other] = beside(p(1.0, 2.0), p(4.0, 6.0), 0.25, 1.0);
    near(one, 1.75 + 0.8, 3.0 - 0.6);
    near(other, 1.75 - 0.8, 3.0 + 0.6);
    let [one, _] = beside(p(1.0, 2.0), p(4.0, 6.0), 0.5, 0.5);
    near(one, 2.5 + 0.4, 4.0 - 0.3);
}

#[test]
fn req_auto_249_pieces_stand_together_up_to_the_larger_one_s_size() {
    let of = |x: f64, y: f64, w: f64, h: f64| rect(0, BLUE, (x, y), (w, h)).bounds;
    let a = of(10.0, 20.0, 4.0, 5.0);
    // On each side, 5 mm away and a little more.
    for (near, far) in [((-1.0, 20.0), (-1.1, 20.0)), ((19.0, 20.0), (19.1, 20.0)), ((10.0, 10.0), (10.0, 9.9)), ((10.0, 30.0), (10.0, 30.1))] {
        let (w, h) = (if near.0 < 0.0 { 6.0 } else { 4.0 }, 5.0);
        let (b, c) = (of(near.0, near.1, w, h), of(far.0, far.1, w, h));
        let by = if near.0 < 0.0 { (5.0, 6.0) } else { (5.0, 5.0) };
        assert!(super::near(&a, &b, by.0) && super::near(&b, &a, by.0), "{near:?}");
        assert!(!super::near(&a, &c, by.0) && !super::near(&c, &a, by.0), "{far:?}");
        assert!(together(&a, &b) && together(&b, &a), "{near:?}");
    }
    assert!(!together(&a, &of(19.1, 20.0, 4.0, 5.0)));
    // 2.5 times as large, wide or high, and a little more.
    assert!(together(&a, &of(15.0, 20.0, 1.0, 2.0)) && !together(&a, &of(15.0, 20.0, 1.0, 1.9)));
    assert!(together(&a, &of(15.0, 20.0, 12.5, 1.0)) && !together(&a, &of(15.0, 20.0, 12.6, 1.0)));
}

#[test]
fn req_auto_249_a_letter_is_a_piece_of_rows_or_narrow_and_no_line() {
    let letter = |part: Part, piece: bool| super::letter(&element(&part, piece), &[part], WIDEST);
    // A square's mean width is half its side: 3 mm, and a little more.
    assert!(letter(rect(0, BLUE, (7.0, 9.0), (6.0, 6.0)), false));
    assert!(!letter(rect(0, BLUE, (7.0, 9.0), (6.2, 6.2)), false));
    assert!(letter(rect(0, BLUE, (7.0, 9.0), (6.2, 6.2)), true));
    // 4 times as wide as high, and a little more.
    assert!(letter(rect(0, BLUE, (7.0, 9.0), (4.0, 1.0)), true));
    assert!(!letter(rect(0, BLUE, (7.0, 9.0), (4.1, 1.0)), true));
    // Of an element of 2 parts one may be a line, as the dash of a colon and dash, and none may be wide.
    let two = |a: Part, b: Part| super::letter(&element(&a, false), &[a, b], WIDEST);
    assert!(two(rect(0, BLUE, (0.0, 0.0), (4.1, 1.0)), rect(0, BLUE, (0.0, 2.0), (1.0, 1.0))));
    assert!(!two(rect(0, BLUE, (0.0, 0.0), (7.0, 7.0)), rect(0, BLUE, (0.0, 8.0), (1.0, 1.0))));
    // One of the 2 settings alone makes no piece of rows.
    for key in [CLEAR_ROW_ENDS, FILL_UNDERLAY] {
        let part = rect(0, BLUE, (0.0, 0.0), (7.0, 7.0));
        let mut element = element(&part, true);
        element.params.remove(key);
        assert!(!super::letter(&element, &[part], WIDEST), "{key}");
    }
}

#[test]
fn req_auto_249_rows_ends_on_a_narrow_opening_are_counted() {
    // 2 blocks 1 mm wide and 2 mm high, `gap` apart: 8 level rows end on it twice each, of 4 ends a row.
    let level = |gap: f64| {
        let (a, b) = (rect(0, BLUE, (3.0, 5.0), (1.0, 2.0)), rect(1, BLUE, (4.0 + gap, 5.0), (1.0, 2.0)));
        [narrow_ends(&[&a, &b], 0.0, &mut meter()).unwrap(), narrow_ends(&[&b, &a], 90.0, &mut meter()).unwrap()]
    };
    assert_eq!(level(0.5), [[16.0, 32.0], [0.0, 16.0]]);
    assert_eq!(level(1.0), [[0.0, 32.0], [0.0, 16.0]]);
    // One over the other: the upright rows' ends.
    let (a, b) = (rect(0, BLUE, (3.0, 5.0), (1.0, 2.0)), rect(1, BLUE, (3.0, 7.5), (1.0, 2.0)));
    assert_eq!(narrow_ends(&[&a, &b], 90.0, &mut meter()).unwrap(), [8.0, 16.0]);
    assert_eq!(narrow_ends(&[&a, &b], 0.0, &mut meter()).unwrap(), [0.0, 32.0]);
}

#[test]
fn req_auto_249_a_word_turns_above_a_twentieth_of_its_ends_and_from_3_pieces() {
    // One row of the level ones ends on a narrow opening, 2 ends, of 40 and then of 38.
    let word = |last: f64| [rect(0, BLUE, (0.0, 0.0), (1.0, 2.5)), rect(1, BLUE, (1.5, 0.0), (1.0, 0.25)), rect(2, BLUE, (4.0, 0.0), (1.0, last))];
    let turns = |parts: &[Part]| {
        let word: Vec<&Part> = parts.iter().collect();
        super::turning(&word, &mut meter()).unwrap().is_some() && super::alone(&word, parts, &mut meter()).unwrap()
    };
    assert!(!turns(&word(2.25)) && turns(&word(2.0)));
    // 2 blocks with a narrow gap are no word, and 3 are.
    let blocks: Vec<Part> = (0..3).map(|k| rect(k, BLUE, (1.5 * k as f64, 0.0), (1.0, 2.0))).collect();
    assert!(!turns(&blocks[..2]) && turns(&blocks));
}

#[test]
fn req_auto_249_a_word_lies_on_one_ground_along_four_fifths_of_its_edge() {
    // A block 4 mm wide and 1 mm high is looked at in 20 places, 8 above, 8 below and 2 at each end.
    let on = |grounds: Vec<Part>| {
        let mut parts = grounds;
        let at = parts.len();
        parts.push(rect(at, BLUE, (10.0, 5.0), (4.0, 1.0)));
        alone(&[&parts[at]], &parts, &mut meter()).unwrap()
    };
    let ground = |at: usize, colour: Rgb, from: f64, to: f64| rect(at, colour, (from, 0.0), (to - from, 12.0));
    assert!(on(Vec::new()));
    // Red reaches under 16 of them, and under 14.
    assert!(on(vec![ground(0, RED, 0.0, 13.5)]) && !on(vec![ground(0, RED, 0.0, 13.0)]));
    // The rest in another colour is as bad as bare cloth, and in the letter's own thread it doesn't count.
    assert!(!on(vec![ground(0, RED, 0.0, 13.0), ground(1, GREEN, 13.0, 20.0)]));
    assert!(on(vec![ground(0, RED, 0.0, 13.0), ground(1, BLUE, 13.0, 20.0)]));
    // What is sewn later lies on top.
    assert!(on(vec![ground(0, RED, 0.0, 12.0), ground(1, GREEN, 0.0, 20.0)]) && !on(vec![ground(0, GREEN, 0.0, 20.0), ground(1, RED, 0.0, 12.0)]));
    // Upright as well as level: the ground's edge runs across.
    let level = |to: f64| vec![rect(0, RED, (0.0, 0.0), (20.0, to))];
    assert!(!on(level(5.5)));
}

#[test]
fn req_auto_249_the_thread_is_led_by_the_places_told() {
    // With `auto_join_letters` off, the letters that turned alone are led, and up to 1.5 mm (`REQ-AUTO-253`).
    let turned = |at: usize| {
        let mut element = element(&rect(at, BLUE, (2.0 * at as f64, 0.0), (1.0, 5.0)), true);
        element.params.set(JOIN_LETTERS, "false");
        element.params.set(ROWS_ORDER, IN_SECTIONS);
        (element.hints.end, element.hints.start) = (Some(p(1.0, 5.0)), Some(p(2.5, 5.0)));
        element
    };
    let (a, b) = (turned(0), turned(1));
    let told = Some([p(1.0, 5.0), p(2.5, 5.0)]);
    // The rows end and start 2 mm from their places at the most.
    assert_eq!(led([&a, &b], [p(1.0, 3.0), p(2.5, 3.0)]), told);
    assert_eq!(led([&a, &b], [p(1.0, 2.9), p(2.5, 3.0)]), None);
    assert_eq!(led([&a, &b], [p(1.0, 3.0), p(2.5, 2.9)]), None);
    // The places lie 1.5 mm apart at the most.
    let mut far = b.clone();
    far.hints.start = Some(p(2.6, 5.0));
    assert_eq!(led([&a, &far], [p(1.0, 5.0), p(2.6, 5.0)]), None);
    // Both are letters that turned, and both were told.
    let without = |of: &Element, key: &str| {
        let mut other = of.clone();
        other.params.remove(key);
        other
    };
    assert_eq!(led([&without(&a, ROWS_ORDER), &b], [p(1.0, 5.0), p(2.5, 5.0)]), None);
    assert_eq!(led([&a, &without(&b, ROWS_ORDER)], [p(1.0, 5.0), p(2.5, 5.0)]), None);
    let untold = Element { hints: Hints::default(), ..a.clone() };
    assert_eq!((led([&untold, &b], [p(1.0, 5.0); 2]), led([&a, &untold], [p(1.0, 5.0); 2])), (None, None));
}

#[test]
fn req_auto_253_any_pieces_told_where_are_led_up_to_two_millimetres_and_a_half() {
    let told = |at: usize, place: Point, set: &[(&str, &str)], piece: bool| {
        let mut element = element(&rect(at, BLUE, (3.5 * at as f64, 0.0), (1.0, 5.0)), piece);
        for &(key, value) in set {
            element.params.set(key, value);
        }
        (element.hints.end, element.hints.start) = (Some(place), Some(place));
        element
    };
    let (a, b) = (told(0, p(1.0, 5.0), &[], true), told(1, p(3.5, 5.0), &[], true));
    let ends = [p(1.0, 5.0), p(3.5, 5.0)];
    assert_eq!(led([&a, &b], ends), Some(ends));
    // A tenth farther apart, one with the setting off, and one that is no piece sewn as rows.
    let far = p(3.6, 5.0);
    assert_eq!(led([&a, &told(1, far, &[], true)], [ends[0], far]), None);
    for set in [[&a, &told(1, ends[1], &[(JOIN_LETTERS, "false")], true)], [&told(0, ends[0], &[(JOIN_LETTERS, "false")], true), &b]] {
        assert_eq!(led(set, ends), None);
    }
    assert_eq!((led([&told(0, ends[0], &[], false), &b], ends), led([&a, &told(1, ends[1], &[], false)], ends)), (None, None));
    // A letter that turned is one, sewn as rows or filled whole.
    let turned = told(1, ends[1], &[(ROWS_ORDER, IN_SECTIONS)], false);
    assert_eq!(led([&a, &turned], ends), Some(ends));
}

/// 3 blocks 0.5 mm apart as elements: a word that turns.
fn word() -> Vec<Element> {
    (0..3).map(|k| element(&rect(k, BLUE, (1.5 * k as f64, 0.0), (1.0, 2.0)), true)).collect()
}

/// Which of `elements` have the angle of a turned letter once those with the ids `made`, less `base`, are opened.
fn opened_of(elements: &mut [Element], made: &[usize], base: &[usize], budget: &Budget) -> Vec<bool> {
    let ids = |of: &[usize]| of.iter().map(|&at| elements[at].id.clone()).collect::<Vec<_>>();
    let (made, base) = (ids(made).into_iter().collect(), ids(base));
    opened(elements, &made, &base, None, budget);
    elements.iter().map(|element| element.params.get(ANGLE) == Some("90")).collect()
}

#[test]
fn req_auto_249_only_what_digitizing_made_turns_and_nothing_of_the_base_layer() {
    let all = &[0, 1, 2];
    assert_eq!(opened_of(&mut word(), all, &[], &Budget::DEFAULT), [true; 3]);
    assert_eq!(opened_of(&mut word(), &[], &[], &Budget::DEFAULT), [false; 3]);
    assert_eq!(opened_of(&mut word(), &[0, 1], &[], &Budget::DEFAULT), [false; 3]);
    assert_eq!(opened_of(&mut word(), all, all, &Budget::DEFAULT), [false; 3]);
    assert_eq!(opened_of(&mut word(), all, &[2], &Budget::DEFAULT), [false; 3]);
    // A line, a fill of another stitch and one at an angle of its own.
    let mut other = word();
    other[1].params.set(Family::Fill.method_param(), "contour_fill");
    assert_eq!(opened_of(&mut other, all, &[], &Budget::DEFAULT), [false; 3]);
    let mut named = word();
    named[1].params.set(Family::Fill.method_param(), StitchType::TatamiFill.id());
    assert_eq!(opened_of(&mut named, all, &[], &Budget::DEFAULT), [true; 3]);
    let mut steered = word();
    steered[1].params.set(ANGLE, "30");
    assert_eq!(opened_of(&mut steered, all, &[], &Budget::DEFAULT), [false; 3]);
    // A word that needs more work than there is keeps its rows.
    assert_eq!(opened_of(&mut word(), all, &[], &Budget { max_work: 40, ..Budget::DEFAULT }), [false; 3]);
}

#[test]
fn req_auto_249_2_words_side_by_side_are_not_joined() {
    // A red word goes on half a millimetre after a blue one, and each is joined in itself.
    let mut elements: Vec<Element> =
        (0..6).map(|k| element(&rect(k, if k < 3 { BLUE } else { RED }, (1.5 * k as f64, 0.0), (1.0, 2.0)), true)).collect();
    assert_eq!(opened_of(&mut elements, &[0, 1, 2, 3, 4, 5], &[], &Budget::DEFAULT), [true; 6]);
    let ends: Vec<bool> = elements.iter().map(|element| element.hints.end.is_some()).collect();
    let starts: Vec<bool> = elements.iter().map(|element| element.hints.start.is_some()).collect();
    assert_eq!((ends, starts), (vec![true, true, false, true, true, false], vec![false, true, true, false, true, true]));
}

#[test]
fn req_auto_249_letters_told_before_keep_their_places() {
    let told = |set: &dyn Fn(&mut [Element])| {
        let mut elements = word();
        set(&mut elements);
        opened_of(&mut elements, &[0, 1, 2], &[], &Budget::DEFAULT);
        elements.iter().map(|element| [element.hints.start, element.hints.end]).collect::<Vec<_>>()
    };
    let free = told(&|_| ());
    assert!(free[0][0].is_none() && free[2][1].is_none(), "{free:?}");
    assert!(free[0][1].is_some() && free[1][0].is_some() && free[1][1].is_some() && free[2][0].is_some(), "{free:?}");
    let at = Some(p(0.5, 1.0));
    // The first letter's end told, and then the second one's start: neither place of the pair changes.
    let before = told(&|elements| elements[0].hints.end = at);
    assert_eq!((before[0][1], before[1][0], before[1][1]), (at, None, free[1][1]));
    let after = told(&|elements| elements[1].hints.start = at);
    assert_eq!((after[0][1], after[1][0], after[2][0]), (None, at, free[2][0]));
}

/// An I of `w` by `h` mm at `x`, as an element of digitizing that keeps the height of the letters sewn as lines, or sets it.
fn stick(at: usize, (x, y): (f64, f64), (w, h): (f64, f64), highest: Option<&str>) -> Element {
    let mut element = element(&rect(at, BLUE, (x, y), (w, h)), true);
    element.params.remove(LINE_LETTERS);
    if let Some(highest) = highest {
        element.params.set(LINE_LETTERS, highest);
    }
    element
}

/// Which of `elements` sew as lines once they are opened, and what is said.
fn lines_of(elements: &mut [Element]) -> (Vec<bool>, Option<String>) {
    let made = elements.iter().map(|element| element.id.clone()).collect();
    let said = opened(elements, &made, &[], None, &Budget::DEFAULT);
    assert!(said.iter().all(|said| said.code == Code::AutoLetterLines));
    (elements.iter().map(|element| matches!(element.shape, Shape::Stroke { .. })).collect(), said.into_iter().next().map(|said| said.message))
}

#[test]
fn req_auto_276_a_word_sews_as_lines_up_to_the_height_set() {
    let word = |count: usize, high: f64, highest: Option<&str>| {
        let mut elements: Vec<Element> = (0..count).map(|k| stick(k, (1.2 * k as f64, 3.0), (0.4, high), highest)).collect();
        lines_of(&mut elements)
    };
    // 3.4 mm by default, and a little more; the height of a shape's own; and none at 0.
    let (lines, said) = word(3, 3.4, None);
    assert_eq!(lines, [true; 3]);
    assert!(said.unwrap().starts_with("3 small letters sew as lines of thread"));
    assert_eq!(word(3, 3.41, None), (vec![false; 3], None));
    assert_eq!((word(3, 5.0, Some("5")).0, word(3, 5.1, Some("5")).0), (vec![true; 3], vec![false; 3]));
    assert_eq!(word(3, 2.5, Some("0")).0, [false; 3]);
    // 2 letters are no word.
    assert_eq!(word(2, 3.0, None).0, [false; 2]);
}

#[test]
fn req_auto_276_a_word_of_scraps_keeps_its_rows() {
    // Blocks 2 mm square, which a thread doesn't cover, among sticks: 1 of 4 keeps its rows alone, and 2 of 5 keep the word.
    let word = |blocks: usize, sticks: usize| {
        let block = |k: usize| stick(k, (2.6 * k as f64, 0.0), (2.0, 2.0), None);
        let thin = |k: usize| stick(blocks + k, (2.6 * blocks as f64 + 1.0 * k as f64, 0.0), (0.4, 2.0), None);
        let mut elements: Vec<Element> = (0..blocks).map(block).chain((0..sticks).map(thin)).collect();
        lines_of(&mut elements)
    };
    assert_eq!(word(1, 3).0, [false, true, true, true]);
    assert_eq!(word(2, 3), (vec![false; 5], None));
    // Dots, less than half as high, say nothing of the word.
    let mut dotted: Vec<Element> = (0..3).map(|k| stick(k, (1.2 * k as f64, 0.0), (0.4, 2.0), None)).collect();
    dotted.extend((0..3).map(|k| stick(3 + k, (1.2 * k as f64, -1.2), (0.9, 0.9), None)));
    assert_eq!(lines_of(&mut dotted).0, [true, true, true, false, false, false]);
}

#[test]
fn req_auto_276_a_letter_sewn_as_a_line_keeps_nothing_of_its_fill() {
    let mut elements: Vec<Element> = (0..3).map(|k| stick(k, (1.2 * k as f64, 0.0), (0.4, 3.0), None)).collect();
    for element in &mut elements {
        element.params.set(TURN_STITCHES, "true");
    }
    lines_of(&mut elements);
    for element in &elements {
        let Shape::Stroke { width, .. } = &element.shape else { panic!("{element:?}") };
        assert_eq!(width.get(), 0.4);
        assert_eq!([CLEAR_ROW_ENDS, FILL_UNDERLAY, TURN_STITCHES, ANGLE, ROWS_ORDER].map(|key| element.params.get(key)), [None; 5]);
        assert_eq!((element.params.get(LENGTH), element.params.get(TOLERANCE)), (Some("0.9"), Some("0.04")));
    }
    // The thread goes on from each to the next, and planning leads it so.
    let [from, to] = [elements[0].hints.end.unwrap(), elements[1].hints.start.unwrap()];
    assert_eq!(led([&elements[0], &elements[1]], [from, to]), Some([from, to]));
}

#[test]
fn req_auto_276_a_word_whose_letters_are_too_far_apart_to_join_sews_as_lines() {
    // 2.8 mm from letter to letter, and a thread is led over 2.5: it jumps, from foot to foot.
    let mut elements: Vec<Element> = (0..4).map(|k| stick(k, (3.2 * k as f64, 0.0), (0.4, 3.0), None)).collect();
    assert_eq!(lines_of(&mut elements).0, [true; 4]);
    for pair in elements.windows(2) {
        let [from, to] = [pair[0].hints.end.unwrap(), pair[1].hints.start.unwrap()];
        assert!(from.y() > 2.7 && to.y() > 2.7 && led([&pair[0], &pair[1]], [from, to]).is_none(), "{from:?} {to:?}");
    }
}

#[test]
fn req_auto_276_a_line_starts_and_ends_where_its_letter_is_joined() {
    let joins = BTreeMap::from([(1, [p(1.0, 2.0), p(3.0, 4.0)]), (2, [p(5.0, 6.0), p(7.0, 8.0)])]);
    let ends = BTreeMap::from([(1, [None, Some(p(1.0, 2.0))]), (2, [Some(p(3.0, 4.0)), Some(p(5.0, 6.0))]), (3, [Some(p(7.0, 8.0)), None])]);
    assert_eq!(entered(&joins), ends);
}

#[test]
fn req_auto_249_turned_rows_close_fewer_openings_by_more_than_a_twentieth() {
    assert!(fewer(10.0, 6.0, 40.0) && fewer(4.0, 1.5, 40.0) && !fewer(4.0, 2.0, 40.0) && !fewer(4.0, 4.0, 40.0));
}

#[test]
fn req_auto_275_an_opening_is_as_narrow_as_it_is_along_the_rows() {
    // Across a gap of 0.6 mm a row at 45 degrees goes 0.85 mm, and across one of 0.8 mm 1.13.
    let ends = |gap: f64| {
        let (a, b) = (rect(0, BLUE, (3.0, 5.0), (1.0, 2.0)), rect(1, BLUE, (4.0 + gap, 5.0), (1.0, 2.0)));
        narrow_ends(&[&a, &b], 45.0, &mut meter()).unwrap()[0]
    };
    assert!(ends(0.6) > 0.0);
    assert_eq!(ends(0.8), 0.0);
}

#[test]
fn req_auto_275_a_word_turns_upright_where_rows_along_its_strokes_keep_too_little() {
    // 3 bars that lean over by 0.6 of their height, each lower than the one before, and a block. Of 42 ends of level rows 8 lie on
    // a narrow opening, of the rows along the bars 6, and of upright ones none.
    let bar = |k: usize| {
        let (x, y) = (1.6 * k as f64, 0.7 * k as f64);
        part(k, BLUE, &[(x, y), (x + 1.3, y), (x + 1.3 - 0.72, y + 1.2), (x - 0.72, y + 1.2)])
    };
    let parts: Vec<Part> = (0..3).map(bar).chain([rect(3, BLUE, (4.3, -0.5), (1.7, 1.5))]).collect();
    let word: Vec<&Part> = parts.iter().collect();
    let lean = leans::median(leans::leans(&word, &mut meter()).unwrap());
    assert!((55.0..65.0).contains(&lean), "{lean}");
    let ends = |angle: f64| narrow_ends(&word, angle, &mut meter()).unwrap()[0];
    assert_eq!((ends(0.0), ends(lean), ends(90.0)), (8.0, 6.0, 0.0));
    assert_eq!(turning(&word, &mut meter()).unwrap(), Some(vec![90.0; 4]));
    // The bars alone keep their openings along themselves, and lean.
    let turned = turning(&word[..3], &mut meter()).unwrap();
    assert!(turned.is_none_or(|leans| leans.iter().all(|lean| *lean != 90.0)));
}

#[test]
fn req_auto_275_a_word_that_neither_rows_along_its_strokes_nor_upright_ones_open_keeps_its_rows() {
    // 3 bars 0.3 mm over each other that lean, and one 0.4 mm beside the middle one: level rows end on the gap beside it, and
    // the others on the 2 gaps between the bars.
    let bar = |k: usize, x: f64, y: f64| part(k, BLUE, &[(x, y), (x + 1.5, y), (x + 1.2, y + 0.9), (x - 0.3, y + 0.9)]);
    let parts = [bar(0, 0.8, 0.0), bar(1, 0.4, 1.2), bar(2, 0.0, 2.4), bar(3, 2.3, 1.2)];
    let word: Vec<&Part> = parts.iter().collect();
    let lean = leans::median(leans::leans(&word, &mut meter()).unwrap());
    let ends = |angle: f64| narrow_ends(&word, angle, &mut meter()).unwrap();
    let [level, all] = ends(0.0);
    assert!((65.0..80.0).contains(&lean) && level > MORE * all, "{lean} {level} {all}");
    assert!(ends(lean)[0] >= level && ends(90.0)[0] >= level);
    assert_eq!(turning(&word, &mut meter()).unwrap(), None);
}
