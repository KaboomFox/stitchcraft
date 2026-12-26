//! A row's points before its turns are kept, in sections (`REQ-FILL-TAT-025`).

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::cast_possible_truncation, clippy::cast_sign_loss)]

use std::cell::RefCell;

use stitchcraft_core::Budget;

use super::super::turned;
use super::*;
use crate::generators::tatami::fixture::{p, rectangle};
use crate::generators::tatami::rows::Grid as RowGrid;
use crate::generators::tatami::sew::{Pull, Travel};
use crate::normalize::near::key;

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

/// A layer of rows at 0 degrees, 0.25 mm apart, in stitches of 2 mm.
fn layer() -> Layer {
    let grid = RowGrid { angle: 0.0, spacing: 0.25, end_spacing: None };
    let stitching = Stitching { grid, length: 2.0, staggers: 4.0, skip_last: false, jitter: None, clear_ends: true, sections: true };
    Layer {
        stitching,
        travel: Travel { length: 1.5, tolerance: 0.1, min_stitch: 0.3, underpath: true, jump: 3.0 },
        pull: Pull::default(),
        gap_rows: 0,
    }
}

/// The part of the closed ring `points`.
fn part(points: &[(f64, f64)]) -> Polygon {
    let mut outline: Vec<Point> = points.iter().map(|&(x, y)| p(x, y)).collect();
    outline.push(outline[0]);
    Polygon { outline, holes: Vec::new() }
}

/// An `H` 3 mm wide and 4.2 mm tall, its strokes 1 mm wide and its bar 1 mm tall: 5 sections of rows. No side
/// of it lies on a row, as in the parts below: a row along a side is split where it leaves it.
fn aitch() -> Polygon {
    part(&[
        (0.0, -0.1),
        (0.0, 4.1),
        (1.0, 4.1),
        (1.0, 2.6),
        (2.0, 2.6),
        (2.0, 4.1),
        (3.0, 4.1),
        (3.0, -0.1),
        (2.0, -0.1),
        (2.0, 1.4),
        (1.0, 1.4),
        (1.0, -0.1),
    ])
}

/// A `U` 3 mm wide and 3 mm tall, of strokes 1 mm wide: 3 sections.
fn you() -> Polygon {
    part(&[(0.0, -0.1), (0.0, 2.9), (3.0, 2.9), (3.0, -0.1), (2.0, -0.1), (2.0, 1.9), (1.0, 1.9), (1.0, -0.1)])
}

/// A rectangle 6 by 4 mm with a hole 3 by 2 mm in its middle: 4 sections.
fn ring_part() -> Polygon {
    let hole = vec![p(1.5, 0.9), p(4.5, 0.9), p(4.5, 2.9), p(1.5, 2.9), p(1.5, 0.9)];
    Polygon { holes: vec![hole], ..part(&[(0.0, -0.1), (0.0, 3.9), (6.0, 3.9), (6.0, -0.1)]) }
}

/// `ask`, given the order of the sections of `part`, from `start` and toward `end`, no row lengthened.
fn ordered<R>(part: &Polygon, (start, end): (Option<Point>, Option<Point>), ask: impl FnOnce(&Order<'_>) -> R) -> R {
    let (layer, mut meter) = (layer(), meter());
    let (along, across) = axes(layer.stitching.grid.angle);
    let frame = Frame { along, across };
    let rings = Rings::new(part, &mut meter).unwrap();
    let found = rows(part, &layer.stitching.grid, &mut meter).unwrap();
    let sections = sections_of(&found, &layer.stitching, frame, &mut meter).unwrap();
    let as_drawn = |span: &Span, forward: bool| if forward { [span.start, span.end] } else { [span.end, span.start] };
    let states = states_of(&sections, &as_drawn, &mut meter).unwrap();
    let n = sections.len();
    let bands = Bands::of((0..n).map(|k| &states[4 * k].rows[..]), frame);
    let last_ok = match end {
        None => vec![true; 4 * n],
        Some(e) => {
            let nearest = states.iter().map(|s| s.last.distance(e)).fold(f64::INFINITY, f64::min);
            states.iter().map(|s| s.last.distance(e) <= nearest + END_TIE).collect()
        }
    };
    let here = start.or(Some(sections[0][0].start));
    let (places, memo) = (RefCell::default(), RefCell::default());
    ask(&Order { states: &states, n, frame, rings: &rings, bands: &bands, here, toward: end.is_some(), last_ok, places, memo })
}

/// What sewing the states `order` costs: the rows already sewn its ways cross past the few, and its length.
fn cost(of: &Order<'_>, order: &[usize]) -> (usize, f64) {
    let mut done = 0_u64;
    let mut sum = (0, of.here.unwrap().distance(of.states[order[0]].first));
    for pair in order.windows(2) {
        done |= 1 << (pair[0] / 4);
        let (over, length, _) = best(&of.between(pair[0], pair[1], &mut meter()).unwrap(), done).unwrap();
        sum = (sum.0 + over, sum.1 + length);
    }
    sum
}

/// Every order of the `n` sections, each from each of its corners.
fn every_order(n: usize) -> Vec<Vec<usize>> {
    let mut all: Vec<Vec<usize>> = vec![Vec::new()];
    for _ in 0..n {
        let longer = |order: &Vec<usize>| {
            let left = (0..4 * n).filter(|t| order.iter().all(|s| s / 4 != t / 4)).collect::<Vec<_>>();
            left.into_iter().map(|t| [&order[..], &[t]].concat()).collect::<Vec<_>>()
        };
        all = all.iter().flat_map(longer).collect();
    }
    all
}

/// Where the cases start and end: no needle, and points round the parts.
const POINTS: [Option<(f64, f64)>; 5] = [None, Some((-1.0, 0.2)), Some((4.0, 3.9)), Some((1.5, -0.5)), Some((0.4, 5.0))];

fn at(place: Option<(f64, f64)>) -> Option<Point> {
    place.map(|(x, y)| p(x, y))
}

#[test]
fn req_fill_tat_025_the_rows_fall_into_sections() {
    let sections = |part: &Polygon, spacing: Option<f64>| {
        let (mut layer, mut meter) = (layer(), meter());
        layer.stitching.grid.end_spacing = spacing;
        let grid = RowGrid { angle: 0.0, spacing: 0.25, end_spacing: None };
        let found = rows(part, &grid, &mut meter).unwrap();
        let (along, across) = axes(0.0);
        sections_of(&found, &layer.stitching, Frame { along, across }, &mut meter).unwrap().iter().map(Vec::len).collect::<Vec<_>>()
    };
    // The H: 2 strokes above the bar, the bar, 2 strokes below; a rectangle is one section; round a hole, the
    // rows part into 2 and meet again.
    let aitch = sections(&aitch(), None);
    assert_eq!(aitch, [6, 6, 5, 6, 6]);
    assert_eq!(sections(&rectangle(4.1), None).len(), 1);
    assert_eq!(sections(&ring_part(), None), [4, 8, 8, 4]);
    // Rows a gap apart start new sections: 1.5 spacings is no gap, and more is one.
    let (along, across) = axes(0.0);
    let row = |y: f64| RowOf { across: y, segments: vec![crate::generators::tatami::rows::Segment { start: p(0.0, y), end: p(2.0, y) }] };
    let count = |ys: &[f64], end_spacing: Option<f64>| {
        let mut layer = layer();
        layer.stitching.grid.end_spacing = end_spacing;
        let found: Vec<RowOf> = ys.iter().map(|&y| row(y)).collect();
        sections_of(&found, &layer.stitching, Frame { along, across }, &mut meter()).unwrap().len()
    };
    assert_eq!([count(&[0.0, 0.25, 0.625], None), count(&[0.0, 0.25, 0.626], None)], [1, 2]);
    assert_eq!(count(&[0.0, 0.25, 0.626], Some(0.5)), 1);
    // Segments that only touch along the rows, on either side, are not one section.
    for (from, to) in [(2.0, 3.0), (-1.0, 0.0)] {
        let mut touching = vec![row(0.0), row(0.25)];
        touching[1].segments[0] = crate::generators::tatami::rows::Segment { start: p(from, 0.25), end: p(to, 0.25) };
        assert_eq!(sections_of(&touching, &layer().stitching, Frame { along, across }, &mut meter()).unwrap().len(), 2);
    }
}

#[test]
fn req_fill_tat_025_a_section_splits_at_the_row_nearest_the_end() {
    let (along, across) = axes(0.0);
    let frame = Frame { along, across };
    let section = |x: f64, n: usize| -> Vec<Span> {
        (0..n)
            .map(|k| {
                let y = 0.25 * k as f64;
                Span { across: frame.v(p(0.0, y)), a: x, b: x + 1.0, start: p(x, y), end: p(x + 1.0, y) }
            })
            .collect()
    };
    let split = |sections: &[Vec<Span>], e: Point| {
        let mut sections = sections.to_vec();
        split_toward(&mut sections, e, frame, &mut meter()).unwrap();
        sections.iter().map(Vec::len).collect::<Vec<_>>()
    };
    // The 5th of 9 rows lies 4 rows from both ends: 2 halves, the first ending on it. One row off either way, or
    // in 8 rows, one end is 3 rows off, and it stays whole.
    assert_eq!(split(&[section(0.0, 9)], p(-1.0, 1.0)), [5, 4]);
    assert_eq!(split(&[section(0.0, 9)], p(-1.0, 0.75)), [9]);
    assert_eq!(split(&[section(0.0, 9)], p(-1.0, 1.25)), [9]);
    assert_eq!(split(&[section(0.0, 8)], p(2.0, 1.0)), [8]);
    // Of 2 sections, the one nearest along the rows, from the left, the right and between them.
    let two = [section(0.0, 9), section(3.0, 9)];
    assert_eq!(split(&two, p(5.0, 1.0)), [9, 5, 4]);
    assert_eq!(split(&two, p(-1.0, 1.0)), [5, 9, 4]);
    assert_eq!(split(&two, p(2.3, 1.0)), [9, 5, 4]);
    assert_eq!(split(&two, p(1.7, 1.0)), [5, 9, 4]);
    // Midway between 2 rows, the first of them.
    assert_eq!(split(&[section(0.0, 10)], p(-1.0, 1.125)), [5, 5]);
}

#[test]
fn req_fill_tat_025_a_section_is_sewn_from_any_corner() {
    let corners = |rows: usize| {
        let span = |k: usize| Span { across: k as f64, a: 0.0, b: 1.0, start: p(0.0, k as f64), end: p(1.0, k as f64) };
        let section: Vec<Span> = (0..rows).map(span).collect();
        // Lengthened by 0.2 at both ends, so that the ends as drawn show beside them.
        let longer = |s: &Span, forward: bool| {
            let ends = [p(-0.2, s.across), p(1.2, s.across)];
            if forward { ends } else { [ends[1], ends[0]] }
        };
        let states = states_of(&[section], &longer, &mut meter()).unwrap();
        states.iter().map(|s| [s.first, s.last, s.first_raw, s.last_raw].map(|q| (q.x(), q.y()))).collect::<Vec<_>>()
    };
    // 3 rows end on the side across from where they start, 2 on the same side.
    let of = |x: f64, y: f64, u: f64, v: f64| {
        let out = |x: f64| if x == 0.0 { -0.2 } else { 1.2 };
        [(out(x), y), (out(u), v), (x, y), (u, v)]
    };
    assert_eq!(corners(3), [of(0.0, 0.0, 1.0, 2.0), of(1.0, 0.0, 0.0, 2.0), of(0.0, 2.0, 1.0, 0.0), of(1.0, 2.0, 0.0, 0.0)]);
    assert_eq!(corners(2), [of(0.0, 0.0, 0.0, 1.0), of(1.0, 0.0, 1.0, 1.0), of(0.0, 1.0, 0.0, 0.0), of(1.0, 1.0, 1.0, 0.0)]);
}

#[test]
fn req_fill_tat_025_the_best_way_crosses_the_fewest_rows_sewn_past_4() {
    let way = |length: f64, crossed: [usize; 2]| -> Found { (Vec::new(), length, crossed.to_vec()) };
    // Up to 4 rows of the sections sewn count as none, and the shorter way is best; 5 count.
    assert_eq!(best(&[way(2.0, [1, 0]), way(1.0, [4, 0])], 0b01), Some((0, 1.0, 1)));
    assert_eq!(best(&[way(2.0, [1, 0]), way(1.0, [5, 0])], 0b01), Some((0, 2.0, 0)));
    assert_eq!(best(&[way(1.0, [5, 9])], 0b01), Some((5, 1.0, 0)));
    // The sections still to sew don't count, and those sewn add up.
    assert_eq!(best(&[way(1.0, [2, 3])], 0b10), Some((0, 1.0, 0)));
    assert_eq!(best(&[way(1.0, [2, 3])], 0b11), Some((5, 1.0, 0)));
    assert_eq!(best(&[], 0), None);
    // A cost is less by fewer rows seen, then by length, and not when both are the same.
    let less = order::less;
    assert!(less((0, 9.0), (5, 1.0)) && less((5, 1.0), (5, 2.0)));
    assert!(!less((5, 1.0), (0, 9.0)) && !less((5, 2.0), (5, 1.0)) && !less((5, 1.0), (5, 1.0)));
}

#[test]
fn req_fill_tat_025_the_ways_back_are_the_ways_there_reversed() {
    // From the end of a state of one section to the start of one of another, and back between the same 2 corners:
    // asked for after the way there, each way back has its points the other way round, its length and its rows.
    ordered(&ring_part(), (None, None), |order| {
        let places = |s: usize, t: usize| (key(order.states[s].last_raw), key(order.states[t].first_raw));
        let (s, t) = (0, 9);
        let (from, to) = places(s, t);
        let state = |section: usize, first: bool, at: (u64, u64)| {
            let raw = |k: &usize| if first { order.states[*k].first_raw } else { order.states[*k].last_raw };
            (4 * section..4 * section + 4).find(|k| key(raw(k)) == at).unwrap()
        };
        let (back_from, back_to) = (state(t / 4, false, to), state(s / 4, true, from));
        let there = order.between(s, t, &mut meter()).unwrap();
        let asked = order.memo.borrow().len();
        let mut free = Budget { max_work: 0, ..Budget::DEFAULT }.meter();
        let back = order.between(back_from, back_to, &mut free).unwrap();
        assert_eq!((there.len(), back.len(), order.memo.borrow().len()), (3, 3, asked + 1));
        for ((way, length, rows), (reversed, same_length, same_rows)) in there.iter().zip(&back) {
            assert!(way.len() >= 2 && way.first() != way.last());
            assert_eq!(way.iter().rev().collect::<Vec<_>>(), reversed.iter().collect::<Vec<_>>());
            assert_eq!((length, rows), (same_length, same_rows));
        }
    });
}

#[test]
fn req_fill_tat_025_the_next_section_is_the_nearest_whose_way_in_is_hidden() {
    // Against the rule as it reads, every state's way in found: fewest rows sewn past 4, then nearest.
    for part in [aitch(), you(), ring_part()] {
        for start in POINTS {
            for end in POINTS {
                ordered(&part, (at(start), at(end)), |order| {
                    let (mut here, mut done, mut sewn) = (order.here.unwrap(), 0_u64, Vec::new());
                    let finals = |t: usize| (0..4).any(|c| order.last_ok[t / 4 * 4 + c]);
                    while sewn.len() < order.n {
                        let left: Vec<usize> = (0..4 * order.n).filter(|t| done >> (t / 4) & 1 == 0).collect();
                        let allowed: Vec<usize> = if end.is_none() {
                            left
                        } else if left.iter().any(|&t| !finals(t)) {
                            left.iter().copied().filter(|&t| !finals(t)).collect()
                        } else if left.len() == 4 {
                            left.iter().copied().filter(|&t| order.last_ok[t]).collect()
                        } else {
                            left
                        };
                        let key = |t: usize| {
                            let over = sewn.last().map_or(0, |&s| best(&order.between(s, t, &mut meter()).unwrap(), done).unwrap().0);
                            (over, here.distance(order.states[t].first))
                        };
                        let next = order.next(Some(here), &sewn, done, &mut meter()).unwrap().unwrap();
                        assert!(allowed.contains(&next), "{start:?} {end:?} {sewn:?} {next}");
                        let least = allowed.iter().map(|&t| key(t)).reduce(|a, b| if b.0 < a.0 || (b.0 == a.0 && b.1 < a.1) { b } else { a });
                        assert_eq!(Some(key(next)), least, "{start:?} {end:?} {sewn:?} {next}");
                        done |= 1 << (next / 4);
                        here = order.states[next].last;
                        sewn.push(next);
                    }
                    let (greedy, seen) = order.greedy(&mut meter()).unwrap();
                    assert_eq!((greedy, seen), (sewn.clone(), cost(order, &sewn).0));
                });
            }
        }
    }
}

#[test]
fn req_fill_tat_025_every_order_is_tried_and_the_best_kept() {
    // Against every order of the sections, one by one: the U's 3 and the ring's 4.
    for part in [you(), ring_part()] {
        for start in [POINTS[1], POINTS[2]] {
            for end in [None, POINTS[2], POINTS[3]] {
                ordered(&part, (at(start), at(end)), |order| {
                    let kept = order.every(&mut meter()).unwrap().unwrap();
                    assert!(order.last_ok[*kept.last().unwrap()]);
                    let ends_there = |o: &Vec<usize>| order.last_ok[*o.last().unwrap()];
                    let least = every_order(order.n)
                        .iter()
                        .filter(|o| ends_there(o))
                        .map(|o| cost(order, o))
                        .reduce(|a, b| if b.0 < a.0 || (b.0 == a.0 && b.1 < a.1) { b } else { a });
                    let (least, mine) = (least.unwrap(), cost(order, &kept));
                    assert!(mine.0 == least.0 && (mine.1 - least.1).abs() < 1e-9, "{start:?} {end:?} {mine:?} {least:?}");
                });
            }
        }
    }
}

#[test]
fn req_fill_tat_025_every_order_is_tried_only_where_the_nearest_next_one_falls_short() {
    let (mut kept, mut tried) = (0, 0);
    for part in [aitch(), you(), ring_part()] {
        for start in POINTS {
            for end in POINTS {
                ordered(&part, (at(start), at(end)), |order| {
                    let (greedy, seen) = order.greedy(&mut meter()).unwrap();
                    let short = seen > 0 || !order.last_ok[*greedy.last().unwrap()];
                    let expected = if short { order.every(&mut meter()).unwrap().unwrap() } else { greedy };
                    assert_eq!(order.chosen(&mut meter()).unwrap(), expected, "{start:?} {end:?}");
                    (kept, tried) = (kept + usize::from(!short), tried + usize::from(short));
                });
            }
        }
    }
    assert!(kept > 0 && tried > 0, "{kept} {tried}");
    // More sections than 7 keep the nearest-next order: a comb of 7 teeth and its bar are 8, one of 6 are 7.
    let comb = |teeth: usize| {
        let mut ring = vec![(0.0, 2.9), (2.0 * teeth as f64, 2.9)];
        for k in (0..teeth).rev() {
            let x = 2.0 * k as f64;
            ring.extend([(x + 2.0, 1.9), (x + 1.0, 1.9), (x + 1.0, -0.1), (x, -0.1)]);
        }
        part(&ring)
    };
    let far = Some(p(5.5, 9.0));
    ordered(&comb(6), (None, far), |order| {
        assert_eq!(order.n, 7);
        let greedy = order.greedy(&mut meter()).unwrap().0;
        let every = order.every(&mut meter()).unwrap().unwrap();
        let chosen = order.chosen(&mut meter()).unwrap();
        assert!(chosen == greedy || chosen == every);
    });
    ordered(&comb(7), (None, far), |order| {
        assert_eq!(order.n, 8);
        assert_eq!(order.chosen(&mut meter()).unwrap(), order.greedy(&mut meter()).unwrap().0);
    });
}

/// The rows of `part` whose middle lies where `sewn` says, as sewn rows.
fn sewn_rows(part: &Polygon, sewn: impl Fn(f64, f64) -> bool) -> Vec<(Span, [Point; 2])> {
    let (along, across) = axes(0.0);
    let frame = Frame { along, across };
    let found = rows(part, &layer().stitching.grid, &mut meter()).unwrap();
    let segments = found.iter().flat_map(|row| row.segments.iter().map(|s| (row.across, s.start, s.end)));
    segments
        .filter(|(_, s, e)| sewn(0.5 * (s.x() + e.x()), s.y()))
        .map(|(v, s, e)| (Span { across: v, a: frame.u(s).min(frame.u(e)), b: frame.u(s).max(frame.u(e)), start: s, end: e }, [s, e]))
        .collect()
}

#[test]
fn req_fill_tat_025_the_way_under_the_rows_to_sew_keeps_off_those_sewn() {
    // Round the hole of a frame 6 by 4 mm, from its left side to its right: with the rows on one side of the hole
    // sewn it goes by the other.
    let part = ring_part();
    let rings = Rings::new(&part, &mut meter()).unwrap();
    let (along, across) = axes(0.0);
    let frame = Frame { along, across };
    let mut grid = Grid::new(&part, &frame, 0.25);
    let (from, to) = (p(0.0, 1.9), p(6.0, 1.9));
    let mut work = Vec::new();
    for (below, sewn) in [(true, sewn_rows(&part, |_, y| y < 0.9)), (false, sewn_rows(&part, |_, y| y > 2.9))] {
        assert!(!sewn.is_empty());
        let mut spent = meter();
        let way = grid.under(from, to, &sewn, &rings, &mut spent).unwrap().unwrap();
        work.push(Budget::DEFAULT.max_work - spent.work_left());
        assert_eq!((way.first(), way.last()), (Some(&from), Some(&to)));
        assert_eq!(grid::crossings(&way, &sewn, frame, &mut meter()).unwrap(), 0);
        let middle = way.windows(2).find(|w| w[0].x() <= 3.0 && w[1].x() >= 3.0).unwrap();
        assert_eq!(middle.iter().all(|q| q.y() > 1.9), below, "{way:?}");
        // Straightened: about as long as the way round the hole's 2 corners, in a few stitches, all inside.
        let length: f64 = way.windows(2).map(|w| w[0].distance(w[1])).sum();
        assert!((6.6..7.0).contains(&length) && way.len() <= 8, "{length} {way:?}");
        for w in way.windows(2) {
            for k in 1..20 {
                let q = w[0].lerp(w[1], f64::from(k) / 20.0);
                assert!(rings.covers(q, &mut meter()).unwrap() || rings.locate(q, |_| true, &mut meter()).unwrap().is_some(), "{q:?}");
            }
        }
    }
    // The work it costs, as recorded when M13.104 was proved: the first way finds the cells in the part too.
    assert_eq!(work, [45138, 20921]);
    // With the rows sewn on both sides of the hole it crosses as few of them as it can, the 2 corners' side.
    let all = sewn_rows(&part, |_, _| true);
    let way = grid.under(from, to, &all, &rings, &mut meter()).unwrap().unwrap();
    assert!(grid::crossings(&way, &all, frame, &mut meter()).unwrap() >= 8, "{way:?}");
    // From a point far off the part there is no way, nor across a neck too thin for a cell.
    assert!(grid.under(p(50.0, 50.0), to, &all, &rings, &mut meter()).unwrap().is_none());
    // An end up to 3 cells off the part goes in at the cell nearest it.
    let off = grid.under(p(-0.09, 2.03), p(6.09, 1.81), &[], &rings, &mut meter()).unwrap().unwrap();
    assert_eq!((off[0], off[off.len() - 1]), (p(-0.09, 2.03), p(6.09, 1.81)));
    let neck = self::part(&[
        (0.0, 0.0),
        (0.0, 2.0),
        (2.0, 2.0),
        (2.0, 1.003),
        (4.0, 1.003),
        (4.0, 2.0),
        (6.0, 2.0),
        (6.0, 0.0),
        (4.0, 0.0),
        (4.0, 1.0),
        (2.0, 1.0),
        (2.0, 0.0),
    ]);
    let rings = Rings::new(&neck, &mut meter()).unwrap();
    assert!(Grid::new(&neck, &frame, 0.25).under(p(0.0, 1.0), p(6.0, 1.0), &[], &rings, &mut meter()).unwrap().is_none());
}

#[test]
fn req_fill_tat_025_the_join_of_2_rows_stays_in_the_piece() {
    let (along, across) = axes(0.0);
    let frame = Frame { along, across };
    let span = |a: f64, b: f64, y: f64| Span { across: frame.v(p(0.0, y)), a, b, start: p(a, y), end: p(b, y) };
    // Up a rectangle's side the join is straight.
    let rings_of = rectangle(4.0);
    let rings = Rings::new(&rings_of, &mut meter()).unwrap();
    let (prev, next) = (span(0.0, 10.0, 1.0), span(0.0, 10.0, 1.25));
    let straight = joined(&prev, p(10.2, 1.0), &next, p(10.2, 1.25), &rings, frame, &mut meter()).unwrap();
    assert_eq!(straight, [p(10.2, 1.0), p(10.2, 1.25)]);
    // A step in the outline: the next row ends 6 mm short, so the needle goes back along the row to over the
    // next, across, and along it to its start.
    let step = part(&[(0.0, 0.0), (0.0, 4.0), (4.0, 4.0), (4.0, 1.1), (10.0, 1.1), (10.0, 0.0)]);
    let rings = Rings::new(&step, &mut meter()).unwrap();
    let next = span(0.0, 4.0, 2.0);
    let round = joined(&prev, p(10.2, 1.0), &next, p(4.2, 2.0), &rings, frame, &mut meter()).unwrap();
    assert_eq!(round, [p(10.2, 1.0), p(4.0, 1.0), p(4.0, 2.0), p(4.2, 2.0)]);
    // Up both sides of a strip 0.08 mm wide, away from the origin, the join is straight: whether it stays inside is
    // looked at from just inside each side, a quarter of so short a row in.
    let strip = part(&[(5.0, 0.0), (5.0, 4.0), (5.08, 4.0), (5.08, 0.0)]);
    let rings = Rings::new(&strip, &mut meter()).unwrap();
    let (prev, next) = (span(5.0, 5.08, 1.0), span(5.0, 5.08, 1.25));
    for x in [4.8, 5.28] {
        let way = joined(&prev, p(x, 1.0), &next, p(x, 1.25), &rings, frame, &mut meter()).unwrap();
        assert_eq!(way, [p(x, 1.0), p(x, 1.25)]);
    }
}

#[test]
fn req_fill_tat_025_the_rows_frame_turns_with_them() {
    for angle in [0.0, 30.0, 90.0, 137.0] {
        let (along, across) = axes(angle);
        let frame = Frame { along, across };
        let q = frame.point(1.25, -0.5).unwrap();
        assert!((frame.u(q) - 1.25).abs() < 1e-12 && (frame.v(q) + 0.5).abs() < 1e-12, "{angle}");
    }
}

#[test]
fn req_fill_tat_025_a_part_of_more_than_64_sections_or_none_is_left_to_the_route() {
    // Teeth 0.5 mm apart above a bar: with 63 teeth, 64 sections. Toward the foot of a long tooth, whose rows then
    // split in 2, 62 teeth make 64 and 63 make one too many.
    let comb = |teeth: usize| {
        let mut ring = vec![(0.0, 0.4), (0.5 * teeth as f64, 0.4)];
        for k in (0..teeth).rev() {
            let (x, top) = (0.5 * k as f64, if k == 0 { -3.1 } else { -0.6 });
            ring.extend([(x + 0.5, -0.1), (x + 0.25, -0.1), (x + 0.25, top), (x, top)]);
        }
        part(&ring)
    };
    let sews = |part: &Polygon, end: Option<Point>| {
        let rings = Rings::new(part, &mut meter()).unwrap();
        sewn(part, &rings, &layer(), (None, end), &mut SplitMix64::new(1), &mut meter()).unwrap().is_some()
    };
    assert_eq!([63, 64].map(|teeth| sews(&comb(teeth), None)), [true, false]);
    let toward = Some(p(-0.5, -1.5));
    assert_eq!([62, 63].map(|teeth| sews(&comb(teeth), toward)), [true, false]);
    // A part between 2 rows has none.
    assert!(!sews(&part(&[(0.0, 0.05), (0.0, 0.2), (3.0, 0.2), (3.0, 0.05)]), None));
}

/// The stitches of `run` after its needle point `from` and up to `to`.
fn between(run: &[Point], from: Point, to: Point) -> Vec<Point> {
    let start = run.iter().position(|q| q.distance(from) < 1e-9).unwrap();
    let end = start + run[start..].iter().position(|q| q.distance(to) < 1e-9).unwrap();
    run[start..=end].to_vec()
}

#[test]
fn req_fill_tat_025_the_needle_goes_under_the_rows_still_to_sew() {
    // A frame 6 by 6 mm round a hole, 8 rows above it and 8 below. The rows above are sewn, then the left side
    // from its outer edge, and the needle goes from there to the right side's inner edge. Straight and kept inside
    // it follows the hole over the rows above it, sewn; under the rows below it crosses none sewn.
    let hole = vec![p(1.5, 1.9), p(4.5, 1.9), p(4.5, 3.9), p(1.5, 3.9), p(1.5, 1.9)];
    let part = Polygon { holes: vec![hole], ..part(&[(0.0, -0.1), (0.0, 5.9), (6.0, 5.9), (6.0, -0.1)]) };
    let (mut under, mut fewer, mut long) = (0, 0, 0.0);
    ordered(&part, (None, None), |order| {
        assert_eq!(order.states.iter().step_by(4).map(|s| s.rows.len()).collect::<Vec<_>>(), [8, 8, 8, 8]);
        let layer = layer();
        for corners in 0..64 {
            let chosen = [corners / 16, 4 + corners / 4 % 4, 8 + corners % 4, 12];
            let mut grid = Grid::new(&part, &order.frame, 0.25);
            let (runs, rows) = sew_in(order, &chosen, None, (&layer, &mut grid), &mut SplitMix64::new(1), &mut meter()).unwrap();
            assert_eq!((runs.len(), rows.len()), (1, 32));
            long += runs[0].windows(2).map(|w| w[0].distance(w[1])).sum::<f64>();
            // Each row lies in the run where it says, from one end of its segment to the other.
            let segments = chosen.iter().flat_map(|&s| &order.states[s].rows);
            for (row, (_, [from, to])) in rows.iter().zip(segments) {
                assert_eq!((runs[0][row.first], runs[0][row.last]), (*from, *to));
            }
            // From the left side to the right it crosses no more rows sewn, those above and the left side's, than
            // the straight way or a way round the edge would.
            let (left, right) = (&order.states[chosen[1]], &order.states[chosen[2]]);
            let way = between(&runs[0], left.last, right.first);
            let sewn: Vec<_> = [&order.states[0].rows[..], &left.rows[..]].concat();
            let crossed = grid::crossings(&way, &sewn, order.frame, &mut meter()).unwrap();
            let past_few = if crossed > FEW_ROWS { crossed } else { 0 };
            let (round, ..) = best(&order.between(chosen[1], chosen[2], &mut meter()).unwrap(), 0b11).unwrap();
            assert!(past_few <= round, "{corners} {crossed} {round} {way:?}");
            (under, fewer) = (under + usize::from(round > 0), fewer + usize::from(past_few < round));
        }
    });
    // How many of the 64 look under the rows still to sew, how many cross fewer there, and the 64 runs' length as
    // recorded when M13.104 was proved.
    assert_eq!((under, fewer, (long * 10.0).round() / 10.0), (8, 4, 9145.2));
}

#[test]
fn req_fill_tat_025_the_parts_sew_as_recorded() {
    // The run of each part as sewn when M13.104 was proved: its needle points, its length to a micrometre, its
    // rows and the work it costs. A change here is a change of what sections sew or cost: record it again, with the
    // cause.
    let sew = |part: &Polygon, start: Option<(f64, f64)>, end: Option<(f64, f64)>| {
        let rings = Rings::new(part, &mut meter()).unwrap();
        let mut spent = meter();
        let (runs, rows) = sewn(part, &rings, &layer(), (at(start), at(end)), &mut SplitMix64::new(1), &mut spent).unwrap().unwrap();
        assert_eq!(runs.len(), 1);
        for row in &rows {
            assert!((runs[0][row.first].y() - runs[0][row.last].y()).abs() < 1e-9, "{row:?}");
        }
        let length: f64 = runs[0].windows(2).map(|w| w[0].distance(w[1])).sum();
        (runs[0].len(), (length * 1e3).round() / 1e3, rows.len(), Budget::DEFAULT.max_work - spent.work_left())
    };
    let got: Vec<_> = [aitch(), you(), ring_part()]
        .iter()
        .flat_map(|part| [sew(part, None, None), sew(part, POINTS[1], POINTS[2]), sew(part, POINTS[2], POINTS[1]), sew(part, POINTS[3], POINTS[3])])
        .collect();
    assert_eq!(got, RECORDED);
}

/// [`req_fill_tat_025_the_parts_sew_as_recorded`]'s runs: the H, the U and the ring, each from no needle and from 3.
#[rustfmt::skip]
const RECORDED: [(usize, f64, usize, u64); 12] = [
    (73, 51.018, 29, 46221), (75, 53.06, 29, 65860), (75, 53.046, 29, 65845), (74, 52.592, 29, 46270),
    (50, 34.736, 20, 1238), (52, 36.885, 20, 20023), (51, 36.508, 20, 9978), (50, 35.517, 20, 9972),
    (81, 82.11, 24, 1457), (84, 84.16, 24, 1508), (84, 85.584, 24, 26492), (86, 87.852, 24, 27801),
];

#[test]
fn req_fill_tat_025_no_grid_point_beside_a_row_s_end_is_taken_for_a_turn() {
    // A row sewn to the left, from 1.35 to its end at -0.01, with a grid point 0.01 inside the end, and the next
    // row starting 0.25 mm up and 0.05 to the right of it: the needle goes back from the end, so the turn rule
    // takes the grid point and the end for a turn and pushes the end out along the row (seen in a letter `s`,
    // where it lay 0.1 mm farther outside the letter than the route's farthest point).
    let row = vec![p(1.35, -1.0), p(0.0, -1.0), p(-0.01, -1.0)];
    let next = [p(0.045, -0.75), p(1.0, -0.75)];
    let end = |row: Vec<Point>| {
        let run: Vec<Point> = row.into_iter().chain(next).collect();
        let turned = turned(vec![run], 0.3, &mut meter()).unwrap();
        turned[0].iter().map(|q| q.x()).fold(f64::INFINITY, f64::min)
    };
    let pushed = end(row.clone());
    assert!(pushed < -0.1, "{pushed}");
    // Without the grid point the end stays within 0.01 mm of where the row ends.
    let cleared = clear_of_turns(row, p(-0.01, -1.0), 0.3);
    assert_eq!(cleared, [p(1.35, -1.0), p(-0.01, -1.0)]);
    assert!(end(cleared) > -0.02);
}

/// A section of one row, sewn from `from` to `to`.
fn one_row(from: Point, to: Point) -> Sewn {
    let span = Span { across: 0.0, a: 0.0, b: 1.0, start: from, end: to };
    Sewn { rows: vec![(span, [from, to])], first: from, last: to, first_raw: from, last_raw: to }
}

#[test]
fn req_fill_tat_025_a_step_between_rows_sewn_opposite_ways_is_a_turn() {
    // Rows along the line of text, upright and slanted, off the origin: 2 sewn the same way, and the second back.
    for (dx, dy) in [(1.0, 0.0), (0.0, 1.0), (1.0, 2.0), (-1.0, 2.0)] {
        let before = one_row(p(3.0, 2.0), p(3.0 + dx, 2.0 + dy));
        let (near, far) = (p(3.5, 2.5), p(3.5 + dx, 2.5 + dy));
        assert!(!turns(&before, &one_row(near, far)), "({dx}, {dy})");
        assert!(turns(&before, &one_row(far, near)), "({dx}, {dy})");
    }
    // A row of no length runs no way, so the step to it is no turn.
    assert!(!turns(&one_row(p(3.0, 2.0), p(4.0, 2.0)), &one_row(p(3.0, 2.5), p(3.0, 2.5))));
}

/// The run of `part` sewn in sections from `start` to near `end`, its turns kept.
fn run_of(part: &Polygon, start: Option<Point>, end: Option<Point>) -> Vec<Point> {
    run_pulled(part, (start, end), 0.0)
}

/// [`run_of`] from the first place to the second, each row `pull` mm longer at both ends, as a letter's are.
fn run_pulled(part: &Polygon, (start, end): (Option<Point>, Option<Point>), pull: f64) -> Vec<Point> {
    let layer = Layer { pull: Pull { mm: [pull; 2], ..Pull::default() }, ..layer() };
    let mut meter = meter();
    let rings = Rings::new(part, &mut meter).unwrap();
    let (runs, _) = sewn(part, &rings, &layer, (start, end), &mut stitchcraft_core::rng::SplitMix64::new(1), &mut meter).unwrap().unwrap();
    turned(runs, layer.travel.min_stitch, &mut meter).unwrap().remove(0)
}

#[test]
fn req_fill_tat_025_the_rows_of_a_straight_stem_end_along_its_edge() {
    // A stem from 0.6 to 2.06: on every fourth row a grid point lies at 2, 0.06 short of the stem's edge. Those rows
    // were sewn to the grid point and joined from the edge, and that short stitch was taken for a turn and pushed
    // 0.12 mm past the edge, so the edge sewed notched.
    let run = run_of(&part(&[(0.6, -0.1), (0.6, 4.1), (2.06, 4.1), (2.06, -0.1)]), None, None);
    let reach = |sign: f64| run.iter().map(|q| sign * q.x()).fold(f64::NEG_INFINITY, f64::max);
    assert!((reach(1.0) - 2.06).abs() < 1e-9 && (reach(-1.0) + 0.6).abs() < 1e-9, "{} {}", reach(1.0), -reach(-1.0));
    // 17 rows, each ending at the edge.
    assert_eq!(run.iter().filter(|q| (q.x() - 2.06).abs() < 1e-9).count(), 17);
}

/// `run` as thinning leaves it: without each point nearer the one kept before it than the shortest stitch.
fn thinned(run: &[Point]) -> Vec<Point> {
    let mut kept: Vec<Point> = Vec::new();
    for &q in run {
        if kept.last().is_none_or(|last| last.distance(q) >= layer().travel.min_stitch - 1e-9) {
            kept.push(q);
        }
    }
    kept
}

#[test]
fn req_fill_tat_025_every_row_keeps_both_its_ends_when_the_run_is_thinned() {
    // Where a section ended within the shortest stitch of where the next one started, both running the same way,
    // thinning left out the next one's first point: its first row sewed slanted from the row before, and a slit of
    // cloth showed under it. The 2 arches of an `m` do so over a narrow notch between them.
    let arches = |notch: f64| {
        let (left, right) = (3.2 - notch, 3.2 + notch);
        part(&[
            (0.0, -0.1),
            (0.0, 3.1),
            (left, 3.1),
            (3.2, 2.6),
            (right, 3.1),
            (6.0, 3.1),
            (6.0, -0.1),
            (4.6, -0.1),
            (4.6, 2.1),
            (1.4, 2.1),
            (1.4, -0.1),
        ])
    };
    let parts = [aitch(), you(), ring_part(), arches(0.05), arches(0.1), arches(0.15), arches(0.2)];
    let places = [None, Some(p(-1.0, 0.2)), Some(p(7.0, 0.2)), Some(p(7.0, 3.0)), Some(p(5.0, 4.0)), Some(p(1.5, 4.0)), Some(p(3.2, 4.0))];
    let mut lost = Vec::new();
    for (k, part) in parts.iter().enumerate() {
        let ends: Vec<Point> = rows(part, &layer().stitching.grid, &mut meter())
            .unwrap()
            .iter()
            .flat_map(|row| row.segments.iter().flat_map(|s| [p(s.start.x() - 0.2, s.start.y()), p(s.end.x() + 0.2, s.end.y())]))
            .collect();
        for (start, end) in places.iter().flat_map(|&start| places.iter().map(move |&end| (start, end))) {
            let run = thinned(&run_pulled(part, (start, end), 0.2));
            // Each end moves by half the shortest stitch at the most.
            let missed = ends.iter().filter(|e| run.iter().all(|q| q.distance(**e) > 0.151)).count();
            if missed > 0 {
                lost.push((k, start.map(|at| (at.x(), at.y())), end.map(|at| (at.x(), at.y())), missed));
            }
        }
    }
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn req_fill_tat_025_the_run_comes_in_at_the_place_nearest_the_needle() {
    let square = part(&[(0.0, -0.1), (0.0, 3.9), (6.0, 3.9), (6.0, -0.1)]);
    let first = |needle: Option<Point>| run_of(&square, needle, None)[0];
    // From above the middle of the top it comes in there, and goes to its first row's corner under the rows.
    assert_eq!(first(Some(p(3.0, 5.0))), p(3.0, 3.9));
    // No farther than a sewn move from a corner it starts at the corner, as it does without a needle.
    assert_eq!(first(Some(p(-0.5, 3.6))), p(0.0, 3.75));
    assert_eq!(first(None), p(0.0, 0.0));
    // Exactly a sewn move away it still starts at the corner, and a hundredth of a millimetre farther it comes in there.
    ordered(&square, (None, None), |order| {
        let from = |entry: Point| {
            let mut grid = Grid::new(&square, &order.frame, 0.25);
            sew_in(order, &[0], Some(entry), (&layer(), &mut grid), &mut SplitMix64::new(1), &mut meter()).unwrap().0[0][0]
        };
        assert_eq!(order.states[0].first, p(0.0, 0.0));
        assert_eq!((from(p(SEWN_ANYWHERE, 0.0)), from(p(SEWN_ANYWHERE + 0.01, 0.0))), (p(0.0, 0.0), p(SEWN_ANYWHERE + 0.01, 0.0)));
    });
}

#[test]
fn req_fill_tat_025_a_row_keeps_its_ends_and_the_points_a_shortest_stitch_from_them() {
    let row = vec![p(0.0, 0.0), p(0.24, 0.0), p(0.25, 0.0), p(1.0, 0.0), p(1.75, 0.0), p(1.76, 0.0), p(2.0, 0.0)];
    // 0.25 from the start stays, 0.24 goes; 0.25 from the end stays, 0.24 goes.
    assert_eq!(clear_of_turns(row, p(2.0, 0.0), 0.25), [p(0.0, 0.0), p(0.25, 0.0), p(1.0, 0.0), p(1.75, 0.0), p(2.0, 0.0)]);
    // A row whose points stop at a grid point just short of its end ends at its end.
    let short = vec![p(0.0, 0.0), p(1.0, 0.0), p(1.93, 0.0)];
    assert_eq!(clear_of_turns(short, p(2.0, 0.0), 0.3), [p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0)]);
    // A row of 2 points, or 1, is as it is.
    assert_eq!(clear_of_turns(vec![p(0.0, 0.0), p(0.1, 0.0)], p(0.1, 0.0), 0.3), [p(0.0, 0.0), p(0.1, 0.0)]);
    assert_eq!(clear_of_turns(vec![p(0.0, 0.0)], p(0.0, 0.0), 0.3), [p(0.0, 0.0)]);
    assert!(clear_of_turns(Vec::new(), p(0.0, 0.0), 0.3).is_empty());
}

#[test]
fn req_fill_tat_025_rows_crossed_are_counted_by_band_as_row_by_row() {
    // Rows of 3 sections at angles, crossed by ways of many stitches: the count by band, which looks only at the
    // rows where each stitch lies across, is the count row by row (`grid::crossings`), section by section.
    let mut rng = stitchcraft_core::rng::SplitMix64::new(7);
    for angle in [0.0, 30.0, 90.0, 137.0] {
        let (along, across) = crate::generators::tatami::rows::axes(angle);
        let frame = Frame { along, across };
        let mut sections: Vec<Vec<(Span, [Point; 2])>> = vec![Vec::new(); 3];
        for (k, section) in sections.iter_mut().enumerate() {
            for r in 0..12 {
                let v = 0.25 * r as f64 + 0.1 * k as f64;
                let (a, b) = (rng.next_f64() + 2.5 * k as f64, rng.next_f64() + 2.5 * k as f64 + 1.0);
                let (s, e) = (frame.point(a, v).unwrap(), frame.point(b, v).unwrap());
                section.push((Span { across: v, a, b, start: s, end: e }, [s, e]));
            }
        }
        let bands = Bands::of(sections.iter().map(Vec::as_slice), frame);
        for _ in 0..40 {
            let way: Vec<Point> = (0..6).map(|_| frame.point(rng.next_f64() * 9.0 - 1.0, rng.next_f64() * 3.6 - 0.3).unwrap()).collect();
            let by_band = bands.crossings(&way, 3, frame, &mut meter()).unwrap();
            let by_row: Vec<usize> = sections.iter().map(|rows| grid::crossings(&way, rows, frame, &mut meter()).unwrap()).collect();
            assert_eq!(by_band, by_row, "{angle}");
        }
        // A stitch ending exactly on a row's line crosses it once, from either side, between the row's ends, at
        // both of them, and not beyond.
        let (row, _) = sections[0][3];
        let middle = 0.5 * (row.a + row.b);
        for (u, on_it) in [(row.a, 1), (middle, 1), (row.b, 1), (row.a - 0.001, 0), (row.b + 0.001, 0)] {
            let place = |v: f64| frame.point(u, v).unwrap();
            let one = [(row, sections[0][3].1)];
            let alone = Bands::of(std::iter::once(&one[..]), frame);
            for stair in [
                [place(row.across - 0.1), place(row.across), place(row.across + 0.1)],
                [place(row.across + 0.1), place(row.across), place(row.across - 0.1)],
            ] {
                assert_eq!(alone.crossings(&stair, 1, frame, &mut meter()).unwrap(), [on_it], "{angle} {u}");
                assert_eq!(grid::crossings(&stair, &one, frame, &mut meter()).unwrap(), on_it, "{angle} {u}");
            }
        }
    }
}

#[test]
fn req_fill_tat_025_the_sections_sewn_are_bits() {
    assert_eq!([with(0, 0), with(0, 5), with(0b101, 1), with(0b111, 1), with(0, 63)], [1, 32, 0b111, 0b111, 1 << 63]);
    assert_eq!([0, 1, 2, 3].map(|k| has(0b1010, k)), [false, true, false, true]);
}

/// The grid of [`ring_part`], for rows 0.25 mm apart, its part and which of its cells lie in the part.
fn ring_grid(ask: impl FnOnce(&Grid, &Rings<'_>, &[bool])) {
    let part = ring_part();
    let rings = Rings::new(&part, &mut meter()).unwrap();
    let (along, across) = axes(0.0);
    let grid = Grid::new(&part, &Frame { along, across }, 0.25);
    let inside = grid.covered(&rings, &mut meter()).unwrap();
    ask(&grid, &rings, &inside);
}

#[test]
fn req_fill_tat_025_the_grid_s_cells_cover_the_part() {
    ring_grid(|grid, rings, inside| {
        // Cells of 0.1 mm over 6 by 4 mm and a cell or 2 more all round.
        assert_eq!((grid.cell, grid.count()), (0.1, 63 * 43));
        // A place lies in its cell: within half a cell of the cell's middle, for each cell's middle and corners.
        for c in 0..grid.count() {
            let (u, v) = grid.centre(c);
            for (du, dv) in [(0.0, 0.0), (-0.049, -0.049), (0.049, 0.049), (-0.049, 0.049)] {
                assert_eq!(grid.at(u + du, v + dv), Some(c));
            }
        }
        // Past any of the grid's 4 sides there is none.
        let ((u0, v0), (u1, v1)) = (grid.centre(0), grid.centre(grid.count() - 1));
        for (u, v) in [(u0 - 0.06, v0), (u0, v0 - 0.06), (u1 + 0.06, v1), (u1, v1 + 0.06)] {
            assert_eq!(grid.at(u, v), None, "{u} {v}");
        }
        // The part's box lies a cell inside the grid's.
        let (along, across) = axes(0.0);
        let frame = Frame { along, across };
        for corner in [p(0.0, -0.1), p(0.0, 3.9), p(6.0, -0.1), p(6.0, 3.9)] {
            let (u, v) = (frame.u(corner), frame.v(corner));
            assert!(grid.at(u - 0.09, v - 0.09).is_some() && grid.at(u + 0.09, v + 0.09).is_some(), "{corner:?}");
        }
        // The cells round one, 9 in the middle and 4 in a corner, in the order of their numbers.
        assert_eq!(grid.round(0, 1).collect::<Vec<_>>(), [0, 1, 63, 64]);
        assert_eq!(grid.round(grid.count() - 1, 1).count(), 4);
        assert_eq!(grid.round(2 * 63 + 5, 1).collect::<Vec<_>>(), [67, 68, 69, 130, 131, 132, 193, 194, 195]);
        // The cells in the part are those whose middle it covers: 6 by 4 less 3 by 2 mm.
        let area = inside.iter().filter(|&&within| within).count();
        assert!((1780..=1820).contains(&area), "{area}");
        assert!(rings.covers(p(0.5, 0.5), &mut meter()).unwrap());
    });
    // An end on the outline or just past it goes in at the nearest cell in the part, of those at most 3 off.
    ring_grid(|grid, _, inside| {
        let (along, across) = axes(0.0);
        let frame = Frame { along, across };
        for at in [p(-0.09, 2.03), p(-0.08, -0.17), p(6.07, 3.98), p(2.93, 0.97), p(1.43, 2.97), p(3.0, 1.2), p(3.0, 1.4), p(0.52, 0.52)] {
            let (u, v) = (frame.u(at), frame.v(at));
            let away = |c: usize| hypot(grid.centre(c).0 - u, grid.centre(c).1 - v);
            let near = |c: usize| {
                let ((cu, cv), (hu, hv)) = (grid.centre(c), grid.centre(grid.at(u, v).unwrap()));
                (cu - hu).abs() < 0.35 && (cv - hv).abs() < 0.35
            };
            let least = (0..grid.count()).filter(|&c| inside[c] && near(c)).map(away).reduce(f64::min);
            assert_eq!(grid.nearest_inside(at, inside).map(away), least, "{at:?}");
        }
        assert_eq!(grid.nearest_inside(p(3.0, 1.9), inside), None, "deep in the hole");
    });
    // A big part has bigger cells, no more than about 60,000 of them.
    let (along, across) = axes(0.0);
    let big = Grid::new(&part(&[(7.0, 5.0), (7.0, 95.0), (67.0, 95.0), (67.0, 5.0)]), &Frame { along, across }, 0.25);
    assert!((big.cell - 0.3).abs() < 1e-9 && big.count() == 203 * 303, "{} {}", big.cell, big.count());
}

#[test]
fn req_fill_tat_025_the_cells_under_rows_are_those_their_bands_reach() {
    ring_grid(|grid, _, _| {
        // Rows inside the grid, over each of its sides, and off it, held to every cell looked at alone.
        let row = |a: f64, b: f64, across: f64| (Span { across, a, b, start: p(0.0, 0.0), end: p(0.0, 0.0) }, [p(b, 0.0), p(a, 0.0)]);
        let v = grid.centre(20 * 63).1;
        let rows =
            [(1.03, 2.57, v + 0.017), (-1.03, 0.52, v + 0.9), (5.21, 8.33, v - 0.8), (2.0, 3.0, v + 30.0), (9.0, 9.5, v), (2.01, 2.53, v - 2.03)];
        for (a, b, across) in rows {
            let on = grid.under_rows(&[row(a, b, across)], &mut meter()).unwrap();
            for (c, &under) in on.iter().enumerate() {
                let ((cu, cv), half) = (grid.centre(c), 0.5 * grid.cell);
                let reached = cu - half < b && cu + half > a && cv - half < across + 0.125 && cv + half > across - 0.125;
                assert_eq!(under, reached, "{a} {b} {across} {c}");
            }
        }
    });
}

#[test]
fn req_fill_tat_025_the_way_over_the_cells_is_the_cheapest() {
    let cost = |grid: &Grid, cells: &[usize], on: &[bool]| cells.windows(2).map(|w| grid.step(w[0], w[1], on)).sum::<f64>();
    ring_grid(|grid, _, inside| {
        // A step costs its length, across and along alike, and 50 times it onto a cell under rows sewn.
        let mut on = vec![false; grid.count()];
        on[64] = true;
        let steps = [grid.step(0, 1, &on), grid.step(0, 63, &on), grid.step(0, 64, &on), grid.step(64, 63, &on)];
        let expected = [0.1, 0.1, 50.0 * 0.1 * std::f64::consts::SQRT_2, 0.1];
        assert!(steps.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9), "{steps:?}");
        // From the left of the hole to its right, the rows above it sewn, and below it in part: held to costs
        // settled over every cell until none falls.
        let half = |c: usize| (grid.centre(c).1 < axes(0.0).1.1 * 0.9, grid.centre(c).0 > 3.3);
        for case in 0..3 {
            let on: Vec<bool> = (0..grid.count()).map(|c| [half(c).0, !half(c).0, half(c).1][case]).collect();
            let ends = [(0.55, 1.95), (5.45, 1.95)].map(|(x, y)| grid.at(x, axes(0.0).1.1 * y).unwrap());
            let way = grid.cheapest(ends, inside, &on, &mut meter()).unwrap().unwrap();
            assert_eq!((way[0], way[way.len() - 1]), (ends[0], ends[1]));
            assert!(way.windows(2).all(|w| w[0] != w[1] && grid.round(w[0], 1).any(|d| d == w[1])) && way.iter().all(|&c| inside[c]));
            let mut least = vec![f64::INFINITY; grid.count()];
            least[ends[0]] = 0.0;
            loop {
                let before = least.clone();
                for c in (0..grid.count()).filter(|&c| inside[c]) {
                    for d in grid.round(c, 1).filter(|&d| inside[d]) {
                        least[c] = least[c].min(least[d] + grid.step(d, c, &on));
                    }
                }
                if before == least {
                    break;
                }
            }
            assert!((cost(grid, &way, &on) - least[ends[1]]).abs() < 1e-9, "{case}: {} {}", cost(grid, &way, &on), least[ends[1]]);
        }
    });
}

#[test]
fn req_fill_tat_025_the_way_over_the_cells_is_straightened_as_far_as_it_stays_in() {
    ring_grid(|grid, rings, inside| {
        let part = ring_part();
        let sewn = sewn_rows(&part, |x, y| x < 1.5 && y < 2.4);
        let (along, across) = axes(0.0);
        let frame = Frame { along, across };
        let on = grid.under_rows(&sewn, &mut meter()).unwrap();
        let ends = [(0.55, 1.35), (5.45, 2.95)].map(|(x, y)| grid.at(frame.u(p(x, y)), frame.v(p(x, y))).unwrap());
        let cells = grid.cheapest(ends, inside, &on, &mut meter()).unwrap().unwrap();
        let points: Vec<Point> = cells.iter().map(|&c| frame.point(grid.centre(c).0, grid.centre(c).1).unwrap()).collect();
        let way = grid.straightened(&points, &sewn, rings, &mut meter()).unwrap();
        // The rule as it reads: from each point the farthest that a stitch inside reaches, crossing no more rows.
        let crossed = |way: &[Point]| grid::crossings(way, &sewn, frame, &mut meter()).unwrap();
        let clear = |a: Point, b: Point| {
            let steps = ((a.distance(b) / grid.cell).ceil() as usize).max(2);
            (1..steps).all(|k| rings.covers(a.lerp(b, k as f64 / steps as f64), &mut meter()).unwrap())
        };
        let (mut expected, mut i) = (vec![points[0]], 0);
        while i + 1 < points.len() {
            let reaches = |&j: &usize| j == i + 1 || (crossed(&[points[i], points[j]]) <= crossed(&points[i..=j]) && clear(points[i], points[j]));
            i = (i + 1..points.len()).rev().find(reaches).unwrap();
            expected.push(points[i]);
        }
        assert_eq!(way, expected);
        assert!(way.len() < 8 && points.len() > 40, "{} {}", way.len(), points.len());
        // A point alone is its own way, and 2 are theirs.
        assert_eq!(grid.straightened(&points[..1], &sewn, rings, &mut meter()).unwrap(), points[..1]);
        assert_eq!(grid.straightened(&points[..2], &sewn, rings, &mut meter()).unwrap(), points[..2]);
        // No stitch takes the place of more than 200 points.
        let long: Vec<Point> = (0..=250).map(|k| p(0.5 + 0.002 * f64::from(k), 0.5)).collect();
        assert_eq!(grid.straightened(&long, &[], rings, &mut meter()).unwrap(), [long[0], long[200], long[250]]);
    });
}
