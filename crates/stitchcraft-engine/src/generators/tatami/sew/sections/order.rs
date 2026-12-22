//! The order a piece's sections are sewn in (`super`): from the needle the nearest section whose way in is
//! hidden, each time, and where that crosses rows already sewn or ends far from the point the piece ends near,
//! every order of up to [`MOST`] sections, the best kept. A state is a section sewn from one of its 4 corners,
//! numbered `4 * section + corner`; the sections sewn are the bits of a 64-bit word.

use std::cell::RefCell;
use std::collections::BTreeMap;

use stitchcraft_core::{Exhausted, Meter, Point};

use super::super::super::clamp::clamp;
use super::super::super::rings::{Place, Rings};
use super::{Bands, FEW_ROWS, Found, Frame, Sewn};
use crate::normalize::near::key;

/// Every order is tried for up to this many sections.
pub(super) const MOST: usize = 7;

/// The ways found between 2 points, by the points.
type Memo = RefCell<BTreeMap<[(u64, u64); 2], Vec<Found>>>;

/// A way's cost with the sections `done` sewn: the rows already sewn it crosses past the few, and its length.
type Cost = (usize, f64);

/// Whether section `k` is among the sections `done`, a bit each.
pub(super) fn has(done: u64, k: usize) -> bool {
    done >> k & 1 == 1
}

/// The sections `done` and section `k`.
pub(super) fn with(done: u64, k: usize) -> u64 {
    done | 1 << k
}

/// The best of `found`, the ways between 2 states, with the sections in `done` sewn: the rows already sewn it
/// crosses past [`FEW_ROWS`] (none up to them), its length, and which of them; fewest rows, then shortest.
pub(super) fn best(found: &[Found], done: u64) -> Option<(usize, f64, usize)> {
    found
        .iter()
        .enumerate()
        .map(|(i, (_, length, crossed))| {
            let seen: usize = crossed.iter().enumerate().filter(|(k, _)| has(done, *k)).map(|(_, c)| c).sum();
            (if seen > FEW_ROWS { seen } else { 0 }, *length, i)
        })
        .min_by(|x, y| x.0.cmp(&y.0).then(x.1.total_cmp(&y.1)))
}

/// Whether the cost `a` is less than `b`: fewer rows seen, then shorter.
pub(super) fn less(a: Cost, b: Cost) -> bool {
    a.0 < b.0 || (a.0 == b.0 && a.1 < b.1)
}

/// What ordering a piece's sections knows.
pub(super) struct Order<'a> {
    /// Each state: each section sewn from each of its corners.
    pub(super) states: &'a [Sewn],
    /// How many sections there are.
    pub(super) n: usize,
    pub(super) frame: Frame,
    pub(super) rings: &'a Rings<'a>,
    /// The sections' rows as sewn, for counting the rows a way crosses.
    pub(super) bands: &'a Bands,
    /// Where the needle is, or the first row's start.
    pub(super) here: Option<Point>,
    /// Whether the piece has to end near a point.
    pub(super) toward: bool,
    /// Whether an order may end on each state: with an end point, the states whose end lies about as near it
    /// as any.
    pub(super) last_ok: Vec<bool>,
    /// Where each point asked for lies on the rings, found once.
    pub(super) places: RefCell<BTreeMap<(u64, u64), Option<Place>>>,
    /// The ways between 2 points, found once: an order asks for the same pair many times, and the states of a
    /// section of one row share their ends.
    pub(super) memo: Memo,
}

impl Order<'_> {
    fn state(&self, s: usize) -> Option<&Sewn> {
        self.states.get(s)
    }

    fn may_end(&self, t: usize) -> bool {
        self.last_ok.get(t).copied().unwrap_or(false)
    }

    /// Where `p` lies on the rings.
    fn place(&self, p: Point, meter: &mut Meter) -> Result<Option<Place>, Exhausted> {
        if let Some(found) = self.places.borrow().get(&key(p)) {
            return Ok(*found);
        }
        let found = self.rings.locate(p, |_| true, meter)?;
        self.places.borrow_mut().insert(key(p), found);
        Ok(found)
    }

    /// The ways from `p` to `q`: straight kept inside, and both ways along the ring both lie on, each with its
    /// length and the rows of each section it crosses.
    fn ways(&self, p: Point, q: Point, meter: &mut Meter) -> Result<Vec<Found>, Exhausted> {
        let mut candidates = vec![clamp(&[p, q], self.rings, meter)?];
        if let (Some(at_p), Some(at_q)) = (self.place(p, meter)?, self.place(q, meter)?)
            && at_p.ring == at_q.ring
        {
            for forwards in [true, false] {
                let mut way = vec![p];
                way.extend(self.rings.way(at_p.ring, at_p.at, at_q.at, forwards, meter)?);
                way.push(q);
                candidates.push(way);
            }
        }
        let mut out = Vec::with_capacity(candidates.len());
        for way in candidates.into_iter().filter(|way| way.len() >= 2) {
            out.push(self.found(way, meter)?);
        }
        Ok(out)
    }

    /// `way` with its length and the rows of each section it crosses.
    pub(super) fn found(&self, way: Vec<Point>, meter: &mut Meter) -> Result<Found, Exhausted> {
        let length: f64 = way.windows(2).map(|w| w.first().zip(w.get(1)).map_or(0.0, |(a, b)| a.distance(*b))).sum();
        let crossed = self.bands.crossings(&way, self.n, self.frame, meter)?;
        Ok((way, length, crossed))
    }

    /// The ways from the end of state `s` to the start of state `t`.
    pub(super) fn between(&self, s: usize, t: usize, meter: &mut Meter) -> Result<Vec<Found>, Exhausted> {
        let (Some(a), Some(b)) = (self.state(s), self.state(t)) else { return Ok(Vec::new()) };
        let pair = [key(a.last_raw), key(b.first_raw)];
        let kept = |pair: &[(u64, u64); 2]| self.memo.borrow().get(pair).cloned();
        if let Some(found) = kept(&pair) {
            return Ok(found);
        }
        // The way back is the way there reversed, as long and across the same rows.
        let found = match kept(&[pair[1], pair[0]]) {
            Some(back) => back.into_iter().map(|(way, length, crossed)| (way.into_iter().rev().collect(), length, crossed)).collect(),
            None => self.ways(a.last_raw, b.first_raw, meter)?,
        };
        self.memo.borrow_mut().insert(pair, found.clone());
        Ok(found)
    }

    /// How far the first state `t` starts from where the needle is.
    fn first_cost(&self, t: usize) -> f64 {
        self.here.zip(self.state(t)).map_or(0.0, |(h, s)| h.distance(s.first))
    }

    /// The order the sections are sewn in, as the module's docs say.
    pub(super) fn chosen(&self, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let (order, seen) = self.greedy(meter)?;
        // Every order is tried only where the nearest-next order crosses rows already sewn, or toward an end
        // point ends on a section that can't end near it.
        let ends_far = self.toward && order.last().is_none_or(|&t| !self.may_end(t));
        if (2..=MOST).contains(&self.n) && (seen > 0 || ends_far) {
            return Ok(self.every(meter)?.unwrap_or(order));
        }
        Ok(order)
    }

    /// The nearest-next order, and the rows already sewn its ways cross past the few.
    pub(super) fn greedy(&self, meter: &mut Meter) -> Result<(Vec<usize>, usize), Exhausted> {
        let n = self.n;
        let mut here = self.here;
        let (mut done, mut order, mut seen) = (0_u64, Vec::with_capacity(n), 0);
        for _ in 0..n {
            meter.charge(4 * n as u64)?;
            // (Every section is sewn: no pick only when none is left.)
            let Some(t) = self.next(here, &order, done, meter)? else { break };
            if let Some(&s) = order.last()
                && let Some((over, ..)) = best(&self.between(s, t, meter)?, done)
            {
                seen += over;
            }
            done = with(done, t / 4);
            here = self.state(t).map(|s| s.last);
            order.push(t);
        }
        Ok((order, seen))
    }

    /// The state sewn next after `order`, the sections `done` sewn, the needle at `here`. Toward an end point,
    /// the sections that can end near it are kept for last (as C keeps its sections sewn toward the exit), and
    /// the last one sewn ends near it where it can.
    pub(super) fn next(&self, here: Option<Point>, order: &[usize], done: u64, meter: &mut Meter) -> Result<Option<usize>, Exhausted> {
        let n = self.n;
        let finals = |t: usize| (0..4).any(|c| self.may_end(4 * (t / 4) + c));
        let others_left = (0..n).any(|k| !has(done, k) && !finals(4 * k));
        // Each state still to sew by the rows already sewn its way in crosses past the few (none for the first),
        // then by how near its start is. The states are tried nearest first, and the ways in are found only until
        // one is hidden: no farther state can then come first.
        let mut keyed: Vec<(usize, f64)> =
            (0..4 * n).filter(|&t| !has(done, t / 4)).map(|t| (t, here.zip(self.state(t)).map_or(0.0, |(h, s)| h.distance(s.first)))).collect();
        keyed.sort_by(|a, b| a.1.total_cmp(&b.1));
        let nearest = |keep: &dyn Fn(usize) -> bool, meter: &mut Meter| -> Result<Option<usize>, Exhausted> {
            let mut least: Option<(usize, usize)> = None;
            for &(t, _) in keyed.iter().filter(|(t, _)| keep(*t)) {
                let over = match order.last() {
                    Some(&s) => best(&self.between(s, t, meter)?, done).map_or(usize::MAX, |(o, ..)| o),
                    None => 0,
                };
                if over == 0 {
                    return Ok(Some(t));
                }
                if least.is_none_or(|(_, o)| over < o) {
                    least = Some((t, over));
                }
            }
            Ok(least.map(|(t, _)| t))
        };
        if !self.toward {
            return nearest(&|_| true, meter);
        }
        if others_left {
            return nearest(&|t| !finals(t), meter);
        }
        if n - order.len() == 1
            && let Some(t) = nearest(&|t| self.may_end(t), meter)?
        {
            return Ok(Some(t));
        }
        nearest(&|_| true, meter)
    }

    /// Every order: the best way to have sewn each set of sections, ending on each state, and of those that sew
    /// every section and end where the piece may end, the best; `None` where none does.
    pub(super) fn every(&self, meter: &mut Meter) -> Result<Option<Vec<usize>>, Exhausted> {
        let n = self.n;
        let states = 4 * n;
        // The ways from each state to each, none between a section's own.
        let mut found_ways: Vec<Vec<Found>> = Vec::with_capacity(states * states);
        for s in 0..states {
            for t in 0..states {
                found_ways.push(if t / 4 == s / 4 { Vec::new() } else { self.between(s, t, meter)? });
            }
        }
        let full = (1_u64 << n) - 1;
        let size = usize::try_from(full + 1).unwrap_or(0) * states;
        let mut table: Vec<Option<(Cost, usize)>> = vec![None; size];
        let index = |done: u64, s: usize| usize::try_from(done).unwrap_or(usize::MAX).saturating_mul(states).saturating_add(s);
        for t in 0..states {
            if let Some(slot) = table.get_mut(index(with(0, t / 4), t)) {
                *slot = Some(((0, self.first_cost(t)), usize::MAX));
            }
        }
        for done in 1..=full {
            for s in 0..states {
                let Some(((over, length), _)) = table.get(index(done, s)).copied().flatten() else { continue };
                for t in (0..states).filter(|&t| !has(done, t / 4)) {
                    meter.charge(1)?;
                    let Some(found) = found_ways.get(s * states + t) else { continue };
                    let step = best(found, done).map_or((usize::MAX, f64::INFINITY), |(o, l, _)| (o, l));
                    let next = (over.saturating_add(step.0), length + step.1);
                    if let Some(slot) = table.get_mut(index(with(done, t / 4), t))
                        && slot.is_none_or(|(c, _)| less(next, c))
                    {
                        *slot = Some((next, s));
                    }
                }
            }
        }
        let finish = (0..states)
            .filter(|&t| self.may_end(t))
            .filter_map(|t| table.get(index(full, t)).copied().flatten().map(|(c, _)| (t, c)))
            .reduce(|a, b| if less(b.1, a.1) { b } else { a });
        let Some((mut at, _)) = finish else { return Ok(None) };
        let mut back = Vec::with_capacity(n);
        let mut done = full;
        for _ in 0..n {
            back.push(at);
            // (Each set of sections reached was reached from one with a section less, back to the first.)
            let Some((_, before)) = table.get(index(done, at)).copied().flatten() else { return Ok(None) };
            done &= !(1 << (at / 4));
            at = before;
        }
        back.reverse();
        Ok(Some(back))
    }
}
