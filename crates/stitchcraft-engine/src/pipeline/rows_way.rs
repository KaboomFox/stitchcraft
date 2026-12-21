//! Each piece of a letter sewn as rows is sewn the least thick of its ways (`rows_order` least thick,
//! `auto_rows_least_thick`, `REQ-FONT-047`).
//!
//! **Why.** A letter of a font file is sewn alone in its frame, so that it sews the same wherever it stands: its
//! pieces sewn as rows start and end at their first row's start, and the move to the next letter runs about an
//! advance long and is cut, tied in and tied off. And the route over all the rows travels over rows it has sewn.
//! Sewn in sections (`generators::tatami::sew::sections`), started near the letter before and ended near the
//! next, most letters sew less thick and the moves between them are sewn; but letters of script, italic and
//! display faces that break into many small sections stack their travel there. So each piece chooses.
//!
//! **The rule.** The ways are the route's (as without the setting) and the sections', each alone in the letter,
//! and with a letter before or after it, also the route and the sections started near the needle and ended near
//! the next element. Each is read alone as a letter's ways are read for `REQ-FONT-062` (`kept::on_grids`: the 25
//! shared grids laid from the letter's pen point, and the most thread on a spot of any of them). A way that reads
//! thicker than the route's alone by more than [`OVER_ROUTE`] is never kept. Among the ways within [`NEAR`] of the
//! lowest: the fewest cuts (a gap of more than `moves::SEWN_ANYWHERE` between its groups, from the needle to its
//! start, or from its end to the next element), then the end nearest the next element (in tenths of a
//! millimetre, a machine file's step), then the fewest stitches. A way that can't be generated or read is passed
//! over; the route's alone is kept where it can't be read.

use std::collections::BTreeMap;
use std::io::Write as _;

use stitchcraft_core::{Budget, Diagnostic, Point};
use stitchcraft_plan::{ColorBlock, MachineProfile, Provenance, Rgb, Role, Stitch, StitchKind, StitchPlan, Thread};

use super::ends::nearest;
use super::with;
use crate::auto::glyphs::kept;
use crate::design::{DesignSettings, Element};
use crate::generate::{Generated, Generation, generate_with};
use crate::generators::tatami::{IN_SECTIONS, ROWS_ORDER};
use crate::generators::{Approach, Neighbours};
use crate::locks::{tie_in, tie_off};
use crate::moves::SEWN_ANYWHERE;

/// How much thicker than the route's way alone a kept way may read, in fills.
const OVER_ROUTE: f64 = 0.05;
/// How near the lowest reading a way counts as low as it, in fills.
const NEAR: f64 = 0.05;
/// How much farther outside the piece's outline than the route's farthest needle point a kept way's may lie,
/// in millimetres: a machine file's step.
const PAST_ROUTE: f64 = 0.1;

/// The ways a piece may be sewn, by name.
const NAMES: [&str; 4] = ["main", "sections", "ends", "ends,sections"];

/// A way tried: its name's place in [`NAMES`], what it generated, its reading, its cuts, how far its end lies from
/// the next element in tenths of a millimetre, and its stitches.
struct Tried {
    way: usize,
    generation: Generation,
    most: f64,
    cuts: usize,
    end: i64,
    stitches: usize,
    /// How far its farthest needle point lies outside the piece's outline, in millimetres.
    past: f64,
}

/// Where a piece sews from and to: its neighbours alone in its letter, and with the letters beside it (`None`
/// where it has none beyond its letter), both in its frame.
pub(super) struct Sides {
    pub(super) alone: Neighbours,
    pub(super) beside: Neighbours,
}

/// What planning a letter's pieces has found so far, kept for the pieces like them (`REQ-FONT-047`): a piece of the
/// same shape and settings in the same place of its frame, with the same neighbours there, sews the same, so each
/// way is generated, and read, once.
#[derive(Default)]
pub(super) struct Planned {
    /// Each way generated, by its key ([`Planned::key`]).
    generations: BTreeMap<String, Generation>,
    /// The most thread on a spot of each way generated, by its key and whether its first and its last group are
    /// tied; `None` where it can't be read.
    thickest: BTreeMap<(String, bool, bool), Option<f64>>,
    /// How far each way generated sews outside its piece's outline, by its key.
    past: BTreeMap<String, f64>,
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
            Some(Approach::Area(parts)) => {
                parts.iter().map(|part| part.rings().map(|ring| ring.iter().map(point).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("/")).collect::<Vec<_>>().join("|")
            }
        };
        let needle = neighbours.needle.as_ref().map(point).unwrap_or_default();
        // A word of joined letters is made in the design and taken into its frame, so the same word's outline differs
        // in its last digits from line to line: its points count to a ten-thousandth of a millimetre too.
        let near = |v: f64| (v * 1e4).round() / 1e4;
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
    let routed = with(element, &[(ROWS_ORDER, "route".to_string())]);
    let sectioned = with(element, &[(ROWS_ORDER, IN_SECTIONS.to_string())]);
    let mut generate = |neighbours: &Neighbours, sections: bool| -> Result<(String, Generation), Vec<Diagnostic>> {
        let key = Planned::key(element, neighbours, sections);
        if let Some(generation) = planned.generations.get(&key) {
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
    let mut ways: Vec<(usize, (String, Generation))> = vec![(0, first)];
    if let Ok(generation) = generate(&sides.alone, true) {
        ways.push((1, generation));
    }
    // With no needle and nothing next beyond its letter, it sews as alone.
    if sides.beside != sides.alone {
        for (way, sections) in [(2, false), (3, true)] {
            if let Ok(generation) = generate(&sides.beside, sections) {
                ways.push((way, generation));
            }
        }
    }
    let ends = (sides.beside.needle, sides.beside.next.as_ref());
    let mut tried: Vec<Tried> = Vec::new();
    let mut route_way = None;
    let outline = match crate::generate::approach(element, settings, budget) {
        Some(area @ Approach::Area(_)) => Some(area),
        _ => None,
    };
    for (way, (key, generation)) in ways {
        let read = generation.generated.as_ref().and_then(|sewn| {
            let cuts = cuts(sewn, ends, budget)?;
            let thickest = *planned
                .thickest
                .entry((key.clone(), cuts.tied.0, cuts.tied.1))
                .or_insert_with(|| thickest(sewn, &cuts, cap, budget));
            Some((thickest?, cuts))
        });
        let past = match (&outline, generation.generated.as_ref()) {
            (Some(area), Some(sewn)) => *planned.past.entry(key).or_insert_with(|| outside(sewn, area, budget).unwrap_or(f64::INFINITY)),
            _ => 0.0,
        };
        let stitches = generation.generated.as_ref().map_or(0, |sewn| sewn.groups.iter().map(Vec::len).sum());
        match read {
            Some((most, cuts)) => tried.push(Tried { way, generation, most, cuts: cuts.count, end: cuts.end, stitches, past }),
            None if way == 0 => route_way = Some(generation),
            None => {}
        }
    }
    let Some(route_most) = tried.iter().find(|t| t.way == 0).map(|t| t.most) else {
        log(element, "main (unread)", &tried);
        return Ok(route_way.or_else(|| tried.into_iter().next().map(|t| t.generation)).unwrap_or(Generation { generated: None, diagnostics: Vec::new() }));
    };
    let route_past = tried.iter().find(|t| t.way == 0).map_or(0.0, |t| t.past);
    let allowed = |t: &Tried| t.past <= route_past + PAST_ROUTE;
    let lowest = tried.iter().filter(|t| allowed(t)).map(|t| t.most).fold(f64::INFINITY, f64::min);
    let at = tried
        .iter()
        .enumerate()
        .filter(|(_, t)| allowed(t) && t.most <= route_most + OVER_ROUTE && t.most <= lowest + NEAR)
        .min_by_key(|(_, t)| (t.cuts, t.end, t.stitches, t.way))
        .map_or(0, |(at, _)| at);
    let name = tried.get(at).and_then(|t| NAMES.get(t.way)).copied().unwrap_or("main");
    log(element, name, &tried);
    if at < tried.len() { Ok(tried.swap_remove(at).generation) } else { Err(Vec::new()) }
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

/// The most thread on a spot of the shared grids of `sewn`, a piece in its letter's frame, with the locks its
/// `cuts` add, as assembly sews them; `None` where it can't be read.
fn thickest(sewn: &Generated, cuts: &Cuts, cap: f64, budget: &Budget) -> Option<f64> {
    let mut meter = budget.meter();
    let count = sewn.groups.len();
    let mut stitches = Vec::new();
    let normal = |at: Point| Stitch { at, kind: StitchKind::Normal, origin: Provenance::plan(Role::Top) };
    for (k, group) in sewn.groups.iter().enumerate() {
        let Some(&first) = group.first() else { continue };
        if k > 0 {
            stitches.push(Stitch { at: first, kind: StitchKind::Jump, origin: Provenance::plan(Role::Top) });
        }
        let tied_in = if k == 0 { cuts.tied.0 } else { cuts.gaps.get(k - 1).copied().unwrap_or(false) };
        let tied_off = if k + 1 == count { cuts.tied.1 } else { cuts.gaps.get(k).copied().unwrap_or(false) };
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

/// STEP 0 ONLY (taken out before the pull request): with `SC_ROWS_WAY_LOG` set, a line for `element` in that
/// file: the way kept and each way's reading.
fn log(element: &Element, kept: &str, tried: &[Tried]) {
    let Ok(path) = std::env::var("SC_ROWS_WAY_LOG") else { return };
    let ways: Vec<String> = tried
        .iter()
        .map(|t| format!("{}={:.3}/{}/{}/{}/{:.3}", NAMES.get(t.way).copied().unwrap_or("?"), t.most, t.cuts, t.end, t.stitches, t.past))
        .collect();
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}\t{}\t{}", element.id.as_str(), kept, ways.join(" "));
    }
}
