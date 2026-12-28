//! `REQ-CLI-051`: the JSON report each command writes with `--report`, run as an agent runs it.

// Test code may unwrap and index. It runs `stitch` on files in folders of its own.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::disallowed_methods)]

use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};
use stitchcraft_testkit::temp::TempDir;

fn stitch(dir: impl AsRef<Path>, args: &[&str]) -> Output {
    stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch"))).args(args).current_dir(dir).output().unwrap()
}

/// A new folder with `files` of `conformance/` in it.
fn folder(name: &str, files: &[&str]) -> TempDir {
    let dir = TempDir::new(&format!("reports-{name}"));
    for file in files {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance").join(file);
        std::fs::copy(&from, dir.join(from.file_name().unwrap().to_str().unwrap())).unwrap();
    }
    dir
}

fn json_of(dir: &TempDir, file: &str) -> Value {
    serde_json::from_slice(&std::fs::read(dir.join(file)).unwrap()).unwrap()
}

/// The report of `stitch args --report r.json`, which ends with exit status `status`.
fn report(dir: &TempDir, args: &[&str], status: i32) -> Value {
    let out = stitch(dir, &[args, &["--report", "r.json"]].concat());
    assert_eq!(out.status.code(), Some(status), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    let report = json_of(dir, "r.json");
    assert!(report["diagnostics"].is_array(), "{args:?}: {report}");
    std::fs::remove_file(dir.join("r.json")).unwrap();
    report
}

fn codes(report: &Value) -> Vec<&str> {
    report["diagnostics"].as_array().unwrap().iter().map(|said| said["code"].as_str().unwrap()).collect()
}

#[test]
fn req_cli_051_every_command_takes_a_report() {
    fn without(commands: &Value, before: &str, found: &mut Vec<String>) {
        for command in commands.as_array().unwrap() {
            let name = format!("{before}{}", command["name"].as_str().unwrap());
            let inside = command["commands"].as_array().unwrap();
            if !inside.is_empty() {
                without(&command["commands"], &format!("{name} "), found);
            } else if !command["arguments"].as_array().unwrap().iter().any(|argument| argument["long"] == "--report") {
                found.push(name);
            }
        }
    }
    let described: Value = serde_json::from_slice(&stitch(".", &["describe", "commands"]).stdout).unwrap();
    let mut found = Vec::new();
    without(&described["commands"], "", &mut found);
    found.sort();
    assert_eq!(found, ["describe", "mcp"]);
}

#[test]
fn req_cli_051_commands_name_a_file_its_counts_and_its_threads_alike() {
    let dir = folder("alike", &["fixtures/svg/strokes.svg"]);
    let sheet = report(&dir, &["testsheet", "TS-01", "-o", "a.pes"], 0);
    assert_eq!((&sheet["sheet"], &sheet["file"]["path"]), (&json!("TS-01"), &json!("a.pes")));
    assert!(!sheet["checks"].as_array().unwrap().is_empty());
    let inspected = report(&dir, &["inspect", "a.pes"], 0);
    let converted = report(&dir, &["convert", "a.pes", "-o", "b.pes"], 0);
    let planned = report(&dir, &["plan", "strokes.svg", "-o", "c.pes"], 0);
    // The file written, as `stitch inspect` finds it, and the file read.
    for key in ["stitches", "size_mm", "threads"] {
        assert_eq!(sheet[key], inspected[key], "{key}");
        assert_eq!(converted[key], inspected[key], "{key}");
        assert!(!planned[key].is_null(), "{key}");
    }
    assert_eq!(sheet["file"]["sha256"], inspected["file"]["sha256"]);
    assert_eq!(converted["from"], inspected["file"]);
    assert_eq!(converted["file"]["path"], "b.pes");
}

#[test]
fn req_cli_051_each_command_says_what_only_it_knows() {
    let dir = folder("own", &["fixtures/svg/strokes.svg", "golden/testsheets/TS-01.dst"]);
    let drawn = report(&dir, &["preview", "TS-01.dst", "-o", "a.png", "--scale", "2", "--style", "simple"], 0);
    assert_eq!(
        (&drawn["picture"]["path"], &drawn["picture"]["style"], &drawn["picture"]["pixels_per_mm"]),
        (&json!("a.png"), &json!("simple"), &json!(2.0))
    );
    assert!(drawn["picture"]["width"].as_u64().unwrap() > 0 && drawn["picture"]["height"].as_u64().unwrap() > 0);
    assert_eq!((codes(&drawn), &drawn["profile"], &drawn["from"]["format"]), (vec!["SC-W0604"], &json!("brother-pe800-5x7"), &json!("DST")));
    assert_eq!(codes(&report(&dir, &["convert", "TS-01.dst", "-o", "b.pes"], 0)), ["SC-W0604"]);

    let described: Value = serde_json::from_slice(&stitch(&dir, &["describe", "profiles", "diagnostics"]).stdout).unwrap();
    assert_eq!(report(&dir, &["profiles"], 0)["profiles"], described["profiles"]);
    let explained = &report(&dir, &["explain", "w0702"], 0)["explained"];
    assert!(described["diagnostics"].as_array().unwrap().contains(explained) && explained["code"] == "SC-W0702");
    assert!(report(&dir, &["testsheet", "--list"], 0)["sheets"].as_array().unwrap().iter().any(|sheet| sheet["sheet"] == "TS-01"));

    let palette = report(&dir, &["palette", "-o", "a.gpl"], 0);
    let lines = std::fs::read_to_string(dir.join("a.gpl")).unwrap().lines().count();
    assert_eq!(palette["threads"].as_array().unwrap().len(), lines - 4, "a thread for each line after the header");
    assert!(palette["threads"][0]["name"].is_string() && palette["threads"][0]["color"].as_str().unwrap().starts_with('#'));
    assert_eq!(palette["profile"], "brother-pe800-5x7");

    let expanded = report(&dir, &["expand", "strokes.svg", "-o", "parts.svg"], 0);
    assert_eq!((&expanded["design"], &expanded["expanded"]["path"]), (&json!("strokes.svg"), &json!("parts.svg")));
    assert!(expanded["expanded"]["parts"].as_u64().unwrap() > 0);

    let bundled = report(&dir, &["bug-report", "strokes.svg", "-o", "bundle.json"], 0);
    assert_eq!((&bundled["bundle"], &bundled["design"]), (&json!("bundle.json"), &json!("strokes.svg")));
    let replayed = report(&dir, &["bug-report", "--replay", "bundle.json"], 0);
    assert_eq!((&replayed["reproduced"], &replayed["now"], &replayed["then"]), (&json!(true), &bundled["result"], &bundled["result"]));
    // A bundle that says another plan came of its design doesn't reproduce, and the report has both.
    let mut other = json_of(&dir, "bundle.json");
    other["result"]["plan"]["sha256"] = json!("0");
    std::fs::write(dir.join("other.json"), other.to_string()).unwrap();
    let replayed = report(&dir, &["bug-report", "--replay", "other.json"], 1);
    assert_eq!((&replayed["reproduced"], &replayed["then"]["plan"]["sha256"]), (&json!(false), &json!("0")));
    assert_ne!(replayed["now"], replayed["then"]);
}

#[test]
fn req_cli_051_errors_leave_the_report_alone_and_it_says_why() {
    let dir = folder("errors", &[]);
    std::fs::write(dir.join("junk.pes"), b"not embroidery").unwrap();
    std::fs::write(dir.join("junk.svg"), b"not a drawing").unwrap();
    let refused: [(&[&str], &str); 8] = [
        (&["inspect", "junk.pes"], "SC-E0603"),
        (&["convert", "junk.pes", "-o", "out.dst"], "SC-E0603"),
        (&["preview", "junk.pes", "-o", "out.png"], "SC-E0603"),
        (&["plan", "junk.svg", "-o", "out.pes"], "SC-E0"),
        (&["expand", "junk.svg", "-o", "out.svg"], "SC-E0"),
        (&["lettering", "Hi", "--font", "junk.pes", "--height", "9", "-o", "out.pes"], "SC-E"),
        (&["font", "sample", "junk.pes", "-o", "out.pes"], "SC-E"),
        (&["bug-report", "--replay", "junk.pes"], "SC-E0012"),
    ];
    for (args, code) in refused {
        let report = report(&dir, args, 1);
        let said = codes(&report);
        assert!(said.iter().any(|said| said.starts_with(code)), "{args:?}: {said:?}");
        let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|file| file.unwrap().file_name().into_string().unwrap()).collect();
        left.sort();
        assert_eq!(left, ["junk.pes", "junk.svg"], "{args:?}");
    }
    // A sheet that doesn't fit the hoop, whose report says which sheet it was.
    let large = report(&dir, &["testsheet", "TS-10B", "--profile", "brother-pe800-4x4", "-o", "out.pes"], 1);
    assert_eq!((codes(&large), &large["sheet"]), (vec!["SC-E0701"], &json!("TS-10B")));
}

#[test]
fn req_cli_051_a_report_is_no_other_file_and_a_wrong_command_line_gives_none() {
    let dir = folder("same", &["fixtures/svg/strokes.svg", "golden/testsheets/TS-01.dst"]);
    assert_eq!(stitch(&dir, &["bug-report", "strokes.svg", "-o", "bundle.json"]).status.code(), Some(0));
    let same: [(&[&str], &str); 11] = [
        (&["convert", "TS-01.dst", "-o", "x.pes"], "x.pes"),
        (&["convert", "TS-01.dst", "-o", "x.pes"], "TS-01.dst"),
        (&["preview", "TS-01.dst", "-o", "x.png"], "x.png"),
        (&["testsheet", "TS-01", "-o", "x.pes"], "x.pes"),
        (&["palette", "-o", "x.gpl"], "x.gpl"),
        (&["expand", "strokes.svg", "-o", "x.svg"], "strokes.svg"),
        (&["cutout", "strokes.svg", "-o", "x.png"], "x.png"),
        (&["lettering", "Hi", "--font", "none", "-o", "x.pes"], "x.pes"),
        (&["bug-report", "strokes.svg", "-o", "x.json"], "x.json"),
        (&["bug-report", "--replay", "bundle.json"], "bundle.json"),
        (&["inspect", "TS-01.dst"], "TS-01.dst"),
    ];
    for (args, file) in same {
        let before = std::fs::read(dir.join(file)).ok();
        assert_eq!(stitch(&dir, &[args, &["--report", file]].concat()).status.code(), Some(2), "{args:?} {file}");
        assert_eq!(std::fs::read(dir.join(file)).ok(), before, "{args:?} {file}");
    }
    assert_eq!(stitch(&dir, &["explain", "SC-X1", "--report", "r.json"]).status.code(), Some(2));
    assert_eq!(stitch(&dir, &["inspect", "none.pes", "--report", "r.json"]).status.code(), Some(3));
    assert!(!dir.join("r.json").exists());
    // A report that can't be written leaves the other files unwritten too.
    for args in
        [&["palette", "-o", "y.gpl"][..], &["profiles"], &["explain", "SC-W0702"], &["testsheet", "--list"], &["convert", "TS-01.dst", "-o", "y.pes"]]
    {
        assert_eq!(stitch(&dir, &[args, &["--report", "nowhere/r.json"]].concat()).status.code(), Some(3), "{args:?}");
    }
    assert!(!dir.join("y.gpl").exists() && !dir.join("y.pes").exists());
}
