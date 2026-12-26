//! A photo's second picture, which gives the subject its share of the threads, and whether it sews in place of the first
//! (`REQ-CLI-043`, `REQ-CLI-044`; `docs/src/design/image-to-embroidery.md` › The subject's share).
//!
//! **Why.** A photo sews in 8 threads at the most, and the pick shares them out over all of it. A lawn or a shelf then takes
//! threads that a dark face needs, and its eyes are gone. So a second picture is made that favours the subject. It isn't
//! always better: where the background keeps too few threads, or all 8 shift a little and an eye falls to the other side
//! of a border, the first is. No rule on the threads alone told which, so both are laid and compared.
//!
//! **The second picture** ([`Favour`]). In its pick a pixel of the background counts [`BACKGROUND`] of one of the subject,
//! by the map the cut-out's models make of the photo ([`Mask`]). In its laying the photo's clearest spots count up to
//! [`WEIGHT`] times more (`Spots`). A spot differs from what lies round it on every side, as an eye does. An edge or a
//! hair is like something along itself. No eye is looked for.
//!
//! **It sews when 2 tests hold** ([`better`]). Few places may be served by a colour far worse than the first picture's
//! (`far_worse`), and the subject's clear spots must show more in it, as laid (`Spots::shown`). Else the first sews as if no
//! second had been made. The colour test needs no laying, so it comes first. Each picture is compared with its look-alikes
//! laid alike, as it would go on, since that step can bring back an eye.
//!
//! **After the choice** the photo goes on as any other. When it takes too many thread changes, it is laid again by the same
//! [`Favour`].

use std::collections::BTreeSet;

use stitchcraft_core::{Exhausted, Meter};
use stitchcraft_plan::Rgb;

use super::lay::{self, Cloth};
use super::look::Pair;
use super::pick::{self, STRENGTH};
use super::sheet::{Sheet, whole};
use super::{Colour, alike, apart, colour, number, told_apart, units};

/// What a pixel of the background counts in the second pick, where one of the subject counts 1. The background still gets
/// threads. Set before any picture was seen, and not searched.
pub const BACKGROUND: f64 = 0.25;
/// The radii a spot is looked for at, in millimetres. Eyes marked by hand on photos 90 mm across reach 0.65 to 2 mm from
/// their middle, and the larger radii are for larger photos.
const RADII: [f64; 5] = [0.7, 1.0, 1.5, 2.2, 3.2];
/// The standard deviation a spot's colour is averaged over, in radii: its middle without its edge.
const NEAR: f64 = 0.4;
/// How far from a spot's middle the 8 places round it are, in radii: safely outside it.
const ROUND: f64 = 1.6;
/// The ways to the 8 places round a spot, across and down.
const WAYS: [[f64; 2]; 8] = {
    const SLANT: f64 = std::f64::consts::FRAC_1_SQRT_2;
    [[1.0, 0.0], [SLANT, SLANT], [0.0, 1.0], [-SLANT, SLANT], [-1.0, 0.0], [-SLANT, -SLANT], [0.0, -1.0], [SLANT, -SLANT]]
};
/// A step counts for its size over the lightness round it by the first of these and the second: 3 times as much at black as at a
/// middle lightness, 50. A person sees the same step more in the dark.
const DARK: (f64, f64) = (50.0, 0.5);
/// How strong a spot is at the least.
const LEAST: f64 = 4.0;
/// How far round a place it must be the strongest, in radii.
const PEAK: f64 = 0.6;
/// The most spots: of 42 eyes marked by hand 29 lay in the clearest hundredth of their photo, which so many cover.
const MOST: usize = 60;
/// How much more the clearest spot counts in the second laying. With 8 the eyes lost fell from 11 to 7 of 42, and 16 was no
/// better.
pub const WEIGHT: f64 = 8.0;
/// Where the weight of a spot ends, in radii: just past the places it is compared with.
const REACH: f64 = 1.8;
/// How much further off than before a place's thread is for it to be served far worse: a clearly different colour.
const FAR: f64 = 12.0;
/// The most of the subject, and of the background, that may be. On the photos the rule was made on, those that gained were
/// under both and those that lost by their colours over one.
const WORSE: [f64; 2] = [0.01, 0.10];
/// How much more of the subject's spots the second picture shows at the least: half a spot, so that a tie leaves the first.
const MORE: f64 = 0.5;
/// What a picture may be said to show of one step of a spot, at the least and at the most.
const SHOWN: (f64, f64) = (-0.5, 1.0);

/// How much each place of a whole photo is its subject.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mask {
    /// How many places it has across.
    pub width: usize,
    /// How many it has down.
    pub height: usize,
    /// Each place, row by row, from 0 for the background to 255 for the subject.
    pub alpha: Vec<u8>,
}

impl Mask {
    /// How much each pixel of `sheet`, the same photo, is the subject, from 0 to 1.
    pub fn on(&self, sheet: &Sheet, meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
        sheet.greys(&self.alpha, [self.width, self.height], meter)
    }
}

/// What the second picture of a photo is picked and laid by.
#[derive(Clone, Debug)]
pub struct Favour {
    /// What each pixel counts in the pick, on the sheet the colours are picked from.
    pub counts: Vec<f64>,
    /// How much each pixel is one of the clearest spots, up to 1, on the sheet the photo is laid from.
    pub spots: Vec<f64>,
}

/// A photo laid, its look-alikes laid alike.
#[derive(Clone, Debug)]
pub struct Picture {
    /// Its colours.
    pub colours: Vec<Rgb>,
    /// The photo in them.
    pub cloth: Cloth,
    /// The pixels of its sheet in parts laid like their look-alikes ([`alike::settle`]).
    pub alike: BTreeSet<usize>,
}

/// The second picture of a photo and what it was made by, when it is better than the `first`, by the 2 tests; nothing when
/// the first is to sew. The photo is `sheet`, which stands out by `out`, and in fewer pixels `few`, when it has more than its
/// colours are picked from. `mask` says where its subject is, and `pairs` which places in it look alike, once they are known.
/// Each step has a meter: the colours picked, the photo laid in them, its look-alikes laid alike, and the 2 compared.
pub fn better(
    (sheet, few, out): (&Sheet, Option<&Sheet>, &[f64]),
    (mask, pairs): (&Mask, &mut Option<Vec<Pair>>),
    (first, count): (&Picture, usize),
    [to_pick, to_lay, to_settle, to_compare]: &mut [Meter; 4],
) -> Result<Option<(Favour, Picture)>, Exhausted> {
    let subject = mask.on(sheet, to_pick)?;
    let counts = |subject: &[f64]| subject.iter().map(|share| BACKGROUND + (1.0 - BACKGROUND) * share).collect::<Vec<f64>>();
    let counts = match few {
        Some(few) => counts(&mask.on(few, to_pick)?),
        None => counts(&subject),
    };
    let Some(colours) = super::colours((sheet, few), (out, &counts), (count, None), to_pick)? else { return Ok(None) };
    let worse = far_worse(sheet, &subject, [&first.colours, &colours], to_compare)?;
    if !colours_hold(worse) {
        return Ok(None);
    }
    let spots = Spots::of(sheet, to_compare)?;
    let favour = Favour { counts, spots: spots.weights(sheet, to_compare)? };
    let mut cloth = lay::lay(sheet, (out, &favour.spots), &colours, 1.0, to_lay)?;
    let alike = alike::settle(&mut cloth, sheet, (few.unwrap_or(sheet), pairs), to_settle)?;
    let second = Picture { colours, cloth, alike };
    let mut shown = |picture: &Picture| spots.shown(&picture.cloth.shown(&picture.colours, sheet), &subject, to_compare);
    let more = shown(&second)? - shown(first)?;
    Ok(spots_hold(more).then_some((favour, second)))
}

/// Whether a colour that lies so much `further` off is far worse.
fn is_far(further: f64) -> bool {
    further > FAR
}

/// Whether the colour test holds when these shares of the subject and of the background are served far worse.
fn colours_hold(worse: [f64; 2]) -> bool {
    worse.iter().zip(WORSE).all(|(share, most)| *share <= most)
}

/// Whether the spot test holds when the second picture shows so much `more` of the subject's spots.
fn spots_hold(more: f64) -> bool {
    more >= MORE
}

/// The shares of the subject and of the background that the second of 2 sets of colours serves far worse than the first: whose
/// nearest colour lies more than [`FAR`] further off. The photo is `sheet`, and `subject` says how much each pixel is it.
fn far_worse(sheet: &Sheet, subject: &[f64], [first, second]: [&[Rgb]; 2], meter: &mut Meter) -> Result<[f64; 2], Exhausted> {
    let smooth = sheet.smooth(pick::SMOOTH_MM, meter)?;
    meter.charge(units(smooth.len() * (first.len() + second.len())))?;
    let [first, second] = [first, second].map(|colours| colours.iter().map(|rgb| colour(*rgb)).collect::<Vec<Colour>>());
    let off = |here: Colour, colours: &[Colour]| colours.iter().map(|there| told_apart(here, *there, STRENGTH)).fold(f64::INFINITY, f64::min);
    let (mut all, mut worse) = ([0.0; 2], [0.0; 2]);
    for (here, subject) in smooth.iter().zip(subject).filter_map(|(here, subject)| Some(((*here)?, subject))) {
        let far = is_far(off(here, &second) - off(here, &first));
        for ((all, worse), share) in all.iter_mut().zip(&mut worse).zip([*subject, 1.0 - subject]) {
            *all += share;
            *worse += if far { share } else { 0.0 };
        }
    }
    // A subject, or a background, of less than a pixel is none.
    let [subject, background] = all.map(|all: f64| all.max(1.0));
    let [in_subject, in_background] = worse;
    Ok([in_subject / subject, in_background / background])
}

/// The pixel of a row of `most` that lies `away` from the middle of the pixel `at`, held to the row.
fn beside(at: usize, away: f64, most: usize) -> usize {
    whole(number(at) + 0.5 + away).min(most.saturating_sub(1))
}

/// A place that differs from what lies round it on every side.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    /// Its middle, a pixel across and down.
    middle: [usize; 2],
    /// Its radius, by its place in [`RADII`].
    radius: usize,
    /// How strong it is.
    strong: f64,
}

impl Spot {
    /// Its radius, in millimetres.
    fn mm(&self) -> f64 {
        RADII.get(self.radius).copied().unwrap_or_default()
    }

    /// The colour at its middle on `sheet`, whose colours averaged for its radius are `soft`, less that at each of the
    /// places round it.
    fn steps(&self, sheet: &Sheet, soft: &[Colour]) -> [Colour; 8] {
        let [x, y] = self.middle;
        let at = |x: usize, y: usize| soft.get(y * sheet.width + x).copied().unwrap_or_default();
        let (own, far) = (at(x, y), ROUND * self.mm() * sheet.per_mm);
        WAYS.map(|[across, down]| {
            let there = at(beside(x, across * far, sheet.width), beside(y, down * far, sheet.height));
            less(own, there)
        })
    }
}

/// `x` less `y`.
fn less([l, a, b]: Colour, [m, c, d]: Colour) -> Colour {
    [l - m, a - c, b - d]
}

/// The sum of the products of the parts of `x` and `y`.
fn dot([l, a, b]: Colour, [m, c, d]: Colour) -> f64 {
    l * m + a * c + b * d
}

/// How much of the photo's step `own` a picture whose step there is `step` shows, held to [`SHOWN`].
fn part_shown(own: Colour, step: Colour) -> f64 {
    // The little more keeps a step of nothing from counting.
    (dot(step, own) / (dot(own, own) + 1e-9)).clamp(SHOWN.0, SHOWN.1)
}

/// The clearest spots of a photo, the clearest first, each with the photo's steps there.
struct Spots(Vec<(Spot, [Colour; 8])>);

impl Spots {
    /// Of the photo `sheet`: at each radius the places that are the strongest within [`PEAK`] of it, and of all those the
    /// [`MOST`] strongest, none within the larger radius of a stronger one.
    fn of(sheet: &Sheet, meter: &mut Meter) -> Result<Spots, Exhausted> {
        let mut found = Vec::new();
        for (radius, mm) in RADII.iter().enumerate() {
            let (soft, field) = (sheet.soft(NEAR * mm, meter)?, sheet.soft(ROUND * mm, meter)?);
            meter.charge(units(soft.len() * WAYS.len()))?;
            let strong: Vec<f64> =
                sheet.opaque().enumerate().map(|(at, opaque)| if opaque { strength(sheet, (&soft, &field), radius, at) } else { 0.0 }).collect();
            let near = whole((PEAK * mm * sheet.per_mm).round()).max(1);
            for (at, own) in strong.iter().enumerate() {
                let middle = [at % sheet.width, at / sheet.width];
                if is_peak(&strong, sheet.width, middle, near, meter)? {
                    let spot = Spot { middle, radius, strong: *own };
                    found.push((spot, spot.steps(sheet, &soft)));
                }
            }
        }
        Spots::clearest(found, sheet.per_mm, meter)
    }

    /// The [`MOST`] strongest of the spots `found` on a sheet of `per_mm` pixels to the millimetre, but for one within the larger
    /// radius of a stronger one.
    fn clearest(mut found: Vec<(Spot, [Colour; 8])>, per_mm: f64, meter: &mut Meter) -> Result<Spots, Exhausted> {
        found.sort_by(|(x, _), (y, _)| y.strong.total_cmp(&x.strong));
        let mut spots: Vec<(Spot, [Colour; 8])> = Vec::new();
        for (spot, steps) in found {
            if spots.len() == MOST {
                break;
            }
            meter.charge(units(spots.len()))?;
            if spots.iter().all(|(other, _)| apart_by(&spot, other) > spot.mm().max(other.mm()) * per_mm) {
                spots.push((spot, steps));
            }
        }
        Ok(Spots(spots))
    }

    /// How much each pixel of `sheet` is one of the spots, up to 1: the clearest whole and each after it less, out to its
    /// radius, and from there on less and less up to [`REACH`]. Of 2 on each other the more counts.
    fn weights(&self, sheet: &Sheet, meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
        let mut weights = vec![0.0_f64; sheet.width * sheet.height];
        for (rank, (spot, _)) in self.0.iter().enumerate() {
            let (radius, [x, y]) = (spot.mm() * sheet.per_mm, spot.middle);
            let reach = whole(REACH * radius);
            let rows = y.saturating_sub(reach)..=(y + reach).min(sheet.height.saturating_sub(1));
            meter.charge(units(rows.clone().count() * (2 * reach + 1)))?;
            for row in rows {
                for column in x.saturating_sub(reach)..=(x + reach).min(sheet.width.saturating_sub(1)) {
                    let far = apart_by(spot, &Spot { middle: [column, row], ..*spot }) / radius;
                    let here = (1.0 - number(rank) / number(MOST)) * ((REACH - far) / (REACH - 1.0)).clamp(0.0, 1.0);
                    if let Some(weight) = weights.get_mut(row * sheet.width + column) {
                        *weight = weight.max(here);
                    }
                }
            }
        }
        Ok(weights)
    }

    /// How many of the spots `picture` shows, a laid photo on the photo's own pixels, each counted by how much its middle is
    /// the `subject`. A spot is shown by as much as the mean of its steps is there.
    fn shown(&self, picture: &Sheet, subject: &[f64], meter: &mut Meter) -> Result<f64, Exhausted> {
        let mut shown = 0.0;
        for (radius, mm) in RADII.iter().enumerate() {
            let soft = picture.soft(NEAR * mm, meter)?;
            for (spot, own) in self.0.iter().filter(|(spot, _)| spot.radius == radius) {
                let [x, y] = spot.middle;
                let steps = spot.steps(picture, &soft);
                let part = own.iter().zip(steps).map(|(own, step)| part_shown(*own, step)).sum::<f64>() / number(WAYS.len());
                shown += part * subject.get(y * picture.width + x).copied().unwrap_or_default();
            }
        }
        Ok(shown)
    }
}

/// How far apart the middles of 2 spots are, in pixels.
fn apart_by(x: &Spot, y: &Spot) -> f64 {
    let [across, down] = [0, 1].map(|side| x.middle.get(side).zip(y.middle.get(side)).map_or(0.0, |(x, y)| number(x.abs_diff(*y))));
    (across * across + down * down).sqrt()
}

/// How strong a spot the pixel `at` of `sheet` is at a radius: how far its colour is from that of the place round it that is
/// most like it, told by the photo averaged for the radius, `soft`, and over the lightness round it, `field`.
fn strength(sheet: &Sheet, (soft, field): (&[Colour], &[Colour]), radius: usize, at: usize) -> f64 {
    let spot = Spot { middle: [at % sheet.width, at / sheet.width], radius, strong: 0.0 };
    let least = spot.steps(sheet, soft).into_iter().map(|step| apart(step, [0.0; 3])).fold(f64::INFINITY, f64::min);
    let [light, ..] = field.get(at).copied().unwrap_or_default();
    least / (light.max(0.0) / DARK.0 + DARK.1)
}

/// Whether the pixel `middle` is stronger than [`LEAST`] and none within `near` across and down of it is stronger, of those of
/// `strong`, in rows of `width`.
fn is_peak(strong: &[f64], width: usize, [x, y]: [usize; 2], near: usize, meter: &mut Meter) -> Result<bool, Exhausted> {
    let own = strong.get(y * width + x).copied().unwrap_or_default();
    if own <= LEAST {
        return Ok(false);
    }
    meter.charge(units((2 * near + 1) * (2 * near + 1)))?;
    let rows = strong.chunks_exact(width.max(1)).skip(y.saturating_sub(near)).take(y.min(near) + near + 1);
    Ok(rows.flat_map(|row| row.iter().skip(x.saturating_sub(near)).take(x.min(near) + near + 1)).all(|other| *other <= own))
}

#[cfg(test)]
mod tests;
