//! The colours picked for a photo: the few that, each part of the photo laid in the nearest, stay closest to it.
//!
//! **What is counted.** The sum, over an even sample of the photo's pixels ([`SAMPLE`]), of the square of the
//! distance to the nearest colour picked. The square is what brings back a small red roof: a colour nothing picked
//! stands near costs more than its area. A pixel also counts by the share of its colour in the photo to the power
//! [`RARE`], so that a small colour far from the rest gets a thread of its own. Hue counts [`HUE`] times what
//! lightness does, which keeps grey off skin.
//!
//! **How they are found.** The photo's [`CLASSES`] most different colours are merged pair by pair, the merge that
//! moves least first, down to the count asked. Then the colours settle: each pixel goes to its nearest, and each
//! colour to the middle of its pixels. Then a colour that pays little moves to where it pays most, as
//! long as the sum falls by [`WORTH`] or more.
//!
//! **From a list.** With threads named by a person ([`super::Named`]) the kept ones are picked first, and then one
//! after another the thread that lowers the sum most, and each is swapped for a better one while there is one.

use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::{Exhausted, Meter, math};
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::Lab;

use super::sheet::Sheet;
use super::{Colour, Named, apart, number, units};

/// How much a difference in hue counts against one in lightness.
pub const HUE: f64 = 1.5;
/// The power of a colour's share of the photo that its pixels count by.
pub const RARE: f64 = -0.4;
/// The least share a colour counts as having.
const LEAST_SHARE: f64 = 0.002;
/// How many pixels of the photo are looked at.
pub const SAMPLE: usize = 8_000;
/// How many colours a photo is sorted into to tell the rare ones, and to start from.
pub const CLASSES: usize = 24;
/// What a move must leave of the sum to be worth making.
pub const WORTH: f64 = 0.99;
/// How often a colour moves, at the most, for each colour picked.
const MOVES: usize = 2;
/// How many pixels a colour that moves is tried at.
const TRIED: usize = 100;
/// How often the colours settle at the most: the classes, the colours at first, and after a move.
const SETTLE: [usize; 3] = [8, 12, 6];
/// A colour is settled when none of its 3 numbers moves by this much.
const SETTLED: f64 = 0.3;
/// How often the threads picked from a list are each tried against the others.
const SWAPS: usize = 4;
/// The seed of the sample.
const SEED: u64 = 2;

/// `colour` with its hue counting [`HUE`] times, to measure a pick with.
pub fn hued([l, a, b]: Colour) -> Colour {
    [l, a * HUE, b * HUE]
}

/// The colour of `rgb`.
pub fn colour(rgb: Rgb) -> Colour {
    let Lab { l, a, b } = Lab::from_rgb(rgb);
    [l, a, b]
}

/// The number of the colour of `colours` nearest `to`, the first of equals, and how far it is.
pub fn nearest(colours: &[Colour], to: Colour) -> Option<(usize, f64)> {
    colours.iter().map(|colour| apart(*colour, to)).enumerate().min_by(|x, y| x.1.total_cmp(&y.1))
}

/// A pixel of the sample: its colour as [`hued`] gives it, and how much it counts.
type Counted = (Colour, f64);

/// A sample of a photo's pixels, with the colours it starts from.
#[derive(Clone, Debug)]
pub struct Crowd {
    /// The pixels.
    pixels: Vec<Counted>,
    /// The photo's classes and the share of each.
    classes: Vec<(Colour, f64)>,
}

impl Crowd {
    /// The sample of `sheet`; nothing when it has no opaque pixel.
    pub fn of(sheet: &Sheet, meter: &mut Meter) -> Result<Option<Crowd>, Exhausted> {
        let sample = sample(sheet, meter)?;
        let even: Vec<Counted> = sample.iter().map(|colour| (*colour, 1.0)).collect();
        let Some(start) = middle(&even) else { return Ok(None) };
        // The colour furthest from those there are, again and again, and then the middles of the pixels nearest each.
        let mut classes = vec![start];
        let mut far: Vec<f64> = sample.iter().map(|colour| apart(*colour, start)).collect();
        while classes.len() < CLASSES {
            meter.charge(units(sample.len()))?;
            let Some((at, _)) = far.iter().enumerate().max_by(|x, y| x.1.total_cmp(y.1).then(y.0.cmp(&x.0))) else { break };
            let Some(&next) = sample.get(at) else { break };
            classes.push(next);
            for (far, colour) in far.iter_mut().zip(&sample) {
                *far = far.min(apart(*colour, next));
            }
        }
        let classes = settled(&even, classes, SETTLE[0], &|_| 1.0, meter)?;
        meter.charge(units(sample.len() * classes.len()))?;
        let class: Vec<usize> = sample.iter().map(|colour| nearest(&classes, *colour).map_or(0, |(at, _)| at)).collect();
        let share = |of: usize| number(class.iter().filter(|class| **class == of).count()) / number(sample.len());
        let classes: Vec<(Colour, f64)> = classes.into_iter().enumerate().map(|(of, colour)| (colour, share(of))).collect();
        let counts: Vec<f64> = classes.iter().map(|(_, share)| math::pow(share.max(LEAST_SHARE), RARE)).collect();
        let pixels = sample.iter().zip(&class).map(|(colour, class)| (hued(*colour), counts.get(*class).copied().unwrap_or(1.0))).collect();
        Ok(Some(Crowd { pixels, classes: classes.into_iter().map(|(colour, share)| (hued(colour), share)).collect() }))
    }

    /// `count` colours of the photo's own, or fewer when it has fewer, each once.
    pub fn own(&self, count: usize, meter: &mut Meter) -> Result<Vec<Rgb>, Exhausted> {
        let square = |far: f64| far.max(1.0);
        let mut colours = settled(&self.pixels, self.merged(count, meter)?, SETTLE[1], &square, meter)?;
        for _ in 0..count.saturating_mul(MOVES) {
            let Some(moved) = self.moved(&colours, meter)? else { break };
            colours = settled(&self.pixels, moved, SETTLE[2], &square, meter)?;
        }
        let mut own: Vec<Rgb> = Vec::with_capacity(colours.len());
        for [l, a, b] in colours {
            let rgb = Lab { l, a: a / HUE, b: b / HUE }.to_rgb();
            if !own.contains(&rgb) {
                own.push(rgb);
            }
        }
        Ok(own)
    }

    /// The classes merged down to `count`, the pair whose merge moves the least area the least far first. A photo
    /// that has fewer classes than `count` starts from the pixels furthest from them too.
    fn merged(&self, count: usize, meter: &mut Meter) -> Result<Vec<Colour>, Exhausted> {
        let mut colours: Vec<(Colour, f64)> = self.classes.iter().map(|(colour, share)| (*colour, share.max(1e-6))).collect();
        while colours.len() > count.max(1) {
            meter.charge(units(colours.len() * colours.len()))?;
            let pairs = colours.iter().enumerate().flat_map(|(i, x)| colours.iter().enumerate().skip(i + 1).map(move |(k, y)| (i, k, x, y)));
            let costs = pairs.map(|(i, k, (x, p), (y, q))| (i, k, apart(*x, *y) * p * q / (p + q)));
            let Some((i, k, _)) = costs.min_by(|x, y| x.2.total_cmp(&y.2)) else { break };
            let (y, q) = colours.remove(k);
            if let Some((x, p)) = colours.get_mut(i) {
                for (x, y) in x.iter_mut().zip(y) {
                    *x = (*x * *p + y * q) / (*p + q);
                }
                *p += q;
            }
        }
        let mut colours: Vec<Colour> = colours.into_iter().map(|(colour, _)| colour).collect();
        while colours.len() < count {
            meter.charge(units(self.pixels.len() * colours.len()))?;
            let far = self.pixels.iter().map(|(pixel, _)| (nearest(&colours, *pixel).map_or(0.0, |(_, far)| far), *pixel));
            let Some((_, next)) = far.max_by(|x, y| x.0.total_cmp(&y.0)).filter(|(far, _)| *far > 0.0) else { break };
            colours.push(next);
        }
        Ok(colours)
    }

    /// `colours` with the one that pays least moved to where it pays most; nothing when that isn't worth it.
    fn moved(&self, colours: &[Colour], meter: &mut Meter) -> Result<Option<Vec<Colour>>, Exhausted> {
        meter.charge(units(self.pixels.len() * (colours.len() + TRIED)))?;
        // For each pixel, how far its nearest colour is and which, and how far the next one.
        let near: Vec<(usize, f64, f64)> = self
            .pixels
            .iter()
            .map(|(pixel, _)| {
                colours.iter().enumerate().fold((0, f64::INFINITY, f64::INFINITY), |(at, first, second), (i, colour)| {
                    let far = apart(*colour, *pixel);
                    if far.total_cmp(&first).is_lt() { (i, far, first) } else { (at, first, second.min(far)) }
                })
            })
            .collect();
        let without = |left: usize| near.iter().map(move |&(at, first, second)| if at == left { second } else { first });
        let sum = |far: &mut dyn Iterator<Item = f64>| -> f64 { far.zip(&self.pixels).map(|(far, (_, counts))| far * far * counts).sum() };
        let all = sum(&mut near.iter().map(|(_, first, _)| *first));
        let least = (0..colours.len()).map(|left| (left, sum(&mut without(left)))).min_by(|x, y| x.1.total_cmp(&y.1));
        let Some((left, rest)) = least.filter(|(_, rest)| rest.is_finite()) else { return Ok(None) };
        // The pixels it is tried at: evenly along what each costs without it, so that the dear ones are tried most.
        let far: Vec<f64> = without(left).collect();
        let mut passed = 0.0;
        let costs: Vec<f64> = far
            .iter()
            .zip(&self.pixels)
            .map(|(far, (_, counts))| {
                passed += far * far * counts;
                passed
            })
            .collect();
        let mut tried: Vec<usize> = (0..TRIED)
            .map(|at| (number(at) + 0.5) / number(TRIED) * rest)
            .map(|mark| costs.partition_point(|cost| cost.total_cmp(&mark).is_lt()))
            .collect();
        tried.dedup();
        let with = |pixel: Colour| sum(&mut far.iter().zip(&self.pixels).map(|(far, (other, _))| far.min(apart(pixel, *other))));
        let best = tried.iter().filter_map(|at| self.pixels.get(*at)).map(|(pixel, _)| (with(*pixel), *pixel)).min_by(|x, y| x.0.total_cmp(&y.0));
        let Some((_, to)) = best.filter(|(now, _)| *now < all * WORTH) else { return Ok(None) };
        let mut moved = colours.to_vec();
        if let Some(colour) = moved.get_mut(left) {
            *colour = to;
        }
        Ok(Some(moved))
    }

    /// `count` of the threads `named`: every kept one, and the best of the others.
    pub fn from_list(&self, named: &Named, count: usize, meter: &mut Meter) -> Result<Vec<Rgb>, Exhausted> {
        let far = |rgb: &Rgb| -> Vec<f64> {
            let thread = hued(colour(*rgb));
            self.pixels.iter().map(|(pixel, counts)| apart(*pixel, thread) * apart(*pixel, thread) * counts).collect()
        };
        meter.charge(units(self.pixels.len() * (named.kept.len() + named.others.len())))?;
        let kept: Vec<Vec<f64>> = named.kept.iter().map(far).collect();
        let others: Vec<Vec<f64>> = named.others.iter().map(far).collect();
        let mut picked: Vec<usize> = Vec::new();
        let left = count.saturating_sub(named.kept.len()).min(others.len());
        // The best thread beside the kept ones and those picked but `but`, and the sum with it.
        let best = |picked: &[usize], but: Option<usize>, meter: &mut Meter| -> Result<Option<(usize, f64)>, Exhausted> {
            meter.charge(units(self.pixels.len() * (kept.len() + picked.len() + others.len())))?;
            let there = kept.iter().chain(picked.iter().filter(|at| Some(**at) != but).filter_map(|at| others.get(*at)));
            let near = there.fold(vec![f64::INFINITY; self.pixels.len()], |near, far| near.iter().zip(far).map(|(x, y)| x.min(*y)).collect());
            let free = others.iter().enumerate().filter(|(at, _)| Some(*at) == but || !picked.contains(at));
            Ok(free.map(|(at, far)| (at, near.iter().zip(far).map(|(x, y)| x.min(*y)).sum::<f64>())).min_by(|x, y| x.1.total_cmp(&y.1)))
        };
        while picked.len() < left {
            let Some((at, _)) = best(&picked, None, meter)? else { break };
            picked.push(at);
        }
        for _ in 0..SWAPS {
            let before = picked.clone();
            for i in 0..picked.len() {
                let but = picked.get(i).copied();
                if let (Some((at, _)), Some(slot)) = (best(&picked.clone(), but, meter)?, picked.get_mut(i)) {
                    *slot = at;
                }
            }
            if picked == before {
                break;
            }
        }
        Ok(named.kept.iter().chain(picked.iter().filter_map(|at| named.others.get(*at))).copied().collect())
    }
}

/// [`SAMPLE`] opaque pixels of `sheet`, or all of fewer: one from each of as many even parts of them, anywhere in it.
fn sample(sheet: &Sheet, meter: &mut Meter) -> Result<Vec<Colour>, Exhausted> {
    meter.charge(units(sheet.colours.len()))?;
    let opaque: Vec<Colour> = sheet.colours.iter().copied().flatten().collect();
    if opaque.len() <= SAMPLE {
        return Ok(opaque);
    }
    let mut draws = SplitMix64::new(SEED);
    let mut parts = opaque.chunks(opaque.len().div_ceil(SAMPLE));
    Ok(std::iter::from_fn(|| {
        let part = parts.next()?;
        let at = draws.next_u64() % units(part.len());
        part.get(usize::try_from(at).ok()?).copied()
    })
    .collect())
}

/// `colours` settled on `pixels`, `rounds` times at the most: each the middle of the pixels nearest it, which count
/// as much more as `more` says of how far it is from them. A colour nearest none stays.
fn settled(
    pixels: &[Counted],
    mut colours: Vec<Colour>,
    rounds: usize,
    more: &dyn Fn(f64) -> f64,
    meter: &mut Meter,
) -> Result<Vec<Colour>, Exhausted> {
    for _ in 0..rounds {
        meter.charge(units(pixels.len() * colours.len()))?;
        let mut own: Vec<Vec<Counted>> = vec![Vec::new(); colours.len()];
        for (pixel, counts) in pixels {
            let Some((at, far)) = nearest(&colours, *pixel) else { continue };
            if let Some(own) = own.get_mut(at) {
                own.push((*pixel, counts * more(far)));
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

/// The middle of `pixels`: of each of a colour's 3 numbers, the one that half of what they count lies at or under.
fn middle(pixels: &[Counted]) -> Option<Colour> {
    let half = pixels.iter().map(|(_, counts)| counts).sum::<f64>() / 2.0;
    let of = |channel: usize| {
        let mut values: Vec<(f64, f64)> = pixels.iter().filter_map(|(colour, counts)| Some((*colour.get(channel)?, *counts))).collect();
        values.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut passed = 0.0;
        let at = values.iter().find(|(_, counts)| {
            passed += counts;
            passed >= half
        });
        at.or(values.last()).map(|(value, _)| *value)
    };
    Some([of(0)?, of(1)?, of(2)?])
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    /// A grey of lightness `l`.
    const fn grey(l: f64) -> Colour {
        [l, 0.0, 0.0]
    }

    /// A crowd of greys, each a lightness and how much it counts.
    fn crowd(greys: &[(f64, f64)]) -> Crowd {
        Crowd { pixels: greys.iter().map(|(l, counts)| (grey(*l), *counts)).collect(), classes: vec![(grey(0.0), 1.0)] }
    }

    #[test]
    fn req_cli_031_a_colour_moves_when_the_sum_falls_by_a_hundredth_or_more() {
        // The colour at 30 serves the pixel there, and the one at 20 the pixel at 10, for a sum of 100. Moved from 30
        // to 10, it leaves its own pixel to the one at 20, for 100 times what that counts.
        let moved = |counts: f64| {
            let greys = crowd(&[(20.0, 5.0), (10.0, 1.0), (30.0, counts)]);
            greys.moved(&[grey(20.0), grey(30.0)], &mut Budget::DEFAULT.meter()).unwrap()
        };
        assert_eq!(moved(0.98), Some(vec![grey(20.0), grey(10.0)]));
        assert_eq!((moved(0.99), moved(0.995), moved(1.5)), (None, None, None));
    }

    #[test]
    fn req_cli_031_a_colour_that_moves_is_tried_at_the_last_hundredth_of_what_the_pixels_cost_too() {
        // 2 colours at 0, one of them for nothing. The pixels at 40 and 60 cost 1,600 and 3,600, and the last, between
        // them, 50 of 5,250 in all. A colour there serves the 3 best.
        let greys = crowd(&[(40.0, 1.0), (60.0, 1.0), (50.0, 0.02)]);
        assert_eq!(greys.moved(&[grey(0.0), grey(0.0)], &mut Budget::DEFAULT.meter()).unwrap(), Some(vec![grey(50.0), grey(0.0)]));
    }

    #[test]
    fn req_cli_031_a_photo_of_fewer_colours_than_asked_starts_from_those_it_has() {
        // Its one class, and the pixel far from it. The third pixel is one of them already.
        let merged = crowd(&[(0.0, 1.0), (10.0, 1.0), (10.0, 1.0)]).merged(5, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(merged, [grey(0.0), grey(10.0)]);
    }

    #[test]
    fn req_cli_030_a_thread_is_picked_by_the_squares_of_the_distances_times_what_each_pixel_counts() {
        let [black, mid] = [0x00_00_00, 0x4D_4D_4D].map(Rgb::from_hex);
        let step = colour(mid)[0] / 3.0;
        let picked = |counts: f64| {
            let named = Named { kept: Vec::new(), others: vec![black, mid] };
            crowd(&[(0.0, counts), (10.0 * step, 1.0)]).from_list(&named, 1, &mut Budget::DEFAULT.meter()).unwrap()
        };
        // In steps, black costs 0 and 100. The grey costs 9 for each count of the first pixel, and 49. With 3 counts
        // it is 76, though the plain distances say black, and with 9 it is 130.
        assert_eq!((picked(3.0), picked(9.0)), (vec![mid], vec![black]));
    }

    #[test]
    fn req_cli_031_colours_are_settled_when_none_moves_by_the_least_step() {
        let work = |to: f64| {
            let mut meter = Budget::DEFAULT.meter();
            let settled = settled(&crowd(&[(to, 1.0)]).pixels, vec![grey(0.0)], 5, &|_| 1.0, &mut meter).unwrap();
            assert_eq!(settled, [grey(to)]);
            Budget::DEFAULT.max_work - meter.work_left()
        };
        // A move of the least step is one, and takes a second round to see that there is no more.
        assert_eq!((work(SETTLED), work(SETTLED / 2.0)), (2, 1));
    }
}
