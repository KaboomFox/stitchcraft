//! Whether a picture that has the flat pixels of a drawing is a photo all the same, told by the pieces it falls into
//! (`REQ-CLI-045`; `docs/src/design/image-to-embroidery.md` › A photo that passes for a drawing).
//!
//! **Why.** A dark shape before a plain sky, or a thing on a black ground, has flat pixels of a few colours as a logo has
//! ([`super::super::drawing`]). In its own colours what isn't flat, such as bark, fur or grass, falls into tens of
//! thousands of pieces. Traced as a drawing each is a shape, which takes minutes to plan and sews as crumbs.
//!
//! **The count.** Each pixel takes the nearest of the drawing's colours, as the trace takes it, and the pieces of one
//! colour joined at their sides are counted, those too small to sew left out. It is counted before the trace, which on such a
//! photo is itself slow, and it stops at the bound. A drawing has a piece for each of its parts, and beside those the crumbs
//! of its soft edges and of a JPEG file's noise.

use std::collections::VecDeque;

use stitchcraft_core::{Exhausted, Meter};

use super::rims::{Area, nearest};
use super::{Found, Pixels, colour, fewer, units};

/// The most pieces a drawing falls into. The most of 2,892 pictures of drawings, 300 to 6,000 pixels wide, clean, soft and as
/// JPEG files, was 4,640, and the least of the 6 large photos that pass for one 18,836: this is about twice the first and
/// half the second.
pub const MOST: usize = 9_000;
/// The fewest pixels of a piece that counts: fewer trace into no shape that sews.
const LEAST: usize = 4;
/// Steps to the 4 pixels beside one.
const BESIDE: [(isize, isize); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];

/// Whether `picture` falls into more than `most` pieces of the colours it is drawn in, `own`, as many of them as a drawing is
/// traced in when `--colours` doesn't say: what a picture is doesn't hang on how it is asked to be traced.
pub fn more_than(most: usize, picture: Pixels<'_>, own: &[Found], meter: &mut Meter) -> Result<bool, Exhausted> {
    let Pixels { width, height, rgba } = picture;
    let known: Vec<super::super::Colour> = fewer(own.to_vec(), super::MOST, &[]).iter().map(|one| colour(one.rgb)).collect();
    // Four looks at every pixel, as for the rims: its colour, and its part in a piece.
    meter.charge(units(rgba.len()))?;
    let mut left = nearest(rgba, &known, meter)?;
    let area = Area { width, height };
    let mut open: VecDeque<usize> = VecDeque::new();
    let mut pieces = 0;
    for start in 0..left.len() {
        let Some((of, _)) = left.get_mut(start).and_then(Option::take) else { continue };
        // Each pixel is taken once, when it is reached, and the nearest go first, so that few are open at a time.
        let mut size = 1;
        open.push_back(start);
        while let Some(at) = open.pop_front() {
            for beside in area.near(at, &BESIDE) {
                if left.get_mut(beside).and_then(|is| is.take_if(|(other, _)| *other == of)).is_some() {
                    size += 1;
                    open.push_back(beside);
                }
            }
        }
        pieces += usize::from(size >= LEAST);
        if pieces > most {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests;
