//! The plain white paper round a thing in a photo, which is left out as the fabric's own colour
//! (`docs/src/design/image-to-embroidery.md` › A photo recognized without a style).
//!
//! **Which photo.** The paper goes all round the thing, so nearly the whole edge of the picture is one flat, light colour. A
//! white sky ends at the land, and a night sky, the sea or a dark room isn't light. A round patch cropped to its rim fills the
//! picture to its sides, and paper shows only in the corners. So less of the edge is enough where the paper lies in all 4.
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
use stitchcraft_plan::palette::color::Lab;

use super::drawing::opaque;
use super::sheet::{Sheet, whole};
use super::{Colour, Pixels, apart, number, units};

/// The least share of the picture's edge that is of the paper's colour.
const SHARE: f64 = 0.8;
/// The least share of it round a thing that fills the picture to its sides, so that paper is left in its corners.
const CORNERED: f64 = 0.6;
/// How many pixels of the picture's edge to each side of a corner have the paper's colour when the paper lies in that corner:
/// 2 mm.
const CORNER: usize = 8;
/// How far from the paper's colour a place of it may lie, but for its shadows.
const FLAT: f64 = 10.0;
/// How much the paper may change from one pixel to the next.
const STEP: f64 = 2.5;
/// How much the last pixel of the paper, which has a blend of the thing beside it, may differ from the one before it.
const LAST: f64 = 5.0;
/// How much darker than the paper its shadow may be.
const DARKER: f64 = 35.0;
/// How much lighter than its edge the paper may be.
const LIGHTER: f64 = 8.0;
/// How far from the paper's hue its shadow may lie.
const HUE: f64 = 6.0;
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
/// How many looks at a pixel finding the paper takes at the most: its colour, 5 at it and those beside it for the paper, 5 for
/// the subject's strips and 5 for the pieces and the rim.
const LOOKS: u64 = 16;
/// How much longer the way from the paper to the thing may be by way of a blend of them.
const BLEND: f64 = 1.25;

/// The thing on `sheet` without the plain white paper round it, whose pixels are transparent; nothing for any other photo.
/// `subject` says how much each pixel is the photo's subject, from 0 to 1, where that is known.
pub fn without(sheet: &Sheet, subject: Option<&[f64]>, meter: &mut Meter) -> Result<Option<Sheet>, Exhausted> {
    let grid = Grid { width: sheet.width, height: sheet.height };
    meter.charge(units(sheet.width * sheet.height).saturating_mul(LOOKS))?;
    let colours: Vec<Option<Colour>> = (0..sheet.width * sheet.height).map(|at| sheet.at(at)).collect();
    let Some(paper) = grid.paper(&colours) else { return Ok(None) };
    let Some(mut gone) = grid.reached(&colours, paper) else { return Ok(None) };
    if let Some(subject) = subject {
        let theirs: Vec<bool> = gone.iter().zip(subject).map(|(gone, share)| *gone && *share >= SUBJECT).collect();
        put(&mut gone, &grid.wide(&theirs), false);
    }
    let thing = grid.keep_things(&mut gone, |at| of(&colours, at).is_some_and(|colour| !is_near(colour, paper)));
    Ok(thing.then(|| sheet.taking(&grid.rimmed(&gone, &colours))))
}

/// Whether `picture` was cut out of its paper already: some pixel of its edge is see-through, which the tracer leaves out. What
/// is white at the edge of such a picture is drawn (`REQ-CLI-049`).
pub fn is_cut_out(Pixels { width, height, rgba }: Pixels<'_>) -> bool {
    let grid = Grid { width, height };
    rgba.as_chunks().0.iter().enumerate().any(|(at, pixel)| grid.is_edge(at) && !opaque(pixel))
}

/// Whether `share` of `all` or more are `these`.
fn is_share(these: usize, all: usize, share: f64) -> bool {
    number(these) >= share * number(all)
}

/// Whether paper may have the colour `paper`: light and nearly grey.
fn is_white([l, a, b]: Colour) -> bool {
    Lab { l, a, b }.is_paper()
}

/// Whether `colour` is that of the `paper`, but for its shadows.
fn is_near(colour: Colour, paper: Colour) -> bool {
    apart(colour, paper) <= FLAT
}

/// Whether `colour` may be the `paper`'s, in a shadow or not.
fn is_shade([l, a, b]: Colour, [m, c, d]: Colour) -> bool {
    m - l <= DARKER && l - m <= LIGHTER && ((a - c) * (a - c) + (b - d) * (b - d)).sqrt() <= HUE
}

/// Whether `own` is a blend of the `paper` and the `thing`.
fn is_blend(paper: Colour, own: Colour, thing: Colour) -> bool {
    apart(paper, own) + apart(own, thing) <= BLEND * apart(paper, thing)
}

/// Makes the pixels `at` of `all` `is`.
fn put(all: &mut [bool], at: &[usize], is: bool) {
    for at in at {
        if let Some(one) = all.get_mut(*at) {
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
pub(super) struct Grid {
    pub width: usize,
    pub height: usize,
}

impl Grid {
    /// Whether the pixel `at` is at the picture's edge.
    fn is_edge(self, at: usize) -> bool {
        let (row, column) = (at / self.width.max(1), at % self.width.max(1));
        row == 0 || row + 1 == self.height || column == 0 || column + 1 == self.width
    }

    /// The pixels beside `at`: to its left and right, above and below.
    pub fn beside(self, at: usize) -> impl Iterator<Item = usize> {
        let column = at % self.width.max(1);
        let below = Some(at + self.width).filter(|below| *below < self.width * self.height);
        [(column > 0).then(|| at - 1), (column + 1 < self.width).then_some(at + 1), at.checked_sub(self.width), below].into_iter().flatten()
    }

    /// The colour of the paper round the picture: the median of its edge, when that is light and enough of the edge is of it.
    fn paper(self, colours: &[Option<Colour>]) -> Option<Colour> {
        let edge: Vec<Option<Colour>> = (0..colours.len()).filter(|at| self.is_edge(*at)).map(|at| of(colours, at)).collect();
        let known: Vec<Colour> = edge.iter().copied().flatten().collect();
        let paper = median(&known)?;
        let near = known.iter().filter(|colour| is_near(**colour, paper)).count();
        let all_round = is_share(near, edge.len(), SHARE) || (is_share(near, edge.len(), CORNERED) && self.is_cornered(colours, paper));
        (is_white(paper) && all_round).then_some(paper)
    }

    /// Whether the `paper` lies in all 4 corners of the picture.
    fn is_cornered(self, colours: &[Option<Colour>], paper: Colour) -> bool {
        let near = |row: usize, column: usize| of(colours, row * self.width + column).is_some_and(|colour| is_near(colour, paper));
        let (Some(foot), Some(right)) = (self.height.checked_sub(CORNER), self.width.checked_sub(CORNER)) else { return false };
        [0, foot + CORNER - 1].into_iter().all(|row| (0..CORNER).chain(right..self.width).all(|column| near(row, column)))
            && [0, right + CORNER - 1].into_iter().all(|column| (0..CORNER).chain(foot..self.height).all(|row| near(row, column)))
    }

    /// Whether each pixel is of the `paper`, reached from the edge; nothing when too little of what has its colour is.
    fn reached(self, colours: &[Option<Colour>], paper: Colour) -> Option<Vec<bool>> {
        let shade = |at: usize| of(colours, at).filter(|colour| is_shade(*colour, paper));
        let is_paper =
            |at: usize| shade(at).is_some_and(|own| self.beside(at).all(|other| of(colours, other).is_some_and(|other| apart(own, other) <= STEP)));
        let mut gone = vec![false; colours.len()];
        let reached = self.spread((0..colours.len()).filter(|at| self.is_edge(*at)), &mut gone, is_paper).len();
        let near = colours.iter().flatten().filter(|colour| is_near(**colour, paper)).count();
        if !is_share(reached, near, REACHED) {
            return None;
        }
        let from = |at: usize, own: Colour| {
            self.beside(at)
                .filter(|other| gone.get(*other) == Some(&true))
                .filter_map(|other| of(colours, other))
                .any(|other| apart(own, other) <= LAST)
        };
        let last: Vec<usize> = (0..colours.len()).filter(|at| shade(*at).is_some_and(|own| from(*at, own))).collect();
        put(&mut gone, &last, true);
        Some(gone)
    }

    /// Leaves of what isn't `gone` the pieces with [`LEAST`] pixels or more that `is_thing` holds for: the others are grains of
    /// the paper, and gone too. Whether any is left.
    fn keep_things(self, gone: &mut [bool], is_thing: impl Fn(usize) -> bool) -> bool {
        let mut seen = gone.to_vec();
        let mut any = false;
        for start in 0..gone.len() {
            let piece = self.spread(std::iter::once(start), &mut seen, |_| true);
            if piece.iter().filter(|at| is_thing(**at)).count() >= LEAST {
                any = true;
            } else {
                put(gone, &piece, true);
            }
        }
        any
    }

    /// The pixels joined to those of `from` at their sides that aren't `seen` and that `is` holds for, now seen.
    pub fn spread(self, from: impl Iterator<Item = usize>, seen: &mut [bool], is: impl Fn(usize) -> bool) -> Vec<usize> {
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

    /// `these` and all that lies within `reach` pixels of one of them.
    pub fn grown(self, these: &[bool], reach: usize) -> Vec<bool> {
        let mut grown = vec![false; these.len()];
        // Each row, up to `reach` above and below, by as far across as the circle is there.
        for row in 0..=2 * reach {
            let down = row.abs_diff(reach);
            let across = whole(number((reach * reach + reach / 2).saturating_sub(down * down)).sqrt());
            for y in (0..self.height).filter(|y| (reach..self.height + reach).contains(&(y + row))) {
                let from = (y + row - reach) * self.width;
                let mut left = 0;
                let line = these.iter().skip(from).take(self.width);
                for (x, _) in line.enumerate().filter(|(_, one)| **one) {
                    let start = left.max(x.saturating_sub(across));
                    let end = (x + across + 1).min(self.width);
                    if let Some(span) = grown.get_mut(y * self.width + start..y * self.width + end.max(start)) {
                        span.fill(true);
                    }
                    left = end;
                }
            }
        }
        grown
    }

    /// `these` without what a circle `reach` pixels round doesn't fit into.
    pub fn opened(self, these: &[bool], reach: usize) -> Vec<bool> {
        let not = |these: &[bool]| these.iter().map(|one| !one).collect::<Vec<bool>>();
        self.grown(&not(&self.grown(&not(these), reach)), reach)
    }

    /// The pixels `is` holds for but those of strips no wider than twice [`STRIP`].
    fn wide(self, is: &[bool]) -> Vec<usize> {
        let mut core = is.to_vec();
        let not: Vec<bool> = is.iter().map(|is| !is).collect();
        put(&mut core, &self.rings(&not, |_| true, STRIP).concat(), false);
        let round = self.rings(&core, |at| is.get(at) == Some(&true), STRIP).concat();
        put(&mut core, &round, true);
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
                if is_blend(paper, own, thing)
                    && let Some(takes) = takes.get_mut(*at)
                {
                    *takes = Some(from);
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

#[cfg(test)]
mod tests;
