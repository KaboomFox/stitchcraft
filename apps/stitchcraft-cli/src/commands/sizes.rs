//! `stitch plan DESIGN -o FILE --sizes 60,80,100`: a machine file for each size, such as a logo for a cap, a shirt and a bag (roadmap step
//! M16.17, `REQ-CLI-081`).
//!
//! **Why each is planned.** A finished design made half as large has its stitches twice as close. So each size is what `stitch plan --size`
//! makes of the design, with the stitches that size needs, and a line too thin for a satin column at one size may be one at another.
//!
//! **All or none**, as for the names of a list ([`super::names`]): a size that the hoop doesn't hold is told, and no file is written.

use std::path::{Path, PathBuf};

use serde_json::Value;
use stitchcraft_formats::Decoded;
use stitchcraft_plan::profiles::REFERENCE;

use super::many::{All, One, no_folder, of, refusal, told};
use super::plan;
use super::report::Report;
use super::{Outcome, Status, asked_profile, distinct, output_format, read_machine_file};
use crate::cli::PlanArgs;
use crate::files::{self, Scratch};
use crate::resize::Size;
use crate::subject::Provider;

/// The most sizes at once: a photo takes up to a minute for each.
const MOST: usize = 20;

/// Runs `stitch plan` for each of its `--sizes`.
pub fn run(args: &PlanArgs, models: &Provider) -> Outcome {
    let format = match output_format(args.format, &args.output) {
        Ok(format) => format,
        Err(outcome) => return outcome,
    };
    let mut sizes: Vec<Size> = Vec::new();
    for size in &args.sizes {
        if !sizes.contains(size) {
            sizes.push(*size);
        }
    }
    if sizes.len() > MOST {
        return Outcome::usage(format!("{} sizes are too many at once: give at most {MOST}", sizes.len()));
    }
    let paths: Vec<PathBuf> = sizes.iter().map(|size| of_size(&args.output, *size)).collect();
    let mut report = Report::new(args.report.as_deref());
    let writes: Vec<&Path> = paths.iter().map(PathBuf::as_path).chain(args.preview.as_deref()).collect();
    if let Err(outcome) = distinct(&[&args.design], &report.among(&writes)) {
        return outcome;
    }
    let scratch = match Scratch::beside(&std::env::temp_dir().join("stitch-sizes")) {
        Ok(scratch) => scratch,
        Err(error) => return no_folder(&std::env::temp_dir(), &error),
    };

    let (mut made, mut refused) = (Vec::with_capacity(sizes.len()), Vec::new());
    for (size, path) in sizes.into_iter().zip(paths) {
        // A design is called what its file is.
        let file = scratch.path().join(path.file_name().unwrap_or_default());
        let kept = scratch.path().join("report.json");
        let mut one = args.clone();
        (one.sizes, one.tracing.size) = (Vec::new(), Some(size));
        (one.output, one.preview, one.report) = (file.clone(), None, Some(kept.clone()));
        let outcome = plan::run_with(&one, models);
        if !matches!(outcome.status, Status::Done | Status::DesignErrors) {
            if leaves_a_bundle(outcome.status) {
                // What it says of the bundle names this folder.
                std::mem::forget(scratch);
            }
            return outcome;
        }
        let said: Value = match files::read_capped(&kept) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
            Err(error) => return Outcome::unread(&kept, &error),
        };
        let name = called(size);
        if outcome.status == Status::DesignErrors {
            refused.extend(told(&said).map(|(code, message)| of(&name, code, message)));
            continue;
        }
        match read_machine_file(&file) {
            Ok(Ok((bytes, Decoded { plan, .. }))) => made.push(One { name, path, bytes, plan, reports: vec![said] }),
            Ok(Err(unread)) => refused.push(unread),
            Err(outcome) => return outcome,
        }
    }
    if let Some(refused) = refusal(&report, refused) {
        return refused;
    }
    // Without a profile asked for, the design's own machine, which each report names.
    let own = made.first().and_then(|one| one.reports.first()?["profile"].as_str().map(str::to_string));
    let profile = &match asked_profile(args.profile.as_deref().or(own.as_deref())) {
        Ok(asked) => asked.unwrap_or(*REFERENCE),
        Err(outcome) => return outcome,
    };
    report.say("profile", profile.id().into());
    report.say("sizes", made.iter().map(|one| Value::Object(one.facts(format, profile))).collect());
    let folder = args.output.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let all = All { made: &made, folder, preview: args.preview.as_deref(), profile, fabric: args.reading.fabric, called: ["size", "sizes"] };
    all.written(&report, |_| String::new())
}

/// Whether a command that ends so wrote a bug-report bundle beside its file.
fn leaves_a_bundle(status: Status) -> bool {
    status == Status::Bug
}

/// `size` as its file is called.
fn called(size: Size) -> String {
    match size {
        Size::Longer(mm) => format!("{} mm", mm.get()),
        Size::Hoop => "hoop".to_string(),
    }
}

/// The file of `size`, for the one named `output`: `cat 60 mm.pes` for `cat.pes`.
fn of_size(output: &Path, size: Size) -> PathBuf {
    let mut name = output.file_stem().unwrap_or_default().to_os_string();
    name.push(format!(" {}", called(size)));
    if let Some(extension) = output.extension() {
        name.push(".");
        name.push(extension);
    }
    output.with_file_name(name)
}

#[cfg(test)]
mod tests;
