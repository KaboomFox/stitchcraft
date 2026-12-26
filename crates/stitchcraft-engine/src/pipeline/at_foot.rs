//! A piece of a letter sewn from and to the places at which its letter is joined to the ones beside it (`REQ-FONT-071`,
//! `crate::auto::feet`).
//!
//! **Why.** A letter keeps, of the ways its rows may be sewn, none that sews thick (`super::rows_way`). So it may end far
//! from the place it was told, and the next letter, started at the foot, would then be joined by a long thread down the
//! letter itself. A letter that misses its place is sewn again as without one, and the join is dropped before the next
//! letter starts.

use stitchcraft_core::{Budget, Diagnostic, ElementId, Point};
use stitchcraft_plan::MachineProfile;

use super::rows_way::{self, Planned, Sides};
use crate::auto::feet::{Ways, reaches};
use crate::auto::glyphs::last;
use crate::auto::letter_marks::filled;
use crate::design::{DesignSettings, Element, Frame};
use crate::generate::{Generation, approach};
use crate::generators::{Approach, Neighbours};
use crate::normalize::region::Polygon;

/// The parts of the area that `element` fills; none for one that isn't filled.
pub(super) fn area(element: &Element, settings: &DesignSettings, budget: &Budget) -> Vec<Polygon> {
    if let Some(Approach::Area(parts)) = approach(element, settings, budget) { parts } else { Vec::new() }
}

/// Drops from `feet` the join out of `element`, a letter of a picture, when `needle`, where it ended, can't be led over the letter
/// to the place it was told to end at.
pub(super) fn ended(element: &Element, needle: Option<Point>, budget: &Budget, feet: &mut Ways) {
    let [_, Some(place)] = feet.told(&element.id) else { return };
    let area = filled(element, budget);
    if !needle.is_some_and(|at| reaches(&area, at, place, &mut budget.meter())) {
        feet.missed(&element.id);
    }
}

/// What `element`, a piece of the letter in `frame` sewn as rows, keeps of its ways, as [`rows_way::chosen`] chooses it between
/// `sides` with the thickness `cap`, the stitches `left` and what was `planned` before, but started and ended by the places
/// that `feet` tells the design's element `id`. A place that it doesn't start or end by is dropped from `feet`.
pub(super) fn chosen(
    (element, id, frame): (&Element, &ElementId, &Frame),
    of: (&DesignSettings, &MachineProfile, &Budget),
    left: u32,
    (sides, cap): (&Sides, f64),
    planned: &mut Planned,
    feet: &mut Ways,
) -> Result<Generation, Vec<Diagnostic>> {
    let [start, end] = feet.told(id).map(|at| at.map(|at| frame.local(at)));
    if start.is_none() && end.is_none() {
        return rows_way::chosen(element, of, left, (sides, cap), planned);
    }
    let told = |end: Option<Point>| Sides {
        alone: sides.alone.clone(),
        beside: Neighbours { needle: start.or(sides.beside.needle), next: end.map(Approach::Point).or_else(|| sides.beside.next.clone()) },
    };
    let (settings, _, budget) = of;
    let area = area(element, settings, budget);
    let meets = |stitched: Option<Point>, place: Point| stitched.is_some_and(|at| reaches(&area, at, place, &mut budget.meter()));
    let mut generation = rows_way::chosen(element, of, left, (&told(end), cap), planned)?;
    if let Some(place) = end
        && !meets(last(generation.generated.as_ref()), place)
    {
        feet.missed(id);
        generation = rows_way::chosen(element, of, left, (&told(None), cap), planned)?;
    }
    let first = generation.generated.as_ref().and_then(|sewn| sewn.groups.iter().flatten().next().copied());
    if let Some(place) = start
        && !meets(first, place)
    {
        feet.unmet(id);
    }
    Ok(generation)
}

#[cfg(test)]
mod tests;
