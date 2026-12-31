//! The cases of a photo that takes more than 9 thread changes end to end (`REQ-CLI-034`, `REQ-CLI-036`): a small area takes a
//! neighbour's thread, or the photo is laid again. They are kept apart from the other cases of pictures, which are many.

use std::path::Path;
use std::process::Command;

use serde_json::Value;
use stitchcraft_testkit::temp::TempDir;

use super::{COLOURFUL, drawing, fur, given, photo, stitch_calls, text};

/// The cases, each with its name, as [`TESTS`](super::TESTS) lists them.
pub const TESTS: &[(&str, fn())] = &[
    ("diag_sc_i1210_a_photo_laid_again_says_its_thread_changes_then_and_now", diag_sc_i1210_a_photo_laid_again_says_its_thread_changes_then_and_now),
    (
        "diag_sc_i1212_a_photo_whose_areas_took_a_neighbour_s_thread_says_how_many",
        diag_sc_i1212_a_photo_whose_areas_took_a_neighbour_s_thread_says_how_many,
    ),
    (
        "req_cli_036_a_photo_over_9_thread_changes_keeps_its_colours_and_a_small_area_takes_a_neighbour_s_thread",
        req_cli_036_a_photo_over_9_thread_changes_keeps_its_colours_and_a_small_area_takes_a_neighbour_s_thread,
    ),
    (
        "req_cli_034_a_photo_over_9_thread_changes_is_laid_again_4_times_at_the_most",
        req_cli_034_a_photo_over_9_thread_changes_is_laid_again_4_times_at_the_most,
    ),
];

/// The arguments that plan the photo `fur.png` 30 mm large in the photo style.
const PHOTO: [&str; 10] = ["plan", "fur.png", "-o", "fur.pes", "--traced", "fur.vectorcraft", "--size", "30", "--style", "photo"];

fn diag_sc_i1210_a_photo_laid_again_says_its_thread_changes_then_and_now() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-photo-said-again");
    std::fs::write(dir.join("hills.png"), photo()).unwrap();
    let args = ["plan", "hills.png", "-o", "hills.pes", "--size", "30"];
    let said = text(&stitch_calls(dir.path(), &args, None, &[(COLOURFUL, Path::new("12 8"))]).0.stderr);
    let mut lines = said.lines().skip_while(|line| !line.contains("SC-I1210"));
    let first = "info SC-I1210: The photo took 11 thread changes, more than 9, so it was laid again more simply. It now takes 7.";
    assert_eq!(lines.next(), Some(first), "{said}");
    assert_eq!(lines.next(), Some("  hint: Ask for fewer thread changes with --colours 6, or keep every small patch by giving --colours 8."));
}

fn diag_sc_i1212_a_photo_whose_areas_took_a_neighbour_s_thread_says_how_many() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-photo-shared-said");
    std::fs::write(dir.join("fur.png"), fur()).unwrap();
    let said = text(&stitch_calls(dir.path(), &PHOTO, None, &[(COLOURFUL, Path::new("stacks"))]).0.stderr);
    let mut lines = said.lines().skip_while(|line| !line.contains("SC-I1212"));
    let first = "info SC-I1212: The photo took 10 thread changes, more than 9, so 1 area took the thread of a neighbour, 4.0 mm² in all. \
                 It now takes 9, with every colour kept.";
    assert_eq!(lines.next(), Some(first), "{said}");
    assert_eq!(lines.next(), Some("  hint: Nothing to do. To keep every area's own thread, and the thread changes, give --colours 8."));
}

fn req_cli_036_a_photo_over_9_thread_changes_keeps_its_colours_and_a_small_area_takes_a_neighbour_s_thread() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-photo-shared");
    std::fs::write(dir.join("fur.png"), fur()).unwrap();
    let plan = |colours: &str, options: &[&str]| {
        let args = [&PHOTO[..], options].concat();
        let (out, traced) = stitch_calls(dir.path(), &args, None, &[(COLOURFUL, Path::new(colours))]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let mut document: Value = serde_json::from_slice(&std::fs::read(dir.join("fur.vectorcraft")).unwrap()).unwrap();
        let shapes = document.pointer_mut("/document/layers/0/kind/children").unwrap().as_array_mut().unwrap();
        let fill = |shape: &Value| shape.pointer("/appearance/items/0/paint/color/r").unwrap().as_f64().unwrap() * 8.0;
        let fills: Vec<f64> = shapes.iter().map(fill).collect();
        (fills, traced.len(), ["SC-I1210", "SC-I1212"].map(|code| text(&out.stderr).contains(code)))
    };
    let drawn = [0.0, 1.0, 0.0, 2.0, 3.0, 2.0, 4.0, 5.0, 4.0, 6.0, 7.0];
    // One thread too many: the smallest square that sews in a second turn takes the thread it lies on. The photo is traced
    // once.
    let (fills, traced, said) = plan("stacks", &[]);
    let changed: Vec<(usize, f64)> =
        fills.iter().zip(drawn).enumerate().filter(|(_, (now, was))| (*now - was).abs() > 0.1).map(|(at, (now, _))| (at, now.round())).collect();
    assert_eq!((changed, traced, said), (vec![(2, 1.0)], 1, [false, true]));
    // The document it writes sews the same.
    let again = Command::new(env!("CARGO_BIN_EXE_stitch"))
        .args(["plan", "fur.vectorcraft", "--auto", "--style", "photo", "-o", "again/fur.pes"])
        .current_dir({
            std::fs::create_dir_all(dir.join("again")).unwrap();
            dir.path()
        })
        .output()
        .unwrap();
    assert_eq!(again.status.code(), Some(0), "{}", text(&again.stderr));
    assert!(std::fs::read(dir.join("fur.pes")).unwrap() == std::fs::read(dir.join("again/fur.pes")).unwrap());
    // With --colours no area changes.
    let (fills, traced, said) = plan("stacks", &["--colours", "8"]);
    assert!(fills.iter().zip(drawn).all(|(now, was)| (now - was).abs() < 0.1), "{fills:?}");
    assert_eq!((traced, said), (1, [false, false]));
    // Laid again it is looked at again, and the area takes the thread of what it lies on there.
    let (fills, traced, said) = plan("12 stacks", &[]);
    assert_eq!((fills.len(), fills[2].round(), traced, said), (drawn.len(), 1.0, 2, [true, true]));
    // 12 threads can't sew in 10 turns, and those of 10 needn't change.
    let (fills, traced, said) = plan("12 10", &[]);
    assert_eq!((fills.len(), traced, said), (10, 2, [true, false]));
    let (fills, traced, said) = plan("10", &[]);
    assert_eq!((fills.len(), traced, said), (10, 1, [false, false]));
}

fn req_cli_034_a_photo_over_9_thread_changes_is_laid_again_4_times_at_the_most() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-photo-again");
    std::fs::write(dir.join("fur.png"), fur()).unwrap();
    std::fs::write(dir.join("square.png"), drawing()).unwrap();
    let again =
        |now: &str| Some(format!("info SC-I1210: The photo took 11 thread changes, more than 9, so it was laid again more simply. It {now}."));
    // How many colours the plans have, one after another, and what is asked; then how many are traced, how many colours
    // the one written has, and what is said. A plan in 13 is too wide for the hoop.
    for (picture, colours, options, calls, written, said) in [
        ("fur.png", "10", &[][..], 1, 10, None),
        ("fur.png", "12 10", &[], 2, 10, again("now takes 9")),
        ("fur.png", "12 11 9 9", &[], 3, 9, again("now takes 8")),
        ("fur.png", "12 11 12 9", &[], 4, 9, again("now takes 8")),
        ("fur.png", "12 11 12 11 10 9", &[], 5, 10, again("now takes 9")),
        ("fur.png", "12 11 12 11 12 9", &[], 5, 11, again("still takes 10")),
        ("fur.png", "12 13 10", &[], 3, 10, again("now takes 9")),
        ("fur.png", "12 13 13 13 13 9", &[], 5, 12, again("still takes 11")),
        ("fur.png", "12 10", &["--colours", "8"], 1, 12, None),
        ("square.png", "12 10", &[], 1, 12, None),
    ] {
        let mut args = vec!["plan", picture, "-o", "out.pes", "--traced", "out.vectorcraft", "--size", "30"];
        args.extend(options);
        let (out, traced) = stitch_calls(dir.path(), &args, None, &[(COLOURFUL, Path::new(colours))]);
        assert_eq!((out.status.code(), traced.len()), (Some(0), calls), "{colours} {options:?}: {}", text(&out.stderr));
        assert_eq!(text(&out.stderr).lines().find(|line| line.contains("SC-I1210")).map(ToString::to_string), said, "{colours}");
        let shapes = std::fs::read_to_string(dir.join("out.vectorcraft")).unwrap().matches("\"anchors\"").count();
        assert_eq!(shapes, written, "{colours}");
        // Each is laid in another way.
        let laid: Vec<_> = traced.iter().map(|call| given(call).1).collect();
        assert!(laid.iter().enumerate().all(|(at, one)| !laid[..at].contains(one)), "{colours}");
    }
}
