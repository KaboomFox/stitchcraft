//! What the native tests give a plug-in, VectorCraft's input and parameters as its host passes them, and the
//! documents VectorCraft keeps of what a filter gives back.

use serde_json::{Map, Value, json};
use stitchcraft_params::Family;

/// The conformance fixture `patch.vectorcraft`, a document: a fill, a satin column, a running stitch and a
/// group's fill effect, with a placement line left out by its name and a start marker.
pub(crate) const PATCH: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/vectorcraft/patch.vectorcraft"));

/// VectorCraft's input for one object whose path is `path`, as up to 0.13 gives it: without its paints.
pub(crate) fn input(path: &Value) -> Vec<u8> {
    serde_json::to_vec(&json!({"objects": [{"type": "path", "path": path, "fillRule": "nonzero", "bounds": [0, 0, 100, 100]}]})).unwrap()
}

/// VectorCraft's input for one object whose path is `path`, as 0.15 and later give it: with a black stroke
/// `width` points wide, mitred and with butt caps, and no fill.
pub(crate) fn stroked(path: &Value, width: f64) -> Vec<u8> {
    painted(path, false, Some(width))
}

/// VectorCraft's input for one object whose path is `path`, as 0.15 and later give it: with a red fill when
/// `filled`, and a black stroke `stroke` points wide, mitred and with butt caps, when it is given.
pub(crate) fn painted(path: &Value, filled: bool, stroke: Option<f64>) -> Vec<u8> {
    let fills: Vec<Value> = filled.then(|| json!({"type": "solid", "color": {"model": "rgb", "r": 1, "g": 0, "b": 0}})).into_iter().collect();
    let strokes: Vec<Value> = stroke
        .map(|width| {
            let black = json!({"type": "solid", "color": {"model": "rgb", "r": 0, "g": 0, "b": 0}});
            json!({"paint": black, "width": width, "join": "miter", "cap": "butt", "miterLimit": 10})
        })
        .into_iter()
        .collect();
    let object = json!({"type": "path", "path": path, "fillRule": "nonzero", "bounds": [0, 0, 100, 100], "fills": fills, "strokes": strokes});
    serde_json::to_vec(&json!({"objects": [object]})).unwrap()
}

/// An open line through `points`, in points.
pub(crate) fn line(points: &[(f64, f64)]) -> Value {
    let anchors: Vec<Value> = points.iter().map(|(x, y)| json!({"p": [x, y]})).collect();
    json!({"subpaths": [{"anchors": anchors}]})
}

/// The parameters VectorCraft resolves from `family`'s manifest for a record that sets `set`: every other
/// parameter at its default, and the effect's context.
pub(crate) fn params(family: Family, set: &[(&str, Value)]) -> Vec<u8> {
    resolved(&crate::manifest::family(family), set)
}

/// The parameters VectorCraft resolves from the Auto effect's manifest for a record that sets `set`, as
/// [`params`] does from a family's.
pub(crate) fn auto_params(set: &[(&str, Value)]) -> Vec<u8> {
    resolved(&crate::manifest::auto(), set)
}

/// The parameters VectorCraft resolves from `manifest` for a record that sets `set`, as [`params`] does.
fn resolved(manifest: &crate::manifest::Manifest, set: &[(&str, Value)]) -> Vec<u8> {
    let manifest = serde_json::to_value(manifest).unwrap();
    let mut params: Map<String, Value> =
        manifest["params"].as_object().unwrap().iter().map(|(key, spec)| (key.clone(), spec["default"].clone())).collect();
    params.insert("_context".into(), json!({"mode": "effect", "bounds": [0, 0, 100, 100]}));
    for (key, value) in set {
        params.insert((*key).into(), value.clone());
    }
    serde_json::to_vec(&params).unwrap()
}

/// A square `side` points wide, closed.
pub(crate) fn square(side: f64) -> Value {
    json!({"subpaths": [{"closed": true, "anchors": [{"p": [0, 0]}, {"p": [side, 0]}, {"p": [side, side]}, {"p": [0, side]}]}]})
}

/// A satin column's two rails, `length` points long and 20 points (7 mm) apart.
pub(crate) fn rails(length: f64) -> Value {
    json!({"subpaths": [{"anchors": [{"p": [0, 0]}, {"p": [length, 0]}]}, {"anchors": [{"p": [0, 20]}, {"p": [length, 20]}]}]})
}

/// A document as VectorCraft saves it, whose one layer holds `nodes`, bottom first.
pub(crate) fn document(nodes: &[Value]) -> Vec<u8> {
    let layer = json!({"id": 1, "kind": {"type": "layer", "children": nodes}});
    let document = json!({"version": 1, "artboards": [], "next_id": 100_000, "layers": [layer]});
    serde_json::to_vec(&json!({"format": "vectorcraft", "version": 4, "document": document})).unwrap()
}

/// The node VectorCraft keeps of `out`, an object a filter gave back whole, as a document saves it with the
/// id `id`: a path, or a compound path of a path for each subpath, with its fill rule; its fills and its
/// strokes, as appearance items; its effect records, its opacity and its name. So VectorCraft's
/// `objects::apply_output` writes a new object, and an object given back with all of these, which the
/// contract tests check in its host.
pub(crate) fn kept(out: &Value, id: u64) -> Value {
    let rule = if out["fillRule"] == "evenodd" { "EvenOdd" } else { "NonZero" };
    let kind = if out["type"] == "compound" {
        let members = out["path"]["subpaths"].as_array().unwrap().iter().enumerate();
        let children: Vec<Value> =
            members.map(|(k, subpath)| json!({"id": id * 1_000 + k as u64 + 1, "kind": {"type": "path", "path": {"subpaths": [subpath]}}})).collect();
        json!({"type": "compound", "children": children, "rule": rule})
    } else {
        json!({"type": "path", "path": out["path"], "rule": rule})
    };
    let fills = out["fills"].as_array().into_iter().flatten().map(|paint| json!({"kind": "fill", "paint": paint}));
    // A document names a join and a cap as VectorCraft's code does (`Miter`), and a filter as SVG does (`miter`).
    let named = |name: &Value| {
        let name = name.as_str().unwrap_or_default();
        json!(name.get(..1).unwrap_or_default().to_uppercase() + name.get(1..).unwrap_or_default())
    };
    let strokes = out["strokes"].as_array().into_iter().flatten().map(|stroke| {
        let (join, cap) = (named(&stroke["join"]), named(&stroke["cap"]));
        json!({"kind": "stroke", "paint": stroke["paint"], "width": stroke["width"], "join": join, "cap": cap, "miter_limit": stroke["miterLimit"]})
    });
    let items: Vec<Value> = fills.chain(strokes).collect();
    let effects = out.get("effects").cloned().unwrap_or_else(|| json!([]));
    let mut node = json!({"id": id, "appearance": {"items": items, "effects": effects}, "kind": kind});
    for key in ["opacity", "name"] {
        if let Some(value) = out.get(key) {
            node[key] = value.clone();
        }
    }
    node
}

/// The PES file the document `bytes` sews as, as `stitch export` writes it for the reference machine, and the
/// codes of what reading and planning it said.
pub(crate) fn sewn(bytes: &[u8]) -> (Vec<u8>, Vec<stitchcraft_core::Code>) {
    let read = stitchcraft_vectorcraft::read(bytes, &stitchcraft_core::Budget::DEFAULT).unwrap();
    let (file, said) = planned(&read.design);
    (file, read.warnings.iter().map(|d| d.code).chain(said).collect())
}

/// The PES file `design` sews as for the reference machine, and the codes of what planning it said.
pub(crate) fn planned(design: &stitchcraft_engine::design::Design) -> (Vec<u8>, Vec<stitchcraft_core::Code>) {
    let outcome = stitchcraft_engine::plan(design, stitchcraft_plan::profiles::REFERENCE, &stitchcraft_core::Budget::DEFAULT);
    let said = outcome.diagnostics.iter().map(|d| d.code).collect();
    let plan = outcome.plan.unwrap_or_else(|| panic!("no plan: {:?}", outcome.diagnostics));
    (stitchcraft_formats::encode(&plan, stitchcraft_plan::FormatId::PesV1, "test").unwrap().bytes, said)
}

/// An element sewn in red, green and blue, as a linear gradient fill of 3 stops is (`REQ-ASM-006`): a red
/// stroke of 3 lines 10 mm long and 5 mm apart, trimmed after, generated as `stitch export` generates it,
/// and its 3 groups given those threads, each ending a colour block. Made by hand, its stitches are few
/// and plain. The other crates' cases take the same element from `stitchcraft_testkit::designs`, which this
/// crate doesn't depend on.
pub(crate) fn three_threads() -> (stitchcraft_engine::design::Element, stitchcraft_engine::generate::Generated) {
    use stitchcraft_core::{Budget, ElementId, Point};
    use stitchcraft_engine::design::{DesignSettings, Element, Path, Segment, Shape, Subpath};
    use stitchcraft_engine::generators::{Colour, Neighbours};
    use stitchcraft_plan::{Rgb, Thread};

    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let lines =
        (0..3).map(|i| Subpath { start: p(0.0, f64::from(i) * 5.0), segments: vec![Segment::Line(p(10.0, f64::from(i) * 5.0))], closed: false });
    let [red, green, blue] = [Rgb::new(200, 0, 0), Rgb::new(0, 160, 0), Rgb::new(0, 0, 200)].map(Thread::new);
    let element = Element {
        id: ElementId::new("gradient").unwrap(),
        name: None,
        shape: Shape::stroke(Path { subpaths: lines.collect() }),
        thread: red.clone(),
        params: [("trim_after", "true")].into_iter().collect(),
        automatic: false,
        lettered: None,
        hints: Default::default(),
        clips: Vec::new(),
    };
    let settings = DesignSettings::default();
    let mut generated =
        stitchcraft_engine::generate::generate(&element, &settings, stitchcraft_plan::profiles::REFERENCE, &Neighbours::default(), &Budget::DEFAULT)
            .generated
            .unwrap();
    generated.colours = [red, green, blue].map(|thread| Colour { thread: Some(thread), ends_block: true }).to_vec();
    (element, generated)
}

/// The plan of [`three_threads`]'s element, assembled and finalized for the reference machine as
/// `stitch export` plans a design: 3 colour blocks, each trimmed after.
pub(crate) fn three_threads_plan() -> stitchcraft_plan::StitchPlan {
    let (element, generated) = three_threads();
    let (settings, mut meter) = (stitchcraft_engine::design::DesignSettings::default(), stitchcraft_core::Budget::DEFAULT.meter());
    let assembled = stitchcraft_engine::assemble::assemble(&[(&element, generated)], &settings, &mut meter).unwrap().unwrap();
    let finalized =
        stitchcraft_engine::finalize::finalize(assembled.plan, stitchcraft_plan::profiles::REFERENCE, &settings, &assembled.shortest, &mut meter);
    finalized.unwrap().plan.unwrap()
}

/// The bytes `text` holds in base64.
pub(crate) fn unbase64(text: &str) -> Vec<u8> {
    const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let digits: Vec<u32> = text.bytes().filter_map(|b| DIGITS.iter().position(|d| *d == b)).map(|d| u32::try_from(d).unwrap()).collect();
    let bytes = |four: &[u32]| {
        let all = four.iter().chain([&0; 4]).take(4).fold(0, |all, digit| all << 6 | digit).to_be_bytes();
        all[1..four.len()].to_vec()
    };
    digits.chunks(4).flat_map(bytes).collect()
}
