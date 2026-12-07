//! The machine files of the pictures of small letters (M15.7, `docs/src/design/fonts.md` › Thin strokes and
//! small letters): the letters font built in code, set at capitals 8 mm tall by `lettering::glyphs` and
//! planned for the reference machine, written as PES. `docs/fixtures/small-letters.pes` sews them as glyphs,
//! by the rules of small lettering (`REQ-FONT-058` to `REQ-FONT-061`), and `docs/fixtures/small-letters-shapes.pes`
//! sews the same outlines as a picture's shapes, which is how a glyph's columns sewed before those rules. The
//! docs' shots read both as `stitch inspect` does. A case fails when its file isn't what the crates sew: run it
//! with `STITCHCRAFT_WRITE_FIXTURE=1` to write the file, then `cargo xtask shots` for the pictures.
#![allow(clippy::unwrap_used)]

use stitchcraft_core::Budget;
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

/// The PES file of [`TEXT`] in the letters font, sewn as glyphs, or as a picture's shapes when `shapes`.
fn sewn(shapes: bool) -> Vec<u8> {
    let font = Font::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let set = glyphs::set(&font, "letters", TEXT, HEIGHT, &Lettering::default(), &Budget::DEFAULT).unwrap();
    let design = if shapes {
        let elements = set.design.elements().iter().cloned().map(|mut element| {
            element.lettered = None;
            element
        });
        set.design.with_elements(elements.collect()).unwrap()
    } else {
        set.design
    };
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
    let (glyphs, shapes) = (sewn(false), sewn(true));
    // The rules of small lettering sew the letters otherwise than a picture's rules do.
    assert_ne!(glyphs, shapes);
    fixture("small-letters.pes", &glyphs);
    fixture("small-letters-shapes.pes", &shapes);
}
