//! Turns ordered whole (`REQ-AUTO-240`, `REQ-AUTO-241`), each on squares drawn here whose best order is seen at a
//! glance. `tests/suite/auto_photo_order.rs` plans such designs whole.

use stitchcraft_core::{Budget, Code};
use stitchcraft_plan::Thread;

use super::super::tests::{BLUE, RED, p, running, square};
use super::super::{Before, Moving, Rules, Shapes, ordered};
use super::*;
use crate::auto::neighbours::Sewn;
use crate::design::DesignSettings;

/// What `sewn` sews in with each turn ordered `whole`, or by the nearest next, `budget` for the order: the ids in the order they sew, those told where to start or end, with where, and
/// what is said.
fn toured(sewn: Vec<Sewn>, whole: bool, budget: &Budget) -> (Vec<String>, Vec<(String, Ends)>, Vec<String>) {
    let moving: Vec<Moving> =
        sewn.iter().enumerate().map(|(shape, sewn)| Moving { free: sewn.automatic, made: sewn.automatic, shape, line: 0 }).collect();
    let mut shapes = Shapes::new(sewn, &DesignSettings::default(), &Budget::DEFAULT);
    let ordered = ordered(&mut shapes, &moving, budget, (None, None), Rules { last: false, details_first: false, once: true, whole }, &[]);
    let ids = shapes.elements.iter().map(|element| element.id.to_string()).collect();
    let told = shapes.elements.iter().filter(|element| ordered.told.contains(&element.id));
    let told = told.map(|element| (element.id.to_string(), [element.hints.start, element.hints.end])).collect();
    (ids, told, ordered.said.into_iter().filter(|said| said.code == Code::AutoOrder).map(|said| said.message).collect())
}

/// The ids in the order that the turns ordered whole sew them in.
fn whole(sewn: Vec<Sewn>) -> Vec<String> {
    toured(sewn, true, &Budget::DEFAULT).0
}

/// The ids in the order that the nearest next sews them in.
fn nearest(sewn: Vec<Sewn>) -> Vec<String> {
    toured(sewn, false, &Budget::DEFAULT).0
}

/// Squares of `thread`, 2 mm wide, each with its id and its corner.
fn squares(at: &[(&str, (f64, f64))], thread: &Thread) -> Vec<Sewn> {
    at.iter().map(|&(id, at)| square(id, at, 2.0, thread)).collect()
}

/// 5 squares in a row, the first drawn in the middle: the nearest next goes to one end and leaves the other for last.
fn row(thread: &Thread) -> Vec<Sewn> {
    squares(&[("c", (20.0, 0.0)), ("b", (11.0, 0.0)), ("a", (0.0, 0.0)), ("d", (30.0, 0.0)), ("e", (40.0, 0.0))], thread)
}

#[test]
fn req_auto_240_a_turn_is_sewn_in_the_order_that_moves_least() {
    assert_eq!(nearest(row(&RED)), ["c", "b", "a", "d", "e"]);
    let order = whole(row(&RED));
    assert!(order == ["a", "b", "c", "d", "e"] || order == ["e", "d", "c", "b", "a"], "{order:?}");
}

#[test]
fn req_auto_240_a_turn_starts_near_the_one_before_it_and_ends_near_the_one_after() {
    // A blue square at the right end sews first, drawn under the red ones; so the row runs from there.
    let right = |mut others: Vec<Sewn>| {
        others.insert(0, square("under", (39.0, -1.0), 4.0, &BLUE));
        others
    };
    assert_eq!(whole(right(row(&RED))), ["under", "e", "d", "c", "b", "a"]);
    // One over them sews last: the row runs to it.
    let left = |mut others: Vec<Sewn>| {
        others.push(square("over", (39.0, -1.0), 4.0, &BLUE));
        others
    };
    assert_eq!(whole(left(row(&RED))), ["a", "b", "c", "d", "e", "over"]);
    let mut other = row(&RED);
    other.push(square("over", (-1.0, -1.0), 4.0, &BLUE));
    assert_eq!(whole(other), ["e", "d", "c", "b", "a", "over"]);
    // It counts little: 50 mm there are 1 mm in the turn.
    assert_eq!(between(50.0), 1.0);
}

#[test]
fn req_auto_240_the_gap_between_the_shapes_counts_and_not_that_between_their_boxes() {
    // An L whose box holds a square 7 mm from both its arms, and a square 3 mm from its foot: the boxes say the square
    // inside is nearest.
    let mut l = square("l", (0.0, 0.0), 2.0, &RED);
    let corners = [(0.0, 0.0), (0.0, 20.0), (20.0, 20.0), (20.0, 18.0), (2.0, 18.0), (2.0, 0.0)];
    l.element.shape =
        crate::design::Shape::Fill { path: super::super::tests::through(&corners, true), rule: crate::design::FillRule::NonZero, gradient: None };
    let sewn = || {
        let mut sewn = vec![Sewn { element: l.element.clone(), area: l.area.clone(), part: None, ..l }];
        sewn.extend(squares(&[("in", (9.0, 9.0)), ("by", (23.0, 19.0)), ("far", (32.0, 19.0))], &RED));
        sewn
    };
    assert_eq!(nearest(sewn()), ["l", "in", "by", "far"]);
    let order = whole(sewn());
    assert!(order == ["in", "l", "by", "far"] || order == ["far", "by", "l", "in"], "{order:?}");
}

#[test]
fn req_auto_240_a_shape_never_sews_before_one_it_overlaps_that_was_drawn_first() {
    // The row of squares, and one drawn after them that laps over `e` at the right end: it sews after `e`, and the row
    // is the cheapest that has it so.
    let lapped = |over: f64| {
        let mut sewn = row(&RED);
        sewn.push(square("over", (over, 1.0), 2.0, &RED));
        sewn
    };
    let order = whole(lapped(40.5));
    assert_eq!(order, ["a", "b", "c", "d", "e", "over"]);
    // Lapping over `a` from the left it sews last too: the row runs the other way.
    assert_eq!(whole(lapped(-1.5)), ["e", "d", "c", "b", "a", "over"]);
}

/// 2 red squares 10 mm apart, and a blue one over the way between them, reaching 2 mm over each: `over` that.
fn hidden() -> Vec<Sewn> {
    let mut sewn = squares(&[("a", (0.0, 0.0)), ("b", (12.0, 0.0))], &RED);
    sewn.push(square("over", (0.5, -5.0), 13.0, &BLUE));
    sewn
}

#[test]
fn req_auto_241_a_fill_is_told_to_end_where_a_run_under_a_later_turn_leaves_it_and_the_next_to_start_where_it_ends() {
    let (order, told, _) = toured(hidden(), true, &Budget::DEFAULT);
    assert_eq!(order, ["a", "b", "over"]);
    let [(a, [None, Some(out)]), (b, [Some(into), None])] = told.as_slice() else { panic!("{told:?}") };
    assert_eq!((a.as_str(), b.as_str(), out.x(), into.x()), ("a", "b", 2.0, 12.0));
    // Without the shape over them nothing is told, nor with the nearest next.
    assert_eq!(toured(squares(&[("a", (0.0, 0.0)), ("b", (12.0, 0.0))], &RED), true, &Budget::DEFAULT).1, []);
    assert_eq!(toured(hidden(), false, &Budget::DEFAULT).1, []);
}

#[test]
fn req_auto_241_a_drawn_start_or_end_stands() {
    let mut sewn = hidden();
    sewn[0].element.hints.start = Some(p(0.0, 1.0));
    let mut shapes = Shapes::new(sewn, &DesignSettings::default(), &Budget::DEFAULT);
    let moving = [
        Moving { free: true, made: true, shape: 0, line: 0 },
        Moving { free: true, made: true, shape: 1, line: 0 },
        Moving { free: true, made: true, shape: 2, line: 0 },
    ];
    let ordered =
        ordered(&mut shapes, &moving, &Budget::DEFAULT, (None, None), Rules { last: false, details_first: false, once: true, whole: true }, &[]);
    // The start of `a` stays, and its end isn't told; `b`, with none drawn, still is.
    assert_eq!((shapes.elements[0].hints.start, shapes.elements[0].hints.end), (Some(p(0.0, 1.0)), None));
    assert_eq!(ordered.told.iter().map(ToString::to_string).collect::<Vec<_>>(), ["b"]);
}

#[test]
fn req_auto_240_a_turn_with_anything_but_automatic_fills_keeps_its_order() {
    // The same row with a running line of its thread under its middle.
    let with_line = || {
        let mut sewn = row(&RED);
        sewn.push(running("line", &[(20.0, 8.0), (22.0, 8.0)], 0.4, &RED));
        sewn
    };
    assert_eq!(whole(with_line()), nearest(with_line()));
    // The turn of another thread is still ordered whole.
    let both = || {
        let mut sewn = with_line();
        sewn.extend([("p", 40.0), ("q", 31.0), ("r", 20.0), ("s", 50.0), ("t", 60.0)].map(|(id, x)| square(id, (x, 14.0), 2.0, &BLUE)));
        sewn
    };
    assert_eq!(whole(both())[..6], nearest(both())[..6]);
    assert!(whole(both())[6..] != nearest(both())[6..]);
}

#[test]
fn req_auto_240_a_turn_never_leaves_more_threads_that_show_than_it_had() {
    // 2 rows of 6 squares, 3 mm apart along a row and 1.5 mm from row to row, each row drawn from left to right. To
    // and fro between the rows moves less, and leaves as many threads.
    let rows = || {
        let mut sewn = Vec::new();
        for (row, y) in [("t", 0.0), ("u", 8.0)] {
            sewn.extend((0..6).map(|k| square(&format!("{row}{k}"), (f64::from(k) * 7.0, y), 2.0, &RED)));
        }
        sewn
    };
    // An order that leaves more is not taken, and one that leaves as many is.
    let shows = |a: usize, b: usize| a.abs_diff(b) > 1;
    assert_eq!(no_more_shown(vec![0, 2, 1], vec![0, 1, 2], shows), [0, 1, 2]);
    assert_eq!(no_more_shown(vec![0, 1, 2], vec![0, 2, 1], shows), [0, 1, 2]);
    assert_eq!(no_more_shown(vec![2, 1, 0], vec![0, 1, 2], shows), [2, 1, 0]);
    let order = whole(rows());
    assert_eq!(order.len(), 12);
    let legs = |order: &[String]| order.windows(2).filter(|pair| pair[0][..1] != pair[1][..1]).count();
    assert_eq!(legs(&order), 1, "{order:?}");
}

#[test]
fn diag_sc_i0907_an_order_that_needs_more_work_than_the_budget_allows_is_the_nearest_next_and_says_so() {
    let all = toured(row(&RED), true, &Budget::DEFAULT).0;
    let enough = |work: u64| toured(row(&RED), true, &Budget { max_work: work, ..Budget::DEFAULT }).0 == all;
    let (mut low, mut high) = (0, 1 << 24);
    while high - low > 1 {
        let middle = (low + high) / 2;
        if enough(middle) { high = middle } else { low = middle }
    }
    // With one unit less than the order needs.
    let (order, told, said) = toured(row(&RED), true, &Budget { max_work: low, ..Budget::DEFAULT });
    assert_eq!((order, told), (nearest(row(&RED)), Vec::new()));
    let expected = format!("Ordering each thread's shapes together needed more than the work budget of {low} units, so the nearest shape sews next.");
    assert!(said.contains(&expected), "{said:?}");
}

#[test]
fn req_auto_243_the_turns_of_a_design_planned_again_are_as_they_were_and_ordered_once() {
    let mut before = Before::default();
    let toured = |order: &[usize]| Toured { order: order.to_vec(), told: vec![(1, [None, Point::new(1.0, 2.0).ok()])] };
    let (one, other) = (vec![vec![0, 1], vec![2]], vec![vec![0], vec![1, 2]]);
    assert_eq!(before.tour(&one, || Err("no work")), Err("no work"));
    assert_eq!(before.tour(&one, || Ok::<_, &str>(toured(&[1, 0, 2]))), Ok(toured(&[1, 0, 2])));
    // Known, they aren't ordered again. Others are, and then both are known.
    assert_eq!(before.tour(&one, || Err("again")), Ok(toured(&[1, 0, 2])));
    assert_eq!(before.tour(&other, || Ok::<_, &str>(toured(&[0, 2, 1]))), Ok(toured(&[0, 2, 1])));
    assert_eq!((before.tour(&one, || Err("again")), before.tour(&other, || Err("again"))), (Ok(toured(&[1, 0, 2])), Ok(toured(&[0, 2, 1]))));
}
