//! `stitch preview FILE -o FILE.png`: a picture of what a machine file will sew, and with `-o FILE.html` a page that plays it stitch by
//! stitch (`REQ-CLI-073`).
//!
//! Reads any PES, PEC or DST file the way `stitch inspect` does and draws it with `stitchcraft-render`
//! (`docs/src/design/rendering.md`). The realistic style shows the finished embroidery, including jump
//! threads the machine leaves for you to cut; the simple style shows every stitch, needle hole, trim and
//! stop, for checking a design. Either way the picture is drawn from the file's own 0.1 mm positions, so
//! it shows what the machine will sew. Which machine decides where the thread is cut: `--profile`, or the
//! reference machine, which cuts at thread changes and stops and at no jump (MC-1), so a PES file's
//! trim-flagged jumps are drawn as the jump threads it leaves.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::json;
use stitchcraft_core::{Budget, Diagnostic};
use stitchcraft_formats::Decoded;
use stitchcraft_plan::{MachineProfile, profiles};
use stitchcraft_render::playback::sewn_until;
use stitchcraft_render::{Playback, Settings};

use super::report::{self, Report};
use super::{Outcome, Status, asked_profile, distinct, reader_warnings, render_diagnostics};
use crate::cli::{PreviewArgs, PreviewStyle};

/// How a picture in `style` at `scale` pixels a millimetre is drawn, or why it can't be.
pub fn settings(style: PreviewStyle, scale: f32) -> Result<Settings, Outcome> {
    let range = || Outcome::usage(format!("the scale must be from {} to {} pixels per millimetre", Settings::MIN_SCALE, Settings::MAX_SCALE));
    Settings::new(style.into(), scale).ok_or_else(range)
}

/// Runs `stitch preview`.
pub fn run(args: &PreviewArgs) -> Outcome {
    let settings = match settings(args.style, args.scale) {
        Ok(settings) => settings,
        Err(outcome) => return outcome,
    };
    let profile = match asked_profile(args.profile.as_deref()) {
        Ok(asked) => asked.unwrap_or(profiles::REFERENCE),
        Err(outcome) => return outcome,
    };
    let page = is_page(&args.output);
    if page && (args.until.is_some() || args.style != PreviewStyle::Realistic || args.scale.to_bits() != Settings::DEFAULT_SCALE.to_bits()) {
        return Outcome::usage("a page plays the whole design in a look of its own: --until, --style and --scale are for a picture");
    }
    if !page && args.title.is_some() {
        return Outcome::usage("a picture has no title: --title is for a page (`-o FILE.html`)");
    }
    let mut report = Report::new(args.report.report.as_deref());
    if let Err(outcome) = distinct(&[&args.file], &report.among(&[&args.output])) {
        return outcome;
    }
    let (read, decoded) = match report.reads(&args.file) {
        Ok(read) => read,
        Err(outcome) => return outcome,
    };
    report.say("from", report::file(&args.file, &decoded.format, &read));
    report.say("warnings", json!(decoded.warnings));
    report.say("profile", json!(profile.id));
    let warnings = reader_warnings(&decoded);
    let diagnostics: Vec<_> = decoded.unknown_colors().into_iter().collect();
    if page {
        let said = warnings + &render_diagnostics(&diagnostics);
        return played(args, &decoded, profile, report, &diagnostics, said);
    }
    let until = args.until.map(|last| usize::try_from(last).unwrap_or(usize::MAX));
    let plan = until.map_or_else(|| decoded.plan.clone(), |last| sewn_until(&decoded.plan, last));
    if let Some(last) = until {
        report.say("until", json!(last.min(decoded.plan.stats().stitches)));
    }
    let image = match stitchcraft_render::preview(&plan, profile.trims, settings, &mut Budget::DEFAULT.meter()) {
        Ok(image) => image,
        Err(e) => return report.refuse(warnings + &render_diagnostics(&diagnostics), &[e.diagnostic()]),
    };
    let said = warnings + &render_diagnostics(&diagnostics);
    report.say(
        "picture",
        json!({
            "path": report::text(&args.output),
            "width": image.width,
            "height": image.height,
            "style": settings.style().name(),
            "pixels_per_mm": settings.scale(),
        }),
    );
    if let Err(unwritten) = report.write(&[(&args.output, &image.png)], &diagnostics, &said) {
        return unwritten;
    }
    let mut out = String::new();
    let _ = writeln!(out, "{} · {} × {} pixels", args.output.display(), image.width, image.height);
    let name = if decoded.name.is_empty() { String::new() } else { format!(" · \"{}\"", decoded.name) };
    let _ = writeln!(out, "  from      {} · {}{name}", args.file.display(), decoded.format);
    let _ = writeln!(out, "  style     {}, {} pixels per millimetre", settings.style().name(), settings.scale());
    let _ = writeln!(out, "  profile   {} ({})", profile.id, profile.name);
    Outcome { stdout: out, stderr: said, status: Status::Done }
}

/// Whether `output` names a file that plays the design, and no picture.
pub fn is_page(output: &Path) -> bool {
    is_a(output, "html") || is_a(output, "json")
}

/// Whether the name of `output` ends in `extension`.
fn is_a(output: &Path, extension: &str) -> bool {
    output.extension().is_some_and(|own| own.eq_ignore_ascii_case(extension))
}

/// `stitch preview FILE -o FILE.html`: the page that plays `decoded`, on the machine `profile`, with what is `said` of the file.
fn played(
    args: &PreviewArgs,
    decoded: &Decoded,
    profile: &'static MachineProfile,
    mut report: Report,
    diagnostics: &[Diagnostic],
    said: String,
) -> Outcome {
    let playback = match Playback::of(&decoded.plan, profile.trims, &mut Budget::DEFAULT.meter()) {
        Ok(playback) => playback,
        Err(e) => return report.refuse(said, &[e.diagnostic()]),
    };
    let named = || args.file.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
    let own = args.title.clone().filter(|title| !title.trim().is_empty());
    let name = own.unwrap_or_else(|| if decoded.name.trim().is_empty() { named() } else { decoded.name.clone() });
    // The page is for a person. The numbers in it are for a program that plays the design itself, as the simple app does.
    let json = is_a(&args.output, "json");
    let page = if json { playback.json(profile) } else { playback.page(&name, profile) };
    report.say("page", json!({ "path": report::text(&args.output), "stitches": playback.steps.len(), "threads": playback.threads.len(), "minutes": playback.minutes(profile) }));
    if let Err(unwritten) = report.write(&[(&args.output, page.as_bytes())], diagnostics, &said) {
        return unwritten;
    }
    let mut out = String::new();
    let _ = writeln!(out, "{} · plays {} stitches, {} threads", args.output.display(), playback.steps.len(), playback.threads.len());
    let _ = writeln!(out, "  from      {} · {} · \"{name}\"", args.file.display(), decoded.format);
    if !json {
        let _ = writeln!(out, "  open it   in a browser, which plays it and prints it at its real size. It works without a network");
    }
    let _ = writeln!(out, "  profile   {} ({})", profile.id, profile.name);
    Outcome { stdout: out, stderr: said, status: Status::Done }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use stitchcraft_testkit::temp::TempDir;

    use super::*;
    use crate::cli::ReportArgs;

    fn golden(name: &str) -> PathBuf {
        PathBuf::from(format!("{}/../../conformance/golden/{name}", env!("CARGO_MANIFEST_DIR")))
    }

    fn preview(file: PathBuf, output: PathBuf, style: PreviewStyle, scale: f32) -> Outcome {
        run(&PreviewArgs { file, output, until: None, title: None, style, scale, profile: None, report: ReportArgs::default() })
    }

    #[test]
    fn draws_a_pes_file() {
        let dir = TempDir::new("preview");
        let output = dir.join("TS-02.png");
        let out = preview(golden("testsheets/TS-02.pes"), output.clone(), PreviewStyle::Simple, 4.0);
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        // 120 × 70 mm plus 2 mm margins, at 4 pixels per millimetre.
        assert!(out.stdout.starts_with(&format!("{} · 496 × 296 pixels\n", output.display())), "{}", out.stdout);
        assert!(out.stdout.contains("  style     simple, 4 pixels per millimetre\n"));
        assert!(out.stdout.contains("  profile   brother-pe800-5x7 (Brother PE800 with its 5 × 7 in hoop)\n"), "{}", out.stdout);
        assert!(out.stderr.is_empty(), "{}", out.stderr);
        assert!(std::fs::read(&output).unwrap().starts_with(b"\x89PNG"));
    }

    #[test]
    fn the_picture_cuts_the_thread_where_the_machine_does() {
        // TS-02's PES file flags every jump as a trim. The reference PE800 cuts none (MC-1), so its picture
        // has the jump threads that a machine obeying the trim command would cut.
        let dir = TempDir::new("preview");
        let file = golden("testsheets/TS-02.pes");
        let decoded = stitchcraft_formats::decode(&std::fs::read(&file).unwrap()).unwrap();
        let settings = Settings::new(stitchcraft_render::Style::Simple, 4.0).unwrap();
        let drawn = |trims| stitchcraft_render::preview(&decoded.plan, trims, settings, &mut Budget::DEFAULT.meter()).unwrap().png;
        let output = dir.join("TS-02.png");
        assert_eq!(preview(file, output.clone(), PreviewStyle::Simple, 4.0).status, Status::Done);
        assert_eq!(std::fs::read(&output).unwrap(), drawn(profiles::REFERENCE.trims));
        assert_ne!(drawn(profiles::REFERENCE.trims), drawn(stitchcraft_plan::TrimSupport::Command));
        let out = run(&PreviewArgs {
            until: None,
            title: None,
            file: dir.join("TS-02.png"),
            output: dir.join("x.png"),
            style: PreviewStyle::Simple,
            scale: 4.0,
            profile: Some("pe800".to_string()),
            report: ReportArgs::default(),
        });
        assert_eq!(out.status, Status::Usage, "{}", out.stderr);
    }

    fn asked(file: &str, output: PathBuf, until: Option<u32>) -> PreviewArgs {
        PreviewArgs {
            file: golden(file),
            output,
            until,
            title: None,
            style: PreviewStyle::Realistic,
            scale: 8.0,
            profile: None,
            report: ReportArgs::default(),
        }
    }

    #[test]
    fn req_cli_073_an_output_that_ends_in_html_plays_the_design() {
        let dir = TempDir::new("preview");
        let output = dir.join("watch.HTML");
        let report = dir.join("watch.json");
        let out = run(&PreviewArgs { report: ReportArgs { report: Some(report.clone()) }, ..asked("testsheets/TS-02.pes", output.clone(), None) });
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        let decoded = stitchcraft_formats::decode(&std::fs::read(golden("testsheets/TS-02.pes")).unwrap()).unwrap();
        let playback = Playback::of(&decoded.plan, profiles::REFERENCE.trims, &mut Budget::DEFAULT.meter()).unwrap();
        let page = std::fs::read_to_string(&output).unwrap();
        assert_eq!(page, playback.page(&decoded.name, profiles::REFERENCE));
        assert!(page.contains(&format!("<h1>{}</h1>", decoded.name)) && !decoded.name.is_empty());
        let told = format!("plays {} stitches, {} threads\n", playback.steps.len(), playback.threads.len());
        assert!(out.stdout.contains(&told) && out.stdout.contains("works without a network"), "{}", out.stdout);
        let report: serde_json::Value = serde_json::from_slice(&std::fs::read(report).unwrap()).unwrap();
        assert_eq!((&report["page"]["stitches"], &report["page"]["threads"]), (&json!(playback.steps.len()), &json!(playback.threads.len())));
        assert_eq!(report["page"]["minutes"], json!(playback.minutes(profiles::REFERENCE)));
        let named = |title: &str| PreviewArgs { title: Some(title.to_string()), ..asked("testsheets/TS-02.pes", dir.join("named.html"), None) };
        assert_eq!(run(&named("For the quilt")).status, Status::Done);
        assert_eq!(std::fs::read_to_string(dir.join("named.html")).unwrap(), playback.page("For the quilt", profiles::REFERENCE));
        assert_eq!(run(&PreviewArgs { output: dir.join("named.png"), ..named("x") }).status, Status::Usage);
        // The numbers alone, for a program.
        let numbers = dir.join("watch.json.json");
        let out = run(&asked("testsheets/TS-02.pes", numbers.clone(), None));
        assert!(out.status == Status::Done && !out.stdout.contains("browser"), "{}", out.stdout);
        assert_eq!(std::fs::read_to_string(numbers).unwrap(), playback.json(profiles::REFERENCE));
        // What is for a picture is refused, and nothing is written.
        let refused = dir.join("no.html");
        for args in [
            asked("testsheets/TS-02.pes", refused.clone(), Some(3)),
            PreviewArgs { style: PreviewStyle::Simple, ..asked("testsheets/TS-02.pes", refused.clone(), None) },
            PreviewArgs { scale: 4.0, ..asked("testsheets/TS-02.pes", refused.clone(), None) },
        ] {
            let out = run(&args);
            assert!(out.status == Status::Usage && out.stderr.contains("are for a picture"), "{}", out.stderr);
        }
        assert!(!refused.exists());
        // A file with no colours says so of its page as it does of its picture.
        let out = run(&asked("testsheets/TS-01.dst", dir.join("dst.html"), None));
        assert!(out.status == Status::Done && out.stderr.starts_with("warning SC-W0604"), "{}", out.stderr);
    }

    #[test]
    fn req_cli_073_until_draws_the_first_stitches() {
        let dir = TempDir::new("preview");
        let decoded = stitchcraft_formats::decode(&std::fs::read(golden("testsheets/TS-02.pes")).unwrap()).unwrap();
        let settings = Settings::new(stitchcraft_render::Style::Realistic, 8.0).unwrap();
        let drawn = |plan: &stitchcraft_plan::StitchPlan| {
            stitchcraft_render::preview(plan, profiles::REFERENCE.trims, settings, &mut Budget::DEFAULT.meter()).unwrap().png
        };
        let until = |last: u32| {
            let output = dir.join("part.png");
            let out = run(&asked("testsheets/TS-02.pes", output.clone(), Some(last)));
            assert_eq!(out.status, Status::Done, "{}", out.stderr);
            std::fs::read(output).unwrap()
        };
        assert_eq!(until(40), drawn(&sewn_until(&decoded.plan, 40)));
        assert_ne!(until(40), until(41));
        // More than it has is all of it.
        assert_eq!(until(u32::MAX), drawn(&decoded.plan));
    }

    #[test]
    fn dst_files_get_made_up_colours_and_say_so() {
        let dir = TempDir::new("preview");
        let out = preview(golden("testsheets/TS-01.dst"), dir.join("TS-01.png"), PreviewStyle::Realistic, 2.0);
        assert_eq!(out.status, Status::Done);
        assert!(out.stderr.starts_with("warning SC-W0604: DST stores no thread colours"), "{}", out.stderr);
    }

    #[test]
    fn bad_scales_files_and_sizes_are_reported() {
        let dir = TempDir::new("preview");
        let out = preview(golden("testsheets/TS-01.pes"), dir.join("x.png"), PreviewStyle::Simple, 0.0);
        assert_eq!(out.status, Status::Usage);
        assert!(out.stderr.contains("from 0.1 to 50 pixels per millimetre"), "{}", out.stderr);
        assert_eq!(preview(dir.join("missing.pes"), dir.join("x.png"), PreviewStyle::Simple, 8.0).status, Status::Io);
        // 134 × 184 mm at 50 pixels per millimetre is 9200 pixels tall: too large, and nothing written.
        let output = dir.join("TS-10B.png");
        let out = preview(golden("testsheets/TS-10B.pes"), output.clone(), PreviewStyle::Simple, 50.0);
        assert_eq!(out.status, Status::DesignErrors);
        assert!(out.stderr.starts_with("error SC-E0005: The preview would be 6700 × 9200 pixels"), "{}", out.stderr);
        assert!(out.stderr.contains("hint: Use a scale of at most 22.2 pixels per millimetre."), "{}", out.stderr);
        assert!(!output.exists());
    }
}
