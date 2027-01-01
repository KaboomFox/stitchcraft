//! Patch Border (`REQ-VC-046`): the line it draws round a selection, kept as VectorCraft keeps it, sews as the border of `stitch plan --patch`.

use serde_json::{Value, json};
use stitchcraft_core::{Budget, Point};
use stitchcraft_engine::design::{Path, Segment, Subpath};
use stitchcraft_vectorcraft::filter::path_data;

use super::*;
use crate::manifest::{BudgetClass, patch_border, validate};
use crate::testing::{document, kept};

/// A square 20 mm a side with its least corner at (`x`, 0), as VectorCraft gives a filter a path.
fn square(x: f64) -> Value {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let segments = [(20.0, 0.0), (20.0, 20.0), (0.0, 20.0)].map(|(dx, y)| Segment::Line(p(x + dx, y))).to_vec();
    serde_json::to_value(path_data(&Path { subpaths: vec![Subpath { start: p(x, 0.0), segments, closed: true }] })).unwrap()
}

fn paint([r, g, b]: [f64; 3]) -> Value {
    json!({"type": "solid", "color": {"model": "rgb", "r": r, "g": g, "b": b}})
}

/// An object `id` filled with `fill`, or drawn with a stroke of it 1 pt wide.
fn object(id: u64, path: &Value, fill: Option<[f64; 3]>, stroke: Option<[f64; 3]>) -> Value {
    let strokes: Vec<Value> = stroke.iter().map(|color| json!({"paint": paint(*color), "width": 1.0, "join": "miter", "cap": "butt"})).collect();
    let fills: Vec<Value> = fill.into_iter().map(paint).collect();
    json!({"id": id, "type": "path", "path": path, "fillRule": "nonzero", "fills": fills, "strokes": strokes, "effects": [], "opacity": 1.0, "bounds": [0, 0, 100, 100]})
}

const NAVY: [f64; 3] = [0.0, 0.2, 0.4];
const GOLD: [f64; 3] = [1.0, 0.8, 0.0];

/// What the filter gives back for `objects` with the dialog's `rows`.
fn ran(objects: &[Value], rows: &Value) -> Value {
    let mut params = rows.clone();
    params["_context"] = json!({"mode": "filter", "bounds": [0, 0, 100, 100], "artboard": [0, 0, 612, 792], "documentData": null});
    let input = serde_json::to_vec(&json!({"objects": objects})).unwrap();
    serde_json::from_slice(&run(&input, &serde_json::to_vec(&params).unwrap()).unwrap()).unwrap()
}

#[test]
fn req_vc_046_the_border_is_a_satin_line_above_the_selection_in_its_darkest_colour() {
    let selected = [object(1, &square(0.0), Some(GOLD), None), object(2, &square(5.0), None, Some(NAVY))];
    let out = ran(&selected, &json!({"width_mm": 5.0, "gap_mm": 2.0}));
    let objects = out["objects"].as_array().unwrap();
    assert_eq!(objects.len(), 3, "{out}");
    assert_eq!((&objects[0]["id"], &objects[1]["id"], objects[2].get("id")), (&json!(1), &json!(2), None), "the selection stays as it is");
    let border = &objects[2];
    assert_eq!(border["name"], "Patch border");
    assert_eq!(border["effects"], json!([{"id": "plugin.dev.stitchcraft.satin", "params": {"underlay_by_width": true, "applique": false}}]));
    let stroke = &border["strokes"][0];
    assert!((stroke["width"].as_f64().unwrap() - 5.0 * 72.0 / 25.4).abs() < 1e-9);
    assert_eq!(stroke["paint"], paint(NAVY));
}

#[test]
fn req_vc_046_a_circle_and_a_rectangle_go_round_what_is_selected() {
    let anchors = |shape: &str| {
        let out = ran(&[object(1, &square(0.0), Some(GOLD), None)], &json!({"shape": shape}));
        let subpaths = out["objects"][1]["path"]["subpaths"].as_array().unwrap().clone();
        assert_eq!(subpaths.len(), 1);
        subpaths[0]["anchors"].as_array().unwrap().len()
    };
    // A circle of 4 curves, and a rectangle and an outline of short sides round their corners.
    assert_eq!(anchors("circle"), 4);
    assert!(anchors("rectangle") > 8 && anchors("outline") > 8);
}

#[test]
fn req_vc_046_a_line_that_vectorcraft_drew_without_a_fill_is_no_area() {
    // A bent line: the border follows it, and not the area that a fill would have between its ends.
    let bent = json!({"subpaths": [{"closed": false, "anchors": [{"p": [0, 0]}, {"p": [90, 0]}, {"p": [90, 90]}, {"p": [0, 90]}]}]});
    let mut line = object(1, &bent, None, Some(NAVY));
    let bare = ran(&[line.clone()], &json!({"gap_mm": 0.0, "width_mm": 2.0}));
    line["fills"] = json!([{"type": "none"}]);
    assert_eq!(ran(&[line], &json!({"gap_mm": 0.0, "width_mm": 2.0})), bare);
}

#[test]
fn req_vc_046_a_patch_with_a_fabric_sews_as_an_applique() {
    let out = ran(&[object(1, &square(0.0), Some(GOLD), None)], &json!({"shape": "rectangle", "fabric": true}));
    assert_eq!(out["objects"][1]["effects"][0]["params"]["applique"], true);
    let layers: Vec<Value> = out["objects"].as_array().unwrap().iter().enumerate().map(|(n, given)| kept(given, n as u64 + 1)).collect();
    let read = stitchcraft_vectorcraft::read(&document(&layers), &Budget::DEFAULT).unwrap();
    let plan = stitchcraft_engine::plan(&read.design, stitchcraft_plan::profiles::REFERENCE, &Budget::DEFAULT).plan.unwrap();
    assert_eq!(plan.stats().stops, 2, "the fabric is laid, then cut");
}

#[test]
fn diag_sc_e0827_a_selection_with_nothing_to_go_round_is_declined() {
    for selected in [vec![], vec![object(1, &square(0.0), None, None)]] {
        let said = ran(&selected, &json!({}))["error"].as_str().unwrap().to_string();
        assert!(said.contains("SC-E0827") && said.contains("Create Outlines"), "{said}");
    }
}

#[test]
fn req_vc_046_the_dialog_has_the_measures_of_the_command_line() {
    let manifest = patch_border();
    validate(&serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert_eq!((manifest.id.as_str(), manifest.kind, manifest.budget), ("dev.stitchcraft.patch-border", "filter", BudgetClass::Heavy));
    let defaults: Vec<(&str, Value)> = manifest.params.iter().map(|(key, param)| (*key, param.schema.default_value())).collect();
    assert_eq!(defaults, [("shape", json!("outline")), ("width_mm", json!(4.0)), ("gap_mm", json!(1.5)), ("fabric", json!(false))]);
}
