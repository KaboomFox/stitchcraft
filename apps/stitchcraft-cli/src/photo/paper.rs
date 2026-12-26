//! The plain white paper round a thing in a photo, which is left out as the fabric's own colour
//! (`docs/src/design/image-to-embroidery.md` › A photo recognized without a style).
//!
//! **Which photo.** The paper goes all round the thing, so nearly the whole edge of the picture is one flat, light colour. A
//! white sky ends at the land, and a night sky, the sea or a dark room isn't light.
//!
//! **How far the paper goes.** From the edge on, as long as it changes little from one pixel to the next and stays grey. So a
//! soft shadow on it goes too, and it stops at the thing's own outline, though that is as light as the paper. A pale pavement
//! is cut up by its joints, so most of it can't be reached, and it is no paper.
//!
//! **The rim.** The pixels where the paper meets the thing are blends of both, which would sew as a pale line round it. They
//! take the colour of the thing beside them.

use stitchcraft_core::{Exhausted, Meter};

use super::sheet::Sheet;
use super::{Colour, apart, number, units};

/// The least share of the picture's edge that is of the paper's colour.
const SHARE: f64 = 0.8;
/// How far from the paper's colour a place of it may lie, but for its shadows.
const FLAT: f64 = 10.0;
/// The least lightness of paper.
const LIGHT: f64 = 85.0;
/// How far from grey paper may be.
const GREY: f64 = 10.0;
/// How much the paper may change from one pixel to the next.
const STEP: f64 = 2.5;
/// How much darker than the paper its shadow may be, how much lighter a place of it, and how far off in hue.
const SHADE: [f64; 3] = [35.0, 8.0, 6.0];
/// The least share of what has the paper's colour that is reached from the edge.
const REACHED: f64 = 0.5;
/// The fewest pixels of another colour than the paper's in a piece of the thing: 1 mm², the smallest area that sews.
const LEAST: usize = 16;
/// How many pixels from the paper on are blends.
const RIM: usize = 3;
/// How much longer the way from the paper to the thing may be by way of a blend of them.
const BLEND: f64 = 1.25;

/// The thing on `sheet` without the plain white paper round it, whose pixels are transparent; nothing for any other photo.
pub fn without(sheet: &Sheet, meter: &mut Meter) -> Result<Option<Sheet>, Exhausted> {
    let (width, height) = (sheet.width, sheet.height);
    let grid = Grid { width, height };
    // Its edge, its steps, the paper, the pieces left and the rim.
    meter.charge(units(width * height).saturating_mul(6))?;
    let colours: Vec<Option<Colour>> = (0..width * height).map(|at| sheet.at(at)).collect();
    let edge: Vec<usize> = (0..colours.len()).filter(|at| grid.is_edge(*at)).collect();
    let known: Vec<Colour> = edge.iter().filter_map(|at| of(&colours, *at)).collect();
    let Some(paper) = median(&known) else { return Ok(None) };
    let [l, a, b] = paper;
    let near = |colour: &Colour| apart(*colour, paper) <= FLAT;
    if l < LIGHT || (a * a + b * b).sqrt() > GREY || number(known.iter().filter(|colour| near(colour)).count()) < SHARE * number(edge.len()) {
        return Ok(None);
    }
    let grey = |[m, c, d]: &Colour| {
        let [darker, lighter, hue] = SHADE;
        l - m < darker && m - l < lighter && ((a - c) * (a - c) + (b - d) * (b - d)).sqrt() <= hue
    };
    let is_paper = |at: usize| {
        let Some(own) = of(&colours, at).filter(grey) else { return false };
        grid.beside(at).all(|other| of(&colours, other).is_some_and(|other| apart(own, other) <= STEP))
    };
    let mut gone = vec![false; colours.len()];
    let reached = grid.spread(edge, &mut gone, is_paper).len();
    if number(reached) < REACHED * number(colours.iter().flatten().filter(|colour| near(colour)).count()) {
        return Ok(None);
    }
    // The last pixels of the paper have the thing's blend beside them, a step away, and other paper on their other side.
    let is_last = |at: &usize| {
        let Some(own) = of(&colours, *at).filter(grey) else { return false };
        let next = |other: usize| gone.get(other) == Some(&true) && of(&colours, other).is_some_and(|other| apart(own, other) <= 2.0 * STEP);
        grid.beside(*at).any(next)
    };
    let last: Vec<usize> = (0..colours.len()).filter(is_last).collect();
    for at in last {
        if let Some(gone) = gone.get_mut(at) {
            *gone = true;
        }
    }
    // What is left is the thing, and grains of the paper.
    let mut seen = gone.clone();
    let mut left = 0;
    for start in 0..colours.len() {
        let piece = grid.spread(vec![start], &mut seen, |_| true);
        let others = piece.iter().filter(|at| of(&colours, **at).is_some_and(|colour| !near(&colour))).count();
        if others >= LEAST {
            left += 1;
            continue;
        }
        for at in piece {
            if let Some(gone) = gone.get_mut(at) {
                *gone = true;
            }
        }
    }
    Ok((left > 0).then(|| sheet.taking(&grid.rimmed(&gone, &colours, paper))))
}

/// The colour of the pixel `at`.
fn of(colours: &[Option<Colour>], at: usize) -> Option<Colour> {
    colours.get(at).copied().flatten()
}

/// The places of a sheet's pixels.
#[derive(Clone, Copy)]
struct Grid {
    width: usize,
    height: usize,
}

impl Grid {
    /// Whether the pixel `at` is at the picture's edge.
    fn is_edge(self, at: usize) -> bool {
        let (row, column) = (at / self.width.max(1), at % self.width.max(1));
        row == 0 || row + 1 == self.height || column == 0 || column + 1 == self.width
    }

    /// The pixels beside `at`: to its left and right, above and below.
    fn beside(self, at: usize) -> impl Iterator<Item = usize> {
        let column = at % self.width.max(1);
        let below = Some(at + self.width).filter(|below| *below < self.width * self.height);
        [(column > 0).then(|| at - 1), (column + 1 < self.width).then_some(at + 1), at.checked_sub(self.width), below].into_iter().flatten()
    }

    /// The pixels joined to those of `from` at their sides that aren't `seen` and that `is` holds for, now seen.
    fn spread(self, from: Vec<usize>, seen: &mut [bool], is: impl Fn(usize) -> bool) -> Vec<usize> {
        let mut found: Vec<usize> = Vec::new();
        let mut take = |at: usize, found: &mut Vec<usize>| {
            if let Some(seen) = seen.get_mut(at).filter(|seen| !**seen && is(at)) {
                *seen = true;
                found.push(at);
            }
        };
        for at in from {
            take(at, &mut found);
        }
        let mut next = 0;
        while let Some(&at) = found.get(next) {
            next += 1;
            for other in self.beside(at) {
                take(other, &mut found);
            }
        }
        found
    }

    /// Which pixel's colour each pixel takes: none where the paper is `gone`, the nearest of the thing's own for a blend of
    /// it and the `paper` in the rim, and its own for the others.
    fn rimmed(self, gone: &[bool], colours: &[Option<Colour>], paper: Colour) -> Vec<Option<usize>> {
        let mut depth: Vec<usize> = gone.iter().map(|gone| if *gone { 0 } else { usize::MAX }).collect();
        let mut rings: Vec<Vec<usize>> = Vec::new();
        for ring in 1..=RIM + 1 {
            let is = |at: usize| depth.get(at) == Some(&usize::MAX) && self.beside(at).any(|other| depth.get(other) == Some(&(ring - 1)));
            let found: Vec<usize> = (0..gone.len()).filter(|at| is(*at)).collect();
            for at in &found {
                if let Some(depth) = depth.get_mut(*at) {
                    *depth = ring;
                }
            }
            rings.push(found);
        }
        let mut takes: Vec<Option<usize>> = gone.iter().enumerate().map(|(at, gone)| (!gone).then_some(at)).collect();
        for (ring, found) in rings.iter().enumerate().take(RIM).rev() {
            for at in found {
                let inner = self.beside(*at).find(|other| depth.get(*other) == Some(&(ring + 2)));
                let Some(from) = inner.and_then(|inner| takes.get(inner).copied().flatten()) else { continue };
                let (Some(own), Some(thing)) = (of(colours, *at), of(colours, from)) else { continue };
                if apart(paper, own) + apart(own, thing) <= BLEND * apart(paper, thing) {
                    if let Some(takes) = takes.get_mut(*at) {
                        *takes = Some(from);
                    }
                }
            }
        }
        takes
    }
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
