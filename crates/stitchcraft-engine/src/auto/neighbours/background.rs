//! The picture's background (`REQ-AUTO-009`), left out with `SC-W0906`.
//!
//! A traced picture's background is often its paper, and sewing that doubles the stitches
//! and stiffens the whole design. An image trace's background lies under every other shape and covers the
//! whole picture. So the lowest shape of a design is taken for the background when it is an automatic
//! area, a shape on another path than its own is drawn on it, and its outlines cover the box around the
//! design to within [`BACKGROUND_MARGIN`] of each side, its holes and notches aside ([`covers`]):
//!
//! - **The colour of paper.** White, cream or light grey ([`Lab::is_paper`]). A ground in any other colour is part of the
//!   picture and sews, unless the design asks for it to be left out (`super::paper`).
//! - **Drawn on it.** A shape on the area's own path is the same object's: the readers make a fill and its
//!   stroke 2 elements on one path. A design of one shape with a stroke is the picture, and sews it.
//! - **Holes.** An abutting trace cuts a hole in the background for each shape drawn on it, and they are set
//!   aside.
//! - **Notches.** Where a shape touches the picture's edge, as the shapes of a tightly cropped picture do,
//!   the trace cuts a notch instead. A part of the box the outlines leave is a notch when it runs along them
//!   at least as far as along the box's sides, and the areas drawn on the lowest shape fill it, to within
//!   the distance shapes still meet across ([`TOUCHING`]). A part that runs further along the sides is no
//!   notch. A disc or a rounded square that reaches the sides leaves such parts in its corners, and is the
//!   picture, though the shapes in its corners fill the rest. The lengths are measured inside the margin, on
//!   the box less [`BACKGROUND_MARGIN`] on each side.
//!
//! The box is the one around what every shape covers ([`box_of`]), the background's own included, so that a lowest shape that
//! covers less of the design, a disc in the corner of a square say, is a part of the picture and is sewn. A background with settings is sewn as they say,
//! and so is one whose `auto_ignore_background` is off (`REQ-AUTO-020`).
//!
//! What shows of the background inside the picture, once the layers are flattened (`layers`), is sewn: its
//! parts that come no nearer than [`BACKGROUND_MARGIN`] to the box's sides. A trace that stacks its colours
//! draws the background whole under the picture, a white disc on a badge included, which a trace whose
//! colours abut draws as a shape of its own ([`left_out`]).
//!
//! The background is found before anything is digitized, with the budget's work to itself. One whose
//! region its fill can't build within that work, or at all, is sewn, and its fill says why. One whose
//! outlines and notches need more work than that to compare with the box, or that the region code fails to
//! join, is sewn too, and `SC-W0906` or `SC-E0009` says so. An area drawn on it whose region can't be built
//! fills no notch, and its own fill says why.

use stitchcraft_core::{Budget, Code, Diagnostic, Exhausted, Fix, Meter, Point, Rect};
use stitchcraft_plan::palette::color::Lab;

use super::{Failed, NO_AREA, TOUCHING, envelope, joined, near, no_area, parts_of};
use crate::auto::AutoParams;
use crate::design::{Design, Element, FillRule, Path, Shape};
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops;
use crate::normalize::region::{Polygon, SAME};
use crate::normalize::stroke::{SHAPE_TOLERANCE, flatten};

/// How far inside each side of the box around the design a background's outlines may end, in millimetres:
/// what tracing leaves between the picture's edge and the background's.
pub(super) const BACKGROUND_MARGIN: f64 = 0.5;

/// Whether the lowest shape is the picture's background.
pub(in crate::auto) enum Background {
    /// It is, and is left out but for what shows of it inside the picture ([`left_out`]).
    Found,
    /// Finding out needed more work than the budget allows, or the region code failed to join a region (a
    /// bug), as `SC-W0906` or `SC-E0009` says: it is sewn.
    Unknown(Diagnostic),
}

/// The picture's background in `design`, whose lowest shape's settings of the rules are `rules`, none for a
/// shape with settings; `None` when the lowest shape is not the background, or sews it.
pub(in crate::auto) fn background(design: &Design, rules: Option<&AutoParams>, budget: &Budget) -> Option<Background> {
    let [lowest, drawn @ ..] = design.elements() else { return None };
    let Shape::Fill { path, rule, .. } = &lowest.shape else { return None };
    if !rules.is_some_and(AutoParams::leaves_ground) || !Lab::from_rgb(lowest.thread.color).is_paper() {
        return None;
    }
    let mut meter = budget.meter();
    // A design whose shapes have no points has no box, and nothing covers it.
    let covered = box_of(design, &mut meter)
        .map_err(Failed::from)
        .and_then(|bounds| bounds.map_or(Ok(false), |bounds| covers(path, *rule, drawn, bounds, &mut meter)));
    match covered {
        Ok(true) => Some(Background::Found),
        Ok(false) => None,
        Err(failed) => {
            let finding = "whether this area is the picture's background";
            Some(Background::Unknown(failed.said(Code::AutoBackground, finding, "it is sewn", budget.max_work, lowest.id.clone())))
        }
    }
}

/// `SC-W0906` for `lowest`, the picture's background, left out but for its `kept` parts that show inside the
/// picture, which are sewn.
pub(in crate::auto) fn left_out(lowest: &Element, kept: usize) -> Diagnostic {
    let left = "This area covers the whole design under the other shapes, so it is left out as the picture's background";
    let message = match kept {
        0 => format!("{left}."),
        1 => format!("{left}, but for the part of it that shows inside the picture, which is sewn."),
        n => format!("{left}, but for the {n} parts of it that show inside the picture, which are sewn."),
    };
    let fix = Fix::Hint("To sew it, give it settings: in VectorCraft, apply StitchCraft's Fill, Stroke or Satin effect to it.".to_string());
    Diagnostic::new(Code::AutoBackground, message).with_element(lowest.id.clone()).with_fix(fix)
}

/// Whether the area `path` bounds under `rule`, under the elements `drawn`, is the background of a design
/// whose box is `bounds`, with `meter`'s work ([the module](self)): a shape of `drawn` lies on another path,
/// and the area's outlines cover the box to within [`BACKGROUND_MARGIN`] of each side, its holes and notches
/// aside. A box that the margins leave empty, of a design less than twice the margin across, holds no
/// picture, and nothing covers it; neither does an area whose region can't be built, which its fill says.
pub(super) fn covers(path: &Path, rule: FillRule, drawn: &[Element], bounds: Rect, meter: &mut Meter) -> Result<bool, Failed> {
    if !others(path, drawn, meter)? {
        return Ok(false);
    }
    let Some(inner) = inside(bounds, BACKGROUND_MARGIN) else { return Ok(false) };
    let Ok(Ok(parts)) = parts_of(path, rule, meter) else { return Ok(false) };
    let outlines: Vec<Polygon> = parts.into_iter().map(|part| Polygon { outline: part.outline, holes: Vec::new() }).collect();
    // An outline inside another's hole lies inside that outline: joined, they are one region.
    let outlines = joined(ops::union([outlines.as_slice()], meter))?;
    let left = joined(ops::difference(std::slice::from_ref(&inner), &outlines, meter))?;
    if no_area(ops::area_of(&left)) {
        return Ok(true);
    }
    // What the outlines leave are notches, each running along them at least as far as along the box's sides.
    let sides = Envelope::of(&inner.outline);
    for part in &left {
        if no_area(part.area()) {
            continue;
        }
        let (along_sides, along_outlines) = lengths(part, &sides, meter)?;
        if along_outlines < along_sides {
            return Ok(false);
        }
    }
    filled(left, drawn, NO_AREA, meter)
}

/// Whether a shape of `drawn` lies on another path than `path`, with `meter`'s work: a unit for each subpath
/// and segment of `path` for each shape compared with it. A shape on `path`, the area's own stroke say, is
/// part of the same object, and no shape drawn on it.
pub(super) fn others(path: &Path, drawn: &[Element], meter: &mut Meter) -> Result<bool, Exhausted> {
    let size: usize = path.subpaths.iter().map(|subpath| 1 + subpath.segments.len()).sum();
    for element in drawn {
        meter.charge(size as u64)?;
        if element.shape.path() != path {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The box around what the shapes of `design` cover, with `meter`'s work: along their curves, whose handles may lie outside.
pub(super) fn box_of(design: &Design, meter: &mut Meter) -> Result<Option<Rect>, Exhausted> {
    // The points that the curves run through. Where no handle lies outside their box, no curve does.
    let through = design.elements().iter().flat_map(|element| &element.shape.path().subpaths);
    let through = Rect::around(through.flat_map(|subpath| [subpath.start].into_iter().chain(subpath.segments.iter().map(|segment| segment.end()))));
    if through == design.bounds() {
        return Ok(through);
    }
    let mut bounds: Option<Rect> = None;
    for element in design.elements() {
        let flat = flatten(element.shape.path(), SHAPE_TOLERANCE, meter)?;
        for point in flat.pieces.iter().flat_map(|piece| piece.points.iter().copied()) {
            bounds = Rect::around(bounds.map_or([point; 2], |bounds| [bounds.min(), bounds.max()]).into_iter().chain([point]));
        }
    }
    Ok(bounds)
}

/// The box `bounds` less `by` on each side, wound clockwise in y-up axes as a part is; `None` when that
/// leaves nothing.
pub(super) fn inside(bounds: Rect, by: f64) -> Option<Polygon> {
    let (low, high) = (bounds.min(), bounds.max());
    let (x0, y0, x1, y1) = (low.x() + by, low.y() + by, high.x() - by, high.y() - by);
    if x0 >= x1 || y0 >= y1 {
        return None;
    }
    let corners = [(x0, y0), (x0, y1), (x1, y1), (x1, y0), (x0, y0)].map(|(x, y)| Point::new(x, y));
    let outline = corners.into_iter().collect::<Result<Vec<Point>, _>>().ok()?;
    Some(Polygon { outline, holes: Vec::new() })
}

/// How far `part`, a part of the box whose sides are `sides` that a lowest shape's outlines leave, runs along
/// the sides, and how far along the outlines, in millimetres, with `meter`'s work: a unit for each of its
/// edges. An edge on a side, both its ends on it, runs along the side; any other along the outlines.
pub(super) fn lengths(part: &Polygon, sides: &Envelope, meter: &mut Meter) -> Result<(f64, f64), Exhausted> {
    let on = |u: f64, v: f64, side: f64| (u - side).abs() <= SAME && (v - side).abs() <= SAME;
    let on_side = |a: Point, b: Point| {
        on(a.x(), b.x(), sides.min_x) || on(a.x(), b.x(), sides.max_x) || on(a.y(), b.y(), sides.min_y) || on(a.y(), b.y(), sides.max_y)
    };
    let (mut along_sides, mut along_outlines) = (0.0, 0.0);
    for ring in part.rings() {
        for edge in ring.windows(2) {
            meter.charge(1)?;
            let [a, b] = edge else { continue };
            let length = stitchcraft_core::math::hypot(b.x() - a.x(), b.y() - a.y());
            if on_side(*a, *b) { along_sides += length } else { along_outlines += length }
        }
    }
    Ok((along_sides, along_outlines))
}

/// Those of `parts` larger than `gap` square millimetres.
fn larger(mut parts: Vec<Polygon>, gap: f64) -> Vec<Polygon> {
    parts.retain(|part| part.area() > gap);
    parts
}

/// Whether the areas of `drawn` fill the parts `left`, but for pieces no larger than `gap` square millimetres, with `meter`'s
/// work: a unit for each element, one for each point of those whose bounds are looked at, and the work of building and growing the regions of those
/// near the parts. Each is grown by [`TOUCHING`], so that a gap rounding left between edges drawn as one is
/// bridged, as the steps after this one grow the shapes they meet. One whose region can't be built fills
/// nothing.
pub(super) fn filled(mut left: Vec<Polygon>, drawn: &[Element], gap: f64, meter: &mut Meter) -> Result<bool, Failed> {
    left = larger(left, gap);
    let Some(around) = envelope(&left) else { return Ok(true) };
    for element in drawn {
        meter.charge(1)?;
        let Shape::Fill { path, rule, .. } = &element.shape else { continue };
        let points: Vec<Point> = path.points().collect();
        meter.charge(points.len() as u64)?;
        // A path of no points bounds nothing, and builds no region that could fill a part.
        if !near(&around, TOUCHING, &Envelope::of(&points)) {
            continue;
        }
        let Ok(area) = parts_of(path, *rule, meter)? else { continue };
        let grown = joined(ops::buffered(&area, TOUCHING, meter))?;
        left = larger(joined(ops::difference(&left, &grown, meter))?, gap);
        if left.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::normalize::fixture::part;

    /// A picture's own paper touches each gap in it and is grown over its rim, so no picture leaves a piece of exactly this size.
    #[test]
    fn req_auto_264_a_piece_as_large_as_the_gap_counts_as_filled_and_a_larger_one_does_not() {
        let filled = |side: f64| {
            let piece = part(&[(0.0, 0.0), (side, 0.0), (side, 1.0), (0.0, 1.0)], &[]);
            super::filled(vec![piece], &[], 1.0, &mut Budget::DEFAULT.meter()).ok()
        };
        assert_eq!([1.0, 1.125].map(filled), [Some(true), Some(false)]);
    }
}
