//! `stitch preview FILE -o FILE.png`: a picture of what a machine file will sew.
//!
//! Reads any PES, PEC or DST file the way `stitch inspect` does and draws it with `stitchcraft-render`
//! (`docs/src/design/rendering.md`). The realistic style shows the finished embroidery, including jump
//! threads the machine leaves for you to cut; the simple style shows every stitch, needle hole, trim and
//! stop, for checking a design. Either way the picture is drawn from the file's own 0.1 mm positions, so
//! it shows what the machine will sew. Which machine decides where the thread is cut: `--profile`, or the
//! reference machine, which cuts at thread changes and stops and at no jump (MC-1), so a PES file's
//! trim-flagged jumps are drawn as the jump threads it leaves.

use std::fmt::Write as _;

use serde_json::json;
use stitchcraft_core::Budget;
use stitchcraft_plan::profiles;
use stitchcraft_render::Settings;

use super::report::{self, Report};
use super::{Outcome, Status, asked_profile, distinct, reader_warnings, render_diagnostics, unknown_colors};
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
    let diagnostics: Vec<_> = unknown_colors(&decoded).into_iter().collect();
    let image = match stitchcraft_render::preview(&decoded.plan, profile.trims, settings, &mut Budget::DEFAULT.meter()) {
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
        run(&PreviewArgs { file, output, style, scale, profile: None, report: ReportArgs::default() })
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
            file: dir.join("TS-02.png"),
            output: dir.join("x.png"),
            style: PreviewStyle::Simple,
            scale: 4.0,
            profile: Some("pe800".to_string()),
            report: ReportArgs::default(),
        });
        assert_eq!(out.status, Status::Usage, "{}", out.stderr);
    }

    #[test]
    fn dst_files_get_placeholder_colours_and_say_so() {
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
