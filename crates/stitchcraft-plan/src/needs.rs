//! What a plan takes to sew: about how many minutes, and about how much of each thread (`REQ-PLAN-011`).
//!
//! **Why.** A person wants to know both before the machine starts: whether there is time for it, and whether the thread left on a spool will do.
//!
//! **About.** Both rest on assumptions, which the constants here name. A machine is taken to sew at the most its maker says, and a person can have
//! set it slower. No stitch plan knows how thick the cloth is or how tight the thread is drawn. So whoever shows them says "about". A sew-out can correct them (`docs/src/plan/machine-testing.md`).

use stitchcraft_core::Point;

use crate::plan::{StitchKind, StitchPlan};
use crate::profile::MachineProfile;

/// How many stitches a minute a machine sews whose speed isn't known. An assumption: the makers' own figures go from 400 to 1,050.
const A_MINUTE: usize = 600;
/// How much thread each needle hole takes beside the stitch's length, in millimetres: down through the cloth and its stabilizer and up again, taken
/// to be 0.75 mm thick together.
const A_HOLE: f64 = 1.5;
/// How much thread is left over each time one is started, in millimetres: its end at the start, and the end that is cut off.
const ENDS: f64 = 30.0;

/// How many stitches a minute `machine` is taken to sew: the most its maker says, or what is assumed of one whose speed isn't known.
pub fn speed(machine: Option<&MachineProfile>) -> usize {
    machine.and_then(|machine| machine.speed).map_or(A_MINUTE, |most| usize::from(most).max(1))
}

/// About how many minutes `stitches` stitches sew on `machine` at its full speed, without the time to change threads.
pub fn minutes(stitches: usize, machine: Option<&MachineProfile>) -> usize {
    reach!("REQ-PLAN-011");
    stitches.div_ceil(speed(machine))
}

/// About how many metres of thread each of the plan's [`StitchPlan::color_entries`] takes from its spool, in their order. The thread on the
/// bobbin isn't in it. A thread that sews nothing takes none.
pub fn metres(plan: &StitchPlan) -> Vec<f64> {
    reach!("REQ-PLAN-011");
    let mut entries = Vec::new();
    for block in &plan.blocks {
        // Where the thread last went through the cloth, unless it was cut since.
        let mut held: Option<Point> = None;
        let mut millimetres = 0.0;
        for stitch in &block.stitches {
            match stitch.kind {
                StitchKind::Normal => {
                    millimetres += A_HOLE + held.map_or(ENDS, |from| from.distance(stitch.at));
                    held = Some(stitch.at);
                }
                StitchKind::Trim => held = None,
                StitchKind::Stop => {
                    entries.push(millimetres / 1000.0);
                    millimetres = 0.0;
                }
                // A thread carried loose is as long as from one hole to the next.
                StitchKind::Jump => {}
            }
        }
        entries.push(millimetres / 1000.0);
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::PlanBuilder;
    use crate::plan::{Provenance, Role};
    use crate::profiles::REFERENCE;
    use crate::thread::{Rgb, Thread};

    const TOP: Provenance = Provenance::plan(Role::Top);

    fn at(x: f64) -> Point {
        Point::new(x, 0.0).unwrap()
    }

    /// In whole millimetres.
    fn taken(plan: &StitchPlan) -> Vec<f64> {
        metres(plan).iter().map(|metres| (metres * 1e6).round() / 1e3).collect()
    }

    #[test]
    fn req_plan_011_a_design_takes_its_stitches_at_the_speed_of_the_machine() {
        let on = |machine: Option<&MachineProfile>| [0, 1, 600, 601, 6500].map(|stitches| minutes(stitches, machine));
        assert_eq!(REFERENCE.speed, Some(650));
        assert_eq!(on(Some(REFERENCE)), [0, 1, 1, 1, 10]);
        // Of a machine whose speed isn't known, and of none.
        let unsaid = MachineProfile { speed: None, ..REFERENCE.clone() };
        assert_eq!([on(Some(&unsaid)), on(None)], [[0, 1, 1, 2, 11]; 2]);
    }

    #[test]
    fn req_plan_011_a_thread_is_as_long_as_its_stitches_the_cloth_and_its_ends() {
        let mut plan = PlanBuilder::new(Thread::new(Rgb::new(200, 0, 0)));
        plan.stitch(at(0.0), TOP);
        plan.stitch(at(3.0), TOP);
        // Carried loose over 10 mm, and then cut over 20.
        plan.jump(at(13.0), TOP);
        plan.stitch(at(13.0), TOP);
        plan.trim(None);
        plan.jump(at(33.0), TOP);
        plan.stitch(at(33.0), TOP);
        // The same thread after a stop, which leaves it in the needle, and another.
        plan.stop(None);
        plan.stitch(at(37.0), TOP);
        plan.change_thread(Thread::new(Rgb::new(0, 0, 200)));
        plan.stitch(at(40.0), TOP);
        let plan = plan.finish();
        assert_eq!(taken(&plan), [30.0 + 3.0 + 10.0 + 30.0 + 4.0 * 1.5, 4.0 + 1.5, 30.0 + 1.5]);
        assert_eq!(metres(&plan).len(), plan.color_entries().len());
    }
}
