//! The angle of each area's rows (`REQ-AUTO-280`, `REQ-AUTO-281`).
//!
//! Design: `docs/src/design/image-to-embroidery.md` › Areas that touch sew at angles apart. With one angle for a whole
//! design 2 areas of like colour run into each other, and every fill pulls the cloth the same way. So the rows of an area
//! are turned 30° or more from those of the areas it touches ([`APART`]). Of the angles left it takes the one that breaks
//! its rows least: a break is a gap between 2 pieces of one row, and sewing such an area takes travel or a jump.
//!
//! 4 things keep the rest of a design as it was:
//!
//! - One base layer lies under all the fills ([`super::neighbours`]). Rows along it would sink between its own, so every
//!   angle is 30° or more from its rows too, and the base layer isn't turned.
//! - Areas of one colour that lie on the same area, or on bare cloth, share an angle: the letters of a word turned each its
//!   own way look like a mistake.
//! - A part whose strokes are 3 mm wide or less on average ([`WIDEST`]) keeps its rows. Small letters have rules of their
//!   own for them ([`super::openings`]), and thin lines sewn on the slant get rough edges.
//! - An area with an `auto_fill_angle` of its own, or with `auto_turn_fills` off, keeps its rows. Those beside it are
//!   turned from it.
//!
//! And where the broad parts make up less than 2 fifths of the design ([`BROAD`]) none is turned: a few turned patches among
//! many level scraps, as in most photos, look like a mistake, and sew thicker.
//!
//! What touches what is read off a grid ([`CELL`]) painted with the areas in the order they are drawn, so that an area
//! whole under its details counts only where it shows.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use stitchcraft_core::{Budget, Code, Diagnostic, Exhausted, Meter, Point};
use stitchcraft_plan::Rgb;

use super::neighbours::{Flattened, across};
use super::openings::{WIDEST, mean_width};
use super::{AutoParams, Digitized, glyph, parts_of};
use crate::design::{Element, Shape};
use crate::generators::tatami::ANGLE;
use crate::generators::tatami::rows::{Grid, axes, rows};
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;

/// The least angle between the rows of 2 areas that touch, and between any area's and the base layer's, in degrees.
pub const APART: f64 = 30.0;

/// The least share of the area of a design's fills that its broad parts make up where any is turned. 5 of 99 drawings of M13.149
/// that the rule would change lie below it, at 0.30 at the most, with 1 or 2 broad areas each. So do the 4 traced dogs, at 0.32
/// at the most. The next drawing lies at 0.43.
const BROAD: f64 = 0.4;

/// The angles an area may take, in degrees. Of those that break its rows equally often it takes the first.
const ANGLES: [f64; 12] = [0.0, 45.0, 135.0, 30.0, 150.0, 60.0, 120.0, 15.0, 165.0, 90.0, 75.0, 105.0];

/// A side of a cell of the grid, in millimetres: under half the narrowest part that is turned.
const CELL: f64 = 0.25;

/// How far apart the rows lie whose breaks are counted, in millimetres: every other row of a fill, about.
const ROW: f64 = 0.5;

/// 2 areas touch where this many pairs of their cells lie side by side, or 1 cell apart: a millimetre of an edge.
const TOUCH: usize = 8;

/// The work of a cell of the grid, painted and looked at beside its neighbours. It bounds the grid's memory too.
const CELL_WORK: u64 = 16;

/// An area to give an angle: its broad parts and its colour, the angle it keeps if it does, and how many cells it shows.
struct Area {
    parts: Vec<Polygon>,
    colour: Rgb,
    kept: Option<f64>,
    cells: usize,
}

/// The angle of the rows of each area of `layers` that is turned, by its place in the design, as `rules`, the settings of
/// each shape, allow it; and what is said when finding them needs more work than `budget`: no area is turned then.
pub(super) fn chosen(layers: &Flattened<'_>, rules: &[Option<AutoParams>], budget: &Budget) -> (BTreeMap<usize, f64>, Option<Diagnostic>) {
    // The base layer lies across the rows of the lowest shape's own angle.
    let Some(lowest) = rules.iter().flatten().next() else { return (BTreeMap::new(), None) };
    if !rules.iter().flatten().any(turns) {
        return (BTreeMap::new(), None);
    }
    match found(layers, rules, across(lowest.auto_fill_angle), &mut budget.meter()) {
        Ok(found) => (found, None),
        Err(_) => (BTreeMap::new(), Some(unfound(budget))),
    }
}

/// Whether a shape with the settings `rules` lets its rows be turned.
fn turns(rules: &AutoParams) -> bool {
    rules.auto_turn_fills && rules.auto_fill_angle == 0.0
}

/// What is said when finding the angles needs more work than `budget`.
fn unfound(budget: &Budget) -> Diagnostic {
    let work = budget.max_work;
    let message =
        format!("Finding an angle for each fill needed more than the work budget of {work} units, so every fill sews at the angle its shape sets.");
    Diagnostic::new(Code::AutoAngles, message)
}

/// [`chosen`], with rows of the base layer at `base` degrees and `meter`'s work.
fn found(layers: &Flattened<'_>, rules: &[Option<AutoParams>], base: f64, meter: &mut Meter) -> Result<BTreeMap<usize, f64>, Exhausted> {
    let mut areas: BTreeMap<usize, Area> = BTreeMap::new();
    let mut all = 0.0;
    for (index, element) in &layers.elements {
        let (Some(rules), Shape::Fill { path, rule, .. }) = (rules.get(*index).and_then(Option::as_ref), &element.shape) else { continue };
        // The glyphs of a font file sew at one angle, whatever they lie on.
        if glyph(element) {
            continue;
        }
        // An area that can't be read is said where it is digitized.
        let Ok(parts) = parts_of(path, *rule, meter)? else { continue };
        all += parts.iter().map(Polygon::area).sum::<f64>();
        let parts = parts.into_iter().filter(broad);
        let kept = (!turns(rules)).then_some(rules.auto_fill_angle);
        areas.entry(*index).or_insert_with(|| Area { parts: Vec::new(), colour: element.thread.color, kept, cells: 0 }).parts.extend(parts);
    }
    areas.retain(|_, area| !area.parts.is_empty());
    if few(areas.values().flat_map(|area| &area.parts).map(Polygon::area).sum(), all) {
        return Ok(BTreeMap::new());
    }
    let beside = touching(&mut areas, meter)?;
    let mut angles: BTreeMap<usize, f64> = areas.iter().filter_map(|(&index, area)| area.kept.map(|angle| (index, angle))).collect();
    for group in groups(&areas, &beside) {
        let near: Vec<f64> = group.iter().filter_map(|index| beside.get(index)).flatten().filter_map(|other| angles.get(other)).copied().collect();
        // How far an angle lies from the nearest of theirs. Where none is far enough from all, the farthest will do.
        let clear = |angle: f64| near.iter().map(|&other| between(angle, other)).fold(APART, f64::min);
        let crossing = || ANGLES.into_iter().filter(|&angle| between(angle, base) >= APART);
        let farthest = crossing().map(clear).fold(0.0, f64::max);
        let mut best: Option<(f64, f64)> = None;
        for angle in crossing().filter(|&angle| clear(angle) >= farthest) {
            let mut breaks = 0.0;
            for part in group.iter().filter_map(|index| areas.get(index)).flat_map(|area| &area.parts) {
                breaks += broken(part, angle, meter)?;
            }
            if best.is_none_or(|(fewest, _)| breaks < fewest) {
                best = Some((breaks, angle));
            }
            // No later angle breaks fewer rows than none.
            if breaks == 0.0 {
                break;
            }
        }
        if let Some((_, angle)) = best {
            angles.extend(group.into_iter().map(|index| (index, angle)));
        }
    }
    angles.retain(|index, _| areas.get(index).is_some_and(|area| area.kept.is_none()));
    Ok(angles)
}

/// The areas of `areas` that don't keep an angle, in the groups that share one, the largest first. Areas of one colour
/// share an angle when the largest of the areas beside them, as `beside` names them, is the same and larger than they are,
/// or when none is larger.
fn groups(areas: &BTreeMap<usize, Area>, beside: &BTreeMap<usize, Vec<usize>>) -> Vec<Vec<usize>> {
    let cells = |index: usize| areas.get(&index).map_or(0, |area| area.cells);
    let mut found: BTreeMap<(Option<usize>, [u8; 3]), Vec<usize>> = BTreeMap::new();
    for (&index, area) in areas.iter().filter(|(_, area)| area.kept.is_none()) {
        let larger = beside.get(&index).into_iter().flatten().copied().filter(|&other| cells(other) > area.cells);
        let ground = larger.max_by_key(|&other| (cells(other), other));
        found.entry((ground, [area.colour.r, area.colour.g, area.colour.b])).or_default().push(index);
    }
    let mut found: Vec<Vec<usize>> = found.into_values().collect();
    // The sort is stable, and the areas of a group are in the order they are drawn.
    found.sort_by_key(|group| (Reverse(group.iter().map(|&index| cells(index)).sum::<usize>()), group.first().copied()));
    found
}

/// The areas that each of `areas` touches, by its place, and in `areas` how many cells of the grid each shows.
fn touching(areas: &mut BTreeMap<usize, Area>, meter: &mut Meter) -> Result<BTreeMap<usize, Vec<usize>>, Exhausted> {
    let points: Vec<_> = areas.values().flat_map(|area| &area.parts).flat_map(|part| part.outline.iter().copied()).collect();
    if points.is_empty() {
        return Ok(BTreeMap::new());
    }
    let bounds = Envelope::of(&points);
    // Rows lie a whole number of cells from the design's origin, and so do the cells' edges.
    let (left, top) = ((bounds.min_x / CELL).floor(), (bounds.min_y / CELL).floor());
    let column = |x: f64| whole(x / CELL - left);
    let line = |y: f64| whole((y / CELL).round() - top);
    let (wide, high) = (column(bounds.max_x).max(1), line(bounds.max_y) + 1);
    let count = wide.saturating_mul(high);
    meter.charge(u64::try_from(count).unwrap_or(u64::MAX).saturating_mul(CELL_WORK))?;
    // The area that shows in each cell.
    let mut grid: Vec<Option<usize>> = vec![None; count];
    let level = Grid { angle: 0.0, spacing: CELL, end_spacing: None };
    for (&index, area) in areas.iter() {
        for part in &area.parts {
            for row in rows(part, &level, meter)? {
                let Some(cells) = grid.chunks_mut(wide).nth(line(row.across)) else { continue };
                for segment in &row.segments {
                    let (from, to) = (column(segment.start.x()), column(segment.end.x()));
                    cells.iter_mut().take(to).skip(from).for_each(|shown| *shown = Some(index));
                }
            }
        }
    }
    let lines: Vec<&[Option<usize>]> = grid.chunks(wide).collect();
    let mut sides: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for (y, line) in lines.iter().enumerate() {
        for run in line.chunk_by(|a, b| a == b) {
            if let Some(area) = run.first().copied().flatten().and_then(|here| areas.get_mut(&here)) {
                area.cells += run.len();
            }
        }
        // 2 cells over too: a hairline between 2 areas doesn't part them.
        for over in [1, 2] {
            let below = lines.get(y + over).into_iter().flat_map(|below| line.iter().zip(*below));
            for (here, there) in line.iter().zip(line.iter().skip(over)).chain(below).filter(|(here, there)| here != there) {
                if let (Some(here), Some(there)) = (here, there) {
                    *sides.entry((*here.min(there), *here.max(there))).or_default() += 1;
                }
            }
        }
    }
    let mut beside: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for ((a, b), _) in sides.into_iter().filter(|&(_, sides)| sides >= TOUCH) {
        beside.entry(a).or_default().push(b);
        beside.entry(b).or_default().push(a);
    }
    Ok(beside)
}

/// Whether broad parts with the area `broad` are too little of all of a design's fills, with the area `all`, for any to be
/// turned.
fn few(broad: f64, all: f64) -> bool {
    broad < BROAD * all
}

/// The whole cells in `cells`, and 0 below that.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn whole(cells: f64) -> usize {
    cells.floor().max(0.0) as usize
}

/// How often rows at `angle` across `part` break, all told: the gaps between the pieces of each row.
///
/// The rows aren't laid. An edge crosses as many of them as lie between its ends, and a ring closes, so that the edges cross
/// each row twice for every piece it has. The pieces less one for each row are the gaps.
fn broken(part: &Polygon, angle: f64, meter: &mut Meter) -> Result<f64, Exhausted> {
    let (_, (x, y)) = axes(angle);
    let row = |p: &Point| ((p.x() * x + p.y() * y) / ROW).ceil();
    let (mut crossed, mut low, mut high) = (0.0, f64::INFINITY, f64::NEG_INFINITY);
    for ring in part.rings() {
        meter.charge(u64::try_from(ring.len()).unwrap_or(u64::MAX))?;
        for edge in ring.windows(2) {
            let [from, to] = edge else { continue };
            let (from, to) = (row(from), row(to));
            crossed += (to - from).abs();
            (low, high) = (low.min(from), high.max(from));
        }
    }
    Ok(crossed / 2.0 - (high - low))
}

/// Whether the strokes of `part` are wider on average than a small letter's.
fn broad(part: &Polygon) -> bool {
    mean_width(part) > WIDEST
}

/// The angle between rows at `a` and at `b` degrees, from 0 to 90.
fn between(a: f64, b: f64) -> f64 {
    let turned = (a - b).rem_euclid(180.0);
    turned.min(180.0 - turned)
}

/// Turns the rows of the fills of `made`, what sews an area, to `angle`, where a fill has a broad part.
pub(super) fn turn(made: &mut Digitized, angle: f64, meter: &mut Meter) -> Result<(), Exhausted> {
    if angle == 0.0 {
        return Ok(());
    }
    let broad = |element: &Element, meter: &mut Meter| match &element.shape {
        Shape::Fill { path, rule, .. } => Ok(parts_of(path, *rule, meter)?.is_ok_and(|parts| parts.iter().any(broad))),
        Shape::Stroke { .. } => Ok(false),
    };
    for element in &mut made.elements {
        if broad(element, meter)? {
            element.params.set(ANGLE, angle.to_string().as_str());
        }
    }
    Ok(())
}

/// `rules` of an area whose rows are turned to `angle`: how far it reaches under others goes by where its rows lie. An
/// `angle` of 0 leaves its own.
pub(super) fn turned(rules: &AutoParams, angle: f64) -> AutoParams {
    let own = if angle == 0.0 { rules.auto_fill_angle } else { angle };
    AutoParams { auto_fill_angle: own, ..rules.clone() }
}

#[cfg(test)]
mod tests;
