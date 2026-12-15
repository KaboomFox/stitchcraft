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
    // An L-like elbow 2 mm wide whose arm turns by `degrees` from a straight run, its outline drawn from its
    // inner corner, which turns by as much: a point is looked at there.
    let elbow = |degrees: f64| {
        let (s, c) = math::sin_cos(math::to_radians(degrees));
        let outer_end = (10.0 + 10.0 * c, 10.0 * s);
        let inner_end = (10.0 + 10.0 * c - 2.0 * s, 10.0 * s + 2.0 * c);
        let corner = (10.0 - 2.0 * math::tan(math::to_radians(degrees / 2.0)), 2.0);
        ring(&[corner, (0.0, 2.0), (0.0, 0.0), (10.0, 0.0), outer_end, inner_end])
    };
    let mut meter = Budget::DEFAULT.meter();
    for (degrees, cut_there) in [(50.0, true), (45.0, true), (44.9, false), (40.0, false)] {
        assert_eq!(cut(&elbow(degrees), &mut meter).unwrap().is_some(), cut_there, "{degrees}");
    }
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
    // Its frame at the design's origin carries its outline, as lettering's does.
    let path = Path { subpaths };
    Element {
        id: stitchcraft_core::ElementId::new(id).unwrap(),
        name: Some(id.to_string()),
        lettered: Some(Lettered::Glyph(crate::design::Frame::at(Point::default(), std::sync::Arc::new(path.clone())))),
        shape: Shape::Fill { path, rule: FillRule::NonZero, gradient: None },
        thread: stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(0, 0, 0)),
        // The rules of glyphs' columns, as a text sews them with its narrow parts not as rows (`REQ-AUTO-226`).
        params: [(crate::auto::NARROW_ROWS, "false")].into_iter().collect(),
        automatic: true,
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
    // A line that starts with a step of no length measures from its start all the same.
    let twice = [p(0.0, 0.0), p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)];
    assert_eq!(place(&twice, true, Some(p(0.0, 0.0)), 1.0, &mut meter).unwrap(), Place::Corner);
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
    // A speck of a triangle has no corner that turns inward.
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
    // Steps of no length backwards, whose products are negative zeros, are no turn either.
    assert_eq!(turn(p(1.0, 1.0), p(1.0, 1.0), p(0.0, 0.0)), 0.0);
    assert_eq!(turn(p(1.0, 1.0), p(0.0, 0.0), p(0.0, 0.0)), 0.0);
}

#[test]
fn req_font_042_a_corner_far_along_a_line_is_measured_where_it_lies() {
    let mut meter = Budget::DEFAULT.meter();
    let line = [p(0.0, 0.0), p(10.0, 0.0), p(20.0, 0.0), p(30.0, 0.0), p(30.0, 10.0)];
    assert_eq!(place(&line, false, Some(p(30.0, 0.0)), 1.0, &mut meter).unwrap(), Place::Corner);
    assert_eq!(place(&line, false, Some(p(20.0, 0.0)), 1.0, &mut meter).unwrap(), Place::Bend);
}

#[test]
fn req_font_041_of_2_alike_turns_the_first_is_the_sharpest() {
    let turns = [0.0, 50.0, 50.0, 0.0, 0.0, 0.0];
    assert!(sharpest(&turns, 1, 2));
    assert!(!sharpest(&turns, 2, 2));
    assert!(!sharpest(&turns, 0, 2));
}

#[test]
fn req_font_041_a_cut_that_crosses_a_notch_is_not_inside() {
    // A square with a notch from its top: a cut across it at 7 mm has its middle inside but crosses the notch.
    let notched: Vec<Point> = [(0.0, 0.0), (10.0, 0.0), (10.0, 7.0), (10.0, 10.0), (8.0, 10.0), (7.0, 3.0), (6.0, 10.0), (0.0, 10.0), (0.0, 7.0)]
        .iter()
        .map(|&(x, y)| p(x, y))
        .collect();
    assert!(!inside(&notched, 2, 8));
    assert!(inside(&notched, 1, 8));
}

#[test]
fn req_font_041_2_corners_across_a_bar_from_each_other_cut_it_once() {
    // An H whose crossbar, 1.5 mm thick, is thinner than its stems, 3 mm wide: the joints above and below the
    // bar are each other's nearest points across, and the bar's ends are cut once each.
    let h = ring(&[
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 5.25),
        (7.0, 5.25),
        (7.0, 0.0),
        (10.0, 0.0),
        (10.0, 12.0),
        (7.0, 12.0),
        (7.0, 6.75),
        (3.0, 6.75),
        (3.0, 12.0),
        (0.0, 12.0),
    ]);
    let pieces = cut(&h, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    // The 2 stems, 36 mm² each, and the bar between them, 6 mm², each to the step along the outline.
    let mut areas: Vec<f64> = pieces.iter().map(|piece| signed_area(&piece.part.outline).abs()).collect();
    areas.sort_by(f64::total_cmp);
    assert!(areas.len() == 3 && (areas[0] - 6.0).abs() < 0.2 && (areas[1] - 36.0).abs() < 0.2, "{areas:?}");
    let total: f64 = pieces.iter().map(|piece| signed_area(&piece.part.outline).abs()).sum();
    assert!((total - signed_area(&h.outline).abs()).abs() < 1e-9);
}

#[test]
fn req_font_042_a_refusal_near_either_end_of_a_line_is_at_the_end() {
    let mut meter = Budget::DEFAULT.meter();
    // 25 mm along a line 30 mm long: 5 widths from its end, so along a bend; 0.5 mm from it, at the end.
    let line = [p(0.0, 0.0), p(25.0, 0.0), p(28.0, 0.0), p(28.5, 0.0), p(30.0, 0.0)];
    assert_eq!(place(&line, false, Some(p(25.0, 0.0)), 1.0, &mut meter).unwrap(), Place::Bend);
    // 2 mm and 1.5 mm from the end are not within 1.5 widths of it.
    assert_eq!(place(&line, false, Some(p(28.0, 0.0)), 1.0, &mut meter).unwrap(), Place::Bend);
    assert_eq!(place(&line, false, Some(p(28.5, 0.0)), 1.0, &mut meter).unwrap(), Place::Bend);
    // For a column 2 mm wide, 2 mm from the end is within 3.
    assert_eq!(place(&line, false, Some(p(28.0, 0.0)), 2.0, &mut meter).unwrap(), Place::End);
    assert_eq!(place(&line, false, Some(p(29.5, 0.0)), 1.0, &mut meter).unwrap(), Place::End);
    // A width that isn't one measures nothing.
    let corner = [p(0.0, 0.0), p(10.0, 0.0), p(20.0, 0.0), p(20.0, 10.0)];
    assert_eq!(place(&corner, false, Some(p(20.0, 0.0)), -1.0, &mut meter).unwrap(), Place::Bend);
}

#[test]
fn req_font_041_a_long_hairline_with_a_corner_is_cut() {
    // An L 0.3 mm wide with arms 40 mm long, cut at its corner: looked at in 4,000 points, not the 5,350 of
    // steps a tenth of its width, it takes 48,032 units of work.
    let ell = ring(&[(0.0, 0.0), (40.0, 0.0), (40.0, 0.3), (0.3, 0.3), (0.3, 40.0), (0.0, 40.0)]);
    let pieces = cut(&ell, &mut stitchcraft_core::Budget { max_stitches: 1, max_work: 50_000 }.meter()).unwrap().unwrap();
    assert_eq!(pieces.len(), 2);
}

#[test]
fn req_font_041_no_cut_is_longer_than_1_5_widths() {
    // An L 2 mm wide with a hairline 60 mm long from its foot: the hairline makes the part's width 0.6 mm,
    // so the L's own corner, 2 mm across, has no point near enough to cut to.
    let part = ring(&[(0.0, 0.0), (70.0, 0.0), (70.0, 0.2), (10.0, 0.2), (10.0, 2.0), (2.0, 2.0), (2.0, 10.0), (0.0, 10.0)]);
    let width = 2.0 * signed_area(&part.outline).abs() / lengths_closed(&part.outline);
    assert!(width < 1.0, "{width}");
    for piece in cut(&part, &mut Budget::DEFAULT.meter()).unwrap().unwrap_or_default() {
        for [a, b] in &piece.cuts {
            assert!(a.distance(*b) <= CUT_REACH * width + 1e-9, "{a:?} {b:?}");
        }
    }
}

#[test]
fn req_font_041_a_point_is_inside_by_the_even_odd_rule() {
    let notched: Vec<Point> = [(0.0, 0.0), (10.0, 0.0), (10.0, 7.0), (10.0, 10.0), (8.0, 10.0), (7.0, 3.0), (6.0, 10.0), (0.0, 10.0), (0.0, 7.0)]
        .iter()
        .map(|&(x, y)| p(x, y))
        .collect();
    for (x, y, held) in [
        (1.0, 1.0, true),
        (9.0, 9.0, true),
        (6.1, 8.0, true),
        (6.5, 8.0, false),
        (7.5, 8.0, false),
        (7.9, 8.0, true),
        (7.0, 2.9, true),
        // Level with the notch's tip, which a ray to the right passes through.
        (5.0, 3.0, true),
        (11.0, 5.0, false),
        (-1.0, 5.0, false),
        (5.0, -1.0, false),
        (5.0, 11.0, false),
        // On the left edge a point is inside, and on the right edge outside.
        (0.0, 5.0, true),
        (10.0, 5.0, false),
    ] {
        assert_eq!(contains(&notched, p(x, y)), held, "({x}, {y})");
    }
}

#[test]
fn req_font_041_2_cuts_cross_only_where_each_has_the_other_s_ends_on_either_side() {
    let crossing = |a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)| crosses(p(a.0, a.1), p(b.0, b.1), p(c.0, c.1), p(d.0, d.1));
    assert!(crossing((0.0, 0.0), (4.0, 3.0), (0.0, 3.0), (4.0, 0.0)));
    assert!(crossing((1.0, 2.0), (7.0, 5.0), (2.0, 6.0), (5.0, 1.0)));
    // Apart, one short of the other, and meeting at an end.
    assert!(!crossing((0.0, 0.0), (4.0, 3.0), (5.0, 3.0), (9.0, 0.0)));
    assert!(!crossing((1.0, 2.0), (7.0, 5.0), (2.0, 6.0), (3.0, 4.5)));
    assert!(!crossing((1.0, 2.0), (7.0, 5.0), (7.0, 5.0), (9.0, 1.0)));
    // One standing on the other is no crossing, whichever stands.
    assert!(!crossing((0.0, 0.0), (4.0, 0.0), (2.0, 0.0), (2.0, 3.0)));
    assert!(!crossing((2.0, 0.0), (2.0, 3.0), (0.0, 0.0), (4.0, 0.0)));
    assert!(!crossing((0.0, 0.0), (4.0, 0.0), (2.0, -3.0), (2.0, 0.0)));
    assert!(!crossing((2.0, -3.0), (2.0, 0.0), (0.0, 0.0), (4.0, 0.0)));
}

#[test]
fn req_font_042_digitizing_a_glyph_records_each_refusal_and_its_cut() {
    // A band 2.5 mm wide bent three quarters of the way round, which a column refuses for crowding.
    let arc = |radius: f64, from: f64, to: f64| {
        (0..=48).map(move |i| {
            let (sin, cos) = math::sin_cos(from + (to - from) * f64::from(i) / 48.0);
            (radius * cos, radius * sin)
        })
    };
    let turn = 1.5 * std::f64::consts::PI;
    let band: Vec<(f64, f64)> = arc(3.5, 0.0, turn).chain(arc(1.0, turn, 0.0)).collect();
    // Digitized as any shape is: by the lettering rules its cut would leave a piece that crowds, and it is kept
    // whole (`req_font_041_a_part_whose_cut_would_still_crowd_sews_as_one_column`); on main it was cut either way.
    let mut element = glyph_element("band", &[&band]);
    if let Some(crate::design::Lettered::Glyph(frame)) = element.lettered.take() {
        element.lettered = Some(crate::design::Lettered::Glyph(frame.with_strokes(crate::auto::letters::Strokes::Shape)));
    }
    let made = crate::auto::digitize(&element, &crate::design::DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap();
    assert!(made.refused.first().is_some_and(|first| first.cut && !first.piece), "{:?}", made.refused);
}

#[test]
fn req_font_041_a_part_whose_cut_would_still_crowd_sews_as_one_column() {
    // The band bent three quarters of the way round, by the lettering rules: cut at its corners, a piece would
    // crowd as the band does, so it isn't cut and sews as one satin column, said by SC-W1128.
    use stitchcraft_core::Code;
    let arc = |radius: f64, from: f64, to: f64| {
        (0..=48).map(move |i| {
            let (sin, cos) = math::sin_cos(from + (to - from) * f64::from(i) / 48.0);
            (radius * cos, radius * sin)
        })
    };
    let turn = 1.5 * std::f64::consts::PI;
    let band: Vec<(f64, f64)> = arc(3.5, 0.0, turn).chain(arc(1.0, turn, 0.0)).collect();
    let made =
        crate::auto::digitize(&glyph_element("band", &[&band]), &crate::design::DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap();
    assert!(made.refused.first().is_some_and(|first| !first.cut && !first.piece), "{:?}", made.refused);
    assert!(made.diagnostics.iter().all(|d| d.code != Code::GlyphPartCut), "{:?}", made.diagnostics);
    let whole: Vec<_> = made.diagnostics.iter().filter(|d| d.code == Code::GlyphPieceNotColumn).collect();
    assert!(whole.len() == 1 && whole[0].message.contains("cut at its corners it would still crowd"), "{:?}", made.diagnostics);
    assert_eq!(made.stitches, Some(crate::auto::Stitches::Satin), "{:?}", made.diagnostics);
    // Its crowded thread is all in the part kept whole (`REQ-FONT-064`).
    assert!(made.crowding.crowded > 0.0 && made.crowding.whole >= made.crowding.crowded, "{:?}", made.crowding);
}

#[test]
fn req_font_041_a_part_whose_cut_doesn_t_crowd_is_cut_by_the_lettering_rules() {
    // An L 2.5 mm wide with a sharp inside corner and its outside corner round: its column crowds round the
    // bend, and cut at the inside corner its 2 arms are clean columns, so it is cut as before M15.29.
    use stitchcraft_core::Code;
    let mut l = vec![(10.0, 0.0), (10.0, 2.5), (2.5, 2.5), (2.5, 10.0), (0.0, 10.0)];
    l.extend((0..=24).map(|i| {
        let (sin, cos) = math::sin_cos(std::f64::consts::PI + std::f64::consts::FRAC_PI_2 * f64::from(i) / 24.0);
        (2.5 + 2.5 * cos, 2.5 + 2.5 * sin)
    }));
    let made = crate::auto::digitize(&glyph_element("L", &[&l]), &crate::design::DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap();
    assert!(made.refused.first().is_some_and(|first| first.cut && !first.piece), "{:?}", made.refused);
    assert!(made.diagnostics.iter().any(|d| d.code == Code::GlyphPartCut), "{:?}", made.diagnostics);
    assert!(made.diagnostics.iter().all(|d| !d.message.contains("would still crowd")), "{:?}", made.diagnostics);
}

#[test]
fn req_font_040_a_glyph_s_part_under_1_mm2_is_no_speck() {
    use stitchcraft_core::Code;
    // An i: its stem, and its dot 0.95 mm square, 0.9 mm², in one glyph.
    let i = glyph_element("i", &[&[(0.0, 0.0), (1.5, 0.0), (1.5, 8.0), (0.0, 8.0)], &[(0.3, 9.0), (1.25, 9.0), (1.25, 9.95), (0.3, 9.95)]]);
    let made = crate::auto::digitize(&i, &crate::design::DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap();
    assert!(made.diagnostics.iter().all(|d| d.code != Code::AutoSpeck), "{:?}", made.diagnostics);
    assert!(!made.elements.is_empty());
}

#[test]
fn req_font_040_a_design_of_one_glyph_sews_it_and_no_background() {
    use crate::design::{Design, DesignSettings};
    use stitchcraft_core::Code;
    let h = glyph_element(
        "H",
        &[&[
            (0.0, 0.0),
            (1.5, 0.0),
            (1.5, 3.0),
            (4.5, 3.0),
            (4.5, 0.0),
            (6.0, 0.0),
            (6.0, 7.0),
            (4.5, 7.0),
            (4.5, 4.0),
            (1.5, 4.0),
            (1.5, 7.0),
            (0.0, 7.0),
        ]],
    );
    let design = Design::new(vec![h], DesignSettings::default()).unwrap();
    let outcome = crate::plan(&design, stitchcraft_plan::profiles::REFERENCE, &Budget::DEFAULT);
    assert!(outcome.diagnostics.iter().all(|d| d.code != Code::AutoBackground), "{:?}", outcome.diagnostics);
    assert!(outcome.plan.unwrap().blocks.iter().map(|b| b.stitches.len()).sum::<usize>() > 50);
}

#[test]
fn req_font_040_a_glyph_that_covers_the_design_is_no_background() {
    use crate::design::{Design, DesignSettings};
    use stitchcraft_core::Code;
    // A square ring, as an O, and a dot drawn in its hole: the ring covers the design, holes aside.
    let ring = glyph_element("O", &[&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], &[(2.0, 2.0), (2.0, 8.0), (8.0, 8.0), (8.0, 2.0)]]);
    let dot = glyph_element("dot", &[&[(4.0, 4.0), (6.0, 4.0), (6.0, 6.0), (4.0, 6.0)]]);
    let design = Design::new(vec![ring, dot], DesignSettings::default()).unwrap();
    let outcome = crate::plan(&design, stitchcraft_plan::profiles::REFERENCE, &Budget::DEFAULT);
    assert!(outcome.diagnostics.iter().all(|d| d.code != Code::AutoBackground), "{:?}", outcome.diagnostics);
}

#[test]
fn req_font_041_a_cut_ends_more_than_1_5_widths_along_the_outline() {
    // A backwards L, its upright on the right, with a hairline from its foot to the left, drawn from the L's
    // inner corner. The hairline's corners are cut across it. The L's corner has no point across within
    // reach, and the points 1.5 widths up its upright, on the outline itself, are too near along it.
    let part = ring(&[(8.0, 2.0), (8.0, 10.0), (10.0, 10.0), (10.0, 0.0), (-50.0, 0.0), (-50.0, 0.2), (0.0, 0.2), (0.0, 2.0)]);
    let pieces = cut(&part, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    assert_eq!(pieces.len(), 2);
}

#[test]
fn req_font_041_the_outline_is_looked_at_in_even_steps_from_its_start() {
    // A square 1 mm across in steps of 0.25 mm: 4 points along each side, the next side's first at its corner.
    let square = [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
    let samples = sampled(&square, 0.25, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(samples.len(), 16);
    assert_eq!((samples[4].at, samples[4].edge), (p(1.0, 0.0), 1));
}

#[test]
fn req_font_041_a_cut_ending_beside_a_point_of_the_outline_ends_at_it() {
    // A square 10 mm across looked at in steps of 0.35 mm: the second side's first point lies 0.15 mm after
    // its corner and its last 0.05 mm before the next, and so on round.
    let square = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)];
    let mut meter = Budget::DEFAULT.meter();
    let samples = sampled(&square, 0.35, &mut meter).unwrap();
    let on = |edge: usize| -> Vec<usize> { (0..samples.len()).filter(|&s| samples[s].edge == edge).collect() };
    let mut cut_ends = |a: usize, b: usize| -> Vec<[Point; 2]> {
        let pieces = pieces(&square, (&samples, 0.35), &[(a, b)], &mut meter).unwrap().unwrap();
        assert_eq!(pieces.len(), 2);
        let total: f64 = pieces.iter().map(|piece| signed_area(&piece.part.outline).abs()).sum();
        assert!((total - 100.0).abs() < 1e-9, "{total}");
        pieces[0].cuts.clone()
    };
    // From the second side's first point to the fourth's: corner to corner.
    let (second, fourth) = (on(1), on(3));
    assert_eq!(cut_ends(second[0], fourth[0]), [[p(10.0, 0.0), p(0.0, 10.0)]]);
    // From their last points: the other 2 corners, the fourth side's last end being the ring's first point.
    assert_eq!(cut_ends(*second.last().unwrap(), *fourth.last().unwrap()), [[p(10.0, 10.0), p(0.0, 0.0)]]);
    // The first side's last point but one lies 0.55 mm before its corner, more than a step: it stays.
    let first = on(0);
    let [[from, _]] = cut_ends(first[first.len() - 2], on(2)[14]).try_into().unwrap();
    assert!((from.x() - 9.45).abs() < 1e-9, "{from:?}");
}

#[test]
fn req_font_041_a_cut_ending_a_whole_step_from_a_point_of_the_outline_stays() {
    // In steps of 0.5 mm, the points of a square 10 mm across lie on whole steps: the first side's second
    // point is a step after its corner, and its last a step before the next. Neither moves.
    let square = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)];
    let mut meter = Budget::DEFAULT.meter();
    let samples = sampled(&square, 0.5, &mut meter).unwrap();
    let first: Vec<usize> = (0..samples.len()).filter(|&s| samples[s].edge == 0).collect();
    let across = (0..samples.len()).find(|&s| samples[s].edge == 2 && samples[s].at.x() == 5.0).unwrap();
    for (s, x) in [(first[1], 0.5), (*first.last().unwrap(), 9.5)] {
        let pieces = pieces(&square, (&samples, 0.5), &[(s, across)], &mut meter).unwrap().unwrap();
        assert_eq!(pieces[0].cuts, [[p(x, 0.0), p(5.0, 10.0)]]);
    }
}

#[test]
fn diag_sc_w1128_a_part_sewn_as_rows_says_nothing_of_a_column() {
    // The same band, its narrow parts sewn as rows (`auto_narrow_rows` at its default, `REQ-AUTO-226`): it sews as
    // one fill of rows, and no SC-W1128 says that it sews as a satin column.
    use stitchcraft_core::Code;
    let arc = |radius: f64, from: f64, to: f64| {
        (0..=48).map(move |i| {
            let (sin, cos) = math::sin_cos(from + (to - from) * f64::from(i) / 48.0);
            (radius * cos, radius * sin)
        })
    };
    let turn = 1.5 * std::f64::consts::PI;
    let band: Vec<(f64, f64)> = arc(3.5, 0.0, turn).chain(arc(1.0, turn, 0.0)).collect();
    let mut element = glyph_element("band", &[&band]);
    element.params.remove(crate::auto::NARROW_ROWS);
    let made = crate::auto::digitize(&element, &crate::design::DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(made.stitches, Some(crate::auto::Stitches::Fill), "{:?}", made.diagnostics);
    assert!(made.diagnostics.iter().all(|d| d.code != Code::GlyphPieceNotColumn), "{:?}", made.diagnostics);
}
