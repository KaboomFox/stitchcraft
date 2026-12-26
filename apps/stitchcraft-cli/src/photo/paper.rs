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

/// Whether the photo on `sheet` is of a thing on plain white paper: at least [`SHARE`] of its edge's pixels are within [`FLAT`]
/// of their median colour, which is light and nearly grey.
pub fn on_paper(sheet: &Sheet, meter: &mut Meter) -> Result<bool, Exhausted> {
    let (width, height) = (sheet.width, sheet.height);
    meter.charge(units(width * height))?;
    let at_edge = |at: &usize| {
        let (row, column) = (at / width.max(1), at % width.max(1));
        row == 0 || row + 1 == height || column == 0 || column + 1 == width
    };
    let edge: Vec<Option<Colour>> = (0..width * height).filter(at_edge).map(|at| sheet.at(at)).collect();
    let known: Vec<Colour> = edge.iter().copied().flatten().collect();
    let Some(paper) = median(&known) else { return Ok(false) };
    let [l, a, b] = paper;
    let of = known.iter().filter(|colour| apart(**colour, paper) <= FLAT).count();
    Ok(l >= LIGHT && (a * a + b * b).sqrt() <= GREY && number(of) >= SHARE * number(edge.len()))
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
