//! The cases of `--style patch` end to end (`REQ-CLI-059`, `REQ-CLI-060`), on a photo of a patch drawn here. They are kept apart from
//! the other cases of pictures, which are many.

use std::path::Path;

use stitchcraft_testkit::temp::TempDir;

use super::{COLOURFUL, drawing, given, png, said_with, stitch, stitch_calls, text};

/// The cases, each with its name, as [`TESTS`](super::TESTS) lists them.
pub const TESTS: &[(&str, fn())] = &[
    ("diag_sc_i1218_a_patch_says_which_threads_it_was_read_as_sewn_in", diag_sc_i1218_a_patch_says_which_threads_it_was_read_as_sewn_in),
    ("diag_sc_i1219_a_patch_says_that_the_table_round_it_isn_t_sewn", diag_sc_i1219_a_patch_says_that_the_table_round_it_isn_t_sewn),
    (
        "req_cli_059_in_the_patch_style_a_photo_is_traced_in_the_patch_s_threads_and_a_drawing_as_it_is",
        req_cli_059_in_the_patch_style_a_photo_is_traced_in_the_patch_s_threads_and_a_drawing_as_it_is,
    ),
    (
        "req_cli_059_a_patch_over_9_thread_changes_is_laid_again_and_not_with_colours_asked_for",
        req_cli_059_a_patch_over_9_thread_changes_is_laid_again_and_not_with_colours_asked_for,
    ),
];

/// A photo of a patch as a PNG file, 240 × 180 pixels: 120 × 90 of navy thread with a gold bar on it, lighter to the left, whose
/// stitches are lighter and darker by turns, on a cream table or on nothing.
fn patch(table: bool) -> Vec<u8> {
    png(&image::RgbaImage::from_fn(240, 180, |x, y| {
        let grain = (x * 7919 + y * 104_729 + x * y * 31) % 13;
        let ([r, g, b], light) = match (x, y) {
            (80..160, 75..100) => ([222, 170, 40], 112 - (x - 60) / 4 + 9 * ((x + 2 * y) % 4)),
            (60..180, 45..135) => ([30, 44, 110], 112 - (x - 60) / 4 + 9 * ((x + 2 * y) % 4)),
            _ if table => ([226 - x / 12, 222 - x / 12, 208 - x / 12], 100),
            _ => return image::Rgba([0; 4]),
        };
        image::Rgba(
            [r, g, b]
                .map(|part| u8::try_from((part * light / 118 + grain).min(255)).unwrap())
                .into_iter()
                .chain([255])
                .collect::<Vec<_>>()
                .try_into()
                .unwrap(),
        )
    }))
}

/// The arguments that plan `picture` 40 mm large in the patch style.
fn plan(picture: &str) -> [&str; 8] {
    ["plan", picture, "-o", "out.pes", "--size", "40", "--style", "patch"]
}

fn diag_sc_i1218_a_patch_says_which_threads_it_was_read_as_sewn_in() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-patch-said");
    std::fs::write(dir.join("patch.png"), patch(true)).unwrap();
    let (out, _) = stitch(dir.path(), &plan("patch.png"), None);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let first = "info SC-I1218: The picture was read as a patch sewn in 2 threads, and laid flat in them: dark blue #243274, light yellow #dfac2d.";
    let hint = "  hint: Choose the spool nearest each colour. If 2 threads were read as one, keep the one missing with --keep-colour X,Y. Ask for fewer \
                with --colours.";
    assert_eq!(said_with(&out.stderr, "SC-I1218"), [first, hint]);
}

fn diag_sc_i1219_a_patch_says_that_the_table_round_it_isn_t_sewn() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-patch-cut");
    for (table, name) in [(true, "table.png"), (false, "alone.png")] {
        std::fs::write(dir.join(name), patch(table)).unwrap();
        let (out, call) = stitch(dir.path(), &plan(name), None);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        // The patch, 120 × 90 pixels, fills what is traced, whatever lay round it.
        let flat = image::load_from_memory(&given(&call.unwrap()).1).unwrap().into_rgba8();
        assert!(flat.width() == 800 && flat.height().abs_diff(600) < 10, "{name}: {} × {}", flat.width(), flat.height());
        let first = "info SC-I1219: What lies round the patch was left out, and the patch fills the size asked for.";
        let hint = "  hint: If a part of the patch went with it, crop the picture to the patch, or give --style logo.";
        let said = if table { vec![first, hint] } else { Vec::new() };
        assert_eq!(said_with(&out.stderr, "SC-I1219"), said, "{name}");
    }
}

fn req_cli_059_in_the_patch_style_a_photo_is_traced_in_the_patch_s_threads_and_a_drawing_as_it_is() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-patch-style");
    std::fs::write(dir.join("patch.png"), patch(true)).unwrap();
    std::fs::write(dir.join("square.png"), drawing()).unwrap();
    for (command, output) in [("plan", "out.pes"), ("expand", "out.svg")] {
        // How many colours VectorCraft traces the picture in, and which of the 3 kinds it is said to be.
        let traced = |picture: &str, options: &[&str]| {
            let args = [&[command, picture, "-o", output, "--size", "40"][..], options].concat();
            let (out, call) = stitch(dir.path(), &args, None);
            assert_eq!(out.status.code(), Some(0), "{args:?}: {}", text(&out.stderr));
            (given(&call.unwrap()).0.len(), ["SC-I1218", "SC-I1208", "SC-I1213"].map(|code| text(&out.stderr).contains(code)))
        };
        assert_eq!(traced("patch.png", &["--style", "patch"]), (2, [true, false, false]), "{command}");
        let photo = traced("patch.png", &["--style", "photo"]);
        assert!(photo.0 > 4 && photo.1 == [false, true, false], "{command}: {photo:?}");
        assert_eq!(traced("square.png", &["--style", "patch"]), (2, [false, false, true]), "{command}");
        // A thread kept is one of them.
        let kept = traced("patch.png", &["--style", "patch", "--keep-colour", "Black"]);
        assert_eq!(kept, (2, [true, false, false]), "{command}");
    }
}

fn req_cli_059_a_patch_over_9_thread_changes_is_laid_again_and_not_with_colours_asked_for() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-patch-again");
    std::fs::write(dir.join("patch.png"), patch(true)).unwrap();
    // How many colours the plans have, one after another; then how often it is traced, and what is said.
    let again = "info SC-I1210: The photo took 11 thread changes, more than 9, so it was laid again more simply. It now takes 7.";
    for (colours, options, calls, said) in [("10", &[][..], 1, None), ("12 8", &[], 2, Some(again)), ("12 8", &["--colours", "8"], 1, None)] {
        let args = [&plan("patch.png")[..], options].concat();
        let (out, traced) = stitch_calls(dir.path(), &args, None, &[(COLOURFUL, Path::new(colours))]);
        assert_eq!((out.status.code(), traced.len()), (Some(0), calls), "{colours} {options:?}: {}", text(&out.stderr));
        assert_eq!(text(&out.stderr).lines().find(|line| line.contains("SC-I1210")), said, "{colours} {options:?}");
    }
}
