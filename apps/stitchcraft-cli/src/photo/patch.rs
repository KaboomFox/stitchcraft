//! A photo of a sewn patch, laid flat in the few threads it was sewn in, for `--style patch`
//! (`docs/src/design/image-to-embroidery.md` › A photo of a patch).
//!
//! **Why.** A patch is sewn in 2 to 8 threads, and a photo of one shows each of them in light, in shade and in the shine of
//! satin. Laid as a photo ([`super::laid`]), those lights are colours, so a patch of 2 threads sews in 8, its letters in
//! ragged pieces of 3 of them. Here the light is told from the thread, and what is laid is a flat drawing, whose letters sew as
//! satin.
//!
//! **How.** What lies behind the patch is left out ([`backdrop`]) and the patch fills the picture. The texture of the thread is
//! smoothed away ([`smooth`]). Many colours are found and those that are missed least taken away one by one, where a change of
//! light alone counts little ([`threads`]). Then each place takes the thread that explains it and what lies round it, but not
//! across an edge ([`flat`]).
//!
//! **In pixels and millimetres.** The texture of a patch is as fine as its photo, whatever size it is sewn at, so each patch is
//! laid 800 pixels along its longer side. What is too small to keep goes by the size it sews at.

pub mod backdrop;
pub mod flat;
pub mod smooth;
pub mod threads;

use stitchcraft_core::{Budget, Diagnostic, Exhausted, Meter, Mm};

use super::sheet::Sheet;
use super::{Laid, Laying, Named, Pixels, number, too_much, units};

/// How many pixels the longer side of a patch is laid in.
const ACROSS: usize = 800;

/// A patch laid flat.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    /// It, filling the picture.
    pub laid: Laid,
    /// Whether something lay round it, which is left out.
    pub cut: bool,
}

/// How a patch is to be laid.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    /// How long its longer side sews.
    pub longer: Mm,
    /// The most threads.
    pub most: u32,
    /// The threads a person names.
    pub named: Option<&'a Named>,
    /// How much more simply than at first.
    pub laying: Laying,
}

/// The patch that `picture` shows, laid flat as `asked`; nothing of a picture without an opaque pixel. `SC-E0004` when it needs
/// more work than the budget has.
pub fn laid(picture: Pixels<'_>, asked: Asked<'_>) -> Result<Option<Patch>, Diagnostic> {
    let mut meters = [(); 3].map(|()| Budget::DEFAULT.meter());
    let mut to_lay = [(); 2].map(|()| Budget::DEFAULT.meter());
    laid_within(picture, asked, &mut meters, &mut to_lay).map_err(|_| too_much())
}

/// [`laid`], each step with a meter of its own: the backdrop, the texture and the threads, and the 2 of laying it.
fn laid_within(
    picture: Pixels<'_>,
    asked: Asked<'_>,
    [to_cut, to_smooth, to_pick]: &mut [Meter; 3],
    to_lay: &mut [Meter; 2],
) -> Result<Option<Patch>, Exhausted> {
    let whole = Sheet::across(picture, ACROSS, asked.longer, to_cut)?;
    let out = backdrop::round(&whole, to_cut)?;
    let cut = out.is_some();
    let thing = match cropped(picture, &whole, out.as_deref(), to_cut)? {
        Some((width, height, rgba)) => Sheet::across(Pixels { width, height, rgba: &rgba }, ACROSS, asked.longer, to_cut)?,
        None => whole,
    };
    let even = smooth::evened(&thing, to_smooth)?;
    let Some(colours) = threads::picked(&even, asked, to_pick)? else { return Ok(None) };
    let laid = flat::laid(&even, &colours, to_lay)?;
    Ok(Some(Patch { laid, cut }))
}

/// The part of `picture` that holds what is opaque on `sheet`, the same picture in fewer pixels, and isn't `out`, with the rest
/// see-through: its width, its height and its pixels. Nothing when that is all of it.
fn cropped(picture: Pixels<'_>, sheet: &Sheet, out: Option<&[bool]>, meter: &mut Meter) -> Result<Option<(usize, usize, Vec<u8>)>, Exhausted> {
    meter.charge(units(sheet.width * sheet.height))?;
    let is_in: Vec<bool> = sheet.opaque().enumerate().map(|(at, opaque)| opaque && out.and_then(|out| out.get(at)) != Some(&true)).collect();
    if is_in.iter().all(|is_in| *is_in) || !is_in.contains(&true) {
        return Ok(None);
    }
    // The pixel of the sheet that each row and column of the picture lies in.
    let on = |side: usize, of: usize| move |at: usize| (at * of).checked_div(side).unwrap_or_default();
    let (column, row) = (on(picture.width, sheet.width), on(picture.height, sheet.height));
    let holds = |x: usize, y: usize| is_in.get(row(y) * sheet.width + column(x)) == Some(&true);
    let across: Vec<bool> = (0..sheet.width).map(|x| is_in.iter().skip(x).step_by(sheet.width).any(|is_in| *is_in)).collect();
    let down: Vec<bool> = is_in.chunks_exact(sheet.width).map(|row| row.contains(&true)).collect();
    let ends = |side: usize, is_in: &dyn Fn(usize) -> bool| (0..side).find(|at| is_in(*at)).zip((0..side).rev().find(|at| is_in(*at)));
    let columns = ends(picture.width, &|x| across.get(column(x)) == Some(&true));
    let rows = ends(picture.height, &|y| down.get(row(y)) == Some(&true));
    let (Some((left, right)), Some((top, bottom))) = (columns, rows) else { return Ok(None) };
    let (width, height) = (right + 1 - left, bottom + 1 - top);
    meter.charge(units(width * height))?;
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in top..=bottom {
        let line = picture.rgba.as_chunks::<4>().0.iter().skip(y * picture.width + left).take(width);
        for (x, [r, g, b, a]) in (left..).zip(line) {
            rgba.extend([*r, *g, *b, if holds(x, y) { *a } else { 0 }]);
        }
    }
    Ok(Some((width, height, rgba)))
}

/// The middle one of `values`, or the one `share` of the way up; nothing of none.
fn at_share(values: &mut [f64], share: f64) -> Option<f64> {
    let at = super::sheet::whole(number(values.len()) * share).min(values.len().checked_sub(1)?);
    Some(*values.select_nth_unstable_by(at, f64::total_cmp).1)
}

#[cfg(test)]
mod tests;
