//! The marks of a picture's letters sewn with their letters (`REQ-AUTO-256`, `docs/src/design/image-to-embroidery.md` › Thin
//! letters and the dots of letters): each kept dot or accent right before its letter, reached up the letter's stem.
//!
//! **Why.** The dot of an `i` is a part of its own, and the order takes the nearest part next. So the thread went to the dot
//! from the head of a letter beside it, or came back for it at the end of the word, and lay across the letters. The dot of
//! an `i` in a font file's text is reached up its stem (`super::feet`, `REQ-FONT-071`). So is a picture's, by the same code.
//!
//! **The pairs.** [`pairs`] finds the letter of each speck that `super::letter_pieces` kept, among the letters it found it
//! beside: the one straight under it first, then one that it lies above when seen along the line between the 2, as on an arc,
//! and the nearest of these. The order leaves the marks out and [`placed`] puts them back beside their letters, so
//! the letters of a word sew in the order they have without them. A mark that lies above no letter, such as a full stop,
//! sews right after its letter.
//!
//! **The way in.** [`tied`] tells the letter before a mark where to end, and finds the way from there onto the mark's own
//! letter, up it, and over to the mark. The letter then sews over that way. Where no such way lies on the letter the thread goes to
//! the mark as it did.

use std::collections::BTreeSet;
use std::sync::Arc;

use stitchcraft_core::math::hypot;
use stitchcraft_core::{Budget, ElementId, Point};

use super::feet::{self, Piece, Reach, SEWN, Ways};
use super::letter_pieces::Letters;
use super::openings::{sews_small, size};
use crate::design::{Element, Frame, Path, Shape};
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::{self, Polygon};

/// A mark is smaller than this share of its letter, and lies nearer to it than this share of its size.
const SHARE: f64 = 0.5;

/// How far the edges of a part may lie from where they were drawn, in millimetres, once it is digitized: a dot that runs
/// round its outline is flattened again, and a letter may have taken up a scrap.
const DRAWN: f64 = 0.25;

/// How the thread goes from a letter to the next one's mark: by the foot however near the 2 letters stand, since from the end
/// of the one straight to the mark it would lie across the word.
const TO_MARK: Reach = Reach { longest: SEWN, touching: 0.0 };

/// A mark and its letter.
pub(super) struct Pair<T> {
    pub(super) mark: T,
    pub(super) letter: T,
    /// The frame in which the mark lies above the letter; none for a mark beside it.
    pub(super) above: Option<Frame>,
}

/// An element as it is sewn: the parts it fills, none for a line, and its bounds.
struct Sewn {
    area: Vec<Polygon>,
    bounds: Envelope,
}

impl Sewn {
    /// What `element` sews; `None` for one that sews nothing, or needs more work than `budget` gives.
    fn of(element: &Element, budget: &Budget) -> Option<Sewn> {
        if let Shape::Stroke { .. } = &element.shape {
            let points: Vec<Point> = element.shape.path().points().collect();
            return points.first().map(|_| Sewn { area: Vec::new(), bounds: Envelope::of(&points) });
        }
        let area = filled(element, budget);
        area.first()?;
        let bounds = Envelope::of(&outline(&area).collect::<Vec<Point>>());
        Some(Sewn { area, bounds })
    }

    /// Its bounds in `frame`.
    fn within(&self, frame: &Frame) -> Envelope {
        let Envelope { min_x, min_y, max_x, max_y } = self.bounds;
        // Of a line the box is enough: it is a dot, which runs round its outline.
        let corners = [(min_x, min_y), (max_x, min_y), (max_x, max_y), (min_x, max_y)].into_iter().filter_map(|(x, y)| Point::new(x, y).ok());
        let points: Vec<Point> =
            if self.area.is_empty() { corners.map(|p| frame.local(p)).collect() } else { outline(&self.area).map(|p| frame.local(p)).collect() };
        Envelope::of(&points)
    }
}

/// The parts of the area that `element` fills; none for one that isn't filled, or that needs more work than `budget` gives.
pub(crate) fn filled(element: &Element, budget: &Budget) -> Vec<Polygon> {
    let Shape::Fill { path, rule, .. } = &element.shape else { return Vec::new() };
    region::build_clipped(path, *rule, &element.clips, &mut budget.meter()).map_or(Vec::new(), |built| built.region.parts)
}

/// The points of the outlines of `area`.
fn outline(area: &[Polygon]) -> impl Iterator<Item = Point> {
    area.iter().flat_map(|part| part.outline.iter().copied())
}

/// The kept specks of `letters` among `elements`, in paint order, each with its letter. An element that is `None` has no part in
/// it. Nothing is paired across an element with a trim or a stop after it.
pub(super) fn pairs(elements: &[Option<&Element>], letters: &Letters, budget: &Budget) -> Vec<Pair<usize>> {
    let mut found = Vec::new();
    if letters.kept.is_empty() {
        return found;
    }
    let sewn: Vec<Option<(&Element, Sewn)>> = elements.iter().map(|element| element.and_then(|e| Some((e, Sewn::of(e, budget)?)))).collect();
    let one_of = |bounds: &[Envelope], sewn: &Sewn| bounds.iter().any(|drawn| drawn.like(&sewn.bounds, DRAWN));
    let small = |one: &&Option<(&Element, Sewn)>| one.as_ref().is_some_and(|(_, sewn)| one_of(&letters.kept, sewn));
    // Beyond the budget the marks left sew where the order has them.
    let work = |n: usize| u64::try_from(n.saturating_mul(letters.kept.len().saturating_add(letters.beside.len()))).unwrap_or(u64::MAX);
    if budget.meter().charge(work(elements.len())).is_err() {
        return found;
    }
    let hosts: Vec<(usize, &Element, &Sewn)> = sewn
        .iter()
        .enumerate()
        .filter_map(|(at, one)| one.as_ref().map(|(element, sewn)| (at, *element, sewn)))
        .filter(|(_, _, sewn)| one_of(&letters.beside, sewn))
        .collect();
    for (at, one) in sewn.iter().enumerate().filter(|(_, one)| small(one)) {
        let Some((element, mark)) = one else { continue };
        let candidates = hosts.iter().filter(|(on, other, letter)| {
            let between = elements.get(at.min(*on)..=at.max(*on)).unwrap_or_default();
            let far = SHARE * size(&letter.bounds);
            other.thread.color == element.thread.color
                && size(&mark.bounds) <= far
                && gap(&mark.bounds, &letter.bounds) <= far
                && !between.iter().flatten().any(|element| feet::cut_after(element))
        });
        // Straight under it first, the letter in whose column it stands before one beside that, then the nearest.
        let rank = |letter: &Sewn| {
            let turned = !feet::above(&mark.bounds, &letter.bounds);
            (turned, if turned { 0.0 } else { beside(&mark.bounds, &letter.bounds) }, gap(&mark.bounds, &letter.bounds))
        };
        let best = candidates.min_by(|a, b| {
            let (a, b) = (rank(a.2), rank(b.2));
            a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.total_cmp(&b.2))
        });
        found.extend(best.map(|(on, _, letter)| Pair { mark: at, letter: *on, above: frame(mark, letter) }));
    }
    // The letter of a mark is no mark itself.
    let marks: Vec<usize> = found.iter().map(|pair| pair.mark).collect();
    found.retain(|pair| !marks.contains(&pair.letter));
    found
}

/// How far apart 2 bounds lie.
fn gap(a: &Envelope, b: &Envelope) -> f64 {
    let along = (b.min_x - a.max_x).max(a.min_x - b.max_x).max(0.0);
    hypot(along, (b.min_y - a.max_y).max(a.min_y - b.max_y).max(0.0))
}

/// How far the middle of `mark` lies outside the column of `letter`.
fn beside(mark: &Envelope, letter: &Envelope) -> f64 {
    let middle = (mark.min_x + mark.max_x) / 2.0;
    (letter.min_x - middle).max(middle - letter.max_x).max(0.0)
}

/// The frame in which `mark` lies above `letter`: the design's own, or, for a letter of an arc, one turned so that the
/// middle of the mark lies over the letter's.
fn frame(mark: &Sewn, letter: &Sewn) -> Option<Frame> {
    let nothing = || Arc::new(Path { subpaths: Vec::new() });
    if feet::above(&mark.bounds, &letter.bounds) {
        return Some(Frame::at(Point::ORIGIN, nothing()));
    }
    let middle = |b: &Envelope| ((b.min_x + b.max_x) / 2.0, (b.min_y + b.max_y) / 2.0);
    let ((mark_x, mark_y), (x, y)) = (middle(&mark.bounds), middle(&letter.bounds));
    // Down in the frame is from the mark to the letter, and along it a quarter turn from that.
    let turned = Frame::new(Point::ORIGIN, [y - mark_y, mark_x - x], nothing())?;
    feet::above(&mark.within(&turned), &letter.within(&turned)).then_some(turned)
}

/// Puts the marks of `pairs` into `order`, the places of the other elements in the order they sew: one above its letter
/// before it, any other after it.
pub(super) fn placed(order: &mut Vec<usize>, pairs: &[Pair<usize>]) {
    for pair in pairs {
        let letter = order.iter().position(|&index| index == pair.letter);
        let place = letter.map_or(order.len(), |at| if pair.above.is_some() { at } else { at + 1 });
        order.insert(place, pair.mark);
    }
}

/// How the thread comes into the marks of `pairs` among `elements`, in the order they sew: from the letter before the mark's
/// own, up the mark's own letter, which sews right after its marks. The letter before, one that digitizing `made`, is told
/// where to end.
pub(super) fn tied(elements: &mut [Element], pairs: &[Pair<ElementId>], made: &BTreeSet<ElementId>, budget: &Budget) -> Ways {
    let mut ways = Ways::default();
    for Pair { mark, letter, above } in pairs {
        let place = |id: &ElementId| elements.iter().position(|element| element.id == *id);
        let (Some(frame), Some(first), Some(own)) = (above, place(mark), place(letter)) else { continue };
        let of_letter = |element: &Element| pairs.iter().any(|pair| pair.mark == element.id && pair.letter == *letter);
        // The first of the letter's marks, which sew one after the other right before it.
        let Some([before, over, rest @ ..]) = first.checked_sub(1).and_then(|before| elements.get(before..=own)) else { continue };
        let Some((under, marks)) = rest.split_last() else { continue };
        if of_letter(before) || !marks.iter().all(of_letter) {
            continue;
        }
        let one_thread = [over, under].iter().all(|element| element.thread.color == before.thread.color);
        if !one_thread || !made.contains(&before.id) || feet::cut_after(before) || !feet::on(before) || !feet::on(under) {
            continue;
        }
        let sewn = |element: &Element| Sewn::of(element, budget).filter(|sewn| sews_small(element, &sewn.area));
        let (Some(from), Some(into), Some(to)) = (sewn(before), sewn(under), Sewn::of(over, budget)) else { continue };
        let piece = |element, sewn: Sewn| Piece { at: first, element, frame, bounds: sewn.within(frame), area: sewn.area };
        ways.lead(&piece(before, from), &piece(over, to), &piece(under, into), TO_MARK, budget);
    }
    for element in elements.iter_mut() {
        if let [_, Some(place)] = ways.told(&element.id) {
            element.hints.end = Some(place);
        }
    }
    ways
}

#[cfg(test)]
mod tests;
