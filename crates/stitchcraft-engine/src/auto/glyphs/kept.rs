//! How a glyph sews alone, to tell whether its route sews better than its digitized stitches (M15.8,
//! `REQ-FONT-052`; `docs/src/design/fonts.md` › Routing inside a glyph).
//!
//! **Why.** A route cuts columns where runs meet them and sews some stretches twice, which can lay more
//! thread than the pieces the guard measures one by one. And the thickness of a plan is read on a grid of
//! spots half a millimetre apart, laid from the plan's own stitches, where the same stitches read very
//! differently once the grid moves: a glyph that reads no thicker on its own grid can read thicker in a line
//! of text, whose grid lies elsewhere. So a glyph's route and its digitized stitches are read on the same
//! grids, at [`grids`]: 25 alignments, 5 by 5 steps of 0.1 mm across a spot's spacing.
//!
//! **The rule.** A glyph's route is kept only where the plan of the glyph alone jumps fewer times and, at
//! every alignment, has no more spots at the cap's level (`auto_thick_cap_fills`) and no higher thickest spot
//! at or above it than its digitized stitches. The warning's limit lies above the cap, so a route never
//! reaches it where the digitized stitches don't.

use stitchcraft_core::{Exhausted, Meter, Point};
#[cfg(doc)]
use stitchcraft_plan::thickness::CELL;
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{StitchKind, StitchPlan};

/// Where the shared grids are laid from along each axis, in millimetres: every 0.1 mm across a spot's spacing
/// ([`CELL`], 0.5 mm), so that a grid laid anywhere else in a line of text lies within 0.05 mm of one of them.
const SHIFTS: [f64; 5] = [0.0, 0.1, 0.2, 0.3, 0.4];

/// The points the shared grids are laid from, in the plans of a glyph alone, which are planned from the middle
/// of its outline (`crate::pipeline`): every pair of [`SHIFTS`], 25 in all.
pub(crate) fn grids() -> Vec<Point> {
    SHIFTS.iter().flat_map(|&x| SHIFTS.iter().filter_map(move |&y| Point::new(x, y).ok())).collect()
}

/// How thick a glyph sews on one of the shared grids.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct OnGrid {
    /// Its spots whose thread reaches the cap.
    pub(crate) thick: usize,
    /// The most thread on one of its spots, in fills.
    pub(crate) most: f64,
}

/// How a glyph sews in the plan of it alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sewn {
    /// Its jumps between 2 of its stitches.
    pub(crate) jumps: usize,
    /// How thick it sews on each of the shared grids, in the order of [`grids`].
    pub(crate) grids: Vec<OnGrid>,
}

impl Sewn {
    /// Whether `self`, a glyph routed, sews better than `before`, the glyph as digitized: fewer jumps and, on
    /// each shared grid, no more spots at `cap` and a thickest spot no higher where it reaches `cap`.
    pub(crate) fn better_than(&self, before: &Sewn, cap: f64) -> bool {
        self.jumps < before.jumps
            && self.grids.len() == before.grids.len()
            && self
                .grids
                .iter()
                .zip(&before.grids)
                .all(|(after, before)| after.thick <= before.thick && (after.most < cap || after.most <= before.most))
    }
}

/// How the glyph that `plan` sews alone, in its frame, sews, measured against `cap` on each of the shared
/// grids. A unit of `meter`'s work for each stitch and spot.
pub(crate) fn measured(plan: &StitchPlan, cap: f64, meter: &mut Meter) -> Result<Sewn, Exhausted> {
    let mut sewn = Sewn::default();
    // Jumps between 2 stitches: a row of jumps counts once.
    let (mut stitched, mut jumped) = (false, false);
    for block in &plan.blocks {
        for stitch in &block.stitches {
            meter.charge(1)?;
            match stitch.kind {
                StitchKind::Normal => {
                    sewn.jumps += usize::from(stitched && jumped);
                    (stitched, jumped) = (true, false);
                }
                StitchKind::Jump => jumped = stitched,
                _ => (stitched, jumped) = (false, false),
            }
        }
    }
    for at in grids() {
        let Some(measure) = Thickness::on_grid(plan, at, meter)? else { return Ok(sewn) };
        let mut on = OnGrid::default();
        for &value in measure.values(Measure::Fills) {
            meter.charge(1)?;
            on.most = on.most.max(value);
            on.thick += usize::from(value >= cap);
        }
        sewn.grids.push(on);
    }
    Ok(sewn)
}
