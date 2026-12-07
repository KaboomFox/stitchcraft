//! The thickness a run inside a glyph may add (M15.8, `REQ-FONT-051`; `docs/src/design/fonts.md` › Routing
//! inside a glyph).
//!
//! **Why.** A run that joins 2 groups of a glyph's part lays thread on the stitches around it, and a glyph's
//! columns already reach the cap's level in places. Measured on 13 unlike fonts at capitals 25 mm tall, the
//! runs alone raised the spots at the cap's level from 5,839 to 9,144. So each piece the route adds is
//! measured in the plan of the glyph alone, as the machine sews it, after it is added. The same stitches read
//! differently on grids laid elsewhere, and a glyph in a line of text is read on the line's grid, so the
//! piece is measured on the shared grids of `super::kept::on_grids`, the routed glyph and its digitized
//! stitches on the same spots.
//!
//! **The rule.** In the order the pieces sew, each is taken out of the measure of the routed glyph on every
//! shared grid ([`Thickness::on_grid`]), and the spots where it lays thread are compared with and without it,
//! and with the glyph as digitized on that grid. A piece is refused when, on any of the grids, it lays
//! thread on a spot that then reaches the cap (`auto_thick_cap_fills`) where the digitized glyph's does not,
//! or rises above the digitized glyph's where that reaches the cap. A piece refused stays out of the
//! measures for the pieces after it, and is left out of the glyph: the needle jumps across it. There is no
//! second way.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{ElementId, Exhausted, Meter, Point};
use stitchcraft_plan::StitchPlan;
use stitchcraft_plan::plan::SewnStitch;
use stitchcraft_plan::thickness::{Measure, Thickness, WINDOW};

use super::inside::Join;

/// A shared grid's measures: the routed glyph's, the digitized glyph's, and each piece's stitches as they
/// lie there, by the pieces' order in the joins.
struct Shared<'d> {
    routed: Thickness,
    digitized: &'d Thickness,
    stitches: Vec<Vec<SewnStitch>>,
}

/// The pieces `joins` of `plan`, a glyph routed alone in its frame, that the module's rule refuses against
/// `cap`, by their ids, with `before`, the pieces refused already, which stay out of the measures. `routed`
/// and `digitized` are the measures of `plan` and of the glyph as digitized on the shared grids
/// (`super::kept::on_grids`), in the same order. A unit of `meter`'s work for each stitch and spot looked at.
pub(crate) fn refused(
    plan: &StitchPlan,
    (routed, digitized): (Vec<Thickness>, &[Thickness]),
    joins: &[Join],
    (cap, before): (f64, BTreeSet<ElementId>),
    meter: &mut Meter,
) -> Result<BTreeSet<ElementId>, Exhausted> {
    let mut refused = before;
    if routed.len() != digitized.len() {
        return Ok(refused);
    }
    let mut order = Vec::new();
    let mut shared = Vec::new();
    for (routed, digitized) in routed.into_iter().zip(digitized) {
        let (stitches, sewn) = pieces(plan, &routed, joins, meter)?;
        order = sewn;
        shared.push(Shared { routed, digitized, stitches });
    }
    for k in order {
        let Some(join) = joins.get(k) else { continue };
        let mut over = refused.contains(&join.id);
        for grid in &mut shared {
            over |= raises(grid, k, cap, meter)?;
        }
        for grid in &mut shared {
            let own = grid.stitches.get(k).map_or(&[][..], Vec::as_slice);
            if !over {
                for stitch in own {
                    grid.routed.add(stitch, meter)?;
                }
            }
        }
        if over {
            refused.insert(join.id.clone());
        }
    }
    Ok(refused)
}

/// Each of the pieces `joins`' stitches in `plan`, as `measure` places them, in the order the plan sews them,
/// and the order the pieces first sew in.
fn pieces(plan: &StitchPlan, measure: &Thickness, joins: &[Join], meter: &mut Meter) -> Result<(Vec<Vec<SewnStitch>>, Vec<usize>), Exhausted> {
    let piece_of: BTreeMap<&ElementId, usize> = joins.iter().enumerate().map(|(k, join)| (&join.id, k)).collect();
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
        let Some(own) = stitches.get_mut(k) else { continue };
        if own.is_empty() {
            order.push(k);
        }
        own.push(*stitch);
    }
    Ok((stitches, order))
}

/// Whether piece `k`'s stitches, which `grid`'s routed measure holds, lay thread on a spot that reaches `cap`
/// where the digitized glyph's does not, or rises above the digitized glyph's where that reaches it. The
/// piece is taken out of the routed measure: [`refused`] puts a piece it keeps back.
fn raises(grid: &mut Shared<'_>, k: usize, cap: f64, meter: &mut Meter) -> Result<bool, Exhausted> {
    let own = grid.stitches.get(k).map_or(&[][..], Vec::as_slice);
    let spots = touched(own, meter)?;
    let with: Vec<f64> = spots.iter().map(|&p| grid.routed.at_place(Measure::Fills, p)).collect();
    for stitch in own {
        grid.routed.remove(stitch, meter)?;
    }
    Ok(spots.iter().zip(&with).any(|(&p, &with)| {
        let (without, digitized) = (grid.routed.at_place(Measure::Fills, p), grid.digitized.at_place(Measure::Fills, p));
        raised(with, without, digitized, cap)
    }))
}

/// Whether a piece raises a spot that reads `with` with it, `without` it and `digitized` in the glyph as
/// digitized: it lays thread there, and the spot then reaches `cap` and lies above the digitized glyph's.
/// That holds where the digitized glyph's stays below the cap, and where it reaches the cap and the piece
/// raises the spot past it.
pub(super) fn raised(with: f64, without: f64, digitized: f64, cap: f64) -> bool {
    with > without && with >= cap && with > digitized
}

/// The places of the spots in whose windows `own` may lay thread: the box round each stitch and half a window
/// more, every half window, which [`Thickness::at_place`] takes to the nearest spot.
fn touched(own: &[SewnStitch], meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    let mut spots: BTreeMap<(i64, i64), Point> = BTreeMap::new();
    let half = WINDOW / 2.0;
    for stitch in own {
        let (x0, x1) = (stitch.from.x().min(stitch.to.x()) - half, stitch.from.x().max(stitch.to.x()) + half);
        let (y0, y1) = (stitch.from.y().min(stitch.to.y()) - half, stitch.from.y().max(stitch.to.y()) + half);
        let (i0, i1, j0, j1) = (steps((x0 / half).floor()), steps((x1 / half).ceil()), steps((y0 / half).floor()), steps((y1 / half).ceil()));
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

/// `value`, a whole number of half windows, as a count: saturated far from 0, and 0 for NaN.
#[allow(clippy::cast_possible_truncation)] // a saturating cast of a whole number
fn steps(value: f64) -> i64 {
    value as i64
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;
    use stitchcraft_plan::plan::Role;
    use stitchcraft_plan::{ColorBlock, ElementRef, Provenance, Rgb, Stitch, StitchKind, Thread};

    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    #[test]
    fn req_font_051_a_stitch_touches_the_spots_of_its_box_and_half_a_window_more() {
        let stitch = SewnStitch { block: 0, index: 0, from: p(0.2, 0.3), to: p(0.7, 1.1), role: Role::Top, from_role: Role::Top };
        let half = WINDOW / 2.0;
        // The box from (-0.3, -0.2) to (1.2, 1.6), out to whole half windows.
        let expected: Vec<Point> = (-1..=3).flat_map(|i| (-1..=4).map(move |j| p(f64::from(i) * half, f64::from(j) * half))).collect();
        assert_eq!(touched(&[stitch], &mut Budget::DEFAULT.meter()).unwrap(), expected);
    }

    #[test]
    fn req_font_051_a_stitch_away_from_the_origin_touches_the_spots_round_its_box() {
        let stitch = SewnStitch { block: 0, index: 0, from: p(4.2, 6.3), to: p(4.7, 7.1), role: Role::Top, from_role: Role::Top };
        let half = WINDOW / 2.0;
        // The box from (3.7, 5.8) to (5.2, 7.6), out to whole half windows: 7 to 11 across, 11 to 16 up.
        let expected: Vec<Point> = (7..=11).flat_map(|i| (11..=16).map(move |j| p(f64::from(i) * half, f64::from(j) * half))).collect();
        assert_eq!(touched(&[stitch], &mut Budget::DEFAULT.meter()).unwrap(), expected);
    }

    #[test]
    fn req_font_051_a_spot_is_raised_when_the_piece_lays_thread_up_to_the_cap_and_past_the_digitized() {
        let cap = 3.25;
        assert!(raised(3.5, 3.25, 3.0, cap));
        assert!(!raised(3.5, 3.5, 3.0, cap), "no thread of its own there");
        assert!(!raised(3.5, 3.75, 3.0, cap));
        assert!(raised(3.25, 3.0, 2.75, cap), "at the cap");
        assert!(!raised(3.0, 2.75, 2.5, cap), "below it");
        assert!(!raised(3.5, 3.25, 3.5, cap), "as thick as digitized");
        assert!(!raised(3.5, 3.25, 3.75, cap));
        assert!(raised(4.25, 3.25, 3.75, cap), "past the digitized glyph's, at the cap");
    }

    /// A plan of 3 runs, each its own element after a jump: `base`, 6 mm above, then `a` and `b`, the
    /// same line sewn twice.
    fn stacked(runs: &[&str]) -> StitchPlan {
        let mut stitches = Vec::new();
        for (k, name) in runs.iter().enumerate() {
            let origin = Provenance::new(ElementRef::from_index(k).unwrap(), Role::Top);
            let y = if *name == "base" { 13.25 } else { 7.25 };
            stitches.push(Stitch { at: p(3.5, y), kind: StitchKind::Jump, origin });
            for x in [3.5, 4.75, 6.0, 7.25] {
                stitches.push(Stitch { at: p(x, y), kind: StitchKind::Normal, origin });
            }
        }
        let elements = runs.iter().map(|name| ElementId::new(*name).unwrap()).collect();
        StitchPlan { blocks: vec![ColorBlock { thread: Thread::new(Rgb::new(30, 60, 90)), stitches }], elements }
    }

    #[test]
    fn req_font_051_a_piece_refused_stays_out_of_the_measure_of_the_pieces_after_it() {
        let mut meter = Budget::DEFAULT.meter();
        let at = p(1.5, 2.5);
        let plan = stacked(&["base", "a", "b"]);
        let routed = Thickness::on_grid(&plan, at, &mut meter).unwrap().unwrap();
        let digitized = Thickness::on_grid(&stacked(&["base"]), at, &mut meter).unwrap().unwrap();
        // The cap at the thickest spot of a and b together: a reaches it, and b alone stays below it.
        let cap = routed.values(Measure::Fills).iter().copied().fold(0.0, f64::max);
        let joins: Vec<Join> = ["a", "b"].iter().map(|id| Join { id: ElementId::new(*id).unwrap(), run: true }).collect();
        let refused = refused(&plan, (vec![routed], &[digitized]), &joins, (cap, BTreeSet::new()), &mut meter).unwrap();
        assert_eq!(refused, BTreeSet::from([ElementId::new("a").unwrap()]));
    }
}
