//! `stitch plan picture.png` end to end, with this test program standing in for VectorCraft's command line
//! (`REQ-CLI-012`, `REQ-CLI-013`, `SC-E0816`), with `--subject` (`REQ-CLI-014`), of a photo
//! (`REQ-CLI-028`, `REQ-CLI-030`), and with kept colours (`REQ-AUTO-160`, `SC-W0822`).
//!
//! **Why a stand-in.** VectorCraft isn't installed where these tests run. The compatibility gate's `picture`
//! case runs the real one on every track, and here `stitch` is given this program as `--vectorcraft-cli`.
//! Run with [`STAND_IN`] in its environment, which `stitch` passes on, it does what `vectorcraft-cli run
//! --commands - --export FILE` does as far as `stitch` can tell. It reads the steps on standard input, keeps
//! the text it read with its arguments in the file the variable names, a line for each time it runs, since a
//! picture with kept colours is traced twice (`REQ-AUTO-160`), and saves to `FILE` a document
//! VectorCraft traced: the fixture `traced-badge.vectorcraft`, which VectorCraft 0.18.0 traced when the
//! `picture` case ran. A case that runs the command in this program, to give it the cut-out's models, can set no variable:
//! then the stand-in keeps what it is given in `kept.json` beside the machine file. With [`FAILS`] it fails as VectorCraft does, saying why, and with [`SAVES_NOTHING`] it
//! ends without saving.
//!
//! **Why a harness of its own.** A program that stands in for another must start as that one does, and the
//! standard test harness reads its arguments first. So `main` runs the tests itself, and prints for each the
//! line the standard harness prints (`test NAME ... ok`), which `cargo xtask conformance` reads. Like it, it
//! runs the tests whose names hold one of its arguments, and lists them with `--list`.
//!
//! **Models only.** The cases of [`MODELS`] cut a photo's subject out with the cut-out's models, which
//! only the models' job runs (`docs/src/design/conformance.md` › Cases with the models). As the standard
//! harness does for an ignored test, `main` says each is ignored, with the reason "models only: …", unless
//! `--ignored` asks for them alone or `--include-ignored` for every test.
// Test code may unwrap and print. It runs `stitch` on files in folders of its own, and reads its environment.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout, clippy::print_stderr, clippy::disallowed_methods)]

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Output};

use serde_json::{Value, json};
use stitchcraft_cli::trace::{COLOURS, Fitting, steps};
use stitchcraft_core::Mm;
use stitchcraft_plan::profiles::{BROTHER_PE800_4X4, REFERENCE};
use stitchcraft_testkit::temp::TempDir;

/// Set, the program is VectorCraft's stand-in, and keeps what it is given in the file the variable names.
const STAND_IN: &str = "STITCHCRAFT_TEST_VECTORCRAFT_KEEPS";
/// Set, the stand-in fails as VectorCraft does on a file it doesn't read as a picture.
const FAILS: &str = "STITCHCRAFT_TEST_VECTORCRAFT_FAILS";
/// Set, the stand-in ends well without saving a document.
const SAVES_NOTHING: &str = "STITCHCRAFT_TEST_VECTORCRAFT_SAVES_NOTHING";
/// Set, the stand-in saves a document in as many colours as each of its numbers says, one call after another, and the
/// [`TRACED`] one after the last. For `stacks` it saves [`stacks`], for `letters` [`letters`], and for `paper` [`paper`].
const COLOURFUL: &str = "STITCHCRAFT_TEST_VECTORCRAFT_COLOURFUL";
/// The document the stand-in saves: a badge VectorCraft traced.
const TRACED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/vectorcraft/traced-badge.vectorcraft");
/// A small word drawn, whose picture the design page shows.
const WORD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/fixtures/small-word.svg");
/// What the stand-in says when it fails: VectorCraft's own words, and a colour code a terminal would act on.
const SAID: &str = "vectorcraft-cli: step 1 (file.place): not an image VectorCraft reads (see document.formats)\x1b[0m";
/// A file named as a picture that is none, which the stand-in doesn't mind: it reads none.
const UNREAD: &[u8] = b"\x89PNG\r\n\x1a\n a badge";

/// A flat drawing as a PNG file: a red square on white.
fn drawing() -> Vec<u8> {
    let red = |x: u32, y: u32| (20..60).contains(&x) && (20..60).contains(&y);
    png(&image::RgbaImage::from_fn(80, 80, |x, y| image::Rgba(if red(x, y) { [237, 23, 31, 255] } else { [255; 4] })))
}

/// A photo as a PNG file, drawn: a sky from blue to cream over green hills, in grain, with a red spot.
fn photo() -> Vec<u8> {
    png(&image::RgbaImage::from_fn(240, 160, |x, y| {
        let grain = (x * 7919 + y * 104_729 + x * y * 31) % 17;
        let [r, g, b] = match (x, y) {
            (150..162, 120..132) => [190, 24, 28],
            (_, 0..90) => [90 + y * 5 / 4, 110 + y, 145 + y / 3],
            _ => [66 + x / 6, 80 + x / 7, 54 + x / 8],
        };
        image::Rgba([r + grain, g + grain, b + grain, 255].map(|level| u8::try_from(level).unwrap()))
    }))
}

/// A photo of fur, whose stripes are laid in many small patches, as a PNG file.
fn fur() -> Vec<u8> {
    png(&image::RgbaImage::from_fn(240, 160, |x, y| {
        let grain = (x * 7919 + y * 104_729 + x * y * 31) % 9;
        // A stripe every 26 pixels, that bends every 50 and breaks every 38.
        let wave = |at: u32, every: u32| (at % every).abs_diff(every / 2) * 100 / (every / 2);
        let light = wave(x + wave(y, 50) / 6, 26) * 7 / 10 + wave(y + x / 3, 38) / 3 + grain;
        image::Rgba([light + 88, light + 70, light + 52, 255].map(|level| u8::try_from(level).unwrap()))
    }))
}

/// `image` as a PNG file.
fn png(image: &image::RgbaImage) -> Vec<u8> {
    let mut png = Vec::new();
    image.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
    png
}

/// The tests, by name.
const TESTS: &[(&str, fn())] = &[
    (
        "req_cli_045_a_picture_in_more_pieces_than_any_drawing_is_laid_as_a_photo_unless_a_style_says_it_is_a_logo",
        req_cli_045_a_picture_in_more_pieces_than_any_drawing_is_laid_as_a_photo_unless_a_style_says_it_is_a_logo,
    ),
    (
        "req_cli_037_in_the_photo_style_a_picture_is_laid_as_a_photo_whatever_its_pixels_say",
        req_cli_037_in_the_photo_style_a_picture_is_laid_as_a_photo_whatever_its_pixels_say,
    ),
    #[cfg(feature = "cutout")]
    ("diag_sc_i1214_a_photo_whose_subject_was_favoured_says_so", diag_sc_i1214_a_photo_whose_subject_was_favoured_says_so),
    #[cfg(feature = "cutout")]
    ("diag_sc_i1215_a_photo_without_a_subject_says_why_and_sews", diag_sc_i1215_a_photo_without_a_subject_says_why_and_sews),
    #[cfg(feature = "cutout")]
    (
        "req_cli_044_the_subject_is_looked_for_once_and_not_in_the_logo_style_or_in_threads_a_person_names",
        req_cli_044_the_subject_is_looked_for_once_and_not_in_the_logo_style_or_in_threads_a_person_names,
    ),
    #[cfg(feature = "cutout")]
    (
        "req_cli_046_a_photo_without_a_style_sews_byte_for_byte_as_in_the_photo_style",
        req_cli_046_a_photo_without_a_style_sews_byte_for_byte_as_in_the_photo_style,
    ),
    ("diag_sc_i1216_a_picture_taken_for_a_photo_says_so_and_how_to_choose", diag_sc_i1216_a_picture_taken_for_a_photo_says_so_and_how_to_choose),
    ("diag_sc_i1217_a_photo_on_white_paper_says_that_the_paper_is_not_sewn", diag_sc_i1217_a_photo_on_white_paper_says_that_the_paper_is_not_sewn),
    (
        "req_cli_048_a_picture_as_rough_as_fur_is_laid_as_a_photo_unless_a_style_says_it_is_a_logo",
        req_cli_048_a_picture_as_rough_as_fur_is_laid_as_a_photo_unless_a_style_says_it_is_a_logo,
    ),
    (
        "req_cli_036_a_photo_over_9_thread_changes_keeps_its_colours_and_a_small_area_takes_a_neighbour_s_thread",
        req_cli_036_a_photo_over_9_thread_changes_keeps_its_colours_and_a_small_area_takes_a_neighbour_s_thread,
    ),
    (
        "diag_sc_i1212_a_photo_whose_areas_took_a_neighbour_s_thread_says_how_many",
        diag_sc_i1212_a_photo_whose_areas_took_a_neighbour_s_thread_says_how_many,
    ),
    ("diag_sc_i1210_a_photo_laid_again_says_its_thread_changes_then_and_now", diag_sc_i1210_a_photo_laid_again_says_its_thread_changes_then_and_now),
    (
        "req_cli_034_a_photo_over_9_thread_changes_is_laid_again_twice_at_the_most",
        req_cli_034_a_photo_over_9_thread_changes_is_laid_again_twice_at_the_most,
    ),
    ("diag_sc_i1208_a_photo_says_each_colour_picked_for_it", diag_sc_i1208_a_photo_says_each_colour_picked_for_it),
    (
        "req_cli_028_a_photo_is_placed_flat_in_colours_of_its_own_and_traced_in_exactly_those",
        req_cli_028_a_photo_is_placed_flat_in_colours_of_its_own_and_traced_in_exactly_those,
    ),
    (
        "diag_sc_i1211_a_photo_larger_than_the_hoops_here_is_laid_coarser_and_said_to_be",
        diag_sc_i1211_a_photo_larger_than_the_hoops_here_is_laid_coarser_and_said_to_be,
    ),
    ("req_cli_035_a_photo_is_planned_with_no_size_given_and_at_every_size", req_cli_035_a_photo_is_planned_with_no_size_given_and_at_every_size),
    (
        "req_cli_030_a_photo_with_named_threads_is_traced_once_in_threads_of_the_machine",
        req_cli_030_a_photo_with_named_threads_is_traced_once_in_threads_of_the_machine,
    ),
    (
        "diag_sc_w1209_a_picture_that_can_t_be_read_for_its_colours_is_traced_as_it_is_and_said",
        diag_sc_w1209_a_picture_that_can_t_be_read_for_its_colours_is_traced_as_it_is_and_said,
    ),
    ("req_cli_025_stitch_expand_traces_a_picture_first", req_cli_025_stitch_expand_traces_a_picture_first),
    (
        "req_cli_012_stitch_plan_traces_a_picture_with_vectorcraft_s_command_line_and_sews_it_digitized_automatically",
        req_cli_012_stitch_plan_traces_a_picture_with_vectorcraft_s_command_line_and_sews_it_digitized_automatically,
    ),
    (
        "req_cli_012_the_picture_is_traced_for_the_machine_at_the_size_and_in_the_colours_asked",
        req_cli_012_the_picture_is_traced_for_the_machine_at_the_size_and_in_the_colours_asked,
    ),
    (
        "req_cli_024_fewer_points_asks_image_trace_for_its_fewest_points_in_every_style_and_only_then",
        req_cli_024_fewer_points_asks_image_trace_for_its_fewest_points_in_every_style_and_only_then,
    ),
    (
        "diag_sc_e0816_what_vectorcraft_s_command_line_said_when_it_failed_ends_the_message",
        diag_sc_e0816_what_vectorcraft_s_command_line_said_when_it_failed_ends_the_message,
    ),
    (
        "req_cli_038_a_flat_drawing_is_placed_as_it_is_and_traced_in_exactly_its_own_colours",
        req_cli_038_a_flat_drawing_is_placed_as_it_is_and_traced_in_exactly_its_own_colours,
    ),
    (
        "req_cli_040_a_drawing_s_colours_are_as_many_as_asked_and_the_named_ones_stay_or_go",
        req_cli_040_a_drawing_s_colours_are_as_many_as_asked_and_the_named_ones_stay_or_go,
    ),
    (
        "diag_sc_i1213_a_drawing_says_each_of_its_colours_and_the_thread_nearest_it",
        diag_sc_i1213_a_drawing_says_each_of_its_colours_and_the_thread_nearest_it,
    ),
    (
        "req_cli_041_the_small_letters_of_a_drawing_sew_unless_a_setting_merges_thin_lines",
        req_cli_041_the_small_letters_of_a_drawing_sew_unless_a_setting_merges_thin_lines,
    ),
    ("req_auto_274_a_picture_sews_its_spots_first_and_its_document_as_told", req_auto_274_a_picture_sews_its_spots_first_and_its_document_as_told),
    ("req_cli_042_a_drawing_is_traced_with_its_rims_painted_over", req_cli_042_a_drawing_is_traced_with_its_rims_painted_over),
    (
        "req_cli_049_no_paper_is_looked_for_round_a_picture_whose_edge_is_see_through",
        req_cli_049_no_paper_is_looked_for_round_a_picture_whose_edge_is_see_through,
    ),
    ("req_cli_013_a_document_vectorcraft_doesn_t_save_is_said", req_cli_013_a_document_vectorcraft_doesn_t_save_is_said),
    (
        "req_vc_033_the_traced_document_names_each_shape_and_changes_nothing_else",
        req_vc_033_the_traced_document_names_each_shape_and_changes_nothing_else,
    ),
    ("req_auto_160_a_kept_colour_traces_the_picture_twice", req_auto_160_a_kept_colour_traces_the_picture_twice),
    ("diag_sc_w0822_a_kept_thread_the_trace_leaves_out_is_named", diag_sc_w0822_a_kept_thread_the_trace_leaves_out_is_named),
    #[cfg(not(feature = "cutout"))]
    ("a_stitch_built_without_the_cut_out_says_so_and_writes_only_the_report", a_stitch_built_without_the_cut_out_says_so_and_writes_only_the_report),
];

/// The tests that need the cut-out's models, by name: models only.
const MODELS: &[(&str, fn())] = &[(
    "req_cli_014_stitch_plan_subject_gives_vectorcraft_the_photos_cut_out_and_writes_it_with_the_rest",
    req_cli_014_stitch_plan_subject_gives_vectorcraft_the_photos_cut_out_and_writes_it_with_the_rest,
)];
/// Why the standard harness's way leaves [`MODELS`] out.
const MODELS_ONLY: &str = "models only: the models job runs tests/picture.rs";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.starts_with(&["run".to_string(), "--commands".to_string()]) {
        return stand_in(&args);
    }
    if args.iter().any(|arg| arg == "--list") {
        for (name, _) in TESTS.iter().chain(MODELS) {
            println!("{name}: test");
        }
        return ExitCode::SUCCESS;
    }
    let given = |flag: &str| args.iter().any(|arg| arg == flag);
    let (only_ignored, with_ignored) = (given("--ignored"), given("--include-ignored"));
    let mut run: Vec<&(&str, fn())> = if only_ignored { Vec::new() } else { TESTS.iter().filter(|(name, _)| chosen(name, &args)).collect() };
    let models: Vec<&(&str, fn())> = MODELS.iter().filter(|(name, _)| chosen(name, &args)).collect();
    let ignored = if only_ignored || with_ignored {
        run.extend(&models);
        0
    } else {
        models.len()
    };
    println!("\nrunning {} tests", run.len() + ignored);
    if !(only_ignored || with_ignored) {
        for (name, _) in &models {
            println!("test {name} ... ignored, {MODELS_ONLY}");
        }
    }
    let failed: Vec<&str> = run
        .iter()
        .filter_map(|(name, test)| {
            // On a thread named after the test, as the standard harness runs it, so that what the test reaches
            // counts for it (`stitchcraft_testkit::reach`).
            let passed = std::thread::Builder::new().name((*name).to_string()).spawn(*test).is_ok_and(|running| running.join().is_ok());
            println!("test {name} ... {}", if passed { "ok" } else { "FAILED" });
            (!passed).then_some(*name)
        })
        .collect();
    let verdict = if failed.is_empty() { "ok" } else { "FAILED" };
    println!("\ntest result: {verdict}. {} passed; {} failed; {ignored} ignored\n", run.len() - failed.len(), failed.len());
    if failed.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Whether the standard harness would choose the test `name` given `args`: those whose names hold one of its
/// filters, or exactly match one with `--exact`, and not one `--skip` names. The values of the options that
/// take one are not filters.
fn chosen(name: &str, args: &[String]) -> bool {
    let mut filters = Vec::new();
    let mut skips = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--skip" => skips.extend(words.next()),
            "--test-threads" | "--format" | "--logfile" | "--color" | "--shuffle-seed" | "-Z" => {
                words.next();
            }
            option if option.starts_with('-') => {}
            filter => filters.push(filter),
        }
    }
    let exact = args.iter().any(|arg| arg == "--exact");
    let matches = |filter: &str| if exact { name == filter } else { name.contains(filter) };
    (filters.is_empty() || filters.iter().any(|filter| matches(filter))) && !skips.iter().any(|skip| matches(skip))
}

/// What VectorCraft's command line does as far as `stitch` can tell, given `args`, keeping what it was given.
fn stand_in(args: &[String]) -> ExitCode {
    let saved = Path::new(args.iter().skip_while(|arg| *arg != "--export").nth(1).unwrap());
    // `stitch` has it save into a folder of its own beside the machine file.
    let beside = || saved.parent().and_then(Path::parent).unwrap().join("kept.json");
    let keeps = &std::env::var_os(STAND_IN).map_or_else(beside, PathBuf::from);
    let mut steps = String::new();
    std::io::stdin().read_to_string(&mut steps).unwrap();
    let no_prefs = std::env::var("VECTORCRAFT_NO_PREFS").ok();
    // The text it read, as VectorCraft reads it: a number parsed and written again may differ in its last digit.
    let kept = json!({"args": args, "no_prefs": no_prefs, "steps": steps});
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(keeps).unwrap();
    std::io::Write::write_all(&mut file, format!("{kept}\n").as_bytes()).unwrap();
    if std::env::var_os(FAILS).is_some() {
        eprintln!("{SAID}");
        return ExitCode::from(1);
    }
    if std::env::var_os(SAVES_NOTHING).is_none() {
        let calls = std::fs::read_to_string(keeps).unwrap().lines().count();
        let counts = std::env::var(COLOURFUL).unwrap_or_default();
        let document = match counts.split(' ').nth(calls - 1) {
            Some("stacks") => stacks(),
            Some("letters") => letters(),
            Some("paper") => paper(),
            Some("spots") => spots(),
            Some(count) if !count.is_empty() => colourful(count.parse().unwrap()),
            _ => std::fs::read(TRACED).unwrap(),
        };
        std::fs::write(saved, document).unwrap();
    }
    ExitCode::SUCCESS
}

/// The [`TRACED`] document with `count` squares in its place, side by side and each in a colour of its own.
fn colourful(count: usize) -> Vec<u8> {
    squares((0..count).map(|at| ([30.0 * at as f64, 0.0], 28.0, at as f64 / count as f64)))
}

/// The [`TRACED`] document with 3 stacks of squares and 2 squares beside them in its place, in 8 colours, all inside a photo
/// 3 wide and 2 high that sews 30 mm large. A stack has a square of one colour, a smaller one of another on it, and on that
/// one of the first again, 2, 2.4 and 2.8 mm large, so that 3 threads are threaded twice.
fn stacks() -> Vec<u8> {
    const MM: f64 = 72.0 / 25.4;
    let stack = |at: usize| {
        let (left, colour, small) = (1.0 + 10.0 * at as f64, 2.0 * at as f64, 2.0 + 0.4 * at as f64);
        [([left, 6.0], 8.0, colour), ([left + 1.5, 7.5], 5.0, colour + 1.0), ([left + 2.5, 8.5], small, colour)]
    };
    let beside = [([1.0, 16.0], 4.0, 6.0), ([11.0, 16.0], 4.0, 7.0)];
    squares((0..3).flat_map(stack).chain(beside).map(|([left, top], side, colour)| ([left * MM, top * MM], side * MM, colour / 8.0)))
}

/// The [`TRACED`] document with `squares` in its place, each its corner, its side, in points, and how red it is.
fn squares(squares: impl Iterator<Item = ([f64; 2], f64, f64)>) -> Vec<u8> {
    shapes(squares.map(|([left, top], side, red)| {
        let (right, bottom) = (left + side, top + side);
        (vec![vec![[left, top], [right, top], [right, bottom], [left, bottom]]], red)
    }))
}

/// The [`TRACED`] document with the word of [`WORD`] on its ground in its place: 9 letters 4 mm high, each a line of uneven
/// width under 1 mm wide, as the small letters of a logo are traced.
fn letters() -> Vec<u8> {
    const MM: f64 = 72.0 / 25.4;
    let word = std::fs::read_to_string(WORD).unwrap();
    let ground = vec![vec![[0.0, 0.0], [41.0, 0.0], [41.0, 12.0], [0.0, 12.0]]];
    // Each letter's path is polygons, `M x,y L x,y ... Z`.
    let polygon = |path: &str| -> Vec<[f64; 2]> {
        let point = |point: &str| point.split_once(',').map(|(x, y)| [x, y].map(|at| at.parse().unwrap())).unwrap();
        path.trim().trim_start_matches('M').split(" L").map(|at| point(at.trim())).collect()
    };
    let paths = word.split(r##"fill="#f2e6c8" fill-rule="evenodd" d=""##).skip(1).map(|rest| rest.split('"').next().unwrap());
    let letters = paths.map(|path| path.split('Z').filter(|part| !part.trim().is_empty()).map(polygon).collect());
    let points = |rings: Vec<Vec<[f64; 2]>>| rings.into_iter().map(|ring| ring.into_iter().map(|at| at.map(|at| at * MM)).collect()).collect();
    shapes(std::iter::once((ground, 0.0)).chain(letters.map(|letter| (letter, 1.0))).map(|(rings, red)| (points(rings), red)))
}

/// The [`TRACED`] document with 8 spots 5 mm square on a ground 60 mm square in its place.
fn spots() -> Vec<u8> {
    const MM: f64 = 72.0 / 25.4;
    let spot = |k: u32| ([(4.0 + 15.0 * f64::from(k % 4)) * MM, (10.0 + 30.0 * f64::from(k / 4)) * MM], 5.0 * MM, 1.0);
    squares(std::iter::once(([0.0, 0.0], 60.0 * MM, 0.0)).chain((0..8).map(spot)))
}

/// The [`TRACED`] document with a blue patch in its place, 30 by 20 mm, and white paper round it, drawn after the patch.
fn paper() -> Vec<u8> {
    const MM: f64 = 72.0 / 25.4;
    let of = |x0: f64, y0: f64, x1: f64, y1: f64| [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|at| at.map(|at| at * MM)).to_vec();
    let mut hole = of(5.0, 5.0, 35.0, 25.0);
    hole.reverse();
    let mut document: Value =
        serde_json::from_slice(&shapes([(vec![of(5.0, 5.0, 35.0, 25.0)], 0.0), (vec![of(0.0, 0.0, 40.0, 30.0), hole], 1.0)].into_iter())).unwrap();
    let white = json!({"model": "rgb", "r": 1.0, "g": 1.0, "b": 1.0});
    document["document"]["layers"][0]["kind"]["children"][1]["appearance"]["items"][0]["paint"]["color"] = white;
    serde_json::to_vec(&document).unwrap()
}

/// The [`TRACED`] document with `shapes` in its place, each the corners of its outline and its holes, in points, and how red
/// it is.
fn shapes(shapes: impl Iterator<Item = (Vec<Vec<[f64; 2]>>, f64)>) -> Vec<u8> {
    let mut document: Value = serde_json::from_slice(&std::fs::read(TRACED).unwrap()).unwrap();
    let shapes = shapes.enumerate().map(|(at, (rings, red))| {
        let ring = |corners: Vec<[f64; 2]>| {
            let anchors: Vec<Value> = corners.into_iter().map(|point| json!({"p": point})).collect();
            json!({"anchors": anchors, "closed": true})
        };
        let subpaths: Vec<Value> = rings.into_iter().map(ring).collect();
        let fill = json!({"kind": "fill", "paint": {"type": "solid", "color": {"model": "rgb", "r": red, "g": 0.4, "b": 1.0 - red}}});
        json!({
            "id": 100 + at,
            "appearance": {"items": [fill]},
            "kind": {"type": "path", "path": {"subpaths": subpaths}},
        })
    });
    document["document"]["layers"][0]["kind"]["children"] = shapes.collect();
    serde_json::to_vec(&document).unwrap()
}

/// `stitch` run in `dir` with `args`, this program standing in for VectorCraft's command line with
/// `behaviour` set, and what it was given.
fn stitch(dir: &Path, args: &[&str], behaviour: Option<&str>) -> (Output, Option<Value>) {
    stitch_with(dir, args, behaviour, &[])
}

/// [`stitch`], with the variables `vars` set as well.
fn stitch_with(dir: &Path, args: &[&str], behaviour: Option<&str>, vars: &[(&str, &Path)]) -> (Output, Option<Value>) {
    let (out, mut calls) = stitch_calls(dir, args, behaviour, vars);
    (out, calls.pop())
}

/// [`stitch_with`], with what the stand-in was given each time it ran, in order.
fn stitch_calls(dir: &Path, args: &[&str], behaviour: Option<&str>, vars: &[(&str, &Path)]) -> (Output, Vec<Value>) {
    let keeps = dir.join("kept.json");
    let _ = std::fs::remove_file(&keeps);
    let mut command = stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch")));
    command.args(args).arg("--vectorcraft-cli").arg(std::env::current_exe().unwrap()).current_dir(dir);
    command.env(STAND_IN, &keeps).env_remove(FAILS).env_remove(SAVES_NOTHING).envs(vars.iter().copied());
    if let Some(behaviour) = behaviour {
        command.env(behaviour, "1");
    }
    let out = command.output().unwrap();
    let kept = std::fs::read_to_string(&keeps).unwrap_or_default();
    (out, kept.lines().map(|line| serde_json::from_str(line).unwrap()).collect())
}

/// A new folder for one test, with the [`drawing`] in it as `name`.
fn folder(test: &str, name: &str) -> TempDir {
    let dir = TempDir::new(&format!("picture-{test}"));
    std::fs::write(dir.join(name), drawing()).unwrap();
    dir
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// What `stderr` says but for what `stitch` says first of the [`drawing`], with its hint: its colours (`SC-I1213`), or that
/// it can't read them, built without its `cutout` feature (`SC-W1209`).
fn but_not_first(stderr: &[u8]) -> String {
    let said = text(stderr);
    let first = if cfg!(feature = "cutout") { "info SC-I1213: " } else { "warning SC-W1209: " };
    assert!(said.starts_with(first), "{said}");
    said.split_inclusive('\n').skip(2).collect()
}

/// The steps the [`drawing`], named `name`, is traced with in its own 2 colours, white and red (`REQ-CLI-038`), as text;
/// or in at most `colours` of the machine's threads, by a `stitch` that can't read its colours.
fn own_steps(name: &str, profile: &stitchcraft_plan::MachineProfile, size: Option<Mm>, colours: u32, fitting: Fitting) -> String {
    let mut steps = steps(name, &drawing(), profile, size, colours, fitting);
    if cfg!(feature = "cutout") {
        steps[0]["params"]["data"] = json!(OWN);
        steps[2]["params"]["params"]["colors"] = json!(2);
    }
    steps.to_string()
}

/// The swatch library of the [`drawing`]'s own colours.
const OWN: &str =
    "GIMP Palette\nName: Picked colours\nColumns: 8\n# Picked from a picture by StitchCraft's stitch plan.\n255 255 255\twhite\n237  23  31\tred\n";

/// The names of the files and folders in `dir`, but `kept.json`, in order.
fn left(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    names.retain(|name| name != "kept.json");
    names.sort();
    names
}

fn req_cli_012_stitch_plan_traces_a_picture_with_vectorcraft_s_command_line_and_sews_it_digitized_automatically() {
    let dir = folder("traced", "badge.png");
    let args = ["plan", "badge.png", "-o", "badge.pes", "--traced", "traced.vectorcraft", "--report", "badge.json"];
    let (out, kept) = stitch(dir.path(), &args, None);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    // VectorCraft runs the steps from standard input, without the user's preferences, and saves the document
    // into a folder of the command's own beside the machine file, which is gone.
    let kept = kept.unwrap();
    assert_eq!(kept["steps"], own_steps("badge.png", REFERENCE, None, COLOURS, Fitting::Defaults));
    assert_eq!(kept["no_prefs"], "1");
    let given: Vec<&str> = kept["args"].as_array().unwrap().iter().map(|arg| arg.as_str().unwrap()).collect();
    assert_eq!(given[..4], ["run", "--commands", "-", "--export"]);
    let saved = PathBuf::from(given[4]);
    let scratch = saved.parent().unwrap().file_name().unwrap().to_str().unwrap().to_string();
    assert!(scratch.starts_with("badge.pes.") && scratch.ends_with(".partial") && saved.ends_with("traced.vectorcraft"), "{}", saved.display());
    assert_eq!(left(dir.path()), ["badge.json", "badge.pes", "badge.png", "traced.vectorcraft"]);
    // The document VectorCraft saved is written, with its shapes' names (`REQ-VC-033`, which checks that
    // nothing else changes), and sews digitized automatically, as `stitch plan --auto` sews it under the
    // picture's name.
    let traced = std::fs::read(TRACED).unwrap();
    let written = std::fs::read(dir.join("traced.vectorcraft")).unwrap();
    assert!(written.len() > traced.len() && String::from_utf8_lossy(&written).contains(r#""name": "Fill 1, Red","#));
    let again = TempDir::new("picture-traced-again");
    std::fs::write(again.join("badge.vectorcraft"), &traced).unwrap();
    let planned = stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch")))
        .args(["plan", "badge.vectorcraft", "--auto", "-o", "badge.pes"])
        .current_dir(again.path())
        .output()
        .unwrap();
    assert_eq!(planned.status.code(), Some(0), "{}", text(&planned.stderr));
    assert_eq!(std::fs::read(dir.join("badge.pes")).unwrap(), std::fs::read(again.join("badge.pes")).unwrap());
    assert_eq!(but_not_first(&out.stderr), text(&planned.stderr));
    assert!(text(&out.stderr).contains("warning SC-W0906 ("), "the white round the badge is left out: {}", text(&out.stderr));
    let stdout = text(&out.stdout);
    assert!(stdout.starts_with("badge.png\n") && stdout.ends_with("  report    badge.json\n  traced    traced.vectorcraft\n"), "{stdout}");
    let report: Value = serde_json::from_slice(&std::fs::read(dir.join("badge.json")).unwrap()).unwrap();
    assert_eq!((&report["design"], &report["profile"]), (&json!("badge.png"), &json!(REFERENCE.id)));
}

/// What a run of the stand-in traced in: the names of the swatch library's threads, and Image Trace's
/// colour count.
fn traced_in(call: &Value) -> (Vec<String>, u64) {
    let steps: Value = serde_json::from_str(call["steps"].as_str().unwrap()).unwrap();
    let library = steps[0]["params"]["data"].as_str().unwrap();
    let names = library.lines().skip(4).map(|line| line.split_once('\t').unwrap().1.to_string()).collect();
    (names, steps[2]["params"]["params"]["colors"].as_u64().unwrap())
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

/// What `call` gave VectorCraft: the library's lines after its header, the picture placed, and the trace's options.
fn given(call: &Value) -> (Vec<String>, Vec<u8>, Value) {
    let steps: Value = serde_json::from_str(call["steps"].as_str().unwrap()).unwrap();
    let library = steps[0]["params"]["data"].as_str().unwrap().lines().skip(4).map(str::to_string).collect();
    let placed = steps[1]["params"]["dataBase64"].as_str().unwrap();
    (library, base64_decoded(placed), steps[2]["params"]["params"].clone())
}

/// The bytes `text` is the base64 of.
fn base64_decoded(text: &str) -> Vec<u8> {
    const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let digits: Vec<u32> =
        text.bytes().filter_map(|byte| DIGITS.iter().position(|digit| *digit == byte)).map(|at| u32::try_from(at).unwrap()).collect();
    let bytes = |group: &[u32]| {
        let bits = group.iter().fold(0, |bits, digit| (bits << 6) | digit) << (6 * (4 - group.len()));
        bits.to_be_bytes()[1..group.len()].to_vec()
    };
    digits.chunks(4).flat_map(bytes).collect()
}

fn req_cli_028_a_photo_is_placed_flat_in_colours_of_its_own_and_traced_in_exactly_those() {
    let dir = TempDir::new("picture-photo");
    std::fs::write(dir.join("hills.jpg"), photo()).unwrap();
    for (options, most, width) in
        [(&["--size", "30"][..], 8, 240), (&["--size", "30", "--colours", "3"], 3, 240), (&["--profile", "brother-pe800-4x4"], 8, 792)]
    {
        let mut args = vec!["plan", "hills.jpg", "-o", "hills.pes", "--report", "hills.json"];
        args.extend(options);
        // 3 small squares come back, which the smallest hoop holds with the photo's ground sewn.
        let (out, calls) = stitch_calls(dir.path(), &args, None, &[(COLOURFUL, Path::new("3"))]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let [call] = &calls[..] else { panic!("traced once: {}", calls.len()) };
        let (library, placed, trace) = given(call);
        if cfg!(not(feature = "cutout")) {
            // Without the feature that reads pictures the photo is traced as it is, and that is said.
            assert_eq!(placed, photo());
            assert!(text(&out.stderr).starts_with("warning SC-W1209: The picture's colours could not be read"), "{}", text(&out.stderr));
            continue;
        }
        // The library is the flat picture's colours and no other, and Image Trace is asked for as many.
        let flat = image::load_from_memory(&placed).unwrap().into_rgba8();
        let mut colours: Vec<[u8; 3]> = flat.pixels().map(|pixel| [pixel[0], pixel[1], pixel[2]]).collect();
        colours.sort_unstable();
        colours.dedup();
        let mut listed: Vec<[u8; 3]> = library
            .iter()
            .map(|line| line.split('\t').next().unwrap().split_whitespace().map(|n| n.parse().unwrap()).collect::<Vec<u8>>().try_into().unwrap())
            .collect();
        listed.sort_unstable();
        assert_eq!((colours.len() <= most, &colours), (true, &listed), "{options:?}");
        let expected =
            json!({"mode": "color", "palette": "documentLibrary", "library": "loaded/threads.gpl", "colors": listed.len(), "method": "abutting"});
        assert_eq!(trace, expected);
        // At 8 pixels to the millimetre of the size it sews at: the one asked, or the hoop's 99 mm.
        assert!(flat.width().abs_diff(width) < 40 && flat.width() * 2 == flat.height() * 3, "{} × {}", flat.width(), flat.height());
        // What was picked is said first, each in plain words and as a colour.
        let said = text(&out.stderr);
        let start =
            format!("info SC-I1208: The picture is a photo, so it was laid flat in {} colours picked for it, and traced in them: ", listed.len());
        assert!(said.starts_with(&start), "{said}");
        for [r, g, b] in listed {
            assert!(said.contains(&format!(" #{r:02x}{g:02x}{b:02x}")), "{said}");
        }
        let report: Value = serde_json::from_slice(&std::fs::read(dir.join("hills.json")).unwrap()).unwrap();
        assert_eq!(report["diagnostics"][0]["code"], "SC-I1208");
    }
}

/// The second picture of a photo, which favours its subject (`REQ-CLI-043`, `REQ-CLI-044`): the command run in this program, with
/// what the cut-out's models gave for the running dog, saved as fixtures, in the models' place.
#[cfg(feature = "cutout")]
mod favoured {
    use std::cell::Cell;
    use std::rc::Rc;

    use clap::Parser as _;
    use stitchcraft_cli::cli::{Cli, Command};
    pub use stitchcraft_cli::commands::Status;
    use stitchcraft_cli::commands::{Outcome, expand, plan};
    use stitchcraft_cli::subject::Provided;
    use stitchcraft_core::Diagnostic;
    use stitchcraft_cutout::{Embedding, LowRes, Models, Prompt, Work};

    use super::*;

    /// The models' outputs saved for the running dog, and U²-Net-p's as it is or the same everywhere, which finds nothing.
    struct Saved {
        finds: bool,
    }

    /// The values of the 16-bit greyscale fixture `name`, each less `offset` and over `scale`.
    fn values(name: &str, scale: f32, offset: f32) -> Vec<f32> {
        let map = image::open(cutout_fixture(name)).unwrap().into_luma16();
        map.as_raw().iter().map(|value| (f32::from(*value) - offset) / scale).collect()
    }

    impl Models for Saved {
        fn salient(&mut self, _: &[f32]) -> Result<Vec<f32>, Diagnostic> {
            let map = values("dog-running-u2netp.png", 65_535.0, 0.0);
            Ok(if self.finds { map } else { vec![0.5; map.len()] })
        }

        fn embed(&mut self, _: &[f32]) -> Result<Embedding, Diagnostic> {
            Embedding::new(vec![0.0; stitchcraft_cutout::segment::EMBEDDING])
        }

        fn decode(&mut self, _: &Embedding, _: &Prompt, _: u32, _: u32) -> Result<LowRes, Diagnostic> {
            LowRes::new(values("dog-running-auto-logits.png", 256.0, 32_768.0), 0.9)
        }
    }

    /// `stitch` with `args` in `dir`, on the running dog's photo, `dog.jpg`, sewn 40 mm large; its models find the dog when
    /// `finds`. What it ends with, how often it asked for the models, and the pictures VectorCraft was given.
    pub fn stitched(dir: &TempDir, args: &[&str], finds: bool) -> (Outcome, usize, Vec<Vec<u8>>) {
        std::fs::copy(cutout_fixture("dog-running.jpg"), dir.join("dog.jpg")).unwrap();
        let _ = std::fs::remove_file(dir.join("kept.json"));
        let [command, options @ ..] = args else { panic!("no command") };
        let output = if *command == "expand" { "dog.svg" } else { "dog.pes" };
        let [photo, output] = ["dog.jpg", output].map(|name| dir.join(name).into_os_string().into_string().unwrap());
        let program = std::env::current_exe().unwrap().into_os_string().into_string().unwrap();
        let given = [*command, &photo, "-o", &output, "--size", "40", "--vectorcraft-cli", &program];
        let asked = Rc::new(Cell::new(0));
        let count = Rc::clone(&asked);
        let models = move |_: &mut Work| -> Result<Provided, Diagnostic> {
            count.set(count.get() + 1);
            Ok((Box::new(Saved { finds }), Vec::new()))
        };
        let out = match Cli::try_parse_from(["stitch"].into_iter().chain(given).chain(options.iter().copied())).unwrap().command {
            Command::Plan(args) => plan::run_with(&args, &models),
            Command::Expand(args) => expand::run_with(&args, &models),
            _ => panic!("neither a plan nor expanded"),
        };
        let kept = std::fs::read_to_string(dir.join("kept.json")).unwrap();
        (out, asked.get(), kept.lines().map(|line| super::given(&serde_json::from_str(line).unwrap()).1).collect())
    }
}

/// The photo style, as [`favoured::stitched`] takes it.
#[cfg(feature = "cutout")]
const PHOTO_STYLE: [&str; 3] = ["plan", "--style", "photo"];

#[cfg(feature = "cutout")]
fn diag_sc_i1214_a_photo_whose_subject_was_favoured_says_so() {
    let dir = TempDir::new("picture-favoured");
    let (out, _, _) = favoured::stitched(&dir, &PHOTO_STYLE, true);
    assert_eq!(out.status, favoured::Status::Done, "{}", out.stderr);
    let mut lines = out.stderr.lines().skip_while(|line| !line.contains("SC-I1214"));
    let first = "info SC-I1214: 2 pictures of the photo were laid, and the second sews: its subject got a larger share of the threads than \
                 its background, and the small spots of the subject, as eyes are, show better.";
    assert_eq!(lines.next(), Some(first), "{}", out.stderr);
    assert_eq!(lines.next(), Some("  hint: Compare the preview with the photo. To choose the threads yourself, name them with --keep-colour."));
    assert!(!out.stderr.contains("SC-I1215"), "{}", out.stderr);
}

#[cfg(feature = "cutout")]
fn diag_sc_i1215_a_photo_without_a_subject_says_why_and_sews() {
    let dir = TempDir::new("picture-unfavoured");
    let (out, _, _) = favoured::stitched(&dir, &PHOTO_STYLE, false);
    assert_eq!(out.status, favoured::Status::Done, "{}", out.stderr);
    let mut lines = out.stderr.lines().skip_while(|line| !line.contains("SC-I1215"));
    let first = "info SC-I1215: No subject was found to give a larger share of the threads, so every part of the photo counts alike: U²-Net-p \
                 found no subject in the picture, 1200 × 1786 px: no part of its map reaches a half.";
    assert_eq!(lines.next(), Some(first), "{}", out.stderr);
    assert_eq!(lines.next(), Some("  hint: Nothing to do for a photo of a place. If it has a subject, crop the photo closer to it."));
    assert!(!out.stderr.contains("SC-I1214"), "{}", out.stderr);
}

#[cfg(feature = "cutout")]
fn req_cli_044_the_subject_is_looked_for_once_and_not_in_the_logo_style_or_in_threads_a_person_names() {
    let dir = TempDir::new("picture-favoured-when");
    let laid = |args: &[&str], finds: bool| {
        let (out, asked, mut pictures) = favoured::stitched(&dir, args, finds);
        assert_eq!((out.status, pictures.len()), (favoured::Status::Done, 1), "{args:?}: {}", out.stderr);
        (pictures.remove(0), asked, ["SC-I1214", "SC-I1215"].map(|code| out.stderr.contains(code)))
    };
    let (once, asked, said) = laid(&PHOTO_STYLE, false);
    assert_eq!((asked, said), (1, [false, true]));
    let (second, asked, said) = laid(&PHOTO_STYLE, true);
    assert_eq!((asked, said), (1, [true, false]));
    assert!(second != once);
    // `stitch expand` lays it the same.
    let expanded = laid(&["expand", "--style", "photo"], true);
    assert!(expanded.0 == second && expanded.1 == 1 && expanded.2 == [true, false]);
    // So does the dog without a style. In the logo style it is the first picture, and nobody asks for a subject; nor in threads
    // a person names.
    let plain = laid(&["plan"], true);
    assert!(plain.0 == second && plain.1 == 1 && plain.2 == [true, false]);
    let logo = laid(&["plan", "--style", "logo"], true);
    assert!(logo.0 == once && logo.1 == 0 && logo.2 == [false; 2]);
    let (_, asked, said) = laid(&["plan", "--style", "photo", "--keep-colour", "Black"], true);
    assert_eq!((asked, said), (0, [false; 2]));
    // Cut out, the dog is all there is, and it was looked for to cut it out.
    let (_, asked, said) = laid(&["plan", "--style", "photo", "--subject"], true);
    assert_eq!((asked, said), (1, [false; 2]));
}

#[cfg(feature = "cutout")]
fn req_cli_046_a_photo_without_a_style_sews_byte_for_byte_as_in_the_photo_style() {
    let dir = TempDir::new("picture-unstyled");
    let sewn = |args: &[&str]| {
        let (out, _, pictures) = favoured::stitched(&dir, args, true);
        assert_eq!(out.status, favoured::Status::Done, "{args:?}: {}", out.stderr);
        let file = std::fs::read(dir.join(if args[0] == "expand" { "dog.svg" } else { "dog.pes" })).unwrap();
        (file, pictures, ["SC-I1208", "SC-I1216", "SC-I1217"].map(|code| out.stderr.contains(code)))
    };
    for command in ["plan", "expand"] {
        let plain = sewn(&[command]);
        let styled = sewn(&[command, "--style", "photo"]);
        assert!(plain.0 == styled.0 && plain.1 == styled.1, "{command}");
        assert_eq!((plain.2, styled.2), ([true, true, false], [true, false, false]));
        // In the logo style it is laid as a photo all the same, and sews otherwise.
        let logo = sewn(&[command, "--style", "logo"]);
        assert!(logo.0 != plain.0 && logo.2 == [true, false, false], "{command}");
    }
}

/// What `stderr` says with `code`, and its hint.
fn said_with(stderr: &[u8], code: &str) -> Vec<String> {
    let said = text(stderr);
    said.lines().skip_while(|line| !line.contains(code)).take(2).map(str::to_string).collect()
}

fn diag_sc_i1216_a_picture_taken_for_a_photo_says_so_and_how_to_choose() {
    let dir = TempDir::new("picture-taken");
    std::fs::write(dir.join("hills.png"), photo()).unwrap();
    let (out, _) = stitch(dir.path(), &["plan", "hills.png", "-o", "hills.pes", "--size", "30"], None);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let expected: &[&str] = if cfg!(feature = "cutout") {
        &[
            "info SC-I1216: No style was given, and the picture was taken for a photo, so it is planned in the photo style.",
            "  hint: If the picture is a logo, give --style logo.",
        ]
    } else {
        &[]
    };
    assert_eq!(said_with(&out.stderr, "SC-I1216"), expected);
}

/// A brown thing in grain on white paper, as a PNG file: 160 × 120 of 320 × 240 pixels. The paper is as flat as a drawing's.
fn on_paper() -> Vec<u8> {
    png(&image::RgbaImage::from_fn(320, 240, |x, y| {
        let grain = u8::try_from((x * 7919 + y * 104_729 + x * y * 31) % 121).unwrap();
        let thing = (80..240).contains(&x) && (60..180).contains(&y);
        image::Rgba(if thing { [90 + grain, 60 + grain, 30 + grain / 2, 255] } else { [244 + grain % 4, 244, 242, 255] })
    }))
}

fn req_auto_274_a_picture_sews_its_spots_first_and_its_document_as_told() {
    let dir = TempDir::new("picture-spots");
    std::fs::write(dir.join("spots.png"), drawing()).unwrap();
    let sewn = |out: std::process::Output| {
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        (std::fs::read(dir.join("spots.pes")).unwrap(), !said_with(&out.stderr, "SC-I0934").is_empty())
    };
    let picture = |options: &[&str]| {
        let args = [&["plan", "spots.png", "-o", "spots.pes", "--size", "60"], options].concat();
        sewn(stitch_calls(dir.path(), &args, None, &[(COLOURFUL, Path::new("spots spots"))]).0)
    };
    let (first, said) = picture(&["--traced", "spots.vectorcraft"]);
    assert!(said, "the picture is planned both ways");
    let (last, said) = picture(&["--set", "auto_details_first=false"]);
    assert!(!said && last != first);
    // The document goes by its setting alone, and sews the same with it.
    let document = |options: &[&str]| {
        let mut stitch = stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch")));
        sewn(stitch.args(["plan", "spots.vectorcraft", "--auto", "-o", "spots.pes"]).args(options).current_dir(dir.path()).output().unwrap())
    };
    assert_eq!(document(&[]), (last, false));
    assert_eq!(document(&["--set", "auto_details_first=true"]), (first, false));
}

fn diag_sc_i1217_a_photo_on_white_paper_says_that_the_paper_is_not_sewn() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-paper");
    std::fs::write(dir.join("thing.png"), on_paper()).unwrap();
    // How much of the picture VectorCraft is given is opaque, and what is said.
    let placed = |options: &[&str]| {
        let mut args = vec!["plan", "thing.png", "-o", "thing.pes", "--size", "30"];
        args.extend(options);
        let (out, call) = stitch(dir.path(), &args, None);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let flat = image::load_from_memory(&given(&call.unwrap()).1).unwrap().into_rgba8();
        let opaque = flat.pixels().filter(|pixel| pixel[3] == 255).count();
        (opaque as f64 / f64::from(flat.width() * flat.height()), said_with(&out.stderr, "SC-I1217"), text(&out.stderr).contains("SC-I1216"))
    };
    let (share, said, other) = placed(&[]);
    assert!((0.25..0.27).contains(&share) && !other, "{share}");
    assert_eq!(
        said,
        [
            "info SC-I1217: No style was given, and the picture was taken for a photo of a thing on plain white paper, so it is planned in the photo style \
             without the paper.",
            "  hint: To sew the paper too, give --style photo. If the picture is a logo, give --style logo.",
        ]
    );
    // A person who asks for a style gets the whole picture.
    for style in ["photo", "logo"] {
        assert_eq!(placed(&["--style", style]), (1.0, Vec::new(), false), "{style}");
    }
}

fn req_cli_048_a_picture_as_rough_as_fur_is_laid_as_a_photo_unless_a_style_says_it_is_a_logo() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-rough");
    // A flat ground of one colour round a square of fur, in too few pieces for a photo.
    let furry = |side: u32| {
        png(&image::RgbaImage::from_fn(300, 300, |x, y| {
            let (across, down) = (x.abs_diff(150) < side / 2, y.abs_diff(150) < side / 2);
            let hair = u8::try_from((x * 7919 + y * 104_729 + x * y * 31) % 121).unwrap();
            image::Rgba(if across && down { [90 + hair, 60 + hair, 30 + hair / 2, 255] } else { [30, 40, 60, 255] })
        }))
    };
    std::fs::write(dir.join("large.png"), furry(150)).unwrap();
    std::fs::write(dir.join("small.png"), furry(100)).unwrap();
    let why = "info SC-I1208: The picture has the flat colours of a drawing, but much of the rest is as rough as fur or leaves are in a photo, so it \
               was laid flat in ";
    for (command, output) in [("plan", "out.pes"), ("expand", "out.svg")] {
        for (picture, options, laid) in [("large.png", &[][..], true), ("small.png", &[], false), ("large.png", &["--style", "logo"], false)] {
            let mut args = vec![command, picture, "-o", output, "--size", "30"];
            args.extend(options);
            let (out, _) = stitch(dir.path(), &args, None);
            let said = text(&out.stderr);
            assert_eq!(out.status.code(), Some(0), "{args:?}: {said}");
            let told = [said.contains(why), said.contains("SC-I1216"), said.contains("SC-I1213")];
            assert_eq!(told, [laid, laid, !laid], "{args:?}: {said}");
        }
    }
}

/// A photo of a dark tree before a white sky, as a PNG file: half its pixels are the one white, and the tree is grain.
fn tree() -> Vec<u8> {
    png(&image::RgbaImage::from_fn(240, 160, |x, y| {
        let grain = u8::try_from((x * 7919 + y * 104_729 + x * y * 31) % 61).unwrap();
        let leaves = x.abs_diff(120).pow(2) + y.abs_diff(90).pow(2) < 70 * 70;
        image::Rgba(if leaves { [20 + grain, 28 + grain, 14 + grain / 2, 255] } else { [255; 4] })
    }))
}

fn req_cli_037_in_the_photo_style_a_picture_is_laid_as_a_photo_whatever_its_pixels_say() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-photo-style");
    std::fs::write(dir.join("tree.png"), tree()).unwrap();
    std::fs::write(dir.join("hills.png"), photo()).unwrap();
    let photo_style = &["--style", "photo"][..];
    let drawn = "The picture has the flat colours of a drawing, and the photo style was asked for, so it was laid flat in ";
    let unless = "If it is a logo, leave out --style photo.";
    // What is planned, in which style, whether it is laid flat, and whether its pixels are said to be a drawing's.
    for (command, output) in [("plan", "out.pes"), ("expand", "out.svg")] {
        for (picture, options, laid, told) in [
            ("tree.png", &[][..], false, false),
            ("tree.png", &["--style", "logo"], false, false),
            ("tree.png", photo_style, true, true),
            ("hills.png", photo_style, true, false),
        ] {
            let mut args = vec![command, picture, "-o", output, "--size", "30"];
            args.extend(options);
            let (out, call) = stitch(dir.path(), &args, None);
            let said = text(&out.stderr);
            assert_eq!(out.status.code(), Some(0), "{args:?}: {said}");
            let (_, placed, _) = given(&call.unwrap());
            assert_eq!(placed != std::fs::read(dir.join(picture)).unwrap(), laid, "{args:?}");
            assert_eq!([said.contains("SC-I1208"), said.contains(drawn), said.contains(unless)], [laid, told, told], "{args:?}: {said}");
        }
    }
}

/// Leaves before a white sky, as a PNG file: a dark trunk, and under it `rows` rows of 120 specks 2 pixels wide. Its flat
/// pixels are all of 2 colours, as a drawing's are.
fn leaves(rows: u32) -> Vec<u8> {
    png(&image::RgbaImage::from_fn(480, 480, |x, y| {
        let trunk = y < 120 && x.abs_diff(240) < 40;
        let speck = (120..120 + 4 * rows).contains(&y) && x % 4 > 1 && y % 4 > 1;
        image::Rgba(if trunk || speck { [28, 36, 20, 255] } else { [255; 4] })
    }))
}

fn req_cli_045_a_picture_in_more_pieces_than_any_drawing_is_laid_as_a_photo_unless_a_style_says_it_is_a_logo() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-pieces");
    // 8,882 pieces with the trunk and the sky, and 9,122.
    std::fs::write(dir.join("few.png"), leaves(74)).unwrap();
    std::fs::write(dir.join("many.png"), leaves(76)).unwrap();
    let why = "info SC-I1208: The picture has the flat colours of a drawing, but falls into more than 9000 pieces of them, as only a photo does, \
               so it was laid flat in ";
    let unless = "If it is a logo, give --style logo.";
    for (command, output) in [("plan", "out.pes"), ("expand", "out.svg")] {
        for (picture, options, laid) in [
            ("few.png", &[][..], false),
            ("many.png", &[], true),
            // What a picture is doesn't hang on the colours asked for.
            ("many.png", &["--colours", "2"], true),
            ("many.png", &["--style", "logo"], false),
        ] {
            let mut args = vec![command, picture, "-o", output, "--size", "30"];
            args.extend(options);
            let (out, call) = stitch(dir.path(), &args, None);
            let said = text(&out.stderr);
            assert_eq!(out.status.code(), Some(0), "{args:?}: {said}");
            let (_, placed, _) = given(&call.unwrap());
            assert_eq!(placed != std::fs::read(dir.join(picture)).unwrap(), laid, "{args:?}");
            let told = [said.contains(why), said.contains(unless), said.contains("SC-I1213")];
            assert_eq!(told, [laid, laid, !laid], "{args:?}: {said}");
        }
    }
    // The photo style asked for says so itself, and nothing of the pieces.
    let (out, _) = stitch(dir.path(), &["plan", "many.png", "-o", "out.pes", "--size", "30", "--style", "photo"], None);
    let said = text(&out.stderr);
    assert_eq!([said.contains("and the photo style was asked for"), said.contains("pieces of them")], [true, false], "{said}");
}

fn req_cli_035_a_photo_is_planned_with_no_size_given_and_at_every_size() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-photo-sizes");
    // Taller than wide, as the reference machine's hoop is, so that with no size it sews 119 × 179 mm.
    let tall = image::load_from_memory(&fur()).unwrap().rotate90().into_rgba8();
    std::fs::write(dir.join("fur.png"), png(&tall)).unwrap();
    for (options, longer) in [(&[][..], 179.0), (&["--size", "25"], 25.0), (&["--size", "60"], 60.0)] {
        let mut args = vec!["plan", "fur.png", "-o", "fur.pes"];
        args.extend(options);
        let (out, call) = stitch(dir.path(), &args, None);
        assert_eq!(out.status.code(), Some(0), "{options:?}: {}", text(&out.stderr));
        let flat = image::load_from_memory(&given(&call.unwrap()).1).unwrap();
        assert!((f64::from(flat.height()) - 8.0 * longer).abs() < 8.0, "{options:?}: {} × {}", flat.width(), flat.height());
        assert!(!text(&out.stderr).contains("SC-I1211"), "{}", text(&out.stderr));
    }
}

fn diag_sc_i1211_a_photo_larger_than_the_hoops_here_is_laid_coarser_and_said_to_be() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-photo-large");
    std::fs::write(dir.join("hills.png"), photo()).unwrap();
    // The stand-in saves a badge whatever is asked, so only the picture laid is as large.
    let (out, call) = stitch(dir.path(), &["plan", "hills.png", "-o", "hills.pes", "--size", "300"], None);
    let said = text(&out.stderr);
    let first = "info SC-I1211: The photo sews so large that it was laid at 5.2 pixels to the millimetre, not 8: the edges of its patches \
                 follow it less closely.";
    assert!(said.lines().any(|line| line == first), "{said}");
    let flat = image::load_from_memory(&given(&call.unwrap()).1).unwrap();
    assert!(flat.width().abs_diff(1549) < 8, "{}", flat.width());
}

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

/// The arguments that plan the photo `fur.png` 30 mm large in the photo style.
const PHOTO: [&str; 10] = ["plan", "fur.png", "-o", "fur.pes", "--traced", "fur.vectorcraft", "--size", "30", "--style", "photo"];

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
    // 12 threads can't sew in 10 turns, and those of 10 needn't change.
    let (fills, traced, said) = plan("12 10", &[]);
    assert_eq!((fills.len(), traced, said), (10, 2, [true, false]));
    let (fills, traced, said) = plan("10", &[]);
    assert_eq!((fills.len(), traced, said), (10, 1, [false, false]));
}

fn req_cli_034_a_photo_over_9_thread_changes_is_laid_again_twice_at_the_most() {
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
        ("fur.png", "12 11 12 9", &[], 3, 11, again("still takes 10")),
        ("fur.png", "12 13 10", &[], 3, 10, again("now takes 9")),
        ("fur.png", "12 13 13 9", &[], 3, 12, again("still takes 11")),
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
        if calls == 3 {
            // Each is laid in another way.
            let [first, second, third] = [0, 1, 2].map(|call| given(&traced[call]).1);
            assert!(first != second && second != third && third != first);
        }
    }
}

fn req_cli_030_a_photo_with_named_threads_is_traced_once_in_threads_of_the_machine() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-photo-named");
    std::fs::write(dir.join("hills.png"), photo()).unwrap();
    let args =
        ["expand", "hills.png", "-o", "hills.svg", "--size", "60", "--colours", "4", "--keep-colour", "Dark Fuchsia", "--drop-colour", "Olive Green"];
    let (out, calls) = stitch_calls(dir.path(), &args, None, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let [call] = &calls[..] else { panic!("traced once: {}", calls.len()) };
    let threads: Vec<_> = stitchcraft_cli::colours::threads(REFERENCE.palette.palette()).collect();
    for line in given(call).0 {
        let rgb = line.split('\t').next().unwrap();
        let entry = threads.iter().find(|entry| format!("{:3} {:3} {:3}", entry.color.r, entry.color.g, entry.color.b) == rgb);
        assert!(entry.is_some_and(|entry| entry.name != "Olive Green"), "{line}");
    }
    // No part of the photo is laid in fuchsia, and the kept thread is said to be missing.
    assert!(text(&out.stderr).contains("warning SC-W0822: The thread Dark Fuchsia (#c70156)"), "{}", text(&out.stderr));
}

fn diag_sc_i1208_a_photo_says_each_colour_picked_for_it() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-photo-said");
    std::fs::write(dir.join("hills.png"), photo()).unwrap();
    let (out, _) = stitch_calls(dir.path(), &["plan", "hills.png", "-o", "hills.pes", "--size", "30", "--colours", "2"], None, &[]);
    let said = text(&out.stderr);
    let first = said.lines().next().unwrap();
    assert!(
        first.starts_with("info SC-I1208: The picture is a photo, so it was laid flat in 2 colours picked for it, and traced in them: "),
        "{said}"
    );
    assert_eq!(first.matches('#').count(), 2, "{said}");
    assert!(
        said.lines().nth(1).unwrap().starts_with("  hint: Choose the spool nearest each colour, not the name on the machine's screen."),
        "{said}"
    );
}

fn diag_sc_w1209_a_picture_that_can_t_be_read_for_its_colours_is_traced_as_it_is_and_said() {
    let dir = TempDir::new("picture-unread");
    std::fs::write(dir.join("badge.png"), UNREAD).unwrap();
    let (out, calls) = stitch_calls(dir.path(), &["plan", "badge.png", "-o", "badge.pes"], None, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(calls[0]["steps"], steps("badge.png", UNREAD, REFERENCE, None, COLOURS, Fitting::Defaults).to_string());
    let said = text(&out.stderr);
    assert!(
        said.starts_with(
            "warning SC-W1209: The picture's colours could not be read, so it was traced in the machine's threads, as a flat drawing is: "
        ),
        "{said}"
    );
}

fn req_auto_160_a_kept_colour_traces_the_picture_twice() {
    let threads = stitchcraft_cli::colours::threads(REFERENCE.palette.palette()).count();
    // A picture whose colours can't be read is traced in the machine's threads.
    let dir = folder("keep", "badge.png");
    std::fs::write(dir.join("badge.png"), UNREAD).unwrap();
    // First in the threads but the kept one, in one colour fewer; then in the threads the badge was traced
    // in, red, blue, gold and white, and the kept one, in the colours asked.
    let (out, calls) = stitch_calls(dir.path(), &["plan", "badge.png", "-o", "badge.pes", "--keep-colour", "red"], None, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(calls.len(), 2);
    let (first, colours) = traced_in(&calls[0]);
    assert_eq!((first.len(), colours), (threads - 1, u64::from(COLOURS) - 1));
    assert!(!first.contains(&"Red".to_string()));
    assert_eq!(traced_in(&calls[1]), (names(&["Blue", "Red", "Deep Gold", "White"]), u64::from(COLOURS)));
    assert!(!text(&out.stderr).contains("SC-W0822"), "{}", text(&out.stderr));
    // The first trace is in 2 colours at the least, and with as many kept threads as colours there is none.
    let three = ["plan", "badge.png", "-o", "b.pes", "--colours", "3", "--keep-colour", "Red", "--keep-colour", "#0a55a3"];
    let (_, calls) = stitch_calls(dir.path(), &three, None, &[]);
    assert_eq!((traced_in(&calls[0]).1, traced_in(&calls[1]).1), (2, 3));
    let two = ["plan", "badge.png", "-o", "c.pes", "--colours", "2", "--keep-colour", "Red", "--keep-colour", "Blue"];
    let (out, calls) = stitch_calls(dir.path(), &two, None, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(calls.iter().map(traced_in).collect::<Vec<_>>(), [(names(&["Blue", "Red"]), 2)]);
    // A dropped thread is left out of every trace's library: traced once without a kept one.
    let (out, calls) = stitch_calls(dir.path(), &["plan", "badge.png", "-o", "d.pes", "--drop-colour", "silver"], None, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let [(library, colours)]: [(Vec<String>, u64); 1] = calls.iter().map(traced_in).collect::<Vec<_>>().try_into().unwrap();
    assert_eq!((library.len(), colours, library.contains(&"Silver".to_string())), (threads - 1, u64::from(COLOURS), false));
    let both = ["plan", "badge.png", "-o", "e.pes", "--keep-colour", "Red", "--drop-colour", "Blue"];
    let (_, calls) = stitch_calls(dir.path(), &both, None, &[]);
    let (first, second) = (traced_in(&calls[0]).0, traced_in(&calls[1]).0);
    assert_eq!(first.len(), threads - 2);
    assert!(!first.contains(&"Blue".to_string()) && !first.contains(&"Red".to_string()));
    assert_eq!(second, names(&["Red", "Deep Gold", "White"]));
    // A mistake is a usage error before VectorCraft runs: for `stitch expand` too.
    let (out, calls) = stitch_calls(dir.path(), &["expand", "badge.png", "-o", "badge.svg", "--keep-colour", "Redd"], None, &[]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    let said = text(&out.stderr);
    assert!(said.starts_with("stitch: --keep-colour Redd: Brother PEC has no thread of that name. The nearest names are Red"), "{said}");
    assert!(calls.is_empty());
}

/// A flat drawing in 5 colours as a PNG file: on white a dark brown stripe and one 8 levels lighter, a teal one and a small
/// blue one.
fn stripes() -> Vec<u8> {
    let stripe = |y: u32| match y {
        10..30 => [59, 34, 24],
        30..45 => [67, 40, 30],
        50..65 => [20, 79, 75],
        70..75 => [37, 99, 235],
        _ => [255; 3],
    };
    png(&image::RgbaImage::from_fn(80, 80, |_, y| {
        let [r, g, b] = stripe(y);
        image::Rgba([r, g, b, 255])
    }))
}

fn req_cli_038_a_flat_drawing_is_placed_as_it_is_and_traced_in_exactly_its_own_colours() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-own");
    std::fs::write(dir.join("stripes.png"), stripes()).unwrap();
    std::fs::write(dir.join("plain.png"), png(&image::RgbaImage::from_pixel(40, 40, image::Rgba([20, 79, 75, 255])))).unwrap();
    for (command, output) in [("plan", "a.pes"), ("expand", "a.svg")] {
        let (out, calls) = stitch_calls(dir.path(), &[command, "stripes.png", "-o", output], None, &[]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        let [call] = &calls[..] else { panic!("traced once: {}", calls.len()) };
        let (library, placed, trace) = given(call);
        // The one with the most flat pixels first.
        let drawn = [" 59  34  24\tdark brown", "255 255 255\twhite", " 20  79  75\tdark blue green", " 67  40  30\tdark brown", " 37  99 235\tblue"];
        assert_eq!((library, trace["colors"].as_u64()), (names(&drawn), Some(5)));
        assert_eq!(placed, stripes());
    }
    // Image Trace takes 2 colours at the least.
    let (_, calls) = stitch_calls(dir.path(), &["plan", "plain.png", "-o", "b.pes"], None, &[]);
    let (library, _, trace) = given(&calls[0]);
    assert_eq!((library, trace["colors"].as_u64()), (names(&[" 20  79  75\tdark blue green"]), Some(2)));
}

fn req_cli_040_a_drawing_s_colours_are_as_many_as_asked_and_the_named_ones_stay_or_go() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = TempDir::new("picture-own-named");
    std::fs::write(dir.join("stripes.png"), stripes()).unwrap();
    let (white, brown, light, teal, blue) = ("255 255 255", " 59  34  24", " 67  40  30", " 20  79  75", " 37  99 235");
    for (options, traced) in [
        (&["--colours", "4"][..], &[brown, white, teal, blue][..]),
        // The colour given is the drawn one like it, and a pixel's is its own. The other brown then joins the kept one.
        (&["--colours", "4", "--keep-colour", "#44281e"], &[white, teal, light, blue]),
        (&["--colours", "3", "--keep-colour", "40,72"], &[brown, white, blue]),
        // A thread's name is each drawn colour it is the nearest to.
        (&["--drop-colour", "Dark Brown"], &[white, teal, blue]),
        (&["--drop-colour", "#3b2218"], &[white, teal, light, blue]),
        // One the drawing hasn't is one more, the colour given itself.
        (&["--keep-colour", "#d31ad7", "--colours", "5"], &[brown, white, teal, blue, "211  26 215"]),
        (&["--keep-colour", "Red"], &[brown, white, teal, light, blue, "237  23  31"]),
    ] {
        let args = [&["plan", "stripes.png", "-o", "a.pes"][..], options].concat();
        let (out, calls) = stitch_calls(dir.path(), &args, None, &[]);
        assert_eq!(out.status.code(), Some(0), "{options:?}: {}", text(&out.stderr));
        let [call] = &calls[..] else { panic!("traced once: {}", calls.len()) };
        let (library, _, trace) = given(call);
        let library: Vec<&str> = library.iter().map(|line| line.split('\t').next().unwrap()).collect();
        assert_eq!((&library[..], trace["colors"].as_u64()), (traced, u64::try_from(traced.len()).ok()), "{options:?}");
    }
    // With every colour left out, it is traced in the machine's threads without those.
    let out: Vec<&str> = ["#ffffff", "#3b2218", "#43281e", "#144f4b", "#2563eb"].into_iter().flat_map(|colour| ["--drop-colour", colour]).collect();
    let (_, calls) = stitch_calls(dir.path(), &[&["plan", "stripes.png", "-o", "a.pes"][..], &out].concat(), None, &[]);
    assert!(traced_in(&calls[0]).0.len() > 50);
}

fn req_cli_041_the_small_letters_of_a_drawing_sew_unless_a_setting_merges_thin_lines() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = folder("letters", "word.png");
    let counts = [(COLOURFUL, Path::new("letters"))];
    // How many of the letters are said to be thin lines, which merge or are kept for their colour's likeness.
    let lines = |command: &str, options: &[&str]| {
        let output = if command == "plan" { "a.pes" } else { "a.svg" };
        let args = [&[command, "word.png", "-o", output, "--size", "60", "--set", "auto_ignore_background=false"], options].concat();
        let (out, _) = stitch_calls(dir.path(), &args, None, &counts);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {}", text(&out.stderr));
        text(&out.stderr).matches("info SC-I0915 ").count()
    };
    for command in ["plan", "expand"] {
        // A setting given goes first.
        assert_eq!([lines(command, &[]), lines(command, &["--set", "auto_fill_uneven=true"])], [0, 9], "{command}");
    }
}

fn req_cli_049_no_paper_is_looked_for_round_a_picture_whose_edge_is_see_through() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = folder("cut-out", "whole.png");
    let red = |x: u32, y: u32| (20..60).contains(&x) && (20..60).contains(&y);
    // The same drawing with its corner pixel clear.
    let cut = image::RgbaImage::from_fn(80, 80, |x, y| {
        image::Rgba(if red(x, y) { [237, 23, 31, 255] } else { [255, 255, 255, if x + y == 0 { 0 } else { 255 }] })
    });
    std::fs::write(dir.join("cut.png"), png(&cut)).unwrap();
    let left_out = |command: &str, picture: &str, options: &[&str]| {
        let output = if command == "plan" { "a.pes" } else { "a.svg" };
        let args = [&[command, picture, "-o", output], options].concat();
        let (out, _) = stitch_calls(dir.path(), &args, None, &[(COLOURFUL, Path::new("paper"))]);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {}", text(&out.stderr));
        text(&out.stderr).contains("is the plain paper round the picture, #ffffff")
    };
    for command in ["plan", "expand"] {
        assert_eq!([left_out(command, "whole.png", &[]), left_out(command, "cut.png", &[])], [true, false], "{command}");
        // A setting given goes first.
        assert!(left_out(command, "cut.png", &["--set", "auto_paper=around"]), "{command}");
        assert!(!left_out(command, "whole.png", &["--set", "auto_paper=lowest"]), "{command}");
    }
}

fn req_cli_042_a_drawing_is_traced_with_its_rims_painted_over() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    // Brown and white halves with a teal bar on the white, and a row of blends between the halves that is nearest teal.
    let halves = |edge: [u8; 3]| {
        png(&image::RgbaImage::from_fn(80, 80, |x, y| {
            let [r, g, b] = match (x, y) {
                (_, 0..40) => [59, 34, 24],
                (_, 40) => edge,
                (20..60, 55..70) => [20, 79, 75],
                _ => [255; 3],
            };
            image::Rgba([r, g, b, 255])
        }))
    };
    let dir = TempDir::new("picture-rims");
    std::fs::write(dir.join("halves.png"), halves([90, 90, 90])).unwrap();
    let placed = |options: &[&str]| {
        let (out, calls) = stitch_calls(dir.path(), &[&["plan", "halves.png", "-o", "a.pes"][..], options].concat(), None, &[]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        image::load_from_memory(&given(&calls[0]).1).unwrap().into_rgba8()
    };
    let read = |file: &[u8]| image::load_from_memory(file).unwrap().into_rgba8();
    assert!(placed(&[]) == read(&halves([59, 34, 24])));
    // Teal kept, the row stays as it is drawn.
    assert!(placed(&["--keep-colour", "#144f4b"]) == read(&halves([90, 90, 90])));
}

fn diag_sc_i1213_a_drawing_says_each_of_its_colours_and_the_thread_nearest_it() {
    if cfg!(not(feature = "cutout")) {
        return;
    }
    let dir = folder("own-said", "badge.png");
    let (out, _) = stitch_calls(dir.path(), &["plan", "badge.png", "-o", "badge.pes"], None, &[]);
    let said = text(&out.stderr);
    let mut lines = said.lines();
    let first = "info SC-I1213: The picture is a flat drawing, so it was traced in 2 colours of its own, its background among them: white #ffffff \
                 (White, 3 off), red #ed171f (Red, 0 off).";
    assert_eq!(lines.next(), Some(first));
    let hint = "  hint: Choose the spool nearest each colour. In brackets is the name the machine's screen may show, and how far off it is. Ask for \
                fewer with --colours. If the colour of a thin line is missing, name one of its pixels with --keep-colour X,Y.";
    assert_eq!(lines.next(), Some(hint));
    std::fs::write(dir.join("plain.png"), png(&image::RgbaImage::from_pixel(40, 40, image::Rgba([237, 23, 31, 255])))).unwrap();
    let (out, _) = stitch_calls(dir.path(), &["plan", "plain.png", "-o", "plain.pes"], None, &[]);
    let one = "info SC-I1213: The picture is a flat drawing, so it was traced in 1 colour of its own: red #ed171f (Red, 0 off).\n";
    assert!(text(&out.stderr).starts_with(one), "{}", text(&out.stderr));
}

fn diag_sc_w0822_a_kept_thread_the_trace_leaves_out_is_named() {
    // The stand-in's badge has no fuchsia, as a picture without a pixel nearer it than the other threads.
    let warning = "warning SC-W0822: The thread Dark Fuchsia (#c70156), kept with --keep-colour, isn't in the picture's trace: no part of the \
                   picture is nearer its colour than the other threads'.\n  hint: Keep a colour the picture has, such as one of its pixels as \
                   X,Y, or trace it in more --colours.\n";
    let dir = folder("keep-untraced", "badge.png");
    std::fs::write(dir.join("unread.png"), UNREAD).unwrap();
    // A flat drawing is traced once, in its own colours and the kept one.
    let once = if cfg!(feature = "cutout") { 1 } else { 2 };
    for (command, picture, output, times) in
        [("plan", "unread.png", "badge.pes", 2), ("expand", "unread.png", "badge.svg", 2), ("plan", "badge.png", "badge.pes", once)]
    {
        let (out, calls) = stitch_calls(dir.path(), &[command, picture, "-o", output, "--keep-colour", "Dark Fuchsia"], None, &[]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        assert_eq!(calls.len(), times);
        assert!(text(&out.stderr).contains(warning), "{command}: {}", text(&out.stderr));
    }
    // The badge has red, which the drawing has too.
    let (out, _) = stitch_calls(dir.path(), &["plan", "badge.png", "-o", "badge.pes", "--keep-colour", "red"], None, &[]);
    assert!(out.status.success() && !text(&out.stderr).contains("SC-W0822"), "{}", text(&out.stderr));
}

fn req_cli_025_stitch_expand_traces_a_picture_first() {
    let dir = folder("expand", "badge.png");
    let args = ["expand", "badge.png", "-o", "badge.vectorcraft", "--traced", "traced.vectorcraft"];
    let (out, kept) = stitch(dir.path(), &args, None);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(kept.is_some());
    // The traced document is written as VectorCraft saved it, and the expanded one is it with its parts.
    assert_eq!(std::fs::read(dir.join("traced.vectorcraft")).unwrap(), std::fs::read(TRACED).unwrap());
    let expanded = text(&std::fs::read(dir.join("badge.vectorcraft")).unwrap());
    assert!(expanded.contains(r#""name":"Expanded embroidery""#), "{expanded}");
    assert!(text(&out.stdout).starts_with("badge.png · expanded into 7 parts → badge.vectorcraft"), "{}", text(&out.stdout));
    // When VectorCraft fails, nothing is written, and what it said is.
    let failed = folder("expand-fails", "badge.png");
    let (out, _) = stitch(failed.path(), &["expand", "badge.png", "-o", "badge.svg"], Some(FAILS));
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("error SC-E0816"), "{}", text(&out.stderr));
    assert_eq!(left(failed.path()), ["badge.png"]);
}

fn req_vc_033_the_traced_document_names_each_shape_and_changes_nothing_else() {
    // `--traced` writes each shape's name into its node (docs/src/design/image-to-embroidery.md › Names of
    // shapes), which the Layers panel shows and its Search All finds.
    let dir = folder("named", "badge.png");
    let args = ["plan", "badge.png", "-o", "badge.pes", "--traced", "traced.vectorcraft"];
    let (out, _) = stitch(dir.path(), &args, None);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let mut written: Value = serde_json::from_slice(&std::fs::read(dir.join("traced.vectorcraft")).unwrap()).unwrap();
    let shapes = written.pointer_mut("/document/layers/0/kind/children/0/kind/children").unwrap().as_array_mut().unwrap();
    let names: Vec<(u64, String)> = shapes
        .iter_mut()
        .map(|node| {
            (node["id"].as_u64().unwrap(), node.as_object_mut().unwrap().remove("name").map(|n| n.as_str().unwrap().to_string()).unwrap_or_default())
        })
        .collect();
    assert_eq!(names, [(3, "Left out 1, White".into()), (6, "Fill 1, Red".into()), (9, "Fill 1, Blue".into()), (12, "Fill 1, Deep Gold".into())]);
    // Without the names, it is the document VectorCraft saved.
    let traced: Value = serde_json::from_slice(&std::fs::read(TRACED).unwrap()).unwrap();
    assert_eq!(written, traced);
    // The named document sews the same stitches, and its notices name the shapes alike.
    // Under the picture's name, which the machine file keeps.
    let again = TempDir::new("picture-named-again");
    std::fs::copy(dir.join("traced.vectorcraft"), again.join("badge.vectorcraft")).unwrap();
    let planned = stitchcraft_testkit::reach::case(Command::new(env!("CARGO_BIN_EXE_stitch")))
        .args(["plan", "badge.vectorcraft", "--auto", "-o", "badge.pes"])
        .current_dir(again.path())
        .output()
        .unwrap();
    assert_eq!(planned.status.code(), Some(0), "{}", text(&planned.stderr));
    assert_eq!(std::fs::read(dir.join("badge.pes")).unwrap(), std::fs::read(again.join("badge.pes")).unwrap());
    assert_eq!(but_not_first(&out.stderr), text(&planned.stderr));
    assert!(text(&out.stderr).contains(r#"info SC-I0912 ("Fill 1, Red", vc:6:fill): "#), "{}", text(&out.stderr));
}

fn req_cli_012_the_picture_is_traced_for_the_machine_at_the_size_and_in_the_colours_asked() {
    let dir = folder("asked", "photo.JPG");
    let args = ["plan", "photo.JPG", "-o", "photo.pes", "--profile", BROTHER_PE800_4X4.id, "--size", "80", "--colours", "4"];
    let (out, kept) = stitch(dir.path(), &args, None);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(kept.unwrap()["steps"], own_steps("photo.JPG", &BROTHER_PE800_4X4, Some(Mm::new(80.0).unwrap()), 4, Fitting::Defaults));
    assert!(text(&out.stdout).contains(&format!("  profile   {} (", BROTHER_PE800_4X4.id)), "{}", text(&out.stdout));
}

fn req_cli_024_fewer_points_asks_image_trace_for_its_fewest_points_in_every_style_and_only_then() {
    // Without the option, in any style, Image Trace gets no fitting option: the request `stitch plan` sent
    // before the option was added.
    let main = json!({"mode": "color", "palette": "documentLibrary", "library": "loaded/threads.gpl", "colors": 6, "method": "abutting"});
    let fewest = json!({"mode": "color", "palette": "documentLibrary", "library": "loaded/threads.gpl", "colors": 6, "method": "abutting", "paths": 0, "corners": 0});
    for (style, at) in [(&[][..], "none"), (&["--style", "logo"][..], "logo"), (&["--style", "photo"][..], "photo")] {
        for (option, fitting, trace) in [(&[][..], Fitting::Defaults, &main), (&["--fewer-points"][..], Fitting::Fewest, &fewest)] {
            let dir = folder(&format!("fitting-{at}-{}", option.len()), "badge.png");
            let args = [&["plan", "badge.png", "-o", "badge.pes"][..], style, option].concat();
            let (out, kept) = stitch(dir.path(), &args, None);
            assert_eq!(out.status.code(), Some(0), "{args:?}: {}", text(&out.stderr));
            let sent = kept.unwrap()["steps"].as_str().unwrap().to_string();
            // The photo style lays the picture in colours of its own first (`REQ-CLI-037`), as many as it finds.
            let laid = at == "photo" && cfg!(feature = "cutout");
            if !laid {
                assert_eq!(sent, own_steps("badge.png", REFERENCE, None, COLOURS, fitting), "{args:?}");
            }
            let sent: Value = serde_json::from_str(&sent).unwrap();
            let mut trace = trace.clone();
            if cfg!(feature = "cutout") {
                trace["colors"] = sent[2]["params"]["params"]["colors"].clone();
            }
            assert_eq!(sent[2]["params"]["params"], trace, "{args:?}");
        }
    }
}

fn diag_sc_e0816_what_vectorcraft_s_command_line_said_when_it_failed_ends_the_message() {
    let dir = folder("fails", "badge.png");
    let (out, kept) = stitch(dir.path(), &["plan", "badge.png", "-o", "badge.pes", "--report", "badge.json"], Some(FAILS));
    assert!(kept.is_some(), "the stand-in ran");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        text(&out.stderr),
        "error SC-E0816: VectorCraft's command line didn't trace badge.png: it ended with status 1, and said: vectorcraft-cli: step 1 \
         (file.place): not an image VectorCraft reads (see document.formats)\\u{1b}[0m\n  hint: Check that VectorCraft places the picture, \
         or trace it with Image Trace in VectorCraft and plan the document you save.\n  more: stitch explain SC-E0816\nnothing was written\n"
    );
    assert_eq!(left(dir.path()), ["badge.json", "badge.png"]);
    let report: Value = serde_json::from_slice(&std::fs::read(dir.join("badge.json")).unwrap()).unwrap();
    assert_eq!(report["diagnostics"][0]["code"], "SC-E0816");
}

fn req_cli_013_a_document_vectorcraft_doesn_t_save_is_said() {
    let dir = folder("saves-nothing", "badge.png");
    let (out, _) = stitch(dir.path(), &["plan", "badge.png", "-o", "badge.pes"], Some(SAVES_NOTHING));
    assert_eq!(out.status.code(), Some(1));
    let said = text(&out.stderr);
    assert!(said.starts_with("error SC-E0816: VectorCraft's command line didn't trace badge.png: it saved no document ("), "{said}");
    assert_eq!(left(dir.path()), ["badge.png"]);
}

/// A fixture of the subject cut-out's, by name.
fn cutout_fixture(name: &str) -> PathBuf {
    PathBuf::from(format!("{}/../../conformance/fixtures/cutout/{name}", env!("CARGO_MANIFEST_DIR")))
}

/// The conformance run builds `stitch` whole and expects every `req_` name of the source to run there, so this case of
/// REQ-CLI-014 has none: the workflow models.yml runs it, in the build without the cut-out.
#[cfg(not(feature = "cutout"))]
fn a_stitch_built_without_the_cut_out_says_so_and_writes_only_the_report() {
    let dir = TempDir::new("picture-left-out");
    std::fs::copy(cutout_fixture("dog-running.jpg"), dir.join("dog.jpg")).unwrap();
    let (out, kept) = stitch(dir.path(), &["plan", "dog.jpg", "-o", "dog.pes", "--subject", "--report", "dog.json"], None);
    assert!(kept.is_none(), "VectorCraft's command line wasn't run");
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).starts_with("error SC-E1207: This stitch was built without the subject cut-out"), "{}", text(&out.stderr));
    assert_eq!(left(dir.path()), ["dog.jpg", "dog.json"]);
}

fn req_cli_014_stitch_plan_subject_gives_vectorcraft_the_photos_cut_out_and_writes_it_with_the_rest() {
    let dir = TempDir::new("picture-subject");
    std::fs::copy(cutout_fixture("dog-running.jpg"), dir.join("dog.jpg")).unwrap();
    let args = ["plan", "dog.jpg", "-o", "dog.pes", "--subject", "--not-subject", "640,720", "--cutout", "cut.png", "--report", "dog.json"];
    let (out, kept) = stitch(dir.path(), &args, None);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    // VectorCraft placed the cut-out, which `--cutout` wrote with the other files, laid flat in colours of its own as
    // any photo is: as tall for its width, and as much of it left clear.
    let cut = std::fs::read(dir.join("cut.png")).unwrap();
    let (_, placed, _) = given(&kept.unwrap());
    let [cut_out, flat] = [&cut, &placed].map(|png| image::load_from_memory(png).unwrap().into_rgba8());
    let shape = |image: &image::RgbaImage| f64::from(image.height()) / f64::from(image.width());
    assert!((shape(&cut_out) - shape(&flat)).abs() < 0.01, "{:?} {:?}", cut_out.dimensions(), flat.dimensions());
    let clear = |image: &image::RgbaImage| image.pixels().filter(|pixel| pixel[3] < 128).count() as f64 / f64::from(image.width() * image.height());
    assert!(clear(&flat) > 0.1 && (clear(&cut_out) - clear(&flat)).abs() < 0.01, "{} {}", clear(&cut_out), clear(&flat));
    let mut colours: Vec<[u8; 4]> = flat.pixels().map(|pixel| pixel.0).collect();
    colours.sort_unstable();
    colours.dedup();
    assert!((3..=9).contains(&colours.len()) && colours.contains(&[0; 4]), "8 colours at the most, and clear: {colours:?}");
    assert_eq!(left(dir.path()), ["cut.png", "dog.jpg", "dog.json", "dog.pes"]);
    // The running dog, cropped round what was kept: 500 × 1,064 px of the photo's 1,200 × 1,786.
    let decoded = image::load_from_memory(&cut).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (500, 1064));
    let said = text(&out.stderr);
    assert!(said.starts_with("info SC-I1206: The subject was cut out of the box 161.25,223.25,742.5,1289.26875, which U²-Net-p found: "), "{said}");
    assert!(text(&out.stdout).contains("  cutout    cut.png (500 × 1064 pixels)\n"), "{}", text(&out.stdout));
    // The report records it: the models by their sums, which are the pinned ones, the box and the point.
    let report: Value = serde_json::from_slice(&std::fs::read(dir.join("dog.json")).unwrap()).unwrap();
    let pins: toml::Table = toml::from_str(include_str!("../../stitchcraft-cutout-models/models/models.toml")).unwrap();
    let sums: Vec<&str> = report["subject"]["models"].as_array().unwrap().iter().map(|model| model["sha256"].as_str().unwrap()).collect();
    assert_eq!(sums, ["u2netp", "encoder", "decoder"].map(|model| pins["model"][model]["sha256"].as_str().unwrap()));
    assert_eq!((&report["subject"]["box_from"], &report["subject"]["not_subject"]), (&json!("u2netp"), &json!([[640.0, 720.0]])));
}
