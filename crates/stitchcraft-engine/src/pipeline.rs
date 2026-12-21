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

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Meter, Point};
use stitchcraft_params::Family;
use stitchcraft_plan::{MachineProfile, StitchPlan};

use crate::assemble::{Assembled, assemble_routed};
use crate::auto::cap::{Pull, Pullable};
use crate::auto::glyphs::{Framed, Placing, Planner, last, moved};
use crate::auto::thick::Pulls;
use crate::auto::{Sewing, sewing, thick};
use crate::check;
use crate::design::{Design, Element, Frame, Lettered};
use crate::finalize::{Finalized, fitted};
use crate::generate::layered::{Layered, underlay};
use crate::generate::{Generated, Generation, approach, generate_with};
use crate::generators::pull::PullParams;
use crate::generators::satin::SatinParams;
use crate::generators::{Approach, Layer, Neighbours};
use crate::moves::Routing;
use crate::names::Names;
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
}

/// The stitch plan for `design`, sewn on the machine `profile` describes. Each element has `budget`'s
/// work to itself, and the stitches the elements before it left; assembling and finalizing have the work
/// once more, and the design `budget`'s stitches.
pub fn plan(design: &Design, profile: &MachineProfile, budget: &Budget) -> PlanOutcome {
    let outcome = plan_guarded(design, profile, budget);
    // EXPERIMENT (x/jump-threads): `SC_X_DUMP=FILE` writes the plan's needle points with their kinds and roles,
    // for the measures of the experiment; it changes nothing of the plan.
    if let (Ok(path), Some(plan)) = (std::env::var("SC_X_DUMP"), outcome.plan.as_ref()) {
        let mut text = String::from("block,x,y,kind,role,element\n");
        for (b, block) in plan.blocks.iter().enumerate() {
            for stitch in &block.stitches {
                let element = stitch.origin.element.map_or(-1, |element| i64::try_from(element.index()).unwrap_or(-1));
                text.push_str(&format!("{b},{:.4},{:.4},{:?},{:?},{element}\n", stitch.at.x(), stitch.at.y(), stitch.kind, stitch.origin.role));
            }
        }
        let _ = std::fs::write(path, text);
    }
    outcome
}

/// EXPERIMENT (x/jump-threads): [`plan`] with the thickness guard.
fn plan_guarded(design: &Design, profile: &MachineProfile, budget: &Budget) -> PlanOutcome {
    let toured = plan_once(design, profile, budget);
    if !(crate::xp::on("order") || crate::xp::on("hide") || crate::xp::on("stop")) {
        return toured;
    }
    // EXPERIMENT (x/jump-threads): thickness comes before jump threads. The order moves where the needle enters
    // each shape, and with it where a fill's sections meet and its gap rows lie, and which locks the last pass
    // can take: a spot can sew thicker for it. The design is planned as main plans it too, and main's plan is
    // kept where the switch's sews thicker, as the machine file will be read, by more than 0.05 fills.
    let main = crate::xp::as_main(|| plan_once(design, profile, budget));
    let thickest = |outcome: &PlanOutcome| {
        let mut plan = outcome.plan.clone()?;
        for block in &mut plan.blocks {
            for stitch in &mut block.stitches {
                if let Some((x, y)) = stitch.at.to_tenths() {
                    stitch.at = Point::from_tenths(x, y);
                }
            }
        }
        let measured = stitchcraft_plan::thickness::Thickness::of(&plan, &mut budget.meter()).ok()??;
        Some(measured.most(stitchcraft_plan::thickness::Measure::Fills).value)
    };
    // And main's plan is kept where the switch's leaves a longer jump thread showing, or more of them in all
    // (`xp_jumps`): the order is a guess, and main's is sometimes the better one.
    let shows = |outcome: &PlanOutcome| outcome.plan.as_ref().and_then(|plan| crate::xp_jumps::uncovered(plan, &mut budget.meter()));
    let why = match ((thickest(&toured), thickest(&main)), (shows(&toured), shows(&main))) {
        ((Some(new), Some(was)), _) if new > was + 0.2 => Some(format!("sews {new:.2} fills at its thickest, main's {was:.2}")),
        (_, (Some(new), Some(was))) if new.0 > was.0 || new.1 > was.1 => Some(format!(
            "leaves jump threads showing {:.1} mm at the longest and {:.1} mm in all, main's {:.1} and {:.1}",
            new.0, new.1, was.0, was.1
        )),
        _ => None,
    };
    match why {
        Some(why) => {
            let mut main = main;
            main.diagnostics.push(Diagnostic::new(Code::AutoOrder, format!("EXPERIMENT: the switch's plan {why}: main's plan is kept.")));
            main
        }
        None => toured,
    }
}

/// [`plan`] once (main's planning).
fn plan_once(design: &Design, profile: &MachineProfile, budget: &Budget) -> PlanOutcome {
    let (outcome, once, thickest) = planned(design, profile, budget, false);
    // Thickness comes before threading: a design threaded once that sews too thick is planned again with each
    // line after the fills it borders (`REQ-AUTO-189`), unless it sews within its tolerance (`REQ-AUTO-215`).
    match once.zip(thickest) {
        Some(((limit, tolerance), most)) => thick::under(outcome, (limit, tolerance, most), || {
            let (outcome, _, thickest) = planned(design, profile, budget, true);
            (outcome, thickest)
        }),
        None => outcome,
    }
}

/// [`plan`] once, each line after the fills it borders when `strict` (`REQ-AUTO-189`); the warning's limit of
/// thickness and the tolerance above it (`REQ-AUTO-215`), in fills, when automatic digitizing threaded each
/// thread once in an order that the strict rules wouldn't allow; and the plan's thickest spot, in fills, as the
/// cap at the end of planning measured it.
/// Each glyph of a font file is routed inside it, alone, where its own setting asks (`decide`, `REQ-FONT-050`), and
/// a glyph of a text is digitized the least thick way, read alone (`decide::thickest`, `REQ-FONT-062`).
fn planned(design: &Design, profile: &MachineProfile, budget: &Budget, strict: bool) -> (PlanOutcome, Option<(f64, f64)>, Option<f64>) {
    let route = |one: &Design, sewn: Sewing<'static>| decide::decided(one, sewn, profile, budget);
    let read = |one: &Design, sewn: &Sewing<'static>| decide::thickest(one, sewn, profile, budget);
    let sewn = sewing(design, budget, strict, Some(&Planner { route: &route, read: &read }));
    from_sewing(design, sewn, profile, budget)
}

/// [`planned`] from what automatic digitizing made of `design`, `sewn`.
pub(crate) fn from_sewing(
    design: &Design,
    sewn: Sewing<'_>,
    profile: &MachineProfile,
    budget: &Budget,
) -> (PlanOutcome, Option<(f64, f64)>, Option<f64>) {
    let Sewing { elements, mut diagnostics, base, made, limits, leaning, once, framed, .. } = sewn;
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
    // EXPERIMENT (x/jump-threads): the thread the last element generated ends in.
    let mut last_colour: Option<stitchcraft_plan::Rgb> = None;
    let mut left = budget.max_stitches;
    // The elements of a run between their underlay and their top, by their places.
    let mut held: BTreeMap<usize, Layered> = BTreeMap::new();
    // The glyph whose elements are being generated, in its frame, and its needle there (`REQ-FONT-047`).
    let mut glyph: Option<(&Frame, Option<Point>)> = None;
    for (i, step) in steps.iter().enumerate() {
        let Some(element) = elements.get(step.element) else { continue };
        let after = steps.get(i + 1).and_then(|next| elements.get(next.element));
        let placing = framed.placings.get(&element.id);
        // A glyph's element is generated in its frame, with the neighbours it has alone: none before the glyph
        // and none after it, wherever it stands.
        let (element, neighbours) = match placing {
            Some(placing) => {
                let within = glyph.filter(|(frame, _)| **frame == placing.frame).and_then(|(_, needle)| needle);
                glyph = Some((&placing.frame, within));
                let next = after.and_then(|next| framed.placings.get(&next.id)).filter(|next| next.frame == placing.frame);
                // EXPERIMENT (x/jump-threads, `SC_X_JUMPS=order`): a glyph's last element ends toward the next glyph,
                // the right of its own outline in its frame, the reading direction: the same wherever it stands.
                let next = match next {
                    Some(_) => offer(i + 1, true),
                    None if crate::xp::on("order") => onward(&placing.frame),
                    None => None,
                };
                (&placing.local, Neighbours { needle: within, next })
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
        // EXPERIMENT (x/jump-threads, `SC_X_JUMPS=order`): the first element after a thread change, whose thread
        // was just cut, starts where it ends nearest the next element of its thread.
        let fresh = crate::xp::on("order")
            && step.layer == Layer::Whole
            && placing.is_none()
            && changes.is_empty()
            && made.contains(&element.id)
            && last_colour.is_none_or(|colour| crate::generate::colours(element).first() != Some(&colour))
            && after.is_some_and(|next| crate::generate::colours(next).first() == crate::generate::colours(element).last());
        let generation = match step.layer {
            Layer::Whole if fresh => fresh_start(whole, &design.settings, profile, &neighbours, budget, left),
            Layer::Whole | Layer::Base => generate_with(whole, &design.settings, profile, &neighbours, budget, &mut meter),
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
                return (PlanOutcome { plan: None, diagnostics, names }, None, None);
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
        if sewn.is_some() {
            last_colour = crate::generate::colours(element).last().copied().or(last_colour);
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
            let column = Pullable { shares, spacing: satin.zigzag_spacing_mm.get(), knots: crate::auto::knots(&element.params) };
            (satin.short_stitch_distance_mm.get() <= 0.0).then(|| (element.id.clone(), column))
        })
        .collect();
    let names = named(design, (&elements, &base, &generated), profile, budget, &mut diagnostics);
    let mut meter = budget.meter();
    // Where shapes sewn later cover the way between 2 elements that digitizing made, the needle runs under
    // them and leaves no jump thread (`REQ-AUTO-053`).
    let mut routing = Routing::of(&generated, &made, budget);
    // EXPERIMENT (x/jump-threads, `SC_X_JUMPS=stop`): on a machine that cuts only at thread changes and stops,
    // assembly runs once to find the jumps left uncovered, and again with a stop before the longest.
    let stopping = crate::xp::on("stop") && profile.trims == stitchcraft_plan::TrimSupport::None;
    let mut assembled = if stopping {
        if let Some(routing) = routing.as_mut() {
            routing.stops = Some(crate::moves::Stops::of_environment());
        }
        assemble_routed(&generated, &design.settings, routing.as_mut(), &mut meter)
    } else {
        Ok(None)
    };
    if stopping && let Some(chosen) = routing.as_ref().and_then(|routing| routing.stops.as_ref()).map(crate::moves::Stops::choose) {
        if !chosen.is_empty() {
            let count = chosen.len();
            let mut again = Routing::of(&generated, &made, budget);
            if let Some(routing) = again.as_mut() {
                routing.stops = Some(crate::moves::Stops { chosen, ..crate::moves::Stops::of_environment() });
            }
            meter = budget.meter();
            assembled = assemble_routed(&generated, &design.settings, again.as_mut(), &mut meter);
            routing = again;
            diagnostics.push(Diagnostic::new(
                Code::AutoRunsLeft,
                format!("EXPERIMENT: {count} stops in the same thread, where the machine cuts the thread, before the longest jumps left uncovered."),
            ));
        }
    }
    let assembled = if stopping { assembled } else { assemble_routed(&generated, &design.settings, routing.as_mut(), &mut meter) };
    let finished = assembled.and_then(|assembled| match assembled {
        Some(Assembled { plan, warnings, shortest }) => {
            diagnostics.extend(warnings);
            fitted(plan, profile, &design.settings, &shortest, &mut meter).map(Some)
        }
        None => Ok(None),
    });
    diagnostics.extend(routing.and_then(|routing| routing.said(budget)));
    // The thickest spot of the plan, as the cap at the end of planning measures it.
    let mut thickest = None;
    let plan = match finished {
        Ok(Some(Finalized { plan, diagnostics: said })) => {
            diagnostics.extend(said);
            // A design digitized automatically is thinned where a spot sews above the cap (`REQ-AUTO-074`),
            // told where it sews thick (`SC-W0913`), and is written.
            let cap = |plan: &mut StitchPlan| match &limits {
                Some(held) if reach.is_empty() => thick::measured(plan, held, (&names, &leaning), budget),
                Some(held) => {
                    let (said, most) =
                        thick::finished(plan, held, (&base, &reach, &columns, &lettering, &pulls), profile, (&names, &leaning), budget);
                    thickest = most;
                    said
                }
                None => Vec::new(),
            };
            let asked = check::asked(generated.iter().map(|(element, sewn)| (&element.id, sewn)));
            plan.and_then(|plan| after_finalize(plan, cap, profile, &asked, &mut diagnostics))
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
    (PlanOutcome { plan, diagnostics, names }, once, thickest)
}

/// EXPERIMENT (x/jump-threads): the point a glyph's last element ends toward, in its frame: the middle of the
/// right side of the box round its outline, toward the glyph set after it.
fn onward(frame: &Frame) -> Option<Approach> {
    let points: Vec<Point> = frame.outline().points().collect();
    let right = points.iter().map(|p| p.x()).fold(f64::NEG_INFINITY, f64::max);
    let (low, high) = points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.y()), hi.max(p.y())));
    Point::new(right, (low + high) / 2.0).ok().map(Approach::Point)
}

/// EXPERIMENT (x/jump-threads, `SC_X_JUMPS=order`): `element` generated as [`generate_with`] does, and again
/// from the point of what the next element offers nearest the element's middle, and the one that ends nearer
/// what the next element offers kept (the first unless the second ends more than 0.5 mm nearer). The thread was
/// cut at the thread change before it, so where it starts costs nothing. Each with `left` stitches.
fn fresh_start(
    element: &Element,
    settings: &crate::design::DesignSettings,
    profile: &MachineProfile,
    neighbours: &Neighbours,
    budget: &Budget,
    left: u32,
) -> Result<Generation, Vec<Diagnostic>> {
    let mut meter = Budget { max_stitches: left, ..*budget }.meter();
    let first = generate_with(element, settings, profile, neighbours, budget, &mut meter)?;
    let Some(next) = neighbours.next.as_ref() else { return Ok(first) };
    let points: Vec<Point> = element.shape.path().points().collect();
    let low = |of: fn(Point) -> f64| points.iter().copied().map(of).fold(f64::INFINITY, f64::min);
    let high = |of: fn(Point) -> f64| points.iter().copied().map(of).fold(f64::NEG_INFINITY, f64::max);
    let Ok(middle) = Point::new((low(Point::x) + high(Point::x)) / 2.0, (low(Point::y) + high(Point::y)) / 2.0) else { return Ok(first) };
    // From the point offered nearest its middle (a ring or an area then starts and ends by it), and from each end
    // of its path (an open line or column then runs away from it, toward the other).
    let ends_of = element.shape.path().subpaths.first().map(|subpath| subpath.start).into_iter().chain(points.last().copied());
    let tried: Vec<Point> = aimed(next, middle).into_iter().chain(ends_of).collect();
    let ends = |generation: &Generation| last(generation.generated.as_ref()).map_or(f64::INFINITY, |end| to_approach(end, next));
    let mut best = (ends(&first) - 0.5, first);
    for aim in tried {
        let mut meter = Budget { max_stitches: left, ..*budget }.meter();
        let Ok(other) = generate_with(element, settings, profile, &Neighbours { needle: Some(aim), next: neighbours.next.clone() }, budget, &mut meter)
        else {
            continue;
        };
        let reach = ends(&other);
        if reach < best.0 {
            best = (reach - 0.5, other);
        }
    }
    Ok(best.1)
}

/// EXPERIMENT: the point of what `approach` offers nearest `at`: its point, or the nearest of its points.
fn aimed(approach: &Approach, at: Point) -> Option<Point> {
    let nearest = |points: &mut dyn Iterator<Item = Point>| points.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
    match approach {
        Approach::Point(point) => Some(*point),
        Approach::Shape(lines) => nearest(&mut lines.iter().flatten().copied()),
        Approach::Area(parts) => nearest(&mut parts.iter().flat_map(|part| part.rings().flatten().copied().collect::<Vec<_>>())),
    }
}

/// EXPERIMENT: how far `at` lies from what `approach` offers: 0 inside an area it offers.
fn to_approach(at: Point, approach: &Approach) -> f64 {
    let to_line = |line: &[Point]| {
        line.windows(2).filter_map(|pair| Some(segment(at, *pair.first()?, *pair.last()?))).fold(
            line.first().map_or(f64::INFINITY, |p| p.distance(at)),
            f64::min,
        )
    };
    match approach {
        Approach::Point(point) => point.distance(at),
        Approach::Shape(lines) => lines.iter().map(|line| to_line(line)).fold(f64::INFINITY, f64::min),
        Approach::Area(parts) => {
            if parts.iter().any(|part| part.covers(at)) {
                0.0
            } else {
                parts.iter().flat_map(|part| part.rings().map(to_line).collect::<Vec<_>>()).fold(f64::INFINITY, f64::min)
            }
        }
    }
}

/// EXPERIMENT: the distance from `p` to the segment from `a` to `b`.
fn segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
    let length = dx * dx + dy * dy;
    let along = if length > 0.0 { (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (a.x() + along * dx - p.x(), a.y() + along * dy - p.y());
    (x * x + y * y).sqrt()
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

mod decide;
mod ends;

#[cfg(test)]
mod tests;
