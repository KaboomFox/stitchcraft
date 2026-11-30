// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use super::*;
use stitchcraft_core::Budget;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn ring(points: &[(f64, f64)]) -> Polygon {
    Polygon { outline: points.iter().map(|&(x, y)| p(x, y)).collect(), holes: Vec::new() }
}

/// A v 2 mm wide from 2 arms 12 mm long that meet at a sharp foot.
fn vee() -> Polygon {
    ring(&[(0.0, 12.0), (2.0, 12.0), (5.0, 2.6), (8.0, 12.0), (10.0, 12.0), (6.0, 0.0), (4.0, 0.0)])
}

#[test]
fn req_font_041_a_vee_is_cut_once_at_its_crotch_across_one_arm() {
    let mut meter = Budget::DEFAULT.meter();
    let pieces = cut(&vee(), &mut meter).unwrap().unwrap();
    assert_eq!(pieces.len(), 2);
    // Each piece ends along the one cut, which starts at the crotch and is no longer than 1.5 widths.
    let width = 2.0 * signed_area(&vee().outline).abs() / lengths_closed(&vee().outline);
    for piece in &pieces {
        let [[a, b]] = piece.cuts.as_slice() else { panic!("{:?}", piece.cuts) };
        assert!(a.distance(*b) <= CUT_REACH * width + 1e-9, "{a:?} {b:?}");
        assert!([a, b].iter().any(|end| end.distance(p(5.0, 2.6)) < 0.05), "{a:?} {b:?}");
    }
    // The pieces together are the vee.
    let total: f64 = pieces.iter().map(|piece| signed_area(&piece.part.outline).abs()).sum();
    assert!((total - signed_area(&vee().outline).abs()).abs() < 1e-9);
}

#[test]
fn req_font_041_a_straight_bar_and_a_part_with_a_hole_are_not_cut() {
    let mut meter = Budget::DEFAULT.meter();
    let bar = ring(&[(0.0, 0.0), (20.0, 0.0), (20.0, 2.0), (0.0, 2.0)]);
    assert!(cut(&bar, &mut meter).unwrap().is_none());
    let mut holed = vee();
    holed.holes.push(vec![p(4.5, 1.0), p(5.5, 1.0), p(5.0, 1.5)]);
    assert!(cut(&holed, &mut meter).unwrap().is_none());
}

#[test]
fn req_font_041_a_turn_of_45_degrees_is_a_corner_and_one_of_40_is_not() {
    // An L-like elbow whose arm turns by `angle` from a straight run, 2 mm wide: the inner corner turns by it.
    let elbow = |degrees: f64| {
        let (s, c) = math::sin_cos(math::to_radians(degrees));
        // A straight arm along x, then an arm turned by `degrees`, outer and inner edges.
        let inner = [(0.0, 2.0), (10.0, 2.0)];
        let outer_end = (10.0 + 10.0 * c, 10.0 * s);
        let inner_end = (10.0 + 10.0 * c - 2.0 * s, 10.0 * s + 2.0 * c);
        let corner = (10.0 - 2.0 * math::tan(math::to_radians(degrees / 2.0)), 2.0);
        let _ = inner;
        ring(&[(0.0, 0.0), (10.0, 0.0), outer_end, inner_end, corner, (0.0, 2.0)])
    };
    let mut meter = Budget::DEFAULT.meter();
    assert!(cut(&elbow(50.0), &mut meter).unwrap().is_some());
    assert!(cut(&elbow(40.0), &mut meter).unwrap().is_none());
}

#[test]
fn req_font_041_cutting_charges_the_budget() {
    let mut meter = stitchcraft_core::Budget { max_stitches: 1, max_work: 50 }.meter();
    assert!(cut(&vee(), &mut meter).is_err());
}

#[test]
fn req_font_042_a_refusal_is_placed_at_an_end_a_bend_or_a_corner() {
    let mut meter = Budget::DEFAULT.meter();
    let line = [p(0.0, 0.0), p(10.0, 0.0), p(20.0, 0.0), p(20.0, 10.0)];
    assert_eq!(place(&line, false, Some(p(0.5, 0.0)), 1.0, &mut meter).unwrap(), Place::End);
    assert_eq!(place(&line, false, Some(p(10.0, 0.0)), 1.0, &mut meter).unwrap(), Place::Bend);
    assert_eq!(place(&line, false, Some(p(20.0, 0.0)), 1.0, &mut meter).unwrap(), Place::Corner);
    assert_eq!(place(&line, false, None, 1.0, &mut meter).unwrap(), Place::Bend);
}

#[test]
fn req_font_041_a_sliver_of_no_width_is_cut_within_a_small_budget() {
    // A tail's sliver of a bold serif's K at capitals 25 mm tall, 0.4 mm across, whose 4th point lies almost on
    // the line between 2 others: its width, area over half its perimeter, is near 0.
    let sliver = ring(&[
        (24.802807491330896, 0.0),
        (25.224887556221802, 0.0),
        (25.40969367499929, -1.082435838499805),
        (25.29592213817523, -0.4160596944275312),
    ]);
    let mut meter = stitchcraft_core::Budget { max_stitches: 1, max_work: 100_000 }.meter();
    assert!(cut(&sliver, &mut meter).is_ok());
    let flat = ring(&[(0.0, 0.0), (10.0, 0.0), (20.0, 0.0)]);
    assert!(cut(&flat, &mut meter).unwrap().is_none());
}

/// An automatic glyph element of the rings `parts`, as lettering sets a font file's glyph.
fn glyph_element(id: &str, parts: &[&[(f64, f64)]]) -> crate::design::Element {
    use crate::design::{Element, FillRule, Hints, Lettered, Path, Segment, Shape, Subpath};
    let subpaths = parts
        .iter()
        .map(|ring| Subpath {
            start: p(ring[0].0, ring[0].1),
            segments: ring[1..].iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(),
            closed: true,
        })
        .collect();
    Element {
        id: stitchcraft_core::ElementId::new(id).unwrap(),
        name: Some(id.to_string()),
        shape: Shape::Fill { path: Path { subpaths }, rule: FillRule::NonZero, gradient: None },
        thread: stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(0, 0, 0)),
        params: stitchcraft_params::ParamSet::default(),
        automatic: true,
        lettered: Some(Lettered::Glyph),
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

#[test]
fn req_font_040_glyphs_keep_their_order_and_a_dot_is_no_speck() {
    use crate::design::{Design, DesignSettings};
    use stitchcraft_core::Code;
    use stitchcraft_plan::StitchKind;
    // A stem drawn first on the right, then a dot 0.95 mm square, 0.9 mm², on the left: the order of their own would
    // sew the dot, the smaller and nearer the start, wherever it pleases; a text sews as it was set.
    let stem = glyph_element("stem", &[&[(10.0, 0.0), (11.5, 0.0), (11.5, 8.0), (10.0, 8.0)]]);
    let dot = glyph_element("dot", &[&[(0.0, 0.0), (0.95, 0.0), (0.95, 0.95), (0.0, 0.95)]]);
    let design = Design::new(vec![stem, dot], DesignSettings { origin: Some(p(0.0, 0.0)), ..DesignSettings::default() }).unwrap();
    let outcome = crate::plan(&design, stitchcraft_plan::profiles::REFERENCE, &Budget::DEFAULT);
    assert!(outcome.diagnostics.iter().all(|d| d.code != Code::AutoSpeck && d.code != Code::AutoBackground), "{:?}", outcome.diagnostics);
    let plan = outcome.plan.unwrap();
    let xs: Vec<f64> = plan.blocks.iter().flat_map(|b| &b.stitches).filter(|s| s.kind == StitchKind::Normal).map(|s| s.at.x()).collect();
    // The stem sews first, then the dot.
    assert!(xs.first().unwrap() > &5.0 && xs.last().unwrap() < &5.0, "{xs:?}");
}

#[test]
fn req_font_042_a_refusal_on_a_line_of_no_length_or_width_is_along_a_bend() {
    let mut meter = Budget::DEFAULT.meter();
    assert_eq!(place(&[p(1.0, 1.0)], false, Some(p(1.0, 1.0)), 1.0, &mut meter).unwrap(), Place::Bend);
    assert_eq!(place(&[p(0.0, 0.0), p(9.0, 0.0)], false, Some(p(4.0, 0.0)), 0.0, &mut meter).unwrap(), Place::Bend);
    // On a closed line the turn is measured round its start.
    let square = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)];
    assert_eq!(place(&square, true, Some(p(0.0, 0.0)), 1.0, &mut meter).unwrap(), Place::Corner);
}

#[test]
fn req_font_041_a_vee_drawn_from_its_crotch_is_cut_alike() {
    // The same vee, its outline starting at the corner a cut starts from.
    let drawn = ring(&[(5.0, 2.6), (8.0, 12.0), (10.0, 12.0), (6.0, 0.0), (4.0, 0.0), (0.0, 12.0), (2.0, 12.0)]);
    let pieces = cut(&drawn, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    assert_eq!(pieces.len(), 2);
    let total: f64 = pieces.iter().map(|piece| signed_area(&piece.part.outline).abs()).sum();
    assert!((total - signed_area(&drawn.outline).abs()).abs() < 1e-9);
    assert!(pieces.iter().all(|piece| piece.part.outline.contains(&p(5.0, 2.6))));
}

#[test]
fn req_font_041_a_speck_and_a_long_hairline_are_not_cut() {
    let mut meter = Budget::DEFAULT.meter();
    // Too small to look at in steps of 0.02 mm.
    assert!(cut(&ring(&[(0.0, 0.0), (0.03, 0.0), (0.0, 0.03)]), &mut meter).unwrap().is_none());
    // 0.2 mm wide and 50 mm long, looked at in longer steps than 0.02 mm, and straight.
    assert!(cut(&ring(&[(0.0, 0.0), (50.0, 0.0), (50.0, 0.2), (0.0, 0.2)]), &mut meter).unwrap().is_none());
}

#[test]
fn req_font_041_a_cut_lies_inside_the_part() {
    // A U: a cut across its gap leaves the part, one across an arm doesn't.
    let u: Vec<Point> =
        [(0.0, 0.0), (6.0, 0.0), (6.0, 6.0), (4.0, 6.0), (4.0, 2.0), (2.0, 2.0), (2.0, 6.0), (0.0, 6.0)].iter().map(|&(x, y)| p(x, y)).collect();
    assert!(!inside(&u, 3, 6));
    assert!(inside(&u, 4, 1));
    assert!(!inside(&u, 4, 99));
    // A turn with a step of no length is no turn.
    assert_eq!(turn(p(0.0, 0.0), p(0.0, 0.0), p(1.0, 0.0)), 0.0);
    assert_eq!(turn(p(0.0, 0.0), p(1.0, 0.0), p(1.0, 0.0)), 0.0);
}
