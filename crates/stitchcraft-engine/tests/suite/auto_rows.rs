//! Narrow parts sewn as rows (roadmap step M13.97, `REQ-AUTO-226` to `REQ-AUTO-228`): a part of an automatic
//! area narrow enough for satin columns or a line sews as rows of a plain tatami fill, each connected piece a
//! fill of its own with no outline, no underlay of its own and 0.2 mm of pull at its rows' ends. The designs
//! are drawn here in code, as automatic digitizing is given them. A case of the rules for satin columns draws
//! its shapes with `automatic`, which turns the rows off.

// Test code may unwrap, panic and index (clippy.toml allows it in tests, but not in their helpers).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, ElementId, Point};
use stitchcraft_engine::auto::{Digitized, Stitches, digitize, digitized};
use stitchcraft_engine::design::mark::Mark;
use stitchcraft_engine::design::{Design, DesignSettings, Element, Path, Segment, Shape, Subpath};
use stitchcraft_testkit::designs::{BLUE, RED, automatic, fill, in_rows, planned, unbased};

/// A rectangle's corners, from `(x0, y0)` to `(x1, y1)`.
fn rectangle((x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> Vec<(f64, f64)> {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

/// A T of strokes `width` mm wide, 20 mm across and 15 mm tall, its top left at `(x, y)`: one ring.
fn tee((x, y): (f64, f64), width: f64) -> Vec<(f64, f64)> {
    let (left, right) = (x + 10.0 - width / 2.0, x + 10.0 + width / 2.0);
    vec![(x, y), (x + 20.0, y), (x + 20.0, y + width), (right, y + width), (right, y + 15.0), (left, y + 15.0), (left, y + width), (x, y + width)]
}

/// A red area `id` of the rings `rings`, with the settings `params`.
fn shape(id: &str, rings: &[Vec<(f64, f64)>], params: &[(&str, &str)]) -> Element {
    let rings: Vec<&[(f64, f64)]> = rings.iter().map(Vec::as_slice).collect();
    fill(id, &rings, &RED, params)
}

/// What `element`, made automatic as it is, sews as, alone in a design with the default settings.
fn made(element: &Element) -> Digitized {
    digitize(element, &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap()
}

/// How many of `elements` are fills, satin columns and running stitches.
fn kinds(elements: &[Element]) -> [usize; 3] {
    let satin = |e: &Element| e.params.get("satin_column") == Some("true");
    let fills = elements.iter().filter(|e| matches!(e.shape, Shape::Fill { .. })).count();
    let strokes: Vec<&Element> = elements.iter().filter(|e| matches!(e.shape, Shape::Stroke { .. })).collect();
    [fills, strokes.iter().filter(|e| satin(e)).count(), strokes.iter().filter(|e| !satin(e)).count()]
}

/// The shapes and ids of `elements`, which settle what they sew but for their settings.
fn drawn(elements: &[Element]) -> Vec<(String, Shape)> {
    elements.iter().map(|e| (e.id.as_str().to_string(), e.shape.clone())).collect()
}

/// The left and the right of the box round `element`'s outline, in millimetres.
fn across(element: &Element) -> (f64, f64) {
    let xs: Vec<f64> = element.shape.path().points().map(|p| p.x()).collect();
    (xs.iter().copied().fold(f64::INFINITY, f64::min), xs.iter().copied().fold(f64::NEG_INFINITY, f64::max))
}

/// A guide `id` through `points`, an open line.
fn guide(id: &str, points: &[(f64, f64)]) -> Mark {
    let point = |(x, y): (f64, f64)| Point::new(x, y).unwrap();
    let line = Subpath { start: point(points[0]), segments: points[1..].iter().map(|&at| Segment::Line(point(at))).collect(), closed: false };
    Mark { id: ElementId::new(id).unwrap(), shape: Shape::stroke(Path { subpaths: vec![line] }) }
}

#[test]
fn req_auto_226_a_part_narrow_enough_for_satin_sews_rows() {
    // A T of strokes 2 mm wide: with the rows off its parts sew satin columns, as before. With the rows on, its
    // default, the T is one fill and sews no satin, counted as a fill.
    let t = || shape("t", &[tee((0.0, 0.0), 2.0)], &[]);
    let [_, satin, _] = kinds(&made(&automatic(t())).elements);
    assert!(satin > 0);
    let rows = made(&in_rows(t()));
    assert_eq!(kinds(&rows.elements), [1, 0, 0], "{:?}", rows.elements);
    assert_eq!(rows.stitches, Some(Stitches::Fill));
}

#[test]
fn req_auto_226_a_part_narrow_enough_for_a_line_sews_rows() {
    // A strip 0.6 mm wide, narrower than the narrowest satin stroke: with the rows off it runs along its middle;
    // with them on it is a fill.
    let strip = || shape("strip", &[rectangle((0.0, 0.0), (20.0, 0.6))], &[]);
    let [fills, satin, runs] = kinds(&made(&automatic(strip())).elements);
    assert_eq!((fills, satin, runs > 0), (0, 0, true));
    assert_eq!(kinds(&made(&in_rows(strip())).elements), [1, 0, 0]);
}

#[test]
fn req_auto_226_a_shape_that_names_its_stitch_sews_as_named() {
    // The T asking for satin columns, or for a running stitch, sews as it does with the rows off.
    for stitch in ["satin", "run"] {
        let t = |rows: &str| shape("t", &[tee((0.0, 0.0), 2.0)], &[("auto_stitch", stitch), ("auto_narrow_rows", rows)]);
        let (on, off) = (made(&in_rows(t("true"))), made(&in_rows(t("false"))));
        assert_eq!(drawn(&on.elements), drawn(&off.elements), "{stitch}");
        assert_eq!(kinds(&on.elements)[0], 0, "{stitch}: {:?}", on.elements);
    }
}

#[test]
fn req_auto_226_a_part_too_wide_for_a_column_fills_as_before() {
    // A square 30 mm across has no part narrow enough for a column: it is itself, with the rows on or off.
    let square = |rows: &str| shape("square", &[rectangle((0.0, 0.0), (30.0, 30.0))], &[("auto_narrow_rows", rows)]);
    let (on, off) = (made(&in_rows(square("true"))), made(&in_rows(square("false"))));
    assert_eq!(drawn(&on.elements), drawn(&off.elements));
    assert_eq!(on.elements[0].params.get("fill_underlay"), None);
}

#[test]
fn req_auto_226_a_shape_filled_whole_plans_the_same_stitches() {
    // The photo style fills every shape (`auto_stitch` fill, REQ-AUTO-222): a T and a strip so plan the same
    // stitches with the rows on as with them off.
    let design = |rows: &str| {
        let set = [("auto_stitch", "fill"), ("auto_narrow_rows", rows)];
        unbased(vec![
            in_rows(shape("t", &[tee((0.0, 0.0), 2.0)], &set)),
            in_rows(fill("strip", &[&rectangle((0.0, 20.0), (20.0, 20.6))], &BLUE, &set)),
        ])
    };
    let stitches = |rows: &str| planned(design(rows)).plan.unwrap().stitches().copied().collect::<Vec<_>>();
    let on = stitches("true");
    assert!(!on.is_empty());
    assert_eq!(on, stitches("false"));
}

#[test]
fn req_auto_227_each_connected_piece_is_a_fill_of_its_own() {
    // One area of 2 T's apart: 2 fills, the first with the area's name and the second numbered.
    let tees = made(&in_rows(shape("tees", &[tee((0.0, 0.0), 2.0), tee((30.0, 0.0), 2.0)], &[])));
    let ids: Vec<&str> = tees.elements.iter().map(|e| e.id.as_str()).collect();
    assert_eq!((kinds(&tees.elements), ids), ([2, 0, 0], vec!["tees", "tees#2"]));
    // A square with an arm 2 mm wide: the arm, a part for a column, and the square, a filled part, are one
    // piece, so one fill.
    let flag = vec![(0.0, 0.0), (12.0, 0.0), (12.0, 5.0), (30.0, 5.0), (30.0, 7.0), (12.0, 7.0), (12.0, 12.0), (0.0, 12.0)];
    let [_, satin, _] = kinds(&made(&automatic(shape("flag", std::slice::from_ref(&flag), &[]))).elements);
    assert!(satin > 0);
    assert_eq!(kinds(&made(&in_rows(shape("flag", &[flag], &[]))).elements), [1, 0, 0]);
}

#[test]
fn req_auto_227_the_pieces_of_one_shape_reach_under_none_of_each_other() {
    // 2 bars 2 mm wide that rounding left a hair apart, 0.005 mm: 2 pieces, and neither reaches under the
    // other by the overlap.
    let bars = in_rows(shape("bars", &[rectangle((0.0, 0.0), (10.0, 2.0)), rectangle((10.005, 0.0), (20.0, 2.0))], &[]));
    let design = Design::new(unbased(vec![bars]), DesignSettings::default()).unwrap();
    let (elements, _) = digitized(&design, &Budget::DEFAULT);
    let fills: Vec<(f64, f64)> = elements.iter().filter(|e| matches!(e.shape, Shape::Fill { .. })).map(across).collect();
    assert_eq!(fills.len(), 2, "{elements:?}");
    let (left, right) = if fills[0].0 < fills[1].0 { (fills[0], fills[1]) } else { (fills[1], fills[0]) };
    assert!(left.1 <= 10.001 && right.0 >= 10.004, "the pieces sew {left:?} and {right:?}");
}

#[test]
fn req_auto_228_a_fill_of_rows_sews_no_underlay_and_as_wide_as_its_piece() {
    let rows = made(&in_rows(shape("t", &[tee((0.0, 0.0), 2.0)], &[])));
    let fill = &rows.elements[0];
    for (key, value) in [("fill_method", "tatami_fill"), ("fill_underlay", "false"), ("expand_mm", "0")] {
        assert_eq!(fill.params.get(key), Some(value), "{key}: {:?}", fill.params);
    }
    assert_eq!(fill.params.get("pull_compensation_mm"), None);
}

#[test]
fn req_auto_228_no_fill_of_a_shape_sewn_as_rows_sews_an_outline() {
    // With the outline on, a square alone keeps its outline, a stroke after it. A square with an arm 2 mm wide,
    // and a guide down the square that steers it, sews its pieces and its guided fill with none.
    let outlined = |id: &str, ring: Vec<(f64, f64)>| in_rows(shape(id, &[ring], &[("auto_fill_outline", "true")]));
    let sewn = |element: Element, guides: Vec<Mark>| {
        let mut design = Design::new(unbased(vec![element]), DesignSettings::default()).unwrap();
        design.guides = guides;
        digitized(&design, &Budget::DEFAULT).0.into_owned()
    };
    let alone = sewn(outlined("square", rectangle((0.0, 0.0), (20.0, 20.0))), Vec::new());
    assert_eq!(kinds(&alone)[2], 1, "{alone:?}");
    let flag = vec![(0.0, 0.0), (20.0, 0.0), (20.0, 9.0), (40.0, 9.0), (40.0, 11.0), (20.0, 11.0), (20.0, 20.0), (0.0, 20.0)];
    let steered = sewn(outlined("flag", flag), vec![guide("guide", &[(5.0, -1.0), (4.0, 10.0), (5.0, 21.0)])]);
    assert!(steered.iter().any(|e| e.params.get("fill_method") == Some("guided_fill")), "{steered:?}");
    assert_eq!(kinds(&steered)[1..], [0, 0], "{steered:?}");
}
