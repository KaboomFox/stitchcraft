//! Specks: automatic areas, or parts of them, too small to sew (`REQ-AUTO-008`), each said with
//! `SC-I0905`.
//!
//! A trace leaves specks where the picture's pixels were noisy. A fill smaller than the smallest area sews a
//! knot, and leaving it out shows fabric where it was. An area's specks are its parts smaller than its own
//! smallest area (`auto_min_area_mm2`, `REQ-AUTO-020`). So each speck is merged into the automatic area it
//! shares the longest edge with: the area around it when it fills a hole, which then closes, or the rest of
//! its own area, when rounding left the two a hair apart. On a tie, it goes into the area drawn first. A
//! speck that shares no edge with an automatic area has nothing to go into.
//!
//! **A letter's small pieces** (M13.99). A trace tiles its picture, so its specks share an edge. Measured on
//! 409 pictures and 1,455 texts, every speck that shared none was a piece of a letter: the dot of an i, a thin
//! stem, a full stop. Left out, the word read wrong. So such a speck sews as it is drawn when it is at least
//! [`PIECE_WIDTH`] wide on average, its area over its length, and lies within [`PIECE_NEAR`] of a part its own
//! shape keeps ([`piece`]). Narrower, a row of thread would not cover it and it would sew a knot; far from its
//! shape, it is no letter's piece. Any other is left out.
//!
//! **The ground under a speck** (M13.167, `REQ-AUTO-287`). In a drawing with hatched shades, most specks are bits of hatching,
//! and what a bit of hatching beside a letter touches is other specks and the letter. Merged into the letter it sews in the
//! letter's colour, and white shreds hung on every word of a brown sign. But the ground lies under them. So a speck beside an
//! area that lies along less than half of its edge ([`BESIDE`]) is left out where the area that shows under it ([`under`]) is
//! nearer its own colour. An area along more of its edge holds the speck, as it does a dot of noise, and takes it as before.
//!
//! The edge a speck shares with an area is how much of the area's rings lies within [`TOUCHING`] of the
//! speck: the speck grown by that much, and each segment of the rings cut where it crosses the grown
//! speck's rings. Only the segments whose bounds come that near are cut, so a speck costs the work of the
//! rings beside it, and a unit for each other area it looks past. Every area is split into the parts it
//! keeps and its specks first, so a speck goes into what its neighbours keep, never into another speck. A
//! speck merged in is joined to the area; where rounding left a gap between them, the speck grown by
//! [`TOUCHING`] bridges it.
//!
//! Each speck has the budget's work to itself, for where it goes and its measures as a letter's piece. One
//! that needs more is left out, and that is said: put back as drawn, it could overlap a speck merged into
//! its area beside it, and the parts of a region never overlap.

use stitchcraft_core::units::at_least;
use stitchcraft_core::{Budget, Code, Diagnostic, Exhausted, Fix, Meter, Point};
use stitchcraft_plan::palette::color::{Lab, ciede2000};

use super::{Failed, Shapes, TOUCHING, envelope, joined, near, speck};
use crate::auto::marks::Marks;
use crate::generators::mm;
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops;
use crate::normalize::stroke::distance_to_segment;

/// The least width on average of a speck that shares no edge with an automatic area and sews as it is drawn,
/// in millimetres: its area over its length. Most of a thread's width, so that a row of thread covers it.
pub(crate) const PIECE_WIDTH: f64 = 0.3;
/// How near such a speck lies to a part its own shape keeps, in millimetres, to sew as it is drawn: a dot
/// over its stem, a full stop after its letter.
pub(crate) const PIECE_NEAR: f64 = 1.0;
/// The share of a speck's edge that an area lies along to take it whatever lies under it.
const BESIDE: f64 = 0.5;
/// The share of a speck that an area under it covers to show in its place. The trace rounds the edges of both.
const COVERED: f64 = 0.9;

/// The specks of `shapes`' automatic areas merged into their neighbours or left out, each with what is
/// said of it, but those that one of `marks` holds wholly (`REQ-AUTO-104`). Each speck has the budget's
/// work to itself, to be tested against the marks and to find where it goes; one that needs more to test
/// merges as if there were no marks, and one that needs more to place is left out.
pub(super) fn merged(shapes: &mut Shapes, marks: &Marks, budget: &Budget) -> Vec<Diagnostic> {
    // Every area split into the parts it keeps and its specks.
    let mut specks = Vec::new();
    let mut said = Vec::new();
    for index in 0..shapes.len() {
        // An automatic area has its region and its settings of the rules alike.
        let (Some(parts), Some(rules), Some(id)) = (shapes.region(index), shapes.rules(index), shapes.id(index)) else { continue };
        let smallest = rules.auto_min_area_mm2;
        let (mut small, mut kept) = (Vec::new(), Vec::new());
        for part in parts.iter().cloned() {
            if !speck(part.area(), smallest) {
                kept.push(part);
                continue;
            }
            match marks.holding(&part, &mut budget.meter()) {
                Ok(Some(_)) => kept.push(part),
                Ok(None) => small.push(part),
                Err(exhausted) => {
                    let finding = "whether a mark holds this speck";
                    said.push(Failed::from(exhausted).said(
                        Code::AutoKept,
                        finding,
                        "it merges as if there were no mark",
                        budget.max_work,
                        id.clone(),
                    ));
                    small.push(part);
                }
            }
        }
        if small.is_empty() {
            continue;
        }
        let whole = kept.is_empty() && small.len() == 1;
        shapes.set_region(index, kept);
        specks.extend(small.into_iter().map(|speck| Speck { index, speck, whole, smallest }));
    }
    said.reserve(specks.len());
    for speck in specks {
        let Some(id) = shapes.id(speck.index) else { continue };
        let this = speck.this();
        let message = match placed(shapes, &speck, &mut budget.meter()) {
            Ok(Placed::Into(index)) if index == speck.index => {
                format!("{this} is too small to sew, so it is joined to the rest of this area, which it shares the longest edge with.")
            }
            Ok(Placed::Into(index)) => {
                let into = shapes.id(index).map(|id| id.as_str().to_string()).unwrap_or_default();
                format!("{this} is too small to sew, so it is merged into `{into}`, which it shares the longest edge with.")
            }
            Ok(Placed::Shows { ground, beside }) => {
                let named = |index: usize| shapes.id(index).map(|id| id.as_str().to_string()).unwrap_or_default();
                format!(
                    "{this} is too small to sew, so it is left out, and `{}` under it shows: that is nearer its colour than `{}`, which it \
                     shares the longest edge with.",
                    named(ground),
                    named(beside)
                )
            }
            Ok(Placed::Kept) => {
                let message = format!(
                    "{this} is too small to sew on its own and shares no edge with an automatic area, but it is at least {} mm wide and \
                     lies within {} mm of a part its shape sews, so it is sewn as it is drawn.",
                    mm(PIECE_WIDTH),
                    mm(PIECE_NEAR)
                );
                said.push(Diagnostic::new(Code::AutoSpeck, message).with_element(id));
                continue;
            }
            Ok(Placed::Out) => format!("{this} is too small to sew and shares no edge with an automatic area, so it is left out."),
            Err(failed) => {
                said.push(failed.said(Code::AutoSpeck, "where to merge this speck", "it is left out", budget.max_work, id));
                continue;
            }
        };
        said.push(
            Diagnostic::new(Code::AutoSpeck, message).with_element(id).with_fix(Fix::Hint("To sew it as it is drawn, give it settings.".to_string())),
        );
    }
    said
}

/// A speck: a part of the automatic area `index` smaller than its `smallest` area, its only part when
/// `whole`.
struct Speck {
    index: usize,
    speck: Polygon,
    whole: bool,
    smallest: f64,
}

impl Speck {
    /// The speck as its message names it, by its area to a hundredth of a square millimetre, which rounding
    /// leaves under its area's smallest area, and at no less than 0.
    fn this(&self) -> String {
        let below = ((self.smallest * 100.0).round() - 1.0).max(0.0);
        let hundredths = (self.speck.area() * 100.0).round().min(below);
        let area = mm(hundredths / 100.0);
        if self.whole { format!("This area of {area} mm²") } else { format!("A part of this area, of {area} mm²,") }
    }
}

/// Where a speck goes.
enum Placed {
    /// Into the automatic area of this index.
    Into(usize),
    /// Nowhere, so that the area `ground` under it shows, and not into the area `beside` it.
    Shows { ground: usize, beside: usize },
    /// Into its own area as it is drawn, a letter's piece.
    Kept,
    /// Nowhere: it is left out.
    Out,
}

/// Merges `speck` into the automatic area of `shapes` it shares the longest edge with, or leaves it out where the ground under it is
/// nearer its colour ([`ground`]). When it shares an edge with none, puts it back into its own area as it is drawn when it is a letter's piece ([`piece`]).
fn placed(shapes: &mut Shapes, speck: &Speck, meter: &mut Meter) -> Result<Placed, Failed> {
    if let Some(goes) = into(shapes, speck, meter)? {
        return Ok(goes);
    }
    if !piece(shapes, speck, meter)? {
        return Ok(Placed::Out);
    }
    let mut parts = shapes.region(speck.index).map(<[Polygon]>::to_vec).unwrap_or_default();
    parts.push(speck.speck.clone());
    shapes.set_region(speck.index, parts);
    Ok(Placed::Kept)
}

/// Whether `speck` is a letter's piece: at least [`PIECE_WIDTH`] wide on average, its area over its length,
/// the longest distance between 2 points of its outline, and within [`PIECE_NEAR`] of a part its own shape
/// keeps: an automatic area's region, its own included, or the part a narrow part's line, column or rows
/// sew. A unit of `meter`'s work for each pair of points
/// of its outline, and for each point and side of the parts it is measured against.
fn piece(shapes: &Shapes, speck: &Speck, meter: &mut Meter) -> Result<bool, Failed> {
    let outline = &speck.speck.outline;
    let mut length = 0.0_f64;
    for (n, a) in outline.iter().enumerate() {
        let rest = outline.get(n..).unwrap_or_default();
        meter.charge(u64::try_from(rest.len()).unwrap_or(u64::MAX))?;
        length = rest.iter().fold(length, |longest, b| longest.max(a.distance(*b)));
    }
    if !at_least(speck.speck.area() / length, PIECE_WIDTH) {
        return Ok(false);
    }
    for index in 0..shapes.len() {
        meter.charge(1)?;
        if !shapes.same_shape(index, speck.index) {
            continue;
        }
        for part in shapes.known(index).unwrap_or_default() {
            if at_least(PIECE_NEAR, apart(&speck.speck, part, meter)?) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// How near the rings of `a` and `b` come: the least distance from a point of either to a side of the other.
/// A unit of `meter`'s work for each point and side.
pub(in crate::auto) fn apart(a: &Polygon, b: &Polygon, meter: &mut Meter) -> Result<f64, Exhausted> {
    let mut least = f64::INFINITY;
    for (points, sides) in [(a, b), (b, a)] {
        let count = u64::try_from(points.rings().map(<[Point]>::len).sum::<usize>()).unwrap_or(u64::MAX);
        for pair in sides.rings().flat_map(|ring| ring.windows(2)) {
            meter.charge(count)?;
            let [c, d] = [pair[0], pair[1]];
            least = points.rings().flatten().fold(least, |nearest, p| nearest.min(distance_to_segment(*p, c, d)));
        }
    }
    Ok(least)
}

/// The area under `speck` that shows in its place, where it is nearer the speck's colour than the area `beside` it: one along
/// less than [`BESIDE`] of its edge, `shared` millimetres. `None` where the speck goes into that area.
fn ground(shapes: &Shapes, speck: &Speck, (beside, shared): (usize, f64), meter: &mut Meter) -> Result<Option<usize>, Failed> {
    let edge: f64 = speck.speck.rings().flat_map(|ring| ring.windows(2)).map(|side| side[0].distance(side[1])).sum();
    if at_least(shared, BESIDE * edge) {
        return Ok(None);
    }
    let Some(under) = under(shapes, speck, meter)? else { return Ok(None) };
    let colour = |index: usize| shapes.elements.get(index).map(|element| Lab::from_rgb(element.thread.color));
    let (Some(own), Some(low), Some(near)) = (colour(speck.index), colour(under), colour(beside)) else { return Ok(None) };
    Ok((ciede2000(own, low) < ciede2000(own, near)).then_some(under))
}

/// The area of `shapes` that shows where `speck` is left out: of those drawn before it that cover [`COVERED`] of it, the last.
/// The parts of an area near the speck are cut to its bounds first, so an area costs a unit of `meter`'s work for each point of
/// those parts.
fn under(shapes: &Shapes, speck: &Speck, meter: &mut Meter) -> Result<Option<usize>, Failed> {
    let speck_at = Envelope::of(&speck.speck.outline);
    for index in (0..speck.index).rev() {
        meter.charge(1)?;
        if !shapes.is_area(index) {
            continue;
        }
        let parts = shapes.region(index).unwrap_or_default();
        let by: Vec<Polygon> = parts.iter().filter(|part| near(&Envelope::of(&part.outline), 0.0, &speck_at)).cloned().collect();
        let by = ops::windowed(by, &speck_at, meter)?;
        if by.is_empty() {
            continue;
        }
        let covered = joined(ops::intersection(&by, std::slice::from_ref(&speck.speck), meter))?;
        if at_least(ops::area_of(&covered), COVERED * speck.speck.area()) {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

/// Merges `speck` into the automatic area of `shapes` it shares the longest edge with, its own included, unless the ground under
/// it shows in its place ([`ground`]), and says which; `None` when it shares no edge with one.
fn into(shapes: &mut Shapes, speck: &Speck, meter: &mut Meter) -> Result<Option<Placed>, Failed> {
    let zone = joined(ops::buffered(std::slice::from_ref(&speck.speck), TOUCHING, meter))?;
    let Some(bounds) = envelope(&zone) else { return Ok(None) };
    let mut best: Option<(usize, f64)> = None;
    for index in 0..shapes.len() {
        meter.charge(1)?;
        if !shapes.is_area(index) || !shapes.bounds(index).is_some_and(|area| near(&area, 0.0, &bounds)) {
            continue;
        }
        let Some(parts) = shapes.region(index) else { continue };
        let shared = shared(parts, &zone, &bounds, meter)?;
        if shared > 0.0 && best.is_none_or(|(_, longest)| shared > longest) {
            best = Some((index, shared));
        }
    }
    let Some((index, shared)) = best else { return Ok(None) };
    if let Some(ground) = ground(shapes, speck, (index, shared), meter)? {
        return Ok(Some(Placed::Shows { ground, beside: index }));
    }
    let parts = shapes.region(index).map(<[Polygon]>::to_vec).unwrap_or_default();
    let mut merged = joined(ops::union([parts.as_slice(), std::slice::from_ref(&speck.speck)], meter))?;
    // Joined, the speck closes up with the area; apart, rounding left a gap, which the zone bridges.
    if merged.len() > parts.len() {
        merged = joined(ops::union([parts.as_slice(), zone.as_slice()], meter))?;
    }
    shapes.set_region(index, merged);
    Ok(Some(Placed::Into(index)))
}

/// How long a stretch of the rings of `parts` lies within `zone`, whose bounds are `bounds`.
pub(super) fn shared(parts: &[Polygon], zone: &[Polygon], bounds: &Envelope, meter: &mut Meter) -> Result<f64, Failed> {
    let mut length = 0.0;
    for ring in parts.iter().flat_map(Polygon::rings) {
        for pair in ring.windows(2) {
            meter.charge(1)?;
            let [a, b] = [pair[0], pair[1]];
            if near(&Envelope::of(&[a, b]), 0.0, bounds) {
                length += within(a, b, zone, meter)?;
            }
        }
    }
    Ok(length)
}

/// How long a stretch of the segment from `a` to `b` lies within `zone`: the segment cut where it crosses
/// the zone's rings, and each piece kept when its middle lies in the zone.
pub(super) fn within(a: Point, b: Point, zone: &[Polygon], meter: &mut Meter) -> Result<f64, Failed> {
    let mut cuts = vec![0.0, 1.0];
    for ring in zone.iter().flat_map(Polygon::rings) {
        for pair in ring.windows(2) {
            meter.charge(1)?;
            cuts.extend(crossing(a, b, pair[0], pair[1]));
        }
    }
    cuts.sort_by(f64::total_cmp);
    let mut inside = 0.0;
    for pair in cuts.windows(2) {
        let [from, to] = [pair[0], pair[1]];
        if zone.iter().any(|part| part.covers(a.lerp(b, (from + to) / 2.0))) {
            inside += to - from;
        }
    }
    Ok(inside * a.distance(b))
}

/// Where along the segment from `a` to `b`, as a fraction of it, it crosses the segment from `c` to `d`;
/// `None` when they don't cross, or run side by side.
pub(super) fn crossing(a: Point, b: Point, c: Point, d: Point) -> Option<f64> {
    let (ab, cd, ac) = ((b.x() - a.x(), b.y() - a.y()), (d.x() - c.x(), d.y() - c.y()), (c.x() - a.x(), c.y() - a.y()));
    let cross = |u: (f64, f64), v: (f64, f64)| u.0 * v.1 - u.1 * v.0;
    let denominator = cross(ab, cd);
    if denominator == 0.0 {
        return None;
    }
    let (t, s) = (cross(ac, cd) / denominator, cross(ac, ab) / denominator);
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&s)).then_some(t)
}

#[cfg(test)]
mod tests;
