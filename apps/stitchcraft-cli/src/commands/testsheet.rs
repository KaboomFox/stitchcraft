//! `stitch testsheet`: writes a machine-checkpoint test sheet and says what to check after sewing it.
//!
//! The sheet is checked like any design before anything is written: the profile's hoop and comfort zone
//! (`SC-E0701`, `SC-W0702`), then the plan invariants (a violation is a StitchCraft bug, `SC-E0009`). The
//! profile is the sheet's own, the hoop it is sewn in, unless `--profile` names another. A sheet larger
//! than that hoop is refused before the invariants run, whose positions outside the hoop would call it a
//! bug. The report prints the file's SHA-256, so a sew-out report names exactly the bytes that were sewn,
//! and its size and counts are the file's, read back as a machine reads it (`REQ-CLI-008`).

use std::fmt::Write as _;
use std::path::Path;

use serde_json::json;
use stitchcraft_core::{Diagnostic, Severity};
use stitchcraft_engine::testsheets::{self, SHEETS, TestSheet};
use stitchcraft_formats::{Encoded, read_back};
use stitchcraft_plan::invariants;
use stitchcraft_plan::{FormatId, MachineProfile, StitchPlan};

use super::report::Report;
use super::{Entries, Outcome, Status, asked_profile, describe_file, describe_plan, describe_threads, distinct, output_format, render_diagnostics};
use crate::cli::TestsheetArgs;

/// The sheet of fonts for MC-10, which a font's sample is (M15.4).
const FONTS: &str = "TS-15";

/// What writes [`FONTS`].
const FONTS_WRITTEN: &str = "Fonts: written by `stitch font sample FONT -o FILE` for each font (docs/src/plan/machine-testing.md, MC-10)";

/// Runs `stitch testsheet`.
pub fn run(args: &TestsheetArgs) -> Outcome {
    let mut report = Report::new(args.report.report.as_deref());
    if args.list {
        let mut list: String = SHEETS.iter().map(|s| format!("{:<7} {}\n", s.id, s.title)).collect();
        list.push_str(&format!("{FONTS:<7} {FONTS_WRITTEN}\n"));
        report.say("sheets", SHEETS.iter().map(|s| json!({ "sheet": s.id, "title": s.title })).collect());
        return match report.write(&[], &[], "") {
            Ok(()) => Outcome::done(list),
            Err(unwritten) => unwritten,
        };
    }
    let (Some(id), Some(output)) = (&args.sheet, &args.output) else {
        return Outcome::usage("name a sheet and a file (-o), or use --list");
    };
    if id.eq_ignore_ascii_case(FONTS) {
        return Outcome::usage(format!("{FONTS} sews fonts, and no font is built in: {FONTS_WRITTEN}"));
    }
    let Some(sheet) = testsheets::find(id) else {
        return Outcome::usage(format!("there is no test sheet `{id}`; `stitch testsheet --list` shows them"));
    };
    let profile = match asked_profile(args.profile.as_deref()) {
        Ok(asked) => asked.unwrap_or(sheet.profile),
        Err(outcome) => return outcome,
    };
    let format = match output_format(args.format, output) {
        Ok(format) => format,
        Err(outcome) => return outcome,
    };
    if let Err(outcome) = distinct(&[], &report.among(&[output])) {
        return outcome;
    }
    report.say("sheet", json!(sheet.id));
    report.say("title", json!(sheet.title));
    report.say("profile", json!(profile.id));
    report.say("checks", json!(sheet.checks));

    let plan = match sheet.plan() {
        Ok(plan) => plan,
        Err(e) => {
            let bug = Diagnostic::new(stitchcraft_core::Code::InternalCheckFailed, format!("Test sheet {} could not be drawn: {e}.", sheet.id));
            return report.refuse(String::new(), &[bug]);
        }
    };
    let mut diagnostics = match checked(&plan, profile) {
        Ok(diagnostics) => diagnostics,
        Err(errors) => return report.refuse(String::new(), &errors),
    };
    let Encoded { bytes, notes } = match stitchcraft_formats::encode(&plan, format, sheet.id) {
        Ok(encoded) => encoded,
        Err(e) => {
            diagnostics.push(e.diagnostic());
            return report.refuse(String::new(), &diagnostics);
        }
    };
    diagnostics.extend(notes);
    let back = match read_back(&bytes, &plan) {
        Ok(back) => back,
        Err(bug) => return report.refuse(String::new(), &[bug]),
    };
    let said = render_diagnostics(&diagnostics);
    let stdout = summary(sheet, profile, format, output, (&plan, &back), &bytes);
    report.sews((output, format, &bytes), (&plan, &back), Some(profile));
    if let Err(unwritten) = report.write(&[(output, &bytes)], &diagnostics, &said) {
        return unwritten;
    }
    Outcome { stdout, stderr: said, status: Status::Done }
}

/// What there is to say of the `plan` on the machine of `profile`: its warnings, or the errors that stop it.
/// A sheet larger than the hoop is refused for that alone.
fn checked(plan: &StitchPlan, profile: &MachineProfile) -> Result<Vec<Diagnostic>, Vec<Diagnostic>> {
    let error = |d: &Diagnostic| d.severity() == Severity::Error;
    let fit = plan.bounds().and_then(|bounds| profile.check_fit(bounds));
    if let Some(larger) = fit.clone().filter(error) {
        return Err(vec![larger]);
    }
    let mut diagnostics: Vec<Diagnostic> = invariants::check(plan, profile).iter().map(invariants::Violation::diagnostic).collect();
    diagnostics.extend(fit);
    if diagnostics.iter().any(error) { Err(diagnostics) } else { Ok(diagnostics) }
}

/// What is written, read `back`, what the machine will ask for of the `plan`, and what to check.
fn summary(
    sheet: &TestSheet,
    profile: &MachineProfile,
    format: FormatId,
    output: &Path,
    (plan, back): (&StitchPlan, &StitchPlan),
    bytes: &[u8],
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{} · {}", sheet.id, sheet.title);
    describe_file(&mut out, output, format, bytes);
    let _ = writeln!(out, "  profile   {} ({})", profile.id, profile.name);
    describe_plan(&mut out, back, Some(profile));
    describe_threads(&mut out, plan, format.palette().map(|id| Entries::Written(id.palette())));
    let _ = writeln!(out, "after sewing, check:");
    for check in sheet.checks {
        let _ = writeln!(out, "  - {check}");
    }
    out
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use sha2::{Digest, Sha256};

    use stitchcraft_core::{Code, Mm, Size};
    use stitchcraft_testkit::temp::TempDir;

    use super::*;
    use crate::cli::{Format, ReportArgs};
    use crate::commands::hex;

    fn args(sheet: &str, output: PathBuf, format: Option<Format>) -> TestsheetArgs {
        TestsheetArgs { sheet: Some(sheet.into()), list: false, profile: None, output: Some(output), format, report: ReportArgs::default() }
    }

    #[test]
    fn writes_a_sheet_and_reports_what_to_check() {
        let dir = TempDir::new("testsheet");
        let path = dir.join("TS-01.pes");
        let out = run(&args("ts-01", path.clone(), None));
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        assert!(out.stderr.is_empty());
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"#PES0001"));
        assert!(out.stdout.starts_with("TS-01 · Orientation and scale\n"));
        assert!(out.stdout.contains(&format!("sha256    {}", hex(&Sha256::digest(&bytes)))));
        assert!(out.stdout.contains("size      120.0 × 120.0 mm"));
        // The file's counts: the sheet's plan ends with a trim, which a PES file has no record for. The
        // PE800 makes none of the trims (MC-1).
        assert!(out.stdout.contains("stitches  274 stitches, 7 jumps, 6 trims, 0 colour changes, 0 stops\n  trims     the machine makes none of them: cut the jump threads by hand\n  time      about 1 minute of sewing at 650 stitches a minute\n"), "{}", out.stdout);
        assert!(out.stdout.contains("  threads   1. Black (#000000), shown as Brother PEC 20 \"Black\", about 1.2 m\n"));
        assert!(out.stdout.contains("after sewing, check:\n  - The F reads normally"));
    }

    #[test]
    fn a_sheet_is_checked_against_its_own_hoop_unless_told_otherwise() {
        let dir = TempDir::new("testsheet");
        let out = run(&args("TS-10C", dir.join("TS-10C.pes"), None));
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        assert!(out.stdout.contains("  profile   brother-pe800-small (Brother PE800 with its small hoop)\n"), "{}", out.stdout);
        // Too large for the profile named: refused, and nothing written.
        let mut small = args("TS-10B", dir.join("TS-10B-small.pes"), None);
        small.profile = Some("brother-pe800-small".into());
        let out = run(&small);
        assert_eq!(out.status, Status::DesignErrors);
        assert!(
            out.stderr
                .starts_with("error SC-E0701: The design is 130.0 × 180.0 mm, but the Brother PE800 with its small hoop sews at most 20 × 60 mm."),
            "{}",
            out.stderr
        );
        assert!(!dir.join("TS-10B-small.pes").exists());
    }

    #[test]
    fn a_warning_lets_a_sheet_be_written_and_an_error_does_not() {
        let sheet = testsheets::find("TS-01").unwrap();
        let plan = sheet.plan().unwrap();
        let codes = |found: Vec<Diagnostic>| found.iter().map(|d| d.code).collect::<Vec<_>>();
        assert_eq!(checked(&plan, sheet.profile).map(codes).unwrap(), []);
        // 120 mm across, past a comfort zone of 100 mm.
        let zoned = MachineProfile { comfort: Some(Size::new(Mm::from_tenths(1000), Mm::from_tenths(1000))), ..sheet.profile.clone() };
        assert_eq!(checked(&plan, &zoned).map(codes).unwrap(), [Code::OutsideComfortZone]);
        // A machine that sews no stitch of the sheet's: every one breaks the plan's rules.
        let short = MachineProfile { max_stitch: Mm::from_tenths(4), ..sheet.profile.clone() };
        let broken = codes(checked(&plan, &short).unwrap_err());
        assert!(!broken.is_empty() && broken.iter().all(|code| *code == Code::InternalCheckFailed), "{broken:?}");
    }

    #[test]
    fn the_format_comes_from_the_flag_or_the_extension() {
        let dir = TempDir::new("testsheet");
        let out = run(&args("TS-01", dir.join("ts01-as-dst.bin"), Some(Format::Dst)));
        assert_eq!(out.status, Status::Done);
        assert!(std::fs::read(dir.join("ts01-as-dst.bin")).unwrap().starts_with(b"LA:TS-01"));
        let out = run(&args("TS-01", dir.join("ts01.unknown"), None));
        assert_eq!(out.status, Status::Usage);
        assert!(out.stderr.contains("cannot tell the format"));
    }

    #[test]
    fn unknown_names_are_usage_errors() {
        let dir = TempDir::new("testsheet");
        assert_eq!(run(&args("TS-99", dir.join("x.pes"), None)).status, Status::Usage);
        let mut bad_profile = args("TS-01", dir.join("x.pes"), None);
        bad_profile.profile = Some("singer".into());
        assert_eq!(run(&bad_profile).status, Status::Usage);
    }

    #[test]
    fn stops_are_listed_as_threads_the_machine_asks_for() {
        let dir = TempDir::new("testsheet");
        let out = run(&args("TS-02", dir.join("TS-02.pes"), None));
        assert!(
            out.stdout.contains("4. Emerald Green (#00673e), shown as Brother PEC 54 \"Emerald Green\", about 0.1 m — a stop: keep the same thread")
        );
        assert!(out.stdout.contains("2 colour changes, 1 stop\n"));
    }

    #[test]
    fn lists_the_sheets() {
        let out = run(&TestsheetArgs { sheet: None, list: true, profile: None, output: None, format: None, report: ReportArgs::default() });
        assert!(out.stdout.starts_with("TS-01   Orientation and scale\nTS-02   "));
        assert!(
            out.stdout
                .ends_with("TS-15   Fonts: written by `stitch font sample FONT -o FILE` for each font (docs/src/plan/machine-testing.md, MC-10)\n")
        );
    }

    #[test]
    fn ts15_names_the_command_that_writes_it() {
        let dir = TempDir::new("testsheet");
        for id in ["TS-15", "ts-15"] {
            let out = run(&args(id, dir.join("TS-15.pes"), None));
            assert_eq!(out.status, Status::Usage);
            assert!(
                out.stderr.contains("TS-15 sews fonts, and no font is built in: Fonts: written by `stitch font sample FONT -o FILE`"),
                "{}",
                out.stderr
            );
        }
        assert!(!dir.join("TS-15.pes").exists());
    }
}
