//! What lies behind a patch in its photo, found from the picture's edge inwards.
//!
//! **Why.** A patch is photographed on a table or scanned on white. Sewn, that is a slab of thread round the patch, and
//! its colour takes a spool. The paper of other photos ([`crate::photo::paper`]) is flat and nearly white. What lies behind a
//! patch is often grey or cream, and lighter on the side of the lamp.
//!
//! **One slope of colour.** The backdrop's colour is a smooth surface over the picture: a plane at first, then one with a bend,
//! fitted to the picture's edge and then to all that was found, a few times over. A place is backdrop when it is near that
//! surface and joined to the edge by such places. A patch throws a soft shadow, which gets darker towards it without a step, so
//! the backdrop goes on while it is grey, gets no lighter and has no edge.
//!
//! A backdrop that isn't light and nearly grey, or that less than half of the picture's edge has, isn't one: it may be the patch.

use stitchcraft_core::{Exhausted, Meter};
use stitchcraft_plan::Rgb;

use super::at_share;
use crate::photo::paper::Grid;
use crate::photo::sheet::{Sheet, whole};
use crate::photo::{Colour, number, units};

/// The least lightness and the most strength of colour a backdrop has.
const LIGHT: f64 = 50.0;
const GREY: f64 = 20.0;
/// How far from the edge's middle colour a pixel of the edge may be, and the share of the edge that has to be so near.
const NEAR: f64 = 16.0;
const SHARE: f64 = 0.5;
/// How wide the edge is that the backdrop is looked for on, by the picture's longer side.
const EDGE: f64 = 0.006;
/// The standard deviation the picture is smoothed over first, in pixels, and that its light is for the shadows.
const SOFT: f64 = 1.2;
/// How far off the surface a place of the backdrop may be: in the plane of hues, lighter and darker.
const HUE: f64 = 7.0;
const LIGHTER: f64 = 8.0;
const DARKER: f64 = 14.0;
/// How often the surface is fitted.
const FITS: usize = 4;
/// How many pixels wide a shadow is at the most, how much darker than the backdrop, and the least lightness it has.
const SHADOW: usize = 30;
const SHADE: f64 = 45.0;
const DARKEST: f64 = 30.0;
/// How much lighter than the darkest place on the way to it one of the shadow may be.
const STEP: f64 = 1.0;
/// How much darker a pixel of the shadow may be than the one before it: a border as grey as a shadow has an edge.
const FALL: f64 = 3.0;
/// The radius of the narrowest tongue of shadow, in pixels, and of the narrowest part of the patch.
const TONGUE: usize = 3;
const THREAD: usize = 4;
/// The radius of the widest strip that looks like the backdrop beside it and goes with it: a shine on the table, not a border.
const STRIP: usize = 4;
/// The standard deviation the patch's outline is smoothed over, in pixels.
const OUTLINE: f64 = 3.0;
/// How many pixels of the patch's edge, a blend of it and the backdrop, go with the backdrop.
const RIM: usize = 2;
/// The least share of the largest piece that another has, and the share of a piece that may look like the backdrop.
const PIECE: f64 = 0.05;
const ALIKE: f64 = 0.7;
/// How far from the surface a place looks like the backdrop, in the plane of hues and in lightness.
const LIKE: [f64; 2] = [9.0, 22.0];

/// Whether each pixel of `sheet` lies in what is round the patch; nothing when nothing is.
pub fn round(sheet: &Sheet, meter: &mut Meter) -> Result<Option<Vec<bool>>, Exhausted> {
    let count = sheet.width * sheet.height;
    if sheet.opaque().any(|opaque| !opaque) || count == 0 {
        return Ok(None);
    }
    let grid = Grid { width: sheet.width, height: sheet.height };
    let soft = sheet.soft(SOFT / sheet.per_mm, meter)?;
    meter.charge(units(count).saturating_mul(120))?;
    let edge = edge(grid);
    let Some(middle) = middle(&soft, &edge) else { return Ok(None) };
    let mut used: Vec<bool> = edge.iter().zip(&soft).map(|(edge, colour)| *edge && distance(*colour, middle) < NEAR).collect();
    if !is_backdrop(middle, &edge, &used) {
        return Ok(None);
    }
    let mut surface = vec![middle; count];
    for fit in 0..FITS {
        let Some(fitted) = fitted(grid, &soft, &used, if fit == 0 { 3 } else { 6 }) else { break };
        surface = fitted;
        let near = |at: usize| soft.get(at).zip(surface.get(at)).is_some_and(|(own, of)| is_near(*own, *of));
        used = vec![false; count];
        grid.spread((0..count).filter(|at| edge.get(*at) == Some(&true)), &mut used, near);
    }
    let mut out = used;
    shaded(grid, &soft, middle, &mut out);
    let like = |at: usize| soft.get(at).zip(surface.get(at)).is_some_and(|(own, of)| hue(*own, *of) < LIKE[0] && (own[0] - of[0]).abs() < LIKE[1]);
    let rest: Vec<bool> = out.iter().enumerate().map(|(at, out)| !out && like(at)).collect();
    let wide = grid.opened(&rest, STRIP);
    let from: Vec<usize> = (0..count).filter(|at| out.get(*at) == Some(&true)).flat_map(|at| grid.beside(at)).collect();
    grid.spread(from.into_iter(), &mut out, |at| rest.get(at) == Some(&true) && wide.get(at) != Some(&true));
    let out = grid.grown(&out, RIM);
    let is_in: Vec<bool> = grid.opened(&out.iter().map(|out| !out).collect::<Vec<_>>(), THREAD);
    let is_in = smoothed(grid, &is_in, meter)?;
    Ok(pieces(grid, &is_in, like).map(|kept| kept.into_iter().map(|kept| !kept).collect()))
}

/// `is_in` with its outline smoothed: where half or more of what lies round a place is in.
fn smoothed(grid: Grid, is_in: &[bool], meter: &mut Meter) -> Result<Vec<bool>, Exhausted> {
    let white = Rgb::new(u8::MAX, u8::MAX, u8::MAX);
    let sheet = Sheet::new(grid.width, 1.0, is_in.iter().map(|is_in| is_in.then_some(white)).collect());
    Ok(sheet.covered(OUTLINE, meter)?.into_iter().map(|share| share >= 0.5).collect())
}

/// Whether each pixel is one of the picture's edge.
fn edge(grid: Grid) -> Vec<bool> {
    let wide = whole(EDGE * number(grid.width.max(grid.height))).max(4);
    let near = |at: usize, side: usize| at < wide || at + wide >= side;
    (0..grid.width * grid.height).map(|at| near(at % grid.width, grid.width) || near(at / grid.width, grid.height)).collect()
}

/// The middle colour of the pixels of `colours` that are `these`.
fn middle(colours: &[Colour], these: &[bool]) -> Option<Colour> {
    let channel = |of: fn(&Colour) -> f64| {
        let mut all: Vec<f64> = colours.iter().zip(these).filter(|(_, these)| **these).map(|(colour, _)| of(colour)).collect();
        at_share(&mut all, 0.5)
    };
    Some([channel(|[l, ..]| *l)?, channel(|[_, a, _]| *a)?, channel(|[.., b]| *b)?])
}

/// Whether `middle` is a backdrop's colour, and enough of the `edge` is `near` it.
fn is_backdrop([l, a, b]: Colour, edge: &[bool], near: &[bool]) -> bool {
    let count = |these: &[bool]| number(these.iter().filter(|these| **these).count());
    l >= LIGHT && (a * a + b * b).sqrt() <= GREY && count(near) >= SHARE * count(edge)
}

/// How far apart 2 colours are in the plane of hues.
fn hue([_, a, b]: Colour, [_, c, d]: Colour) -> f64 {
    ((a - c) * (a - c) + (b - d) * (b - d)).sqrt()
}

/// How far apart 2 colours are.
fn distance(x: Colour, y: Colour) -> f64 {
    let (hue, light) = (hue(x, y), x[0] - y[0]);
    (hue * hue + light * light).sqrt()
}

/// Whether `own` is of the backdrop, whose surface is `of` there.
fn is_near(own: Colour, of: Colour) -> bool {
    let light = own[0] - of[0];
    hue(own, of) < HUE && light < LIGHTER && light > -DARKER
}

/// What a place is fitted by: 1, how far across and down it is from the middle, and the 3 products of those.
fn terms(grid: Grid, at: usize) -> [f64; 6] {
    let from = |at: usize, side: usize| 2.0 * number(at) / number(side) - 1.0;
    let (u, v) = (from(at % grid.width, grid.width), from(at / grid.width, grid.height));
    [1.0, u, v, u * u, u * v, v * v]
}

/// The surface through the pixels of `colours` that are `used`, by the first `count` [`terms`], that is nearest them all;
/// nothing when they don't say which.
fn fitted(grid: Grid, colours: &[Colour], used: &[bool], count: usize) -> Option<Vec<Colour>> {
    // The sums of the products of the terms, each row with those of the terms and the 3 parts of the colour.
    let mut sums = [[0.0; 9]; 6];
    for (at, colour) in colours.iter().enumerate().filter(|(at, _)| used.get(*at) == Some(&true)) {
        let terms = terms(grid, at);
        for (row, by) in sums.iter_mut().zip(terms) {
            for (sum, part) in row.iter_mut().zip(terms.iter().chain(colour)) {
                *sum += by * part;
            }
        }
    }
    let solved = solved(sums, count)?;
    let at = |at: usize| {
        let mut colour = [0.0; 3];
        for (term, row) in terms(grid, at).iter().zip(&solved) {
            for (sum, by) in colour.iter_mut().zip(row) {
                *sum += term * by;
            }
        }
        colour
    };
    Some((0..grid.width * grid.height).map(at).collect())
}

/// The first `count` unknowns of the equations `sums`, 3 of each: by taking multiples of a row from the others, the row with the
/// largest number first; nothing when a number is all but 0.
fn solved(mut sums: [[f64; 9]; 6], count: usize) -> Option<Vec<Colour>> {
    for at in 0..count {
        let largest = (at..count).max_by(|x, y| {
            let of = |row: &usize| sums.get(*row).and_then(|row| row.get(at)).map_or(0.0, |x| x.abs());
            of(x).total_cmp(&of(y))
        })?;
        sums.swap(at, largest);
        let own = *sums.get(at)?;
        let by = *own.get(at)?;
        if by.abs() < 1e-6 {
            return None;
        }
        for (row, sum) in sums.iter_mut().enumerate().take(count) {
            let times = if row == at { 0.0 } else { *sum.get(at)? / by };
            for (sum, own) in sum.iter_mut().zip(own) {
                *sum -= times * own;
            }
        }
    }
    let unknown = |(at, row): (usize, &[f64; 9])| {
        let by = *row.get(at)?;
        let [.., l, a, b] = row;
        Some([l / by, a / by, b / by])
    };
    sums.iter().enumerate().take(count).map(unknown).collect()
}

/// Adds to `out` the soft shadow that lies on it: from it inwards, while it is grey, gets no lighter and has no edge.
fn shaded(grid: Grid, colours: &[Colour], middle: Colour, out: &mut [bool]) {
    let least = (middle[0] - SHADE).max(DARKEST);
    let grey = |own: Colour| hue(own, middle) < HUE && own[0] < middle[0] + LIGHTER && own[0] > least;
    let mut all = out.to_vec();
    // Each pixel reached last, with the least lightness on the way to it.
    let light = |at: usize| colours.get(at).map_or(0.0, |[l, ..]| *l);
    let mut last: Vec<(usize, f64)> = (0..all.len()).filter(|at| all.get(*at) == Some(&true)).map(|at| (at, light(at))).collect();
    for _ in 0..SHADOW {
        let mut ring = Vec::new();
        for (from, darkest) in &last {
            for at in grid.beside(*from) {
                let goes_on = colours.get(at).copied().is_some_and(grey) && light(at) < darkest + STEP && light(*from) - light(at) < FALL;
                if let Some(is_out) = all.get_mut(at).filter(|is_out| !**is_out && goes_on) {
                    *is_out = true;
                    ring.push((at, light(at).min(*darkest)));
                }
            }
        }
        last = ring;
    }
    for (out, shade) in out.iter_mut().zip(grid.opened(&all, TONGUE)) {
        *out |= shade;
    }
}

/// Whether each pixel is of a piece of what `is_in` that belongs to the patch: [`PIECE`] of the largest or more, and no more than
/// [`ALIKE`] of it is `like` the backdrop. Nothing when no piece is.
fn pieces(grid: Grid, is_in: &[bool], like: impl Fn(usize) -> bool) -> Option<Vec<bool>> {
    let mut seen: Vec<bool> = is_in.iter().map(|is_in| !is_in).collect();
    let mut all: Vec<Vec<usize>> = Vec::new();
    for start in 0..is_in.len() {
        let piece = grid.spread(std::iter::once(start), &mut seen, |_| true);
        if !piece.is_empty() {
            all.push(piece);
        }
    }
    let largest = number(all.iter().map(Vec::len).max()?);
    let is_kept = |piece: &&Vec<usize>| {
        let count = number(piece.len());
        count > PIECE * largest && number(piece.iter().filter(|at| like(**at)).count()) < ALIKE * count
    };
    let mut kept = vec![false; is_in.len()];
    for at in all.iter().filter(is_kept).flatten() {
        if let Some(kept) = kept.get_mut(*at) {
            *kept = true;
        }
    }
    kept.contains(&true).then_some(kept)
}

#[cfg(test)]
mod tests;
