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
//!
//! With `near` beside `all` (`SC_X_SMALL=ends,best,all,near`) such a piece's sections start near the needle and end
//! near the next element (`generators::tatami::sew::x_sections`), and its choice counts the moves: a way whose move
//! in or out is cut (over 1 mm) where main's is sewn is never kept, nor one whose move out is longer than main's by
//! more than [`LONGER_OUT`] even when both are cut; among the ways within [`NEAR`] of the lowest, the fewest cuts,
//! then the shortest moves in and out together, then the fewest stitches. A glyph's choice is as without `near`.
//! Round 6: nor one whose sewn move in or out runs over cloth outside the shapes it joins by more than [`CLOTH`] and
//! more than main's: such a move, sewn straight from a row's lengthened end, lies past the drawn edge.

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

/// With `near`, how much longer than main's a kept way's move out may be, in tenths of a millimetre.
const LONGER_OUT: i64 = 10;
/// With `near` (round 6), how far a sewn move in or out may run over cloth outside the 2 shapes it joins, in
/// millimetres, beyond what main's move does: past this a 0.4 mm thread lies about as far past the drawn edge as the
/// worst of main's on the design sets (0.5 to 0.6 mm), and the move is the cause (round 6, item 1).
const CLOTH: f64 = 0.3;
/// Steps along a move where its distance from the shapes is read, in millimetres.
const CLOTH_STEP: f64 = 0.05;
/// With `near` (round 6, item 2): how far a move in or out may run on top of the face of a piece already sewn, in
/// millimetres, where main's move does not.
const ON_FACE: f64 = 1.0;
/// Cells of the faces of the pieces sewn, in millimetres: a stitch marks its cells and those round them, so the faces
/// close over the gaps between rows (0.4 mm apart).
const FACE_CELL: f64 = 0.2;

/// The faces of the pieces sewn so far (round 6, item 2): the cells their stitches cover.
#[derive(Default)]
pub(super) struct Faces(std::collections::BTreeSet<(i64, i64)>);

impl Faces {
    #[allow(clippy::cast_possible_truncation)]
    fn cell(p: Point) -> (i64, i64) {
        ((p.x() / FACE_CELL).floor() as i64, (p.y() / FACE_CELL).floor() as i64)
    }

    /// Adds the stitches of `sewn` (in the design's frame).
    pub(super) fn add(&mut self, sewn: &Generated) {
        for group in &sewn.groups {
            for pair in group.windows(2) {
                let (Some(&a), Some(&b)) = (pair.first(), pair.get(1)) else { continue };
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let steps = ((a.distance(b) / (FACE_CELL / 2.0)).ceil() as usize).max(1);
                for k in 0..=steps {
                    #[allow(clippy::cast_precision_loss)]
                    let (x, y) = Self::cell(a.lerp(b, k as f64 / steps as f64));
                    for dx in -1..=1 {
                        for dy in -1..=1 {
                            self.0.insert((x + dx, y + dy));
                        }
                    }
                }
            }
        }
    }

    /// How much of the straight move from `a` to `b` lies on these faces, in millimetres.
    fn on(&self, a: Point, b: Point) -> f64 {
        let length = a.distance(b);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let steps = ((length / CLOTH_STEP).ceil() as usize).max(1);
        #[allow(clippy::cast_precision_loss)]
        let on = (0..steps).filter(|&k| self.0.contains(&Self::cell(a.lerp(b, (k as f64 + 0.5) / steps as f64)))).count() as f64;
        #[allow(clippy::cast_precision_loss)]
        let share = on / steps as f64;
        share * length
    }
}

/// The ways a piece may be sewn, by name.
const NAMES: [&str; 4] = ["main", "sections", "ends", "ends,sections"];

/// A way tried: its name's place in [`NAMES`], what it generated, its reading, its cuts, how far its end lies from
/// the next element and its start from the needle in tenths of a millimetre, and its stitches.
struct Tried {
    way: usize,
    generation: Generation,
    most: f64,
    cuts: usize,
    end: i64,
    start: i64,
    /// Whether its move out and its move in are cut (over `SEWN_ANYWHERE`).
    cut: (bool, bool),
    /// With `near`, how far its sewn move in or out runs outside the shapes it joins, the more of the 2, in
    /// millimetres (0 for a move that is cut).
    cloth: f64,
    /// With `near`, how far its move in or out runs on top of pieces already sewn, the more of the 2, in millimetres.
    face: f64,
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
    prev: Option<&Approach>,
    faces: &Faces,
) -> Result<Generation, Vec<Diagnostic>> {
    let near = no_new_cut && crate::x_small::on("near");
    let generate = |neighbours: &Neighbours, sections: bool| {
        crate::x_small::with_near(near && sections, || {
            crate::x_small::with_sections(sections, || {
                generate_with(element, settings, profile, neighbours, budget, &mut Budget { max_stitches: left, ..*budget }.meter())
            })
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
    // With `near`, the shapes a move in or out joins: the piece's own, the element sewn before and the next.
    let own = near.then(|| crate::generate::approach(element, settings, budget)).flatten();
    for (way, generation) in ways {
        let read = generation.generated.as_ref().and_then(|sewn| read(sewn, cap, (needle, next), budget));
        let cloth = match (near, generation.generated.as_ref()) {
            (true, Some(sewn)) => on_cloth(sewn, (needle, next), (own.as_ref(), prev), budget).unwrap_or(0.0),
            _ => 0.0,
        };
        let face = match (near, generation.generated.as_ref()) {
            (true, Some(sewn)) => on_faces(sewn, (needle, next), faces, budget).unwrap_or(0.0),
            _ => 0.0,
        };
        match read {
            Some((most, cuts, (end, start, cut), stitches)) => tried.push(Tried { way, generation, most, cuts, end, start, cut, cloth, face, stitches }),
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
    let (main_end, main_cut, main_cloth, main_face) =
        tried.iter().find(|t| t.way == 0).map_or((0, (false, false), 0.0, 0.0), |t| (t.end, t.cut, t.cloth, t.face));
    // With `near`, the moves count: none cut where main's is sewn, and the move out no longer than main's by more
    // than `LONGER_OUT`.
    let moves_ok = |t: &Tried| {
        !near
            || (!(t.cut.0 && !main_cut.0)
                && !(t.cut.1 && !main_cut.1)
                && t.end <= main_end + LONGER_OUT
                && (t.cloth <= CLOTH || t.cloth <= main_cloth + CLOTH_STEP)
                && (t.face <= ON_FACE || main_face > ON_FACE))
    };
    let allowed = |t: &Tried| (!no_new_cut || t.cuts <= main_cuts) && moves_ok(t);
    let lowest = tried.iter().filter(|t| allowed(t)).map(|t| t.most).fold(f64::INFINITY, f64::min);
    let at = tried
        .iter()
        .enumerate()
        .filter(|(_, t)| allowed(t) && t.most <= main_most + OVER_MAIN && t.most <= lowest + NEAR)
        .min_by_key(|(_, t)| if near { (t.cuts, t.start + t.end, t.stitches, t.way) } else { (t.cuts, t.end, t.stitches, t.way) })
        .map_or(0, |(at, _)| at);
    let name = tried.get(at).and_then(|t| NAMES.get(t.way)).copied().unwrap_or("main");
    log(element, name, &tried);
    if at < tried.len() { Ok(tried.swap_remove(at).generation) } else { Err(Vec::new()) }
}

/// The reading of `sewn`, a piece in its glyph's frame: the most thread on a spot of the shared grids, the cuts it
/// needs from `needle` to `next`, how far its end lies from `next` and its start from `needle` in tenths of a
/// millimetre (0 with nothing next or no needle) and whether each of those 2 moves is cut, and its stitches. `None` where it can't be read.
#[allow(clippy::type_complexity)] // EXPERIMENT
fn read(sewn: &Generated, cap: f64, (needle, next): (Option<Point>, Option<&Approach>), budget: &Budget) -> Option<(f64, usize, (i64, i64, (bool, bool)), usize)> {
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
    let inward = needle.map_or(0.0, |needle| needle.distance(start));
    cuts += usize::from(inward > SEWN_ANYWHERE);
    let away = match next {
        Some(next) => nearest(finish, std::slice::from_ref(next), &mut meter).ok()?.unwrap_or(0.0),
        None => 0.0,
    };
    cuts += usize::from(away > SEWN_ANYWHERE);
    #[allow(clippy::cast_possible_truncation)]
    let tenths = |mm: f64| (mm * 10.0).round() as i64;
    Some((most, cuts, (tenths(away), tenths(inward), (away > SEWN_ANYWHERE, inward > SEWN_ANYWHERE)), count))
}

/// How far `sewn`'s sewn moves (1 mm or less) from `needle` to its start and from its end to the nearest point of
/// `next` run outside the shapes they join (`own` with the element before for the move in, `own` with `next` for the
/// move out): the most of either, in millimetres. `None` where it can't be read.
fn on_cloth(sewn: &Generated, (needle, next): (Option<Point>, Option<&Approach>), (own, prev): (Option<&Approach>, Option<&Approach>), budget: &Budget) -> Option<f64> {
    let mut meter = budget.meter();
    let start = sewn.groups.iter().find_map(|group| group.first().copied())?;
    let finish = sewn.groups.iter().rev().find_map(|group| group.last().copied())?;
    let mut most: f64 = 0.0;
    let mut moves: Vec<(Point, Point, Vec<&Approach>)> = Vec::new();
    if let Some(needle) = needle.filter(|needle| needle.distance(start) <= SEWN_ANYWHERE) {
        moves.push((needle, start, own.into_iter().chain(prev).collect()));
    }
    if let Some(next) = next
        && let Some(to) = nearest_point(finish, next, &mut meter)
        && finish.distance(to) <= SEWN_ANYWHERE
    {
        moves.push((finish, to, own.into_iter().chain(Some(next)).collect()));
    }
    for (a, b, shapes) in moves {
        let shapes: Vec<Approach> = shapes.into_iter().cloned().collect();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let steps = ((a.distance(b) / CLOTH_STEP).ceil() as usize).max(1);
        for k in 0..=steps {
            #[allow(clippy::cast_precision_loss)]
            let p = a.lerp(b, k as f64 / steps as f64);
            most = most.max(nearest(p, &shapes, &mut meter).ok()??);
        }
    }
    Some(most)
}

/// How far `sewn`'s move in (from `needle` to its start; its own stitches not yet sewn) and its move out (from its end
/// to the nearest point of `next`, over its own face too) run on top of the faces of the pieces sewn: the more of the 2.
fn on_faces(sewn: &Generated, (needle, next): (Option<Point>, Option<&Approach>), faces: &Faces, budget: &Budget) -> Option<f64> {
    let mut meter = budget.meter();
    let start = sewn.groups.iter().find_map(|group| group.first().copied())?;
    let finish = sewn.groups.iter().rev().find_map(|group| group.last().copied())?;
    let inward = needle.map_or(0.0, |needle| faces.on(needle, start));
    let outward = match next.and_then(|next| nearest_point(finish, next, &mut meter)) {
        Some(to) => {
            let mut with_own = Faces(faces.0.clone());
            with_own.add(sewn);
            with_own.on(finish, to)
        }
        None => 0.0,
    };
    Some(inward.max(outward))
}

/// The point of `offer` nearest `p` (`p` itself inside an area).
fn nearest_point(p: Point, offer: &Approach, meter: &mut stitchcraft_core::Meter) -> Option<Point> {
    match offer {
        Approach::Point(q) => Some(*q),
        Approach::Shape(lines) => {
            let lines: Vec<&[Point]> = lines.iter().map(Vec::as_slice).collect();
            crate::normalize::near::nearest_to_point(&lines, p, meter).ok()?.map(|(q, _)| q)
        }
        Approach::Area(parts) => {
            if parts.iter().any(|part| part.covers(p)) {
                return Some(p);
            }
            let rings: Vec<&[Point]> = parts.iter().flat_map(|part| part.rings()).collect();
            crate::normalize::near::nearest_to_point(&rings, p, meter).ok()?.map(|(q, _)| q)
        }
    }
}

/// With `SC_X_BEST_LOG` set, a line for `element` in that file: the way kept and each way's reading.
fn log(element: &Element, kept: &str, tried: &[Tried]) {
    let Ok(path) = std::env::var("SC_X_BEST_LOG") else { return };
    let ways: Vec<String> =
        tried.iter().map(|t| format!("{}={:.3}/{}/{}/{}/{}/{:.2}/{:.2}", NAMES.get(t.way).copied().unwrap_or("?"), t.most, t.cuts, t.end, t.stitches, t.start, t.cloth, t.face)).collect();
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}\t{}\t{}", element.id.as_str(), kept, ways.join(" "));
    }
}
