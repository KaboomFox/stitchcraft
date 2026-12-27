//! Letters and narrow parts sewn as rows (`REQ-AUTO-226` to `REQ-AUTO-228`): every part of an automatic area,
//! a glyph's included, narrow enough for satin columns or a running stitch, sews as rows of a plain tatami fill.
//!
//! Design: `docs/src/design/image-to-embroidery.md` › Narrow parts sew as rows, and `docs/src/design/fonts.md` ›
//! Letters as rows. Satin letters of about 6 to 12 mm sewed thicker than C's flat rows: where a column ends
//! under another, at every T, apex and join, both columns' pull compensation lay over each other, and round
//! bends and in rings a column's stitches fanned. Measured on 2026-12-14, satin on satin and a column crowding
//! carried half of the thread above one layer at the thickest spots of 30 logos and texts. Sewn as rows, a
//! letter lies flat edge to edge, and no column meets another.
//!
//! So [`Gathered`] collects a shape's narrow parts and its filled parts, and [`pieces`] joins them and cuts
//! them into their connected pieces, a letter or a dot each. Each piece is a fill of its own ([`settings`]): a
//! fill of a whole shape visits a word's letters in its own order and crosses back and forth between them,
//! while pieces sew nearest next, as any other elements do, and none reaches under another of its shape
//! (`neighbours::under`). The shape's fills have no outline (`neighbours::outline`): their rows reach the edge,
//! and an outline would lay a second line of thread round each letter. A piece has no underlay of its own: on
//! a part this small the underlay and the run along the edge that reaches it lay a second layer of thread (a
//! lone square 1 mm across sewed 1.92 times one layer with it, 1.71 without), and set in from the edges, as C
//! sets its own, it shrank letters into slivers. On a design with a base layer the base layer is the underlay.
//! It has C's 0.2 mm of pull compensation at each end of a row ([`ROW_PULL`]), and no expansion.
//!
//! A dot of a glyph too short for its lines still runs round its outline (`REQ-FONT-067`). A picture's dot sews as rows, but
//! one too small for a row runs round its outline too (`REQ-AUTO-257`). A shape that names
//! its stitch (`auto_stitch`), and one that turns `auto_narrow_rows` off, sews as the rules choose ([`on`]).

use stitchcraft_core::{Exhausted, Meter};
use stitchcraft_params::{Family, ParamSet, StitchType};
use stitchcraft_plan::profiles::REFERENCE;

use super::narrow::Along;
use super::{AutoParams, Digitized, letters, numbered, outline, part};
use crate::design::{Element, FillRule, Shape};
use crate::generators::pull::PULL_COMPENSATION;
use crate::generators::tatami::{CLEAR_ROW_ENDS, EXPAND, FILL_UNDERLAY, ONWARD, ROWS_ORDER};
use crate::normalize::region::{Polygon, TINY_PART, ops};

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
pub(super) struct Gathered(Vec<Polygon>);

impl Gathered {
    /// The parts of a shape whose filled parts are `filled`.
    pub(super) fn new(filled: &[Polygon]) -> Self {
        Gathered(filled.to_vec())
    }
}

/// `along`, a part of a shape sewn along its middle, taken into `gathered`, the shape's rows, when it sews rows:
/// `None` when it is taken. A part too short for its lines, a dot, comes back as it is, but with `dots` only when it is so small
/// that a fill leaves it out ([`TINY_PART`]). So does any part of a shape that doesn't sew rows.
pub(super) fn taken(gathered: Option<&mut Gathered>, along: Along, dots: bool) -> Option<Along> {
    let Some(gathered) = gathered else { return Some(along) };
    match along {
        Along::Narrow(narrow) if letters::round(&narrow.lines, REFERENCE.min_stitch.get()) && (!dots || narrow.part.area() <= TINY_PART) => {
            Some(Along::Narrow(narrow))
        }
        Along::Narrow(narrow) => {
            gathered.0.push(narrow.part);
            None
        }
        Along::Columns(found) => {
            gathered.0.push(found.part);
            None
        }
    }
}

/// The parts of `gathered` joined and cut into their connected pieces, a letter or a dot each, in the order the
/// join gives them, with `meter`'s work: none without rows, and `Err` when the region code can't join them, a
/// bug.
pub(super) fn pieces(gathered: Option<&Gathered>, meter: &mut Meter) -> Result<Result<Vec<Polygon>, ()>, Exhausted> {
    let Some(Gathered(parts)) = gathered else { return Ok(Ok(Vec::new())) };
    Ok(ops::union([parts.as_slice()], meter)?.map_err(drop))
}

/// Adds to `made` a fill of rows for each of `pieces`, with the settings `params` of the shape `element` that
/// they are parts of and its `rules` ([`settings`]), named as its other parts are.
pub(super) fn add(made: &mut Digitized, element: &Element, (params, rules): (&ParamSet, &AutoParams), pieces: Vec<Polygon>) {
    for piece in pieces {
        let id = if made.elements.is_empty() { Some(element.id.clone()) } else { numbered(&element.id, made.elements.len() + 1) };
        // A numbered id fits by construction ([`numbered`]); one that did not would only leave the piece out.
        let Some(id) = id else { continue };
        let shape = Shape::Fill { path: outline(std::slice::from_ref(&piece)), rule: FillRule::NonZero, gradient: None };
        made.add(part(element, id, shape, settings(params, rules)), None);
    }
}

/// `element`, a shape whose parts sewn as rows the region code can't join into pieces, a bug, sewn as it is drawn,
/// a fill whose own region code says so, with what was said of its parts, `made`'s.
pub(super) fn as_drawn(element: &Element, made: Digitized) -> Digitized {
    Digitized { diagnostics: made.diagnostics, ..super::itself(element, Some(super::Stitches::Fill)) }
}

/// The settings of a piece sewn as rows, from its shape's `params` and `rules`: a plain tatami fill with no
/// underlay of its own, [`ROW_PULL`] of pull compensation and no expansion, its rows' needle points clear of
/// their ends (`clear_row_ends`, `REQ-AUTO-230`) unless the rules' `auto_clear_row_ends` is off.
pub(super) fn settings(params: &ParamSet, rules: &AutoParams) -> ParamSet {
    let mut params = params.clone();
    params.set(Family::Fill.method_param(), StitchType::TatamiFill.id());
    params.set(FILL_UNDERLAY, "false");
    params.set(PULL_COMPENSATION, ROW_PULL.to_string().as_str());
    params.set(EXPAND, "0");
    if rules.auto_clear_row_ends {
        params.set(CLEAR_ROW_ENDS, "true");
    }
    if rules.auto_rows_onward {
        params.set(ROWS_ORDER, ONWARD);
    }
    params
}

#[cfg(test)]
mod tests {
    // Test code may unwrap (clippy.toml allows it in tests).
    #![allow(clippy::unwrap_used)]

    use stitchcraft_core::{Code, Diagnostic, ElementId, Point};
    use stitchcraft_plan::{Rgb, Thread};

    use super::super::{Digitized, Stitches};
    use crate::design::{Element, FillRule, Hints, Path, Segment, Shape, Subpath};

    #[test]
    fn req_auto_227_parts_the_region_code_can_t_join_sew_as_drawn() {
        // A shape whose parts can't be joined into pieces, a bug of the region code that no drawing is known to
        // reach: it sews as itself, an ordinary fill, and keeps what was said of its parts.
        let p = |x: f64, y: f64| Point::new(x, y).unwrap();
        let ring = Subpath { start: p(0.0, 0.0), segments: vec![Segment::Line(p(10.0, 0.0)), Segment::Line(p(10.0, 2.0))], closed: true };
        let element = Element {
            id: ElementId::new("t").unwrap(),
            name: None,
            shape: Shape::Fill { path: Path { subpaths: vec![ring] }, rule: FillRule::NonZero, gradient: None },
            thread: Thread::new(Rgb::new(0, 0, 0)),
            params: Default::default(),
            automatic: true,
            lettered: None,
            hints: Hints::default(),
            clips: Vec::new(),
        };
        let said = vec![Diagnostic::new(Code::InternalCheckFailed, "A part could not be measured.")];
        let mut made = Digitized { diagnostics: said.clone(), ..Digitized::default() };
        made.add(element.clone(), None);
        let drawn = super::as_drawn(&element, made);
        assert_eq!(drawn.elements, [Element { automatic: false, ..element }]);
        assert_eq!((drawn.diagnostics, drawn.stitches, drawn.rows), (said, Some(Stitches::Fill), false));
    }
}
