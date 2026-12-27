//! Automatic shapes beside each other (`REQ-AUTO-007` to `REQ-AUTO-009`): an area reaches the overlap, 1 mm,
//! under the shapes sewn after it that it touches, and is cut away under the areas sewn after it that cover it; a speck
//! merges into the area it shares the longest edge with; and the picture's background is left out.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Diagnostic};
use stitchcraft_engine::auto::{PAPER, PAPER_LOWEST, digitized};
use stitchcraft_engine::design::{Design, DesignSettings, Element, Shape};
use stitchcraft_engine::normalize::region::{self, Region};
use stitchcraft_plan::{Rgb, Thread};
use stitchcraft_testkit::designs::{BLUE, RED, along, automatic, fill, messages, planned, polylines, rings, unbased, widened};

/// An automatic rectangle `id` from `(x0, y0)` to `(x1, y1)`.
fn rect(id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> Element {
    automatic(fill(id, &[&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]], &RED, &[]))
}

/// `element` as a picture's paper, in white. Paper is looked for as the lowest shape alone, so that `REQ-AUTO-009` is what finds it.
fn on_paper(mut element: Element) -> Element {
    element.thread = Thread::new(Rgb::new(255, 255, 255));
    element.params.set(PAPER, PAPER_LOWEST);
    element
}

/// An automatic rectangle `id` from `(x0, y0)` to `(x1, y1)` with a rectangular hole from `(a0, b0)` to
/// `(a1, b1)`, drawn the other way round, so that the nonzero rule leaves it empty.
fn holed(id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64), (a0, b0): (f64, f64), (a1, b1): (f64, f64)) -> Element {
    automatic(fill(id, &[&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], &[(a0, b0), (a0, b1), (a1, b1), (a1, b0)]], &BLUE, &[]))
}

/// A line along `points` with no settings, `width` millimetres wide.
fn line(id: &str, points: &[(f64, f64)], width: f64) -> Element {
    automatic(widened(along(id, polylines(&[points]), &RED, &[]), width))
}

/// The elements `elements` are sewn as, in a design with the default settings, and what is said of them.
fn sewn(elements: Vec<Element>) -> (Vec<Element>, Vec<Diagnostic>) {
    let design = Design::new(unbased(elements), DesignSettings::default()).unwrap();
    let (out, said) = digitized(&design, &Budget::DEFAULT);
    (out.into_owned(), said)
}

/// The element named `id` among `elements`.
fn named<'e>(elements: &'e [Element], id: &str) -> &'e Element {
    elements.iter().find(|element| element.id.as_str() == id).unwrap_or_else(|| panic!("no `{id}` among {:?}", ids(elements)))
}

/// The ids of `elements`, in order.
fn ids(elements: &[Element]) -> Vec<&str> {
    elements.iter().map(|element| element.id.as_str()).collect()
}

/// The area the fill `element` sews.
fn region_of(element: &Element) -> Region {
    let Shape::Fill { path, rule, .. } = &element.shape else { panic!("`{}` is not a fill: {:?}", element.id, element.shape) };
    region::build(path, *rule, &mut Budget::DEFAULT.meter()).unwrap().region
}

/// The area the fill `element` sews, in square millimetres.
fn area(element: &Element) -> f64 {
    region_of(element).area()
}

/// The box around the area the fill `element` sews: least x and y, then greatest.
fn bounds(element: &Element) -> [f64; 4] {
    let region = region_of(element);
    let points = || region.parts.iter().flat_map(|part| part.outline.iter());
    let least = |of: fn(&stitchcraft_core::Point) -> f64| points().map(of).fold(f64::INFINITY, f64::min);
    let most = |of: fn(&stitchcraft_core::Point) -> f64| points().map(of).fold(f64::NEG_INFINITY, f64::max);
    [least(|p| p.x()), least(|p| p.y()), most(|p| p.x()), most(|p| p.y())]
}

/// What is said with `code`, as a user reads it.
fn said(diagnostics: &[Diagnostic], code: Code) -> Vec<String> {
    diagnostics.iter().filter(|d| d.code == code).map(ToString::to_string).collect()
}

/// Whether `got` is within `slack` of `want`.
fn near(got: f64, want: f64, slack: f64) -> bool {
    (got - want).abs() <= slack
}

/// Twice the shapes' tolerance, how far apart 2 shapes may be and still touch: an area that reaches under
/// a shape may reach that much past the shape's edge where the edge ends, give or take rounding.
const TOUCHING: f64 = stitchcraft_engine::auto::TOUCHING + 1e-9;

/// How much more than the strip along an edge 2 areas share an area may gain reaching under the other:
/// past each end of the edge, a strip [`TOUCHING`] wide, as long as the overlap and [`TOUCHING`] together.
const PAST_ENDS: f64 = 2.0 * (OVERLAP + TOUCHING) * TOUCHING;

/// The overlap an automatic area reaches under its neighbours with by default, in millimetres
/// (`REQ-AUTO-029`).
const OVERLAP: f64 = 1.0;

/// How far an automatic area reaches under an area across its rows by default, in millimetres: its pull
/// compensation (`REQ-AUTO-067`). The rows of these cases run along x.
const ACROSS: f64 = 0.4;

#[test]
fn req_auto_007_an_area_reaches_the_overlap_under_the_area_sewn_after_it_that_it_touches() {
    let (out, diagnostics) =
        sewn(vec![rect("left", (0.0, 0.0), (10.0, 10.0)), rect("right", (10.0, 0.0), (20.0, 10.0)), rect("apart", (21.0, 0.0), (31.0, 10.0))]);
    assert_eq!(ids(&out), ["left", "right", "apart"]);
    // `left` grows 1 mm into `right` along the edge they share, and nowhere else.
    let left = named(&out, "left");
    let [x0, y0, x1, y1] = bounds(left);
    assert!(near(x1, 10.0 + OVERLAP, 1e-6) && near(x0, 0.0, 1e-9), "{:?}", bounds(left));
    assert!(near(y0, 0.0, TOUCHING) && near(y1, 10.0, TOUCHING), "{:?}", bounds(left));
    assert!(near(area(left), 110.0, PAST_ENDS), "{}", area(left));
    // `right` touches no shape sewn after it, 1 mm from `apart`, and the last is sewn last: both as drawn.
    for (id, element) in [("right", rect("right", (10.0, 0.0), (20.0, 10.0))), ("apart", rect("apart", (21.0, 0.0), (31.0, 10.0)))] {
        assert_eq!(named(&out, id).shape, element.shape, "{id}");
    }
    assert_eq!(said(&diagnostics, Code::AutoUnder), ["info SC-I0904: 1 area reaches 1 mm under the shapes sewn after it that it touches."]);
}

#[test]
fn req_auto_007_areas_reach_under_the_shape_sewn_after_them_both() {
    // 2 squares, one on the other, and a bar beside both, sewn after them: the lower square reaches under the
    // upper one, along whose edge its rows run, and under the bar, where they end, and the upper square
    // under the bar. Where the squares meet beside the bar, each would reach round its corner under the bar,
    // a quarter of an ellipse: the lower square, sewn first, does, and the upper one gives up what it sewed
    // there and its own quarter beside it (REQ-AUTO-067).
    let (out, diagnostics) =
        sewn(vec![rect("low", (0.0, 0.0), (10.0, 10.0)), rect("high", (0.0, 10.0), (10.0, 20.0)), rect("bar", (10.0, 0.0), (20.0, 20.0))]);
    let corner = std::f64::consts::PI * OVERLAP * ACROSS / 4.0;
    let low = 100.0 + 10.0 * OVERLAP + 10.0 * ACROSS + corner;
    assert!(near(area(named(&out, "low")), low, 2.0 * PAST_ENDS), "{}", area(named(&out, "low")));
    assert!(near(area(named(&out, "high")), 100.0 + 10.0 * OVERLAP - corner, PAST_ENDS), "{}", area(named(&out, "high")));
    let [x0, y0, x1, y1] = bounds(named(&out, "low"));
    assert!(
        near(x0, 0.0, TOUCHING) && near(y0, 0.0, TOUCHING) && near(x1, 10.0 + OVERLAP, 1e-6) && near(y1, 10.0 + ACROSS, 1e-6),
        "{:?}",
        bounds(named(&out, "low"))
    );
    assert_eq!(said(&diagnostics, Code::AutoUnder), ["info SC-I0904: 2 areas reach 1 mm under the shapes sewn after them that they touch."]);
}

#[test]
fn req_auto_007_an_area_reaches_under_no_shape_that_comes_near_without_touching() {
    // 0.2 mm apart, the squares don't touch: the band round the first that lies under the second would be a
    // part of its own, and is left out.
    let (out, diagnostics) = sewn(vec![rect("left", (0.0, 0.0), (10.0, 10.0)), rect("right", (10.2, 0.0), (20.0, 10.0))]);
    assert_eq!(named(&out, "left").shape, rect("left", (0.0, 0.0), (10.0, 10.0)).shape);
    assert!(said(&diagnostics, Code::AutoUnder).is_empty());
    // 0.05 mm apart, within twice the shapes' tolerance, they touch, and the gap closes.
    let (out, _) = sewn(vec![rect("left", (0.0, 0.0), (10.0, 10.0)), rect("right", (10.05, 0.0), (20.0, 10.0))]);
    let left = named(&out, "left");
    assert_eq!(region_of(left).parts.len(), 1);
    assert!(near(bounds(left)[2], 10.0 + OVERLAP, 1e-6), "{:?}", bounds(left));
}

#[test]
fn req_auto_007_an_area_reaches_under_a_shape_only_where_they_touch() {
    // An L sewn after the square touches its top edge from x = 8 to 10, then runs down its right side 0.2 mm
    // from it, too far to touch.
    let ell = automatic(fill("ell", &[&[(8.0, 10.0), (10.2, 10.0), (10.2, 0.0), (20.0, 0.0), (20.0, 12.0), (8.0, 12.0)]], &BLUE, &[]));
    let (out, _) = sewn(vec![rect("square", (0.0, 0.0), (10.0, 10.0)), ell]);
    // The square reaches 0.4 mm under the L along the 2 mm they share, where its rows run along the edge,
    // and round the corner there, and no further down its right side than the overlap from that corner.
    let square = named(&out, "square");
    // Round the corner it reaches a quarter of an ellipse above the corner and less than one beside it.
    let corner = std::f64::consts::PI * OVERLAP * ACROSS / 4.0;
    assert!(near(area(square), 100.0 + 2.0 * ACROSS + 1.5 * corner, 0.5 * corner + PAST_ENDS), "{}", area(square));
    let region = region_of(square);
    let beside =
        region.parts.iter().flat_map(|part| part.outline.iter()).filter(|p| p.x() > 10.0 + 1e-9).map(|p| p.y()).fold(f64::INFINITY, f64::min);
    assert!(beside > 10.0 - OVERLAP - TOUCHING, "{beside}");
}

#[test]
fn req_auto_007_an_area_covered_by_an_area_sewn_after_it_is_cut_away_the_overlap_inside_its_edge() {
    // A shape away from the others, so that the lowest is no background (REQ-AUTO-009).
    let far = || rect("far", (40.0, 0.0), (45.0, 5.0));
    let over = || rect("over", (10.0, 10.0), (20.0, 20.0));
    // Traced with its colours stacked, the lower area runs on under the upper one.
    let (stacked, stacked_said) = sewn(vec![rect("under", (0.0, 0.0), (30.0, 30.0)), over(), far()]);
    // Traced with its colours abutting, the lower area has a hole where the upper one is, 10 mm from its
    // edges, wider than a satin column: so it has no narrow parts (REQ-AUTO-019).
    let (abutting, abutting_said) = sewn(vec![holed("under", (0.0, 0.0), (30.0, 30.0), (10.0, 10.0), (20.0, 20.0)), over(), far()]);
    // Either way, the upper area fills a hole of the lower one, which is digitized whole under it
    // (REQ-AUTO-023) and sewn up to 1 mm inside its edge: 900 mm² less an 8 mm square.
    for (out, said_of) in [(&stacked, &stacked_said), (&abutting, &abutting_said)] {
        assert!(near(area(named(out, "under")), 900.0 - 8.0 * 8.0, 0.05), "{}", area(named(out, "under")));
        assert_eq!(named(out, "over").shape, over().shape);
        assert_eq!(said(said_of, Code::AutoUnder), ["info SC-I0904: 1 area is cut away under the areas sewn after it, 1 mm inside their edges."]);
    }
    // So the stacked trace sews the stitches of the abutting one.
    let stitches = |elements: Vec<Element>| planned(elements).plan.unwrap().stitches().count();
    let stacked_stitches = stitches(vec![rect("under", (0.0, 0.0), (30.0, 30.0)), over(), far()]);
    let abutting_stitches = stitches(vec![holed("under", (0.0, 0.0), (30.0, 30.0), (10.0, 10.0), (20.0, 20.0)), over(), far()]);
    let apart = stacked_stitches.abs_diff(abutting_stitches) as f64 / abutting_stitches as f64;
    assert!(apart < 0.02, "stacked {stacked_stitches}, abutting {abutting_stitches}");
}

#[test]
fn req_auto_007_an_area_covered_whole_by_an_area_sewn_after_it_sews_nothing() {
    // It stops the machine after it, which it can't where it sews nothing: the stop is left out, as after
    // any element that sews nothing, and of the shapes digitized the 2 that sew are counted, `far` a square
    // narrower than a satin column, a dot, filled (REQ-AUTO-016).
    let hidden = automatic(fill("hidden", &[&[(5.0, 5.0), (8.0, 5.0), (8.0, 8.0), (5.0, 8.0)]], &RED, &[("stop_after", "true")]));
    let (out, diagnostics) = sewn(vec![hidden, rect("cover", (0.0, 0.0), (20.0, 20.0)), rect("far", (30.0, 0.0), (35.0, 5.0))]);
    assert_eq!(ids(&out), ["cover", "far"]);
    let hidden = diagnostics.iter().find(|d| d.code == Code::AutoUnder).unwrap();
    assert_eq!(hidden.to_string(), "info SC-I0904: This area is covered by the areas sewn after it, so it sews nothing.");
    assert_eq!(hidden.element.as_ref().map(|id| id.as_str()), Some("hidden"));
    let stop = diagnostics.iter().find(|d| d.code == Code::TrimOrStopLeftOut).unwrap();
    assert_eq!(stop.to_string(), "warning SC-W0505: This element sews no stitch, so the stop after it is left out.");
    assert_eq!(stop.element.as_ref().map(|id| id.as_str()), Some("hidden"));
    assert_eq!(said(&diagnostics, Code::AutoDigitized), ["info SC-I0901: 2 shapes are digitized automatically: both sew as tatami fills."]);
}

#[test]
fn req_auto_007_an_area_covered_whole_sews_nothing_however_near_the_edge_of_what_covers_it() {
    // 60 mm² under the cover's left edge: cut 1 mm inside that edge, it would leave a sliver 0.9 mm wide
    // that the cover sews over. It is 7.5 mm wide, wider than a satin column, which a part as narrow as that
    // sews as (REQ-AUTO-016).
    let (out, diagnostics) =
        sewn(vec![rect("hidden", (0.1, 2.0), (7.6, 10.0)), rect("cover", (0.0, 0.0), (20.0, 20.0)), rect("far", (30.0, 0.0), (35.0, 5.0))]);
    assert_eq!(ids(&out), ["cover", "far"]);
    assert_eq!(said(&diagnostics, Code::AutoUnder), ["info SC-I0904: This area is covered by the areas sewn after it, so it sews nothing."]);
    // A part of an area that lies under the cover whole is left out, and the rest is cut away as usual.
    let (out, diagnostics) = sewn(vec![
        automatic(fill(
            "parts",
            &[&[(0.1, 2.0), (7.6, 2.0), (7.6, 10.0), (0.1, 10.0)], &[(-10.0, 0.0), (-1.0, 0.0), (-1.0, 10.0), (-10.0, 10.0)]],
            &RED,
            &[],
        )),
        rect("cover", (0.0, 0.0), (20.0, 20.0)),
        rect("far", (30.0, 0.0), (35.0, 5.0)),
    ]);
    assert!(near(area(named(&out, "parts")), 90.0, 1e-9), "{}", area(named(&out, "parts")));
    // The part under the cover sews nothing as the layers are flattened (REQ-AUTO-023), and the rest, 1 mm
    // from the cover, neither reaches under it nor is cut away.
    assert!(said(&diagnostics, Code::AutoUnder).is_empty(), "{:?}", said(&diagnostics, Code::AutoUnder));
    assert_eq!(said(&diagnostics, Code::AutoLayers), ["info SC-I0908: 1 area sews only what shows of it under the areas drawn over it."]);
}

#[test]
fn req_auto_007_an_area_that_bounds_nothing_is_left_to_its_fill() {
    // Drawn along a line, a fill bounds no area: it is sewn as drawn, and its fill says that it sews nothing.
    let flat = || automatic(fill("flat", &[&[(0.0, 0.0), (10.0, 0.0), (20.0, 0.0)]], &RED, &[]));
    let square = || rect("square", (0.0, 5.0), (10.0, 15.0));
    let (out, diagnostics) = sewn(vec![flat(), square()]);
    assert_eq!(ids(&out), ["flat", "square"]);
    assert!(said(&diagnostics, Code::AutoUnder).is_empty(), "{:?}", said(&diagnostics, Code::AutoUnder));
    let said = messages(&planned(vec![flat(), square()]));
    assert!(said.iter().any(|m| m == "warning SC-W0303: This fill bounds no area under its fill rule, so it sews nothing."), "{said:?}");
}

#[test]
fn req_auto_007_a_column_or_a_line_sewn_after_an_area_goes_over_it() {
    // A satin column 3 mm wide across the square, and a running line 0.5 mm wide across it too.
    let column = line("column", &[(-5.0, 5.0), (15.0, 5.0)], 3.0);
    let running = line("running", &[(-5.0, 2.0), (15.0, 2.0)], 0.5);
    let (out, _) = sewn(vec![rect("square", (0.0, 0.0), (10.0, 10.0)), column, running]);
    // The square is sewn whole, and reaches 1 mm under the column where the column crosses its edges, on
    // both sides: 2 strips 1 mm by 3 mm. A running line is too narrow to reach under.
    let square = named(&out, "square");
    assert!(near(area(square), 100.0 + 2.0 * OVERLAP * 3.0, 4.0 * OVERLAP * TOUCHING), "{}", area(square));
    let [x0, y0, x1, y1] = bounds(square);
    assert!(near(x0, -OVERLAP, 1e-6) && near(x1, 10.0 + OVERLAP, 1e-6) && near(y0, 0.0, 1e-9) && near(y1, 10.0, 1e-9), "{:?}", bounds(square));
}

#[test]
fn req_auto_007_an_area_reaches_under_a_satin_column_whichever_way_its_rails_are_drawn() {
    // A satin column with settings along the square's top edge, 3 mm wide, its second rail drawn the way
    // the first is and drawn back: it is sewn alike, its rails turned to run the same way.
    for second in [[(0.0, 13.0), (10.0, 13.0)], [(10.0, 13.0), (0.0, 13.0)]] {
        let column = along("column", polylines(&[&[(0.0, 10.0), (10.0, 10.0)], &second]), &BLUE, &[("satin_column", "true")]);
        let (out, _) = sewn(vec![rect("square", (0.0, 0.0), (10.0, 10.0)), column]);
        let square = named(&out, "square");
        assert!(near(area(square), 110.0, PAST_ENDS), "{second:?}: {}", area(square));
    }
}

#[test]
fn req_auto_007_shapes_with_settings_are_sewn_as_drawn() {
    let set = |element: Element| Element { automatic: false, ..element };
    // A shape with settings doesn't reach under the shapes after it...
    let (out, _) = sewn(vec![set(rect("left", (0.0, 0.0), (10.0, 10.0))), rect("right", (10.0, 0.0), (20.0, 10.0))]);
    assert_eq!(area(named(&out, "left")), 100.0);
    // ...but an automatic area reaches under one sewn after it.
    let (out, _) = sewn(vec![rect("left", (0.0, 0.0), (10.0, 10.0)), set(rect("right", (10.0, 0.0), (20.0, 10.0)))]);
    assert!(near(area(named(&out, "left")), 110.0, PAST_ENDS), "{}", area(named(&out, "left")));
    assert_eq!(area(named(&out, "right")), 100.0);
}

#[test]
fn req_auto_008_a_speck_in_a_hole_merges_into_the_area_around_it() {
    let (out, diagnostics) = sewn(vec![
        holed("big", (0.0, 0.0), (20.0, 20.0), (9.55, 9.55), (10.45, 10.45)),
        rect("speck", (9.55, 9.55), (10.45, 10.45)),
        rect("far", (30.0, 0.0), (35.0, 5.0)),
    ]);
    assert_eq!(ids(&out), ["big", "far"]);
    assert!(near(area(named(&out, "big")), 400.0, 1e-9), "no hole shows where the speck was: {}", area(named(&out, "big")));
    let speck = diagnostics.iter().find(|d| d.code == Code::AutoSpeck).unwrap();
    assert_eq!(
        (speck.to_string(), speck.element.as_ref().map(|id| id.as_str().to_string())),
        (
            "info SC-I0905: This area of 0.81 mm² is too small to sew, so it is merged into `big`, which it shares the longest edge with."
                .to_string(),
            Some("speck".to_string())
        )
    );
}

#[test]
fn req_auto_008_a_speck_merges_into_the_area_it_shares_the_longest_edge_with() {
    // The speck shares 0.8 mm of edge with `left` and 1 mm with `right`.
    let (out, diagnostics) =
        sewn(vec![rect("left", (0.0, 0.0), (10.0, 10.0)), rect("right", (10.0, 1.0), (20.0, 10.0)), rect("speck", (10.0, 0.2), (11.0, 1.0))]);
    assert_eq!(ids(&out), ["left", "right"]);
    assert!(near(area(named(&out, "right")), 90.0 + 0.8, 1e-9), "{}", area(named(&out, "right")));
    assert_eq!(
        said(&diagnostics, Code::AutoSpeck),
        ["info SC-I0905: This area of 0.8 mm² is too small to sew, so it is merged into `right`, which it shares the longest edge with."]
    );
}

#[test]
fn req_auto_008_a_part_too_small_to_sew_rejoins_the_rest_of_its_area_when_it_shares_the_longest_edge_with_it() {
    // A part 0.02 mm from the square it was traced with, nearer than twice the shapes' tolerance: the gap
    // closes.
    let (out, diagnostics) = sewn(vec![
        automatic(fill(
            "parts",
            &[&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], &[(10.02, 0.0), (10.52, 0.0), (10.52, 1.0), (10.02, 1.0)]],
            &RED,
            &[],
        )),
        rect("far", (30.0, 0.0), (35.0, 5.0)),
    ]);
    assert_eq!(ids(&out), ["parts", "far"]);
    let parts = named(&out, "parts");
    assert_eq!(region_of(parts).parts.len(), 1);
    assert!(area(parts) > 100.5 && near(bounds(parts)[2], 10.52, TOUCHING), "{} {:?}", area(parts), bounds(parts));
    assert_eq!(
        said(&diagnostics, Code::AutoSpeck),
        [
            "info SC-I0905: A part of this area, of 0.5 mm², is too small to sew, so it is joined to the rest of this area, which it shares the longest edge with."
        ]
    );
}

#[test]
fn req_auto_008_a_speck_that_shares_no_edge_is_left_out() {
    let (out, diagnostics) = sewn(vec![
        rect("square", (0.0, 0.0), (10.0, 10.0)),
        rect("lone", (30.0, 30.0), (30.5, 30.5)),
        // A part of an area that small, away from every other area.
        automatic(fill(
            "parts",
            &[&[(0.0, 20.0), (10.0, 20.0), (10.0, 30.0), (0.0, 30.0)], &[(12.0, 20.0), (12.8, 20.0), (12.8, 20.8), (12.0, 20.8)]],
            &RED,
            &[],
        )),
        // An area of exactly 1 mm² is no speck, and one a little smaller is named under 1 mm².
        rect("square-mm", (40.0, 0.0), (41.0, 1.0)),
        rect("nearly", (40.0, 5.0), (40.996, 6.0)),
        // A speck in a hole that touches none of its edges.
        holed("ring", (50.0, 0.0), (70.0, 20.0), (58.0, 8.0), (62.0, 12.0)),
        rect("inside", (59.75, 9.75), (60.25, 10.25)),
    ]);
    assert_eq!(ids(&out), ["square", "parts", "square-mm", "ring"]);
    assert!(near(area(named(&out, "parts")), 100.0, 1e-9), "{}", area(named(&out, "parts")));
    assert_eq!(
        said(&diagnostics, Code::AutoSpeck),
        [
            "info SC-I0905: This area of 0.25 mm² is too small to sew and shares no edge with an automatic area, so it is left out.",
            "info SC-I0905: A part of this area, of 0.64 mm², is too small to sew and shares no edge with an automatic area, so it is left out.",
            "info SC-I0905: This area of 0.99 mm² is too small to sew and shares no edge with an automatic area, so it is left out.",
            "info SC-I0905: This area of 0.25 mm² is too small to sew and shares no edge with an automatic area, so it is left out.",
        ]
    );
    // A speck with settings is sewn as they say.
    let (out, diagnostics) =
        sewn(vec![rect("square", (0.0, 0.0), (10.0, 10.0)), Element { automatic: false, ..rect("dot", (30.0, 30.0), (30.5, 30.5)) }]);
    assert_eq!(ids(&out), ["square", "dot"]);
    assert!(said(&diagnostics, Code::AutoSpeck).is_empty());
}

/// A rectangle from its first corner to its second.
type Corners = ((f64, f64), (f64, f64));

/// An automatic fill `id` of the rectangles `parts`: one shape, as the letters of a word drawn as one path are.
fn word(id: &str, parts: &[Corners]) -> Element {
    let rings: Vec<[(f64, f64); 4]> = parts.iter().map(|&((x0, y0), (x1, y1))| [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]).collect();
    let rings: Vec<&[(f64, f64)]> = rings.iter().map(|ring| ring.as_slice()).collect();
    automatic(fill(id, &rings, &RED, &[]))
}

/// What is said of a speck of `area` that sews as it is drawn, beside the rest of its shape: the whole of its
/// area when `whole`, as a piece that its narrow letter left alone is.
fn kept_said(whole: bool, area: &str) -> String {
    let this = if whole { format!("This area of {area} mm²") } else { format!("A part of this area, of {area} mm²,") };
    format!(
        "info SC-I0905: {this} is too small to sew on its own and shares no edge with an automatic area, but it is \
         at least 0.3 mm wide and lies within 1 mm of a part its shape sews, so it is sewn as it is drawn."
    )
}

/// What is said of a speck of `area` that is left out.
fn left_out_said(area: &str) -> String {
    format!("info SC-I0905: A part of this area, of {area} mm², is too small to sew and shares no edge with an automatic area, so it is left out.")
}

#[test]
fn req_auto_008_the_dot_of_an_i_over_its_stem_sews_as_it_is_drawn() {
    // A stem 0.8 mm wide and 4 mm tall, its dot 0.8 mm square, 0.5 mm above it: 0.57 mm wide on average.
    let stem = ((0.0, 0.0), (0.8, 4.0));
    let (out, diagnostics) = sewn(vec![word("i", &[stem, ((0.0, 4.5), (0.8, 5.3))]), rect("far", (30.0, 0.0), (35.0, 5.0))]);
    // The stem is narrow and sews as rows, a piece of its own (`REQ-AUTO-227`); the dot stays the area.
    assert_eq!(ids(&out), ["i", "i#2", "far"]);
    let i = named(&out, "i");
    assert!(near(area(i), 0.64, 1e-9), "{}", area(i));
    assert!(near(bounds(i)[1], 4.5, 1e-9) && near(bounds(i)[3], 5.3, 1e-9), "the dot sews where it is drawn: {:?}", bounds(i));
    assert_eq!(said(&diagnostics, Code::AutoSpeck), [kept_said(true, "0.64")]);
}

#[test]
fn req_auto_008_a_full_stop_after_its_letter_sews_as_it_is_drawn() {
    // A letter 2 mm wide, and its stop 0.6 mm square 0.6 mm after it.
    let (out, diagnostics) = sewn(vec![word("l.", &[((0.0, 0.0), (2.0, 4.0)), ((2.6, 0.0), (3.2, 0.6))]), rect("far", (30.0, 0.0), (35.0, 5.0))]);
    let stop = named(&out, "l.");
    assert!(near(area(stop), 8.0 + 0.36, 1e-9) && near(bounds(stop)[2], 3.2, 1e-9), "{} {:?}", area(stop), bounds(stop));
    assert_eq!(said(&diagnostics, Code::AutoSpeck), [kept_said(false, "0.36")]);
}

#[test]
fn req_auto_008_a_thin_stem_beside_the_letters_of_its_word_sews_as_it_is_drawn() {
    // An l 1 mm wide and an i's stem 0.35 mm wide and 2.5 mm tall 0.5 mm from it, 0.35 mm wide on average.
    let (out, diagnostics) = sewn(vec![word("li", &[((0.0, 0.0), (1.0, 5.0)), ((1.5, 0.0), (1.85, 2.5))]), rect("far", (30.0, 0.0), (35.0, 5.0))]);
    // The l is narrow and sews as rows, a piece of its own (`REQ-AUTO-227`); the stem stays the area.
    assert_eq!(ids(&out), ["li", "li#2", "far"]);
    assert!(near(area(named(&out, "li")), 0.875, 1e-6), "{}", area(named(&out, "li")));
    assert_eq!(said(&diagnostics, Code::AutoSpeck), [kept_said(true, "0.88")]);
}

#[test]
fn req_auto_008_a_sliver_narrower_than_0_3_mm_beside_a_part_that_sews_is_left_out() {
    // 0.25 mm wide and 3 mm long, 0.5 mm from a letter: 0.25 mm wide on average.
    let (out, diagnostics) =
        sewn(vec![word("sliver", &[((0.0, 0.0), (3.0, 4.0)), ((3.5, 0.0), (3.75, 3.0))]), rect("far", (30.0, 0.0), (35.0, 5.0))]);
    assert!(near(area(named(&out, "sliver")), 12.0, 1e-9), "{}", area(named(&out, "sliver")));
    assert_eq!(said(&diagnostics, Code::AutoSpeck), [left_out_said("0.75")]);
}

#[test]
fn req_auto_008_a_spot_far_from_every_part_of_its_shape_is_left_out() {
    // 0.8 mm square, 3 mm from the letter, and as wide as an i's dot.
    let (out, diagnostics) = sewn(vec![word("spot", &[((0.0, 0.0), (3.0, 4.0)), ((6.0, 0.0), (6.8, 0.8))]), rect("far", (30.0, 0.0), (35.0, 5.0))]);
    assert!(near(area(named(&out, "spot")), 12.0, 1e-9), "{}", area(named(&out, "spot")));
    assert_eq!(said(&diagnostics, Code::AutoSpeck), [left_out_said("0.64")]);
    // Near another shape's part, it is still apart from its own.
    let (out, diagnostics) = sewn(vec![
        word("spot", &[((0.0, 0.0), (3.0, 4.0)), ((6.0, 0.0), (6.8, 0.8))]),
        rect("other", (7.3, 0.0), (10.0, 4.0)),
        rect("far", (30.0, 0.0), (35.0, 5.0)),
    ]);
    assert!(near(area(named(&out, "spot")), 12.0, 1e-9), "{}", area(named(&out, "spot")));
    assert_eq!(said(&diagnostics, Code::AutoSpeck), [left_out_said("0.64")]);
}

#[test]
fn req_auto_009_the_lowest_area_that_covers_the_design_is_the_background_and_is_left_out() {
    let logo = || rect("logo", (5.0, 5.0), (15.0, 15.0));
    let message = "warning SC-W0906: This area covers the whole design under the other shapes, so it is left out as the picture's background.";
    // Stacked, the background is a whole rectangle; abutting, it has a hole where the logo is.
    for background in
        [on_paper(rect("background", (0.0, 0.0), (30.0, 20.0))), on_paper(holed("background", (0.0, 0.0), (30.0, 20.0), (5.0, 5.0), (15.0, 15.0)))]
    {
        let (out, diagnostics) = sewn(vec![background, logo()]);
        assert_eq!(ids(&out), ["logo"]);
        assert_eq!(named(&out, "logo").shape, logo().shape);
        assert_eq!(said(&diagnostics, Code::AutoBackground), [message]);
        // Nothing else is said of it: left out, it is no area that the logo covers.
        let of_it: Vec<String> =
            diagnostics.iter().filter(|d| d.element.as_ref().is_some_and(|id| id.as_str() == "background")).map(ToString::to_string).collect();
        assert_eq!(of_it, [message]);
    }
    // It covers the box around the design's paths to within 0.5 mm of each side, here a line's.
    let corners = || line("corners", &[(0.0, 0.0), (30.0, 20.0)], 0.5);
    let (out, _) = sewn(vec![on_paper(rect("background", (0.4, 0.4), (29.6, 19.6))), corners()]);
    assert_eq!(ids(&out), ["corners"]);
    let (out, diagnostics) = sewn(vec![on_paper(rect("background", (0.6, 0.4), (29.6, 19.6))), corners()]);
    assert_eq!(ids(&out), ["background", "corners"], "0.6 mm from the left side");
    assert!(said(&diagnostics, Code::AutoBackground).is_empty());
}

#[test]
fn req_auto_009_a_background_with_settings_or_alone_or_not_lowest_is_sewn() {
    let background = || on_paper(rect("background", (0.0, 0.0), (30.0, 20.0)));
    let logo = || rect("logo", (5.0, 5.0), (15.0, 15.0));
    for (case, elements) in [
        ("with settings", vec![Element { automatic: false, ..background() }, logo()]),
        ("alone", vec![background()]),
        ("not the lowest", vec![Element { params: background().params, ..logo() }, background()]),
    ] {
        let (out, diagnostics) = sewn(elements);
        assert!(ids(&out).contains(&"background"), "{case}");
        assert!(said(&diagnostics, Code::AutoBackground).is_empty(), "{case}");
    }
}

#[test]
fn req_auto_009_a_background_notched_where_a_shape_touches_the_pictures_edge_is_left_out() {
    let message = "warning SC-W0906: This area covers the whole design under the other shapes, so it is left out as the picture's background.";
    // A logo touches the left side, and an abutting trace cuts the background there. Inside the margin, the
    // notch runs 10 mm along the side and 29 mm along the background.
    let notched = || {
        let outline = [(0.0, 0.0), (30.0, 0.0), (30.0, 20.0), (0.0, 20.0), (0.0, 15.0), (10.0, 15.0), (10.0, 5.0), (0.0, 5.0)];
        on_paper(automatic(fill("background", &[&outline], &BLUE, &[])))
    };
    let (out, diagnostics) = sewn(vec![notched(), rect("logo", (0.0, 5.0), (10.0, 15.0))]);
    assert_eq!(ids(&out), ["logo"]);
    assert_eq!(said(&diagnostics, Code::AutoBackground), [message]);
    // A logo that fills it but for a gap narrower than shapes still meet across, as rounding leaves between
    // edges drawn as one, fills it; one with a wider gap doesn't.
    for (gap, background) in [(0.5 * TOUCHING, false), (2.0 * TOUCHING, true)] {
        let (out, _) = sewn(vec![notched(), rect("logo", (0.0, 5.0 + gap), (10.0 - gap, 15.0 - gap))]);
        assert_eq!(ids(&out).contains(&"background"), background, "a gap of {gap} mm: {:?}", ids(&out));
    }
    // A logo in a corner runs as far along the box's sides as along the background: 17 mm each.
    let cornered =
        on_paper(automatic(fill("background", &[&[(10.0, 0.0), (30.0, 0.0), (30.0, 20.0), (0.0, 20.0), (0.0, 8.0), (10.0, 8.0)]], &BLUE, &[])));
    let (out, _) = sewn(vec![cornered, rect("logo", (0.0, 0.0), (10.0, 8.0))]);
    assert_eq!(ids(&out), ["logo"]);
    // A notch that no area drawn on the shape fills is part of the shape, which sews.
    let (out, diagnostics) = sewn(vec![notched(), rect("logo", (15.0, 5.0), (25.0, 15.0))]);
    assert!(ids(&out).contains(&"background"), "{:?}", ids(&out));
    assert!(said(&diagnostics, Code::AutoBackground).is_empty());
}

#[test]
fn req_auto_009_a_background_whose_side_leans_across_the_margins_edge_is_left_out() {
    // A border line half a millimetre past the background's left side sets the box, so that side lies on
    // the margin's edge, and leans 40 nm over 20 mm across it. The sliver it leaves inside the margin runs
    // along the box's side a little further than along the background, and has no area: it is no corner of
    // the picture. A logo fills the notch in the right side.
    let lean = 4e-8;
    let background = [(0.5, 0.0), (0.5 + lean, 20.0), (30.0, 20.0), (30.0, 15.0), (20.0, 15.0), (20.0, 5.0), (30.0, 5.0), (30.0, 0.0)];
    let elements = vec![
        on_paper(automatic(fill("background", &[&background], &BLUE, &[]))),
        rect("logo", (20.0, 5.0), (30.0, 15.0)),
        line("border", &[(0.0, 0.0), (0.0, 20.0)], 0.35),
    ];
    let (out, diagnostics) = sewn(elements);
    assert_eq!(ids(&out), ["logo", "border"]);
    assert_eq!(said(&diagnostics, Code::AutoBackground).len(), 1);
}

#[test]
fn req_auto_009_a_lowest_shape_that_leaves_the_corners_to_the_shapes_in_them_is_sewn() {
    // An octagon, a rectangle with its corners cut 4 mm along each side, reaches the box's sides, and an
    // abutting trace makes each corner a shape of its own. Inside the margin, a corner runs 6 mm along the
    // sides and 4.2 mm along the octagon: the octagon is part of the picture, as a disc or a rounded square
    // is.
    let octagon = [(4.0, 0.0), (26.0, 0.0), (30.0, 4.0), (30.0, 16.0), (26.0, 20.0), (4.0, 20.0), (0.0, 16.0), (0.0, 4.0)];
    let corner = |id: &str, corner: [(f64, f64); 3]| automatic(fill(id, &[&corner], &RED, &[]));
    let elements = vec![
        on_paper(automatic(fill("badge", &[&octagon], &BLUE, &[]))),
        corner("top left", [(0.0, 0.0), (4.0, 0.0), (0.0, 4.0)]),
        corner("top right", [(30.0, 0.0), (30.0, 4.0), (26.0, 0.0)]),
        corner("bottom right", [(30.0, 20.0), (26.0, 20.0), (30.0, 16.0)]),
        corner("bottom left", [(0.0, 20.0), (0.0, 16.0), (4.0, 20.0)]),
    ];
    let (out, diagnostics) = sewn(elements);
    assert!(ids(&out).contains(&"badge"), "{:?}", ids(&out));
    assert!(said(&diagnostics, Code::AutoBackground).is_empty());
}

#[test]
fn req_auto_009_a_design_of_one_area_with_its_own_stroke_sews_it() {
    // A shape with a fill and a stroke is 2 elements on one path, as the readers make it: its stroke is no
    // shape drawn on its fill.
    let outline: &[(f64, f64)] = &[(0.0, 0.0), (30.0, 0.0), (30.0, 20.0), (0.0, 20.0)];
    let patch = || on_paper(automatic(fill("patch:fill", &[outline], &BLUE, &[])));
    let stroke = || automatic(widened(along("patch:stroke", rings(&[outline]), &RED, &[]), 0.35));
    let (out, diagnostics) = sewn(vec![patch(), stroke()]);
    assert!(ids(&out).contains(&"patch:fill"), "{:?}", ids(&out));
    assert!(said(&diagnostics, Code::AutoBackground).is_empty());
    // A shape on a path of its own drawn on it makes it the background, and its stroke sews.
    let (out, diagnostics) = sewn(vec![patch(), stroke(), rect("logo", (5.0, 5.0), (15.0, 15.0))]);
    assert!(!ids(&out).contains(&"patch:fill") && ids(&out).contains(&"patch:stroke"), "{:?}", ids(&out));
    assert_eq!(said(&diagnostics, Code::AutoBackground).len(), 1);
}

#[test]
fn req_auto_009_a_background_that_needs_more_work_to_find_than_the_budget_allows_is_sewn_and_said_to_be() {
    let design = Design::new(
        unbased(vec![on_paper(rect("background", (0.0, 0.0), (30.0, 20.0))), rect("logo", (5.0, 5.0), (15.0, 15.0))]),
        DesignSettings::default(),
    )
    .unwrap();
    let with = |work: u64| {
        let (out, diagnostics) = digitized(&design, &Budget { max_work: work, ..Budget::DEFAULT });
        let digitized = ids(&out).iter().map(ToString::to_string).collect::<Vec<_>>();
        let exhausted: Vec<String> = diagnostics
            .iter()
            .filter(|d| d.code == Code::BudgetExhausted)
            .filter_map(|d| d.element.as_ref().map(|id| id.as_str().to_string()))
            .collect();
        (digitized, exhausted, said(&diagnostics, Code::AutoBackground))
    };
    let found = |work: u64| with(work).2.iter().any(|m| m.contains("left out as the picture's background"));
    // The least work that finds the background.
    let (mut low, mut high) = (0, 1 << 24);
    assert!(found(high));
    while high - low > 1 {
        let middle = (low + high) / 2;
        if found(middle) { high = middle } else { low = middle }
    }
    // With a unit less, it is sewn, and said to be. So little work is too little to digitize it as well,
    // its opening included (REQ-AUTO-019), which is said of it too: the element isn't dropped as a background.
    let (ids, exhausted, said) = with(low);
    let named = |list: &[String]| list.iter().any(|id| id == "background");
    assert!(named(&ids) || named(&exhausted), "{ids:?} {exhausted:?}");
    assert_eq!(
        said,
        [format!(
            "warning SC-W0906: Finding whether this area is the picture's background needed more than the work budget of {low} units, so it is sewn."
        )]
    );
}

#[test]
fn req_auto_009_what_shows_of_the_background_inside_the_picture_is_sewn() {
    // A frame on a white picture, broader than its hole, where the white shows through. Stacked, the white is the
    // background, whole under the frame; abutting, the white round the frame is the background, and the white
    // in its hole a shape of its own. Either way the white in the hole sews, after the frame, which is
    // digitized whole under it (REQ-AUTO-023).
    let frame = || holed("frame", (5.0, 5.0), (35.0, 25.0), (16.0, 10.0), (24.0, 20.0));
    let left = "warning SC-W0906: This area covers the whole design under the other shapes, so it is left out as the picture's background";
    for (elements, white, shows, message) in [
        (
            vec![on_paper(rect("background", (0.0, 0.0), (40.0, 30.0))), frame()],
            "background",
            80.0,
            format!("{left}, but for the part of it that shows inside the picture, which is sewn."),
        ),
        (
            vec![
                on_paper(holed("background", (0.0, 0.0), (40.0, 30.0), (5.0, 5.0), (35.0, 25.0))),
                on_paper(rect("inside", (16.0, 10.0), (24.0, 20.0))),
                frame(),
            ],
            "inside",
            80.0,
            format!("{left}."),
        ),
        // A frame with 2 windows, stacked: the white shows in both, 2 parts of 100 mm² each, which are filled.
        (
            vec![
                on_paper(rect("background", (0.0, 0.0), (60.0, 30.0))),
                automatic(fill(
                    "frame",
                    &[
                        &[(5.0, 5.0), (55.0, 5.0), (55.0, 25.0), (5.0, 25.0)],
                        &[(10.0, 10.0), (10.0, 20.0), (20.0, 20.0), (20.0, 10.0)],
                        &[(40.0, 10.0), (40.0, 20.0), (50.0, 20.0), (50.0, 10.0)],
                    ],
                    &BLUE,
                    &[],
                )),
            ],
            "background",
            200.0,
            format!("{left}, but for the 2 parts of it that show inside the picture, which are sewn."),
        ),
    ] {
        let (out, diagnostics) = sewn(elements);
        assert_eq!(ids(&out), ["frame", white]);
        assert!(near(area(named(&out, white)), shows, 1e-6), "{white}: {}", area(named(&out, white)));
        assert_eq!(said(&diagnostics, Code::AutoBackground), [message]);
        // The background, left out but for what shows of it, isn't counted among the areas that sew only what
        // shows of them.
        assert_eq!(
            said(&diagnostics, Code::AutoLayers),
            ["info SC-I0908: 1 area is digitized whole under the areas that fill its holes, which sew after it."]
        );
    }
}

#[test]
fn req_auto_023_an_area_closes_only_the_holes_its_details_fill() {
    // A square with 2 holes: a square drawn after it fills one, and fabric shows through the other. The square
    // is digitized whole under its detail, cut away under it 1 mm inside its edge, and keeps the other hole
    // as drawn.
    let square = automatic(fill(
        "square",
        &[
            &[(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0)],
            &[(5.0, 5.0), (5.0, 15.0), (15.0, 15.0), (15.0, 5.0)],
            &[(24.0, 24.0), (24.0, 32.0), (32.0, 32.0), (32.0, 24.0)],
        ],
        &BLUE,
        &[],
    ));
    let (out, diagnostics) = sewn(vec![square, rect("detail", (5.0, 5.0), (15.0, 15.0)), rect("far", (50.0, 0.0), (55.0, 5.0))]);
    assert_eq!(ids(&out)[..2], ["square", "detail"]);
    assert_eq!(
        said(&diagnostics, Code::AutoLayers),
        ["info SC-I0908: 1 area is digitized whole under the areas that fill its holes, which sew after it."]
    );
    let holes: Vec<f64> = region_of(named(&out, "square")).parts[0]
        .holes
        .iter()
        .map(|ring| region::Polygon { outline: ring.clone(), holes: Vec::new() }.area())
        .collect();
    assert!(
        holes.len() == 2 && holes.iter().any(|&hole| near(hole, 64.0, 1e-6)) && holes.iter().any(|&hole| near(hole, 8.0 * 8.0, 1e-6)),
        "{holes:?}"
    );
}

#[test]
fn req_auto_008_a_speck_left_out_leaves_out_the_stop_after_it() {
    // A speck away from every area, which would stop the machine after it: left out, it sews nothing, and so
    // the stop after it has no place, as after any element that sews nothing.
    let lone = automatic(fill("lone", &[&[(30.0, 30.0), (30.5, 30.0), (30.5, 30.5), (30.0, 30.5)]], &RED, &[("stop_after", "true")]));
    let (out, diagnostics) = sewn(vec![rect("square", (0.0, 0.0), (10.0, 10.0)), lone]);
    assert_eq!(ids(&out), ["square"]);
    let stop = diagnostics.iter().find(|d| d.code == Code::TrimOrStopLeftOut).unwrap();
    assert_eq!(stop.to_string(), "warning SC-W0505: This element sews no stitch, so the stop after it is left out.");
    assert_eq!(stop.element.as_ref().map(|id| id.as_str()), Some("lone"));
}

#[test]
fn req_auto_023_an_area_drawn_under_others_sews_what_shows_of_it() {
    // A bar along the bottom, a square drawn over its middle: what shows of the bar is its 2 ends, which sew
    // first and reach 1 mm under the square along the edges they share with it, and round the corners at
    // their ends, a quarter of an ellipse each, the overlap long and the pull compensation high
    // (REQ-AUTO-007, REQ-AUTO-067).
    let (out, diagnostics) =
        sewn(vec![rect("bar", (0.0, 0.0), (30.0, 10.0)), rect("square", (10.0, -5.0), (20.0, 15.0)), rect("far", (40.0, 0.0), (45.0, 5.0))]);
    let bar = named(&out, "bar");
    assert_eq!(region_of(bar).parts.len(), 2);
    let corners = std::f64::consts::PI * OVERLAP * ACROSS;
    assert!(near(area(bar), 200.0 + 2.0 * OVERLAP * 10.0 + corners, 4.0 * PAST_ENDS), "{}", area(bar));
    assert_eq!(named(&out, "square").shape, rect("square", (10.0, -5.0), (20.0, 15.0)).shape);
    assert_eq!(said(&diagnostics, Code::AutoLayers), ["info SC-I0908: 1 area sews only what shows of it under the areas drawn over it."]);
    assert_eq!(said(&diagnostics, Code::AutoUnder), ["info SC-I0904: 1 area reaches 1 mm under the shapes sewn after it that it touches."]);
}

#[test]
fn req_auto_023_an_area_moves_back_under_the_details_that_fill_its_holes() {
    // An abutting trace drew the detail first, then the square with a hole where it lies: the square is
    // digitized whole, sews first, and is cut away under the detail, 1 mm inside its edge.
    let square = || holed("square", (0.0, 0.0), (30.0, 30.0), (10.0, 10.0), (20.0, 20.0));
    let (out, diagnostics) = sewn(vec![rect("detail", (10.0, 10.0), (20.0, 20.0)), square(), rect("far", (40.0, 0.0), (45.0, 5.0))]);
    assert_eq!(ids(&out), ["square", "detail", "far"]);
    let whole = named(&out, "square");
    assert!(near(area(whole), 900.0 - 8.0 * 8.0, 0.05) && region_of(whole).parts[0].holes.len() == 1, "{}", area(whole));
    assert_eq!(
        said(&diagnostics, Code::AutoLayers),
        ["info SC-I0908: 1 area is digitized whole under the areas that fill its holes, which sew after it."]
    );
    assert_eq!(said(&diagnostics, Code::AutoUnder), ["info SC-I0904: 1 area is cut away under the areas sewn after it, 1 mm inside their edges."]);
}

#[test]
fn req_auto_023_holes_that_fabric_shows_through_or_that_only_specks_fill_stay_open() {
    let square = || holed("square", (0.0, 0.0), (30.0, 30.0), (10.0, 10.0), (20.0, 20.0));
    let far = || rect("far", (40.0, 0.0), (45.0, 5.0));
    // Nothing fills the hole, or a shape fills half of it: fabric shows through, and the square keeps it.
    for inside in [vec![], vec![rect("half", (10.0, 10.0), (15.0, 20.0))]] {
        let (out, diagnostics) = sewn([vec![square()], inside, vec![far()]].concat());
        assert_eq!(region_of(named(&out, "square")).parts[0].holes.len(), 1, "{:?}", ids(&out));
        assert!(said(&diagnostics, Code::AutoLayers).is_empty(), "{:?}", said(&diagnostics, Code::AutoLayers));
    }
}

#[test]
fn req_auto_023_an_outline_keeps_its_hole() {
    // A ring 3 mm wide round a square that fills its hole: no wider than a satin column anywhere, it is an
    // outline, which sews as satin columns round the square, not a fill under it.
    let (out, diagnostics) = sewn(vec![
        holed("ring", (0.0, 0.0), (16.0, 16.0), (3.0, 3.0), (13.0, 13.0)),
        rect("inside", (3.0, 3.0), (13.0, 13.0)),
        rect("far", (30.0, 0.0), (35.0, 5.0)),
    ]);
    let ring: Vec<usize> = (0..out.len()).filter(|&at| out[at].id.as_str().starts_with("ring")).collect();
    assert!(!ring.is_empty() && ring.iter().all(|&at| matches!(out[at].shape, Shape::Stroke { .. })), "{:?}", ids(&out));
    // The square is a fill, sewn first, and the ring's columns over its edge.
    let inside = ids(&out).iter().position(|&id| id == "inside").unwrap();
    assert!(matches!(out[inside].shape, Shape::Fill { .. }) && ring.iter().all(|&at| at > inside), "{:?}", ids(&out));
    assert!(said(&diagnostics, Code::AutoLayers).is_empty(), "{:?}", said(&diagnostics, Code::AutoLayers));
}

#[test]
fn req_auto_023_an_area_moves_back_past_no_stop_and_no_shape_on_it() {
    let square = || holed("square", (0.0, 0.0), (30.0, 30.0), (10.0, 10.0), (20.0, 20.0));
    let detail = |params: &[(&str, &str)]| automatic(fill("detail", &[&[(10.0, 10.0), (20.0, 10.0), (20.0, 20.0), (10.0, 20.0)]], &RED, params));
    let far = || rect("far", (40.0, 0.0), (45.0, 5.0));
    // The square sews after the shapes `before` it and keeps its hole, its details' place unchanged.
    let kept = |elements: Vec<Element>, before: &[&str]| {
        let (out, diagnostics) = sewn(elements);
        let at = |id: &str| ids(&out).iter().position(|&sewn| sewn == id).unwrap();
        assert!(before.iter().all(|id| at(id) < at("square")), "{:?}", ids(&out));
        assert_eq!(region_of(named(&out, "square")).parts[0].holes.len(), 1, "{:?}", ids(&out));
        assert!(said(&diagnostics, Code::AutoLayers).is_empty(), "{:?}", said(&diagnostics, Code::AutoLayers));
    };
    // A stop after the detail: nothing moves across it, so the square keeps its place and its hole.
    kept(vec![detail(&[("stop_after", "true")]), square(), far()], &["detail"]);
    // A stop after the square: an element with a stop after it keeps its place, and the square its hole.
    let stopped = automatic(fill(
        "square",
        &[&[(0.0, 0.0), (30.0, 0.0), (30.0, 30.0), (0.0, 30.0)], &[(10.0, 10.0), (10.0, 20.0), (20.0, 20.0), (20.0, 10.0)]],
        &BLUE,
        &[("stop_after", "true")],
    ));
    kept(vec![detail(&[]), stopped, far()], &["detail"]);
    // A line drawn across the square between them: the square can't move back past it, which it covers.
    kept(vec![detail(&[]), line("across", &[(-5.0, 25.0), (35.0, 25.0)], 2.0), square(), far()], &["detail", "across"]);
    // A line far from the square, between them: the square moves back past it.
    let (out, _) = sewn(vec![detail(&[]), line("away", &[(50.0, 25.0), (60.0, 25.0)], 2.0), square(), far()]);
    let at = |id: &str| ids(&out).iter().position(|&sewn| sewn == id).unwrap();
    assert!(at("square") < at("detail"), "{:?}", ids(&out));
}

#[test]
fn req_auto_023_areas_move_back_the_largest_first() {
    // An abutting trace drew 3 nested squares from the middle out, each but the middle with a hole where the
    // next lies: the outer one moves back before both, and the middle one before the inner one.
    let (out, diagnostics) = sewn(vec![
        rect("inner", (25.0, 25.0), (35.0, 35.0)),
        holed("middle", (15.0, 15.0), (45.0, 45.0), (25.0, 25.0), (35.0, 35.0)),
        holed("outer", (0.0, 0.0), (60.0, 60.0), (15.0, 15.0), (45.0, 45.0)),
        rect("far", (70.0, 0.0), (75.0, 5.0)),
    ]);
    assert_eq!(ids(&out), ["outer", "middle", "inner", "far"]);
    assert_eq!(
        said(&diagnostics, Code::AutoLayers),
        ["info SC-I0908: 2 areas are digitized whole under the areas that fill their holes, which sew after them."]
    );
}

#[test]
fn req_auto_023_an_area_and_one_in_its_hole_round_a_part_of_it_both_sew() {
    // A red square with a white ring on it and a red bullseye in the ring's hole, the red one shape, as a
    // trace that stacks its colours draws it: what shows of the red is a frame round the ring and the
    // bullseye in it, each in a hole of the other. The ring moves back before the red, the bullseye in its
    // hole, and the red keeps its hole, which the ring now sews before: the red sews its frame and its
    // bullseye, and the ring sews whole under the bullseye.
    let (out, diagnostics) = sewn(vec![
        rect("red", (0.0, 0.0), (60.0, 60.0)),
        holed("white", (15.0, 15.0), (45.0, 45.0), (25.0, 25.0), (35.0, 35.0)),
        rect("far", (70.0, 0.0), (75.0, 5.0)),
    ]);
    assert_eq!(ids(&out)[..2], ["white", "red"], "{:?}", said(&diagnostics, Code::AutoUnder));
    assert!(near(area(named(&out, "red")), 3600.0 - 900.0 + 100.0, 1e-6), "{}", area(named(&out, "red")));
    assert!(area(named(&out, "white")) > 900.0 - 8.0 * 8.0 - 1e-6, "{}", area(named(&out, "white")));
}

#[test]
fn req_auto_023_a_hole_that_areas_and_a_part_of_the_area_fill_together_closes() {
    // The same red square under a ring in 2 halves: what shows of the red is a frame round the ring and the
    // middle inside it, which no hole of either half holds. The halves and the red's own middle fill the
    // frame's hole, which closes under the halves: the red sews whole, as drawn, and is cut away under them,
    // and the half sewn first reaches under the other.
    let half = |id: &str, side: f64, inner: f64| {
        let ring = [(side, 15.0), (30.0, 15.0), (30.0, 25.0), (inner, 25.0), (inner, 35.0), (30.0, 35.0), (30.0, 45.0), (side, 45.0)];
        automatic(fill(id, &[&ring], &BLUE, &[]))
    };
    let (out, diagnostics) =
        sewn(vec![rect("red", (0.0, 0.0), (60.0, 60.0)), half("left", 15.0, 25.0), half("right", 45.0, 35.0), rect("far", (70.0, 0.0), (75.0, 5.0))]);
    assert_eq!(ids(&out)[0], "red");
    assert_eq!(
        said(&diagnostics, Code::AutoLayers),
        ["info SC-I0908: 1 area is digitized whole under the areas that fill its holes, which sew after it."]
    );
    assert_eq!(
        said(&diagnostics, Code::AutoUnder),
        ["info SC-I0904: 1 area reaches 1 mm under the shapes sewn after it that it touches. 1 area is cut away under the areas sewn after \
          it, 1 mm inside their edges."]
    );
}

#[test]
fn req_auto_023_an_area_that_moves_back_past_one_whose_hole_holds_a_part_of_it_opens_that_hole() {
    // A square with a hole, and a shape of 2 parts drawn after it: a square in the hole, and a ring away from
    // it round a detail drawn first. The shape moves back before its detail, past the square, so the square's
    // hole, which the shape's part fills, now sews after it: it stays open, and the part sews in it.
    let two = automatic(fill(
        "two",
        &[
            &[(15.0, 15.0), (25.0, 15.0), (25.0, 25.0), (15.0, 25.0)],
            &[(50.0, 0.0), (80.0, 0.0), (80.0, 30.0), (50.0, 30.0)],
            &[(60.0, 10.0), (60.0, 20.0), (70.0, 20.0), (70.0, 10.0)],
        ],
        &BLUE,
        &[],
    ));
    let (out, _) = sewn(vec![rect("detail", (60.0, 10.0), (70.0, 20.0)), holed("square", (0.0, 0.0), (40.0, 40.0), (15.0, 15.0), (25.0, 25.0)), two]);
    let at = |id: &str| ids(&out).iter().position(|&sewn| sewn == id).unwrap();
    assert!(at("two") < at("detail") && at("two") < at("square"), "{:?}", ids(&out));
    let square = named(&out, "square");
    assert_eq!(region_of(square).parts[0].holes.len(), 1, "{:?}", ids(&out));
    assert!(near(area(square), 1500.0, 1e-6), "{}", area(square));
    assert!(area(named(&out, "two")) > 100.0 + 800.0 - 1e-6, "{}", area(named(&out, "two")));
}

#[test]
fn req_auto_023_a_hairline_that_rounding_leaves_shows_nothing() {
    // A red disc a hair larger than the blue disc drawn on it: the ring left, 0.05 mm wide, is no wider than
    // rounding leaves where edges drawn as one meet, and the red sews nothing.
    let disc = |id: &str, r: f64, thread| {
        let ring: Vec<(f64, f64)> = (0..96_u32)
            .map(|k| stitchcraft_core::math::sin_cos(std::f64::consts::TAU * f64::from(k) / 96.0))
            .map(|(s, c)| (20.0 + r * c, 20.0 + r * s))
            .collect();
        automatic(fill(id, &[&ring], thread, &[]))
    };
    let (out, diagnostics) = sewn(vec![disc("red", 10.05, &RED), disc("blue", 10.0, &BLUE), rect("far", (40.0, 0.0), (45.0, 5.0))]);
    assert_eq!(ids(&out), ["blue", "far"]);
    assert_eq!(said(&diagnostics, Code::AutoUnder)[0], "info SC-I0904: This area is covered by the areas sewn after it, so it sews nothing.");
}

#[test]
fn diag_sc_i0908_the_layers_are_flattened() {
    // A bar drawn under a square, and a frame with a detail in its hole.
    let (_, diagnostics) = sewn(vec![
        rect("bar", (0.0, 0.0), (30.0, 10.0)),
        rect("square", (10.0, -5.0), (20.0, 15.0)),
        holed("frame", (40.0, 0.0), (70.0, 30.0), (50.0, 10.0), (60.0, 20.0)),
        rect("detail", (50.0, 10.0), (60.0, 20.0)),
    ]);
    let layers: Vec<&Diagnostic> = diagnostics.iter().filter(|d| d.code == Code::AutoLayers).collect();
    let [summary] = layers.as_slice() else { panic!("{layers:?}") };
    assert_eq!(
        (summary.to_string(), summary.element.clone(), summary.fix.clone()),
        (
            "info SC-I0908: 1 area sews only what shows of it under the areas drawn over it. 1 area is digitized whole under the areas that \
             fill its holes, which sew after it."
                .to_string(),
            None,
            None
        )
    );
    assert_eq!(Code::AutoLayers.id(), "SC-I0908");
}

#[test]
fn diag_sc_i0904_areas_reach_under_the_shapes_sewn_after_them_or_are_cut_away() {
    // 2 areas reach under the next, and the lowest of 3 stacked areas is cut away under the 2 above it, which
    // fill holes of what shows of it, wider than a satin column between them (REQ-AUTO-023), and are each
    // wider than one, which a part as narrow as that sews as (REQ-AUTO-016).
    let (_, diagnostics) = sewn(vec![
        rect("a", (0.0, 0.0), (10.0, 10.0)),
        rect("b", (10.0, 0.0), (20.0, 10.0)),
        rect("c", (20.0, 0.0), (30.0, 10.0)),
        rect("under", (0.0, 20.0), (40.0, 50.0)),
        rect("over1", (5.0, 30.0), (13.0, 40.0)),
        rect("over2", (27.0, 30.0), (35.0, 40.0)),
    ]);
    let [summary] = said(&diagnostics, Code::AutoUnder).try_into().unwrap();
    assert_eq!(
        summary,
        "info SC-I0904: 2 areas reach 1 mm under the shapes sewn after them that they touch. 1 area is cut away under the areas sewn after it, \
         1 mm inside their edges."
    );
    assert_eq!(Code::AutoUnder.id(), "SC-I0904");
}

#[test]
fn diag_sc_i0904_names_the_areas_in_the_order_they_are_sewn() {
    let (_, diagnostics) = sewn(vec![
        rect("first", (2.0, 2.0), (4.0, 4.0)),
        rect("second", (6.0, 6.0), (8.0, 8.0)),
        rect("cover", (0.0, 0.0), (20.0, 20.0)),
        rect("far", (30.0, 0.0), (35.0, 5.0)),
    ]);
    let named: Vec<&str> =
        diagnostics.iter().filter(|d| d.code == Code::AutoUnder).filter_map(|d| d.element.as_ref().map(|id| id.as_str())).collect();
    assert_eq!(named, ["first", "second"]);
}

#[test]
fn diag_sc_i0905_a_speck_is_merged_or_left_out() {
    // With a shape away from the others, the square is no background (REQ-AUTO-009).
    let (_, diagnostics) =
        sewn(vec![rect("square", (0.0, 0.0), (10.0, 10.0)), rect("speck", (10.0, 0.0), (10.5, 0.5)), rect("far", (20.0, 0.0), (25.0, 5.0))]);
    let speck = diagnostics.iter().find(|d| d.code == Code::AutoSpeck).unwrap();
    assert_eq!(
        (speck.to_string(), speck.fix.as_ref().map(|f| f.describe())),
        (
            "info SC-I0905: This area of 0.25 mm² is too small to sew, so it is merged into `square`, which it shares the longest edge with."
                .to_string(),
            Some("To sew it as it is drawn, give it settings.".to_string())
        )
    );
    assert_eq!(Code::AutoSpeck.id(), "SC-I0905");
}

#[test]
fn req_auto_009_a_ground_in_a_colour_that_paper_cannot_have_is_sewn() {
    // The first 3 are white, cream and light grey; the last is too dark for paper, and the 2 before it too blue and too red.
    let paper = [(255, 255, 255), (241, 233, 210), (221, 221, 221)];
    let grounds = [(200, 220, 255), (200, 30, 40), (150, 150, 150)];
    for (rgb, sews) in paper.map(|rgb| (rgb, false)).into_iter().chain(grounds.map(|rgb| (rgb, true))) {
        let mut ground = on_paper(rect("ground", (0.0, 0.0), (30.0, 20.0)));
        ground.thread = Thread::new(Rgb::new(rgb.0, rgb.1, rgb.2));
        let (out, diagnostics) = sewn(vec![ground, rect("logo", (5.0, 5.0), (15.0, 15.0))]);
        assert_eq!(ids(&out).contains(&"ground"), sews, "{rgb:?}");
        assert_eq!(said(&diagnostics, Code::AutoBackground).is_empty(), sews, "{rgb:?}");
    }
}

#[test]
fn diag_sc_w0906_the_background_is_left_out() {
    let (_, diagnostics) = sewn(vec![on_paper(rect("background", (0.0, 0.0), (30.0, 20.0))), rect("logo", (5.0, 5.0), (15.0, 15.0))]);
    let background = diagnostics.iter().find(|d| d.code == Code::AutoBackground).unwrap();
    assert_eq!(
        (background.to_string(), background.element.as_ref().map(|id| id.as_str().to_string()), background.fix.as_ref().map(|f| f.describe())),
        (
            "warning SC-W0906: This area covers the whole design under the other shapes, so it is left out as the picture's background.".to_string(),
            Some("background".to_string()),
            Some("To sew it, give it settings: in VectorCraft, apply StitchCraft's Fill, Stroke or Satin effect to it.".to_string())
        )
    );
    assert_eq!(Code::AutoBackground.id(), "SC-W0906");
    // The rest of the design still plans.
    let outcome = planned(vec![on_paper(rect("background", (0.0, 0.0), (30.0, 20.0))), rect("logo", (5.0, 5.0), (15.0, 15.0))]);
    assert!(outcome.plan.is_some(), "{:?}", messages(&outcome));
}

#[test]
fn req_auto_051_a_design_sews_an_outline_round_each_fill_where_its_edge_shows_unless_it_turns_them_off() {
    use stitchcraft_engine::auto::{OUTLINE_TOLERANCE, OUTLINE_WIDTH};
    use stitchcraft_testkit::designs::outlined;
    // 2 squares 30 mm across side by side, the red one sewn first and the blue one after it. The blue one
    // asks for no outline, and the design goes by the red one, its lowest shape.
    let squares = |outline: Option<&str>| {
        let red = fill(
            "red",
            &[&[(0.0, 0.0), (30.0, 0.0), (30.0, 30.0), (0.0, 30.0)]],
            &RED,
            &outline.map(|outline| ("auto_fill_outline", outline)).into_iter().collect::<Vec<_>>(),
        );
        sewn(vec![outlined(red), automatic(fill("blue", &[&[(30.0, 0.0), (60.0, 0.0), (60.0, 30.0), (30.0, 30.0)]], &BLUE, &[]))])
    };
    // Asked not to, the design sews its 2 fills alone.
    assert_eq!(ids(&squares(Some("false")).0), ["red", "blue"]);
    // Unasked, each fill is followed by its outline, as when asked: a line a thread wide in the fill's thread,
    // which keeps to the edge within 0.1 mm.
    assert_eq!(ids(&squares(None).0), ids(&squares(Some("true")).0));
    let (elements, said) = squares(None);
    assert_eq!(ids(&elements), ["red", "red#2", "blue", "blue#2"]);
    assert_eq!(named(&elements, "red#2").params.get("running_stitch_tolerance_mm"), Some(OUTLINE_TOLERANCE.get().to_string().as_str()));
    let lines = |id: &str| {
        let outline = named(&elements, id);
        let Shape::Stroke { path, width, .. } = &outline.shape else { panic!("{id} is no line") };
        assert_eq!((*width, outline.automatic), (OUTLINE_WIDTH, false), "{id}");
        let length = |points: &[stitchcraft_core::Point]| points.windows(2).map(|pair| pair[0].distance(pair[1])).sum::<f64>();
        let subpaths = path.subpaths.iter().map(|subpath| {
            let points: Vec<_> = std::iter::once(subpath.start).chain(subpath.segments.iter().map(|segment| segment.end())).collect();
            (length(&points).round(), subpath.closed)
        });
        (subpaths.collect::<Vec<_>>(), outline.thread.clone())
    };
    // The red square's outline leaves out the edge the blue one covers, by the overlap the red one reaches under
    // it, which is longer than the 25 mm an outline sews through (REQ-AUTO-052): 3 sides, 90 mm. The blue
    // square's runs all the way round, its ring's 4 corners closed.
    assert_eq!(lines("red#2"), (vec![(90.0, false)], RED));
    assert_eq!(lines("blue#2"), (vec![(90.0, true)], BLUE));
    assert!(said.iter().all(|said| said.severity() == stitchcraft_core::Severity::Info), "{said:?}");
    // It plans without a warning, each outline's stitches after its fill's, and with the one thread change
    // the fills have.
    let outcome = planned(unbased(elements));
    assert!(messages(&outcome).iter().all(|said| said.starts_with("info ")), "{:?}", messages(&outcome));
    let plan = outcome.plan.unwrap();
    assert_eq!(plan.blocks.len(), 2);
}
