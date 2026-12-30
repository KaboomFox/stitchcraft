//! Test Sheet (`REQ-VC-015`): each sheet drawn as a design, drawn into a document as VectorCraft keeps
//! what the filter gives back, sews as the sheet's design moved.

use serde_json::{Value, json};
use stitchcraft_core::Budget;
use stitchcraft_params::Family;

use super::*;
use crate::manifest::{BudgetClass, testsheet, validate};
use crate::testing::{document, kept, planned, sewn};

/// The parameters VectorCraft passes the filter for `sheet`, with `context`.
fn params(sheet: &str, context: &Value) -> Vec<u8> {
    serde_json::to_vec(&json!({"sheet": sheet, "_context": context})).unwrap()
}

/// What VectorCraft 0.16 and later tell a filter of a new Letter-sized document.
fn letter() -> Value {
    json!({"mode": "filter", "bounds": null, "artboard": [0, 0, 612, 792], "documentData": null})
}

/// What the filter gives back for `sheet`, given the selected `objects` and `context`.
fn ran(sheet: &str, objects: &Value, context: &Value) -> Value {
    let input = serde_json::to_vec(&json!({ "objects": objects })).unwrap();
    serde_json::from_slice(&run(&input, &params(sheet, context)).unwrap()).unwrap()
}

/// The document VectorCraft keeps of the objects `out` the filter drew: each new, above the one before.
fn drawn(out: &Value) -> Vec<u8> {
    let objects = out["objects"].as_array().unwrap_or_else(|| panic!("nothing drawn: {out}"));
    document(&objects.iter().enumerate().map(|(k, object)| kept(object, 10 + k as u64)).collect::<Vec<_>>())
}

#[test]
fn req_vc_015_each_sheet_drawn_sews_as_its_design_moved_to_the_artboard() {
    let mut drawn_sheets = Vec::new();
    let mut kinds = Vec::new();
    for sheet in sheets() {
        let out = ran(sheet.id, &json!([]), &letter());
        // Each element a path, or a compound path when it has more than one subpath.
        for object in out["objects"].as_array().unwrap_or_else(|| panic!("{}: {out}", sheet.id)) {
            let subpaths = object["path"]["subpaths"].as_array().unwrap().len();
            kinds.push((subpaths > 1, object["type"].as_str().unwrap().to_string()));
        }
        let document = drawn(&out);
        // As `stitch export` sews the document, and as the engine sews the sheet's design, moved by whole
        // millimetres to the middle of the Letter page, 107.95 mm across and 139.7 mm down, or TS-17A by whole
        // multiples of 6 mm, which keep its crosses' cells.
        let moved = placed(sheet, Point::new(107.95, 139.7).ok()).unwrap();
        assert_eq!(sewn(&document), planned(&moved), "{}", sheet.id);
        let read = stitchcraft_vectorcraft::read(&document, &Budget::DEFAULT).unwrap().design;
        let middle = read.bounds().unwrap().center();
        let near = sheet.step() / 2.0;
        assert!((middle.x() - 107.95).abs() <= near && (middle.y() - 139.7).abs() <= near, "{}: {middle:?}", sheet.id);
        let start = sheet.design().unwrap().unwrap().bounds().unwrap().center();
        let moved_by = [middle.x() - start.x(), middle.y() - start.y()].map(|d| d / sheet.step());
        assert!(moved_by.iter().all(|d| (d - d.round()).abs() < 1e-6), "{}: {moved_by:?}", sheet.id);
        // Each element an object of its family, named by its id.
        let ids: Vec<&str> = read.elements().iter().map(|e| e.id.as_str().rsplit(':').next().unwrap_or_default()).collect();
        let families: Vec<&str> = moved.elements().iter().map(|e| stitch_type_of(e, &moved.settings).unwrap().family().id()).collect();
        assert_eq!(ids, families, "{}", sheet.id);
        drawn_sheets.push(sheet.id);
    }
    assert_eq!(
        drawn_sheets,
        [
            "TS-02B", "TS-03", "TS-04", "TS-05", "TS-06", "TS-07", "TS-08", "TS-09", "TS-11A", "TS-11B", "TS-13A", "TS-13B", "TS-13C", "TS-13D",
            "TS-13E", "TS-13F", "TS-17A"
        ]
    );
    // The sheets draw both.
    assert!(kinds.iter().all(|(several, kind)| kind == if *several { "compound" } else { "path" }), "{kinds:?}");
    assert!(kinds.iter().any(|(several, _)| *several) && kinds.iter().any(|(several, _)| !several), "{kinds:?}");
}

#[test]
fn req_vc_015_without_an_artboard_a_sheet_is_drawn_where_stitch_testsheet_draws_it() {
    let sheet = sheets().find(|sheet| sheet.id == "TS-05").unwrap();
    let context = json!({"mode": "filter", "bounds": null, "artboard": null, "documentData": {"kept": true}});
    let document = drawn(&ran(sheet.id, &json!([]), &context));
    assert_eq!(sewn(&document), planned(&sheet.design().unwrap().unwrap()));
}

#[test]
fn req_vc_015_the_objects_selected_stay_as_they_are_and_the_sheet_goes_above_them() {
    let selected = json!([{"id": 3, "type": "path", "path": {"subpaths": []}}, {"id": 8, "type": "compound", "path": {"subpaths": []}}]);
    let out = ran("TS-07", &selected, &letter());
    let objects = out["objects"].as_array().unwrap();
    assert_eq!(objects[..2], [json!({"id": 3}), json!({"id": 8})]);
    // Then the sheet's elements, each a new object, named by its id: a fill and its outline, 3 times over.
    let names: Vec<&str> = objects[2..].iter().map(|o| o["name"].as_str().unwrap()).collect();
    assert_eq!(names.len(), 6, "{names:?}");
    assert!(objects[2..].iter().all(|o| o.get("id").is_none() && o["name"].as_str().is_some_and(|name| name.starts_with("ts07:"))));
    let fill = &objects[2];
    assert_eq!((fill["fillRule"].as_str(), fill["strokes"].clone()), (Some("evenodd"), Value::Null));
    assert_eq!(fill["effects"][0]["id"], "plugin.dev.stitchcraft.fill");
}

#[test]
fn req_vc_015_a_record_holds_each_setting_as_its_dialog_row_takes_it() {
    let schemas = |family: Family| record_schemas(Module::Family(family));
    let set = |pairs: &[(&str, &str)]| pairs.iter().copied().collect::<ParamSet>();
    let held = record_params(
        Module::Family(Family::Stroke),
        &set(&[("running_stitch_length_mm", "2.5"), ("bean_stitch_repeats", "2"), ("trim_after", "true"), ("lock_start", "back_forth")]),
        &schemas(Family::Stroke),
    )
    .unwrap();
    assert_eq!(
        Value::Object(held),
        json!({"bean_stitch_repeats": 2, "lock_start": "back_forth", "running_stitch_length_mm": 2.5, "trim_after": true})
    );
    // A satin column's `satin_column` is its effect's to set. A new satin starts with the underlay of its width (`REQ-VC-044`), so one
    // that doesn't set that says it is off.
    let satin = |pairs: &[(&str, &str)]| Value::Object(record_params(Module::Family(Family::Satin), &set(pairs), &schemas(Family::Satin)).unwrap());
    assert_eq!(satin(&[("satin_column", "true")]), json!({"underlay_by_width": false}));
    assert_eq!(satin(&[("underlay_by_width", "true")]), json!({"underlay_by_width": true}));
    // A setting the effect doesn't declare, a value of another kind, and one out of its row's range: each
    // VectorCraft would drop, refuse or change.
    let refused = |pairs: &[(&str, &str)]| record_params(Module::Family(Family::Stroke), &set(pairs), &schemas(Family::Stroke)).unwrap_err();
    assert_eq!(refused(&[("row_spacing_mm", "0.3")]), "its setting `row_spacing_mm = 0.3` is no setting of its stroke effect's record");
    assert_eq!(
        refused(&[("running_stitch_length_mm", "long")]),
        "its setting `running_stitch_length_mm = long` is no value of its row in its stroke effect's record"
    );
    assert!(refused(&[("running_stitch_length_mm", "1000")]).contains("is no value of its row in"));
    // A value its row takes that doesn't read back as the setting, as from a row of another kind than the
    // setting's: the record would sew otherwise.
    let numbered = [("bean_stitch_repeats", Schema::Number { min: 0.0, max: 10.0, default: 0.0 })];
    assert_eq!(
        record_params(Module::Family(Family::Stroke), &set(&[("bean_stitch_repeats", "2.5")]), &numbered),
        Err("its setting `bean_stitch_repeats = 2.5` doesn't read back from its stroke effect's record".to_string())
    );
    // An automatic shape's settings of the rules are the Auto effect's, which declares no stitch's.
    let auto = record_schemas(Module::Auto);
    let rules = record_params(Module::Auto, &set(&[("auto_overlap_mm", "0.5"), ("auto_ignore_background", "false")]), &auto).unwrap();
    assert_eq!(Value::Object(rules), json!({"auto_ignore_background": false, "auto_overlap_mm": 0.5}));
    // A bound of the rules has no row in the dialog, so a sheet cannot record it.
    assert_eq!(
        record_params(Module::Auto, &set(&[("auto_min_area_mm2", "2.5")]), &auto),
        Err("its setting `auto_min_area_mm2 = 2.5` is no setting of its auto effect's record".to_string())
    );
    assert_eq!(
        record_params(Module::Auto, &set(&[("row_spacing_mm", "0.3")]), &auto),
        Err("its setting `row_spacing_mm = 0.3` is no setting of its auto effect's record".to_string())
    );
}

#[test]
fn diag_sc_e0813_before_0_16_the_test_sheet_is_not_drawn() {
    // A 0.15 with nothing selected gives what a 0.14 gives: no `documentData`.
    let out = ran("TS-03", &json!([]), &json!({"mode": "filter", "bounds": null, "artboard": [0, 0, 612, 792]}));
    let error = out["error"].as_str().unwrap();
    assert!(
        error.starts_with("error SC-E0813: This VectorCraft doesn't tell a filter") && error.ends_with("Update VectorCraft to 0.16 or later."),
        "{error}"
    );
    assert_eq!(out.as_object().map(|out| out.len()), Some(1), "only the error: {out}");
}

#[test]
fn diag_sc_e0817_a_sheet_that_would_reach_past_10_m_is_not_drawn() {
    // The middle of an artboard 9.99 m right of or below the origin: parts of the sheet would lie past 10 m
    // there, farther than StitchCraft stitches. At 9.63 m it is drawn.
    let artboard = |x0: f64, y0: f64| json!({"mode": "filter", "bounds": null, "artboard": [x0, y0, x0 + 612.0, y0 + 792.0], "documentData": null});
    let below = ran("TS-03", &json!([]), &artboard(0.0, 27_900.0));
    let out = ran("TS-03", &json!([]), &artboard(28_000.0, 0.0));
    assert_eq!(below, out);
    assert_eq!(
        out["error"],
        "error SC-E0817: The test sheet TS-03 wasn't drawn: in the middle of the artboard, parts of it would lie more than 10 m from \
         the document's origin, farther than StitchCraft stitches. Select an object on an artboard nearer the origin, or move the \
         artboard nearer it, and draw the sheet again."
    );
    assert_eq!(out.as_object().map(|out| out.len()), Some(1), "only the error: {out}");
    for near in [artboard(27_000.0, 0.0), artboard(0.0, 26_900.0)] {
        assert!(ran("TS-03", &json!([]), &near)["objects"].as_array().is_some_and(|objects| !objects.is_empty()));
    }
}

#[test]
fn a_sheet_the_dialog_does_not_offer_is_bad_input() {
    let input = serde_json::to_vec(&json!({"objects": []})).unwrap();
    for sheet in ["TS-01", "TS-10A", "TS-99", ""] {
        assert_eq!(run(&input, &params(sheet, &letter())), Err(RunError::BadInput), "{sheet}");
    }
    assert_eq!(run(&input, b"{"), Err(RunError::BadInput));
}

#[test]
fn req_vc_015_the_filter_s_manifest_offers_the_sheets_drawn_as_designs() {
    let manifest = testsheet();
    assert_eq!(validate(&serde_json::to_vec(&manifest).unwrap()), Ok(()));
    assert_eq!((manifest.id.as_str(), manifest.kind, manifest.budget), ("dev.stitchcraft.testsheet", "filter", BudgetClass::Light));
    let [(SHEET, sheet)] = manifest.params.as_slice() else { panic!("{:?}", manifest.params) };
    let ids = vec![
        "TS-02B", "TS-03", "TS-04", "TS-05", "TS-06", "TS-07", "TS-08", "TS-09", "TS-11A", "TS-11B", "TS-13A", "TS-13B", "TS-13C", "TS-13D",
        "TS-13E", "TS-13F", "TS-17A",
    ];
    assert_eq!(sheet.schema, Schema::Choice { options: ids, default: "TS-02B" });
    // Its help names what each sheet tests, from the sheets themselves.
    let help = sheet.ui.help.as_deref().unwrap();
    let named = |sheet: &TestSheet| {
        let rest = sheet.title.split_once(": ").map_or(sheet.title, |(_, rest)| rest);
        help.lines().any(|line| line == format!("- {}: {}", sheet.id, sheet.title) || line == format!("- {}: {rest}", sheet.id))
    };
    assert!(sheets().all(named), "{help}");
    // A title's first part is given once, on the first of the sheets that share it, so that all fit in the
    // 1,000 characters VectorCraft shows.
    assert!(
        help.contains("- TS-13A: Pictures digitized automatically: neighbours and sewing order\n- TS-13B: letters and lines traced as areas\n"),
        "{help}"
    );
    assert!(help.contains("- TS-13F: How thick a design may sew: squares of 1 to 6 fills\n"), "{help}");
    assert_eq!(help.matches("Pictures digitized automatically").count(), 1);
    assert!(help.chars().count() <= crate::dialog::limits::MAX_HELP, "{}", help.chars().count());
    assert!(sheet.ui.help_url.as_deref().is_some_and(|url| url.ends_with(PAGE)), "{:?}", sheet.ui.help_url);
}

#[test]
fn req_vc_015_a_linear_gradient_fill_is_drawn_with_its_gradient_and_sews_as_it() {
    // A filter gives VectorCraft a gradient paint with its placement, which VectorCraft keeps as it is given
    // (`docs/plugins.md` there, Output). A sheet's fill made a linear gradient fill of 3 stops, the middle one
    // transparent, is drawn with its gradient, and the document sews as the engine sews the fill.
    use stitchcraft_engine::design::{Gradient, GradientStop};
    use stitchcraft_plan::Rgb;
    let is_fill = |element: &&Element| matches!(element.shape, Shape::Fill { .. }) && !element.automatic;
    let (sheet, mut element, settings) = sheets()
        .find_map(|sheet| {
            let design = placed(sheet, None).ok()?;
            let element = design.elements().iter().find(is_fill)?.clone();
            Some((sheet, element, design.settings))
        })
        .unwrap();
    let start = element.shape.path().subpaths[0].start;
    let end = Point::new(start.x() + 20.0, start.y() + 10.0).unwrap();
    let stops = vec![
        GradientStop { offset: 0.0, colour: Rgb::new(237, 23, 31), opacity: 1.0 },
        GradientStop { offset: 0.5, colour: Rgb::new(240, 240, 240), opacity: 0.0 },
        GradientStop { offset: 1.0, colour: Rgb::new(10, 85, 163), opacity: 1.0 },
    ];
    if let Shape::Fill { gradient, .. } = &mut element.shape {
        *gradient = Some(Gradient { start, end, stops });
    }
    element.params.set("fill_method", "linear_gradient_fill");
    let one = Design::new(vec![element.clone()], settings).unwrap();
    let out = serde_json::to_value(object(sheet, &element, &one, &mut Made::default()).unwrap()).unwrap();
    assert_eq!((out["fills"][0]["type"].as_str(), out["fills"][0]["gradient"]["kind"].as_str()), (Some("gradient"), Some("Linear")));
    assert_eq!(sewn(&document(&[kept(&out, 10)])), planned(&one));
}

#[test]
fn req_vc_015_a_record_and_a_paint_are_made_once_for_the_settings_and_thread_they_hold() {
    let mut made = Made::default();
    let (none, trims) = (ParamSet::default(), [("trim_after", "true")].into_iter().collect::<ParamSet>());
    let mut record = |effect: Module, params: &ParamSet| format!("{:?}", made.record(effect, params).unwrap());
    let fill = record(Module::Family(Family::Fill), &none);
    // The same settings make another effect's record, and other settings another record of the same effect.
    let auto = record(Module::Auto, &none);
    let trimmed = record(Module::Family(Family::Fill), &trims);
    assert!(fill.contains("plugin.dev.stitchcraft.fill") && auto.contains("plugin.dev.stitchcraft.auto"), "{fill} {auto}");
    assert!(trimmed.contains("trim_after") && !fill.contains("trim_after"), "{trimmed} {fill}");
    assert_eq!(record(Module::Family(Family::Fill), &none), fill);
    assert_eq!((made.records.len(), made.declared.len()), (3, 2));
    let (red, blue) = (Rgb::new(237, 23, 31), Rgb::new(10, 85, 163));
    let text = |json: &Json| serde_json::to_string(json).unwrap();
    let paint = |made: &mut Made, color: Rgb| text(&made.solid(color));
    let first = paint(&mut made, red);
    assert_eq!(first, text(&solid(red)));
    assert_eq!(paint(&mut made, blue), text(&solid(blue)));
    assert_eq!((paint(&mut made, red), made.paints.len()), (first, 2));
}

/// What the filter wrote for TS-06, byte for byte: strokes, of 2 threads, each with a record. As before M6.22, but for
/// the satins, which say that they have no underlay by width (M17.5).
const TS_06_WRITTEN: &str = include_str!("ts-06-written.json");

#[test]
fn req_vc_015_a_sheet_is_written_byte_for_byte_as_before() {
    let written = run(&serde_json::to_vec(&json!({ "objects": [] })).unwrap(), &params("TS-06", &letter())).unwrap();
    assert_eq!(String::from_utf8(written).unwrap(), TS_06_WRITTEN.trim_end());
}
