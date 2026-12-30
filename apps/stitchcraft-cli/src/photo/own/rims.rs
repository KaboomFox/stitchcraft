//! The false lines of a flat drawing's soft edges, painted over before Image Trace sees them (`REQ-CLI-042`;
//! `docs/src/design/image-to-embroidery.md` › A drawing in its own colours).
//!
//! **Why.** Traced in the drawing's own colours, each pixel of a soft edge takes the nearest of them. Between a dark
//! ground and a pale letter that may be a third colour of the drawing, and the edge then has a thin rim of it. The rims
//! of a JPEG file's edges, a few pixels wide, sew as lines, since a drawing's thin parts sew as they are drawn
//! (`REQ-CLI-041`).
//!
//! **What a rim is.** A run of pixels nearest one colour, too thin to hold a disc 5 pixels wide, and all of this: it
//! lies between 2 other colours, its colour is what a blend of those 2 looks nearest to, and no more than a fifth of its
//! pixels are of that colour. A letter has the same ground on both sides. A line drawn between 2 areas has pixels of its
//! own colour, so it stays: told by its sides and its colour alone, drawn rings were lost with the rims, in clean
//! pictures too.
//!
//! **Rims beside each other.** A JPEG file leaves a rim along a drawn line as well, and a thin line has few pixels of its own
//! colour left there. A gold line between red and blue so lay between red and a white rim one pixel wide, gold is a blend of
//! those 2, and the line was painted over. The run farther from its colour is judged first, and the other by what is left beside it.
//!
//! **A line of no traced colour.** A hairline, as the black one round a patch, may be too little of the drawing for its colour to be
//! traced. Its pixels then take the nearest colour, however far that is, and scraps of it sewed along the line. Where most pixels of
//! a run lie that far from its colour, they are painted over like a rim's, whatever a blend of the sides looks like.
//!
//! Each pixel of a rim is painted in the nearer of the 2 colours beside it. A colour that a person keeps has no rims:
//! `--keep-colour X,Y` is how they name a thin line whose colour is a blend.

use std::collections::BTreeMap;

use stitchcraft_core::{Exhausted, Meter};
use stitchcraft_plan::Rgb;

use super::super::{Colour, Pixels, apart, colour, number, units};
use super::{Channels, SWING, channels, lab, less, rounded, split};

/// Steps across and down to the places of a disc 5 pixels wide.
const DISK: [(isize, isize); 17] = [
    (0, -2),
    (-2, -1),
    (-1, -1),
    (0, -1),
    (1, -1),
    (2, -1),
    (-2, 0),
    (-1, 0),
    (0, 0),
    (1, 0),
    (2, 0),
    (-2, 1),
    (-1, 1),
    (0, 1),
    (1, 1),
    (2, 1),
    (0, 2),
];
/// Steps to the 8 pixels round one.
const ROUND: [(isize, isize); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
/// The fewest pixels of a rim: fewer trace into no shape that sews.
const LEAST: usize = 4;
/// The least share of the pixels round a rim that each of the 2 colours beside it has.
const SIDE: f64 = 0.2;
/// How near its colour (HyAB) a pixel is of that colour, and no blend.
const OF: f64 = 10.0;
/// The largest share of a rim's pixels that are of its colour.
const DRAWN: f64 = 0.2;
/// How far (HyAB) more than half the pixels of a run lie from its colour when it is a line of no colour that is traced.
const FAR: f64 = 40.0;
/// The blends of 2 colours looked at: from this share of the way between them, in as many steps of [`STEP`].
const FROM: f64 = 0.15;
const STEP: f64 = 0.05;
const STEPS: usize = 15;

/// Thin pixels of one colour, joined, with few of that colour itself.
struct Run {
    /// The colour they are nearest to.
    own: usize,
    pixels: Vec<usize>,
    /// The pixels round them.
    round: Vec<usize>,
    /// How far they lie from their colour, on average.
    off: f64,
    /// Whether more than half of them lie [`FAR`] from it: they are of no colour that is traced.
    foreign: bool,
}

/// Which of the colours a pixel is nearest to, and whether it is of that colour; nothing for a transparent one.
pub(super) type Is = Option<(usize, bool)>;

/// `picture`, a flat drawing traced in `colours`, with its rims painted over but those of `kept` colours; nothing when it
/// has none.
pub fn painted(picture: Pixels<'_>, colours: &[Rgb], kept: &[Rgb], meter: &mut Meter) -> Result<Option<Vec<u8>>, Exhausted> {
    let Pixels { width, height, rgba } = picture;
    let known: Vec<Colour> = colours.iter().map(|rgb| colour(*rgb)).collect();
    // Four looks at every pixel: its colour, whether the disc fits there, whether one covers it, and its run.
    meter.charge(units(rgba.len()))?;
    let is = nearest(rgba, &known, meter)?;
    let area = Area { width, height };
    let of = |at: usize| is.get(at).copied().flatten().map(|(of, _)| of);
    let fits: Vec<bool> = (0..is.len()).map(|at| area.near(at, &DISK).all(|other| of(other) == of(at))).collect();
    let covered = |at: usize| area.near(at, &DISK).any(|other| of(other) == of(at) && fits.get(other) == Some(&true));
    let mut thin: Vec<bool> = (0..is.len()).map(|at| of(at).is_some() && !covered(at)).collect();
    let mut blends: BTreeMap<(usize, [Option<usize>; 2]), bool> = BTreeMap::new();
    let mut out: Option<Vec<u8>> = None;
    let mut runs: Vec<Run> = Vec::new();
    for start in 0..is.len() {
        let Some(own) = of(start).filter(|_| thin.get(start) == Some(&true)) else { continue };
        let (pixels, round) = run(start, &area, &mut thin, |at| of(at) == Some(own));
        let drawn = pixels.iter().filter(|at| is.get(**at).copied().flatten().is_some_and(|(_, drawn)| drawn)).count();
        if pixels.len() < LEAST || number(drawn) > DRAWN * number(pixels.len()) || colours.get(own).is_some_and(|own| kept.contains(own)) {
            continue;
        }
        let off = |at: &usize| {
            let rgb = rgba.get(at * 4..).and_then(<[u8]>::first_chunk::<3>)?;
            Some(apart(lab(*rgb), *known.get(own)?))
        };
        let off: Vec<f64> = pixels.iter().filter_map(off).collect();
        let near = off.iter().filter(|off| **off <= FAR).count();
        let foreign = near * 2 < pixels.len();
        let off = off.iter().sum::<f64>() / number(pixels.len());
        runs.push(Run { own, pixels, round, off, foreign });
    }
    // Of 2 runs beside each other the one whose pixels lie farther from their colour is the likelier rim. It is painted over first,
    // and the other is then judged by what it lies between.
    runs.sort_by(|one, other| other.off.total_cmp(&one.off));
    let mut now: Vec<Option<usize>> = (0..is.len()).map(of).collect();
    for Run { own, pixels, round, foreign, .. } in runs {
        let beside = round.into_iter().map(|at| now.get(at).copied().flatten()).filter(|of| *of != Some(own));
        let Some(sides) = sides(beside) else { continue };
        if !foreign && !*blends.entry((own, sides)).or_insert_with(|| blend(own, sides, colours, &known)) {
            continue;
        }
        let out = out.get_or_insert_with(|| rgba.to_vec());
        for at in pixels {
            let Some([r, g, b, a]) = out.get_mut(at * 4..).and_then(<[u8]>::first_chunk_mut) else { continue };
            let pixel = lab([*r, *g, *b]);
            let far = |side: &usize| known.get(*side).map_or(f64::INFINITY, |side| apart(pixel, *side));
            let nearer = sides.into_iter().flatten().min_by(|one, other| far(one).total_cmp(&far(other)));
            if let Some(Rgb { r: red, g: green, b: blue }) = nearer.and_then(|side| colours.get(side)) {
                [*r, *g, *b, *a] = [*red, *green, *blue, u8::MAX];
                if let Some(now) = now.get_mut(at) {
                    *now = nearer;
                }
            }
        }
    }
    Ok(out)
}

/// Of each pixel of `rgba` the nearest of the `known` colours, and whether it is of it.
pub(super) fn nearest(rgba: &[u8], known: &[Colour], meter: &mut Meter) -> Result<Vec<Is>, Exhausted> {
    let mut seen: BTreeMap<[u8; 3], Is> = BTreeMap::new();
    let mut is = Vec::new();
    for [r, g, b, a] in rgba.as_chunks::<4>().0 {
        let rgb = [*r, *g, *b];
        is.push(if *a < 128 {
            None
        } else if let Some(seen) = seen.get(&rgb) {
            *seen
        } else {
            meter.charge(units(known.len()))?;
            let pixel = lab(rgb);
            let far = known.iter().map(|known| apart(pixel, *known)).enumerate().min_by(|a, b| a.1.total_cmp(&b.1));
            let nearest = far.map(|(of, far)| (of, far <= OF));
            seen.insert(rgb, nearest);
            nearest
        });
    }
    Ok(is)
}

/// The places of a picture's pixels, in rows.
pub(super) struct Area {
    pub(super) width: usize,
    pub(super) height: usize,
}

impl Area {
    /// The pixels `steps` from `at`, those inside the picture.
    pub(super) fn near<'a>(&'a self, at: usize, steps: &'a [(isize, isize)]) -> impl Iterator<Item = usize> + 'a {
        let place = at.checked_rem(self.width).zip(at.checked_div(self.width));
        steps.iter().filter_map(move |(across, down)| {
            let (x, y) = place?;
            let (x, y) = (x.checked_add_signed(*across)?, y.checked_add_signed(*down)?);
            (x < self.width && y < self.height).then(|| y * self.width + x)
        })
    }
}

/// The run of `thin` pixels that `is` of one colour and joined to `start`, each taken out of `thin`, and the pixels round it
/// that aren't of that colour.
fn run(start: usize, area: &Area, thin: &mut [bool], is: impl Fn(usize) -> bool) -> (Vec<usize>, Vec<usize>) {
    let (mut run, mut round, mut open) = (Vec::new(), Vec::new(), vec![start]);
    while let Some(at) = open.pop() {
        let Some(thin) = thin.get_mut(at).filter(|thin| **thin) else { continue };
        *thin = false;
        run.push(at);
        let (own, others): (Vec<usize>, Vec<usize>) = area.near(at, &ROUND).partition(|other| is(*other));
        open.extend(own);
        round.extend(others);
    }
    round.sort_unstable();
    round.dedup();
    (run, round)
}

/// The 2 colours that most of the pixels `round` a run have, the commoner first, nothing for the transparent ones; or
/// nothing when the second has less than [`SIDE`] of them.
fn sides(round: impl Iterator<Item = Option<usize>>) -> Option<[Option<usize>; 2]> {
    let mut counts: BTreeMap<Option<usize>, usize> = BTreeMap::new();
    round.for_each(|of| *counts.entry(of).or_default() += 1);
    let all: usize = counts.values().sum();
    let mut order: Vec<(Option<usize>, usize)> = counts.into_iter().collect();
    order.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let [(one, _), (other, count), ..] = order.as_slice() else { return None };
    (number(*count) >= SIDE * number(all)).then_some([*one, *other])
}

/// Whether some blend of the 2 `sides` looks nearest to the colour `own`. A transparent side blends as white. Lightness and
/// colour each go part of the way, the colour up to [`SWING`] less far or further, as a JPEG file blends it.
fn blend(own: usize, sides: [Option<usize>; 2], colours: &[Rgb], known: &[Colour]) -> bool {
    let white = Rgb { r: u8::MAX, g: u8::MAX, b: u8::MAX };
    let [from, to] = sides.map(|side| {
        let Rgb { r, g, b } = side.and_then(|side| colours.get(side)).copied().unwrap_or(white);
        channels([r, g, b])
    });
    let looks = |way: f64, tint: f64| {
        let is = colour(rounded(mixed(from, to, way, tint.clamp(0.0, 1.0))));
        known.iter().map(|known| apart(is, *known)).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).map(|(at, _)| at)
    };
    let mut ways = (0..STEPS).map(|step| FROM + STEP * number(step));
    ways.any(|way| [way - SWING, way, way + SWING].into_iter().any(|tint| looks(way, tint) == Some(own)))
}

/// The colour whose lightness lies `way` from `from` to `to`, and its colour `tint` of the way.
fn mixed(from: Channels, to: Channels, way: f64, tint: f64) -> Channels {
    let step = less(to, from);
    let [light, _, _] = split(step);
    let [r, g, b] = step.map(|step| light * way + (step - light) * tint);
    let [red, green, blue] = from;
    [red + r, green + g, blue + b]
}

#[cfg(test)]
mod tests;
