//! A design planned a second time with its details sewn first, where that leaves less loose thread to see (`REQ-AUTO-274`).
//!
//! Design: `docs/src/design/image-to-embroidery.md` › Details sewn first. The marks, eyes and noses of a picture lie in holes of the
//! area round them. Sewn after it, each is reached by a jump whose thread lies loose across the area. Sewn before it, the area
//! covers those threads. No order is better on every picture: the area's own thread may have to jump then, or the threads change
//! more often. An area sewn later can also cover a colour that the picture needs. So both are planned, and [`crate::loose`]
//! measures which of them shows less thread, and whether the colours stay.
//!
//! The second plan costs as much as the first, which an export inside VectorCraft has no room for. So [`super::plan`] goes by the
//! setting `auto_details_first` alone, and [`super::plan_tidy`] is for a caller that can wait: `stitch plan` with a picture.
//!
//! **What isn't planned to its end.** Most second plans are dropped, since they save too little loose thread. A design is planned
//! in order first and then up to 6 times again for thinner spots, which is most of the work and moves few of the threads between
//! the details. So the loose thread is measured before that, and a second plan that would save too little even with the share
//! [`HOPE`] less of it goes no further.

use std::sync::mpsc;

use stitchcraft_core::{Budget, Code, Diagnostic};
use stitchcraft_plan::{MachineProfile, TrimSupport};

use super::again::Again;
use super::{MOST_CHANGES, PlanOutcome, Two, in_order, thinned};
use crate::auto::{DETAILS_FIRST, DETAILS_LAST};
use crate::design::{Design, Element};
use crate::loose;

/// The least loose thread that shows, in millimetres, for the design to be planned a second time, and the least that the second plan
/// must save to be kept.
const LEAST: f64 = 15.0;

/// The share of the loose thread that the second plan must save to be kept: a hair less isn't worth another order.
const GAIN: f64 = 0.1;

/// The share of its loose thread that a second plan may yet lose once it is planned again for thinner spots. Of 544 second plans on
/// 2026-12-29, 73 were kept, and each saved enough with this share taken off. 1 that was dropped lost half.
const HOPE: f64 = 0.2;

/// The share of the place where it shows that each thread keeps in the second plan, for it to be kept: less loose thread isn't worth
/// a colour of the picture that goes under.
const KEPT: f64 = 2.0 / 3.0;

/// `first`, the plan of `design`, or its plan with the details sewn first where that shows less loose thread and the thread
/// changes no more often, but for up to [`MOST_CHANGES`], and each thread shows where it did ([`KEPT`]); `SC-I0934` says so. A machine that cuts its jumps leaves none, and a design whose
/// lowest automatic shape sets `auto_details_first` or `auto_details_last` has its order.
pub(super) fn tidier(first: impl FnOnce() -> PlanOutcome, design: &Design, profile: &MachineProfile, budget: &Budget, two: &impl Two) -> PlanOutcome {
    let lowest = design.elements().iter().find(|element| element.automatic);
    let told = |element: &Element| [DETAILS_FIRST, DETAILS_LAST].iter().any(|key| element.params.get(key).is_some());
    if profile.trims != TrimSupport::None || lowest.is_none_or(told) {
        return first();
    }
    let shown = |outcome: &PlanOutcome| outcome.plan.as_ref().and_then(|plan| loose::shown(plan, &mut budget.meter()).ok());
    // The first plan says how much of its thread shows, or that too little does for a second.
    let (say, said) = mpsc::channel();
    let here = || {
        let first = first();
        let _ = say.send(shown(&first).filter(|shown| *shown >= LEAST)); // the second plan may have ended
        first
    };
    let aside = move || {
        let known = said.try_recv().ok();
        if known == Some(None) {
            return None;
        }
        let early = design.clone().automatic_with(&[(DETAILS_FIRST.to_string(), "true".to_string())]);
        let mut again = Again::default();
        let ordered = in_order(&early, profile, budget, &mut again);
        let after = shown(&ordered.outcome)?;
        let before = known.or_else(|| said.recv().ok()).flatten()?;
        hopeful(before, after).then(|| (before, thinned(&early, profile, budget, ordered, again)))
    };
    let (first, second) = two.both(here, aside);
    let Some((before, mut second)) = second.flatten() else { return first };
    let changes = |outcome: &PlanOutcome| outcome.plan.as_ref().map_or(0, |plan| plan.stats().color_changes);
    let Some(after) = shown(&second) else { return first };
    let alike = |first: &PlanOutcome| loose::kept(first.plan.as_ref()?, second.plan.as_ref()?, &mut budget.meter()).ok();
    if !better((before, after), (changes(&first), changes(&second))) || !alike(&first).is_some_and(stay) {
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

/// Whether a plan in which `after` millimetres of loose thread show before it is planned for thinner spots may yet save enough of `before` ([`HOPE`]).
fn hopeful(before: f64, after: f64) -> bool {
    saves(before, after * (1.0 - HOPE))
}

/// Whether a plan is worth another order, by the loose thread and the thread changes before and after.
fn better((loose, less): (f64, f64), (changes, then): (usize, usize)) -> bool {
    saves(loose, less) && calm(changes, then)
}

/// Whether `after` thread changes are no more than `before`, or than [`MOST_CHANGES`].
fn calm(before: usize, after: usize) -> bool {
    after <= before.max(MOST_CHANGES)
}

/// Whether the colours stay, the one that loses most keeping the share `kept` of its place.
fn stay(kept: f64) -> bool {
    kept >= KEPT
}

#[cfg(test)]
mod tests;
