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
        x_groups: parts.iter().flat_map(|(_, _, groups)| groups.iter().map(|group| group.stitches)).collect(),
        x_new_jump: false,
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
    /// EXPERIMENT (x/letter-joins): every group's needle points, in the order they are joined, so that a move
    /// can be looked at against what is sewn before it and after it (`SC_X_MOVES`).
    x_groups: Vec<&'a [Point]>,
    /// EXPERIMENT: whether the jump being made is one that `SC_X_MOVES` made of a move main sews on, so
    /// that `SC_X_LOCK=c` locks it as C locks a jump.
    x_new_jump: bool,
}

impl<'a> Assembly<'a, '_, '_> {
    /// Sews `group`: straight on from the open group if nothing separates them, else after a jump. Between
    /// 2 groups of one thread, `routing` may have the needle sew a run in place of the jump or of the stitch
    /// ([`Routing::run`]).
    fn join(&mut self, group: Group<'a>, meter: &mut Meter) -> Result<(), Exhausted> {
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
            // EXPERIMENT (x/letter-joins, `SC_X_MOVES=c`): as C, a move sews on only when it is no longer than
            // [`X_SEWN_MOVE`] or lies on the stitching of the group it leaves or the one it reaches.
            let main_sews_on = sews_on;
            let sews_on = match x_moves() {
                None => sews_on,
                Some(under) => {
                    let covered = |groups: &[&[Point]]| x_cover(needle, next, groups).iter().all(|&c| c);
                    sews_on
                        && (at_least(X_SEWN_MOVE, needle.distance(next))
                            || covered(&[open.stitches, group.stitches])
                            || (under && covered(self.x_groups.get(self.place..).unwrap_or_default())))
                }
            };
            self.x_new_jump = main_sews_on && !sews_on;
            let run = match self.routing.as_mut() {
                Some(routing) if !untied && !open.generated.common.force_lock_stitches => {
                    routing.run(self.place, [open.element, group.element], [needle, next], group.thread.color, sews_on)
                }
                _ => None,
            };
            match run {
                Some(run) => self.stitch(&run, Provenance::new(group.reference, Role::Travel), meter)?,
                None if sews_on => {}
                None => self.tie_off(meter)?,
            }
        }
        self.place += 1;
        let tie_in = if self.open.is_none() && group.locks().0 {
            reach!("REQ-LCK-001");
            if self.x_new_jump && x_lock_c() {
                x_c_lock(group.stitches.iter().copied(), true)
            } else {
                self.lock(tie_in(group.stitches, &group.generated.common, meter)?, group)
            }
        } else {
            Vec::new()
        };
        self.x_new_jump = false;
        if self.open.is_none()
            && let Some(&landing) = tie_in.first().or(group.stitches.first())
        {
            self.builder.jump(landing, Provenance::new(group.reference, Role::Travel));
        }
        self.stitch(&tie_in, Provenance::new(group.reference, Role::Lock), meter)?;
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
            let points = if self.x_new_jump && x_lock_c() {
                x_c_lock(run.iter().rev().copied(), false)
            } else {
                self.lock(tie_off(&run, &open.generated.common, meter)?, open)
            };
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

/// EXPERIMENT (x/letter-joins): the longest move, in millimetres, that `SC_X_MOVES=c` sews on wherever it lies:
/// C's (`max_jump_no_trim`, 10 of its tenths of a millimetre).
const X_SEWN_MOVE: f64 = 1.0;

/// EXPERIMENT: how near a stitch a point of a move lies, in millimetres, for the stitch to cover it: half a
/// thread and a little.
const X_COVERED: f64 = 0.3;

/// EXPERIMENT: `SC_X_MOVES`: `c` gives `Some(false)`, C's rule; `c-under` gives `Some(true)`, C's rule that also
/// sews on a move that stitching sewn later covers all along, wherever that stitching is.
fn x_moves() -> Option<bool> {
    match std::env::var("SC_X_MOVES").ok()?.as_str() {
        "c" => Some(false),
        "c-under" => Some(true),
        _ => None,
    }
}

/// EXPERIMENT: whether `SC_X_LOCK` is `c`: a jump that `SC_X_MOVES` made is tied off and in as C ties a
/// thread: back and forth along the stitching, [`X_C_LOCK`] long, twice.
fn x_lock_c() -> bool {
    std::env::var("SC_X_LOCK").is_ok_and(|value| value == "c")
}

/// EXPERIMENT: how long each stitch of C's lock is, in millimetres (its default lock, 4 stitches).
const X_C_LOCK: f64 = 0.4;

/// EXPERIMENT: C's lock at the first of `track`'s points (the group's first for a tie-in, the run's last for
/// a tie-off), along the stitching from there: out [`X_C_LOCK`] and back, twice. A tie-in's points come before
/// the group's first point and start at it; a tie-off's come after the run's last point and end at it.
fn x_c_lock(mut track: impl Iterator<Item = Point>, tie_in: bool) -> Vec<Point> {
    let Some(at) = track.next() else { return Vec::new() };
    let toward = track.find(|point| point.distance(at) > 0.05);
    let (dx, dy) = toward.map_or((1.0, 0.0), |point| {
        let length = point.distance(at);
        ((point.x() - at.x()) / length, (point.y() - at.y()) / length)
    });
    let out = Point::new(at.x() + dx * X_C_LOCK, at.y() + dy * X_C_LOCK).unwrap_or(at);
    if tie_in { vec![at, out, at, out] } else { vec![out, at, out, at] }
}

/// EXPERIMENT: for each point along the move from `a` to `b`, a tenth of a millimetre apart, whether it lies
/// within [`X_COVERED`] of a stitch of `groups`.
pub(crate) fn x_cover(a: Point, b: Point, groups: &[&[Point]]) -> Vec<bool> {
    let length = a.distance(b);
    let steps = (length / 0.1).ceil().max(1.0);
    let (lo_x, hi_x) = (a.x().min(b.x()) - X_COVERED, a.x().max(b.x()) + X_COVERED);
    let (lo_y, hi_y) = (a.y().min(b.y()) - X_COVERED, a.y().max(b.y()) + X_COVERED);
    let near: Vec<(Point, Point)> = groups
        .iter()
        .flat_map(|points| points.windows(2))
        .filter_map(|w| if let [p, q] = w { Some((*p, *q)) } else { None })
        .filter(|(p, q)| !(p.x().max(q.x()) < lo_x || p.x().min(q.x()) > hi_x || p.y().max(q.y()) < lo_y || p.y().min(q.y()) > hi_y))
        .collect();
    let mut flags = Vec::new();
    let mut k = 0.0;
    while k <= steps {
        let point = a.lerp(b, k / steps);
        flags.push(near.iter().any(|&(p, q)| crate::normalize::stroke::distance_to_segment(point, p, q) <= X_COVERED));
        k += 1.0;
    }
    flags
}
