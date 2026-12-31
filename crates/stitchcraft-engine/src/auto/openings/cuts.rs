//! Letters far enough apart, on their way from one to the next, for the machine to cut the thread between them
//! (`REQ-AUTO-286`, `docs/src/design/image-to-embroidery.md` › Threads that the machine cuts between letters).
//!
//! **Why.** A machine that trims cuts a jump by its length: the shortest that a person can set is 5 mm on most of them
//! (`TrimSupport::LongJumps`). The letters of a word stand a millimetre or 2 apart, so no jump between them was ever cut, and
//! each left a thread to see. But where a letter ends and where the next one starts is digitizing's to choose. The far side of
//! one is often more than 5 mm from some place of the other.
//!
//! **The rule** ([`apart`]). Of each 2 letters of a word that sew one after the other, the first ends and the second starts at the
//! 2 places whose distance is the least above the machine's length and [`MARGIN`]. Letters lower than [`LEAST`] keep the thread
//! sewn at their foot (`super::joins`), since a cut puts a knot on both of them, and so do letters with no 2 places so far
//! apart. Letters that all but touch ([`TOUCHING`]) show no thread.
//!
//! A letter with an outline sewn after it ends where that does, so the outline is turned to end at the place ([`turned`]).

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, ElementId, Exhausted, Meter, Point};

use super::super::feet::{self, SEWN, TOUCHING, places};
use super::{LETTERS, Part, alone, areas, letter, words};
use crate::design::{Element, Path, Segment, Shape, Subpath};
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::{Polygon, SAME};

/// How much longer than the machine cuts from a jump is planned, in millimetres: rows end up to a millimetre or so from the
/// place they are told.
const MARGIN: f64 = 1.0;

/// The lowest letters that a thread is cut between, in millimetres. A cut takes a knot on both of its sides.
const LEAST: f64 = 4.0;

/// How far apart the places on a letter's outline are looked at, in millimetres.
const STEP: f64 = 0.4;

/// A letter: the places of its first and its last element in the order they sew, its fill and its outline, and its bounds.
struct Letter<'p> {
    first: usize,
    last: usize,
    parts: Vec<&'p Polygon>,
    bounds: Envelope,
}

impl Letter<'_> {
    /// How high it is, in millimetres.
    fn high(&self) -> f64 {
        self.bounds.max_y - self.bounds.min_y
    }

    /// Whether what has the bounds `under` lies under it.
    fn holds(&self, under: &Envelope) -> bool {
        let Envelope { min_x, min_y, max_x, max_y } = self.bounds;
        under.min_x > min_x - SAME && under.max_x < max_x + SAME && under.min_y > min_y - SAME && under.max_y < max_y + SAME
    }
}

/// Has the letters among `elements` that digitizing `made`, in the order they sew, whose fills are `parts`, end and start so far
/// from each other that a machine cuts the thread between them, one that cuts jumps longer than `longest`. So do the pieces
/// of the `base` layer under them. How many threads that is. Finding the words has `budget`'s work, and so has each word and
/// each 2 letters. What needs more stays as it is.
pub(super) fn apart(
    elements: &mut [Element],
    (made, base): (&BTreeSet<ElementId>, &[ElementId]),
    parts: &[Part],
    longest: f64,
    budget: &Budget,
) -> usize {
    let mut own: BTreeMap<usize, &[Part]> = BTreeMap::new();
    for of in parts.chunk_by(|a, b| a.at == b.at) {
        let Some(at) = of.first().map(|part| part.at) else { continue };
        if elements.get(at).is_some_and(|element| made.contains(&element.id) && feet::on(element) && letter(element, of, f64::INFINITY)) {
            own.insert(at, of);
        }
    }
    let letters: Vec<&Part> = own.values().copied().flatten().collect();
    let Ok(words) = words(&letters, &mut budget.meter()) else { return 0 };
    let mut found: BTreeMap<usize, Letter<'_>> = BTreeMap::new();
    for word in words {
        let ats: BTreeSet<usize> = word.iter().map(|part| part.at).collect();
        if ats.len() >= LETTERS && alone(&word, parts, &mut budget.meter()).unwrap_or(false) {
            found.extend(ats.iter().filter_map(|at| Some((*at, read(elements, *at, own.get(at)?)))));
        }
    }
    if found.is_empty() {
        return 0;
    }
    let under: Vec<Vec<Part>> =
        elements.iter().enumerate().filter(|(_, element)| base.contains(&element.id)).map(|(at, element)| areas(at, element, budget)).collect();
    let under = under.iter().filter(|own| own.iter().all(|part| found.values().any(|letter| letter.holds(&part.bounds))));
    let under: Vec<Letter<'_>> = under.filter_map(|own| Some(read(elements, own.first()?.at, own))).collect();
    let found: Vec<Letter<'_>> = found.into_values().collect();
    let pairs = under.windows(2).chain(found.windows(2));
    pairs.filter(|pair| if let [a, b] = pair { parted(elements, a, b, longest, &mut budget.meter()) } else { false }).count()
}

/// Has the letter `a` of `elements` end and `b` start so far from each other that the machine cuts the thread between them, where they
/// sew one after the other in one thread. Whether they do, with `meter`'s work.
fn parted(elements: &mut [Element], a: &Letter<'_>, b: &Letter<'_>, longest: f64, meter: &mut Meter) -> bool {
    let thread = |at: usize| elements.get(at).map(|element| element.thread.color);
    if a.last + 1 != b.first || thread(a.first) != thread(b.first) || elements.get(b.first).is_none_or(|next| next.hints.start.is_some()) {
        return false;
    }
    // A thread between low letters is sewn on where it can be. A longer one is a jump with its 2 knots already.
    let nearest = if a.high().min(b.high()) < LEAST { SEWN } else { TOUCHING };
    let Ok(Some([from, to])) = far(&a.parts, &b.parts, longest + MARGIN, nearest, meter) else { return false };
    if !ended(elements, a, from) {
        return false;
    }
    if let Some(next) = elements.get_mut(b.first) {
        next.hints.start = Some(to);
    }
    true
}

/// The letter whose fill is the element at the place `at` of `elements`, with the parts `own`, and the outlines after it that are
/// named after it.
fn read<'p>(elements: &[Element], at: usize, own: &'p [Part]) -> Letter<'p> {
    let fill = elements.get(at);
    let outline = |element: &&Element| {
        let named = fill.and_then(|fill| element.id.as_str().strip_prefix(fill.id.as_str())).is_some_and(|rest| rest.starts_with('#'));
        named && matches!(element.shape, Shape::Stroke { .. })
    };
    let outlines = elements.iter().skip(at + 1).take_while(outline).count();
    let outline: Vec<Point> = own.iter().flat_map(|part| part.area.outline.iter().copied()).collect();
    Letter { first: at, last: at + outlines, parts: own.iter().map(|part| &part.area).collect(), bounds: Envelope::of(&outline) }
}

/// Has `letter` of `elements` end at `place`. Whether it does: a letter that is told already where to end doesn't, and nor does
/// one whose outline has no ring.
fn ended(elements: &mut [Element], letter: &Letter<'_>, place: Point) -> bool {
    let Some(last) = elements.get_mut(letter.last).filter(|last| last.hints.end.is_none()) else { return false };
    match &mut last.shape {
        Shape::Fill { .. } => last.hints.end = Some(place),
        Shape::Stroke { path, .. } => return turned(path, place),
    }
    true
}

/// Turns the ring of `path` that comes nearest `place` to start and end there, and puts it last. Whether there is a ring, of straight
/// sides alone as every outline is.
fn turned(path: &mut Path, place: Point) -> bool {
    let mut best: Option<(f64, usize, Vec<Point>)> = None;
    for (at, ring) in path.subpaths.iter().enumerate().filter(|(_, ring)| ring.closed) {
        let Some(mut points) = corners(ring) else { continue };
        let sides = points.iter().zip(points.iter().cycle().skip(1));
        let near = sides.enumerate().map(|(side, (a, b))| (side, nearest(place, *a, *b)));
        let Some((side, on)) = near.min_by(|a, b| a.1.distance(place).total_cmp(&b.1.distance(place))) else { continue };
        if best.as_ref().is_none_or(|(away, ..)| on.distance(place) < *away) {
            let count = points.len().max(1);
            points.rotate_left((side + 1) % count);
            points.insert(0, on);
            points.dedup_by(|a, b| a.distance(*b) < SAME);
            best = Some((on.distance(place), at, points));
        }
    }
    let Some((_, at, points)) = best else { return false };
    let Some((&start, rest)) = points.split_first() else { return false };
    path.subpaths.remove(at);
    path.subpaths.push(Subpath { start, segments: rest.iter().map(|&p| Segment::Line(p)).collect(), closed: true });
    true
}

/// The corners of `ring`, its first one twice where it is drawn back to it; `None` where a side is no straight line.
fn corners(ring: &Subpath) -> Option<Vec<Point>> {
    let sides = ring.segments.iter().map(|segment| if let Segment::Line(to) = segment { Some(*to) } else { None });
    std::iter::once(Some(ring.start)).chain(sides).collect()
}

/// The point of the side from `a` to `b` that lies nearest `p`.
fn nearest(p: Point, a: Point, b: Point) -> Point {
    let (x, y) = (b.x() - a.x(), b.y() - a.y());
    let share = ((p.x() - a.x()) * x + (p.y() - a.y()) * y) / (x * x + y * y).max(f64::MIN_POSITIVE);
    a.lerp(b, share.clamp(0.0, 1.0))
}

/// The places on the outlines of the letters `a` and `b` whose distance is the least above `least`. `None` where they have none, or
/// lie nearer each other than `nearest`. A unit of `meter` for each 2 places.
fn far(a: &[&Polygon], b: &[&Polygon], least: f64, nearest: f64, meter: &mut Meter) -> Result<Option<[Point; 2]>, Exhausted> {
    let (a, b) = (along(a), along(b));
    let mut best: Option<(f64, [Point; 2])> = None;
    for &from in &a {
        meter.charge(u64::try_from(b.len()).unwrap_or(u64::MAX))?;
        for &to in &b {
            let away = from.distance(to);
            if away < nearest {
                return Ok(None);
            }
            if away > least && best.is_none_or(|(so_far, _)| away < so_far) {
                best = Some((away, [from, to]));
            }
        }
    }
    Ok(best.map(|(_, places)| places))
}

/// Places [`STEP`] apart along the outlines of `parts`.
fn along(parts: &[&Polygon]) -> Vec<Point> {
    let sides = parts.iter().flat_map(|part| part.outline.windows(2)).filter_map(|side| if let [a, b] = side { Some((*a, *b)) } else { None });
    sides.flat_map(|(a, b)| places(a.distance(b), STEP).map(move |share| a.lerp(b, share))).collect()
}

#[cfg(test)]
mod tests;
