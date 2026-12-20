//! EXPERIMENT (x/small-text, `SC_X_SMALL=sections`, never merged): a piece's rows sewn in sections, as C sews
//! a fill's rows.
//!
//! Why: the route over all the rows (`super::route`) sews rows in stretches and travels between them; with
//! `SC_X_SMALL=ends` a small letter's route starts and ends inside the letter, and some of its travel runs
//! over rows it has already sewn, which shows and thickens the letter. C (the other digitizer we compare
//! with) instead groups the rows into sections, sews each section back and forth, goes to the nearest
//! section next, and takes the thread between sections under rows still to sew or round the edge, never
//! over more than a few rows already sewn where another order or way avoids it.
//!
//! The method, in our words:
//!
//! - **Sections.** Rows are taken in order across. A row's segment continues a section when it overlaps,
//!   along the rows, exactly one segment of the row before that is the last of an open section, and that
//!   segment overlaps no other segment of this row. Otherwise it starts a section. A row with no segment,
//!   or a gap in the rows, closes every section.
//! - **Inside a section** the rows are sewn back and forth. From the end of one row to the start of the next
//!   the needle goes straight where that stays in the piece, and otherwise back along the row just sewn to
//!   where the next row lies over it, across, and along the next row to its start (a dogleg), so the join is
//!   all on rows.
//! - **A section can be sewn from any of its 4 corners.** Its start is the start of its first row sewn,
//!   its end the end of its last.
//! - **Ways between sections**: the straight way kept in the piece, and both ways along the ring both ends
//!   lie on. A way's cost is how many rows of the sections already sewn it crosses: up to `FEW_ROWS` count
//!   as hidden, more as seen. The cheapest way is taken: fewest rows seen, then shortest.
//! - **Order**: from the needle (or the first row's start), the section whose start is nearest, each time.
//!   When that order takes a way over rows already sewn, or the piece has to end near a point, every order
//!   is tried (up to `MOST` sections) and the best taken: fewest rows seen, then shortest travel.
//! - **Ending near a point** (`end`): the order ends on a section whose end lies about as near the point as
//!   any (`END_TIE`). The section with the row nearest the point is sewn in 2 halves when that row lies more
//!   than `FEW` rows from both its ends, each half ending at the point's row, so neither half is left by a
//!   line across rows already sewn.

use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::{Exhausted, Meter, Point};

use super::super::clamp::clamp;
use super::super::rings::Rings;
use super::super::rows::{axes, rows};
use super::super::stitches::row_points;
use super::{Layer, extend, joints};
use crate::generators::pull::offset;
use crate::generators::running::along_line;
use crate::normalize::near::key;
use crate::normalize::region::Polygon;

/// A way may cross this many rows already sewn and still count as hidden: about a millimetre at a section's
/// edge (C's count).
const FEW_ROWS: usize = 4;
/// Every order is tried for up to this many sections.
const MOST: usize = 8;
/// Sections whose ends lie within this of the nearest end to the point the piece ends near end about as near
/// it, in millimetres.
const END_TIE: f64 = 1.0;
/// A section is sewn in halves toward the point it ends near when the row nearest the point lies more than
/// this many rows from both its ends.
const FEW: usize = 3;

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

/// The runs of `layer` over `part` sewn in sections from `start`, to end near `end`; `None` where the part
/// has no row, for the usual route to sew.
pub(super) fn sewn(
    part: &Polygon,
    rings: &Rings<'_>,
    layer: &Layer,
    start: Option<Point>,
    end: Option<Point>,
    rng: &mut SplitMix64,
    meter: &mut Meter,
) -> Result<Option<Vec<Vec<Point>>>, Exhausted> {
    let Layer { stitching, travel, pull, .. } = layer;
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

    // Sections, row by row across.
    let mut sections: Vec<Vec<Span>> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut last_across: Option<f64> = None;
    let spacing = stitching.grid.spacing.max(f64::MIN_POSITIVE);
    for row in &found {
        meter.charge(1 + row.segments.len() as u64)?;
        if last_across.is_some_and(|v| (row.across - v).abs() > 1.5 * spacing.max(stitching.grid.end_spacing.unwrap_or(0.0))) {
            open.clear();
        }
        last_across = Some(row.across);
        let spans: Vec<Span> = row
            .segments
            .iter()
            .map(|s| {
                let (ua, ub) = (frame.u(s.start), frame.u(s.end));
                Span { across: row.across, a: ua.min(ub), b: ua.max(ub), start: s.start, end: s.end }
            })
            .collect();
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
        open = now_open;
    }
    if sections.is_empty() {
        return Ok(None);
    }

    // Toward an end point: the section with the row nearest it, in halves where that row is deep inside.
    if let Some(e) = end {
        let (eu, ev) = (frame.u(e), frame.v(e));
        let mut near: Option<(usize, usize, f64)> = None;
        for (si, section) in sections.iter().enumerate() {
            for (ri, span) in section.iter().enumerate() {
                meter.charge(1)?;
                let du = if eu < span.a { span.a - eu } else if eu > span.b { eu - span.b } else { 0.0 };
                let d = du.hypot(ev - span.across);
                if near.is_none_or(|(_, _, best)| d < best) {
                    near = Some((si, ri, d));
                }
            }
        }
        if let Some((si, ri, _)) = near {
            let n = sections.get(si).map_or(0, Vec::len);
            if ri > FEW && n - 1 - ri > FEW {
                if let Some(section) = sections.get_mut(si) {
                    let second = section.split_off(ri + 1);
                    sections.push(second);
                }
            }
        }
    }

    // Each section sewn from each corner: (section, corner) as state 4 * section + corner.
    let n = sections.len();
    let mut states: Vec<Sewn> = Vec::with_capacity(4 * n);
    for section in &sections {
        for corner in 0..4_usize {
            meter.charge(section.len() as u64)?;
            let from_last = corner & 2 != 0;
            let first_back = corner & 1 != 0;
            let order: Vec<&Span> = if from_last { section.iter().rev().collect() } else { section.iter().collect() };
            let rows: Vec<(Span, [Point; 2])> =
                order.iter().enumerate().map(|(j, span)| (**span, lengthened(span, (j % 2 == 0) != first_back))).collect();
            let (Some(first), Some(last)) = (rows.first().map(|r| r.1[0]), rows.last().map(|r| r.1[1])) else { continue };
            let (Some(head), Some(tail)) = (order.first(), order.last()) else { continue };
            let first_raw = if first_back { head.end } else { head.start };
            let last_forward = ((order.len() - 1) % 2 == 0) != first_back;
            let last_raw = if last_forward { tail.end } else { tail.start };
            states.push(Sewn { rows, first, last, first_raw, last_raw });
        }
    }
    if states.len() != 4 * n {
        return Ok(None);
    }
    let state = |s: usize| states.get(s);

    // The ways from the end of state `s` to the start of state `t`: each with its length and how many rows
    // of each section it crosses.
    let ways = |p: Point, q: Point, meter: &mut Meter| -> Result<Vec<(Vec<Point>, f64, Vec<usize>)>, Exhausted> {
        let mut out = Vec::new();
        let mut candidates = vec![clamp(&[p, q], rings, meter)?];
        if let (Some(at_p), Some(at_q)) = (rings.locate(p, |_| true, meter)?, rings.locate(q, |_| true, meter)?)
            && at_p.ring == at_q.ring
        {
            for forwards in [true, false] {
                let mut way = vec![p];
                way.extend(rings.way(at_p.ring, at_p.at, at_q.at, forwards, meter)?);
                way.push(q);
                candidates.push(way);
            }
        }
        for way in candidates {
            if way.len() < 2 {
                continue;
            }
            let length: f64 = way.windows(2).map(|w| w.first().zip(w.get(1)).map_or(0.0, |(a, b)| a.distance(*b))).sum();
            let mut crossed = Vec::with_capacity(n);
            for section in 0..n {
                crossed.push(crossings(&way, state(4 * section).map_or(&[][..], |s| &s.rows[..]), frame, meter)?);
            }
            out.push((way, length, crossed));
        }
        Ok(out)
    };
    // The best of `ways` with the sections in `done` sewn: (rows seen past the few, length, which way).
    let best = |found: &[(Vec<Point>, f64, Vec<usize>)], done: u64| -> Option<(usize, f64, usize)> {
        found
            .iter()
            .enumerate()
            .map(|(i, (_, length, crossed))| {
                let seen: usize = crossed.iter().enumerate().filter(|(k, _)| done >> k & 1 == 1).map(|(_, c)| c).sum();
                (if seen > FEW_ROWS { seen } else { 0 }, *length, i)
            })
            .min_by(|x, y| x.0.cmp(&y.0).then(x.1.total_cmp(&y.1)))
    };
    let here0 = start.or_else(|| sections.first().and_then(|s| s.first()).map(|s| s.start));
    let first_cost = |t: usize| here0.zip(state(t)).map_or(0.0, |(h, s)| h.distance(s.first));

    // Which states an order may end on.
    let last_ok: Vec<bool> = match end {
        None => vec![true; 4 * n],
        Some(e) => {
            let nearest = states.iter().map(|s| s.last.distance(e)).fold(f64::INFINITY, f64::min);
            states.iter().map(|s| s.last.distance(e) <= nearest + END_TIE).collect()
        }
    };

    // The usual order: the nearest start each time.
    let greedy = |meter: &mut Meter| -> Result<(Vec<usize>, usize, f64), Exhausted> {
        let mut here = here0;
        let (mut done, mut order, mut seen, mut length) = (0_u64, Vec::with_capacity(n), 0, 0.0);
        while order.len() < n {
            meter.charge(4 * n as u64)?;
            let left = n - order.len();
            let pick = (0..4 * n)
                .filter(|&t| done >> (t / 4) & 1 == 0)
                .filter(|&t| left > 1 || last_ok.get(t).copied().unwrap_or(true))
                .min_by(|&a, &b| {
                    let d = |t: usize| here.zip(state(t)).map_or(0.0, |(h, s)| h.distance(s.first));
                    d(a).total_cmp(&d(b))
                });
            let Some(t) = pick else { break };
            match (order.last().and_then(|&s| state(s)), state(t)) {
                (Some(from), Some(to)) => {
                    let found = ways(from.last_raw, to.first_raw, meter)?;
                    if let Some((over, l, _)) = best(&found, done) {
                        seen += over;
                        length += l;
                    }
                }
                _ => length += first_cost(t),
            }
            done |= 1 << (t / 4);
            here = state(t).map(|s| s.last);
            order.push(t);
        }
        Ok((order, seen, length))
    };
    let (mut order, seen, _) = greedy(meter)?;
    if n <= MOST && n >= 2 && (seen > 0 || end.is_some()) {
        // Every order: the best way to have sewn each set of sections, ending on each state.
        let mut found_ways: Vec<Vec<(Vec<Point>, f64, Vec<usize>)>> = vec![Vec::new(); 16 * n * n];
        for s in 0..4 * n {
            for t in 0..4 * n {
                if s / 4 == t / 4 {
                    continue;
                }
                if let (Some(a), Some(b), Some(slot)) = (state(s), state(t), found_ways.get_mut(s * 4 * n + t)) {
                    *slot = ways(a.last_raw, b.first_raw, meter)?;
                }
            }
        }
        let full = (1_u64 << n) - 1;
        let size = usize::try_from(full + 1).unwrap_or(0) * 4 * n;
        let mut table: Vec<Option<((usize, f64), usize)>> = vec![None; size];
        let index = |done: u64, s: usize| usize::try_from(done).unwrap_or(usize::MAX).saturating_mul(4 * n).saturating_add(s);
        for t in 0..4 * n {
            if let Some(slot) = table.get_mut(index(1 << (t / 4), t)) {
                *slot = Some(((0, first_cost(t)), usize::MAX));
            }
        }
        let less = |a: (usize, f64), b: (usize, f64)| a.0 < b.0 || (a.0 == b.0 && a.1 < b.1);
        for done in 1..=full {
            for s in 0..4 * n {
                let Some(((over, length), _)) = table.get(index(done, s)).copied().flatten() else { continue };
                for t in (0..4 * n).filter(|&t| done >> (t / 4) & 1 == 0) {
                    meter.charge(1)?;
                    let Some(found) = found_ways.get(s * 4 * n + t) else { continue };
                    let step = best(found, done).map_or((usize::MAX / 4, f64::INFINITY), |(o, l, _)| (o, l));
                    let next = (over.saturating_add(step.0), length + step.1);
                    if let Some(slot) = table.get_mut(index(done | 1 << (t / 4), t))
                        && slot.is_none_or(|(c, _)| less(next, c))
                    {
                        *slot = Some((next, s));
                    }
                }
            }
        }
        let finish = (0..4 * n)
            .filter(|&t| last_ok.get(t).copied().unwrap_or(false))
            .filter_map(|t| table.get(index(full, t)).copied().flatten().map(|(c, _)| (t, c)))
            .reduce(|a, b| if less(b.1, a.1) { b } else { a });
        if let Some((mut at, _)) = finish {
            let mut back = Vec::with_capacity(n);
            let mut done = full;
            while at != usize::MAX && back.len() < n {
                back.push(at);
                let Some((_, before)) = table.get(index(done, at)).copied().flatten() else { break };
                done &= !(1 << (at / 4));
                at = before;
            }
            back.reverse();
            if back.len() == n {
                order = back;
            }
        }
    }

    // Sew them.
    let mut run: Vec<Point> = Vec::new();
    let mut done = 0_u64;
    for (k, &s) in order.iter().enumerate() {
        let Some(sewn) = state(s) else { continue };
        if let Some(before) = k.checked_sub(1).and_then(|i| order.get(i)).and_then(|&p| state(p)) {
            let found = ways(before.last_raw, sewn.first_raw, meter)?;
            if let Some((_, _, i)) = best(&found, done)
                && let Some((way, ..)) = found.get(i)
            {
                let mut way = way.clone();
                if let Some(f) = way.first_mut() {
                    *f = before.last;
                }
                if let Some(l) = way.last_mut() {
                    *l = sewn.first;
                }
                extend(&mut run, along_line(&way, travel.length, travel.tolerance, travel.min_stitch, meter)?);
            }
        }
        for (j, (span, [from, to])) in sewn.rows.iter().enumerate() {
            if j > 0
                && let Some((prev, [_, ended])) = sewn.rows.get(j - 1)
            {
                let join = joined(prev, *ended, span, *from, rings, frame, meter)?;
                extend(&mut run, along_line(&join, travel.length, travel.tolerance, travel.min_stitch, meter)?);
            }
            extend(&mut run, row_points(*from, *to, stitching, rng, meter)?);
        }
        done |= 1 << (s / 4);
    }
    Ok(Some(vec![run]))
}

/// The way from `ended`, the end of row `prev`, to `from`, the start of the next row `next` of the section:
/// straight where that stays in the piece, else back along `prev` to where `next` lies over it, across, and
/// along `next` to its start.
#[allow(clippy::too_many_arguments)] // EXPERIMENT
fn joined(prev: &Span, ended: Point, next: &Span, from: Point, rings: &Rings<'_>, frame: Frame, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    // From just inside the outline: a row's ends are lengthened past it.
    let inset = |span: &Span, p: Point| {
        let u = frame.u(p).clamp(span.a, span.b);
        let eps = 0.1_f64.min((span.b - span.a) * 0.25);
        let u = if (u - span.a).abs() < (u - span.b).abs() { u + eps } else { u - eps };
        frame.point(u, span.across)
    };
    if let (Some(a), Some(b)) = (inset(prev, ended), inset(next, from)) {
        let mut inside = true;
        for k in 1..4 {
            if !rings.covers(a.lerp(b, f64::from(k) / 4.0), meter)? {
                inside = false;
                break;
            }
        }
        if inside {
            return Ok(vec![ended, from]);
        }
    }
    let u = frame.u(ended).clamp(next.a, next.b);
    let mut way = vec![ended];
    way.extend(frame.point(u, prev.across));
    way.extend(frame.point(u, next.across));
    way.push(from);
    Ok(way)
}

/// How many of the sewn `rows` (each with its ends as sewn) the polyline `way` crosses.
fn crossings(way: &[Point], rows: &[(Span, [Point; 2])], frame: Frame, meter: &mut Meter) -> Result<usize, Exhausted> {
    let mut count = 0;
    for w in way.windows(2) {
        let (Some(&p), Some(&q)) = (w.first(), w.get(1)) else { continue };
        meter.charge(1 + rows.len() as u64)?;
        let (pu, pv, qu, qv) = (frame.u(p), frame.v(p), frame.u(q), frame.v(q));
        for (span, [s, e]) in rows {
            let v = span.across;
            if (pv < v) == (qv < v) {
                continue;
            }
            let t = (v - pv) / (qv - pv);
            let u = pu + t * (qu - pu);
            let (lo, hi) = (frame.u(*s).min(frame.u(*e)), frame.u(*s).max(frame.u(*e)));
            if u >= lo - 1e-6 && u <= hi + 1e-6 {
                count += 1;
            }
        }
    }
    Ok(count)
}
