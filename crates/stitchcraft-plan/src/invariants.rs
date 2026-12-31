//! The plan invariants: rules every plan satisfies before StitchCraft writes it (conformance level L0).
//!
//! The engine is supposed to produce plans that follow these rules, so a violation is a bug in whatever
//! built the plan, never a user error. The command line refuses to write a plan that violates them and
//! reports `SC-E0009` ([`Violation::diagnostic`]); the conformance suite runs the checker on every plan it
//! produces, whatever the case is about (`docs/src/design/data-model.md#plan-invariants`).
//!
//! | Requirement | Rule |
//! |---|---|
//! | REQ-PLAN-001 | Every position is inside the profile's hoop, centred on the machine origin, within `LENGTH_SLACK` of its edge counting as on it. |
//! | REQ-PLAN-002 | While sewing, every stitch is between the profile's minimum (locks, into or out of a lock point: 0.2 mm) and maximum length. A stitch kept from a finished design may be shorter. |
//! | REQ-PLAN-003 | Every block sews at least one stitch; trims and stops happen where the needle is. |
//! | REQ-PLAN-005 | While sewing, a stitch never lands where the needle already is, but for one kept from a finished design. |
//! | REQ-PLAN-006 | Colour changes plus stops fit the profile's format. |
//! | REQ-PLAN-007 | Every stitch and jump names an element the plan lists; a trim or a stop may name none. |
//! | REQ-PLAN-009 | Each trim follows a stitch sewn since the thread was last cut. |
//!
//! "While sewing" means the previous movement was a `Normal` stitch with no trim or stop since: the stitch
//! then lays thread between two needle holes, and its length is what the machine and the fabric feel. The
//! first stitch after a jump, a trim, a stop or a thread change starts a new run and has no such length
//! (`REQ-PLAN-010`). The machine's state, needle and thread, is one model,
//! [`ThreadState`], which
//! [`StitchPlan::sewn_stitches`](crate::plan::StitchPlan::sewn_stitches) reads too.
//!
//! The checker is linear in the plan's length and allocates only its report. Plans are bounded by the
//! stitch budget that produced them (or a reader's cap), so it needs no meter of its own; it reports at
//! most [`MAX_REPORTED`] violations so a badly broken plan cannot flood a report.

use core::fmt;

use stitchcraft_core::units::at_least;
use stitchcraft_core::{Code, Diagnostic, Mm};

use crate::plan::{StitchKind, StitchPlan};
use crate::profile::MachineProfile;
use crate::thread_state::{Entered, ThreadState};

/// Requirement ids, as in `conformance/requirements.toml` (a test checks they exist there).
pub mod req {
    /// Positions inside the hoop.
    pub const INSIDE_HOOP: &str = "REQ-PLAN-001";
    /// Stitch lengths within the profile's limits.
    pub const STITCH_LENGTH: &str = "REQ-PLAN-002";
    /// Block structure and command positions.
    pub const STRUCTURE: &str = "REQ-PLAN-003";
    /// No stitch in place.
    pub const NO_STITCH_IN_PLACE: &str = "REQ-PLAN-005";
    /// Colour changes within the format's limit.
    pub const COLOR_CHANGES: &str = "REQ-PLAN-006";
    /// Every stitch and jump names its element.
    pub const NAMED: &str = "REQ-PLAN-007";
    /// A trim follows a stitch sewn since the last cut.
    pub const TRIM_AFTER_SEWING: &str = "REQ-PLAN-009";
}

/// The shortest lock (tie-in, tie-off) stitch: locks are deliberately tiny back-and-forth stitches.
pub const LOCK_MIN_STITCH: Mm = Mm::from_tenths(2);

/// The most violations one check reports.
pub const MAX_REPORTED: usize = 50;

/// A broken plan invariant.
#[derive(Clone, Debug, PartialEq)]
pub struct Violation {
    /// The requirement it breaks (see [`req`]).
    pub requirement: &'static str,
    /// The colour block.
    pub block: usize,
    /// The entry within the block, when the violation concerns one.
    pub stitch: Option<usize>,
    /// What is wrong, specifically.
    pub message: String,
}

impl Violation {
    /// The `SC-E0009` diagnostic for this violation: an internal check failed, nothing was written.
    pub fn diagnostic(&self) -> Diagnostic {
        Diagnostic::new(Code::InternalCheckFailed, format!("The stitch plan breaks {self}"))
    }
}

/// `REQ-PLAN-002 at block 1, entry 14: …`
impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.stitch {
            Some(stitch) => write!(f, "{} at block {}, entry {}: {}", self.requirement, self.block, stitch, self.message),
            None => write!(f, "{} at block {}: {}", self.requirement, self.block, self.message),
        }
    }
}

/// Checks `plan` against the invariants for `profile`; empty when the plan is valid.
pub fn check(plan: &StitchPlan, profile: &MachineProfile) -> Vec<Violation> {
    let mut report = Report::default();
    let (half_width, half_height) = (profile.hoop.width.get() / 2.0, profile.hoop.height.get() / 2.0);
    let mut state = ThreadState::default();

    for (b, block) in plan.blocks.iter().enumerate() {
        state.change_thread();
        if !block.stitches.iter().any(|s| s.kind == StitchKind::Normal) {
            report.add(req::STRUCTURE, b, None, "the colour block sews no stitches".to_string());
        }
        for (i, stitch) in block.stitches.iter().enumerate() {
            let at = stitch.at;
            if !at_least(half_width, at.x().abs()) || !at_least(half_height, at.y().abs()) {
                let message = format!(
                    "({:.2}, {:.2}) mm is outside the {} × {} mm hoop centred on the origin",
                    at.x(),
                    at.y(),
                    profile.hoop.width.get(),
                    profile.hoop.height.get()
                );
                report.add(req::INSIDE_HOOP, b, Some(i), message);
            }
            let needle = state.needle();
            if state.enter(b, i, stitch) == (Entered::Trimmed { after_sewing: false }) {
                report.add(req::TRIM_AFTER_SEWING, b, Some(i), "the trim cuts a thread that has sewn nothing since it was last cut".to_string());
            }
            match stitch.kind {
                StitchKind::Normal | StitchKind::Jump => {
                    let what = if stitch.kind == StitchKind::Jump { "jump" } else { "stitch" };
                    match stitch.origin.element {
                        None => report.add(req::NAMED, b, Some(i), format!("the {what} names no element")),
                        Some(element) if element.index() >= plan.elements.len() => {
                            let message = format!("the {what} names element {}, which the plan does not list", element.index());
                            report.add(req::NAMED, b, Some(i), message);
                        }
                        Some(_) => {}
                    }
                }
                StitchKind::Trim | StitchKind::Stop => {
                    if at != needle {
                        let what = if stitch.kind == StitchKind::Trim { "trim" } else { "stop" };
                        let message = format!(
                            "the {what} is at ({:.2}, {:.2}) mm but the needle is at ({:.2}, {:.2}) mm",
                            at.x(),
                            at.y(),
                            needle.x(),
                            needle.y()
                        );
                        report.add(req::STRUCTURE, b, Some(i), message);
                    }
                }
            }
        }
    }

    for sewn in plan.sewn_stitches() {
        let (length, b, i) = (sewn.length(), sewn.block, Some(sewn.index));
        let min = if sewn.is_lock() { LOCK_MIN_STITCH } else { profile.min_stitch };
        if sewn.is_kept() && at_least(profile.max_stitch.get(), length) {
            continue;
        }
        if length == 0.0 {
            report.add(req::NO_STITCH_IN_PLACE, b, i, "the stitch lands where the needle already is".to_string());
        } else if !at_least(length, min.get()) {
            report.add(req::STITCH_LENGTH, b, i, format!("the stitch is {length:.3} mm, shorter than {} mm", min.get()));
        } else if !at_least(profile.max_stitch.get(), length) {
            report.add(req::STITCH_LENGTH, b, i, format!("the stitch is {length:.3} mm, longer than {} mm", profile.max_stitch.get()));
        }
    }

    let changes = plan.stats().changes_including_stops();
    let max = profile.format.max_color_changes();
    if changes > max {
        let message = format!("{changes} colour changes and stops, but {} records at most {max}", profile.format.name());
        report.add(req::COLOR_CHANGES, plan.blocks.len().saturating_sub(1), None, message);
    }
    report.violations
}

#[derive(Default)]
struct Report {
    violations: Vec<Violation>,
}

impl Report {
    fn add(&mut self, requirement: &'static str, block: usize, stitch: Option<usize>, message: String) {
        // The violations an invariant finds are what its cases have to reach.
        #[cfg(all(feature = "reach", not(target_arch = "wasm32")))]
        stitchcraft_core::reach::rule(requirement);
        if self.violations.len() < MAX_REPORTED {
            self.violations.push(Violation { requirement, block, stitch, message });
        }
    }
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::{ElementId, Point};

    use super::*;
    use crate::builder::PlanBuilder;
    use crate::plan::{ElementRef, Provenance, Role, Stitch};
    use crate::profile::FormatId;
    use crate::profiles::BROTHER_PE800_5X7 as PROFILE;
    use crate::thread::{Rgb, Thread};

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// The plan's one element, `e`, in `role`.
    fn of_e(role: Role) -> Provenance {
        Provenance::new(ElementRef::from_index(0).unwrap(), role)
    }

    fn top() -> Provenance {
        of_e(Role::Top)
    }

    /// A plan of thread `black` with its one element, `e`, registered.
    fn plan_of_e() -> PlanBuilder {
        let mut b = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
        b.element(ElementId::new("e").unwrap()).unwrap();
        b
    }

    /// A small valid plan: jump in, a few 2.5 mm stitches, a trim, a second colour, a stop.
    fn valid() -> PlanBuilder {
        let mut b = plan_of_e();
        b.jump(p(-10.0, 0.0), of_e(Role::Travel));
        for i in 0..=4 {
            b.stitch(p(-10.0 + 2.5 * f64::from(i), 0.0), top());
        }
        b.trim(None);
        b.change_thread(Thread::new(Rgb::new(255, 0, 0)));
        b.jump(p(10.0, 10.0), of_e(Role::Travel));
        b.stitch(p(10.0, 10.0), top());
        b.stitch(p(12.0, 10.0), top());
        b.stop(None);
        b.stitch(p(14.0, 10.0), top());
        b
    }

    fn requirements(plan: &StitchPlan) -> Vec<&'static str> {
        check(plan, &PROFILE).iter().map(|v| v.requirement).collect()
    }

    #[test]
    fn a_valid_plan_passes() {
        assert_eq!(check(&valid().finish(), &PROFILE), Vec::new());
    }

    #[test]
    fn req_plan_001_positions_outside_the_hoop() {
        let (x, y) = (PROFILE.hoop.width.get() / 2.0, PROFILE.hoop.height.get() / 2.0);
        let mut b = valid();
        b.jump(p(x + 0.5, 0.0), top());
        b.stitch(p(x + 0.5, 1.0), top());
        assert_eq!(requirements(&b.finish()), vec![req::INSIDE_HOOP, req::INSIDE_HOOP]);
        let mut edge = valid();
        edge.jump(p(x, -y), top());
        edge.stitch(p(x, 1.0 - y), top());
        assert_eq!(requirements(&edge.finish()), Vec::<&str>::new(), "the hoop's edge is inside");
        // Rounding a hair past the edge, within the slack generators place stitches with, is the edge.
        let mut rounded = valid();
        rounded.jump(p(x + 1e-12, -y - 1e-12), top());
        rounded.stitch(p(-x - 1e-12, y + 1e-12), top());
        assert_eq!(requirements(&rounded.finish()), Vec::<&str>::new(), "within the slack");
        let mut past = valid();
        past.jump(p(x, -y - 0.0001), top());
        past.stitch(p(-x - 0.0001, y), top());
        assert_eq!(requirements(&past.finish()), vec![req::INSIDE_HOOP, req::INSIDE_HOOP]);
    }

    #[test]
    fn req_plan_002_stitch_lengths() {
        let mut long = valid();
        long.stitch(p(26.1, 10.0), top());
        let report = check(&long.finish(), &PROFILE);
        assert_eq!(report.len(), 1);
        assert_eq!(report[0].to_string(), "REQ-PLAN-002 at block 1, entry 5: the stitch is 12.100 mm, longer than 12 mm");

        let mut short = valid();
        short.stitch(p(14.2, 10.0), top());
        assert_eq!(requirements(&short.finish()), vec![req::STITCH_LENGTH]);

        let mut lock = valid();
        lock.stitch(p(14.2, 10.0), of_e(Role::Lock));
        assert_eq!(requirements(&lock.finish()), Vec::<&str>::new(), "locks may be 0.2 mm");

        // A tie-in's last stitch, out of a lock point into the stitching's first one, belongs to the lock.
        let mut join = valid();
        join.stitch(p(14.2, 10.0), of_e(Role::Lock));
        join.stitch(p(14.4, 10.0), top());
        join.stitch(p(14.6, 10.0), top());
        assert_eq!(requirements(&join.finish()), vec![req::STITCH_LENGTH], "out of a lock point, 0.2 mm is fine; on from there it is not");

        // A finished design's stitches have no shortest length, and the longest is every stitch's.
        let mut kept = valid();
        kept.stitch(p(14.1, 10.0), of_e(Role::Kept));
        assert_eq!(requirements(&kept.finish()), Vec::<&str>::new());
        let mut long = valid();
        long.stitch(p(26.1, 10.0), of_e(Role::Kept));
        assert_eq!(requirements(&long.finish()), vec![req::STITCH_LENGTH]);

        let mut exact = valid();
        exact.stitch(p(26.0, 10.0), top());
        exact.stitch(p(26.3, 10.0), top());
        assert_eq!(requirements(&exact.finish()), Vec::<&str>::new(), "limits are inclusive");
    }

    #[test]
    fn runs_restart_after_jumps_trims_stops_and_thread_changes() {
        let mut b = valid();
        b.jump(p(20.0, 10.0), top());
        b.stitch(p(35.0, 10.0), top()); // first stitch after a jump: no length rule
        b.trim(None);
        b.stitch(p(55.0, 10.0), top()); // first stitch after a trim: no length rule
        assert_eq!(requirements(&b.finish()), Vec::<&str>::new());

        let mut stop = valid();
        stop.stop(None);
        stop.stitch(p(40.0, 10.0), top()); // first stitch after a stop: the machine cut there (REQ-PLAN-010)
        stop.stitch(p(40.2, 10.0), top()); // and the run goes on from it
        assert_eq!(requirements(&stop.finish()), vec![req::STITCH_LENGTH]);
    }

    #[test]
    fn req_plan_003_empty_blocks_and_misplaced_commands() {
        let mut b = valid();
        b.change_thread(Thread::new(Rgb::new(0, 0, 255)));
        b.jump(p(0.0, 0.0), top());
        let report = check(&b.finish(), &PROFILE);
        assert_eq!(report.len(), 1);
        assert_eq!(report[0].to_string(), "REQ-PLAN-003 at block 2: the colour block sews no stitches");

        let mut plan = valid().finish();
        // A stop away from the needle (block 0 ends with a trim, so a second trim would break REQ-PLAN-009 too).
        plan.blocks[0].stitches.push(Stitch { at: p(5.0, 5.0), kind: StitchKind::Stop, origin: Provenance::plan(Role::Command) });
        assert_eq!(requirements(&plan), vec![req::STRUCTURE]);
    }

    #[test]
    fn req_plan_005_no_stitch_in_place() {
        let mut b = valid();
        b.stitch(p(14.0, 10.0), top());
        assert_eq!(requirements(&b.finish()), vec![req::NO_STITCH_IN_PLACE]);
        let mut kept = valid();
        kept.stitch(p(14.0, 10.0), of_e(Role::Kept));
        assert_eq!(requirements(&kept.finish()), Vec::<&str>::new(), "a finished design's own stitch");
        let mut after_jump = valid();
        after_jump.jump(p(20.0, 10.0), top());
        after_jump.stitch(p(20.0, 10.0), top());
        assert_eq!(requirements(&after_jump.finish()), Vec::<&str>::new(), "the first stitch after a jump goes down where the jump ended");
    }

    #[test]
    fn req_plan_007_every_stitch_and_jump_names_its_element() {
        // A jump and a stitch with no element, and a stitch naming an element the plan does not list.
        let mut b = valid();
        b.jump(p(20.0, 10.0), Provenance::plan(Role::Travel));
        b.stitch(p(22.0, 10.0), Provenance::plan(Role::Top));
        b.stitch(p(24.0, 10.0), Provenance::new(ElementRef::from_index(1).unwrap(), Role::Top));
        let report: Vec<String> = check(&b.finish(), &PROFILE).iter().map(ToString::to_string).collect();
        assert_eq!(
            report,
            [
                "REQ-PLAN-007 at block 1, entry 5: the jump names no element",
                "REQ-PLAN-007 at block 1, entry 6: the stitch names no element",
                "REQ-PLAN-007 at block 1, entry 7: the stitch names element 1, which the plan does not list",
            ]
        );
        // A trim or a stop may name none: `valid` has one of each.
        assert_eq!(requirements(&valid().finish()), Vec::<&str>::new());
    }

    #[test]
    fn req_plan_009_a_trim_follows_a_stitch_sewn_since_the_last_cut() {
        let mut twice = valid();
        twice.trim(None);
        twice.trim(None);
        let report: Vec<String> = check(&twice.finish(), &PROFILE).iter().map(ToString::to_string).collect();
        assert_eq!(report, ["REQ-PLAN-009 at block 1, entry 6: the trim cuts a thread that has sewn nothing since it was last cut"]);
        let mut after_stop = valid();
        after_stop.stop(None);
        after_stop.trim(None);
        assert_eq!(requirements(&after_stop.finish()), vec![req::TRIM_AFTER_SEWING], "a stop cuts too");
        let mut after_change = valid();
        after_change.change_thread(Thread::new(Rgb::new(0, 0, 255)));
        after_change.trim(None);
        after_change.stitch(p(14.0, 10.0), top());
        assert_eq!(requirements(&after_change.finish()), vec![req::TRIM_AFTER_SEWING], "so does a thread change");
        let mut after_jump = valid();
        after_jump.jump(p(20.0, 10.0), top());
        after_jump.trim(None);
        assert_eq!(requirements(&after_jump.finish()), Vec::<&str>::new(), "a jump cuts nothing");
    }

    #[test]
    fn req_plan_006_colour_changes_fit_the_format() {
        let mut b = plan_of_e();
        b.jump(p(0.0, 0.0), top());
        b.stitch(p(0.0, 0.0), top());
        for _ in 0..255 {
            b.stitch(p(1.0, 0.0), top());
            b.stop(None);
            b.stitch(p(0.0, 0.0), top());
        }
        assert_eq!(requirements(&b.clone().finish()), Vec::<&str>::new(), "255 changes fit PES");
        b.stop(None);
        let plan = b.finish();
        assert_eq!(requirements(&plan), vec![req::COLOR_CHANGES]);
        // Written as DST, which records 999, the PES machine's plan keeps them.
        let dst = PROFILE.writing(FormatId::Dst);
        assert_eq!(check(&plan, &dst), Vec::new());
        assert_eq!(dst, MachineProfile { format: FormatId::Dst, ..PROFILE.clone() }, "only the format changes");
    }

    #[test]
    fn reports_are_capped() {
        let mut b = valid();
        for i in 0..200 {
            b.stitch(p(150.0 + f64::from(i), 0.0), top());
        }
        assert_eq!(check(&b.finish(), &PROFILE).len(), MAX_REPORTED);
    }

    #[test]
    fn violations_become_internal_check_diagnostics() {
        let mut b = valid();
        b.stitch(p(14.0, 10.0), top());
        let d = check(&b.finish(), &PROFILE)[0].diagnostic();
        assert_eq!(d.code, Code::InternalCheckFailed);
        assert!(d.message.starts_with("The stitch plan breaks REQ-PLAN-005 at block 1, entry 5"));
    }

    #[test]
    fn requirement_ids_exist_in_the_requirements_file() {
        let text = include_str!("../../../conformance/requirements.toml");
        for id in
            [req::INSIDE_HOOP, req::STITCH_LENGTH, req::STRUCTURE, req::NO_STITCH_IN_PLACE, req::COLOR_CHANGES, req::NAMED, req::TRIM_AFTER_SEWING]
        {
            assert!(text.contains(&format!("id = \"{id}\"")), "{id} is not in conformance/requirements.toml");
        }
    }
}
