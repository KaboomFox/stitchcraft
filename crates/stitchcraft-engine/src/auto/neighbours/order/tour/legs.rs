//! What it costs to sew one shape of a turn after another (`REQ-AUTO-240`, `REQ-AUTO-241`), for every 2 of them.
//!
//! Two ways lead from a fill to the next. The straight thread runs between the 2 points of their outlines nearest
//! each other, since a fill starts and ends anywhere on its edge: near its neighbours, on its own
//! (`REQ-GEN-003`). Where that thread would show, it is one more to cut by hand, which costs far more than any
//! way sewn. The other is a run under what later turns cover ([`super::cover`]), as `crate::moves` sews one in
//! place of a jump. A run costs a little for each mm, and a fill is told to end or start at its ends, since its
//! nearest point may be another.

use stitchcraft_core::{Exhausted, Meter, Point};

use super::cover::{Beside, Cover};
use crate::moves::{SEWN_ANYWHERE, longest};
use crate::normalize::region::geom::Envelope;

/// How far apart the points of an outline are looked at, in mm.
const STEP: f64 = 0.5;
/// How much of a thread must show for it to count as a loose one, in mm: one a person cuts by hand.
pub(super) const LOOSE: f64 = 4.5;
/// What a loose thread costs beyond its length, in mm of moves.
const HAND: f64 = 100.0;
/// What a shorter thread that shows costs so. It is cut by hand too, and several of them in place of a loose one look
/// worse than that one.
const SHORT: f64 = 15.0;
/// What the locks before and after a jump cost so.
const LOCKS: f64 = 3.0;
/// What a run costs, and each mm of it: thread more under the later shapes.
const RUN: [f64; 2] = [1.0, 0.2];
/// What it costs where no way is known between 2 shapes.
const UNKNOWN: f64 = 1_000.0;

/// What the straight thread `length` mm long costs, `showing` mm of it uncovered.
pub(super) fn straight(length: f64, showing: f64) -> f64 {
    if length <= SEWN_ANYWHERE {
        return length;
    }
    let cut = if showing >= LOOSE {
        HAND
    } else if showing > SEWN_ANYWHERE {
        SHORT
    } else {
        0.0
    };
    length + LOCKS + cut
}

/// Where a fill may start and end.
pub(super) struct Doors {
    pub(super) into: Vec<Point>,
    pub(super) out: Vec<Point>,
    /// Whether it does so anywhere on its edge, `into` and `out` both being the whole of it: no drawn start or end
    /// says where.
    pub(super) anywhere: bool,
}

impl Doors {
    /// The doors of the fill whose outlines are `rings`, drawn to start at `start` and to end at `end` where they are
    /// given. A unit of `meter`'s work for each point.
    pub(super) fn of<'r>(rings: impl Iterator<Item = &'r [Point]>, [start, end]: [Option<Point>; 2], meter: &mut Meter) -> Result<Doors, Exhausted> {
        let edge: Vec<Point> = rings.flat_map(sampled).collect();
        meter.charge(edge.len() as u64)?;
        let door = |drawn: Option<Point>| drawn.map_or_else(|| edge.clone(), |at| vec![at]);
        Ok(Doors { into: door(start), out: door(end), anywhere: start.is_none() && end.is_none() })
    }
}

/// The points of the closed `ring`, and more between them so that none is further than [`STEP`] from the next.
fn sampled(ring: &[Point]) -> impl Iterator<Item = Point> {
    ring.iter().zip(ring.iter().cycle().skip(1)).flat_map(|(&a, &b)| {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A length in steps, from 0 on.
        let steps = (a.distance(b) / STEP).ceil() as u32;
        (0..steps).map(move |k| a.lerp(b, f64::from(k) / f64::from(steps)))
    })
}

/// The square of the distance between `a` and `b`.
fn square(a: Point, b: Point) -> f64 {
    let (x, y) = (a.x() - b.x(), a.y() - b.y());
    x * x + y * y
}

/// The square of the distance from `p` to the box `around`: 0 inside it.
fn outside(p: Point, around: &Envelope) -> f64 {
    let x = (around.min_x - p.x()).max(p.x() - around.max_x).max(0.0);
    let y = (around.min_y - p.y()).max(p.y() - around.max_y).max(0.0);
    x * x + y * y
}

/// The point of `to` nearest `from`, the first of those as near, and the square of how far it lies, with `meter`'s
/// work: a unit for every 8 points.
fn closest(from: Point, to: &[Point], meter: &mut Meter) -> Result<Option<(f64, Point)>, Exhausted> {
    meter.charge(to.len() as u64 / 8 + 1)?;
    Ok(to.iter().map(|&p| (square(from, p), p)).min_by(|a, b| a.0.total_cmp(&b.0)))
}

/// The points of `out` and `into` nearest each other, with `meter`'s work; `None` when one has none.
///
/// A near pair is found first, going from one to the other, so that only the points of `out` nearer the box of
/// `into` than that need to be looked at.
pub(super) fn nearest(out: &[Point], into: &[Point], meter: &mut Meter) -> Result<Option<[Point; 2]>, Exhausted> {
    let Some(&first) = out.first() else { return Ok(None) };
    let Some((_, to)) = closest(first, into, meter)? else { return Ok(None) };
    let Some((_, from)) = closest(to, out, meter)? else { return Ok(None) };
    let (mut least, mut pair) = (square(from, to), [from, to]);
    let around = Envelope::of(into);
    for &from in out {
        if outside(from, &around) < least
            && let Some((far, to)) = closest(from, into, meter)?
            && far < least
        {
            (least, pair) = (far, [from, to]);
        }
    }
    Ok(Some(pair))
}

/// The move from one fill to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Leg {
    /// What it costs, in mm of moves.
    pub(super) cost: f64,
    /// Whether it leaves a thread that shows, a short one or a loose one.
    pub(super) shows: bool,
    /// Where the run between them starts and ends, where a run costs least.
    pub(super) run: Option<[Point; 2]>,
}

impl Leg {
    /// The straight thread from `one` to `other`, sewn in `turn`, with `meter`'s work.
    fn straight(one: &Doors, other: &Doors, (cover, turn): (&Cover, u32), meter: &mut Meter) -> Result<Leg, Exhausted> {
        let Some([from, to]) = nearest(&one.out, &other.into, meter)? else { return Ok(Leg { cost: UNKNOWN, shows: true, run: None }) };
        let showing = cover.showing(from, to, turn);
        Ok(Leg { cost: straight(from.distance(to), showing), shows: showing > SEWN_ANYWHERE, run: None })
    }

    /// The run `length` mm long between `ends`, when it is no longer than `crate::moves` sews one and costs less than
    /// this move, and this move otherwise.
    fn or_run(self, (length, [from, to]): (f64, [Point; 2])) -> Leg {
        let cost = RUN[0] + RUN[1] * length;
        if length <= longest(from.distance(to)) && cost < self.cost { Leg { cost, shows: false, run: Some([from, to]) } } else { self }
    }
}

/// The moves from each fill of a turn to each other, by row and column. The move from one to itself means nothing.
pub(super) struct Legs {
    count: usize,
    legs: Vec<Leg>,
}

impl Legs {
    /// The moves between the fills with `doors`, sewn in `turn`, over what `cover` says later turns cover, with
    /// `meter`'s work.
    pub(super) fn of(doors: &[Doors], cover: &Cover, turn: u32, meter: &mut Meter) -> Result<Legs, Exhausted> {
        let count = doors.len();
        let mut legs: Vec<Leg> = Vec::with_capacity(count * count);
        for (i, one) in doors.iter().enumerate() {
            for (j, other) in doors.iter().enumerate() {
                // Between 2 that start and end anywhere the straight thread is the same both ways, once found.
                let known = if one.anywhere && other.anywhere { legs.get(j * count + i).copied() } else { None };
                legs.push(match known {
                    Some(leg) => leg,
                    None => Leg::straight(one, other, (cover, turn), meter)?,
                });
            }
        }
        let mut ends: Vec<Vec<Beside>> = Vec::with_capacity(count);
        for other in doors {
            ends.push(cover.beside(&other.into, turn, meter)?);
        }
        for (one, row) in doors.iter().zip(legs.chunks_mut(count.max(1))) {
            let ways = cover.ways(&cover.beside(&one.out, turn, meter)?, turn, meter)?;
            for (leg, ends) in row.iter_mut().zip(&ends) {
                if let Some(run) = ways.shortest(ends) {
                    *leg = leg.or_run(run);
                }
            }
        }
        Ok(Legs { count, legs })
    }

    /// The move from the fill at place `a` to the one at `b`.
    pub(super) fn leg(&self, a: usize, b: usize) -> Option<&Leg> {
        self.legs.get(a * self.count + b)
    }
}

#[cfg(test)]
mod tests;
