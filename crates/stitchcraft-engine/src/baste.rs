//! A basting line: long, loose stitches in a rectangle round a whole design, sewn first (`REQ-BASTE-001`).
//!
//! **Why.** A towel or a cap is often laid on a hooped stabilizer and not hooped itself, and the first dense stitches then push it about. A line
//! round the design holds it while the design sews. It is pulled out afterwards, so it has no lock stitches, and no thread leads from it to
//! the design: the machine cuts there, or stops for the person to.
//!
//! **Why last of all.** The line is no part of the design. It is put before a plan that is finished, whatever made it, and changes no stitch and no
//! place of it. So the command line gives a finished file its line by the same function.
//!
//! **Its thread** is the design's first, so that it asks for no thread change.

use stitchcraft_core::{Code, Diagnostic, ElementId, Fix, Point, Rect};
use stitchcraft_plan::{ElementRef, MachineProfile, Provenance, Role, Stitch, StitchKind, StitchPlan, TrimSupport};

/// How far outside the design the line lies, in millimetres, where the hoop has the room: far enough to be cut and pulled out by hand.
const GAP: f64 = 5.0;
/// How near the design it may lie in a hoop with less room.
const NEAREST: f64 = 1.5;
/// How long its stitches are at the most, in millimetres: long enough to pull out, and no longer than a machine sews.
const STITCH: f64 = 6.0;

/// Its id among the plan's elements, with a number after it where an element of the design has it.
const ID: &str = "basting-line";

/// What the host's settings call it.
pub const NAME: &str = "basting_line";
/// What a dialog calls it.
pub const LABEL: &str = "Basting line";
/// What it does, for people.
pub const HELP: &str =
    "First sew a loose line of long stitches round the design. It holds the cloth to its stabilizer, and you pull it out afterwards.";

/// The box of what `plan` sews; none when it sews nothing.
fn sewn(plan: &StitchPlan) -> Option<Rect> {
    Rect::around(plan.stitches().filter(|stitch| stitch.kind == StitchKind::Normal).map(|stitch| stitch.at))
}

/// `plan` with a basting line round it that the hoop of `profile` holds, or as it is with why it has none. The hoop's middle lies at `middle`.
/// A plan that sews nothing gets none, and nothing is said of it.
pub fn basted(mut plan: StitchPlan, profile: &MachineProfile, middle: Point) -> (StitchPlan, Option<Diagnostic>) {
    let Some(around) = sewn(&plan) else { return (plan, None) };
    reach!("REQ-BASTE-001");
    let [across, down] = [profile.hoop.width, profile.hoop.height].map(|side| side.get() / 2.0);
    let room = [
        around.min().x() - (middle.x() - across),
        middle.x() + across - around.max().x(),
        around.min().y() - (middle.y() - down),
        middle.y() + down - around.max().y(),
    ];
    let gap = room.into_iter().fold(GAP, f64::min);
    if gap < NEAREST {
        return (plan, Some(no_room()));
    }
    // No thread is to lead from the line to the design: pulled out, it would pull at it.
    let cuts = if profile.trims == TrimSupport::None { StitchKind::Stop } else { StitchKind::Trim };
    let element = named(&mut plan.elements);
    let line = line(around, gap, STITCH.min(profile.max_stitch.get()), element);
    let cut = line.last().map(|end| Stitch { at: end.at, kind: cuts, origin: Provenance::plan(Role::Command) });
    if let Some(first) = plan.blocks.first_mut() {
        first.stitches.splice(0..0, line.into_iter().chain(cut));
    }
    (plan, None)
}

/// The line among `elements`, a plan's, which every stitch of a planned design names one of. A finished design read from a file lists none, and gets none.
fn named(elements: &mut Vec<ElementId>) -> Option<ElementRef> {
    if elements.is_empty() {
        return None;
    }
    let numbered = (2..).map(|number| format!("{ID}-{number}"));
    let free = std::iter::once(ID.to_string()).chain(numbered).find(|id| !elements.iter().any(|element| element.as_str() == id));
    let element = ElementRef::from_index(elements.len());
    elements.push(ElementId::new(free?).ok()?);
    element
}

/// The line `gap` outside `around`, from its upper left corner once round and one stitch on, each stitch no longer than `longest`. A jump leads to it.
fn line(around: Rect, gap: f64, longest: f64, element: Option<ElementRef>) -> Vec<Stitch> {
    let (x0, y0, x1, y1) = (around.min().x() - gap, around.min().y() - gap, around.max().x() + gap, around.max().y() + gap);
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)];
    let mut points = vec![(x0, y0)];
    for side in corners.windows(2) {
        let [(ax, ay), (bx, by)] = side else { continue };
        let count = ((bx - ax).abs().max((by - ay).abs()) / longest).ceil().max(1.0);
        let mut step = 1.0;
        while step <= count {
            points.push((ax + (bx - ax) * step / count, ay + (by - ay) * step / count));
            step += 1.0;
        }
    }
    // The last stitch lies on the first, so that no corner is left open.
    points.extend(points.get(1).copied());
    let origin = Provenance { element, role: Role::Travel };
    let place = |(x, y): (f64, f64)| Point::new(x, y).ok();
    let start = place((x0, y0)).map(|at| Stitch { at, kind: StitchKind::Jump, origin });
    let sewn = points.into_iter().filter_map(place).map(|at| Stitch { at, kind: StitchKind::Normal, origin });
    start.into_iter().chain(sewn).collect()
}

/// `SC-W0704`: the hoop has no room for the line.
fn no_room() -> Diagnostic {
    let message = format!("The design leaves less than {NEAREST} mm of the hoop on one side, so no basting line sews round it.");
    Diagnostic::new(Code::BastingLeftOut, message).with_fix(Fix::Hint(format!("Sew it at least {:.0} mm smaller, or in a larger hoop.", 2.0 * GAP)))
}

#[cfg(test)]
mod tests;
