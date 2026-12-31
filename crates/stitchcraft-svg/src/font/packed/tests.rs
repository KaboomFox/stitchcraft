//! Tests of packed fonts, in a font drawn here: the fonts built into the plug-ins are compared with their folders where they are built in
//! (`apps/stitchcraft-vc-plugin/src/fonts.rs`).

use stitchcraft_core::Code;

use super::*;
use crate::font::{SETTINGS, read_for};

const SVG: &str = r##"<?xml version="1.0"?>
<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" width="100mm" height="100mm" viewBox="0 0 100 100">
  <path id="note" d="M 0,0 L 9,9"/>
  <g inkscape:label="GlyphLayer-A" style="display:none"><path id="a" d="M 1,50 L 5,60" style="fill:none;stroke:#000000"/></g>
  <sodipodi:namedview id="base"><sodipodi:guide position="0,40" orientation="0,1" inkscape:label="baseline"/></sodipodi:namedview>
  <g inkscape:label="GlyphLayer-b"><path id="b" xmlns:inkstitch="http://inkstitch.org/namespace" inkstitch:running_stitch_length_mm="1.5" d="M 1,50 L 8,60" style="fill:none;stroke:#000000"/></g>
  <defs><font id="face"/></defs>
  <metadata><inkstitch:min_stitch_len_mm xmlns:inkstitch="http://inkstitch.org/namespace">0.25</inkstitch:min_stitch_len_mm><inkstitch:collapse_len_mm xmlns:inkstitch="http://inkstitch.org/namespace">5</inkstitch:collapse_len_mm><inkstitch:min_satin_stroke_width_mm xmlns:inkstitch="http://inkstitch.org/namespace">2</inkstitch:min_satin_stroke_width_mm></metadata>
  <g inkscape:label="GlyphLayer-o"><path id="o" d="M 1,50 C 1,40 9,40 9,50 Q 9,60 5,60 Z M 4,50 L 6,50 L 5,52 Z" style="fill:#0a55a3;fill-rule:evenodd"/><path id="o2" d="M 1,50 L 8,60" style="fill:none;stroke:#ff0000;stroke-linecap:round;stroke-linejoin:bevel"/><path id="o3" d="M 1,50 L 8,60" style="fill:none;stroke:#ff0000;stroke-linecap:square;stroke-linejoin:round"/></g>
  <g inkscape:label="GlyphLayer-�"><path id="none" d="M 1,50 L 3,60" style="fill:none;stroke:#000000"/></g>
</svg>
"##;
const JSON: &str = "\u{FEFF}{\"name\": \"Test\", \"kerning_pairs\": {\"A b\": 3.5, \"b A\": 2, \" A\": 1, \"bb\": 4}, \"size\": 10}";

/// The files of `svg` and [`JSON`] packed, for as long as the test runs.
fn packed(svg: &str) -> Packed {
    let held = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
    let (mut all, mut labels) = (Vec::new(), Vec::new());
    for (label, glyph) in glyphs("test", "ltr.svg", svg.as_bytes(), &Budget::DEFAULT).unwrap() {
        let from = all.len();
        all.extend(glyph);
        labels.push(((held(label.clone()), held(name_of(&label))), from, all.len()));
    }
    let apart = settings(JSON.as_bytes()).unwrap();
    let names: Vec<Label> = apart.labels.into_iter().map(|label| (held(label.clone()), held(name_of(&label)))).collect();
    Packed {
        files: Box::leak(Box::new([(SETTINGS, held(apart.json).as_bytes())])),
        glyph_files: Box::leak(Box::new([GlyphFile { path: "ltr.svg", glyphs: all.leak(), labels: labels.leak() }])),
        labels: names.leak(),
        pairs: apart.pairs.leak(),
    }
}

/// The font as its folder has it, for `text` or whole.
fn folder(svg: &str, text: Option<&str>) -> Font {
    let files = [(SETTINGS, JSON.as_bytes()), ("ltr.svg", svg.as_bytes())];
    text.map_or_else(|| super::super::read("test", &files, &Budget::DEFAULT), |text| read_for("test", &files, text, &Budget::DEFAULT)).unwrap()
}

/// `font` read for `text` or whole.
fn of(font: &Packed, text: Option<&str>) -> Font {
    read("test", font, text, &Budget::DEFAULT).unwrap()
}

#[test]
fn req_font_075_a_packed_font_reads_as_its_folder() {
    let whole = of(&packed(SVG), None);
    assert_eq!(whole, folder(SVG, None));
    assert_eq!((whole.variants[0].glyphs.len(), whole.settings.kerning_pairs.len()), (4, 4));
    assert!(whole.variants[0].glyphs.values().all(|glyph| glyph.design.settings.min_stitch_len.map(Mm::get) == Some(0.25)));
}

#[test]
fn req_font_075_what_was_said_of_a_glyph_is_kept_with_it() {
    let whole = folder(SVG, None);
    let glyph = &whole.variants[0].glyphs["b"];
    let said = |said: Diagnostic| Glyph { warnings: vec![said], ..glyph.clone() };
    let plain = Diagnostic::new(Code::CharacterNotInFont, "Said.");
    let more = plain.clone().with_element(ElementId::new("b").unwrap()).with_fix(Fix::Hint("Do.".into()));
    for glyph in [said(plain), said(more)] {
        let bytes = written(&glyph).unwrap();
        assert_eq!(Bytes(&bytes).glyph(glyph.name.clone(), &glyph.label, &glyph.file, &mut Vec::new()), Some(glyph));
    }
}

#[test]
fn req_font_075_a_text_reads_its_own_glyphs_and_their_pairs() {
    let font = packed(SVG);
    let (here, there) = (of(&font, Some("a")), folder(SVG, Some("a")));
    // The letter in either case, and the glyph that stands for a character the font hasn't.
    assert_eq!(here.variants, there.variants);
    assert_eq!(here.variants[0].glyphs.keys().collect::<Vec<_>>(), ["A", "�"]);
    assert_eq!(here.settings.kerning_pairs.keys().collect::<Vec<_>>(), [" A"]);
    // Every pair of the text's own letters is there.
    assert_eq!(of(&font, Some("Ab")).settings, folder(SVG, Some("Ab")).settings);
}

#[test]
fn req_font_075_what_the_form_does_not_hold_is_not_packed() {
    let packs = |svg: &str| glyphs("test", "ltr.svg", svg.as_bytes(), &Budget::DEFAULT).is_some();
    assert!(packs(SVG));
    let clip = "<clipPath id=\"half\"><path d=\"M 0,0 H 5 V 90 H 0 Z\"/></clipPath>";
    let cases = [
        ("no baseline, which is said", SVG.replace("\"baseline\"", "\"cap\"")),
        ("a glyph without a path, which is said", SVG.replace("d=\"M 1,50 L 8,60\"", "")),
        ("a clip", SVG.replace("<defs>", &format!("<defs>{clip}")).replace("<path id=\"o\"", "<path id=\"o\" clip-path=\"url(#half)\"")),
        ("no SVG", "<svg><g></svg>".to_string()),
    ];
    for (what, svg) in cases {
        assert!(svg != SVG && !packs(&svg), "{what}");
    }
    for json in ["[]", "{", "{\"kerning_pairs\": 3}", "{\"kerning_pairs\": {\"a b\": \"wide\"}}"] {
        assert_eq!(settings(json.as_bytes()), None, "{json}");
    }
    // Settings without kerning have no pairs.
    assert!(settings(b"{\"size\":10}").unwrap().pairs.is_empty());
}

#[test]
fn req_font_075_glyphs_and_pairs_cut_short_are_refused() {
    let font = packed(SVG);
    // The pairs are in groups by their first glyph, and may only end with one: 6 bytes and 10 for each of its pairs.
    let whole = [0, 16, 32, 48];
    assert_eq!(font.pairs.len(), 64);
    for length in 0..font.pairs.len() {
        let short = Packed { pairs: &font.pairs[..length], ..font };
        assert_eq!(read("test", &short, None, &Budget::DEFAULT).is_ok(), whole.contains(&length), "{length}");
    }
    let [file] = font.glyph_files else { panic!("one file") };
    for length in 0..file.glyphs.len() {
        let short = GlyphFile { glyphs: &file.glyphs[..length], ..*file };
        let font = Packed { glyph_files: Box::leak(Box::new([short])), ..font };
        let refused = read("test", &font, None, &Budget::DEFAULT).unwrap_err();
        assert_eq!(refused.code, Code::FontUnreadable, "{length}");
    }
}
