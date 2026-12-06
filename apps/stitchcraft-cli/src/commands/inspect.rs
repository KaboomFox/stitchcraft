//! `stitch inspect FILE`: what is in a machine file — size, stitches, threads, stitch lengths — and,
//! with `--profile`, whether it suits a machine.
//!
//! Works on any PES, PEC or DST file, not only StitchCraft's: the readers treat every file as possibly
//! damaged or hostile, so an unreadable file is a coded diagnostic (`SC-E0603`), never a crash.
//!
//! Lengths are given to a hundredth of a millimetre, so a stitch shorter than a machine's shortest does not
//! show as that length. A stitch that does not move, which a file from other software can hold, is counted
//! on its own. A file does not mark its lock stitches, which StitchCraft makes as short as 0.2 mm, so of
//! the stitches shorter than a profile's shortest, those 0.2 mm or longer are counted too.
//!
//! What the file is judged by, its quality section and the report `--report` writes, is [`quality`]'s:
//! the same facts of every file, StitchCraft's or another program's.

use std::fmt::Write as _;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use stitchcraft_core::{Budget, Code, Diagnostic, Severity};

use super::{
    Entries, Outcome, Status, asked_profile, describe_plan, describe_threads, distinct, hex, read_machine_file, reader_warnings, render_diagnostics,
    write_files,
};
use crate::cli::InspectArgs;

pub mod quality;

use quality::{Judge, Quality};

/// Runs `stitch inspect`.
pub fn run(args: &InspectArgs) -> Outcome {
    let profile = match asked_profile(args.profile.as_deref()) {
        Ok(profile) => profile,
        Err(outcome) => return outcome,
    };
    let writes: Vec<&std::path::Path> = args.report.iter().map(std::path::PathBuf::as_path).collect();
    if let Err(outcome) = distinct(&[&args.file], &writes) {
        return outcome;
    }
    let (bytes, decoded) = match read_machine_file(&args.file) {
        Ok(read) => read,
        Err(outcome) => return outcome,
    };
    let plan = &decoded.plan;
    let Some(judge) = Judge::defaults() else {
        let lost = Diagnostic::new(Code::InternalCheckFailed, "The registry has lost a value `stitch inspect` judges by.".to_string());
        return Outcome { stdout: String::new(), stderr: render_diagnostics(&[lost]), status: Status::DesignErrors };
    };
    let quality = match Quality::of(plan, profile, &judge, &mut Budget::DEFAULT.meter()) {
        Ok(quality) => quality,
        Err(exhausted) => {
            let said = exhausted.diagnostic(&Budget::DEFAULT, None);
            return Outcome { stdout: String::new(), stderr: render_diagnostics(&[said]), status: Status::DesignErrors };
        }
    };

    let mut out = String::new();
    let name = if decoded.name.is_empty() { String::new() } else { format!(" · \"{}\"", decoded.name) };
    let _ = writeln!(out, "{} · {}{name}", args.file.display(), decoded.format);
    let _ = writeln!(out, "  sha256    {}", hex(&Sha256::digest(&bytes)));
    describe_plan(&mut out, plan, profile);
    if let Some(b) = plan.bounds() {
        let (min, max) = (b.min(), b.max());
        let _ =
            writeln!(out, "  extent    x {:.1} to {:.1} mm, y {:.1} to {:.1} mm from where the machine starts", min.x(), max.x(), min.y(), max.y());
    }
    describe_threads(&mut out, plan, decoded.palette.map(|id| Entries::Held(id.palette())));
    if decoded.palette.is_none() {
        let _ = writeln!(out, "            ({} stores no colours: each block is a pause for the next thread)", decoded.format);
    }
    if let Some(profile) = profile {
        let _ = writeln!(out, "  profile   {} ({})", profile.id, profile.name);
    }
    out.push_str(&quality.describe(&judge));

    let mut diagnostics = Vec::new();
    diagnostics.extend(profile.and_then(|profile| plan.bounds().and_then(|b| profile.check_fit(b))));
    if quality.lengths.as_ref().is_none_or(|lengths| lengths.count == lengths.in_place) {
        let what = if plan.stats().jumps > 0 { "only jumps and commands" } else { "no stitch that moves the needle" };
        diagnostics
            .push(Diagnostic::new(Code::NothingSewn, format!("The file holds {what}, so it has no stitch lengths and no thickness to judge.")));
    }
    let mut stderr = reader_warnings(&decoded);
    stderr.push_str(&render_diagnostics(&diagnostics));
    let status = if diagnostics.iter().any(|d| d.severity() == Severity::Error) { Status::DesignErrors } else { Status::Done };
    if let Some(path) = &args.report {
        let mut report = json!({
            "file": { "path": path_text(&args.file), "format": decoded.format, "bytes": bytes.len(), "sha256": hex(&Sha256::digest(&bytes)) },
            "name": decoded.name,
            "profile": profile.map(|profile| profile.id),
            "threads": plan.color_entries().iter().map(|e| json!({ "color": e.thread.color.to_string(), "name": e.thread.name, "stop": e.stop })).collect::<Vec<Value>>(),
            "warnings": decoded.warnings,
            "diagnostics": diagnostics.iter().map(said).collect::<Vec<Value>>(),
        });
        if let (Some(object), Value::Object(facts)) = (report.as_object_mut(), quality.json(&judge)) {
            object.extend(facts);
        }
        let mut text = serde_json::to_string_pretty(&report).unwrap_or_default();
        text.push('\n');
        if let Err(outcome) = write_files(&[(path, text.as_bytes())], &stderr) {
            return outcome;
        }
        let _ = writeln!(out, "  report    {}", path.display());
    }
    Outcome { stdout: out, stderr, status }
}

/// A diagnostic as the reports of `stitch plan` and `stitch inspect` give it.
fn said(d: &Diagnostic) -> Value {
    json!({ "code": d.code.to_string(), "severity": d.severity().label(), "element": d.element.as_ref().map(ToString::to_string), "message": d.message })
}

/// A path as the report shows it.
fn path_text(path: &std::path::Path) -> String {
    path.display().to_string()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use stitchcraft_testkit::temp::TempDir;

    use super::*;

    fn golden(name: &str) -> PathBuf {
        PathBuf::from(format!("{}/../../conformance/golden/{name}", env!("CARGO_MANIFEST_DIR")))
    }

    fn inspect(file: PathBuf, profile: Option<&str>) -> Outcome {
        run(&InspectArgs { file, profile: profile.map(str::to_string), report: None })
    }

    #[test]
    fn describes_a_pes_file() {
        let out = inspect(golden("testsheets/TS-02.pes"), Some("brother-pe800-5x7"));
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        assert!(out.stdout.contains("TS-02.pes · PES (#PES0001) · \"TS-02\"\n"), "{}", out.stdout);
        assert!(out.stdout.contains("  size      120.0 × 70.0 mm\n"));
        assert!(out.stdout.contains("2 colour changes, 1 stop"));
        assert!(out.stdout.contains(" stitches from 2.50 to 2.50 mm\n"), "{}", out.stdout);
        assert!(out.stdout.contains("  threads   1. Red (#ed171f), shown as Brother PEC 5 \"Red\"\n"));
        assert!(out.stdout.contains("            0 longer than 12 mm, 0 shorter than 0.3 mm (brother-pe800-5x7)\n"), "{}", out.stdout);
        assert!(out.stderr.is_empty());
    }

    #[test]
    fn req_thread_002_the_threads_are_named_by_the_entries_the_file_has() {
        // Entry 62 is "Applique Material", which colour matching never picks: its nearest thread colour
        // is Orange (12).
        let mut bytes = std::fs::read(golden("formats/one-stitch.pes")).unwrap();
        bytes[22 + 49] = 62;
        let dir = TempDir::new("inspect");
        let path = dir.join("applique.pes");
        std::fs::write(&path, bytes).unwrap();
        let out = inspect(path, None);
        assert!(out.stdout.contains("  threads   1. Applique Material (#ffc864), shown as Brother PEC 62 \"Applique Material\"\n"), "{}", out.stdout);
        // An index outside the palette is named as itself, not as the entry nearest the grey it is shown in.
        let mut bytes = std::fs::read(golden("formats/one-stitch.pes")).unwrap();
        bytes[22 + 49] = 70;
        let path = dir.join("unknown.pes");
        std::fs::write(&path, bytes).unwrap();
        let out = inspect(path, None);
        assert!(out.stdout.contains("  threads   1. PEC thread 70 (#808080), not one of Brother PEC's colours\n"), "{}", out.stdout);
        assert!(
            out.stderr.starts_with("warning: Thread index 70 is not a Brother PEC colour; it is shown as grey.\ninfo SC-I0608: "),
            "{}",
            out.stderr
        );
    }

    #[test]
    fn describes_a_dst_file() {
        let out = inspect(golden("testsheets/TS-01.dst"), None);
        assert_eq!(out.status, Status::Done);
        assert!(out.stdout.contains("· DST · \"TS-01\""));
        assert!(out.stdout.contains("7 trims"));
        assert!(out.stdout.contains("DST stores no colours"));
    }

    #[test]
    fn large_designs_get_the_profile_diagnostics() {
        let out = inspect(golden("testsheets/TS-10B.pes"), Some("brother-pe800-4x4"));
        assert_eq!(out.status, Status::DesignErrors);
        assert!(
            out.stderr.starts_with("error SC-E0701: The design is 130.0 × 180.0 mm, but the Brother PE800 with its 4 × 4 in hoop"),
            "{}",
            out.stderr
        );
        assert_eq!(inspect(golden("testsheets/TS-10B.pes"), Some("brother-pe800-5x7")).stderr, "");
    }

    #[test]
    fn bad_files_are_reported_not_crashed_on() {
        let dir = TempDir::new("inspect");
        let path = dir.join("broken.pes");
        std::fs::write(&path, b"#PES0001\x16\0\0\0").unwrap();
        let out = inspect(path, None);
        assert_eq!(out.status, Status::DesignErrors);
        assert!(out.stderr.starts_with("error SC-E0603: "), "{}", out.stderr);
        assert_eq!(inspect(dir.join("missing.pes"), None).status, Status::Io);
        assert_eq!(inspect(golden("testsheets/TS-01.pes"), Some("nope")).status, Status::Usage);
    }

    #[test]
    fn req_fmt_016_degenerate_files_get_a_coded_answer() {
        let dir = TempDir::new("inspect");
        // Empty, and cut short: the reader's SC-E0603.
        let empty = dir.join("empty.pes");
        std::fs::write(&empty, b"").unwrap();
        let out = inspect(empty, None);
        assert_eq!(out.status, Status::DesignErrors);
        assert!(out.stderr.starts_with("error SC-E0603: "), "{}", out.stderr);
        let whole = std::fs::read(golden("plans/patch.pes")).unwrap();
        let cut = dir.join("cut.pes");
        std::fs::write(&cut, &whole[..whole.len() / 2]).unwrap();
        let out = inspect(cut, None);
        assert!(out.stderr.starts_with("error SC-E0603: "), "{}", out.stderr);
        // One needle point: counted, and nothing to judge.
        let out = inspect(golden("formats/one-stitch.pes"), Some("brother-pe800-5x7"));
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        assert!(out.stdout.contains("  lengths   no stitch lays thread\n"), "{}", out.stdout);
        assert!(out.stdout.contains("  thickness no thread to measure\n"), "{}", out.stdout);
        assert_eq!(
            out.stderr,
            "info SC-I0608: The file holds no stitch that moves the needle, so it has no stitch lengths and no thickness to judge.\n"
        );
    }

    #[test]
    fn diag_sc_i0608_a_file_of_jumps_only_has_nothing_to_judge() {
        // one-stitch.dst with every record but the end a jump.
        let mut bytes = std::fs::read(golden("formats/one-stitch.dst")).unwrap();
        let records = bytes.len() - 512;
        for record in (512..512 + records - 3).step_by(3) {
            bytes[record + 2] |= 0x80;
        }
        let dir = TempDir::new("inspect");
        let path = dir.join("jumps.dst");
        std::fs::write(&path, bytes).unwrap();
        let out = inspect(path, None);
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        assert!(!out.stdout.contains(" 0 jumps"), "{}", out.stdout);
        assert_eq!(out.stderr, "info SC-I0608: The file holds only jumps and commands, so it has no stitch lengths and no thickness to judge.\n");
    }

    /// The report of a golden file, pinned: `STITCHCRAFT_BLESS_INSPECT=1` rewrites the snapshot after a change
    /// on purpose.
    #[test]
    fn req_fmt_014_the_report_s_fields_are_pinned() {
        let dir = TempDir::new("inspect");
        let report = dir.join("report.json");
        let file = golden("plans/patch.pes");
        let out = run(&InspectArgs { file: file.clone(), profile: Some("brother-pe800-5x7".to_string()), report: Some(report.clone()) });
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        assert!(out.stdout.ends_with(&format!("  report    {}\n", report.display())), "{}", out.stdout);
        // The report, its file's path as the repository names it: the path is the test machine's own.
        let mut json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&report).unwrap()).unwrap();
        assert_eq!(json["file"]["path"], file.display().to_string());
        json["file"]["path"] = serde_json::json!("conformance/golden/plans/patch.pes");
        let snapshot = PathBuf::from(format!("{}/src/commands/inspect/report.json", env!("CARGO_MANIFEST_DIR")));
        if std::env::var_os("STITCHCRAFT_BLESS_INSPECT").is_some() {
            std::fs::write(&snapshot, serde_json::to_string_pretty(&json).unwrap() + "\n").unwrap();
        }
        let pinned: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&snapshot).unwrap()).unwrap();
        assert_eq!(json, pinned);
        // The facts `stitch plan --report` also states have its names and types.
        for key in ["stitches", "jumps", "trims", "stops", "color_changes"] {
            assert!(json[key].is_u64(), "{key}");
        }
        assert!(json["size_mm"].is_array() && json["threads"][0]["color"].is_string() && json["file"]["sha256"].is_string());
        // A diagnostic in the report has the fields `stitch plan --report` gives it.
        let out = run(&InspectArgs { file: golden("formats/one-stitch.pes"), profile: None, report: Some(report.clone()) });
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&report).unwrap()).unwrap();
        assert_eq!((json["diagnostics"][0]["code"].as_str(), json["diagnostics"][0]["severity"].as_str()), (Some("SC-I0608"), Some("info")));
        // A report may not replace the file it reads.
        let same = run(&InspectArgs { file: file.clone(), profile: None, report: Some(file) });
        assert_eq!(same.status, Status::Usage);
    }
}
