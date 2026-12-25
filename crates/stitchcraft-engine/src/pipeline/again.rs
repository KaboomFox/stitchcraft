//! A design whose turns are ordered whole that sews too thick is planned again (`REQ-AUTO-243` to `REQ-AUTO-245`; this
//! branch is an experiment on M13.113's finding that large photos stay above 4 fills).
//!
//! **What it aims at.** The warning's limit less a margin (`auto::thick::aim`), since the measure's grid of half a
//! millimetre reads up to 0.65 fills less than there is between its places.
//!
//! **What is given up** ([`STEPS`]). First nothing: the fills on the thickest spot are sewn the least thick way. Then the
//! areas near its thick spots reach less far under the others, half, a quarter and at last none, and only there
//! (`auto::neighbours`' `under::near`). The threads' order stays: giving it up cost threads to cut and cured 2 of 49
//! plans, which reaching less cures too.
//!
//! **Asked again.** A large fill that changes near a spot crosses itself elsewhere, so a plan again has new thick spots.
//! They are near ones too from then on, and the same step converges where one round left a spot over the limit.
//!
//! **What isn't done twice.** An area away from the spots is taken as the first plan had it, and one near them is taken
//! again only round them. An element that hasn't changed keeps its stitches. So a plan again costs a third to a half of
//! what it did.
//!
//! **A large design** (`REQ-AUTO-245`). A plan again of [`LARGE`] stitches still costs up to 10 seconds. So one that is at
//! the warning's limit already, or under it, is planned no more than [`TRIES`] times again to come nearer the aim.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Code, Diagnostic, ElementId, Point};

use super::Planned;
use crate::PlanOutcome;
use crate::auto::thick::aim;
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

/// What each element was generated as, by its id.
#[derive(Default)]
pub(super) struct Made {
    /// In each plan before, with what it was generated from, and whether it was asked to sew the least thick way.
    all: BTreeMap<ElementId, Vec<(Element, Neighbours, bool, Generation)>>,
    /// In the plan being made, or the last one made.
    last: BTreeMap<ElementId, (Element, bool, Generation)>,
    /// In the plan that the one being made goes on from: an element that hasn't changed since keeps its stitches, wherever
    /// the one before it now ends. Else each change would move the starts of all that its thread sews after it.
    from: BTreeMap<ElementId, (Element, bool, Generation)>,
}

impl Made {
    /// `element` between `neighbours` as it was generated before, or as `generate` does now, kept for the next time. In a plan
    /// again `generate` is told what the element was last generated as, unless it is `asked` to sew the least thick way: one
    /// on a thick spot has to look for another.
    pub(super) fn once<E>(
        &mut self,
        element: &Element,
        neighbours: &Neighbours,
        asked: bool,
        generate: impl FnOnce(Option<&Generation>) -> Result<Generation, E>,
    ) -> Result<Generation, E> {
        let same = |(of, thin, _): &&(Element, bool, Generation)| of == element && *thin == asked;
        let made = if let Some((.., made)) = self.from.get(&element.id).filter(same) {
            made.clone()
        } else {
            let before = self.all.entry(element.id.clone()).or_default();
            if let Some((.., made)) = before.iter().find(|(of, beside, thin, _)| (of, beside, *thin) == (element, neighbours, asked)) {
                made.clone()
            } else {
                let told = before.iter().rev().find(|(.., thin, _)| !self.from.is_empty() && !*thin && !asked);
                let made = generate(told.map(|(.., made)| made))?;
                before.push((element.clone(), neighbours.clone(), asked, made.clone()));
                made
            }
        };
        self.last.insert(element.id.clone(), (element.clone(), asked, made.clone()));
        Ok(made)
    }

    /// The next plan goes on from the last one made.
    fn go_on(&mut self) {
        self.from.clone_from(&self.last);
    }
}

/// What a plan again gives up.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// Nothing: the fills on the thickest spot are sewn the least thick way.
    Fills,
    /// All but this share of what the areas reach under others near every spot found too thick so far.
    Less(f64),
}

/// The share of its reach that an area keeps near a thick spot at first.
const HALF: f64 = 0.5;

/// What is given up in turn, until one plan sews at the limit or under it. The last ones are the same but for the spots:
/// a large fill that changes near one crosses itself elsewhere, and that spot is a near one from then on.
const STEPS: [Step; 6] = [Step::Fills, Step::Less(HALF), Step::Less(HALF / 2.0), Step::Less(0.0), Step::Less(0.0), Step::Less(0.0)];

/// How many stitches make a design large. The largest of 121 photos sewn 90 mm large has 37,756, and 31 of those as large as
/// the hoop have more than this.
const LARGE: usize = 60_000;

/// How many times a large design is planned again at the most once it sews at the warning's limit or under it.
const TRIES: usize = 2;

/// The least thick of `first`, the plan of a design whose turns are ordered whole, and the plans that `plan` makes of
/// it again, until one sews as thin as is aimed at under the warning's `limit`. The first 2 go on from the first plan, and
/// each after them from the one before.
pub(super) fn thinner<'d>(first: Planned, limit: f64, again: &mut Again<'d>, mut plan: impl FnMut(&mut Again<'d>) -> Planned) -> PlanOutcome {
    let most = |planned: &Planned| planned.thickest.as_ref().map_or(0.0, |spot| spot.fills);
    let Some(there) = first.thickest.clone() else { return first.outcome };
    let (mut on, mut over, thick) = (there.elements.clone(), there.over.clone(), there.fills);
    let large = first.outcome.plan.as_ref().is_some_and(|plan| plan.stats().stitches > LARGE);
    let (mut best, mut gave, mut less) = (first, None, false);
    for (made, step) in STEPS.into_iter().enumerate() {
        let enough = if large && made >= TRIES { limit } else { aim(limit) };
        if most(&best) <= enough {
            break;
        }
        let reaches_less = step != Step::Fills;
        if reaches_less && !less {
            (again.thin, on, over) = (BTreeSet::new(), there.elements.clone(), there.over.clone());
        } else {
            again.made.go_on();
        }
        less = reaches_less;
        again.thin.extend(on.iter().cloned());
        if let Step::Less(share) = step {
            again.order.thick = Some(Thick { spots: over.clone(), share });
            again.digitized = Default::default();
        }
        let next = plan(again);
        let Some(spot) = &next.thickest else { continue };
        on.clone_from(&spot.elements);
        // Spots that a plan again thickened are near ones too, beside those that it cured.
        over.extend_from_slice(&spot.over);
        // One whose areas reach less is also kept when it brings the design to the limit, by however little.
        if spot.fills < most(&best) - LESS || (reaches_less && spot.fills <= aim(limit)) {
            (best, gave) = (next, Some(step));
        }
    }
    let thin = most(&best);
    let mut outcome = best.outcome;
    outcome.diagnostics.extend(gave.and_then(|step| said(step, thick, thin)));
    outcome
}

/// `SC-I0904` when the plan kept is one whose areas reach less far near its thick spots, by its `step`: it would have sewn
/// `thick` fills on a spot and sews `thin`.
fn said(step: Step, thick: f64, thin: f64) -> Option<Diagnostic> {
    let how = match step {
        Step::Fills => return None,
        Step::Less(share) if share >= HALF => "reach only half as far",
        Step::Less(share) if share > 0.0 => "reach only a quarter as far",
        Step::Less(_) => "only meet",
    };
    let message = format!(
        "Where shapes reach under each other a spot of the design sews {thick:.2} fills, so near such spots they {how}: {thin:.2} fills at the most."
    );
    Some(Diagnostic::new(Code::AutoUnder, message))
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
