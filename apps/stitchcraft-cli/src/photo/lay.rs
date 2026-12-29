//! A photo laid in the colours picked for it: each pixel in the nearest, and patches joined to their neighbours where
//! that costs the picture less than the patch costs to sew.
//!
//! **What is aimed at.** The photo smoothed over `SMOOTH_MM`, with its fine light and dark `STRONGER` stronger,
//! since tracing and sewing soften it. It is laid at [`FINER`] times the sheet's pixels, so that the traced edges keep
//! the shape of hairs and lids. Where the photo stands out from what is round it, a wrong colour counts up to
//! `OUT` times more.
//!
//! **Why patches join, and at what price.** Each patch is a start, an end and often a thread to cut. Joined to a
//! neighbour, it is laid in a colour further from the photo's, and that times its area is what joining costs. A patch
//! joins the neighbour that costs least when that is under the price, for each patch the join does away with. The cheapest join
//! goes first, and the price rises to its height in `STEPS`. The price is [`PRICE`] times the photo's own fine
//! contrast: the many patches of a furry photo aren't worth more than the few of a clear one, and a soft photo keeps
//! what little it has. A patch far from the others of its thread is dearer to sew, so it joins at a higher price
//! ([`GAP`]). A speck under [`SPECK_MM2`] always joins.
//!
//! **Laid again** at a dearer price, a photo has fewer patches and fewer thread changes. What stands out keeps its first
//! price (`counts`), so that no eye is lost for it.

use stitchcraft_core::{Exhausted, Meter};
use stitchcraft_plan::Rgb;

use super::paper::Grid;
use super::pick::FINE_MM;
use super::second::WEIGHT;
use super::sheet::{Sheet, code};
use super::{Colour, Laid, colour, number, stands, units};

/// How many pixels are laid along each side of one of the sheet's.
pub const FINER: usize = 2;
/// The standard deviation that the outline of a thing taken off its paper is smoothed over, in millimetres.
const OUTLINE_MM: f64 = 0.35;
/// The standard deviation of the smoothing, in millimetres.
const SMOOTH_MM: f64 = 0.1;
/// How much of the photo's fine light and dark is added to it once more.
const STRONGER: f64 = 0.7;
/// How much more than any other a place counts that stands out by [`super::STANDS_OUT`] or more.
pub(super) const OUT: f64 = 2.0;
/// How much a place stands out, up to 1, for its patches to keep their first price when the photo is laid again.
const HELD: f64 = 0.4;
/// How much a place is one of the clearest spots, up to 1, for the same.
const HELD_SPOT: f64 = 0.5;
/// A patch smaller than this, in square millimetres, is a speck.
pub const SPECK_MM2: f64 = 0.3;
/// What a patch costs, in distance times square millimetres, for each step of the photo's fine contrast.
pub const PRICE: f64 = 18.0;
/// The least and the most a patch costs.
const PRICES: [f64; 2] = [9.0, 100.0];
/// The shares of the price patches join at, one after another.
const STEPS: [f64; 4] = [0.1, 0.35, 1.0, 1.0];
/// What each millimetre between a patch and the nearest other of its thread adds to its price, after the first
/// `NEAR_MM` and up to `FAR_MM`.
pub const GAP: f64 = 12.0;
/// How far apart 2 patches of a thread lie with no jump thread to cut, in millimetres.
const NEAR_MM: f64 = 5.0;
/// The furthest a gap counts, in millimetres.
const FAR_MM: f64 = 30.0;
/// The most patches one join does away with that count.
const DONE_AWAY: usize = 3;

/// A pixel to lay.
#[derive(Clone, Copy, Debug)]
struct Aim {
    /// The colour aimed at, and how strong that is.
    colour: Colour,
    strength: f64,
    /// How much a wrong colour counts there.
    counts: f64,
}

/// How much a wrong colour counts at a place that stands out by `stands` and is one of the clearest spots by `spot`, each up
/// to 1, where patches are `dearer` times their price. What stands out by [`HELD`] or more, or is a spot by [`HELD_SPOT`],
/// counts as much more, so an eye joins no sooner than at the first price.
fn counts(stands: f64, spot: f64, dearer: f64) -> f64 {
    (1.0 + OUT * stands + WEIGHT * spot) * (1.0 + (dearer - 1.0) * (stands / HELD).max(spot / HELD_SPOT).min(1.0))
}

/// A thread to lay: its colour and how strong that is.
#[derive(Clone, Copy, Debug)]
pub struct Thread {
    /// Its colour.
    pub colour: Colour,
    strength: f64,
}

/// A photo being laid.
#[derive(Clone, Debug)]
pub struct Cloth {
    /// Its width, in pixels.
    pub width: usize,
    /// Its height, in pixels.
    pub height: usize,
    /// How many pixels to the millimetre it has.
    pub per_mm: f64,
    /// The threads, in the order of the colours given.
    pub threads: Vec<Thread>,
    /// Each pixel; nothing for a transparent one.
    aims: Vec<Option<Aim>>,
    /// The thread of each pixel, by its place among them; nothing for a transparent one.
    pub laid: Vec<Option<u16>>,
}

/// The patches of a cloth: the pixels of one thread that touch along their sides.
pub struct Patches {
    /// The patch of each pixel.
    pub of: Vec<Option<usize>>,
    /// The pixels, patch by patch.
    pixels: Vec<usize>,
    /// Where each patch's pixels start, and the end of the last's.
    starts: Vec<usize>,
}

impl Patches {
    /// Those of `laid`, the thread of each pixel in rows of `width`, in the order their first pixels come.
    pub fn of(laid: &[Option<u16>], width: usize, meter: &mut Meter) -> Result<Patches, Exhausted> {
        meter.charge(units(laid.len()))?;
        let grid = Grid { width, height: laid.len().checked_div(width).unwrap_or_default() };
        let thread = |at: usize| laid.get(at).copied().flatten();
        let mut patches = Patches { of: vec![None; laid.len()], pixels: Vec::with_capacity(laid.len()), starts: Vec::new() };
        for start in 0..laid.len() {
            let own = thread(start);
            if own.is_none() || patches.of.get(start).copied().flatten().is_some() {
                continue;
            }
            let patch = patches.starts.len();
            let mut next = patches.pixels.len();
            patches.starts.push(next);
            let mut take = |at: usize, pixels: &mut Vec<usize>| {
                if let Some(of) = patches.of.get_mut(at).filter(|of| of.is_none()) {
                    *of = Some(patch);
                    pixels.push(at);
                }
            };
            take(start, &mut patches.pixels);
            while let Some(&at) = patches.pixels.get(next) {
                next += 1;
                for other in grid.beside(at).filter(|other| thread(*other) == own) {
                    take(other, &mut patches.pixels);
                }
            }
        }
        patches.starts.push(patches.pixels.len());
        Ok(patches)
    }

    /// How many there are.
    pub fn count(&self) -> usize {
        self.starts.len().saturating_sub(1)
    }

    /// The pixels of the patch `at`, the first by its row and place first.
    pub fn patch(&self, at: usize) -> &[usize] {
        let ends = self.starts.get(at).zip(self.starts.get(at + 1));
        ends.and_then(|(from, to)| self.pixels.get(*from..*to)).unwrap_or_default()
    }
}

/// `number` of a thread as a place among them.
fn place(thread: u16) -> usize {
    usize::from(thread)
}

/// What a patch costs in a photo whose fine light and dark is `contrast` strong, laid `dearer` times as dear.
fn price(contrast: f64, dearer: f64) -> f64 {
    dearer * (PRICE * contrast).clamp(PRICES[0], PRICES[1])
}

/// `sheet`, which stands out by `out` and whose clearest spots are `spots`, laid in `colours`, at a price `dearer` times the
/// photo's own. Without `spots` none counts more: so is every photo's first picture laid ([`super::second`]).
pub fn lay(sheet: &Sheet, (out, spots): (&[f64], &[f64]), colours: &[Rgb], dearer: f64, meter: &mut Meter) -> Result<Cloth, Exhausted> {
    let mut cloth = Cloth::new(sheet, (out, spots), colours, dearer, meter)?;
    let price = price(sheet.contrast(meter)?, dearer);
    for step in STEPS {
        cloth.join(price, step, meter)?;
    }
    Ok(cloth)
}

impl Cloth {
    /// `sheet` with each pixel in the nearest of `colours`, its patches `dearer` times their price.
    fn new(sheet: &Sheet, (out, spots): (&[f64], &[f64]), colours: &[Rgb], dearer: f64, meter: &mut Meter) -> Result<Cloth, Exhausted> {
        let (smooth, fine) = (sheet.smooth(SMOOTH_MM, meter)?, sheet.fine(FINE_MM, meter)?);
        let stronger = |(colour, fine): (&Option<Colour>, &f64)| colour.map(|[l, a, b]| [(l + STRONGER * fine).clamp(0.0, 100.0), a, b]);
        let aimed: Vec<Option<Colour>> = smooth.iter().zip(&fine).map(stronger).collect();
        let (width, height) = (sheet.width * FINER, sheet.height * FINER);
        let aims = (0..width * height).map(|at| {
            let (x, y) = (at % width.max(1), at / width.max(1));
            let own = y / FINER * sheet.width + x / FINER;
            let (stands, spot) = (stands(out.get(own).copied()?), spots.get(own).copied().unwrap_or_default());
            let colour = between(&aimed, sheet.width, x, y)?;
            Some(Aim { colour, strength: strength(colour), counts: counts(stands, spot, dearer) })
        });
        let threads = colours.iter().map(|rgb| colour(*rgb)).map(|colour| Thread { colour, strength: strength(colour) }).collect();
        let mut cloth = Cloth { width, height, per_mm: sheet.per_mm * number(FINER), threads, aims: aims.collect(), laid: Vec::new() };
        meter.charge(units(cloth.aims.len() * cloth.threads.len()))?;
        cloth.laid = (0..cloth.aims.len()).map(|at| cloth.nearest(at)).collect();
        Ok(cloth)
    }

    /// How far the pixel `at` is from the thread `thread`, times how much it counts.
    pub fn cost(&self, at: usize, thread: u16) -> f64 {
        let Some((aim, thread)) = self.aims.get(at).copied().flatten().zip(self.threads.get(place(thread))) else { return 0.0 };
        super::told_apart_by((aim.colour, aim.strength), (thread.colour, thread.strength), 1.0) * aim.counts
    }

    /// The thread nearest the pixel `at`, the first of equals; nothing for a transparent one.
    pub fn nearest(&self, at: usize) -> Option<u16> {
        self.aims.get(at).copied().flatten()?;
        let threads = (0..self.threads.len()).filter_map(|thread| u16::try_from(thread).ok());
        threads.map(|thread| (thread, self.cost(at, thread))).min_by(|x, y| x.1.total_cmp(&y.1)).map(|(thread, _)| thread)
    }

    /// `mm2` square millimetres in pixels.
    pub fn pixels(&self, mm2: f64) -> f64 {
        mm2 * self.per_mm * self.per_mm
    }

    /// The pixels beside `at`: to its left and right, above and below.
    pub fn beside(&self, at: usize) -> impl Iterator<Item = usize> + use<> {
        let (width, x) = (self.width, at % self.width.max(1));
        let below = Some(at + width).filter(|below| *below < self.aims.len());
        [(x > 0).then(|| at - 1), (x + 1 < width).then_some(at + 1), at.checked_sub(width), below].into_iter().flatten()
    }

    /// Where the pixel `at` is, in pixels across and down.
    pub fn middle(&self, at: usize) -> [f64; 2] {
        [number(at % self.width.max(1)), number(at / self.width.max(1))]
    }

    /// The pixel nearest `[x, y]`; nothing past a side.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Held to the sides.
    pub fn pixel(&self, at: [f64; 2]) -> Option<usize> {
        let [x, y] = at.map(f64::round);
        let inside = (0.0..number(self.width)).contains(&x) && (0.0..number(self.height)).contains(&y);
        inside.then(|| y as usize * self.width + x as usize)
    }

    /// The pixel of the sheet that the pixel `at` is part of.
    pub fn on_sheet(&self, at: usize) -> usize {
        let width = self.width.max(1);
        at / width / FINER * (width / FINER) + at % width / FINER
    }

    /// The thread the pixel `at` is laid in.
    pub fn at(&self, at: usize) -> Option<u16> {
        self.laid.get(at).copied().flatten()
    }

    /// Lays the pixels `patch` in `thread`.
    pub fn set(&mut self, patch: &[usize], thread: u16) {
        for at in patch {
            if let Some(laid) = self.laid.get_mut(*at) {
                *laid = Some(thread);
            }
        }
    }

    /// The patches, in the order their first pixels come.
    pub fn patches(&self, meter: &mut Meter) -> Result<Patches, Exhausted> {
        Patches::of(&self.laid, self.width, meter)
    }

    /// Joins the patches whose joining costs less than `step` of `price`, the cheapest first.
    fn join(&mut self, price: f64, step: f64, meter: &mut Meter) -> Result<(), Exhausted> {
        let patches = self.patches(meter)?;
        let gaps = self.gaps(&patches, meter)?;
        let speck = self.pixels(SPECK_MM2);
        let mut seen: Vec<Option<usize>> = vec![None; patches.count()];
        // What joining the patch `at` costs beyond what it may, and the thread it joins; nothing when it stays.
        let mut worth = |cloth: &Cloth, at: usize, round: usize| {
            let (patch, gap) = (patches.patch(at), gaps.get(at).copied().unwrap_or_default() / cloth.per_mm);
            let small = number(patch.len()) < speck;
            let (cost, to) = cloth.cheapest(&patches, at, round, small, &mut seen)?;
            let most = cloth.pixels(step * (price + GAP * (gap - NEAR_MM).max(0.0)));
            // A speck joins whatever it costs, the smallest first.
            let order = if small { (0, number(patch.len())) } else { (1, cost) };
            (small || cost < most).then_some((order, to))
        };
        let count = patches.count();
        meter.charge(units(self.laid.len() * 2 * self.threads.len().min(DONE_AWAY + 1)))?;
        let mut order: Vec<((i32, f64), usize)> = (0..count).filter_map(|at| Some((worth(self, at, at)?.0, at))).collect();
        order.sort_by(|(x, i), (y, k)| x.0.cmp(&y.0).then(x.1.total_cmp(&y.1)).then(i.cmp(k)));
        for (_, at) in order {
            // Looked at again, since its neighbours may have joined others.
            if let Some((_, to)) = worth(self, at, count + at) {
                self.set(patches.patch(at), to);
            }
        }
        Ok(())
    }

    /// The thread beside the patch `at` that it costs least to join, and what that costs for each patch done away with,
    /// or in all for a `small` one; nothing when no other thread is beside it. `round` marks the patches in `seen`.
    fn cheapest(&self, patches: &Patches, at: usize, round: usize, small: bool, seen: &mut [Option<usize>]) -> Option<(f64, u16)> {
        let patch = patches.patch(at);
        let own = self.at(*patch.first()?)?;
        let mut beside = vec![0usize; self.threads.len()];
        for other in patch.iter().flat_map(|pixel| self.beside(*pixel)) {
            let Some((of, thread)) = patches.of.get(other).copied().flatten().zip(self.at(other)) else { continue };
            // Its own pixels are in its own thread.
            if thread == own {
                continue;
            }
            if let (Some(seen), Some(beside)) = (seen.get_mut(of).filter(|seen| **seen != Some(round)), beside.get_mut(place(thread))) {
                *seen = Some(round);
                *beside += 1;
            }
        }
        let sum = |thread: u16| patch.iter().map(|pixel| self.cost(*pixel, thread)).sum::<f64>();
        let here = sum(own);
        let costs = beside.iter().enumerate().filter(|(_, count)| **count > 0).filter_map(|(thread, count)| {
            let thread = u16::try_from(thread).ok()?;
            Some(((sum(thread) - here) / if small { 1.0 } else { number((*count).min(DONE_AWAY)) }, thread))
        });
        costs.min_by(|x, y| x.0.total_cmp(&y.0))
    }

    /// How far each patch lies from the nearest other of its thread, in pixels, [`FAR_MM`] at the most. Told on every
    /// second pixel along each side, so to a quarter of a millimetre: every such cell learns the pixel of the thread
    /// nearest it from the cells beside it, and where the nearest pixels of 2 cells beside each other lie in 2 patches, those
    /// are as far apart as the pixels.
    fn gaps(&self, patches: &Patches, meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
        let cells = Cells { across: self.width.div_ceil(2), down: self.height.div_ceil(2), width: self.width.max(1) };
        meter.charge(units(self.laid.len() + self.threads.len() * cells.across * cells.down))?;
        let far = FAR_MM * self.per_mm;
        let mut gaps = vec![far; patches.count()];
        let mut threads: Vec<Vec<usize>> = vec![Vec::new(); self.threads.len()];
        for (pixel, thread) in self.laid.iter().enumerate() {
            if let Some(pixels) = thread.and_then(|thread| threads.get_mut(place(thread))) {
                pixels.push(pixel);
            }
        }
        for pixels in threads {
            let mut near: Vec<Option<usize>> = vec![None; cells.across * cells.down];
            for pixel in pixels {
                if let Some(cell) = near.get_mut(cells.of(pixel)) {
                    *cell = Some(pixel);
                }
            }
            cells.spread(&mut near);
            for cell in 0..near.len() {
                for other in cells.after(cell) {
                    let Some((x, y)) = near.get(cell).copied().flatten().zip(near.get(other).copied().flatten()) else { continue };
                    let (i, k) = (patches.of.get(x).copied().flatten(), patches.of.get(y).copied().flatten());
                    if i == k {
                        continue;
                    }
                    let gap = cells.square(x, y).sqrt();
                    for patch in [i, k].into_iter().flatten() {
                        if let Some(least) = gaps.get_mut(patch) {
                            *least = least.min(gap);
                        }
                    }
                }
            }
        }
        Ok(gaps)
    }

    /// The photo as laid in `colours`, on the pixels of `sheet`, the one it was laid from: each the mean of those it is laid
    /// in.
    pub fn shown(&self, colours: &[Rgb], sheet: &Sheet) -> Sheet {
        let mut sums = vec![([0.0; 3], 0.0); sheet.width * sheet.height];
        for (at, rgb) in self.laid.iter().enumerate().filter_map(|(at, thread)| Some((at, colours.get(place((*thread)?))?))) {
            if let Some((sum, count)) = sums.get_mut(self.on_sheet(at)) {
                for (sum, part) in sum.iter_mut().zip([rgb.r, rgb.g, rgb.b]) {
                    *sum += f64::from(part);
                }
                *count += 1.0;
            }
        }
        let mean = |([r, g, b], count): ([f64; 3], f64)| (count > 0.0).then(|| Rgb::new(code(r / count), code(g / count), code(b / count)));
        Sheet::new(sheet.width, sheet.per_mm, sums.into_iter().map(mean).collect())
    }

    /// Smooths the outline of what is laid, which `sheet` ends at whole pixels: a pixel is laid where half or more of `sheet`
    /// is opaque over `OUTLINE_MM` round it, in its own thread or the nearest one, and is transparent elsewhere.
    pub fn cut(&mut self, sheet: &Sheet, meter: &mut Meter) -> Result<(), Exhausted> {
        let covered: Vec<Option<Colour>> = sheet.covered(OUTLINE_MM, meter)?.into_iter().map(|share| Some([share, 0.0, 0.0])).collect();
        meter.charge(units(self.laid.len()).saturating_mul(2))?;
        let width = self.width.max(1);
        let is_in = |at: usize| between(&covered, sheet.width, at % width, at / width).is_some_and(|[share, ..]| share >= 0.5);
        let mut bare: Vec<usize> = Vec::new();
        for at in 0..self.laid.len() {
            match (is_in(at), self.laid.get_mut(at)) {
                (false, Some(laid)) => *laid = None,
                (true, Some(None)) => bare.push(at),
                _ => {}
            }
        }
        // From the laid pixels outwards, a step at a time.
        while !bare.is_empty() {
            meter.charge(units(bare.len()))?;
            let (found, left): (Vec<_>, Vec<_>) =
                bare.iter().map(|at| (*at, self.beside(*at).find_map(|other| self.at(other)))).partition(|(_, thread)| thread.is_some());
            if found.is_empty() {
                break;
            }
            for (at, thread) in found {
                if let Some(laid) = self.laid.get_mut(at) {
                    *laid = thread;
                }
            }
            bare = left.into_iter().map(|(at, _)| at).collect();
        }
        Ok(())
    }

    /// The photo as laid, in those of `colours` that are left.
    pub fn done(self, colours: &[Rgb]) -> Laid {
        Laid::of(&self.laid, self.width, self.per_mm, colours)
    }
}

impl Laid {
    /// The picture whose pixels, in rows of `width` and `per_mm` to the millimetre, are `laid` in `colours`: in those that are
    /// left, the one that covers most first.
    pub fn of(laid: &[Option<u16>], width: usize, per_mm: f64, colours: &[Rgb]) -> Laid {
        let mut areas: Vec<(usize, Rgb)> = colours.iter().map(|rgb| (0, *rgb)).collect();
        let mut rgba = Vec::with_capacity(laid.len() * 4);
        for thread in laid {
            match thread.and_then(|thread| areas.get_mut(place(thread))) {
                Some((area, rgb)) => {
                    *area += 1;
                    rgba.extend([rgb.r, rgb.g, rgb.b, 255]);
                }
                None => rgba.extend([0; 4]),
            }
        }
        areas.retain(|(area, _)| *area > 0);
        areas.sort_by_key(|(area, _)| std::cmp::Reverse(*area));
        Laid {
            width,
            height: laid.len().checked_div(width).unwrap_or_default(),
            per_mm,
            on_paper: false,
            rgba,
            colours: areas.into_iter().map(|(_, rgb)| rgb).collect(),
        }
    }
}

#[cfg(test)]
impl Cloth {
    /// A cloth `width` pixels wide, `per_mm` to the millimetre, in `threads`, whose `pixels` each aim at a colour and are laid
    /// in a thread, or are transparent; a wrong colour counts alike everywhere.
    pub fn drawn(width: usize, per_mm: f64, threads: &[Colour], pixels: &[Option<(Colour, u16)>]) -> Cloth {
        let aim = |colour: Colour| Aim { colour, strength: strength(colour), counts: 1.0 };
        Cloth {
            width,
            height: pixels.len() / width,
            per_mm,
            threads: threads.iter().map(|colour| Thread { colour: *colour, strength: strength(*colour) }).collect(),
            aims: pixels.iter().map(|pixel| pixel.map(|(colour, _)| aim(colour))).collect(),
            laid: pixels.iter().map(|pixel| pixel.map(|(_, thread)| thread)).collect(),
        }
    }
}

/// How strong `colour` is: how far from grey.
fn strength([_, a, b]: Colour) -> f64 {
    (a * a + b * b).sqrt()
}

/// The colour at the pixel `x`, `y` of a picture [`FINER`] times as fine as `colours`, in rows of `width`: on straight
/// lines between the opaque pixels round it, by how near they are. Nothing where its own pixel is transparent.
fn between(colours: &[Option<Colour>], width: usize, x: usize, y: usize) -> Option<Colour> {
    let own = |x: usize, y: usize| colours.get(y * width + x).copied().flatten();
    own(x / FINER, y / FINER)?;
    // A quarter of a pixel from its middle, on one side or the other.
    let beside = |at: usize| if at.is_multiple_of(FINER) { (at / FINER).checked_sub(1) } else { Some(at / FINER + 1) };
    let parts = |at: usize| [(Some(at / FINER), 0.75), (beside(at), 0.25)];
    let mut sum = [0.0; 4];
    for (y, down) in parts(y) {
        for (x, across) in parts(x) {
            let Some([l, a, b]) = x.filter(|x| *x < width).zip(y).and_then(|(x, y)| own(x, y)) else { continue };
            for (sum, part) in sum.iter_mut().zip([l, a, b, 1.0]) {
                *sum += part * across * down;
            }
        }
    }
    let [l, a, b, all] = sum;
    Some([l / all, a / all, b / all])
}

/// The cells of a cloth `width` pixels wide, 2 × 2 of its pixels each.
struct Cells {
    across: usize,
    down: usize,
    width: usize,
}

impl Cells {
    /// The cell of `pixel`.
    fn of(&self, pixel: usize) -> usize {
        pixel / self.width / 2 * self.across + pixel % self.width / 2
    }

    /// The cells after `cell` beside it: to its right and below.
    fn after(&self, cell: usize) -> impl Iterator<Item = usize> + use<> {
        let right = (cell % self.across.max(1) + 1 < self.across).then_some(cell + 1);
        let below = Some(cell + self.across).filter(|below| *below < self.across * self.down);
        [right, below].into_iter().flatten()
    }

    /// The square of how far apart the pixels `x` and `y` are.
    fn square(&self, x: usize, y: usize) -> f64 {
        let (across, down) = ((x % self.width).abs_diff(y % self.width), (x / self.width).abs_diff(y / self.width));
        number(across * across + down * down)
    }

    /// Gives each cell the pixel nearest it of those in `near`, near enough: from the cells before it, row by row,
    /// and then from those after it.
    fn spread(&self, near: &mut [Option<usize>]) {
        for y in 0..self.down {
            for x in 0..self.across {
                self.learn(near, x, y, [(-1, 0), (0, -1), (-1, -1), (1, -1)]);
            }
            for x in (0..self.across).rev() {
                self.learn(near, x, y, [(1, 0)]);
            }
        }
        for y in (0..self.down).rev() {
            for x in (0..self.across).rev() {
                self.learn(near, x, y, [(1, 0), (0, 1), (-1, 1), (1, 1)]);
            }
            for x in 0..self.across {
                self.learn(near, x, y, [(-1, 0)]);
            }
        }
    }

    /// Gives the cell `x`, `y` the nearest pixel of its own and those of the cells `beside` it.
    fn learn<const N: usize>(&self, near: &mut [Option<usize>], x: usize, y: usize, beside: [(isize, isize); N]) {
        let (cell, corner) = (y * self.across + x, 2 * y * self.width + 2 * x);
        let far = |pixel: Option<usize>| pixel.map_or(f64::INFINITY, |pixel| self.square(pixel, corner));
        let mut best = near.get(cell).copied().flatten();
        let mut least = far(best);
        // Its own pixel is within 2.
        if least <= 2.0 {
            return;
        }
        for (across, down) in beside {
            let (Some(x), Some(y)) = (x.checked_add_signed(across).filter(|x| *x < self.across), y.checked_add_signed(down)) else { continue };
            let pixel = near.get(y * self.across + x).copied().flatten();
            if far(pixel) < least {
                (best, least) = (pixel, far(pixel));
            }
        }
        if let Some(own) = near.get_mut(cell) {
            *own = best;
        }
    }
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    /// A thread of the grey of lightness `l`.
    fn grey(l: f64) -> Thread {
        Thread { colour: [l, 0.0, 0.0], strength: 0.0 }
    }

    /// A cloth of 8 × 5 pixels, 2 to the millimetre, of the greys `at` gives, each pixel in thread 1, of lightness 72, where
    /// that is over 60, and in thread 0, of lightness 50, elsewhere, where a pixel counts 10 times, so that this stays.
    fn cloth(at: impl Fn(usize, usize) -> f64) -> Cloth {
        let greys: Vec<f64> = (0..40).map(|i| at(i % 8, i / 8)).collect();
        let aims = greys.iter().map(|l| Some(Aim { colour: [*l, 0.0, 0.0], strength: 0.0, counts: if *l > 60.0 { 1.0 } else { 10.0 } })).collect();
        let laid = greys.iter().map(|l| Some(u16::from(*l > 60.0))).collect();
        Cloth { width: 8, height: 5, per_mm: 2.0, threads: vec![grey(50.0), grey(72.0)], aims, laid }
    }

    fn in_one(cloth: &Cloth) -> usize {
        cloth.laid.iter().filter(|thread| **thread == Some(1)).count()
    }

    #[test]
    fn req_cli_034_what_stands_out_keeps_its_first_price_when_the_rest_is_dearer() {
        // At the first price a wrong colour counts up to 3 times as much where the photo stands out.
        assert_eq!([0.0, 0.5, 1.0].map(|stands| counts(stands, 0.0, 1.0)), [1.0, 2.0, 3.0]);
        // At twice the price, what stands out by HELD or more counts twice as much too, and nothing else does.
        for (stands, times) in [(0.0, 1.0), (HELD / 2.0, 1.5), (HELD, 2.0), (1.0, 2.0)] {
            assert!((counts(stands, 0.0, 2.0) - times * counts(stands, 0.0, 1.0)).abs() < 1e-9, "{stands}");
        }
    }

    #[test]
    fn req_cli_043_a_clear_spot_counts_up_to_8_more_and_by_a_half_keeps_its_first_price() {
        assert_eq!([0.0, 0.25, 1.0].map(|spot| counts(0.5, spot, 1.0)), [2.0, 4.0, 10.0]);
        for (spot, times) in [(0.0, 1.0), (0.25, 1.5), (0.5, 2.0), (1.0, 2.0)] {
            assert!((counts(0.0, spot, 2.0) - times * counts(0.0, spot, 1.0)).abs() < 1e-9, "{spot}");
        }
        // Where a place also stands out, the more of the 2 holds its price.
        assert!((counts(0.2, 0.4, 2.0) - 1.8 * counts(0.2, 0.4, 1.0)).abs() < 1e-9);
        assert!((counts(0.3, 0.1, 2.0) - 1.75 * counts(0.3, 0.1, 1.0)).abs() < 1e-9);
    }

    #[test]
    fn req_cli_047_the_outline_of_a_thing_is_smooth_and_what_it_gains_is_in_the_nearest_thread() {
        let mut meter = Budget::DEFAULT.meter();
        // A thing whose top steps down by a pixel of the sheet every 6 across, dark to the left of the middle.
        let [dark, light] = [40, 90].map(|code| Rgb::new(code, code, code));
        let top = |x: usize| 6 + x / 6;
        let pixel = |at: usize| (at / 36 >= top(at % 36)).then_some(if at % 36 < 18 { dark } else { light });
        let sheet = Sheet::new(36, 4.0, (0..36 * 36).map(pixel).collect());
        let mut cloth = Cloth::new(&sheet, (&[0.0; 36 * 36], &[]), &[dark, light], 1.0, &mut meter).unwrap();
        let tops = |cloth: &Cloth| -> Vec<usize> { (0..72).map(|x| (0..72).find(|y| cloth.at(y * 72 + x).is_some()).unwrap()).collect() };
        let steps = |tops: &[usize]| tops.windows(2).map(|two| two[0].abs_diff(two[1])).max();
        let before = tops(&cloth);
        assert_eq!(steps(&before), Some(2));
        cloth.cut(&sheet, &mut meter).unwrap();
        let after = tops(&cloth);
        // As high as before to within a pixel, and no step but of one finer pixel.
        assert_eq!(steps(&after), Some(1), "{after:?}");
        assert!(before.iter().zip(&after).all(|(before, after)| before.abs_diff(*after) < 2), "{before:?} {after:?}");
        assert!(before.iter().zip(&after).any(|(before, after)| after < before) && before.iter().zip(&after).any(|(before, after)| after > before));
        // Beside the line where the 2 threads meet, either may be the nearest.
        for (x, y) in after.iter().enumerate().filter(|(x, _)| x.abs_diff(36) > 3) {
            assert!((*y..72).all(|y| cloth.at(y * 72 + x) == Some(u16::from(x >= 36))), "{x}");
        }
        // Where nothing is laid there is no thread to take.
        let mut bare = Cloth { laid: vec![None; 72 * 72], ..cloth };
        bare.cut(&sheet, &mut meter).unwrap();
        assert!(bare.laid.iter().all(Option::is_none));
    }

    #[test]
    fn req_cli_043_a_laid_picture_is_shown_on_its_photo_s_pixels_each_the_mean_of_those_laid() {
        let mut meter = Budget::DEFAULT.meter();
        let grey = |code: u8| Rgb::new(code, code, code);
        let sheet = Sheet::new(2, 4.0, vec![Some(grey(10)), None]);
        let mut cloth = Cloth::new(&sheet, (&[0.0; 2], &[]), &[grey(10), grey(21)], 1.0, &mut meter).unwrap();
        cloth.set(&[1, 4], 1);
        let shown = cloth.shown(&[grey(10), grey(21)], &sheet);
        // 2 pixels of 10 and 2 of 21: 15.5, code 16.
        assert_eq!((shown.width, shown.height, shown.per_mm, shown.at(0), shown.at(1)), (2, 1, 4.0, Some(colour(grey(16))), None));
    }

    #[test]
    fn req_cli_032_the_pixels_beside_one_stop_at_the_sides_of_the_photo() {
        let cloth = cloth(|_, _| 50.0);
        let beside = |at: usize| cloth.beside(at).collect::<Vec<_>>();
        assert_eq!((beside(10), beside(0), beside(7)), (vec![9, 11, 2, 18], vec![1, 8], vec![6, 15]));
        assert_eq!((beside(8), beside(39), beside(32)), (vec![9, 0, 16], vec![38, 31], vec![33, 24]));
        // The pixel nearest a place, and none past a side.
        assert_eq!(cloth.pixel([1.4, 1.6]), Some(17));
        assert_eq!([[-0.6, 1.0], [7.6, 1.0], [1.0, -0.6], [1.0, 4.6]].map(|at| cloth.pixel(at)), [None; 4]);
        assert_eq!((cloth.pixel([-0.4, 4.4]), cloth.middle(17)), (Some(32), [1.0, 2.0]));
    }

    #[test]
    fn req_cli_032_a_patch_joins_where_that_costs_less_than_its_price() {
        // 2 patches of 2 pixels, 1 mm apart, in a thread 22 from the one round them. A square millimetre is 4 pixels, so joining
        // one costs 22 for each of half a square millimetre, 11 in all.
        let two = || cloth(|x, y| if y == 2 && [1, 2, 4, 5].contains(&x) { 72.0 } else { 50.0 });
        for (price, left) in [(11.0, 4), (11.1, 0)] {
            let mut cloth = two();
            cloth.join(price, 1.0, &mut Budget::DEFAULT.meter()).unwrap();
            assert_eq!(in_one(&cloth), left, "{price}");
        }
        // At a tenth of the price, a tenth.
        let mut cloth = two();
        cloth.join(109.0, 0.1, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(in_one(&cloth), 4);
    }

    #[test]
    fn req_cli_032_a_patch_alone_in_its_thread_costs_as_much_as_a_thread_30_mm_long() {
        // 4 pixels, 1 mm², 22 away: 88, against a price of 9 and 12 for each of 25 mm.
        let mut cloth = cloth(|x, y| if y == 2 && (1..=4).contains(&x) { 72.0 } else { 50.0 });
        let patches = cloth.patches(&mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!((patches.count(), patches.patch(1)), (2, &[17, 18, 19, 20][..]));
        assert_eq!(cloth.gaps(&patches, &mut Budget::DEFAULT.meter()).unwrap(), [60.0, 60.0]);
        cloth.join(9.0, 1.0, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(in_one(&cloth), 0);
    }

    #[test]
    fn req_cli_032_a_speck_always_joins_and_a_patch_that_touches_no_other_stays() {
        // One pixel is a quarter of a square millimetre.
        let mut speck = cloth(|x, y| if (x, y) == (3, 2) { 100.0 } else { 50.0 });
        speck.join(0.0, 1.0, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(in_one(&speck), 0);
        let mut whole = cloth(|_, _| 72.0);
        whole.join(1e9, 1.0, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(in_one(&whole), 40);
    }

    #[test]
    fn req_cli_032_a_pixel_between_4_lies_on_straight_lines_between_the_opaque_ones() {
        let grey = |l: f64| Some([l, 0.0, 0.0]);
        // 2 × 2 pixels, one of them transparent.
        let four = [grey(0.0), grey(16.0), grey(32.0), None];
        let at = |x: usize, y: usize| between(&four, 2, x, y).map(|[l, ..]| l);
        assert_eq!((at(0, 0), at(1, 0), at(2, 0), at(0, 1)), (Some(0.0), Some(4.0), Some(12.0), Some(8.0)));
        assert_eq!((at(2, 2), at(3, 3)), (None, None));
        // Past the end of a row lies none of the next.
        assert_eq!(at(3, 0), Some(16.0));
        // Each of a colour's 3 numbers by itself: in the transparent one's row 9 of 12 sixteenths are left.
        let hues = [Some([10.0, 20.0, 40.0]), Some([50.0, 28.0, 32.0]), None, None];
        assert_eq!(between(&hues, 2, 1, 1), Some([20.0, 22.0, 38.0]));
        // Three quarters of three quarters of 0, 3 sixteenths of 16 and of 32, of the 15 sixteenths there are.
        assert_eq!(at(1, 1), Some(9.0 / (15.0 / 16.0)));
    }

    #[test]
    fn req_cli_032_a_speck_is_under_its_size_and_the_cheapest_way_is_told_for_each_patch() {
        // At 10 pixels to the millimetre a speck is under 30 of them.
        let patch = |count: usize| {
            let own = |at: usize| at % 20 < 6 && at / 20 * 6 + at % 20 < count;
            let pixels: Vec<_> = (0..400).map(|at| Some(if own(at) { ([72.0, 0.0, 0.0], 1) } else { ([50.0, 0.0, 0.0], 0) })).collect();
            Cloth::drawn(20, 10.0, &[[50.0, 0.0, 0.0], [72.0, 0.0, 0.0]], &pixels)
        };
        let left = |count: usize| {
            let mut cloth = patch(count);
            assert_eq!(in_one(&cloth), count);
            cloth.join(-1e3, 1.0, &mut Budget::DEFAULT.meter()).unwrap();
            in_one(&cloth)
        };
        // At a price below nothing only a speck joins.
        assert_eq!([left(29), left(30)], [0, 30]);
    }

    #[test]
    fn req_cli_032_a_patch_looked_at_again_goes_by_what_lies_beside_it_by_then() {
        // 3 patches in a row, a, b and c, 4 pixels each, in threads 1, 0 and 1, and nothing else. Joining b does away with
        // 2 patches, so it costs half as much for each. Once it has joined them, nothing lies beside either.
        let row = |x: usize| if (4..8).contains(&x) { ([50.0, 0.0, 0.0], 0) } else { ([72.0, 0.0, 0.0], 1) };
        let pixels: Vec<_> = (0..12).map(|x| Some(row(x))).collect();
        let mut cloth = Cloth::drawn(12, 1.0, &[[50.0, 0.0, 0.0], [72.0, 0.0, 0.0]], &pixels);
        let patches = cloth.patches(&mut Budget::DEFAULT.meter()).unwrap();
        let mut seen = vec![None; 3];
        let cost = |at: usize, round: usize, seen: &mut [Option<usize>]| cloth.cheapest(&patches, at, round, false, seen);
        assert_eq!([0, 1, 2].map(|at| cost(at, at, &mut seen)), [Some((88.0, 0)), Some((44.0, 1)), Some((88.0, 0))]);
        cloth.join(50.0, 1.0, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(in_one(&cloth), 12);
    }

    /// The cells of a cloth 7 × 5 pixels large: 4 across and 3 down.
    const CELLS: Cells = Cells { across: 4, down: 3, width: 7 };

    #[test]
    fn req_cli_032_a_cell_has_the_ones_after_it_to_its_right_and_below() {
        let after = |cell: usize| CELLS.after(cell).collect::<Vec<_>>();
        assert_eq!([0, 2, 3, 5, 7, 8, 10, 11].map(after), [vec![1, 4], vec![3, 6], vec![7], vec![6, 9], vec![11], vec![9], vec![11], vec![]]);
        // The pixel at (5, 3) is in the cell at (2, 1).
        assert_eq!((CELLS.of(3 * 7 + 5), CELLS.of(0), CELLS.of(34)), (6, 0, 11));
        // From (1, 0) to (5, 3) it is 4 across and 3 down.
        assert_eq!((CELLS.square(1, 26), CELLS.square(26, 1), CELLS.square(1, 5)), (25.0, 25.0, 16.0));
    }

    #[test]
    fn req_cli_032_each_cell_learns_the_nearest_pixel_whichever_side_that_lies_on() {
        // One pixel alone, in each cell in turn: every cell learns it.
        for cell in 0..12 {
            let mut near = vec![None; 12];
            near[cell] = Some(cell / 4 * 2 * 7 + cell % 4 * 2);
            let only = near[cell];
            CELLS.spread(&mut near);
            assert_eq!(near, [only; 12], "{cell}");
        }
        // 2 pixels, each given by its cell and its place: every cell learns the nearer one, told from its first pixel. In the
        // last 3 a cell learns it only when each row is gone through both ways, down and up again.
        for two in [
            [((0, 0), (0, 0)), ((3, 2), (6, 4))],
            [((2, 0), (5, 1)), ((1, 1), (3, 2))],
            [((1, 1), (3, 2)), ((3, 1), (6, 3))],
            [((0, 1), (0, 2)), ((1, 2), (2, 5))],
        ] {
            let mut near = vec![None; 12];
            for ((x, y), (across, down)) in two {
                near[y * 4 + x] = Some(down * 7 + across);
            }
            CELLS.spread(&mut near);
            for (cell, near) in near.iter().enumerate() {
                let corner = cell / 4 * 2 * 7 + cell % 4 * 2;
                let least = two.map(|(_, (across, down))| CELLS.square(down * 7 + across, corner)).into_iter().fold(f64::INFINITY, f64::min);
                assert_eq!(near.map(|pixel| CELLS.square(pixel, corner)), Some(least), "{two:?} {cell}");
            }
        }
    }

    #[test]
    fn req_cli_032_a_cell_learns_only_from_one_nearer_than_its_own() {
        let learn = |near: &[Option<usize>; 12], x: usize, y: usize| {
            let mut near = *near;
            CELLS.learn(&mut near, x, y, [(-1, 0), (1, 0), (0, -1), (0, 1)]);
            near[y * 4 + x]
        };
        // The cell at (1, 1) starts at the pixel (2, 2). Its own pixel, one across and one down from there, is near enough.
        let mut near = [None; 12];
        (near[5], near[4]) = (Some(3 * 7 + 3), Some(2 * 7 + 1));
        assert_eq!(learn(&near, 1, 1), Some(24));
        // One 2 across isn't, and of 2 as far the first stays.
        near[5] = Some(2 * 7 + 4);
        assert_eq!(learn(&near, 1, 1), Some(15));
        near[4] = Some(2 * 7);
        assert_eq!(learn(&near, 1, 1), Some(18));
        // A cell at a side has none past it: the row's next pixel is no neighbour.
        let mut near = [None; 12];
        near[4] = Some(14);
        assert_eq!(learn(&near, 3, 0), None);
    }

    #[test]
    fn req_cli_032_a_cell_learns_past_a_corner_what_the_cells_beside_it_dont_have() {
        // The cell at (1, 1) starts at the pixel (2, 2). In each case the pixel past one of its corners is the nearest, and
        // the cells beside it have pixels of their own that are nearer them.
        let at = |x: usize, y: usize| Some(y * 7 + x);
        for (corner, others) in [
            (at(1, 1), [(4, at(0, 3)), (1, at(3, 0)), (0, at(1, 1))]),
            (at(4, 4), [(6, at(5, 3)), (9, at(3, 4 + 1)), (10, at(4, 4))]),
            (at(4, 1), [(0, at(0, 0)), (6, at(5, 3)), (2, at(4, 1))]),
            (at(1, 4), [(0, at(0, 0)), (9, at(3, 4 + 1)), (8, at(1, 4))]),
        ] {
            let mut near = vec![None; 12];
            others.iter().for_each(|(cell, pixel)| near[*cell] = *pixel);
            let cells = Cells { across: 4, down: 3, width: 7 };
            cells.spread(&mut near);
            assert_eq!(near[5], corner);
        }
    }

    #[test]
    fn req_cli_032_a_patch_costs_18_for_each_step_of_the_photo_s_contrast_within_limits() {
        assert_eq!([(1.0, 1.0), (2.5, 1.0), (1.0, 2.0)].map(|(contrast, dearer)| price(contrast, dearer)), [18.0, 45.0, 36.0]);
        assert_eq!([(0.1, 1.0), (0.1, 2.0), (10.0, 1.0), (10.0, 2.0)].map(|(contrast, dearer)| price(contrast, dearer)), [9.0, 18.0, 100.0, 200.0]);
        assert_eq!(strength([50.0, 3.0, -4.0]), 5.0);
    }

    #[test]
    fn req_cli_032_joining_charges_for_each_pixel_in_each_thread() {
        let grey = |l: f64| [l, 0.0, 0.0];
        let pixels = vec![Some((grey(50.0), 0)); 40];
        let mut cloth = Cloth::drawn(8, 2.0, &[50.0, 60.0, 70.0, 80.0, 90.0].map(grey), &pixels);
        let mut meter = Budget::DEFAULT.meter();
        cloth.join(1.0, 1.0, &mut meter).unwrap();
        // 40 to find the patches, 40 and the 4 × 3 cells for each thread to find the gaps, and twice 40 for each of 4 threads
        // at the most.
        assert_eq!(Budget::DEFAULT.max_work - meter.work_left(), 40 + (40 + 5 * 12) + 320);
    }

    #[test]
    fn req_cli_032_a_gap_is_told_between_patches_of_one_thread_alone() {
        let grey = |l: f64| [l, 0.0, 0.0];
        let gaps = |threads: [u16; 2]| {
            let thread = |at: usize| match at {
                17 | 18 => threads[0],
                20 | 21 => threads[1],
                _ => 0,
            };
            let pixels: Vec<_> = (0..40).map(|at| Some((grey(50.0), thread(at)))).collect();
            let cloth = Cloth::drawn(8, 2.0, &[50.0, 60.0, 70.0].map(grey), &pixels);
            cloth.gaps(&cloth.patches(&mut Budget::DEFAULT.meter()).unwrap(), &mut Budget::DEFAULT.meter()).unwrap()
        };
        // From the pixel at 2 across to the last in the other's cell, at 5. In 2 threads each is alone.
        assert_eq!((gaps([1, 1]), gaps([1, 2])), (vec![60.0, 3.0, 3.0], vec![60.0; 3]));
    }

    #[test]
    fn req_cli_032_joining_costs_what_the_patch_is_further_off_than_in_its_own_thread() {
        let grey = |l: f64| [l, 0.0, 0.0];
        // 2 pixels that aim at 65, laid in 72, 7 off, on a thread of 50, 15 off: 8 more for each.
        let pixels = [(50.0, 0), (65.0, 1), (65.0, 1), (50.0, 0)].map(|(l, thread)| Some((grey(l), thread)));
        let cloth = Cloth::drawn(4, 1.0, &[grey(50.0), grey(72.0)], &pixels);
        let patches = cloth.patches(&mut Budget::DEFAULT.meter()).unwrap();
        // In all for a small one, and for each of the 2 patches it does away with otherwise.
        assert_eq!([true, false].map(|small| cloth.cheapest(&patches, 1, 1, small, &mut [None; 3])), [Some((16.0, 0)), Some((8.0, 0))]);
    }

    #[test]
    fn req_cli_032_a_photo_as_laid_has_the_colours_left_in_it_the_largest_first() {
        let pixels = [Some(1), Some(2), None, Some(2)].map(|thread| thread.map(|thread| ([0.0; 3], thread)));
        let cloth = Cloth::drawn(2, 1.0, &[[0.0; 3]; 3], &pixels);
        let colours = [Rgb::new(1, 2, 3), Rgb::new(4, 5, 6), Rgb::new(7, 8, 9)];
        assert_eq!([0, 3].map(|at| cloth.on_sheet(at)), [0, 0]);
        let laid = cloth.done(&colours);
        assert_eq!((laid.width, laid.height, laid.colours), (2, 2, vec![colours[2], colours[1]]));
        assert_eq!(laid.rgba, [4, 5, 6, 255, 7, 8, 9, 255, 0, 0, 0, 0, 7, 8, 9, 255]);
        // 8 across and 5 down: the pixel at (5, 3) is in the sheet's at (2, 1), in rows of 4.
        assert_eq!(super::tests::cloth(|_, _| 50.0).on_sheet(3 * 8 + 5), 6);
    }
}
