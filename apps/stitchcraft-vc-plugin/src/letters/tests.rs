//! Tests of the Letters generator, in a font of 2 letters drawn here: no embroidery font is in this repository.

use serde_json::json;
use stitchcraft_vectorcraft::lettering::{BuiltIn, Folder};

use super::*;
use crate::manifest::{letters, validate};

const SETTINGS: &[u8] =
    br#"{"name": "Test Font", "size": 10, "min_scale": 0.5, "max_scale": 2, "leading": 14, "letter_spacing": 1, "word_spacing": 5, "auto_satin": false}"#;
/// `H`, a satin column down and one across, and `i`, a running stitch.
const GLYPHS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" xmlns:inkstitch="http://inkstitch.org/namespace" width="100mm" height="100mm" viewBox="0 0 100 100"><sodipodi:namedview id="base"><sodipodi:guide position="0,40" orientation="0,1" inkscape:label="baseline"/></sodipodi:namedview><g inkscape:groupmode="layer" inkscape:label="GlyphLayer-H"><path id="h1" inkstitch:satin_column="True" d="M 0,50 L 0,60 M 2,50 L 2,60" style="fill:none;stroke:#000000;stroke-width:0.3"/></g><g inkscape:groupmode="layer" inkscape:label="GlyphLayer-x"><path id="x1" inkstitch:row_spacing_mm="0.3" inkstitch:running_stitch_length_mm="1.5" d="M 0,50 L 5,60" style="fill:none;stroke:#000000;stroke-width:0.4"/><path id="x2" inkstitch:row_spacing_mm="0.3" inkstitch:running_stitch_length_mm="1.5" d="M 0,50 L 5,50 L 5,60 Z" style="fill:#000000;stroke:none"/><path id="x3" inkstitch:row_spacing_mm="0.35" inkstitch:running_stitch_length_mm="1.5" d="M 6,50 L 9,50 L 9,60 Z" style="fill:#000000;stroke:none"/></g><g inkscape:groupmode="layer" inkscape:label="GlyphLayer-i"><path id="i1" d="M 1,53 L 1,60" style="fill:none;stroke:#000000;stroke-width:0.4"/></g></svg>"#;
const FILES: [(&str, &[u8]); 2] = [("font.json", SETTINGS), ("ltr.svg", GLYPHS.as_bytes())];
const FOLDERS: [Folder; 1] = [Folder::whole("test", &FILES)];

/// What the generator draws for the dialog's defaults in the test font with `set` over them.
fn made(set: &Value) -> Result<Vec<Value>, Diagnostic> {
    let mut given: Value = letters().params.iter().map(|(key, param)| ((*key).to_string(), param.schema.default_value())).collect();
    (given["text"], given["font"]) = (json!("Hi"), json!("test"));
    // VectorCraft gives a colour as a paint holds one.
    given["color"] = json!({"model": "rgb", "r": 0.0, "g": 0.0, "b": 0.0});
    for (key, value) in set.as_object().unwrap() {
        given[key] = value.clone();
    }
    let objects = drawn(&given, &mut BuiltIn::new(&FOLDERS))?;
    let out: Value = serde_json::from_slice(&filter::output(&objects).unwrap()).unwrap();
    Ok(out["objects"].as_array().unwrap().clone())
}

/// The first anchor of `object`, in millimetres.
fn starts(object: &Value) -> [f64; 2] {
    let point = &object["path"]["subpaths"][0]["anchors"][0]["p"];
    [0, 1].map(|axis| point[axis].as_f64().unwrap() * stitchcraft_core::units::MM_PER_POINT)
}

#[test]
fn req_vc_049_each_part_of_a_letter_is_an_object_with_its_effect() {
    let drawn = made(&json!({})).unwrap();
    let effects: Vec<&str> = drawn.iter().map(|object| object["effects"][0]["id"].as_str().unwrap()).collect();
    assert_eq!(effects, ["plugin.dev.stitchcraft.satin", "plugin.dev.stitchcraft.stroke"]);
    // New objects, as a generator's have to be, and the first line stands on its baseline.
    assert!(drawn.iter().all(|object| object.get("id").is_none()));
    assert!((starts(&drawn[0])[1] - 30.0).abs() < 0.01, "{:?}", starts(&drawn[0]));
}

#[test]
fn req_vc_049_the_letters_take_the_thread_the_size_and_the_lines_asked_for() {
    let red = made(&json!({"color": {"model": "rgb", "r": 1.0, "g": 0.0, "b": 0.0}})).unwrap();
    assert!(red.iter().all(|object| object["strokes"][0]["paint"]["color"]["r"] == 1.0), "{red:?}");
    // Twice the size is twice as tall over the same baseline.
    assert!((starts(&made(&json!({"scale": 200})).unwrap()[0])[1] - 20.0).abs() < 0.01);
    // A line of its own is the leading further down, 14 CSS pixels, and an empty one between 2 keeps its place.
    let lines = made(&json!({"line_3": "H"})).unwrap();
    assert_eq!(lines.len(), 3);
    assert!((starts(&lines[2])[1] - starts(&lines[0])[1] - 28.0 * 25.4 / 96.0).abs() < 0.01, "{:?}", starts(&lines[2]));
}

#[test]
fn req_vc_049_the_letters_stand_on_the_page_however_they_are_aligned() {
    let left = |set: Value| made(&set).unwrap().iter().map(|object| starts(object)[0]).fold(f64::INFINITY, f64::min);
    for align in ["left", "center", "right"] {
        assert!(
            (left(json!({"text": "HHH", "text_align": align})) - 10.0).abs() < 0.01,
            "{align}: {}",
            left(json!({"text": "HHH", "text_align": align}))
        );
    }
    // Letters too tall for the first line's place stand lower. The test font isn't sewn so tall, so the bounds are made up.
    let bounds = |top: f64| Rect::around([Point::new(-4.0, top).unwrap(), Point::new(9.0, 1.0).unwrap()]);
    assert_eq!([stand(bounds(-30.0)), stand(bounds(-31.0)), stand(None)], [[14.0, 40.0], [14.0, 41.0], [10.0, 40.0]]);
}

#[test]
fn req_vc_049_each_part_keeps_the_settings_of_its_own_stitch() {
    // A line and an area that carry the same settings, and a second area with another of its own.
    let drawn = made(&json!({"text": "x"})).unwrap();
    let of = |at: usize, key: &str| drawn[at]["effects"][0]["params"][key].as_f64();
    assert_eq!([0, 1, 2].map(|at| of(at, "row_spacing_mm")), [None, Some(0.3), Some(0.35)]);
    assert_eq!(of(0, "running_stitch_length_mm"), Some(1.5));
}

#[test]
fn req_vc_049_the_letters_bend() {
    let (straight, bent) = (made(&json!({})).unwrap(), made(&json!({"bend": 120})).unwrap());
    assert_eq!(straight.len(), bent.len());
    assert!(starts(&bent[0])[1] > starts(&straight[0])[1] + 0.1, "the first letter hangs lower: {:?}", starts(&bent[0]));
}

#[test]
fn req_vc_049_what_would_be_left_out_or_sewn_otherwise_draws_nothing() {
    let refused = |set: Value| made(&set).unwrap_err();
    assert_eq!(refused(json!({"text": "Hiz"})).code, Code::CharacterNotInFont);
    assert_eq!(refused(json!({"scale": 900})).code, Code::LetteringScaleOutOfRange);
    assert_eq!(refused(json!({"text": "  "})).code, Code::LetteringUnset);
    let other = refused(json!({"font": "none such"}));
    assert!(other.message.contains("\u{201c}none such\u{201d} is not here. The fonts here are Test Font (`test`)."), "{}", other.message);
    // VectorCraft shows the reason as the plug-in's error.
    let out: Value = serde_json::from_slice(&run(br#"{"objects": []}"#, br#"{"font": "none such"}"#).unwrap()).unwrap();
    assert!(out["error"].as_str().is_some_and(|error| error.starts_with("error SC-E1108")), "{out}");
    assert_eq!(run(b"", b"{"), Err(RunError::BadInput));
}

#[test]
fn req_vc_049_the_generator_s_manifest_is_one_vectorcraft_accepts() {
    let manifest = letters();
    assert_eq!(validate(&serde_json::to_vec(&manifest).unwrap()), Ok(()));
    assert_eq!((manifest.id.as_str(), manifest.kind), ("dev.stitchcraft.letters", "generator"));
    // Its settings are the Lettering effect's, so that a text sews the same by either.
    let effect: Vec<&str> = crate::lettering::options().into_iter().map(|(key, _)| key).collect();
    let its: Vec<&str> = manifest.params.iter().map(|(key, _)| *key).collect();
    assert!(effect.iter().all(|key| its.contains(key)));
    assert_eq!(its[..6], ["text", "line_2", "line_3", "listed_font", "color", "bend"]);
}

#[test]
fn req_vc_049_a_font_sewn_small_opens_at_a_size_it_sews_at() {
    let small: Vec<(&str, &[u8])> =
        vec![("font.json", br#"{"name": "Small", "size": 10, "min_scale": 0.2, "max_scale": 0.5, "auto_satin": false}"#), FILES[1]];
    let folders = [Folder::whole("small", small.leak())];
    let drawn = |scale: Value| drawn(&json!({"text": "H", "font": "small", "scale": scale}), &mut BuiltIn::new(folders.to_vec().leak()));
    // 10 mm of letter at half its size.
    let top = |out: &[Out]| starts(&serde_json::from_slice::<Value>(&filter::output(out).unwrap()).unwrap()["objects"][0])[1];
    assert!((top(&drawn(json!(100)).unwrap()) - 35.0).abs() < 0.01);
    assert_eq!(drawn(json!(90)).unwrap_err().code, Code::LetteringScaleOutOfRange);
}

#[test]
fn req_vc_049_the_effects_hold_each_setting_of_the_fonts_listed_but_those_named() {
    if crate::fonts::FONTS.is_empty() {
        eprintln!("skipped: no font is built in (STITCHCRAFT_FONTS_DIR is not set)");
        return;
    }
    let mut lost: std::collections::BTreeSet<&(&str, &str)> = std::collections::BTreeSet::new();
    for folder in crate::fonts::FONTS {
        let font = crate::fonts::built_in().font(folder.name, &stitchcraft_core::Budget::DEFAULT).unwrap().unwrap();
        for glyph in font.variants.iter().flat_map(|variant| variant.glyphs.values()) {
            for element in glyph.design.elements() {
                let kept = Element { params: of_its_stitch(element, &glyph.design.settings), ..element.clone() };
                assert!(object(&kept, &glyph.design.settings, &mut Made::default()).is_ok(), "{} {}: {:?}", folder.name, glyph.name, kept.params);
                lost.extend(LOST.iter().filter(|(key, text)| element.params.get(key) == Some(text)));
            }
        }
    }
    assert_eq!(lost.len(), LOST.len(), "one of them is in no font any more: {lost:?}");
}
