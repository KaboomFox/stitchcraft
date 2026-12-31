//! Machine files of the suite joined, and the file that comes out read again.

use std::path::PathBuf;

use clap::Parser as _;
use serde_json::Value;
use stitchcraft_testkit::temp::TempDir;

use super::super::Status;
use super::*;
use crate::cli::Cli;

/// `path` under `conformance/golden/`.
fn golden(path: &str) -> String {
    format!("{}/../../conformance/golden/{path}", env!("CARGO_MANIFEST_DIR"))
}

/// `stitch join` with `words`, its output `out` and its report in `dir`.
fn join(dir: &TempDir, out: &str, words: &[&str]) -> (Outcome, Value, PathBuf) {
    let (output, report) = (dir.join(out), dir.join("report.json"));
    let _ = std::fs::remove_file(&report);
    let line = ["stitch", "join"].into_iter().chain(words.iter().copied());
    let line = line.chain(["--output", output.to_str().unwrap(), "--report", report.to_str().unwrap()]);
    let outcome = crate::commands::run(&Cli::try_parse_from(line).unwrap().command);
    let report = std::fs::read(&report).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    (outcome, report, output)
}

fn plan_of(path: &str) -> StitchPlan {
    stitchcraft_formats::decode(&std::fs::read(path).unwrap()).unwrap().plan
}

/// How far each stitch of `plan` that lays thread goes from the needle's place before it, to a tenth of a millimetre.
fn moves(plan: &StitchPlan) -> Vec<(f64, f64)> {
    let tenths = |mm: f64| (mm * 10.0).round() + 0.0;
    plan.sewn_stitches().iter().map(|s| (tenths(s.to.x() - s.from.x()), tenths(s.to.y() - s.from.y()))).collect()
}

/// The codes `report` says.
fn codes(report: &Value) -> Vec<&str> {
    report["diagnostics"].as_array().unwrap().iter().filter_map(|said| said["code"].as_str()).collect()
}

#[test]
fn req_cli_069_both_designs_come_out_of_one_file_stitch_for_stitch() {
    let dir = TempDir::new("join");
    let (first, added) = (golden("plans/strokes.pes"), golden("plans/patch.pes"));
    let picture = dir.join("both.png");
    // They lie on each other, so the added one sews last.
    let (out, report, file) = join(&dir, "both.pes", &[&first, &added, "--place", "on", "--preview", picture.to_str().unwrap()]);
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
    let (first_plan, added_plan, both) = (plan_of(&first), plan_of(&added), plan_of(file.to_str().unwrap()));
    assert_eq!(moves(&both), [moves(&first_plan), moves(&added_plan)].concat());
    assert_eq!(both.stats().stitches, first_plan.stats().stitches + added_plan.stats().stitches);
    let sewn = sewn_box(&both).unwrap();
    assert!(sewn.center().x().abs() < 0.11 && sewn.center().y().abs() < 0.11, "{sewn:?}");
    assert_eq!(report["first"]["path"], first);
    assert_eq!(report["added"]["path"], added);
    assert_eq!(report["warnings"].as_array().unwrap().len(), 2);
    assert_eq!(report["preview"]["path"], picture.to_str().unwrap());
    assert!(out.stdout.starts_with(&format!("{first} and {added} → PES v1\n")), "{}", out.stdout);
    // The machine shows the names of both.
    let name = |path: &str| stitchcraft_formats::decode(&std::fs::read(path).unwrap()).unwrap().name;
    assert_eq!(name(file.to_str().unwrap()), format!("{} {}", name(&first), name(&added)).chars().take(16).collect::<String>().trim_end());
}

#[test]
fn req_cli_069_the_added_design_lies_beside_the_first_and_the_whole_can_be_turned() {
    let dir = TempDir::new("join-side");
    let (first, added) = (golden("plans/strokes.pes"), golden("plans/strokes.pes"));
    let alone = sewn_box(&plan_of(&first)).unwrap();
    let size = |words: &[&str]| {
        let (out, _, file) = join(&dir, "both.pes", &[&[first.as_str(), &added], words].concat());
        assert_eq!(out.status, Status::Done, "{words:?}: {}", out.stderr);
        let sewn = sewn_box(&plan_of(file.to_str().unwrap())).unwrap();
        [sewn.width(), sewn.height()]
    };
    let near = |got: [f64; 2], want: [f64; 2]| assert!(got.iter().zip(want).all(|(got, want)| (got - want).abs() < 0.15), "{got:?}, not {want:?}");
    let (w, h) = (alone.width(), alone.height());
    near(size(&["--gap", "2"]), [w, h + 2.0 + h]);
    near(size(&[]), [w, h + 5.0 + h]);
    near(size(&["--gap", "2", "--turn", "90"]), [h + 2.0 + h, w]);
    near(size(&["--gap", "2", "--turn-added", "90"]), [w.max(h), h + 2.0 + w]);
    near(size(&["--at=-1,-3"]), [w + 1.0, h + 3.0]);
}

#[test]
fn req_cli_069_a_design_the_hoop_doesn_t_hold_is_refused() {
    let dir = TempDir::new("join-hoop");
    let sheet = golden("plans/patch.pes");
    let (out, report, file) = join(&dir, "both.pes", &[&sheet, &sheet, "--at", "0,150"]);
    assert_eq!((out.status, codes(&report), file.exists()), (Status::DesignErrors, vec!["SC-E0701"], false), "{}", out.stderr);
    // Nearer to each other they fit.
    let (out, _, _) = join(&dir, "both.pes", &[&sheet, &sheet, "--at", "0,60"]);
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
}

#[test]
fn req_cli_069_2_designs_on_one_spot_are_told_of_the_thread_that_lies_there() {
    let dir = TempDir::new("join-thick");
    let sheet = golden("plans/patch.pes");
    let said = |words: &[&str]| {
        let (out, report, _) = join(&dir, "both.pes", &[&[sheet.as_str(), &sheet], words].concat());
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        codes(&report).contains(&"SC-W0913")
    };
    assert!(said(&["--place", "on"]));
    assert!(!said(&["--place", "below"]));
    let limit = 4.0;
    assert_eq!(thicker((10.0, limit), (10.9, limit)), None);
    let told = thicker((10.0, limit), (12.0, limit)).unwrap();
    assert!(told.message.contains(" 2.0 mm² more ") && told.message.contains(" 4 fills "), "{told}");
}

#[test]
fn req_cli_069_files_that_name_no_thread_keep_theirs_apart_and_take_the_threads_given() {
    let dir = TempDir::new("join-dst");
    let sheet = golden("plans/strokes.dst");
    let threads = plan_of(&sheet).color_entries().len();
    let (out, report, _) = join(&dir, "both.pes", &[&sheet, &sheet, "--place", "below"]);
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
    assert_eq!(codes(&report).iter().filter(|code| **code == "SC-W0604").count(), 1);
    assert_eq!(report["threads"].as_array().unwrap().len(), 2 * threads, "no thread of one passes for one of the other");
    // The added one's threads are counted after the first's, and in the same threads each goes on the machine once.
    let given: Vec<String> = (0..2 * threads).map(|n| format!("--thread={}=#{:06x}", n + 1, 0x30_40_50 * (n % threads + 1))).collect();
    let words: Vec<&str> = [sheet.as_str(), &sheet, "--place", "below"].into_iter().chain(given.iter().map(String::as_str)).collect();
    let (out, report, file) = join(&dir, "both.dst", &words);
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
    let entries = report["threads"].as_array().unwrap();
    let put_on: Vec<&Value> = entries.iter().filter(|thread| thread["stop"] != true).map(|thread| &thread["color"]).collect();
    assert_eq!(put_on.len(), threads, "{entries:?}");
    assert_eq!(plan_of(file.to_str().unwrap()).stats().stitches, 2 * plan_of(&sheet).stats().stitches);
}

#[test]
fn what_can_t_be_joined_is_said() {
    let dir = TempDir::new("join-wrong");
    let sheet = golden("plans/patch.pes");
    let junk = dir.join("junk.pes");
    std::fs::write(&junk, b"not embroidery").unwrap();
    let junk = junk.to_str().unwrap();
    for (words, status) in [
        (&[junk, sheet.as_str()][..], Status::DesignErrors),
        (&[&sheet, junk], Status::DesignErrors),
        (&[&sheet, "nowhere.pes"], Status::Io),
        (&[&sheet, &sheet, "--profile", "none"], Status::Usage),
        (&[&sheet, &sheet, "--thread", "1=no such thread"], Status::Usage),
    ] {
        let (out, _, file) = join(&dir, "both.pes", words);
        assert_eq!((out.status, file.exists()), (status, false), "{words:?}: {}", out.stderr);
    }
    assert_eq!(join(&dir, "both.txt", &[&sheet, &sheet]).0.status, Status::Usage);
    assert_eq!(join(&dir, "junk.pes", &[junk, &sheet]).0.status, Status::Usage, "it would replace what it is made of");
    let (_, report, _) = join(&dir, "both.pes", &[&sheet, &sheet, "--place", "right", "--thread", "#123456=#654321"]);
    assert!(codes(&report).contains(&"SC-W0507"));
}

#[test]
fn only_threads_that_a_file_does_not_name_are_numbered_on() {
    let mut read = stitchcraft_formats::decode(&std::fs::read(golden("plans/patch.pes")).unwrap()).unwrap();
    let threads = |plan: StitchPlan| plan.blocks.into_iter().map(|block| block.thread).collect::<Vec<_>>();
    assert!(read.colors);
    assert_eq!(threads(numbered(read.clone(), 3)), threads(read.plan.clone()));
    read.colors = false;
    assert_eq!(threads(numbered(read, 3))[0].name.as_deref(), Some("thread 4"));
}
