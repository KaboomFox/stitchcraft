//! A piece's rows sewn in sections (`rows_order` = `sections`), as C, the other open digitizer we compare
//! with, sews a fill's rows.
//!
//! **Why.** The route over all the rows (`super::route`) sews rows in stretches and travels between them. On a
//! letter that starts near the letter before and ends near the next, some of that travel runs over rows
//! already sewn, which shows and thickens the letter. Sewn in sections, the rows are grouped, each group is
//! sewn back and forth, the needle goes to the nearest group next, and it takes the thread between groups under
//! rows still to sew or round the edge, over a few rows already sewn at most where another order or way avoids
//! more. Lettering chooses it for a letter's piece where it reads less thick (`crate::pipeline::rows_way`).
//!
//! The method, in our words:
//!
//! - **Sections.** Rows are taken in order across. A row's segment continues a section when it overlaps,
//!   along the rows, exactly one segment of the row before that is the last of an open section, and that
//!   segment overlaps no other segment of this row. Otherwise it starts a section. A row with no segment,
//!   or a gap in the rows, closes every section. C leaves out segments narrower than 0.3 mm; here they are
//!   sewn, since a rows piece is often a narrow part of a letter whose rows are all that short (tried: it
//!   left 8 % of the cloth bare).
//! - **Inside a section** the rows are sewn back and forth. From the end of one row to the start of the next
//!   the needle goes straight where that stays in the piece, and otherwise back along the row just sewn to
//!   where the next row lies over it, across, and along the next row to its start (a dogleg), so the join is
//!   all on rows.
//! - **A section can be sewn from any of its 4 corners.** Its start is the start of its first row sewn,
//!   its end the end of its last.
//! - **Ways between sections**: the straight way kept in the piece, and both ways along the ring both ends
//!   lie on. A way's cost is how many rows of the sections already sewn it crosses: up to [`FEW_ROWS`] count
//!   as hidden, more as seen. The cheapest way is taken: fewest rows seen, then shortest.
//! - **Under the rows still to sew**: where those ways cross more than [`FEW_ROWS`] rows already sewn, a way
//!   over a grid of the piece kept off the rows already sewn ([`Grid::under`]); where that crosses more too, C
//!   cuts the thread, and here the way over the fewest rows already sewn is taken: assembly would sew a cut
//!   this short straight across, often outside the letter (tried: a `c` closed into an `o`).
//! - **Order**: from the needle (or the first row's start), the section whose way in crosses the fewest rows
//!   already sewn past the few, and of those the nearest, each time. When that order takes a way over rows
//!   already sewn, or the piece has to end near a point, every order is tried (up to `order::MOST` sections) and
//!   the best taken: fewest rows seen, then shortest travel.
//! - **Ending near a point**: the order ends on a section whose end lies about as near the point as any
//!   ([`END_TIE`]), and keeps the sections that can for last. The section with the row nearest the point is
//!   sewn in 2 halves when that row lies more than [`FEW`] rows from both its ends, so neither half is left by
//!   a line across rows already sewn.
//! - Each row's needle points are those of the route's rows, and with `clear_row_ends` they are cleared of
//!   the row's ends as the route's are, once the turns are kept (`super::ends`).
//!
//! Not built: C's routing of a way under later elements, and its gap-filling rows; this order sews no
//! gap-filling rows.

use std::cell::RefCell;

use stitchcraft_core::math::hypot;
use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::units::at_least;
use stitchcraft_core::{Exhausted, Meter, Point};

use super::super::rings::Rings;
use super::super::rows::{Row as RowOf, axes, rows};
use super::super::stitches::{Stitching, row_points};
use super::ends::Row;
use super::{Layer, away, extend, joints};
use crate::generators::pull::offset;
use crate::generators::running::along_line;
use crate::moves::SEWN_ANYWHERE;
use crate::normalize::near::key;
use crate::normalize::near::nearest_to_point;
use crate::normalize::region::Polygon;

mod grid;
mod order;
use grid::Grid;
use order::{Order, best, has, with};

/// A way may cross this many rows already sewn and still count as hidden: about a millimetre at a section's
/// edge (C's count).
const FEW_ROWS: usize = 4;
/// A piece of more sections than this is sewn by the route ([`sewn`] gives `None`).
const MOST_SECTIONS: usize = 64;
/// Sections whose ends lie within this of the nearest end to the point the piece ends near end about as near
/// it, in millimetres. (C's is 1 mm, which left the thread to the next letter a stitch or 2 longer.)
const END_TIE: f64 = 0.3;
/// A section is sewn in halves toward the point it ends near when the row nearest the point lies more than
/// this many rows from both its ends.
const FEW: usize = 3;

/// A way between 2 sections: its points, its length, and how many rows of each section it crosses.
type Found = (Vec<Point>, f64, Vec<usize>);

/// A row segment of a section: where it lies across the rows, its span along them (`a` < `b`), and its ends.
#[derive(Clone, Copy, Debug)]
struct Span {
    across: f64,
    a: f64,
    b: f64,
    start: Point,
    end: Point,
}

/// A section sewn from one of its corners: its rows in the order sewn, each from where it is sewn to where it
/// ends, lengthened, and its rows' spans as sewn (across, from, to along the rows), for counting crossings.
#[derive(Clone, Debug)]
struct Sewn {
    rows: Vec<(Span, [Point; 2])>,
    first: Point,
    last: Point,
    /// The first row's start and the last row's end before they are lengthened: on the outline.
    first_raw: Point,
    last_raw: Point,
}

/// The piece's frame: along the rows and across them.
#[derive(Clone, Copy)]
struct Frame {
    along: (f64, f64),
    across: (f64, f64),
}

impl Frame {
    fn u(&self, p: Point) -> f64 {
        p.x() * self.along.0 + p.y() * self.along.1
    }
    fn v(&self, p: Point) -> f64 {
        p.x() * self.across.0 + p.y() * self.across.1
    }
    fn point(&self, u: f64, v: f64) -> Option<Point> {
        Point::new(u * self.along.0 + v * self.across.0, u * self.along.1 + v * self.across.1).ok()
    }
}

/// What sections sew: their run, and where each row lies in it when the rows keep their ends clear.
type Sewing = (Vec<Vec<Point>>, Vec<Row>);

/// The run of `layer` over `part` sewn in sections from `start`, to end near `end`, and where each row lies in
/// it when the rows keep their ends clear (none otherwise); `None` where the part has no row, for the route to
/// sew. Random lengths draw from `rng`; every row, section, way and cell costs `meter`'s work.
pub(super) fn sewn(
    part: &Polygon,
    rings: &Rings<'_>,
    layer: &Layer,
    (start, end): (Option<Point>, Option<Point>),
    rng: &mut SplitMix64,
    meter: &mut Meter,
) -> Result<Option<Sewing>, Exhausted> {
    let Layer { stitching, pull, .. } = layer;
    let (along, across) = axes(stitching.grid.angle);
    let frame = Frame { along, across };
    let found = rows(part, &stitching.grid, meter)?;
    let ends: Vec<(Point, Point)> = found.iter().flat_map(|row| row.segments.iter().map(|s| (s.start, s.end))).collect();
    let joints = joints(&ends, meter)?;
    let lengthened = |span: &Span, forward: bool| -> [Point; 2] {
        let at = |p: Point, mm: f64, share: f64| if joints.contains(&key(p)) { (0.0, 0.0) } else { (mm, share) };
        let ((ms, ss), (me, se)) = (at(span.start, pull.mm[0], pull.share[0]), at(span.end, pull.mm[1], pull.share[1]));
        let [s, e] = offset([span.start, span.end], [ms, me], [ss, se]);
        if forward { [s, e] } else { [e, s] }
    };
    let mut sections = sections_of(&found, stitching, frame, meter)?;
    if let Some(e) = end {
        split_toward(&mut sections, e, frame, meter)?;
    }
    // The order keeps the sections sewn as the bits of a 64-bit word.
    let n = sections.len();
    if n == 0 || n > MOST_SECTIONS {
        return Ok(None);
    }
    let states = states_of(&sections, &lengthened, meter)?;
    let bands = Bands::of((0..n).map(|section| states.get(4 * section).map_or(&[][..], |s| &s.rows[..])), frame);
    let last_ok: Vec<bool> = match end {
        None => vec![true; 4 * n],
        Some(e) => {
            let nearest = states.iter().map(|s| s.last.distance(e)).fold(f64::INFINITY, f64::min);
            states.iter().map(|s| s.last.distance(e) <= nearest + END_TIE).collect()
        }
    };
    let here = start.or_else(|| sections.first().and_then(|s| s.first()).map(|s| s.start));
    let order = Order {
        states: &states,
        n,
        frame,
        rings,
        bands: &bands,
        here,
        toward: end.is_some(),
        last_ok,
        places: RefCell::default(),
        memo: RefCell::default(),
    };
    let chosen = order.chosen(meter)?;
    let mut grid = Grid::new(part, &frame, stitching.grid.spacing);
    // The run comes in at the place of the outline nearest the needle, and goes to its first row under the rows to come.
    let entry = match start {
        Some(needle) => nearest_to_point(&part.rings().collect::<Vec<_>>(), needle, meter)?.map(|(at, _)| at),
        None => None,
    };
    sew_in(&order, &chosen, entry, (layer, &mut grid), rng, meter).map(Some)
}

/// The sections of the rows `found`, as the module's docs say, each its row segments in order across.
fn sections_of(found: &[RowOf], stitching: &Stitching, frame: Frame, meter: &mut Meter) -> Result<Vec<Vec<Span>>, Exhausted> {
    let mut sections: Vec<Vec<Span>> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut last_across: Option<f64> = None;
    let gap = 1.5 * stitching.grid.spacing.max(f64::MIN_POSITIVE).max(stitching.grid.end_spacing.unwrap_or(0.0));
    for row in found {
        meter.charge(1 + row.segments.len() as u64)?;
        if last_across.is_some_and(|v| (row.across - v).abs() > gap) {
            open.clear();
        }
        last_across = Some(row.across);
        // (C leaves out a segment narrower than half the spacing and 0.3 mm, "too narrow to sew"; here a rows
        // piece is often a narrow part of a letter, whose rows are all that short, so all are sewn.)
        let spans: Vec<Span> = row
            .segments
            .iter()
            .map(|s| {
                let (ua, ub) = (frame.u(s.start), frame.u(s.end));
                Span { across: row.across, a: ua.min(ub), b: ua.max(ub), start: s.start, end: s.end }
            })
            .collect();
        open = continued(&mut sections, &open, spans);
    }
    Ok(sections)
}

/// Adds `spans`, the segments of a row, to `sections`, whose sections `open` end on the row before: a segment
/// continues the one open section whose last segment it alone overlaps, and starts a section otherwise. The
/// sections open after the row.
fn continued(sections: &mut Vec<Vec<Span>>, open: &[usize], spans: Vec<Span>) -> Vec<usize> {
    let overlaps = |x: &Span, y: &Span| x.a < y.b && y.a < x.b;
    let mut hits = vec![0_usize; open.len()];
    let candidates: Vec<Vec<usize>> = spans
        .iter()
        .map(|span| {
            let c: Vec<usize> = open
                .iter()
                .enumerate()
                .filter(|(_, si)| sections.get(**si).and_then(|s| s.last()).is_some_and(|last| overlaps(last, span)))
                .map(|(i, _)| i)
                .collect();
            for &i in &c {
                if let Some(h) = hits.get_mut(i) {
                    *h += 1;
                }
            }
            c
        })
        .collect();
    let mut now_open = Vec::with_capacity(spans.len());
    for (span, c) in spans.into_iter().zip(candidates) {
        let joined = match c.as_slice() {
            [i] if hits.get(*i) == Some(&1) => open.get(*i).copied(),
            _ => None,
        };
        match joined.and_then(|si| sections.get_mut(si).map(|s| (si, s))) {
            Some((si, section)) => {
                section.push(span);
                now_open.push(si);
            }
            None => {
                sections.push(vec![span]);
                now_open.push(sections.len() - 1);
            }
        }
    }
    now_open
}

/// `sections` toward the end point `e`: the section with the row nearest it in 2 halves where that row lies more
/// than [`FEW`] rows from both its ends.
fn split_toward(sections: &mut Vec<Vec<Span>>, e: Point, frame: Frame, meter: &mut Meter) -> Result<(), Exhausted> {
    let (eu, ev) = (frame.u(e), frame.v(e));
    let mut near: Option<(usize, usize, f64)> = None;
    for (si, section) in sections.iter().enumerate() {
        for (ri, span) in section.iter().enumerate() {
            meter.charge(1)?;
            let du = (span.a - eu).max(eu - span.b).max(0.0);
            let d = hypot(du, ev - span.across);
            if near.is_none_or(|(_, _, best)| d < best) {
                near = Some((si, ri, d));
            }
        }
    }
    if let Some((si, ri, _)) = near
        && let Some(section) = sections.get_mut(si)
        && ri > FEW
        && section.len() - 1 - ri > FEW
    {
        let second = section.split_off(ri + 1);
        sections.push(second);
    }
    Ok(())
}

/// Each section sewn from each of its corners: state `4 * section + corner`, its rows lengthened by
/// `lengthened` from the end each is sewn from.
fn states_of(sections: &[Vec<Span>], lengthened: &dyn Fn(&Span, bool) -> [Point; 2], meter: &mut Meter) -> Result<Vec<Sewn>, Exhausted> {
    let mut states: Vec<Sewn> = Vec::new();
    for section in sections {
        for corner in 0..4_usize {
            meter.charge(section.len() as u64)?;
            let from_last = corner & 2 != 0;
            let first_back = corner & 1 != 0;
            let order: Vec<&Span> = if from_last { section.iter().rev().collect() } else { section.iter().collect() };
            let rows: Vec<(Span, [Point; 2])> =
                order.iter().enumerate().map(|(j, span)| (**span, lengthened(span, j.is_multiple_of(2) != first_back))).collect();
            let (Some(first), Some(last)) = (rows.first().map(|r| r.1[0]), rows.last().map(|r| r.1[1])) else { continue };
            let (Some(head), Some(tail)) = (order.first(), order.last()) else { continue };
            let first_raw = if first_back { head.end } else { head.start };
            // Every second row is sewn the other way: with an even number the last runs against the first.
            let last_forward = order.len().is_multiple_of(2) == first_back;
            let last_raw = if last_forward { tail.end } else { tail.start };
            states.push(Sewn { rows, first, last, first_raw, last_raw });
        }
    }
    Ok(states)
}

/// The run of the states `chosen` in that order, each section back and forth, the way between 2 of them the best
/// of `order`'s or one under the rows still to sew over `grid`, and from `entry` to the first of them where it lies
/// farther than a sewn move from it; with where each row lies in the run when the
/// layer's rows keep their ends clear.
///
/// Every row keeps both its ends when the run is thinned: a run between rows has no point within the shortest
/// stitch of either, and where a section ends nearer than that to where the next one starts, the 2 points move
/// apart to it, as a turn's do (`super::turned`). The 2 rows run the same way there, so it is no turn: thinning
/// left the next row's first point out, and a slit of cloth showed under the slanted row, in the arches of an `m`.
fn sew_in(
    order: &Order<'_>,
    chosen: &[usize],
    entry: Option<Point>,
    (layer, grid): (&Layer, &mut Grid),
    rng: &mut SplitMix64,
    meter: &mut Meter,
) -> Result<Sewing, Exhausted> {
    let Layer { stitching, travel, .. } = layer;
    let mut sewn_rows = Vec::new();
    let mut run: Vec<Point> = Vec::new();
    let mut done = 0_u64;
    let min = travel.min_stitch;
    for (k, &s) in chosen.iter().enumerate() {
        let Some(sewn) = order.states.get(s) else { continue };
        // Where the section's first row starts, moved where the section before ends nearer than the shortest stitch.
        let mut start = sewn.first;
        if let Some((&p, before)) = k.checked_sub(1).and_then(|i| chosen.get(i)).and_then(|p| Some((p, order.states.get(*p)?))) {
            let mut found = order.between(p, s, meter)?;
            let mut pick = best(&found, done);
            if pick.is_none_or(|(over, ..)| over > 0) {
                // Under the rows still to sew: a way over the piece kept off the rows already sewn.
                let sewn_rows: Vec<(Span, [Point; 2])> =
                    (0..order.n).filter(|&k| has(done, k)).filter_map(|k| order.states.get(4 * k)).flat_map(|st| st.rows.iter().copied()).collect();
                let under = grid.under(before.last_raw, sewn.first_raw, &sewn_rows, order.rings, meter)?;
                found.extend(under.map(|way| order.found(way, meter)).transpose()?);
                pick = best(&found, done);
            }
            // With no way found, the needle goes straight to the next section's first row.
            let mut way = pick.and_then(|(_, _, i)| found.get(i)).map(|(way, ..)| way.clone()).unwrap_or_default();
            if let Some(f) = way.first_mut() {
                *f = before.last;
            }
            if let Some(l) = way.last_mut() {
                *l = sewn.first;
            }
            // At the very same point neither moves (`away` keeps a point with nowhere to go), and the needle stays there.
            let step = before.last.distance(sewn.first);
            if !at_least(step, min) && !turns(before, sewn) {
                let by = 0.5 * (min - step) / step;
                start = away(sewn.first, before.last, by);
                if let Some(ended) = run.last_mut() {
                    *ended = away(before.last, sewn.first, by);
                }
                way = run.last().copied().into_iter().chain([start]).collect();
            }
            extend(&mut run, clear_of_turns(along_line(&way, travel.length, travel.tolerance, min, meter)?, start, min));
        }
        if k == 0
            && let Some(entry) = entry.filter(|entry| entry.distance(sewn.first) > SEWN_ANYWHERE)
            && let Some(mut way) = grid.under(entry, sewn.first_raw, &[], order.rings, meter)?
        {
            if let Some(l) = way.last_mut() {
                *l = sewn.first;
            }
            extend(&mut run, clear_of_turns(along_line(&way, travel.length, travel.tolerance, min, meter)?, start, min));
        }
        for (j, (span, [from, to])) in sewn.rows.iter().enumerate() {
            if let Some((prev, [_, ended])) = j.checked_sub(1).and_then(|i| sewn.rows.get(i)) {
                let join = joined(prev, *ended, span, *from, order.rings, order.frame, meter)?;
                extend(&mut run, clear_of_turns(along_line(&join, travel.length, travel.tolerance, min, meter)?, *from, min));
            }
            let from = if j == 0 { &start } else { from };
            let points = clear_of_turns(row_points(*from, *to, stitching, rng, meter)?, *to, min);
            let first = run.len().saturating_sub(usize::from(run.last() == points.first()));
            extend(&mut run, points);
            if stitching.clear_ends {
                sewn_rows.push(Row { run: 0, first, last: run.len().saturating_sub(1) });
            }
        }
        done = with(done, s / 4);
    }
    Ok((vec![run], sewn_rows))
}

/// Whether the last row of `before` and the first of `next` run opposite ways, so that a step between them is a turn.
fn turns(before: &Sewn, next: &Sewn) -> bool {
    let run = |[from, to]: [Point; 2]| (to.x() - from.x(), to.y() - from.y());
    let (Some((_, last)), Some((_, first))) = (before.rows.last(), next.rows.first()) else { return false };
    let ((ax, ay), (bx, by)) = (run(*last), run(*first));
    ax * bx + ay * by < 0.0
}

/// `points`, a row's needle points, without those between its ends that lie nearer either end than `min_stitch`.
/// Such a point and the end make a stitch the turn rule (`super::turned`) takes for a turn, when the stitch on
/// from the end runs back, and it pushes the row's end out along the row by up to half `min_stitch`, past where
/// the route's rows end (measured: 0.1 to 0.15 mm farther outside the letter). Thinning would leave the point out
/// anyway, and with `clear_row_ends` clearing does. The row ends at `end`, where the join to the next row starts: a
/// row's points stop at a grid point within a tenth of a millimetre of it (`row_points`), and that point and the
/// join's first then made such a stitch, which left every fourth row of a straight stem 0.12 mm proud of its edge.
fn clear_of_turns(points: Vec<Point>, end: Point, min_stitch: f64) -> Vec<Point> {
    let Some(&first) = points.first() else { return points };
    let inner = points.into_iter().skip(1).filter(|p| p.distance(first) >= min_stitch && p.distance(end) >= min_stitch);
    let mut cleared: Vec<Point> = std::iter::once(first).chain(inner).collect();
    if end != first {
        cleared.push(end);
    }
    cleared
}

/// Whether the points a quarter, a half and 3 quarters of the way from `a` to `b` lie in the piece.
fn inside(a: Point, b: Point, rings: &Rings<'_>, meter: &mut Meter) -> Result<bool, Exhausted> {
    for k in 1..4 {
        if !rings.covers(a.lerp(b, f64::from(k) / 4.0), meter)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The way from `ended`, the end of row `prev`, to `from`, the start of the next row `next` of the section:
/// straight where that stays in the piece, else back along `prev` to where `next` lies over it, across, and
/// along `next` to its start.
fn joined(prev: &Span, ended: Point, next: &Span, from: Point, rings: &Rings<'_>, frame: Frame, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    // From just inside the outline: a row's ends are lengthened past it.
    let inset = |span: &Span, p: Point| {
        let eps = 0.1_f64.min((span.b - span.a) * 0.25);
        frame.point(frame.u(p).clamp(span.a + eps, span.b - eps), span.across)
    };
    if let (Some(a), Some(b)) = (inset(prev, ended), inset(next, from))
        && inside(a, b, rings, meter)?
    {
        return Ok(vec![ended, from]);
    }
    let u = frame.u(ended).clamp(next.a, next.b);
    let mut way = vec![ended];
    way.extend(frame.point(u, prev.across));
    way.extend(frame.point(u, next.across));
    way.push(from);
    Ok(way)
}

/// The sections' rows as sewn, each as where it lies across the rows, the span along them it covers and its
/// section, in order across: the rows a way crosses are found by where each of its stitches lies across, not by
/// trying every row.
struct Bands(Vec<(f64, f64, f64, usize)>);

impl Bands {
    /// The bands of each section's sewn `rows` (each with its ends as sewn), in order.
    fn of<'r>(sections: impl Iterator<Item = &'r [(Span, [Point; 2])]>, frame: Frame) -> Bands {
        let mut rows: Vec<(f64, f64, f64, usize)> = sections
            .enumerate()
            .flat_map(|(k, rows)| rows.iter().map(move |(span, [s, e])| (span.across, frame.u(*s).min(frame.u(*e)), frame.u(*s).max(frame.u(*e)), k)))
            .collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        Bands(rows)
    }

    /// How many rows of each of the `n` sections the polyline `way` crosses, as `grid::crossings` counts them.
    fn crossings(&self, way: &[Point], n: usize, frame: Frame, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let mut counts = vec![0; n];
        for w in way.windows(2) {
            let (Some(&p), Some(&q)) = (w.first(), w.get(1)) else { continue };
            let (pu, pv, qu, qv) = (frame.u(p), frame.v(p), frame.u(q), frame.v(q));
            // A row at `v` is crossed when exactly one end lies below it: `lo < v <= hi`.
            let (lo, hi) = (pv.min(qv), pv.max(qv));
            let (from, to) = (self.0.partition_point(|row| row.0 <= lo), self.0.partition_point(|row| row.0 <= hi));
            let rows = self.0.get(from..to).unwrap_or_default();
            meter.charge(1 + rows.len() as u64)?;
            for &(v, a, b, k) in rows {
                let u = pu + (v - pv) / (qv - pv) * (qu - pu);
                if u >= a - 1e-6
                    && u <= b + 1e-6
                    && let Some(count) = counts.get_mut(k)
                {
                    *count += 1;
                }
            }
        }
        Ok(counts)
    }
}

#[cfg(test)]
mod tests;
