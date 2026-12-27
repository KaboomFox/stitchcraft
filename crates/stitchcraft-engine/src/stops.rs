//! Stops before the longest jump threads, on a machine that cuts no jump (`REQ-AUTO-231`, M13.105).
//!
//! Design: `docs/src/design/image-to-embroidery.md` › A stop before the longest jump threads. Some
//! machines cut the thread at a thread change but at no jump (`TrimSupport::None`), so every jump inside a colour
//! leaves a thread to cut by hand. The longest of them cross the whole design. A stop is written as a change to
//! the same thread, so before such a jump it has the machine cut there and wait for the start button: one press
//! in place of a thread to snip. A machine that cuts jumps, or obeys a trim, gets none.
//!
//! The stops go into the finished plan, after the cap. A jump already ends the run before it with its tie-off
//! and starts the next with its tie-in, whatever the machine does there, so a stop between them adds one entry
//! and moves no stitch, and the design needs no second assembly. The file's own stitches are what covers.

use std::collections::BTreeSet;

use stitchcraft_core::diag::called;
use stitchcraft_core::units::at_least;
use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Meter, Point};
use stitchcraft_plan::thickness::THREAD;
use stitchcraft_plan::{ElementRef, Entered, MachineProfile, Provenance, Role, Stitch, StitchKind, StitchPlan, ThreadState, TrimSupport};

use crate::auto::Held;
use crate::moves::apart;
use crate::names::Names;

/// How far apart the points are at which a jump's thread is looked at, in millimetres: a machine file's grid.
const STEP: f64 = 0.1;

/// A jump inside a colour that leaves a thread on the cloth.
struct Jump {
    /// The colour block, and the place in it of the jump's first entry, which a stop goes before.
    at: (usize, usize),
    /// The needle points it leaves and reaches.
    ends: [Point; 2],
    /// The elements it leaves and reaches.
    elements: [ElementRef; 2],
    /// How many stitches are sewn before it: those after them can cover it.
    after: usize,
}

/// Puts a stop in the same thread before each of the longest jumps of `plan` that no later stitch covers, where
/// `profile`'s machine cuts no jump, and says so (`SC-I0931`): those that leave at least
/// `auto_stop_jump_mm` uncovered, the longest first, `auto_stops` at the most, as `held` has them. Only jumps
/// between elements of `reach`, the ones digitizing made, are looked at. With `budget`'s work once: a design
/// that needs more gets no stop, which is said too.
pub(crate) fn added(
    plan: &mut StitchPlan,
    held: &Held,
    reach: &BTreeSet<ElementId>,
    names: &Names,
    profile: &MachineProfile,
    budget: &Budget,
) -> Option<Diagnostic> {
    if profile.trims != TrimSupport::None || held.stops == 0 {
        return None;
    }
    let mut found = match uncovered(plan, reach, &mut budget.meter()) {
        Ok(found) => found,
        Err(_) => {
            let message = "No stop was put before a long jump thread: finding them needs more work than the budget allows.";
            return Some(Diagnostic::new(Code::AutoStops, message));
        }
    };
    // Experiment: and before each jump over the gap between 2 words of small letters, after the longest ones.
    let spaces: BTreeSet<(usize, usize)> = if crate::xover("gap") { spaces(plan, &found) } else { BTreeSet::new() };
    found.retain(|(length, jump)| at_least(*length, held.stop_jump) || spaces.contains(&jump.at));
    // The longest first, and of those as long the first sewn. A stop is a colour change in the file, and no more
    // are added than the format can record.
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let room = profile.format.max_color_changes().saturating_sub(plan.stats().changes_including_stops());
    found.truncate(room.min(usize::try_from(held.stops).unwrap_or(usize::MAX)));
    found.sort_by_key(|(_, jump)| jump.at);
    let said = said(plan, &found, names)?;
    for (_, Jump { at: (block, entry), ends: [from, _], elements: [element, _], .. }) in found.iter().rev() {
        if let Some(block) = plan.blocks.get_mut(*block) {
            block.stitches.insert(*entry, Stitch { at: *from, kind: StitchKind::Stop, origin: Provenance::new(*element, Role::Command) });
        }
    }
    Some(said)
}

/// Experiment: which of the jumps `found` cross the gap between 2 words of small letters: from an element to one beside it on one
/// line, neither taller than [`TALL`], with a gap between them wider than [`GAP`] of their height.
fn spaces(plan: &StitchPlan, found: &[(f64, Jump)]) -> BTreeSet<(usize, usize)> {
    const TALL: f64 = 6.0;
    const GAP: f64 = 0.3;
    let mut boxes: std::collections::BTreeMap<ElementRef, [f64; 4]> = std::collections::BTreeMap::new();
    for stitch in plan.blocks.iter().flat_map(|block| &block.stitches).filter(|stitch| stitch.kind == StitchKind::Normal && stitch.origin.role != Role::Travel) {
        if let Some(element) = stitch.origin.element {
            let (x, y) = (stitch.at.x(), stitch.at.y());
            let [a, b, c, d] = boxes.entry(element).or_insert([x, y, x, y]);
            (*a, *b, *c, *d) = (a.min(x), b.min(y), c.max(x), d.max(y));
        }
    }
    let crosses = |jump: &Jump| {
        let [Some([ax, ay, aw, ah]), Some([bx, by, bw, bh])] = jump.elements.map(|element| boxes.get(&element).copied()) else { return false };
        let (tall, low) = ((ah - ay).max(bh - by), (ah - ay).min(bh - by));
        let level = ah.min(bh) - ay.max(by);
        let gap = (bx - aw).max(ax - bw);
        tall <= TALL && tall >= 1.5 && low >= 0.5 * tall && level >= 0.6 * low && gap >= GAP * tall && gap <= 2.0 * tall
    };
    found.iter().filter(|(length, jump)| *length >= 0.8 && crosses(jump)).map(|(_, jump)| jump.at).collect()
}

/// What is said of the stops before the jumps `found`, each with the length it leaves uncovered, in the order
/// they sew; nothing without one. A place is given from the design's centre, x to the right and y down.
fn said(plan: &StitchPlan, found: &[(f64, Jump)], names: &Names) -> Option<Diagnostic> {
    let (count, each) = match found.len() {
        0 => return None,
        1 => ("1 stop".to_string(), "It is"),
        many => (format!("{many} stops"), "Each is"),
    };
    let places: Vec<String> = found
        .iter()
        .map(|(length, Jump { ends: [from, _], elements: [_, to], .. })| {
            let to = plan.element(*to).map(|id| called(names.name_of(id.as_str()), id)).unwrap_or_default();
            format!("at ({:.1}, {:.1}) before {to}, {length:.1} mm", from.x(), from.y())
        })
        .collect();
    let message = format!(
        "{count} in the same thread, since this machine cuts the thread at a thread change but at no jump: it cuts there and waits for the start button. {each} before a jump whose thread would lie on top of the design: {}. Places are in mm from the design's centre.",
        places.join("; ")
    );
    Some(Diagnostic::new(Code::AutoStops, message))
}

/// The jumps of `plan` between elements of `reach` that a machine leaves a thread at, each with the length of
/// its straight way, in millimetres, that no stitch sewn after it covers. A thread change or a stop on the way
/// cuts the thread; a trim doesn't, on a machine that makes none. With `meter`'s work.
fn uncovered(plan: &StitchPlan, reach: &BTreeSet<ElementId>, meter: &mut Meter) -> Result<Vec<(f64, Jump)>, Exhausted> {
    let made = |stitch: &Stitch| stitch.origin.element.filter(|&element| plan.element(element).is_some_and(|id| reach.contains(id)));
    let mut sewn: Vec<[Point; 2]> = Vec::new();
    let mut jumps: Vec<Jump> = Vec::new();
    let mut state = ThreadState::default();
    for (b, block) in plan.blocks.iter().enumerate() {
        state.change_thread();
        // The last needle point since the thread was cut, and the jump that left it, by its first entry.
        let mut needle: Option<&Stitch> = None;
        let mut left: Option<(usize, &Stitch)> = None;
        for (i, stitch) in block.stitches.iter().enumerate() {
            meter.charge(1)?;
            match state.enter(b, i, stitch) {
                Entered::Sewn(stitch) => sewn.push([stitch.from, stitch.to]),
                Entered::Started => {
                    if let Some((entry, from)) = left.take()
                        && let (Some(leaves), Some(reaches)) = (made(from), made(stitch))
                    {
                        jumps.push(Jump { at: (b, entry), ends: [from.at, stitch.at], elements: [leaves, reaches], after: sewn.len() });
                    }
                }
                Entered::Jumped => left = left.or(needle.map(|needle| (i, needle))),
                Entered::Trimmed { .. } => {}
                Entered::Stopped => (needle, left) = (None, None),
            }
            if stitch.kind == StitchKind::Normal {
                needle = Some(stitch);
            }
        }
    }
    jumps.into_iter().map(|jump| Ok((shows(jump.ends, sewn.get(jump.after..).unwrap_or_default(), meter)?, jump))).collect()
}

/// How much of the straight way between `ends`, in millimetres, lies under none of the stitches `later`, each
/// [`THREAD`] wide. A unit of `meter`'s work for each stitch, and one for each point looked at on the way for
/// each stitch near it.
pub(crate) fn shows([from, to]: [Point; 2], later: &[[Point; 2]], meter: &mut Meter) -> Result<f64, Exhausted> {
    let length = from.distance(to);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A length in tenths, from 1 on.
    let steps = (length / STEP).ceil().max(1.0) as u32;
    let half = THREAD / 2.0;
    let middle = from.lerp(to, 0.5);
    let near = length / 2.0 + half;
    let mut open: Vec<Point> = (0..steps).map(|k| from.lerp(to, (f64::from(k) + 0.5) / f64::from(steps))).collect();
    for &stitch in later {
        meter.charge(1)?;
        if apart((middle.x(), middle.y()), stitch) <= near * near {
            meter.charge(u64::try_from(open.len()).unwrap_or(u64::MAX))?;
            open.retain(|at| apart((at.x(), at.y()), stitch) > half * half);
        }
    }
    Ok(f64::from(u32::try_from(open.len()).unwrap_or(u32::MAX)) * length / f64::from(steps))
}

#[cfg(test)]
mod tests;
