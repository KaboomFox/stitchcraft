//! The cheapest order of a turn (`REQ-AUTO-240`): the shapes of one thread's turn, by their places in it, put in
//! the row whose moves cost least, as long as what must sew first does.
//!
//! Finding the cheapest of all orders takes too long for a turn of 50 shapes, so the search starts from the order
//! the turn had, and from a greedy order from each of up to [`SEEDS`] of its shapes, the cheapest move next. Each
//! is improved until neither of 2 changes makes it cheaper: a stretch of up to [`LONGEST`] shapes moved elsewhere,
//! either way round, and a stretch of any length turned round. Then the best is shaken [`KICKS`] times, 2
//! stretches of it beside each other changing places at random, and improved again. The random places come from
//! the number of shapes alone, so the same turn gets the same order.
//!
//! A row is written with [`Search::end`], a place no shape has, before the first and after the last, so that the move
//! into the turn and the one out of it are moves as any other.

use stitchcraft_core::{Exhausted, Meter, SplitMix64};

/// How many greedy orders are tried at the most.
const SEEDS: usize = 8;
/// The most shapes of a stretch that is moved elsewhere.
const LONGEST: usize = 3;
/// How often the best order is shaken and improved again.
const KICKS: usize = 40;
/// The fewest shapes of an order that is shaken: the changes find the best order of fewer by themselves.
const SHAKEN: usize = 5;
/// How much cheaper an order must be to count as cheaper, in mm: more than rounding makes of the same moves
/// added in another order.
const LEAST: f64 = 1e-6;

/// Whether an order, or a move, that costs `new` is cheaper than one that costs `was`.
fn cheaper(new: f64, was: f64) -> bool {
    new < was - LEAST
}

/// What the moves of a turn cost, and what must sew before what.
pub(super) struct Search {
    /// How many shapes the turn has.
    count: usize,
    /// What the move from one place to another costs, by row and column, the last of each the turn's end.
    cost: Vec<f64>,
    /// Whether the shape at one place must sew before the one at another, by row and column.
    first: Vec<bool>,
}

impl Search {
    /// The search over `count` shapes, `cost` giving what the move from one place to another costs, `None` for
    /// the start or the end of the turn, and `first` whether one must sew before the other.
    pub(super) fn new(count: usize, cost: impl Fn(Option<usize>, Option<usize>) -> f64, first: impl Fn(usize, usize) -> bool) -> Search {
        let place = |at: usize| (at < count).then_some(at);
        let pairs = |side: usize| (0..side * side).map(move |at| (at / side, at % side));
        Search {
            count,
            cost: pairs(count + 1).map(|(a, b)| cost(place(a), place(b))).collect(),
            first: pairs(count).map(|(a, b)| first(a, b)).collect(),
        }
    }

    /// The place that stands for the start and the end of the turn.
    fn end(&self) -> usize {
        self.count
    }

    /// What the move from `a` to `b` costs.
    fn leg(&self, a: usize, b: usize) -> f64 {
        self.cost.get(a * (self.count + 1) + b).copied().unwrap_or(f64::INFINITY)
    }

    /// What the moves along `row` cost.
    fn total(&self, row: &[usize]) -> f64 {
        row.windows(2).map(|pair| self.leg(pair[0], pair[1])).sum()
    }

    /// Whether the shape at place `a` must sew before the one at `b`.
    fn must(&self, a: usize, b: usize) -> bool {
        self.first.get(a * self.count + b).copied().unwrap_or(false)
    }

    /// The best order found, with `meter`'s work.
    pub(super) fn best(&self, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let given: Vec<usize> = [self.end()].into_iter().chain(0..self.count).chain([self.end()]).collect();
        let mut best = self.improved(given, meter)?;
        let seeds = self.count.min(SEEDS);
        for seed in 0..seeds {
            if let Some(greedy) = self.greedy(seed * self.count / seeds, meter)? {
                best = self.better(best, greedy, meter)?;
            }
        }
        let mut random = SplitMix64::new(self.count as u64);
        for _ in 0..if self.count < SHAKEN { 0 } else { KICKS } {
            if let Some(shaken) = self.shaken(&best, &mut random) {
                best = self.better(best, shaken, meter)?;
            }
        }
        best.retain(|&place| place != self.end());
        Ok(best)
    }

    /// `row` improved when it is then cheaper than `best`, and else `best`.
    fn better(&self, best: Vec<usize>, row: Vec<usize>, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let row = self.improved(row, meter)?;
        Ok(if cheaper(self.total(&row), self.total(&best)) { row } else { best })
    }

    /// The order from the shape at `start` with the cheapest move next each time; `None` when something must sew
    /// before `start`. A unit of `meter`'s work for each shape looked at.
    fn greedy(&self, start: usize, meter: &mut Meter) -> Result<Option<Vec<usize>>, Exhausted> {
        let mut left: Vec<usize> = (0..self.count).collect();
        let (mut row, mut at) = (vec![self.end()], self.end());
        while !left.is_empty() {
            meter.charge(left.len() as u64)?;
            let free = |b: &usize| !left.iter().any(|&a| self.must(a, *b));
            let next = if at == self.end() {
                Some(start).filter(free)
            } else {
                left.iter().copied().filter(free).min_by(|&a, &b| self.leg(at, a).total_cmp(&self.leg(at, b)))
            };
            let Some(next) = next else { return Ok(None) };
            left.retain(|&place| place != next);
            row.push(next);
            at = next;
        }
        row.push(self.end());
        Ok(Some(row))
    }

    /// `row` with 2 stretches beside each other changed about, cut at 3 places that `random` gives; `None` when
    /// one of the stretches holds nothing or must sew before the other.
    fn shaken(&self, row: &[usize], random: &mut SplitMix64) -> Option<Vec<usize>> {
        // After the first shape and before the last.
        let inside = (self.count as u64).checked_sub(1)?;
        let mut cuts = [0; 3].map(|_: usize| 2 + usize::try_from(random.next_u64() % inside).unwrap_or(0));
        cuts.sort_unstable();
        let [a, b, c] = cuts;
        let (one, other) = (row.get(a..b)?, row.get(b..c)?);
        let held = one.iter().any(|&x| other.iter().any(|&y| self.must(x, y)));
        (!one.is_empty() && !other.is_empty() && !held)
            .then(|| [row.get(..a).unwrap_or_default(), other, one, row.get(c..).unwrap_or_default()].concat())
    }

    /// `row` changed until neither change makes it cheaper, with `meter`'s work.
    fn improved(&self, mut row: Vec<usize>, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        loop {
            row = match self.moved(&row, meter)? {
                Some(better) => better,
                None => match self.turned(&row, meter)? {
                    Some(better) => better,
                    None => return Ok(row),
                },
            };
        }
    }

    /// `row` with the first stretch of up to [`LONGEST`] shapes moved that is cheaper elsewhere, the shortest
    /// first; `None` when none is. A unit of `meter`'s work for each shape and stretch.
    fn moved(&self, row: &[usize], meter: &mut Meter) -> Result<Option<Vec<usize>>, Exhausted> {
        for long in 1..=LONGEST {
            for at in 1..row.len().saturating_sub(long) {
                meter.charge(self.count as u64)?;
                if let Some(better) = self.elsewhere(row, at, long) {
                    return Ok(Some(better));
                }
            }
        }
        Ok(None)
    }

    /// `row` with its stretch of `long` shapes from `at` on at the first place where it is cheaper, later in the
    /// row and then earlier, as it is or turned round; `None` when there is none.
    fn elsewhere(&self, row: &[usize], at: usize, long: usize) -> Option<Vec<usize>> {
        let after = at + long;
        let (before, stretch, rest) = (row.get(..at)?, row.get(at..after)?, row.get(after..)?);
        let turned: Vec<usize> = stretch.iter().rev().copied().collect();
        let ways = [Some(stretch), Some(turned.as_slice()).filter(|_| self.turns(stretch))];
        let (last, next) = (*before.last()?, *rest.first()?);
        let gone = self.joined(last, stretch, next) - self.leg(last, next);
        // The place before each shape it may move past: one it must sew before, or after, stops it.
        let later = (after..row.len() - 1).take_while(|&k| !stretch.iter().any(|&s| self.must(s, row[k]))).map(|k| k + 1);
        let earlier = (1..at).rev().take_while(|&k| !stretch.iter().any(|&s| self.must(row[k], s)));
        for to in later.chain(earlier) {
            let (left, right) = (row[to - 1], row[to]);
            let way = ways.iter().flatten().find(|way| cheaper(self.joined(left, way, right) - self.leg(left, right), gone));
            if let Some(way) = way {
                let mut better = [before, rest].concat();
                let place = if to > at { to - long } else { to };
                better.splice(place..place, way.iter().copied());
                return Some(better);
            }
        }
        None
    }

    /// What the moves from `left` along `stretch` to `right` cost.
    fn joined(&self, left: usize, stretch: &[usize], right: usize) -> f64 {
        let ends = stretch.first().zip(stretch.last()).map_or(0.0, |(&first, &last)| self.leg(left, first) + self.leg(last, right));
        ends + self.total(stretch)
    }

    /// Whether the shapes of `stretch` may sew the other way round: none must sew before a later one.
    fn turns(&self, stretch: &[usize]) -> bool {
        !stretch.iter().enumerate().any(|(k, &b)| stretch.iter().take(k).any(|&a| self.must(a, b)))
    }

    /// `row` with the first stretch turned round that is cheaper so; `None` when none is. A unit of `meter`'s work
    /// for each stretch.
    fn turned(&self, row: &[usize], meter: &mut Meter) -> Result<Option<Vec<usize>>, Exhausted> {
        for from in 1..row.len().saturating_sub(1) {
            let (mut on, mut back) = (0.0, 0.0);
            for to in from + 1..row.len() - 1 {
                meter.charge(1)?;
                let (before, last) = (row[to - 1], row[to]);
                if row[from..to].iter().any(|&place| self.must(place, last)) {
                    break;
                }
                on += self.leg(before, last);
                back += self.leg(last, before);
                let (left, first, right) = (row[from - 1], row[from], row[to + 1]);
                if cheaper(self.leg(left, last) + back + self.leg(first, right), self.leg(left, first) + on + self.leg(last, right)) {
                    let mut better = row.to_vec();
                    better[from..=to].reverse();
                    return Ok(Some(better));
                }
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests;
