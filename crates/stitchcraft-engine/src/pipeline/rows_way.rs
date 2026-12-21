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
use crate::moves::SEWN_ANYWHERE;

/// How much thicker than the route's way alone a kept way may read, in fills.
const OVER_ROUTE: f64 = 0.05;
/// How near the lowest reading a way counts as low as it, in fills.
const NEAR: f64 = 0.05;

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
}

/// Where a piece sews from and to: its neighbours alone in its letter, and with the letters beside it (`None`
/// where it has none beyond its letter), both in its frame.
pub(super) struct Sides {
    pub(super) alone: Neighbours,
    pub(super) beside: Neighbours,
}

/// What `element`, a letter's piece sewn as rows in its frame, keeps of its ways, as the module's docs say: `sides`
/// its neighbours; `cap` the thickness cap; `left` the stitches left.
pub(super) fn chosen(
    element: &Element,
    (settings, profile, budget): (&DesignSettings, &MachineProfile, &Budget),
    left: u32,
    sides: &Sides,
    cap: f64,
) -> Result<Generation, Vec<Diagnostic>> {
    let routed = with(element, &[(ROWS_ORDER, "route".to_string())]);
    let sectioned = with(element, &[(ROWS_ORDER, IN_SECTIONS.to_string())]);
    let generate = |neighbours: &Neighbours, sections: bool| {
        let element = if sections { &sectioned } else { &routed };
        generate_with(element, settings, profile, neighbours, budget, &mut Budget { max_stitches: left, ..*budget }.meter())
    };
    let first = generate(&sides.alone, false)?;
    let mut ways: Vec<(usize, Generation)> = vec![(0, first)];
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
    for (way, generation) in ways {
        let read = generation.generated.as_ref().and_then(|sewn| read(sewn, cap, ends, budget));
        match read {
            Some((most, cuts, end, stitches)) => tried.push(Tried { way, generation, most, cuts, end, stitches }),
            None if way == 0 => route_way = Some(generation),
            None => {}
        }
    }
    let Some(route_most) = tried.iter().find(|t| t.way == 0).map(|t| t.most) else {
        log(element, "main (unread)", &tried);
        return Ok(route_way.or_else(|| tried.into_iter().next().map(|t| t.generation)).unwrap_or(Generation { generated: None, diagnostics: Vec::new() }));
    };
    let lowest = tried.iter().map(|t| t.most).fold(f64::INFINITY, f64::min);
    let at = tried
        .iter()
        .enumerate()
        .filter(|(_, t)| t.most <= route_most + OVER_ROUTE && t.most <= lowest + NEAR)
        .min_by_key(|(_, t)| (t.cuts, t.end, t.stitches, t.way))
        .map_or(0, |(at, _)| at);
    let name = tried.get(at).and_then(|t| NAMES.get(t.way)).copied().unwrap_or("main");
    log(element, name, &tried);
    if at < tried.len() { Ok(tried.swap_remove(at).generation) } else { Err(Vec::new()) }
}

/// The reading of `sewn`, a piece in its letter's frame: the most thread on a spot of the shared grids, the cuts it
/// needs from `needle` to `next`, how far its end lies from `next` in tenths of a millimetre (0 with nothing next) and
/// its stitches. `None` where it can't be read.
fn read(sewn: &Generated, cap: f64, (needle, next): (Option<Point>, Option<&Approach>), budget: &Budget) -> Option<(f64, usize, i64, usize)> {
    let thread = Thread::new(Rgb::new(0, 0, 0));
    let mut stitches = Vec::new();
    for group in &sewn.groups {
        for (k, &at) in group.iter().enumerate() {
            if k == 0 && !stitches.is_empty() {
                stitches.push(Stitch { at, kind: StitchKind::Jump, origin: Provenance::plan(Role::Top) });
            }
            stitches.push(Stitch { at, kind: StitchKind::Normal, origin: Provenance::plan(Role::Top) });
        }
    }
    let count = sewn.groups.iter().map(Vec::len).sum();
    let plan = StitchPlan { blocks: vec![ColorBlock { thread, stitches }], elements: Vec::new() };
    let mut meter = budget.meter();
    let (grids, _) = kept::on_grids(&plan, cap, Point::ORIGIN, &mut meter).ok()??;
    let most = grids.iter().map(|grid| grid.most).fold(0.0, f64::max);
    let firsts = sewn.groups.iter().filter_map(|group| group.first().copied());
    let lasts = sewn.groups.iter().filter_map(|group| group.last().copied());
    let mut cuts = lasts.clone().zip(firsts.clone().skip(1)).filter(|(a, b)| a.distance(*b) > SEWN_ANYWHERE).count();
    let (start, finish) = (firsts.clone().next()?, lasts.clone().last()?);
    cuts += usize::from(needle.is_some_and(|needle| needle.distance(start) > SEWN_ANYWHERE));
    let away = match next {
        Some(next) => nearest(finish, std::slice::from_ref(next), &mut meter).ok()?.unwrap_or(0.0),
        None => 0.0,
    };
    cuts += usize::from(away > SEWN_ANYWHERE);
    #[allow(clippy::cast_possible_truncation)]
    let end = (away * 10.0).round() as i64;
    Some((most, cuts, end, count))
}

/// STEP 0 ONLY (taken out before the pull request): with `SC_ROWS_WAY_LOG` set, a line for `element` in that
/// file: the way kept and each way's reading.
fn log(element: &Element, kept: &str, tried: &[Tried]) {
    let Ok(path) = std::env::var("SC_ROWS_WAY_LOG") else { return };
    let ways: Vec<String> = tried
        .iter()
        .map(|t| format!("{}={:.3}/{}/{}/{}", NAMES.get(t.way).copied().unwrap_or("?"), t.most, t.cuts, t.end, t.stitches))
        .collect();
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}\t{}\t{}", element.id.as_str(), kept, ways.join(" "));
    }
}
