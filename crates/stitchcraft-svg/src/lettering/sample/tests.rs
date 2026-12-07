// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use super::*;
use stitchcraft_core::Budget;
use stitchcraft_outlines::{Font as OutlineFont, Instance};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_testkit::fonts;

fn word() -> OutlineFont {
    OutlineFont::open(fonts::word(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap()
}

/// A glyph file's root: 100 mm square, a user unit a millimetre.
const ROOT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" xmlns:inkstitch="http://inkstitch.org/namespace" width="100mm" height="100mm" viewBox="0 0 100 100">"#;

/// An embroidery font 10 mm tall, sewn from 5 to 20 mm, every glyph advancing 5 mm, whose `a` and `b` are
/// satin columns 1 mm wide and 10 mm tall, `r` a running stitch, and `z` a running stitch of no length, which
/// sews nothing. It kerns `a b` 2 pixels closer.
fn embroidery() -> Font {
    let satin = r#"inkstitch:satin_column="True" inkstitch:contour_underlay="False" inkstitch:zigzag_underlay="False" inkstitch:center_walk_underlay="False""#;
    let glyph = |label: &str, d: &str, more: &str| {
        format!(
            r#"<g inkscape:groupmode="layer" inkscape:label="GlyphLayer-{label}" style="display:none"><path id="p{label}" d="{d}" style="fill:none;stroke:#000000;stroke-width:0.4" {more}/></g>"#
        )
    };
    let layers = [
        glyph("a", "M 1,60 L 1,70 M 2,60 L 2,70", satin),
        glyph("b", "M 1,60 L 1,70 M 2,60 L 2,70", satin),
        glyph("r", "M 1,60 L 1,70", ""),
        glyph("z", "M 1,65 L 1,65", ""),
    ];
    let json = format!(
        r#"{{"name": "Test", "size": 10, "min_scale": 0.5, "max_scale": 2, "auto_satin": false, "horiz_adv_x_default": {}, "kerning_pairs": {{"a b": 2, "br": 1, "ab r": 1, "a q": 1, "r r": 0}}}}"#,
        5.0 / MM_PER_SVG_PX
    );
    let file = format!(
        r#"{ROOT}<sodipodi:namedview id="base"><sodipodi:guide position="0,30" orientation="0,1" inkscape:label="baseline"/></sodipodi:namedview>{}</svg>"#,
        layers.concat()
    );
    crate::font::read("test", &[("font.json", json.as_bytes()), ("ltr.svg", file.as_bytes())], &Budget::DEFAULT).unwrap()
}

fn file_sample(heights: [f64; 2]) -> Sample {
    let font = word();
    sample(&FontFile { font: &font, name: "word", heights }, &OnSheets::All, REFERENCE, &Budget::DEFAULT).unwrap()
}

/// Whether every sheet of `sample` lies inside `profile`'s hoop, its gap inside the edge.
fn inside(sample: &Sample, profile: &MachineProfile) -> bool {
    let (w, h) = (profile.hoop.width.get() / 2.0 - GAP, profile.hoop.height.get() / 2.0 - GAP);
    sample.sheets.iter().all(|sheet| {
        let b = sheet.design.bounds().unwrap();
        b.min().x() >= -w - 1e-9 && b.max().x() <= w + 1e-9 && b.min().y() >= -h - 1e-9 && b.max().y() <= h + 1e-9
    })
}

#[test]
fn req_font_043_a_font_files_sample_sews_its_glyphs_at_both_heights_pangrams_and_kerning_pairs() {
    let sample = file_sample([6.0, 25.0]);
    assert_eq!(sample.heights, [6.0, 25.0]);
    // The word font's 8 characters, measured at each height.
    let glyphs: Vec<(&str, f64)> = sample.glyphs.iter().map(|g| (g.glyph.as_str(), g.height)).collect();
    let chars = ["A", "E", "L", "O", "V", "Y", "\u{c1}", "\u{301}"];
    assert_eq!(glyphs, chars.iter().map(|c| (*c, 6.0)).chain(chars.iter().map(|c| (*c, 25.0))).collect::<Vec<_>>());
    // Its kern table's 3 pairs, found by shaping, kerned the most first: L Y 110 units, A V and V A 90, at
    // capitals 700 units 25 mm tall.
    assert_eq!(sample.pairs_found, 3);
    let pairs: Vec<(&str, f64)> = sample.pairs.iter().map(|p| (p.pair.as_str(), (p.kern * 1e6).round() / 1e6)).collect();
    let mm = |units: f64| (units * 25.0 / 700.0 * 1e6).round() / 1e6;
    assert_eq!(pairs, [("LY", mm(-110.0)), ("AV", mm(-90.0)), ("VA", mm(-90.0))]);
    // The rows: the glyphs at each height, the pangrams' words the font has letters of, and the pairs.
    let rows: Vec<(Part, f64, &str)> = sample.sheets.iter().flat_map(|s| &s.rows).map(|r| (r.part, r.height, r.text.as_str())).collect();
    assert_eq!(rows.first(), Some(&(Part::Glyphs, 6.0, "A E L O V Y \u{c1} \u{301}")));
    let kerning: Vec<&str> = rows.iter().filter(|r| r.0 == Part::Kerning).map(|r| r.2).collect();
    assert_eq!(kerning.join(" "), "LY AV VA");
    assert!(rows.iter().any(|r| r.0 == Part::Pangram && r.1 == 6.0), "{rows:?}");
    assert!(rows.iter().any(|r| r.0 == Part::Glyphs && r.1 == 25.0), "{rows:?}");
    // The pangrams' words the font has no letter of are left out, and said so.
    assert!(sample.warnings.iter().any(|w| w.code == Code::SampleLeftOut && w.message.contains("`of`")), "{:?}", sample.warnings);
    assert!(inside(&sample, REFERENCE));
    // Every element of a sheet is a glyph's, numbered by its row.
    let ids: Vec<&str> = sample.sheets[0].design.elements().iter().map(|e| e.id.as_str()).collect();
    assert_eq!(&ids[..2], ["r0-glyph-0", "r0-glyph-1"]);
}

#[test]
fn req_font_057_a_sample_is_set_by_the_capitals_height_its_text_is_set_by() {
    // The word font stating capitals 312 units tall, where its E stands 700: its pairs are kerned as at 700, and
    // the sample says so once for each height, not for each glyph.
    let bytes = fonts::with(b"OS/2", |d| fonts::poke(d, fonts::OS2_CAP_HEIGHT_AT, &312u16.to_be_bytes()));
    let font = OutlineFont::open(bytes, 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let sample = sample(&FontFile { font: &font, name: "word", heights: [6.0, 25.0] }, &OnSheets::All, REFERENCE, &Budget::DEFAULT).unwrap();
    let kerns = |sample: &Sample| sample.pairs.iter().map(|p| (p.pair.clone(), p.kern)).collect::<Vec<_>>();
    assert_eq!(kerns(&sample), kerns(&file_sample([6.0, 25.0])));
    let said: Vec<&str> = sample.warnings.iter().filter(|w| w.code == Code::CapitalsHeightMeasured).map(|w| w.message.as_str()).collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("6 mm tall") && said[1].contains("25 mm tall"), "{said:?}");
    assert!(sample.glyphs.iter().all(|g| g.diagnostics.iter().all(|d| d.code != Code::CapitalsHeightMeasured)));
    // A font that states no height kerns its pairs by its measure.
    let mut tables = fonts::word_tables();
    tables.retain(|(tag, _)| tag != b"OS/2");
    let bare = OutlineFont::open(fonts::sfnt(&tables), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let file = FontFile { font: &bare, name: "bare", heights: [6.0, 25.0] };
    let pairs = file.pairs(&["A".to_string(), "V".to_string()], 25.0, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(pairs.iter().map(|p| p.kern).collect::<Vec<_>>(), [-90.0 * 25.0 / 700.0; 2]);
    // A font with neither, only V and A, kerns none.
    let kern = [(fonts::gid::V, fonts::gid::A, -90), (fonts::gid::A, fonts::gid::V, -90)];
    let neither = OutlineFont::open(fonts::stating(&fonts::glyphs()[..4], &kern, None), 0, &Instance::Regular, &mut Budget::DEFAULT.meter());
    let neither = neither.unwrap();
    let file = FontFile { font: &neither, name: "neither", heights: [6.0, 25.0] };
    assert!(file.pairs(&["A".to_string(), "V".to_string()], 25.0, &mut Budget::DEFAULT.meter()).unwrap().is_empty());
}

#[test]
fn req_font_043_rows_go_onto_more_sheets_when_they_dont_fit_the_hoop() {
    let one = file_sample([6.0, 25.0]);
    let tall = file_sample([6.0, 60.0]);
    assert_eq!(one.sheets.len(), 1);
    assert!(tall.sheets.len() >= 2, "{}", tall.sheets.len());
    assert!(inside(&tall, REFERENCE));
    // The rows keep their order across the sheets.
    let parts: Vec<Part> = tall.sheets.iter().flat_map(|s| &s.rows).map(|r| r.part).collect();
    let mut sorted = parts.clone();
    sorted.sort();
    assert_eq!(parts, sorted);
    // Each sheet is centred on the hoop's centre.
    for sheet in &tall.sheets {
        let centre = sheet.design.bounds().unwrap().center();
        assert!(centre.x().abs() < 1e-9 && centre.y().abs() < 1e-9);
    }
}

#[test]
fn req_font_043_heights_of_a_font_file_come_from_the_settings_and_are_checked() {
    assert_eq!((LEAST_HEIGHT.default, GREATEST_HEIGHT.default), ("6", "25"));
    let font = word();
    for heights in [[25.0, 6.0], [0.0, 6.0], [6.0, f64::INFINITY]] {
        let refused = sample(&FontFile { font: &font, name: "word", heights }, &OnSheets::All, REFERENCE, &Budget::DEFAULT).unwrap_err();
        assert_eq!(refused.code, Code::LetteringUnset, "{heights:?}");
        assert!(refused.message.starts_with("A sample can't be sewn from"), "{heights:?}: {}", refused.message);
    }
    let same = sample(&FontFile { font: &font, name: "word", heights: [8.0, 8.0] }, &OnSheets::All, REFERENCE, &Budget::DEFAULT).unwrap();
    assert_eq!(same.heights, [8.0, 8.0]);
}

#[test]
fn req_font_043_an_embroidery_fonts_sample_sews_at_its_own_heights_with_its_own_pairs() {
    let font = embroidery();
    let sample = sample(&Embroidery(&font), &OnSheets::All, REFERENCE, &Budget::DEFAULT).unwrap();
    // Its size 10 mm at scales 0.5 and 2.
    assert_eq!(sample.heights, [5.0, 20.0]);
    let at_least: Vec<&str> = sample.glyphs.iter().filter(|g| g.height == 5.0).map(|g| g.glyph.as_str()).collect();
    assert_eq!(at_least, ["a", "b", "r", "z"]);
    // `a b`, 2 pixels taken off b's place at 10 mm, twice that at 20 mm, and `br`, written joined, half as
    // much. `ab r` and `a q` name no 2 of its glyphs, and `r r` kerns nothing.
    assert_eq!(sample.pairs_found, 2);
    assert_eq!(sample.pairs.iter().map(|p| p.pair.as_str()).collect::<Vec<_>>(), ["ab", "br"]);
    assert!((sample.pairs[0].kern + 4.0 * MM_PER_SVG_PX).abs() < 1e-9);
    assert!((sample.pairs[1].kern + 2.0 * MM_PER_SVG_PX).abs() < 1e-9);
    // A glyph is set as tall as its height asks: the columns, 10 mm tall at the font's size.
    for height in [5.0, 20.0] {
        let set = Embroidery(&font).set("a", height, &Budget::DEFAULT).unwrap();
        assert_eq!(set.design.bounds().unwrap().height(), height);
    }
    assert!(inside(&sample, REFERENCE));
    // A font without a size has no heights.
    let mut sizeless = font;
    sizeless.settings.size = 0.0;
    assert_eq!(sample_of(&sizeless).unwrap_err().code, Code::LetteringUnset);
}

fn sample_of(font: &Font) -> Result<Sample, Diagnostic> {
    sample(&Embroidery(font), &OnSheets::All, REFERENCE, &Budget::DEFAULT)
}

#[test]
fn req_font_044_each_glyph_is_measured_alone_with_its_stitch_types_jumps_and_what_it_said() {
    let font = embroidery();
    let sample = sample_of(&font).unwrap();
    let a = &sample.glyphs[0];
    assert_eq!((a.glyph.as_str(), a.height), ("a", 5.0));
    assert_eq!(a.stitch_types, ["satin_column"]);
    assert!(a.stitches > 0 && !a.refused);
    assert_eq!(a.jumps_inside, 0);
    let r = sample.glyphs.iter().find(|g| g.glyph == "r").unwrap();
    assert_eq!(r.stitch_types, ["running_stitch"]);
    // A font file's glyph is one automatic element, whose parts sew as satin columns or fills.
    let file = file_sample([6.0, 25.0]);
    let o = file.glyphs.iter().find(|g| g.glyph == "O" && g.height == 25.0).unwrap();
    assert!(!o.stitch_types.is_empty() && o.stitch_types.iter().all(|t| *t != "running_stitch" || o.stitch_types.len() > 1), "{o:?}");
    // The totals add the glyphs up, by height.
    let totals = totals(&sample.glyphs, &sample.heights);
    assert_eq!(totals.iter().map(|t| (t.height, t.glyphs, t.refused)).collect::<Vec<_>>(), [(5.0, 4, 1), (20.0, 4, 1)]);
    assert_eq!(totals[0].stitch_types.get("satin_column"), Some(&2));
    let sum: usize = sample.glyphs.iter().filter(|g| g.height == 5.0).map(|g| g.stitches).sum();
    assert_eq!(totals[0].stitches, sum);
    assert_eq!(totals[0].mixed, 0);
}

#[test]
fn diag_sc_w1130_a_glyph_refused_alone_is_left_out_of_the_sheets() {
    let font = embroidery();
    let sample = sample_of(&font).unwrap();
    let z = sample.glyphs.iter().find(|g| g.glyph == "z").unwrap();
    assert!(z.refused && z.stitches == 0, "{z:?}");
    let said: Vec<&Diagnostic> = sample.warnings.iter().filter(|w| w.code == Code::SampleLeftOut).collect();
    assert!(said.iter().any(|w| w.message.contains("at 5 mm") && w.message.ends_with(": z.")), "{said:?}");
    assert!(sample.sheets.iter().flat_map(|s| &s.rows).filter(|r| r.part == Part::Glyphs).all(|r| !r.text.contains('z')));
    assert_eq!(Code::SampleLeftOut.id(), "SC-W1130");
}

#[test]
fn diag_sc_w1130_a_glyph_wider_than_the_hoop_is_left_out() {
    // The small hoop is 20 mm wide, and a sheet keeps 3 mm from its edges. At capitals 20 mm tall the word
    // font's V is 15.7 mm wide: it sews alone, and is wider than a sheet's room. At 25 mm it is 19.6 mm wide,
    // and refused alone, whose stitches reach past the hoop's edge.
    let font = word();
    let small = &stitchcraft_plan::profiles::BROTHER_PE800_SMALL;
    let at =
        |greatest: f64| sample(&FontFile { font: &font, name: "word", heights: [6.0, greatest] }, &OnSheets::All, small, &Budget::DEFAULT).unwrap();
    let twenty = at(20.0);
    let said: Vec<&str> = twenty.warnings.iter().filter(|w| w.code == Code::SampleLeftOut).map(|w| w.message.as_str()).collect();
    assert!(said.contains(&"`V` is left out of the sample's glyphs at 20 mm, because it is wider than the hoop."), "{said:?}");
    assert!(!twenty.glyphs.iter().any(|g| g.glyph == "V" && g.refused));
    assert!(inside(&twenty, small));
    let wide = at(25.0);
    assert!(wide.glyphs.iter().any(|g| g.glyph == "V" && g.height == 25.0 && g.refused));
    assert!(inside(&wide, small));
}

#[test]
fn req_font_043_listing_a_fonts_glyphs_is_charged_to_the_budget() {
    let font = word();
    let tight = Budget { max_stitches: Budget::DEFAULT.max_stitches, max_work: 3 };
    let refused = sample(&FontFile { font: &font, name: "word", heights: [6.0, 25.0] }, &OnSheets::All, REFERENCE, &tight).unwrap_err();
    assert_eq!(refused.code, Code::BudgetExhausted);
}

#[test]
fn req_font_044_jumps_inside_leave_the_first_jump_out() {
    use stitchcraft_core::units::Point;
    use stitchcraft_plan::builder::PlanBuilder;
    use stitchcraft_plan::{Provenance, Role, Thread};
    let at = |x: f64| Point::new(x, 0.0).unwrap();
    let mut plan = PlanBuilder::new(Thread::new(stitchcraft_plan::Rgb::new(0, 0, 0)));
    let top = Provenance::plan(Role::Top);
    // A jump to the design, 2 stitches, 2 jumps in a row, a stitch, a jump and a stitch, then a jump at the end.
    plan.jump(at(1.0), top);
    plan.stitch(at(1.0), top);
    plan.stitch(at(2.0), top);
    plan.jump(at(5.0), top);
    plan.jump(at(9.0), top);
    plan.stitch(at(9.0), top);
    plan.jump(at(12.0), top);
    plan.stitch(at(12.0), top);
    plan.jump(at(20.0), top);
    let plan = plan.finish();
    assert_eq!(jumps_inside(&plan), 2);
    assert_eq!(plan.stats().jumps, 5);
}

/// The embroidery font, with characters that draw nothing as well: a soft hyphen, and a zero-width joiner when
/// `only` is set, in place of every glyph.
struct WithBlanks<'f>(Embroidery<'f>, bool);

impl Setter for WithBlanks<'_> {
    fn heights(&self) -> Result<[f64; 2], Diagnostic> {
        self.0.heights()
    }
    fn characters(&self, meter: &mut Meter) -> Result<Vec<String>, Exhausted> {
        let blanks = vec!["\u{ad}".to_string(), "\u{200d}".to_string()];
        if self.1 { Ok(blanks) } else { Ok([self.0.characters(meter)?, blanks].concat()) }
    }
    fn pairs(&self, characters: &[String], height: f64, meter: &mut Meter) -> Result<Vec<Pair>, Exhausted> {
        self.0.pairs(characters, height, meter)
    }
    fn set(&self, text: &str, height: f64, budget: &Budget) -> Result<Set, Diagnostic> {
        if text.contains(['\u{ad}', '\u{200d}']) {
            return Err(unset("None of the text's characters sews.".to_string()));
        }
        self.0.set(text, height, budget)
    }
}

#[test]
fn diag_sc_w1130_characters_that_draw_nothing_are_left_out_and_not_counted() {
    let font = embroidery();
    let sample = sample(&WithBlanks(Embroidery(&font), false), &OnSheets::All, REFERENCE, &Budget::DEFAULT).unwrap();
    // They are neither measured nor refused: they aren't glyphs to sew.
    assert_eq!(sample.glyphs.len(), 8);
    assert!(
        sample
            .warnings
            .iter()
            .any(|w| w.code == Code::SampleLeftOut && w.message == "2 character(s) draw nothing and are left out of the sample: U+00AD U+200D.")
    );
    let none = sample_fails(&WithBlanks(Embroidery(&font), true));
    assert_eq!(none.code, Code::LetteringUnset);
    assert!(none.message.starts_with("None of the font's characters draws"));
}

fn sample_fails(font: &dyn Setter) -> Diagnostic {
    sample(font, &OnSheets::All, REFERENCE, &Budget::DEFAULT).unwrap_err()
}

fn measured(height: f64, types: &[&'static str], counts: [usize; 4], said: &[Code]) -> Measured {
    let [stitches, jumps, trims, jumps_inside] = counts;
    Measured {
        glyph: "g".to_string(),
        height,
        stitch_types: types.to_vec(),
        stitches,
        jumps,
        trims,
        jumps_inside,
        diagnostics: said.iter().map(|code| Diagnostic::new(*code, "said")).collect(),
        refused: stitches == 0,
    }
}

#[test]
fn req_font_044_totals_add_each_field_of_the_glyphs_at_their_height() {
    let glyphs = [
        measured(6.0, &["running_stitch", "satin_column"], [10, 3, 1, 2], &[Code::SampleLeftOut, Code::GlyphPartCut]),
        measured(6.0, &["satin_column"], [7, 2, 2, 1], &[Code::SampleLeftOut]),
        measured(6.0, &[], [0, 0, 0, 0], &[Code::NothingToStitch]),
        measured(25.0, &["tatami_fill"], [100, 5, 3, 0], &[]),
    ];
    let [small, large] = totals(&glyphs, &[6.0, 25.0]).try_into().unwrap();
    assert_eq!((small.height, small.glyphs, small.refused, small.mixed), (6.0, 3, 1, 1));
    assert_eq!((small.stitches, small.jumps, small.trims, small.jumps_inside, small.jumped), (17, 5, 3, 3, 2));
    let types: Vec<(&str, usize)> = small.stitch_types.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    assert_eq!(types, [("running_stitch", 1), ("satin_column", 2)]);
    // Warnings and errors by code: a note isn't counted.
    let said: Vec<(&str, usize)> = small.said.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    assert_eq!(said, [("SC-E0010", 1), ("SC-W1130", 2)]);
    assert_eq!((large.glyphs, large.refused, large.mixed, large.stitches, large.jumped), (1, 0, 0, 100, 0));
}

#[test]
fn diag_sc_w1130_a_font_of_more_characters_than_a_sample_sews_is_cut() {
    let mut warnings = Vec::new();
    let mut most: Vec<String> = (0..MOST_CHARACTERS).map(|n| n.to_string()).collect();
    capped(&mut most, &mut warnings);
    assert_eq!((most.len(), warnings.len()), (MOST_CHARACTERS, 0));
    let mut more: Vec<String> = (0..=MOST_CHARACTERS).map(|n| n.to_string()).collect();
    capped(&mut more, &mut warnings);
    assert_eq!(more.len(), MOST_CHARACTERS);
    assert_eq!(
        warnings[0].message,
        "The font has 1025 characters, and its sample sews and measures the first 1024, in the order of their code points."
    );
}

#[test]
fn req_font_044_a_glyph_is_planned_on_the_hoops_centre() {
    // At capitals 100 mm tall the word font's V is 78 mm wide: from its origin it would reach past the
    // reference hoop's right edge and its top, and on the hoop's centre it sews.
    let font = word();
    let v = measure(&FontFile { font: &font, name: "word", heights: [6.0, 25.0] }, "V", 100.0, REFERENCE, &Budget::DEFAULT);
    assert!(!v.refused && v.stitches > 0, "{:?}", v.diagnostics);
}

#[test]
fn req_font_043_rows_wrap_and_say_what_setting_them_said_once() {
    let sample = file_sample([6.0, 25.0]);
    // The capitals' pangram's rows each say which of their characters the font lacks, each message once.
    let lacking: Vec<&str> = sample.warnings.iter().filter(|w| w.code == Code::CharacterNotInFont).map(|w| w.message.as_str()).collect();
    assert!(!lacking.is_empty());
    let mut once = lacking.clone();
    once.dedup();
    assert_eq!(once, lacking);
    // The glyphs at 25 mm wrap onto 2 rows, none left out.
    let rows: Vec<&str> = sample.sheets[0].rows.iter().filter(|r| r.part == Part::Glyphs && r.height == 25.0).map(|r| r.text.as_str()).collect();
    assert_eq!(rows.concat().replace(' ', ""), "AELOVY\u{c1}\u{301}");
    assert_eq!(rows.len(), 2);
}

/// A row of one rectangle `height` mm tall and 20 mm wide, its top-left corner at (`x`, `y`).
fn rect_row(id: &str, (x, y): (f64, f64), height: f64) -> RowSet {
    use stitchcraft_core::units::Point;
    use stitchcraft_engine::design::{FillRule, Hints, Path, Segment, Shape, Subpath};
    let p = |px: f64, py: f64| Point::new(px, py).unwrap();
    let path = Path {
        subpaths: vec![Subpath {
            start: p(x, y),
            segments: vec![Segment::Line(p(x + 20.0, y)), Segment::Line(p(x + 20.0, y + height)), Segment::Line(p(x, y + height))],
            closed: true,
        }],
    };
    let element = Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape: Shape::Fill { path, rule: FillRule::NonZero, gradient: None },
        thread: crate::lettering::glyphs::THREAD,
        params: stitchcraft_params::ParamSet::default(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    };
    RowSet { row: Row { part: Part::Glyphs, height, text: id.to_string() }, design: Design::new(vec![element], DesignSettings::default()).unwrap() }
}

#[test]
fn req_font_043_rows_stack_a_gap_apart_and_go_onto_a_new_sheet_when_they_dont_fit() {
    let room = [124.0, 174.0];
    // 10 mm, the gap and 161 mm fill the room exactly: one sheet. A millimetre more needs 2.
    let mut warnings = Vec::new();
    let one = stacked(vec![rect_row("a", (7.0, 5.0), 10.0), rect_row("b", (-3.0, -20.0), 161.0)], room, &mut warnings).unwrap();
    assert_eq!(one.len(), 1);
    let two = stacked(vec![rect_row("a", (7.0, 5.0), 10.0), rect_row("b", (-3.0, -20.0), 162.0)], room, &mut warnings).unwrap();
    assert_eq!(two.len(), 2);
    assert!(warnings.is_empty());
    // The rows' left edges line up, and the second starts the gap below the first's bottom.
    let ys: Vec<(f64, f64, f64)> = one[0]
        .design
        .elements()
        .iter()
        .map(|e| {
            let b = Design::new(vec![e.clone()], DesignSettings::default()).unwrap().bounds().unwrap();
            (b.min().x(), b.min().y(), b.max().y())
        })
        .collect();
    assert_eq!(ys[0].0, ys[1].0);
    assert_eq!(ys[1].1 - ys[0].2, GAP);
    assert_eq!(one[0].design.elements()[1].id.as_str(), "r1-b");
    // A row as tall as the room sews, and a taller one is left out.
    let tall = stacked(vec![rect_row("c", (0.0, 0.0), 174.0), rect_row("d", (0.0, 0.0), 175.0)], room, &mut warnings).unwrap();
    assert_eq!(tall.iter().flat_map(|s| &s.rows).map(|r| r.text.as_str()).collect::<Vec<_>>(), ["c"]);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].message.starts_with("The row `d` is left out"));
}

#[test]
fn req_font_046_the_sheets_sew_basic_latin_by_default_and_the_report_every_glyph() {
    let font = word();
    let file = FontFile { font: &font, name: "word", heights: [6.0, 25.0] };
    let latin = sample(&file, &OnSheets::default(), REFERENCE, &Budget::DEFAULT).unwrap();
    // The report measures all 8 glyphs at both heights, and the sheets sew the 6 of Basic Latin.
    assert_eq!(latin.glyphs.len(), 16);
    assert_eq!(latin.on_sheets, ["A", "E", "L", "O", "V", "Y"]);
    let rows: Vec<&str> = latin.sheets.iter().flat_map(|s| &s.rows).filter(|r| r.part == Part::Glyphs).map(|r| r.text.as_str()).collect();
    assert!(rows.iter().all(|r| !r.contains(['\u{c1}', '\u{301}'])), "{rows:?}");
    let said = "The sheets sew 6 of the font's 8 glyphs, those of Basic Latin, U+0020 to U+007E. `stitch font sample --all-glyphs` sews every \
                one, and `--characters TEXT` the ones you name. The report measures every glyph.";
    assert!(latin.warnings.iter().any(|w| w.code == Code::SampleLeftOut && w.message == said), "{:?}", latin.warnings);
    // Every glyph: no such warning, and the same measures.
    let all = sample(&file, &OnSheets::All, REFERENCE, &Budget::DEFAULT).unwrap();
    assert_eq!(all.on_sheets.len(), 8);
    assert_eq!(all.glyphs, latin.glyphs);
    assert!(!all.warnings.iter().any(|w| w.message.starts_with("The sheets sew")));
    // Characters named, each once, those the font lacks said.
    let named = sample(&file, &OnSheets::Named("V\u{c1} xV".to_string()), REFERENCE, &Budget::DEFAULT).unwrap();
    assert_eq!(named.on_sheets, ["V", "\u{c1}"]);
    assert!(named.warnings.iter().any(|w| w.message == "1 of the characters named aren't glyphs of the font, and aren't sewn: x."));
    assert!(named.warnings.iter().any(|w| w.message.starts_with("The sheets sew 2 of the font's 8 glyphs, the characters named.")));
    // The edges of Basic Latin: `~` is in it, and what lies past it isn't.
    let mut warnings = Vec::new();
    let given: Vec<String> = ["!", "~", "\u{7f}", "\u{a1}"].map(String::from).to_vec();
    assert_eq!(chosen(&given, &OnSheets::BasicLatin, &mut warnings), ["!", "~"]);
    assert_eq!((ALL_GLYPHS.default, CHARACTERS.default), ("false", ""));
}

#[test]
fn req_font_044_a_glyph_is_digitized_and_planned_where_it_is_centred_on_the_hoop() {
    // The report gives what the glyph sews on the hoop's centre, as `stitch lettering` sews a text placed
    // there. A glyph sews the same wherever it stands (`REQ-FONT-047`): moved, it sews as many stitches.
    let font = word();
    let file = FontFile { font: &font, name: "word", heights: [6.0, 25.0] };
    let mut moved = 0;
    for (glyph, height) in [("A", 6.0), ("A", 6.75), ("V", 9.75), ("\u{c1}", 6.75)] {
        let measured = measure(&file, glyph, height, REFERENCE, &Budget::DEFAULT);
        let design = file.set(glyph, height, &Budget::DEFAULT).unwrap().design;
        let centre = design.bounds().unwrap().center();
        let centred = design.moved([-centre.x(), -centre.y()]).unwrap();
        let plan = stitchcraft_engine::plan(&centred, REFERENCE, &Budget::DEFAULT).plan.unwrap();
        assert_eq!((measured.stitches, measured.jumps_inside), (plan.stats().stitches, jumps_inside(&plan)), "{glyph} at {height} mm");
        let there = stitchcraft_engine::plan(&design, REFERENCE, &Budget::DEFAULT).plan.unwrap();
        moved += usize::from(there.stats().stitches != plan.stats().stitches);
    }
    assert_eq!(moved, 0);
}

#[test]
fn req_font_044_a_glyph_that_says_an_error_is_refused_though_it_has_stitches() {
    // A glyph of a run and a satin column whose rails have no length: the run sews, and the column says
    // `SC-E0201`, which `stitch lettering` writes nothing for.
    let layer = r#"<g inkscape:groupmode="layer" inkscape:label="GlyphLayer-e" style="display:none"><path id="pr" d="M 5,60 L 5,70" style="fill:none;stroke:#000000;stroke-width:0.4"/><path id="ps" d="M 1,60 L 1,60 M 2,60 L 2,60" style="fill:none;stroke:#000000;stroke-width:0.4" inkstitch:satin_column="True"/></g>"#;
    let json = format!(
        r#"{{"name": "T", "size": 10, "min_scale": 0.5, "max_scale": 2, "auto_satin": false, "horiz_adv_x_default": {}}}"#,
        5.0 / MM_PER_SVG_PX
    );
    let file = format!(
        r#"{ROOT}<sodipodi:namedview id="base"><sodipodi:guide position="0,30" orientation="0,1" inkscape:label="baseline"/></sodipodi:namedview>{layer}</svg>"#
    );
    let font = crate::font::read("t", &[("font.json", json.as_bytes()), ("ltr.svg", file.as_bytes())], &Budget::DEFAULT).unwrap();
    let e = measure(&Embroidery(&font), "e", 10.0, REFERENCE, &Budget::DEFAULT);
    assert!(e.stitches > 0 && e.diagnostics.iter().any(|d| d.severity() == Severity::Error), "{e:?}");
    assert!(e.refused);
}

#[test]
fn req_font_044_a_glyph_is_measured_centred_up_and_down_too() {
    // The report takes the letters font's s and i centred, and moved up or down they sew the same, since a
    // glyph sews the same wherever it stands (`REQ-FONT-047`): before M15.15 they sewed other stitches.
    let font = OutlineFont::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let file = FontFile { font: &font, name: "letters", heights: [6.0, 25.0] };
    for (glyph, height) in [("s", 14.5), ("i", 8.0)] {
        let measured = measure(&file, glyph, height, REFERENCE, &Budget::DEFAULT);
        let design = file.set(glyph, height, &Budget::DEFAULT).unwrap().design;
        let centre = design.bounds().unwrap().center();
        let counts = |dy: f64| {
            let plan = stitchcraft_engine::plan(&design.moved([-centre.x(), dy]).unwrap(), REFERENCE, &Budget::DEFAULT).plan.unwrap();
            let stats = plan.stats();
            (stats.stitches, stats.jumps, stats.trims)
        };
        assert_eq!((measured.stitches, measured.jumps, measured.trims), counts(-centre.y()), "{glyph} at {height} mm");
        assert_eq!(counts(-centre.y()), counts(centre.y()), "{glyph} at {height} mm");
    }
}
