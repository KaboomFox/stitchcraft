//! Grain taken off a picture, to see whether a flat drawing lies under it
//! (`docs/src/design/image-to-embroidery.md` › Grain in a drawing).
//!
//! **Why.** A program that makes pictures, a scan or a film leaves grain: each pixel lies a few levels off its colour, by
//! chance. No pixel of such a drawing is flat ([`super::drawing`]), so it was taken for a photo, and sewed in blends of its own
//! grain.
//!
//! **How much** ([`level`]). The spread of the levels is measured round every pixel. In the calmest quarter of the places it is the grain
//! alone, since a drawing is flat over more than that.
//!
//! **The mean of what differs by grain alone** ([`cleaned`]). Each pixel becomes the mean of those round it that lie within a few times the
//! grain of it. A pixel across an edge lies farther off and counts for nothing, so edges stay sharp. It is done 3 times, each time
//! with steps twice as wide: grain is often blotches a few pixels wide, and a mean over one blotch is that blotch.
//!
//! **Large pictures** ([`part`]). A photo from a telephone has up to 50 million pixels, and nearly none hides a drawing. So of a picture of
//! more than a million, tiles are looked at first, and the whole is cleaned only when they look like a drawing.

use stitchcraft_core::{Exhausted, Meter};

use super::drawing::{apart, opaque};
use super::{Pixels, number, units};

/// The least grain that is taken off, in levels of 255: with less a drawing's pixels are flat as they are.
const LEAST: f64 = 0.8;
/// How many pixels are looked at first, at the most.
const LOOKED_AT: usize = 1_000_000;
/// How many pixels wide and high the tiles are that those are taken in.
const TILE: usize = 128;
/// How far round a pixel its spread is measured, in pixels.
const ROUND: usize = 5;
/// The share of the places, the calmest, whose spread is no more than the grain.
const CALM: f64 = 0.25;
/// The steps between the pixels a mean is of, and how many times the grain they may lie off, one pass after another.
const PASSES: [(usize, f64); 3] = [(1, 3.0), (2, 3.0), (4, 2.5)];
/// How many steps each way a mean reaches.
const REACH: usize = 2;

/// A part of a picture: its width, its height and its pixels.
pub type Part = (usize, usize, Vec<u8>);

/// Tiles of a `picture` of more than a million pixels, evenly over it and set side by side; nothing for a smaller one, which
/// is looked at whole. What a tile has past the picture's sides is transparent.
pub fn part(picture: Pixels<'_>, meter: &mut Meter) -> Result<Option<Part>, Exhausted> {
    let Pixels { width, height, rgba } = picture;
    if width.saturating_mul(height) <= LOOKED_AT {
        return Ok(None);
    }
    let [across, down] = [width, height].map(|side| side.div_ceil(TILE));
    let every = apart(across, down, LOOKED_AT / (TILE * TILE));
    let [wide, high] = [across, down].map(|tiles| tiles.div_ceil(every) * TILE);
    meter.charge(units(wide.saturating_mul(high)))?;
    let of = |at: usize| at / TILE * every * TILE + at % TILE;
    let mut tiles = Vec::new();
    for (row, column) in (0..high).flat_map(|row| (0..wide).map(move |column| (of(row), of(column)))) {
        let at = row.saturating_mul(width).saturating_add(column).saturating_mul(4);
        let pixel = rgba.get(at..).filter(|_| column < width).and_then(|rest| rest.first_chunk::<4>());
        tiles.extend_from_slice(pixel.unwrap_or(&[0; 4]));
    }
    Ok(Some((wide, high, tiles)))
}

/// Whether grain of `level` is taken off.
pub fn shows(level: f64) -> bool {
    level > LEAST
}

/// How strong the grain of `picture` is: the standard deviation of its levels in its calmest places.
pub fn level(picture: Pixels<'_>, meter: &mut Meter) -> Result<f64, Exhausted> {
    let Pixels { width, height, rgba } = picture;
    let side = 2 * ROUND + 1;
    if width < side || height < side {
        return Ok(0.0);
    }
    meter.charge(units(width.saturating_mul(height)).saturating_mul(4))?;
    let pixel = |x: usize, y: usize| rgba.get((y * width + x) * 4..).and_then(|rest| rest.first_chunk::<4>()).copied().unwrap_or_default();
    // Of each column of the window: its opaque pixels, and of each channel the sum and the sum of squares.
    let mut columns = vec![[0u32; 7]; width];
    let mut spreads: Vec<f32> = Vec::new();
    let full = u32::try_from(side * side).unwrap_or(u32::MAX);
    for y in 0..height {
        for (x, column) in columns.iter_mut().enumerate() {
            add(column, pixel(x, y), true);
            if let Some(gone) = y.checked_sub(side) {
                add(column, pixel(x, gone), false);
            }
        }
        if y + 1 < side {
            continue;
        }
        let mut sums = [0u32; 7];
        for x in 0..width {
            for (sum, new) in sums.iter_mut().zip(columns.get(x).copied().unwrap_or_default()) {
                *sum = sum.wrapping_add(new);
            }
            if let Some(gone) = x.checked_sub(side).and_then(|gone| columns.get(gone)) {
                for (sum, old) in sums.iter_mut().zip(gone) {
                    *sum = sum.wrapping_sub(*old);
                }
            }
            let [count, r, g, b, rr, gg, bb] = sums;
            if x + 1 >= side && count == full {
                let of = |sum: u32, squares: u32| {
                    let mean = f64::from(sum) / f64::from(count);
                    (f64::from(squares) / f64::from(count) - mean * mean).max(0.0)
                };
                #[allow(clippy::cast_possible_truncation)] // Only ordered.
                spreads.push(((of(r, rr) + of(g, gg) + of(b, bb)) / 3.0).sqrt() as f32);
            }
        }
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A place in the list.
    let at = (number(spreads.len()) * CALM) as usize;
    if at >= spreads.len() {
        return Ok(0.0);
    }
    let (_, calm, _) = spreads.select_nth_unstable_by(at, f32::total_cmp);
    Ok(f64::from(*calm))
}

/// Counts `pixel` into a column's sums, or out of them; a transparent one is none.
fn add(column: &mut [u32; 7], pixel: [u8; 4], comes: bool) {
    if !opaque(&pixel) {
        return;
    }
    let [r, g, b, _] = pixel.map(u32::from);
    for (sum, by) in column.iter_mut().zip([1, r, g, b, r * r, g * g, b * b]) {
        *sum = if comes { sum.wrapping_add(by) } else { sum.wrapping_sub(by) };
    }
}

/// `picture`'s pixels without its grain, `level` strong. A transparent pixel stays as it is.
pub fn cleaned(picture: Pixels<'_>, level: f64, meter: &mut Meter) -> Result<Vec<u8>, Exhausted> {
    let Pixels { width, height, rgba } = picture;
    let across = REACH + 1 + REACH;
    meter.charge(units(width.saturating_mul(height)).saturating_mul(units(PASSES.len())))?;
    let mut now: Vec<[f32; 4]> = rgba.as_chunks::<4>().0.iter().map(|pixel| if opaque(pixel) { pixel.map(f32::from) } else { [-1.0; 4] }).collect();
    let mut next = now.clone();
    for (step, times) in PASSES {
        #[allow(clippy::cast_possible_truncation)] // A few levels.
        let off = (level * times) as f32;
        for y in 0..height {
            for x in 0..width {
                let at = y * width + x;
                let Some(&own) = now.get(at).filter(|own| own[3] >= 0.0) else { continue };
                let mut sum = [0.0f32; 4];
                let mut count = 0.0f32;
                // Below the last row there are no pixels.
                for row in (0..across).filter_map(|k| (y + k * step).checked_sub(REACH * step)) {
                    for column in (0..across).filter_map(|k| (x + k * step).checked_sub(REACH * step)).filter(|column| *column < width) {
                        let Some(other) = now.get(row * width + column) else { continue };
                        let near = other[3] >= 0.0 && own.iter().zip(other).take(3).all(|(own, other)| (own - other).abs() <= off);
                        let one = f32::from(u8::from(near));
                        sum.iter_mut().zip(other).for_each(|(sum, other)| *sum += one * other);
                        count += one;
                    }
                }
                if let Some(next) = next.get_mut(at) {
                    let [r, g, b, _] = sum.map(|sum| sum / count);
                    *next = [r, g, b, own[3]];
                }
            }
        }
        now.copy_from_slice(&next);
    }
    let mut clean = rgba.to_vec();
    for (pixel, now) in clean.as_chunks_mut::<4>().0.iter_mut().zip(&now).filter(|(_, now)| now[3] >= 0.0) {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Means of levels.
        pixel.iter_mut().zip(now).take(3).for_each(|(level, now)| *level = now.round().clamp(0.0, 255.0) as u8);
    }
    Ok(clean)
}

#[cfg(test)]
mod tests;
