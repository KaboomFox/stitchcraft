//! Thickness before threading (`REQ-AUTO-189`, `docs/src/design/image-to-embroidery.md` › Each thread threaded
//! once): a design threaded once that sews above the warning's limit is planned again with each line after the
//! fills it borders, and sews that way when that keeps it at the limit or under it.
//!
//! With `auto_thread_once` on, a line may sew before a fill it borders so that its thread is threaded once
//! (`REQ-AUTO-184`). The fill's rows then end on the line, where they would have ended under it, and what
//! the last pass and the cap may take of them changes: a row's end under a later line is hidden, one over an
//! earlier line shows. Where several fills and lines meet, that can raise a spot above the limit. The owner's
//! first concern is whether her machine sews the design, so the thickness limit outweighs the threadings
//! saved. Only a design above the limit, in an order that the strict rules wouldn't allow, pays for the second
//! plan: an order they allow is itself a strict order with as few thread changes (`Sewing::once`).
//!
//! The guard acts only on a difference its measure can tell (`REQ-AUTO-215`). The thickest spot reads
//! differently by 0.71 fills in the median design when the measure's grid of 0.5 mm is laid elsewhere, so a second
//! order that reads 3.99 fills against the first's 4.21 is not known to sew thinner. A design threaded once
//! within the tolerance above the limit (`auto_thread_once_tolerance_fills`, 0.25 fills by default, one row of
//! a fill more across a spot of 1 mm) stays threaded once and is not planned again, and `SC-W0928` says so.

use stitchcraft_core::{Code, Diagnostic};
use stitchcraft_plan::StitchPlan;

use crate::PlanOutcome;

/// How a design is digitized for a plan: `strict`, each line after the fills it borders, as with
/// `auto_thread_once` off (`REQ-AUTO-189`); and `hairlines`, a picture's narrow parts as hairlines' columns
/// (`REQ-AUTO-224`), or as running stitches when a plan of them sews above the thickness limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Planning {
    /// Each line after the fills it borders.
    pub(crate) strict: bool,
    /// A picture's narrow parts as hairlines' columns.
    pub(crate) hairlines: bool,
}

impl Planning {
    /// The first plan of a design: threaded once where the shapes allow it, with its hairlines.
    pub(crate) const FIRST: Planning = Planning { strict: false, hairlines: true };
}

/// `outcome`, the plan of a design that threaded each thread once in an order that the strict rules wouldn't
/// allow, whose thickest spot sews `once` fills against the warning's `limit`, or else the plan that `strict`
/// makes with each line after the fills it borders, with its thickest spot. When `once` is above the limit by
/// `tolerance` or less, `outcome` comes back with `SC-W0928` and `strict` isn't called. When it is above by
/// more and that plan sews at the limit or under it everywhere, that plan comes back with `SC-W0927`, which
/// says how many more times its threads are threaded. Each plan's thickest spot is the one the cap at the end
/// of planning measured, so no plan is measured twice. A design that can't be planned again sews as it was
/// planned.
pub(crate) fn under(
    outcome: PlanOutcome,
    (limit, tolerance, once): (f64, f64, f64),
    strict: impl FnOnce() -> (PlanOutcome, Option<f64>),
) -> PlanOutcome {
    // Only a plan the thickness warning is said of: a spot above the limit too small to warn of is no reason.
    let warned = outcome.diagnostics.iter().any(|said| said.code == Code::AutoThick);
    let Some(threaded) = outcome.plan.as_ref().map(threadings).filter(|_| warned && once > limit) else { return outcome };
    // Within the tolerance the design stays threaded once: the second plan isn't known to sew thinner
    // (`REQ-AUTO-215`, `REQ-AUTO-216`).
    if once <= limit + tolerance {
        let mut kept = outcome;
        kept.diagnostics.push(Diagnostic::new(Code::AutoThreadedOnceAbove, within(once, limit, tolerance)));
        return kept;
    }
    let (mut again, most) = strict();
    let (Some(plan), Some(most)) = (again.plan.as_ref(), most) else { return outcome };
    if most > limit {
        return outcome;
    }
    let (more, all) = (threadings(plan).saturating_sub(threaded), threadings(plan));
    again.diagnostics.push(Diagnostic::new(Code::AutoThreadedForThickness, said(once, most, limit, more, all)));
    again
}

/// How many times the threads of `plan` are threaded: once for each run of blocks one after another in one
/// thread, as a stop needs no threading.
pub(crate) fn threadings(plan: &StitchPlan) -> usize {
    let mut last = None;
    plan.blocks
        .iter()
        .filter(|block| {
            let new = last != Some(block.thread.color);
            last = Some(block.thread.color);
            new
        })
        .count()
}

/// What `SC-W0928` says: the thickest spot threaded once, `once` fills, how far above `limit` it is, and the
/// `tolerance` that keeps it threaded once.
fn within(once: f64, limit: f64, tolerance: f64) -> String {
    format!(
        "Threaded once, a spot of the design sews {once:.2} fills, {:.2} above the limit of {limit}, within the {tolerance} fills that `auto_thread_once_tolerance_fills` allows, so each thread is threaded once. The thickness warning says where. With the setting at 0 the design is planned again with each line after the fills it borders, which may sew it at the limit or under it, with more threadings.",
        once - limit
    )
}

/// What `SC-W0927` says: the thickest spot threaded once, `once` fills, and with each line after its fills,
/// `most`, against `limit`, and the `more` threadings that costs, of `all`.
fn said(once: f64, most: f64, limit: f64, more: usize, all: usize) -> String {
    let times = |count: usize| if count == 1 { "1 more time".to_string() } else { format!("{count} more times") };
    format!(
        "Threaded once, a spot of the design sews {once:.2} fills, above the limit of {limit}. Sewn with each line after the fills it borders, the design sews {most:.2} fills at the most, so it sews that way: its threads are threaded {}, {all} times in all.",
        times(more)
    )
}

#[cfg(test)]
mod tests;
