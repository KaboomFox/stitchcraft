//! `REQ-CLI-074`: a design made a patch, `stitch plan --patch`, run as a person runs it.

// Test code may unwrap and index. It runs `stitch` on files in folders of its own.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::disallowed_methods)]

use std::process::{Command, Output};

use serde_json::Value;
use stitchcraft_testkit::temp::TempDir;

/// A design of the simple app: a cat's face in a ring, on a disc.
const CAT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../app/designs/cat.svg");

fn stitch(dir: &TempDir, args: &[&str]) -> Output {
    stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch"))).args(args).current_dir(dir.path()).output().unwrap()
}

/// The report of the cat planned with `args`.
fn sewn(dir: &TempDir, args: &[&str]) -> Value {
    let out = stitch(dir, &[&["plan", CAT, "--auto", "-o", "cat.pes", "--report", "r.json"], args].concat());
    assert_eq!(out.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&std::fs::read(dir.join("r.json")).unwrap()).unwrap()
}

/// The size of the design of `report`, across and down in millimetres.
fn size(report: &Value) -> [f64; 2] {
    let find = |facts: &Value| facts["size_mm"].as_array().map(|size| [0, 1].map(|side| size[side].as_f64().unwrap()));
    find(report).or_else(|| report.as_object().unwrap().values().find_map(find)).unwrap()
}

#[test]
fn req_cli_074_a_patch_has_the_size_asked_with_its_border() {
    let dir = TempDir::new("patch-size");
    for patch in ["outline", "circle", "rectangle", "Circle, width=6, gap=3"] {
        let [across, down] = size(&sewn(&dir, &["--size", "80", "--patch", patch]));
        assert!((79.0..=80.5).contains(&across) && (79.0..=80.5).contains(&down), "{patch}: {across} x {down}");
    }
    // Without a size the design is as large as it is drawn, and the border goes round that: 2 times 4 and 1.5 mm.
    let [bare, bordered] = [&[][..], &["--patch", "circle"][..]].map(|args| size(&sewn(&dir, args))[0]);
    assert!((bordered - bare - 11.0).abs() < 0.5, "{bare} and {bordered}");
}

#[test]
fn req_cli_074_a_circle_or_a_rectangle_is_no_smaller_than_the_least_asked() {
    let dir = TempDir::new("patch-least");
    let near = |size: [f64; 2], wanted: [f64; 2]| (size[0] - wanted[0]).abs() < 0.5 && (size[1] - wanted[1]).abs() < 0.5;
    for (patch, wanted) in [("circle,least=110", [110.0; 2]), ("circle,least=20x115", [115.0; 2]), ("rectangle,least=110x130", [110.0, 130.0])] {
        let made = size(&sewn(&dir, &["--patch", patch]));
        assert!(near(made, wanted), "{patch}: {made:?}");
    }
    // A design that needs more gets it, on each side by itself.
    let [own, least] = ["circle", "circle,least=10"].map(|patch| size(&sewn(&dir, &["--patch", patch])));
    assert_eq!(own, least);
    let [across, down] = size(&sewn(&dir, &["--patch", "rectangle,least=10x120"]));
    assert!(near([across, down], [size(&sewn(&dir, &["--patch", "rectangle"]))[0], 120.0]), "{across} x {down}");
}

#[test]
fn req_cli_074_the_border_s_thread_is_one_of_the_machine_s_by_its_name() {
    let dir = TempDir::new("patch-thread");
    let last = |args: &[&str]| sewn(&dir, args)["threads"].as_array().unwrap().last().unwrap()["color"].as_str().unwrap().to_string();
    // The PEC palette's own colour of that name. Without one it is the darkest thread of the cat, its blue.
    assert_eq!(last(&["--patch", "circle,thread=emerald green"]), "#00673e");
    assert_ne!(last(&["--patch", "circle"]), "#00673e");
    let refused = stitch(&dir, &["plan", CAT, "--auto", "-o", "x.pes", "--patch", "circle,thread=Emerland Green"]);
    assert_eq!(refused.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("Emerald Green"), "the nearest name is told");
}

#[test]
fn req_cli_074_what_isn_t_a_patch_is_told_with_what_is() {
    let dir = TempDir::new("patch-unread");
    let told = [
        ("star", "outline, circle or rectangle"),
        ("circle,width=9", "1.5 to 7 mm"),
        ("outline,least=90", "for a circle or a rectangle"),
        ("circle,least=9x", "least size"),
        ("circle,gap=-1", "0 to 50 mm"),
        ("circle,colour=red", "thread=THREAD"),
        ("circle,thread=#12", "#rrggbb"),
    ];
    for (patch, says) in told {
        let out = stitch(&dir, &["plan", CAT, "-o", "x.pes", "--patch", patch]);
        assert_eq!(out.status.code(), Some(2), "{patch}");
        assert!(String::from_utf8_lossy(&out.stderr).contains(says), "{patch}: {}", String::from_utf8_lossy(&out.stderr));
        assert!(!dir.join("x.pes").exists());
    }
}

/// The machine file of a cat and its name.
const CAT_AND_NAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/fixtures/cat-and-name.pes");

/// The facts of the file that `stitch` made with `args`, which write it to `made.pes`, as `stitch inspect` has them.
fn made(dir: &TempDir, args: &[&str]) -> Value {
    let out = stitch(dir, &[args, &["-o", "made.pes", "--report", "r.json"]].concat());
    assert_eq!(out.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&std::fs::read(dir.join("r.json")).unwrap()).unwrap()
}

/// `mm` in the tenths of a millimetre that machine files count in.
#[allow(clippy::cast_possible_truncation)]
fn tenths(mm: f64) -> i64 {
    (mm * 10.0).round() as i64
}

/// The needle points of the machine file `name`.
fn needles(dir: &TempDir, name: &std::path::Path) -> Vec<(i64, i64)> {
    let plan = stitchcraft_formats::decode(&std::fs::read(dir.join(name)).unwrap()).unwrap().plan;
    let sewn = plan.stitches().filter(|stitch| stitch.kind == stitchcraft_plan::StitchKind::Normal);
    sewn.map(|stitch| (tenths(stitch.at.x()), tenths(stitch.at.y()))).collect()
}

#[test]
fn req_cli_075_a_finished_design_keeps_its_stitches_inside_the_border() {
    let dir = TempDir::new("patch-finished");
    let design = needles(&dir, std::path::Path::new(CAT_AND_NAME));
    let before = size(&made(&dir, &["convert", CAT_AND_NAME]));
    for shape in ["outline", "rectangle"] {
        let after = size(&made(&dir, &["convert", CAT_AND_NAME, "--patch", shape]));
        // 1.5 and 4 mm on 2 sides, and the ground is measured in squares of 0.4 mm.
        assert!([0, 1].iter().all(|side| (after[*side] - before[*side] - 11.0).abs() < 0.6), "{shape}: {before:?} and {after:?}");
        let patch = needles(&dir, std::path::Path::new("made.pes"));
        assert_eq!(patch[..design.len()], design[..], "{shape}: the design sews first, and as it did");
    }
}

#[test]
fn req_cli_075_the_fabric_of_a_finished_design_is_laid_first() {
    let dir = TempDir::new("patch-finished-fabric");
    let stops = |args: &[&str]| made(&dir, args)["stops"].as_u64().unwrap();
    let before = stops(&["convert", CAT_AND_NAME]);
    assert_eq!(stops(&["convert", CAT_AND_NAME, "--patch", "circle,fabric"]), before + 2);
    let design = needles(&dir, std::path::Path::new(CAT_AND_NAME));
    let patch = needles(&dir, std::path::Path::new("made.pes"));
    let starts = patch.windows(20).position(|run| *run == design[..20]).unwrap();
    assert!((100..600).contains(&starts), "2 lines round the design come first, {starts} stitches");
}

#[test]
fn req_cli_075_2_designs_joined_get_one_border() {
    let dir = TempDir::new("patch-joined");
    let badge = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/fixtures/applique-heart.pes");
    let bare = size(&made(&dir, &["join", badge, badge, "--gap", "10"]));
    let bordered = size(&made(&dir, &["join", badge, badge, "--gap", "10", "--patch", "outline,width=3,gap=2"]));
    assert!([0, 1].iter().all(|side| (bordered[*side] - bare[*side] - 10.0).abs() < 0.6), "{bare:?} and {bordered:?}");
    // With its border the whole has to fit the hoop.
    let out = stitch(&dir, &["join", badge, badge, "--gap", "70", "-o", "large.pes", "--patch", "circle"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("SC-E0701"), "{}", String::from_utf8_lossy(&out.stderr));
}
