//! The thickness a run inside a glyph may add (M15.8, `REQ-FONT-050`; `docs/src/design/fonts.md` › Routing
//! inside a glyph).
//!
//! **Why.** A run that joins 2 groups of a glyph's part lays thread on the stitches around it, and a glyph's
//! columns already reach the cap's level in places. Measured on 13 unlike fonts at capitals 25 mm tall, the
//! runs alone raised the spots at the cap's level from 5,839 to 9,144, and a margin kept from the cap still
//! left 29 glyphs above the warning's limit. So each run is measured in the plan, as the machine sews it,
//! after it is added.
//!
//! **The rule.** In the order the runs sew, each is taken out of the plan's measure ([`Thickness`]) and the
//! spots where it lays thread are compared with and without it. A run is refused when it makes a spot reach
//! the cap (`auto_thick_cap_fills`) that was below it, raises a spot that was at the cap or above it, or makes
//! a spot reach the warning's limit (`auto_thick_warn_fills`) that was below it. A run refused stays out of the
//! measure for the runs after it. Another way inside the part is then looked for, the least thick, through
//! cells whose thread with a run on it stays below the cap. Measured as the first, it is kept if it passes,
//! and the design is planned again with it; else the groups the run joined are left to jump.

use std::collections::BTreeMap;

use stitchcraft_core::{ElementId, Exhausted, Meter, Point};
use stitchcraft_plan::StitchPlan;
use stitchcraft_plan::plan::SewnStitch;
use stitchcraft_plan::thickness::{Measure, Thickness, WINDOW};

use super::grid::Grid;
use super::{Join, Key, Ways};

/// How much thread one pass of a run lays on a spot it crosses, in fills, at most: a window is a millimetre
/// across, and a run crossing it on its diagonal lays 1.41 mm of thread there, at [`ROWS`] fills a
/// millimetre. Another way keeps to cells whose thread is below the cap by this much for each pass.
///
/// [`ROWS`]: stitchcraft_plan::thickness::ROWS
pub(crate) const RUN_FILLS: f64 = std::f64::consts::SQRT_2 * stitchcraft_plan::thickness::ROWS;

/// The limits a run may not take a spot past, in fills.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limits {
    /// `auto_thick_cap_fills`.
    pub(crate) cap: f64,
    /// `auto_thick_warn_fills`.
    pub(crate) warn: f64,
}

/// What the measure says of the runs of a plan: another way for each run joining 2 groups refused that has
/// one, and the pieces left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Verdict {
    /// The ways and the pieces left out.
    pub(crate) ways: Ways,
    /// The limits measured against: none for a design without automatic shapes.
    pub(crate) limits: Option<Limits>,
}

/// The runs `joins` of `plan` measured as the module's docs say, against `limits`; another way is looked for
/// when `other`. A unit of `meter`'s work for each stitch, cell and spot looked at.
pub(crate) fn guard(plan: &StitchPlan, joins: &[Join], limits: Limits, other: bool, meter: &mut Meter) -> Result<Verdict, Exhausted> {
    let mut verdict = Verdict::default();
    if joins.is_empty() {
        return Ok(verdict);
    }
    let Some(mut measure) = Thickness::of(plan, meter)? else { return Ok(verdict) };
    let piece_of: BTreeMap<&ElementId, usize> = joins.iter().enumerate().map(|(k, join)| (&join.id, k)).collect();
    // Each piece's stitches, as the measure places them, in the order the plan sews them.
    let mut stitches: Vec<Vec<SewnStitch>> = vec![Vec::new(); joins.len()];
    let mut order = Vec::new();
    for stitch in measure.sewn() {
        meter.charge(1)?;
        let id = plan
            .blocks
            .get(stitch.block)
            .and_then(|block| block.stitches.get(stitch.index))
            .and_then(|entry| entry.origin.element)
            .and_then(|element| plan.elements.get(element.index()));
        let Some(&k) = id.and_then(|id| piece_of.get(id)) else { continue };
        if let Some(own) = stitches.get_mut(k) {
            if own.is_empty() {
                order.push(k);
            }
            own.push(*stitch);
        }
    }
    // The runs joining 2 groups refused, by their keys, each with its pieces that are in the measure still.
    let mut runs: BTreeMap<Key, (usize, Vec<usize>)> = BTreeMap::new();
    for k in order {
        let (Some(join), Some(own)) = (joins.get(k), stitches.get(k)) else { continue };
        if !refused(&mut measure, own, limits, meter)? {
            continue;
        }
        match join.run {
            Some(run) if other => runs.entry((join.key.0.clone(), join.key.1, run)).or_insert_with(|| (k, Vec::new())).1.push(k),
            _ => {
                verdict.ways.dropped.insert(join.key.clone());
            }
        }
    }
    for (key, (first, refused)) in runs {
        let Some(join) = joins.get(first) else { continue };
        // Every pass of the run comes out of the measure: another way is sewn as many times.
        let passes: Vec<usize> = joins
            .iter()
            .enumerate()
            .filter(|(_, other)| other.run == join.run && other.key.0 == key.0 && other.key.1 == key.1)
            .map(|(k, _)| k)
            .collect();
        for &k in passes.iter().filter(|k| !refused.contains(k)) {
            for stitch in stitches.get(k).into_iter().flatten() {
                measure.remove(stitch, meter)?;
            }
        }
        match another(&mut measure, join, passes.len(), limits, meter)? {
            Some(way) => {
                verdict.ways.paths.insert(key, way);
            }
            None => verdict.ways.dropped.extend(passes.iter().filter_map(|&k| joins.get(k)).map(|join| join.key.clone())),
        }
    }
    Ok(verdict)
}

/// Whether the stitches `own`, which `measure` holds, are refused as the module's docs say. A run refused
/// is left out of `measure`, and one kept stays in it.
fn refused(measure: &mut Thickness, own: &[SewnStitch], limits: Limits, meter: &mut Meter) -> Result<bool, Exhausted> {
    let spots = touched(measure, own, meter)?;
    let with: Vec<f64> = spots.iter().map(|&p| measure.at_place(Measure::Fills, p)).collect();
    for stitch in own {
        measure.remove(stitch, meter)?;
    }
    let without: Vec<f64> = spots.iter().map(|&p| measure.at_place(Measure::Fills, p)).collect();
    let over = with.iter().zip(&without).any(|(&with, &without)| {
        (with >= limits.cap && without < limits.cap) || (without >= limits.cap && with > without) || (with >= limits.warn && without < limits.warn)
    });
    if !over {
        for stitch in own {
            measure.add(stitch, meter)?;
        }
    }
    Ok(over)
}

/// The places of the spots in whose windows `own` may lay thread: the box round each stitch and half a window
/// more, every half window, which [`Thickness::at_place`] takes to the nearest spot.
fn touched(measure: &Thickness, own: &[SewnStitch], meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    let _ = measure;
    let mut spots: BTreeMap<(i64, i64), Point> = BTreeMap::new();
    let half = WINDOW / 2.0;
    for stitch in own {
        let (x0, x1) = (stitch.from.x().min(stitch.to.x()) - half, stitch.from.x().max(stitch.to.x()) + half);
        let (y0, y1) = (stitch.from.y().min(stitch.to.y()) - half, stitch.from.y().max(stitch.to.y()) + half);
        let (i0, i1, j0, j1) = ((x0 / half).floor() as i64, (x1 / half).ceil() as i64, (y0 / half).floor() as i64, (y1 / half).ceil() as i64);
        for i in i0..=i1 {
            for j in j0..=j1 {
                meter.charge(1)?;
                if let Ok(p) = Point::new(i as f64 * half, j as f64 * half) {
                    spots.insert((i, j), p);
                }
            }
        }
    }
    Ok(spots.into_values().collect())
}

/// Another way for the run `join`, sewn `passes` times, refused and so out of `measure`: the least thick way
/// inside its part through cells whose thread stays below the cap with the run on it, kept in `measure` when
/// it isn't refused in turn. `None` when there is none.
fn another(measure: &mut Thickness, join: &Join, passes: usize, limits: Limits, meter: &mut Meter) -> Result<Option<Vec<Point>>, Exhausted> {
    let grid = Grid::of(&join.part, meter)?;
    let room = RUN_FILLS * passes as f64;
    let cost = |at: Point| {
        let fills = measure.at(Measure::Fills, at);
        (fills + room < limits.cap && fills + room < limits.warn).then_some(1.0 + fills / limits.cap)
    };
    let Some([a, b]) = join.ends else { return Ok(None) };
    let Some(way) = grid.way_by(a, b, &cost, meter)? else { return Ok(None) };
    let mut own = Vec::new();
    for _ in 0..passes {
        for pair in way.windows(2) {
            meter.charge(1)?;
            let &[from, to] = pair else { continue };
            own.push(SewnStitch {
                block: 0,
                index: 0,
                from: measure.placed(from),
                to: measure.placed(to),
                role: stitchcraft_plan::plan::Role::Top,
                from_role: stitchcraft_plan::plan::Role::Top,
            });
        }
    }
    for stitch in &own {
        measure.add(stitch, meter)?;
    }
    Ok((!refused(measure, &own, limits, meter)?).then_some(way))
}
