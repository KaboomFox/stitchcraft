//! Each glyph of a font file routed inside it, decided alone (M15.8, `REQ-FONT-050` and `REQ-FONT-051`;
//! `docs/src/design/fonts.md` › Routing inside a glyph).
//!
//! **Why.** A glyph's route is known to sew better than its digitized stitches only from a plan of it: its
//! runs lay thread, and the thickness of a plan says where that is too much (`glyphs::guard`). Planning the
//! whole text again for each try would multiply its cost, so each glyph is planned alone, as the sample report
//! plans it, at most [`TRIES`] times routed, and the decision is kept for each later use of the same glyph
//! (`glyphs::decided`). The text is then planned once.
//!
//! **The rule.** A glyph is planned as digitized first. One without a jump inside it keeps its stitches
//! exactly. Else it is planned routed: the runs the thickness refuses take another way, looked for in the
//! first try, or are left out, and the glyph is planned again until nothing more is refused. The route is
//! kept when it jumps fewer times than the digitized stitches, has no more spots at the cap's level, and
//! reaches the warning's limit only where those did; else the glyph sews as digitized, and where its route
//! jumped fewer times `SC-W1131` says why it keeps its jumps.

use std::collections::BTreeSet;

use stitchcraft_core::{Budget, Diagnostic, ElementId, Point};
use stitchcraft_plan::MachineProfile;

use super::{Planned, planned};
use crate::auto::glyphs::decided::{self, Decided, Decision, Routed};
use crate::auto::glyphs::{Inside, Ways, kept, lower_left};
use crate::auto::rules;
use crate::design::{Design, Element, Lettered};

/// How many times at most a glyph is planned routed. The first try looks for another way for each run the
/// thickness refuses, the second measures those ways and leaves out what is still refused, and the third
/// measures what leaving out changed, as a run left out can leave a jump that assembly turns into a run.
/// Pieces still refused after it are left out without another planning, and a glyph whose route ends
/// thicker than its digitized stitches sews as digitized.
pub(crate) const TRIES: usize = 3;

/// The decision for each glyph of `design`, planned for `profile`, each planning within `budget`; the
/// planning of the design itself when it is one glyph alone, which needs no other, with what `SC-W1131`
/// says of it; and `SC-E0004` when telling the glyphs apart needs more work than `budget` allows, the glyphs
/// not decided then sewing as digitized.
pub(super) fn decided(design: &Design, profile: &MachineProfile, budget: &Budget) -> (Decided, Option<Planned>, Option<Diagnostic>) {
    let mut decided = Decided::default();
    let mut whole = None;
    let alone = design.elements().len() == 1;
    let mut meter = budget.meter();
    for glyph in design.elements().iter().filter(|element| element.automatic && element.lettered == Some(Lettered::Glyph)) {
        let at = lower_left(glyph);
        let key = at.map(|at| decided::key(glyph, at));
        // Each glyph charges its key's length: the work of telling it from those decided before.
        if let Err(exhausted) = meter.charge(key.as_ref().map_or(1, |key| u64::try_from(key.len()).unwrap_or(u64::MAX))) {
            return (decided, whole, Some(exhausted.diagnostic(budget, Some(glyph.id.clone()))));
        }
        if let Some(known) = key.as_deref().and_then(|key| decided.known(key)) {
            decided.assign(glyph.id.clone(), known);
            continue;
        }
        let routes = rules(&glyph.params).is_some_and(|rules| rules.auto_glyph_route);
        let (decision, planned) = match (routes, at, design.with_elements(vec![glyph.clone()])) {
            (true, Some(at), Ok(one)) => tried(&one, (glyph, at), profile, budget),
            _ => (Decision::Digitized, None),
        };
        if alone {
            whole = planned.map(|mut planned| {
                planned.outcome.diagnostics.extend(decided::said(&glyph.id, &decision, true));
                planned
            });
        }
        let at = decided.add(key, decision);
        decided.assign(glyph.id.clone(), at);
    }
    (decided, whole, None)
}

/// The decision for `glyph`, whose lower left is `at`, planned alone in `one` as the module's docs say; and
/// the planning that sews as decided, when one did.
fn tried(one: &Design, (glyph, at): (&Element, Point), profile: &MachineProfile, budget: &Budget) -> (Decision, Option<Planned>) {
    let first = planned(one, profile, budget, false, (Inside::Tried(&Ways::new()), false));
    let ids = [glyph.id.clone()];
    let sewn = |planned: &Planned, limits| {
        let plan = planned.outcome.plan.as_ref()?;
        kept::measured(plan, &ids, limits, &mut budget.meter()).ok()?.get(&glyph.id).copied()
    };
    let Some((limits, before)) = first.verdict.limits.and_then(|limits| Some((limits, sewn(&first, limits)?))) else {
        return (Decision::Digitized, Some(first));
    };
    if before.jumps == 0 {
        return (Decision::Digitized, Some(first));
    }
    let mut ways = Ways { routed: BTreeSet::from([glyph.id.clone()]), ..Ways::new() };
    let mut tries = 0;
    let (last, pending) = loop {
        tries += 1;
        let mut last = planned(one, profile, budget, false, (Inside::Tried(&ways), tries == 1));
        let refused = std::mem::take(&mut last.verdict.ways);
        if refused.is_empty() || tries >= TRIES {
            break (last, refused);
        }
        ways.extend(refused);
    };
    let (Some(routed), Some(after)) = (last.tried.get(&glyph.id), sewn(&last, limits)) else { return (Decision::Digitized, Some(first)) };
    if after.jumps >= before.jumps {
        return (Decision::Digitized, Some(first));
    }
    if !after.better_than(&before, limits) {
        return (Decision::Kept { jumps: before.jumps }, Some(first));
    }
    let left_out: BTreeSet<&ElementId> = last.joins.iter().filter(|join| pending.dropped.contains(&join.key)).map(|join| &join.id).collect();
    let made = routed.made.iter().filter(|element| !left_out.contains(&element.id)).cloned().collect();
    let refused = ways.dropped.len() + pending.dropped.len();
    let routed = Routed { glyph: glyph.id.clone(), at, digitized: routed.digitized.clone(), made, refused };
    (Decision::Routed(Box::new(routed)), pending.is_empty().then_some(last))
}
