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
//!   or a gap in the rows, closes every section. C leaves out segments narrower than 0.3 mm; here they are
//!   sewn, since a rows piece is often a narrow part of a letter whose rows are all that short (tried: it
//!   left 8 % of the cloth bare).
//! - **Under the rows still to sew**: where the straight way and the ways along the ring cross more than
//!   `FEW_ROWS` rows already sewn, a way over a grid of the piece kept off the rows already sewn
//!   (`Grid::under`); where that crosses more too, C cuts the thread; here the way over the fewest rows
//!   already sewn is taken (a cut inside a letter is sewn straight across by assembly when short).
//! - **Inside a section** the rows are sewn back and forth. From the end of one row to the start of the next
//!   the needle goes straight where that stays in the piece, and otherwise back along the row just sewn to
//!   where the next row lies over it, across, and along the next row to its start (a dogleg), so the join is
//!   all on rows.
//! - **A section can be sewn from any of its 4 corners.** Its start is the start of its first row sewn,
//!   its end the end of its last.
//! - **Ways between sections**: the straight way kept in the piece, and both ways along the ring both ends
//!   lie on. A way's cost is how many rows of the sections already sewn it crosses: up to `FEW_ROWS` count
//!   as hidden, more as seen. The cheapest way is taken: fewest rows seen, then shortest.
//! - **Order**: from the needle (or the first row's start), the section whose start is nearest, each time,
//!   among those whose way in crosses no more than `FEW_ROWS` rows already sewn where there are any.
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
/// With `near` (`SC_X_SMALL=...,near`, a piece that is no glyph's): sections whose start lies within this of
/// the nearest start to the needle, and whose end lies within this of the nearest end to the point, start and
/// end about as near, in millimetres; and the section with the row nearest either point is sewn in halves
/// whenever that row is not one of its ends.
const NEAR_TIE: f64 = 0.3;
/// With `near`: a lead-in is laid where the first section's start lies farther from the needle than the outline's
/// nearest point by more than this, in millimetres.
const LEAD: f64 = 0.3;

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
///
/// With `near` on for the piece (`crate::x_small::near`), the order is first held to start on a section near
/// the needle and end on one near `end` ([`NEAR_TIE`]); where that order has to take a way over rows already
/// sewn and the order without it takes fewer, the order without it is sewn: no travel is laid on top of sewn
/// rows to reach an end.
pub(super) fn sewn(
    part: &Polygon,
    rings: &Rings<'_>,
    layer: &Layer,
    start: Option<Point>,
    end: Option<Point>,
    rng: &mut SplitMix64,
    meter: &mut Meter,
) -> Result<Option<Vec<Vec<Point>>>, Exhausted> {
    if !(crate::x_small::near() && (start.is_some() || end.is_some())) {
        return Ok(sewn_as(part, rings, layer, start, end, (false, false), rng, meter)?.map(|(runs, _)| runs));
    }
    let mut tight_rng = rng.clone();
    let Some((tight, tight_over)) = sewn_as(part, rings, layer, start, end, (true, true), &mut tight_rng, meter)? else { return Ok(None) };
    if tight_over > 0 {
        let mut loose_rng = rng.clone();
        if let Some((loose, loose_over)) = sewn_as(part, rings, layer, start, end, (false, true), &mut loose_rng, meter)?
            && loose_over < tight_over
        {
            *rng = loose_rng;
            return Ok(Some(loose));
        }
    }
    *rng = tight_rng;
    Ok(Some(tight))
}

/// [`sewn`], held to start and end near (`near`) or as round 2 built it, with a lead-in (`lead`) or not; with the runs, how many ways over rows
/// already sewn it took.
#[allow(clippy::too_many_arguments)] // EXPERIMENT
fn sewn_as(
    part: &Polygon,
    rings: &Rings<'_>,
    layer: &Layer,
    start: Option<Point>,
    end: Option<Point>,
    (near, lead): (bool, bool),
    rng: &mut SplitMix64,
    meter: &mut Meter,
) -> Result<Option<(Vec<Vec<Point>>, usize)>, Exhausted> {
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
            // (C leaves out a segment narrower than half the spacing and 0.3 mm, "too narrow to sew"; here a
            // rows piece is often a narrow part of a letter, whose rows are all that short, so all are sewn.)
            .collect();
        if spans.is_empty() {
            open.clear();
            continue;
        }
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
    if std::env::var("SC_X_SECTIONS_DEBUG").is_ok() {
        let all: Vec<f64> = found.iter().flat_map(|r| r.segments.iter().map(|s| s.start.distance(s.end))).collect();
        let kept: usize = sections.iter().map(Vec::len).sum();
        eprintln!("x_sections: angle {} spacing {} rows {} segments {} kept {kept} lengths {:?}", stitching.grid.angle, stitching.grid.spacing, found.len(), all.len(), all.iter().take(12).map(|l| (l * 100.0).round() / 100.0).collect::<Vec<_>>());
    }
    if sections.is_empty() {
        return Ok(None);
    }

    // Toward an end point: the section with the row nearest it, in halves where that row is deep inside. With
    // `near`, likewise from the needle, and in halves wherever that row is not an end of its section.
    let few = if near { 0 } else { FEW };
    let toward: Vec<(Point, bool)> = end.map(|e| (e, true)).into_iter().chain(start.filter(|_| near).map(|s| (s, false))).collect();
    for (e, ends_here) in toward {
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
            // Ending here, the first half ends on the row; starting here, the second half starts on it.
            let at = if ends_here { ri + 1 } else { ri };
            if ri > few && n - 1 - ri > few && at > 0 && at < n {
                if let Some(section) = sections.get_mut(si) {
                    let second = section.split_off(at);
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
            let tie = if near { NEAR_TIE } else { END_TIE };
            states.iter().map(|s| s.last.distance(e) <= nearest + tie).collect()
        }
    };
    // Which states an order may start on: with `near`, those starting about as near the needle as any.
    let first_ok: Vec<bool> = match start.filter(|_| near) {
        None => vec![true; 4 * n],
        Some(p) => {
            let nearest = states.iter().map(|s| s.first.distance(p)).fold(f64::INFINITY, f64::min);
            states.iter().map(|s| s.first.distance(p) <= nearest + NEAR_TIE).collect()
        }
    };

    // The usual order: the nearest start each time.
    let greedy = |meter: &mut Meter| -> Result<(Vec<usize>, usize, f64), Exhausted> {
        let mut here = here0;
        let (mut done, mut order, mut seen, mut length) = (0_u64, Vec::with_capacity(n), 0, 0.0);
        while order.len() < n {
            meter.charge(4 * n as u64)?;
            let left = n - order.len();
            // Toward an end point, the sections that can end near it are kept for last (as C keeps its
            // sections sewn toward the exit), and the last one sewn ends near it where it can.
            let finals = |t: usize| (0..4).any(|c| last_ok.get(4 * (t / 4) + c).copied().unwrap_or(false));
            let others_left = (0..n).any(|k| done >> k & 1 == 0 && !finals(4 * k));
            // Each state still to sew by the rows already sewn its way in crosses past the few (none for the
            // first), then by how near its start is: the nearest section next whose way in is hidden.
            let mut keyed: Vec<(usize, usize, f64)> = Vec::new();
            for t in (0..4 * n).filter(|&t| done >> (t / 4) & 1 == 0) {
                let near = here.zip(state(t)).map_or(0.0, |(h, s)| h.distance(s.first));
                let over = match (order.last().and_then(|&s| state(s)), state(t)) {
                    (Some(from), Some(to)) => best(&ways(from.last_raw, to.first_raw, meter)?, done).map_or(usize::MAX / 4, |(o, ..)| o),
                    _ => 0,
                };
                keyed.push((t, over, near));
            }
            let opening = order.is_empty();
            let nearest = |keep: &dyn Fn(usize) -> bool| {
                let by = |a: &&(usize, usize, f64), b: &&(usize, usize, f64)| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2));
                // With `near`, the first section sewn is one that starts near the needle where any can.
                let first = |t: usize| !opening || first_ok.get(t).copied().unwrap_or(false);
                keyed
                    .iter()
                    .filter(|(t, ..)| keep(*t) && first(*t))
                    .min_by(by)
                    .or_else(|| keyed.iter().filter(|(t, ..)| keep(*t)).min_by(by))
                    .map(|(t, ..)| *t)
            };
            let pick = if end.is_none() {
                nearest(&|_| true)
            } else if others_left {
                nearest(&|t| !finals(t))
            } else if left == 1 {
                nearest(&|t| last_ok.get(t).copied().unwrap_or(false)).or_else(|| nearest(&|_| true))
            } else {
                nearest(&|_| true)
            };
            // (Every section is sewn: no pick only when none is left.)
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
    if n <= MOST && n >= 2 && (seen > 0 || end.is_some() || (near && start.is_some())) {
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
        for t in (0..4 * n).filter(|&t| first_ok.get(t).copied().unwrap_or(false)) {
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
    let mut grid = Grid::new(part, &frame, stitching.grid.spacing);
    let (mut runs, mut cuts) = (Vec::new(), 0_usize);
    let mut run: Vec<Point> = Vec::new();
    // With `near` (round 6, item 3): where the first section starts farther from the needle than the outline does, a
    // lead-in from the outline point nearest the needle to the first row's start, inside the piece under rows of its
    // own still to sew (none is sewn yet), as main's route starts at that point.
    if lead
        && let Some(needle) = start
        && let Some(first) = order.first().and_then(|&s| state(s))
    {
        let rings_of: Vec<&[Point]> = part.rings().collect();
        let entry = if rings.covers(needle, meter)? {
            Some(needle)
        } else {
            crate::normalize::near::nearest_to_point(&rings_of, needle, meter)?.map(|(on, _)| on)
        };
        if std::env::var("SC_X_SECTIONS_DEBUG").is_ok() {
            eprintln!("x_sections lead: needle to first {:.2}, to entry {:?}", needle.distance(first.first), entry.map(|e| (needle.distance(e) * 100.0).round() / 100.0));
        }
        if let Some(entry) = entry
            && needle.distance(first.first) > needle.distance(entry) + LEAD
            && let Some(mut way) = grid.under(entry, first.first_raw, &[], rings, meter)?
        {
            if let Some(f) = way.first_mut() {
                *f = entry;
            }
            if let Some(l) = way.last_mut() {
                *l = first.first;
            }
            extend(&mut run, along_line(&way, travel.length, travel.tolerance, travel.min_stitch, meter)?);
        }
    }
    let mut done = 0_u64;
    for (k, &s) in order.iter().enumerate() {
        let Some(sewn) = state(s) else { continue };
        if let Some(before) = k.checked_sub(1).and_then(|i| order.get(i)).and_then(|&p| state(p)) {
            let mut found = ways(before.last_raw, sewn.first_raw, meter)?;
            let mut pick = best(&found, done);
            if pick.is_none_or(|(over, ..)| over > 0) {
                // Under the rows still to sew: a way over the piece kept off the rows already sewn.
                let sewn_rows: Vec<(Span, [Point; 2])> = (0..n)
                    .filter(|k| done >> k & 1 == 1)
                    .filter_map(|k| state(4 * k))
                    .flat_map(|st| st.rows.iter().copied())
                    .collect();
                if let Some(way) = grid.under(before.last_raw, sewn.first_raw, &sewn_rows, rings, meter)? {
                    let length: f64 = way.windows(2).map(|w| w.first().zip(w.get(1)).map_or(0.0, |(a, b)| a.distance(*b))).sum();
                    let mut crossed = Vec::with_capacity(n);
                    for section in 0..n {
                        crossed.push(crossings(&way, state(4 * section).map_or(&[][..], |s| &s.rows[..]), frame, meter)?);
                    }
                    found.push((way, length, crossed));
                    pick = best(&found, done);
                }
            }
            if pick.is_some_and(|(over, ..)| over > 0) && crate::x_small::on("cut") {
                // (`SC_X_SMALL=...,cut`: C's cut, a run of its own from here.)
                cuts += 1;
                runs.push(std::mem::take(&mut run));
                pick = None;
            } else if pick.is_some_and(|(over, ..)| over > 0) {
                // No way off the rows already sewn. C cuts the thread here; assembly here would sew a cut this
                // short straight across, often outside the letter (tried: a c closed into an o), so the way
                // over the fewest rows already sewn is taken instead, inside the piece.
                cuts += 1;
            }
            if let Some((_, _, i)) = pick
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
    runs.push(run);
    if std::env::var("SC_X_SECTIONS_DEBUG").is_ok() {
        eprintln!("x_sections: {n} sections, order {order:?}, ways over sewn rows {cuts}, near {near}");
    }
    Ok(Some((runs, cuts)))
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

/// Cells this big at least, in millimetres, for the way under the rows still to sew.
const CELL: f64 = 0.1;
/// And no more cells than this in a piece.
const MOST_CELLS: f64 = 60_000.0;
/// What a step onto a cell under rows already sewn costs, times its length.
const ON_SEWN: f64 = 50.0;

/// The piece as a grid of cells in its rows' frame (rows of cells along the rows), for the way under the rows
/// still to sew. Which cells lie in the piece is found when first needed.
struct Grid<'p> {
    part: &'p Polygon,
    frame: Frame,
    spacing: f64,
    u0: f64,
    v0: f64,
    cell: f64,
    w: usize,
    h: usize,
    inside: Option<Vec<bool>>,
}

impl<'p> Grid<'p> {
    fn new(part: &'p Polygon, frame: &Frame, spacing: f64) -> Grid<'p> {
        let us = part.outline.iter().map(|&p| frame.u(p));
        let vs = part.outline.iter().map(|&p| frame.v(p));
        let (u0, u1) = us.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), u| (a.min(u), b.max(u)));
        let (v0, v1) = vs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
        let (bw, bh) = ((u1 - u0).max(CELL), (v1 - v0).max(CELL));
        let cell = CELL.max((bw * bh / MOST_CELLS).sqrt());
        let (w, h) = ((bw / cell).ceil() as usize + 3, (bh / cell).ceil() as usize + 3);
        Grid { part, frame: *frame, spacing, u0: u0 - cell, v0: v0 - cell, cell, w, h, inside: None }
    }

    fn centre(&self, c: usize) -> (f64, f64) {
        let (i, j) = (c % self.w.max(1), c / self.w.max(1));
        (self.u0 + (i as f64 + 0.5) * self.cell, self.v0 + (j as f64 + 0.5) * self.cell)
    }

    fn at(&self, u: f64, v: f64) -> Option<usize> {
        let (i, j) = (((u - self.u0) / self.cell).floor(), ((v - self.v0) / self.cell).floor());
        if i < 0.0 || j < 0.0 || i >= self.w as f64 || j >= self.h as f64 {
            return None;
        }
        Some(j as usize * self.w + i as usize)
    }

    /// The way from `p` to `q` over the cells in the piece, steps onto cells under `sewn` rows costing
    /// `ON_SEWN` times more, straightened where a straight stitch crosses no more of those rows; `None` where
    /// no way joins them.
    fn under(&mut self, p: Point, q: Point, sewn: &[(Span, [Point; 2])], rings: &Rings<'_>, meter: &mut Meter) -> Result<Option<Vec<Point>>, Exhausted> {
        let count = self.w.saturating_mul(self.h);
        if self.inside.is_none() {
            let mut inside = Vec::with_capacity(count);
            for c in 0..count {
                meter.charge(1)?;
                let (u, v) = self.centre(c);
                inside.push(match self.frame.point(u, v) {
                    Some(pt) => rings.covers(pt, meter)?,
                    None => false,
                });
            }
            self.inside = Some(inside);
        }
        let Some(inside) = self.inside.as_ref() else { return Ok(None) };
        // Cells under rows already sewn.
        let mut on = vec![false; count];
        let half = 0.5 * self.spacing;
        for (span, [s, e]) in sewn {
            let (lo, hi) = (self.frame.u(*s).min(self.frame.u(*e)), self.frame.u(*s).max(self.frame.u(*e)));
            let j0 = ((span.across - half - self.v0) / self.cell).floor().max(0.0) as usize;
            let j1 = (((span.across + half - self.v0) / self.cell).ceil().max(0.0) as usize).min(self.h);
            let i0 = ((lo - self.u0) / self.cell).floor().max(0.0) as usize;
            let i1 = (((hi - self.u0) / self.cell).ceil().max(0.0) as usize).min(self.w);
            for j in j0..j1 {
                meter.charge(1 + (i1.saturating_sub(i0)) as u64)?;
                for i in i0..i1 {
                    if let Some(c) = on.get_mut(j * self.w + i) {
                        *c = true;
                    }
                }
            }
        }
        // The cells in the piece nearest the 2 ends (they lie on its outline, or just past it).
        let snap = |pt: Point| -> Option<usize> {
            let (u, v) = (self.frame.u(pt), self.frame.v(pt));
            let start = self.at(u, v)?;
            if inside.get(start).copied().unwrap_or(false) {
                return Some(start);
            }
            let (ci, cj) = ((start % self.w) as i64, (start / self.w) as i64);
            let mut best: Option<(f64, usize)> = None;
            for dj in -3_i64..=3 {
                for di in -3_i64..=3 {
                    let (i, j) = (ci + di, cj + dj);
                    if i < 0 || j < 0 || i >= self.w as i64 || j >= self.h as i64 {
                        continue;
                    }
                    let c = j as usize * self.w + i as usize;
                    if inside.get(c).copied().unwrap_or(false) {
                        let (cu, cv) = self.centre(c);
                        let d = (cu - u).hypot(cv - v);
                        if best.is_none_or(|(b, _)| d < b) {
                            best = Some((d, c));
                        }
                    }
                }
            }
            best.map(|(_, c)| c)
        };
        let (Some(from), Some(to)) = (snap(p), snap(q)) else { return Ok(None) };
        // The cheapest way over the cells (8 neighbours).
        let mut cost = vec![f64::INFINITY; count];
        let mut came = vec![usize::MAX; count];
        let mut heap = std::collections::BinaryHeap::new();
        if let Some(c) = cost.get_mut(from) {
            *c = 0.0;
        }
        heap.push((std::cmp::Reverse(0_u64), from));
        let w = self.w as i64;
        while let Some((std::cmp::Reverse(bits), c)) = heap.pop() {
            meter.charge(1)?;
            let here = f64::from_bits(bits);
            if cost.get(c).is_none_or(|&k| here > k) {
                continue;
            }
            if c == to {
                break;
            }
            let (ci, cj) = ((c % self.w) as i64, (c / self.w) as i64);
            for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (i, j) = (ci + di, cj + dj);
                if i < 0 || j < 0 || i >= w || j >= self.h as i64 {
                    continue;
                }
                let d = j as usize * self.w + i as usize;
                if !inside.get(d).copied().unwrap_or(false) {
                    continue;
                }
                let step = if di != 0 && dj != 0 { std::f64::consts::SQRT_2 } else { 1.0 } * self.cell;
                let k = here + step * if on.get(d).copied().unwrap_or(false) { ON_SEWN } else { 1.0 };
                if let Some(old) = cost.get_mut(d)
                    && k < *old
                {
                    *old = k;
                    if let Some(back) = came.get_mut(d) {
                        *back = c;
                    }
                    heap.push((std::cmp::Reverse(k.to_bits()), d));
                }
            }
        }
        if cost.get(to).is_none_or(|k| !k.is_finite()) {
            return Ok(None);
        }
        let mut cells = vec![to];
        let mut at = to;
        while at != from {
            meter.charge(1)?;
            let Some(&back) = came.get(at) else { return Ok(None) };
            if back == usize::MAX || cells.len() > count {
                return Ok(None);
            }
            cells.push(back);
            at = back;
        }
        cells.reverse();
        let mut pts: Vec<Point> = vec![p];
        pts.extend(cells.iter().filter_map(|&c| {
            let (u, v) = self.centre(c);
            self.frame.point(u, v)
        }));
        pts.push(q);
        // Straightened: from each point, as far on as a straight stitch stays in the piece and crosses no more
        // rows already sewn than the cells' way did.
        let mut kept = vec![p];
        let mut i = 0;
        while i + 1 < pts.len() {
            let mut j = (i + 200).min(pts.len() - 1);
            while j > i + 1 {
                meter.charge(1)?;
                let (Some(&a), Some(&b)) = (pts.get(i), pts.get(j)) else { break };
                let along = pts.get(i..=j).unwrap_or(&[]);
                let straight = crossings(&[a, b], sewn, self.frame, meter)?;
                if straight <= crossings(along, sewn, self.frame, meter)? {
                    let mut ok = true;
                    let steps = ((a.distance(b) / self.cell).ceil() as usize).max(2);
                    for k in 1..steps {
                        if !rings.covers(a.lerp(b, k as f64 / steps as f64), meter)? {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        break;
                    }
                }
                j -= 1;
            }
            if let Some(&b) = pts.get(j) {
                kept.push(b);
            }
            i = j;
        }
        let _ = self.part;
        Ok(Some(kept))
    }
}
