//! A photo that takes too many thread changes sews in fewer with all its colours, when a few areas take the thread of a
//! neighbour (`REQ-CLI-036`; `docs/src/design/image-to-embroidery.md` › Fewer changes, all the colours).
//!
//! **Why.** A thread often comes back for next to nothing: a highlight on a cheek that lies on a cheek that lies on a
//! face. Laid again more simply, the photo loses a whole colour for it. Given the thread of what it lies on, the highlight
//! costs a few square millimetres.
//!
//! **What an area costs** ([`Look::price`]). What it covers, times how much further from the photo it then lies, and more
//! the more the photo stands out there. Where most of what a person looks at is, in an eye or a sign, an area doesn't
//! change at all unless the 2 threads are about as near the photo.
//!
//! **Which areas** ([`cut`]). For a given row of threads the cheapest are found exactly. Which row is the best isn't known,
//! so rows are looked for ([`Search`]): the photo's own with turns left out, and then rows near the cheapest of those.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use stitchcraft_core::{ElementId, Exhausted, Meter, Point};
use stitchcraft_engine::normalize::region::Polygon;
use stitchcraft_engine::{Stopped, StoppedArea};
use stitchcraft_plan::Rgb;

use super::lay::OUT;
use super::sheet::{Sheet, whole};
use super::{Colour, MOST_CHANGES, apart, colour, number, stands, units};
use cut::{Areas, Cheapest};

pub mod cut;

/// The most turns a photo has for rows to be looked for. A row of 14 can lose 4 turns in 1,001 ways, and each turn more
/// multiplies them.
const LONGEST: usize = 14;
/// The share of the photo that stands out most, as one part of so many.
const TOP: usize = 10;
/// The most of an area that lies in that share, for it to change whatever that costs.
const SHOWS: f64 = 0.3;
/// How much further from the photo an area that shows more may come to lie.
const FAR: f64 = 10.0;
/// How much further an area counts as coming to lie at the least, so that none changes for nothing.
const LEAST: f64 = 1.0;
/// How many prices make up one square millimetre a step further off: prices are whole numbers, so that sums are exact.
const FINE: f64 = 1000.0;
/// How many of the cheapest rows with turns left out are bettered.
const FROM: usize = 3;
/// How many rows near them are tried in all.
const TRIED: usize = 400;

/// An area that takes another thread.
#[derive(Clone, Debug, PartialEq)]
pub struct Taken {
    /// The id of the shape in the traced document.
    pub shape: u64,
    /// The thread it takes.
    pub thread: Rgb,
    /// How much it covers, in square millimetres.
    pub mm2: f64,
}

/// The areas of the photo `seen`, ordered as `stopped`, that take a neighbour's thread for it to sew in [`MOST_CHANGES`]
/// thread changes, the cheapest found; nothing when none are. The photo's middle is sewn at `middle`, in millimetres.
pub fn taken(stopped: &Stopped, seen: &Seen, middle: [f64; 2], meter: &mut Meter) -> Result<Option<Vec<Taken>>, Exhausted> {
    if stopped.turns.len() > LONGEST {
        return Ok(None);
    }
    let threads: Vec<Rgb> = stopped.turns.iter().copied().collect::<BTreeSet<Rgb>>().into_iter().collect();
    let row: Vec<usize> = stopped.turns.iter().filter_map(|turn| threads.binary_search(turn).ok()).collect();
    let areas = Areas {
        prices: prices(&stopped.areas, &threads, |area| seen.look(&area.parts, middle, meter))?,
        over: stopped.areas.iter().map(|area| area.over.clone()).collect(),
    };
    let found = Search { areas: &areas, threads: threads.len(), tried: BTreeSet::new() }.best(&row, MOST_CHANGES + 1, meter)?;
    let taken = |found: Found| {
        let sewn = found.turns.iter().filter_map(|&turn| threads.get(*found.row.get(turn)?));
        let changed = stopped.areas.iter().zip(sewn).filter(|(area, thread)| area.thread != **thread);
        changed.filter_map(|(area, &thread)| Some(Taken { shape: shape(&area.element)?, thread, mm2: area.mm2 })).collect()
    };
    Ok(found.map(taken))
}

/// The id of the shape that `element` sews, in a VectorCraft document: 12 for `vc:12:fill`.
fn shape(element: &ElementId) -> Option<u64> {
    element.as_str().strip_prefix("vc:")?.split(':').next()?.parse().ok()
}

/// What each of `areas` costs in each of `threads`: nothing in its own, and what `look` sees of it in the thread of an area
/// it overlaps. It takes no other. A shape that sews as several areas keeps its thread, since it has one fill.
fn prices(
    areas: &[StoppedArea],
    threads: &[Rgb],
    mut look: impl FnMut(&StoppedArea) -> Result<Option<Look>, Exhausted>,
) -> Result<Vec<Vec<Option<u64>>>, Exhausted> {
    let beside = beside(areas);
    let mut shapes: BTreeMap<Option<u64>, usize> = BTreeMap::new();
    for area in areas {
        *shapes.entry(shape(&area.element)).or_default() += 1;
    }
    let mut prices = Vec::with_capacity(areas.len());
    for (area, beside) in areas.iter().zip(beside) {
        let mut price: Vec<Option<u64>> = threads.iter().map(|&thread| (thread == area.thread).then_some(0)).collect();
        let shape = shape(&area.element);
        let alone = shape.is_some() && shapes.get(&shape) == Some(&1);
        if let Some(look) = if alone && !beside.is_empty() { look(area)? } else { None } {
            for (price, &thread) in price.iter_mut().zip(threads).filter(|(_, thread)| **thread != area.thread && beside.contains(thread)) {
                *price = look.price(area.mm2, area.thread, thread);
            }
        }
        prices.push(price);
    }
    Ok(prices)
}

/// For each of `areas`, the threads of those it overlaps.
fn beside(areas: &[StoppedArea]) -> Vec<BTreeSet<Rgb>> {
    let mut beside = vec![BTreeSet::new(); areas.len()];
    for (at, upper) in areas.iter().enumerate() {
        for &under in &upper.over {
            let Some(lower) = areas.get(under) else { continue };
            for (at, thread) in [(at, lower.thread), (under, upper.thread)] {
                if let Some(threads) = beside.get_mut(at) {
                    threads.insert(thread);
                }
            }
        }
    }
    beside
}

/// A photo as its areas are weighed by it.
#[derive(Clone, Debug)]
pub struct Seen {
    /// Its pixels at the size it sews.
    sheet: Sheet,
    /// How far each stands out from what is round it.
    out: Vec<f64>,
    /// How far those of the [`TOP`] stand out at the least.
    top: f64,
}

impl Seen {
    /// The photo `sheet`, which stands out by `out`.
    pub fn new(sheet: Sheet, out: Vec<f64>) -> Seen {
        let mut all: Vec<f64> = out.iter().zip(sheet.opaque()).filter(|(_, opaque)| *opaque).map(|(out, _)| *out).collect();
        all.sort_by(f64::total_cmp);
        let top = all.get(all.len() - all.len().div_ceil(TOP)).copied().unwrap_or_default();
        Seen { sheet, out, top }
    }

    /// What the photo shows where `parts` lie, when its middle is at `middle`; nothing where no pixel of it does.
    fn look(&self, parts: &[Polygon], middle: [f64; 2], meter: &mut Meter) -> Result<Option<Look>, Exhausted> {
        let (mut colours, mut out, mut shows) = (Vec::new(), 0.0, 0);
        for pixel in self.under(parts, middle, meter)? {
            let (Some(colour), Some(&far)) = (self.sheet.at(pixel), self.out.get(pixel)) else { continue };
            colours.push(colour);
            out += stands(far);
            shows += usize::from(far >= self.top);
        }
        let count = number(colours.len());
        Ok((!colours.is_empty()).then(|| Look { colours, out: out / count, shows: number(shows) / count }))
    }

    /// The pixels whose middles lie in `parts`, by their places: a unit of `meter`'s work for each, and for each row that
    /// a line of an outline crosses.
    fn under(&self, parts: &[Polygon], [across, down]: [f64; 2], meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let Sheet { width, height, per_mm, .. } = self.sheet;
        let place = |at: &Point| [(at.x() - across) * per_mm + number(width) / 2.0, (at.y() - down) * per_mm + number(height) / 2.0];
        let mut rows: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
        for ring in parts.iter().flat_map(|part| std::iter::once(&part.outline).chain(&part.holes)) {
            let corners: Vec<[f64; 2]> = ring.iter().map(place).collect();
            for (&[a, b], &[c, d]) in corners.iter().zip(corners.iter().cycle().skip(1)) {
                let crossed = middles(b.min(d), b.max(d), height);
                meter.charge(units(crossed.len()))?;
                for y in crossed {
                    rows.entry(y).or_default().push(a + (number(y) + 0.5 - b) * (c - a) / (d - b));
                }
            }
        }
        let mut pixels = Vec::new();
        for (y, mut crossings) in rows {
            crossings.sort_by(f64::total_cmp);
            for &[from, to] in crossings.as_chunks::<2>().0 {
                let inside = middles(from, to, width);
                meter.charge(units(inside.len()))?;
                pixels.extend(inside.map(|x| y * width + x));
            }
        }
        Ok(pixels)
    }
}

/// The pixels of a row of `count` whose middles lie from `from` up to `to`.
fn middles(from: f64, to: f64, count: usize) -> Range<usize> {
    let [from, to] = [from, to].map(|end| whole((end - 0.5).ceil()).min(count));
    from..to
}

/// What a photo shows where an area lies.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    /// The colours of its pixels there.
    colours: Vec<Colour>,
    /// How much they stand out from what is round them, up to 1.
    out: f64,
    /// The share of them that lies in the photo's [`TOP`].
    shows: f64,
}

impl Look {
    /// What an area `mm2` large costs in the thread `other` in place of its own, `own`; nothing when it can't take it.
    fn price(&self, mm2: f64, own: Rgb, other: Rgb) -> Option<u64> {
        let further = self.off(other) - self.off(own);
        let may = self.shows <= SHOWS || further <= FAR;
        may.then(|| price(mm2 * further.max(LEAST) * (1.0 + OUT * self.out)))
    }

    /// How far `thread` lies from the photo there.
    fn off(&self, thread: Rgb) -> f64 {
        let thread = colour(thread);
        self.colours.iter().map(|&seen| apart(seen, thread)).sum::<f64>() / number(self.colours.len())
    }
}

/// `cost` as a whole number of [`FINE`] parts.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // At most a hoop's square millimetres times 300 times 3,000.
fn price(cost: f64) -> u64 {
    (cost * FINE).round() as u64
}

/// A row of turns, each a thread by its place, and the cheapest way to sew the areas in it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Found {
    /// What it costs.
    cost: u64,
    /// The row.
    row: Vec<usize>,
    /// The turn each area sews in.
    turns: Vec<usize>,
}

/// The search for the row that the areas sew in cheapest.
struct Search<'a> {
    /// The areas.
    areas: &'a Areas,
    /// How many threads there are. Each row has all of them.
    threads: usize,
    /// The rows tried near others.
    tried: BTreeSet<Vec<usize>>,
}

impl Search<'_> {
    /// The cheapest found of the rows of `most` turns: of those that leave turns out of `row`, and of those near the
    /// [`FROM`] cheapest of them.
    fn best(mut self, row: &[usize], most: usize, meter: &mut Meter) -> Result<Option<Found>, Exhausted> {
        let mut from: Vec<Found> = Vec::new();
        for shorter in shorter(row, most, self.threads) {
            // One that costs as much as the last of those kept isn't looked into further.
            let under = if let [_, _, last] = from.as_slice() { last.cost } else { u64::MAX };
            from.extend(self.found(shorter, under, meter)?);
            from.sort();
            from.truncate(FROM);
        }
        let mut best = Vec::new();
        for found in from {
            best.push(self.bettered(found, meter)?);
        }
        Ok(best.into_iter().min())
    }

    /// `row` with the cheapest way to sew the areas in it, when it costs less than `under`.
    fn found(&self, row: Vec<usize>, under: u64, meter: &mut Meter) -> Result<Option<Found>, Exhausted> {
        let cheapest = self.areas.cheapest(&row, under, meter)?;
        Ok(cheapest.map(|Cheapest { cost, turns }| Found { cost, row, turns }))
    }

    /// `found`, or the row reached from it by taking a cheaper one near it again and again.
    fn bettered(&mut self, mut found: Found, meter: &mut Meter) -> Result<Found, Exhausted> {
        while let Some(cheaper) = self.cheaper(&found, meter)? {
            found = cheaper;
        }
        Ok(found)
    }

    /// The first row near `found` that is cheaper and wasn't tried before.
    fn cheaper(&mut self, found: &Found, meter: &mut Meter) -> Result<Option<Found>, Exhausted> {
        for row in near(&found.row, self.threads) {
            if self.tried.len() >= TRIED {
                break;
            }
            if self.tried.insert(row.clone())
                && let Some(cheaper) = self.found(row, found.cost, meter)?
            {
                return Ok(Some(cheaper));
            }
        }
        Ok(None)
    }
}

/// The rows of `most` turns that leave turns out of `row`, each with all the `threads` and none twice in a row.
fn shorter(row: &[usize], most: usize, threads: usize) -> BTreeSet<Vec<usize>> {
    let mut rows = BTreeSet::from([Vec::new()]);
    for &turn in row {
        let with: Vec<Vec<usize>> = rows.iter().map(|row: &Vec<usize>| row.iter().copied().chain([turn]).collect()).collect();
        rows.extend(with);
    }
    rows.retain(|row| row.len() == most && sews(row, threads));
    rows
}

/// The rows that differ from `row` in 2 turns swapped or in one turn's thread, each with all the `threads` and none twice in
/// a row.
fn near(row: &[usize], threads: usize) -> Vec<Vec<usize>> {
    let mut rows = Vec::new();
    for at in 0..row.len() {
        for other in at + 1..row.len() {
            let mut swapped = row.to_vec();
            swapped.swap(at, other);
            rows.push(swapped);
        }
        for thread in 0..threads {
            let mut changed = row.to_vec();
            if let Some(turn) = changed.get_mut(at) {
                *turn = thread;
            }
            rows.push(changed);
        }
    }
    rows.retain(|near| near != row && sews(near, threads));
    rows
}

/// Whether `row` has all the `threads` and none twice in a row.
fn sews(row: &[usize], threads: usize) -> bool {
    let twice = row.windows(2).any(|pair| matches!(pair, [a, b] if a == b));
    !twice && row.iter().collect::<BTreeSet<_>>().len() == threads
}

#[cfg(test)]
mod tests;
