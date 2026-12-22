//! A photo laid flat in a few colours of its own before VectorCraft's command line traces it (`REQ-CLI-028` to
//! `REQ-CLI-031`; `docs/src/design/image-to-embroidery.md` › A photo in its own colours).
//!
//! **Why.** Image Trace, given a machine's 61 threads, traces a photo in those of them that cover most of it. They
//! are few and vivid, so skin, fur and grass sew in colours the photo doesn't have, and a small bright colour gets
//! no thread. Thread comes in hundreds of colours, and a person threads the spool they choose. So the colours are
//! picked from the photo ([`pick`]), each part of it is laid in the nearest of them ([`lay`]), and VectorCraft
//! traces that flat picture in exactly those colours. The machine's own list only gives each its name on the screen.
//!
//! **A flat drawing isn't picked from** ([`drawing`]). A logo has its colours already, and the pick would add the
//! blends along its soft edges to them, so it is traced as it was given.
//!
//! **In millimetres.** What a patch is worth depends on the size it sews at, so the photo is resampled to
//! [`sheet::PER_MM`] pixels to the millimetre first ([`sheet`]), which also makes a large photo take no longer
//! than a small one.
//!
//! **Deterministic.** Every step computes with `stitchcraft_core::math` and plain arithmetic, starts from a fixed
//! seed, and breaks ties by order, so that a photo gets the same colours on every platform. Every loop over its
//! pixels charges the meter.

pub mod drawing;
pub mod lay;
pub mod pick;
pub mod sheet;

use stitchcraft_core::{Budget, Code, Diagnostic, Exhausted, Fix, Meter, Mm};
use stitchcraft_plan::Rgb;

/// How many colours a photo is laid in when `--colours` doesn't say: with 8 a photo sews in fewer than 10 thread
/// changes, some of them back to a thread sewn before.
pub const COLOURS: u32 = 8;

/// A colour to measure with: its lightness, and its place in the plane of hues, as CIELAB gives them.
pub type Colour = [f64; 3];

/// How far apart 2 colours are (HyAB): the difference in lightness and the distance in the plane of hues, added.
/// It is made for colours far apart, as a photo's and its thread's are.
pub fn apart(x: Colour, y: Colour) -> f64 {
    let ([l, a, b], [m, c, d]) = (x, y);
    (l - m).abs() + ((a - c) * (a - c) + (b - d) * (b - d)).sqrt()
}

/// `n` as a number to compute with.
#[allow(clippy::cast_precision_loss)] // Counts of pixels, at most 50,000,000, are exact in f64.
pub(crate) fn number(n: usize) -> f64 {
    n as f64
}

/// `n` as units of work.
pub(crate) fn units(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// A decoded picture: its size, and its pixels as 8-bit red, green, blue and alpha, row by row.
#[derive(Clone, Copy, Debug)]
pub struct Pixels<'a> {
    /// Its width, in pixels.
    pub width: usize,
    /// Its height, in pixels.
    pub height: usize,
    /// Its pixels, 4 bytes each.
    pub rgba: &'a [u8],
}

/// The threads a person names for a photo with `--keep-colour` and `--drop-colour`, which the pick obeys.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    /// The colours each picture gets.
    pub kept: Vec<Rgb>,
    /// The colours the others are picked from.
    pub others: Vec<Rgb>,
}

/// A photo laid flat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Laid {
    /// Its width, in pixels.
    pub width: usize,
    /// Its height, in pixels.
    pub height: usize,
    /// Its pixels, 4 bytes each: each opaque in one of the colours, or transparent.
    pub rgba: Vec<u8>,
    /// Its colours, the one that covers most first.
    pub colours: Vec<Rgb>,
}

/// The photo `picture`, sewn `longer` along its longer side, laid flat in at most `count` colours picked from it, or
/// from the threads `named`; nothing of a flat drawing, or of a picture without an opaque pixel. `SC-E0004` when it
/// needs more work than the budget has.
pub fn laid(picture: Pixels<'_>, longer: Mm, count: u32, named: Option<&Named>) -> Result<Option<Laid>, Diagnostic> {
    laid_within(picture, longer, count, named, &mut Budget::DEFAULT.meter()).map_err(|_| too_much())
}

/// [`laid`], charging `meter`.
fn laid_within(picture: Pixels<'_>, longer: Mm, count: u32, named: Option<&Named>, meter: &mut Meter) -> Result<Option<Laid>, Exhausted> {
    if drawing::is_drawing(picture, meter)? {
        return Ok(None);
    }
    let sheet = sheet::Sheet::of(picture, longer, meter)?;
    let Some(crowd) = pick::Crowd::of(&sheet, meter)? else { return Ok(None) };
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    let colours = match named {
        Some(named) => crowd.from_list(named, count, meter)?,
        None => crowd.own(count, meter)?,
    };
    lay::lay(&sheet, &colours, meter).map(Some)
}

/// `SC-E0004`: the photo needs more work than the budget has.
fn too_much() -> Diagnostic {
    let message = format!("Picking the photo's colours needed more than the work budget of {} units.", Budget::DEFAULT.max_work);
    Diagnostic::new(Code::BudgetExhausted, message).with_fix(Fix::Hint("Give a smaller picture, or fewer --colours.".to_string()))
}

#[cfg(test)]
mod tests;
