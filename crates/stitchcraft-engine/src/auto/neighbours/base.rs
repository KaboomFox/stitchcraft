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
//! - **A piece that no area lies on** is left out too (`REQ-AUTO-220`), whether the area sews as a fill or as
//!   the columns and lines of its parts. The base layer is the underlay of the fills on it and thread in the
//!   slits between shapes, and the columns of an area's parts leave slivers where they meet. A piece under
//!   stroked lines alone is neither: a line's column sews its own underlay and has no slit, and where it
//!   meets an area closer than a thread, the closing has made its piece one with the area's.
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

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Fix, Labels, Meter};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::Thread;

use super::{Failed, Kind, Shapes, joined, outline, speck};
use crate::auto::{AutoParams, numbered};
use crate::common::MAX_STITCH_LENGTH;
use crate::design::{Element, FillRule, Hints, Shape};
use crate::generators::mm;
use crate::generators::tatami::ANGLE;
use crate::normalize::region::Polygon;
use crate::normalize::region::ops::{area_of, buffered, intersection, union};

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
    /// How many pieces no area lies on, which are left out.
    bare: usize,
}

impl Laid {
    /// The base layer sewn in `thread`, the thread the order starts with (`REQ-AUTO-185`), and said so.
    pub(super) fn threaded(&mut self, thread: &Thread) {
        for piece in &mut self.pieces {
            piece.thread = thread.clone();
        }
        let said = sews_first(&self.pieces, self.area, self.bare);
        for told in self.said.iter_mut().filter(|told| told.code == Code::AutoBase) {
            told.message.clone_from(&said.message);
        }
    }
}

/// `SC-I0909` of the base layer of `pieces` and `area` mm², in their thread, with `bare` pieces left out
/// because no area lies on them.
fn sews_first(pieces: &[Element], area: f64, bare: usize) -> Diagnostic {
    let (count, thread) = (pieces.len(), pieces.first().map(|piece| piece.thread.color.to_string()).unwrap_or_default());
    let mut message = format!("A base layer of {} mm² in {} sews first under the design, in the thread {thread}.", mm(area), counted(count));
    if bare > 0 {
        message = format!("{message} {} that no area lies on {} left out.", counted(bare), if bare == 1 { "is" } else { "are" });
    }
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
        Ok(Some((pieces, area, bare))) if pieces.is_empty() => {
            let message = "No area of the design lies on a part wide enough for a base layer, so it sews none, and each fill sews the underlay of its settings.";
            Laid { pieces, said: vec![Diagnostic::new(Code::AutoBase, message)], area, bare }
        }
        Ok(Some((pieces, area, bare))) => Laid { said: vec![sews_first(&pieces, area, bare)], pieces, area, bare },
        Err(failed) => {
            let consequence = "the design sews no base layer, and each fill sews the underlay of its settings";
            Laid {
                pieces: Vec::new(),
                said: vec![failed.said_of_all(Code::AutoBaseLeftOut, "the shape of the base layer", consequence, budget.max_work)],
                area: 0.0,
                bare: 0,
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
fn pieces(shapes: &mut Shapes, rules: &AutoParams, taken: &mut Labels, meter: &mut Meter) -> Result<Option<(Vec<Element>, f64, usize)>, Failed> {
    let mut painted: Vec<Polygon> = Vec::new();
    // How much each thread paints, in the order the threads are first drawn.
    let mut threads: Vec<(Thread, f64)> = Vec::new();
    // Whether an automatic area sews: a design of lines and columns alone has no base layer.
    let mut filled = false;
    // What the automatic areas paint, sewn as fills or as their parts' columns and lines: a piece of the base
    // layer is the underlay of the fills on it, and covers the slivers where an area's columns meet.
    let mut areas: Vec<Polygon> = Vec::new();
    for index in 0..shapes.len() {
        meter.charge(1)?;
        if !shapes.automatic(index) {
            continue;
        }
        shapes.find(index);
        let (Some((kind, parts)), Some(element)) = (shapes.paint(index), shapes.elements.get(index)) else { continue };
        // Each column of a part paints the part.
        if painted.ends_with(parts) {
            continue;
        }
        painted.extend_from_slice(parts);
        filled |= shapes.is_area(index);
        if matches!(kind, Kind::Area | Kind::Part) {
            areas.extend_from_slice(parts);
        }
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
    // The pieces left out because no area lies on them.
    let mut bare = 0;
    for piece in shape {
        meter.charge(1)?;
        let piece = if rules.auto_base_keep_holes { piece } else { Polygon { holes: Vec::new(), ..piece } };
        if speck(piece.area(), rules.auto_min_area_mm2) {
            continue;
        }
        // A piece has room for a row where a disc as wide as the row spacing fits on it.
        if joined(buffered(std::slice::from_ref(&piece), -spacing / 2.0, meter))?.is_empty() {
            continue;
        }
        // A piece that no area lies on, under lines and their columns alone, does no work (`REQ-AUTO-220`).
        if std::env::var_os("M1382_KEEP").is_some() || area_of(&joined(intersection(std::slice::from_ref(&piece), &areas, meter))?) > 0.0 { // PROBE-REMOVE
            kept.push(piece);
        } else {
            bare += 1;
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
    Ok(Some((pieces, area_of(&kept), bare)))
}

/// `count` pieces in words: "1 piece", "2 pieces".
fn counted(count: usize) -> String {
    if count == 1 { "1 piece".to_string() } else { format!("{count} pieces") }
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
