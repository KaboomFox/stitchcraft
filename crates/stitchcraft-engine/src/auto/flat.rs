//! A glyph's stroke cut on a slant ends flat along its cut (M15.6, `REQ-FONT-065`).
//!
//! Design: `docs/src/design/fonts.md` › Ends and serifs. A column's own end is flat when its edge lies within
//! 20° of square to the column (`normalize::strips`), and otherwise ends at the edge's farthest corner: one
//! rail runs on along the edge to meet the other there, and the stitches crowd along that rail or are squared
//! into the corner (`auto::ends`). The ends of a C, an s or a comma are cut on the slant by design, so a
//! letter's column was refused at its own end more often than anywhere else, and the part was filled or run.
//! A person digitizing the letter ends the column along the cut, its last stitch lying on it.
//!
//! So a glyph's column whose own end edge lies within [`FLAT`] of square to the column's way there, no longer
//! than [`LONGEST`] widths and straight, ends along it: the rail that ran on along the edge stops at its near
//! corner. Its stitches turn to meet the cut over its last [`TURN`] cut-lengths: a rung square to the column
//! is put there, the column's own rungs past it are left out, and the stitches follow both rails in
//! proportion up to the cut. Where a stitch so turned would leave the column, the turn is tried over a
//! shorter stretch, and with none inside, the stitches turn at the cut's near corner. An end under another
//! column, or at a point the 2 rails reach together without a folded edge, stays as it was.
//!
//! The 55° and the 1.5 cut-lengths are the roadmap row's (M15.6). Every step costs a unit of work.

use stitchcraft_core::{Exhausted, Meter, Point};

use super::corners::crosses;
use super::ends::{Rails, back, backwards, dot, folded, length, unit, way};
use crate::normalize::strips::{Column, SQUARE};
use crate::normalize::stroke::distance_to_segment;

/// How far from square to a glyph's column its end edge may lie and the column still end flat along it: the
/// sine of 55°.
pub(super) const FLAT: f64 = 0.819_152_044_288_991_8;

/// Over how many of the cut's lengths the stitches turn to meet it.
pub(super) const TURN: f64 = 1.5;

/// How long the end edge may be, in widths of the column: a cut 55° from square across a stroke is 1.74
/// widths long.
pub(super) const LONGEST: f64 = 2.0;

/// How far off the straight line between its ends, in widths, a point of a folded end edge may lie.
const STRAIGHT: f64 = 0.05;

/// How many stitches of a turn are looked at to see that it stays inside the column.
const LOOKED: u32 = 8;

/// The shares of [`TURN`] tried, longest first.
const TRIES: [f64; 3] = [1.0, 2.0 / 3.0, 1.0 / 3.0];

/// `found`, the columns of a glyph's part, each `widths` wide, with each own end cut on a slant ended flat
/// along its cut, and for each column which of its ends, its start then its finish, so ended: those the
/// squaring of `auto::ends` leaves as they are.
pub(super) fn flattened(found: Vec<Column>, widths: &[f64], meter: &mut Meter) -> Result<(Vec<Column>, Vec<[bool; 2]>), Exhausted> {
    let mut flats = Vec::with_capacity(found.len());
    let mut made = Vec::with_capacity(found.len());
    for (column, &width) in found.into_iter().zip(widths) {
        if column.closed {
            flats.push([false, false]);
            made.push(column);
            continue;
        }
        let under = [column.under[0].is_some(), column.under[1].is_some()];
        let ((rails, rungs), flat) = flat(column.rails.clone(), column.rungs.clone(), under, width, meter)?;
        flats.push(flat);
        let mut column = column;
        (column.rails, column.rungs) = (rails, rungs);
        made.push(column);
    }
    Ok((made, flats))
}

/// `rails` and `rungs`, a column `width` wide, with each of its own ends, the start then the finish, that isn't
/// `under` another column and is cut on a slant ended flat along the cut, and which ends so.
fn flat(rails: [Vec<Point>; 2], rungs: Vec<[Point; 2]>, under: [bool; 2], width: f64, meter: &mut Meter) -> Result<(Rails, [bool; 2]), Exhausted> {
    let (mut rails, mut rungs) = (rails, rungs);
    let mut flat = [false, false];
    if rails.iter().any(|rail| rail.len() < 2) || !width.is_normal() {
        return Ok(((rails, rungs), flat));
    }
    for (place, start) in [(1, false), (0, true)] {
        if under.get(place).copied().unwrap_or(true) {
            continue;
        }
        let mut own = rails.clone();
        if start {
            own.iter_mut().for_each(|rail| rail.reverse());
        }
        let Some(ended) = end(&mut own, &rungs, width, meter)? else { continue };
        let station = |p: Point| p.x() * ended.way.0 + p.y() * ended.way.1;
        let tip = own[0].last().copied();
        // The column's rungs from where the stitches turn, near the end: a column that turns back on itself has
        // rungs at the same stations farther along it.
        let reach = tip.map_or(0.0, |tip| station(tip) - ended.from).abs() + 3.0 * width;
        let near = |p: Point| tip.is_some_and(|tip| tip.distance(p) < reach);
        meter.charge(u64::try_from(rungs.len()).unwrap_or(u64::MAX))?;
        rungs.retain(|rung| station(rung[0]).max(station(rung[1])) <= ended.from + 1e-9 || !(near(rung[0]) || near(rung[1])));
        if start {
            own.iter_mut().for_each(|rail| rail.reverse());
        }
        rails = own;
        if let Some(slot) = flat.get_mut(place) {
            *slot = true;
        }
    }
    Ok(((rails, rungs), flat))
}

/// An end ended flat along its cut.
struct Ended {
    /// The column's way at the end.
    way: (f64, f64),
    /// The station along the way of the rung from which the stitches turn to the cut: the column's rungs past
    /// it are left out.
    from: f64,
}

/// One end of a column, its rails walked so that the end is their last point, `width` wide, ended flat along
/// its cut ([`Ended`]): the rail that ran on along a folded cut stops at its near corner. `None` leaves the end
/// as it is: no cut, a cut too far from square, too long or not straight, or one within 20° of square, which
/// the column already ends along.
fn end(rails: &mut [Vec<Point>; 2], rungs: &[[Point; 2]], width: f64, meter: &mut Meter) -> Result<Option<Ended>, Exhausted> {
    let (Some(&first), Some(&second)) = (rails[0].last(), rails[1].last()) else { return Ok(None) };
    let fold = [folded(&rails[0], width, meter)?, folded(&rails[1], width, meter)?];
    // The cut, from its near corner to its far one, the rail that runs along it, and how far along the rail.
    let (cut, along) = if first.distance(second) > 1e-9 {
        ((first, second), None)
    } else {
        // The rails meet at a point: the cut is the edge folded into one of them alone.
        let folds: Vec<usize> = (0..2).filter(|&k| fold.get(k).is_some_and(|&f| f > 0.0)).collect();
        let &[k] = folds.as_slice() else { return Ok(None) };
        let (Some(rail), Some(&reach)) = (rails.get(k), fold.get(k)) else { return Ok(None) };
        let Some(corner) = back(rail, reach, meter)? else { return Ok(None) };
        if !straight(rail, (corner, first), reach, STRAIGHT * width, meter)? {
            return Ok(None);
        }
        ((corner, first), Some((k, reach)))
    };
    let skips = match along {
        Some((0, reach)) => [reach, 0.0],
        Some((_, reach)) => [0.0, reach],
        None => [0.0, 0.0],
    };
    let Some(way) = way(rails, skips, width, meter)? else { return Ok(None) };
    let Some(edge) = unit(cut.0, cut.1) else { return Ok(None) };
    let across = dot(edge, way).abs();
    let long = cut.0.distance(cut.1);
    // An end already square to the column stays as it is, as do one too slanted and one too long.
    if (along.is_none() && across <= SQUARE) || across > FLAT || long > LONGEST * width {
        return Ok(None);
    }
    if let Some((k, reach)) = along
        && let Some(rail) = rails.get_mut(k)
    {
        *rail = shortened(rail, reach, cut.0);
    }
    let station = |p: Point| p.x() * way.0 + p.y() * way.1;
    let middle = (station(cut.0) + station(cut.1)) / 2.0;
    let near = station(cut.0).min(station(cut.1));
    let tip = cut.1;
    // The column's own rungs near the end, each with its farther station: the turn starts at one of them, so
    // that its stitches meet the column's before it as they lie.
    let reach = long + TURN * long + width;
    let own: Vec<([Point; 2], f64)> = rungs
        .iter()
        .filter(|rung| rung.iter().all(|p| p.distance(tip) <= reach))
        .map(|rung| (*rung, station(rung[0]).max(station(rung[1]))))
        .collect();
    meter.charge(u64::try_from(own.len()).unwrap_or(u64::MAX))?;
    for share in TRIES {
        meter.charge(1)?;
        let from = middle - share * TURN * long;
        // The column's last rung that lies wholly before the station.
        let Some(&(rung, at)) = own.iter().filter(|(_, at)| *at <= from).max_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
        if inside(rails, rung, meter)? {
            return Ok(Some(Ended { way, from: at }));
        }
    }
    Ok(Some(Ended { way, from: near - 0.05 }))
}

/// Whether the points of `rail` within `reach` of its end lie within `tolerance` of the straight line `line`.
fn straight(rail: &[Point], (a, b): (Point, Point), reach: f64, tolerance: f64, meter: &mut Meter) -> Result<bool, Exhausted> {
    let Some((dx, dy)) = unit(a, b) else { return Ok(false) };
    for (near, _, gone) in backwards(rail) {
        meter.charge(1)?;
        if gone > reach {
            break;
        }
        if ((near.x() - a.x()) * dy - (near.y() - a.y()) * dx).abs() > tolerance {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `rail` without its last `reach` of length, ending at `corner`, the point that far from its end.
fn shortened(rail: &[Point], reach: f64, corner: Point) -> Vec<Point> {
    let total = length(rail);
    let mut kept = Vec::with_capacity(rail.len());
    let mut gone = 0.0;
    for (k, point) in rail.iter().enumerate() {
        gone += k.checked_sub(1).and_then(|before| rail.get(before)).map_or(0.0, |before| before.distance(*point));
        if gone < total - reach - 1e-9 {
            kept.push(*point);
        }
    }
    kept.push(corner);
    kept
}

/// The part of `rail` from `point`, which lies on it, to its end: walked from the end back, from the first
/// segment `point` lies on.
fn tail(rail: &[Point], point: Point) -> Vec<Point> {
    let mut kept = Vec::new();
    for pair in rail.windows(2).rev() {
        let &[far, near] = pair else { continue };
        kept.push(near);
        if distance_to_segment(point, far, near) < 1e-6 {
            kept.push(point);
            break;
        }
    }
    kept.reverse();
    kept
}

/// The point `share` of the way along `line`.
fn at_share(line: &[Point], share: f64) -> Option<Point> {
    let mut left = share * length(line);
    for pair in line.windows(2) {
        let &[a, b] = pair else { continue };
        let step = a.distance(b);
        if left <= step && step > 0.0 {
            return Some(a.lerp(b, left / step));
        }
        left -= step;
    }
    line.last().copied()
}

/// Whether the stitches that turn from `rung`, a rung of the column, to the end of `rails`, following each rail
/// in proportion, stay inside the column: none crosses a rail.
fn inside(rails: &[Vec<Point>; 2], rung: [Point; 2], meter: &mut Meter) -> Result<bool, Exhausted> {
    let tails = [tail(&rails[0], rung[0]), tail(&rails[1], rung[1])];
    if tails.iter().zip(rung).any(|(tail, end)| tail.first().is_none_or(|first| first.distance(end) > 1e-6)) {
        return Ok(false);
    }
    for k in 1..LOOKED {
        let share = f64::from(k) / f64::from(LOOKED);
        let (Some(a), Some(b)) = (at_share(&tails[0], share), at_share(&tails[1], share)) else { return Ok(false) };
        for tail in &tails {
            meter.charge(u64::try_from(tail.len()).unwrap_or(u64::MAX))?;
            // The edges a stitch ends on only touch it.
            let touches = |c: Point, d: Point| distance_to_segment(a, c, d) < 1e-9 || distance_to_segment(b, c, d) < 1e-9;
            if tail.windows(2).any(|pair| matches!(pair, &[c, d] if !touches(c, d) && crosses(a, b, c, d))) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests;
