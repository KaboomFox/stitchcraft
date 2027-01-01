//! `stitch join FIRST ADDED -o FILE`: 2 machine files made one, such as a picture and a name.
//!
//! [`crate::join`] says why finished designs are joined, and in what order they sew. The files are read as `stitch convert` reads one
//! and what comes out is written by the same code, so the needle goes down at the places both files have, moved together. The joined
//! design lies in the middle of the hoop of `--profile`, which has to hold it (`SC-E0701`). 2 designs that sew on the same spot lie
//! on each other there, and where that comes out thicker than each was alone it is said (`SC-W0913`).

use std::path::Path;

use serde_json::json;
use stitchcraft_core::{Budget, Code, Diagnostic, Point};
use stitchcraft_engine::baste::basted;
use stitchcraft_formats::Decoded;
use stitchcraft_plan::StitchPlan;
use stitchcraft_plan::profiles::REFERENCE;

use super::convert::{Made, written};
use super::inspect::quality::{Judge, Quality};
use super::report::{self, Report};
use super::{Outcome, asked_profile, distinct, output_format, reader_warnings};
use crate::cli::JoinArgs;
use crate::join::{Place, centred, joined, numbered_on, placed, sewn_box, touch, turned};
use crate::patch;
use crate::rethread;

/// Runs `stitch join`.
pub fn run(args: &JoinArgs) -> Outcome {
    let profile = &match asked_profile(args.profile.as_deref()) {
        Ok(asked) => asked.unwrap_or(*REFERENCE),
        Err(outcome) => return outcome,
    };
    let changes = match rethread::on(&args.thread, profile.palette.palette()) {
        Ok(changes) => changes,
        Err(why) => return Outcome::usage(why),
    };
    let patch = match args.patch.as_ref().map(|patch| patch.on(profile.palette.palette())).transpose() {
        Ok(patch) => patch,
        Err(why) => return Outcome::usage(why),
    };
    let format = match output_format(args.format, &args.output) {
        Ok(format) => format,
        Err(outcome) => return outcome,
    };
    let mut report = Report::new(args.report.report.as_deref());
    let writes: Vec<&Path> = std::iter::once(args.output.as_path()).chain(args.preview.as_deref()).collect();
    if let Err(outcome) = distinct(&[&args.first, &args.added], &report.among(&writes)) {
        return outcome;
    }
    let read = |path: &Path| report.reads(path);
    let ((first_bytes, first), (added_bytes, added)) = match read(&args.first).and_then(|first| Ok((first, read(&args.added)?))) {
        Ok(both) => both,
        Err(outcome) => return outcome,
    };
    report.say("first", report::file(&args.first, &first.format, &first_bytes));
    report.say("added", report::file(&args.added, &added.format, &added_bytes));
    report.say("warnings", json!([&first.warnings, &added.warnings]));
    let warnings = reader_warnings(&first) + &reader_warnings(&added);
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    if format.stores_colors() {
        diagnostics.extend([&first, &added].into_iter().find_map(|file| file.unknown_colors()));
    }
    let names = [&first.name, &added.name].map(String::as_str).into_iter().filter(|name| !name.is_empty()).collect::<Vec<_>>().join(" ");

    let count = first.plan.color_entries().len();
    let added = numbered(added, count);
    let added = placed(&first.plan, args.turn_added.map_or(added.clone(), |turn| turned(added, turn)), place(args));
    let boxes = sewn_box(&first.plan).zip(sewn_box(&added));
    let apart = boxes.is_none_or(|(first, added)| !touch(first, added));
    let alone = if apart { None } else { thick(&[&first.plan, &added]) };
    // Threads are changed by their places in the 2 lists, so before the parts of one go among the other's.
    let parts = first.plan.blocks.len();
    let both = StitchPlan { blocks: first.plan.blocks.into_iter().chain(added.blocks).collect(), elements: Vec::new() };
    let (mut both, unsewn) = rethread::changed(both, &changes);
    diagnostics.extend(unsewn);
    let added = StitchPlan { blocks: both.blocks.split_off(parts), elements: Vec::new() };
    let mut plan = joined(both, added, apart, profile.trims);
    if let Some(patch) = &patch {
        plan = match patch::round(plan, patch, profile) {
            Ok(plan) => plan,
            Err(refused) => return report.refuse(warnings, &[refused]),
        };
    }
    let mut plan = centred(args.turn.map_or(plan.clone(), |turn| turned(plan, turn)));

    if let Some(unfit) = sewn_box(&plan).and_then(|sewn| profile.check_fit(sewn)) {
        let refused = unfit.code == Code::OutsideHoop;
        diagnostics.push(unfit);
        if refused {
            return report.refuse(warnings, &diagnostics);
        }
    }
    diagnostics.extend(alone.zip(thick(&[&plan])).and_then(|(alone, together)| thicker(alone, together)));
    if args.baste {
        let (with, said) = basted(plan, profile, Point::ORIGIN);
        plan = with;
        diagnostics.extend(said);
    }
    let stem = args.output.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let name = if names.is_empty() { stem } else { names };
    let headline = format!("{} and {} → {}", args.first.display(), args.added.display(), format.name());
    let made = Made { plan: &plan, name: &name, headline, warnings, diagnostics, profile: Some(profile) };
    written(made, (&args.output, format), (args.preview.as_deref(), profile.trims, args.cloth.fabric), report)
}

/// The plan of `added`, whose threads, when its file names none, are numbered on after `count` others.
fn numbered(added: Decoded, count: usize) -> StitchPlan {
    if !added.colors { numbered_on(added.plan, count) } else { added.plan }
}

/// Where `args` put the added design.
fn place(args: &JoinArgs) -> Place {
    args.at.map_or(Place::Beside(args.place, args.gap), Place::At)
}

/// The area of `plans`, each measured alone, that sews at the warning's limit or above, in mm², and the limit. None when one can't be
/// measured within the budget.
fn thick(plans: &[&StitchPlan]) -> Option<(f64, f64)> {
    let judge = Judge::defaults()?;
    let mut area = 0.0;
    for plan in plans {
        let quality = Quality::of(plan, None, &judge, &mut Budget::DEFAULT.meter()).ok()?;
        area += quality.thick.map_or(0.0, |thick| thick.area);
    }
    Some((area, judge.limit))
}

/// What is said when 2 designs are thick on a larger area `together` than each `alone`.
fn thicker((alone, limit): (f64, f64), (together, _): (f64, f64)) -> Option<Diagnostic> {
    let more = together - alone;
    (more >= 1.0).then(|| {
        let message = format!(
            "The 2 designs lie on each other, and {more:.1} mm² more than in each alone sews {limit} fills of thread or more. Move them apart, or sew the added one where the first has no stitches."
        );
        Diagnostic::new(Code::AutoThick, message)
    })
}

#[cfg(test)]
mod tests;
