//! The thin letters of a picture and the dots of its letters, kept (`REQ-AUTO-255`,
//! `docs/src/design/image-to-embroidery.md` › Thin letters and the dots of letters).
//!
//! **Why.** A part smaller than its area's smallest area is a speck: it merges into the area beside it, or is left out.
//! That is right for the scraps of a trace, and wrong for writing. The `I` of a light word 3 mm high and the dot of a
//! small `i` are smaller than any useful bound, and a word without them reads as another word. How large a part is can't
//! tell the two apart. Where it stands can: a letter's piece stands in a word.
//!
//! **The rule.** [`found`] looks at the parts of every automatic area once the layers are flattened. A word is 3 or more
//! parts of one thread that stand together ([`together`]), 2 or more of them no specks. A speck is a letter's piece when it
//! is one of a word's parts, or lies nearer to a letter of a word than half that one's height ([`by`]), or stands between 2
//! letters of words with a space on each side ([`Pieces::between`]), as a colon does. It is at least half
//! as wide as that letter's strokes ([`as_wide`]), since a dot is as wide as its stem and a scrap along an edge is thinner.
//!
//! **On a ground.** A speck that touches a larger part is most often dirt: the soft edge of a shape saved as a JPEG file
//! traces into hundreds of scraps along it. So such a speck is a letter's piece only where one ground holds most of its
//! edge ([`ON_GROUND`]), and only beside a letter that lies on the same ground ([`Pieces::lies`]). The colour inside an `o`
//! lies in the letter itself. The speck is as wide as half a thread, and the word has more letters than specks: scraps
//! come in crowds, and hold each other up as a word would.
//!
//! **What can be seen.** A letter stands off the colour it lies on by [`STANDS`] at the least.
//!
//! A shape all of whose specks are letters' pieces has no smallest area from then on ([`Letters::shapes`]), and the layers
//! are flattened again, so that the ground lies whole under a dot as it does under its letter. The marks
//! (`super::marks`) keep the pieces of any other shape. `super::letter_marks` sews each beside its letter.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, Code, Diagnostic, Exhausted, Meter};
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::{Lab, ciede2000};

use super::AutoParams;
use super::feet::places;
use super::neighbours::{Flattened, TOUCHING, apart, near, parts_of, speck};
use super::openings::{mean_width, size, together};
use crate::design::Shape;
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::stroke::distance_to_segment;

/// How many parts a word has at the least, a speck that stands in it among them.
const PARTS: usize = 3;
/// How many of them are no specks, at the least.
const LARGER: usize = 2;
/// How near to a letter a speck beside it lies, as a share of the letter's height: a dot stands off its stem by a fifth to
/// a third of it.
const BESIDE: f64 = 0.5;
/// How near to a letter on each side of it a speck between 2 of them lies, as a share of the letter's height: a colon or a
/// dash between 2 words has a space on each side.
const BETWEEN: f64 = 1.0;
/// The most of the cosine of the angle at a speck between the middles of 2 letters for it to stand between them: 120°, as
/// the lower dot of a colon stands lower than the middles of its letters.
const ACROSS: f64 = -0.5;
/// How wide a speck is at the least, as a share of the mean width of the strokes of its letter.
const AS_WIDE: f64 = 0.5;
/// The share of a speck's edge that lies on one ground, at the least.
const ON_GROUND: f64 = 0.8;
/// How wide a speck on a ground is at the least, in millimetres: half a thread. The soft edge of a shape traces narrower.
const WIDTH_ON_GROUND: f64 = 0.2;
/// How far the colour of a letter lies from that of its ground at the least (CIEDE2000). The letters'
/// pieces of the clean pictures measured lie 7.7 or more from their ground, and the scraps under the bound 6.8 or less.
const STANDS: f64 = 7.0;
/// How far apart the points of an outline are at which it is looked at, in millimetres.
const LOOKED: f64 = 0.05;

/// The letters' pieces of a picture.
#[derive(Clone, Debug, Default)]
pub(crate) struct Letters {
    /// The bounds of each speck that is a letter's piece.
    pub(super) kept: Vec<Envelope>,
    /// The bounds of the letters that they go with.
    pub(super) beside: Vec<Envelope>,
    /// The places in the design of the shapes that have specks, all of them letters' pieces.
    pub(super) shapes: BTreeSet<usize>,
}

impl Letters {
    /// Takes the smallest area from the `rules` of each shape whose specks are all letters' pieces.
    pub(super) fn keep(&self, rules: &mut [Option<AutoParams>]) {
        for (at, rules) in rules.iter_mut().enumerate() {
            if let Some(rules) = rules.as_mut().filter(|_| self.shapes.contains(&at)) {
                rules.auto_min_area_mm2 = 0.0;
            }
        }
    }
}

/// What is said when finding the letters' pieces needs more work than `budget`.
pub(super) fn unfound(budget: &Budget) -> Diagnostic {
    let work = budget.max_work;
    let message = format!(
        "Finding which small parts are pieces of letters needed more than the work budget of {work} units, so each is merged or left out by its size alone."
    );
    Diagnostic::new(Code::AutoSpeck, message)
}

/// A part of an automatic area.
struct Piece {
    /// The place in the design of its shape.
    at: usize,
    colour: Rgb,
    bounds: Envelope,
    area: Polygon,
    speck: bool,
    /// Whether its shape has `auto_keep_letters` on.
    asks: bool,
}

impl Piece {
    /// Whether it may be kept: a speck of a shape that asks for it.
    fn may(&self) -> bool {
        self.speck && self.asks
    }
}

/// The word that a piece stands in.
#[derive(Clone, Copy, Default)]
struct Word {
    /// A number of its own.
    number: usize,
    /// How many pieces stand in it.
    parts: usize,
    /// How many of them are no specks.
    larger: usize,
}

/// What a speck lies on.
#[derive(Debug, PartialEq)]
enum Ground {
    /// It touches no larger part.
    Cloth,
    /// The larger part at this place holds most of its edge, and it stands off that one's colour.
    On(usize),
    /// Anything else: it merges into a part that it touches.
    Mixed,
}

/// The parts of the automatic areas, in paint order, and the word that each stands in.
struct Pieces {
    all: Vec<Piece>,
    /// The word of each piece.
    words: BTreeMap<usize, Word>,
    /// Whether a piece lies on another, by their places, as found so far.
    lies: BTreeMap<(usize, usize), bool>,
    /// Whether a piece stands off its ground, as found so far.
    stands: BTreeMap<usize, bool>,
}

/// The letters' pieces among the parts of `layers`, whose shapes have the settings `rules`, with `meter`'s work: a unit for
/// each pair of parts looked at, and for each point and side of 2 that are measured against each other.
pub(super) fn found(layers: &Flattened<'_>, rules: &[Option<AutoParams>], meter: &mut Meter) -> Result<Letters, Exhausted> {
    let mut all = Vec::new();
    for (index, element) in &layers.elements {
        let (true, Some(rules), Shape::Fill { path, rule, .. }) = (element.automatic, rules.get(*index).and_then(Option::as_ref), &element.shape)
        else {
            continue;
        };
        // A region that can't be joined is said where it is digitized.
        for area in parts_of(path, *rule, meter)?.unwrap_or_default() {
            let speck = speck(area.area(), rules.auto_min_area_mm2);
            let bounds = Envelope::of(&area.outline);
            all.push(Piece { at: *index, colour: element.thread.color, bounds, area, speck, asks: rules.auto_keep_letters });
        }
    }
    let mut found = Letters::default();
    let specks: Vec<usize> = all.iter().enumerate().filter(|(_, piece)| piece.may()).map(|(at, _)| at).collect();
    if specks.is_empty() {
        return Ok(found);
    }
    let mut pieces = Pieces::of(all, meter)?;
    let (mut kept, mut beside) = (BTreeSet::new(), BTreeSet::new());
    for at in specks {
        let letters = pieces.letters(at, meter)?;
        if !letters.is_empty() {
            kept.insert(at);
            beside.extend(letters);
        }
    }
    let bounds = |at: &usize| pieces.all.get(*at).map(|piece| piece.bounds);
    (found.kept, found.beside) = (kept.iter().filter_map(bounds).collect(), beside.iter().filter_map(bounds).collect());
    let left: BTreeSet<usize> =
        pieces.all.iter().enumerate().filter(|(at, piece)| piece.speck && !kept.contains(at)).map(|(_, piece)| piece.at).collect();
    let shapes = pieces.all.iter().enumerate().filter(|(at, _)| kept.contains(at)).map(|(_, piece)| piece.at);
    found.shapes = shapes.filter(|shape| !left.contains(shape)).collect();
    Ok(found)
}

impl Pieces {
    /// `all` in words: those of one thread that stand together, a line or several lines of them.
    fn of(all: Vec<Piece>, meter: &mut Meter) -> Result<Pieces, Exhausted> {
        let mut left: Vec<(usize, &Piece)> = all.iter().enumerate().collect();
        let mut words = BTreeMap::new();
        while let Some(first) = left.pop() {
            let mut members = vec![first];
            let mut looked = 0;
            while let Some(&(_, here)) = members.get(looked) {
                looked += 1;
                meter.charge(count(left.len()))?;
                members.extend(left.extract_if(.., |(_, other)| other.colour == here.colour && together(&here.bounds, &other.bounds)));
            }
            let larger = members.iter().filter(|(_, piece)| !piece.speck).count();
            let word = Word { number: first.0, parts: members.len(), larger };
            words.extend(members.iter().map(|(at, _)| (*at, word)));
        }
        Ok(Pieces { all, words, lies: BTreeMap::new(), stands: BTreeMap::new() })
    }

    /// The word of the piece at `at`.
    fn word(&self, at: usize) -> Word {
        self.words.get(&at).copied().unwrap_or_default()
    }

    /// The letters that the speck at `at` goes with, by their places: none when it is no letter's piece.
    fn letters(&mut self, at: usize, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let mut letters = Vec::new();
        let Some(piece) = self.all.get(at) else { return Ok(letters) };
        meter.charge(count(self.all.len()))?;
        let beside = |other: &Piece| other.colour == piece.colour && near(&piece.bounds, size(&other.bounds), &other.bounds);
        let candidates: Vec<usize> =
            (0..self.all.len()).filter(|&other| other != at && self.writes(other) && self.all.get(other).is_some_and(beside)).collect();
        let between = self.between(at, &candidates, meter)?;
        // Most specks of a photo have no word near them, and nothing more is measured of them.
        if candidates.is_empty() {
            return Ok(letters);
        }
        let width = width(&piece.area, meter)?;
        let ground = match self.ground(at, meter)? {
            Ground::Cloth => None,
            Ground::On(ground) if width >= WIDTH_ON_GROUND => Some(ground),
            Ground::On(_) | Ground::Mixed => return Ok(letters),
        };
        for letter in candidates {
            if !self.goes_with(at, width, (letter, between.contains(&letter)), meter)? {
                continue;
            }
            let shares = match ground {
                Some(ground) => !self.crowded(letter) && self.lies(letter, ground, meter)?,
                None => true,
            };
            if shares && self.stands(letter, meter)? {
                letters.push(letter);
            }
        }
        Ok(letters)
    }

    /// Those of `letters`, no specks, that the speck at `at` stands between: each nearer to it than [`BETWEEN`] of its height,
    /// with another of them [`ACROSS`] the speck. A unit of `meter`'s work for each pair of them.
    fn between(&self, at: usize, letters: &[usize], meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let Some(piece) = self.all.get(at) else { return Ok(Vec::new()) };
        let middle = |of: &Envelope| ((of.min_x + of.max_x) / 2.0, (of.min_y + of.max_y) / 2.0);
        let here = middle(&piece.bounds);
        let mut sides = Vec::new();
        for &letter in letters {
            let Some(other) = self.all.get(letter).filter(|other| !other.speck) else { continue };
            if apart(&piece.area, &other.area, meter)? <= BETWEEN * height(other) {
                let there = middle(&other.bounds);
                sides.push((letter, (there.0 - here.0, there.1 - here.1)));
            }
        }
        meter.charge(count(sides.len()).saturating_mul(count(sides.len())))?;
        let long = |(x, y): (f64, f64)| (x * x + y * y).sqrt();
        let across = |a: (f64, f64), b: (f64, f64)| a.0 * b.0 + a.1 * b.1 <= ACROSS * long(a) * long(b);
        Ok(sides.iter().filter(|(_, a)| sides.iter().any(|(_, b)| across(*a, *b))).map(|(letter, _)| *letter).collect())
    }

    /// Whether the piece at `at` stands in a word.
    fn writes(&self, at: usize) -> bool {
        let Word { parts, larger, .. } = self.word(at);
        parts >= PARTS && larger >= LARGER
    }

    /// Whether as many of the word of the piece at `at` are specks as are letters, or more.
    fn crowded(&self, at: usize) -> bool {
        let Word { parts, larger, .. } = self.word(at);
        2 * larger <= parts
    }

    /// What the speck at `at` lies on. The strokes of a light `K` lie a hair apart, so another speck is no part to merge into.
    fn ground(&self, at: usize, meter: &mut Meter) -> Result<Ground, Exhausted> {
        let Some(piece) = self.all.get(at) else { return Ok(Ground::Mixed) };
        let mut touched = Vec::new();
        for (other, larger) in self.all.iter().enumerate().filter(|(_, other)| !other.speck) {
            if near(&piece.bounds, TOUCHING, &larger.bounds) && apart(&piece.area, &larger.area, meter)? <= TOUCHING {
                touched.push((share(&piece.area, &larger.area, meter)?, other, larger.colour));
            }
        }
        Ok(match touched.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)) {
            None => Ground::Cloth,
            Some((share, ground, colour)) if share >= ON_GROUND && differs(piece.colour, colour) => Ground::On(ground),
            Some(_) => Ground::Mixed,
        })
    }

    /// Whether the speck at `at`, `width` wide, goes with the piece `letter`: both stand in one word, or it lies [`by`] the
    /// letter, or stands `between` it and another, and is [`as_wide`].
    fn goes_with(&self, at: usize, width: f64, (letter, between): (usize, bool), meter: &mut Meter) -> Result<bool, Exhausted> {
        let (Some(piece), Some(other)) = (self.all.get(at), self.all.get(letter)) else { return Ok(false) };
        if !as_wide(width, &other.area) {
            return Ok(false);
        }
        if between || !other.speck && self.word(at).number == self.word(letter).number {
            return Ok(true);
        }
        Ok(size(&piece.bounds) < size(&other.bounds) && by(piece, other, meter)?)
    }

    /// Whether the piece at `at` lies on the one at `ground`: that holds half of its outline's points, or lies along half of
    /// its edge, as a ground with a hole for each letter does.
    fn lies(&mut self, at: usize, ground: usize, meter: &mut Meter) -> Result<bool, Exhausted> {
        if let Some(&lies) = self.lies.get(&(at, ground)) {
            return Ok(lies);
        }
        let (Some(piece), Some(under)) = (self.all.get(at), self.all.get(ground)) else { return Ok(false) };
        let mut lies = false;
        if near(&piece.bounds, TOUCHING, &under.bounds) {
            let outline = &piece.area.outline;
            meter.charge(count(outline.len()).saturating_mul(points(&under.area)))?;
            lies = 2 * outline.iter().filter(|p| under.area.covers(**p)).count() >= outline.len() || share(&piece.area, &under.area, meter)? >= 0.5;
        }
        self.lies.insert((at, ground), lies);
        Ok(lies)
    }

    /// Whether the piece at `at` stands off the colour it lies on, that of the topmost part under it. One that lies on
    /// bare cloth does.
    fn stands(&mut self, at: usize, meter: &mut Meter) -> Result<bool, Exhausted> {
        if let Some(&stands) = self.stands.get(&at) {
            return Ok(stands);
        }
        let Some(colour) = self.all.get(at).map(|piece| piece.colour) else { return Ok(false) };
        meter.charge(count(self.all.len()))?;
        let grounds: Vec<(usize, Rgb)> =
            self.all.iter().enumerate().rev().map(|(at, under)| (at, under.colour)).filter(|(_, under)| *under != colour).collect();
        let mut stands = true;
        for (ground, under) in grounds {
            if self.lies(at, ground, meter)? {
                stands = differs(colour, under);
                break;
            }
        }
        self.stands.insert(at, stands);
        Ok(stands)
    }
}

/// Whether a letter of the colour `a` can be told from a ground of the colour `b`.
fn differs(a: Rgb, b: Rgb) -> bool {
    ciede2000(Lab::from_rgb(a), Lab::from_rgb(b)) >= STANDS
}

/// Whether a speck `width` wide is wide enough to be a piece of `letter`: a dot is about as wide as its stem.
fn as_wide(width: f64, letter: &Polygon) -> bool {
    width >= AS_WIDE * mean_width(letter)
}

/// Whether `piece` lies nearer to `letter` than half its height: a dot over it, an accent, a full stop after it.
fn by(piece: &Piece, letter: &Piece, meter: &mut Meter) -> Result<bool, Exhausted> {
    Ok(apart(&piece.area, &letter.area, meter)? <= BESIDE * height(letter))
}

/// How high `letter` is. One of an arc lies on its side, so half its longer side counts as its height at the least.
fn height(letter: &Piece) -> f64 {
    (letter.bounds.max_y - letter.bounds.min_y).max(size(&letter.bounds) / 2.0)
}

/// How wide `part` is on average: its area over its length, the longest distance between 2 points of its outline.
fn width(part: &Polygon, meter: &mut Meter) -> Result<f64, Exhausted> {
    let outline = &part.outline;
    meter.charge(count(outline.len()).saturating_mul(count(outline.len())))?;
    let length = outline.iter().flat_map(|a| outline.iter().map(|b| a.distance(*b))).fold(0.0, f64::max);
    Ok(part.area() / length)
}

/// How much of the outline of `a` lies along the edges of `b`, looked at every [`LOOKED`].
fn share(a: &Polygon, b: &Polygon, meter: &mut Meter) -> Result<f64, Exhausted> {
    meter.charge(points(b))?;
    let around = Envelope::of(&a.outline);
    let reach = 2.0 * TOUCHING;
    let beside = |side: &[_; 2]| near(&Envelope::of(side), reach, &around);
    let sides: Vec<_> = b.rings().flat_map(|ring| ring.array_windows::<2>()).copied().filter(beside).collect();
    let (mut on, mut all) = (0_u32, 0_u32);
    for [from, to] in a.outline.array_windows::<2>() {
        for along in places(from.distance(*to), LOOKED) {
            meter.charge(count(sides.len()))?;
            let at = from.lerp(*to, along);
            all += 1;
            on += u32::from(sides.iter().any(|[c, d]| distance_to_segment(at, *c, *d) <= reach));
        }
    }
    Ok(f64::from(on) / f64::from(all.max(1)))
}

/// How many points the rings of `area` have.
fn points(area: &Polygon) -> u64 {
    count(area.rings().map(<[_]>::len).sum())
}

/// `n` as units of work.
fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests;
