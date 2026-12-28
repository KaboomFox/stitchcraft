//! A design planned a second time with its details sewn first, where that leaves less loose thread to see (`REQ-AUTO-274`).
//!
//! Design: `docs/src/design/image-to-embroidery.md` › Details sewn first. The marks, eyes and noses of a picture lie in holes of the
//! area round them. Sewn after it, each is reached by a jump whose thread lies loose across the area. Sewn before it, the area
//! covers those threads. No order is better on every picture: the area's own thread may have to jump then, or the threads change
//! more often. An area sewn later can also cover a colour that the picture needs. So both are planned, and [`crate::loose`]
//! measures which of them shows less thread, and whether the colours stay.
//!
//! The second plan costs as much as the first, which an export inside VectorCraft has no room for. [`super::plan`] is planned once,
//! and [`super::plan_tidy`] is for a caller that can wait.

use stitchcraft_core::{Budget, Code, Diagnostic};
use stitchcraft_plan::{MachineProfile, TrimSupport};

use super::again::Again;
use super::{MOST_CHANGES, PlanOutcome, planned_again};
use crate::auto::DETAILS_LAST;
use crate::design::Design;
use crate::loose;

/// The least loose thread that shows, in millimetres, for the design to be planned a second time, and the least that the second plan
/// must save to be kept.
const LEAST: f64 = 15.0;

/// The share of the loose thread that the second plan must save to be kept: a hair less isn't worth another order.
const GAIN: f64 = 0.1;

/// The share of the place where it shows that each thread keeps in the second plan, for it to be kept: less loose thread isn't worth
/// a colour of the picture that goes under.
const KEPT: f64 = 2.0 / 3.0;

/// `first`, the plan of `design`, or its plan with the details sewn first where that shows less loose thread and the thread
/// changes no more often, but for up to [`MOST_CHANGES`], and each thread shows where it did ([`KEPT`]); `SC-I0934` says so. A machine that cuts its jumps leaves none, and a design whose
/// lowest automatic shape sets `auto_details_last` has its order.
pub(super) fn tidier(first: PlanOutcome, design: &Design, profile: &MachineProfile, budget: &Budget) -> PlanOutcome {
    let lowest = design.elements().iter().find(|element| element.automatic);
    if profile.trims != TrimSupport::None || lowest.is_none_or(|element| element.params.get(DETAILS_LAST).is_some()) {
        return first;
    }
    let shown = |outcome: &PlanOutcome| outcome.plan.as_ref().and_then(|plan| loose::shown(plan, &mut budget.meter()).ok());
    let Some(before) = shown(&first).filter(|shown| *shown >= LEAST) else { return first };
    let mut again = Again::default();
    again.order.details_first = true;
    let mut second = planned_again(design, profile, budget, again);
    let changes = |outcome: &PlanOutcome| outcome.plan.as_ref().map_or(0, |plan| plan.stats().color_changes);
    let Some(after) = shown(&second) else { return first };
    if !saves(before, after) || changes(&second) > changes(&first).max(MOST_CHANGES) {
        return first;
    }
    let alike = match (&first.plan, &second.plan) {
        (Some(first), Some(second)) => loose::kept(first, second, &mut budget.meter()).is_ok_and(|kept| kept >= KEPT),
        _ => false,
    };
    if !alike {
        return first;
    }
    let message = format!(
        "The details sew before the area round them, which covers the thread between them: {after:.0} mm of loose thread shows, and {before:.0} mm with the details sewn last."
    );
    second.diagnostics.push(Diagnostic::new(Code::AutoDetailsFirst, message));
    second
}

/// Whether `after` millimetres of loose thread are enough less than `before`.
fn saves(before: f64, after: f64) -> bool {
    before - after >= LEAST.max(GAIN * before)
}

#[cfg(test)]
mod tests;
