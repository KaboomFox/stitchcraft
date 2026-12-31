//! Pipeline stages 5 and 6 (finalize and check): the assembled plan fitted to the machine, then checked.
//!
//! Design: `docs/src/design/engine-pipeline.md` › Finalize and › Check. Generators already keep their own
//! stitches within the machine's limits; what is left for here comes from joining things up and from
//! settings the machine cannot follow:
//!
//! 1. **The shortest stitch.** Where one element's stitching runs straight on into the next, the stitch
//!    between them can be anything up to the collapse length, 0 included. A needle point less than its
//!    element's shortest stitch from the one before is left out, so the stitch runs on to the next. That
//!    is the shortest stitch the element's generator used (its own, else the design's, never below the
//!    machine's), so finalize never thins what the generator spaced. The first and last points of a run
//!    of stitches (where the needle lands, and where a jump, trim or stop follows) and lock points stay,
//!    and leave out the ones before them instead. One still too near the one that stays before it, as
//!    when elements sewn over each other bring a tie-off within a lock stitch of a tie-in, is left out
//!    itself, and a trim or stop after it happens where the needle now is; so is a point where the
//!    needle already is. Only a run's first point never goes. A stitch into or out of a lock point is a
//!    lock stitch, whose shortest is 0.2 mm. A stitch is kept only if it is still long enough once the
//!    plan is moved to the hoop's centre (step 3), whose rounding may shorten it by a few billionths of a
//!    millimetre. `SC-I0504` says how many were left out. The rule is one function, `thin`, which the
//!    generators that join pieces of their own share, so that they leave finalize nothing to thin. A stitch of a finished design
//!    ([`Role::Kept`]) stays whatever its length: its file's shortest stitches are its knots (`REQ-RUN-014`).
//! 2. **The longest stitch.** A stitch longer than the machine's is split into equal parts: a hand-placed
//!    stitch, say, or a custom lock's long step (`SC-I0703`). Each part counts against the stitch budget.
//! 3. **The hoop's centre.** The fitted plan is moved so the design's origin, or else the centre of the
//!    box around its stitches, is at the hoop's centre (`REQ-ASM-005`). The box is the finished plan's,
//!    as in Ink/Stitch, so a point left out above does not move the design. Then the design's turn on export
//!    turns it about the hoop's centre ([`Turn`]), as Ink/Stitch turns the machine file it writes, so the
//!    hoop is checked as the machine is given the design.
//! 4. **The machine.** Too many colour changes and stops for the machine's format is `SC-E0601`. A design
//!    larger than the hoop, reaching past its edge from an origin far from the design's middle, or with a
//!    stop position past the edge is `SC-E0701`, whatever else is true of it. Otherwise a design larger
//!    than the comfort zone is `SC-W0702`.
//! 5. **The check.** The plan invariants (`stitchcraft_plan::invariants`) must hold; a broken one is a bug
//!    in StitchCraft (`SC-E0009`), and nothing is written. [`finalize`] checks, for those who call it
//!    alone; the pipeline fits the plan (`fitted`) and checks once, on the plan it returns (`check`).

use stitchcraft_core::units::{at_least, up_to_tenth};
use stitchcraft_core::{Code, Diagnostic, Exhausted, Fix, Meter, Mm, Point, Rect};
use stitchcraft_plan::invariants::{self, LOCK_MIN_STITCH};
use stitchcraft_plan::{MachineProfile, Role, Stitch, StitchKind, StitchPlan};

use crate::design::{DesignSettings, Turn};
use crate::generate::shortest_stitch;
use crate::generators::mm;
use crate::thin::thin;

/// A plan fitted to the machine and checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Finalized {
    /// The plan; `None` when the machine cannot sew it or a check failed, as the diagnostics say.
    pub plan: Option<StitchPlan>,
    /// What finalizing changed, and why the plan is missing when it is.
    pub diagnostics: Vec<Diagnostic>,
}

/// `plan` fitted to the machine `profile` describes, for a design with `settings`, then checked.
/// `shortest` is each element's shortest stitch, by its place in the plan's element table, as its
/// generator used it. Every entry costs a unit of work from `meter`, and every stitch added one of its
/// stitches.
pub fn finalize(
    plan: StitchPlan,
    profile: &MachineProfile,
    settings: &DesignSettings,
    shortest: &[Mm],
    meter: &mut Meter,
) -> Result<Finalized, Exhausted> {
    let Finalized { plan, mut diagnostics } = fitted(plan, profile, settings, shortest, meter)?;
    let Some(plan) = plan else { return Ok(Finalized { plan: None, diagnostics }) };
    reach!("REQ-FIN-003");
    let violations = invariants::check(&plan, profile);
    if violations.is_empty() {
        return Ok(Finalized { plan: Some(plan), diagnostics });
    }
    diagnostics.extend(violations.iter().map(invariants::Violation::diagnostic));
    Ok(Finalized { plan: None, diagnostics })
}

/// [`finalize`] without its check: `plan` fitted to the machine, for the pipeline, which checks the plan
/// it returns once, after the stages that take stitches out of it (`REQ-FIN-003`, the `check` module).
/// Checking here too would walk every plan twice for the same answer.
pub(crate) fn fitted(
    mut plan: StitchPlan,
    profile: &MachineProfile,
    settings: &DesignSettings,
    shortest: &[Mm],
    meter: &mut Meter,
) -> Result<Finalized, Exhausted> {
    let mut fitted = Fitted::new(shortest, shortest_stitch(None, settings, profile), profile.max_stitch.get());
    for block in &mut plan.blocks {
        block.stitches = fitted.block(&block.stitches, meter)?;
    }
    let plan = on_grid(turned(centred(plan, settings.origin), settings.rotate_on_export));
    let mut diagnostics = fitted.diagnostics();
    let changes = plan.stats().changes_including_stops();
    let max = profile.format.max_color_changes();
    if changes > max {
        let message = format!("The design has {changes} colour changes and stops, but {} records at most {max}.", profile.format.name());
        diagnostics.push(Diagnostic::new(Code::TooManyColorChanges, message));
        reach!("REQ-FIN-002");
        reach!("REQ-PLAN-006");
        return Ok(Finalized { plan: None, diagnostics });
    }
    let sewn = Rect::around(plan.stitches().filter(|s| s.kind == StitchKind::Normal).map(|s| s.at));
    let size = sewn.and_then(|bounds| profile.check_fit(bounds));
    let outside = match &size {
        Some(fit) if fit.code == Code::OutsideHoop => size.clone(),
        _ => match sewn.and_then(|bounds| off_centre(bounds, profile)) {
            Some(reach) => Some(reach),
            None => stop_outside(&plan, profile, meter)?,
        },
    };
    if let Some(outside) = outside {
        reach!("REQ-FIN-002");
        diagnostics.push(outside);
        return Ok(Finalized { plan: None, diagnostics });
    }
    diagnostics.extend(size);
    Ok(Finalized { plan: Some(plan), diagnostics })
}

/// `plan` moved so that `origin`, or else the centre of the box around its stitches, is at the hoop's
/// centre. Positions within the data model's reach stay finite, moved; were one not to, it would stay.
fn centred(mut plan: StitchPlan, origin: Option<Point>) -> StitchPlan {
    let sewn = plan.stitches().filter(|s| s.kind == StitchKind::Normal).map(|s| s.at);
    let Some(origin) = origin.or_else(|| Rect::around(sewn).map(Rect::center)) else { return plan };
    reach!("REQ-ASM-005");
    for stitch in plan.blocks.iter_mut().flat_map(|b| b.stitches.iter_mut()) {
        stitch.at = Point::new(stitch.at.x() - origin.x(), stitch.at.y() - origin.y()).unwrap_or(stitch.at);
    }
    plan
}

/// `plan` turned by `turn` about the hoop's centre, where its origin now is. A position the turn would take
/// past the data model's reach would stay where it is, as in [`centred`]; a turn keeps each position as far
/// from the centre as it was, so none does.
fn turned(mut plan: StitchPlan, turn: Turn) -> StitchPlan {
    if !turn.turns() {
        return plan;
    }
    for stitch in plan.blocks.iter_mut().flat_map(|b| b.stitches.iter_mut()) {
        stitch.at = turn.apply(stitch.at).unwrap_or(stitch.at);
    }
    plan
}

/// `plan` moved by at most 0.05 mm each way, so that the first stitch of its first finished design ([`Role::Kept`]) lies on the 0.1 mm
/// grid machine files hold, and the rest of that design with it. A design's middle often lies halfway between 2 steps of the grid. Each of its places
/// would then round one way or the other, and stitches come out 0.1 mm longer or shorter than the file had them.
/// A plan without a finished design stays where it is.
fn on_grid(mut plan: StitchPlan) -> StitchPlan {
    let first = plan.stitches().find(|stitch| stitch.origin.role == Role::Kept).map(|stitch| stitch.at);
    let Some((first, (x, y))) = first.and_then(|first| Some((first, first.to_tenths()?))) else { return plan };
    reach!("REQ-FIN-004");
    let by = (f64::from(x) / 10.0 - first.x(), f64::from(y) / 10.0 - first.y());
    for stitch in plan.blocks.iter_mut().flat_map(|b| b.stitches.iter_mut()) {
        stitch.at = Point::new(stitch.at.x() + by.0, stitch.at.y() + by.1).unwrap_or(stitch.at);
    }
    plan
}

/// How much moving the plan to the hoop's centre ([`centred`]) and turning it ([`turned`]) may shorten a
/// stitch, at most, in millimetres. Each point rounds to the nearest double as it moves, a few units in the
/// last place of a coordinate within the working limit, 10 m: about 2e-12 mm. A turn by other than a
/// whole number of quarter turns rounds each product and sum and its sine and cosine, some 1e-11 mm more.
/// A run keeps a stitch only if it is this much longer than [`at_least`] asks, so that the check of the
/// moved plan, which asks the same, finds it long enough. A tie-off whose first stitch was 1e-9 mm short of
/// its 0.2 mm, at the edge of what counts as 0.2 mm, once fell past that edge as the plan moved, and the
/// plan was refused as a bug (`SC-E0009`).
const MOVED: f64 = 1e-10;

/// The plan as it is fitted, and what fitting it changed.
struct Fitted<'s> {
    /// Each element's shortest stitch, by its place in the plan's element table.
    shortest: &'s [Mm],
    /// The shortest stitch of an entry that names no element.
    unnamed: Mm,
    /// The machine's longest stitch.
    longest: f64,
    /// How many needle points were left out, and the shortest stitches they fell short of: the least
    /// and the most.
    merged: usize,
    short_of: Option<(f64, f64)>,
    /// How many stitches were split.
    split: usize,
}

impl<'s> Fitted<'s> {
    fn new(shortest: &'s [Mm], unnamed: Mm, longest: f64) -> Self {
        Fitted { shortest, unnamed, longest, merged: 0, short_of: None, split: 0 }
    }

    /// A block's entries with each run of stitches fitted: the stitches between two other entries (a
    /// jump, a trim, a stop) or the block's ends. Where fitting leaves out a run's last point, the trims
    /// and stops after it happen where the run now ends, where the needle is.
    fn block(&mut self, entries: &[Stitch], meter: &mut Meter) -> Result<Vec<Stitch>, Exhausted> {
        let mut out = Vec::with_capacity(entries.len());
        let mut run: Vec<Stitch> = Vec::new();
        // Where the needle stopped instead of at the last run's last point, until it moves on.
        let mut moved: Option<Point> = None;
        for &entry in entries {
            meter.charge(1)?;
            if entry.kind == StitchKind::Normal {
                run.push(entry);
                continue;
            }
            if let Some(ended) = run.last().map(|last| last.at) {
                self.flush(&mut run, &mut out, meter)?;
                moved = out.last().map(|last| last.at).filter(|&at| at != ended);
            }
            if entry.kind == StitchKind::Jump {
                moved = None;
            }
            let at = moved.filter(|_| entry.kind.is_command()).unwrap_or(entry.at);
            out.push(Stitch { at, ..entry });
        }
        self.flush(&mut run, &mut out, meter)?;
        Ok(out)
    }

    /// Fits the run of stitches gathered so far and moves it to `out`. Its first point is where the needle
    /// lands and its last where the next entry happens, so both stay, as lock points do, unless the last
    /// or a lock point is too near one that stays before it.
    fn flush(&mut self, run: &mut Vec<Stitch>, out: &mut Vec<Stitch>, meter: &mut Meter) -> Result<(), Exhausted> {
        let mut short_of = Vec::new();
        let kept = thin(
            std::mem::take(run),
            |from, to| to.origin.role != Role::Kept && !at_least(from.at.distance(to.at) - MOVED, self.floor(from, to)),
            |point| matches!(point.origin.role, Role::Lock | Role::Kept),
            |from, to| short_of.push(self.floor(from, to)),
        );
        for floor in short_of {
            self.left_out(floor);
        }
        let mut from: Option<Stitch> = None;
        for point in kept {
            if let Some(start) = from {
                self.split_into(out, start, point, meter)?;
            }
            out.push(point);
            from = Some(point);
        }
        Ok(())
    }

    /// The shortest stitch of `point`'s element, or of the design when it names none.
    fn shortest_of(&self, point: &Stitch) -> f64 {
        reach!("REQ-FIN-001");
        point.origin.element.and_then(|element| self.shortest.get(element.index())).unwrap_or(&self.unnamed).get()
    }

    /// The shortest a stitch from `from` to `to` may be: a lock stitch's, into or out of a lock point, or
    /// else the shortest stitch of `to`'s element, whose stitch it is.
    fn floor(&self, from: &Stitch, to: &Stitch) -> f64 {
        if from.origin.role == Role::Lock || to.origin.role == Role::Lock { LOCK_MIN_STITCH.get() } else { self.shortest_of(to) }
    }

    /// Counts a needle point left out because the stitch into it, or out of it to the point that stays,
    /// would be shorter than `shortest`: a lock stitch's shortest, or that of the element whose stitch it
    /// is ([`Fitted::floor`]).
    fn left_out(&mut self, shortest: f64) {
        reach!("REQ-FIN-001");
        self.merged += 1;
        self.short_of = Some(self.short_of.map_or((shortest, shortest), |(least, most)| (least.min(shortest), most.max(shortest))));
    }

    /// Adds the needle points that split the stitch from `start` to `end` into the fewest equal parts no
    /// longer than the machine's longest stitch, with `end`'s provenance. Each one costs a stitch.
    fn split_into(&mut self, out: &mut Vec<Stitch>, start: Stitch, end: Stitch, meter: &mut Meter) -> Result<(), Exhausted> {
        let length = start.at.distance(end.at);
        let mut parts = 1_u32;
        while !at_least(self.longest, length / f64::from(parts)) {
            meter.charge(1)?;
            parts = parts.checked_add(1).ok_or(Exhausted::Work)?;
        }
        if parts > 1 {
            reach!("REQ-FIN-001");
            self.split += 1;
        }
        for part in 1..parts {
            meter.charge_stitches(1)?;
            out.push(Stitch { at: start.at.lerp(end.at, f64::from(part) / f64::from(parts)), ..end });
        }
        Ok(())
    }

    /// `SC-I0504` and `SC-I0703`, for what was changed.
    fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut diagnostics = Vec::new();
        if let Some((least, most)) = self.short_of {
            let shortest = if least < most { format!("{} to {}", mm(least), mm(most)) } else { mm(least) };
            let message = match self.merged {
                1 => format!("A needle point less than the shortest stitch ({shortest} mm) from a needle point next to it was left out."),
                n => format!("{n} needle points less than the shortest stitch ({shortest} mm) from a needle point next to them were left out."),
            };
            diagnostics.push(Diagnostic::new(Code::StitchesMerged, message));
        }
        if self.split > 0 {
            let longest = mm(self.longest);
            let message = match self.split {
                1 => format!("A stitch longer than the machine's longest stitch ({longest} mm) was split into equal parts."),
                n => format!("{n} stitches longer than the machine's longest stitch ({longest} mm) were split into equal parts."),
            };
            diagnostics.push(Diagnostic::new(Code::StitchesSplit, message));
        }
        diagnostics
    }
}

/// `SC-E0701` for a design that would fit the hoop but reaches past its edge, because its origin, which
/// goes to the hoop's centre, is far from its middle.
fn off_centre(bounds: Rect, profile: &MachineProfile) -> Option<Diagnostic> {
    let (half_width, half_height) = (profile.hoop.width.get() / 2.0, profile.hoop.height.get() / 2.0);
    let sideways = bounds.min().x().abs().max(bounds.max().x().abs());
    let upwards = bounds.min().y().abs().max(bounds.max().y().abs());
    if at_least(half_width, sideways) && at_least(half_height, upwards) {
        return None;
    }
    let message = format!(
        "From its origin, which goes to the hoop's centre, the design reaches {:.1} mm sideways and {:.1} mm up or down, but the {} reaches {} mm and {} mm.",
        up_to_tenth(sideways),
        up_to_tenth(upwards),
        profile.name(),
        mm(half_width),
        mm(half_height)
    );
    Some(Diagnostic::new(Code::OutsideHoop, message).with_fix(Fix::Hint("Move the design's origin nearer its middle.".to_string())))
}

/// `SC-E0701` for a stop position past the hoop's edge. Once the stitches fit, every entry lies where
/// the needle went down, except the jump to the stop position and the stop there: the first entry outside
/// the hoop is that. Every entry looked at costs a unit of work from `meter`.
fn stop_outside(plan: &StitchPlan, profile: &MachineProfile, meter: &mut Meter) -> Result<Option<Diagnostic>, Exhausted> {
    let (half_width, half_height) = (profile.hoop.width.get() / 2.0, profile.hoop.height.get() / 2.0);
    let mut outside: Option<Point> = None;
    for stitch in plan.stitches() {
        meter.charge(1)?;
        if !at_least(half_width, stitch.at.x().abs()) || !at_least(half_height, stitch.at.y().abs()) {
            outside = Some(stitch.at);
            break;
        }
    }
    Ok(outside.map(|at| {
        let message = format!(
            "The stop position, where the frame goes before each stop, is {:.1} mm sideways and {:.1} mm up or down from the hoop's centre, but the {} reaches {} mm and {} mm.",
            up_to_tenth(at.x().abs()),
            up_to_tenth(at.y().abs()),
            profile.name(),
            mm(half_width),
            mm(half_height)
        );
        Diagnostic::new(Code::OutsideHoop, message).with_fix(Fix::Hint("Move the stop position nearer the design.".to_string()))
    }))
}

#[cfg(test)]
mod tests {
    use stitchcraft_plan::{PlanBuilder, Provenance, Rgb, Thread};

    use super::*;

    #[test]
    fn a_finished_design_between_2_steps_of_the_grid_moves_to_the_nearest() {
        let placed = |role: Role| {
            let mut plan = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
            for (x, y) in [(1.03, 2.08), (4.03, 7.08)] {
                plan.stitch(Point::new(x, y).unwrap(), Provenance::plan(role));
            }
            on_grid(plan.finish()).stitches().map(|stitch| (stitch.at.x(), stitch.at.y())).collect::<Vec<_>>()
        };
        let near = |found: Vec<(f64, f64)>, wanted: [(f64, f64); 2]| {
            found.len() == 2 && found.iter().zip(wanted).all(|(a, b)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9)
        };
        assert!(near(placed(Role::Kept), [(1.0, 2.1), (4.0, 7.1)]));
        assert!(near(placed(Role::Top), [(1.03, 2.08), (4.03, 7.08)]), "a plan of its own stays");
    }
}
