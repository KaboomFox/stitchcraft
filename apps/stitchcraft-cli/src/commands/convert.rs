//! `stitch convert FILE -o FILE`: a machine file written in another format (DST to PES, PES to DST).
//!
//! The file is read the way `stitch inspect` reads it and written with the same writers as
//! `stitch testsheet`, so the needle goes down at exactly the same 0.1 mm positions (both formats use
//! that unit, so nothing is rounded twice). What the new format cannot say is reported, never guessed:
//! a DST file stores no thread colours, so a PES file made from one names a made-up colour for every
//! thread (`SC-W0604`). The other way round, DST records a stop as a pause for the next thread, which is
//! what a stop is, but its machines cut the thread before every jump longer than 24.2 mm, where a PES
//! machine leaves a jump thread: `SC-I0605` says how many. The summary's size and counts are the new
//! file's, read back as a machine reads it (`REQ-CLI-008`), and the file may not be the one it is made from
//! (`REQ-CLI-007`).
//!
//! `--thread` sews other threads than the file's (`REQ-CLI-068`), and `--preview` draws what comes out. So a finished design takes
//! the threads a person has without being planned again, which a photo needs up to a minute for.
//! `--turn` and `--scale` fit a design that a person bought to their hoop (`REQ-CLI-072`).

use std::fmt::Write as _;
use std::path::Path;

use serde_json::json;
use stitchcraft_core::{Diagnostic, Point, Rect};
use stitchcraft_engine::baste::basted;
use stitchcraft_formats::{Encoded, read_back};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{FormatId, MachineProfile, Rgb, StitchPlan, TrimSupport};

use super::plan::picture;
use super::report::{self, Report};
use super::{Entries, Outcome, Status, asked_profile, describe_file, describe_plan, describe_threads, distinct, output_format};
use super::{reader_warnings, render_diagnostics};
use crate::cli::ConvertArgs;
use crate::join::{scaled, sewn_box, turned};
use crate::patch;
use crate::rethread;

/// Runs `stitch convert`.
pub fn run(args: &ConvertArgs) -> Outcome {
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
    if let Err(outcome) = distinct(&[&args.file], &report.among(&writes)) {
        return outcome;
    }
    let (read, mut decoded) = match report.reads(&args.file) {
        Ok(read) => read,
        Err(outcome) => return outcome,
    };
    report.say("from", report::file(&args.file, &decoded.format, &read));
    report.say("warnings", json!(decoded.warnings));
    let warnings = reader_warnings(&decoded);
    let mut diagnostics = Vec::new();
    if format.stores_colors() {
        diagnostics.extend(decoded.unknown_colors());
    }
    // Turned and resized first, so that the picture and the counts are of what sews. Without either the file stays where it lies.
    let mut plan = std::mem::take(&mut decoded.plan);
    if let Some(percent) = args.scale {
        plan = scaled(plan, percent);
    }
    if let Some(turn) = args.turn {
        plan = turned(plan, turn);
    }
    let (mut plan, unsewn) = rethread::rethreaded(plan, &changes, profile.trims);
    if let Some(patch) = &patch {
        plan = match patch::round(plan, patch, profile) {
            Ok(plan) => plan,
            Err(refused) => return report.refuse(warnings, &[refused]),
        };
    }
    diagnostics.extend(unsewn);
    if args.baste {
        // A finished design lies wherever its file has it, and the machine sews it in the middle of the hoop.
        let middle = sewn_box(&plan).map_or(Point::ORIGIN, Rect::center);
        let (with, said) = basted(plan, profile, middle);
        plan = with;
        diagnostics.extend(said);
    }
    decoded.plan = plan;
    // The design's name goes into the file's label; a file without one is named after the output.
    let stem = args.output.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let name = if decoded.name.is_empty() { stem } else { decoded.name.clone() };
    let headline = format!("{} · {} → {}", args.file.display(), decoded.format, format.name());
    let made = Made { plan: &decoded.plan, name: &name, headline, warnings, diagnostics, profile: None };
    written(made, (&args.output, format), (args.preview.as_deref(), profile.trims, args.cloth.fabric), report)
}

/// A finished plan made of machine files, to be written as one.
pub(super) struct Made<'a> {
    /// The plan.
    pub plan: &'a StitchPlan,
    /// The name of the design, for the file's label.
    pub name: &'a str,
    /// The first line of the summary.
    pub headline: String,
    /// What the readers warned of.
    pub warnings: String,
    /// What was said since.
    pub diagnostics: Vec<Diagnostic>,
    /// The machine whose hoop the summary measures the design by.
    pub profile: Option<&'a MachineProfile>,
}

/// `made` written to `output` in `format`, drawn to `preview` on cloth of the colour `fabric` as a machine that cuts as `trims` says
/// leaves it, and summed up from the file read back.
pub(super) fn written(
    mut made: Made<'_>,
    (output, format): (&Path, FormatId),
    (preview, trims, fabric): (Option<&Path>, TrimSupport, Option<Rgb>),
    mut report: Report<'_>,
) -> Outcome {
    let Encoded { bytes, notes } = match stitchcraft_formats::encode(made.plan, format, made.name) {
        Ok(encoded) => encoded,
        Err(e) => {
            made.diagnostics.push(e.diagnostic());
            return report.refuse(made.warnings, &made.diagnostics);
        }
    };
    made.diagnostics.extend(notes);
    let back = match read_back(&bytes, made.plan) {
        Ok(back) => back,
        Err(bug) => return report.refuse(made.warnings, &[bug]),
    };
    let image = match preview.map(|path| (path, picture(&back, trims, fabric))) {
        Some((path, Ok(image))) => Some((path, image)),
        Some((_, Err(undrawn))) => return report.refuse(made.warnings, &[undrawn]),
        None => None,
    };
    let said = made.warnings + &render_diagnostics(&made.diagnostics);
    let mut out = String::new();
    let _ = writeln!(out, "{}", made.headline);
    describe_file(&mut out, output, format, &bytes);
    describe_plan(&mut out, &back, made.profile);
    describe_threads(&mut out, made.plan, format.palette().map(|id| Entries::Written(id.palette())));
    report.sews((output, format, &bytes), (made.plan, &back), made.profile);
    let mut files: Vec<(&Path, &[u8])> = vec![(output, &bytes)];
    if let Some((path, image)) = &image {
        let _ = writeln!(out, "  preview   {} ({} × {} pixels)", path.display(), image.width, image.height);
        report.say("preview", json!({ "path": report::text(path), "width": image.width, "height": image.height }));
        files.push((path, &image.png));
    }
    if let Err(unwritten) = report.write(&files, &made.diagnostics, &said) {
        return unwritten;
    }
    Outcome { stdout: out, stderr: said, status: Status::Done }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use stitchcraft_core::Point;
    use stitchcraft_engine::design::Turn;
    use stitchcraft_testkit::equivalence::{dst_events, events};

    use stitchcraft_testkit::temp::TempDir;

    use super::*;
    use crate::cli::{ClothArgs, Format, ReportArgs};

    /// `path` under `conformance/`.
    fn conformance(path: &str) -> PathBuf {
        PathBuf::from(format!("{}/../../conformance/{path}", env!("CARGO_MANIFEST_DIR")))
    }

    fn plain(file: PathBuf, output: PathBuf) -> ConvertArgs {
        ConvertArgs {
            baste: false,
            cloth: ClothArgs::default(),
            file,
            output,
            format: None,
            thread: Vec::new(),
            patch: None,
            scale: None,
            turn: None,
            profile: None,
            preview: None,
            report: ReportArgs::default(),
        }
    }

    fn convert(file: PathBuf, output: PathBuf, format: Option<Format>) -> Outcome {
        run(&ConvertArgs { format, ..plain(file, output) })
    }

    fn read(path: &PathBuf) -> stitchcraft_formats::Decoded {
        stitchcraft_formats::decode(&std::fs::read(path).unwrap()).unwrap()
    }

    #[test]
    fn diag_sc_i0605_pes_to_dst_sews_as_dst_machines_do() {
        let dir = TempDir::new("convert");
        // TS-02 as StitchCraft wrote it before MC-1: its right half has plain jumps, and DST machines cut
        // the thread before the long ones.
        let (source, output) = (conformance("fixtures/pes/plain-jumps.pes"), dir.join("TS-02.dst"));
        let out = convert(source.clone(), output.clone(), None);
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        assert!(out.stdout.starts_with(&format!("{} · PES (#PES0001) → DST\n", source.display())), "{}", out.stdout);
        assert_eq!(
            out.stderr,
            "info SC-I0605: The thread will be cut at 3 places the plan does not trim: DST machines cut it before 3 or more jump records in a row, and a jump longer than 24.2 mm takes that many.\n"
        );
        let (before, after) = (read(&source), read(&output));
        assert_eq!(after.name, "TS-02");
        assert_eq!(events(&after.plan), dst_events(&before.plan));
        assert_eq!(after.plan.stats().trims, before.plan.stats().trims + 3);
    }

    #[test]
    fn diag_sc_w0604_converting_dst_says_its_colours_are_placeholders() {
        let dir = TempDir::new("convert");
        let (source, output) = (conformance("golden/testsheets/TS-01.dst"), dir.join("TS-01-from-dst.bin"));
        let out = convert(source.clone(), output.clone(), Some(Format::Pes));
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        assert!(out.stderr.starts_with("warning SC-W0604: DST stores no thread colours, so the colours shown are made up."), "{}", out.stderr);
        assert_eq!(events(&read(&output).plan), events(&read(&source).plan));
        // A file that cannot be written: what was said is printed all the same (REQ-CLI-006).
        let nowhere = dir.join("no-such-folder").join("TS-01.pes");
        let out = convert(source, nowhere.clone(), None);
        assert_eq!(out.status, Status::Io);
        assert!(
            out.stderr.starts_with("warning SC-W0604: ") && out.stderr.contains(&format!("stitch: cannot write {}: ", nowhere.display())),
            "{}",
            out.stderr
        );
    }

    #[test]
    fn req_cli_072_a_finished_file_is_turned_and_made_smaller_stitch_for_stitch() {
        let dir = TempDir::new("convert");
        let source = conformance("golden/plans/patch.pes");
        let made = |scale: Option<f64>, turn: Option<Turn>| {
            let output = dir.join("made.pes");
            let args = ConvertArgs { scale, turn, ..plain(source.clone(), output.clone()) };
            assert_eq!(run(&args).status, Status::Done);
            read(&output).plan
        };
        let before = read(&source).plan;
        let size = |plan: &StitchPlan| crate::join::sewn_box(plan).map(|sewn| [sewn.width(), sewn.height()]).unwrap();
        let near =
            |got: [f64; 2], want: [f64; 2]| assert!(got.iter().zip(want).all(|(got, want)| (got - want).abs() < 0.11), "{got:?}, not {want:?}");
        let [width, height] = size(&before);
        assert_ne!(width, height);
        let smaller = made(Some(90.0), None);
        near(size(&smaller), [width * 0.9, height * 0.9]);
        let on_its_side = made(None, Some(Turn::RIGHT));
        near(size(&on_its_side), [height, width]);
        // Every stitch is there, in its order, and goes the same way.
        for (after, turn) in [(&smaller, Turn::NONE), (&on_its_side, Turn::RIGHT)] {
            assert_eq!(after.stats(), before.stats());
            let ways = before.sewn_stitches().into_iter().zip(after.sewn_stitches());
            for (before, after) in ways.filter(|(before, _)| before.length() > 1.0) {
                let way = |from: Point, to: Point| Point::new(to.x() - from.x(), to.y() - from.y()).unwrap();
                let (was, is) = (turn.apply(way(before.from, before.to)).unwrap(), way(after.from, after.to));
                let along = was.x() * is.x() + was.y() * is.y();
                assert!(along / (was.distance(Point::ORIGIN) * is.distance(Point::ORIGIN)) > 0.97, "{was:?} {is:?}");
            }
        }
        assert_eq!(events(&made(None, None)), events(&before));
    }

    #[test]
    fn unreadable_or_unnamed_inputs_are_reported() {
        let dir = TempDir::new("convert");
        assert_eq!(convert(conformance("golden/testsheets/TS-01.pes"), dir.join("TS-01.png"), None).status, Status::Usage);
        assert_eq!(convert(dir.join("missing.dst"), dir.join("x.pes"), None).status, Status::Io);
        let junk = dir.join("junk.pes");
        std::fs::write(&junk, b"not embroidery").unwrap();
        let out = convert(junk, dir.join("y.dst"), None);
        assert_eq!(out.status, Status::DesignErrors);
        assert!(out.stderr.starts_with("error SC-E0603: "), "{}", out.stderr);
    }
}
