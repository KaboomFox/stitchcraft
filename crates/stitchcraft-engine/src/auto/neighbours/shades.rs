//! Small letters drawn in 2 shades, a hairline of one round strokes of the other, sewn whole in one thread
//! (`REQ-AUTO-277`, `docs/src/design/image-to-embroidery.md` › Small letters drawn in 2 shades).
//!
//! **Why.** A letter with a darker line round it traces as 2 colours. In a small letter each is narrower than a thread, and the trace
//! breaks both into scraps. The scraps too small to sew merged into the ground round the letter, and a `P` lost its bowl: a badge
//! read "SULLLY" for "SUPPLY". The scraps left sewed one over the other, twice as thick.
//!
//! **What is a letter.** Thin parts that touch, in shades nearer each other than the ground they lie on, one of them no wider than a
//! thread covers. A detail of a drawing is all that as well. So a letter lies on its ground nearly all round, and stands in a word.
//!
//! The smallest letters with a line round them sew without it ([`inside`]).

mod inside;

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, Code, Diagnostic, Meter};
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::{Lab, ciede2000};

use super::lines::merges;
use super::paper::Cleared;
use super::specks::shared;
use super::{Failed, TOUCHING, envelope, joined, near, parts_of};
use crate::auto::openings::{LETTERS, mean_width, together};
use crate::auto::{AutoParams, outline};
use crate::design::{Design, Element, FillRule, Shape};
use crate::generate::trim_or_stop_left_out;
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops;

/// The widest part on average, in millimetres, that may be a shade of a small letter.
const THIN: f64 = 0.8;
/// The widest strokes of a letter on average, in millimetres, its shades together: there is no room for 2 threads side by side.
const STROKE: f64 = 1.2;
/// A part no wider than this on average, in millimetres, can't show its own colour: a thread is wider.
const HAIR: f64 = 0.35;
/// How many times as far from the ground as from each other 2 shades of a letter are, at the least.
const APART: f64 = 2.0;
/// The shorter side of a small letter, or of a few that touch, in millimetres at the most.
const LARGEST: f64 = 9.0;
/// The least share of what lies along a letter that is its ground.
const ALONE: f64 = 0.8;
/// What a letter lies on where no area touches it: bare cloth, taken as white.
const CLOTH: Rgb = Rgb::new(255, 255, 255);

/// A connected part of an area.
struct Piece<'d> {
    /// The place in the design of the shape it is a part of.
    shape: usize,
    element: &'d Element,
    part: Polygon,
    bounds: Envelope,
    /// The mean width of its strokes, without end for a part that may not be a letter's.
    width: f64,
    /// Whether its shape's thin parts merge into their neighbours (`super::lines`).
    merges: bool,
}

/// A letter in 2 shades or more, whole.
struct Letter {
    /// Its pieces, by their places.
    pieces: Vec<usize>,
    whole: Vec<Polygon>,
    bounds: Envelope,
    ground: Rgb,
    /// Whether its strokes are wider than [`STROKE`].
    wide: bool,
}

/// The parts of a design's areas, and what lies along the thin ones.
struct Pieces<'d> {
    all: Vec<Piece<'d>>,
    /// Which pieces touch each thin one, and along how many millimetres.
    beside: BTreeMap<usize, Vec<(usize, f64)>>,
}

/// `design` with the small letters drawn in 2 shades in one, where the settings of their shapes, `rules`, ask for it. `SC-I0936` says so.
pub(in crate::auto) fn whole(design: &Design, rules: &[Option<AutoParams>], budget: &Budget) -> Cleared {
    let as_it_is = |said| Cleared::untouched(design, said);
    match found(design, rules, &mut budget.meter()) {
        Ok(Some(whole)) => whole,
        Ok(None) => as_it_is(Vec::new()),
        Err(failed) => {
            let consequence = "each shade sews as it is drawn";
            as_it_is(vec![failed.said_of_all(Code::AutoLetterShades, "the small letters drawn in 2 shades", consequence, budget.max_work)])
        }
    }
}

/// [`whole`], with `meter`'s work; `None` where there is no such letter.
fn found(design: &Design, rules: &[Option<AutoParams>], meter: &mut Meter) -> Result<Option<Cleared>, Failed> {
    let pieces = Pieces::of(design, rules, meter)?;
    // The pieces that leave their shapes, what each shape gets, and those that change their thread.
    let mut gone: BTreeSet<usize> = BTreeSet::new();
    let mut gets: BTreeMap<usize, Vec<Polygon>> = BTreeMap::new();
    let mut dyed: BTreeMap<usize, usize> = BTreeMap::new();
    let (mut bare, mut letters) = (0, 0);
    let mut others = Vec::new();
    for word in pieces.words(pieces.letters(meter)?, meter)? {
        let Some(lines) = pieces.lines(&word, &gone, meter)? else {
            others.extend(word.into_iter().filter(|letter| !letter.wide));
            continue;
        };
        bare += word.len();
        if let Some((ground, parts)) = lines.ground {
            gets.entry(ground).or_default().extend(parts);
        }
        gone.extend(lines.gone);
    }
    for word in &pieces.words(others, meter)? {
        let Some((home, others)) = pieces.shade(word) else { continue };
        let lone = pieces.lone(word, &others, &gone, meter)?;
        letters += word.len() + lone.len();
        let whole = word.iter().map(|letter| (&letter.pieces[..], letter.whole.clone()));
        let alone = lone.iter().filter_map(|at| Some((std::slice::from_ref(at), vec![pieces.all.get(*at)?.part.clone()])));
        for (own, parts) in whole.chain(alone) {
            // Each letter stays a shape of its own where it can: the shapes sew in the order of the word.
            let place = pieces.place(own, home);
            dyed.insert(place, home);
            gets.entry(place).or_default().extend(parts);
            gone.extend(own);
        }
    }
    if gone.is_empty() {
        return Ok(None);
    }
    for piece in gone.iter().filter_map(|at| pieces.all.get(*at)) {
        gets.entry(piece.shape).or_default();
    }
    for (_, piece) in pieces.all.iter().enumerate().filter(|(at, _)| !gone.contains(at)) {
        if let Some(parts) = gets.get_mut(&piece.shape) {
            parts.push(piece.part.clone());
        }
    }
    let left = |(at, element): (usize, &Element)| match gets.get(&at) {
        None => Some((element.clone(), at)),
        Some(parts) if parts.is_empty() => None,
        Some(parts) => {
            let shape = Shape::Fill { path: outline(parts), rule: FillRule::NonZero, gradient: None };
            let thread = dyed.get(&at).and_then(|home| design.elements().get(*home)).unwrap_or(element).thread.clone();
            Some((Element { shape, thread, ..element.clone() }, at))
        }
    };
    let (elements, kept): (Vec<Element>, Vec<usize>) = design.elements().iter().enumerate().filter_map(left).unzip();
    // The shapes left were a design's, so they are one.
    let Ok(design) = design.with_elements(elements) else { return Err(Failed::Unjoined) };
    Ok(Some(Cleared::left(design, kept, said(bare, letters))))
}

/// `SC-I0936`: `bare` letters sew without the line round them, and `letters` in one thread each.
fn said(bare: usize, letters: usize) -> Vec<Diagnostic> {
    let without = format!(
        "{bare} small letters drawn with a thin line round them sew without it: the line is narrower than a thread, and would close the letters' openings."
    );
    let whole = format!(
        "{letters} small letters drawn in 2 shades of a colour sew in the one that stands out most: each shade is narrower than a thread, and parts of the letters would be lost."
    );
    let said = [(bare, without), (letters, whole)].into_iter().filter(|(count, _)| *count > 0);
    said.map(|(_, message)| Diagnostic::new(Code::AutoLetterShades, message)).collect()
}

/// The parts of `element`, the shape at the place `shape`; none when it is no area or its region can't be built.
fn pieces_of<'d>(shape: usize, element: &'d Element, rules: Option<&AutoParams>, meter: &mut Meter) -> Result<Vec<Piece<'d>>, Failed> {
    let Shape::Fill { path, rule, .. } = &element.shape else { return Ok(Vec::new()) };
    let Ok(parts) = parts_of(path, *rule, meter)? else { return Ok(Vec::new()) };
    let merges = rules.is_some_and(merges);
    let piece = |part: Polygon| Piece { shape, element, bounds: Envelope::of(&part.outline), width: mean_width(&part), merges, part };
    Ok(parts.into_iter().map(piece).collect())
}

/// Those of `colours` that are a shade of a letter with another of them, on bare cloth or on a colour of `design`: twice as far from it as
/// from each other. A unit of `meter` for each 2 colours and each ground compared.
fn paired(colours: impl Iterator<Item = Rgb>, design: &Design, meter: &mut Meter) -> Result<BTreeSet<Rgb>, Failed> {
    let colours: BTreeSet<Rgb> = colours.collect();
    let grounds: BTreeSet<Rgb> = design.elements().iter().map(|element| element.thread.color).chain([CLOTH]).collect();
    let mut paired = BTreeSet::new();
    for a in &colours {
        for b in colours.range(..*a) {
            meter.charge(grounds.len() as u64)?;
            let apart = APART * off(*a, *b);
            if grounds.iter().any(|on| off(*a, *on).min(off(*b, *on)) >= apart) {
                paired.extend([*a, *b]);
            }
        }
    }
    Ok(paired)
}

/// `parts` in one, grown and shrunk again: the slits that a trace leaves between 2 shades close.
fn closed(parts: &[Polygon], meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    joined(ops::buffered(&joined(ops::buffered(parts, TOUCHING / 2.0, meter))?, -TOUCHING / 2.0, meter))
}

/// How far apart 2 colours look (CIEDE2000).
fn off(a: Rgb, b: Rgb) -> f64 {
    ciede2000(Lab::from_rgb(a), Lab::from_rgb(b))
}

impl<'d> Pieces<'d> {
    /// The parts of `design`'s areas. Only those of the automatic ones whose settings, `rules`, ask for whole letters may be a letter's,
    /// and none of an area with a gradient, or with a trim or a stop after it. An area whose region can't be built isn't looked at. A
    /// design whose colours or whose thin parts make no word has none, and costs next to nothing.
    fn of(design: &'d Design, rules: &[Option<AutoParams>], meter: &mut Meter) -> Result<Self, Failed> {
        let none = Pieces { all: Vec::new(), beside: BTreeMap::new() };
        let asks = |element: &Element, rules: &Option<AutoParams>| {
            matches!(element.shape, Shape::Fill { gradient: None, .. })
                && rules.as_ref().is_some_and(|rules| rules.auto_whole_letters)
                && trim_or_stop_left_out(element).is_none()
        };
        let of = |ask: bool| design.elements().iter().zip(rules).enumerate().filter(move |(_, (element, rules))| asks(element, rules) == ask);
        let paired = paired(of(true).map(|(_, (element, _))| element.thread.color), design, meter)?;
        let may = |element: &Element| paired.contains(&element.thread.color);
        let mut all: Vec<Piece<'d>> = Vec::new();
        for (shape, (element, rules)) in of(true).filter(|(_, (element, _))| may(element)) {
            all.extend(pieces_of(shape, element, rules.as_ref(), meter)?);
        }
        if all.iter().filter(|piece| piece.width <= HAIR).count() < LETTERS {
            return Ok(none);
        }
        // What can't be a letter's is still what the letters lie on.
        for (shape, (element, rules)) in of(true).filter(|(_, (element, _))| !may(element)) {
            all.extend(pieces_of(shape, element, rules.as_ref(), meter)?);
        }
        for (shape, (element, rules)) in of(false) {
            all.extend(pieces_of(shape, element, rules.as_ref(), meter)?.into_iter().map(|piece| Piece { width: f64::INFINITY, ..piece }));
        }
        all.sort_by_key(|piece| piece.shape);
        let mut beside: BTreeMap<usize, Vec<(usize, f64)>> = BTreeMap::new();
        for (at, piece) in all.iter().enumerate().filter(|(_, piece)| piece.width <= THIN) {
            let zone = joined(ops::buffered(std::slice::from_ref(&piece.part), TOUCHING, meter))?;
            let Some(bounds) = envelope(&zone) else { continue };
            let mut touching = Vec::new();
            for (other, next) in all.iter().enumerate().filter(|(other, _)| *other != at) {
                meter.charge(1)?;
                if near(&next.bounds, 0.0, &bounds) {
                    let along = shared(std::slice::from_ref(&next.part), &zone, &bounds, meter)?;
                    if along > TOUCHING {
                        touching.push((other, along));
                    }
                }
            }
            beside.insert(at, touching);
        }
        Ok(Pieces { all, beside })
    }

    fn rgb(&self, at: usize) -> Option<Rgb> {
        self.all.get(at).map(|piece| piece.element.thread.color)
    }

    /// The ground of the pieces `these`: the colour of the wide areas that lie along most of them, and its share of all that lies
    /// along them. A hole of a letter shows the ground too, however small.
    fn ground(&self, these: &[usize]) -> (Rgb, f64) {
        let (mut wide, mut every): (BTreeMap<Rgb, f64>, BTreeMap<Rgb, f64>) = Default::default();
        for (other, along) in these.iter().filter_map(|at| self.beside.get(at)).flatten().filter(|(other, _)| !these.contains(other)) {
            let Some(next) = self.all.get(*other) else { continue };
            *every.entry(next.element.thread.color).or_default() += along;
            if next.width > THIN {
                *wide.entry(next.element.thread.color).or_default() += along;
            }
        }
        let all: f64 = every.values().sum();
        let most = wide.into_iter().max_by(|a, b| a.1.total_cmp(&b.1));
        most.map_or((CLOTH, 1.0), |(rgb, _)| (rgb, every.get(&rgb).map_or(0.0, |along| along / all)))
    }

    /// Whether the piece `b` is another shade of the letter that the pieces `letter` are of, one of which, `a`, it touches. The letter's own
    /// hole may be too thin to be its ground, so it goes by all that lies along the letter.
    fn shades(&self, a: usize, b: usize, letter: &[usize]) -> bool {
        let (Some(one), Some(other)) = (self.all.get(a), self.all.get(b)) else { return false };
        let (first, second) = (one.element.thread.color, other.element.thread.color);
        if other.width > THIN || first == second || one.element.params != other.element.params {
            return false;
        }
        let (on, _) = self.ground(&[letter, &[b]].concat());
        off(first, on).min(off(second, on)) >= APART * off(first, second)
    }

    /// The small letters in 2 shades, those that stand in no word as well.
    fn letters(&self, meter: &mut Meter) -> Result<Vec<Letter>, Failed> {
        let mut seen: BTreeSet<usize> = BTreeSet::new();
        let mut letters = Vec::new();
        for (hair, _) in self.all.iter().enumerate().filter(|(_, piece)| piece.width <= HAIR) {
            if !seen.insert(hair) {
                continue;
            }
            let mut pieces = vec![hair];
            let mut looked = 0;
            while let Some(&here) = pieces.get(looked) {
                looked += 1;
                for (other, _) in self.beside.get(&here).into_iter().flatten() {
                    meter.charge(1)?;
                    if !seen.contains(other) && self.shades(here, *other, &pieces) {
                        seen.insert(*other);
                        pieces.push(*other);
                    }
                }
            }
            if pieces.len() > 1 {
                letters.extend(self.letter(pieces, meter)?);
            }
        }
        Ok(letters)
    }

    /// The letter that `pieces` make, when they are as small as one and lie on one ground.
    fn letter(&self, pieces: Vec<usize>, meter: &mut Meter) -> Result<Option<Letter>, Failed> {
        let parts: Vec<Polygon> = pieces.iter().filter_map(|at| self.all.get(*at)).map(|piece| piece.part.clone()).collect();
        // Left open, the letter was a bundle of thin lines, and merged into its ground.
        let whole = closed(&parts, meter)?;
        let Some(bounds) = envelope(&whole) else { return Ok(None) };
        let edges: f64 = whole.iter().map(|part| 2.0 * part.area() / mean_width(part)).sum();
        let small = (bounds.max_x - bounds.min_x).min(bounds.max_y - bounds.min_y) <= LARGEST;
        let (ground, share) = self.ground(&pieces);
        let wide = 2.0 * ops::area_of(&whole) > STROKE * edges;
        Ok((small && share >= ALONE).then_some(Letter { pieces, whole, bounds, ground, wide }))
    }

    /// Whether the letters `a` and `b` stand in one word: near each other, on one ground, with a shade in common.
    fn of_a_word(&self, a: &Letter, b: &Letter) -> bool {
        let shades = |letter: &Letter| -> BTreeSet<Rgb> { letter.pieces.iter().filter_map(|at| self.rgb(*at)).collect() };
        a.ground == b.ground && together(&a.bounds, &b.bounds) && !shades(a).is_disjoint(&shades(b))
    }

    /// `letters` in words of [`LETTERS`] or more. One alone is a detail of a drawing far more often than a letter.
    fn words(&self, letters: Vec<Letter>, meter: &mut Meter) -> Result<Vec<Vec<Letter>>, Failed> {
        let mut left = letters;
        let mut words = Vec::new();
        while let Some(first) = left.pop() {
            let mut word = vec![first];
            let mut looked = 0;
            while let Some(here) = word.get(looked) {
                looked += 1;
                meter.charge(left.len() as u64)?;
                let next: Vec<Letter> = left.extract_if(.., |other| self.of_a_word(here, other)).collect();
                word.extend(next);
            }
            if word.len() >= LETTERS {
                words.push(word);
            }
        }
        Ok(words)
    }

    /// The shape that `word` sews with, the one with most of the word in the shade that stands out most from its ground, and the word's
    /// other shades.
    fn shade(&self, word: &[Letter]) -> Option<(usize, BTreeSet<Rgb>)> {
        let ground = word.first()?.ground;
        let mut others: BTreeSet<Rgb> = word.iter().flat_map(|letter| &letter.pieces).filter_map(|at| self.rgb(*at)).collect();
        let most = others.iter().copied().max_by(|a, b| off(*a, ground).total_cmp(&off(*b, ground)))?;
        others.remove(&most);
        let mut homes: BTreeMap<usize, f64> = BTreeMap::new();
        for piece in word.iter().flat_map(|letter| &letter.pieces).filter_map(|at| self.all.get(*at)) {
            if piece.element.thread.color == most {
                *homes.entry(piece.shape).or_default() += piece.part.area();
            }
        }
        homes.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|(home, _)| (home, others))
    }

    /// The shape that a letter of the pieces `own` sews as, in a word that sews in the thread of the shape `home`: the one with most of the
    /// letter in that thread, or one that is all the letter's. A letter without either joins `home`.
    fn place(&self, own: &[usize], home: usize) -> usize {
        let thread = self.all.iter().find(|piece| piece.shape == home).map(|piece| piece.element.thread.color);
        let all_its = |shape: usize| self.all.iter().enumerate().all(|(at, piece)| piece.shape != shape || own.contains(&at));
        let mine = || own.iter().filter_map(|at| self.all.get(*at));
        let largest = |a: &&Piece<'_>, b: &&Piece<'_>| a.part.area().total_cmp(&b.part.area());
        let same = mine().filter(|piece| Some(piece.element.thread.color) == thread).max_by(largest);
        same.or_else(|| mine().filter(|piece| all_its(piece.shape)).max_by(largest)).map_or(home, |piece| piece.shape)
    }

    /// The letters of `word` drawn in one of its `others` shades alone, by their places, those already `gone` to a word left out.
    fn lone(&self, word: &[Letter], others: &BTreeSet<Rgb>, gone: &BTreeSet<usize>, meter: &mut Meter) -> Result<Vec<usize>, Failed> {
        let Some(first) = word.first() else { return Ok(Vec::new()) };
        let Some(like) = first.pieces.first().and_then(|at| self.all.get(*at)) else { return Ok(Vec::new()) };
        let own: BTreeSet<usize> = word.iter().flat_map(|letter| &letter.pieces).copied().collect();
        let may = |at: usize, piece: &Piece<'_>| {
            piece.width <= THIN
                && others.contains(&piece.element.thread.color)
                && piece.element.params == like.element.params
                && !own.contains(&at)
                && !gone.contains(&at)
                && self.ground(&[at]).0 == first.ground
        };
        let mut left: Vec<(usize, Envelope)> =
            self.all.iter().enumerate().filter(|(at, piece)| may(*at, piece)).map(|(at, piece)| (at, piece.bounds)).collect();
        let mut near: Vec<Envelope> = word.iter().map(|letter| letter.bounds).collect();
        let mut lone = Vec::new();
        while let Some(here) = near.pop() {
            meter.charge(left.len() as u64)?;
            for (at, bounds) in left.extract_if(.., |(_, bounds)| together(&here, bounds)) {
                lone.push(at);
                near.push(bounds);
            }
        }
        Ok(lone)
    }
}

#[cfg(test)]
mod tests;
