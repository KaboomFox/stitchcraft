//! The colours a flat drawing is drawn in, for Image Trace to trace it in exactly those (M13.107).
//!
//! **Why.** A machine names 61 threads, most of them vivid. Traced in those, a logo's dark brown turns pink and its
//! navy near black. A logo has few colours, and a person threads the spool they choose, so it is traced in its own.
//!
//! **From flat pixels first** ([`flats`]). A pixel is flat when the 4 beside it are its colour, but for noise, as
//! [`super::drawing`] counts them. A soft edge's blends aren't flat, so they give no colour, and in a PNG file every
//! colour of the flat pixels is a drawn one, however close 2 of them lie. A JPEG file is noisy: beside each edge the
//! flat pixels drift off their colour. So in a picture whose flat pixels scatter ([`NOISY`]) a colour near another one
//! counts only where it lies further than a JPEG file's block, 8 pixels, from anything else ([`BLOCK`]).
//!
//! **Then what no blend explains** ([`thin`]). A thin line or a small letter in a colour of its own may have no flat
//! pixel. A pixel of a soft edge is a blend of 2 colours of the drawing, one of which lies beside it. The pixels that
//! are no such blend are asked which one colour, blended with what lies round each, explains most of them. A colour
//! too like one found already isn't taken ([`LIKE`]).
//!
//! **A thin line whose colour is itself a blend** of what lies round it and another colour of the drawing isn't found:
//! its pixels can't be told from that colour's soft edge.
//!
//! Every loop over pixels charges the meter, and ties go to the first, so that a drawing gets the same colours on
//! every platform.

use std::collections::BTreeMap;

use stitchcraft_core::{Exhausted, Meter};
use stitchcraft_plan::Rgb;

use super::drawing::NOISE;
use super::{Pixels, apart, colour, number, units};

/// The most colours a drawing is traced in when `--colours` doesn't say: with its background out it then sews in at
/// most 9 thread changes, if no thread comes back.
pub const MOST: usize = 10;
/// The most pixels looked at. A larger drawing is averaged down by a whole number first.
const PIXELS: usize = 1_500_000;
/// The share of the flat pixels off their colour by 2 levels or more, above which a picture is noisy.
const NOISY: f64 = 0.002;
/// How many levels of a channel apart 2 colours may be and still be told from each other by what lies between them.
const NEAR: u8 = 10;
/// How many levels apart a noisy picture's drift stays: a colour as near another must lie deep.
const DRIFT: u8 = 17;
/// How far from anything else a noisy picture's colour must reach, in pixels, when it is near another: past a JPEG
/// file's block.
const BLOCK: u8 = 8;
/// The fewest pixels in one piece that make a colour of a noisy picture.
const PIECE: usize = 12;
/// The fewest flat pixels that make a colour.
const LEAST: usize = 4;
/// The most colours of the flat pixels looked at, the drift of a noisy picture among them.
const MODES: usize = 400;
/// How far from a pixel a colour may lie to be beside it, in pixels.
const BESIDE: usize = 4;
/// How far off a blend a pixel may lie, in levels: in a clean picture and in a noisy one.
const OFF: [f64; 2] = [14.0, 22.0];
/// How far past the lighter and the darker of 2 colours beside it a pixel may lie, as a share of the step between
/// them: a sharpened or a JPEG file's edge swings that far.
const SWING: f64 = 0.25;
/// The same in a noisy picture for a colour that doesn't lie beside it.
const SWING_FAR: f64 = 0.15;
/// The least of the opaque pixels a thin line's colour must explain: in a clean picture and in a noisy one.
const SHARE: [f64; 2] = [0.0002, 0.0005];
/// The fewest pixels a thin line's colour must explain.
const FEWEST: f64 = 12.0;
/// How far a thin line's colour must lie from every other: it is known only so well.
pub const LIKE: f64 = 15.0;
/// How many times a thin line's colour is looked for.
const THIN: usize = 9;
/// The most colours tried for one thin line's.
const TRIED: usize = 400;
/// Of the pixels a colour explains, those from this share up lie nearest it, and give it.
const CORE: f64 = 0.8;

/// A colour as its red, green and blue, to compute with.
type Channels = [f64; 3];

/// A colour found in a drawing, and how many of its pixels are of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    /// The colour.
    pub rgb: Rgb,
    /// How many pixels have it: its flat pixels, or what a thin line covers.
    pub pixels: f64,
}

/// A picture small enough to look at: each pixel's colour, nothing for a transparent one, in rows of `width`.
struct Small {
    width: usize,
    height: usize,
    rgb: Vec<Option<[u8; 3]>>,
}

/// The colours of `picture`, a flat drawing: those of its flat pixels, the commonest first, then its thin lines'.
/// Nothing for one without a flat pixel.
pub fn own(picture: Pixels<'_>, meter: &mut Meter) -> Result<Vec<Found>, Exhausted> {
    let small = Small::of(picture, PIXELS, meter)?;
    let flat = small.flat(meter)?;
    let (mut found, noisy) = flats(&small, &flat, meter)?;
    if !found.is_empty() {
        let lines = thin(&small, &flat, &found, noisy, meter)?;
        found.extend(lines);
    }
    Ok(found)
}

/// At most `most` of `found`: while there are more, the one that costs least joins the one nearest it. It costs its
/// pixels times how far they then lie from their colour. One of `kept` never joins another.
pub fn fewer(mut found: Vec<Found>, most: usize, kept: &[Rgb]) -> Vec<Found> {
    while found.len() > most {
        let joins = found.iter().enumerate().filter(|(_, one)| !kept.contains(&one.rgb)).filter_map(|(at, one)| {
            let others = found.iter().enumerate().filter(|(other, _)| *other != at);
            let (to, far) = others.map(|(to, other)| (to, apart(colour(one.rgb), colour(other.rgb)))).min_by(|a, b| a.1.total_cmp(&b.1))?;
            Some((at, to, far * one.pixels))
        });
        let Some((at, to, _)) = joins.min_by(|a, b| a.2.total_cmp(&b.2)) else { return found };
        let pixels = found.get(at).map_or(0.0, |one| one.pixels);
        if let Some(to) = found.get_mut(to) {
            to.pixels += pixels;
        }
        found.remove(at);
    }
    found
}

impl Small {
    /// `picture` in `most` pixels or fewer: each the mean of a square of its opaque ones, when at least half are.
    fn of(picture: Pixels<'_>, most: usize, meter: &mut Meter) -> Result<Small, Exhausted> {
        let Pixels { width, height, rgba } = picture;
        let size = |by: usize| (width.div_ceil(by), height.div_ceil(by));
        let by = (1usize..).find(|by| size(*by).0.saturating_mul(size(*by).1) <= most).unwrap_or(1);
        meter.charge(units(width.saturating_mul(height) / 4))?;
        let (across, down) = size(by);
        let mut sums = vec![[0u32; 5]; across.saturating_mul(down)];
        for (at, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
            let (Some(x), Some(y)) = (at.checked_rem(width), at.checked_div(width)) else { break };
            let Some([r, g, b, opaque, all]) = sums.get_mut(y / by * across + x / by) else { continue };
            *all += 1;
            if let [red, green, blue, 128..] = *pixel {
                *opaque += 1;
                *r += u32::from(red);
                *g += u32::from(green);
                *b += u32::from(blue);
            }
        }
        let mean = |[r, g, b, opaque, all]: [u32; 5]| {
            let of = |sum: u32| u8::try_from((sum + opaque / 2).checked_div(opaque)?).ok();
            if opaque * 2 < all { None } else { Some([of(r)?, of(g)?, of(b)?]) }
        };
        Ok(Small { width: across, height: down, rgb: sums.into_iter().map(mean).collect() })
    }

    /// The colour at `at`; nothing for a transparent pixel or outside.
    fn at(&self, at: usize) -> Option<[u8; 3]> {
        self.rgb.get(at).copied().flatten()
    }

    /// The pixels left, right, above and below `at`; nothing beside a side of the picture.
    fn beside(&self, at: usize) -> Option<[usize; 4]> {
        let (x, y) = (at.checked_rem(self.width)?, at.checked_div(self.width)?);
        let inside = x > 0 && x + 1 < self.width && y > 0 && y + 1 < self.height;
        inside.then(|| [at - 1, at + 1, at - self.width, at + self.width])
    }

    /// Whether each pixel is flat.
    fn flat(&self, meter: &mut Meter) -> Result<Vec<bool>, Exhausted> {
        meter.charge(units(self.rgb.len()))?;
        let flat = |at: usize| {
            let one = self.at(at)?;
            Some(self.beside(at)?.into_iter().all(|other| self.at(other).is_some_and(|other| step(one, other) <= NOISE)))
        };
        Ok((0..self.rgb.len()).map(|at| flat(at).unwrap_or(false)).collect())
    }
}

/// How many levels apart 2 colours are in the channel they differ most in.
fn step(one: [u8; 3], other: [u8; 3]) -> u8 {
    one.iter().zip(&other).map(|(one, other)| one.abs_diff(*other)).max().unwrap_or(0)
}

/// `rgb` to compute with.
fn channels(rgb: [u8; 3]) -> Channels {
    rgb.map(f64::from)
}

/// `channels` as a colour, each rounded.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Each is held in 0 to 255.
fn rounded(channels: Channels) -> Rgb {
    let [r, g, b] = channels.map(|level| level.round().clamp(0.0, 255.0) as u8);
    Rgb { r, g, b }
}

/// A colour many flat pixels have, with those near it that no other claimed.
struct Mode {
    at: [u8; 3],
    pixels: usize,
    sum: Channels,
}

/// The colours of the `flat` pixels of `small`, the commonest first, and whether the picture is noisy.
fn flats(small: &Small, flat: &[bool], meter: &mut Meter) -> Result<(Vec<Found>, bool), Exhausted> {
    let mut counts: BTreeMap<[u8; 3], usize> = BTreeMap::new();
    for rgb in small.rgb.iter().zip(flat).filter_map(|(rgb, flat)| rgb.filter(|_| *flat)) {
        *counts.entry(rgb).or_default() += 1;
    }
    let all: usize = counts.values().sum();
    let (modes, of) = modes(&counts, meter)?;
    let label = |at: usize| small.at(at).filter(|_| flat.get(at).copied().unwrap_or(false)).and_then(|rgb| of.get(&rgb).copied());
    let off: usize = counts.iter().filter(|(rgb, _)| !modes.iter().any(|mode| step(mode.at, **rgb) <= 1)).map(|(_, count)| *count).sum();
    let noisy = number(off) > NOISY * number(all);
    let mut kept: Vec<(usize, &Mode)> = Vec::new();
    if noisy {
        let (pieces, depths) = shapes(small, &label, modes.len(), meter)?;
        for (index, mode) in modes.iter().enumerate() {
            let near = kept.iter().any(|(_, other)| step(other.at, mode.at) <= DRIFT);
            let deep = depths.get(index).is_some_and(|depth| *depth > BLOCK);
            if (deep || !near) && pieces.get(index).is_some_and(|piece| *piece >= PIECE) {
                kept.push((index, mode));
            }
        }
    } else {
        kept = modes.iter().enumerate().collect();
    }
    let found = kept.into_iter().map(|(_, mode)| {
        let [r, g, b] = mode.at;
        let rgb = if noisy { rounded(mode.sum.map(|sum| sum / number(mode.pixels))) } else { Rgb { r, g, b } };
        Found { rgb, pixels: number(mode.pixels) }
    });
    Ok((found.collect(), noisy))
}

/// The commonest colours of `counts`, and which of them each colour is of. A colour is taken with those within
/// [`NOISE`] of it. Within [`NEAR`] of one taken before it is that one's, unless the colours between them are rarer.
fn modes(counts: &BTreeMap<[u8; 3], usize>, meter: &mut Meter) -> Result<(Vec<Mode>, BTreeMap<[u8; 3], usize>), Exhausted> {
    // A colour with those 1 level beside it: a JPEG file spreads one over a few.
    let round = |[r, g, b]: [u8; 3]| -> usize {
        let beside = |level: u8| level.saturating_sub(1)..=level.saturating_add(1);
        beside(r).map(|r| beside(g).map(|g| counts.range([r, g, b.saturating_sub(1)]..=[r, g, b.saturating_add(1)]).map(|(_, count)| *count).sum::<usize>()).sum::<usize>()).sum()
    };
    meter.charge(units(counts.len()).saturating_mul(27))?;
    let mut order: Vec<(usize, [u8; 3])> = counts.keys().map(|rgb| (round(*rgb), *rgb)).collect();
    order.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut modes: Vec<Mode> = Vec::new();
    let mut of: BTreeMap<[u8; 3], usize> = BTreeMap::new();
    let mut tried = 0;
    for (here, at) in order {
        if of.contains_key(&at) || tried >= MODES {
            continue;
        }
        tried += 1;
        meter.charge(units(counts.len()))?;
        let low = at.map(|level| level.saturating_sub(NOISE));
        let high = at.map(|level| level.saturating_add(NOISE));
        let mine: Vec<([u8; 3], usize)> =
            counts.range(low..=high).filter(|(rgb, _)| step(**rgb, at) <= NOISE && !of.contains_key(*rgb)).map(|(rgb, count)| (*rgb, *count)).collect();
        let pixels: usize = mine.iter().map(|(_, count)| *count).sum();
        if pixels < LEAST {
            continue;
        }
        let nearest = modes.iter().enumerate().map(|(index, mode)| (step(mode.at, at), index)).min();
        let joins = nearest.filter(|(far, _)| *far <= NEAR).and_then(|(far, index)| {
            let to = modes.get(index)?.at;
            let between = (1..far).map(|part| round(part_way(at, to, f64::from(part) / f64::from(far)))).min().unwrap_or(0);
            (far <= NOISE || here <= 2 * between).then_some(index)
        });
        let index = joins.unwrap_or(modes.len());
        if joins.is_none() {
            modes.push(Mode { at, pixels: 0, sum: [0.0; 3] });
        }
        for (rgb, count) in mine {
            of.insert(rgb, index);
            // A colour that drifted off its mode counts as its, and doesn't move it.
            if let Some(mode) = modes.get_mut(index).filter(|mode| step(mode.at, rgb) <= NOISE) {
                mode.pixels += count;
                mode.sum.iter_mut().zip(rgb).for_each(|(sum, level)| *sum += f64::from(level) * number(count));
            }
        }
    }
    Ok((modes, of))
}

/// The colour `share` of the way from `from` to `to`.
fn part_way(from: [u8; 3], to: [u8; 3], share: f64) -> [u8; 3] {
    let mut way = from;
    way.iter_mut().zip(to).for_each(|(level, to)| {
        let Rgb { r, .. } = rounded([f64::from(*level) + (f64::from(to) - f64::from(*level)) * share; 3]);
        *level = r;
    });
    way
}

/// Of each of `count` labels, how many pixels its largest piece has, and how deep it lies: how many pixels its deepest
/// pixel is from the nearest that is another's, up or down, across or aslant.
fn shapes(small: &Small, label: &impl Fn(usize) -> Option<usize>, count: usize, meter: &mut Meter) -> Result<(Vec<usize>, Vec<u8>), Exhausted> {
    let size = small.rgb.len();
    meter.charge(units(size).saturating_mul(4))?;
    let labels: Vec<Option<usize>> = (0..size).map(label).collect();
    let of = |at: usize| labels.get(at).copied().flatten();
    let (mut pieces, mut depths) = (vec![0usize; count], vec![0u8; count]);
    let mut seen = vec![false; size];
    let mut open: Vec<usize> = Vec::new();
    for start in 0..size {
        let Some(index) = of(start).filter(|_| !seen.get(start).copied().unwrap_or(true)) else { continue };
        let mut piece = 0;
        open.push(start);
        while let Some(at) = open.pop() {
            let Some(seen) = seen.get_mut(at).filter(|seen| !**seen) else { continue };
            *seen = true;
            piece += 1;
            open.extend(small.beside(at).into_iter().flatten().filter(|other| of(*other) == Some(index)));
        }
        if let Some(largest) = pieces.get_mut(index) {
            *largest = piece.max(*largest);
        }
    }
    // Deep by chessboard steps: once down the rows and once up them.
    let width = small.width;
    let mut deep = vec![0u8; size];
    let least = |deep: &[u8], at: usize, others: [Option<usize>; 4]| {
        let same = |other: usize| if of(other) == of(at) { deep.get(other).copied().unwrap_or(0) } else { 0 };
        others.into_iter().map(|other| other.map_or(0, same)).min().unwrap_or(0).saturating_add(1)
    };
    let inside = |at: usize| small.beside(at).is_some() && of(at).is_some();
    for at in (0..size).filter(|at| inside(*at)) {
        let depth = least(&deep, at, [at.checked_sub(1), at.checked_sub(width + 1), at.checked_sub(width), at.checked_sub(width - 1)]);
        if let Some(deep) = deep.get_mut(at) {
            *deep = depth;
        }
    }
    for at in (0..size).rev().filter(|at| inside(*at)) {
        let depth = least(&deep, at, [Some(at + 1), Some(at + width + 1), Some(at + width), Some(at + width - 1)]);
        if let Some(deep) = deep.get_mut(at) {
            *deep = depth.min(*deep);
        }
        let depth = deep.get(at).copied().unwrap_or(0);
        if let Some(deepest) = of(at).and_then(|index| depths.get_mut(index)) {
            *deepest = depth.max(*deepest);
        }
    }
    Ok((pieces, depths))
}

/// Lightness and the 2 steps from grey of `rgb`, as a JPEG file keeps them: it blends an edge's lightness finer than
/// its colour, so each is looked at by itself.
fn split([r, g, b]: Channels) -> Channels {
    let light = 0.299 * r + 0.587 * g + 0.114 * b;
    [light, (b - light) / 1.772, (r - light) / 1.402]
}

/// A colour known, as its channels and split.
#[derive(Clone, Copy)]
struct Known {
    rgb: Channels,
    split: Channels,
}

impl Known {
    fn of(rgb: Channels) -> Known {
        Known { rgb, split: split(rgb) }
    }
}

/// A pixel that isn't flat and has no transparent one near it.
struct Edge {
    is: Known,
    /// The known colours beside it, a bit each: every one when none is.
    beside: u32,
    /// Whether it asks for a colour: no blend explains it yet, and no 3 colours meet there.
    asks: bool,
}

/// What an asking pixel lies on, and how it differs from that.
struct Ask {
    edge: usize,
    ground: Channels,
    from: Channels,
    far: f64,
}

/// `x` less `y`.
fn less(x: Channels, y: Channels) -> Channels {
    let [[a, b, c], [d, e, f]] = [x, y];
    [a - d, b - e, c - f]
}

/// The product of `x` and `y`.
fn dot(x: Channels, y: Channels) -> f64 {
    x.iter().zip(y).map(|(x, y)| x * y).sum()
}

/// The colours that only thin lines and small letters of `small` have, given those of its flat pixels.
fn thin(small: &Small, flat: &[bool], found: &[Found], noisy: bool, meter: &mut Meter) -> Result<Vec<Found>, Exhausted> {
    let mut known: Vec<Known> = found.iter().take(MOST_KNOWN).map(|one| Known::of(channels([one.rgb.r, one.rgb.g, one.rgb.b]))).collect();
    let mut edges = edges(small, flat, &known, meter)?;
    let pick = |[clean, rough]: [f64; 2]| if noisy { rough } else { clean };
    let (off, far) = (pick(OFF), pick([0.0, SWING_FAR]));
    let opaque = small.rgb.iter().flatten().count();
    let least = FEWEST.max(pick(SHARE) * number(opaque));
    let (flats, mut lines) = (known.len(), Vec::new());
    for _ in 0..THIN {
        let lined = known.iter().enumerate().skip(flats).map(|(bit, _)| 1u32 << bit).sum::<u32>();
        let asking = edges.iter().filter(|edge| edge.asks).count();
        meter.charge(units(asking).saturating_mul(units(known.len() * known.len())))?;
        for edge in edges.iter_mut().filter(|edge| edge.asks) {
            edge.asks = rest(edge.is.split, edge.beside | lined, &known, far) > off;
        }
        let asks = asks(&edges, known.get(..flats).unwrap_or_default());
        if number(asks.len()) < least || known.len() >= MOST_KNOWN {
            break;
        }
        let Some((rgb, covered, explained)) = best(&edges, &asks, off, meter)? else { break };
        if covered < least {
            break;
        }
        let new = colour(rounded(rgb));
        if known.iter().all(|other| apart(colour(rounded(other.rgb)), new) >= LIKE) {
            known.push(Known::of(rgb));
            lines.push(Found { rgb: rounded(rgb), pixels: covered });
        } else {
            // Too like a known colour to be another: what it would explain asks no more.
            for edge in explained {
                if let Some(edge) = edges.get_mut(edge) {
                    edge.asks = false;
                }
            }
        }
    }
    Ok(lines)
}

/// The most colours known at once: one bit each.
const MOST_KNOWN: usize = 32;

/// The pixels of `small` that aren't `flat`, but for those near a transparent one or on a side of the picture, each with
/// the `known` colours that a flat pixel within [`BESIDE`] of it has.
fn edges(small: &Small, flat: &[bool], known: &[Known], meter: &mut Meter) -> Result<Vec<Edge>, Exhausted> {
    let size = small.rgb.len();
    meter.charge(units(size).saturating_mul(units(8 + known.len())))?;
    let nearest = |rgb: [u8; 3]| {
        let far = |known: &Known| known.rgb.iter().zip(rgb).map(|(known, level)| (known - f64::from(level)).abs()).fold(0.0, f64::max);
        known.iter().enumerate().min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map_or(0, |(bit, _)| 1u32 << bit)
    };
    let mut bits: Vec<u32> = Vec::with_capacity(size);
    let mut last = ([0u8; 3], nearest([0; 3]));
    for (rgb, flat) in small.rgb.iter().zip(flat) {
        bits.push(match rgb {
            Some(rgb) if *flat => {
                if last.0 != *rgb {
                    last = (*rgb, nearest(*rgb));
                }
                last.1
            }
            _ => 0,
        });
    }
    let bits = spread(&bits, small.width, BESIDE);
    let clear: Vec<u32> = small.rgb.iter().map(|rgb| u32::from(rgb.is_none())).collect();
    let clear = spread(&clear, small.width, BESIDE / 2);
    let every = (0..known.len()).map(|bit| 1u32 << bit).sum::<u32>();
    let edge = |at: usize| {
        let rgb = small.at(at).filter(|_| !flat.get(at).copied().unwrap_or(true) && clear.get(at) == Some(&0))?;
        small.beside(at)?;
        let beside = bits.get(at).copied()?;
        let asks = beside.count_ones() < 3;
        Some(Edge { is: Known::of(channels(rgb)), beside: if beside == 0 { every } else { beside }, asks })
    };
    Ok((0..size).filter_map(edge).collect())
}

/// The bits of each of `bits`, in rows of `width`, with those of every other within `reach` of it, across and down.
fn spread(bits: &[u32], width: usize, reach: usize) -> Vec<u32> {
    let row = |at: usize| at.checked_div(width);
    let across: Vec<u32> = (0..bits.len())
        .map(|at| (at.saturating_sub(reach)..=at + reach).filter(|other| row(*other) == row(at)).filter_map(|other| bits.get(other)).fold(0, |all, bits| all | bits))
        .collect();
    let down = |at: usize| {
        let rows = (0..=2 * reach).filter_map(|step| (at + step * width).checked_sub(reach * width));
        rows.filter_map(|other| across.get(other)).fold(0, |all, bits| all | bits)
    };
    (0..bits.len()).map(down).collect()
}

/// How far the split colour `is` lies from the nearest blend of 2 `known` colours, one of them among the bits `beside`.
/// Lightness and colour each lie between the two's, or past them by [`SWING`] of the step when both are among the bits
/// and by `far` when one isn't.
fn rest(is: Channels, beside: u32, known: &[Known], far: f64) -> f64 {
    let [light, blue, red] = is;
    let mut least = f64::INFINITY;
    for (_, one) in known.iter().enumerate().filter(|(bit, _)| beside >> bit & 1 == 1) {
        let [from, from_blue, from_red] = one.split;
        for (bit, other) in known.iter().enumerate() {
            let past = if beside >> bit & 1 == 1 { SWING } else { far };
            let [to, to_blue, to_red] = other.split;
            let swing = (from - to).abs() * past;
            let off = (from.min(to) - swing - light).max(light - from.max(to) - swing).max(0.0);
            let (along, across) = (to_blue - from_blue, to_red - from_red);
            let (x, y) = (blue - from_blue, red - from_red);
            let long = along * along + across * across;
            let share = if long > 0.0 { ((x * along + y * across) / long).clamp(-past, 1.0 + past) } else { 0.0 };
            let (x, y) = (x - share * along, y - share * across);
            // A step in colour counts as in the 3 channels, where it is about 1.4 times as long.
            least = least.min((off * off + 2.0 * (x * x + y * y)).sqrt());
        }
    }
    least
}

/// The asking pixels among `edges`, each on the nearest of the colours of the flat pixels beside it, the one furthest from
/// that first.
fn asks(edges: &[Edge], flats: &[Known]) -> Vec<Ask> {
    let ask = |(edge, pixel): (usize, &Edge)| {
        let beside = flats.iter().enumerate().filter(|(bit, _)| pixel.beside >> bit & 1 == 1);
        let far = |known: &Known| dot(less(pixel.is.rgb, known.rgb), less(pixel.is.rgb, known.rgb));
        let ground = beside.map(|(_, known)| known).min_by(|a, b| far(a).total_cmp(&far(b)))?.rgb;
        let from = less(pixel.is.rgb, ground);
        Some(Ask { edge, ground, from, far: dot(from, from).sqrt() })
    };
    let mut asks: Vec<Ask> = edges.iter().enumerate().filter(|(_, edge)| edge.asks).filter_map(ask).collect();
    asks.sort_by(|a, b| b.far.total_cmp(&a.far));
    asks
}

/// The colour that explains most of `asks` as blends of it and what each lies on, how many whole pixels of it they make,
/// and which of `edges` they are.
fn best(edges: &[Edge], asks: &[Ask], off: f64, meter: &mut Meter) -> Result<Option<(Channels, f64, Vec<usize>)>, Exhausted> {
    // One pixel of each cell of colours is tried, the furthest from its ground.
    let tried = |wide: u8| {
        let mut cells: BTreeMap<[u8; 3], Channels> = BTreeMap::new();
        for rgb in asks.iter().filter_map(|ask| edges.get(ask.edge)).map(|edge| edge.is.rgb) {
            let Rgb { r, g, b } = rounded(rgb);
            cells.entry([r / wide, g / wide, b / wide]).or_insert(rgb);
        }
        cells
    };
    let fine = tried(12);
    let cells = if fine.len() > TRIED { tried(24) } else { fine };
    // How far each pixel is on the way from what it lies on to `rgb`; nothing when it isn't on the way.
    let share = |ask: &Ask, rgb: Channels| {
        let way = less(rgb, ask.ground);
        let long = dot(way, way).max(1.0);
        let share = dot(ask.from, way) / long;
        let held = share.clamp(0.0, 1.0);
        let rest = less(ask.from, way.map(|step| step * held));
        (dot(rest, rest) <= off * off).then_some(share)
    };
    let mut most: Option<(f64, Channels)> = None;
    for rgb in cells.into_values() {
        meter.charge(units(asks.len()))?;
        let covered: f64 = asks.iter().filter_map(|ask| share(ask, rgb)).map(|share| share.clamp(0.0, 1.0)).sum();
        if most.is_none_or(|(most, _)| covered > most) {
            most = Some((covered, rgb));
        }
    }
    let Some((covered, rgb)) = most else { return Ok(None) };
    let mut on: Vec<(f64, usize)> = asks.iter().filter_map(|ask| Some((share(ask, rgb)?, ask.edge))).collect();
    on.sort_by(|a, b| b.0.total_cmp(&a.0));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A share of a count of pixels.
    let core = (number(on.len()) * (1.0 - CORE)).ceil() as usize;
    let middle = |channel: usize| {
        let mut levels: Vec<f64> = on.iter().take(core).filter_map(|(_, edge)| edges.get(*edge)?.is.rgb.get(channel).copied()).collect();
        levels.sort_by(f64::total_cmp);
        levels.get(levels.len() / 2).copied().unwrap_or(0.0)
    };
    Ok(Some(([middle(0), middle(1), middle(2)], covered, on.into_iter().map(|(_, edge)| edge).collect())))
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    const WHITE: [u8; 3] = [255; 3];
    const BROWN: [u8; 3] = [59, 34, 24];
    const TEAL: [u8; 3] = [20, 79, 75];

    /// The colours found in a picture 120 pixels square, each pixel the mean of 4 × 4 places that `at` colours, so that
    /// its edges are soft.
    fn found(at: impl Fn(f64, f64) -> [u8; 3]) -> Vec<[u8; 3]> {
        let mean = |x: usize, y: usize| {
            let places = (0..16).map(|place| channels(at(number(x) + number(place % 4) / 4.0, number(y) + number(place / 4) / 4.0)));
            let sum = places.fold([0.0; 3], |sum: Channels, place| [sum[0] + place[0], sum[1] + place[1], sum[2] + place[2]]);
            let Rgb { r, g, b } = rounded(sum.map(|sum| sum / 16.0));
            [r, g, b, 255]
        };
        let rgba: Vec<u8> = (0..120 * 120).flat_map(|at| mean(at % 120, at / 120)).collect();
        let picture = Pixels { width: 120, height: 120, rgba: &rgba };
        own(picture, &mut Budget::DEFAULT.meter()).unwrap().into_iter().map(|one| [one.rgb.r, one.rgb.g, one.rgb.b]).collect()
    }

    #[test]
    fn a_drawing_has_its_colours_and_no_blend_of_its_soft_edges() {
        let disc = |x: f64, y: f64, radius: f64| (x - 60.0).hypot(y - 60.0) < radius;
        assert_eq!(found(|x, y| if disc(x, y, 20.0) { TEAL } else if disc(x, y, 48.0) { BROWN } else { WHITE }), [WHITE, BROWN, TEAL]);
    }

    #[test]
    fn two_close_colours_stay_2() {
        let close = [66, 40, 30];
        assert_eq!(found(|x, y| if y < 40.0 { WHITE } else if x < 50.0 { close } else { BROWN }), [BROWN, WHITE, close]);
    }

    #[test]
    fn a_thin_line_has_its_colour_and_one_in_a_known_colour_adds_none() {
        // 1.6 pixels wide, sloping, so that no pixel of it is flat.
        let line = |x: f64, y: f64, from: f64| (y - from - 0.3 * x).abs() < 0.8;
        let two = found(|x, y| if line(x, y, 20.0) { [190, 40, 60] } else if line(x, y, 40.0) || y > 100.0 { TEAL } else { WHITE });
        let [white, teal, red] = two.as_slice() else { panic!("{two:?}") };
        assert_eq!((*white, *teal), (WHITE, TEAL));
        assert!(step(*red, [190, 40, 60]) < 30, "{red:?}");
    }

    #[test]
    fn fewer_colours_join_the_nearest_and_a_kept_one_stays() {
        let one = |[r, g, b]: [u8; 3], pixels: f64| Found { rgb: Rgb { r, g, b }, pixels };
        let all = vec![one(WHITE, 900.0), one(BROWN, 400.0), one([66, 40, 30], 50.0), one(TEAL, 60.0)];
        let left = |found: Vec<Found>| found.into_iter().map(|one| (one.rgb.r, one.pixels)).collect::<Vec<_>>();
        assert_eq!(left(fewer(all.clone(), 3, &[])), [(255, 900.0), (59, 450.0), (20, 60.0)]);
        assert_eq!(left(fewer(all, 3, &[Rgb { r: 66, g: 40, b: 30 }, Rgb { r: 59, g: 34, b: 24 }])), [(255, 900.0), (59, 460.0), (66, 50.0)]);
    }
}
