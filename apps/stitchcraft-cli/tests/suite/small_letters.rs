//! The machine files of the pictures of small letters (M15.7, `docs/src/design/fonts.md` › Thin strokes and
//! small letters): the letters font built in code, set at capitals 8 mm tall by `lettering::glyphs` and
//! planned for the reference machine, written as PES. `docs/fixtures/small-letters.pes` sews them as glyphs,
//! by the rules of small lettering (`REQ-FONT-058` to `REQ-FONT-061`), and `docs/fixtures/small-letters-shapes.pes`
//! sews the same outlines as a picture's shapes, which is how a glyph's columns sewed before those rules. Both
//! sew with `auto_narrow_rows` off, the columns those rules make; `docs/fixtures/letters-rows.pes` sews the
//! glyphs with it on, its default, as rows (`REQ-AUTO-226`), and `docs/fixtures/letters-onward.pes` and
//! `letters-onward-off.pes` the same at capitals 4 mm with each letter's pieces sewn onward, the
//! default, and as the route sews them (`REQ-FONT-070`). `docs/fixtures/letters-at-foot-off.pes` is
//! `letters-rows.pes` with its letters not joined at their foot (`REQ-FONT-071`), as main sewed it at M13.118. The
//! docs' shots read both as `stitch inspect` does. A case fails when its file isn't what the crates sew: run it
//! with `STITCHCRAFT_WRITE_FIXTURE=1` to write the file, then `cargo xtask shots` for the pictures.
#![allow(clippy::unwrap_used)]

use stitchcraft_core::Budget;
use stitchcraft_engine::auto::{JOIN_LETTERS, NARROW_ROWS, ROWS_ONWARD};
use stitchcraft_engine::design::Design;
use stitchcraft_engine::plan;
use stitchcraft_formats::encode;
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_plan::FormatId;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_svg::lettering::{Lettering, glyphs};
use stitchcraft_testkit::fonts;

/// The text: letters with stems, bowls and a dot.
const TEXT: &str = "sv7 iH";

/// The capitals' height, in millimetres.
const HEIGHT: f64 = 8.0;

/// `design` with `auto_narrow_rows` set to `rows` on each of its elements, and as a picture's shapes when
/// `shapes`.
fn with_rows(design: &Design, rows: bool, shapes: bool) -> Design {
    let elements = design.elements().iter().cloned().map(|mut element| {
        element.params.set(NARROW_ROWS, if rows { "true" } else { "false" });
        if shapes {
            element.lettered = None;
        }
        element
    });
    design.with_elements(elements.collect()).unwrap()
}

/// The PES file of [`TEXT`] in the letters font, sewn as glyphs, or as a picture's shapes when `shapes`, with its
/// narrow parts as rows when `rows`.
fn sewn(shapes: bool, rows: bool) -> Vec<u8> {
    let font = Font::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let set = glyphs::set(&font, "letters", TEXT, HEIGHT, &Lettering::default(), &Budget::DEFAULT).unwrap();
    let design = with_rows(&set.design, rows, shapes);
    let plan = plan(&design, REFERENCE, &Budget::DEFAULT).plan.unwrap();
    encode(&plan, FormatId::PesV1, "letters").unwrap().bytes
}

/// Checks `sewn` against the fixture `name`, or writes it there with `STITCHCRAFT_WRITE_FIXTURE`.
// The case reads and writes the docs' fixtures, which only a test does.
#[allow(clippy::disallowed_methods)]
fn fixture(name: &str, sewn: &[u8]) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/fixtures").join(name);
    if std::env::var_os("STITCHCRAFT_WRITE_FIXTURE").is_some() {
        std::fs::write(&path, sewn).unwrap();
    }
    assert!(std::fs::read(&path).unwrap_or_default() == sewn, "{name}: run with STITCHCRAFT_WRITE_FIXTURE=1");
}

#[test]
fn req_font_058_the_small_letters_files_are_what_the_crates_sew() {
    let (glyphs, shapes) = (sewn(false, false), sewn(true, false));
    // The rules of small lettering sew the letters otherwise than a picture's rules do.
    assert_ne!(glyphs, shapes);
    fixture("small-letters.pes", &glyphs);
    fixture("small-letters-shapes.pes", &shapes);
}

/// The capitals' height at which the letters font's text runs (`REQ-FONT-060`): it sews rows (`REQ-FONT-068`).
const SMALL: f64 = 4.0;

/// The PES file of [`TEXT`] in the letters font at [`SMALL`], sewn as glyphs, and whether its text was too thin
/// for satin columns (`SC-W1133`).
fn small() -> (Vec<u8>, bool) {
    let font = Font::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let set = glyphs::set(&font, "letters", TEXT, SMALL, &Lettering::default(), &Budget::DEFAULT).unwrap();
    let outcome = plan(&with_rows(&set.design, false, false), REFERENCE, &Budget::DEFAULT);
    let thin = outcome.diagnostics.iter().any(|d| d.code == stitchcraft_core::Code::TextRuns);
    (encode(&outcome.plan.unwrap(), FormatId::PesV1, "letters").unwrap().bytes, thin)
}

#[test]
fn req_font_068_the_small_rows_file_is_what_the_crates_sew() {
    // At capitals 4 mm the letters' text is too thin for satin columns, and its narrow parts sew rows.
    let (sewn, thin) = small();
    assert!(thin);
    fixture("small-rows.pes", &sewn);
}

#[test]
fn req_auto_230_with_the_row_ends_off_the_letters_sew_main_s_file() {
    // Their rows keep clear of their ends by default, and with `auto_clear_row_ends` and `auto_rows_onward` off
    // they sew the file main sewed before M13.102, byte for byte.
    let font = Font::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let set = glyphs::set(&font, "letters", TEXT, HEIGHT, &Lettering::default(), &Budget::DEFAULT).unwrap();
    let design = with_rows(&set.design, true, false);
    let off = design.with_elements(
        design
            .elements()
            .iter()
            .cloned()
            .map(|mut element| {
                element.params.set("auto_clear_row_ends", "false");
                // And each piece sewn as the route sews it, as main did before M13.104 too.
                element.params.set(ROWS_ONWARD, "false");
                element
            })
            .collect(),
    );
    let plan = plan(&off.unwrap(), REFERENCE, &Budget::DEFAULT).plan.unwrap();
    let main = encode(&plan, FormatId::PesV1, "letters").unwrap().bytes;
    assert_ne!(main, sewn(false, true));
    fixture("letters-rows-main-2e5c6ae1.pes", &main);
}

#[test]
fn req_auto_226_the_letters_rows_file_is_what_the_crates_sew() {
    // At capitals 8 mm the letters' text sews columns with the rows off, and rows with them on, its default.
    let (rows, columns) = (sewn(false, true), sewn(false, false));
    assert_ne!(rows, columns);
    fixture("letters-rows.pes", &rows);
}

/// The word set in the script font: its letters overlap at every join.
const SCRIPT_WORD: &str = "nunu";

#[test]
fn req_font_069_the_script_word_file_is_what_the_crates_sew() {
    // The script font's word at capitals 8 mm, as rows, its default: its 4 letters sew as one glyph.
    let font = Font::open(fonts::script(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let set = glyphs::set(&font, "script", SCRIPT_WORD, HEIGHT, &Lettering::default(), &Budget::DEFAULT).unwrap();
    assert_eq!(set.design.elements().len(), 4);
    let plan = plan(&set.design, REFERENCE, &Budget::DEFAULT).plan.unwrap();
    fixture("script-joins.pes", &encode(&plan, FormatId::PesV1, "script").unwrap().bytes);
}

/// The PES file of [`TEXT`] in the letters font at [`SMALL`], its narrow parts as rows, its default, each piece of
/// a letter onward when `onward`, its default, else as the route sews it, and no letter joined to the next at their foot
/// (`REQ-FONT-071`), as main sewed them at M13.104.
fn onward(onward: bool) -> Vec<u8> {
    let font = Font::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let set = glyphs::set(&font, "letters", TEXT, SMALL, &Lettering::default(), &Budget::DEFAULT).unwrap();
    let design = with_rows(&set.design, true, false);
    let elements = design.elements().iter().cloned().map(|mut element| {
        element.params.set(ROWS_ONWARD, if onward { "true" } else { "false" });
        element.params.set(JOIN_LETTERS, "false");
        element
    });
    let plan = plan(&design.with_elements(elements.collect()).unwrap(), REFERENCE, &Budget::DEFAULT).plan.unwrap();
    encode(&plan, FormatId::PesV1, "letters").unwrap().bytes
}

#[test]
fn req_font_070_the_onward_letters_files_are_what_the_crates_sew() {
    // At capitals 4 mm the letters' pieces sewn as rows choose their way; off, each sews as the route does.
    let (chosen, route) = (onward(true), onward(false));
    assert_ne!(chosen, route);
    fixture("letters-onward.pes", &chosen);
    fixture("letters-onward-off.pes", &route);
}

#[test]
fn req_font_071_the_file_of_letters_not_joined_is_what_the_crates_sew() {
    // With `auto_join_letters` off the text sews as main sewed it before M13.122, byte for byte.
    let font = Font::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let set = glyphs::set(&font, "letters", TEXT, HEIGHT, &Lettering::default(), &Budget::DEFAULT).unwrap();
    let elements = set.design.elements().iter().cloned().map(|mut element| {
        element.params.set(JOIN_LETTERS, "false");
        element
    });
    let plan = plan(&set.design.with_elements(elements.collect()).unwrap(), REFERENCE, &Budget::DEFAULT).plan.unwrap();
    let off = encode(&plan, FormatId::PesV1, "letters").unwrap().bytes;
    assert_ne!(off, sewn(false, true));
    fixture("letters-at-foot-off.pes", &off);
}
