//! The colours picked for a photo: the few that, each part of the photo laid in the nearest, stay closest to it.
//!
//! **What is counted.** The sum, over an even sample of the photo's pixels ([`SAMPLE`]), of the square of the
//! distance to the nearest colour picked. The square is what brings back a small red roof: a colour nothing picked
//! stands near costs more than its area. A pixel also counts by the share of its colour in the photo to the power
//! [`RARE`], and up to [`OUT`] times more where it stands out from what is round it, as an eye or a nose does.
//!
//! **Hue counts twice** ([`super::told_apart`]), and the strength of a colour [`STRENGTH`] times what lightness does.
//! A thread of another hue is what a person sees first: fur gone pink, or one eye green and the other grey.
//!
//! **From a list, all together.** The kept threads are picked first, and then one after another the thread that lowers
//! the sum most, and each is swapped for a better one while there is one. So the colours are chosen for the photo as a
//! whole, and none only as the nearest to another choice. With threads named by a person ([`super::Named`]) the list is
//! theirs. Without, it is the photo's own [`LISTED`] most different colours.

use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::{Exhausted, Meter, math};
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::Lab;

use super::sheet::Sheet;
use super::{Colour, Named, apart, colour, number, told_apart, units};

/// How much a difference in a colour's strength counts against one in lightness.
pub const STRENGTH: f64 = 1.5;
/// The power of a colour's share of the photo that its pixels count by.
pub const RARE: f64 = -0.2;
/// How much more than any other a pixel counts that stands out by [`super::STANDS_OUT`] or more.
pub const OUT: f64 = 2.0;
/// The least share a colour counts as having.
const LEAST_SHARE: f64 = 0.002;
/// How many pixels of the photo are looked at.
pub const SAMPLE: usize = 5_000;
/// How many colours a photo is sorted into to tell the rare ones.
const CLASSES: usize = 24;
/// How many of the photo's own colours the pick is made from.
pub const LISTED: usize = 360;
/// How much of its fine light and dark is added to a pixel once more.
const FINER: f64 = 0.1;
/// The standard deviation of the average the fine light and dark is taken from, in millimetres.
pub const FINE_MM: f64 = 0.3;
/// The standard deviation of the smoothing, in millimetres.
const SMOOTH_MM: f64 = 0.15;
/// How often the classes settle, at the most.
const SETTLE: usize = 8;
/// A colour is settled when none of its 3 numbers moves by this much.
const SETTLED: f64 = 0.3;
/// How often the threads picked are each tried against the others, at the most.
const SWAPS: usize = 10;
/// The seed of the sample.
const SEED: u64 = 2;

/// The number of the colour of `colours` nearest `to`, the first of equals, and how far it is.
fn nearest(colours: &[Colour], to: Colour) -> Option<(usize, f64)> {
    colours.iter().map(|colour| apart(*colour, to)).enumerate().min_by(|x, y| x.1.total_cmp(&y.1))
}

/// A sample of a photo's pixels.
#[derive(Clone, Debug)]
pub struct Crowd {
    /// The pixels, each with how much it counts.
    pixels: Vec<(Colour, f64)>,
    /// The photo's own colours.
    own: Vec<Rgb>,
}

impl Crowd {
    /// The sample of `sheet`, whose pixels stand out by `out`; nothing when it has no opaque pixel.
    pub fn of(sheet: &Sheet, out: &[f64], meter: &mut Meter) -> Result<Option<Crowd>, Exhausted> {
        let (smooth, fine) = (sheet.smooth(SMOOTH_MM, meter)?, sheet.fine(FINE_MM, meter)?);
        let opaque = smooth.iter().zip(&fine).zip(out).filter_map(|((colour, fine), out)| Some(((*colour)?, *fine, *out))).collect();
        let sample = sampled(opaque);
        let colours: Vec<Colour> = sample.iter().map(|(colour, ..)| *colour).collect();
        let classes = settled(&colours, spread(&colours, CLASSES, meter)?, SETTLE, meter)?;
        let class: Vec<usize> = colours.iter().map(|colour| nearest(&classes, *colour).map_or(0, |(at, _)| at)).collect();
        let mut counts = vec![0usize; classes.len()];
        for class in &class {
            if let Some(count) = counts.get_mut(*class) {
                *count += 1;
            }
        }
        let share = |class: usize| number(counts.get(class).copied().unwrap_or_default()) / number(colours.len());
        let pixels = sample.iter().zip(&class).map(|(&([l, a, b], fine, out), class)| {
            let counts = math::pow(share(*class).max(LEAST_SHARE), RARE) * (1.0 + OUT * super::stands(out));
            ([(l + FINER * fine).clamp(0.0, 100.0), a, b], counts)
        });
        let pixels: Vec<(Colour, f64)> = pixels.collect();
        let mut own: Vec<Rgb> = Vec::with_capacity(LISTED);
        for [l, a, b] in settled(&colours, spread(&colours, LISTED, meter)?, 1, meter)? {
            let rgb = Lab { l, a, b }.to_rgb();
            if !own.contains(&rgb) {
                own.push(rgb);
            }
        }
        Ok((!pixels.is_empty()).then_some(Crowd { pixels, own }))
    }

    /// `count` colours of the photo's own, or fewer when it has fewer, each once.
    pub fn own(&self, count: usize, meter: &mut Meter) -> Result<Vec<Rgb>, Exhausted> {
        self.among(&[], &self.own, count, meter)
    }

    /// `count` of the threads a person `named`: every kept one, and the best of the others.
    pub fn named(&self, named: &Named, count: usize, meter: &mut Meter) -> Result<Vec<Rgb>, Exhausted> {
        self.among(&named.kept, &named.others, count, meter)
    }

    /// The threads `kept`, and with them the best of `others`, `count` in all.
    fn among(&self, kept: &[Rgb], others: &[Rgb], count: usize, meter: &mut Meter) -> Result<Vec<Rgb>, Exhausted> {
        // What each pixel costs laid in a thread.
        let cost = |rgb: &Rgb| -> Vec<f64> {
            let thread = colour(*rgb);
            let square = |far: f64| far * far;
            self.pixels.iter().map(|(pixel, counts)| square(told_apart(*pixel, thread, STRENGTH)) * counts).collect()
        };
        meter.charge(units(self.pixels.len() * (kept.len() + others.len())))?;
        let costs: Vec<Vec<f64>> = others.iter().map(cost).collect();
        let kept_costs = kept.iter().map(cost).fold(vec![f64::INFINITY; self.pixels.len()], |least, cost| lesser(&least, &cost));
        let mut picked: Vec<usize> = Vec::new();
        let left = count.saturating_sub(kept.len()).min(others.len());
        // The best thread beside the kept ones and those picked but `but`, the first of equals.
        let best = |picked: &[usize], but: Option<usize>, meter: &mut Meter| -> Result<Option<usize>, Exhausted> {
            meter.charge(units(self.pixels.len() * (picked.len() + costs.len())))?;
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

/// The lesser of each 2 of `x` and `y`.
fn lesser(x: &[f64], y: &[f64]) -> Vec<f64> {
    x.iter().zip(y).map(|(x, y)| x.min(*y)).collect()
}

/// [`SAMPLE`] of `all`, or all of fewer: one from each of as many even parts of them, anywhere in it.
fn sampled<T: Copy>(all: Vec<T>) -> Vec<T> {
    if all.len() <= SAMPLE {
        return all;
    }
    let mut draws = SplitMix64::new(SEED);
    let parts = all.chunks(all.len().div_ceil(SAMPLE));
    let of = |part: &[T]| part.get(usize::try_from(draws.next_u64() % units(part.len())).ok()?).copied();
    parts.filter_map(of).collect()
}

/// `count` of `pixels`, or fewer when no more differ: their middle, and then again and again the pixel furthest from
/// those there are, the first of equals.
fn spread(pixels: &[Colour], count: usize, meter: &mut Meter) -> Result<Vec<Colour>, Exhausted> {
    let mut colours: Vec<Colour> = middle(pixels).into_iter().collect();
    let mut far = vec![f64::INFINITY; pixels.len()];
    while let Some(last) = colours.last().copied().filter(|_| colours.len() < count) {
        meter.charge(units(pixels.len()))?;
        let mut next = (0.0, None);
        for (far, pixel) in far.iter_mut().zip(pixels) {
            *far = far.min(apart(*pixel, last));
            if far.total_cmp(&next.0).is_gt() {
                next = (*far, Some(*pixel));
            }
        }
        let Some(pixel) = next.1 else { break };
        colours.push(pixel);
    }
    Ok(colours)
}

/// `colours` settled on `pixels`, `rounds` times at the most: each the middle of the pixels nearest it. A colour
/// nearest none stays.
fn settled(pixels: &[Colour], mut colours: Vec<Colour>, rounds: usize, meter: &mut Meter) -> Result<Vec<Colour>, Exhausted> {
    for _ in 0..rounds {
        meter.charge(units(pixels.len() * colours.len()))?;
        let mut own: Vec<Vec<Colour>> = vec![Vec::new(); colours.len()];
        for pixel in pixels {
            if let Some(own) = nearest(&colours, *pixel).and_then(|(at, _)| own.get_mut(at)) {
                own.push(*pixel);
            }
        }
        let next: Vec<Colour> = colours.iter().zip(&own).map(|(colour, own)| middle(own).unwrap_or(*colour)).collect();
        let still = colours.iter().flatten().zip(next.iter().flatten()).all(|(x, y)| (x - y).abs() < SETTLED);
        colours = next;
        if still {
            break;
        }
    }
    Ok(colours)
}

/// The middle of `pixels`: of each of a colour's 3 numbers, the one that half of them lie under; nothing of none.
fn middle(pixels: &[Colour]) -> Option<Colour> {
    let of = |channel: usize| {
        let mut values: Vec<f64> = pixels.iter().filter_map(|colour| colour.get(channel).copied()).collect();
        values.sort_by(f64::total_cmp);
        values.get(values.len() / 2).copied()
    };
    Some([of(0)?, of(1)?, of(2)?])
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    /// A crowd of greys, each a lightness and how much it counts.
    fn crowd(greys: &[(f64, f64)]) -> Crowd {
        Crowd { pixels: greys.iter().map(|(l, counts)| ([*l, 0.0, 0.0], *counts)).collect(), own: Vec::new() }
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

    #[test]
    fn req_cli_031_a_photos_colours_are_spread_from_its_middle_and_settle_on_its_pixels() {
        let pixels: Vec<Colour> = [10.0, 11.0, 12.0, 50.0, 90.0].map(|l| [l, 0.0, 0.0]).to_vec();
        let mut meter = Budget::DEFAULT.meter();
        let of = |colours: Vec<Colour>| colours.into_iter().map(|[l, ..]| l).collect::<Vec<_>>();
        // The middle, and then what lies furthest from what there is.
        assert_eq!(of(spread(&pixels, 3, &mut meter).unwrap()), [12.0, 90.0, 50.0]);
        // No more than there are.
        assert_eq!(spread(&pixels, 9, &mut meter).unwrap().len(), 5);
        // 12 has 10, 11 and 12, whose middle is 11.
        assert_eq!(
            of(settled(&pixels, vec![[12.0, 0.0, 0.0], [90.0, 0.0, 0.0], [50.0, 0.0, 0.0], [200.0, 0.0, 0.0]], 8, &mut meter).unwrap()),
            [11.0, 90.0, 50.0, 200.0]
        );
    }
}
