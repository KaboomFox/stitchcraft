//! A design whose turns are ordered whole that sews too thick is planned again (`REQ-AUTO-243`).
//!
//! Ordering a thread's turn whole (`auto_tour`, `REQ-AUTO-240`) moves where each fill starts and ends, and what
//! reaches under what. On most photos no spot gets thicker for it. On a few one does, past the warning's limit,
//! and thickness comes before threads to cut. So a design that sews above the limit is planned again, up to 3
//! times, each time giving up a little more of the new order where the thickest spot lies ([`Step`]), until one
//! plan sews at the limit or under it. The least thick plan is kept, and `SC-I0907` says when it is one that gave
//! up an order.
//!
//! **Reaching less** (`REQ-AUTO-244`). None of that helps where thin shapes lie side by side, each reaching its
//! whole overlap under the next: every order stacks them. So a design still above the limit is planned from its
//! first order again, up to 3 times more, with the areas near its thick spots reaching less far under the others.
//! The overlap is there for what the thread pulls in, so it is the last thing given up, and only there
//! (`auto::neighbours`' `under::near`). `SC-I0904` says so.
//!
//! **A large design** (`REQ-AUTO-245`). A plan again costs as much as its stitches, and a photo sewn as large as a hoop
//! holds has twice those of one 90 mm large. So a design of more than [`LARGE`] stitches is planned again 3 times at the
//! most ([`STEPS_LARGE`]): what is left out is giving up the order, which costs threads to cut and seldom thins what
//! reaching less doesn't. Of the 12 photos of 160 that are planned again at 90 mm, those 3 plans bring 11 to the limit, as
//! all 6 do. `SC-I0907` says so where a spot stays above it.
//!
//! **What isn't done twice.** Most of a photo's planning goes into where its areas meet and into generating them,
//! and a plan again changes few of them. What became of each area is kept (`auto::Again`), and so is each element
//! as it was generated ([`Made`]), for the next plan to take where nothing it goes by has changed. A step that only
//! asks fills to be sewn otherwise keeps what digitizing made of the design.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Code, Diagnostic, ElementId, Point};

use super::Planned;
use crate::PlanOutcome;
use crate::auto::{self, Sewing, Thick};
use crate::design::{Element, Turn};
use crate::generate::Generation;
use crate::generators::Neighbours;

/// How much thinner a plan's thickest spot must be to be kept, in fills.
const LESS: f64 = 0.1;

/// What planning a design again goes by, and what planning it before found.
#[derive(Default)]
pub(crate) struct Again<'d> {
    /// What digitizing made of the design in the order as it stands, not strictly and strictly (`REQ-AUTO-189`).
    pub(super) digitized: [Option<Sewing<'d>>; 2],
    /// The fills that sew the least thick way they can ([`super::calm`]).
    pub(super) thin: BTreeSet<ElementId>,
    /// The turns that keep the nearest next, and what became of each area.
    pub(super) order: auto::Again,
    /// What each element was generated as.
    pub(super) made: Made,
}

/// Each element of the plans before as it was generated, by its id, each time with what it was generated from, and
/// whether it was asked to sew the least thick way.
#[derive(Default)]
pub(super) struct Made(BTreeMap<ElementId, Vec<(Element, Neighbours, bool, Generation)>>);

impl Made {
    /// `element` between `neighbours` as it was generated before, or as `generate` does now, kept for the next time.
    pub(super) fn once<E>(
        &mut self,
        element: &Element,
        neighbours: &Neighbours,
        asked: bool,
        generate: impl FnOnce() -> Result<Generation, E>,
    ) -> Result<Generation, E> {
        let before = self.0.entry(element.id.clone()).or_default();
        if let Some((.., made)) = before.iter().find(|(of, beside, thin, _)| (of, beside, *thin) == (element, neighbours, asked)) {
            return Ok(made.clone());
        }
        let made = generate()?;
        before.push((element.clone(), neighbours.clone(), asked, made.clone()));
        Ok(made)
    }
}

/// What a plan again gives up of the new order.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// Nothing: the fills on the thickest spot are sewn the least thick way.
    Fills,
    /// The order of the turns that sew the shapes on it.
    Turns,
    /// The order of every turn.
    All,
    /// All but this share of what the areas reach under others near every spot above the limit, in the first order.
    Less(f64),
    /// The order of the turns that sew the shapes on the thickest spot too, with the areas reaching that much less.
    TurnsLess,
}

/// The share of its reach that an area keeps near a thick spot at first.
const HALF: f64 = 0.5;

/// What is given up in turn, until one plan sews at the limit or under it.
const STEPS: [Step; 6] = [Step::Fills, Step::Turns, Step::All, Step::Less(HALF), Step::Less(HALF / 2.0), Step::TurnsLess];

/// How many stitches a design sews at the most to be given up all of [`STEPS`] for. The largest of 160 photos sewn 90 mm
/// large has 33,475.
const LARGE: usize = 40_000;

/// What a larger design gives up in turn.
const STEPS_LARGE: [Step; 3] = [Step::Fills, Step::Less(HALF), Step::Less(HALF / 2.0)];

/// What a design of so many `stitches` gives up in turn.
fn steps(stitches: usize) -> &'static [Step] {
    if stitches > LARGE { &STEPS_LARGE } else { &STEPS }
}

impl Step {
    /// Whether the areas near a thick spot reach less far in this step.
    fn reaches_less(self) -> bool {
        matches!(self, Step::Less(_) | Step::TurnsLess)
    }
}

/// The least thick of `first`, the plan of a design whose turns are ordered whole, and the plans that `plan` makes of
/// it again, until one sews at `limit` fills or under it. Areas reach less only once giving up the order didn't do,
/// from what the first plan went by.
pub(super) fn thinner<'d>(first: Planned, limit: f64, again: &mut Again<'d>, mut plan: impl FnMut(&mut Again<'d>) -> Planned) -> PlanOutcome {
    let most = |planned: &Planned| planned.thickest.as_ref().map_or(0.0, |spot| spot.fills);
    let there = first.thickest.clone();
    let mut on = there.as_ref().map(|spot| spot.elements.clone()).unwrap_or_default();
    let (mut over, mut ordered) = (Vec::new(), true);
    let thick = most(&first);
    let stitches = first.outcome.plan.as_ref().map_or(0, |plan| plan.stats().stitches);
    let steps = steps(stitches);
    let (mut best, mut gave) = (first, None);
    for &step in steps {
        if most(&best) <= limit {
            break;
        }
        if step.reaches_less() && ordered {
            // Not on top of the orders given up: from the first plan's again.
            (again.thin, again.order.kept) = Default::default();
            (on, over) = there.clone().map(|spot| (spot.elements, spot.over)).unwrap_or_default();
            ordered = false;
        }
        match step {
            Step::Fills => again.thin.extend(on.iter().cloned()),
            Step::Turns | Step::TurnsLess => again.order.kept.extend(on.iter().cloned()),
            Step::All => again.order.kept.extend(best.outcome.plan.iter().flat_map(|plan| plan.elements.iter().cloned())),
            Step::Less(share) => {
                again.thin.extend(on.iter().cloned());
                again.order.thick = Some(Thick { spots: over.clone(), share });
            }
        }
        if step != Step::Fills {
            again.digitized = Default::default();
        }
        let next = plan(again);
        let Some(spot) = &next.thickest else { continue };
        on.clone_from(&spot.elements);
        // Spots that a plan again thickened are near ones too, beside those that it cured.
        over.extend_from_slice(&spot.over);
        // One whose areas reach less is also kept when it brings the design to the limit, by however little.
        if spot.fills < most(&best) - LESS || (step.reaches_less() && spot.fills <= limit) {
            (best, gave) = (next, Some(step));
        }
    }
    let thin = most(&best);
    let mut outcome = best.outcome;
    outcome.diagnostics.extend(gave.and_then(|step| said(step, thick, thin)));
    outcome.diagnostics.extend((thin > limit && steps.len() < STEPS.len()).then(|| said_large(stitches, thin)));
    outcome
}

/// What is said when the plan kept gave up more than how its fills are sewn, by its `step`: it would have sewn `thick`
/// fills on a spot and sews `thin`. `SC-I0907` says that the order of some turns was, or of all, and `SC-I0904` that
/// the areas reach less far there.
fn said(step: Step, thick: f64, thin: f64) -> Option<Diagnostic> {
    let threads = |which: &str| {
        let message = format!(
            "With each thread's shapes ordered together a spot of the design sews {thick:.2} fills, so {which} sewed the nearest shape next: {thin:.2} fills at the most, with more threads to cut."
        );
        Diagnostic::new(Code::AutoOrder, message)
    };
    let shapes = |how: &str| {
        let message = format!(
            "Where shapes reach under each other a spot of the design sews {thick:.2} fills, so near such spots they reach only {how}: {thin:.2} fills at the most."
        );
        Diagnostic::new(Code::AutoUnder, message)
    };
    match step {
        Step::Fills => None,
        Step::Turns => Some(threads("the threads that sew the shapes there")),
        Step::All => Some(threads("every thread")),
        Step::Less(share) if share >= HALF => Some(shapes("half as far")),
        Step::Less(_) => Some(shapes("a quarter as far")),
        Step::TurnsLess => Some(shapes("a quarter as far, and the threads that sew the shapes there sewed the nearest shape next")),
    }
}

/// `SC-I0907` for a design of so many `stitches` that it wasn't planned again in every way, and still sews `thin` fills on
/// a spot.
fn said_large(stitches: usize, thin: f64) -> Diagnostic {
    let message = format!(
        "The design has {stitches} stitches, more than {LARGE}, so it was planned again {} times to sew its thickest spot thinner, and not {} times: {thin:.2} fills at the most.",
        STEPS_LARGE.len(),
        STEPS.len()
    );
    Diagnostic::new(Code::AutoOrder, message)
}

/// Moves `spots` from where the plan has them, on the hoop, to where the design is drawn: the pen's first point is
/// `drawn` there and `fitted` on the hoop, where the design is turned by `turn`.
pub(super) fn drawn(spots: &mut [Point], (drawn, fitted): (Point, Point), turn: Turn) {
    let Some(back) = Turn::new(-turn.degrees()) else { return };
    let Some(pen) = back.apply(fitted) else { return };
    for spot in spots {
        let moved = back.apply(*spot).and_then(|at| Point::new(at.x() - pen.x() + drawn.x(), at.y() - pen.y() + drawn.y()).ok());
        *spot = moved.unwrap_or(*spot);
    }
}

#[cfg(test)]
mod tests;
