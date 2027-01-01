//! The engine's entry point: a design to a stitch plan.
//!
//! Design: `docs/src/design/engine-pipeline.md`. Every host calls [`plan`] — the command line with an SVG
//! file's design, the VectorCraft plug-in with a document's — so every host gets the same stitches for the
//! same design (`docs/src/design/architecture.md` › Hosts). It generates each element, assembles them,
//! fits the plan to the machine and checks it: a plan that comes back can be written as it is.
//!
//! The shapes without settings that the host marked automatic are digitized first ([`crate::auto`]): each
//! becomes the elements its width calls for, with the settings that say so, and from there on is sewn as
//! any element is. The elements are put in the order they sew there too: automatic elements, and every
//! element of a design that asks for its threads sorted, in an order with few thread changes.
//!
//! Then the runs of underlays first are found, in that order ([`crate::underlays_first`]): each element of
//! a run with an underlay is sewn as 2 layers, its underlay in the run's first pass and its top in the
//! second, from one reading of it ([`crate::generate::layered`]). Every other element is one step, whole.
//!
//! Steps are generated in sewing order, each with its neighbours (`REQ-GEN-003`,
//! `docs/src/design/adr/0014-generators-see-their-neighbours.md`): the last needle point of the steps
//! before it that sew any, and what the next step's element offers to end near. Each is given the stitches
//! the ones before it left (`REQ-GEN-004`), and one that needs more ends planning there: the design needs
//! more stitches than it may have, so no plan could come of it, and making the rest would only fill memory.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Meter, Point};
use stitchcraft_params::Family;
use stitchcraft_plan::{MachineProfile, StitchPlan, TrimSupport, invariants};

use crate::applique;
use crate::assemble::{Assembled, assemble_routed};
use crate::auto::cap::{Pull, Pullable};
use crate::auto::feet::ways;
use crate::auto::glyphs::{Framed, Placing, Planner, last, moved};
use crate::auto::thick::Pulls;
use crate::auto::thick::Thickest;
use crate::auto::{self, Sewing, Stopped, cut_from, sewing_again, thick};
use crate::baste;
use crate::check;
use crate::design::{Design, Element, Frame, Lettered};
use crate::finalize::{Finalized, fitted};
use crate::generate::layered::{Layered, underlay};
use crate::generate::{Generated, Generation, approach, generate_with};
use crate::generators::pull::PullParams;
use crate::generators::satin::SatinParams;
use crate::generators::tatami::{ONWARD, ROWS_ORDER};
use crate::generators::{Approach, Layer, Neighbours};
use crate::laid::Laid;
use crate::moves::Routing;
use crate::names::Names;
use crate::stops;
use again::Again;

use crate::underlays_first::{Candidate, Step, alone, steps};

/// What planning a design gives.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanOutcome {
    /// The plan, fitted to the machine and checked; `None` when it cannot be sewn, as the diagnostics
    /// say.
    pub plan: Option<StitchPlan>,
    /// What was changed, left out or wrong, element by element, each naming its element when it has
    /// one, and its shape's name when that has one.
    pub diagnostics: Vec<Diagnostic>,
    /// The design's shapes, each automatic one without a name named, and each placed in the plan's sewing
    /// order (`REQ-AUTO-125`, [`crate::names`]); none when planning ran out of work before they were.
    pub names: Names,
    /// Where the design lies in the hoop (`REQ-ASM-011`); none without a plan.
    pub laid: Option<Laid>,
}

/// The stitch plan for `design`, sewn on the machine `profile` describes. Each element has `budget`'s
/// work to itself, and the stitches the elements before it left; assembling and finalizing have the work
/// once more, and the design `budget`'s stitches.
pub fn plan(design: &Design, profile: &MachineProfile, budget: &Budget) -> PlanOutcome {
    finished(design, profile, budget, |design| planned_again(design, profile, budget, Again::default()))
}

/// What `planned` gives of `design` with each border that asks for it made into an appliqué ([`crate::applique`]), what is said of them first, and
/// round it the basting line it asks for.
fn finished(design: &Design, profile: &MachineProfile, budget: &Budget, planned: impl FnOnce(&Design) -> PlanOutcome) -> PlanOutcome {
    let bare = without_basting(design);
    let (expanded, said) = applique::expanded(&bare, budget);
    let mut outcome = planned(&expanded);
    outcome.diagnostics.splice(0..0, said);
    if design.settings.basting { basted(outcome, profile) } else { outcome }
}

/// `design` without its basting line. A design is planned several times on the way to its plan, and the line goes round it once.
fn without_basting(design: &Design) -> Cow<'_, Design> {
    let mut bare = Cow::Borrowed(design);
    if design.settings.basting {
        bare.to_mut().settings.basting = false;
    }
    bare
}

/// `outcome` with a basting line round its plan. The plan is checked with it, as every plan that is returned is.
fn basted(mut outcome: PlanOutcome, profile: &MachineProfile) -> PlanOutcome {
    if let Some(plan) = outcome.plan.take() {
        let (plan, said) = baste::basted(plan, profile, Point::ORIGIN);
        outcome.diagnostics.extend(said);
        let broken = invariants::check(&plan, profile);
        outcome.diagnostics.extend(broken.iter().map(invariants::Violation::diagnostic));
        outcome.plan = broken.is_empty().then_some(plan);
    }
    outcome
}

/// How a caller does 2 pieces of work that don't need each other. A library crate starts no thread of its own.
pub trait Two {
    /// What `here` and `aside` give, and nothing for an `aside` that wasn't done. `here` is done on this thread, and before `aside` when they aren't done at once.
    fn both<A, B: Send>(&self, here: impl FnOnce() -> A, aside: impl FnOnce() -> B + Send) -> (A, Option<B>);
}

/// One after the other, on the caller's thread.
#[derive(Clone, Copy, Debug)]
pub struct InTurn;

impl Two for InTurn {
    fn both<A, B: Send>(&self, here: impl FnOnce() -> A, aside: impl FnOnce() -> B + Send) -> (A, Option<B>) {
        let first = here();
        (first, Some(aside()))
    }
}

/// [`plan`], and where the loose thread of its jumps shows, planned a second time with the details sewn before the area round them:
/// the one that shows less is the plan (`REQ-AUTO-274`). It costs up to twice the work.
pub fn plan_tidy(design: &Design, profile: &MachineProfile, budget: &Budget, two: &impl Two) -> PlanOutcome {
    finished(design, profile, budget, |design| tidy::tidier(|| plan(design, profile, budget), design, profile, budget, two))
}

/// [`plan_tidy`], unless the design is ordered in more than `most` thread changes: the error is that order, and nothing of it is
/// sewn, which is most of the work. Only a design whose threads' turns are ordered whole (`auto_tour`) stops there. For a
/// caller that lays such a design otherwise (`REQ-CLI-035`), or gives a few of its areas another thread (`REQ-CLI-036`).
pub fn plan_within(design: &Design, profile: &MachineProfile, budget: &Budget, most: usize, two: &impl Two) -> Result<PlanOutcome, Stopped> {
    let (basting, bare) = (design.settings.basting, without_basting(design));
    let (design, said) = applique::expanded(&bare, budget);
    let design = design.as_ref();
    let mut again = Again::default();
    again.order.most = Some(most);
    let sewn = digitized(design, profile, budget, false, &mut again.order);
    if let Some(stopped) = again.order.stopped {
        return Err(stopped);
    }
    again.order.most = None;
    again.digitized = [Some(sewn), None];
    let mut outcome = tidy::tidier(|| planned_again(design, profile, budget, again), design, profile, budget, two);
    outcome.diagnostics.splice(0..0, said);
    Ok(if basting { basted(outcome, profile) } else { outcome })
}

/// [`plan`] by what is known of the design, `again`.
fn planned_again<'d>(design: &'d Design, profile: &MachineProfile, budget: &Budget, mut again: Again<'d>) -> PlanOutcome {
    let first = in_order(design, profile, budget, &mut again);
    thinned(design, profile, budget, first, again)
}

/// `design` planned once, and with each line after the fills it borders where that is better, by what is known of it, `again`.
fn in_order<'d>(design: &'d Design, profile: &MachineProfile, budget: &Budget, again: &mut Again<'d>) -> Planned {
    let first = planned(design, profile, budget, false, again);
    let most = most_strictly(first.outcome.plan.as_ref().map_or(0, |plan| plan.stats().color_changes));
    threaded(first, |again| strictly(design, profile, budget, most, again), again)
}

/// [`plan`] from `first`, the design planned [`in_order`], and what that found, `again`: planned again for thinner spots, where it
/// has thick ones.
fn thinned<'d>(design: &'d Design, profile: &MachineProfile, budget: &Budget, first: Planned, mut again: Again<'d>) -> PlanOutcome {
    // Thickness comes before threads to cut too: a design whose turns are ordered whole that sews too thick is
    // planned again with less of that order (`REQ-AUTO-243`). Those plans aren't weighed against strict ones too: the
    // strict order of the first was no thinner, or it would be kept.
    match first.whole {
        Some(limit) => again::thinner(first, limit, &mut again, |again| {
            let next = planned(design, profile, budget, false, again);
            threaded(next, |_| None, again)
        }),
        None => first.outcome,
    }
}

/// The most thread changes a photo is planned with where another way to sew it takes fewer: each is a rethread by hand on a
/// machine with one needle.
pub const MOST_CHANGES: usize = 9;

/// The most thread changes that a design may take with each line after the fills it borders, when it takes `changes`
/// without: any number when those are more than [`MOST_CHANGES`] already.
fn most_strictly(changes: usize) -> Option<usize> {
    (changes <= MOST_CHANGES).then_some(MOST_CHANGES)
}

/// [`planned`] with each line after the fills it borders, by what planning the design before found, `again`; nothing when
/// each thread's turn is ordered whole and that order takes more than `most` thread changes (`REQ-AUTO-246`).
fn strictly<'d>(design: &'d Design, profile: &MachineProfile, budget: &Budget, most: Option<usize>, again: &mut Again<'d>) -> Option<Planned> {
    again.order.most = most;
    let sewn = digitized(design, profile, budget, true, &mut again.order);
    again.order.most = None;
    if again.order.stopped.take().is_some() {
        return None;
    }
    again.digitized = [again.digitized[0].take(), Some(sewn)];
    Some(planned(design, profile, budget, true, again))
}

/// A design planned.
pub(crate) struct Planned {
    /// What planning gives of it.
    pub(crate) outcome: PlanOutcome,
    /// The warning's limit of thickness and the tolerance above it (`REQ-AUTO-215`), in fills, when automatic
    /// digitizing threaded each thread once in an order that the strict rules wouldn't allow.
    once: Option<(f64, f64)>,
    /// The warning's limit, when each thread's turn is ordered whole (`auto_tour`).
    whole: Option<f64>,
    /// The plan's thickest spot, as the cap at the end of planning measured it.
    thickest: Option<Thickest>,
}

/// `first`, a design planned with each thread threaded once where the shapes allow it, where that sews thin enough, and
/// else what `strictly` plans of it by what planning it before found, `again`; `first` all the same when that gives none.
fn threaded<'d>(first: Planned, strictly: impl FnOnce(&mut Again<'d>) -> Option<Planned>, again: &mut Again<'d>) -> Planned {
    let Planned { outcome, once, whole, thickest } = first;
    // Thickness comes before threading: a design threaded once that sews too thick is planned again with each
    // line after the fills it borders (`REQ-AUTO-189`), unless it sews within its tolerance (`REQ-AUTO-215`).
    let mut thinner = None;
    let outcome = match once.zip(thickest.as_ref()) {
        Some(((limit, tolerance), most)) => thick::under(outcome, (limit, tolerance, most.fills), || {
            let strict = strictly(again)?;
            let most = strict.thickest.as_ref()?.fills;
            thinner = strict.thickest;
            Some((strict.outcome, most))
        }),
        None => outcome,
    };
    let thickest = kept(&outcome, thickest, thinner);
    Planned { outcome, once, whole, thickest }
}

/// The thickest spot of the plan `outcome` keeps: `strictly`, the second plan's, where `SC-W0927` says that it is the
/// one that sews, and else `first`.
fn kept(outcome: &PlanOutcome, first: Option<Thickest>, strictly: Option<Thickest>) -> Option<Thickest> {
    if outcome.diagnostics.iter().any(|said| said.code == Code::AutoThreadedForThickness) { strictly } else { first }
}

/// [`plan`] once, each line after the fills it borders when `strict` (`REQ-AUTO-189`), by what planning the design
/// before found, `again`.
fn planned<'d>(design: &'d Design, profile: &MachineProfile, budget: &Budget, strict: bool, again: &mut Again<'d>) -> Planned {
    let known = again.digitized.get_mut(usize::from(strict)).and_then(Option::take);
    let sewn = known.unwrap_or_else(|| digitized(design, profile, budget, strict, &mut again.order));
    if let Some(kept) = again.digitized.get_mut(usize::from(strict)).filter(|_| sewn.whole.is_some()) {
        *kept = Some(sewn.clone());
    }
    from_sewing(design, sewn, profile, budget, again)
}

/// What automatic digitizing makes of `design`, each line after the fills it borders when `strict`, by what planning the
/// design before found, `again`.
/// Each glyph of a font file is routed inside it, alone, where its own setting asks (`decide`, `REQ-FONT-050`), and
/// a glyph of a text is digitized the least thick way, read alone (`decide::thickest`, `REQ-FONT-062`).
fn digitized<'d>(design: &'d Design, profile: &MachineProfile, budget: &Budget, strict: bool, again: &mut auto::Again) -> Sewing<'d> {
    // A glyph's trial plans count its jumps, and a stop before one would hide it: they are planned as for a machine
    // that cuts its jumps, which gets no stops (`REQ-AUTO-231`).
    let trial = MachineProfile { trims: TrimSupport::Command, ..*profile };
    again.cuts = cut_from(profile);
    let route = |one: &Design, sewn: Sewing<'static>| decide::decided(one, sewn, &trial, budget);
    let read = |one: &Design, sewn: &Sewing<'static>| decide::thickest(one, sewn, &trial, budget);
    sewing_again(design, budget, strict, Some(&Planner { route: &route, read: &read }), again)
}

/// [`planned`] from what automatic digitizing made of `design`, `sewn`, by what planning it before found, `again`.
pub(crate) fn from_sewing(design: &Design, sewn: Sewing<'_>, profile: &MachineProfile, budget: &Budget, again: &mut Again<'_>) -> Planned {
    let Sewing { mut elements, mut diagnostics, base, made, limits, leaning, once, whole: told, framed, feet: tied, .. } = sewn;
    // Where the letters of the design's texts are joined, each mark before its letter (`REQ-FONT-071`).
    let mut feet = ways(&elements, &framed, &|element| at_foot::area(element, &design.settings, budget), budget);
    if !feet.order.is_empty() {
        elements = feet.order.iter().filter_map(|&at| elements.get(at).cloned()).collect::<Vec<_>>().into();
    }
    // And how the marks of a picture's letters are reached (`REQ-AUTO-256`).
    feet = feet.with(tied);
    let ordered = limits.as_ref().filter(|_| told.is_some()).map(|held| held.limits.warn_fills);
    let once = limits.as_ref().zip(once).map(|(held, tolerance)| (held.limits.warn_fills, tolerance));
    let candidates: Vec<Candidate> = elements.iter().map(|element| Candidate::of(element, &design.settings)).collect();
    let (steps, lone) = steps(&candidates);
    diagnostics.extend(lone.into_iter().filter_map(|(k, why)| elements.get(k).map(|element| alone(element, why))));
    // Whether the order may choose the ends of the element of the step at a place (`REQ-AUTO-223`): one that
    // digitizing made, or a glyph's, sewn whole.
    let may = |at: usize| {
        let step = steps.get(at).filter(|step| step.layer == Layer::Whole);
        step.and_then(|step| elements.get(step.element))
            .is_some_and(|element| made.contains(&element.id) || framed.placings.contains_key(&element.id))
    };
    // The elements sewn another way than their settings say, by their steps' places, which the plan records as
    // sewn.
    let turned: Vec<OnceCell<Element>> = steps.iter().map(|_| OnceCell::new()).collect();
    // What the element of the step at a place offers the element before it, as it is or, a glyph's, in its
    // frame (`local`): read once for the step before it and for the run of columns before it.
    let offered: Vec<[OnceCell<Option<Approach>>; 2]> = steps.iter().map(|_| [OnceCell::new(), OnceCell::new()]).collect();
    let offer = |at: usize, local: bool| -> Option<Approach> {
        let element = elements.get(steps.get(at)?.element)?;
        let element = if local { &framed.placings.get(&element.id)?.local } else { element };
        offered.get(at)?.get(usize::from(local))?.get_or_init(|| approach(element, &design.settings, budget)).clone()
    };
    // The run of open columns being sewn, which the step at each of its places plans again from the needle.
    let mut run: Option<ends::Run> = None;
    // Choosing the columns' ends has the work budget once for the whole design, and stops where it runs out.
    let mut choosing = Some(budget.meter());
    let mut generated: Vec<(&Element, Generated)> = Vec::new();
    let mut needle = None;
    let mut left = budget.max_stitches;
    // The elements of a run between their underlay and their top, by their places.
    let mut held: BTreeMap<usize, Layered> = BTreeMap::new();
    // The glyph whose elements are being generated, in its frame, and its needle there (`REQ-FONT-047`).
    let mut glyph: Option<(&Frame, Option<Point>)> = None;
    // The thickness cap that a letter's piece sewn as rows is read against when it chooses its way.
    let cap = limits.or_else(thick::by_default).map(|held| held.cap);
    // What planning a letter's pieces sewn as rows found, for the pieces like them.
    let mut rows_planned = rows_way::Planned::default();
    for (i, step) in steps.iter().enumerate() {
        let Some(element) = elements.get(step.element) else { continue };
        let after = steps.get(i + 1).and_then(|next| elements.get(next.element));
        let placing = framed.placings.get(&element.id);
        // A glyph's element is generated in its frame, with the neighbours it has alone: none before the glyph
        // and none after it, wherever it stands.
        // A letter's piece sewn as rows onward also knows the letters beside it (`rows_way`).
        let mut sides: Option<rows_way::Sides> = None;
        let id = &element.id;
        let (element, neighbours) = match placing {
            Some(placing) => {
                let within = glyph.filter(|(frame, _)| **frame == placing.frame).and_then(|(_, needle)| needle);
                glyph = Some((&placing.frame, within));
                let next = after.and_then(|next| framed.placings.get(&next.id)).filter(|next| next.frame == placing.frame);
                let alone = Neighbours { needle: within, next: next.and_then(|_| offer(i + 1, true)) };
                if placing.local.params.get(ROWS_ORDER) == Some(ONWARD) && step.layer == Layer::Whole {
                    let into = |at: Point| placing.frame.local(at);
                    let beside = Neighbours {
                        needle: within.or_else(|| needle.map(into)),
                        next: match next {
                            Some(_) => alone.next.clone(),
                            None => offer(i + 1, false).map(|approach| approach.mapped(into)),
                        },
                    };
                    sides = Some(rows_way::Sides { alone: alone.clone(), beside });
                }
                (&placing.local, alone)
            }
            None => {
                glyph = None;
                (element, Neighbours { needle, next: after.and_then(|_| offer(i + 1, false)) })
            }
        };
        // A run of open columns sews from the ends the order chooses over the whole run (`REQ-AUTO-223`), a
        // glyph's in its frame, planned at its first column.
        let mut changes = Vec::new();
        if let Some(meter) = choosing.as_mut() {
            let order = Order { elements: &elements, steps: &steps, framed: &framed, may: &may, offer: &offer, design };
            match order.chosen(i, placing, neighbours.needle, &mut run, meter) {
                Ok(chosen) => changes = chosen,
                Err(_) => {
                    choosing = None;
                    diagnostics.extend(elements.get(step.element).map(|element| ends::left(&element.id, budget.max_work)));
                }
            }
        }
        // The plan records the design's element, turned as it is sewn.
        let recorded = elements.get(step.element).unwrap_or(element);
        let recorded = match turned.get(i).filter(|_| !changes.is_empty()) {
            Some(cell) => cell.get_or_init(|| with(recorded, &changes)),
            None => recorded,
        };
        let sewn_as = (!changes.is_empty()).then(|| with(element, &changes));
        // Only an element sewn whole is turned.
        let whole = sewn_as.as_ref().unwrap_or(element);
        let mut meter = Budget { max_stitches: left, ..*budget }.meter();
        let generation = match step.layer {
            Layer::Whole if let (Some(sides), Some(cap), Some(placing)) = (&sides, cap, placing) => {
                let piece = (whole, id, &placing.frame);
                at_foot::chosen(piece, (&design.settings, profile, budget), left, (sides, cap), &mut rows_planned, &mut feet)
            }
            // In a design whose turns are ordered whole, a fill that lays too much of its own thread on a spot sews
            // from elsewhere (`REQ-AUTO-242`), and what was generated before for the same place is taken again.
            Layer::Whole if let Some(told) = &told => {
                let asked = again.thin.contains(&whole.id);
                again.made.once(whole, &neighbours, asked, |before| {
                    let first = generate_with(whole, &design.settings, profile, &neighbours, budget, &mut meter)?;
                    let free = made.contains(&whole.id) && calm::free(whole, told);
                    Ok(if free { calm::calmed(first, whole, (&design.settings, profile, budget), &neighbours, (left, asked, before)) } else { first })
                })
            }
            Layer::Whole | Layer::Base | Layer::Kept => generate_with(whole, &design.settings, profile, &neighbours, budget, &mut meter),
            Layer::Underlay => underlay(element, &design.settings, profile, &neighbours, budget, meter).map(|(generation, layered)| {
                held.extend(layered.map(|layered| (step.element, layered)));
                generation
            }),
            // An element skipped at its underlay sews nothing more.
            Layer::Top => held
                .remove(&step.element)
                .map_or(Ok(Generation { generated: None, diagnostics: Vec::new() }), |layered| layered.top(&neighbours, budget, left)),
        };
        // A glyph's stitches are moved from its frame into the design.
        let generation = generation.map(|generation| match (placing, &mut glyph) {
            (Some(placing), Some((_, within))) => {
                *within = last(generation.generated.as_ref()).or(*within);
                moved(generation, &placing.frame)
            }
            _ => generation,
        });
        let element = recorded;
        let Generation { generated: sewn, diagnostics: said } = match generation {
            Ok(generation) => generation,
            Err(said) => {
                diagnostics.extend(said);
                let names = named(design, (&elements, &base, &generated), profile, budget, &mut diagnostics);
                return Planned { outcome: PlanOutcome { plan: None, diagnostics, names, laid: None }, once: None, whole: None, thickest: None };
            }
        };
        // A top whose work ran out skips its element: its underlay is left out too, and its stitches come back.
        if step.layer == Layer::Top && sewn.is_none() {
            let underlay = generated.iter().position(|(sewing, layer)| sewing.id == element.id && layer.layer == Layer::Underlay);
            let given = underlay.map(|at| generated.remove(at).1.groups.iter().map(Vec::len).sum::<usize>()).unwrap_or(0);
            left = left.saturating_add(u32::try_from(given).unwrap_or(u32::MAX));
        }
        // What a skipped element made before it stopped counts for nothing.
        let made = sewn.as_ref().map_or(0, |sewn| sewn.groups.iter().map(Vec::len).sum::<usize>());
        left = left.saturating_sub(u32::try_from(made).unwrap_or(u32::MAX));
        diagnostics.extend(said);
        needle = last(sewn.as_ref()).or(needle);
        // A letter of a picture that doesn't end at its place isn't joined to the next one's mark (`REQ-AUTO-256`).
        if placing.is_none() {
            at_foot::ended(element, needle, budget, &mut feet);
        }
        // Every stitch of the base layer is underlay, its top rows too (`REQ-AUTO-028`).
        let layer = |sewn: Generated| if base.contains(&element.id) { Generated { layer: Layer::Base, ..sewn } } else { sewn };
        generated.extend(sewn.map(|sewn| (element, layer(sewn))));
    }
    // The lettering that digitizing placed is in the cap's reach, as the elements it made are (`REQ-AUTO-119`).
    // A design with lettering is measured, by the rules' default limits when no automatic shape sets them,
    // and one with nothing in the cap's reach only measured (`REQ-AUTO-124`).
    let reach: BTreeSet<ElementId> = made
        .iter()
        .cloned()
        .chain(elements.iter().filter(|element| element.lettered == Some(Lettered::Digitized)).map(|element| element.id.clone()))
        .collect();
    let limits = limits.or_else(|| if elements.iter().any(|element| element.lettered.is_some()) { thick::by_default() } else { None });
    // The satin columns in the cap's reach: it leaves their top stitches as they are (`REQ-AUTO-112`). Those of
    // the lettering are pulled in by their own pull compensation (`REQ-AUTO-121`).
    let satins = || generated.iter().filter(|(element, sewn)| sewn.stitch_type.family() == Family::Satin && reach.contains(&element.id));
    let columns: BTreeSet<ElementId> = satins().map(|(element, _)| element.id.clone()).collect();
    let lettering: BTreeMap<ElementId, Pull> = satins()
        .filter(|(element, _)| element.lettered == Some(Lettered::Digitized))
        .filter_map(|(element, _)| Some((element.id.clone(), Pull::of(&PullParams::from_set(&element.params).ok()?.params))))
        .collect();
    // The columns that move no needle point in as they are made, but lettering's: the cap pulls their crowded
    // points in where a spot sews above the warning's limit, by their insets (`REQ-AUTO-171`), and with
    // `auto_short_stitches` `knots` at tight turns and under later shapes below it (`REQ-AUTO-195`).
    let pulls: Pulls = satins()
        .filter(|(element, _)| element.lettered.is_none())
        .filter_map(|(element, _)| {
            let satin = SatinParams::from_set(&element.params).ok()?.params;
            let shares = satin.short_stitch_inset.iter().map(|percent| percent / 100.0).collect();
            let column =
                Pullable { shares, spacing: satin.zigzag_spacing_mm.get(), knots: crate::auto::knots(&element.params), closed: satin.closed_bends };
            (satin.short_stitch_distance_mm.get() <= 0.0).then(|| (element.id.clone(), column))
        })
        .collect();
    let names = named(design, (&elements, &base, &generated), profile, budget, &mut diagnostics);
    let mut meter = budget.meter();
    // Where shapes sewn later cover the way between 2 elements that digitizing made, the needle runs under
    // them and leaves no jump thread (`REQ-AUTO-053`).
    // A glyph's elements: those placed by its frame, and all of a glyph planned alone.
    let alone = design.elements().iter().all(|element| matches!(element.lettered, Some(Lettered::Glyph(_))));
    let glyphs = || if alone { made.clone() } else { framed.placings.keys().cloned().collect() };
    let mut routing = Routing::of(&generated, &made, budget).map(|routing| routing.joining(&feet).beside(glyphs()));
    let mut pen = None;
    let finished = assemble_routed(&generated, &design.settings, routing.as_mut(), &mut meter).and_then(|assembled| match assembled {
        Some(Assembled { plan, warnings, shortest }) => {
            diagnostics.extend(warnings);
            pen = plan.stitches().next().map(|stitch| stitch.at);
            fitted(plan, profile, &design.settings, &shortest, &mut meter).map(Some)
        }
        None => Ok(None),
    });
    diagnostics.extend(routing.and_then(|routing| routing.said(budget)));
    // The thickest spot of the plan, as the cap at the end of planning measures it.
    let mut thickest = None;
    let mut laid = None;
    let plan = match finished {
        Ok(Some(Finalized { plan, diagnostics: said })) => {
            diagnostics.extend(said);
            // A design digitized automatically is thinned where a spot sews above the cap (`REQ-AUTO-074`),
            // told where it sews thick (`SC-W0913`), and is written.
            let mut cap = |plan: &mut StitchPlan| match &limits {
                Some(held) if reach.is_empty() => thick::measured(plan, held, (&names, &leaning), budget),
                Some(held) => {
                    let (said, most) =
                        thick::finished(plan, held, (&base, &reach, &columns, &lettering, &pulls), profile, (&names, &leaning), budget);
                    thickest = most;
                    said
                }
                None => Vec::new(),
            };
            // Then a stop goes before the longest jump threads left, where the machine cuts no jump (`REQ-AUTO-231`).
            let finish = |plan: &mut StitchPlan| {
                let mut said = cap(plan);
                said.extend(limits.as_ref().and_then(|held| stops::added(plan, held, &reach, &names, profile, budget)));
                said
            };
            let fitted_pen = plan.as_ref().and_then(|plan| plan.stitches().next()).map(|stitch| stitch.at);
            let asked = check::asked(generated.iter().map(|(element, sewn)| (&element.id, sewn)));
            let plan = plan.and_then(|plan| after_finalize(plan, finish, profile, &asked, &mut diagnostics));
            laid = pen.zip(fitted_pen).map(|(drawn, fitted)| Laid::new(drawn, fitted, design.settings.rotate_on_export));
            // Its thick spots are looked for where the design is drawn.
            if let Some((spot, laid)) = thickest.as_mut().zip(laid) {
                again::drawn(&mut spot.over, laid);
            }
            plan
        }
        Ok(None) => {
            let message = "The design has nothing to stitch: it has no elements, or every one was skipped.";
            diagnostics.push(Diagnostic::new(Code::NothingToStitch, message));
            None
        }
        Err(exhausted) => {
            diagnostics.push(exhausted.diagnostic(budget, None));
            None
        }
    };
    names.tell(&mut diagnostics);
    let laid = laid.filter(|_| plan.is_some());
    Planned { outcome: PlanOutcome { plan, diagnostics, names, laid }, once, whole: ordered, thickest }
}

/// `plan`, finalized, through the stages that come after finalize, `cap` (on an automatic design the
/// thinning pass and the cap, which take needle points out), and then the check of the plan that is
/// returned ([`check`]): a plan that breaks it is not returned, and `diagnostics` gets its `SC-E0009`.
pub(crate) fn after_finalize(
    mut plan: StitchPlan,
    cap: impl FnOnce(&mut StitchPlan) -> Vec<Diagnostic>,
    profile: &MachineProfile,
    asked: &BTreeMap<ElementId, (bool, bool)>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<StitchPlan> {
    diagnostics.extend(cap(&mut plan));
    check::checked(plan, profile, asked).map_err(|said| diagnostics.extend(said)).ok()
}

/// The shapes of `design` named (`REQ-AUTO-125`) by how `elements`, the elements as they are generated, sew
/// them, but for the base layer's pieces, `base`; their threads named by `profile`'s palette, and each
/// placed by the first of the `generated` steps that sews it. Naming has `budget`'s work, and one that needs
/// more names nothing: `diagnostics` then says so.
fn named(
    design: &Design,
    (elements, base, generated): (&[Element], &[ElementId], &[(&Element, Generated)]),
    profile: &MachineProfile,
    budget: &Budget,
    diagnostics: &mut Vec<Diagnostic>,
) -> Names {
    let order: Vec<&ElementId> = generated.iter().map(|(element, _)| &element.id).collect();
    Names::given(design, (elements, base, &order), profile.palette.palette(), &mut budget.meter()).unwrap_or_else(|exhausted| {
        diagnostics.push(exhausted.diagnostic(budget, None));
        Names::default()
    })
}

/// What the order reads to choose a run of open columns' ends (`REQ-AUTO-223`): the design's elements as
/// digitizing made them, the steps they are sewn in, the glyphs' frames, whether the order `may` choose the
/// ends of the element of the step at a place, what it `offer`s as it is, or in its glyph's frame, and the
/// design.
struct Order<'a> {
    elements: &'a [Element],
    steps: &'a [Step],
    framed: &'a Framed,
    may: &'a dyn Fn(usize) -> bool,
    offer: &'a dyn Fn(usize, bool) -> Option<Approach>,
    design: &'a Design,
}

impl Order<'_> {
    /// The settings that sew the element of the step at `at`, in the glyph `placing` places when it is a
    /// glyph's, the needle at `needle`: those of the way the order chooses for it in the `run` of open columns
    /// it is one of, found at its first column. Empty when it sews as its settings say. Reading and weighing
    /// the ways costs `meter`.
    fn chosen(
        &self,
        at: usize,
        placing: Option<&Placing>,
        needle: Option<Point>,
        run: &mut Option<ends::Run>,
        meter: &mut Meter,
    ) -> Result<Vec<(&'static str, String)>, Exhausted> {
        if !run.as_ref().is_some_and(|run| run.holds(at)) {
            *run = if (self.may)(at) { self.run_from(at, placing, meter)? } else { None };
        }
        match run {
            Some(run) => run.way(at, needle, meter),
            None => Ok(Vec::new()),
        }
    }

    /// The run of open columns from the step at `first`: the steps after it while their elements' ends may be
    /// chosen and they are open columns, a glyph's of the same glyph, in its frame, `placing` it. It is weighed
    /// to what the element after it offers, in every way it may be sewn, or the glyph's advance; and from the
    /// needle, or the glyph's pen point. Reading the columns costs `meter`.
    fn run_from(&self, first: usize, placing: Option<&Placing>, meter: &mut Meter) -> Result<Option<ends::Run>, Exhausted> {
        let frame = placing.map(|placing| &placing.frame);
        // The element of the step at a place as it is generated: a glyph's in its frame, when it is of `frame`'s
        // glyph.
        let local = |at: usize| -> Option<&Element> {
            let element = self.elements.get(self.steps.get(at)?.element)?;
            match (self.framed.placings.get(&element.id), frame) {
                (Some(placing), Some(frame)) => (placing.frame == *frame).then_some(&placing.local),
                (None, None) => Some(element),
                _ => None,
            }
        };
        let mut columns = Vec::new();
        let mut at = first;
        while (self.may)(at)
            && let Some(element) = local(at)
            && let Some(column) = ends::Column::of(element, &self.design.settings, meter)?
        {
            columns.push(column);
            at += 1;
        }
        if columns.is_empty() {
            return Ok(None);
        }
        let next = match frame {
            Some(_) => local(at),
            None => self.steps.get(at).and_then(|step| self.elements.get(step.element)),
        };
        let next = match next {
            Some(next) => ends::offers(next, (self.may)(at), &self.design.settings, || (self.offer)(at, frame.is_some()), meter)?,
            None => Vec::new(),
        };
        Ok(Some(ends::Run::new(first, columns, next, frame.map_or([None, None], |frame| [Some(0.0), frame.advance()]), meter)?))
    }
}

/// `element` with each setting of `changes` set.
fn with(element: &Element, changes: &[(&'static str, String)]) -> Element {
    let mut params = element.params.clone();
    for (key, value) in changes {
        params.set(*key, value.as_str());
    }
    Element { params, ..element.clone() }
}

pub(crate) mod again;
mod at_foot;
mod calm;
mod decide;
mod ends;
mod rows_way;
mod tidy;

#[cfg(test)]
mod tests;
