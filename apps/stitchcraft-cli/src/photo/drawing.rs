//! Whether a picture is a flat drawing, such as a logo, whose few colours are its own already.
//!
//! **The test.** A pixel is flat when the 4 beside it are its colour, but for the noise of a JPEG file ([`NOISE`]).
//! A picture is a flat drawing when enough of its pixels are flat ([`FLAT`]) and nearly all of those are of a few
//! colours ([`FEW`], [`SHARE`]). A soft edge's blends aren't flat, so they count for nothing, however the drawing
//! was smoothed. A photo's sky may be smooth, but its colour drifts through more than a few.
//!
//! **The bounds** lie between what was measured on 300 pictures of 30 drawings, in 3 sizes, with soft edges and as
//! JPEG files, and on 250 photos (`docs/src/design/image-to-embroidery.md` › A photo in its own colours).

use std::collections::BTreeMap;

use stitchcraft_core::{Exhausted, Meter};

use super::{Pixels, number, units};

/// How many levels of a channel a flat pixel's neighbours may lie from it.
pub const NOISE: u8 = 3;
/// The least share of a drawing's opaque pixels that are flat.
pub const FLAT: f64 = 0.25;
/// How many colours a drawing's flat pixels are of.
pub const FEW: usize = 8;
/// The least share of a drawing's flat pixels that are of those colours.
pub const SHARE: f64 = 0.9875;
/// How many levels of a channel wide the steps are that colours are counted in. A colour is its step and the
/// steps beside it.
const STEP: u8 = 4;
/// How many pixels are looked at, at the most, evenly over the picture.
const LOOKED_AT: usize = 1_000_000;

/// Whether `picture` is a flat drawing.
pub fn is_drawing(picture: Pixels<'_>, meter: &mut Meter) -> Result<bool, Exhausted> {
    let Pixels { width, height, rgba } = picture;
    let pixel = |at: usize| rgba.get(at.checked_mul(4)?..)?.first_chunk::<4>();
    // Every so many pixels along both sides, whose neighbours are the picture's own.
    let apart = (1usize..).find(|apart| width.div_ceil(*apart).saturating_mul(height.div_ceil(*apart)) <= LOOKED_AT).unwrap_or(1);
    let (mut seen, mut flat) = (0usize, 0usize);
    let mut counts: BTreeMap<[u8; 3], usize> = BTreeMap::new();
    for y in (0..height).step_by(apart) {
        meter.charge(units(width / apart))?;
        for x in (0..width).step_by(apart) {
            let at = y * width + x;
            let Some(&[r, g, b, _]) = pixel(at).filter(|pixel| opaque(pixel)) else { continue };
            seen += 1;
            let beside = [
                x.checked_sub(1).map(|_| at.wrapping_sub(1)),
                (x + 1 < width).then_some(at + 1),
                at.checked_sub(width),
                (y + 1 < height).then_some(at + width),
            ];
            let alike = |other: &[u8; 4]| opaque(other) && [r, g, b].iter().zip(other).all(|(one, other)| one.abs_diff(*other) <= NOISE);
            if beside.into_iter().all(|at| at.and_then(pixel).is_some_and(alike)) {
                flat += 1;
                *counts.entry([r / STEP, g / STEP, b / STEP]).or_default() += 1;
            }
        }
    }
    if flat == 0 || number(flat) < FLAT * number(seen) {
        return Ok(false);
    }
    Ok(number(of_few(counts, meter)?) >= SHARE * number(flat))
}

/// Whether Image Trace keeps `pixel`.
fn opaque(pixel: &[u8; 4]) -> bool {
    pixel.last().is_some_and(|alpha| *alpha >= 128)
}

/// How many of the pixels `counts` counts by their colours' steps are of [`FEW`] colours: the step with the most
/// pixels left and those beside it, one colour after another.
fn of_few(mut counts: BTreeMap<[u8; 3], usize>, meter: &mut Meter) -> Result<usize, Exhausted> {
    let mut held = 0;
    for _ in 0..FEW {
        meter.charge(units(counts.len()))?;
        let Some(&most) = counts.iter().rev().max_by_key(|(_, count)| **count).map(|(step, _)| step) else { break };
        counts.retain(|step, count| {
            let of = step.iter().zip(&most).all(|(one, other)| one.abs_diff(*other) <= 1);
            held += if of { *count } else { 0 };
            !of
        });
    }
    Ok(held)
}
