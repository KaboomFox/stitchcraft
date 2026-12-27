//! `REQ-VC-037`: the seam fills Image Trace's Abutting method draws under a trace's shapes, from the
//! VectorCraft that follows 0.24.1, are left out with `SC-I0823`, and the traced picture sews as it did without
//! them, its background left out (`REQ-AUTO-009`).
//!
//! The document is the badge VectorCraft 0.18.0 traced (`traced-badge.vectorcraft`: a white field, node 3,
//! and red, blue and gold areas over it, nodes 6, 9 and 12, in the group 13). Its seam fills are written here
//! as VectorCraft's `docs/mcp.md` (`imageTrace.make`, read at `ad642cb3`) describes them and its main writes
//! them: a clip group named `Seam Fills`, the trace group's first object, holding a clipping path, the image's
//! box, with no paints, then for each colour but the topmost a stroke 1.5 image pixels wide in that colour,
//! with butt caps and round joins, and no fill. VectorCraft places a picture at a pixel to the point. Each
//! stroke here runs along the outer edge of the shape drawn after its colour's, which that colour's shape
//! meets there.

// Test code may unwrap, panic and index (clippy.toml allows it in tests, but not in their helpers).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use crate::common;

use common::{ids, said};
use serde_json::{Value, json};
use stitchcraft_core::{Budget, Code, Diagnostic, Fix};
use stitchcraft_engine::auto;
use stitchcraft_engine::design::Reading;
use stitchcraft_vectorcraft::{VectorCraft, read_with};

/// The traced badge.
const TRACED: &[u8] = include_bytes!("../../../../conformance/fixtures/vectorcraft/traced-badge.vectorcraft");

/// The traced badge, as JSON.
fn traced() -> Value {
    serde_json::from_slice(TRACED).unwrap()
}

/// The objects of `document`'s trace group, lowest first.
fn objects(document: &mut Value) -> &mut Vec<Value> {
    document.pointer_mut("/document/layers/0/kind/children/0/kind/children").unwrap().as_array_mut().unwrap()
}

/// The outer edge of `object`: a path's first subpath, or that of a compound path's first path.
fn edge(object: &Value) -> Value {
    let kind = &object["kind"];
    if kind["type"] == "compound" { kind["children"][0]["kind"]["path"]["subpaths"][0].clone() } else { kind["path"]["subpaths"][0].clone() }
}

/// The traced badge with seam fills ([the module](self)) in a group named `name`, a clip group when `clip`
/// is, which then holds the clipping path first.
fn seamed(name: &str, clip: bool) -> Vec<u8> {
    let mut document = traced();
    let shapes = objects(&mut document).clone();
    let mut members = Vec::new();
    if clip {
        members.push(
            json!({"id": 21, "appearance": {"items": []}, "kind": {"type": "path", "clipping": true, "path": {"subpaths": [edge(&shapes[0])]}}}),
        );
    }
    for (n, (lower, upper)) in shapes.iter().zip(&shapes[1..]).enumerate() {
        let stroke = json!({"kind": "stroke", "paint": lower["appearance"]["items"][0]["paint"], "width": 1.5, "cap": "Butt", "join": "Round"});
        members.push(json!({"id": 22 + n, "appearance": {"items": [stroke]}, "kind": {"type": "path", "path": {"subpaths": [edge(upper)]}}}));
    }
    let group = json!({"id": 20, "name": name, "appearance": {"items": []}, "kind": {"type": "group", "clip": clip, "children": members}});
    objects(&mut document).insert(0, group);
    serde_json::to_vec(&document).unwrap()
}

/// `document` read with `--auto` or without.
fn read(document: &[u8], auto: bool) -> VectorCraft {
    read_with(document, &Budget::DEFAULT, Reading { auto, ..Reading::default() }).unwrap()
}

/// The areas that `said` says are left out as the picture's background.
fn left_out(said: &[Diagnostic]) -> Vec<String> {
    said.iter().filter(|d| d.code == Code::AutoBackground).filter_map(|d| d.element.as_ref().map(ToString::to_string)).collect()
}

#[test]
fn diag_sc_i0823_a_trace_s_seam_fills_are_left_out_and_named() {
    for auto in [true, false] {
        let read = read(&seamed("Seam Fills", true), auto);
        // The same elements as the trace without seam fills, with one notice more, which names the group.
        let without = self::read(TRACED, auto);
        assert_eq!(ids(&read), ids(&without));
        let mut expected = said(&without);
        expected.push((Code::VcSeamFillsLeftOut, "vc:20".to_string()));
        assert_eq!(said(&read), expected);
        let notice = read.warnings.iter().find(|w| w.code == Code::VcSeamFillsLeftOut).unwrap();
        assert_eq!(
            notice.to_string(),
            "info SC-I0823: The clip group \"Seam Fills\" holds the strokes Image Trace draws along the edges its shapes share, which a \
             screen needs and stitches don't, so it is left out with everything in it."
        );
        assert_eq!(notice.fix, Some(Fix::Hint("Rename the group to sew its strokes.".to_string())));
    }
}

#[test]
fn req_vc_037_a_picture_traced_with_seam_fills_sews_with_its_background_left_out() {
    let read = read(&seamed("Seam Fills", true), true);
    let (_, digitized) = auto::digitized(&read.design, &Budget::DEFAULT);
    assert_eq!(left_out(&digitized), ["vc:3:fill"]);
}

#[test]
fn req_vc_037_a_group_renamed_or_not_a_clip_group_is_read_as_any_group() {
    for (name, clip) in [("Edges", true), ("Seam Fills", false)] {
        let read = read(&seamed(name, clip), true);
        assert!(!said(&read).iter().any(|(code, _)| *code == Code::VcSeamFillsLeftOut), "{name} {clip}");
        // Its strokes are the lowest shapes. The first sews, and the others lie under the shapes. The white field over them is
        // the picture's paper (REQ-AUTO-264).
        assert_eq!(ids(&read)[..4], ["vc:22:stroke", "vc:23:stroke", "vc:24:stroke", "vc:3:fill"], "{name} {clip}");
        let (sewn, digitized) = auto::digitized(&read.design, &Budget::DEFAULT);
        assert_eq!(left_out(&digitized), ["vc:3:fill"], "{name} {clip}");
        let sews = |id: &str| sewn.iter().any(|element| element.id.as_str() == id);
        assert_eq!(["vc:22:stroke", "vc:3:fill"].map(sews), [true, false], "{name} {clip}");
    }
}
