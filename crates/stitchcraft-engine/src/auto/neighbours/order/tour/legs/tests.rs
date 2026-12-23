//! What the moves between the fills of a turn cost (`REQ-AUTO-240`, `REQ-AUTO-241`), each on squares whose gaps are
//! known.

use stitchcraft_core::Budget;

use super::*;
use crate::normalize::region::Polygon;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

fn work(run: impl Fn(&mut Meter)) -> u64 {
    let mut meter = meter();
    run(&mut meter);
    Budget::DEFAULT.max_work - meter.work_left()
}

fn ring(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Point> {
    vec![p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)]
}

/// The doors of the square 2 mm wide from (`x`, 0), drawn to start and to end as `drawn` says.
fn square_at(x: f64, drawn: [Option<Point>; 2]) -> Doors {
    let ring = ring(x, 0.0, x + 2.0, 2.0);
    Doors::of([ring.as_slice()].into_iter(), drawn, &mut meter()).unwrap()
}

/// What later turns cover of a design from (0, 0) to (30, 2): the rectangles `later`, each from an x to another over the
/// whole height, sewn in turn 2.
fn under(later: &[(f64, f64)]) -> Cover {
    let mut cover = Cover::new(&[Envelope { min_x: 0.0, min_y: 0.0, max_x: 30.0, max_y: 2.0 }], &mut meter()).unwrap();
    let parts: Vec<Polygon> = later.iter().map(|&(x0, x1)| Polygon { outline: ring(x0, 0.0, x1, 2.0), holes: Vec::new() }).collect();
    cover.paint(&parts, 2, &mut meter()).unwrap();
    cover.painted()
}

#[test]
fn req_auto_240_a_loose_thread_costs_far_more_than_a_short_one_and_a_hidden_one_its_length() {
    // Sewn on: its length alone, up to 1 mm.
    assert_eq!((straight(0.0, 0.0), straight(1.0, 1.0)), (0.0, 1.0));
    // A jump: its length and its locks, and what shows of it to be cut.
    assert_eq!((straight(8.0, 0.0), straight(8.0, 1.0)), (11.0, 11.0));
    assert_eq!((straight(8.0, 1.01), straight(8.0, 4.49)), (26.0, 26.0));
    assert_eq!((straight(8.0, 4.5), straight(8.0, 8.0)), (111.0, 111.0));
}

#[test]
fn req_auto_240_a_fill_starts_and_ends_anywhere_on_its_edge_or_where_it_is_drawn_to() {
    let doors = square_at(3.0, [None; 2]);
    // 4 sides of 2 mm at 0.5 mm.
    assert_eq!((doors.into.len(), doors.out.len(), doors.anywhere), (16, 16, true));
    assert_eq!(doors.into[..5], [p(3.0, 0.0), p(3.5, 0.0), p(4.0, 0.0), p(4.5, 0.0), p(5.0, 0.0)]);
    let ring = ring(0.0, 0.0, 2.0, 2.0);
    assert_eq!(work(|meter| drop(Doors::of([ring.as_slice()].into_iter(), [None; 2], meter).unwrap())), 16);
    let (at, to) = (p(4.0, 1.0), p(3.0, 1.0));
    let start = square_at(3.0, [Some(at), None]);
    assert_eq!((start.into, start.out.len(), start.anywhere), (vec![at], 16, false));
    let end = square_at(3.0, [None, Some(to)]);
    assert_eq!((end.into.len(), end.out, end.anywhere), (16, vec![to], false));
}

/// The nearest 2 points of `out` and `into` by looking at them all.
fn by_all(out: &[Point], into: &[Point]) -> f64 {
    out.iter().flat_map(|a| into.iter().map(|b| a.distance(*b))).fold(f64::INFINITY, f64::min)
}

#[test]
fn req_auto_240_the_gap_between_2_shapes_is_that_of_their_nearest_points() {
    let mut random = stitchcraft_core::SplitMix64::new(7);
    let mut cloud = |x: f64, y: f64| -> Vec<Point> { (0..30).map(|_| p(x + random.next_in(0.0, 9.0), y + random.next_in(0.0, 9.0))).collect() };
    for (x, y) in [(6.0, 0.0), (0.0, 6.0), (-6.0, 0.0), (0.0, -6.0), (8.0, 8.0), (-8.0, -8.0), (12.0, 1.0), (0.0, 0.0)] {
        for _ in 0..10 {
            let (a, b) = (cloud(0.0, 0.0), cloud(x, y));
            let [from, to] = nearest(&a, &b, &mut meter()).unwrap().unwrap();
            assert!(a.contains(&from) && b.contains(&to));
            assert_eq!(from.distance(to), by_all(&a, &b));
        }
    }
    // Of 2 pairs as near, the first found.
    let into = [p(2.0, 0.0), p(1.0, 9.0), p(3.0, -9.0)];
    assert_eq!(nearest(&[p(0.0, 0.0), p(4.0, 0.0)], &into, &mut meter()).unwrap(), Some([p(0.0, 0.0), p(2.0, 0.0)]));
    assert_eq!(nearest(&[], &[p(0.0, 0.0)], &mut meter()).unwrap(), None);
    assert_eq!(nearest(&[p(0.0, 0.0)], &[], &mut meter()).unwrap(), None);
}

#[test]
fn req_auto_240_only_the_points_that_can_be_nearer_are_looked_at() {
    // 16 points in a row at each mm, and 16 more from 20 mm on.
    let row = |from: u32| -> Vec<Point> { (from..from + 16).map(|x| p(f64::from(x), 0.0)).collect() };
    let (a, b) = (row(0), row(20));
    assert_eq!(nearest(&a, &b, &mut meter()).unwrap(), Some([p(15.0, 0.0), p(20.0, 0.0)]));
    // The nearest to the first, and back: 3 units each. No point is nearer the others' box than that.
    assert_eq!(work(|meter| _ = nearest(&a, &b, meter).unwrap()), 6);
    // The box round 2 points a corner apart holds the way to both: the points nearer it than the pair found are
    // looked at too.
    let corner = [p(0.0, 10.0), p(10.0, 0.0)];
    assert_eq!(work(|meter| _ = nearest(&[p(0.0, 0.0), p(4.0, 4.0), p(-9.0, -9.0)], &corner, meter).unwrap()), 4);
    // How far outside a box a point lies, on each side of it.
    let around = Envelope { min_x: 1.0, min_y: 2.0, max_x: 3.0, max_y: 5.0 };
    let outside = |x: f64, y: f64| outside(p(x, y), &around);
    assert_eq!(
        [outside(2.0, 3.0), outside(0.0, 3.0), outside(5.0, 3.0), outside(2.0, -1.0), outside(2.0, 9.0), outside(0.0, 0.0)],
        [0.0, 1.0, 4.0, 9.0, 16.0, 5.0]
    );
}

/// The move from the square at `a` to the one at `b` of 2 squares sewn in turn 1 over `cover`.
fn between(a: f64, b: f64, cover: &Cover) -> Leg {
    let doors = [square_at(a, [None; 2]), square_at(b, [None; 2])];
    *Legs::of(&doors, cover, 1, &mut meter()).unwrap().leg(0, 1).unwrap()
}

#[test]
fn req_auto_241_a_run_under_a_later_turn_takes_the_place_of_a_thread_that_would_show() {
    // 8 mm of bare cloth between 2 squares: a loose thread.
    let bare = between(0.0, 10.0, &under(&[]));
    assert_eq!(bare, Leg { cost: 111.0, shows: true, run: None });
    // Under a later shape from one square to the other: a run, told where it leaves and reaches them.
    let covered = between(0.0, 10.0, &under(&[(1.0, 11.0)]));
    let [from, to] = covered.run.unwrap();
    assert!(!covered.shows && covered.cost > 2.0 && covered.cost < 3.0, "{covered:?}");
    assert!((from.x(), to.x()) == (2.0, 10.0) && from.y() == to.y(), "{covered:?}");
    // Covered but for 0.9 mm, a jump leaves nothing to cut, and no run leads there; for 2 mm, a short thread.
    let slit = between(0.0, 10.0, &under(&[(1.0, 5.0), (5.8, 11.0)]));
    assert_eq!((slit.shows, slit.run), (false, None));
    let gap = between(0.0, 10.0, &under(&[(1.0, 5.0), (7.2, 11.0)]));
    assert!(gap.shows && gap.cost == 26.0, "{gap:?}");
    // A thread of 1 mm is sewn on, and leaves nothing to cut.
    assert_eq!(between(0.0, 3.0, &under(&[])), Leg { cost: 1.0, shows: false, run: None });
    // 2 squares that meet need no run.
    assert_eq!(between(0.0, 2.0, &under(&[(0.0, 4.0)])), Leg { cost: 0.0, shows: false, run: None });
}

#[test]
fn req_auto_241_a_run_is_taken_only_where_it_is_short_enough_and_costs_least() {
    let ends = [p(0.0, 0.0), p(3.0, 0.0)];
    let bare = Leg { cost: 21.0, shows: true, run: None };
    // No longer than twice the straight way and 10 mm.
    assert_eq!(bare.or_run((16.0, ends)), Leg { cost: 1.0 + 0.2 * 16.0, shows: false, run: Some(ends) });
    assert_eq!(bare.or_run((16.1, ends)), bare);
    // As dear as the straight thread it is not taken.
    let near = Leg { cost: 1.0 + 0.2 * 5.0, shows: false, run: None };
    assert_eq!(near.or_run((5.0, ends)), near);
    assert!(near.or_run((4.9, ends)).run.is_some());
}

#[test]
fn req_auto_240_the_moves_go_from_each_fills_end_to_each_others_start() {
    // The second is drawn to start on its far side and the third to end there: the ways to and from them differ.
    let doors = [square_at(0.0, [None; 2]), square_at(4.0, [Some(p(6.0, 1.0)), None]), square_at(8.0, [None, Some(p(10.0, 1.0))])];
    let cover = under(&[]);
    let legs = Legs::of(&doors, &cover, 1, &mut meter()).unwrap();
    let cost = |a: usize, b: usize| legs.leg(a, b).unwrap().cost;
    assert_eq!([cost(0, 1), cost(1, 0)], [straight(4.0, 4.0), straight(2.0, 2.0)]);
    assert_eq!([cost(0, 2), cost(2, 0)], [straight(6.0, 6.0), straight(8.0, 8.0)]);
    assert_eq!([cost(1, 2), cost(2, 1)], [straight(2.0, 2.0), straight(4.0, 4.0)]);
    assert!(legs.leg(3, 0).is_none());
    // A fill without an edge is reached from nowhere.
    let none = Doors { into: Vec::new(), out: Vec::new(), anywhere: true };
    let legs = Legs::of(&[square_at(0.0, [None; 2]), none], &cover, 1, &mut meter()).unwrap();
    assert_eq!(*legs.leg(0, 1).unwrap(), Leg { cost: 1_000.0, shows: true, run: None });
}

#[test]
fn req_auto_240_a_straight_thread_is_found_once_for_both_ways() {
    let cover = under(&[]);
    let square = |x: f64, anywhere: bool| Doors { anywhere, ..square_at(x, [None; 2]) };
    let pair = |first: bool, second: bool| {
        let doors = [square(0.0, first), square(10.0, second)];
        work(|meter| drop(Legs::of(&doors, &cover, 1, meter).unwrap()))
    };
    // Where either has a start or an end drawn the way back is looked for too.
    let doors = [square(0.0, true), square(10.0, true)];
    let back = work(|meter| _ = nearest(&doors[1].out, &doors[0].into, meter).unwrap());
    assert_eq!([pair(false, true), pair(true, false), pair(false, false)], [pair(true, true) + back; 3]);
    let all = pair(true, true);
    assert!(Legs::of(&doors, &cover, 1, &mut Budget { max_work: all, ..Budget::DEFAULT }.meter()).is_ok());
    assert!(Legs::of(&doors, &cover, 1, &mut Budget { max_work: all - 1, ..Budget::DEFAULT }.meter()).is_err());
}
