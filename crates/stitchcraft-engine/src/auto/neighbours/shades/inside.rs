//! The smallest letters drawn with a line round them, sewn without it (`REQ-AUTO-278`, `docs/src/design/image-to-embroidery.md` ›
//! The smallest letters sew without the line round them).
//!
//! **Why.** A line 0.2 mm wide round a letter 3 mm high closes its openings and the gaps to the next letter: the top of an `e` is gone,
//! and `oas` is one piece. Sewn whole with its line, such a word is a bar. What is inside the line is the letter as it was drawn, and
//! a thread covers it. The line goes to the ground, so the openings are as wide as they are inside it.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::Meter;
use stitchcraft_plan::Rgb;

use super::{Letter, Pieces, closed};
use crate::auto::neighbours::{Failed, joined};
use crate::auto::openings::tall;
use crate::normalize::region::{Polygon, ops};

/// How high the tall letters of a word are at the most, their lines included, in millimetres.
const TALLEST: f64 = 5.0;
/// The least width on average of what is inside the lines, in millimetres: a thread shows it. What is thinner sews with its line.
const SHOWN: f64 = 0.28;
/// The least share of the letters that is inside their lines.
const INSIDE: f64 = 0.25;
/// The least share of its edges that the lines run along.
const ENCLOSED: f64 = 0.85;
/// How far from a stroke that stays a line lies at the most, in millimetres. What is farther off is a letter that would be lost.
const REACH: f64 = 0.4;
/// The largest part of the lines that may lie farther off, in square millimetres: a crumb of a trace, and no letter.
const CRUMB: f64 = 0.1;

/// The lines round the letters of a word, which leave them.
pub(super) struct Lines {
    /// The pieces that leave their shapes: the lines, and the ground that they lie on.
    pub(super) gone: BTreeSet<usize>,
    /// The shape of the ground, and what these pieces make in it; none on bare cloth.
    pub(super) ground: Option<(usize, Vec<Polygon>)>,
}

/// How much of a word is drawn in one shade.
#[derive(Default)]
struct Drawn {
    area: f64,
    edges: f64,
    /// How far its edges run along the word's other shades.
    enclosed: f64,
}

impl Pieces<'_> {
    /// The lines round the letters of `word`, where it is a small word that sews without them; the pieces `gone` to another word are no
    /// part of it.
    pub(super) fn lines(&self, word: &[Letter], gone: &BTreeSet<usize>, meter: &mut Meter) -> Result<Option<Lines>, Failed> {
        let (Some(first), Some(inside)) = (word.first(), self.inside(word)) else { return Ok(None) };
        let own = word.iter().flat_map(|letter| &letter.pieces).copied();
        let mut lines: BTreeSet<usize> = own.filter(|at| self.rgb(*at) != Some(inside)).collect();
        let shades: BTreeSet<Rgb> = lines.iter().filter_map(|at| self.rgb(*at)).collect();
        let stays = self.parts(word.iter().flat_map(|letter| &letter.pieces).filter(|at| self.rgb(**at) == Some(inside)));
        let close = joined(ops::buffered(&stays, REACH, meter))?;
        // The letters keep their lines where one of them would be lost, drawn in a line's shade alone or in another shade than `inside`.
        if beyond(&self.parts(lines.iter()), &close, meter)? {
            return Ok(None);
        }
        // Scraps of the lines near the word go too, and a letter in their shade stays.
        for at in self.lone(word, &shades, gone, meter)? {
            if !beyond(&self.parts(std::iter::once(&at)), &close, meter)? {
                lines.insert(at);
            }
        }
        let beside = lines.iter().filter_map(|at| self.beside.get(at)).flatten().map(|(other, _)| *other);
        lines.extend(beside.filter(|at| self.rgb(*at) == Some(first.ground)).collect::<Vec<_>>());
        let on = || lines.iter().filter_map(|at| self.all.get(*at)).filter(|piece| piece.element.thread.color == first.ground);
        // A ground that a person set stays as it is, and so do the lines on it.
        if on().any(|piece| piece.width.is_infinite()) {
            return Ok(None);
        }
        let ground = match on().max_by(|a, b| a.part.area().total_cmp(&b.part.area())) {
            None => None,
            Some(largest) => Some((largest.shape, closed(&self.parts(lines.iter()), meter)?)),
        };
        Ok(Some(Lines { gone: lines, ground }))
    }

    /// The parts at the places `at`.
    fn parts<'a>(&self, at: impl Iterator<Item = &'a usize>) -> Vec<Polygon> {
        at.filter_map(|at| self.all.get(*at)).map(|piece| piece.part.clone()).collect()
    }

    /// The shade inside the lines round the letters of `word`.
    fn inside(&self, word: &[Letter]) -> Option<Rgb> {
        if tall(word.iter().map(|letter| letter.bounds.max_y - letter.bounds.min_y).collect()) > TALLEST {
            return None;
        }
        let own: BTreeSet<usize> = word.iter().flat_map(|letter| &letter.pieces).copied().collect();
        // Without its line a letter may be so thin that it would merge into its ground.
        if own.iter().filter_map(|at| self.all.get(*at)).any(|piece| piece.merges) {
            return None;
        }
        let mut shades: BTreeMap<Rgb, Drawn> = BTreeMap::new();
        for (at, piece) in own.iter().filter_map(|at| Some((at, self.all.get(*at)?))) {
            let rgb = piece.element.thread.color;
            let drawn = shades.entry(rgb).or_default();
            drawn.area += piece.part.area();
            drawn.edges += 2.0 * piece.part.area() / piece.width;
            let lines = self.beside.get(at).into_iter().flatten().filter(|(other, _)| own.contains(other) && self.rgb(*other) != Some(rgb));
            drawn.enclosed += lines.map(|(_, along)| along).sum::<f64>();
        }
        let all: f64 = shades.values().map(|drawn| drawn.area).sum();
        let is_inside =
            |drawn: &Drawn| drawn.area >= INSIDE * all && 2.0 * drawn.area >= SHOWN * drawn.edges && drawn.enclosed >= ENCLOSED * drawn.edges;
        let mut inside = shades.iter().filter(|(_, drawn)| is_inside(drawn)).map(|(rgb, _)| *rgb);
        // With 2 of them the letters of one would be taken for lines.
        inside.next().filter(|_| inside.next().is_none())
    }
}

/// Whether `parts` reach farther than `close`, the ground near the strokes that stay: then they are no line round these, but a letter.
fn beyond(parts: &[Polygon], close: &[Polygon], meter: &mut Meter) -> Result<bool, Failed> {
    let far = joined(ops::difference(&closed(parts, meter)?, close, meter))?;
    Ok(far.iter().any(|part| part.area() > CRUMB))
}
