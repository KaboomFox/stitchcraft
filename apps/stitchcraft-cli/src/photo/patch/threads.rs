//! The threads a patch was sewn in, told from the light that falls on them.
//!
//! **Light isn't a colour.** Thread in shade is the same colour with less light: its lightness and the strength of its colour
//! fall together. So a place is measured against a thread by the light that brings the 2 nearest ([`Tone::miss`]). What is left
//! over counts in full, and the change of light counts little. The shine of satin is paler and of the same hue, so along the
//! hue of a strong colour what is left over counts for a quarter.
//!
//! **Taking away.** How many threads a patch has isn't known. So more colours than any has are found, and the one that is missed
//! least goes, again and again, until the next would be missed. Soft edges are blends of 2 threads that cover a
//! little of the patch each, so a blend counts only where it is flat.

use stitchcraft_core::{Exhausted, Meter, math};
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::{Lab, ciede2000};

use super::{Asked, at_share, smooth};
use crate::photo::sheet::Sheet;
use crate::photo::{Colour, apart, colour, number, units};

/// How many pixels the threads are picked from.
const SAMPLE: usize = 60_000;
/// How many colours are found at first.
const FIRST: usize = 28;
/// How often they are moved to the middle of what is nearest them.
const ROUNDS: usize = 12;
/// The share of the flat pixels that lie nearer the colours found than the next one does: the last few are specks.
const FAR: f64 = 0.9985;
/// The fewest pixels a colour is found from.
const FEWEST: usize = 25;
/// How much a change of light counts when the first colours are found, and after.
const LIGHT: [f64; 2] = [0.8, 0.3];
/// How much the light may change for nothing, after.
const FREE: f64 = 0.2;
/// The least and the most light that thread is seen in, against its own.
const LIGHTS: [f64; 2] = [0.5, 1.35];
/// The lightness that black thread in full light still has over none.
const BLACK: f64 = 16.0;
/// How much of what lies along a strong colour's own hue counts: the square of a half.
const SHINE: f64 = 0.25;
/// How much the light counts between 2 threads that explain a place alike.
const TIE: f64 = 0.06;
/// How far off a thread may be before it is missed, and the most a place misses one by.
const NOTICED: f64 = 4.0;
const MISSED: f64 = 30.0;
/// How much a colour may be missed and go: how far off each place would be, added over the patch's area, by its side.
const STOP: f64 = 6.0;
/// How near a line between 2 others a colour lies that is a blend of them, and how far from either's end of it.
const BLEND: f64 = 9.0;
const ENDS: f64 = 0.12;
/// How badly another colour explains one, but for the light, that is a shade of it.
const SHADE: f64 = 9.0;
/// How steep a place is that is half flat, in lightness to the pixel; what the steepest counts; and what a flat one does.
const STEEP: f64 = 4.0;
const LEAST: f64 = 0.03;
const FLAT: f64 = 0.4;
/// The least strength of 2 colours that may be one thread, how far apart in degrees their hues are, and the light of the
/// darker by the other's.
const STRONG: f64 = 30.0;
const HUE: f64 = 11.0;
const DIMMER: f64 = 0.62;
/// The least that one is as strong for its light as the other.
const PALER: f64 = 0.6;
/// How far apart 2 colours are by CIEDE2000 that are one thread, whatever their strength.
const ALIKE: f64 = 8.0;
/// The least strength of 2 colours whose hues tell that they are one thread, by how they lie.
const HUED: f64 = 20.0;
/// How far apart in degrees those hues are, wherever the 2 lie side by side, and for strips.
const TURNS: [f64; 2] = [12.0, 20.0];
/// The least shares of a colour's edge that are the other's: by hue, for one nearly as light, and for a shade.
const TOUCHES: [f64; 3] = [0.4, 0.25, 0.5];
/// The most of a colour that is wide when it lies in strips, and when it is all strips.
const STRIPS: f64 = 0.6;
const ALL_STRIPS: f64 = 0.3;
/// How badly the other thread explains a colour nearly as light that is one with it, and the lights that are nearly the same.
const CLOSE: f64 = 10.0;
const NEARLY: [f64; 2] = [0.8, 1.25];

/// The strength of the colour of `colour`.
fn strength([_, a, b]: Colour) -> f64 {
    (a * a + b * b).sqrt()
}

/// A thread to measure against.
#[derive(Clone, Copy, Debug)]
pub struct Tone {
    /// Its light and colour, as they change together.
    lit: Colour,
    /// The square of that.
    square: f64,
    /// Its hue, a step long, times how much of the shine along it is forgiven.
    hue: [f64; 2],
}

impl Tone {
    /// The thread of `colour`.
    pub fn of(colour: Colour) -> Tone {
        let [l, a, b] = colour;
        let (light, strength) = (l + BLACK, strength(colour));
        let forgiven = ((1.0 - SHINE) * ((strength - 20.0) / 15.0).clamp(0.0, 1.0)).sqrt() / strength.max(1e-6);
        Tone { lit: [light, a, b], square: light * light + a * a + b * b, hue: [a * forgiven, b * forgiven] }
    }

    /// The square of how badly this thread explains `colour`, where a change of light past `free` counts `weight`.
    pub fn miss(&self, [l, a, b]: Colour, weight: f64, free: f64) -> f64 {
        let [m, c, d] = self.lit;
        let light = l + BLACK;
        let by = ((light * m + a * c + b * d) / self.square).clamp(LIGHTS[0], LIGHTS[1]);
        let (x, y, z) = (light - by * m, a - by * c, b - by * d);
        let shine = y * self.hue[0] + z * self.hue[1];
        let change = weight * ((by - 1.0).abs() - free).max(0.0);
        x * x + y * y + z * z - shine * shine + (change * change + TIE * TIE * (by - 1.0) * (by - 1.0)) * self.square
    }

    /// How badly this thread explains `colour`.
    pub fn off(&self, colour: Colour) -> f64 {
        self.miss(colour, LIGHT[1], FREE).max(0.0).sqrt()
    }
}

/// The threads of the patch on `sheet`, whose texture is smoothed away; nothing when it has no opaque pixel.
pub fn picked(sheet: &Sheet, asked: Asked<'_>, meter: &mut Meter) -> Result<Option<Vec<Rgb>>, Exhausted> {
    let steep = smooth::steepness(sheet, meter)?;
    let places: Vec<(Colour, f64)> = steep.iter().enumerate().filter_map(|(at, steep)| Some((sheet.at(at)?, flatness(*steep)))).collect();
    let count = places.len();
    let every = count.div_ceil(SAMPLE).max(1);
    let sample: Vec<(Colour, f64)> = places.into_iter().step_by(every).collect();
    let side = side(count, sheet.per_mm);
    let Some(mut colours) = first(&sample, meter)? else { return Ok(None) };
    let most = usize::try_from(asked.most.saturating_sub(asked.laying.fewer)).unwrap_or(FIRST);
    fewer(&mut colours, &sample, (side, STOP * asked.laying.dearer, most.max(2)), meter)?;
    joined(&mut colours, &sample, meter)?;
    let colours = own(&colours, &sample, meter)?;
    let rgb = |[l, a, b]: Colour| Lab { l, a, b }.to_rgb();
    let mut threads: Vec<Rgb> = match asked.named {
        None => colours.into_iter().map(rgb).collect(),
        Some(named) => {
            // Each thread kept takes the place of the colour nearest it, and the others are the nearest of the rest.
            let mut colours = colours;
            for kept in &named.kept {
                let near = |at: &usize| colours.get(*at).map_or(f64::MAX, |own| apart(*own, colour(*kept)));
                if let Some(at) = (0..colours.len()).min_by(|x, y| near(x).total_cmp(&near(y))) {
                    colours.remove(at);
                }
            }
            let nearest = |own: Colour| {
                let off = |rgb: &&Rgb| apart(own, colour(**rgb));
                named.others.iter().min_by(|x, y| off(x).total_cmp(&off(y))).copied().unwrap_or_else(|| rgb(own))
            };
            named.kept.iter().copied().chain(colours.into_iter().map(nearest)).collect()
        }
    };
    let mut seen: Vec<Rgb> = Vec::new();
    threads.retain(|rgb| {
        !seen.contains(rgb) && {
            seen.push(*rgb);
            true
        }
    });
    Ok(Some(threads))
}

/// How flat a place is whose colour is `steep`: 1 and [`LEAST`] where it doesn't change, and [`LEAST`] on an edge.
fn flatness(steep: f64) -> f64 {
    math::exp(-(steep / STEEP) * (steep / STEEP)) + LEAST
}

/// How long the side of a square of `count` pixels is in millimetres, `per_mm` of them to each.
fn side(count: usize, per_mm: f64) -> f64 {
    (number(count) / (per_mm * per_mm)).sqrt()
}

/// Colours far apart that `sample` has where it is flat, each moved to the middle of what is nearest it.
fn first(sample: &[(Colour, f64)], meter: &mut Meter) -> Result<Option<Vec<Colour>>, Exhausted> {
    let mut flat: Vec<Colour> = sample.iter().filter(|(_, flat)| *flat > FLAT).map(|(colour, _)| *colour).collect();
    if flat.len() <= 20 * FEWEST {
        flat = sample.iter().map(|(colour, _)| *colour).collect();
    }
    let Some(middle) = middle(flat.iter()) else { return Ok(None) };
    meter.charge(units(flat.len() * FIRST).saturating_mul(units(ROUNDS + 1)))?;
    let miss = |colour: Colour, tone: &Tone| tone.miss(colour, LIGHT[0], 0.0);
    let mut colours = vec![middle];
    let mut far = vec![f64::MAX; flat.len()];
    while let Some(tone) = colours.last().map(|last| Tone::of(*last)).filter(|_| colours.len() < FIRST) {
        for (far, own) in far.iter_mut().zip(&flat) {
            *far = far.min(miss(*own, &tone));
        }
        let Some(edge) = at_share(&mut far.clone(), FAR) else { break };
        let Some(next) = far.iter().zip(&flat).find(|(far, _)| **far >= edge) else { break };
        colours.push(*next.1);
    }
    for _ in 0..ROUNDS {
        let tones: Vec<Tone> = colours.iter().map(|colour| Tone::of(*colour)).collect();
        let mut sums = vec![([0.0; 3], 0usize); tones.len()];
        for own in &flat {
            if let Some((sum, count)) = nearest(&tones, |tone| miss(*own, tone)).and_then(|at| sums.get_mut(at)) {
                sum.iter_mut().zip(own).for_each(|(sum, part)| *sum += part);
                *count += 1;
            }
        }
        colours = sums.into_iter().filter(|(_, count)| *count > FEWEST).map(|(sum, count)| sum.map(|sum| sum / number(count))).collect();
    }
    Ok((!colours.is_empty()).then_some(colours).or(Some(vec![middle])))
}

/// The place of the one of `tones` that `miss` is least for, the first of several.
fn nearest(tones: &[Tone], miss: impl Fn(&Tone) -> f64) -> Option<usize> {
    let mut least = (f64::INFINITY, None);
    for (at, tone) in tones.iter().enumerate() {
        let miss = miss(tone);
        if miss < least.0 {
            least = (miss, Some(at));
        }
    }
    least.1
}

/// Takes away the colour of `colours` that `sample` misses least, while there are more than `most` or it is missed less than
/// `stop`, in a patch as large as a square `side` mm along.
fn fewer(colours: &mut Vec<Colour>, sample: &[(Colour, f64)], (side, stop, most): (f64, f64, usize), meter: &mut Meter) -> Result<(), Exhausted> {
    while colours.len() > 2 {
        meter.charge(units(colours.len() * sample.len()))?;
        let least = missed(colours, sample).into_iter().enumerate().min_by(|(_, x), (_, y)| x.total_cmp(y));
        let Some((at, missed)) = least else { break };
        if missed / number(sample.len()) * side > stop && colours.len() <= most {
            break;
        }
        colours.remove(at);
    }
    Ok(())
}

/// How much `sample` would miss each of `colours`: how much farther off the next colour is where that one is the nearest, past
/// what is noticed. An edge counts little for a blend of 2 others, and half for another colour.
fn missed(colours: &[Colour], sample: &[(Colour, f64)]) -> Vec<f64> {
    let tones: Vec<Tone> = colours.iter().map(|colour| Tone::of(*colour)).collect();
    let blends: Vec<bool> = (0..colours.len()).map(|at| is_blend(colours, at)).collect();
    let mut missed = vec![0.0; colours.len()];
    for (own, flat) in sample {
        // The nearest, and how far that and the next are.
        let (mut near, mut next) = ((f64::INFINITY, 0), f64::INFINITY);
        for (at, tone) in tones.iter().enumerate() {
            let off = tone.miss(*own, LIGHT[1], FREE);
            if off < near.0 {
                (near, next) = ((off, at), near.0);
            } else {
                next = next.min(off);
            }
        }
        let more = (next.max(0.0).sqrt() - near.0.max(0.0).sqrt() - NOTICED).clamp(0.0, MISSED);
        let counts = if blends.get(near.1) == Some(&true) { *flat } else { flat.max(0.5) };
        if let Some(missed) = missed.get_mut(near.1) {
            *missed += more * counts;
        }
    }
    missed
}

/// Whether the colour `at` of `colours` is a blend of 2 of the others.
fn is_blend(colours: &[Colour], at: usize) -> bool {
    let Some(own) = colours.get(at) else { return false };
    let others: Vec<Colour> = colours.iter().enumerate().filter(|(other, _)| *other != at).map(|(_, colour)| *colour).collect();
    let dot = |[x, y, z]: Colour, [u, v, w]: Colour| x * u + y * v + z * w;
    let less = |[x, y, z]: Colour, [u, v, w]: Colour| [x - u, y - v, z - w];
    others.iter().enumerate().any(|(first, from)| {
        others.iter().skip(first + 1).any(|to| {
            let (way, own) = (less(*to, *from), less(*own, *from));
            let share = dot(own, way) / (dot(way, way) + 1e-9);
            let off = less(own, way.map(|part| part * share));
            share > ENDS && share < 1.0 - ENDS && dot(off, off) < BLEND * BLEND
        })
    })
}

/// How rich a colour thread of `colour` shows: shade leaves it as strong for its light but less strong, and shine less for its light.
pub fn richness(colour: Colour) -> f64 {
    strength(colour) * strength(colour) / light(colour)
}

/// The light of `colour`, over none.
fn light([l, ..]: Colour) -> f64 {
    l + BLACK
}

/// How far apart in degrees the hues of 2 strong colours are, of which neither is far paler for its light; nothing for others.
/// Shade and shine leave a thread as strong for its light, and tan isn't gold.
fn turn(x: Colour, y: Colour, strong: f64) -> Option<f64> {
    let (one, two) = (strength(x), strength(y));
    let (pale, rich) = (one / light(x), two / light(y));
    let is_strong = one.min(two) >= strong && pale.min(rich) > PALER * pale.max(rich);
    is_strong.then(|| math::to_degrees(math::acos(((x[1] * y[1] + x[2] * y[2]) / (one * two)).clamp(-1.0, 1.0))))
}

/// Whether `x` and `y` are one thread in 2 lights wherever they lie: too alike for 2, or strong, of nearly one hue, and neither far
/// darker.
fn is_same(x: Colour, y: Colour) -> bool {
    let lab = |[l, a, b]: Colour| Lab { l, a, b };
    let lights = light(x).min(light(y)) > DIMMER * light(x).max(light(y));
    ciede2000(lab(x), lab(y)) < ALIKE || (lights && turn(x, y, STRONG).is_some_and(|turn| turn < HUE))
}

/// Whether a thread laid in `own` is the one of `other` in other light, by how they lie: `touch` is the share of its edge that is the
/// other's, and `wide` the share of it that is wide.
///
/// Shade and shine run along the thread they are of, in strips. Shaded yellow is orange, so a hue farther off will do for a
/// strip. 2 near blacks are told by less. The shade of white is a grey, which can be a thread, so it has to be all strips.
pub fn is_lit(own: Colour, other: Colour, touch: f64, wide: f64) -> bool {
    let miss = Tone::of(other).miss(own, 0.0, 0.0).max(0.0).sqrt();
    let by = light(own) / light(other);
    let hue = turn(own, other, HUED).filter(|_| (DIMMER..1.0 / DIMMER).contains(&by)).unwrap_or(f64::MAX);
    let [by_hue, nearly, shade] = TOUCHES.map(|least| touch >= least);
    let strips = wide <= STRIPS;
    (by_hue && (hue <= TURNS[0] || (hue <= TURNS[1] && strips)))
        || (nearly && strips && miss < CLOSE && (NEARLY[0]..NEARLY[1]).contains(&by))
        || (shade && wide <= ALL_STRIPS && miss < SHADE && (LIGHTS[0]..1.0).contains(&by))
}

/// Joins the 2 nearest of `colours` that are one thread, by how much of `sample` each has, while there are such.
fn joined(colours: &mut Vec<Colour>, sample: &[(Colour, f64)], meter: &mut Meter) -> Result<(), Exhausted> {
    while colours.len() > 2 {
        let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
        for (at, one) in colours.iter().enumerate() {
            for (other, two) in colours.iter().enumerate().take(at).filter(|(_, two)| is_same(*one, **two)) {
                pairs.push((apart(*one, *two), other, at));
            }
        }
        let Some(&(_, first, second)) = pairs.iter().min_by(|x, y| x.0.total_cmp(&y.0)) else { break };
        meter.charge(units(colours.len() * sample.len()))?;
        let mut counts = vec![0usize; colours.len()];
        for at in owners(colours, sample) {
            if let Some(count) = counts.get_mut(at) {
                *count += 1;
            }
        }
        let count = |at: usize| number(counts.get(at).copied().unwrap_or_default());
        let (one, two) = (count(first), count(second));
        let gone = colours.remove(second);
        if let Some(stays) = colours.get_mut(first) {
            for (part, other) in stays.iter_mut().zip(gone) {
                *part = (*part * one + other * two) / (one + two).max(1.0);
            }
        }
    }
    Ok(())
}

/// Which of `colours` each of `sample` is nearest.
fn owners(colours: &[Colour], sample: &[(Colour, f64)]) -> Vec<usize> {
    let tones: Vec<Tone> = colours.iter().map(|colour| Tone::of(*colour)).collect();
    sample.iter().filter_map(|(own, _)| nearest(&tones, |tone| tone.miss(*own, LIGHT[1], FREE))).collect()
}

/// Each of `colours` as thread in good light has it: the middle of its flat places' lighter half.
fn own(colours: &[Colour], sample: &[(Colour, f64)], meter: &mut Meter) -> Result<Vec<Colour>, Exhausted> {
    meter.charge(units(colours.len() * sample.len()))?;
    let mut theirs: Vec<Vec<(Colour, f64)>> = vec![Vec::new(); colours.len()];
    for (at, one) in owners(colours, sample).into_iter().zip(sample) {
        if let Some(theirs) = theirs.get_mut(at) {
            theirs.push(*one);
        }
    }
    let lit = |(own, theirs): (&Colour, Vec<(Colour, f64)>)| {
        let flat: Vec<Colour> = theirs.iter().filter(|(_, flat)| *flat > FLAT).map(|(colour, _)| *colour).collect();
        let these = if flat.len() > FEWEST { flat } else { theirs.into_iter().map(|(colour, _)| colour).collect() };
        let half = at_share(&mut these.iter().map(|[l, ..]| *l).collect::<Vec<_>>(), 0.45).unwrap_or_default();
        middle(these.iter().filter(|[l, ..]| *l >= half)).unwrap_or(*own)
    };
    Ok(colours.iter().zip(theirs).map(lit).collect())
}

/// The middle of each part of `colours`; nothing of none.
fn middle<'a>(colours: impl Iterator<Item = &'a Colour>) -> Option<Colour> {
    let all: Vec<&Colour> = colours.collect();
    let of = |part: fn(&Colour) -> f64| at_share(&mut all.iter().map(|colour| part(colour)).collect::<Vec<_>>(), 0.5);
    Some([of(|[l, ..]| *l)?, of(|[_, a, _]| *a)?, of(|[.., b]| *b)?])
}

#[cfg(test)]
mod tests;
