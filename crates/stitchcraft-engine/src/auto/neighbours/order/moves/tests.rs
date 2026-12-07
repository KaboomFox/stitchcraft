//! The measure of an order's moves, and a batch that keeps its lines' drawn order unless the tour moves less
//! (`REQ-AUTO-218`): the boxes are given here, so that each move's length is known exactly.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::Budget;

use super::super::tests::RED;
use super::super::{Facts, Graph, Moving, Order, Sewing};
use super::*;

/// The box from (`x0`, `y0`) to (`x1`, `y1`).
fn boxed(x0: f64, y0: f64, x1: f64, y1: f64) -> Option<Envelope> {
    Some(Envelope { min_x: x0, min_y: y0, max_x: x1, max_y: y1 })
}

/// 6 shapes away from the origin: a move of 5 mm from a shape whose jump length is 4, one of 5 mm from one
/// whose jump length is 5, which sews on, 2 shapes without a box between which no move counts, and a move of
/// 2 mm from one whose jump length is 3.
fn legs() -> [(Option<Envelope>, f64); 6] {
    [
        (boxed(10.0, 20.0, 12.0, 22.0), 4.0),
        (boxed(15.0, 26.0, 17.0, 28.0), 5.0),
        (boxed(20.0, 32.0, 21.0, 33.0), 2.0),
        (None, 1.0),
        (boxed(40.0, 50.0, 41.0, 51.0), 3.0),
        (boxed(43.0, 50.0, 44.0, 51.0), 6.0),
    ]
}

#[test]
fn req_auto_218_a_move_is_as_long_as_the_gap_between_boxes_and_leaves_a_jump_thread_past_the_jump_length() {
    let moves = Moves::of(legs(), &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(moves, Moves { jumps: 1, travel: 12.0 });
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
    let facts: Vec<Facts> = boxes.iter().map(|&reach| Facts { colours: vec![RED.color], stop: false, ends: false, reach, jump: 3.0 }).collect();
    let moving: Vec<Moving> = (0..boxes.len()).map(|line| Moving { free: true, made: true, shape: 7, line }).collect();
    let mut order = Order {
        facts: &facts,
        moving: &moving,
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
        lines: lines.to_vec(),
    };
    let mut sewing = Sewing { last, thread: Some(RED.color), ..Sewing::default() };
    let batch: Vec<usize> = (0..boxes.len()).filter(|&index| Some(index) != last).collect();
    order.run(&batch, &mut sewing, &mut Budget::DEFAULT.meter()).unwrap();
    sewing.order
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
}
