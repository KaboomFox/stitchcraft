//! Small letters sewn as rows (`REQ-FONT-068`): a narrow part of a glyph whose text runs sews as a plain
//! tatami fill.
//!
//! Design: `docs/src/design/fonts.md` › Small letters as rows. A text whose median stroke is narrower than
//! `COLUMNS_FROM` of the narrowest lettering column doesn't sew satin (`REQ-FONT-060`). It ran along its strokes
//! before M15.30, and at capitals 4 to 6 mm a running line lays about 0.4 mm of thread along a stroke 0.4 to 0.6 mm wide, and measured inside the
//! letters a quarter to a third of each letter was left bare. Sewn as satin from 5 mm, the strokes fanned:
//! each column was widened to the narrowest lettering column, and its stitches turned about the inside of each
//! tight bend. So such a part sews as the fill does, in straight rows one way at the fill's own angle and row
//! spacing, the rows filling the letter's shape edge to edge. It has no underlay and no pull compensation: a
//! stroke this narrow has no room for either, as a glyph's bare column has none (`REQ-FONT-059`). It doesn't
//! grow by `expand_mm`. Rows shorter than the shortest stitch thin away as any fill's do. A dot too short for
//! its lines still runs round its outline (`REQ-FONT-067`).

use stitchcraft_params::{Family, ParamSet, StitchType};

use crate::design::{FillRule, Shape};
use crate::generators::pull::PULL_COMPENSATION;
use crate::generators::tatami::{EXPAND, FILL_UNDERLAY};
use crate::normalize::region::Polygon;

/// `part` as a plain tatami fill with the settings `params`, but no underlay, no pull compensation and no
/// expansion.
pub(super) fn sewn(params: &ParamSet, part: &Polygon) -> (Shape, ParamSet) {
    let mut params = params.clone();
    params.set(Family::Fill.method_param(), StitchType::TatamiFill.id());
    params.set(FILL_UNDERLAY, "false");
    params.set(PULL_COMPENSATION, "0");
    params.set(EXPAND, "0");
    (Shape::Fill { path: super::outline(std::slice::from_ref(part)), rule: FillRule::NonZero, gradient: None }, params)
}
