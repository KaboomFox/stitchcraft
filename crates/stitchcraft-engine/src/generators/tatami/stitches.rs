//! The needle points along a tatami fill's rows (`REQ-FILL-TAT-003`), as Ink/Stitch places them
//! (`docs/src/design/algorithms/fills.md` › Needle points along a row).
//!
//! **The stagger grid.** Along each row, the needle points lie on a grid the longest stitch apart,
//! anchored at the design's origin: measured along the rows from the origin, at whole numbers of stitches
//! plus the row's offset. A row's number is how far across the rows it lies from the origin, over the row
//! spacing, rounded to the nearest whole number (halves to the even one). Its offset is that number over
//! `staggers`, less its whole part, times the longest stitch. Each row's points then lie a `staggers`-th
//! of a stitch along from the row before's, and come back after `staggers` rows, so that neighbouring
//! rows never line their points up into furrows. A negative `staggers` staggers the rows the other way,
//! and 0 counts as 1, as in Ink/Stitch. Fills side by side share the grid.
//!
//! **A segment**, sewn from its start to its end, takes its start, then each grid point past the start
//! and before the end, and then its end, unless `skip_last` is on or the last point lies within 0.1 mm of
//! it. Routing ([`super::sew`]) decides which way each segment is sewn, and sewn the other way a segment
//! takes the same grid points.
//!
//! **Clear row ends** (`clear_row_ends`, StitchCraft's own, `REQ-FILL-TAT-024`): [`clear_row`] takes a row's
//! needle points as they are sewn, its first and last where the turns between rows put them
//! (`super::sew::turned`), and leaves out each point between them that lies nearer either than [`clearance`],
//! a quarter of the longest stitch and at most 0.5 mm. The first and the last point stay, so the row reaches
//! as far as before. A first or last stitch that this leaves longer than the longest stitch, up to a stitch and
//! a clearance, is then split into the fewest equal parts no longer than it. Ink/Stitch takes every grid
//! point, and a point a few hundredths of a millimetre inside a row's end crowds the needle holes along a
//! fill's edge.
//!
//! **Random lengths** (`enable_random_stitch_length`) take the place of the grid: the first point lies a
//! random share of the longest stitch past the start, and each next one a stitch on, longer or shorter by
//! up to the jitter at random, while they lie before the end. They draw from the element's generator, in
//! the order the segments are sewn. Ink/Stitch draws from a generator of each row's own, and its random
//! values differ (`DEV-FILL-004`).

use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::{Exhausted, Meter, Point};

use crate::generators::tatami::rows::{Grid, axes};

/// A segment's end gets no needle point of its own when the last one lies this near it, in millimetres:
/// Ink/Stitch's 0.1 mm.
const END_NEAR: f64 = 0.1;

/// The share of the longest stitch that a grid point keeps from both ends of its row with clear row ends.
pub const CLEAR_SHARE: f64 = 0.25;

/// The most a grid point keeps from both ends of its row with clear row ends, in millimetres.
pub const CLEAR_MOST: f64 = 0.5;

/// How far a grid point keeps from both ends of its row with clear row ends, for a longest stitch of `stitch`
/// millimetres: [`CLEAR_SHARE`] of it, and [`CLEAR_MOST`] at the most.
pub fn clearance(stitch: f64) -> f64 {
    (stitch * CLEAR_SHARE).min(CLEAR_MOST)
}

/// How a tatami fill's rows are stitched.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stitching {
    /// Where the rows lie: the grid is anchored across them at the row spacing.
    pub grid: Grid,
    /// The longest stitch, in millimetres: how far apart the grid's points are.
    pub length: f64,
    /// How many rows the grid takes to come back to where it started.
    pub staggers: f64,
    /// Whether a segment's end goes without a needle point of its own.
    pub skip_last: bool,
    /// With random lengths, how much longer or shorter each stitch may be, as a fraction of the longest
    /// stitch; `None` for the stagger grid.
    pub jitter: Option<f64>,
    /// Whether each row, once sewn, keeps its needle points clear of its ends ([`clear_row`],
    /// `clear_row_ends`): the top rows' alone, and only a tatami fill's.
    pub clear_ends: bool,
    /// Whether the rows are sewn in sections (`super::sew::sections`, `rows_order`), in place of the route
    /// over all of them: the top rows' alone, and only a tatami fill's.
    pub sections: bool,
}

/// The needle points of the row segment from `start` to `end`, sewn that way, as `stitching` says, with
/// random lengths drawn from `rng`. A unit of `meter`'s work per point, and per place the grid has at the
/// start, and a stitch per point.
pub fn row_points(start: Point, end: Point, stitching: &Stitching, rng: &mut SplitMix64, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    meter.charge(1)?;
    meter.charge_stitches(1)?;
    let mut points = vec![start];
    let length = start.distance(end);
    if length == 0.0 {
        return Ok(points);
    }
    let direction = ((end.x() - start.x()) / length, (end.y() - start.y()) / length);
    let at = |by: f64| Point::new(start.x() + by * direction.0, start.y() + by * direction.1).unwrap_or(start);
    let stitch = stitching.length;
    let mut by = match stitching.jitter {
        Some(_) => stitch * rng.next_f64(),
        None => first_on_grid(start, direction, stitching),
    };
    while by < length {
        meter.charge(1)?;
        if by > 0.0 {
            meter.charge_stitches(1)?;
            points.push(at(by));
        }
        by += match stitching.jitter {
            Some(jitter) => stitch * (1.0 + jitter * (rng.next_f64() - 0.5) * 2.0),
            None => stitch,
        };
    }
    if !stitching.skip_last && points.last().is_some_and(|last| last.distance(end) > END_NEAR) {
        meter.charge(1)?;
        meter.charge_stitches(1)?;
        points.push(end);
    }
    Ok(points)
}

/// `points`, a row's needle points as sewn, with its ends clear (`REQ-FILL-TAT-024`): each point between its
/// first and its last that lies nearer either of them than [`clearance`] of `stitch` left out, and then its
/// first and its last stitch split into the fewest equal parts no longer than `stitch` where longer (by more
/// than a millionth of a millimetre). The first and the last point stay. A unit of `meter`'s work for each
/// point, and a stitch for each point a split adds.
pub fn clear_row(points: &[Point], stitch: f64, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    let (Some(&first), Some(&end)) = (points.first(), points.last()) else { return Ok(Vec::new()) };
    let keep = clearance(stitch);
    meter.charge(points.len() as u64)?;
    let inner = points.get(1..points.len().saturating_sub(1)).unwrap_or_default();
    let mut kept = vec![first];
    kept.extend(inner.iter().copied().filter(|p| p.distance(first) >= keep && p.distance(end) >= keep));
    if points.len() > 1 {
        kept.push(end);
    }
    let last = kept.len().saturating_sub(2);
    let mut out = Vec::with_capacity(kept.len() + 4);
    out.extend(kept.first());
    for (at, (&from, &to)) in kept.iter().zip(kept.iter().skip(1)).enumerate() {
        let length = from.distance(to);
        if (at == 0 || at == last) && length > stitch + 1e-6 {
            let parts = (length / stitch).ceil();
            let mut part = 1.0;
            while part < parts {
                meter.charge(1)?;
                meter.charge_stitches(1)?;
                let t = part / parts;
                out.push(Point::new(from.x() + (to.x() - from.x()) * t, from.y() + (to.y() - from.y()) * t).unwrap_or(from));
                part += 1.0;
            }
        }
        out.push(to);
    }
    Ok(out)
}

/// How far from `start`, going in `direction`, the first point of its row's grid lies that is not behind
/// it: at `start` itself when it lies on the grid.
fn first_on_grid(start: Point, direction: (f64, f64), stitching: &Stitching) -> f64 {
    let (along, across) = axes(stitching.grid.angle);
    let dot = |(x, y): (f64, f64)| start.x() * x + start.y() * y;
    let number = (dot(across) / stitching.grid.spacing).round_ties_even();
    // Ink/Stitch reads a staggers of 0 as 1, which lines every row's points up.
    let staggers = if stitching.staggers == 0.0 { 1.0 } else { stitching.staggers };
    let offset = (number / staggers).rem_euclid(1.0) * stitching.length;
    // How far along the rows `start` lies past the grid point before it.
    let past = (dot(along) - offset).rem_euclid(stitching.length);
    // The grid point before `start` lies `past` behind it along the rows: ahead of it when the segment
    // runs against the rows, and otherwise a stitch on from there.
    if along.0 * direction.0 + along.1 * direction.1 < 0.0 { past } else { (stitching.length - past) % stitching.length }
}
