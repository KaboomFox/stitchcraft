//! `stitch compare BEFORE AFTER`: whether a change made a design sew better or worse (`REQ-CLI-066`).
//!
//! **Why.** Whoever changes a setting, a person or an agent, wants to know what that did. Two reports side by side leave it to the
//! reader to find what differs and to know which way is good. Here each measure says it.
//!
//! **What is compared.** What `stitch inspect` measures of a file ([`Quality`]), and what is said of a design: a warning or an
//! error that is new, or gone. Either side is a design, planned as `stitch plan` plans it, or a machine file. Both are put on
//! the machine's grid first, so that a design and its own file are the same.
//!
//! **What is worse.** Only what costs a person something: a problem, a place too thick, a thread to cut or to change, a stitch
//! the machine sews badly. How many stitches there are and how large the design is are given and judge nothing, for more of them is
//! neither. Whether the design looks as it should no measure says. The picture shows both.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use serde_json::json;
use stitchcraft_core::{Budget, Code, Diagnostic, Point, Severity};
use stitchcraft_plan::{ColorBlock, FormatId, MachineProfile, StitchPlan, profiles};
use stitchcraft_render::{Image, Settings, Style};

use super::inspect::quality::{Judge, Quality, READ_BACK_FILLS, on_grid};
use super::plan::{Source, design_name, machine_for, read_design, sew_design};
use super::report::{self, Report};
use super::{Outcome, Status, asked_profile, distinct};
use crate::cli::CompareArgs;
use crate::{files, trace};

/// The room between the 2 designs in the picture, in millimetres.
const GAP: f64 = 10.0;
/// The longest side of the picture in pixels, and the most and the fewest pixels to a millimetre.
const SIDE: f64 = 1600.0;
const SCALES: [f64; 2] = [2.0, 12.0];
/// How much more or less thick area counts as the same, in mm²: the least the engine's warning counts.
const SAME_AREA: f64 = 1.0;

/// How a measure changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Better,
    Worse,
    Same,
    /// It changed, and that is neither.
    Different,
}

impl Change {
    const fn word(self) -> &'static str {
        match self {
            Change::Better => "better",
            Change::Worse => "worse",
            Change::Same => "same",
            Change::Different => "different",
        }
    }

    /// Of a measure of which less is better, unless it changed by `tolerance` or less.
    fn fewer(before: f64, after: f64, tolerance: f64) -> Change {
        let more = after - before;
        match more.abs() <= tolerance {
            true => Change::Same,
            false if more.is_sign_negative() => Change::Better,
            false => Change::Worse,
        }
    }
}

/// A measure of both sides.
struct Measure {
    /// Its key in the report.
    key: &'static str,
    what: &'static str,
    before: f64,
    after: f64,
    change: Change,
}

/// One side: what sews, and what is said of it.
struct Side {
    plan: StitchPlan,
    quality: Quality,
    problems: Vec<Diagnostic>,
}

/// Runs `stitch compare`.
pub fn run(args: &CompareArgs) -> Outcome {
    let asked = match asked_profile(args.profile.as_deref()) {
        Ok(asked) => asked,
        Err(outcome) => return outcome,
    };
    let mut report = Report::new(args.report.report.as_deref());
    let writes: Vec<&Path> = args.output.iter().map(std::path::PathBuf::as_path).collect();
    if let Err(outcome) = distinct(&[&args.before, &args.after], &report.among(&writes)) {
        return outcome;
    }
    let Some(judge) = Judge::defaults() else {
        return report
            .refuse(String::new(), &[Diagnostic::new(Code::InternalCheckFailed, "The registry has lost a value `stitch compare` judges by.")]);
    };
    // Both are judged for one machine: the one asked for, or the one the design changed is for.
    let profile = match asked.map_or_else(|| machine_of(&args.after), Ok) {
        Ok(profile) => profile,
        Err(outcome) => return outcome,
    };
    let sides = [&args.before, &args.after].map(|path| side(path, args, profile, &judge, &report));
    let [Ok(before), Ok(after)] = sides else {
        let refused = sides.into_iter().find_map(Result::err);
        return refused.unwrap_or_else(|| Outcome::refuse(String::new(), &[]));
    };
    // A design that doesn't sew has nothing to cut and nothing thick, which is no merit: what is said of it judges alone.
    let sew = [&before, &after].iter().all(|side| side.quality.lengths.is_some());
    let measures = if sew { measured(&before.quality, &after.quality, &judge) } else { Vec::new() };
    let [new, gone] = [told_apart(&after.problems, &before.problems), told_apart(&before.problems, &after.problems)];
    let verdict = verdict(&measures, &new, &gone);
    let mut out = String::new();
    let _ = writeln!(out, "{} → {}", args.before.display(), args.after.display());
    let _ = writeln!(out, "  profile   {} ({})", profile.id, profile.name);
    let _ = writeln!(out, "  verdict   {verdict}");
    for m in &measures {
        let _ = writeln!(out, "  {:<10}{}: {} → {}", m.change.word(), m.what, report::tenth(m.before), report::tenth(m.after));
    }
    for (word, said) in new.iter().map(|said| ("new", said)).chain(gone.iter().map(|said| ("gone", said))) {
        let _ = writeln!(out, "  {word:<10}{}", said.headline());
    }
    let entry = |m: &Measure| json!({ "measure": m.key, "what": m.what, "before": report::tenth(m.before), "after": report::tenth(m.after), "change": m.change.word() });
    report.say("before", json!(report::text(&args.before)));
    report.say("after", json!(report::text(&args.after)));
    report.say("profile", json!(profile.id));
    report.say("verdict", json!(verdict));
    report.say("measures", measures.iter().map(entry).collect());
    report.say("new_problems", new.iter().map(|said| report::diagnostic(said)).collect());
    report.say("gone_problems", gone.iter().map(|said| report::diagnostic(said)).collect());
    let image = match args.output.as_ref().map(|path| (path, side_by_side(&before.plan, &after.plan, profile))) {
        Some((path, Ok(image))) => Some((path, image)),
        Some((_, Err(said))) => return report.refuse(String::new(), &[*said]),
        None => None,
    };
    let files: Vec<(&Path, &[u8])> = image.iter().map(|(path, image)| (path.as_path(), image.png.as_slice())).collect();
    if let Err(unwritten) = report.write(&files, &[], "") {
        return unwritten;
    }
    if let Some((path, image)) = &image {
        let _ = writeln!(out, "  picture   {} ({} × {} pixels), before on the left", path.display(), image.width, image.height);
    }
    if let Some(path) = &args.report.report {
        let _ = writeln!(out, "  report    {}", path.display());
    }
    Outcome::done(out)
}

fn bytes_of(path: &Path) -> Result<Vec<u8>, Outcome> {
    files::read_capped(path).map_err(|error| Outcome {
        stdout: String::new(),
        stderr: format!("stitch: cannot read {}: {error}\n", path.display()),
        status: Status::Io,
    })
}

/// Whether `path` is a machine file, by its extension.
fn is_machine_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| FormatId::from_extension(extension).is_some() || extension.eq_ignore_ascii_case("pec"))
}

/// The machine the design at `path` is for, or the reference machine for a machine file.
fn machine_of(path: &Path) -> Result<&'static MachineProfile, Outcome> {
    if is_machine_file(path) { Ok(profiles::REFERENCE) } else { bytes_of(path).map(|bytes| machine_for(None, Source::of(path), &bytes)) }
}

/// The design or the machine file at `path`, as `profile` sews it.
fn side(path: &Path, args: &CompareArgs, profile: &'static MachineProfile, judge: &Judge, report: &Report<'_>) -> Result<Side, Outcome> {
    if trace::is_picture(path) {
        return Err(Outcome::usage("stitch compare takes 2 drawings or machine files: trace a picture first, with `stitch plan --traced`"));
    }
    let (plan, problems) = if is_machine_file(path) {
        (report.reads(path)?.1.plan, Vec::new())
    } else {
        let (source, bytes) = (Source::of(path), bytes_of(path)?);
        let read = args.reading.reading(source);
        let reading = (read, &args.reading.rules_of((source, read.auto), &[], false)[..]);
        let (design, said) = read_design(source, &bytes, reading).map_err(|unread| report.refuse(String::new(), &[unread]))?;
        let sewn = sew_design(&design, said, profile, profile.format, design_name(path));
        (sewn.plan.unwrap_or_default(), sewn.diagnostics.into_iter().filter(|said| said.severity() != Severity::Info).collect())
    };
    let plan = on_grid(&plan);
    let quality = Quality::of(&plan, Some(profile), judge, &mut Budget::DEFAULT.meter())
        .map_err(|exhausted| report.refuse(String::new(), &[exhausted.diagnostic(&Budget::DEFAULT, None)]))?;
    Ok(Side { plan, quality, problems })
}

/// Every measure of `before` and `after`, what judges first.
fn measured(before: &Quality, after: &Quality, judge: &Judge) -> Vec<Measure> {
    let both = |of: &dyn Fn(&Quality) -> f64| [of(before), of(after)];
    let count = |n: usize| n as f64;
    let less = |key, what, tolerance: f64, of: &dyn Fn(&Quality) -> f64| {
        let [before, after] = both(of);
        Measure { key, what, before, after, change: Change::fewer(before, after, tolerance) }
    };
    let fact = |key, what, of: &dyn Fn(&Quality) -> f64| {
        let [before, after] = both(of);
        Measure { key, what, before, after, change: if before == after { Change::Same } else { Change::Different } }
    };
    let thickest = |quality: &Quality| quality.thick.as_ref().map_or(0.0, |thick| thick.thickest);
    let mut spot = less("thickest_fills", "the thickest spot, in fills", READ_BACK_FILLS, &thickest);
    if spot.before < judge.limit && spot.after < judge.limit && spot.change != Change::Same {
        // Below the limit thicker is no worse.
        spot.change = Change::Different;
    }
    vec![
        less("thick_mm2", "area too thick, in mm²", SAME_AREA, &|q| q.thick.as_ref().map_or(0.0, |thick| thick.area)),
        spot,
        less("moves", "moves without sewing", 0.0, &|q| count(q.travel.moves - q.travel.nowhere)),
        less("changes", "thread changes and stops", 0.0, &|q| count(q.stats.changes_including_stops())),
        less("too_short", "stitches too short for the machine", 0.0, &|q| q.outside.as_ref().map_or(0.0, |o| count(o.shorter - o.lock_sized))),
        less("too_long", "stitches too long for the machine", 0.0, &|q| q.outside.as_ref().map_or(0.0, |o| count(o.longer))),
        fact("stitches", "stitches", &|q| count(q.stats.stitches)),
        fact("width_mm", "width, in mm", &|q| q.extent.map_or(0.0, |b| report::tenth(b.width()))),
        fact("height_mm", "height, in mm", &|q| q.extent.map_or(0.0, |b| report::tenth(b.height()))),
    ]
}

/// Those of `these` that `others` hasn't: the same code, said of the same element, as often. Its words hold numbers, which may
/// differ in a problem that stayed.
fn told_apart<'d>(these: &'d [Diagnostic], others: &[Diagnostic]) -> Vec<&'d Diagnostic> {
    let key = |said: &Diagnostic| (said.code.to_string(), said.element.as_ref().map(ToString::to_string));
    let mut there: BTreeMap<_, usize> = BTreeMap::new();
    for said in others {
        *there.entry(key(said)).or_default() += 1;
    }
    these
        .iter()
        .filter(|said| match there.get_mut(&key(said)) {
            Some(left) if *left > 0 => {
                *left -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

/// What all of it comes to: `better`, `worse`, `mixed` or `same`.
fn verdict(measures: &[Measure], new: &[&Diagnostic], gone: &[&Diagnostic]) -> &'static str {
    let any = |change: Change| measures.iter().any(|m| m.change == change);
    match (any(Change::Better) || !gone.is_empty(), any(Change::Worse) || !new.is_empty()) {
        (true, true) => "mixed",
        (true, false) => "better",
        (false, true) => "worse",
        (false, false) => "same",
    }
}

/// Both designs in one picture at one scale, `before` on the left, their middles level.
fn side_by_side(before: &StitchPlan, after: &StitchPlan, profile: &MachineProfile) -> Result<Image, Box<Diagnostic>> {
    let blocks = |plan: &StitchPlan, left: f64| -> (Vec<ColorBlock>, f64, f64) {
        let Some(b) = plan.bounds() else { return (Vec::new(), left, 0.0) };
        let moved = |at: Point| Point::new(at.x() - b.min().x() + left, at.y() - b.center().y()).unwrap_or(at);
        let mut blocks = plan.blocks.clone();
        for stitch in blocks.iter_mut().flat_map(|block| block.stitches.iter_mut()) {
            stitch.at = moved(stitch.at);
        }
        (blocks, left + b.width() + GAP, b.height())
    };
    let (mut both, next, tall) = blocks(before, 0.0);
    let (second, end, taller) = blocks(after, next);
    // Each keeps its own elements out of the picture's plan: the picture needs none.
    both.extend(second);
    let plan = StitchPlan { blocks: both, elements: Vec::new() };
    let longest = (end - GAP).max(tall).max(taller).max(1.0);
    // Truncation is what is wanted: a whole number of pixels a millimetre, within SCALES.
    #[allow(clippy::cast_possible_truncation)]
    let scale = (SIDE / longest).floor().clamp(SCALES[0], SCALES[1]) as f32;
    let settings = Settings::new(Style::Realistic, scale)
        .ok_or_else(|| Box::new(Diagnostic::new(Code::InternalCheckFailed, "The picture's scale is out of range.")))?;
    stitchcraft_render::preview(&plan, profile.trims, settings, &mut Budget::DEFAULT.meter()).map_err(|error| Box::new(error.diagnostic()))
}

#[cfg(test)]
mod tests;
