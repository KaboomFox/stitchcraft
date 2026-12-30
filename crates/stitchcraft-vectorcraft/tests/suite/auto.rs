//! Reading a VectorCraft document with `--auto` (`REQ-AUTO-001`, `REQ-AUTO-003`, `REQ-AUTO-005`): an object
//! without StitchCraft effects, its own or a group's around it, is an automatic element; a stroke's cap is
//! read; and what VectorCraft draws across an automatic stroke sewn across its width, and its stitches don't
//! follow, is named. A line traced in VectorCraft then sews as wide as VectorCraft draws it, caps included.

// Test code may unwrap, panic and index (clippy.toml allows it in tests, but not in their helpers).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use crate::common;

use common::{document, element, line, square};
use stitchcraft_core::units::MM_PER_POINT;
use stitchcraft_core::{Budget, Point};
use stitchcraft_engine::auto;
use stitchcraft_engine::design::{Cap, Design, DesignSettings, Reading, Shape};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_vectorcraft::{VectorCraft, read_with};

/// `document` read with `--auto` or without.
fn read(document: &[u8], auto: bool) -> VectorCraft {
    read_with(document, &Budget::DEFAULT, Reading { auto, ..Reading::default() }).unwrap()
}

/// A black stroke `mm` millimetres wide, with `extra` fields.
fn stroke(mm: f64, extra: &str) -> String {
    let width = mm / MM_PER_POINT;
    format!(r#"{{"kind": "stroke", "width": {width}, "paint": {{"type": "solid", "color": {{"model": "gray", "k": 1}}}} {extra}}}"#)
}

/// An appearance of `items` and the StitchCraft effects of the `families` given, in order, each with no
/// parameters.
fn appearance(items: &[String], families: &[&str]) -> String {
    effected(items, &families.iter().map(|family| (*family, "{}")).collect::<Vec<_>>())
}

/// An appearance of `items` and the StitchCraft effects `effects`, each its plug-in's name and its parameters
/// as JSON, in order.
fn effected(items: &[String], effects: &[(&str, &str)]) -> String {
    let effects: Vec<String> =
        effects.iter().map(|(name, params)| format!(r#"{{"id": "plugin.dev.stitchcraft.{name}", "params": {params}}}"#)).collect();
    format!(r#"{{"items": [{}], "effects": [{}]}}"#, items.join(","), effects.join(","))
}

/// A red fill.
fn red() -> String {
    r#"{"kind": "fill", "paint": {"type": "solid", "color": {"model": "rgb", "r": 1, "g": 0, "b": 0}}}"#.to_string()
}

/// A group with `id`, `appearance` and `children`.
fn group(id: u32, appearance: &str, children: &[String]) -> String {
    format!(r#"{{"id": {id}, "appearance": {appearance}, "kind": {{"type": "group", "children": [{}]}}}}"#, children.join(","))
}

#[test]
fn req_auto_001_an_object_without_stitchcraft_effects_is_automatic() {
    let objects = [
        line(2, "", &appearance(&[stroke(3.0, "")], &[])),
        square(3, 60.0, 0.0, &appearance(&[red()], &[])),
        line(4, "", &appearance(&[stroke(3.0, "")], &["satin"])),
        group(5, &appearance(&[], &["fill"]), &[square(6, 120.0, 0.0, &appearance(&[red()], &[]))]),
    ]
    .join(",");
    let with = read(&document(4, &objects), true);
    let automatic: Vec<(&str, bool)> = with.design.elements().iter().map(|e| (e.id.as_str(), e.automatic)).collect();
    assert_eq!(automatic, [("vc:2:stroke", true), ("vc:3:fill", true), ("vc:4:satin", false), ("vc:6:fill", false)]);
    // Without the switch, nothing is, and the design is otherwise the same.
    let without = read(&document(4, &objects), false);
    assert!(without.design.elements().iter().all(|e| !e.automatic));
    let unmarked: Vec<_> = with.design.elements().iter().map(|e| stitchcraft_engine::design::Element { automatic: false, ..e.clone() }).collect();
    assert_eq!(unmarked, without.design.elements());
}

#[test]
fn req_auto_165_only_the_shapes_the_reading_alone_makes_automatic_are_counted() {
    // A plain square, one with the Auto effect and one with a Fill effect: only the first is automatic by
    // the reading, the second by its effect, and the third isn't.
    let objects = [
        square(2, 0.0, 0.0, &appearance(&[red()], &[])),
        square(3, 60.0, 0.0, &appearance(&[red()], &["auto"])),
        square(4, 120.0, 0.0, &appearance(&[red()], &["fill"])),
    ]
    .join(",");
    let with = read(&document(4, &objects), true);
    let automatic: Vec<bool> = with.design.elements().iter().map(|e| e.automatic).collect();
    assert_eq!((automatic, with.by_default), (vec![true, true, false], 1));
    assert_eq!(read(&document(4, &objects), false).by_default, 0);
}

#[test]
fn req_auto_003_a_stroke_s_cap_is_read() {
    let cap = |extra: &str| {
        let read = read(&document(4, &line(2, "", &appearance(&[stroke(3.0, extra)], &[]))), true);
        let Shape::Stroke { cap, .. } = element(&read, "vc:2:stroke").shape else { panic!() };
        cap
    };
    assert_eq!(
        (cap(""), cap(r#", "cap": "Butt""#), cap(r#", "cap": "Round""#), cap(r#", "cap": "Square""#)),
        (Cap::Butt, Cap::Butt, Cap::Round, Cap::Square)
    );
}

#[test]
fn req_auto_005_what_an_automatic_stroke_sewn_across_does_not_follow_is_named() {
    let named = |what: &str, hint: &str| (format!("warning SC-W0807: {what}"), hint.to_string());
    let said = |object: &str, auto: bool| -> Vec<(String, String)> {
        read(&document(4, object), auto).warnings.iter().map(|w| (w.to_string(), w.fix.as_ref().map(|f| f.describe()).unwrap_or_default())).collect()
    };
    // A satin column is centred on its path, and as wide as the stroke all along.
    let inside = square(2, 0.0, 0.0, &appearance(&[stroke(3.0, r#", "align": "Inside""#)], &[]));
    assert_eq!(
        said(&inside, true),
        [named(
            "The satin column is centred on its path, where VectorCraft draws the stroke inside it.",
            "Align the stroke to its centre in the Stroke panel."
        )]
    );
    let profile = r#", "profile": {"points": [[0, 0, 0], [0.5, 1, 1], [1, 0, 0]]}"#;
    assert_eq!(
        said(&line(2, "", &appearance(&[stroke(3.0, profile)], &[])), true),
        [named(
            "The satin column is as wide as the stroke all along, without its width profile.",
            "Set the stroke's profile to Uniform in the Stroke panel, or draw the column with 2 rails."
        )]
    );
    // So is the fill of a line wider than 7 mm.
    assert_eq!(
        said(&line(2, "", &appearance(&[stroke(10.0, profile)], &[])), true),
        [named(
            "The fill is as wide as the stroke all along, without its width profile.",
            "Set the stroke's profile to Uniform in the Stroke panel, or make a shape of it with Object › Path › Outline Stroke."
        )]
    );
    // Its caps are followed, and said of none. Nor is anything across a line that runs, or across one sewn
    // without the switch, which runs too.
    for (object, auto, case) in [
        (line(2, "", &appearance(&[stroke(3.0, r#", "cap": "Round""#)], &[])), true, "round caps"),
        (line(2, "", &appearance(&[stroke(10.0, r#", "cap": "Square""#)], &[])), true, "square caps of a fill"),
        (square(2, 0.0, 0.0, &appearance(&[stroke(0.5, &format!(r#", "align": "Inside"{profile}"#))], &[])), true, "a line that runs"),
        (inside, false, "without the switch"),
    ] {
        assert_eq!(said(&object, auto), Vec::<(String, String)>::new(), "{case}");
    }
}

#[test]
fn req_auto_003_a_line_traced_in_vectorcraft_sews_as_wide_and_as_long_as_drawn() {
    // As Image Trace's Create Strokes draws a line: a stroked centre line with round caps, in the group of
    // the trace. It is 50 points long and 2.5 mm wide, and sews as wide once the thread pulls it in: its
    // stitches reach its pull compensation past each edge, where no shape lies beside it (REQ-AUTO-029).
    let traced = group(9, &appearance(&[], &[]), &[line(2, "", &appearance(&[stroke(2.5, r#", "cap": "Round""#)], &[]))]);
    let read = read(&document(4, &traced), true);
    let origin = Point::new(0.0, 0.0).unwrap();
    let design = Design::new(read.design.elements().to_vec(), DesignSettings { origin: Some(origin), ..read.design.settings }).unwrap();
    let outcome = stitchcraft_engine::plan(&design, REFERENCE, &Budget::DEFAULT);
    let points: Vec<Point> = outcome.plan.as_ref().unwrap().stitches().map(|s| s.at).collect();
    let extent = |values: Vec<f64>| values.into_iter().fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
    let (left, right) = extent(points.iter().map(|q| q.x()).collect());
    let (top, bottom) = extent(points.iter().map(|q| q.y()).collect());
    let length = 50.0 * MM_PER_POINT;
    // The needle goes down half a thread, 0.2 mm, inside where the thread ends, the rules' extra width past the edge
    // (REQ-AUTO-270).
    let pull = auto::rules(&stitchcraft_params::ParamSet::new()).unwrap().auto_extra_width_mm.get() - 0.2;
    assert!((top + 1.25 + pull).abs() < 0.05 && (bottom - 1.25 - pull).abs() < 0.05, "as wide as drawn: {top} to {bottom}");
    // Its round caps sew round, up to where a stitch across is 0.8 mm long (REQ-AUTO-282, REQ-SAT-038).
    let tip = ((1.25 + pull) * (1.25 + pull) - 0.4 * 0.4).sqrt();
    assert!((left + tip).abs() < 0.01 && (right - length - tip).abs() < 0.01, "caps included: {left} to {right}");
    assert_eq!(read.warnings.len(), 0, "{:?}", read.warnings);
    let said: Vec<String> = outcome.diagnostics.iter().map(ToString::to_string).collect();
    let rule = "info SC-I0912: This shape sews by the rule column (2.5 mm wide).";
    assert_eq!(said, ["info SC-I0901: 1 shape is digitized automatically: it sews as a satin column.", rule]);
}

#[test]
fn req_vc_016_the_auto_effect_makes_what_it_reaches_automatic_with_its_settings() {
    // The Auto effect on a line, with a narrower widest satin column and the preview's level, which is the
    // plug-in's and no setting; and on a group, whose square is automatic with the group's settings, and
    // whose line with a satin effect of its own sews as that says.
    let settings = r#"{"auto_max_satin_width_mm": 4, "preview_level": "outline"}"#;
    let objects = [
        line(2, "", &effected(&[stroke(3.0, "")], &[("auto", settings)])),
        group(
            5,
            &effected(&[], &[("auto", r#"{"auto_overlap_mm": 0.6}"#)]),
            &[square(6, 120.0, 0.0, &appearance(&[red()], &[])), line(7, "", &appearance(&[stroke(3.0, "")], &["satin"]))],
        ),
    ]
    .join(",");
    for auto in [false, true] {
        let read = read(&document(4, &objects), auto);
        let automatic: Vec<(&str, bool)> = read.design.elements().iter().map(|e| (e.id.as_str(), e.automatic)).collect();
        assert_eq!(automatic, [("vc:2:stroke", true), ("vc:6:fill", true), ("vc:7:satin", false)], "--auto {auto}");
        assert_eq!(common::params(element(&read, "vc:2:stroke")), [("auto_max_satin_width_mm", "4")]);
        assert_eq!(common::params(element(&read, "vc:6:fill")), [("auto_overlap_mm", "0.6")]);
    }
    // A line 5 mm wide sews as a satin column, and with the effect's widest satin column of 4 mm it fills,
    // with the fill's outline after it (REQ-AUTO-051), on a base layer, which is left out here.
    let wide = |effects: &[(&str, &str)]| {
        let read = read(&document(4, &line(2, "", &effected(&[stroke(5.0, "")], effects))), true);
        let (elements, _) = auto::digitized(&read.design, &Budget::DEFAULT);
        elements.iter().filter(|e| !e.id.as_str().starts_with("stitchcraft:base")).map(|e| matches!(e.shape, Shape::Fill { .. })).collect::<Vec<_>>()
    };
    assert_eq!((wide(&[]), wide(&[("auto", settings)])), (vec![false], vec![true, false]));
}

#[test]
fn req_vc_016_an_auto_effect_beside_a_stitch_effect_is_not_used() {
    // The object's fill effect says how it sews, and SC-W0807 says the Auto effect isn't used.
    let beside = read(&document(4, &square(3, 0.0, 0.0, &effected(&[red()], &[("auto", "{}"), ("fill", "{}")]))), false);
    assert_eq!(beside.design.elements().iter().map(|e| (e.id.as_str(), e.automatic)).collect::<Vec<_>>(), [("vc:3:fill", false)]);
    let unused: Vec<&str> = beside.warnings.iter().filter(|w| w.message.contains("Auto")).map(|w| w.message.as_str()).collect();
    assert_eq!(unused, ["The object has StitchCraft's Auto effect beside a stitch effect, which says how it sews: the Auto effect is not used."]);
    // On a group too, whose paths sew by its stitch effect; and a second Auto effect, of which the first is
    // used.
    let fill = group(5, &effected(&[], &[("fill", "{}"), ("auto", "{}")]), &[square(6, 0.0, 0.0, &appearance(&[red()], &[]))]);
    let twice = square(7, 60.0, 0.0, &effected(&[red()], &[("auto", r#"{"auto_overlap_mm": 0.6}"#), ("auto", r#"{"auto_overlap_mm": 1}"#)]));
    let read = read(&document(4, &[fill, twice].join(",")), false);
    let automatic: Vec<(&str, bool)> = read.design.elements().iter().map(|e| (e.id.as_str(), e.automatic)).collect();
    assert_eq!(automatic, [("vc:6:fill", false), ("vc:7:fill", true)]);
    assert_eq!(common::params(element(&read, "vc:7:fill")), [("auto_overlap_mm", "0.6")]);
    let said: Vec<(&str, String)> =
        read.warnings.iter().map(|w| (w.message.as_str(), w.element.as_ref().map_or(String::new(), ToString::to_string))).collect();
    assert_eq!(
        said,
        [
            ("A group has StitchCraft's Auto effect beside a stitch effect, which says how it sews: the Auto effect is not used.", "vc:5".into()),
            ("A second StitchCraft Auto effect is not used: the first is.", "vc:7".into()),
        ]
    );
}

#[test]
fn req_vc_016_the_nearest_stitchcraft_effects_say_how_a_path_sews() {
    // A group's fill effect reaches a square without effects, and a square with an Auto effect of its own is
    // automatic. A group's Auto effect reaches a square through a group without effects, but not a line
    // inside a group with a satin effect, which is nearer.
    let objects = [
        group(
            5,
            &appearance(&[], &["fill"]),
            &[square(6, 0.0, 0.0, &appearance(&[red()], &[])), square(7, 60.0, 0.0, &appearance(&[red()], &["auto"]))],
        ),
        group(
            8,
            &appearance(&[], &["auto"]),
            &[
                group(9, &appearance(&[], &["satin"]), &[line(10, "", &appearance(&[stroke(3.0, "")], &[]))]),
                group(11, &appearance(&[], &[]), &[square(12, 120.0, 0.0, &appearance(&[red()], &[]))]),
            ],
        ),
    ]
    .join(",");
    let read = read(&document(4, &objects), false);
    let automatic: Vec<(&str, bool)> = read.design.elements().iter().map(|e| (e.id.as_str(), e.automatic)).collect();
    assert_eq!(automatic, [("vc:6:fill", false), ("vc:7:fill", true), ("vc:10:satin", false), ("vc:12:fill", true)]);
    // VectorCraft runs the nearer effects on what the farther ones draw, and each is said: nothing else is.
    let levels: Vec<String> =
        read.warnings.iter().filter(|w| w.message.contains("more than one level")).map(|w| w.element.as_ref().unwrap().to_string()).collect();
    assert_eq!(levels, ["vc:7", "vc:10"]);
    assert_eq!(read.warnings.len(), 2, "{:?}", read.warnings);
}

/// A group's Auto effect sets the overlap, and one of its paths has an Auto effect of its own, read.
fn own_auto_inside_an_automatic_group() -> VectorCraft {
    // A group's Auto effect sets the overlap, and one of its paths, named in the Layers panel, has an Auto
    // effect of its own that narrows the widest satin column. VectorCraft stores an effect with every
    // parameter (`merged_params` in its `crates/effects`), so the path's own record holds the overlap at its
    // default, and the path sews by its own record alone: its own settings replace all the group's.
    let named = r#"{"name": "Red fill 2", "id": 6, "appearance": APPEARANCE, "kind": {"type": "path", "path": {"subpaths": [{"closed": true,
        "anchors": [{"p": [0, 0]}, {"p": [40, 0]}, {"p": [40, 40]}, {"p": [0, 40]}]}]}}}"#
        .replace("APPEARANCE", &effected(&[red()], &[("auto", r#"{"auto_max_satin_width_mm": 4, "auto_overlap_mm": 1}"#)]));
    let objects = group(5, &effected(&[], &[("auto", r#"{"auto_overlap_mm": 0.6}"#)]), &[named, square(7, 60.0, 0.0, &appearance(&[red()], &[]))]);
    read(&document(4, &objects), false)
}

#[test]
fn req_vc_034_a_path_s_own_auto_effect_inside_an_automatic_group_is_said_with_the_settings_it_does_not_take() {
    let read = own_auto_inside_an_automatic_group();
    // What sews doesn't change: the path by its own settings, its neighbour by the group's.
    assert_eq!(common::params(element(&read, "vc:6:fill")), [("auto_max_satin_width_mm", "4"), ("auto_overlap_mm", "1")]);
    assert_eq!(common::params(element(&read, "vc:7:fill")), [("auto_overlap_mm", "0.6")]);
    // One notice says so, naming the path as the Layers panel does and the group's setting it doesn't take,
    // in place of SC-W0807's general words on effects from 2 levels.
    let said: Vec<(&str, String, String)> =
        read.warnings.iter().map(|w| (w.code.id(), w.element.as_ref().map_or(String::new(), ToString::to_string), w.message.clone())).collect();
    assert_eq!(
        said,
        [(
            "SC-W0920",
            "vc:6".to_string(),
            "The object \"Red fill 2\" has StitchCraft's Auto effect of its own inside a group with one, and sews by its own settings \
             alone: it doesn't take the group's auto_overlap_mm 0.6 (its own: 1)."
                .to_string()
        )]
    );
}

#[test]
fn diag_sc_w0920_an_object_s_own_auto_effect_inside_a_group_s_is_named_with_the_way_to_take_the_group_s() {
    let read = own_auto_inside_an_automatic_group();
    assert_eq!(read.warnings.len(), 1, "{:?}", read.warnings);
    let said = read.warnings.first().unwrap();
    assert_eq!(said.code.id(), "SC-W0920");
    assert!(said.message.starts_with("The object \"Red fill 2\" has StitchCraft's Auto effect of its own"), "{}", said.message);
    assert_eq!(
        said.fix.as_ref().unwrap().describe(),
        "To sew it by the group's settings, remove its own Auto effect, or set those settings on it too."
    );
}
