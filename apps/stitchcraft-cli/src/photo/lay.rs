//! A photo laid in the colours picked for it: each pixel in the nearest, and small patches joined to their
//! neighbours unless they carry the picture.
//!
//! **Why patches join.** Each patch is a start, an end and often a thread to cut. A speck under [`SPECK_MM2`] takes
//! the colour beside it. A patch under each of [`SMALL_MM2`], the smallest first, joins the neighbour nearest the
//! photo's colour there, one with more of its edge counting as nearer ([`EDGE`]).
//!
//! **Which stay.** A patch of [`CARRIES_MM2`] or more whose colour in the photo stands out from what is round it by
//! more than [`STANDS_OUT`] is an eye, a nose or a far red roof, and stays whatever its size.

use std::collections::VecDeque;

use stitchcraft_core::{Exhausted, Meter};
use stitchcraft_plan::Rgb;

use super::pick::{colour, hued, nearest};
use super::sheet::Sheet;
use super::{Colour, Laid, apart, number, units};

/// A patch smaller than this, in square millimetres, is a speck.
pub const SPECK_MM2: f64 = 0.3;
/// How often specks are looked for: a speck gone may leave another beside it.
const SPECK_ROUNDS: usize = 4;
/// The patches that join a neighbour, in square millimetres, the smallest first.
pub const SMALL_MM2: [f64; 3] = [0.8, 1.5, 4.0];
/// The least a patch that stays for its colour covers, in square millimetres.
pub const CARRIES_MM2: f64 = 0.8;
/// How far a patch's colour lies from what is round it for the patch to stay.
pub const STANDS_OUT: f64 = 22.0;
/// How far round a patch its colour is compared, in pixels.
const ROUND: usize = 3;
/// How much nearer a neighbour counts that has all of a patch's edge.
pub const EDGE: f64 = 12.0;

/// `sheet` laid in `colours`.
pub fn lay(sheet: &Sheet, colours: &[Rgb], meter: &mut Meter) -> Result<Laid, Exhausted> {
    let threads: Vec<Colour> = colours.iter().map(|rgb| hued(colour(*rgb))).collect();
    meter.charge(units(sheet.colours.len() * threads.len()))?;
    let laid = sheet.colours.iter().map(|pixel| pixel.and_then(|pixel| nearest(&threads, hued(pixel))).map(|(at, _)| at)).collect();
    let mut cloth = Cloth { sheet, threads, laid, mm2: sheet.per_mm * sheet.per_mm };
    cloth.sweep(meter)?;
    for small in SMALL_MM2 {
        for thread in 0..colours.len() {
            cloth.join(thread, small, meter)?;
        }
    }
    Ok(cloth.done(colours))
}

/// A photo being laid.
struct Cloth<'a> {
    sheet: &'a Sheet,
    /// The threads' colours, as [`hued`] gives them.
    threads: Vec<Colour>,
    /// The thread of each pixel, by its place among them; nothing for a transparent one.
    laid: Vec<Option<usize>>,
    /// How many pixels a square millimetre has.
    mm2: f64,
}

impl Cloth<'_> {
    /// The pixels beside `at`: to its left and right, above and below.
    fn beside(&self, at: usize) -> impl Iterator<Item = usize> + use<> {
        let (width, x) = (self.sheet.width, at % self.sheet.width.max(1));
        let below = Some(at + width).filter(|below| *below < self.laid.len());
        [(x > 0).then(|| at - 1), (x + 1 < width).then_some(at + 1), at.checked_sub(width), below].into_iter().flatten()
    }

    /// The patches laid in `thread`, or in any: the pixels of one thread that touch along their sides, each patch in
    /// the order its first pixel comes.
    fn patches(&self, thread: Option<usize>, meter: &mut Meter) -> Result<Vec<Vec<usize>>, Exhausted> {
        meter.charge(units(self.laid.len()))?;
        let mut seen = vec![false; self.laid.len()];
        let mut patches = Vec::new();
        for (start, laid) in self.laid.iter().enumerate() {
            let wanted = laid.is_some() && (thread.is_none() || *laid == thread);
            if !wanted || seen.get(start).copied().unwrap_or(true) {
                continue;
            }
            let mut patch = vec![start];
            if let Some(seen) = seen.get_mut(start) {
                *seen = true;
            }
            let mut next = 0;
            while let Some(&at) = patch.get(next) {
                next += 1;
                for other in self.beside(at) {
                    if self.laid.get(other) == Some(laid)
                        && let Some(seen) = seen.get_mut(other).filter(|seen| !**seen)
                    {
                        *seen = true;
                        patch.push(other);
                    }
                }
            }
            patches.push(patch);
        }
        Ok(patches)
    }

    /// Gives each speck the thread of the pixel nearest it that is none.
    fn sweep(&mut self, meter: &mut Meter) -> Result<(), Exhausted> {
        for _ in 0..SPECK_ROUNDS {
            let specks: Vec<usize> = self.patches(None, meter)?.into_iter().filter(|patch| self.area(patch) < SPECK_MM2).flatten().collect();
            if specks.is_empty() {
                break;
            }
            let mut left = vec![false; self.laid.len()];
            for at in &specks {
                if let Some(left) = left.get_mut(*at) {
                    *left = true;
                }
            }
            // From the pixels round the specks inwards, so that each takes the thread that reaches it first.
            let is_left = |left: &[bool], at: usize| left.get(at).copied().unwrap_or_default();
            let mut from: VecDeque<usize> = VecDeque::new();
            for at in &specks {
                from.extend(self.beside(*at).filter(|other| !is_left(&left, *other) && self.laid.get(*other).copied().flatten().is_some()));
            }
            while let Some(at) = from.pop_front() {
                let thread = self.laid.get(at).copied().flatten();
                for other in self.beside(at) {
                    if is_left(&left, other)
                        && let (Some(laid), Some(left)) = (self.laid.get_mut(other), left.get_mut(other))
                    {
                        (*laid, *left) = (thread, false);
                        from.push_back(other);
                    }
                }
            }
        }
        Ok(())
    }

    /// How large `patch` is, in square millimetres.
    fn area(&self, patch: &[usize]) -> f64 {
        number(patch.len()) / self.mm2
    }

    /// Joins each patch of `thread` smaller than `small` to a neighbour, but those that carry the picture.
    fn join(&mut self, thread: usize, small: f64, meter: &mut Meter) -> Result<(), Exhausted> {
        for patch in self.patches(Some(thread), meter)? {
            if self.area(&patch) >= small {
                continue;
            }
            let (edge, round) = self.round(&patch, meter)?;
            let Some(here) = self.mean(&patch) else { continue };
            let stands_out = self.mean(&round).is_some_and(|there| apart(here, there) > STANDS_OUT);
            if self.area(&patch) >= CARRIES_MM2 && stands_out {
                continue;
            }
            let mut shares = vec![0usize; self.threads.len()];
            for at in &edge {
                if let Some(share) = self.laid.get(*at).copied().flatten().and_then(|thread| shares.get_mut(thread)) {
                    *share += 1;
                }
            }
            let near = |(thread, share): (usize, &usize)| {
                let far = apart(hued(here), *self.threads.get(thread)?) - EDGE * number(*share) / number(edge.len());
                (*share > 0).then_some((thread, far))
            };
            let Some((to, _)) = shares.iter().enumerate().filter_map(near).min_by(|x, y| x.1.total_cmp(&y.1)) else { continue };
            for at in patch {
                if let Some(laid) = self.laid.get_mut(at) {
                    *laid = Some(to);
                }
            }
        }
        Ok(())
    }

    /// The opaque pixels beside `patch`, and those within [`ROUND`] steps of it.
    fn round(&self, patch: &[usize], meter: &mut Meter) -> Result<(Vec<usize>, Vec<usize>), Exhausted> {
        let mut seen: std::collections::BTreeSet<usize> = patch.iter().copied().collect();
        let mut rim = patch.to_vec();
        let (mut edge, mut round) = (Vec::new(), Vec::new());
        for step in 0..ROUND {
            meter.charge(units(rim.len()))?;
            rim = rim.iter().flat_map(|at| self.beside(*at)).filter(|at| seen.insert(*at)).collect();
            let opaque = rim.iter().copied().filter(|at| self.laid.get(*at).copied().flatten().is_some());
            round.extend(opaque);
            if step == 0 {
                edge.clone_from(&round);
            }
        }
        Ok((edge, round))
    }

    /// The mean colour of the photo at `pixels`; nothing for none.
    fn mean(&self, pixels: &[usize]) -> Option<Colour> {
        let mut sum = [0.0; 3];
        for colour in pixels.iter().filter_map(|at| self.sheet.colours.get(*at).copied().flatten()) {
            for (sum, part) in sum.iter_mut().zip(colour) {
                *sum += part;
            }
        }
        (!pixels.is_empty()).then(|| sum.map(|sum| sum / number(pixels.len())))
    }

    /// The photo as laid, in those of `colours` that are left.
    fn done(self, colours: &[Rgb]) -> Laid {
        let mut areas: Vec<(usize, Rgb)> = colours.iter().map(|rgb| (0, *rgb)).collect();
        let mut rgba = Vec::with_capacity(self.laid.len() * 4);
        for thread in &self.laid {
            match thread.and_then(|thread| areas.get_mut(thread)) {
                Some((area, rgb)) => {
                    *area += 1;
                    rgba.extend([rgb.r, rgb.g, rgb.b, 255]);
                }
                None => rgba.extend([0; 4]),
            }
        }
        areas.retain(|(area, _)| *area > 0);
        areas.sort_by_key(|(area, _)| std::cmp::Reverse(*area));
        Laid { width: self.sheet.width, height: self.sheet.height, rgba, colours: areas.into_iter().map(|(_, rgb)| rgb).collect() }
    }
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    /// A sheet of 6 × 5 pixels, 10 to the square millimetre, of the greys `at` gives, each laid in thread 1 where that
    /// is over 50 and in thread 0 elsewhere.
    fn sheet(at: impl Fn(usize, usize) -> f64) -> Sheet {
        let colours = (0..30).map(|i| Some([at(i % 6, i / 6), 0.0, 0.0])).collect();
        Sheet { width: 6, height: 5, per_mm: 1.0, colours }
    }

    fn cloth(sheet: &Sheet) -> Cloth<'_> {
        let laid = sheet.colours.iter().map(|colour| colour.map(|[l, _, _]| usize::from(l > 50.0))).collect();
        Cloth { sheet, threads: vec![[50.0, 0.0, 0.0], [72.0, 0.0, 0.0]], laid, mm2: 10.0 }
    }

    #[test]
    fn req_cli_031_the_pixels_beside_one_stop_at_the_sides_of_the_photo() {
        let sheet = sheet(|_, _| 50.0);
        let beside = |at: usize| cloth(&sheet).beside(at).collect::<Vec<_>>();
        assert_eq!((beside(8), beside(0), beside(5)), (vec![7, 9, 2, 14], vec![1, 6], vec![4, 11]));
        assert_eq!((beside(6), beside(29), beside(24)), (vec![7, 0, 12], vec![28, 23], vec![25, 18]));
    }

    #[test]
    fn req_cli_031_a_patch_of_the_least_size_is_no_speck() {
        for (across, left) in [(3, 3), (2, 0)] {
            let sheet = sheet(|x, y| if y == 2 && (1..=across).contains(&x) { 72.0 } else { 50.0 });
            let mut cloth = cloth(&sheet);
            cloth.sweep(&mut Budget::DEFAULT.meter()).unwrap();
            assert_eq!(cloth.laid.iter().filter(|thread| **thread == Some(1)).count(), left);
        }
    }

    #[test]
    fn req_cli_031_a_patch_stays_for_a_colour_more_than_22_from_what_is_round_it() {
        // 8 pixels, 0.8 mm²: 22 from the grey round it isn't enough, and more is.
        for (l, left) in [(72.0, 0), (72.5, 8)] {
            let sheet = sheet(|x, y| if (1..=2).contains(&y) && (1..=4).contains(&x) { l } else { 50.0 });
            let mut cloth = cloth(&sheet);
            cloth.join(1, 4.0, &mut Budget::DEFAULT.meter()).unwrap();
            assert_eq!(cloth.laid.iter().filter(|thread| **thread == Some(1)).count(), left, "{l}");
        }
    }
}
