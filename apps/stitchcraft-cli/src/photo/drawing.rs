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

/// The colours of a picture's flat pixels, by their steps, and how many opaque pixels were looked at.
#[derive(Debug, Default, PartialEq, Eq)]
struct Flat {
    seen: usize,
    counts: BTreeMap<[u8; 3], usize>,
}

/// Whether `picture` is a flat drawing.
pub fn is_drawing(picture: Pixels<'_>, meter: &mut Meter) -> Result<bool, Exhausted> {
    let Flat { seen, counts } = flat(picture, LOOKED_AT, meter)?;
    let flat: usize = counts.values().sum();
    if flat == 0 || number(flat) < FLAT * number(seen) {
        return Ok(false);
    }
    Ok(number(of_few(counts, meter)?) >= SHARE * number(flat))
}

/// The flat pixels among `most` of `picture`'s or fewer, every so many along both sides. Their neighbours are the
/// picture's own.
fn flat(picture: Pixels<'_>, most: usize, meter: &mut Meter) -> Result<Flat, Exhausted> {
    let Pixels { width, height, rgba } = picture;
    let pixel = |at: usize| rgba.get(at.checked_mul(4)?..)?.first_chunk::<4>();
    let looked_at = |apart: usize| width.div_ceil(apart).saturating_mul(height.div_ceil(apart));
    let apart = (1usize..).find(|apart| looked_at(*apart) <= most).unwrap_or(1);
    meter.charge(units(looked_at(apart)))?;
    let mut found = Flat::default();
    for row in (0..height).step_by(apart) {
        for column in (0..width).step_by(apart) {
            let at = row * width + column;
            let Some(&[r, g, b, _]) = pixel(at).filter(|pixel| opaque(pixel)) else { continue };
            found.seen += 1;
            let left = column.checked_sub(1).and(at.checked_sub(1));
            let right = (column + 1 < width).then_some(at + 1);
            let alike = |other: &[u8; 4]| opaque(other) && [r, g, b].iter().zip(other).all(|(one, other)| one.abs_diff(*other) <= NOISE);
            if [left, right, at.checked_sub(width), at.checked_add(width)].into_iter().all(|at| at.and_then(pixel).is_some_and(alike)) {
                *found.counts.entry([r / STEP, g / STEP, b / STEP]).or_default() += 1;
            }
        }
    }
    Ok(found)
}

/// Whether Image Trace keeps `pixel`.
pub fn opaque(pixel: &[u8; 4]) -> bool {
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

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    fn found(width: usize, height: usize, most: usize, at: impl Fn(usize, usize) -> [u8; 4]) -> (Flat, u64) {
        let rgba: Vec<u8> = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| at(x, y)).collect();
        let mut meter = Budget::DEFAULT.meter();
        let flat = flat(Pixels { width, height, rgba: &rgba }, most, &mut meter).unwrap();
        (flat, Budget::DEFAULT.max_work - meter.work_left())
    }

    #[test]
    fn req_cli_029_a_pixel_at_a_side_of_the_picture_is_not_flat_and_each_colour_is_counted_by_its_steps() {
        // Of 6 × 4 pixels of one colour, the 4 × 2 inside have 4 neighbours each.
        let plain = found(6, 4, 1_000, |_, _| [43, 90, 201, 255]);
        assert_eq!(plain, (Flat { seen: 24, counts: BTreeMap::from([([10, 22, 50], 8)]) }, 24));
        // 3 levels apart is noise, and 4 is another colour. A transparent pixel is none, nor flat beside.
        let noisy = |step: u8| found(5, 5, 1_000, move |x, _| [40 + step * u8::from(x == 2), 90, 200, 255]).0.counts.values().sum::<usize>();
        assert_eq!((noisy(3), noisy(4)), (9, 0));
        let clear = found(5, 5, 1_000, |x, y| [40, 90, 200, if (x, y) == (2, 2) { 127 } else { 128 }]).0;
        assert_eq!((clear.seen, clear.counts.values().sum::<usize>()), (24, 4));
        // Every other pixel along both sides, when that many are enough.
        let sparse = found(6, 6, 9, |_, _| [40, 90, 200, 255]);
        assert_eq!((sparse.0.seen, sparse.0.counts.values().sum::<usize>(), sparse.1), (9, 4, 9));
    }

    #[test]
    fn req_cli_029_a_quarter_of_the_pixels_flat_is_enough() {
        // 4 × 4 pixels of one colour: the 4 inside are flat, exactly a quarter. Of 4 × 3, 2 of 12.
        for (height, drawing) in [(4, true), (3, false)] {
            let rgba = [40, 90, 200, 255].repeat(4 * height);
            assert_eq!(is_drawing(Pixels { width: 4, height, rgba: &rgba }, &mut Budget::DEFAULT.meter()), Ok(drawing));
        }
    }
}
