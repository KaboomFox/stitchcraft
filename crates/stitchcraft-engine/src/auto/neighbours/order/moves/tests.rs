//! The measure of an order's moves, and a batch that keeps its lines' drawn order unless the tour moves less
//! (`REQ-AUTO-218`): the boxes are given here, so that each move's length is known exactly.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, Exhausted};

use super::super::tests::RED;
use super::super::{Facts, Graph, Moving, Order, Rules, Sewing};
use super::*;
use crate::auto::neighbours::Sewn;

/// The box from (`x0`, `y0`) to (`x1`, `y1`).
fn boxed(x0: f64, y0: f64, x1: f64, y1: f64) -> Option<Envelope> {
    Some(Envelope { min_x: x0, min_y: y0, max_x: x1, max_y: y1 })
}

/// 6 shapes away from the origin: a move of 5 mm from a shape whose jump length is 4, one of 5 mm from one
/// whose jump length is 5, which sews on, 2 shapes without a box between which no move counts, and a move of
/// 2 mm from one whose jump length is 1.5.
fn legs() -> [(Option<Envelope>, f64); 6] {
    [
        (boxed(10.0, 20.0, 12.0, 22.0), 4.0),
        (boxed(15.0, 26.0, 17.0, 28.0), 5.0),
        (boxed(20.0, 32.0, 21.0, 33.0), 2.0),
        (None, 1.0),
        (boxed(40.0, 50.0, 41.0, 51.0), 1.5),
        (boxed(43.0, 50.0, 44.0, 51.0), 6.0),
    ]
}

#[test]
fn req_auto_218_a_move_is_as_long_as_the_gap_between_boxes_and_leaves_a_jump_thread_past_the_jump_length() {
    let moves = Moves::of(legs(), &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(moves, Moves { jumps: 2, travel: 12.0 });
    // A unit of work for each shape.
    assert!(Moves::of(legs(), &mut Budget { max_work: 6, ..Budget::DEFAULT }.meter()).is_ok());
    assert!(Moves::of(legs(), &mut Budget { max_work: 5, ..Budget::DEFAULT }.meter()).is_err());
    assert_eq!(Moves::of([], &mut Budget::DEFAULT.meter()).unwrap(), Moves { jumps: 0, travel: 0.0 });
}

#[test]
fn req_auto_218_moves_are_fewer_by_their_jump_threads_first_then_by_their_travel() {
    let moves = |jumps: usize, travel: f64| Moves { jumps, travel };
    assert!(moves(3, 40.5).fewer(&moves(4, 7.5)));
    assert!(!moves(4, 7.5).fewer(&moves(3, 40.5)));
    assert!(moves(3, 7.5).fewer(&moves(3, 7.75)));
    assert!(!moves(3, 7.75).fewer(&moves(3, 7.5)));
    // Equal moves are not fewer: the order they are weighed against is kept.
    assert!(!moves(3, 7.5).fewer(&moves(3, 7.5)));
}

/// The order of shapes of `boxes`, each a line of one shape in `RED` with the jump length 3 mm, placed as a
/// batch after `last`, if any, sewn before them, with the lines' drawn order held as `lines`.
fn placed(boxes: &[Option<Envelope>], last: Option<usize>, lines: &[(usize, usize)]) -> Vec<usize> {
    placed_with(boxes, last, lines, &Budget::DEFAULT).unwrap()
}

/// [`placed`] with `budget`'s work.
fn placed_with(boxes: &[Option<Envelope>], last: Option<usize>, lines: &[(usize, usize)], budget: &Budget) -> Result<Vec<usize>, Exhausted> {
    let facts: Vec<Facts> = boxes.iter().map(|&reach| Facts { colours: vec![RED.color], stop: false, ends: false, reach, jump: 3.0 }).collect();
    let moving: Vec<Moving> = (0..boxes.len()).map(|line| Moving { free: true, made: true, shape: 7, line }).collect();
    let mut order = with(&facts, &moving);
    order.lines = lines.to_vec();
    let mut sewing = Sewing { last, thread: Some(RED.color), ..Sewing::default() };
    let batch: Vec<usize> = (0..boxes.len()).filter(|&index| Some(index) != last).collect();
    order.run(&batch, &mut sewing, &mut budget.meter())?;
    Ok(sewing.order)
}

/// An order of the elements that `facts` and `moving` tell of, with no edges and nothing found yet.
fn with<'o>(facts: &'o [Facts], moving: &'o [Moving]) -> Order<'o> {
    Order {
        facts,
        moving,
        graph: Graph::new(facts.len()),
        borders: Vec::new(),
        wished: Vec::new(),
        last: true,
        details: Vec::new(),
        closed: BTreeMap::new(),
        kept: BTreeSet::new(),
        unsought: None,
        under: None,
        once: true,
        overlaps: Vec::new(),
        lined: Vec::new(),
        held: Vec::new(),
        found: Vec::new(),
        chosen: None,
        details_first: false,
        inside: Vec::new(),
        lines: Vec::new(),
    }
}

/// 4 lines in a row, 1 mm wide, drawn from the middle one leftwards and then rightwards: the nearest next from
/// the first leads right, away from the line left of it, which it comes back to at the end.
fn row() -> [Option<Envelope>; 4] {
    [boxed(10.0, 5.0, 11.0, 9.0), boxed(6.0, 5.0, 7.0, 9.0), boxed(13.5, 5.0, 14.5, 9.0), boxed(17.5, 5.0, 18.5, 9.0)]
}

#[test]
fn req_auto_218_a_batch_keeps_its_lines_drawn_order_where_the_nearest_next_leads_away() {
    // As the tour, 2.5, 3 and 10.5 mm: 1 jump thread, 16 mm. As drawn, 3, 6.5 and 3 mm: 1 jump thread,
    // 12.5 mm.
    let drawn = [(0, 1), (1, 2), (2, 3)];
    assert_eq!(placed(&row(), None, &drawn), [0, 1, 2, 3]);
    // With the lines free of their drawn order, the tour.
    assert_eq!(placed(&row(), None, &[]), [0, 2, 3, 1]);
}

#[test]
fn req_auto_218_a_batch_sews_its_lines_in_the_tour_where_that_moves_less() {
    // The row drawn from its left end, the line right of the middle before the middle one: as drawn, 6.5, 2.5
    // and 6.5 mm, 2 jump threads, 15.5 mm; the tour, 3, 2.5 and 3 mm, none, 8.5 mm.
    let row = row();
    let drawn = [row[1], row[2], row[0], row[3]];
    assert_eq!(placed(&drawn, None, &[(0, 1), (1, 2), (2, 3)]), [0, 2, 1, 3]);
}

#[test]
fn req_auto_218_a_tie_keeps_the_drawn_order() {
    // 3 lines whose boxes overlap, so every move is 0 mm either way: the tour takes the line whose centre is
    // nearer first, and the drawn order is kept.
    let boxes = [boxed(10.0, 5.0, 20.0, 6.0), boxed(18.0, 5.0, 28.0, 6.0), boxed(12.0, 5.0, 22.0, 6.0)];
    assert_eq!(placed(&boxes, None, &[(0, 1), (1, 2)]), [0, 1, 2]);
    assert_eq!(placed(&boxes, None, &[]), [0, 2, 1]);
}

#[test]
fn req_auto_218_the_moves_are_weighed_from_the_element_sewn_before_the_batch() {
    // A shape sewn before 2 lines, 8.5 mm from the line drawn first and 5 mm from the other. Between the lines
    // the move is 2.5 mm either way, so only the move from that shape tells the 2 orders apart: the tour comes
    // to the nearer line first, and moves 7.5 mm where the drawn order moves 11.
    let row = row();
    let boxes = [boxed(4.0, 5.0, 5.0, 6.0), row[2], row[0]];
    assert_eq!(placed(&boxes, Some(0), &[(1, 2)]), [2, 1]);
    // A pair of lines of which one isn't of the batch holds nothing: the batch sews as the tour.
    assert_eq!(placed(&boxes, Some(0), &[(0, 1)]), [2, 1]);
}

#[test]
fn req_auto_218_a_batch_out_of_work_while_it_weighs_its_drawn_order_says_so() {
    // The tour of the row is placed with the first units of work, 4, 3, 2 and 1 for the elements free at each
    // step, its drawn order with 4 more, one at each step, and then each order's moves are weighed, 4 units
    // each: 22. A budget that places the tour alone, as with no lines to weigh, runs out all the same.
    let drawn = [(0, 1), (1, 2), (2, 3)];
    let needed = (0..200).find(|&max_work| placed_with(&row(), None, &drawn, &Budget { max_work, ..Budget::DEFAULT }).is_ok()).unwrap();
    assert_eq!(needed, 22);
    assert!(placed_with(&row(), None, &[], &Budget { max_work: needed - 1, ..Budget::DEFAULT }).is_ok());
}

/// The moves of 6 elements, each its shape, line and whether a trim or a stop follows it: 3 lines of shape
/// 4, the first of 2 parts, and its last part ended; 2 parts of one line of shape 9, the first ended.
fn parts() -> (Vec<Facts>, Vec<Moving>) {
    let made = [(4, 0, false), (4, 0, false), (4, 1, false), (4, 2, true), (9, 0, true), (9, 0, false)];
    let facts = made.iter().map(|&(_, _, ends)| Facts { colours: vec![RED.color], stop: false, ends, reach: None, jump: 3.0 }).collect();
    let moving = made.iter().map(|&(shape, line, _)| Moving { free: true, made: true, shape, line }).collect();
    (facts, moving)
}

#[test]
fn req_auto_218_the_parts_of_one_line_keep_their_order_and_the_lines_of_a_shape_are_told_apart() {
    let (facts, moving) = parts();
    let order = with(&facts, &moving);
    // 0 and 1 are one line of shape 4; 0 and 4 are each the first line of 2 shapes.
    assert_eq!([order.parts(0, 1), order.parts(1, 2), order.parts(0, 4), order.parts(4, 5)], [true, false, false, true]);
    assert_eq!([order.lines(0, 1), order.lines(1, 2), order.lines(2, 3), order.lines(0, 4), order.lines(2, 4)], [false, true, true, false, false]);
}

#[test]
fn req_auto_218_a_part_with_a_trim_or_a_stop_after_it_waits_for_the_parts_of_its_shape_before_it() {
    let (facts, moving) = parts();
    let order = with(&facts, &moving);
    // 3 ends shape 4 and waits for 2 and 1, up to 4 of another shape; 4 ends shape 9 and has none of it
    // before it.
    assert_eq!(order.ended(&[0, 4, 1, 2, 3, 5]), [(2, 3), (1, 3)]);
    assert_eq!(order.ended(&[0, 5, 4]), [(5, 4)]);
}

#[test]
fn req_auto_218_an_element_ends_its_shape_with_a_trim_or_a_stop_after_it() {
    let line = super::super::tests::running("line", &[(10.0, 20.0), (14.0, 23.0)], 0.5, &RED).element;
    let ends = |key: &str| {
        let mut line = line.clone();
        line.params.set(key, "true");
        Facts::of(&line, None, 2.5)
    };
    let plain = Facts::of(&line, None, 2.5);
    assert_eq!((plain.ends, plain.stop, plain.jump), (false, false, 2.5));
    assert_eq!([ends("trim_after").ends, ends("stop_after").ends, ends("stop_after").stop], [true, true, true]);
}

/// The ids of `sewn` in the order the whole order puts them, after it finds how they lie beside each other.
fn ordered(sewn: Vec<Sewn>) -> Vec<String> {
    super::super::tests::ordered_by(
        sewn,
        &Budget::DEFAULT,
        &Budget::DEFAULT,
        None,
        Rules { last: true, details_first: false, once: true, whole: false },
    )
    .0
}

/// An automatic running line `id`, 0.5 mm wide, from (`x`, 5) to (`x`, 9), line `line` of the shape at `shape`.
fn upright(id: &str, x: f64, shape: usize, line: usize) -> Sewn {
    Sewn { shape, line, ..super::super::tests::running(id, &[(x, 5.0), (x, 9.0)], 0.5, &RED) }
}

#[test]
fn req_auto_218_the_order_weighs_the_drawn_order_of_a_shape_s_lines() {
    // 4 lines of one shape in a row, drawn from the middle one leftwards and then rightwards, 3 mm the jump
    // length: as the tour, 1.8, 2.3 and 7.8 mm, one jump thread; as drawn, 2.3, 4.8 and 2.3 mm, one jump
    // thread and 2.5 mm less.
    let lines = || [upright("a", 10.5, 4, 0), upright("b", 7.5, 4, 1), upright("c", 13.0, 4, 2), upright("d", 16.0, 4, 3)];
    assert_eq!(ordered(Vec::from(lines())), ["a", "b", "c", "d"]);
    // As shapes of their own, they sew as the tour.
    let shapes: Vec<Sewn> = lines().into_iter().enumerate().map(|(index, sewn)| Sewn { shape: index, line: 0, ..sewn }).collect();
    assert_eq!(ordered(shapes), ["a", "c", "d", "b"]);
}

#[test]
fn req_auto_218_the_order_sews_the_part_with_a_trim_after_it_after_its_shape() {
    // A line of another shape, then 2 lines of one shape, the second, beside the first line, with the trim
    // after the shape: the tour would sew it next, but it waits for the other line of its shape.
    let mut trimmed = upright("b", 28.0, 4, 1);
    trimmed.element.params.set("trim_after", "true");
    let sewn = vec![upright("other", 30.0, 0, 0), upright("a", 0.5, 4, 0), trimmed];
    assert_eq!(ordered(sewn), ["other", "a", "b"]);
}
