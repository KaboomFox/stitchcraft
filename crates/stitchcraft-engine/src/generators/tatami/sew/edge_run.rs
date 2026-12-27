//! The run round a fill's edge that a fill sews after its rows (`edge_run`): it draws the ends of the rows as one line. Sewn by the
//! fill itself, it goes on from the last row and ends where the fill is to end, so a letter stays one piece with one way in and one
//! way out.

use stitchcraft_core::{Exhausted, Meter, Point};

use super::Travel;
use crate::generators::running::along_line;
use crate::normalize::along::Along;
use crate::normalize::near::nearest_pair;
use crate::normalize::region::Polygon;

/// How far the run may stray from the edge, in millimetres.
const TOLERANCE: f64 = 0.1;

/// The needle points of the run round the rings of `part`, from `needle` to near `end`, in stitches as `travel` says: its holes
/// first, the nearest next, and its outline last. From one ring to the next it crosses where they come nearest, which it reaches
/// along the ring the shorter way.
pub(super) fn round(part: &Polygon, needle: Point, end: Option<Point>, travel: &Travel, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    let mut holes: Vec<&[Point]> = part.holes.iter().map(Vec::as_slice).collect();
    let mut line = vec![needle];
    let mut enter = needle;
    let mut ring = next_ring(&mut holes, &part.outline, needle, meter)?;
    loop {
        let along = Along::new(ring, meter)?;
        let at = along.project(enter, meter)?;
        let last = std::ptr::eq(ring, part.outline.as_slice());
        // Where it leaves the ring, and where it enters the next.
        let next = if last { None } else { Some(next_ring(&mut holes, &part.outline, along.point(at), meter)?) };
        let crossing = match next {
            Some(next) => nearest_pair(&[ring], &[next], meter)?,
            None => end.map(|end| (end, end)),
        };
        line.extend(along.part(at, along.length()));
        line.extend(along.part(0.0, at));
        if let Some((leave, _)) = crossing {
            let to = along.project(leave, meter)?;
            line.extend(shorter(&along, at, to));
        }
        let (Some(next), Some((_, entered))) = (next, crossing) else { break };
        (ring, enter) = (next, entered);
    }
    line.dedup_by(|a, b| a.distance(*b) < 1e-6);
    along_line(&line, travel.length, TOLERANCE, travel.min_stitch, meter)
}

/// The nearest of `holes` to `from`, taken out of them, or `outline` once none is left.
fn next_ring<'p>(holes: &mut Vec<&'p [Point]>, outline: &'p [Point], from: Point, meter: &mut Meter) -> Result<&'p [Point], Exhausted> {
    let mut nearest: Option<(f64, usize)> = None;
    for (k, hole) in holes.iter().enumerate() {
        let along = Along::new(hole, meter)?;
        let away = along.point(along.project(from, meter)?).distance(from);
        if nearest.is_none_or(|(least, _)| away < least) {
            nearest = Some((away, k));
        }
    }
    Ok(nearest.map_or(outline, |(_, k)| holes.swap_remove(k)))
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
    fn it_goes_round_every_ring_and_ends_where_it_is_told() {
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
}
