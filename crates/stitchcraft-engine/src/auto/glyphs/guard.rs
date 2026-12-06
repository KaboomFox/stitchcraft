//! The thickness a run inside a glyph may add (M15.8, `REQ-FONT-051`; `docs/src/design/fonts.md` › Routing
//! inside a glyph).
//!
//! **Why.** A run that joins 2 groups of a glyph's part lays thread on the stitches around it, and a glyph's
//! columns already reach the cap's level in places. Measured on 13 unlike fonts at capitals 25 mm tall, the
//! runs alone raised the spots at the cap's level from 5,839 to 9,144. So each piece the route adds is
//! measured in the plan of the glyph alone, as the machine sews it, after it is added.
//!
//! **The rule.** In the order the pieces sew, each is taken out of the plan's measure ([`Thickness`]) and the
//! spots where it lays thread are compared with and without it. A piece is refused when it makes a spot reach
//! the cap (`auto_thick_cap_fills`) that was below it, raises a spot that was at the cap or above it, or makes
//! a spot reach the warning's limit (`auto_thick_warn_fills`) that was below it. A piece refused stays out of
//! the measure for the pieces after it, and is left out of the glyph: the needle jumps across it. There is no
//! second way.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{ElementId, Exhausted, Meter, Point};
use stitchcraft_plan::StitchPlan;
use stitchcraft_plan::plan::SewnStitch;
use stitchcraft_plan::thickness::{Measure, Thickness, WINDOW};

use super::inside::Join;

/// The limits a piece may not take a spot past, in fills.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limits {
    /// `auto_thick_cap_fills`.
    pub(crate) cap: f64,
    /// `auto_thick_warn_fills`.
    pub(crate) warn: f64,
}

/// The pieces `joins` of `plan` that the module's rule refuses against `limits`, by their ids. A unit of
/// `meter`'s work for each stitch and spot looked at.
pub(crate) fn refused(plan: &StitchPlan, joins: &[Join], limits: Limits, meter: &mut Meter) -> Result<BTreeSet<ElementId>, Exhausted> {
    let mut refused = BTreeSet::new();
    let Some(mut measure) = Thickness::of(plan, meter)? else { return Ok(refused) };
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
    for k in order {
        let (Some(join), Some(own)) = (joins.get(k), stitches.get(k)) else { continue };
        if over(&mut measure, own, limits, meter)? {
            refused.insert(join.id.clone());
        }
    }
    Ok(refused)
}

/// Whether the stitches `own`, which `measure` holds, are refused as the module's docs say. A piece refused
/// is left out of `measure`, and one kept stays in it.
fn over(measure: &mut Thickness, own: &[SewnStitch], limits: Limits, meter: &mut Meter) -> Result<bool, Exhausted> {
    let spots = touched(own, meter)?;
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
fn touched(own: &[SewnStitch], meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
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
