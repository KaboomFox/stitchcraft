//! `REQ-CLI-084`: `--fabric`, the colour of the fabric, which isn't sewn wherever a picture has it, run as a person runs it.

// Test code may unwrap and index. It runs `stitch` on files in folders of its own.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::disallowed_methods)]

use std::process::{Command, Output};

use serde_json::{Value, json};
use stitchcraft_testkit::temp::TempDir;

/// A black ring and a black pine on gold, and a red sun.
const BADGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/fixtures/pine-badge.svg");
const DOCUMENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/vectorcraft/traced-badge.vectorcraft");

fn stitch(dir: &TempDir, args: &[&str]) -> Output {
    stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch"))).args(args).current_dir(dir.path()).output().unwrap()
}

/// The colours that `args` have sewn, how many stitches, and the picture.
fn made(dir: &TempDir, args: &[&str]) -> (Vec<String>, u64, Vec<u8>) {
    let out = stitch(dir, &[args, &["-o", "made.pes", "--report", "r.json", "--preview", "p.png"]].concat());
    assert_eq!(out.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    let report: Value = serde_json::from_slice(&std::fs::read(dir.join("r.json")).unwrap()).unwrap();
    let mut colours: Vec<String> = report["threads"].as_array().unwrap().iter().map(|thread| thread["color"].as_str().unwrap().to_string()).collect();
    colours.sort_unstable();
    colours.dedup();
    (colours, report["stitches"].as_u64().unwrap(), std::fs::read(dir.join("p.png")).unwrap())
}

#[test]
fn req_cli_084_what_has_the_fabric_s_colour_is_not_sewn_and_the_picture_lies_on_it() {
    let dir = TempDir::new("fabric");
    let plan = |more: &[&str]| made(&dir, &[&["plan", BADGE, "--auto", "--size", "60"], more].concat());
    let (whole, bare) = (plan(&[]), plan(&["--fabric", "Black"]));
    assert_eq!((whole.0.len(), &bare.0[..]), (3, &["#be2828".to_string(), "#ecb834".to_string()][..]));
    assert!(bare.1 < whole.1 * 2 / 3, "{} and {}", bare.1, whole.1);
    // The same colour by its numbers, a shade off: the file is the same, and the picture lies on another black.
    let near = plan(&["--fabric", "#101012"]);
    assert_eq!((&near.0, near.1), (&bare.0, bare.1));
    assert!(near.2 != bare.2 && bare.2 != whole.2);
    // Nothing has this colour, and that is said.
    let out = stitch(&dir, &["plan", BADGE, "--auto", "--size", "60", "--fabric", "#0050c8", "-o", "blue.pes"]);
    assert!(out.status.success() && String::from_utf8_lossy(&out.stderr).contains("Nothing in the picture has the fabric's colour, #0050c8"));
}

#[test]
fn req_cli_084_a_document_s_own_fabric_counts_unless_the_option_names_another() {
    let dir = TempDir::new("fabric-document");
    let mut document: Value = serde_json::from_slice(&std::fs::read(DOCUMENT).unwrap()).unwrap();
    let save = |document: &Value| std::fs::write(dir.join("a.vectorcraft"), serde_json::to_vec(document).unwrap()).unwrap();
    save(&document);
    let whole = made(&dir, &["plan", "a.vectorcraft"]);
    let fabric = whole.0[0].clone();
    let asked = made(&dir, &["plan", "a.vectorcraft", "--fabric", &fabric]);
    assert!(!asked.0.contains(&fabric) && asked.1 < whole.1);
    document["document"]["unknown"]["pluginData"]["dev.stitchcraft.settings"] = json!({ "fabric_colour": fabric });
    save(&document);
    assert_eq!(made(&dir, &["plan", "a.vectorcraft"]), asked);
    let other = whole.0.last().unwrap();
    assert!(made(&dir, &["plan", "a.vectorcraft", "--fabric", other]).0.contains(&fabric));
}

#[test]
fn req_cli_084_a_finished_design_sews_whole_and_its_picture_lies_on_the_fabric() {
    let dir = TempDir::new("fabric-cloth");
    let heart = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/fixtures/applique-heart.pes");
    // A picture's first pixel is cloth.
    let first = |file: &str| image::open(dir.join(file)).unwrap().to_rgb8().get_pixel(0, 0).0;
    // A font of one letter, an `a` that is a line.
    std::fs::create_dir(dir.join("font")).unwrap();
    std::fs::write(dir.join("font/font.json"), r#"{"name": "Test", "size": 10, "min_scale": 0.5, "max_scale": 4}"#).unwrap();
    std::fs::write(dir.join("font/ltr.svg"), crate::mcp::LETTER).unwrap();
    for args in [
        &["convert", heart, "-o", "made.pes"][..],
        &["join", heart, heart, "-o", "made.pes"],
        &["lettering", "aa", "--font", "font", "-o", "made.pes"],
        &["names", "aa", "--font", "font", "--folder", "."],
        &["plan", BADGE, "--auto", "--sizes", "40,50", "-o", "made.pes"],
    ] {
        let sewn = |more: &[&str]| {
            let out = stitch(&dir, &[args, &["--preview", "p.png"], more].concat());
            assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
            (first("p.png"), std::fs::read(dir.join(if args[0] == "names" { "aa.pes" } else { "made.pes" })).ok())
        };
        let (plain, on_navy) = (sewn(&[]), sewn(&["--fabric", "#1a2350"]));
        assert_eq!((plain.0 != on_navy.0, on_navy.0), (true, [0x1a, 0x23, 0x50]), "{args:?}");
        assert_eq!(plain.1, on_navy.1, "{args:?}");
    }
}

#[test]
fn req_cli_084_a_colour_that_is_none_is_a_usage_error() {
    let dir = TempDir::new("fabric-unknown");
    for colour in ["blackish", "#12", "3,4", ""] {
        let out = stitch(&dir, &["plan", BADGE, "--auto", "--fabric", colour, "-o", "a.pes"]);
        assert!(out.status.code() == Some(2) && !dir.join("a.pes").exists(), "{colour:?}: {}", String::from_utf8_lossy(&out.stderr));
    }
}
