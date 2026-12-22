//! Each piece of a letter sewn as rows is sewn onward: from near the letter before to near the next
//! (`rows_order` onward, `auto_rows_onward`, `REQ-FONT-070`).
//!
//! **Why.** A letter of a font file is sewn alone in its frame, so that it sews the same wherever it stands
//! (`REQ-FONT-047`): a piece sewn as rows starts and ends where its route starts, and the move to the next letter
//! runs about an advance long. A machine that cuts no jump leaves that thread on the cloth, and one that does ties
//! off and ties in at it. A piece started near the letter before and ended near the next mostly needs no such move.
//! But where the next letter's thread starts is no use if the way there sews a stack of thread, or reaches past the
//! outline. So each piece is sewn 3 ways, and keeps one.
//!
//! **The ways.** The route's, alone in the letter (as with the setting off), and, started near the needle and ended
//! near the next element, its rows in sections (`generators::tatami::sew::sections`) and the route again.
//!
//! **The choice** ([`pick`]). The way that leaves the least jump thread showing ([`showing`], by the covering the stops
//! before jumps are placed by), then the fewest cuts, then the end nearest the next element (in tenths of a
//! millimetre, a machine file's step), then the fewest stitches. Never one whose farthest needle point lies outside
//! the piece's outline farther than the route's by more than [`PAST_ROUTE`], and never one that sews thick: it
//! reads at most [`THIN`], or no thicker than the route's, or within [`NEAR`] of the thinnest. Each is read alone as a
//! letter's ways are read for `REQ-FONT-062` (`kept::on_grids`: the 25 shared grids laid from the letter's pen
//! point, the most thread on a spot of any of them), with the tie-in and the tie-off that assembly sews where its
//! thread is cut. A way that can't be generated or read is passed over; the route's is kept where it can't be read.
//!
//! **The cost.** A letter is no longer planned once wherever it stands, so [`Planned`] keeps each way generated and
//! read for the pieces like it: the same shape and settings in its frame, with the same neighbours there. And the
//! ways are read in the order of the choice, so that the first that reads thin is kept with the others unread.

use std::collections::BTreeMap;

use stitchcraft_core::{Budget, Diagnostic, Point};
use stitchcraft_plan::{ColorBlock, MachineProfile, Provenance, Rgb, Role, Stitch, StitchKind, StitchPlan, Thread};

use super::ends::nearest;
use super::with;
use crate::auto::glyphs::kept;
use crate::design::{DesignSettings, Element};
use crate::generate::{Generated, Generation, generate_with};
use crate::generators::tatami::{BY_ROUTE, IN_SECTIONS, ROWS_ORDER};
use crate::generators::{Approach, Neighbours};
use crate::locks::{tie_in, tie_off};
use crate::moves::SEWN_ANYWHERE;
use crate::stops::shows;

/// A way that reads at most this many fills is thin enough: below it the thickness doesn't decide. The thickest spot
/// of small text sewn by the route lay at 1.98 fills at the median, and the cap is 3.25.
const THIN: f64 = 2.2;
/// Of ways that all read thicker than [`THIN`], how near the thinnest counts as thin as it, in fills.
const NEAR: f64 = 0.15;
/// How much farther outside the piece's outline than the route's farthest needle point a kept way's may lie,
/// in millimetres: a machine file's step.
const PAST_ROUTE: f64 = 0.1;

/// The ways a piece may be sewn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Way {
    /// The route over all its rows, alone in its letter: as with the setting off.
    Route,
    /// Its rows in sections, started near the needle and ended near the next element.
    Sections,
    /// The route, started near the needle and ended near the next element.
    Onward,
}

/// What a way tried leaves between the letters, and how far outside its piece it sews.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reading {
    /// The jump thread it leaves showing from the needle to the next element, in half millimetres.
    shows: i64,
    /// The cuts it needs from the needle to the next element.
    cuts: usize,
    /// How far its end lies from the next element, in tenths of a millimetre.
    end: i64,
    /// Its needle points.
    stitches: usize,
    /// How far its farthest needle point lies outside the piece's outline, in millimetres.
    past: f64,
}

/// Which of `tried` a piece keeps, by its place, as the module's docs say, with `most` the most thread on a spot of
/// the way at a place, in fills, read only for the ways it is asked of; `None` where the route's can't be read and
/// none before it is thin.
fn pick(tried: &[(Way, Reading)], mut most: impl FnMut(usize) -> Option<f64>) -> Option<usize> {
    let (route, past) = tried.iter().enumerate().find(|(_, (way, _))| *way == Way::Route).map(|(at, (_, reading))| (at, reading.past))?;
    let mut order: Vec<(usize, &(Way, Reading))> = tried.iter().enumerate().filter(|(_, (_, reading))| reading.past <= past + PAST_ROUTE).collect();
    order.sort_by_key(|(_, (way, reading))| (reading.shows, reading.cuts, reading.end, reading.stitches, *way));
    let mut read: Vec<(usize, f64)> = Vec::new();
    for (at, _) in order {
        match most(at) {
            Some(fills) if fills <= THIN => return Some(at),
            Some(fills) => read.push((at, fills)),
            None => {}
        }
    }
    let thinnest = read.iter().map(|(_, fills)| *fills).fold(f64::INFINITY, f64::min);
    let limit = read.iter().find(|(at, _)| *at == route)?.1.max(thinnest + NEAR);
    read.into_iter().find(|(_, fills)| *fills <= limit).map(|(at, _)| at)
}

/// Where a piece sews from and to: its neighbours alone in its letter, and with the letters beside it (`None`
/// where it has none beyond its letter), both in its frame.
pub(super) struct Sides {
    pub(super) alone: Neighbours,
    pub(super) beside: Neighbours,
}

/// What planning a letter's pieces has found so far, kept for the pieces like them (`REQ-FONT-070`): a piece of the
/// same shape and settings in the same place of its frame, with the same neighbours there, sews the same, so each
/// way is generated, and read, once.
#[derive(Default)]
pub(super) struct Planned {
    /// Each way generated, by its key ([`Planned::key`]).
    generations: BTreeMap<String, Generation>,
    /// The most thread on a spot of each way generated, by its key and whether its first and its last group are
    /// tied; `None` where it can't be read.
    thickest: BTreeMap<(String, bool, bool), Option<f64>>,
    /// How far each way generated sews outside its piece's outline, by its key; `None` where the work ran out.
    past: BTreeMap<String, Option<f64>>,
}

impl Planned {
    /// The key of `element` generated with `neighbours`, its rows in sections or not: its shape, settings, thread
    /// and clips, and its neighbours' points, every point to a ten-thousandth of a millimetre.
    fn key(element: &Element, neighbours: &Neighbours, sections: bool) -> String {
        let point = |p: &Point| format!("{:.4},{:.4}", p.x(), p.y());
        let line = |line: &Vec<Point>| line.iter().map(point).collect::<Vec<_>>().join(" ");
        let next = match &neighbours.next {
            None => String::new(),
            Some(Approach::Point(p)) => point(p),
            Some(Approach::Shape(lines)) => lines.iter().map(line).collect::<Vec<_>>().join("|"),
            Some(Approach::Area(parts)) => parts
                .iter()
                .map(|part| part.rings().map(|ring| ring.iter().map(point).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("/"))
                .collect::<Vec<_>>()
                .join("|"),
        };
        let needle = neighbours.needle.as_ref().map(point).unwrap_or_default();
        // A word of joined letters is made in the design and taken into its frame, so the same word's outline differs
        // in its last digits from line to line: its points count to a ten-thousandth of a millimetre too.
        // In those here, so that a point is a pair of whole numbers.
        let near = |v: f64| (v * 1e4).round();
        let rounded = element.map(|p| Point::new(near(p.x()), near(p.y())));
        let shape = rounded.as_ref().map_or(&element.shape, |rounded| &rounded.shape);
        let clips = rounded.as_ref().map_or(&element.clips, |rounded| &rounded.clips);
        format!("{shape:?} {:?} {:?} {clips:?} {needle} {next} {sections}", element.params, element.thread)
    }
}

/// What `element`, a letter's piece sewn as rows in its frame, keeps of its ways, as the module's docs say: `sides`
/// its neighbours; `cap` the thickness cap; `left` the stitches left; `planned` what was found for pieces like it.
pub(super) fn chosen(
    element: &Element,
    (settings, profile, budget): (&DesignSettings, &MachineProfile, &Budget),
    left: u32,
    (sides, cap): (&Sides, f64),
    planned: &mut Planned,
) -> Result<Generation, Vec<Diagnostic>> {
    let routed = with(element, &[(ROWS_ORDER, BY_ROUTE.to_string())]);
    let sectioned = with(element, &[(ROWS_ORDER, IN_SECTIONS.to_string())]);
    let mut generate = |neighbours: &Neighbours, sections: bool| -> Result<(String, Generation), Vec<Diagnostic>> {
        let key = Planned::key(element, neighbours, sections);
        // A way kept that no longer fits the stitches left is generated again, which says so as for any element.
        if let Some(generation) = planned.generations.get(&key).filter(|kept| points(kept) <= u64::from(left)) {
            return Ok((key, generation.clone()));
        }
        let element = if sections { &sectioned } else { &routed };
        let generation = generate_with(element, settings, profile, neighbours, budget, &mut Budget { max_stitches: left, ..*budget }.meter())?;
        // What is said of a piece names it, so only what sews with nothing said is kept for another.
        if generation.diagnostics.is_empty() {
            planned.generations.insert(key.clone(), generation.clone());
        }
        Ok((key, generation))
    };
    let first = generate(&sides.alone, false)?;
    let route = first.1.clone();
    let mut ways: Vec<(Way, (String, Generation))> = vec![(Way::Route, first)];
    if let Ok(generation) = generate(&sides.beside, true) {
        ways.push((Way::Sections, generation));
    }
    // With no needle and nothing next beyond its letter, the route sews as alone.
    if sides.beside != sides.alone
        && let Ok(generation) = generate(&sides.beside, false)
    {
        ways.push((Way::Onward, generation));
    }
    let ends = (sides.beside.needle, sides.beside.next.as_ref());
    let outline = crate::generate::approach(element, settings, budget).filter(|offer| matches!(offer, Approach::Area(_)));
    let mut tried: Vec<(Way, Reading)> = Vec::new();
    let mut found: Vec<(String, Cuts, Generation)> = Vec::new();
    for (way, (key, generation)) in ways {
        let read = generation.generated.as_ref().and_then(|sewn| {
            let cuts = cuts(sewn, ends, budget)?;
            let past = outline.as_ref().map_or(Some(0.0), |area| *planned.past.entry(key.clone()).or_insert_with(|| outside(sewn, area, budget)))?;
            let stitches = sewn.groups.iter().map(Vec::len).sum();
            Some((Reading { shows: showing(sewn, ends, budget)?, cuts: cuts.count, end: cuts.end, stitches, past }, cuts))
        });
        if let Some((reading, cuts)) = read {
            tried.push((way, reading));
            found.push((key, cuts, generation));
        }
    }
    let kept = pick(&tried, |at| {
        let (key, cuts, generation) = found.get(at)?;
        let sewn = generation.generated.as_ref()?;
        *planned.thickest.entry((key.clone(), cuts.tied.0, cuts.tied.1)).or_insert_with(|| thickest(sewn, cuts, cap, budget))
    });
    // The route's way unread is kept as it is.
    Ok(kept.and_then(|at| found.into_iter().nth(at)).map_or(route, |(_, _, generation)| generation))
}

/// How many needle points `generation` sews.
fn points(generation: &Generation) -> u64 {
    generation.generated.iter().flat_map(|sewn| &sewn.groups).map(|group| group.len() as u64).sum()
}

/// Where a way's thread is cut, from the needle to the next element.
struct Cuts {
    /// Whether assembly ties in before its first group and ties off after its last: with no needle or one
    /// farther than a sewn move, and with nothing next or a move out longer than that.
    tied: (bool, bool),
    /// Whether the thread is cut between each 2 of its groups, farther apart than a sewn move.
    gaps: Vec<bool>,
    /// How many cuts it needs from the needle to the next element.
    count: usize,
    /// How far its end lies from the next element, in tenths of a millimetre (0 with nothing next).
    end: i64,
}

/// Where `sewn`, a piece in its letter's frame, is cut from `needle` to `next`; `None` where it sews nothing or
/// the work runs out.
fn cuts(sewn: &Generated, (needle, next): (Option<Point>, Option<&Approach>), budget: &Budget) -> Option<Cuts> {
    let firsts: Vec<Point> = sewn.groups.iter().filter_map(|group| group.first().copied()).collect();
    let lasts: Vec<Point> = sewn.groups.iter().filter_map(|group| group.last().copied()).collect();
    let (start, finish) = (*firsts.first()?, *lasts.last()?);
    let away = match next {
        Some(next) => nearest(finish, std::slice::from_ref(next), &mut budget.meter()).ok()?.unwrap_or(0.0),
        None => 0.0,
    };
    let cut_in = needle.is_none_or(|needle| needle.distance(start) > SEWN_ANYWHERE);
    let cut_out = next.is_none() || away > SEWN_ANYWHERE;
    let gaps: Vec<bool> = lasts.iter().zip(firsts.iter().skip(1)).map(|(a, b)| a.distance(*b) > SEWN_ANYWHERE).collect();
    let count = gaps.iter().filter(|gap| **gap).count() + usize::from(needle.is_some() && cut_in) + usize::from(next.is_some() && cut_out);
    #[allow(clippy::cast_possible_truncation)]
    let end = (away * 10.0).round() as i64;
    Some(Cuts { tied: (cut_in, cut_out), gaps, count, end })
}

/// The jump thread `sewn` leaves showing from `needle` to `next`, in half millimetres: of each move longer than a sewn
/// one, what no stitch of the piece sewn after it covers. The way out counts whole: the next letter is not sewn
/// yet, and where it lies over this piece it shows most. `None` where the work runs out.
fn showing(sewn: &Generated, (needle, next): (Option<Point>, Option<&Approach>), budget: &Budget) -> Option<i64> {
    let mut meter = budget.meter();
    let mut total = 0.0;
    let mut from = needle;
    for (k, group) in sewn.groups.iter().enumerate() {
        let (Some(&first), Some(&last)) = (group.first(), group.last()) else { continue };
        if let Some(from) = from.filter(|from| from.distance(first) > SEWN_ANYWHERE) {
            let later: Vec<[Point; 2]> =
                sewn.groups.iter().skip(k).flat_map(|group| group.iter().zip(group.iter().skip(1)).map(|(a, b)| [*a, *b])).collect();
            total += shows([from, first], &later, &mut meter).ok()?;
        }
        from = Some(last);
    }
    if let (Some(from), Some(next)) = (from, next) {
        let away = nearest(from, std::slice::from_ref(next), &mut meter).ok()?.unwrap_or(0.0);
        total += if away > SEWN_ANYWHERE { away } else { 0.0 };
    }
    #[allow(clippy::cast_possible_truncation)]
    Some((total * 2.0).round() as i64)
}

/// The most thread on a spot of the shared grids of `sewn`, a piece in its letter's frame, with the locks its
/// `cuts` add, as assembly sews them; `None` where it can't be read.
fn thickest(sewn: &Generated, cuts: &Cuts, cap: f64, budget: &Budget) -> Option<f64> {
    let mut meter = budget.meter();
    let mut stitches = Vec::new();
    let normal = |at: Point| Stitch { at, kind: StitchKind::Normal, origin: Provenance::plan(Role::Top) };
    for (k, group) in sewn.groups.iter().enumerate() {
        let Some(&first) = group.first() else { continue };
        if !stitches.is_empty() {
            stitches.push(Stitch { at: first, kind: StitchKind::Jump, origin: Provenance::plan(Role::Top) });
        }
        // Between 2 groups it is tied where the thread is cut there, and at either end as the cuts say.
        let tied_in = k.checked_sub(1).map_or(cuts.tied.0, |before| cuts.gaps.get(before) == Some(&true));
        let tied_off = cuts.gaps.get(k).copied().unwrap_or(cuts.tied.1);
        if tied_in {
            stitches.extend(tie_in(group, &sewn.common, &mut meter).ok()?.points.into_iter().map(normal));
        }
        stitches.extend(group.iter().copied().map(normal));
        if tied_off {
            stitches.extend(tie_off(group, &sewn.common, &mut meter).ok()?.points.into_iter().map(normal));
        }
    }
    let plan = StitchPlan { blocks: vec![ColorBlock { thread: Thread::new(Rgb::new(0, 0, 0)), stitches }], elements: Vec::new() };
    let (grids, _) = kept::on_grids(&plan, cap, Point::ORIGIN, &mut meter).ok()??;
    Some(grids.iter().map(|grid| grid.most).fold(0.0, f64::max))
}

/// How far the needle point of `sewn` farthest outside `area` lies outside it, in millimetres; `None` where the
/// work runs out.
fn outside(sewn: &Generated, area: &Approach, budget: &Budget) -> Option<f64> {
    let mut meter = budget.meter();
    let mut most: f64 = 0.0;
    for &p in sewn.groups.iter().flatten() {
        most = most.max(nearest(p, std::slice::from_ref(area), &mut meter).ok()?.unwrap_or(0.0));
    }
    Some(most)
}

#[cfg(test)]
mod tests;
