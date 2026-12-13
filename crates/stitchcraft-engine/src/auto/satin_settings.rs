//! The settings of a satin column that automatic digitizing makes: its underlay by its width (`REQ-AUTO-018`,
//! `REQ-AUTO-075`), its pull compensation, and what keeps its edges (`REQ-AUTO-084`, `REQ-AUTO-085`,
//! `REQ-AUTO-086`). A glyph of a font file's column takes its own pull compensation, spacing and underlay by its
//! width ([`super::letters`], `REQ-FONT-058`, `REQ-FONT-059`).
//!
//! Design: `docs/src/design/image-to-embroidery.md` › Which stitch a shape gets, and `docs/src/design/fonts.md`
//! › Thin strokes and small letters. They are one place, so that a picture's column and a glyph's differ only
//! by what the glyph's own rules change.

use stitchcraft_core::Mm;
use stitchcraft_params::ParamSet;

use super::letters::Column;
use super::{AutoParams, BEND_OPENED, CONTOUR_FROM, CROWDED_CLOSER_THAN, CROWDED_INSETS, EDGE_REACH, ZIGZAG_ABOVE, at_most, params};
use crate::generators::pull::PULL_COMPENSATION;
use crate::generators::satin::{
    BEND_OPEN, CENTER_WALK_UNDERLAY, CENTER_WALK_UNDERLAY_REPEATS, CONTOUR_UNDERLAY, END_AT_NEAREST_POINT, EVEN_ZIGZAG, POINT_TAPER, SATIN_COLUMN,
    SHORT_STITCH_DISTANCE, SHORT_STITCH_INSET, START_AT_NEAREST_POINT, ZIGZAG_SPACING, ZIGZAG_UNDERLAY,
};

/// The settings of a satin column of an area's part `width` wide, whose shape's settings are `shape` and settings
/// of the rules `rules`, whose rails pair evenly when `even` and run along a hole kept open where `open` says:
/// [`satin_params`] and [`edges`], with the pull compensation of the rules on each side. A glyph's column goes by
/// `glyph`, its own pull compensation on each side, spacing and underlay (`REQ-FONT-058`, `REQ-FONT-059`).
pub(super) fn column(
    shape: &ParamSet,
    width: Mm,
    rules: &AutoParams,
    (even, open): (bool, [bool; 2]),
    glyph: Option<&Column>,
    closed: bool,
) -> ParamSet {
    let Some(glyph) = glyph else {
        let mut params = satin_params(shape, width, rules);
        even_zigzag(&mut params, shape, width, rules, closed);
        let reach = picture_pull(width, rules);
        edges(&mut params, shape, width, [reach, reach], even, open);
        return params;
    };
    let mut params = if glyph.bare { bare_params(shape, rules) } else { satin_params(shape, width, rules) };
    even_zigzag(&mut params, shape, width, rules, closed);
    let [a, b] = glyph.pull;
    let pull = if a == b { a.to_string() } else { format!("{a} {b}") };
    params.set(PULL_COMPENSATION, pull.as_str());
    if let Some(spacing) = glyph.spacing {
        params.set(ZIGZAG_SPACING, spacing.to_string().as_str());
    }
    edges(&mut params, shape, width, glyph.pull, even, open);
    params
}

/// The pull compensation on each side of a picture's column `width` wide: the rules', or with the experiment
/// `SC_X_PULL_SHARE=1` a glyph's column's by its width (`letters::own_pull`).
fn picture_pull(width: Mm, rules: &AutoParams) -> f64 {
    if super::x_corners::pull_share() { super::letters::own_pull(width.get(), rules) } else { rules.auto_pull_compensation_mm.get() }
}

/// EXPERIMENT (x/narrow, `SC_X_THIN=column`): the settings of an automatic stroke's column `width` wide, about
/// 1 mm, whose shape's settings are `shape`, as a glyph's narrow column has them: pull compensation on each side
/// a share of its width (`letters::own_pull`), no underlay, and the spacing of a glyph's column as wide.
pub(super) fn x_thin(shape: &ParamSet, width: Mm, rules: &AutoParams) -> ParamSet {
    let pull = super::letters::own_pull(width.get(), rules);
    let factor = super::letters::spacing(width);
    let spacing = crate::generators::satin::SatinParams::from_set(shape)
        .ok()
        .filter(|_| factor != 1.0)
        .map(|read| (read.params.zigzag_spacing_mm.get() * factor * 1000.0).round() / 1000.0);
    let glyph = Column { pull: [pull, pull], spacing, bare: true };
    column(shape, width, rules, (false, [false; 2]), Some(&glyph), false)
}

/// [`satin_params`] of a column with no underlay, a glyph's too narrow for one (`REQ-FONT-059`): its stitches
/// sew straight onto the fabric, and it starts where the order brings the needle.
fn bare_params(shape: &ParamSet, rules: &AutoParams) -> ParamSet {
    // A width from which a column has a contour, so that no walk's settings are made; the underlay goes after.
    let mut params = satin_params(shape, CONTOUR_FROM, rules);
    for key in underlay(CONTOUR_FROM) {
        params.set(*key, "false");
    }
    params
}

/// The underlays an automatic satin column `width` wide turns on (`REQ-AUTO-018`), each width compared to
/// the micrometre: a centre walk below [`CONTOUR_FROM`], a contour up to [`ZIGZAG_ABOVE`], and a contour and a
/// zigzag wider. A narrow column needs only a walk down its middle to hold its stitches up; a wider one a
/// contour inside its edges to keep them sharp, and a wide one a zigzag as well, to lift its stitches.
pub fn underlay(width: Mm) -> &'static [&'static str] {
    if walks_once(width) {
        &[CENTER_WALK_UNDERLAY]
    } else if at_most(width, ZIGZAG_ABOVE) {
        &[CONTOUR_UNDERLAY]
    } else {
        &[CONTOUR_UNDERLAY, ZIGZAG_UNDERLAY]
    }
}

/// Whether an automatic satin column `width` wide, narrower than [`CONTOUR_FROM`] to the micrometre, has
/// only a centre walk under it, which it walks once (`REQ-AUTO-075`): it then sews from its end back to
/// its start, and ends where it started.
pub(crate) fn walks_once(width: Mm) -> bool {
    !at_most(CONTOUR_FROM, width)
}

/// The settings of an automatic satin column `width` wide whose shape's settings of the rules are `rules`:
/// `params`, the column's, with `satin_column` on, the underlay of its width, pull compensation of the
/// overlap and `end_at_nearest_point` off, and `start_at_nearest_point` off for one that walks its middle
/// once (`REQ-AUTO-086`). Started at the point nearest the needle, such a column first runs along its
/// middle under itself to its start, then walks it, and its top stitches come back to where it began: the
/// run, the walk, the lock and the column's last stitches piled up there. The thread pulls a
/// column in from its rails as it pulls an area in from its edges, by the overlap an area reaches under its
/// neighbours with, and a column whose stitches reach that far past its rails sews as wide as drawn: it meets
/// the shapes beside it, columns too, with no fabric between. The order starts the next element near the
/// column's end already, and a column cut where the next element comes nearest would join its pieces with
/// straight stitches that leave a column that bends, as the arm of a Y bends into its stem.
pub(super) fn satin_params(params: &ParamSet, width: Mm, rules: &AutoParams) -> ParamSet {
    let mut column = params.clone();
    column.set(SATIN_COLUMN, "true");
    column.set(PULL_COMPENSATION, picture_pull(width, rules).to_string().as_str());
    column.set(END_AT_NEAREST_POINT, "false");
    for key in underlay(width) {
        column.set(*key, "true");
    }
    // A narrow column walks its middle once, there and not back, unless its shape says how often.
    if walks_once(width) && column.get(CENTER_WALK_UNDERLAY_REPEATS).is_none() {
        column.set(CENTER_WALK_UNDERLAY_REPEATS, "1");
    }
    // It starts at its end, where it also ends, unless its shape says where (`REQ-AUTO-086`).
    if walks_once(width) && column.get(START_AT_NEAREST_POINT).is_none() {
        column.set(START_AT_NEAREST_POINT, "false");
    }
    // Its crowded needle points move in as it is made with `crowded` (`REQ-AUTO-173`). Otherwise none
    // does: its bend keeps the spacing on the inside, and the cap pulls points in by its insets where a spot
    // sews above the warning's limit, and with `knots` at tight turns below it (`REQ-AUTO-170`,
    // `REQ-AUTO-171`, `REQ-AUTO-195`). A shape that says how keeps it.
    let crowded = rules.auto_short_stitches == params::CROWDED;
    if column.get(SHORT_STITCH_DISTANCE).is_none() && column.get(SHORT_STITCH_INSET).is_none() {
        let distance = if crowded { CROWDED_CLOSER_THAN } else { 0.0 };
        column.set(SHORT_STITCH_DISTANCE, distance.to_string().as_str());
        column.set(SHORT_STITCH_INSET, CROWDED_INSETS);
    }
    if !crowded && column.get(BEND_OPEN).is_none() {
        column.set(BEND_OPEN, BEND_OPENED.to_string().as_str());
    }
    // Its pull compensation tapers into its points (`REQ-AUTO-183`), unless its shape says how. At 0 it sets
    // nothing, and the column sews as Ink/Stitch sews it, as the differential's files need.
    let taper = rules.auto_point_taper_mm.get();
    if taper > 0.0 && column.get(POINT_TAPER).is_none() {
        column.set(POINT_TAPER, taper.to_string().as_str());
    }
    column
}

/// `params`, an automatic satin column's `width` wide, with `even_zigzag` on when it is narrower than the rules'
/// `auto_even_zigzag_below_mm` to the micrometre and is `closed`, a ring, or the rules'
/// `auto_even_zigzag_open` is on, unless its shape's settings `shape` set it (`REQ-AUTO-219`). Another column
/// sets nothing, and sews as Ink/Stitch sews it, as the differential's files need.
pub(super) fn even_zigzag(params: &mut ParamSet, shape: &ParamSet, width: Mm, rules: &AutoParams, closed: bool) {
    if shape.get(EVEN_ZIGZAG).is_none() && (closed || rules.auto_even_zigzag_open) && !at_most(rules.auto_even_zigzag_below_mm, width) {
        params.set(EVEN_ZIGZAG, "true");
    }
}

/// `params`, an automatic satin column's `width` wide whose shape's settings are `shape` and settings of the
/// rules `rules`, with what keeps its edges: no pull compensation on the side of a rail along a hole kept
/// open (`open`, `REQ-AUTO-084`), so that its stitches end on the hole's edge, and, when its rails pair
/// evenly (`even`) or it has such a side, a first inset of its crowded needle points held so that a point
/// moves in no farther than [`EDGE_REACH`] past the column's edge as drawn (`REQ-AUTO-085`), unless its
/// shape sets how its points move in. The other insets stay.
fn edges(params: &mut ParamSet, shape: &ParamSet, width: Mm, reach: [f64; 2], even: bool, open: [bool; 2]) {
    let pull = [0, 1].map(|side| if open.get(side).copied().unwrap_or(false) { 0.0 } else { reach.get(side).copied().unwrap_or(0.0) });
    if open.contains(&true) {
        params.set(PULL_COMPENSATION, format!("{} {}", pull[0], pull[1]).as_str());
    }
    if !(even || open.contains(&true)) || shape.get(SHORT_STITCH_DISTANCE).is_some() || shape.get(SHORT_STITCH_INSET).is_some() {
        return;
    }
    // A stitch is the column's width and its pull compensation on both sides wide, and an inset is a share of
    // that: the first is held to the smaller compensation and the reach.
    let across = width.get() + pull[0] + pull[1];
    let held = (1000.0 * (pull[0].min(pull[1]) + EDGE_REACH) / across).round() / 10.0;
    let insets: Vec<String> = CROWDED_INSETS
        .split_whitespace()
        .filter_map(|inset| inset.parse::<f64>().ok())
        .enumerate()
        .map(|(k, inset)| if k == 0 { inset.min(held) } else { inset }.to_string())
        .collect();
    params.set(SHORT_STITCH_INSET, insets.join(" ").as_str());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto::{EVEN_BELOW, EVEN_OPEN};

    /// The even zigzag setting of a column `width` wide, a ring when `closed`, of a shape with the settings
    /// `shape`: a picture's, or with `glyph` a glyph's whose column is bare when `bare`.
    fn even(shape: &[(&str, &str)], width: f64, closed: bool, glyph: Option<bool>) -> Option<String> {
        let shape: ParamSet = shape.iter().copied().collect();
        let rules = crate::auto::rules(&shape).unwrap();
        let glyph = glyph.map(|bare| Column { pull: [0.1, 0.1], spacing: None, bare });
        let made = column(&shape, Mm::new(width).unwrap(), &rules, (false, [false; 2]), glyph.as_ref(), closed);
        made.get(EVEN_ZIGZAG).map(str::to_string)
    }

    #[test]
    fn req_auto_219_a_ring_narrower_than_the_bound_sews_an_even_zigzag() {
        let bound = [(EVEN_BELOW, "2")];
        assert_eq!(even(&bound, 1.999, true, None).as_deref(), Some("true"));
        assert_eq!(even(&bound, 2.0, true, None), None, "the bound itself, to the micrometre");
        assert_eq!(even(&bound, 1.9995, true, None), None, "2.000 mm to the micrometre");
        assert_eq!(even(&bound, 3.0, true, None), None);
    }

    #[test]
    fn req_auto_219_an_open_column_sews_it_only_when_the_rules_ask() {
        assert_eq!(even(&[(EVEN_BELOW, "2")], 1.0, false, None), None);
        assert_eq!(even(&[(EVEN_BELOW, "2")], 1.0, false, Some(false)), None);
        let asked = [(EVEN_BELOW, "2"), (EVEN_OPEN, "true")];
        assert_eq!(even(&asked, 1.0, false, None).as_deref(), Some("true"));
        assert_eq!(even(&asked, 2.0, false, None), None, "not at the bound");
    }

    #[test]
    fn req_auto_219_a_glyph_s_ring_goes_by_its_own_width_bare_or_not() {
        let bound = [(EVEN_BELOW, "2")];
        // A bare glyph's column is made with a contour's width, 2 mm, and still goes by its own.
        assert_eq!(even(&bound, 1.0, true, Some(true)).as_deref(), Some("true"));
        assert_eq!(even(&bound, 1.8, true, Some(false)).as_deref(), Some("true"));
        assert_eq!(even(&bound, 2.4, true, Some(false)), None);
    }

    #[test]
    fn req_auto_219_at_0_no_column_and_a_shape_that_sets_it_keeps_its_own() {
        assert_eq!(even(&[(EVEN_BELOW, "0"), (EVEN_OPEN, "true")], 0.5, true, None), None);
        assert_eq!(even(&[(EVEN_ZIGZAG, "false")], 0.5, true, None).as_deref(), Some("false"));
        assert_eq!(even(&[(EVEN_ZIGZAG, "false")], 0.5, true, Some(true)).as_deref(), Some("false"));
        assert_eq!(even(&[(EVEN_ZIGZAG, "true"), (EVEN_BELOW, "0")], 3.0, false, None).as_deref(), Some("true"));
    }

    #[test]
    fn req_auto_219_by_default_no_column_sews_an_even_zigzag() {
        assert_eq!(even(&[], 1.0, true, None), None);
        assert_eq!(even(&[], 1.0, false, None), None);
        assert_eq!(even(&[(EVEN_OPEN, "true")], 1.0, false, None), None);
    }
}
