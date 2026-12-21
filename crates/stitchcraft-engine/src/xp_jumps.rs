//! EXPERIMENT (x/jump-threads), never merged: the jump threads a plan leaves on a machine that cuts only at
//! thread changes and stops, read as the experiment's measure reads a machine file (`xp/jump-threads/jumps.py`).
//!
//! Each run of jumps between 2 needle points sewn in one thread, with no thread change or stop between them,
//! leaves a thread along its straight line. The part of it that no stitch sewn after it lies on (a stitch covers
//! half a thread's width each side) shows: over fabric, or on top of thread sewn before. The plan's points are
//! read rounded to 0.1 mm, where the machine file puts them.

use stitchcraft_core::{Meter, Point};
use stitchcraft_plan::{StitchKind, StitchPlan};

/// The side of a cell of the grid, in millimetres.
const CELL: f64 = 0.1;
/// Half a thread's width, in millimetres.
const HALF: f64 = 0.2;
/// The step along a jump at which it is looked at, in millimetres.
const STEP: f64 = 0.1;

/// The longest uncovered stretch of a jump thread and the sum of them, in millimetres; `None` when the work
/// of `meter` runs out or the plan has no sewn point.
pub(crate) fn uncovered(plan: &StitchPlan, meter: &mut Meter) -> Option<(f64, f64)> {
    // Every entry in sewing order: its point (rounded), whether it is sewn, and where a thread change or stop
    // came just before it.
    let mut points: Vec<(Point, StitchKind, bool)> = Vec::new();
    for block in &plan.blocks {
        let mut cut = true;
        for stitch in &block.stitches {
            let at = stitch.at.to_tenths().map_or(stitch.at, |(x, y)| Point::from_tenths(x, y));
            points.push((at, stitch.kind, cut));
            cut = stitch.kind == StitchKind::Stop;
        }
    }
    let sewn = || points.iter().filter(|(_, kind, _)| *kind == StitchKind::Normal).map(|(at, _, _)| *at);
    let (lo_x, lo_y) = sewn().fold((f64::INFINITY, f64::INFINITY), |(x, y), p| (x.min(p.x()), y.min(p.y())));
    let (hi_x, hi_y) = sewn().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |(x, y), p| (x.max(p.x()), y.max(p.y())));
    if !lo_x.is_finite() {
        return None;
    }
    let (min_x, min_y) = (lo_x - 1.0, lo_y - 1.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A design's size in cells.
    let (w, h) = (((hi_x - min_x + 1.0) / CELL) as usize + 1, ((hi_y - min_y + 1.0) / CELL) as usize + 1);
    meter.charge(u64::try_from(w.saturating_mul(h)).unwrap_or(u64::MAX)).ok()?;
    let mut last = vec![0_usize; w * h];
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let cell = |p: (f64, f64)| (((p.0 - min_x) / CELL).floor().max(0.0) as usize, ((p.1 - min_y) / CELL).floor().max(0.0) as usize);
    for (i, pair) in points.windows(2).enumerate() {
        let (Some(&(from, _, _)), Some(&(to, kind, _))) = (pair.first(), pair.last()) else { continue };
        if kind != StitchKind::Normal {
            continue;
        }
        let (a, b) = (cell((from.x().min(to.x()) - HALF, from.y().min(to.y()) - HALF)), cell((from.x().max(to.x()) + HALF, from.y().max(to.y()) + HALF)));
        meter.charge(u64::try_from((b.0 - a.0 + 1) * (b.1 - a.1 + 1)).unwrap_or(u64::MAX)).ok()?;
        for y in a.1..=b.1.min(h - 1) {
            for x in a.0..=b.0.min(w - 1) {
                #[allow(clippy::cast_precision_loss)]
                let centre = (min_x + (x as f64 + 0.5) * CELL, min_y + (y as f64 + 0.5) * CELL);
                if apart(centre, from, to) <= HALF * HALF
                    && let Some(slot) = last.get_mut(y * w + x)
                {
                    *slot = i + 1;
                }
            }
        }
    }
    let (mut longest, mut sum) = (0.0_f64, 0.0);
    let mut i = 1;
    let mut sewn_yet = points.first().is_some_and(|(_, kind, _)| *kind == StitchKind::Normal);
    while i < points.len() {
        let kind = points.get(i).map(|p| p.1);
        if kind == Some(StitchKind::Normal) {
            sewn_yet = true;
            i += 1;
            continue;
        }
        if kind != Some(StitchKind::Jump) {
            i += 1;
            continue;
        }
        let start = i;
        let mut cut = points.get(i).is_some_and(|p| p.2);
        while points.get(i).is_some_and(|p| p.1 != StitchKind::Normal) {
            cut |= points.get(i).is_some_and(|p| p.2 || p.1 == StitchKind::Stop);
            i += 1;
        }
        let (Some(&(from, _, _)), Some(&(to, _, end_cut))) = (points.get(start - 1), points.get(i)) else { break };
        if !sewn_yet || cut || end_cut || from.distance(to) < STEP {
            continue;
        }
        let length = from.distance(to);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let n = ((length / STEP) as usize).max(1);
        meter.charge(u64::try_from(n).unwrap_or(u64::MAX)).ok()?;
        #[allow(clippy::cast_precision_loss)]
        let open = (0..n)
            .filter(|k| {
                let t = (*k as f64 + 0.5) / n as f64;
                let (x, y) = cell((from.x() + (to.x() - from.x()) * t, from.y() + (to.y() - from.y()) * t));
                last.get(y * w + x).is_none_or(|&l| l <= i - 1)
            })
            .count();
        #[allow(clippy::cast_precision_loss)]
        let shows = open as f64 * length / n as f64;
        longest = longest.max(shows);
        sum += shows;
    }
    Some((longest, sum))
}

/// The square of the distance from `p` to the segment from `a` to `b`.
fn apart(p: (f64, f64), a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 { (((p.0 - a.x()) * dx + (p.1 - a.y()) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (a.x() + t * dx - p.0, a.y() + t * dy - p.1);
    x * x + y * y
}
