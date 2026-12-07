//! The base layer: one underlay under the whole design (`REQ-AUTO-028`), said with `SC-I0909`, and with
//! `SC-I0911` of a design that turns it off.
//!
//! The fabric's colour isn't the design's to choose, and on dark fabric a slit between 2 shapes shows as a
//! dark line. So a design digitized automatically first sews one open fill under everything, in one thread,
//! which then lies under each slit (`docs/src/design/image-to-embroidery.md` › Covering the fabric). Its
//! shape is the one that Ink/Stitch's Knockdown Fill tool makes, and with `auto_base_rows` at `lattice` so
//! are its 3 layers of rows. By default it sews one layer, across the rows of the fills on it. No stitch
//! code is new here: this module finds its shape, and the tatami fill sews it.
//!
//! - **The shape** is what the automatic elements paint together once the specks are merged: each area its
//!   region, each line the area its stroke covers, and each part's line or column its part. It is grown by
//!   [`CLOSING`], half a thread, and shrunk by as much, which closes the slits narrower than a thread, and
//!   then offset by `auto_base_offset_mm`. Growing by a length and then moving the edge in by the rest is
//!   the same shape, found in 2 steps.
//! - **Pieces.** Each part of that shape is one fill, without its holes when `auto_base_keep_holes` is off.
//!   A part smaller than the smallest area is left out, as a speck is, and so is a part with no room for a
//!   row: one on which a disc as wide as the base layer's row spacing fits nowhere. Its fill would find no
//!   row and sew round its outline with a warning, under a column that sews an underlay of its own.
//! - **Thread.** The thread that paints the largest area, the first drawn of 2 as large. A part's columns
//!   each paint their part, which counts once.
//! - **Underlay.** Every automatic area then sews no underlay of its own: the base layer is its underlay.
//!
//! A design whose automatic shapes sew as lines and columns alone has no base layer: a column sews the
//! underlay of its width, and a base layer would only lie under that.
//!
//! The design goes by the settings its lowest automatic shape has for the base layer. A shape that needs
//! more work than the budget allows leaves the design without a base layer, said with `SC-W0910`, and each
//! fill keeps the underlay of its settings.

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Fix, Labels, Meter};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::Thread;

use super::order::{Moves, apart, drawn, gap};
use super::{Failed, Shapes, joined, outline, speck};
use crate::auto::{AutoParams, numbered};
use crate::common::MAX_STITCH_LENGTH;
use crate::design::{DesignSettings, Element, FillRule, Hints, Shape};
use crate::generate::jump_of;
use crate::generators::mm;
use crate::generators::tatami::ANGLE;
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops::{area_of, buffered, union};

/// The id of the base layer's first piece. The others are numbered from it, `#2` and so on.
pub(crate) const BASE: &str = "stitchcraft:base";

/// How far the design's outer shape is grown and then shrunk, in millimetres: half a thread 0.4 mm wide, so
/// that a slit narrower than a thread between 2 shapes is part of the shape.
const CLOSING: f64 = 0.2;

/// The row spacing of a fill whose needle points make triangles, as a share of its stitch length: √3/2, the
/// height of a triangle with equal sides.
const ROWS: f64 = 0.866_025_403_784_438_6;

/// The key that turns a fill's underlay on or off.
const UNDERLAY: &str = "fill_underlay";

/// The base layer of a design.
#[derive(Default)]
pub(super) struct Laid {
    /// Its pieces, each a fill; none when the design has no base layer.
    pub(super) pieces: Vec<Element>,
    /// What is said of it.
    pub(super) said: Vec<Diagnostic>,
    /// Its area in mm², when it has pieces.
    area: f64,
}

impl Laid {
    /// The base layer sewn in `thread`, the thread the order starts with (`REQ-AUTO-185`), and said so.
    pub(super) fn threaded(&mut self, thread: &Thread) {
        for piece in &mut self.pieces {
            piece.thread = thread.clone();
        }
        let said = sews_first(&self.pieces, self.area);
        for told in self.said.iter_mut().filter(|told| told.code == Code::AutoBase) {
            told.message.clone_from(&said.message);
        }
    }

    /// Puts the pieces in the order they sew, sewn after `before` and before `next`, the elements on either
    /// side of the base layer, in a design with `settings` (`REQ-AUTO-219`). The order is a short tour that
    /// ends beside `next`, found from it backwards: each piece the one whose box lies nearest the box of the
    /// piece placed after it, then whose box's centre does, then the one found first, as the elements of a
    /// batch are placed. A tour is a guess, so the pieces keep the order they were found in unless the tour
    /// moves less ([`Moves`]). The base layer's pieces all sew in one thread, so the order changes the moves
    /// between them alone. A tour that needs more than `budget`'s work leaves the pieces in the order they
    /// were found, and `SC-I0907` says so.
    pub(super) fn toured(&mut self, before: Option<&Element>, next: Option<&Element>, settings: &DesignSettings, budget: &Budget) -> Option<Diagnostic> {
        let mut meter = budget.meter();
        let Ok(order) = self.shorter(before, next, settings, &mut meter) else {
            let finding = "the order of the base layer's pieces";
            return Some(Failed::Work.said_of_all(Code::AutoOrder, finding, "they sew in the order they were found", budget.max_work));
        };
        let mut pieces: Vec<Option<Element>> = std::mem::take(&mut self.pieces).into_iter().map(Some).collect();
        self.pieces = order.iter().filter_map(|&place| pieces.get_mut(place).and_then(Option::take)).collect();
        None
    }

    /// The places of the pieces in the order of the tour ([`tour`]), or in the order they were found when the
    /// tour moves no less, sewn between `before` and `next` in a design with `settings`, with `meter`'s work.
    fn shorter(&self, before: Option<&Element>, next: Option<&Element>, settings: &DesignSettings, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let toured = tour(&self.pieces, next.and_then(drawn), meter)?;
        let found: Vec<usize> = (0..self.pieces.len()).collect();
        let leg = |element: &Element| (drawn(element), jump_of(element, settings));
        let mut moves = |order: &[usize]| {
            let pieces = order.iter().filter_map(|&place| self.pieces.get(place));
            Moves::of(before.into_iter().chain(pieces).chain(next).map(leg), meter)
        };
        let shorter = moves(&toured)?.fewer(&moves(&found)?);
        Ok(if shorter { toured } else { found })
    }
}

/// The places of `pieces` in the order they sew, a tour that ends beside the box `next`, with `meter`'s
/// work: a unit for each piece looked at each time one is placed ([`Laid::toured`]).
fn tour(pieces: &[Element], next: Option<Envelope>, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
    let boxes: Vec<Option<Envelope>> = pieces.iter().map(drawn).collect();
    let mut left: Vec<usize> = (0..pieces.len()).collect();
    let mut toured = Vec::with_capacity(pieces.len());
    let mut after = next;
    while !left.is_empty() {
        let mut nearest: Option<(usize, [f64; 2])> = None;
        for (at, &piece) in left.iter().enumerate() {
            meter.charge(1)?;
            let found = after.zip(boxes.get(piece).copied().flatten());
            let key = found.map_or([f64::INFINITY; 2], |(after, own)| [gap(&after, &own), apart(&after, &own)]);
            if nearest.is_none_or(|(_, least)| key[0].total_cmp(&least[0]).then(key[1].total_cmp(&least[1])).is_lt()) {
                nearest = Some((at, key));
            }
        }
        let Some((at, _)) = nearest else { break };
        let piece = left.remove(at);
        after = boxes.get(piece).copied().flatten();
        toured.push(piece);
    }
    toured.reverse();
    Ok(toured)
}

/// `SC-I0909` of the base layer of `pieces` and `area` mm², in their thread.
fn sews_first(pieces: &[Element], area: f64) -> Diagnostic {
    let (count, thread) = (pieces.len(), pieces.first().map(|piece| piece.thread.color.to_string()).unwrap_or_default());
    let parts = if count == 1 { "1 piece".to_string() } else { format!("{count} pieces") };
    let message = format!("A base layer of {} mm² in {parts} sews first under the design, in the thread {thread}.", mm(area));
    let off = Fix::Hint("To sew the design without a base layer, turn `auto_base_layer` off.".to_string());
    Diagnostic::new(Code::AutoBase, message).with_fix(off)
}

/// The base layer under the automatic elements of `shapes`, by the settings `rules`, its pieces named with
/// ids that `taken` doesn't hold yet, with `budget`'s work to itself. The automatic areas of `shapes` then
/// sew no underlay of their own. It says `SC-I0909` of the base layer, or of a design that has room for
/// none, and `SC-W0910` when its shape needs more work than the budget allows.
pub(super) fn laid(shapes: &mut Shapes, rules: &AutoParams, taken: &mut Labels, budget: &Budget) -> Laid {
    match pieces(shapes, rules, taken, &mut budget.meter()) {
        Ok(None) => Laid::default(),
        Ok(Some((pieces, area))) if pieces.is_empty() => {
            let message = "No part of the design is wide enough for a base layer, so it sews none, and each fill sews the underlay of its settings.";
            Laid { pieces, said: vec![Diagnostic::new(Code::AutoBase, message)], area }
        }
        Ok(Some((pieces, area))) => Laid { said: vec![sews_first(&pieces, area)], pieces, area },
        Err(failed) => {
            let consequence = "the design sews no base layer, and each fill sews the underlay of its settings";
            Laid {
                pieces: Vec::new(),
                said: vec![failed.said_of_all(Code::AutoBaseLeftOut, "the shape of the base layer", consequence, budget.max_work)],
                area: 0.0,
            }
        }
    }
}

/// What is said of a design that turns its base layer off (`SC-I0911`): fabric may show where the top thread
/// leaves a place bare, since nothing lies under it.
pub(in crate::auto) fn off() -> Diagnostic {
    let message =
        "The base layer is off, so nothing lies under a place that the top thread leaves bare between 2 shapes, and the fabric may show there.";
    Diagnostic::new(Code::AutoBaseOff, message).with_fix(Fix::Hint("To sew a base layer under the design, turn `auto_base_layer` on.".to_string()))
}

/// The pieces of the base layer under the automatic elements of `shapes` and their area, with `meter`'s
/// work; `None` when they paint nothing or none of them is an area. With a piece, the automatic areas'
/// underlays are turned off.
fn pieces(shapes: &mut Shapes, rules: &AutoParams, taken: &mut Labels, meter: &mut Meter) -> Result<Option<(Vec<Element>, f64)>, Failed> {
    let mut painted: Vec<Polygon> = Vec::new();
    // How much each thread paints, in the order the threads are first drawn.
    let mut threads: Vec<(Thread, f64)> = Vec::new();
    // Whether an automatic area sews: a design of lines and columns alone has no base layer.
    let mut filled = false;
    for index in 0..shapes.len() {
        meter.charge(1)?;
        if !shapes.automatic(index) {
            continue;
        }
        shapes.find(index);
        let (Some((_, parts)), Some(element)) = (shapes.paint(index), shapes.elements.get(index)) else { continue };
        // Each column of a part paints the part.
        if painted.ends_with(parts) {
            continue;
        }
        painted.extend_from_slice(parts);
        filled |= shapes.is_area(index);
        match threads.iter_mut().find(|(thread, _)| thread.color == element.thread.color) {
            Some((_, sum)) => *sum += area_of(parts),
            None => threads.push((element.thread.clone(), area_of(parts))),
        }
    }
    let mut most: Option<(Thread, f64)> = None;
    for (thread, area) in threads {
        if most.as_ref().is_none_or(|(_, largest)| area > *largest) {
            most = Some((thread, area));
        }
    }
    let Some((thread, _)) = most.filter(|_| filled) else { return Ok(None) };
    let grown = joined(buffered(&joined(union([painted.as_slice()], meter))?, CLOSING, meter))?;
    let shape = joined(buffered(&grown, rules.auto_base_offset_mm.get() - CLOSING, meter))?;
    let spacing = rules.auto_base_stitch_length_mm.get() * ROWS;
    let mut kept = Vec::new();
    for piece in shape {
        meter.charge(1)?;
        let piece = if rules.auto_base_keep_holes { piece } else { Polygon { holes: Vec::new(), ..piece } };
        if speck(piece.area(), rules.auto_min_area_mm2) {
            continue;
        }
        // A piece has room for a row where a disc as wide as the row spacing fits on it.
        if !joined(buffered(std::slice::from_ref(&piece), -spacing / 2.0, meter))?.is_empty() {
            kept.push(piece);
        }
    }
    let params = sewn_as(rules);
    let mut pieces = Vec::with_capacity(kept.len());
    for (place, piece) in kept.iter().enumerate() {
        // The first piece has the base layer's id, and the others are numbered from it. An id that the
        // design has already steps aside, and fits, as a part's does (`auto::named`).
        let id = ElementId::new(BASE).ok().and_then(|id| if place == 0 { Some(id) } else { numbered(&id, place + 1) });
        let label = taken.claim(id.as_ref().map(ElementId::as_str).unwrap_or(BASE).to_string(), meter)?;
        let id = ElementId::new(label).ok().ok_or(Failed::Work)?;
        let shape = Shape::Fill { path: outline(std::slice::from_ref(piece)), rule: FillRule::NonZero, gradient: None };
        pieces.push(Element {
            id,
            name: None,
            shape,
            thread: thread.clone(),
            params: params.clone(),
            automatic: false,
            lettered: None,
            hints: Hints::default(),
            clips: Vec::new(),
        });
    }
    // The base layer is the underlay of the fills on it.
    if !pieces.is_empty() {
        meter.charge(shapes.len() as u64)?;
        for element in shapes.elements.iter_mut().zip(&shapes.area).filter_map(|(element, area)| area.as_ref().map(|_| element)) {
            element.params.set(UNDERLAY, "false");
        }
    }
    Ok(Some((pieces, area_of(&kept))))
}

/// The value of `auto_base_rows` that sews the base layer in 3 directions.
const LATTICE: &str = "lattice";

/// The parameters of the base layer's fill by `rules`. Either way its stitches are
/// `auto_base_stitch_length_mm` long, in rows that far times [`ROWS`] apart, written to 4 decimals and
/// staggered over 2 rows, and it travels along its outline.
///
/// - **Across**, the default: one layer and no underlay, its rows across those of the fills on it
///   ([`across`]). Every automatic fill has the rows of `auto_fill_angle`, so one layer across them is the
///   underlay a fill is usually given, under all of them at once.
/// - **Lattice**: what Ink/Stitch's Knockdown Fill writes, rows at 0° on an underlay at 60° and −60° with
///   the same length and spacing. Each of the 3 layers travels along the outline, and on the traced dogs
///   3 in 10 of the base layer's millimetres of thread lay there: up to 2.3 fills along the design's edge,
///   under the ends of the rows and the outline (`docs/src/design/image-to-embroidery.md` › Less thread
///   where a design sews thick).
fn sewn_as(rules: &AutoParams) -> ParamSet {
    let length = rules.auto_base_stitch_length_mm.get();
    let (length, spacing) = (length.to_string(), format!("{:.4}", length * ROWS));
    let lattice = rules.auto_base_rows == LATTICE;
    let angle = across(rules.auto_fill_angle).to_string();
    let layers: &[(&str, &str)] = if lattice {
        &[
            (UNDERLAY, "true"),
            ("fill_underlay_angle", "60 -60"),
            ("fill_underlay_max_stitch_length_mm", length.as_str()),
            ("fill_underlay_row_spacing_mm", spacing.as_str()),
            ("underlay_underpath", "false"),
        ]
    } else {
        &[(UNDERLAY, "false"), (ANGLE, angle.as_str())]
    };
    let rows = [(MAX_STITCH_LENGTH, length.as_str()), ("row_spacing_mm", spacing.as_str()), ("staggers", "2"), ("underpath", "false")];
    let mut params = ParamSet::new();
    for (key, value) in rows.iter().chain(layers) {
        params.set(*key, *value);
    }
    params
}

/// What the base layer sews with when no shape sets a rule: test sheet TS-13F lays its squares on it.
#[cfg(test)]
pub(crate) fn sewn_by_default() -> ParamSet {
    sewn_as(&AutoParams::defaults())
}

/// The angle of rows across rows at `angle` degrees: a quarter turn from it, towards 0.
fn across(angle: f64) -> f64 {
    if angle > 0.0 { angle - 90.0 } else { angle + 90.0 }
}
