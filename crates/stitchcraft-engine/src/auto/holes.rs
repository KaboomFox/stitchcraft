//! Whether a hole of an area is kept open (`REQ-AUTO-084`): a hole that a shape drawn later meets is
//! filled over, so that the later shape doesn't sew on bare fabric. Kept apart from `auto`'s module, which
//! holds the rules' entry points.

use stitchcraft_core::{Exhausted, Meter, Point, Rect};

use crate::design::{Element, Shape};

/// Whether a hole of an area may be kept open ([`OPEN_HOLE`]), given the box round it and `meter` to charge.
pub(crate) type Open<'o> = dyn Fn(Rect, &mut Meter) -> Result<bool, Exhausted> + 'o;

/// Whether none of `elements` meets `hole`, the box round a hole, with `meter`'s work: the box round an
/// element's path's points, and half a stroke's width round them, doesn't meet it. A unit of work for each
/// point.
pub(crate) fn clear(elements: &[Element], hole: Rect, meter: &mut Meter) -> Result<bool, Exhausted> {
    for element in elements {
        let path = element.shape.path();
        meter.charge(u64::try_from(path.points().count()).unwrap_or(u64::MAX))?;
        let half = match &element.shape {
            Shape::Stroke { width, .. } => width.get() / 2.0,
            Shape::Fill { .. } => 0.0,
        };
        let grown = |p: Point, by: f64| Point::new(p.x() + by, p.y() + by).ok();
        let painted = Rect::around(path.points()).and_then(|bounds| Rect::around([grown(bounds.min(), -half)?, grown(bounds.max(), half)?]));
        if painted.is_some_and(|painted| meets(painted, hole)) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether the boxes `a` and `b` meet, touching included.
pub(crate) fn meets(a: Rect, b: Rect) -> bool {
    a.min().x() <= b.max().x() && b.min().x() <= a.max().x() && a.min().y() <= b.max().y() && b.min().y() <= a.max().y()
}
