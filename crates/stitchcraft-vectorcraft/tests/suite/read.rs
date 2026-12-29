//! Reading `.vectorcraft` files (`REQ-VC-001`, `REQ-VC-004`, `REQ-VC-005`, `REQ-VC-007`) and the adapter's
//! diagnostics. What groups sew (`REQ-VC-006`) is in `groups.rs`.

// Test code may unwrap, panic and index (clippy.toml allows it in tests, but not in their helpers).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use crate::common;

use std::io::Write;

use common::{RED, document, element, ids, line, read_ok, said, square};
use flate2::Compression;
use flate2::write::GzEncoder;
use stitchcraft_core::units::MM_PER_POINT;
use stitchcraft_core::{Budget, Code, Diagnostic, Fix, Mm, Point};
use stitchcraft_engine::design::{DesignSettings, FillRule, Join, Segment, Shape};
use stitchcraft_engine::generate::generate;
use stitchcraft_engine::generators::Neighbours;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Role, StitchKind};
use stitchcraft_vectorcraft::{FORMAT, VectorCraft, read};

const FORMAT_1: &[u8] = include_bytes!("../../../../conformance/fixtures/vectorcraft/drawing-format1.vectorcraft");
const FORMAT_4: &[u8] = include_bytes!("../../../../conformance/fixtures/vectorcraft/drawing-format4.vectorcraft");
const FEATURES: &[u8] = include_bytes!("../../../../conformance/fixtures/vectorcraft/features.vectorcraft");
const EFFECTS: &[u8] = include_bytes!("../../../../conformance/fixtures/vectorcraft/effects.vectorcraft");
const RIBBONS_1: &[u8] = include_bytes!("../../../../conformance/fixtures/vectorcraft/ribbons-format1.vectorcraft");
const RIBBONS_4: &[u8] = include_bytes!("../../../../conformance/fixtures/vectorcraft/ribbons-format4.vectorcraft");

/// Millimetres in a point.
const MM: f64 = 25.4 / 72.0;

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

fn refusal(bytes: &[u8]) -> Diagnostic {
    read(bytes, &Budget::DEFAULT).unwrap_err()
}

fn p(x: f64, y: f64) -> Point {
    Point::new(x * MM, y * MM).unwrap()
}

fn close(a: Point, b: Point) -> bool {
    (a.x() - b.x()).abs() < 1e-9 && (a.y() - b.y()).abs() < 1e-9
}

#[test]
fn req_vc_001_formats_1_and_4_plain_and_compressed_read_the_same_drawing() {
    let first = read_ok(FORMAT_1);
    for bytes in [FORMAT_4.to_vec(), gzip(FORMAT_4), gzip(FORMAT_1)] {
        assert_eq!(read_ok(&bytes), first);
    }
    assert_eq!(ids(&first), ["vc:2:fill", "vc:2:stroke", "vc:3:fill", "vc:6:stroke"]);
    // The template layer is left out, and said.
    assert_eq!(said(&first), [(Code::VcNotPrinted, "vc:7".to_string())]);
}

#[test]
fn req_vc_001_points_are_millimetres_and_paints_are_threads() {
    let drawing = read_ok(FORMAT_4);
    let square = element(&drawing, "vc:2:fill");
    assert_eq!(square.name.as_deref(), Some("Square"));
    assert_eq!((square.thread.color, square.thread.name.as_deref()), (Rgb::new(255, 0, 0), Some("Red")));
    let Shape::Fill { path, rule: FillRule::NonZero, .. } = &square.shape else { panic!("{:?}", square.shape) };
    let sub = &path.subpaths[0];
    assert!(sub.closed && close(sub.start, p(72.0, 72.0)));
    let corners = [p(144.0, 72.0), p(144.0, 144.0), p(72.0, 144.0), p(72.0, 72.0)];
    assert_eq!(sub.segments.len(), 4);
    for (segment, corner) in sub.segments.iter().zip(corners) {
        assert!(matches!(segment, Segment::Line(end) if close(*end, corner)), "{segment:?}");
    }
    let outline = element(&drawing, "vc:2:stroke");
    let Shape::Stroke { width, join: Join::Round, .. } = outline.shape else { panic!("{:?}", outline.shape) };
    assert!((width.get() - 1.0).abs() < 1e-6, "{width:?}");
    assert_eq!(outline.thread.color, Rgb::new(0, 0, 0));
    // A compound path is one shape of all its paths' subpaths, with its own rule and paint (CMYK cyan).
    let ring = element(&drawing, "vc:3:fill");
    let Shape::Fill { path, rule: FillRule::EvenOdd, .. } = &ring.shape else { panic!("{:?}", ring.shape) };
    assert_eq!(path.subpaths.len(), 2);
    assert!(path.subpaths.iter().all(|s| s.closed && s.segments.len() == 4 && s.segments.iter().all(|g| matches!(g, Segment::Cubic(..)))));
    assert!(close(path.subpaths[0].start, p(324.0, 108.0)) && close(path.subpaths[1].start, p(306.0, 108.0)));
    assert_eq!(ring.thread.color, Rgb::new(0, 255, 255));
    // Handles at absolute positions; a missing handle leaves its end of the segment on the anchor.
    let wave = element(&drawing, "vc:6:stroke");
    let Shape::Stroke { path, width, join: Join::Miter { limit }, .. } = &wave.shape else { panic!("{:?}", wave.shape) };
    assert!((width.get() - 0.5).abs() < 1e-6 && *limit == 4.0);
    let sub = &path.subpaths[0];
    assert!(!sub.closed && close(sub.start, p(72.0, 216.0)) && sub.segments.len() == 2);
    let Segment::Cubic(a, b, end) = sub.segments[0] else { panic!("{:?}", sub.segments[0]) };
    assert!(close(a, p(126.0, 162.0)) && close(b, p(162.0, 270.0)) && close(end, p(180.0, 216.0)));
    let Segment::Cubic(a, b, end) = sub.segments[1] else { panic!("{:?}", sub.segments[1]) };
    assert!(close(a, p(198.0, 162.0)) && close(b, p(234.0, 270.0)) && close(end, p(288.0, 216.0)));
    assert_eq!(wave.thread.color, Rgb::new(0, 0, 255));
}

#[test]
fn req_vc_001_one_handle_bends_a_segment_and_one_at_vectorcraft_s_tolerance_is_none() {
    // An out handle along x, then an in handle along y, each alone on its segment. Then an in handle
    // exactly VectorCraft's tolerance, a billionth of a point, from its anchor, and one a millionth away.
    let object = r#"{"id": 2, "appearance": {"items": [{"kind": "stroke", "width": 1, "paint": {"type": "solid", "color": {"model": "gray", "k": 1}}}]},
        "kind": {"type": "path", "path": {"subpaths": [{"anchors": [{"p": [0, 0], "out": [10, 0]}, {"p": [20, 0]},
        {"p": [40, 0], "in": [40, -5]}, {"p": [0, 30], "in": [1e-9, 30]}, {"p": [0, 60], "in": [1e-6, 60]}]}]}}}"#;
    let read = read_ok(&document(4, object));
    let Shape::Stroke { path, .. } = &element(&read, "vc:2:stroke").shape else { panic!() };
    let segments = &path.subpaths[0].segments;
    assert_eq!(segments.len(), 4);
    assert!(matches!(segments[0], Segment::Cubic(a, b, end) if close(a, p(10.0, 0.0)) && close(b, p(20.0, 0.0)) && close(end, p(20.0, 0.0))));
    assert!(matches!(segments[1], Segment::Cubic(a, b, end) if close(a, p(20.0, 0.0)) && close(b, p(40.0, -5.0)) && close(end, p(40.0, 0.0))));
    assert!(matches!(segments[2], Segment::Line(end) if close(end, p(0.0, 30.0))), "{:?}", segments[2]);
    assert!(
        matches!(segments[3], Segment::Cubic(a, b, end) if close(a, p(0.0, 30.0)) && b.x() > 0.0 && close(end, p(0.0, 60.0))),
        "{:?}",
        segments[3]
    );
}

#[test]
fn req_vc_001_coordinates_read_exactly_as_vectorcraft_reads_them() {
    // Coordinates as VectorCraft writes them, the shortest decimals that read back exactly. VectorCraft
    // reads them exactly, and a parser that is only nearly exact reads each a unit in the last place off.
    let xs = [180.179_334_388_384_18, -930.039_763_579_936_7, 474.475_323_503_054_37];
    let anchors: Vec<String> = xs.iter().map(|x| format!(r#"{{"p": [{x}, {x}]}}"#)).collect();
    let object = format!(
        r#"{{"id": 2, "appearance": {{"items": [{{"kind": "stroke", "width": 1, "paint": {{"type": "solid", "color": {{"model": "gray", "k": 1}}}}}}]}},
            "kind": {{"type": "path", "path": {{"subpaths": [{{"anchors": [{}]}}]}}}}}}"#,
        anchors.join(",")
    );
    let read = read_ok(&document(4, &object));
    let Shape::Stroke { path, .. } = &element(&read, "vc:2:stroke").shape else { panic!() };
    let exact = |x: f64| Point::new(x * MM_PER_POINT, x * MM_PER_POINT).unwrap();
    let sub = &path.subpaths[0];
    assert_eq!(sub.start, exact(xs[0]));
    assert_eq!(sub.segments, [Segment::Line(exact(xs[1])), Segment::Line(exact(xs[2]))]);
}

#[test]
fn req_vc_001_vectorcraft_s_own_example_reads_alike_in_formats_1_and_4() {
    // VectorCraft's `examples/ribbons.vectorcraft`, as 0.1.0 saved it (format 1) and as 0.11.0 did (format 4).
    let (old, new) = (read_ok(RIBBONS_1), read_ok(RIBBONS_4));
    assert_eq!(old, new);
    // Its background is a gradient, sewn in its first colour; the ribbons are blends in a clip group,
    // computed as VectorCraft draws them, and the titles are text.
    assert_eq!(ids(&new), ["vc:2:fill"]);
    assert_eq!(element(&new, "vc:2:fill").thread.color, Rgb::new(27, 27, 47));
    let named: Vec<&str> = new.warnings.iter().map(|w| w.element.as_ref().map_or("", |e| e.as_str())).collect();
    assert_eq!(named, ["vc:2", "vc:5", "vc:8", "vc:11", "vc:12", "vc:13"]);
    assert!(new.warnings.iter().all(|w| w.code == Code::VcFeatureIgnored), "{:?}", new.warnings);
}

#[test]
fn req_vc_001_a_live_star_of_format_5_sews_by_its_path_and_nothing_is_said_of_it() {
    // A star with 3 points as `shape.star` of VectorCraft 0.27.0 writes one: its path, and `live` with what it was drawn from,
    // which format 4 has no star in.
    let star = format!(
        r#"{{"id": 2, "appearance": {{"items": [{{"kind": "fill", "paint": {{"type": "solid", "color": {RED}}}}}]}}, "kind": {{"type": "path",
            "path": {{"subpaths": [{{"closed": true, "anchors": [{{"p": [80, 30]}}, {{"p": [104, 76]}}, {{"p": [132, 120]}}, {{"p": [80, 118]}}, {{"p": [28, 120]}}, {{"p": [56, 76]}}]}}]}},
            "live": {{"shape": "star", "r1": 60.0, "r2": 28.0, "points": 3, "xf": [1.0, 0.0, 0.0, 1.0, 80.0, 90.0]}}}}}}"#
    );
    let read = read_ok(&document(5, &star));
    let Shape::Fill { path, .. } = &element(&read, "vc:2:fill").shape else { panic!() };
    assert_eq!((path.subpaths.len(), path.subpaths[0].segments.len()), (1, 6));
    assert_eq!(read.warnings, []);
}

#[test]
fn req_vc_001_a_repeated_id_gets_the_next_free_suffix() {
    let bytes = document(4, &[square(5, 0.0, 0.0, RED), square(5, 50.0, 0.0, RED), square(5, 100.0, 0.0, RED)].join(","));
    assert_eq!(ids(&read_ok(&bytes)), ["vc:5:fill", "vc:5~2:fill", "vc:5~3:fill"]);
    // An object without an id is labelled by its place among the objects read, the layer being the first.
    let anonymous = square(9, 0.0, 0.0, RED).replacen(r#""id": 9, "#, "", 1);
    assert_eq!(ids(&read_ok(&document(4, &[anonymous.clone(), anonymous].join(",")))), ["vc:#2:fill", "vc:#3:fill"]);
}

#[test]
fn req_vc_001_reading_is_bounded_by_the_budget() {
    let small = Budget { max_stitches: 1, max_work: 50 };
    assert_eq!(read(FORMAT_4, &small).unwrap_err().code, Code::BudgetExhausted);
    let enough = Budget { max_stitches: 1, max_work: 2_000 };
    assert!(read(FORMAT_4, &enough).is_ok());
    // Each element costs its path again, so that many paints on a long path cost what they make: 8 fills
    // of 2,000 anchors are 16,000 segments, from 34 kB.
    let anchors: Vec<String> = (0..2_000).map(|i| format!(r#"{{"p": [{i}, {}]}}"#, i % 7)).collect();
    let fill = r#"{"kind": "fill", "paint": {"type": "solid", "color": {"model": "rgb", "r": 1, "g": 0, "b": 0}}}"#;
    let long = format!(
        r#"{{"id": 2, "appearance": {{"items": [{}]}}, "kind": {{"type": "path", "path": {{"subpaths": [{{"closed": true, "anchors": [{}]}}]}}}}}}"#,
        [fill; 8].join(","),
        anchors.join(",")
    );
    let bytes = document(4, &long);
    assert_eq!(read(&bytes, &Budget { max_stitches: 1, max_work: 16_000 }).unwrap_err().code, Code::BudgetExhausted);
    assert_eq!(read(&bytes, &Budget { max_stitches: 1, max_work: 20_000 }).unwrap().design.elements().len(), 8);
}

#[test]
fn diag_sc_e0806_names_and_settings_copied_past_the_json_read_are_refused() {
    // An object's name goes into each element made of it, and a group's StitchCraft settings into each
    // element of the paths in it. Copied, they may come to as much JSON as is read, 64 MiB, and no more.
    let mib = "x".repeat(1 << 20);
    let red = r#"{"kind": "fill", "paint": {"type": "solid", "color": {"model": "rgb", "r": 1, "g": 0, "b": 0}}}"#;
    let named = |fills: usize| {
        format!(
            r#"{{"id": 2, "name": "{mib}", "appearance": {{"items": [{}]}}, "kind": {{"type": "path", "path": {{"subpaths": [{{"closed": true, "anchors": [{{"p": [0, 0]}}, {{"p": [36, 0]}}, {{"p": [36, 36]}}]}}]}}}}}}"#,
            vec![red; fills].join(",")
        )
    };
    let message = "error SC-E0806: The file could not be read as a VectorCraft document. Its objects' names and StitchCraft settings, \
                   copied into each fill and stroke they apply to, come to more than the 64 MiB StitchCraft reads.";
    assert_eq!(read_ok(&document(4, &named(64))).design.elements().len(), 64);
    assert_eq!(refusal(&document(4, &named(65))).to_string(), message);
    // A stroke effect's settings in a group: its 1 MiB note, and the satin_column = false of a stroke, a
    // little over 1 MiB for each path in it.
    let black = r#"{"type": "solid", "color": {"model": "rgb", "r": 0, "g": 0, "b": 0}}"#;
    let group = |paths: u32| {
        let paths: Vec<String> = (10..10 + paths).map(|id| line(id, "", "{}")).collect();
        format!(
            r#"{{"id": 2, "appearance": {{"items": [{{"kind": "stroke", "width": 1, "paint": {black}}}], "effects": [{{"id": "plugin.dev.stitchcraft.stroke", "params": {{"note": "{mib}"}}}}]}}, "kind": {{"type": "group", "children": [{}]}}}}"#,
            paths.join(",")
        )
    };
    assert_eq!(read_ok(&document(4, &group(63))).design.elements().len(), 63);
    assert_eq!(refusal(&document(4, &group(64))).to_string(), message);
    // Each copy costs a unit for every 64 bytes, so that a budget bounds the time copying takes too.
    let small = Budget { max_stitches: 1, max_work: 64 * (1 << 20) / 64 };
    assert_eq!(read(&document(4, &named(64)), &small).unwrap_err().code, Code::BudgetExhausted);
}

#[test]
fn diag_sc_e0806_paths_copied_past_32_bytes_for_each_byte_read_are_refused() {
    // Each fill and stroke holds a copy of its object's path. Copied, the paths may come to 32 bytes for
    // each byte of JSON read, and no more: 200 fills of a path of 2,000 anchors, 50 kB, would hold 22 MB.
    let anchors: Vec<String> = (0..2_000).map(|i| format!(r#"{{"p": [{i}, {}]}}"#, i % 7)).collect();
    let fill = r#"{"kind": "fill", "paint": {"type": "solid", "color": {"model": "rgb", "r": 1, "g": 0, "b": 0}}}"#;
    // A document of an object of `fills` fills on that path, its JSON `pad` bytes longer.
    let file = |fills: usize, pad: usize| {
        let object = format!(
            r#"{{"id": 2, "appearance": {{"items": [{}]}}, "kind": {{"type": "path", "path": {{"subpaths": [{{"closed": true, "anchors": [{}]}}]}}}}}}{}"#,
            vec![fill; fills].join(","),
            anchors.join(","),
            " ".repeat(pad)
        );
        document(4, &object)
    };
    let held = |read: &VectorCraft| -> usize {
        let segments = |shape: &Shape| shape.path().subpaths.iter().map(|subpath| subpath.segments.len()).sum::<usize>();
        read.design.elements().iter().map(|e| segments(&e.shape)).sum::<usize>() * size_of::<Segment>()
    };
    let message = "error SC-E0806: The file could not be read as a VectorCraft document. Its objects' paths, copied into each fill \
                   and stroke made of them, come to more than 32 bytes for each byte of its JSON.";
    assert_eq!(refusal(&file(200, 0)).to_string(), message);
    // 10 fills hold exactly 32 bytes for each byte of a file padded to the length that gives, and read; a
    // byte less, and they are refused.
    let ten = 10 * held(&read_ok(&file(1, 0)));
    let pad = ten / 32 - file(10, 0).len();
    assert_eq!((file(10, pad).len() * 32, held(&read_ok(&file(10, pad)))), (ten, ten));
    assert_eq!(refusal(&file(10, pad - 1)).to_string(), message);
}

#[test]
fn req_vc_001_reading_costs_what_the_adapter_documents() {
    let gray = r#""paint": {"type": "solid", "color": {"model": "gray", "k": 1}}"#;
    // An object of 3 paints and 1 effect, an open subpath of 3 anchors and 3 elements of 2 segments: 5, 4
    // and 9 units. Then 1 paint and 1 StitchCraft effect of 2 parameters, a closed subpath of 2 anchors
    // and 1 element of 2 segments: 3, 3, 2 and 3, and 1 for the group of 1 paint around it, which is 2.
    // The layer is 1, and the JSON 1 and 1 for every 64 bytes. Looking for lettered texts costs 1 for each of the
    // 4: the layer, the group and the 2 objects.
    let painted = format!(
        r#"{{"id": 2, "appearance": {{"items": [{{"kind": "fill", {gray}}}, {{"kind": "fill", {gray}}},
            {{"kind": "stroke", "width": 1, {gray}, "effects": [{{"id": "x", "visible": false}}]}}]}},
            "kind": {{"type": "path", "path": {{"subpaths": [{{"anchors": [{{"p": [0, 0]}}, {{"p": [10, 0]}}, {{"p": [10, 10]}}]}}]}}}}}}"#
    );
    let effect = format!(
        r#"{{"id": 3, "appearance": {{"items": [{{"kind": "fill", {gray}}}], "effects": [{{"id": "plugin.dev.stitchcraft.fill", "params": {{"a": 1, "b": 2}}}}]}},
            "kind": {{"type": "path", "path": {{"subpaths": [{{"closed": true, "anchors": [{{"p": [0, 0]}}, {{"p": [5, 5]}}]}}]}}}}}}"#
    );
    let group =
        format!(r#"{{"id": 4, "appearance": {{"items": [{{"kind": "fill", {gray}}}]}}, "kind": {{"type": "group", "children": [{effect}]}}}}"#);
    let bytes = document(4, &[painted, group].join(","));
    let reads = |work: u64| read(&bytes, &Budget { max_stitches: 1, max_work: work }).is_ok();
    let expected = (1 + bytes.len() / 64) as u64 + 1 + (5 + 4 + 9) + (3 + 3 + 2 + 3 + 1) + 2 + 4;
    assert!(reads(expected) && !reads(expected - 1), "{expected}");
}

#[test]
fn req_vc_004_effects_say_how_an_object_sews() {
    let read = read_ok(EFFECTS);
    assert_eq!(
        ids(&read),
        ["vc:50:fill", "vc:50:stroke", "vc:51:satin", "vc:52:fill", "vc:53:fill", "vc:54:fill", "vc:55:fill", "vc:55:fill.2", "vc:56:stroke"]
    );
    // A fill effect fills the shape in the fill's colour, a stroke effect stitches along it in the stroke's.
    let fill = element(&read, "vc:50:fill");
    assert!(matches!(fill.shape, Shape::Fill { .. }));
    assert_eq!(fill.thread.color, Rgb::new(255, 0, 0));
    // Its preview level is the plug-in's, and not a setting of the element.
    let params: Vec<(&str, &str)> = fill.params.iter().collect();
    assert_eq!(params, [("fill_method", "auto_fill"), ("fill_underlay", "true"), ("row_spacing_mm", "0.3")]);
    let stroke = element(&read, "vc:50:stroke");
    assert!(matches!(stroke.shape, Shape::Stroke { .. }));
    assert_eq!(stroke.thread.color, Rgb::new(0, 0, 0));
    assert_eq!(stroke.params.get("running_stitch_length_mm"), Some("2.5"));
    assert_eq!(stroke.params.get("satin_column"), Some("false"));
    // A satin effect makes a satin column of the path, as wide as its stroke, whatever its parameters say.
    let satin = element(&read, "vc:51:satin");
    let Shape::Stroke { width, join: Join::Bevel, .. } = satin.shape else { panic!("{:?}", satin.shape) };
    assert!((width.get() - 3.0).abs() < 1e-6);
    assert_eq!((satin.params.get("satin_column"), satin.params.get("zigzag_spacing_mm")), (Some("true"), Some("0.4")));
    // An effect turned off, or one that names no stitch family, leaves the object to its paints.
    assert!(element(&read, "vc:52:fill").params.iter().next().is_none());
    assert_eq!(element(&read, "vc:53:fill").thread.color, Rgb::new(255, 255, 0));
    // Values are written as the parameters read them.
    let values = element(&read, "vc:54:fill");
    let params: Vec<(&str, &str)> = values.params.iter().collect();
    assert_eq!(
        params,
        [("a_choice", "contour_fill"), ("a_count", "2"), ("a_float_count", "3"), ("a_list", "1 2.5"), ("a_small", "1e-7"), ("a_toggle", "false")]
    );
    assert_eq!(values.thread.color, Rgb::new(0, 0, 0));
    assert_eq!(element(&read, "vc:55:fill.2").params.get("angle"), Some("45"));
}

#[test]
fn req_vc_004_without_effects_an_object_sews_its_fills_then_its_strokes() {
    let gray = |k: f64| format!(r#""paint": {{"type": "solid", "color": {{"model": "gray", "k": {k}}}}}"#);
    let appearance = format!(
        r#"{{"items": [{{"kind": "stroke", "width": 1, {}}}, {{"kind": "fill", {}}}, {{"kind": "stroke", "width": 2, {}}}, {{"kind": "fill", {}}}]}}"#,
        gray(1.0),
        gray(0.0),
        gray(0.5),
        gray(0.25)
    );
    let read = read_ok(&document(4, &square(2, 0.0, 0.0, &appearance)));
    assert_eq!(ids(&read), ["vc:2:fill", "vc:2:fill.2", "vc:2:stroke", "vc:2:stroke.2"]);
    let colours: Vec<Rgb> = read.design.elements().iter().map(|e| e.thread.color).collect();
    assert_eq!(colours, [Rgb::new(255, 255, 255), Rgb::new(191, 191, 191), Rgb::new(0, 0, 0), Rgb::new(128, 128, 128)]);
}

#[test]
fn req_vc_004_an_effect_s_thread_is_a_paint_vectorcraft_draws() {
    // A gradient without stops, one whose stops are all of opacity 0 and a stroke of width 0, drawn above a
    // blue fill, draw nothing, so the thread is the blue fill's.
    let blue = r#"{"kind": "fill", "paint": {"type": "solid", "color": {"model": "rgb", "r": 0, "g": 0, "b": 1}}}"#;
    let nothing = r#"{"kind": "fill", "paint": {"type": "gradient", "gradient": {"kind": "Linear", "stops": []}}},
        {"kind": "fill", "paint": {"type": "gradient", "gradient": {"kind": "Linear", "stops": [{"offset": 0, "color": {"model": "rgb", "r": 1, "g": 0, "b": 0}, "opacity": 0}]}}},
        {"kind": "stroke", "width": 0, "paint": {"type": "solid", "color": {"model": "rgb", "r": 1, "g": 0, "b": 0}}}"#;
    // A record may leave its parameters out, which leaves them all at their defaults, without a word.
    let effects = r#"[{"id": "plugin.dev.stitchcraft.fill"}, {"id": "plugin.dev.stitchcraft.stroke", "params": {}}]"#;
    let object = square(2, 0.0, 0.0, &format!(r#"{{"items": [{blue}, {nothing}], "effects": {effects}}}"#));
    let read = read_ok(&document(4, &object));
    assert_eq!(ids(&read), ["vc:2:fill", "vc:2:stroke"]);
    assert!(read.design.elements().iter().all(|e| e.thread.color == Rgb::new(0, 0, 255)), "{:?}", read.design.elements());
    assert!(element(&read, "vc:2:fill").params.iter().next().is_none());
    // Nothing is said, but that VectorCraft draws its 2 effects one on the other.
    assert_eq!(said(&read), [(Code::VcFeatureIgnored, "vc:2".to_string())]);
    assert!(read.warnings[0].message.contains("has 2 StitchCraft effects"), "{}", read.warnings[0]);
}

#[test]
fn req_vc_004_a_gradient_whose_stops_vectorcraft_shows_none_of_paints_nothing() {
    // A gradient whose stops are all of opacity 0 paints nothing, as one without stops does, and is left
    // out without a word. One that fades in is sewn in the first colour VectorCraft shows of it, as a
    // gradient of 2 colours is, though the stop it fades in from has that colour.
    let stop = |rgb: &str, opacity: f64| format!(r#"{{"offset": 0, "color": {{"model": "rgb", {rgb}}}, "opacity": {opacity}}}"#);
    let gradient = |stops: &[String]| {
        let paint = format!(r#"{{"type": "gradient", "gradient": {{"kind": "Linear", "stops": [{}]}}}}"#, stops.join(","));
        format!(r#"{{"items": [{{"kind": "fill", "paint": {paint}}}]}}"#)
    };
    let (red, blue) = (r#""r": 1, "g": 0, "b": 0"#, r#""r": 0, "g": 0, "b": 1"#);
    let clear = square(2, 0.0, 0.0, &gradient(&[stop(red, 0.0), stop(blue, 0.0)]));
    let fading = square(3, 50.0, 0.0, &gradient(&[stop(blue, 0.0), stop(red, 1.0)]));
    let red_in = square(4, 100.0, 0.0, &gradient(&[stop(red, 0.0), stop(red, 1.0)]));
    let read = read_ok(&document(4, &[clear, fading, red_in].join(",")));
    assert_eq!(ids(&read), ["vc:3:fill", "vc:4:fill"]);
    assert!(read.design.elements().iter().all(|e| e.thread.color == Rgb::new(255, 0, 0)), "{:?}", read.design.elements());
    assert_eq!(said(&read), [(Code::VcFeatureIgnored, "vc:3".to_string()), (Code::VcFeatureIgnored, "vc:4".to_string())]);
    assert!(read.warnings.iter().all(|w| w.message.contains("A gradient is sewn in its first colour.")), "{:?}", read.warnings);
}

#[test]
fn req_vc_004_an_effect_takes_the_topmost_opaque_paint() {
    // VectorCraft paints an appearance's items in their order, the last on top. One that lets those under
    // it show, of opacity under 1, gives way to them, and gives the thread only when no other does.
    let fill = |rgb: &str, opacity: f64| {
        format!(r#"{{"kind": "fill", "opacity": {opacity}, "paint": {{"type": "solid", "color": {{"model": "rgb", {rgb}}}}}}}"#)
    };
    let (red, blue) = (r#""r": 1, "g": 0, "b": 0"#, r#""r": 0, "g": 0, "b": 1"#);
    let filled = |id: u32, items: &[String]| {
        let effect = r#"[{"id": "plugin.dev.stitchcraft.fill"}]"#;
        square(id, f64::from(id) * 50.0, 0.0, &format!(r#"{{"items": [{}], "effects": {effect}}}"#, items.join(",")))
    };
    let objects = [filled(2, &[fill(red, 1.0), fill(blue, 1.0)]), filled(3, &[fill(red, 1.0), fill(blue, 0.5)]), filled(4, &[fill(blue, 0.5)])];
    let read = read_ok(&document(4, &objects.join(",")));
    let colours: Vec<Rgb> = read.design.elements().iter().map(|e| e.thread.color).collect();
    assert_eq!(colours, [Rgb::new(0, 0, 255), Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)]);
    // A satin column follows the topmost stroke: a white line drawn over a wider black one.
    let gray = |k: f64, width: f64| {
        format!(r#"{{"kind": "stroke", "width": {width}, "paint": {{"type": "solid", "color": {{"model": "gray", "k": {k}}}}}}}"#)
    };
    let satin = format!(r#"{{"items": [{}, {}], "effects": [{{"id": "plugin.dev.stitchcraft.satin"}}]}}"#, gray(1.0, 8.503_937), gray(0.0, 2.0));
    let read = read_ok(&document(4, &line(5, "", &satin)));
    let column = element(&read, "vc:5:satin");
    let Shape::Stroke { width, .. } = column.shape else { panic!("{:?}", column.shape) };
    assert!((width.get() - 2.0 * MM).abs() < 1e-9, "{width:?}");
    assert_eq!(column.thread.color, Rgb::new(255, 255, 255));
}

#[test]
fn req_vc_004_a_stroke_or_satin_effect_follows_the_first_stroke_vectorcraft_draws() {
    // VectorCraft writes a stroke of paint none, with a width, for an object without one
    // (`Appearance::basic`), and draws nothing for it: a satin column is as wide as the stroke it draws.
    let none = r#"{"kind": "stroke", "width": 2.2, "paint": {"type": "none"}}"#;
    let blue = r#"{"kind": "stroke", "width": 1, "paint": {"type": "solid", "color": {"model": "rgb", "r": 0, "g": 0, "b": 1}}}"#;
    let object = line(2, "", &format!(r#"{{"items": [{none}, {blue}], "effects": [{{"id": "plugin.dev.stitchcraft.satin"}}]}}"#));
    let read = read_ok(&document(4, &object));
    let satin = element(&read, "vc:2:satin");
    let Shape::Stroke { width, .. } = satin.shape else { panic!("{:?}", satin.shape) };
    assert!((width.get() - MM).abs() < 1e-9, "{width:?}");
    assert_eq!((satin.thread.color, said(&read)), (Rgb::new(0, 0, 255), vec![]));
}

#[test]
fn req_vc_005_what_is_not_stitched_is_named() {
    let read = read_ok(FEATURES);
    assert_eq!(
        ids(&read),
        [
            "vc:19:fill",
            "vc:21:stroke",
            "vc:24:fill",
            "vc:28:fill",
            "vc:29:fill",
            "vc:30:fill",
            "vc:31:fill",
            "vc:32:fill",
            "vc:35:fill",
            "vc:36:fill",
            "vc:37:stroke",
            "vc:38:fill"
        ]
    );
    let saids = said(&read);
    let warned: Vec<(Code, &str)> = saids.iter().map(|(code, e)| (*code, e.as_str())).collect();
    let w = Code::VcFeatureIgnored;
    let expected = [
        (w, "vc:10"),
        (w, "vc:11"),
        (w, "vc:12"),
        (w, "vc:13"),
        (w, "vc:14"),
        (w, "vc:15"),
        (w, "vc:16"),
        (w, "vc:20"),
        (w, "vc:28"),
        (w, "vc:30"),
        (w, "vc:31"),
        (w, "vc:32"),
        (Code::VcNotPrinted, "vc:33"),
        (Code::VcNotPrinted, "vc:34"),
        (w, "vc:35"),
        (w, "vc:36"),
        (w, "vc:37"),
        (w, "vc:38"),
    ];
    assert_eq!(warned, expected, "{:#?}", read.warnings);
    // What VectorCraft doesn't draw is left out without a word: objects 25, 26 and 27.
    // A gradient of one colour is sewn in it without a word, a gradient of two in its first, a pattern in black.
    assert_eq!(element(&read, "vc:29:fill").thread.color, Rgb::new(0, 128, 0));
    assert_eq!(element(&read, "vc:28:fill").thread.color, Rgb::new(255, 0, 0));
    assert_eq!(element(&read, "vc:30:fill").thread.color, Rgb::new(0, 0, 0));
    // The square in a clip group is cut to its clipping object, which the square lies in (REQ-VC-017).
    let clipped = element(&read, "vc:19:fill");
    assert_eq!(clipped.clips.len(), 1);
    assert!(read.design.elements().iter().all(|e| e.clips.is_empty() || e.id == clipped.id));
}

#[test]
fn req_vc_005_a_stroke_of_width_0_is_left_out_and_a_brush_is_named() {
    let gray = r#""paint": {"type": "solid", "color": {"model": "gray", "k": 1}}"#;
    let zero = square(2, 0.0, 0.0, &format!(r#"{{"items": [{{"kind": "stroke", "width": 0, {gray}}}]}}"#));
    let brushed = square(3, 50.0, 0.0, &format!(r#"{{"items": [{{"kind": "stroke", "width": 2, "brush": "Charcoal", {gray}}}]}}"#));
    let read = read_ok(&document(4, &[zero, brushed].join(",")));
    // VectorCraft draws no stroke of width 0, and nothing is said.
    assert_eq!(ids(&read), ["vc:3:stroke"]);
    assert_eq!(said(&read), [(Code::VcFeatureIgnored, "vc:3".to_string())]);
    assert!(read.warnings[0].message.contains("brush \"Charcoal\""), "{}", read.warnings[0]);
}

#[test]
fn req_lck_005_a_lock_drawn_as_a_path_in_a_document_s_effect_sews_as_in_an_svg_file() {
    // A stroke effect whose start and end locks are custom paths. The document keeps their text, and the
    // engine reads the path from it, as it reads an SVG file's attribute.
    let square = "M 0,0 L 0,1 L 1,1 L 1,0 L 2,0";
    let effect = format!(
        r#"{{"id": "plugin.dev.stitchcraft.stroke", "params": {{"lock_start": "custom", "lock_custom_start": "{square}", "lock_end": "custom", "lock_custom_end": "{square}"}}}}"#
    );
    let read = read_ok(&document(4, &line(2, "", &format!(r#"{{"items": [{}], "effects": [{effect}]}}"#, stroke("")))));
    assert_eq!(element(&read, "vc:2:stroke").params.get("lock_custom_start"), Some(square));
    let outcome = stitchcraft_engine::plan(&read.design, REFERENCE, &Budget::DEFAULT);
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
    let plan = outcome.plan.unwrap();
    // The needle points in order, each with whether it is a lock's: the start lock's, the line's, the end lock's.
    let sewn: Vec<(bool, Point)> = plan.stitches().filter(|s| s.kind == StitchKind::Normal).map(|s| (s.origin.role == Role::Lock, s.at)).collect();
    let stitching: Vec<Point> = sewn.iter().filter(|(lock, _)| !lock).map(|&(_, at)| at).collect();
    let start: Vec<Point> = sewn.iter().take_while(|(lock, _)| *lock).map(|&(_, at)| at).collect();
    let mut end: Vec<Point> = sewn.iter().rev().take_while(|(lock, _)| *lock).map(|&(_, at)| at).collect();
    end.reverse();
    let from = |points: &[Point], anchor: Point| -> Vec<(f64, f64)> {
        let round = |v: f64| (v * 1e6).round() / 1e6 + 0.0;
        points.iter().map(|q| (round(q.x() - anchor.x()), round(q.y() - anchor.y()))).collect()
    };
    // 1 mm behind where the line starts, 1 mm to its side and back beside it, and from where it ends the same
    // turned back along it, sewn backwards, as Ink/Stitch sews the path.
    assert_eq!(from(&start, stitching[0]), [(-1.0, 0.0), (-1.0, 1.0), (0.0, 1.0)]);
    assert_eq!(from(&end, stitching[stitching.len() - 1]), [(0.0, -1.0), (1.0, -1.0), (1.0, 0.0)]);
}

/// A gray stroke 2 pt wide with the `extra` fields given, as an appearance item.
fn stroke(extra: &str) -> String {
    format!(r#"{{"kind": "stroke", "width": 2, "paint": {{"type": "solid", "color": {{"model": "gray", "k": 1}}}} {extra}}}"#)
}

/// An appearance of `items` and the StitchCraft effects of the `families` given, in order.
fn appearance(items: &[String], families: &[&str]) -> String {
    let effects: Vec<String> = families.iter().map(|family| format!(r#"{{"id": "plugin.dev.stitchcraft.{family}", "params": {{}}}}"#)).collect();
    format!(r#"{{"items": [{}], "effects": [{}]}}"#, items.join(","), effects.join(","))
}

/// The messages of what reading `object`, alone in a document, says.
fn messages(object: &str) -> Vec<String> {
    read_ok(&document(4, object)).warnings.iter().map(ToString::to_string).collect()
}

#[test]
fn req_vc_005_what_vectorcraft_draws_of_a_stroke_and_its_stitches_do_not_follow_is_named() {
    let named = |what: &str| vec![format!("warning SC-W0807: {what}")];
    let fill = r#"{"kind": "fill", "paint": {"type": "solid", "color": {"model": "gray", "k": 0}}}"#.to_string();
    // Arrowheads and dashes are not stitched, along a stroke or by a stroke effect. A pattern VectorCraft
    // draws solid, with a negative length or only 0s, is no dash.
    let arrows = named("A stroke's arrowheads are not stitched.");
    let dashes = named("A dashed stroke is stitched along all of its path, gaps included.");
    assert_eq!(messages(&line(2, "", &appearance(&[stroke(r#", "start_arrow": "Triangle""#)], &[]))), arrows);
    assert_eq!(messages(&line(2, "", &appearance(&[stroke(r#", "end_arrow": "Arrow""#)], &["stroke"]))), arrows);
    assert_eq!(messages(&line(2, "", &appearance(&[stroke(r#", "dash": {"pattern": [6, 6]}"#)], &[]))), dashes);
    assert_eq!(messages(&line(2, "", &appearance(&[stroke(r#", "dash": {"pattern": [6, 6]}"#)], &["satin"]))), dashes);
    for solid in [r#", "dash": {"pattern": [6, -1]}"#, r#", "dash": {"pattern": [0, 0]}"#, r#", "dash": {"pattern": [6, null]}"#] {
        assert_eq!(messages(&line(2, "", &appearance(&[stroke(solid)], &[]))), Vec::<String>::new(), "{solid}");
    }
    // A stroke painted below a fill is sewn after it, over it.
    let below = named("Its stroke is painted below its fill, and is sewn after the fill, over it.");
    assert_eq!(messages(&square(2, 0.0, 0.0, &appearance(&[stroke(""), fill.clone()], &[]))), below);
    assert_eq!(messages(&square(2, 0.0, 0.0, &appearance(&[fill.clone(), stroke("")], &[]))), Vec::<String>::new());
    // A satin column or a zigzag is centred on its path, as wide as its stroke all along, and ends where the
    // path ends. VectorCraft aligns only a closed path's stroke, and caps only an open path's.
    let zigzag = r#"{"id": "plugin.dev.stitchcraft.stroke", "params": {"stroke_method": "zigzag_stitch"}}"#;
    let with_zigzag = |items: &[String]| format!(r#"{{"items": [{}], "effects": [{zigzag}]}}"#, items.join(","));
    let inside = |what: &str| named(&format!("The {what} is centred on its path, where VectorCraft draws the stroke inside it."));
    assert_eq!(messages(&square(2, 0.0, 0.0, &appearance(&[stroke(r#", "align": "Inside""#)], &["satin"]))), inside("satin column"));
    assert_eq!(messages(&square(2, 0.0, 0.0, &with_zigzag(&[stroke(r#", "align": "Inside""#)]))), inside("zigzag"));
    assert_eq!(
        messages(&square(2, 0.0, 0.0, &appearance(&[stroke(r#", "align": "Outside""#)], &["satin"]))),
        named("The satin column is centred on its path, where VectorCraft draws the stroke outside it.")
    );
    let profile = r#", "profile": {"points": [[0, 0, 0], [0.5, 1, 1], [1, 0, 0]]}"#;
    // A profile that narrows one side only changes the stroke's width too.
    let left = r#", "profile": {"points": [[0, 1, 1], [0.5, 0.5, 1], [1, 1, 1]]}"#;
    let right = r#", "profile": {"points": [[0, 1, 1], [0.5, 1, 0.5], [1, 1, 1]]}"#;
    for narrowed in [profile, left, right] {
        assert_eq!(
            messages(&line(2, "", &appearance(&[stroke(narrowed)], &["satin"]))),
            named("The satin column is as wide as the stroke all along, without its width profile."),
            "{narrowed}"
        );
    }
    assert_eq!(
        messages(&line(2, "", &appearance(&[stroke(r#", "cap": "Round""#)], &["satin"]))),
        named("The satin column ends where its path ends, and VectorCraft draws the stroke's round caps past them.")
    );
    assert_eq!(
        messages(&line(2, "", &with_zigzag(&[stroke(r#", "cap": "Square""#)]))),
        named("The zigzag ends where its path ends, and VectorCraft draws the stroke's square caps past them.")
    );
    // What makes no difference to them, or to a running stitch along the path, is said of none.
    let uniform = r#", "profile": {"points": [[0, 1, 1], [1, 1, 1]]}"#;
    for (object, case) in [
        (square(2, 0.0, 0.0, &appearance(&[stroke(r#", "align": "Center", "cap": "Butt""#)], &["satin"])), "centred, butt caps"),
        (line(2, "", &appearance(&[stroke(r#", "align": "Inside""#)], &["satin"])), "an open path, stroked centred"),
        (square(2, 0.0, 0.0, &appearance(&[stroke(r#", "cap": "Round""#)], &["satin"])), "a closed path, which has no caps"),
        (line(2, "", &appearance(&[stroke(uniform)], &["satin"])), "a uniform profile"),
        (square(2, 0.0, 0.0, &appearance(&[stroke(&format!(r#", "align": "Inside", "cap": "Round"{profile}"#))], &["stroke"])), "a running stitch"),
        (
            square(2, 0.0, 0.0, &appearance(&[stroke(&format!(r#", "align": "Inside", "cap": "Round"{profile}"#))], &[])),
            "a stroke, sewn as running stitch",
        ),
    ] {
        assert_eq!(messages(&object), Vec::<String>::new(), "{case}");
    }
    // A zigzag of an object with no stroke is 0 mm wide. A satin column says so as it is sewn (SC-W0212).
    assert_eq!(
        messages(&square(2, 0.0, 0.0, &with_zigzag(std::slice::from_ref(&fill)))),
        named("Its zigzag is as wide as its stroke, and it has none, so the zigzag is 0 mm wide.")
    );
    assert_eq!(messages(&square(2, 0.0, 0.0, &appearance(std::slice::from_ref(&fill), &["satin"]))), Vec::<String>::new());
    assert_eq!(messages(&square(2, 0.0, 0.0, &appearance(&[fill], &["stroke"]))), Vec::<String>::new(), "a running stitch has no width");
}

#[test]
fn req_vc_005_stitchcraft_effects_that_vectorcraft_draws_one_on_another_are_named() {
    // A fill and an outline on one object: VectorCraft draws the stroke effect along the fill's preview.
    let fill = r#"{"kind": "fill", "paint": {"type": "solid", "color": {"model": "gray", "k": 0}}}"#.to_string();
    let chained = "has 2 StitchCraft effects. Each is sewn on the shape as it is drawn, but VectorCraft draws each on the stitches of the one before, \
                   so the preview is not what is sewn.";
    let read = read_ok(&document(4, &square(2, 0.0, 0.0, &appearance(&[fill.clone(), stroke("")], &["fill", "stroke"]))));
    assert_eq!(ids(&read), ["vc:2:fill", "vc:2:stroke"], "each sewn on the shape as drawn");
    assert_eq!(read.warnings.iter().map(ToString::to_string).collect::<Vec<_>>(), [format!("warning SC-W0807: The object {chained}")]);
    assert_eq!(
        read.warnings[0].fix.as_ref().map(Fix::describe).as_deref(),
        Some("Give each effect an object of its own: copy the object, paste it with Edit › Paste in Front, and keep one effect on each.")
    );
    // A group's, said once of the group however many paths it holds.
    let group = format!(
        r#"{{"id": 5, "name": "Badge", "appearance": {}, "kind": {{"type": "group", "children": [{}, {}]}}}}"#,
        appearance(&[], &["fill", "satin"]),
        square(6, 0.0, 0.0, &appearance(&[fill.clone(), stroke("")], &[])),
        square(7, 50.0, 0.0, &appearance(&[fill, stroke("")], &[]))
    );
    let read = read_ok(&document(4, &group));
    assert_eq!(ids(&read), ["vc:6:fill", "vc:6:satin", "vc:7:fill", "vc:7:satin"]);
    assert_eq!(said(&read), [(Code::VcFeatureIgnored, "vc:5".to_string())]);
    assert_eq!(read.warnings[0].message, format!("A group \"Badge\" {chained}"));
}

/// A compound path as VectorCraft's Make Compound Path writes it, under `appearance`: one member path for
/// each of `members`, each the straight lines through its points.
fn compound(id: u32, appearance: &str, members: &[&[(f64, f64)]]) -> String {
    let members: Vec<String> = members
        .iter()
        .zip(1..)
        .map(|(points, k)| {
            let anchors: Vec<String> = points.iter().map(|(x, y)| format!(r#"{{"p": [{x}, {y}]}}"#)).collect();
            format!(r#"{{"id": {}, "kind": {{"type": "path", "path": {{"subpaths": [{{"anchors": [{}]}}]}}}}}}"#, id * 10 + k, anchors.join(","))
        })
        .collect();
    format!(r#"{{"id": {id}, "appearance": {appearance}, "kind": {{"type": "compound", "rule": "NonZero", "children": [{}]}}}}"#, members.join(","))
}

/// The needle points the engine sews element `id` of `read` with, and what it said.
fn sewn(read: &VectorCraft, id: &str) -> (Vec<Vec<Point>>, Vec<Diagnostic>) {
    let generation = generate(element(read, id), &DesignSettings::default(), REFERENCE, &Neighbours::default(), &Budget::DEFAULT);
    (generation.generated.unwrap().groups, generation.diagnostics)
}

#[test]
fn req_vc_007_a_column_made_of_2_paths_sews_whichever_way_vectorcraft_turns_them() {
    // From VectorCraft 0.10.0, Make Compound Path reverses each path in front that winds the same way as the
    // backmost one, which a straight path, of signed area 0, counts as clockwise: of 2 straight rails, the
    // front one is always reversed. The column turns its second rail back (`reverse_rails`), and a rung
    // pairs the same points whichever way it runs and wherever it lies.
    let satin = r#"{"items": [{"kind": "stroke", "width": 1, "paint": {"type": "solid", "color": {"model": "gray", "k": 0}}}],
        "effects": [{"id": "plugin.dev.stitchcraft.satin"}]}"#;
    let (back, front, turned) = (&[(0.0, 0.0), (100.0, 0.0)][..], &[(0.0, 20.0), (100.0, 20.0)][..], &[(100.0, 20.0), (0.0, 20.0)][..]);
    let (rung, rung_turned) = (&[(40.0, -5.0), (60.0, 25.0)][..], &[(60.0, 25.0), (40.0, -5.0)][..]);
    let columns: [&[&[(f64, f64)]]; 6] =
        [&[back, front], &[back, turned], &[back, front, rung], &[back, turned, rung], &[back, front, rung_turned], &[rung, back, front]];
    let objects: Vec<String> = columns.iter().zip(2..).map(|(members, id)| compound(id, satin, members)).collect();
    let read = read_ok(&document(4, &objects.join(",")));
    let [drawn, rail_turned, with_rung, rung_and_rail_turned, with_rung_turned, rung_behind] =
        ["vc:2:satin", "vc:3:satin", "vc:4:satin", "vc:5:satin", "vc:6:satin", "vc:7:satin"].map(|id| sewn(&read, id));
    assert_eq!(rail_turned, drawn);
    assert_eq!(rung_and_rail_turned, with_rung);
    assert_eq!(with_rung_turned, with_rung);
    assert_eq!(rung_behind, with_rung);
    assert_ne!(with_rung.0, drawn.0, "the rung pairs the rails' points");
    assert!(drawn.1.is_empty() && with_rung.1.is_empty(), "{:?} {:?}", drawn.1, with_rung.1);
}

#[test]
fn diag_sc_w0803_a_newer_format_is_read_as_the_newest_stitchcraft_reads() {
    let read = read_ok(&document(FORMAT + 1, &square(2, 0.0, 0.0, RED)));
    assert_eq!(ids(&read), ["vc:2:fill"]);
    assert_eq!(said(&read), [(Code::VcNewerFormat, String::new())]);
    assert!(read.warnings[0].message.contains(&format!("format {}", FORMAT + 1)), "{}", read.warnings[0]);
}

#[test]
fn diag_sc_e0806_what_is_not_a_vectorcraft_document_is_refused() {
    let cases: [(&[u8], &str); 9] = [
        (b"<svg/>", "JSON does not read"),
        (b"[1, 2]", "JSON does not read"),
        (br#"{"format": "inkscape", "version": 1, "document": {"layers": []}}"#, "names the format \"inkscape\""),
        (br#"{"version": 1, "document": {"layers": []}}"#, "names no format"),
        (br#"{"format": "vectorcraft", "document": {"layers": []}}"#, "format version"),
        (br#"{"format": "vectorcraft", "version": "4", "document": {"layers": []}}"#, "format version"),
        (br#"{"format": "vectorcraft", "version": 0, "document": {"layers": []}}"#, "format version"),
        (br#"{"format": "vectorcraft", "version": 4}"#, "no document"),
        (b"{\"format\": \"vectorcraft\", \"version\": 4, \"document\": {}}\n\0VCBLOBS", "NUL byte"),
    ];
    for (bytes, why) in cases {
        let refusal = refusal(bytes);
        assert_eq!(refusal.code, Code::VcUnreadable, "{refusal}");
        assert!(refusal.message.contains(why), "{refusal}");
    }
    // Groups nested past what the JSON reader allows.
    let deep =
        (0..50).fold(square(2, 0.0, 0.0, RED), |inner, i| format!(r#"{{"id": {}, "kind": {{"type": "group", "children": [{inner}]}}}}"#, 100 + i));
    let refusal = refusal(&document(4, &deep));
    assert!(refusal.code == Code::VcUnreadable && refusal.message.contains("recursion limit"), "{refusal}");
}

/// The stack the crafted document is read on: 256 KiB, small enough that it overflows in every build the tests
/// run in. Measured with Rust 1.97 on Linux: a level of nesting takes about 1.2 KB of stack in a build without
/// optimizations and about 250 bytes in one with them, and a level of [`nesting_raw_values`] is 121 levels. A
/// program's 8 MiB main thread is out of reach, since 64 MiB of JSON, the most a document may hold, nests about
/// 2,900 deep at most. A small stack is not: a spawned thread's 2 MiB in a build without optimizations, and the
/// stack of a WebAssembly module, which the plug-ins and `stitch` built for WASI are.
const SMALL_STACK: usize = 256 << 10;

/// Set in the child process that reads the crafted document on [`SMALL_STACK`].
const CRAFTED: &str = "STITCHCRAFT_TEST_READ_CRAFTED";

/// A document whose format version nests the JSON reader's raw-value key `levels` times, each time inside 120
/// arrays. Before serde_json 1.0.157 the reader parsed the string under that key afresh, with its depth limit
/// counted again from 0, so each level nested 121 deeper (RUSTSEC-2026-0650). Each level is the one inside it
/// written as a JSON string, so the document doubles in size for each.
fn nesting_raw_values(levels: usize) -> Vec<u8> {
    let arrays = 120;
    let text = (0..levels).fold("0".to_string(), |inner, _| {
        let key = "$serde_json::private::RawValue";
        let inner = serde_json::to_string(&inner).unwrap();
        format!("{}{{\"{key}\": {inner}}}{}", "[".repeat(arrays), "]".repeat(arrays))
    });
    format!(r#"{{"format": "vectorcraft", "version": {text}, "document": {{"layers": []}}}}"#).into_bytes()
}

#[test]
#[allow(clippy::disallowed_methods, reason = "the case reads in a thread of its own, in a child process it starts")]
fn diag_sc_e0806_a_document_nesting_raw_values_is_refused_not_a_crash() {
    let name = "diag_sc_e0806_a_document_nesting_raw_values_is_refused_not_a_crash";
    let document = nesting_raw_values(9);
    if std::env::var_os(CRAFTED).is_some() {
        // Named after the case, as the test harness names its threads, so that the conformance run counts
        // what the read reaches for it.
        let reading =
            std::thread::Builder::new().name(name.to_string()).stack_size(SMALL_STACK).spawn(move || read(&document, &Budget::DEFAULT).err());
        let refusal = reading.unwrap().join().unwrap().unwrap();
        println!("refused: {refusal}");
        return;
    }
    // A stack that overflows aborts the whole program, so the document is read in a child process.
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        // The name alone, which no other case's holds, whatever module path the test program gives it.
        .args([name, "--nocapture", "--test-threads=1"])
        .env(CRAFTED, "1")
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&child.stdout);
    assert!(child.status.success(), "{:?} {out} {}", child.status, String::from_utf8_lossy(&child.stderr));
    let start = "refused: error SC-E0806: The file could not be read as a VectorCraft document. Its JSON does not read:";
    assert!(out.contains(start) && out.contains("unsupported nesting of RawValue"), "{out}");
    assert!(document.len() < 5_000, "{}", document.len());
}

#[test]
fn diag_sc_w0807_text_images_and_live_objects_are_named_with_how_to_stitch_them() {
    let read = read_ok(FEATURES);
    let text = read.warnings.iter().find(|w| w.element.as_ref().is_some_and(|e| e.as_str() == "vc:10")).unwrap();
    assert_eq!(text.code, Code::VcFeatureIgnored);
    assert!(text.message.contains("Text \"Title\""), "{text}");
    assert!(matches!(&text.fix, Some(Fix::Hint(hint)) if hint.contains("Type › Create Outlines")), "{text}");
    // Each kind of object left out is named, with what makes paths of it in VectorCraft.
    let kinds = [
        ("text", "Text", "Type › Create Outlines"),
        ("image", "An image", "Trace it"),
        ("symbolinstance", "A symbol", "Break Link to Symbol"),
        ("blend", "A blend", "Object › Expand"),
        ("envelope", "An envelope", "Object › Expand"),
        ("mesh", "A gradient mesh", "Draw over it"),
        ("repeat", "A repeat", "Object › Expand"),
        ("placeddocument", "A placed document", "Object › Expand"),
        ("intertwine", "An Intertwine object", "Object › Intertwine › Release"),
    ];
    let objects: Vec<String> = kinds.iter().zip(10..).map(|((kind, ..), id)| format!(r#"{{"id": {id}, "kind": {{"type": "{kind}"}}}}"#)).collect();
    let read = read_ok(&document(4, &objects.join(",")));
    assert_eq!(read.warnings.len(), kinds.len());
    for (warning, (_, what, hint)) in read.warnings.iter().zip(kinds) {
        assert!(warning.message.starts_with(what), "{warning}");
        assert!(matches!(&warning.fix, Some(Fix::Hint(h)) if h.contains(hint)), "{warning}");
    }
    // What is said of a layer's paints and effects is said of a layer. Its clipping mask, of nothing, says
    // nothing.
    let layer = br#"{"format": "vectorcraft", "version": 4, "document": {"layers": [{"id": 1, "name": "Cut",
        "appearance": {"items": [{"kind": "fill", "paint": {"type": "solid", "color": {"model": "gray", "k": 1}}}],
        "effects": [{"id": "stylize.dropShadow", "params": {}}]}, "kind": {"type": "layer", "clip": true, "children": []}}]}}"#;
    let read = read_ok(layer);
    assert_eq!(read.warnings.len(), 2);
    assert!(read.warnings.iter().all(|w| w.message.starts_with("A layer \"Cut\"")), "{:?}", read.warnings);
}

#[test]
fn diag_sc_w0807_what_stitchcraft_doesn_t_read_in_an_appearance_is_named() {
    let path = r#"{"subpaths": [{"closed": true, "anchors": [{"p": [0, 0]}, {"p": [36, 0]}, {"p": [36, 36]}]}]}"#;
    let object = |id: u32, rule: &str, appearance: &str| {
        format!(r#"{{"id": {id}, "appearance": {appearance}, "kind": {{"type": "path", "rule": "{rule}", "path": {path}}}}}"#)
    };
    let red = r#""paint": {"type": "solid", "color": {"model": "rgb", "r": 1, "g": 0, "b": 0}}"#;
    let objects = [
        r#"{"id": 2, "appearance": {"effects": [{"id": "plugin.dev.stitchcraft.lettering"}]}, "kind": {"type": "group", "children": []}}"#
            .to_string(),
        object(3, "Spiral", RED),
        object(4, "NonZero", &format!(r#"{{"items": [{{"kind": "fill", {red}, "effects": [{{"id": "plugin.dev.stitchcraft.stroke"}}]}}]}}"#)),
        object(5, "NonZero", &format!(r#"{{"items": [{{"kind": "shadow", {red}}}, {{"kind": "fill", {red}}}]}}"#)),
        object(6, "NonZero", r#"{"items": [{"kind": "fill", "paint": {"type": "gradient", "gradient": {"stops": [{"color": {"model": "hsv"}}]}}}]}"#),
        object(7, "EvenOdd", &format!(r#"{{"items": [{{"kind": "stroke", "width": 1, "join": "Wobbly", {red}}}]}}"#)),
        // A satin effect on an object without a stroke has nothing to take its width from.
        object(8, "NonZero", &format!(r#"{{"items": [{{"kind": "fill", {red}}}], "effects": [{{"id": "plugin.dev.stitchcraft.satin"}}]}}"#)),
    ];
    let read = read_ok(&document(4, &objects.join(",")));
    let messages: Vec<(&str, &str)> = read.warnings.iter().map(|w| (w.element.as_ref().map_or("", |e| e.as_str()), w.message.as_str())).collect();
    let expected = [
        ("vc:2", "The StitchCraft effect \"lettering\" stitches nothing, and is not used."),
        ("vc:3", "The fill rule \"Spiral\" is not one StitchCraft reads, and nonzero is used."),
        ("vc:4", "A StitchCraft effect on one fill or stroke of the appearance is not used."),
        ("vc:5", "An appearance item of the kind \"shadow\" is not stitched."),
        ("vc:6", "A gradient's first colour does not read, and it is sewn in black."),
        ("vc:7", "The stroke join \"Wobbly\" is not one StitchCraft reads, and a miter is used."),
    ];
    assert_eq!(messages, expected);
    assert!(read.warnings.iter().all(|w| w.code == Code::VcFeatureIgnored));
    assert!(matches!(element(&read, "vc:3:fill").shape, Shape::Fill { rule: FillRule::NonZero, .. }));
    assert_eq!(element(&read, "vc:6:fill").thread.color, Rgb::new(0, 0, 0));
    assert!(matches!(element(&read, "vc:7:stroke").shape, Shape::Stroke { join: Join::Miter { limit: 10.0 }, .. }));
    let Shape::Stroke { width, .. } = element(&read, "vc:8:satin").shape else { panic!() };
    assert_eq!((width, element(&read, "vc:8:satin").thread.color), (Mm::ZERO, Rgb::new(255, 0, 0)));
}

#[test]
fn diag_sc_w0808_geometry_that_cannot_be_used_is_left_out() {
    let null = r#"{"id": 2, "appearance": {"items": [{"kind": "fill", "paint": {"type": "solid", "color": {"model": "rgb", "r": 1, "g": 0, "b": 0}}}]},
        "kind": {"type": "path", "path": {"subpaths": [{"anchors": [{"p": [0, 0]}, {"p": [null, 5]}, {"p": [5, 5]}]}]}}}"#;
    let one_anchor = r#"{"id": 3, "appearance": {"items": [{"kind": "stroke", "width": 1, "paint": {"type": "solid", "color": {"model": "gray", "k": 1}}}]},
        "kind": {"type": "path", "path": {"subpaths": [{"anchors": [{"p": [0, 0]}]}]}}}"#;
    // Every anchor far away, and only the start of an open path.
    let far = square(4, 1.0e6, 0.0, RED);
    let far_start = r#"{"id": 6, "appearance": {"items": [{"kind": "stroke", "width": 1, "paint": {"type": "solid", "color": {"model": "gray", "k": 1}}}]},
        "kind": {"type": "path", "path": {"subpaths": [{"anchors": [{"p": [-1e6, 0]}, {"p": [5, 5]}]}]}}}"#;
    // A width VectorCraft wrote for one that wasn't a number; a negative width, which VectorCraft draws
    // nothing for, as for 0, so nothing is said.
    let bad_width = r#"{"id": 5, "appearance": {"items": [{"kind": "stroke", "width": null, "paint": {"type": "solid", "color": {"model": "gray", "k": 1}}},
        {"kind": "stroke", "width": -1, "paint": {"type": "solid", "color": {"model": "gray", "k": 1}}}]},
        "kind": {"type": "path", "path": {"subpaths": [{"anchors": [{"p": [0, 0]}, {"p": [5, 5]}]}]}}}"#;
    let read = read_ok(&document(4, &[null, one_anchor, &far, bad_width, far_start].join(",")));
    assert!(read.design.elements().is_empty(), "{:?}", ids(&read));
    let unusable = Code::VcGeometryUnusable;
    let expected = [(unusable, "vc:2"), (unusable, "vc:3"), (unusable, "vc:4"), (unusable, "vc:5"), (unusable, "vc:6")];
    assert_eq!(said(&read).iter().map(|(c, e)| (*c, e.as_str())).collect::<Vec<_>>(), expected);
    assert!(read.warnings[0].message.contains("not a number") && read.warnings[1].message.contains("draws nothing"));
    assert!(read.warnings[2].message.contains("10 m"), "{}", read.warnings[2]);
    assert!(read.warnings[3].message.contains("not a number, and the stroke is left out"), "{}", read.warnings[3]);
    assert!(read.warnings[4].message.contains("10 m"), "{}", read.warnings[4]);
    // Under a satin effect, a width that doesn't read is taken as 0, and said.
    let satin = r#"{"id": 6, "appearance": {"items": [{"kind": "stroke", "width": null, "paint": {"type": "solid", "color": {"model": "gray", "k": 1}}}],
        "effects": [{"id": "plugin.dev.stitchcraft.satin", "params": {}}]},
        "kind": {"type": "path", "path": {"subpaths": [{"anchors": [{"p": [0, 0]}, {"p": [5, 5]}]}]}}}"#;
    let read = read_ok(&document(4, satin));
    let Shape::Stroke { width, .. } = element(&read, "vc:6:satin").shape else { panic!() };
    assert_eq!(width, Mm::ZERO);
    assert_eq!(said(&read), [(unusable, "vc:6".to_string())]);
    assert!(read.warnings[0].message.contains("its effects take it as 0"), "{}", read.warnings[0]);
}

#[test]
fn diag_sc_i0809_layers_and_guides_vectorcraft_does_not_print_are_left_out() {
    let read = read_ok(FEATURES);
    let notes: Vec<&Diagnostic> = read.warnings.iter().filter(|w| w.code == Code::VcNotPrinted).collect();
    assert_eq!(notes.len(), 2);
    assert!(notes[0].message.contains("A layer \"Draft\" doesn't print"), "{}", notes[0]);
    assert!(notes[1].message.contains("guide"), "{}", notes[1]);
}
