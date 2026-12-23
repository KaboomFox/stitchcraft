//! A design whose turns are ordered whole that sews too thick is planned again (`REQ-AUTO-243`).
//!
//! Ordering a thread's turn whole (`auto_tour`, `REQ-AUTO-240`) moves where each fill starts and ends, and what
//! reaches under what. On most photos no spot gets thicker for it. On a few one does, past the warning's limit,
//! and thickness comes before threads to cut. So a design that sews above the limit is planned again, up to 3
//! times, each time giving up a little more of the new order where the thickest spot lies ([`Step`]), until one
//! plan sews at the limit or under it. The least thick plan is kept, and `SC-I0907` says when it is one that gave
//! up an order.
//!
//! **What isn't done twice.** Most of a photo's planning goes into where its areas meet and into generating them,
//! and a plan again changes few of them. What became of each area is kept (`auto::Again`), and so is each element
//! as it was generated ([`Made`]), for the next plan to take where nothing it goes by has changed. A step that only
//! asks fills to be sewn otherwise keeps what digitizing made of the design.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Code, Diagnostic, ElementId};

use super::Planned;
use crate::PlanOutcome;
use crate::auto::{self, Sewing};
use crate::design::Element;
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

/// Each element of the plans before as it was generated, by its id: with what it was generated from, and whether it
/// was asked to sew the least thick way.
#[derive(Default)]
pub(super) struct Made(BTreeMap<ElementId, (Element, Neighbours, bool, Generation)>);

impl Made {
    /// `element` between `neighbours` as it was generated before, or as `generate` does now, kept for the next time.
    pub(super) fn once<E>(
        &mut self,
        element: &Element,
        neighbours: &Neighbours,
        asked: bool,
        generate: impl FnOnce() -> Result<Generation, E>,
    ) -> Result<Generation, E> {
        if let Some((of, beside, thin, made)) = self.0.get(&element.id)
            && (of, beside, *thin) == (element, neighbours, asked)
        {
            return Ok(made.clone());
        }
        let made = generate()?;
        self.0.insert(element.id.clone(), (element.clone(), neighbours.clone(), asked, made.clone()));
        Ok(made)
    }
}

/// What a plan again gives up of the new order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// Nothing: the fills on the thickest spot are sewn the least thick way.
    Fills,
    /// The order of the turns that sew the shapes on it.
    Turns,
    /// The order of every turn.
    All,
}

/// The least thick of `first`, the plan of a design whose turns are ordered whole, and the plans that `plan` makes of
/// it again, until one sews at `limit` fills or under it.
pub(super) fn thinner<'d>(first: Planned, limit: f64, again: &mut Again<'d>, mut plan: impl FnMut(&mut Again<'d>) -> Planned) -> PlanOutcome {
    let most = |planned: &Planned| planned.thickest.as_ref().map_or(0.0, |spot| spot.fills);
    let mut on = first.thickest.as_ref().map(|spot| spot.elements.clone()).unwrap_or_default();
    let thick = most(&first);
    let (mut best, mut gave) = (first, None);
    for step in [Step::Fills, Step::Turns, Step::All] {
        if most(&best) <= limit {
            break;
        }
        match step {
            Step::Fills => again.thin.extend(on.iter().cloned()),
            Step::Turns => again.order.kept.extend(on.iter().cloned()),
            Step::All => again.order.kept.extend(best.outcome.plan.iter().flat_map(|plan| plan.elements.iter().cloned())),
        }
        if step != Step::Fills {
            again.digitized = Default::default();
        }
        let next = plan(again);
        let Some(spot) = &next.thickest else { continue };
        on.clone_from(&spot.elements);
        if spot.fills < most(&best) - LESS {
            (best, gave) = (next, Some(step));
        }
    }
    let thin = most(&best);
    let mut outcome = best.outcome;
    outcome.diagnostics.extend(gave.filter(|step| *step != Step::Fills).map(|step| said(step, thick, thin)));
    outcome
}

/// `SC-I0907` when the design gave up the order of some turns, or of all: it would have sewn `thick` fills on a spot
/// and sews `thin`.
fn said(step: Step, thick: f64, thin: f64) -> Diagnostic {
    let which = if step == Step::Turns { "the threads that sew the shapes there" } else { "every thread" };
    let message = format!(
        "With each thread's shapes ordered together a spot of the design sews {thick:.2} fills, so {which} sewed the nearest shape next: {thin:.2} fills at the most, with more threads to cut."
    );
    Diagnostic::new(Code::AutoOrder, message)
}

#[cfg(test)]
mod tests;
