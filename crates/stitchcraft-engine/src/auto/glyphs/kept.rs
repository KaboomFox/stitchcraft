//! How a glyph sews alone, to tell whether its route sews better than its digitized stitches (M15.8,
//! `REQ-FONT-052`; `docs/src/design/fonts.md` › Routing inside a glyph).
//!
//! **Why.** A route cuts columns where runs meet them and sews some stretches twice, which can lay more
//! thread than the pieces the guard measures one by one. So a glyph's route is kept only where the plan of
//! the glyph alone jumps fewer times, has no more spots at the cap's level, no higher thickest spot at the
//! cap's level, and reaches the warning's limit only where its digitized stitches did.

use stitchcraft_core::{Exhausted, Meter};
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{StitchKind, StitchPlan};

use super::guard::Limits;

/// How a glyph sews in the plan of it alone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Sewn {
    /// Its jumps between 2 of its stitches.
    pub(crate) jumps: usize,
    /// Its spots whose thread reaches the cap.
    pub(crate) thick: usize,
    /// The most thread on one of its spots, in fills.
    pub(crate) most: f64,
}

impl Sewn {
    /// Whether `self`, a glyph routed, sews better than `before`, the glyph as digitized: fewer jumps, no more
    /// spots at the cap of `limits`, a thickest spot no higher where it reaches the cap, and the warning's
    /// limit reached only where it was.
    pub(crate) fn better_than(&self, before: &Sewn, limits: Limits) -> bool {
        self.jumps < before.jumps
            && self.thick <= before.thick
            && (self.most < limits.cap || self.most <= before.most)
            && (self.most < limits.warn || before.most >= limits.warn)
    }
}

/// How the glyph that `plan` sews alone sews, measured against `limits`. A unit of `meter`'s work for each
/// stitch and spot.
pub(crate) fn measured(plan: &StitchPlan, limits: Limits, meter: &mut Meter) -> Result<Sewn, Exhausted> {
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
    let Some(measure) = Thickness::of(plan, meter)? else { return Ok(sewn) };
    for &value in measure.values(Measure::Fills) {
        meter.charge(1)?;
        sewn.most = sewn.most.max(value);
        sewn.thick += usize::from(value >= limits.cap);
    }
    Ok(sewn)
}
