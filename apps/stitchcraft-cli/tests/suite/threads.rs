//! `REQ-CLI-068`: other threads in the place of those a design sews, `--thread` of `stitch plan`, run as a
//! person runs them.

// Test code may unwrap and index. It runs `stitch` on files in folders of its own.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::disallowed_methods)]

use std::process::{Command, Output};

use serde_json::{Value, json};
use stitchcraft_testkit::temp::TempDir;

/// 2 squares and a disc apart from one another, red, blue and green.
const DESIGN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="90mm" height="30mm" viewBox="0 0 90 30">
  <rect x="5" y="5" width="15" height="15" fill="#c00000"/>
  <rect x="35" y="5" width="15" height="15" fill="#1f4e9c"/>
  <circle cx="75" cy="12" r="8" fill="#107040"/>
</svg>"##;

/// Runs `stitch` with `words`, a report asked for: how it ended, and the report.
fn stitch(dir: &TempDir, words: &[&str]) -> (Output, Value) {
    std::fs::write(dir.join("design.svg"), DESIGN).unwrap();
    let program = env!("CARGO_BIN_EXE_stitch");
    let out = stitchcraft_testkit::reach::case(Command::new(program)).args(words).args(["--report", "r.json"]).current_dir(dir.path()).output();
    let report = std::fs::read(dir.join("r.json")).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    (out.unwrap(), report)
}

fn said(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The colours of the threads in `report`, in the order they sew.
fn colours(report: &Value) -> Vec<&str> {
    report["threads"].as_array().unwrap().iter().map(|thread| thread["color"].as_str().unwrap()).collect()
}

#[test]
fn req_cli_068_a_design_is_saved_in_the_threads_a_person_picks() {
    let dir = TempDir::new("threads-picked");
    for auto in [&[][..], &["--auto"][..]] {
        let (_, drawn) = stitch(&dir, &[&["plan", "design.svg", "-o", "drawn.pes"], auto].concat());
        let changes = ["--thread", "#1f4e9c=Prussian Blue", "--thread", "#107040=#ffffff"];
        let (out, picked) = stitch(&dir, &[&["plan", "design.svg", "-o", "picked.pes"], &changes[..], auto].concat());
        assert_eq!(out.status.code(), Some(0), "{}", said(&out));
        assert!(drawn["threads"].as_array().unwrap().iter().all(|thread| thread["name"].is_null()), "{drawn}");
        assert_eq!(picked["threads"].as_array().unwrap().last().unwrap()["color"], "#ffffff");
        assert!(picked["threads"].as_array().unwrap().iter().any(|thread| thread["name"] == "Prussian Blue"), "{picked}");
        // It is the design it was in all else.
        for same in ["stitches", "jumps", "trims", "size_mm"] {
            assert!(!drawn[same].is_null() && drawn[same] == picked[same], "{same}: {drawn} and {picked}");
        }
    }
}

#[test]
fn req_cli_068_a_thread_picked_for_2_colours_is_put_on_the_machine_once() {
    let dir = TempDir::new("threads-one");
    let one = |from: &str| format!("{from}=#c00000");
    let (out, report) = stitch(&dir, &["plan", "design.svg", "-o", "one.pes", "--thread", &one("#1f4e9c"), "--thread", &one("#107040")]);
    assert_eq!((out.status.code(), &report["color_changes"]), (Some(0), &json!(0)), "{}", said(&out));
    // This machine cuts at no jump: it stops where the thread changed, cuts it and goes on in the same thread.
    let stops: Vec<bool> = report["threads"].as_array().unwrap().iter().map(|thread| thread["stop"] == true).collect();
    assert!(stops == [false, true, true] && colours(&report) == ["#c00000"; 3], "{report}");
}

#[test]
fn req_cli_068_a_name_that_is_no_thread_is_refused_and_a_colour_nothing_sews_is_said() {
    let dir = TempDir::new("threads-wrong");
    let (out, _) = stitch(&dir, &["plan", "design.svg", "-o", "a.pes", "--thread", "#c00000=no such"]);
    assert!(out.status.code() == Some(2) && said(&out).contains("--thread no such: ") && !dir.join("a.pes").exists(), "{}", said(&out));
    let (out, report) = stitch(&dir, &["plan", "design.svg", "-o", "a.pes", "--thread", "#ffffff=black"]);
    assert!(out.status.success() && said(&out).contains("SC-W0507") && colours(&report) == ["#c00000", "#1f4e9c", "#107040"], "{}", said(&out));
}

#[test]
fn req_cli_068_a_finished_file_takes_the_threads_as_the_design_does() {
    let dir = TempDir::new("threads-convert");
    // As the design is planned: the red and the blue square in one thread, which are apart, and the disc in white.
    let changes = [["#1f4e9c", "Red"], ["#107040", "#ffffff"]].map(|[from, to]| format!("{from}={to}"));
    for auto in [&[][..], &["--auto"][..]] {
        let (_, drawn) = stitch(&dir, &[&["plan", "design.svg", "-o", "drawn.pes"], auto].concat());
        let planned = ["plan", "design.svg", "-o", "design.pes", "--preview", "planned.png", "--thread", "#c00000=Red"];
        let (out, planned) = stitch(&dir, &[&planned[..], &["--thread", &changes[0], "--thread", &changes[1]], auto].concat());
        assert!(out.status.success(), "{}", said(&out));
        // The file stores the threads by their places alone, each as the machine's thread nearest it.
        let threads = drawn["threads"].as_array().unwrap();
        let place = |color: &str| threads.iter().position(|thread| thread["color"] == color).unwrap() + 1;
        let [red, blue, green] = [("#c00000", "Red"), ("#1f4e9c", "Red"), ("#107040", "#ffffff")].map(|(from, to)| format!("{}={to}", place(from)));
        let convert = ["convert", "drawn.pes", "-o", "file.pes", "--preview", "file.png", "--thread", &red, "--thread", &blue, "--thread", &green];
        let (out, filed) = stitch(&dir, &convert);
        assert!(out.status.success(), "{}", said(&out));
        for same in ["stitches", "jumps", "trims", "stops", "color_changes", "size_mm", "threads"] {
            assert_eq!(filed[same], planned[same], "{same}");
        }
        let bytes = |name: &str| std::fs::read(dir.join(name)).unwrap();
        assert!(bytes("file.png") == bytes("planned.png"), "{auto:?}");
        assert!(filed["preview"]["width"].as_u64() > Some(100) && filed["file"]["bytes"] == planned["file"]["bytes"], "{filed}");
    }
    let (out, _) = stitch(&dir, &["convert", "drawn.pes", "-o", "wrong.pes", "--thread", "1=no such"]);
    assert!(out.status.code() == Some(2) && !dir.join("wrong.pes").exists(), "{}", said(&out));
    let (out, _) = stitch(&dir, &["convert", "drawn.pes", "-o", "wrong.pes", "--profile", "none"]);
    assert_eq!(out.status.code(), Some(2));
}
