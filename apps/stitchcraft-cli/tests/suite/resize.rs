//! `REQ-CLI-056` and `REQ-CLI-057`: a drawing's size and a design's turn, `stitch plan --size` and `--turn`, run as a person runs them.

// Test code may unwrap and index. It runs `stitch` on files in folders of its own.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::disallowed_methods)]

use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;
use stitchcraft_testkit::temp::TempDir;

/// A VectorCraft document that a picture was traced into, 40 mm across.
const TRACED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/vectorcraft/traced-badge.vectorcraft");

fn stitch(dir: &TempDir, args: &[&str]) -> Output {
    stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch"))).args(args).current_dir(dir.path()).output().unwrap()
}

/// A bar with a line under it, in a picture 100 by 50 units that is `width` by `height`, written as `design.svg` in the folder `name`.
fn drawn(dir: &TempDir, name: &str, [width, height]: [&str; 2]) {
    std::fs::create_dir_all(dir.join(name)).unwrap();
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 100 50"><rect x="4" y="4" width="88" height="20" fill="#c02020"/><path d="M5,40 H91" stroke="#2040a0" stroke-width="2" fill="none"/></svg>"##
    );
    std::fs::write(dir.join(name).join("design.svg"), svg).unwrap();
}

/// The size of the design `stitch plan` sews with `args`, across and down in millimetres.
fn sewn(dir: &TempDir, args: &[&str]) -> [f64; 2] {
    let out = stitch(dir, &[&["plan"], args, &["-o", "sewn.pes", "--report", "r.json"]].concat());
    assert_eq!(out.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    let report: Value = serde_json::from_slice(&std::fs::read(dir.join("r.json")).unwrap()).unwrap();
    let find = |facts: &Value| facts["size_mm"].as_array().map(|size| [0, 1].map(|side| size[side].as_f64().unwrap()));
    find(&report).or_else(|| report.as_object().unwrap().values().find_map(find)).unwrap()
}

fn bytes(path: impl AsRef<Path>) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

#[test]
fn req_cli_056_a_drawing_given_a_size_sews_as_if_it_had_been_drawn_so() {
    let dir = TempDir::new("resize-drawn-so");
    // The bar is 88 mm long at 1 mm to the unit, and 44 at half of it, with the thread's settings the same.
    drawn(&dir, "small", ["50mm", "25mm"]);
    drawn(&dir, "large", ["100mm", "50mm"]);
    for auto in [&[][..], &["--auto"][..]] {
        for (from, size, as_drawn) in [("small", "88", "large"), ("large", "44", "small")] {
            let plan = |design: &str, more: &[&str], file: &str| {
                let out = stitch(&dir, &[&["plan", design, "-o", file][..], auto, more].concat());
                assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
                bytes(dir.join(file))
            };
            let (asked, drawn) = (plan(&format!("{from}/design.svg"), &["--size", size], "a.pes"), format!("{as_drawn}/design.svg"));
            assert!(asked == plan(&drawn, &[], "b.pes"), "{from} at {size} mm, {auto:?}");
            assert!(asked != plan(&format!("{from}/design.svg"), &[], "c.pes"), "{from} as it is, {auto:?}");
        }
    }
}

#[test]
fn req_cli_056_a_drawing_too_large_for_the_hoop_is_made_to_fit() {
    let dir = TempDir::new("resize-hoop");
    drawn(&dir, "poster", ["900mm", "450mm"]);
    let refused = stitch(&dir, &["plan", "poster/design.svg", "-o", "poster.pes"]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("SC-E0701"), "{}", String::from_utf8_lossy(&refused.stderr));
    // The hoop is 130 by 180 mm. Pull compensation and a row's end move an edge by less than 1 mm.
    let [across, down] = sewn(&dir, &["poster/design.svg", "--size", "hoop"]);
    assert!((128.0..=130.0).contains(&across) && down < 65.0, "{across} x {down}");
    // On its side it has the hoop's longer side.
    let [across, down] = sewn(&dir, &["poster/design.svg", "--size", "hoop", "--turn", "90"]);
    assert!((178.0..=180.0).contains(&down) && across < 90.0, "{across} x {down}");
    // A VectorCraft document has a size as an SVG file has. This one's white paper counts and isn't sewn, so it sews smaller.
    let [small, large] = ["45", "90"].map(|size| {
        let sews = sewn(&dir, &[TRACED, "--size", size]).into_iter().fold(0.0, f64::max);
        let report: Value = serde_json::from_slice(&bytes(dir.join("r.json"))).unwrap();
        let drawn = report["drawn_mm"].as_array().unwrap().iter().map(|side| side.as_f64().unwrap()).fold(0.0, f64::max);
        assert_eq!(drawn, size.parse::<f64>().unwrap(), "the box that was given the size");
        sews
    });
    assert!(large < 90.0 && (large / small - 2.0).abs() < 0.05, "{small} and {large}");
}

#[test]
fn req_cli_057_a_turned_design_sews_the_same_stitches_on_its_side() {
    let dir = TempDir::new("resize-turn");
    drawn(&dir, "bar", ["100mm", "50mm"]);
    let [across, down] = sewn(&dir, &["bar/design.svg"]);
    for turn in ["90", "-90", "270"] {
        assert_eq!(sewn(&dir, &["bar/design.svg", "--turn", turn]), [down, across], "{turn}");
    }
    assert_eq!(sewn(&dir, &["bar/design.svg", "--turn", "180"]), [across, down]);
    // Left and right are 2 ways round, and left is 270.
    let plan = |turn: &str| {
        assert_eq!(stitch(&dir, &["plan", "bar/design.svg", "--turn", turn, "-o", "bar.pes"]).status.code(), Some(0));
        bytes(dir.join("bar.pes"))
    };
    assert!(plan("90") != plan("-90") && plan("-90") == plan("270"));
    let refused = stitch(&dir, &["plan", "bar/design.svg", "--turn", "45", "-o", "x.pes"]);
    assert_eq!(refused.status.code(), Some(2));
}
