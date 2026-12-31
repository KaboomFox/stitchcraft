//! A photo that takes too many thread changes sews in fewer with all its colours, when a few areas take the thread of a
//! neighbour (`REQ-CLI-036`; `docs/src/design/image-to-embroidery.md` › Fewer changes, all the colours).
//!
//! **Why.** A thread often comes back for next to nothing: a highlight on a cheek that lies on a cheek that lies on a
//! face. Laid again more simply, the photo loses a whole colour for it. Given the thread of what it lies on, the highlight
//! costs a few square millimetres.
//!
//! **What an area costs** (`Look::price`). What it covers, times how much further from the photo it then lies, and more
//! the more the photo stands out there. Where most of what a person looks at is, in an eye or a sign, an area doesn't
//! change at all unless the 2 threads are about as near the photo. How near is read on the area's own pixels (`Under`).
//! A part laid like its look-alike ([`super::alike`]), as 2 eyes are, doesn't change either.
//!
//! **Which areas** ([`cut`]). For a given row of threads the cheapest are found exactly. Which row is the best isn't known,
//! so rows are looked for (`Search`): the photo's own with turns left out, and then rows near the cheapest of those.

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
/// The most of an area that lies in parts laid like their look-alikes, for it to change at all: an eye keeps its thread.
const PAIRED: f64 = 0.5;
/// How much further an area counts as coming to lie at the least, so that none changes for nothing.
const LEAST: f64 = 1.0;
/// How many prices make up one square millimetre a step further off: prices are whole numbers, so that sums are exact.
const FINE: f64 = 1000.0;
/// The most that the areas cost together, for each square millimetre of the photo. Dearer than that they are what the photo shows,
/// and a colour fewer loses less.
const DEAR: f64 = 5.0;
/// How many of the cheapest rows with turns left out are bettered: where one ends in a row that no other near it betters,
/// another seldom does.
const FROM: usize = 20;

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
/// thread changes, the cheapest found; nothing when none are, or when they cost more than [`DEAR`] says. The photo's middle is sewn at `middle`, in millimetres.
pub fn taken(stopped: &Stopped, seen: &Seen, middle: [f64; 2], meter: &mut Meter) -> Result<Option<Vec<Taken>>, Exhausted> {
    if stopped.turns.len() > LONGEST {
        return Ok(None);
    }
    let threads: Vec<Rgb> = stopped.turns.iter().copied().collect::<BTreeSet<Rgb>>().into_iter().collect();
    let row: Vec<usize> = stopped.turns.iter().filter_map(|turn| threads.binary_search(turn).ok()).collect();
    let held = held(&stopped.areas);
    let areas = Areas {
        prices: prices(&held, &threads, |area, above| seen.look(area, above, middle, meter))?,
        over: held.iter().map(|area| area.over.clone()).collect(),
    };
    let found = Search { areas: &areas, threads: threads.len() }.best(&row, MOST_CHANGES + 1, meter)?;
    let found = found.filter(|found| found.cost <= price(DEAR * seen.mm2));
    let taken = |found: Found| {
        let sewn = found.turns.iter().filter_map(|&turn| threads.get(*found.row.get(turn)?));
        let changed = held.iter().zip(sewn).filter(|(area, thread)| area.thread != **thread);
        changed.filter_map(|(area, &thread)| Some(Taken { shape: shape(&area.element)?, thread, mm2: area.mm2 })).collect()
    };
    Ok(found.map(taken))
}

/// The id of the shape that `element` sews, in a VectorCraft document: 12 for `vc:12:fill`.
fn shape(element: &ElementId) -> Option<u64> {
    element.as_str().strip_prefix("vc:")?.split(':').next()?.parse().ok()
}

/// What each of `areas` costs in each of `threads`: nothing in its own, and in the thread of an area it overlaps the price
/// of what `look` sees of it under the areas that lie on it. It takes no other. A shape that sews as several areas keeps its
/// thread, since it has one fill.
fn prices(
    areas: &[StoppedArea],
    threads: &[Rgb],
    mut look: impl FnMut(&StoppedArea, &[&StoppedArea]) -> Result<Option<Look>, Exhausted>,
) -> Result<Vec<Vec<Option<u64>>>, Exhausted> {
    let on = on(areas);
    let mut shapes: BTreeMap<Option<u64>, usize> = BTreeMap::new();
    for area in areas {
        *shapes.entry(shape(&area.element)).or_default() += 1;
    }
    let mut prices = Vec::with_capacity(areas.len());
    for (area, on) in areas.iter().zip(on) {
        let beside: BTreeSet<Rgb> =
            area.over.iter().filter_map(|&under| areas.get(under)).chain(on.iter().copied()).map(|area| area.thread).collect();
        let mut price: Vec<Option<u64>> = threads.iter().map(|&thread| (thread == area.thread).then_some(0)).collect();
        let shape = shape(&area.element);
        let alone = shape.is_some() && shapes.get(&shape) == Some(&1);
        if let Some(look) = if alone && !beside.is_empty() { look(area, &on)? } else { None } {
            for (price, &thread) in price.iter_mut().zip(threads).filter(|(_, thread)| **thread != area.thread && beside.contains(thread)) {
                *price = look.price(area.mm2, area.thread, thread);
            }
        }
        prices.push(price);
    }
    Ok(prices)
}

/// Those of `areas` that overlap another, each over the same ones as before. The others sew in any turn of their thread, and
/// every row has one.
fn held(areas: &[StoppedArea]) -> Vec<StoppedArea> {
    let held: BTreeSet<usize> =
        areas.iter().enumerate().filter(|(_, area)| !area.over.is_empty()).flat_map(|(at, area)| area.over.iter().copied().chain([at])).collect();
    let place = |at: &usize| held.range(..at).count();
    let moved = |area: &StoppedArea| StoppedArea { over: area.over.iter().map(place).collect(), ..area.clone() };
    held.iter().filter_map(|&at| areas.get(at)).map(moved).collect()
}

/// For each of `areas`, those that lie on it.
fn on(areas: &[StoppedArea]) -> Vec<Vec<&StoppedArea>> {
    let mut on = vec![Vec::new(); areas.len()];
    for upper in areas {
        for &under in &upper.over {
            if let Some(on) = on.get_mut(under) {
                on.push(upper);
            }
        }
    }
    on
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
    /// The pixels in parts laid like their look-alikes ([`super::alike`]), by their places.
    alike: BTreeSet<usize>,
    /// How much of the cloth it covers, in square millimetres.
    mm2: f64,
}

impl Seen {
    /// The photo `sheet`, which stands out by `out`, and whose pixels `alike` lie in parts laid like their look-alikes.
    pub fn new(sheet: Sheet, out: Vec<f64>, alike: BTreeSet<usize>) -> Seen {
        let mut all: Vec<f64> = out.iter().zip(sheet.opaque()).filter(|(_, opaque)| *opaque).map(|(out, _)| *out).collect();
        all.sort_by(f64::total_cmp);
        let top = all.get(all.len() - all.len().div_ceil(TOP)).copied().unwrap_or_default();
        let mm2 = number(all.len()) / (sheet.per_mm * sheet.per_mm);
        Seen { sheet, out, top, alike, mm2 }
    }

    /// What the photo shows where `area` shows between the areas `on` it, when the photo's middle is at `middle`; nothing
    /// where no pixel of it does.
    fn look(&self, area: &StoppedArea, on: &[&StoppedArea], middle: [f64; 2], meter: &mut Meter) -> Result<Option<Look>, Exhausted> {
        let Under { mut own, mut touched } = self.under(&area.parts, middle, meter)?;
        for upper in on {
            let upper = self.under(&upper.parts, middle, meter)?;
            own.retain(|pixel| !upper.own.contains(pixel));
            touched.retain(|pixel| !upper.touched.contains(pixel));
        }
        let of = |pixels: &BTreeSet<usize>| [self.out(pixels), self.shows(pixels)];
        let ([out, shows], [more, most]) = (of(&own), of(&touched));
        let alike = number(own.intersection(&self.alike).count()) / number(own.len().max(1));
        let colours: Vec<Colour> = own.into_iter().filter_map(|pixel| self.sheet.at(pixel)).collect();
        Ok((!colours.is_empty()).then(|| Look { colours, out: out.max(more), shows: shows.max(most), alike }))
    }

    /// How much `pixels` stand out from what is round them, up to 1.
    fn out(&self, pixels: &BTreeSet<usize>) -> f64 {
        self.mean(pixels, stands)
    }

    /// The share of `pixels` that lies in the photo's [`TOP`].
    fn shows(&self, pixels: &BTreeSet<usize>) -> f64 {
        self.mean(pixels, |out| f64::from(u8::from(out >= self.top)))
    }

    /// The mean of what `each` gives for how far one of `pixels` stands out, over the opaque ones; 0 of none.
    fn mean(&self, pixels: &BTreeSet<usize>, each: impl Fn(f64) -> f64) -> f64 {
        let out = pixels.iter().filter(|pixel| self.sheet.at(**pixel).is_some()).filter_map(|pixel| self.out.get(*pixel));
        let (sum, count) = out.fold((0.0, 0), |(sum, count), out| (sum + each(*out), count + 1));
        sum / number(count.max(1))
    }

    /// The pixels under `parts`: a unit of `meter`'s work for each, and for each row that a line of an outline goes through.
    fn under(&self, parts: &[Polygon], [across, down]: [f64; 2], meter: &mut Meter) -> Result<Under, Exhausted> {
        let Sheet { width, height, per_mm, .. } = self.sheet;
        let place = |at: &Point| [(at.x() - across) * per_mm + number(width) / 2.0, (at.y() - down) * per_mm + number(height) / 2.0];
        let (mut own, mut touched) = (BTreeSet::new(), BTreeSet::new());
        let mut rows: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
        for ring in parts.iter().flat_map(|part| std::iter::once(&part.outline).chain(&part.holes)) {
            let corners: Vec<[f64; 2]> = ring.iter().map(place).collect();
            for (&from, &to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
                let line = Line::between(from, to);
                let (crossed, through) = (middles(line.top, line.bottom, height), through(line.top, line.bottom, height));
                meter.charge(units(crossed.len() + through.len()))?;
                for y in crossed {
                    rows.entry(y).or_default().push(line.at(number(y) + 0.5));
                }
                for y in through {
                    let [from, to] = line.within(number(y));
                    touched.extend(self::through(from, to, width).map(|x| y * width + x));
                }
            }
        }
        for (y, mut crossings) in rows {
            crossings.sort_by(f64::total_cmp);
            for &[from, to] in crossings.as_chunks::<2>().0 {
                own.extend(middles(from, to, width).map(|x| y * width + x));
            }
        }
        touched.extend(own.iter().copied());
        if own.is_empty() {
            own.extend(middlemost(&touched, width));
        }
        meter.charge(units(touched.len()))?;
        Ok(Under { own, touched })
    }
}

/// The pixels under an area, by their places.
#[derive(Clone, Debug, PartialEq)]
struct Under {
    /// Those whose middles lie in it, or else the one nearest its middle. Their colour is its own: along its outline a pixel has its neighbour's too, and in an
    /// eye 1 mm² large most of the pixels touched are such.
    own: BTreeSet<usize>,
    /// Those and the ones its outline goes through.
    touched: BTreeSet<usize>,
}

/// The one of `pixels`, in rows of `width`, that lies nearest their middle, the first of 2 as near.
fn middlemost(pixels: &BTreeSet<usize>, width: usize) -> Option<usize> {
    let width = width.max(1);
    let place = |pixel: usize| [number(pixel % width), number(pixel / width)];
    let middle = [0, 1].map(|side| pixels.iter().filter_map(|&pixel| place(pixel).get(side).copied()).sum::<f64>() / number(pixels.len()));
    let off = |pixel: usize| place(pixel).iter().zip(&middle).map(|(at, middle)| (at - middle) * (at - middle)).sum::<f64>();
    pixels.iter().copied().min_by(|&one, &other| off(one).total_cmp(&off(other)))
}

/// A line of an outline, in pixels.
#[derive(Clone, Copy, Debug)]
struct Line {
    /// How far across it starts at its top.
    from: f64,
    /// How far across it ends at its bottom.
    to: f64,
    /// Its top and its bottom.
    top: f64,
    bottom: f64,
}

impl Line {
    /// The line between 2 points, each how far across and down it lies.
    fn between([a, b]: [f64; 2], [c, d]: [f64; 2]) -> Line {
        if b <= d { Line { from: a, to: c, top: b, bottom: d } } else { Line { from: c, to: a, top: d, bottom: b } }
    }

    /// How far across it is at `down`, on a line that isn't level.
    fn at(self, down: f64) -> f64 {
        self.from + (down - self.top) * (self.to - self.from) / (self.bottom - self.top)
    }

    /// From where to where it goes across in the row of pixels whose top is `row`.
    fn within(self, row: f64) -> [f64; 2] {
        let from = if row > self.top { self.at(row) } else { self.from };
        let to = if row + 1.0 < self.bottom { self.at(row + 1.0) } else { self.to };
        [from.min(to), from.max(to)]
    }
}

/// The pixels of a row of `count` whose middles lie from `from` up to `to`.
fn middles(from: f64, to: f64, count: usize) -> Range<usize> {
    let [from, to] = [from, to].map(|end| whole((end - 0.5).ceil()).min(count));
    from..to
}

/// The pixels of a row of `count` that a line from `from` to `to` goes through, and not along their edge.
fn through(from: f64, to: f64, count: usize) -> Range<usize> {
    let end = whole(to.ceil()).min(count);
    whole(from).min(end)..end
}

/// What a photo shows where an area lies.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    /// The colours of its own pixels there.
    colours: Vec<Colour>,
    /// How much they stand out from what is round them, up to 1, or those it touches where they do more.
    out: f64,
    /// The share of them that lies in the photo's [`TOP`], or of those it touches where that is more.
    shows: f64,
    /// The share of its own pixels in parts laid like their look-alikes.
    alike: f64,
}

impl Look {
    /// What an area `mm2` large costs in the thread `other` in place of its own, `own`; nothing when it can't take it.
    fn price(&self, mm2: f64, own: Rgb, other: Rgb) -> Option<u64> {
        let further = self.off(other) - self.off(own);
        let may = self.alike <= PAIRED && (self.shows <= SHOWS || further <= FAR);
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
}

impl Search<'_> {
    /// The cheapest found of the rows of `most` turns: of those that leave turns out of `row`, and of those reached from the
    /// [`FROM`] cheapest of them.
    fn best(&self, row: &[usize], most: usize, meter: &mut Meter) -> Result<Option<Found>, Exhausted> {
        let mut from = Vec::new();
        for shorter in shorter(row, most, self.threads) {
            from.extend(self.found(shorter, u64::MAX, meter)?);
        }
        from.sort();
        from.truncate(FROM);
        let mut best = None;
        let mut passed = BTreeSet::new();
        for mut found in from {
            // Each time to the cheapest row near it, until none is cheaper, or one is that another passed.
            while passed.insert(found.row.clone()) {
                let Some(cheaper) = self.cheaper(&found, meter)? else { break };
                found = cheaper;
            }
            best = best.into_iter().chain([found]).min();
        }
        Ok(best)
    }

    /// `row` with the cheapest way to sew the areas in it, when it costs less than `under`.
    fn found(&self, row: Vec<usize>, under: u64, meter: &mut Meter) -> Result<Option<Found>, Exhausted> {
        let cheapest = self.areas.cheapest(&row, under, meter)?;
        Ok(cheapest.map(|Cheapest { cost, turns }| Found { cost, row, turns }))
    }

    /// The cheapest row near `found`, when it is cheaper.
    fn cheaper(&self, found: &Found, meter: &mut Meter) -> Result<Option<Found>, Exhausted> {
        let mut best: Option<Found> = None;
        for row in near(&found.row, self.threads) {
            let under = best.as_ref().unwrap_or(found).cost;
            best = self.found(row, under, meter)?.or(best);
        }
        Ok(best)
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
