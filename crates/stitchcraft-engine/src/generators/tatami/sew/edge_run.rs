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

    use super::{Travel, round};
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
        let at = Point::new(0.0, 5.0).unwrap();
        let sewn = round(&part, at, Some(at), &travel, &mut Budget::default().meter()).unwrap();
        let long: f64 = sewn.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        // The outline and the 4 holes once, and 4 crossings, the first of 3 mm and the others of 2, there and back.
        let once = 60.0 + 4.0 * 8.0 + 2.0 * (3.0 + 3.0 * 2.0);
        assert!((long - once).abs() < 0.5, "{long} {once}");
    }
}
