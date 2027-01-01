//! Satin Tools (`REQ-VC-047`): what each of its tools gives VectorCraft back for a selection.

use serde_json::{Value, json};
use stitchcraft_core::Point;
use stitchcraft_engine::design::{Segment, Subpath};
use stitchcraft_vectorcraft::filter::path_data;

use super::*;
use crate::manifest::{BudgetClass, satin_tools, validate};

const NAVY: [f64; 3] = [0.0, 0.2, 0.4];
const GOLD: [f64; 3] = [1.0, 0.8, 0.0];

fn paint([r, g, b]: [f64; 3]) -> Value {
    json!({"type": "solid", "color": {"model": "rgb", "r": r, "g": g, "b": b}})
}

/// An object `id` of `lines`, open, or closed and filled with `fill`; an open one has a stroke of 1 pt, and with `satin` the satin effect.
fn object(id: u64, lines: &[&[(f64, f64)]], fill: Option<[f64; 3]>, satin: Option<Value>) -> Value {
    let p = |(x, y): (f64, f64)| Point::new(x, y).unwrap();
    let subpath = |line: &&[(f64, f64)]| Subpath {
        start: p(line[0]),
        segments: line[1..].iter().map(|&at| Segment::Line(p(at))).collect(),
        closed: fill.is_some(),
    };
    let path = serde_json::to_value(path_data(&Path { subpaths: lines.iter().map(subpath).collect() })).unwrap();
    let strokes = if fill.is_some() { json!([]) } else { json!([{"paint": paint(NAVY), "width": 1.0, "join": "miter", "cap": "butt"}]) };
    let effects: Vec<Value> = satin.into_iter().map(|params| json!({"id": "plugin.dev.stitchcraft.satin", "params": params})).collect();
    // VectorCraft gives a path without a fill one of the paint none.
    let fills = json!([fill.map_or(json!({"type": "none"}), paint)]);
    json!({"id": id, "type": "path", "path": path, "fillRule": "nonzero", "fills": fills, "strokes": strokes, "effects": effects, "opacity": 0.5, "bounds": [0, 0, 100, 100]})
}

/// A satin column 30 mm long and 3 mm wide, its zigzag 0.5 mm apart.
fn column(id: u64) -> Value {
    let rails: [&[(f64, f64)]; 3] = [&[(0.0, 0.0), (30.0, 0.0)], &[(0.0, 3.0), (30.0, 3.0)], &[(10.0, -1.0), (10.0, 4.0)]];
    object(id, &rails, None, Some(json!({"zigzag_spacing_mm": 0.5})))
}

/// An upright line across the column at `x`.
fn across(id: u64, x: f64) -> Value {
    object(id, &[&[(x, -2.0), (x, 5.0)]], None, None)
}

/// What the filter gives back for `objects` with the `tool`th of its tools.
fn ran(objects: &[Value], tool: usize) -> Value {
    let params = json!({TOOL: Tool::NAMED[tool].0, "_context": {"mode": "filter", "bounds": [0, 0, 100, 100], "artboard": [0, 0, 612, 792], "documentData": null}});
    let input = serde_json::to_vec(&json!({"objects": objects})).unwrap();
    serde_json::from_slice(&run(&input, &serde_json::to_vec(&params).unwrap()).unwrap()).unwrap()
}

fn ids(out: &Value) -> Vec<Option<u64>> {
    out["objects"].as_array().unwrap_or_else(|| panic!("{out}")).iter().map(|object| object["id"].as_u64()).collect()
}

#[test]
fn req_vc_047_a_line_drawn_across_a_column_cuts_it_and_goes() {
    let fill = object(9, &[&[(0.0, 10.0), (30.0, 10.0), (30.0, 40.0), (0.0, 40.0)]], Some(GOLD), None);
    let out = ran(&[fill, column(1), across(2, 10.0), across(3, 60.0)], 0);
    // The fill and the line that crosses nothing stay, and the first piece is the column itself.
    assert_eq!(ids(&out), [Some(9), Some(1), None, Some(3)]);
    let piece = &out["objects"][2];
    assert_eq!((piece["type"].as_str(), piece["opacity"].as_f64(), &piece["strokes"][0]["paint"]), (Some("compound"), Some(0.5), &paint(NAVY)));
    assert_eq!(
        (piece["effects"][0]["id"].as_str(), piece["effects"][0]["params"]["zigzag_spacing_mm"].as_f64()),
        (Some("plugin.dev.stitchcraft.satin"), Some(0.5))
    );
}

#[test]
fn req_vc_047_a_column_is_what_its_first_stitch_effect_that_is_on_makes_it() {
    let with = |effects: Value| {
        let mut column = column(1);
        column["effects"] = effects;
        ran(&[column, across(2, 10.0)], 0)["error"].is_null()
    };
    let satin = json!({"id": "plugin.dev.stitchcraft.satin", "params": {}});
    let off = |mut effect: Value| {
        effect["visible"] = json!(false);
        effect
    };
    let shadow = json!({"id": "stylize.dropShadow", "params": {}});
    let fill = json!({"id": "plugin.dev.stitchcraft.fill", "params": {}});
    assert!(with(json!([satin])) && with(json!([shadow, satin])) && with(json!([off(fill.clone()), satin])));
    assert!(!with(json!([off(satin.clone())])) && !with(json!([fill, satin])) && !with(json!([shadow])));
}

#[test]
fn req_vc_047_only_a_line_with_a_stroke_and_no_fill_or_satin_cuts() {
    let bare = |mut line: Value| {
        line["strokes"] = json!([]);
        line
    };
    let filled = |mut line: Value| {
        line["fills"] = json!([paint(GOLD)]);
        line
    };
    let sewn = |mut line: Value| {
        line["effects"] = column(9)["effects"].clone();
        line
    };
    for other in [bare(across(2, 10.0)), filled(across(2, 10.0)), sewn(across(2, 10.0))] {
        let out = ran(&[column(1), other.clone()], 0);
        assert!(out["error"].as_str().is_some_and(|error| error.starts_with("error SC-E0830: ")), "{other} cut it: {out}");
    }
}

#[test]
fn req_vc_047_a_narrow_filled_shape_becomes_columns_in_its_colour() {
    let ell = object(1, &[&[(0.0, 0.0), (4.0, 0.0), (4.0, 26.0), (30.0, 26.0), (30.0, 30.0), (0.0, 30.0)]], Some(GOLD), None);
    let wide = object(2, &[&[(0.0, 40.0), (30.0, 40.0), (30.0, 70.0), (0.0, 70.0)]], Some(NAVY), None);
    let out = ran(&[ell, wide], 1);
    assert_eq!(ids(&out), [Some(1), None, Some(2)]);
    for column in &out["objects"].as_array().unwrap()[..2] {
        assert_eq!((&column["fills"], &column["strokes"][0]["paint"]), (&json!([]), &paint(GOLD)));
        assert_eq!(column["effects"][0]["id"], "plugin.dev.stitchcraft.satin");
    }
    assert_eq!(out["objects"][2], json!({"id": 2}), "too wide, it stays as it is");
    // An outline round the fill isn't what the columns sew.
    let mut outlined = object(1, &[&[(0.0, 0.0), (30.0, 0.0), (30.0, 3.0), (0.0, 3.0)]], Some(GOLD), None);
    outlined["strokes"] = json!([{"paint": paint(NAVY), "width": 1.0, "join": "miter", "cap": "butt"}]);
    assert_eq!(ran(&[outlined], 1)["objects"][0]["strokes"][0]["paint"], paint(GOLD));
}

#[test]
fn req_vc_047_the_filled_shapes_share_the_work_there_is() {
    let bar = |id: u64| object(id, &[&[(0.0, 0.0), (30.0, 0.0), (30.0, 3.0), (0.0, 3.0)]], Some(GOLD), None);
    let becomes_columns = |bars: u64, spend: u64| {
        let input = serde_json::to_vec(&json!({"objects": (1..=bars).map(bar).collect::<Vec<_>>()})).unwrap();
        let params = json!({"_context": {"mode": "filter", "bounds": [0, 0, 100, 100], "artboard": [0, 0, 612, 792], "documentData": null}});
        let given = filter::read(&input, &serde_json::to_vec(&params).unwrap()).unwrap();
        changed(&given.objects, Tool::Columns, spend).is_ok()
    };
    // The least a bar alone needs, to a hundredth.
    let (mut short, mut enough) = (0, HEAVY_FUEL);
    while enough - short > enough / 100 {
        let middle = u64::midpoint(short, enough);
        if becomes_columns(1, middle) { enough = middle } else { short = middle }
    }
    assert!(!becomes_columns(3, enough * 2) && becomes_columns(3, enough * 3 + 3), "{enough}");
}

#[test]
fn req_vc_047_a_column_becomes_a_line_whose_weight_is_its_width() {
    let out = ran(&[column(1), across(2, 10.0)], 2);
    assert_eq!(ids(&out), [Some(1), Some(2)]);
    let line = &out["objects"][0];
    assert_eq!((line["type"].as_str(), line["path"]["subpaths"][0]["anchors"].as_array().map(Vec::len)), (Some("path"), Some(2)));
    assert!((line["strokes"][0]["width"].as_f64().unwrap() - 3.0 * 72.0 / 25.4).abs() < 0.01, "{line}");
    assert_eq!(line["effects"][0]["params"]["zigzag_spacing_mm"], 0.5);
}

#[test]
fn diag_sc_e0830_a_selection_that_the_tool_does_not_fit_is_left_as_it_is() {
    let said = |objects: &[Value], tool: usize| ran(objects, tool)["error"].as_str().unwrap().to_string();
    let named = |mut object: Value| {
        object["name"] = json!("Stem");
        object
    };
    for (objects, tool, text) in [
        (vec![], 0, "Nothing is selected."),
        (vec![across(1, 5.0)], 0, "No satin column is selected to cut."),
        (vec![named(column(1)), across(2, 60.0)], 0, "\"Stem\" isn't crossed from side to side by a line."),
        (vec![column(1)], 1, "No filled shape is selected"),
        (vec![across(1, 5.0)], 2, "No satin column is selected to make into a line."),
    ] {
        let error = said(&objects, tool);
        assert!(error.starts_with("error SC-E0830: ") && error.contains(text), "{error}");
    }
    let mut older = column(1);
    older.as_object_mut().unwrap().remove("effects");
    assert!(said(&[older], 0).starts_with("error SC-E0813: "));
    // What isn't JSON is no selection.
    assert!(matches!(run(b"{", b"{"), Err(RunError::BadInput)));
}

#[test]
fn req_vc_047_the_manifest_is_one_vectorcraft_accepts() {
    let manifest = satin_tools();
    assert_eq!(validate(&serde_json::to_vec(&manifest).unwrap()), Ok(()));
    assert_eq!((manifest.id.as_str(), manifest.kind, manifest.budget), ("dev.stitchcraft.satin-tools", "filter", BudgetClass::Heavy));
    assert_eq!(manifest.params.len(), 1);
}
