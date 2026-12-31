//! The colours picked for a photo: the few that, each part of the photo laid in the nearest, stay closest to it.
//!
//! **What is counted.** The sum, over every pixel of the photo, of the square of the distance to the nearest colour
//! picked. The square is what brings back a small red roof: a colour nothing picked stands near costs more than its
//! area. A pixel also counts by how much of the photo has about its colour, to the power [`RARE`], and up to [`OUT`]
//! times more where it stands out from what is round it, as an eye or a nose does.
//!
//! **Every pixel, no sample.** Picked from a sample of the pixels, the colours changed with the pixels drawn, and with
//! them the look of a face, at nearly the same sum. So the pixels are gathered in cells of colour (`Cells`), each its
//! pixels' mean and all they count, and the sum is over the cells.
//!
//! **Hue counts twice** ([`super::told_apart`]), and the strength of a colour [`STRENGTH`] times what lightness does.
//! A thread of another hue is what a person sees first: fur gone pink, or one eye green and the other grey.
//!
//! **All together.** A set of colours is made better by the one swap that lowers the sum most, until none does
//! (`Costs::settled`). That ends in a good set and not always in the best, so it starts from [`STARTS`] sets, and the
//! best few are polished: each colour moves by small steps off the cells while the sum falls. With threads named by a
//! person ([`super::Named`]) the list is theirs and nothing is polished.

use std::collections::BTreeMap;

use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::{Exhausted, Meter, math};
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::Lab;

use super::sheet::Sheet;
use super::{Colour, Named, apart, colour, number, told_apart, units};

/// How much a difference in a colour's strength counts against one in lightness.
pub const STRENGTH: f64 = 1.5;
/// The power of the share of the photo that has about a pixel's colour, which the pixel counts by.
pub const RARE: f64 = -0.2;
/// How much more than any other a pixel counts that stands out by [`super::STANDS_OUT`] or more.
pub const OUT: f64 = 2.0;
/// The least share a colour counts as having.
const LEAST_SHARE: f64 = 0.002;
/// How far another colour is at the most to be about the same.
const ABOUT: f64 = 12.0;
/// How much of its fine light and dark is added to a pixel once more.
const FINER: f64 = 0.1;
/// The standard deviation of the average the fine light and dark is taken from, in millimetres.
pub const FINE_MM: f64 = 0.3;
/// The standard deviation of the smoothing, in millimetres.
pub const SMOOTH_MM: f64 = 0.15;
/// The side of the cells that the shares are counted in.
const SHARE_SIDE: f64 = 4.0;
/// The side of the cells that the sum is told by.
const FINE_SIDE: f64 = 3.0;
/// The side of the cells a set is looked for in, and how much larger it gets while a photo has more than [`MOST_CELLS`].
const FEW_SIDE: (f64, f64) = (5.0, 0.5);
/// The most cells a set is looked for in.
const MOST_CELLS: usize = 600;
/// How many sets are started from.
pub const STARTS: usize = 20;
/// How many of the sets found are polished, up to how many colours. In more there are fewer, and one at the least: a set
/// takes as much longer as it has more colours, and each of them as much longer again.
const POLISHED: (usize, usize) = (10, 8);
/// The step a colour is polished by at first, and at last.
const STEP: (f64, f64) = (2.0, 0.25);
/// The least share of the sum that a swap, and a step, lower it by.
const SMALL: (f64, f64) = (1e-5, 1e-6);
/// The seed of the starts. They change where the search begins and nothing of what is counted.
const SEED: u64 = 2;
/// How often the threads picked from a person's are each tried against the others, at the most.
const SWAPS: usize = 10;

/// What a pixel counts whose colour a `share` of the photo has, and that is `out` from what is round it.
fn counts(share: f64, out: f64) -> f64 {
    math::pow(share.max(LEAST_SHARE), RARE) * (1.0 + OUT * super::stands(out))
}

/// The lightness `l` with some of the `fine` light and dark there added once more.
fn crisper(l: f64, fine: f64) -> f64 {
    (l + FINER * fine).clamp(0.0, 100.0)
}

/// The cell of `side` that `colour` lies in.
#[allow(clippy::cast_possible_truncation)] // A colour's numbers are in the hundreds.
fn cell(colour: Colour, side: f64) -> [i64; 3] {
    colour.map(|x| (x / side).floor() as i64)
}

/// Colours gathered in cells, in the order of a colour's 3 numbers: each cell the mean of its pixels, and all they
/// count.
#[derive(Clone, Debug, Default)]
struct Cells(Vec<(Colour, f64)>);

impl Cells {
    /// `pixels`, each with what it counts, in cells of `side`.
    fn of(pixels: &[(Colour, f64)], side: f64, meter: &mut Meter) -> Result<Cells, Exhausted> {
        meter.charge(units(pixels.len()))?;
        let mut cells: BTreeMap<[i64; 3], ([f64; 3], f64)> = BTreeMap::new();
        for (colour, counts) in pixels {
            let (sum, all) = cells.entry(cell(*colour, side)).or_default();
            for (sum, x) in sum.iter_mut().zip(colour) {
                *sum += x * counts;
            }
            *all += counts;
        }
        Ok(Cells(cells.into_values().map(|(sum, all)| (sum.map(|x| x / all), all)).collect()))
    }

    /// `pixels` in at most `most` cells: of [`FEW_SIDE`], or as much larger as that takes.
    fn few(pixels: &[(Colour, f64)], most: usize, meter: &mut Meter) -> Result<Cells, Exhausted> {
        let mut side = FEW_SIDE.0;
        loop {
            let cells = Cells::of(pixels, side, meter)?;
            if cells.0.len() <= most {
                return Ok(cells);
            }
            side += FEW_SIDE.1;
        }
    }

    /// The place of the cell that counts most, the first of equals.
    fn most(&self) -> Option<usize> {
        self.0.iter().enumerate().max_by(|(i, x), (k, y)| x.1.total_cmp(&y.1).then(k.cmp(i))).map(|(at, _)| at)
    }
}

/// For each of `pixels` the share of them that is about its colour, within [`ABOUT`], told by cells of [`SHARE_SIDE`].
fn shares(pixels: &[Colour], meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
    let plain: Vec<(Colour, f64)> = pixels.iter().map(|colour| (*colour, 1.0)).collect();
    let cells = Cells::of(&plain, SHARE_SIDE, meter)?;
    meter.charge(units(cells.0.len() * cells.0.len()))?;
    let share = |here: Colour| cells.0.iter().filter(|(there, _)| apart(here, *there) < ABOUT).map(|(_, count)| count).sum::<f64>();
    // The cells lie in the order of their places.
    let mut places: BTreeMap<[i64; 3], f64> = pixels.iter().map(|colour| (cell(*colour, SHARE_SIDE), 0.0)).collect();
    for (place, (here, _)) in places.values_mut().zip(&cells.0) {
        *place = share(*here) / number(pixels.len());
    }
    Ok(pixels.iter().map(|colour| places.get(&cell(*colour, SHARE_SIDE)).copied().unwrap_or_default()).collect())
}

/// What `cell`, which counts `counts`, costs laid in `thread`.
fn cost(cell: Colour, thread: Colour, counts: f64) -> f64 {
    let far = told_apart(cell, thread, STRENGTH);
    far * far * counts
}

/// What each of `cells` costs laid in `thread`.
fn laid(cells: &[(Colour, f64)], thread: Colour) -> Vec<f64> {
    cells.iter().map(|(cell, counts)| cost(*cell, thread, *counts)).collect()
}

/// The least of `row` at `picked`.
fn least(row: &[f64], picked: &[usize]) -> f64 {
    picked.iter().filter_map(|at| row.get(*at)).copied().fold(f64::INFINITY, f64::min)
}

/// The place of the least of `values` that isn't in `but`, the first of equals.
fn lowest(values: &[f64], but: &[usize]) -> Option<usize> {
    values.iter().enumerate().filter(|(at, _)| !but.contains(at)).min_by(|x, y| x.1.total_cmp(y.1)).map(|(at, _)| at)
}

/// Which of `picked` is the least of `row`, the first of equals, how much that is, and the next.
fn nearest(row: &[f64], picked: &[usize]) -> (usize, f64, f64) {
    picked.iter().enumerate().fold((0, f64::INFINITY, f64::INFINITY), |(which, first, second), (at, thread)| {
        let cost = row.get(*thread).copied().unwrap_or(f64::INFINITY);
        if cost < first { (at, cost, first) } else { (which, first, second.min(cost)) }
    })
}

/// The best swap for a set.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Swap {
    /// The place in the set of a thread, and the thread to take in its place.
    places: Option<(usize, usize)>,
    /// How much that lowers the sum.
    lower: f64,
    /// The sum before.
    sum: f64,
}

/// What each cell costs laid in each thread of a list: a row for a cell.
struct Costs {
    rows: Vec<Vec<f64>>,
    list: usize,
}

impl Costs {
    /// Of `cells` in the threads `list`.
    fn of(cells: &Cells, list: &[Colour], meter: &mut Meter) -> Result<Costs, Exhausted> {
        meter.charge(units(cells.0.len() * list.len()))?;
        let row = |(cell, counts): &(Colour, f64)| list.iter().map(|thread| cost(*cell, *thread, *counts)).collect();
        Ok(Costs { rows: cells.0.iter().map(row).collect(), list: list.len() })
    }

    /// The thread that beside `picked` leaves the least sum.
    fn next(&self, picked: &[usize], meter: &mut Meter) -> Result<Option<usize>, Exhausted> {
        meter.charge(units(self.rows.len() * self.list))?;
        let mut sums = vec![0.0; self.list];
        for row in &self.rows {
            let there = least(row, picked);
            for (sum, cost) in sums.iter_mut().zip(row) {
                *sum += there.min(*cost);
            }
        }
        Ok(lowest(&sums, picked))
    }

    /// The thread nearest a cell drawn by how much `picked` misses it.
    fn missed(&self, picked: &[usize], draws: &mut SplitMix64, meter: &mut Meter) -> Result<Option<usize>, Exhausted> {
        meter.charge(units(self.rows.len() * picked.len()))?;
        let missed: Vec<f64> = self.rows.iter().map(|row| least(row, picked)).collect();
        let row = self.rows.get(drawn(&missed, draws.next_in(0.0, 1.0)));
        Ok(row.and_then(|row| lowest(row, picked)))
    }

    /// The best swap for the set `picked`. Every swap is weighed at once, by each cell's nearest thread and next.
    fn swap(&self, picked: &[usize], meter: &mut Meter) -> Result<Swap, Exhausted> {
        meter.charge(units(self.rows.len() * self.list))?;
        let mut sum = 0.0;
        // How much further each thread brings the sum beside all of `picked`, and how much more beside all but one.
        let mut beside = vec![0.0; self.list];
        let mut without = vec![vec![0.0; self.list]; picked.len()];
        for row in &self.rows {
            let (which, first, second) = nearest(row, picked);
            sum += first;
            for ((cost, beside), without) in row.iter().zip(&mut beside).zip(without.get_mut(which).into_iter().flatten()) {
                let kept = cost.min(first);
                *beside += kept - first;
                *without += cost.min(second) - kept;
            }
        }
        let mut best = (None, 0.0);
        for (which, without) in without.iter().enumerate() {
            for (thread, (beside, more)) in beside.iter().zip(without).enumerate().filter(|(thread, _)| !picked.contains(thread)) {
                if beside + more < best.1 {
                    best = (Some((which, thread)), beside + more);
                }
            }
        }
        Ok(Swap { places: best.0, lower: -best.1, sum })
    }

    /// The set `picked` swapped until no swap lowers the sum, in order, and the sum.
    fn settled(&self, mut picked: Vec<usize>, meter: &mut Meter) -> Result<(Vec<usize>, f64), Exhausted> {
        loop {
            let Swap { places, lower, sum } = self.swap(&picked, meter)?;
            let place = places.filter(|_| lower > SMALL.0 * sum).and_then(|(which, thread)| Some((picked.get_mut(which)?, thread)));
            let Some((place, thread)) = place else {
                picked.sort_unstable();
                return Ok((picked, sum));
            };
            *place = thread;
        }
    }

    /// `count` threads to begin from: `first` and those that the ones before miss, drawn; or without `first` one after
    /// another the thread that leaves the least sum.
    fn begun(&self, first: Option<usize>, count: usize, draws: &mut SplitMix64, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let mut picked: Vec<usize> = first.into_iter().collect();
        while picked.len() < count {
            let next = if first.is_some() { self.missed(&picked, draws, meter)? } else { self.next(&picked, meter)? };
            let Some(next) = next else { break };
            picked.push(next);
        }
        Ok(picked)
    }
}

/// The place in `values` that a share `at` of their sum falls in; the last for one past them.
fn drawn(values: &[f64], at: f64) -> usize {
    let mut left = at * values.iter().sum::<f64>();
    let there = values.iter().position(|value| {
        left -= value;
        left < 0.0
    });
    there.unwrap_or(values.len().saturating_sub(1))
}

/// The steps a colour is polished by: lighter and darker, and 8 ways in the plane of hues.
const WAYS: [Colour; 10] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
    [0.0, 1.0, 1.0],
    [0.0, -1.0, -1.0],
    [0.0, 1.0, -1.0],
    [0.0, -1.0, 1.0],
];

/// Where `colour` moves by one step of `step` so that `cells`, which cost `others` in the other colours, cost least, when
/// that is under `sum`; and what they cost then.
fn moved(cells: &[(Colour, f64)], others: &[f64], [l, a, b]: Colour, step: f64, sum: f64) -> Option<(Colour, f64)> {
    let ways = WAYS.map(|[x, y, z]| [l + x * step, a + y * step, b + z * step]).into_iter().filter(|[l, ..]| (0.0..=100.0).contains(l));
    let sums = ways.map(|way| (way, cells.iter().zip(others).map(|((cell, counts), other)| cost(*cell, way, *counts).min(*other)).sum::<f64>()));
    sums.min_by(|x, y| x.1.total_cmp(&y.1)).filter(|(_, there)| *there < sum * (1.0 - SMALL.1))
}

/// How many sets of `count` colours are polished.
fn polished_of(count: usize) -> usize {
    let (sets, colours) = POLISHED;
    let work = |count: usize| count * (count + WAYS.len());
    (sets * work(colours) / work(count.max(colours))).max(1)
}

/// `colours`, each moved by smaller and smaller steps while what `cells` cost falls; and what they cost.
fn polished(cells: &[(Colour, f64)], mut colours: Vec<Colour>, meter: &mut Meter) -> Result<(Vec<Colour>, f64), Exhausted> {
    meter.charge(units(cells.len() * colours.len()))?;
    let mut costs: Vec<Vec<f64>> = colours.iter().map(|colour| laid(cells, *colour)).collect();
    let all = |costs: &[Vec<f64>], but: usize| {
        let others = costs.iter().enumerate().filter(|(at, _)| *at != but);
        others.fold(vec![f64::INFINITY; cells.len()], |least, (_, cost)| lesser(&least, cost))
    };
    let mut sum: f64 = all(&costs, usize::MAX).iter().sum();
    let mut step = STEP.0;
    while step >= STEP.1 {
        let mut still = true;
        for at in 0..colours.len() {
            meter.charge(units(cells.len() * (colours.len() + WAYS.len())))?;
            let others = all(&costs, at);
            let Some((colour, cost)) = colours.get_mut(at).zip(costs.get_mut(at)) else { continue };
            if let Some((there, lower)) = moved(cells, &others, *colour, step, sum) {
                (*colour, *cost, sum, still) = (there, laid(cells, there), lower, false);
            }
        }
        if still {
            step /= 2.0;
        }
    }
    Ok((colours, sum))
}

/// A photo's colours, and what each counts.
#[derive(Clone, Debug)]
pub struct Crowd {
    /// The cells the sum is told by.
    fine: Cells,
    /// The cells a set is looked for in.
    few: Cells,
}

impl Crowd {
    /// The colours of `sheet`, whose pixels stand out by `out` and count as many times as `times` says, 1 where it says
    /// nothing; nothing when it has no opaque pixel.
    pub fn of(sheet: &Sheet, (out, times): (&[f64], &[f64]), meter: &mut Meter) -> Result<Option<Crowd>, Exhausted> {
        let (smooth, fine) = (sheet.smooth(SMOOTH_MM, meter)?, sheet.fine(FINE_MM, meter)?);
        let shares = shares(&smooth.iter().filter_map(|colour| *colour).collect::<Vec<_>>(), meter)?;
        let times = times.iter().copied().chain(std::iter::repeat(1.0));
        let opaque = smooth.iter().zip(&fine).zip(out).zip(times).filter_map(|(((colour, fine), out), times)| Some(((*colour)?, fine, out, times)));
        let pixels = opaque.zip(shares).map(|(([l, a, b], fine, out, times), share)| ([crisper(l, *fine), a, b], counts(share, *out) * times));
        let pixels: Vec<(Colour, f64)> = pixels.collect();
        if pixels.is_empty() {
            return Ok(None);
        }
        Ok(Some(Crowd { fine: Cells::of(&pixels, FINE_SIDE, meter)?, few: Cells::few(&pixels, MOST_CELLS, meter)? }))
    }

    /// `count` colours of the photo's own, or fewer when it has fewer, each once.
    pub fn own(&self, count: usize, meter: &mut Meter) -> Result<Vec<Rgb>, Exhausted> {
        let list: Vec<Colour> = self.few.0.iter().map(|(cell, _)| *cell).collect();
        let mut sets = self.sets(&list, count.min(list.len()), meter)?;
        sets.truncate(polished_of(count));
        // A photo of very many colours has work for some of the sets alone. They are polished one after another, the best first, so the
        // best of those done is close to the best of all.
        let mut best: Option<(Vec<Colour>, f64)> = None;
        for set in sets {
            let set = set.iter().filter_map(|at| list.get(*at)).copied().collect();
            match polished(&self.fine.0, set, meter) {
                // The first of equals.
                Ok(found) => best = best.filter(|best| best.1 <= found.1).or(Some(found)),
                Err(_) if best.is_some() => break,
                Err(none) => return Err(none),
            }
        }
        Ok(once(&best.map(|(colours, _)| colours).unwrap_or_default()))
    }

    /// The thread that the start `start` begins from: none, then the cell that counts most, and then one drawn of `list`.
    fn first(&self, start: usize, list: usize, draws: &mut SplitMix64) -> Option<usize> {
        match start {
            0 => None,
            1 => self.few.most(),
            _ => usize::try_from(draws.next_u64() % units(list).max(1)).ok(),
        }
    }

    /// The sets of `count` of `list`, the colours of the few cells, that no swap makes better, the best first, each once.
    fn sets(&self, list: &[Colour], count: usize, meter: &mut Meter) -> Result<Vec<Vec<usize>>, Exhausted> {
        let costs = Costs::of(&self.few, list, meter)?;
        let mut draws = SplitMix64::new(SEED);
        let mut found: Vec<(Vec<usize>, f64)> = Vec::new();
        for start in 0..STARTS {
            let first = self.first(start, list.len(), &mut draws);
            let set = costs.settled(costs.begun(first, count, &mut draws, meter)?, meter)?;
            if !found.iter().any(|(there, _)| *there == set.0) {
                found.push(set);
            }
        }
        found.sort_by(|x, y| x.1.total_cmp(&y.1));
        Ok(found.into_iter().map(|(set, _)| set).collect())
    }

    /// `count` of the threads a person `named`: every kept one, and the best of the others.
    pub fn named(&self, named: &Named, count: usize, meter: &mut Meter) -> Result<Vec<Rgb>, Exhausted> {
        self.among(&named.kept, &named.others, count, meter)
    }

    /// The threads `kept`, and with them the best of `others`, `count` in all.
    fn among(&self, kept: &[Rgb], others: &[Rgb], count: usize, meter: &mut Meter) -> Result<Vec<Rgb>, Exhausted> {
        // What each cell costs laid in a thread.
        let cells = &self.fine.0;
        let cost = |rgb: &Rgb| laid(cells, colour(*rgb));
        meter.charge(units(cells.len() * (kept.len() + others.len())))?;
        let costs: Vec<Vec<f64>> = others.iter().map(cost).collect();
        let kept_costs = kept.iter().map(cost).fold(vec![f64::INFINITY; cells.len()], |least, cost| lesser(&least, &cost));
        let mut picked: Vec<usize> = Vec::new();
        let left = count.saturating_sub(kept.len()).min(others.len());
        // The best thread beside the kept ones and those picked but `but`, the first of equals.
        let best = |picked: &[usize], but: Option<usize>, meter: &mut Meter| -> Result<Option<usize>, Exhausted> {
            meter.charge(units(cells.len() * (picked.len() + costs.len())))?;
            let there = picked.iter().filter(|at| Some(**at) != but).filter_map(|at| costs.get(*at));
            let least = there.fold(kept_costs.clone(), |least, cost| lesser(&least, cost));
            let free = costs.iter().enumerate().filter(|(at, _)| Some(*at) == but || !picked.contains(at));
            let sums = free.map(|(at, cost)| (at, least.iter().zip(cost).map(|(x, y)| x.min(*y)).sum::<f64>()));
            Ok(sums.min_by(|x, y| x.1.total_cmp(&y.1)).map(|(at, _)| at))
        };
        while picked.len() < left {
            let Some(at) = best(&picked, None, meter)? else { break };
            picked.push(at);
        }
        for _ in 0..SWAPS {
            let before = picked.clone();
            for i in 0..picked.len() {
                let but = picked.get(i).copied();
                if let (Some(better), Some(at)) = (best(&picked, but, meter)?, picked.get_mut(i)) {
                    *at = better;
                }
            }
            if picked == before {
                break;
            }
        }
        Ok(kept.iter().chain(picked.iter().filter_map(|at| others.get(*at))).copied().collect())
    }
}

/// `colours` as a screen shows them, each once.
fn once(colours: &[Colour]) -> Vec<Rgb> {
    let mut own: Vec<Rgb> = Vec::with_capacity(colours.len());
    for rgb in colours.iter().map(|[l, a, b]| Lab { l: *l, a: *a, b: *b }.to_rgb()) {
        if !own.contains(&rgb) {
            own.push(rgb);
        }
    }
    own
}

/// The lesser of each 2 of `x` and `y`.
fn lesser(x: &[f64], y: &[f64]) -> Vec<f64> {
    x.iter().zip(y).map(|(x, y)| x.min(*y)).collect()
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    /// A crowd of greys, each a lightness and how much it counts.
    fn crowd(greys: &[(f64, f64)]) -> Crowd {
        let cells = Cells(greys.iter().map(|(l, counts)| ([*l, 0.0, 0.0], *counts)).collect());
        Crowd { fine: cells.clone(), few: cells }
    }

    fn grey(code: u8) -> Rgb {
        Rgb::new(code, code, code)
    }

    #[test]
    fn req_cli_031_the_threads_are_picked_together_and_not_one_after_another() {
        // Greys at 25 and 75. The one thread nearest both is between them, and picked first. With 2, each has its own.
        let greys = crowd(&[(colour(grey(60))[0], 1.0), (colour(grey(180))[0], 1.0)]);
        let list = [grey(120), grey(60), grey(180)];
        let picked = |count: usize| greys.among(&[], &list, count, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(picked(1), [grey(120)]);
        let mut two = picked(2);
        two.sort_unstable();
        assert_eq!(two, [grey(60), grey(180)]);
        // A kept one is always there, and the other is the best beside it.
        assert_eq!(greys.among(&[grey(180)], &list, 2, &mut Budget::DEFAULT.meter()).unwrap(), [grey(180), grey(60)]);
        assert_eq!((picked(0).len(), picked(9).len()), (0, 3));
    }

    /// Costs of `rows`, each a cell's in each thread.
    fn costs(rows: &[&[f64]]) -> Costs {
        Costs { rows: rows.iter().map(|row| row.to_vec()).collect(), list: rows[0].len() }
    }

    #[test]
    fn req_cli_031_every_pixel_counts_in_the_cell_of_its_colour() {
        let mut meter = Budget::DEFAULT.meter();
        // 2 pixels in one cell of 5, one of them counting 3 times, and one in the next. A cell under 0 is another.
        let pixels = [([51.0, 1.0, 1.0], 1.0), ([54.0, 3.0, 1.0], 3.0), ([56.0, 1.0, 1.0], 2.0), ([51.0, -1.0, 1.0], 7.0)];
        let cells = Cells::of(&pixels, 5.0, &mut meter).unwrap();
        assert_eq!(cells.0, [([51.0, -1.0, 1.0], 7.0), ([53.25, 2.5, 1.0], 4.0), ([56.0, 1.0, 1.0], 2.0)]);
        assert_eq!(cells.most(), Some(0));
        // Larger cells, so that there are no more than asked.
        assert_eq!(Cells::few(&pixels, 3, &mut meter).unwrap().0.len(), 3);
        assert_eq!(Cells::few(&pixels, 2, &mut meter).unwrap().0.len(), 2);
    }

    #[test]
    fn req_cli_031_a_pixel_shares_its_colour_with_all_that_are_about_it() {
        // 3 greys within 12 of each other, and one far off.
        let greys = [50.0, 50.0, 58.0, 90.0].map(|l| [l, 0.0, 0.0]);
        assert_eq!(shares(&greys, &mut Budget::DEFAULT.meter()).unwrap(), [0.75, 0.75, 0.75, 0.25]);
        // 12 is no longer about it.
        assert_eq!(shares(&[[48.0, 0.0, 0.0], [60.0, 0.0, 0.0]], &mut Budget::DEFAULT.meter()).unwrap(), [0.5, 0.5]);
    }

    #[test]
    fn req_cli_031_a_set_takes_the_best_of_all_swaps_until_none_is_better() {
        let mut meter = Budget::DEFAULT.meter();
        // 3 cells in 4 threads. Thread 3 is fair for all, and the others good for one each.
        let costs = costs(&[&[0.0, 9.0, 9.0, 4.0], &[9.0, 0.0, 9.0, 4.0], &[9.0, 8.0, 0.0, 4.0]]);
        // Beside 0 and 3 the sum is 8. With 2 for 0 it is 8 too, and with 1 for 3 it is 8. None is lower.
        assert_eq!(costs.swap(&[0, 3], &mut meter).unwrap(), Swap { places: None, lower: 0.0, sum: 8.0 });
        // Beside 0 and 1 it is 8: none lower. With only 0 it is 18, and 3 for it makes that 12.
        assert_eq!(costs.swap(&[0], &mut meter).unwrap(), Swap { places: Some((0, 3)), lower: 6.0, sum: 18.0 });
        assert_eq!(costs.settled(vec![0], &mut meter).unwrap(), (vec![3], 12.0));
        // Of 3 threads the fair one is one too many.
        assert_eq!(costs.swap(&[0, 3, 1], &mut meter).unwrap(), Swap { places: Some((1, 2)), lower: 4.0, sum: 4.0 });
        assert_eq!(costs.settled(vec![3, 1, 0], &mut meter).unwrap(), (vec![0, 1, 2], 0.0));
    }

    #[test]
    fn req_cli_031_a_set_begins_with_what_it_misses_most() {
        let (mut meter, mut draws) = (Budget::DEFAULT.meter(), SplitMix64::new(1));
        let costs = costs(&[&[0.0, 9.0, 9.0, 4.0], &[9.0, 0.0, 9.0, 4.0], &[9.0, 8.0, 0.0, 4.0]]);
        assert_eq!(costs.next(&[], &mut meter).unwrap(), Some(3));
        assert_eq!(costs.next(&[3], &mut meter).unwrap(), Some(0));
        assert_eq!(costs.begun(None, 2, &mut draws, &mut meter).unwrap(), [3, 0]);
        // Only cell 2 is missed beside 0 and 1.
        assert_eq!(costs.missed(&[0, 1], &mut draws, &mut meter).unwrap(), Some(2));
        let begun = costs.begun(Some(1), 9, &mut draws, &mut meter).unwrap();
        assert_eq!((begun[0], begun.len()), (1, 4));
        // A share of the sum falls in the value there.
        assert_eq!([0.0, 0.24, 0.26, 0.99, 1.0].map(|at| drawn(&[1.0, 3.0], at)), [0, 0, 1, 1, 1]);
        assert_eq!(nearest(&[5.0, 2.0, 2.0, 1.0], &[0, 1, 2]), (1, 2.0, 2.0));
        assert_eq!((lowest(&[3.0, 1.0, 1.0], &[]), lowest(&[3.0, 1.0, 1.0], &[1]), lowest(&[3.0], &[0])), (Some(1), Some(2), None));
    }

    #[test]
    fn req_cli_031_a_colour_moves_off_the_cells_to_where_it_costs_least() {
        let mut meter = Budget::DEFAULT.meter();
        // Between 2 cells that count alike, and in every direction of hue.
        for to in [[56.0, 0.0, 0.0], [44.0, 0.0, 0.0], [50.0, 6.0, 0.0], [50.0, 0.0, -6.0], [50.0, 6.0, 6.0], [50.0, -6.0, 6.0]] {
            let cells = [([50.0, 0.0, 0.0], 1.0), (to, 1.0)];
            let (colours, sum) = polished(&cells, vec![[50.0, 0.0, 0.0]], &mut meter).unwrap();
            let middle = [0, 1, 2].map(|at| (cells[0].0[at] + to[at]) / 2.0);
            assert!(apart(colours[0], middle) < 0.6, "{to:?}: {:?}", colours[0]);
            assert!(sum < cost(to, cells[0].0, 1.0) * 0.6 && (sum - cost(cells[0].0, colours[0], 1.0) - cost(to, colours[0], 1.0)).abs() < 1e-9);
        }
        // 2 colours share the cells out, and no colour is darker than black.
        let cells = [([0.0, 0.0, 0.0], 1.0), ([4.0, 0.0, 0.0], 1.0), ([80.0, 0.0, 0.0], 1.0)];
        let (colours, sum) = polished(&cells, vec![[4.0, 0.0, 0.0], [79.0, 0.0, 0.0]], &mut meter).unwrap();
        assert_eq!((colours, sum), (vec![[2.0, 0.0, 0.0], [80.0, 0.0, 0.0]], 8.0));
    }

    /// The work that `run` charges.
    fn work<T>(run: impl FnOnce(&mut Meter) -> Result<T, Exhausted>) -> u64 {
        let mut meter = Budget::DEFAULT.meter();
        run(&mut meter).unwrap();
        Budget::DEFAULT.max_work - meter.work_left()
    }

    #[test]
    fn req_cli_031_a_pixel_counts_more_the_rarer_its_colour_and_the_more_it_stands_out() {
        let close = |got: f64, want: f64| assert!((got - want).abs() < 1e-9, "{got} {want}");
        // The fifth root of 32 is 2; and what stands out by 30 or more counts 3 times.
        for (share, out, want) in [(1.0, 0.0, 1.0), (1.0 / 32.0, 0.0, 2.0), (1.0, 15.0, 2.0), (1.0, 60.0, 3.0), (1.0 / 32.0, 30.0, 6.0)] {
            close(counts(share, out), want);
        }
        close(counts(0.0, 0.0), counts(0.002, 0.0));
        // A tenth of the fine light and dark is added, up to white.
        assert_eq!([crisper(50.0, 20.0), crisper(50.0, -20.0), crisper(99.0, 20.0), crisper(1.0, -20.0)], [52.0, 48.0, 100.0, 0.0]);
        // 10 apart costs 100, times what a cell counts.
        assert_eq!(cost([50.0, 0.0, 0.0], [60.0, 0.0, 0.0], 2.0), 200.0);
    }

    #[test]
    fn req_cli_031_cells_grow_by_half_a_step_until_they_are_few_enough() {
        let mut meter = Budget::DEFAULT.meter();
        let pixels: Vec<(Colour, f64)> = [1.0, 6.2, 11.1, 16.7, 21.3, 26.9].map(|l| ([l, 0.0, 0.0], 1.0)).to_vec();
        for most in 1..=6 {
            let first = (0..).map(|step| Cells::of(&pixels, 5.0 + 0.5 * f64::from(step), &mut meter).unwrap()).find(|cells| cells.0.len() <= most);
            assert_eq!(Cells::few(&pixels, most, &mut meter).unwrap().0, first.unwrap().0, "{most}");
        }
        let cells = |counts: [f64; 3]| Cells(counts.map(|counts| ([0.0; 3], counts)).to_vec());
        assert_eq!([[1.0, 3.0, 2.0], [1.0, 3.0, 3.0], [2.0, 1.0, 1.0]].map(|counts| cells(counts).most()), [Some(1), Some(1), Some(0)]);
    }

    #[test]
    fn req_cli_031_a_swap_must_lower_the_sum_by_a_hundred_thousandth() {
        // 1 of 100,000 is no more than that; 2 are.
        for (other, picked) in [(99_999.0, 0), (99_998.0, 1)] {
            let settled = costs(&[&[100_000.0, other]]).settled(vec![0], &mut Budget::DEFAULT.meter()).unwrap();
            assert_eq!(settled.0, [picked]);
        }
        // Just a quarter of the sum is past the first value, which is a quarter of it.
        assert_eq!([0.2499, 0.25].map(|at| drawn(&[1.0, 3.0], at)), [0, 1]);
    }

    #[test]
    fn req_cli_031_a_colour_tries_a_step_each_way_and_takes_the_first_of_equals() {
        let from = [50.0, 0.0, 0.0];
        let only = [f64::INFINITY; 2];
        for way in [
            [2.0, 0.0, 0.0],
            [-2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            [0.0, -2.0, 0.0],
            [0.0, 0.0, 2.0],
            [0.0, 0.0, -2.0],
            [0.0, 2.0, 2.0],
            [0.0, -2.0, -2.0],
            [0.0, 2.0, -2.0],
            [0.0, -2.0, 2.0],
        ] {
            let there = [0, 1, 2].map(|at| from[at] + way[at]);
            assert_eq!(moved(&[(there, 1.0)], &only, from, 2.0, 1.0), Some((there, 0.0)));
        }
        // Between 2 cells just as far on both sides, it moves to the first way there is: lighter, redder, yellower.
        for part in 0..3 {
            let beside = |by: f64| [0, 1, 2].map(|at| if at == part { from[at] + by } else { from[at] });
            let cells = [(beside(9.0), 1.0), (beside(-9.0), 1.0)];
            // What one costs there is kept for the other colours, so that moving to either pays alike.
            let moved = moved(&cells, &[100.0, 100.0], from, 3.0, 1e3).unwrap().0;
            assert_eq!(moved, beside(3.0), "{part}");
        }
        // Not when it costs as much, and never lighter than white.
        assert_eq!(moved(&[(from, 1.0)], &[0.0], from, 2.0, 0.0), None);
        assert_eq!(moved(&[([103.0, 0.0, 0.0], 1.0)], &only, [99.0, 0.0, 0.0], 2.0, 16.0), None);
    }

    #[test]
    fn req_cli_031_every_step_of_the_pick_charges_for_what_it_goes_through() {
        // 4 pixels in 3 cells, each held against each.
        assert_eq!(work(|meter| shares(&[50.0, 50.0, 58.0, 90.0].map(|l| [l, 0.0, 0.0]), meter)), 4 + 9);
        let greys = crowd(&[(20.0, 1.0), (50.0, 1.0), (80.0, 1.0)]);
        let list = [[30.0, 0.0, 0.0], [60.0, 0.0, 0.0], [70.0, 0.0, 0.0], [90.0, 0.0, 0.0]];
        assert_eq!(work(|meter| Costs::of(&greys.few, &list, meter)), 12);
        let costs = Costs::of(&greys.few, &list, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!([work(|meter| costs.next(&[0], meter)), work(|meter| costs.swap(&[0, 1], meter))], [12, 12]);
        assert_eq!(work(|meter| costs.missed(&[0, 1], &mut SplitMix64::new(1), meter)), 6);
        // 3 cells in 1 colour, which stays through its 4 steps of 2 down to a quarter: each looks at it and at 10 ways.
        let still = |meter: &mut Meter| polished(&[([50.0, 0.0, 0.0], 1.0); 3], vec![[50.0, 0.0, 0.0]], meter);
        assert_eq!(work(still), 3 + 4 * 3 * 11);
        // In 2 colours each of them is looked at beside the other.
        let both = |meter: &mut Meter| polished(&[([50.0, 0.0, 0.0], 1.0); 3], vec![[50.0, 0.0, 0.0]; 2], meter);
        assert_eq!(work(both), 6 + 4 * 2 * 3 * 12);
        // Of 3 threads 2, beside a kept one: all 4 are laid, and then each of 3 is held against those picked, none and one;
        // and in a round of swaps, where none is better, against both twice.
        let list = [grey(60), grey(120), grey(180)];
        assert_eq!(work(|meter| greys.among(&[grey(90)], &list, 3, meter)), 3 * 4 + 3 * 3 + 3 * 4 + 2 * 3 * 5);
    }

    #[test]
    fn req_cli_031_a_photo_of_more_colours_than_there_is_work_for_takes_the_best_set_polished() {
        // 30 greys that count by turns, laid in 6 colours.
        let greys: Vec<(f64, f64)> = (0..30).map(|k| (f64::from(k) * 100.0 / 30.0, f64::from(1 + k * 3 % 5))).collect();
        let crowd = crowd(&greys);
        let list: Vec<Colour> = crowd.few.0.iter().map(|(cell, _)| *cell).collect();
        let sets = crowd.sets(&list, 6, &mut Budget::DEFAULT.meter()).unwrap();
        let mut spent = work(|meter| crowd.sets(&list, 6, meter));
        let within = |max_work: u64| crowd.own(6, &mut Budget { max_work, ..Budget::DEFAULT }.meter());
        // Without work for one set there is no answer.
        let mut best: Option<(Vec<Rgb>, f64)> = None;
        let mut better = 0;
        for set in &sets[..polished_of(6).min(sets.len())] {
            let set = || set.iter().map(|at| list[*at]).collect();
            spent += work(|meter| polished(&crowd.fine.0, set(), meter));
            // A unit short of this set the answer is the best of those before it, and with it this one too.
            assert_eq!(within(spent - 1).ok(), best.clone().map(|(colours, _)| colours));
            let (colours, sum) = polished(&crowd.fine.0, set(), &mut Budget::DEFAULT.meter()).unwrap();
            if best.as_ref().is_none_or(|best| sum < best.1) {
                (best, better) = (Some((once(&colours), sum)), better + 1);
            }
            assert_eq!(within(spent).ok(), best.clone().map(|(colours, _)| colours));
        }
        // Here 3 of the later sets are each better than all before them, and some are worse.
        assert_eq!((better, sets.len()), (4, 9));
    }

    #[test]
    fn req_cli_031_fewer_sets_are_polished_of_more_colours() {
        // 8 colours and 10 ways for each are 144, 12 are 264, 14 are 336 and 30 are 1,200.
        assert_eq!([2, 8, 12, 14, 30, 61].map(polished_of), [10, 10, 5, 4, 1, 1]);
    }

    #[test]
    fn req_cli_031_a_photo_of_few_colours_gives_each_of_them_once() {
        let mut meter = Budget::DEFAULT.meter();
        let greys = crowd(&[(colour(grey(60))[0], 1.0), (colour(grey(120))[0], 5.0), (colour(grey(180))[0], 1.0)]);
        let list: Vec<Colour> = greys.few.0.iter().map(|(cell, _)| *cell).collect();
        // Every start ends in one of the sets no swap makes better, each told once, the best first.
        assert_eq!(greys.sets(&list, 3, &mut meter).unwrap(), [[0, 1, 2]]);
        let sets = greys.sets(&list, 2, &mut meter).unwrap();
        assert!(sets[0].contains(&1) && sets.iter().enumerate().all(|(at, set)| !sets[..at].contains(set)), "{sets:?}");
        let mut own = greys.own(9, &mut meter).unwrap();
        own.sort_unstable();
        assert_eq!(own, [grey(60), grey(120), grey(180)]);
        // 2 colours that a screen shows alike are one.
        assert_eq!(once(&[colour(grey(60)), colour(grey(120)), colour(grey(60)).map(|part| part + 1e-6)]), [grey(60), grey(120)]);
        // The search begins from none, from what counts most, and from any there is.
        let mut draws = SplitMix64::new(1);
        assert_eq!([0, 1].map(|start| greys.first(start, 3, &mut draws)), [None, Some(1)]);
        let mut drawn: Vec<usize> = (2..40).filter_map(|start| greys.first(start, 3, &mut draws)).collect();
        assert_eq!(drawn.len(), 38);
        drawn.sort_unstable();
        drawn.dedup();
        assert_eq!(drawn, [0, 1, 2]);
    }

    #[test]
    fn req_cli_031_the_pixels_of_a_photo_are_its_crowd_and_a_clear_picture_has_none() {
        let mut meter = Budget::DEFAULT.meter();
        // 4 pixels, too far apart to be smoothed into each other: 3 dark ones, and a transparent one.
        let mut sheet = |alpha: u8| {
            let rgba: Vec<u8> = (0..4).flat_map(|at| [60, 60, 60, if at < 3 { alpha } else { 0 }]).collect();
            let picture = crate::photo::Pixels { width: 4, height: 1, rgba: &rgba };
            Sheet::of(picture, stitchcraft_core::Mm::new(1.0).unwrap(), super::super::sheet::FEW, &mut meter).unwrap()
        };
        let (dark, clear) = (sheet(255), sheet(0));
        let crowd = Crowd::of(&dark, (&[0.0, 15.0, 60.0, 60.0], &[]), &mut meter).unwrap().unwrap();
        let [(cell, counts)] = crowd.fine.0.as_slice() else { panic!("{crowd:?}") };
        // All of it is about one colour, and they stand out by nothing, half and all: 1, 2 and 3.
        assert!(apart(*cell, colour(grey(60))) < 1e-9 && (counts - 6.0).abs() < 1e-9, "{crowd:?}");
        // Told to count a quarter, once and 3 times as much, they come to 0.25, 2 and 9.
        let crowd_told = Crowd::of(&dark, (&[0.0, 15.0, 60.0, 60.0], &[0.25, 1.0, 3.0, 9.0]), &mut meter).unwrap().unwrap();
        assert!((crowd_told.fine.0[0].1 - 11.25).abs() < 1e-9, "{crowd_told:?}");
        assert!(Crowd::of(&clear, (&[0.0; 4], &[]), &mut meter).unwrap().is_none());
        let named = Named { kept: vec![grey(60)], others: vec![grey(120)] };
        assert_eq!(crowd.named(&named, 1, &mut meter).unwrap(), [grey(60)]);
    }
}
