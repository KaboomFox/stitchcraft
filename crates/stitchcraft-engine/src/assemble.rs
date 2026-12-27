//! Pipeline stage 4 (plan assembly): the elements' stitch groups joined, in the order the elements sew, into
//! one stitch plan, with the lock stitches, jumps, trims, stops and thread changes between them.
//!
//! Design: `docs/src/design/engine-pipeline.md` › Plan assembly. The needle sews straight on from one
//! group to the next only when nothing separates them: the same thread, a move no longer than the
//! collapse length (or the earlier element's `min_jump_stitch_length_mm`), no forced locks, no trim or
//! stop. Anything else ends the group with its tie-off and starts the next with a jump and its tie-in, as
//! `ties` allows ([`crate::locks`] sews them). That is where locks go, and the only place (`REQ-LCK-001`).
//!
//! **Several threads in one element** (M10.5). Each group is sewn in its own thread, which its generator
//! gives it ([`crate::generators::Colour`]), or else in its element's. The thread changes inside an element
//! as it changes between 2 elements, by colour, with the tie-off, the new colour block, the jump and the
//! tie-in (`REQ-ASM-006`). With the element's `trim_after` on, each colour block the generator ends is
//! trimmed after, as Ink/Stitch's plan trims after each colour of a tartan or a gradient, and the stop
//! comes only after the element's last group (`REQ-ASM-007`). The plan's first colour block takes the
//! thread of the first group sewn.
//!
//! **Underlays first** (M10.15). An element of a run is given as 2 layers, its underlay and its top, each in
//! its place in the run's passes ([`Layer`]), and each joined to what is before it as any 2 groups are. The
//! element is one element of the plan, whose stitches are in both places. Its underlay's stitches are tagged
//! underlay, and its trim and its stop come after its top stitches alone (`REQ-ASM-009`).
//!
//! The plan is built in the design's coordinates. Finalize moves it so the design's origin, or the centre
//! of its stitches, is at the hoop's centre (`REQ-ASM-005`), once it has left out the points the machine
//! cannot sew. What the machine cannot sew — a stitch too long or too short for it, a design too large for
//! the hoop — is finalize's to fix or report (M3.9).

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::units::at_least;
use stitchcraft_core::{Diagnostic, ElementId, Exhausted, Meter, Mm, Point};
use stitchcraft_params::StitchType;
use stitchcraft_plan::{ElementRef, PlanBuilder, Provenance, Role, StitchPlan, Thread};

use crate::design::{DesignSettings, Element};
use crate::generate::Generated;
use crate::generators::Layer;
use crate::locks::{Lock, tie_in, tie_off};
use crate::moves::Routing;

/// A design's stitch plan, before finalize, and what assembly says about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Assembled {
    /// The plan, in the design's coordinates: finalize moves it to the hoop's centre.
    pub plan: StitchPlan,
    /// What the locks changed or could not sew as set, each naming its element.
    pub warnings: Vec<Diagnostic>,
    /// Each element's shortest stitch, by its place in the plan's element table: the one its generator
    /// used, for finalize to hold its stitches to.
    pub shortest: Vec<Mm>,
}

/// The plan for the generated `elements`, in the order they sew, in a design with `settings`; `None` when no
/// element has a stitch. An element of a run of underlays first is there twice, its underlay and its top,
/// each where it sews. Every needle point costs a unit of work and a stitch from `meter`.
pub fn assemble(elements: &[(&Element, Generated)], settings: &DesignSettings, meter: &mut Meter) -> Result<Option<Assembled>, Exhausted> {
    assemble_routed(elements, settings, None, meter)
}

/// [`assemble`], with the moves between the groups that automatic digitizing made looked at by `routing`:
/// where shapes sewn later cover a way from one group to the next, the needle sews a run along it and
/// neither ties off nor jumps (`REQ-AUTO-053`).
pub(crate) fn assemble_routed(
    elements: &[(&Element, Generated)],
    settings: &DesignSettings,
    routing: Option<&mut Routing>,
    meter: &mut Meter,
) -> Result<Option<Assembled>, Exhausted> {
    let parts: Vec<(&Element, &Generated, Vec<Threaded>)> = elements
        .iter()
        .map(|(element, generated)| (*element, generated, threaded(element, generated)))
        .filter(|(_, _, groups)| !groups.is_empty())
        .collect();
    let Some(first) = parts.first().and_then(|(_, _, groups)| groups.first()) else { return Ok(None) };
    let mut assembly = Assembly {
        builder: PlanBuilder::new(first.thread.clone()),
        thread: first.thread.clone(),
        open: None,
        run: Vec::new(),
        laid: false,
        settings,
        warnings: Vec::new(),
        settings_said: BTreeSet::new(),
        routing,
        place: 0,
    };
    let mut shortest = Vec::with_capacity(parts.len());
    // Each element's reference, which both layers of an element of a run share.
    let mut references: BTreeMap<&ElementId, ElementRef> = BTreeMap::new();
    for (element, generated, groups) in &parts {
        let reference = match references.get(&element.id) {
            Some(&reference) => reference,
            None => {
                // Each element registered has a stitch, so the stitch budget runs out long before element
                // references do. `ok_or` takes a value: a closure here would never run, and coverage counts a
                // closure that never runs as an untested line.
                let reference = assembly.builder.element(element.id.clone()).ok().ok_or(Exhausted::Stitches)?;
                shortest.push(generated.min_stitch);
                references.insert(&element.id, reference);
                reference
            }
        };
        let role = if matches!(generated.layer, Layer::Underlay | Layer::Base) { Role::Underlay } else { Role::Top };
        for (index, group) in groups.iter().enumerate() {
            // A lettering column sewn whole sews its underlays first, in its first group, and they are tagged
            // so (`REQ-AUTO-120`). Other columns keep every stitch top, as the cap's rules were measured with.
            let underlay = if index == 0 && element.lettered.is_some() { generated.underlay_points } else { 0 };
            assembly.join(Group { element, generated, stitches: group.stitches, thread: group.thread, reference, role, underlay }, meter)?;
            // The trim after the element's last group is `after`'s, with its stop.
            if group.ends_block && generated.common.trim_after && index + 1 < groups.len() {
                reach!("REQ-ASM-007");
                assembly.trim(reference, meter)?;
            }
        }
        // An underlay's element sews its top later: its trim and its stop come after that.
        if generated.layer != Layer::Underlay {
            assembly.after(generated, reference, meter)?;
        }
    }
    assembly.tie_off(meter)?;
    let Assembly { builder, warnings, .. } = assembly;
    Ok(Some(Assembled { plan: builder.finish(), warnings, shortest }))
}

/// One of an element's groups that sews a stitch, with the thread it is sewn in and whether it ends a
/// colour block.
pub(crate) struct Threaded<'a> {
    pub(crate) stitches: &'a [Point],
    pub(crate) thread: &'a Thread,
    ends_block: bool,
}

/// The groups of `generated`, `element`'s, that sew a stitch, in their order: each in the thread its
/// generator gives it, or else in the element's, and ending a colour block when its generator says so
/// (`REQ-ASM-006`).
pub(crate) fn threaded<'a>(element: &'a Element, generated: &'a Generated) -> Vec<Threaded<'a>> {
    let colour = |index: usize| {
        let colour = generated.colours.get(index);
        if colour.is_some() {
            reach!("REQ-ASM-006");
        }
        colour
    };
    let groups = generated.groups.iter().enumerate().filter(|(_, stitches)| !stitches.is_empty());
    groups
        .map(|(index, stitches)| Threaded {
            stitches,
            thread: colour(index).and_then(|colour| colour.thread.as_ref()).unwrap_or(&element.thread),
            ends_block: colour(index).is_some_and(|colour| colour.ends_block),
        })
        .collect()
}

/// One group, with its element, the thread it is sewn in and the role of its stitches.
#[derive(Clone, Copy)]
struct Group<'a> {
    element: &'a Element,
    generated: &'a Generated,
    stitches: &'a [Point],
    thread: &'a Thread,
    reference: ElementRef,
    role: Role,
    /// How many of its first stitches are underlay, whatever its role.
    underlay: usize,
}

impl Generated {
    /// Whether the element's stitching gets a tie-in where the needle jumps to it, and a tie-off where a jump,
    /// trim, stop, thread change or the end follows it. Manual stitch gets neither unless locks are forced.
    /// Assembly places the locks by it, and the check of the returned plan (`crate::check`, `REQ-PLAN-008`)
    /// asks for them by it.
    ///
    /// A lock belongs to the run, the needle points sewn on from one group to the next with no cut between
    /// them. So a tie-off is made from the run's track, back from its last point, and a run that ends on a
    /// group of one needle point still has its tie-off (`REQ-LCK-001`). A tie-in is made from its group's
    /// track, the only one known where the needle lands.
    pub(crate) fn locks(&self) -> (bool, bool) {
        let common = &self.common;
        let by_hand = self.stitch_type == StitchType::ManualStitch && !common.force_lock_stitches;
        let tie_in = matches!(common.ties, "0" | "1") && !by_hand;
        let tie_off = (matches!(common.ties, "0" | "2") || common.force_lock_stitches) && !by_hand;
        (tie_in, tie_off)
    }
}

impl Group<'_> {
    /// The locks the group's element asks for ([`Generated::locks`]).
    fn locks(&self) -> (bool, bool) {
        self.generated.locks()
    }

    /// Whether the needle may sew straight on from this group to a point `distance` away: no forced
    /// locks, and no farther than the element's jump length ([`jump_length`](crate::common::CommonParams::jump_length)).
    fn sews_on(&self, distance: f64, settings: &DesignSettings) -> bool {
        let common = &self.generated.common;
        let limit = common.jump_length(settings.collapse_len);
        !common.force_lock_stitches && at_least(limit.get(), distance)
    }
}

/// The plan as it is built.
struct Assembly<'a, 'r, 'm> {
    builder: PlanBuilder,
    /// The thread of the block being sewn.
    thread: Thread,
    /// The group the needle is still sewing from, until a tie-off ends it.
    open: Option<Group<'a>>,
    /// The needle points of the run being sewn, from its tie-in or its first point: the track its tie-off
    /// is made from ([`Generated::locks`]).
    run: Vec<Point>,
    /// Whether the run being sewn has laid thread: 2 of its needle points differ.
    laid: bool,
    settings: &'a DesignSettings,
    warnings: Vec<Diagnostic>,
    /// The warnings about locks' settings kept so far, by element.
    settings_said: BTreeSet<(String, String)>,
    /// What looks at the moves between groups that automatic digitizing made, if it made any.
    routing: Option<&'r mut Routing<'m>>,
    /// How many groups are joined: the place of the next.
    place: usize,
}

impl<'a> Assembly<'a, '_, '_> {
    /// Sews `group`: straight on from the open group if nothing separates them, else after a jump. Between
    /// 2 groups of one thread, `routing` may have the needle sew a run in place of the jump or of the stitch
    /// ([`Routing::run`]).
    fn join(&mut self, group: Group<'a>, meter: &mut Meter) -> Result<(), Exhausted> {
        // Where a jump to a letter's mark lands on the letter, the way from there up to the mark (`REQ-FONT-071`).
        let mut climb = Vec::new();
        // Threads are compared by colour, as Ink/Stitch compares them: a name alone changes nothing.
        if group.thread.color != self.thread.color {
            reach!("REQ-ASM-001");
            self.tie_off(meter)?;
            self.thread = group.thread.clone();
            self.builder.change_thread(self.thread.clone());
        } else if let (Some(open), Some(&next)) = (self.open, group.stitches.first()) {
            reach!("REQ-ASM-002");
            let needle = self.builder.needle();
            // A run that has laid no thread yet, all its needle points at one place, got no tie-in where its
            // element asks for one: a lock needs a direction to lie along. It doesn't carry on into this
            // group, which starts a run of its own, with its tie-in.
            let untied = open.locks().0 && !self.laid;
            let sews_on = !untied && open.sews_on(needle.distance(next), self.settings);
            // Between groups that automatic digitizing made, a move longer than 1 mm is sewn on only where it
            // lies on their own stitches (`REQ-AUTO-053`).
            let sews_on = sews_on
                && self
                    .routing
                    .as_mut()
                    .is_none_or(|routing| routing.sewn([open.element, group.element], [needle, next], [open.stitches, group.stitches]));
            let run = match self.routing.as_mut() {
                Some(routing) if !untied && !open.generated.common.force_lock_stitches => {
                    routing.run(self.place, [open.element, group.element], [needle, next], group.thread.color, sews_on)
                }
                _ => None,
            };
            match run {
                Some(run) => {
                    // Experiment: a jump leads from each piece of the run to the next, each tied off and in.
                    let origin = Provenance::new(group.reference, Role::Travel);
                    for (at, piece) in run.iter().enumerate() {
                        // The jump to the element itself is made below, as any other.
                        if at > 0 && piece.is_empty() {
                            self.tie_off(meter)?;
                        }
                        if at > 0
                            && let Some(&first) = piece.first()
                        {
                            self.tie_off(meter)?;
                            let locks = if group.locks().0 { self.lock(tie_in(piece, &group.generated.common, meter)?, group) } else { Vec::new() };
                            self.builder.jump(locks.first().copied().unwrap_or(first), origin);
                            self.stitch(&locks, Provenance::new(group.reference, Role::Lock), meter)?;
                            self.open = Some(group);
                        }
                        self.stitch(piece, origin, meter)?;
                    }
                }
                None if sews_on => {}
                None => {
                    climb = self.routing.as_ref().map(|routing| routing.climbed([open.element, group.element])).unwrap_or_default();
                    self.tie_off(meter)?;
                }
            }
        }
        self.place += 1;
        let landed: Vec<Point> = climb.iter().chain(group.stitches).copied().collect();
        let tie_in = if self.open.is_none() && group.locks().0 {
            reach!("REQ-LCK-001");
            self.lock(tie_in(&landed, &group.generated.common, meter)?, group)
        } else {
            Vec::new()
        };
        if self.open.is_none()
            && let Some(&landing) = tie_in.first().or(landed.first())
        {
            self.builder.jump(landing, Provenance::new(group.reference, Role::Travel));
        }
        self.stitch(&tie_in, Provenance::new(group.reference, Role::Lock), meter)?;
        self.stitch(&climb, Provenance::new(group.reference, Role::Travel), meter)?;
        let (underlay, rest) = group.stitches.split_at(group.underlay.min(group.stitches.len()));
        self.stitch(underlay, Provenance::new(group.reference, Role::Underlay), meter)?;
        self.stitch(rest, Provenance::new(group.reference, group.role), meter)?;
        self.open = Some(group);
        Ok(())
    }

    /// The trim after a colour block of an element sewn in several threads, but its last: the open group's
    /// tie-off, then the trim (`REQ-ASM-007`).
    fn trim(&mut self, reference: ElementRef, meter: &mut Meter) -> Result<(), Exhausted> {
        self.tie_off(meter)?;
        self.builder.trim(Some(reference));
        Ok(())
    }

    /// After an element's last group: its trim and its stop, each after its tie-off, the stop after a jump
    /// to the design's stop position if it has one.
    fn after(&mut self, generated: &Generated, reference: ElementRef, meter: &mut Meter) -> Result<(), Exhausted> {
        let common = &generated.common;
        if common.trim_after || common.stop_after {
            reach!("REQ-ASM-003");
            self.tie_off(meter)?;
        }
        if common.trim_after {
            self.builder.trim(Some(reference));
        }
        if common.stop_after {
            if let Some(at) = self.settings.stop_position {
                self.builder.jump(at, Provenance::new(reference, Role::Travel));
            }
            self.builder.stop(Some(reference));
        }
        Ok(())
    }

    /// Ends the open group, with its tie-off if it gets one.
    fn tie_off(&mut self, meter: &mut Meter) -> Result<(), Exhausted> {
        let Some(open) = self.open.take() else { return Ok(()) };
        let run = core::mem::take(&mut self.run);
        if open.locks().1 {
            reach!("REQ-LCK-001");
            let points = self.lock(tie_off(&run, &open.generated.common, meter)?, open);
            self.stitch(&points, Provenance::new(open.reference, Role::Lock), meter)?;
        }
        self.run.clear();
        self.laid = false;
        Ok(())
    }

    /// The lock's needle points, keeping its warnings, named after `group`'s element. A warning about the
    /// lock's settings, which has no place, is the same at every group of the element: it is kept once.
    fn lock(&mut self, lock: Lock, group: Group<'_>) -> Vec<Point> {
        for warning in lock.warnings {
            if warning.at.is_some() || self.settings_said.insert((group.element.id.as_str().to_string(), warning.to_string())) {
                self.warnings.push(warning.with_element(group.element.id.clone()));
            }
        }
        lock.points
    }

    /// Sews each of `points`.
    fn stitch(&mut self, points: &[Point], origin: Provenance, meter: &mut Meter) -> Result<(), Exhausted> {
        for &at in points {
            meter.charge(1)?;
            meter.charge_stitches(1)?;
            self.builder.stitch(at, origin);
            self.laid |= self.run.last().is_some_and(|&last| last != at);
            self.run.push(at);
        }
        Ok(())
    }
}
