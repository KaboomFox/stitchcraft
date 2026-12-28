//! How much of the loose thread of a plan shows (`REQ-AUTO-274`): the thread that a jump inside a colour leaves on a machine that cuts
//! none, where no later stitch covers it and it doesn't lie on its own colour. 2 ways to sew one design are told apart by it.

use std::collections::BTreeMap;

use stitchcraft_core::{Exhausted, Meter, Point};
use stitchcraft_plan::thickness::THREAD;
use stitchcraft_plan::{Entered, Rgb, StitchKind, StitchPlan, ThreadState};

use crate::moves::apart;

/// How far apart the points of a jump are at which its thread is looked at, in millimetres.
const STEP: f64 = 0.2;

/// The loose thread of `plan` that shows, in millimetres. A unit of `meter` for each stitch and jump compared, and one for each point
/// of the jump where the stitch lies near it.
pub(crate) fn shown(plan: &StitchPlan, meter: &mut Meter) -> Result<f64, Exhausted> {
    let mut sewn: Vec<([Point; 2], Rgb)> = Vec::new();
    let mut jumps: Vec<([Point; 2], Rgb, usize)> = Vec::new();
    let mut state = ThreadState::default();
    for (b, block) in plan.blocks.iter().enumerate() {
        state.change_thread();
        let colour = block.thread.color;
        let (mut needle, mut left): (Option<Point>, Option<Point>) = (None, None);
        for (i, stitch) in block.stitches.iter().enumerate() {
            meter.charge(1)?;
            match state.enter(b, i, stitch) {
                Entered::Sewn(stitch) => sewn.push(([stitch.from, stitch.to], colour)),
                Entered::Started => {
                    if let Some(from) = left.take() {
                        jumps.push(([from, stitch.at], colour, sewn.len()));
                    }
                }
                Entered::Jumped => left = left.or(needle),
                Entered::Trimmed { .. } => {}
                Entered::Stopped => (needle, left) = (None, None),
            }
            if stitch.kind == StitchKind::Normal {
                needle = Some(stitch.at);
            }
        }
    }
    let half = THREAD / 2.0;
    let mut all = 0.0;
    for ([from, to], own, after) in jumps {
        let length = from.distance(to);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A length in fifths of a millimetre, from 1 on.
        let steps = (length / STEP).ceil().max(1.0) as u32;
        // Each point still open, and whether it lies on its own colour.
        let mut open: Vec<(Point, bool)> = (0..steps).map(|k| (from.lerp(to, (f64::from(k) + 0.5) / f64::from(steps)), false)).collect();
        let (left, right) = (from.x().min(to.x()) - half, from.x().max(to.x()) + half);
        let (top, foot) = (from.y().min(to.y()) - half, from.y().max(to.y()) + half);
        meter.charge(sewn.len() as u64)?;
        for (at, &([a, b], colour)) in sewn.iter().enumerate() {
            if a.x().max(b.x()) < left || a.x().min(b.x()) > right || a.y().max(b.y()) < top || a.y().min(b.y()) > foot {
                continue;
            }
            meter.charge(open.len() as u64)?;
            let lies = |p: Point| apart((p.x(), p.y()), [a, b]) <= half * half;
            if at < after {
                open.iter_mut().filter(|(p, _)| lies(*p)).for_each(|(_, on)| *on = colour == own);
            } else {
                open.retain(|(p, _)| !lies(*p));
            }
        }
        let bare = open.iter().filter(|(_, on)| !on).count();
        all += f64::from(u32::try_from(bare).unwrap_or(u32::MAX)) * length / f64::from(steps);
    }
    Ok(all)
}

/// The side of a square cell in which 2 plans are compared, in millimetres: as wide as a thread.
const CELL: f64 = THREAD;

/// The thread that shows in each cell where `plan` sews: that of the last stitch over it. The thread of a jump is none. A unit of
/// `meter` for each cell a stitch goes over.
fn on_top(plan: &StitchPlan, meter: &mut Meter) -> Result<BTreeMap<(i32, i32), Rgb>, Exhausted> {
    let mut top = BTreeMap::new();
    let mut state = ThreadState::default();
    for (b, block) in plan.blocks.iter().enumerate() {
        state.change_thread();
        for (i, stitch) in block.stitches.iter().enumerate() {
            meter.charge(1)?;
            let Entered::Sewn(stitch) = state.enter(b, i, stitch) else { continue };
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A length in cells, from 1 on.
            let steps = (stitch.from.distance(stitch.to) / CELL).ceil().max(1.0) as u32;
            meter.charge(u64::from(steps))?;
            for k in 0..=steps {
                let at = stitch.from.lerp(stitch.to, f64::from(k) / f64::from(steps));
                #[allow(clippy::cast_possible_truncation)] // A place in a hoop, in cells.
                let cell = ((at.x() / CELL).floor() as i32, (at.y() / CELL).floor() as i32);
                top.insert(cell, block.thread.color);
            }
        }
    }
    Ok(top)
}

/// The least share that a thread of `before` keeps in `after` of the cells it shows in, from 0 to 1: a cell is lost where another
/// thread shows. 1 for a plan that sews nothing.
pub(crate) fn kept(before: &StitchPlan, after: &StitchPlan, meter: &mut Meter) -> Result<f64, Exhausted> {
    let (before, after) = (on_top(before, meter)?, on_top(after, meter)?);
    let mut threads: BTreeMap<Rgb, (u32, u32)> = BTreeMap::new();
    for (cell, thread) in &before {
        meter.charge(1)?;
        let (all, lost) = threads.entry(*thread).or_default();
        *all += 1;
        *lost += u32::from(after.get(cell).is_some_and(|other| other != thread));
    }
    Ok(threads.values().map(|&(all, lost)| 1.0 - f64::from(lost) / f64::from(all)).fold(1.0, f64::min))
}

#[cfg(test)]
mod tests;
