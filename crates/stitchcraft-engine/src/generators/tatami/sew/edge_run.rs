//! The run round a fill's edge that a fill sews after its rows (`edge_run`): it draws the ends of the rows as one line. Sewn by the
//! fill itself, it goes on from the last row and ends where the fill is to end, so a letter stays one piece with one way in and one
//! way out. It lays one line of thread along each edge: a walk from hole to hole along the outline would lay several on a stretch.

use stitchcraft_core::{Exhausted, Meter, Point};

use super::Travel;
use crate::generators::running::along_line;
use crate::normalize::along::Along;
use crate::normalize::near::nearest_pair;
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;

/// How far the run may stray from the edge, in millimetres.
const TOLERANCE: f64 = 0.1;

/// A ring of a part, and the rings that hang on it: where along it each hangs, where that one is entered, and which it is.
struct Ring<'p> {
    along: Along<'p>,
    hung: Vec<(f64, Point, usize)>,
}

/// The needle points of the run round the rings of `part`, from `needle` to near `end`, in stitches as `travel` says. It starts on
/// the ring nearest the needle and goes round each ring once: where another hangs on the one it follows ([`hung`]), it crosses to
/// that, goes round it, and comes back.
pub(super) fn round(part: &Polygon, needle: Point, end: Option<Point>, travel: &Travel, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    let rings = hung(part, needle, meter)?;
    let mut line = vec![needle];
    let Some(first) = rings.first() else { return Ok(line) };
    let start = first.along.project(needle, meter)?;
    // The rings it is on, each inside the one before: where it entered, how far round it is, and how many of those that hang on
    // it are behind.
    let mut on = vec![(0, start, 0.0, 0)];
    while let Some((at, from, gone, behind)) = on.pop() {
        let Some(Ring { along, hung }) = rings.get(at) else { continue };
        let long = along.length();
        let ahead = |place: f64| if place < from { place + long - from } else { place - from };
        let mut next: Vec<(f64, Point, usize)> = hung.iter().map(|&(place, enter, ring)| (ahead(place), enter, ring)).collect();
        next.sort_by(|a, b| a.0.total_cmp(&b.0));
        let to = next.get(behind).map_or(long, |(place, ..)| *place);
        meter.charge(along.points.len() as u64)?;
        line.extend(stretch(along, from, (gone, to)));
        if let Some(&(_, enter, ring)) = next.get(behind)
            && let Some(other) = rings.get(ring)
        {
            on.push((at, from, to, behind + 1));
            on.push((ring, other.along.project(enter, meter)?, 0.0, 0));
        }
    }
    if let Some(end) = end {
        let to = first.along.project(end, meter)?;
        line.extend(shorter(&first.along, start, to));
    }
    line.dedup_by(|a, b| a.distance(*b) < 1e-6);
    along_line(&line, travel.length, TOLERANCE, travel.min_stitch, meter)
}

/// The rings of `part`, the one nearest `needle` first, each of the others hung on the ring before it that it comes nearest, the
/// nearest of all first.
fn hung<'p>(part: &'p Polygon, needle: Point, meter: &mut Meter) -> Result<Vec<Ring<'p>>, Exhausted> {
    /// A ring that hangs on none yet: its points, its bounds, and the least distance to one that does, with where and which.
    type Loose<'p> = (&'p [Point], Envelope, Option<(f64, Point, Point, usize)>);
    let mut loose: Vec<Loose<'p>> = part.rings().map(|ring| (ring, Envelope::of(ring), None)).collect();
    let mut nearest: Option<(f64, usize)> = None;
    for (k, (ring, ..)) in loose.iter().enumerate() {
        let along = Along::new(ring, meter)?;
        let away = along.point(along.project(needle, meter)?).distance(needle);
        if nearest.is_none_or(|(least, _)| away < least) {
            nearest = Some((away, k));
        }
    }
    let mut rings: Vec<Ring<'p>> = Vec::with_capacity(loose.len());
    let mut next = nearest.map(|(_, k)| k);
    while let Some(k) = next {
        let (ring, bounds, on) = loose.swap_remove(k);
        let this = rings.len();
        if let Some((_, leave, enter, other)) = on
            && let Some(other) = rings.get_mut(other)
        {
            let place = other.along.project(leave, meter)?;
            other.hung.push((place, enter, this));
        }
        rings.push(Ring { along: Along::new(ring, meter)?, hung: Vec::new() });
        for (other, theirs, least) in &mut loose {
            // Bounds farther apart than the least distance hold no nearer points.
            let gap =
                (theirs.min_x - bounds.max_x).max(bounds.min_x - theirs.max_x).max(theirs.min_y - bounds.max_y).max(bounds.min_y - theirs.max_y);
            if least.is_some_and(|(least, ..)| gap >= least) {
                continue;
            }
            if let Some((leave, enter)) = nearest_pair(&[ring], &[other], meter)?
                && least.is_none_or(|(least, ..)| leave.distance(enter) < least)
            {
                *least = Some((leave.distance(enter), leave, enter, this));
            }
        }
        let away = |at: &usize| loose.get(*at).and_then(|(.., least)| least.map(|(least, ..)| least)).unwrap_or(f64::INFINITY);
        next = (0..loose.len()).min_by(|a, b| away(a).total_cmp(&away(b)));
    }
    Ok(rings)
}

/// The points along the closed `ring` from `gone` to `to` beyond `from`, going on over its start.
fn stretch(ring: &Along, from: f64, (gone, to): (f64, f64)) -> Vec<Point> {
    let (long, gone, to) = (ring.length(), from + gone, from + to);
    if to <= long {
        ring.part(gone, to)
    } else if gone >= long {
        ring.part(gone - long, to - long)
    } else {
        ring.part(gone, long).into_iter().chain(ring.part(0.0, to - long)).collect()
    }
}

/// The points along the closed `ring` from `from` to `to`, the shorter way round.
fn shorter(ring: &Along, from: f64, to: f64) -> Vec<Point> {
    let (low, high) = (from.min(to), from.max(to));
    let mut way = if high - low <= ring.length() / 2.0 {
        ring.part(low, high)
    } else {
        ring.part(high, ring.length()).into_iter().chain(ring.part(0.0, low)).rev().collect()
    };
    if from > to {
        way.reverse();
    }
    way
}

#[cfg(test)]
mod tests {
    // Test code may unwrap (clippy.toml allows it in tests).
    #![allow(clippy::unwrap_used)]

    use stitchcraft_core::{Budget, Point};

    use super::{Along, Travel, hung, round, shorter};
    use crate::normalize::region::Polygon;

    #[test]
    fn req_fill_tat_027_it_goes_round_every_ring_and_ends_where_it_is_told() {
        let ring = |points: &[(f64, f64)]| points.iter().map(|&(x, y)| Point::new(x, y).unwrap()).collect::<Vec<_>>();
        let part = Polygon {
            outline: ring(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)]),
            holes: vec![ring(&[(4.0, 4.0), (4.0, 6.0), (6.0, 6.0), (6.0, 4.0), (4.0, 4.0)])],
        };
        let travel = Travel { length: 2.5, tolerance: 0.1, min_stitch: 0.3, underpath: true, jump: 3.0 };
        let sewn = round(&part, Point::new(10.0, 3.0).unwrap(), Point::new(-1.0, 7.0).ok(), &travel, &mut Budget::default().meter()).unwrap();
        for corner in part.outline.iter().chain(part.holes.iter().flatten()) {
            assert!(sewn.iter().any(|p| p.distance(*corner) < 0.11), "{corner:?} {sewn:?}");
        }
        assert!(sewn.last().unwrap().distance(Point::new(0.0, 7.0).unwrap()) < 1e-6);
        assert!(sewn.windows(2).all(|pair| pair[0].distance(pair[1]) < 4.1), "{sewn:?}");
    }

    #[test]
    fn req_fill_tat_027_several_holes_lay_one_line_of_thread_along_the_outline() {
        // 4 holes in a row, each nearer the next than the outline: the run hangs them on each other or on the outline, and crosses
        // to each and back.
        let ring = |points: &[(f64, f64)]| points.iter().map(|&(x, y)| Point::new(x, y).unwrap()).collect::<Vec<_>>();
        let hole = |x: f64| ring(&[(x, 4.0), (x, 6.0), (x + 2.0, 6.0), (x + 2.0, 4.0), (x, 4.0)]);
        let part = Polygon {
            outline: ring(&[(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (0.0, 10.0), (0.0, 0.0)]),
            holes: vec![hole(3.0), hole(7.0), hole(11.0), hole(15.0)],
        };
        let travel = Travel { length: 2.5, tolerance: 0.1, min_stitch: 0.3, underpath: true, jump: 3.0 };
        // Wherever it starts, on any side of the outline or on a hole: the outline and the 4 holes once, and 4 crossings, the first of
        // 3 mm and the others of 2, there and back.
        let once = 60.0 + 4.0 * 8.0 + 2.0 * (3.0 + 3.0 * 2.0);
        for (x, y) in [(0.0, 5.0), (10.0, 0.0), (20.0, 5.0), (8.0, 10.0), (8.0, 6.0), (12.0, 4.0)] {
            let at = Point::new(x, y).unwrap();
            let sewn = round(&part, at, Some(at), &travel, &mut Budget::default().meter()).unwrap();
            let long: f64 = sewn.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
            assert!((long - once).abs() < 0.8, "from ({x}, {y}): {long} {once}");
        }
    }

    #[test]
    fn req_fill_tat_027_the_run_crosses_between_the_rings_by_the_least_thread() {
        // 9 holes 1 mm square strewn round the origin, each in a cell of its own 2.6 mm wide, in 60 ways: every side of a ring's bounds
        // is once the nearer one, on both sides of 0.
        let ring = |points: &[(f64, f64)]| points.iter().map(|&(x, y)| Point::new(x, y).unwrap()).collect::<Vec<_>>();
        let hole = |&(x, y): &(f64, f64)| ring(&[(x, y), (x, y + 1.0), (x + 1.0, y + 1.0), (x + 1.0, y), (x, y)]);
        let side = 4.5;
        // How far apart 2 holes are along one axis.
        let gap = |a: f64, b: f64| ((a - b).abs() - 1.0).max(0.0);
        let mut seed = 7_u32;
        let mut strewn = || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            f64::from((seed >> 16) % 100) / 100.0 * 1.4
        };
        for way in 0..60 {
            let corners: Vec<(f64, f64)> =
                (0..9).map(|k| (f64::from(k % 3) * 2.6 - 3.8 + strewn(), f64::from(k / 3) * 2.6 - 3.8 + strewn())).collect();
            let edge = |x: f64, y: f64| [x + side, side - x - 1.0, y + side, side - y - 1.0].into_iter().fold(f64::INFINITY, f64::min);
            let mut left: Vec<((f64, f64), f64)> = corners.iter().map(|&(x, y)| ((x, y), edge(x, y))).collect();
            let mut crossed = 0.0;
            while let Some(k) = (0..left.len()).min_by(|&a, &b| left[a].1.total_cmp(&left[b].1)) {
                let ((x, y), least) = left.remove(k);
                crossed += least;
                for ((ox, oy), away) in &mut left {
                    *away = away.min(stitchcraft_core::math::hypot(gap(x, *ox), gap(y, *oy)));
                }
            }
            let outline = ring(&[(-side, -side), (side, -side), (side, side), (-side, side), (-side, -side)]);
            let part = Polygon { outline, holes: corners.iter().map(hole).collect() };
            let rings = hung(&part, Point::new(-side, 0.0).unwrap(), &mut Budget::default().meter()).unwrap();
            assert_eq!(rings.len(), 10);
            let long: f64 = rings.iter().flat_map(|ring| ring.hung.iter().map(|&(place, enter, _)| ring.along.point(place).distance(enter))).sum();
            assert!((long - crossed).abs() < 1e-6, "way {way}: {long} {crossed}");
        }
    }

    #[test]
    fn req_fill_tat_027_a_ring_that_hangs_where_the_run_starts_is_gone_round_first() {
        let ring = |points: &[(f64, f64)]| points.iter().map(|&(x, y)| Point::new(x, y).unwrap()).collect::<Vec<_>>();
        let part = Polygon {
            outline: ring(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)]),
            holes: vec![ring(&[(2.0, 5.0), (4.0, 7.0), (6.0, 5.0), (4.0, 3.0), (2.0, 5.0)])],
        };
        let travel = Travel { length: 2.5, tolerance: 0.1, min_stitch: 0.3, underpath: true, jump: 3.0 };
        // The hole's corner lies 2 mm beside the start: the run crosses to it at once, and not after the outline.
        let sewn = round(&part, Point::new(0.0, 5.0).unwrap(), None, &travel, &mut Budget::default().meter()).unwrap();
        let reached = |x: f64, y: f64| sewn.iter().position(|p| p.distance(Point::new(x, y).unwrap()) < 0.11).unwrap();
        assert!(reached(6.0, 5.0) < reached(10.0, 0.0) && reached(6.0, 5.0) < reached(0.0, 0.0), "{sewn:?}");
    }

    #[test]
    fn req_fill_tat_027_the_way_to_the_end_is_the_shorter_one_round_the_ring() {
        let square: Vec<Point> =
            [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)].iter().map(|&(x, y)| Point::new(x, y).unwrap()).collect();
        let ring = Along::new(&square, &mut Budget::default().meter()).unwrap();
        // On, back, on over the ring's start, and back over it.
        for (from, to, long) in [(2.0, 15.0, 13.0), (15.0, 2.0, 13.0), (38.0, 3.0, 5.0), (3.0, 38.0, 5.0), (0.0, 21.0, 19.0)] {
            let way = shorter(&ring, from, to);
            let length: f64 = way.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
            assert!((length - long).abs() < 1e-9, "{from} to {to}: {length}");
            let ends = [way[0].distance(ring.point(from)), way[way.len() - 1].distance(ring.point(to))];
            assert!(ends.iter().all(|&off| off < 1e-9), "{from} to {to}: {ends:?}");
        }
    }
}
