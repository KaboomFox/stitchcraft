//! The areas' edges moved to where the needle goes down (`auto::edge`), once each lies beside its neighbours as it sews.

use std::collections::BTreeSet;

use stitchcraft_core::{Budget, Code, Diagnostic, Exhausted, Meter, Point};

use super::super::{edge, openings};
use super::outline::{covered, covering};
use super::{Failed, Kind, Shapes, TOUCHING, envelope, near};
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops::{Parts, area_of};
use crate::normalize::stroke::distance_to_segment;

/// Which smaller shapes sewn before an area it keeps back from, whose thread its own would cover.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum From {
    /// Their thin strokes alone, which it would cover from both sides (`REQ-AUTO-283`).
    Thin,
    /// All of each, where the details sew first (`REQ-AUTO-274`).
    Whole,
}

/// Moves the edges of each automatic area of `shapes` ([`edge::moved`]), but where a shape sewn after it covers them, each with
/// `budget`'s work, and finds which pieces of rows are bold enough for a run along them; and `SC-I0904` for each area that needed more, which
/// sews to its drawn edge.
///
/// `early` holds what each shape painted before any reached under another. An area keeps back from the smaller shapes sewn before
/// it, as `from` says.
pub(super) fn moved(shapes: &mut Shapes, early: &[Option<Vec<Polygon>>], from: From, budget: &Budget) -> (BTreeSet<usize>, Vec<Diagnostic>) {
    let (mut said, mut bold) = (Vec::new(), BTreeSet::new());
    let small = small(shapes, budget);
    let mut made: Vec<(usize, Vec<Polygon>)> = Vec::new();
    for index in 0..shapes.len() {
        let (Some(id), Some(region), Some(rules)) = (shapes.id(index), shapes.region(index).map(<[Polygon]>::to_vec), shapes.rules(index)) else {
            continue;
        };
        let by = edge::inset(rules) - if small.get(index).copied().unwrap_or(false) { edge::SMALLER } else { 0.0 };
        let outlined = rules.auto_fill_outline && (!shapes.rows(index) || edge::bold(&region));
        if outlined && shapes.rows(index) {
            bold.insert(index);
        }
        let meter = &mut budget.meter();
        // At an edge with a smaller shape sewn before it the area keeps back, to where that shape's thread would end on top. That
        // shape reaches under it.
        // Where the needle lies on the edge, as in a photo, no line is kept clear.
        let clear = from == From::Whole || by > 0.0;
        let before = if clear { before(shapes, early, from, index, meter).unwrap_or_default() } else { Vec::new() };
        if by == 0.0 && before.is_empty() {
            continue;
        }
        let found = covering(shapes, index, &region, true, meter).and_then(|(parts, fills)| {
            let parts: Vec<(Envelope, &Polygon)> = parts.iter().map(|part| (Envelope::of(&part.outline), part)).collect();
            // `apart` holds the parts that the area came to in each try: near where they came apart it doesn't keep back.
            let moved = |before: &[Laid], apart: &[Vec<Polygon>], meter: &mut Meter| {
                let far = |place: Point, meter: &mut Meter| {
                    // Beside a thin line the area keeps back under a later shape too, or the line would narrow where that one starts.
                    let under = covered(place, &parts, fills, meter)?.is_some();
                    let alone = if under { 0.0 } else { by };
                    if under && from == From::Whole {
                        return Ok(alone);
                    }
                    match beside(place, before, meter)? {
                        Some(theirs) if !came_apart(place, apart, meter)? => Ok(2.0 * edge::HALF_THREAD - theirs),
                        _ => Ok(alone),
                    }
                };
                edge::moved(&region, (outlined, !before.is_empty()), far, meter)
            };
            let mut made = moved(&before, &[], meter)?;
            if from == From::Thin && !before.is_empty() && count(&made) > region.len() {
                // An area that a thin line cuts in 2 closes again where it came apart. It may fall into parts without the line too.
                let alone = count(&moved(&[], &[], meter)?);
                let mut apart = Vec::new();
                while count(&made) > alone && apart.len() < TRIES {
                    let Ok(parts) = &made else { break };
                    apart.push(parts.clone());
                    let next = moved(&before, &apart, meter)?;
                    if next.is_err() {
                        break;
                    }
                    made = next;
                }
            }
            Ok(made)
        });
        match found.and_then(|parts| parts.map_err(|_| Failed::Unjoined)) {
            Ok(parts) => made.push((index, parts)),
            Err(failed) => {
                let (finding, consequence) = ("where the thread of this area ends", "it sews to its drawn edge, half a thread wider");
                said.push(failed.said(Code::AutoUnder, finding, consequence, budget.max_work, id));
            }
        }
    }
    for (index, parts) in made.into_iter().filter(|(_, parts)| !parts.is_empty()) {
        shapes.set_region(index, parts);
    }
    (bold, said)
}

/// How far inside its edge the needle of the shape among `before` lies that has a piece beside `place`, the nearest.
fn beside(place: Point, before: &[Laid], meter: &mut Meter) -> Result<Option<f64>, Exhausted> {
    let mut nearest: Option<(f64, f64)> = None;
    for (bounds, laid) in before {
        meter.charge(1)?;
        if !near(bounds, BESIDE, &Envelope::of(&[place])) {
            continue;
        }
        meter.charge(laid.len() as u64)?;
        let beside = laid.iter().map(|&(at, theirs)| (place.distance(at), theirs)).filter(|(away, _)| *away <= BESIDE);
        nearest = nearest.into_iter().chain(beside).min_by(|(a, _), (b, _)| a.total_cmp(b));
    }
    Ok(nearest.map(|(_, theirs)| theirs))
}

/// How many parts an area came to, 0 when they couldn't be joined.
fn count(made: &Parts) -> usize {
    made.as_ref().map_or(0, Vec::len)
}

/// Whether `place` lies within [`APART`] of 2 of the parts that an area came to in one of the `tries`, where they came apart.
fn came_apart(place: Point, tries: &[Vec<Polygon>], meter: &mut Meter) -> Result<bool, Exhausted> {
    for parts in tries {
        let mut beside = 0;
        for part in parts {
            meter.charge(1 + part.outline.len() as u64)?;
            let at = |side: &[Point]| matches!(side, [a, b] if distance_to_segment(place, *a, *b) <= APART);
            beside += usize::from(part.outline.windows(2).any(at));
        }
        if beside > 1 {
            return Ok(true);
        }
    }
    Ok(false)
}

/// How many times an area that came apart is moved again at the most, each time closed where it last came apart.
const TRIES: usize = 3;

/// How near 2 parts of an area a place lies, in millimetres, for the area to have come apart there: a little more than 2 sides that
/// keep back by a thread's width each.
const APART: f64 = 1.0;

/// How far apart the middles of 2 shapes' pieces along one edge lie at the most, in millimetres.
const BESIDE: f64 = 0.35;

/// A shape's box, and each piece of its edges: its middle and how far inside its needle would lie on top.
type Laid = (Envelope, Vec<(Point, f64)>);

/// The smaller shapes sewn before the area `index`, near it, as `drawn` before any reached under another.
fn before(shapes: &mut Shapes, drawn: &[Option<Vec<Polygon>>], from: From, index: usize, meter: &mut Meter) -> Result<Vec<Laid>, Failed> {
    let (Some(Some(own)), Some(bounds)) = (drawn.get(index), shapes.bounds(index)) else { return Ok(Vec::new()) };
    let own = area_of(own);
    let mut found = Vec::new();
    for other in 0..index {
        let Some(Some(parts)) = drawn.get(other) else { continue };
        let Some(theirs) = envelope(parts).filter(|theirs| near(&bounds, TOUCHING, theirs)) else { continue };
        if area_of(parts) >= own {
            continue;
        }
        // A column's rails lie inside its edge as an area's edges do.
        let Some(inset) = shapes.rules(other).map(edge::inset).or(shapes.column(other).map(|past| past.inset)) else { continue };
        let laid = if from == From::Thin { edge::laid_thin(parts, inset, meter)? } else { edge::laid(parts, inset, meter)? };
        if !laid.is_empty() {
            found.push((theirs, laid));
        }
    }
    Ok(found)
}

/// Which elements of `shapes` are letters of a word that is small ([`edge::is_small`]), by its tallest letter. A glyph of a font
/// file is digitized alone, where the height of its text is not known.
fn small(shapes: &Shapes, budget: &Budget) -> Vec<bool> {
    let mut small = vec![false; shapes.len()];
    let letters: Vec<openings::Part> = (0..shapes.len())
        .filter(|&at| shapes.rows(at) && shapes.kind(at) == Some(Kind::Area))
        .filter_map(|at| {
            let (region, element) = (shapes.region(at)?, shapes.elements.get(at)?);
            Some(openings::Part { at, colour: element.thread.color, bounds: envelope(region)?, area: region.first()?.clone() })
        })
        .collect();
    // A level bar is as low as a letter, but no letter is so much wider than it is tall.
    let tall = |part: &&openings::Part| (part.bounds.max_y - part.bounds.min_y).max((part.bounds.max_x - part.bounds.min_x) / edge::WIDER);
    for word in openings::words(&letters.iter().collect::<Vec<_>>(), &mut budget.meter()).unwrap_or_default() {
        if word.len() > 1 && edge::is_small(word.iter().map(tall).fold(0.0, f64::max)) {
            for part in word {
                if let Some(slot) = small.get_mut(part.at) {
                    *slot = true;
                }
            }
        }
    }
    small
}
