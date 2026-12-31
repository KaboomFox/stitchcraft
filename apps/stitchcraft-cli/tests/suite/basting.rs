//! `REQ-CLI-083`: `--baste`, the loose line round a design that sews first, run as a person runs it.

// Test code may unwrap and index. It runs `stitch` on files in folders of its own.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::disallowed_methods)]

use std::process::{Command, Output};

use serde_json::{Value, json};
use stitchcraft_testkit::temp::TempDir;

/// A design of the simple app, and a finished file.
const CAT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../app/designs/cat.svg");
const HEART: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/fixtures/applique-heart.pes");
const DOCUMENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/vectorcraft/traced-badge.vectorcraft");

fn stitch(dir: &TempDir, args: &[&str]) -> Output {
    stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch"))).args(args).current_dir(dir.path()).output().unwrap()
}

/// The size of what `args` make, across and down in tenths of a millimetre, and how often the machine stops.
fn made(dir: &TempDir, args: &[&str]) -> ([i64; 2], u64) {
    let out = stitch(dir, &[args, &["-o", "made.pes", "--report", "r.json"]].concat());
    assert_eq!(out.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    let report: Value = serde_json::from_slice(&std::fs::read(dir.join("r.json")).unwrap()).unwrap();
    let find = |report: &Value| report.get("size_mm").map(|_| report.clone());
    let facts = find(&report).or_else(|| report.as_object().unwrap().values().find_map(find)).unwrap();
    let size = [0, 1].map(|side| (facts["size_mm"][side].as_f64().unwrap() * 10.0).round() as i64);
    (size, facts["stops"].as_u64().unwrap())
}

#[test]
fn req_cli_083_each_command_that_writes_a_design_gives_it_the_line() {
    let dir = TempDir::new("basting");
    for args in [&["plan", CAT, "--auto", "--size", "60"][..], &["convert", HEART], &["join", HEART, HEART]] {
        let (size, stops) = made(&dir, args);
        let (basted, more) = made(&dir, &[args, &["--baste"]].concat());
        assert!([0, 1].iter().all(|side| (basted[*side] - size[*side] - 100).abs() <= 1), "{args:?}: {size:?} and {basted:?}");
        // The reference machine cuts no thread, and stops after the line for the person to.
        assert_eq!(more, stops + 1, "{args:?}");
    }
}

#[test]
fn req_cli_083_a_document_that_asks_for_the_line_has_it_without_the_option() {
    let dir = TempDir::new("basting-document");
    let mut document: Value = serde_json::from_slice(&std::fs::read(DOCUMENT).unwrap()).unwrap();
    let save = |document: &Value| std::fs::write(dir.join("a.vectorcraft"), serde_json::to_vec(document).unwrap()).unwrap();
    save(&document);
    let args = ["plan", "a.vectorcraft"];
    let (bare, asked) = (made(&dir, &args), made(&dir, &["plan", "a.vectorcraft", "--baste"]));
    document["document"]["unknown"]["pluginData"]["dev.stitchcraft.settings"] = json!({ "basting_line": true });
    save(&document);
    assert_eq!(made(&dir, &args), asked);
    assert_eq!(asked.0[0], bare.0[0] + 100);
}

#[test]
fn req_cli_083_a_finished_design_that_fills_the_hoop_is_told_and_sews_without_it() {
    let dir = TempDir::new("basting-full");
    made(&dir, &["plan", CAT, "--auto", "--size", "134"]);
    std::fs::rename(dir.join("made.pes"), dir.join("full.pes")).unwrap();
    let bare = made(&dir, &["convert", "full.pes"]);
    let out = stitch(&dir, &["convert", "full.pes", "--baste", "-o", "line.pes"]);
    assert!(out.status.success() && String::from_utf8_lossy(&out.stderr).contains("SC-W0704"), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(made(&dir, &["convert", "line.pes"]), bare);
}
