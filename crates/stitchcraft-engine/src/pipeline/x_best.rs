//! EXPERIMENT (x/small-text, `SC_X_SMALL=best`, never merged): each piece of a glyph sewn as rows is sewn every
//! candidate way and one way is kept.
//!
//! **Why.** Round 2 measured `ends,sections` on 1,455 corpus texts: the thickest spot falls by more than 0.3 fills on
//! 706 texts and rises by more than 0.3 on 95, all in letters of script, italic, blackletter and display faces that
//! break into 9 to 45 small sections, where the travel between sections stacks. So the method is right for most
//! letters and wrong for some, and a choice per piece keeps it only where it reads no thicker.
//!
//! **The rule.** The candidates are main's way and `sections`, and with `ends` also `ends` alone and
//! `ends,sections`. Each is read alone as a glyph's ways are read for `REQ-FONT-062` (`auto::glyphs::kept::on_grids`:
//! the 25 shared grids laid from the glyph's pen point, the frame's (0, 0), and the most thread on a spot of any of
//! them). A way that reads thicker than main's by more than [`OVER_MAIN`] is never kept. Among the ways within
//! [`NEAR`] of the lowest: the fewest cuts (a gap of more than 1 mm between its groups, from the needle to its start,
//! or from its end to the next element: `moves::SEWN_ANYWHERE`), then the end nearest the next element (in steps of
//! a tenth of a millimetre, a machine file's step), then the fewest stitches. A way that can't be generated or read
//! is passed over; main's is kept where main's can't be read.
//!
//! With `all` (`SC_X_SMALL=best,all`) a piece sewn as rows that is no glyph's chooses too, between main's way and
//! `sections`, both with main's neighbours (it already starts nearest the needle and ends nearest the next element on
//! main). Its needle and next element count for its cuts only when they have its thread, and a way that needs more
//! cuts than main's is never kept.

use std::io::Write as _;

use stitchcraft_core::{Budget, Diagnostic, Point};
use stitchcraft_plan::{ColorBlock, MachineProfile, Provenance, Rgb, Role, Stitch, StitchKind, StitchPlan, Thread};

use super::ends::nearest;
use crate::auto::glyphs::kept;
use crate::design::{DesignSettings, Element};
use crate::generate::{Generated, Generation, generate_with};
use crate::generators::{Approach, Neighbours};
use crate::moves::SEWN_ANYWHERE;

/// How much thicker than main's way a kept way may read, in fills.
const OVER_MAIN: f64 = 0.05;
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

/// What `element`, a glyph's piece sewn as rows in its frame, keeps of its ways, as the module's docs say: `main` its
/// neighbours on main, `ends` with `ends` (`None` without), `needle` and `next` where the needle is and what the next
/// element offers, both in the frame, whatever the way; `cap` the thickness cap; `left` the stitches left.
#[allow(clippy::too_many_arguments)]
pub(super) fn chosen(
    element: &Element,
    settings: &DesignSettings,
    profile: &MachineProfile,
    budget: &Budget,
    left: u32,
    (main, ends): (&Neighbours, Option<&Neighbours>),
    (needle, next): (Option<Point>, Option<&Approach>),
    cap: f64,
    no_new_cut: bool,
) -> Result<Generation, Vec<Diagnostic>> {
    let generate = |neighbours: &Neighbours, sections: bool| {
        crate::x_small::with_sections(sections, || {
            generate_with(element, settings, profile, neighbours, budget, &mut Budget { max_stitches: left, ..*budget }.meter())
        })
    };
    let first = generate(main, false)?;
    let mut ways: Vec<(usize, Generation)> = vec![(0, first)];
    if let Ok(generation) = generate(main, true) {
        ways.push((1, generation));
    }
    // With no needle and nothing next, `ends` sews as main does.
    if let Some(ends) = ends.filter(|ends| *ends != main) {
        for (way, sections) in [(2, false), (3, true)] {
            if let Ok(generation) = generate(ends, sections) {
                ways.push((way, generation));
            }
        }
    }
    let mut tried: Vec<Tried> = Vec::new();
    let mut main_way = None;
    for (way, generation) in ways {
        let read = generation.generated.as_ref().and_then(|sewn| read(sewn, cap, (needle, next), budget));
        match read {
            Some((most, cuts, end, stitches)) => tried.push(Tried { way, generation, most, cuts, end, stitches }),
            None if way == 0 => main_way = Some(generation),
            None => {}
        }
    }
    let Some(main_most) = tried.iter().find(|t| t.way == 0).map(|t| t.most) else {
        log(element, "main (unread)", &tried);
        return Ok(main_way
            .or_else(|| tried.into_iter().next().map(|t| t.generation))
            .unwrap_or(Generation { generated: None, diagnostics: Vec::new() }));
    };
    // With `no_new_cut` (`all`, a piece that is no glyph's), a way that needs more cuts than main's is never kept.
    let main_cuts = tried.iter().find(|t| t.way == 0).map_or(usize::MAX, |t| t.cuts);
    let allowed = |t: &Tried| !no_new_cut || t.cuts <= main_cuts;
    let lowest = tried.iter().filter(|t| allowed(t)).map(|t| t.most).fold(f64::INFINITY, f64::min);
    let at = tried
        .iter()
        .enumerate()
        .filter(|(_, t)| allowed(t) && t.most <= main_most + OVER_MAIN && t.most <= lowest + NEAR)
        .min_by_key(|(_, t)| (t.cuts, t.end, t.stitches, t.way))
        .map_or(0, |(at, _)| at);
    let name = tried.get(at).and_then(|t| NAMES.get(t.way)).copied().unwrap_or("main");
    log(element, name, &tried);
    if at < tried.len() { Ok(tried.swap_remove(at).generation) } else { Err(Vec::new()) }
}

/// The reading of `sewn`, a piece in its glyph's frame: the most thread on a spot of the shared grids, the cuts it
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

/// With `SC_X_BEST_LOG` set, a line for `element` in that file: the way kept and each way's reading.
fn log(element: &Element, kept: &str, tried: &[Tried]) {
    let Ok(path) = std::env::var("SC_X_BEST_LOG") else { return };
    let ways: Vec<String> =
        tried.iter().map(|t| format!("{}={:.3}/{}/{}/{}", NAMES.get(t.way).copied().unwrap_or("?"), t.most, t.cuts, t.end, t.stitches)).collect();
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}\t{}\t{}", element.id.as_str(), kept, ways.join(" "));
    }
}
