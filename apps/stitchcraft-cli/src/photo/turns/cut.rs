//! The cheapest thread for each area of a photo when the threads sew in a given row of turns: a minimum cut
//! (`REQ-CLI-036`).
//!
//! **The problem.** Each area sews in one of the turns, in that turn's thread. In its own thread that costs nothing, in one
//! it may take a price, and any other it can't sew in. An area sews no earlier than the areas that lie under it. Of all the
//! ways to give each a turn, the cheapest is wanted.
//!
//! **As a cut.** Draw for each area a chain of links, one for each turn, from a source that all the areas share to a sink
//! they share. A cut that parts the 2 goes through one link of each chain: the turn the area sews in, at that link's price.
//! Links back along each chain, and from each area's chain to that of one over it, can't be cut. The first keep a chain from
//! being cut twice to save, and the second keep the upper area from being cut nearer the source than the lower one. The
//! cheapest cut costs what the most water costs that flows from the source to the sink, each link as wide as its price
//! (Ford and Fulkerson). So water is sent along the shortest way that still has room, again and again, until there is
//! none (Edmonds and Karp). What the source still reaches then lies before the cut.

use std::collections::VecDeque;

use stitchcraft_core::{Exhausted, Meter};

/// The width of a link that is never cut, more than any price.
const NEVER: u64 = u64::MAX / 4;

/// The areas of a photo, each by its place.
#[derive(Clone, Debug, Default)]
pub struct Areas {
    /// For each area, what it costs in each thread, by the thread's place: nothing in its own, and `None` in one it can't
    /// take.
    pub prices: Vec<Vec<Option<u64>>>,
    /// For each area, the areas that lie under it.
    pub over: Vec<Vec<usize>>,
}

/// The cheapest way to sew the areas in a row of threads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cheapest {
    /// What it costs.
    pub cost: u64,
    /// The turn each area sews in, by its place in the row.
    pub turns: Vec<usize>,
}

impl Areas {
    /// The cheapest way to sew them in the threads of `row`, turn after turn, when it costs less than `under`. A unit of
    /// `meter`'s work for each link looked at.
    pub fn cheapest(&self, row: &[usize], under: u64, meter: &mut Meter) -> Result<Option<Cheapest>, Exhausted> {
        let mut net = self.net(row);
        let mut cost = 0;
        while cost < under.min(NEVER) {
            let came = net.reached(meter)?;
            if came.get(SINK).copied().flatten().is_none() {
                let turns = (0..self.prices.len()).map(|area| before(&came, area, row.len())).collect();
                return Ok(Some(Cheapest { cost, turns }));
            }
            cost += net.send(&came);
        }
        Ok(None)
    }

    /// The links of `row`'s turns.
    fn net(&self, row: &[usize]) -> Net {
        let mut net = Net { links: Vec::new(), from: vec![Vec::new(); 2 + self.prices.len() * row.len().saturating_sub(1)] };
        for (area, prices) in self.prices.iter().enumerate() {
            for (turn, &thread) in row.iter().enumerate() {
                let price = prices.get(thread).copied().flatten().unwrap_or(NEVER);
                net.link(between(area, turn, row.len()), between(area, turn + 1, row.len()), [price, NEVER]);
            }
        }
        for (upper, lowers) in self.over.iter().enumerate() {
            for &lower in lowers {
                for turn in 1..row.len() {
                    net.link(between(lower, turn, row.len()), between(upper, turn, row.len()), [NEVER, 0]);
                }
            }
        }
        net
    }
}

/// Where the water comes from, and where it goes.
const SOURCE: usize = 0;
const SINK: usize = 1;

/// The place on the chain of `area` before its link of the turn `turn`, of `turns`: the source before the first, the sink
/// after the last.
fn between(area: usize, turn: usize, turns: usize) -> usize {
    match turn {
        0 => SOURCE,
        _ if turn == turns => SINK,
        _ => 1 + area * (turns - 1) + turn,
    }
}

/// How many turns of `area`, of `turns`, lie before the cut, whose source side `came` holds: the place of the turn it sews
/// in.
fn before(came: &[Option<usize>], area: usize, turns: usize) -> usize {
    (1..turns).filter(|&turn| came.get(between(area, turn, turns)).copied().flatten().is_some()).count()
}

/// A link from one place to another.
#[derive(Clone, Copy, Debug)]
struct Link {
    /// Where it leads.
    to: usize,
    /// How much more water it takes.
    room: u64,
}

/// The places and the links between them.
struct Net {
    /// The links, each followed by the one back along it.
    links: Vec<Link>,
    /// For each place, the links from it.
    from: Vec<Vec<usize>>,
}

impl Net {
    /// A link between the places `from` and `to`, with room `there` and `back`.
    fn link(&mut self, from: usize, to: usize, [there, back]: [u64; 2]) {
        for (from, to, room) in [(from, to, there), (to, from, back)] {
            if let Some(links) = self.from.get_mut(from) {
                links.push(self.links.len());
            }
            self.links.push(Link { to, room });
        }
    }

    /// For each place that water still reaches from the source, the nearest first, the link it came by; none for the
    /// source, and none for a place it doesn't reach. It stops at the sink.
    fn reached(&self, meter: &mut Meter) -> Result<Vec<Option<usize>>, Exhausted> {
        let mut came = vec![None; self.from.len()];
        let mut next = VecDeque::from([SOURCE]);
        while let Some(at) = next.pop_front() {
            for &link in self.from.get(at).into_iter().flatten() {
                meter.charge(1)?;
                let Some(&Link { to, room }) = self.links.get(link) else { continue };
                let Some(way) = came.get_mut(to).filter(|way| room > 0 && to != SOURCE && way.is_none()) else { continue };
                *way = Some(link);
                if to == SINK {
                    return Ok(came);
                }
                next.push_back(to);
            }
        }
        Ok(came)
    }

    /// Sends as much water to the sink as the way that `came` holds has room for, and gives how much.
    fn send(&mut self, came: &[Option<usize>]) -> u64 {
        let (mut way, mut at) = (Vec::new(), SINK);
        while let Some(link) = came.get(at).copied().flatten() {
            way.push(link);
            // The link back along it leads to where it starts.
            at = self.links.get(link ^ 1).map_or(SOURCE, |back| back.to);
        }
        let much = way.iter().filter_map(|&link| self.links.get(link)).map(|link| link.room).min().unwrap_or(NEVER);
        for link in way {
            if let Some(link) = self.links.get_mut(link) {
                link.room -= much;
            }
            if let Some(back) = self.links.get_mut(link ^ 1) {
                back.room += much;
            }
        }
        much
    }
}

#[cfg(test)]
mod tests;
