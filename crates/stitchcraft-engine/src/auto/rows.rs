//! Letters and narrow parts sewn as rows (`REQ-AUTO-226` to `REQ-AUTO-228`): every part of an automatic area,
//! a glyph's included, narrow enough for satin columns or a running stitch, sews as rows of a plain tatami fill.
//!
//! Design: `docs/src/design/image-to-embroidery.md` › Narrow parts as rows, and `docs/src/design/fonts.md` ›
//! Letters as rows. Satin letters of about 6 to 12 mm sewed thicker than C's flat rows: where a column ends
//! under another, at every T, apex and join, both columns' pull compensation lay over each other, and round
//! bends and in rings a column's stitches fanned. Measured on 2026-12-14, satin on satin and a column crowding
//! carried half of the thread above one layer at the thickest spots of 30 logos and texts. Sewn as rows, a
//! letter lies flat edge to edge, and no column meets another.
//!
//! So [`Gathered`] collects a shape's narrow parts and its filled parts, and [`Gathered::pieces`] joins them and
//! cuts them into their connected pieces, a letter or a dot each. Each piece is a fill of its own ([`settings`]):
//! a fill of a whole shape visits a word's letters in its own order and crosses back and forth between them,
//! while pieces sew nearest next, as any other elements do, and none reaches under another of its shape
//! (`neighbours::under`). The fill has no outline: its rows reach the edge, and the outline would lay a second
//! line of thread round each letter. It has no underlay of its own: on a part this small the underlay and the
//! run along the edge that reaches it lay a second layer of thread (a lone square 1 mm across sewed 1.92
//! times one layer with it, 1.71 without), and set in from the edges, as C sets its own, it shrank letters into
//! slivers. On a design with a base layer the base layer is the underlay. It has C's 0.2 mm of pull
//! compensation at each end of a row ([`ROW_PULL`]), and no expansion.
//!
//! A dot of a glyph too short for its lines still runs round its outline (`REQ-FONT-067`). A shape that names
//! its stitch (`auto_stitch`), and one that turns `auto_narrow_rows` off, sews as the rules choose
//! ([`on`]).

use stitchcraft_core::{Exhausted, Meter};
use stitchcraft_params::{Family, ParamSet, StitchType};
use stitchcraft_plan::profiles::REFERENCE;

use super::narrow::Along;
use super::{AutoParams, Digitized, letters, numbered, outline, part};
use crate::design::{Element, FillRule, Shape};
use crate::generators::pull::PULL_COMPENSATION;
use crate::generators::tatami::{EXPAND, FILL_UNDERLAY};
use crate::normalize::region::{Polygon, ops};

/// How much longer each row of a rows fill is at each end, in millimetres: C's pull compensation for a fill's
/// rows.
pub(super) const ROW_PULL: f64 = 0.2;

/// Whether a shape with the rules `rules` sews its narrow parts as rows: `auto_narrow_rows` on, and its stitch
/// left to the rules.
pub(super) fn on(rules: &AutoParams) -> bool {
    rules.auto_narrow_rows && rules.auto_stitch == "auto"
}

/// The parts of a shape that sew as rows: its filled parts, and each part narrow enough for satin columns or a
/// line, but a glyph's dot.
pub(super) struct Gathered {
    /// The parts, in their order.
    parts: Vec<Polygon>,
    /// Whether a narrow part is among them, which turns the outline off on all the shape's fills.
    pub(super) rowed: bool,
}

impl Gathered {
    /// The parts of a shape whose filled parts are `filled`.
    pub(super) fn new(filled: &[Polygon]) -> Self {
        Gathered { parts: filled.to_vec(), rowed: false }
    }

    /// `along`, a part of the shape sewn along its middle, taken into the rows, `None`; or `along` itself when
    /// it is a dot too short for its lines, which sews as before. A part sewn as columns takes its columns'
    /// places out of `rooms`, a glyph's fabric beside each column, which go column by column.
    pub(super) fn take<T>(&mut self, along: Along, rooms: Option<&mut impl Iterator<Item = T>>) -> Option<Along> {
        let part = match along {
            Along::Narrow(narrow) if letters::round(&narrow.lines, REFERENCE.min_stitch.get()) => return Some(Along::Narrow(narrow)),
            Along::Narrow(narrow) => narrow.part,
            Along::Columns(found) => {
                let columns = found.sewn.iter().filter(|column| matches!(column, super::columns::Sewn::Satin { .. })).count();
                if let Some(rooms) = rooms {
                    rooms.take(columns).for_each(drop);
                }
                found.part
            }
        };
        self.parts.push(part);
        self.rowed = true;
        None
    }

    /// The parts joined and cut into their connected pieces, a letter or a dot each, in the order the join gives
    /// them, with `meter`'s work; `Ok(None)` when the region code can't join them, a bug.
    pub(super) fn pieces(&self, meter: &mut Meter) -> Result<Option<Vec<Polygon>>, Exhausted> {
        Ok(ops::union([self.parts.as_slice()], meter)?.ok())
    }

    /// Whether no part was gathered.
    pub(super) fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }
}

/// `along`, a part of a shape, taken into `gathered`, its rows, when the shape sews rows ([`Gathered::take`]): `None`
/// when it is taken, else `along` as it is.
pub(super) fn taken<T>(gathered: Option<&mut Gathered>, along: Along, rooms: Option<&mut impl Iterator<Item = T>>) -> Option<Along> {
    match gathered {
        Some(gathered) => gathered.take(along, rooms),
        None => Some(along),
    }
}

/// Adds to `made` a fill for each connected piece of `gathered`, a letter or a dot (`REQ-AUTO-227`), with the
/// settings `params` of the shape `element` that they are parts of, named as its other parts are, with `meter`'s
/// work. `false` when the region code can't join the parts, a bug: the shape is then sewn as it is, and its fill
/// says so.
pub(super) fn sewn(made: &mut Digitized, element: &Element, params: &ParamSet, gathered: &Gathered, meter: &mut Meter) -> Result<bool, Exhausted> {
    if gathered.is_empty() {
        return Ok(true);
    }
    let Some(pieces) = gathered.pieces(meter)? else { return Ok(false) };
    for piece in pieces {
        let id = if made.elements.is_empty() { Some(element.id.clone()) } else { numbered(&element.id, made.elements.len() + 1) };
        // A numbered id fits by construction ([`numbered`]); one that did not would only leave the piece out.
        let Some(id) = id else { continue };
        let shape = Shape::Fill { path: outline(std::slice::from_ref(&piece)), rule: FillRule::NonZero, gradient: None };
        made.rows.push(made.elements.len());
        made.add(part(element, id, shape, settings(params)), None);
    }
    Ok(true)
}

/// Marks every fill of `made` as rows when the shape sewed a narrow part as rows (`rowed`): its fills, the pieces
/// and those that guides steer, lie edge to edge, and none has an outline (`REQ-AUTO-228`).
pub(super) fn edge_to_edge(made: &mut Digitized, rowed: bool) {
    if rowed {
        made.rows = made.elements.iter().enumerate().filter(|(_, element)| matches!(element.shape, Shape::Fill { .. })).map(|(at, _)| at).collect();
    }
}

/// The settings of a piece sewn as rows, from its shape's `params`: a plain tatami fill with no underlay of its
/// own, [`ROW_PULL`] of pull compensation and no expansion.
pub(super) fn settings(params: &ParamSet) -> ParamSet {
    let mut params = params.clone();
    params.set(Family::Fill.method_param(), StitchType::TatamiFill.id());
    params.set(FILL_UNDERLAY, "false");
    params.set(PULL_COMPENSATION, ROW_PULL.to_string().as_str());
    params.set(EXPAND, "0");
    params
}
