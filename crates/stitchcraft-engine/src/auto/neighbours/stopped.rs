//! What is known of a design that planning stopped at the order of (`REQ-CLI-035`).
//!
//! A photo ordered in more thread changes than it may take isn't sewn as it is. What holds a thread back for another turn
//! is which area lies under which, and only the order knows it. So the order is given back with its areas, for the caller
//! to give a few of them another thread (`REQ-CLI-036`).

use std::collections::BTreeMap;

use stitchcraft_core::ElementId;
use stitchcraft_plan::Rgb;

use super::Shapes;
use crate::design::Element;
use crate::generate::colours;
use crate::normalize::region::Polygon;
use crate::normalize::region::ops::area_of;

/// The order of a design that takes more thread changes than it may ([`crate::plan_within`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Stopped {
    /// The thread of each turn, in the order they sew.
    pub turns: Vec<Rgb>,
    /// Its areas, in the order they sew.
    pub areas: Vec<StoppedArea>,
}

impl Stopped {
    /// How many thread changes it takes.
    pub fn changes(&self) -> usize {
        self.turns.len().saturating_sub(1)
    }
}

/// An area of a [`Stopped`] design.
#[derive(Clone, Debug, PartialEq)]
pub struct StoppedArea {
    /// The element that sews it.
    pub element: ElementId,
    /// Its thread.
    pub thread: Rgb,
    /// What it paints, in millimetres where the design is drawn.
    pub parts: Vec<Polygon>,
    /// How much that is, in square millimetres.
    pub mm2: f64,
    /// The areas that lie under it, by their places in the order: each sews before it.
    pub over: Vec<usize>,
}

/// The thread of each turn of `elements`, sewn one after the other.
pub(super) fn turns<'e>(elements: impl Iterator<Item = &'e Element>) -> Vec<Rgb> {
    let mut turns: Vec<_> = elements.flat_map(colours).collect();
    turns.dedup();
    turns
}

/// The areas of `shapes` that are sewn, each over the areas that `overlaps` pairs it with, the lower first.
pub(super) fn areas(shapes: &Shapes, overlaps: &[(usize, usize)]) -> Vec<StoppedArea> {
    let sewn: Vec<usize> = (0..shapes.elements.len()).filter(|&index| shapes.region(index).is_some()).collect();
    let places: BTreeMap<usize, usize> = sewn.iter().enumerate().map(|(place, &index)| (index, place)).collect();
    let over = |index: usize| overlaps.iter().filter(|(_, upper)| *upper == index).filter_map(|(lower, _)| places.get(lower).copied()).collect();
    let area = |&index: &usize| {
        let (element, parts) = (shapes.elements.get(index)?, shapes.region(index)?.to_vec());
        Some(StoppedArea { element: element.id.clone(), thread: element.thread.color, mm2: area_of(&parts), parts, over: over(index) })
    };
    sewn.iter().filter_map(area).collect()
}
