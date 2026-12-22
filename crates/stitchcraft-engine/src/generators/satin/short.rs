//! Short stitches on curves (`docs/src/design/algorithms/satin.md` › Top stitches, step 3).
//!
//! On the inside of a tight curve, a rail's needle points crowd together, and the thread piles up where
//! they meet. Ink/Stitch insets some of them, and so does StitchCraft. On each rail, a needle point closer
//! than `short_stitch_distance_mm` to the last point left in place there moves in along its stitch, by a
//! `short_stitch_inset` percentage of the stitch's width. Points that crowd one after another take turns
//! with the percentages and start over at the first, so `15 30` insets them by 15 %, 30 %, 15 % and on. A
//! point at least that far from the last one left in place stays, and is the one the next points are
//! measured from. A distance of 0 insets none.
//!
//! The points are the compensated ones. An inset moves its point toward the other end of the stitch, as
//! negative pull compensation does.

use stitchcraft_core::Point;

use crate::generators::pull::offset;
use crate::generators::satin::mitred::{Divider, on};
use crate::generators::satin::pairs::Pair;

/// `pairs` with their crowded needle points inset: those closer than `distance` millimetres to the last
/// point left in place on their rail, by `insets` of their stitch's width, taking turns, and by no more
/// than `limit` millimetres where there is one. No point is closer than 0, and without insets a crowded
/// point moves by none.
pub(crate) fn inset(pairs: &[Pair], distance: f64, insets: &[f64], limit: Option<f64>) -> Vec<Pair> {
    let (mut first, mut second) = (Rail::default(), Rail::default());
    pairs
        .iter()
        .map(|&[a, b]| {
            let by = [first.inset(a, b, distance, insets, limit), second.inset(b, a, distance, insets, limit)];
            offset([a, b], by, [0.0, 0.0])
        })
        .collect()
}

/// The needle points of an even zigzag's `run` with its crowded ones inset as [`inset`] insets them, the
/// points taking the rails in turn, each moved along its stitch to the next point, or the last point along
/// its stitch from the one before.
pub(crate) fn inset_run(run: &[Point], distance: f64, insets: &[f64], limit: Option<f64>) -> Vec<Point> {
    let (mut first, mut second) = (Rail::default(), Rail::default());
    let mut inset = Vec::with_capacity(run.len());
    for (k, &point) in run.iter().enumerate() {
        let other = run.get(k + 1).or_else(|| k.checked_sub(1).and_then(|before| run.get(before))).copied().unwrap_or(point);
        let rail = if k % 2 == 0 { &mut first } else { &mut second };
        let [moved, _] = offset([point, other], [rail.inset(point, other, distance, insets, limit), 0.0], [0.0, 0.0]);
        inset.push(moved);
    }
    inset
}

/// The shortest a stitch of a closed bend is left, in millimetres.
const LEAST_LEFT: f64 = 1.0;

/// How many steps either side of a needle point its rail's points are measured over: how crowded they are is the bend's,
/// and one step a little short of the next, as at a rung, would cut one stitch and notch the edge.
const MEASURED: usize = 2;

/// How many times as far apart as the points outside a tight bend those that reach its inside may lie, every second one
/// stopping short: a bend opened by as much outside before (`REQ-AUTO-170`), and no gap showed.
const WIDENED: f64 = 1.25;

/// Which of the needle points along a rail reach farther than the `k`th where they crowd, one in so many: every other point
/// moves in furthest, every other of the rest less, and so on, and every eighth stays. `None` for one that stays.
fn beyond(k: usize) -> Option<f64> {
    match k % 8 {
        0 => None,
        4 => Some(8.0),
        2 | 6 => Some(4.0),
        _ => Some(2.0),
    }
}

/// `pairs` with the crowded needle points of a closed bend moved in along their stitches (`REQ-SAT-037`): each to where the
/// points that reach farther lie as far apart as the points of the other rail do, so that the inside lies no thicker
/// than the outside. A pair of a mitred corner, `corners`, or within [`MEASURED`] of one, stays: along a divider one
/// rail's points lie farther apart than the other's, and neither crowd.
///
/// With `short`, a share of a stitch's width, every second point also moves in by that much on a tight bend, where the
/// points left lie at most [`WIDENED`] times as far apart as those of the other rail (`REQ-SAT-038`).
pub(crate) fn closed(pairs: &[Pair], corners: &[Divider], short: f64) -> Vec<Pair> {
    let mut whole = vec![false; pairs.len()];
    for Divider { pairs, .. } in corners {
        for slot in whole.iter_mut().skip(pairs.start.saturating_sub(MEASURED)).take(pairs.len() + 2 * MEASURED) {
            *slot = true;
        }
    }
    // How far apart a rail's points lie about the `k`th.
    let apart = |k: usize, side: usize| {
        let near = pairs.get(k.saturating_sub(MEASURED)..(k + MEASURED + 1).min(pairs.len())).unwrap_or_default();
        let (sum, steps) = near.windows(2).fold((0.0, 0.0), |(sum, steps), two| (sum + on(&two[0], side).distance(on(&two[1], side)), steps + 1.0));
        sum / f64::max(steps, 1.0)
    };
    let mut moved = Vec::with_capacity(pairs.len());
    for (k, (&[a, b], whole)) in pairs.iter().zip(whole).enumerate() {
        let (Some(beyond), false) = (beyond(k), whole) else {
            moved.push([a, b]);
            continue;
        };
        // Half way across at the most: there the stitches 2 apart lie the spacing apart where one rail's points don't advance.
        let most = (1.0 - LEAST_LEFT / a.distance(b)).max(0.0);
        // How far apart the points either side of the `k`th lie, which its stitch would leave between them.
        let left = |side: usize| {
            let beside = |k: usize| pairs.get(k).map(|pair| on(pair, side));
            k.checked_sub(1).and_then(beside).zip(beside(k + 1)).map_or(f64::INFINITY, |(before, after)| before.distance(after))
        };
        let share = |near: f64, far: f64, side: usize| {
            let crowded = if near * beyond < far { (far / beyond - near) / (far - near) } else { 0.0 };
            let tight = if k % 2 == 1 && f64::max(near * 2.0, left(side)) <= WIDENED * far { short } else { 0.0 };
            crowded.max(tight).min(most)
        };
        let (first, second) = (apart(k, 0), apart(k, 1));
        moved.push([a.lerp(b, share(first, second, 0)), b.lerp(a, share(second, first, 1))]);
    }
    moved
}

/// What one rail remembers: the last point left in place there, and which inset comes next.
#[derive(Default)]
struct Rail {
    /// The last point left in place.
    last: Option<Point>,
    /// The inset the next crowded point takes.
    next: usize,
}

impl Rail {
    /// How far `point`, at one end of the stitch to `other`, moves out along it: by minus its inset, held
    /// to `limit`, when it is closer than `distance` to the last point left in place, else not at all.
    fn inset(&mut self, point: Point, other: Point, distance: f64, insets: &[f64], limit: Option<f64>) -> f64 {
        if self.next >= insets.len() {
            self.next = 0;
        }
        match self.last {
            Some(last) if point.distance(last) < distance => {
                let by = insets.get(self.next).copied().unwrap_or(0.0) * point.distance(other);
                self.next += 1;
                -limit.map_or(by, |limit| by.min(limit))
            }
            _ => {
                self.last = Some(point);
                self.next = 0;
                0.0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// Pairs 4 mm across, their first ends at `x` along y = 0 and their second ends at `x2` along y = 4.
    fn pairs(x: &[f64], x2: &[f64]) -> Vec<Pair> {
        x.iter().zip(x2).map(|(&a, &b)| [p(a, 0.0), p(b, 4.0)]).collect()
    }

    #[test]
    fn a_point_closer_than_the_distance_to_the_last_left_in_place_moves_in() {
        // The first rail's points 0.1 mm apart, the second's 1 mm apart: on the first, each point within
        // 0.25 mm of the last one left in place moves in by 10 % of its 4 mm stitch, along it.
        let first = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5];
        let second = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
        let sewn = inset(&pairs(&first, &second), 0.25, &[0.1], None);
        let moved: Vec<bool> = sewn.iter().zip(pairs(&first, &second)).map(|([a, _], [was, _])| *a != was).collect();
        assert_eq!(moved, [false, true, true, false, true, true], "0.3 is 0.3 mm on from 0, and 0.4, 0.5 are within 0.25 of 0.3");
        // The second pair's stitch runs from (0.1, 0) to (1, 4), 4.1 mm: its first end moves 0.41 mm along it.
        let [a, _] = sewn[1];
        assert!(a.distance(p(0.19, 0.4)) < 1e-12, "{a:?}");
        assert!(sewn.iter().zip(pairs(&first, &second)).all(|([_, b], [_, was])| *b == was), "the second rail's points are far apart");
    }

    #[test]
    fn crowded_points_take_the_insets_in_turn() {
        let first = [0.0, 0.05, 0.1, 0.15, 0.2, 0.3];
        let sewn = inset(&pairs(&first, &first), 0.25, &[0.1, 0.3], None);
        // Straight stitches 4 mm across: the first rail's points move up by 0.4 or 1.2 mm.
        let up: Vec<f64> = sewn.iter().map(|[a, _]| (a.y() * 1e9).round() / 1e9).collect();
        assert_eq!(up, [0.0, 0.4, 1.2, 0.4, 1.2, 0.0]);
    }

    #[test]
    fn an_inset_is_held_to_its_limit() {
        // 30 % of a 4 mm stitch is 1.2 mm, held to 0.5 mm, as a third of a 1.5 mm longest stitch holds it.
        let first = [0.0, 0.1];
        let sewn = inset(&pairs(&first, &first), 0.25, &[0.3], Some(0.5));
        assert_eq!(sewn[1], [p(0.1, 0.5), p(0.1, 3.5)]);
    }

    #[test]
    fn a_point_exactly_the_distance_from_the_last_left_in_place_stays() {
        // As in Ink/Stitch: only a point closer than the distance moves.
        let even = pairs(&[0.0, 0.25, 0.5], &[0.0, 0.25, 0.5]);
        assert_eq!(inset(&even, 0.25, &[0.15], None), even);
    }

    #[test]
    fn a_distance_of_0_or_no_insets_leaves_every_point() {
        let crowded = pairs(&[0.0, 0.01, 0.02], &[0.0, 0.01, 0.02]);
        assert_eq!(inset(&crowded, 0.0, &[0.15], None), crowded);
        assert_eq!(inset(&crowded, 0.25, &[], None), crowded);
        assert_ne!(inset(&crowded, 0.25, &[0.15], None), crowded);
    }

    #[test]
    fn req_sat_033_an_even_zigzag_s_crowded_points_are_inset_on_their_own_rail_along_the_stitch_to_the_next() {
        // The needle goes from rail to rail 4 mm apart, 0.1 mm along each time: each rail's points lie 0.2 mm
        // apart, closer than 0.25 mm, and every other one on each rail moves in by 10 % of its stitch to the
        // next point. A point is 4 mm from the other rail's, which never crowds it.
        let run: Vec<Point> = (0..8).map(|k| p(0.1 * f64::from(k), if k % 2 == 0 { 0.0 } else { 4.0 })).collect();
        let sewn = inset_run(&run, 0.25, &[0.1], None);
        let moved: Vec<bool> = sewn.iter().zip(&run).map(|(now, was)| now != was).collect();
        assert_eq!(moved, [false, false, true, true, false, false, true, true]);
        // The point at (0.2, 0) moves 10 % of the way to (0.3, 4).
        assert!(sewn[2].distance(p(0.21, 0.4)) < 1e-12, "{:?}", sewn[2]);
        // The last moves along its stitch from the one before.
        assert!(sewn[7].distance(p(0.7 - 0.01, 3.6)) < 1e-12, "{:?}", sewn[7]);
    }

    /// Pairs of a bend 3 mm wide, their first ends 0.4 mm apart along y = 0, their second `near` apart along y = 3.
    fn bend(near: f64) -> Vec<Pair> {
        (0..33).map(f64::from).map(|k| [p(0.4 * k, 0.0), p(6.4 + near * (k - 16.0), 3.0)]).collect()
    }

    /// How far each pair's second end moved in.
    fn moved(before: &[Pair], after: &[Pair]) -> Vec<f64> {
        before.iter().zip(after).map(|([_, b], [_, now])| b.distance(*now)).collect()
    }

    #[test]
    fn req_sat_037_a_closed_bend_s_inside_lies_no_thicker_than_its_outside() {
        // More than twice as crowded inside: every other point moves in, to where its neighbours, which stay, lie 0.4 mm apart.
        let pairs = bend(0.15);
        let sewn = closed(&pairs, &[], 0.0);
        assert!(pairs.iter().zip(&sewn).all(|([a, _], [now, _])| a == now), "the outside stays");
        let in_by = moved(&pairs, &sewn);
        for k in (1..32).step_by(2) {
            assert!(in_by[k - 1] < 1e-9 && in_by[k + 1] < 1e-9 && in_by[k] > 0.1, "{in_by:?}");
            let share = in_by[k] / pairs[k][0].distance(pairs[k][1]);
            let [before, after] = [k - 1, k + 1].map(|k| pairs[k][1].lerp(pairs[k][0], share));
            assert!((before.distance(after) - 0.4).abs() < 1e-9, "{k}: {before:?} {after:?}");
        }
        let tighter = bend(0.08);
        let deeper = moved(&tighter, &closed(&tighter, &[], 0.0));
        // More than four times as crowded: every other point moves in furthest, every other of the rest less, the fourth stays.
        assert!((0..32).step_by(4).all(|k| deeper[k] < 1e-9), "{deeper:?}");
        assert!((0..32).step_by(4).all(|k| deeper[k + 1] > deeper[k + 2] && deeper[k + 2] > 0.1), "{deeper:?}");
        // No stitch gives up more than half of its width, nor is left shorter than 1 mm.
        let tight = bend(0.02);
        assert!(tight.iter().zip(closed(&tight, &[], 0.0)).all(|([a, b], [now, end])| now.distance(end) >= a.distance(*b) / 2.0 - 1e-9));
        let narrow: Vec<Pair> = tight.iter().map(|[a, b]| [*a, p(b.x(), 1.2)]).collect();
        let kept = closed(&narrow, &[], 0.0);
        assert!(kept.iter().all(|[a, b]| a.distance(*b) >= 1.0 - 1e-9) && kept != narrow, "{kept:?}");
    }

    #[test]
    fn req_sat_037_what_does_not_crowd_stays() {
        // Even on both sides, and a bend whose inside is less than twice as crowded.
        for near in [0.4, 0.3, 0.21] {
            assert_eq!(closed(&bend(near), &[], 0.0), bend(near), "{near}");
        }
        assert!(closed(&[], &[], 0.0).is_empty());
        // The pairs of a mitred corner and 2 either side of them stay; the others move as without it.
        let pairs = bend(0.1);
        let corner = closed(&pairs, &[Divider { pairs: 12..20, inner: 1 }], 0.0);
        let without = closed(&pairs, &[], 0.0);
        assert!((0..33).all(|k| corner[k] == if (10..22).contains(&k) { pairs[k] } else { without[k] }), "{corner:?}");
    }

    #[test]
    fn req_sat_038_every_second_stitch_stops_short_inside_a_tight_bend() {
        // 0.24 mm apart inside and 0.4 mm outside: every second end alone would lie 0.48 mm apart, within a quarter more.
        let pairs = bend(0.24);
        let in_by = moved(&pairs, &closed(&pairs, &[], 0.3));
        for (k, by) in in_by.iter().enumerate() {
            let expected = if k % 2 == 1 { 0.3 * pairs[k][0].distance(pairs[k][1]) } else { 0.0 };
            assert!((by - expected).abs() < 1e-9, "{k}: {by}");
        }
        // Wider, 0.26 mm apart, none does, nor on a straight column or one at 0. None is left shorter than 1 mm.
        for (near, short) in [(0.26, 0.3), (0.4, 0.3), (0.24, 0.0)] {
            assert_eq!(closed(&bend(near), &[], short), bend(near), "{near}, {short}");
        }
        let narrow: Vec<Pair> = pairs.iter().map(|[a, b]| [*a, p(b.x(), 1.2)]).collect();
        assert!(closed(&narrow, &[], 0.5).iter().all(|[a, b]| a.distance(*b) >= 1.0 - 1e-9));
        // Nor one whose neighbours lie farther apart than that, as where a bend begins.
        let mut begins = pairs.clone();
        begins[8][1] = p(pairs[8][1].x() - 0.1, 3.0);
        let in_by = moved(&begins, &closed(&begins, &[], 0.3));
        assert!(in_by[7] > 0.1 && in_by[9].abs() < 1e-9 && in_by[11] > 0.1, "{in_by:?}");
        // Where it crowds more, a stitch stops short by the more of the 2 shares.
        let crowded = bend(0.1);
        let (less, more) = (moved(&crowded, &closed(&crowded, &[], 0.0)), moved(&crowded, &closed(&crowded, &[], 0.45)));
        assert!(less.iter().zip(&more).all(|(less, more)| more >= less) && more[1] > less[1]);
    }
}
