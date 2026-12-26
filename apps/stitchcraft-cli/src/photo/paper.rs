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
//! A white animal has places as light and smooth as the paper. What the models that find the photo's subject call the subject
//! is no paper, but for strips along its outline.
//!
//! **The rim.** The pixels where the paper meets the thing are blends of both, which would sew as a pale line round it. They
//! take the colour of the thing beside them.
//!
//! **The outline.** The paper ends at whole pixels, a staircase that the trace would keep. So once the thing is laid its outline is
//! smoothed and cut on the finer pixels it is laid in ([`super::lay::Cloth::cut`]).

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
/// How much a place is the photo's subject at the least for it to be no paper, though it looks like it.
const SUBJECT: f64 = 0.5;
/// How many pixels from either side a strip of the subject on the paper is left to the paper: the models draw its outline
/// up to 3 pixels, 0.75 mm, too wide, which would bring the rim back.
const STRIP: usize = 2;
/// How much longer the way from the paper to the thing may be by way of a blend of them.
const BLEND: f64 = 1.25;

/// The thing on `sheet` without the plain white paper round it, whose pixels are transparent; nothing for any other photo.
/// `subject` says how much each pixel is the photo's subject, from 0 to 1, where that is known.
pub fn without(sheet: &Sheet, subject: Option<&[f64]>, meter: &mut Meter) -> Result<Option<Sheet>, Exhausted> {
    let (width, height) = (sheet.width, sheet.height);
    let grid = Grid { width, height };
    // The edge and the steps, the paper, what of it is the subject, the pieces left and the rim.
    meter.charge(units(width * height).saturating_mul(10))?;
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
    put(&mut gone, last, true);
    if let Some(subject) = subject {
        let theirs = grid.wide(&gone.iter().zip(subject).map(|(gone, share)| *gone && *share >= SUBJECT).collect::<Vec<bool>>());
        put(&mut gone, theirs, false);
    }
    // What is left is the thing, and grains of the paper.
    let mut seen = gone.clone();
    let mut left = 0;
    for start in 0..colours.len() {
        let piece = grid.spread(vec![start], &mut seen, |_| true);
        let others = piece.iter().filter(|at| of(&colours, **at).is_some_and(|colour| !near(&colour))).count();
        if others >= LEAST {
            left += 1;
        } else {
            put(&mut gone, piece, true);
        }
    }
    Ok((left > 0).then(|| sheet.taking(&grid.rimmed(&gone, &colours))))
}

/// Makes the pixels `at` of `all` `is`.
fn put(all: &mut [bool], at: Vec<usize>, is: bool) {
    for at in at {
        if let Some(one) = all.get_mut(at) {
            *one = is;
        }
    }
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

    /// The pixels `away` steps or fewer from one that `from` holds for and that `through` holds for, step by step: those a
    /// step away first.
    fn rings(self, from: &[bool], through: impl Fn(usize) -> bool, away: usize) -> Vec<Vec<usize>> {
        let mut seen = from.to_vec();
        let mut last: Vec<usize> = (0..from.len()).filter(|at| from.get(*at) == Some(&true)).collect();
        let mut rings = Vec::new();
        for _ in 0..away {
            let mut ring = Vec::new();
            for other in last.iter().flat_map(|at| self.beside(*at)) {
                if let Some(seen) = seen.get_mut(other).filter(|seen| !**seen && through(other)) {
                    *seen = true;
                    ring.push(other);
                }
            }
            last.clone_from(&ring);
            rings.push(ring);
        }
        rings
    }

    /// The pixels `is` holds for but those of strips no wider than twice [`STRIP`].
    fn wide(self, is: &[bool]) -> Vec<usize> {
        let mut core = is.to_vec();
        let not: Vec<bool> = is.iter().map(|is| !is).collect();
        put(&mut core, self.rings(&not, |_| true, STRIP).concat(), false);
        let round = self.rings(&core, |at| is.get(at) == Some(&true), STRIP).concat();
        put(&mut core, round, true);
        (0..core.len()).filter(|at| core.get(*at) == Some(&true)).collect()
    }

    /// Which pixel's colour each pixel takes: none where the paper is `gone`, the nearest of the thing's own for a blend of
    /// it and the paper beside it in the rim, and its own for the others.
    fn rimmed(self, gone: &[bool], colours: &[Option<Colour>]) -> Vec<Option<usize>> {
        let mut takes: Vec<Option<usize>> = gone.iter().enumerate().map(|(at, gone)| (!gone).then_some(at)).collect();
        // The step at which each pixel of the rim is reached, and the pixel of the paper nearest it.
        let mut steps: Vec<Option<(usize, usize)>> = gone.iter().enumerate().map(|(at, gone)| gone.then_some((0, at))).collect();
        let step = |steps: &[Option<(usize, usize)>], at: usize, which: usize| {
            self.beside(at).find_map(|other| steps.get(other).copied().flatten().filter(|(step, _)| *step == which).map(|(_, paper)| (other, paper)))
        };
        let rings = self.rings(gone, |_| true, RIM + 1);
        for (ring, found) in rings.iter().enumerate() {
            for at in found {
                let reached = step(&steps, *at, ring).map(|(_, paper)| (ring + 1, paper));
                if let Some(own) = steps.get_mut(*at) {
                    *own = reached;
                }
            }
        }
        for (ring, found) in rings.iter().enumerate().take(RIM).rev() {
            for at in found {
                let Some(from) = step(&steps, *at, ring + 2).and_then(|(inner, _)| takes.get(inner).copied().flatten()) else { continue };
                let paper = steps.get(*at).copied().flatten().and_then(|(_, paper)| of(colours, paper));
                let (Some(paper), Some(own), Some(thing)) = (paper, of(colours, *at), of(colours, from)) else { continue };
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
