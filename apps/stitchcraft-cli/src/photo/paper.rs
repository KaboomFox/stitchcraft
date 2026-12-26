//! Whether a photo is of a thing on plain white paper, whose ground is left out as the fabric's own colour
//! (`docs/src/design/image-to-embroidery.md` › A photo recognized without a style).
//!
//! **Why the edge.** The ground of a thing on paper goes all round it, so nearly the whole edge of the picture is one flat,
//! light colour. A white sky ends at the land, and a night sky, the sea or a dark room isn't light.

use stitchcraft_core::{Exhausted, Meter};

use super::sheet::Sheet;
use super::{Colour, apart, number, units};

/// The least share of the picture's edge that is of the paper's colour.
const SHARE: f64 = 0.8;
/// How far from the paper's colour a place of the edge may lie.
const FLAT: f64 = 10.0;
/// The least lightness of paper.
const LIGHT: f64 = 85.0;
/// How far from grey paper may be.
const GREY: f64 = 10.0;

/// The paper of the photo on `sheet`, when it is of a thing on plain white paper, pixel by pixel: at least [`SHARE`] of the
/// edge's pixels are within [`FLAT`] of their median colour, which is light and nearly grey, and the paper is all of that
/// colour joined to the edge. Nothing for any other photo, nor where nothing but paper is there.
pub fn paper(sheet: &Sheet, meter: &mut Meter) -> Result<Option<Vec<bool>>, Exhausted> {
    let (width, height) = (sheet.width, sheet.height);
    let count = width * height;
    // 2 looks at each pixel: whether it is at the edge, and whether it is paper.
    meter.charge(units(count) * 2)?;
    let at_edge = |at: &usize| {
        let (row, column) = (at / width.max(1), at % width.max(1));
        row == 0 || row + 1 == height || column == 0 || column + 1 == width
    };
    let edge: Vec<usize> = (0..count).filter(at_edge).collect();
    let known: Vec<Colour> = edge.iter().filter_map(|at| sheet.at(*at)).collect();
    let Some(colour) = median(&known) else { return Ok(None) };
    let [l, a, b] = colour;
    let is_of = |at: usize| sheet.at(at).is_some_and(|here| apart(here, colour) <= FLAT);
    let mut open: Vec<usize> = edge.iter().copied().filter(|at| is_of(*at)).collect();
    if l < LIGHT || (a * a + b * b).sqrt() > GREY || number(open.len()) < SHARE * number(edge.len()) {
        return Ok(None);
    }
    let mut paper = vec![false; count];
    let mut left = sheet.opaque().filter(|opaque| *opaque).count();
    while let Some(at) = open.pop() {
        let Some(is) = paper.get_mut(at).filter(|is| !**is) else { continue };
        *is = true;
        left -= 1;
        let column = at % width.max(1);
        let beside = [(column > 0).then(|| at - 1), (column + 1 < width).then_some(at + 1), at.checked_sub(width), at.checked_add(width)];
        open.extend(beside.into_iter().flatten().filter(|at| *at < count && is_of(*at)));
    }
    Ok((left > 0).then_some(paper))
}

/// The median of each of the 3 numbers of `colours`; nothing of none.
fn median(colours: &[Colour]) -> Option<Colour> {
    let of = |channel: fn(&Colour) -> f64| {
        let mut all: Vec<f64> = colours.iter().map(channel).collect();
        all.sort_by(f64::total_cmp);
        all.get(all.len() / 2).copied()
    };
    Some([of(|[l, ..]| *l)?, of(|[_, a, _]| *a)?, of(|[.., b]| *b)?])
}
