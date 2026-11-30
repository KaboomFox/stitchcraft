//! The corner rule's paths in sorting a glyph's parts (`REQ-FONT-041`).

use stitchcraft_core::Budget;
use stitchcraft_core::math::sin_cos;

use super::*;
use crate::normalize::region::geom;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn outline(points: &[(f64, f64)]) -> Polygon {
    Polygon { outline: geom::closed(&points.iter().map(|&(x, y)| p(x, y)).collect::<Vec<_>>()), holes: Vec::new() }
}

fn bounds() -> Bounds {
    Bounds::of(&AutoParams::defaults(), Mm::new(1.0).unwrap())
}

fn glyph(rules: &AutoParams) -> By<'_> {
    By { rules, open: &|_, _| Ok(true), marks: Box::leak(Box::default()), glyph: true }
}

fn codes(sorted: &Parts) -> Vec<Code> {
    sorted.said.iter().map(|said| said.code).collect()
}

/// A band 2.5 mm wide bent three quarters of the way round a point 1 mm inside it, which a column refuses for
/// crowding (as `req_auto_068` draws it).
fn band() -> Polygon {
    let arc = |radius: f64, from: f64, to: f64| {
        (0..=48).map(move |i| {
            let (sin, cos) = sin_cos(from + (to - from) * f64::from(i) / 48.0);
            (radius * cos, radius * sin)
        })
    };
    let turn = 1.5 * std::f64::consts::PI;
    outline(&arc(3.5, 0.0, turn).chain(arc(1.0, turn, 0.0)).collect::<Vec<_>>())
}

/// A tail's sliver of a bold serif's K at capitals 25 mm tall, whose centre line can't be found (SC-E0009).
fn sliver() -> Polygon {
    outline(&[
        (24.802807491330896, 0.0),
        (25.224887556221802, 0.0),
        (25.40969367499929, -1.082435838499805),
        (25.29592213817523, -0.4160596944275312),
    ])
}

#[test]
fn req_font_041_a_glyph_s_crowded_part_is_cut_and_not_filled() {
    let rules = AutoParams::defaults();
    let id = ElementId::new("glyph").unwrap();
    let sorted = sorted(&id, vec![band()], &bounds(), glyph(&rules), &mut Budget::DEFAULT.meter()).unwrap();
    assert!(sorted.filled.is_empty(), "{:?}", sorted.said);
    assert!(codes(&sorted).contains(&Code::GlyphPartCut), "{:?}", sorted.said);
    let [first, ..] = sorted.refused.as_slice() else { panic!("{:?}", sorted.refused) };
    assert!(first.cut && !first.piece && !first.hole, "{first:?}");
    // The same band of an ordinary shape is filled, as M13 fills it.
    let plain = sorted_with(&id, band(), By { glyph: false, ..glyph(&rules) });
    assert_eq!(plain.filled.len(), 1);
    assert_eq!(plain.refused, vec![Refused { cause: plain.refused[0].cause, hole: false, piece: false, cut: false }]);
}

fn sorted_with(id: &ElementId, part: Polygon, by: By<'_>) -> Parts {
    sorted(id, vec![part], &bounds(), by, &mut Budget::DEFAULT.meter()).unwrap()
}

/// `n` points round a circle of radius `r` about (`x`, 0), counter-clockwise in y-up axes.
fn circle(x: f64, r: f64, n: u32) -> Vec<Point> {
    (0..n)
        .map(|i| {
            let (sin, cos) = sin_cos(std::f64::consts::TAU * f64::from(i) / f64::from(n));
            p(x + r * cos, r * sin)
        })
        .collect()
}

/// A square 16 mm across with a round hole 8 mm across: a column round the hole sews too long a stitch at the
/// corners (as `req_auto_035` draws it).
fn ring() -> Polygon {
    Polygon { holes: vec![geom::closed(&circle(0.0, 4.0, 48))], ..outline(&[(-8.0, -8.0), (8.0, -8.0), (8.0, 8.0), (-8.0, 8.0)]) }
}

#[test]
fn req_font_041_a_glyph_s_refused_part_with_a_hole_stays_filled() {
    let rules = AutoParams::defaults();
    let sorted = sorted_with(&ElementId::new("glyph").unwrap(), ring(), glyph(&rules));
    assert_eq!(sorted.filled.len(), 1);
    assert_eq!(codes(&sorted), [Code::AutoSatinFilled]);
    let [refused] = sorted.refused.as_slice() else { panic!("{:?}", sorted.refused) };
    assert!(refused.hole && !refused.cut, "{refused:?}");
}

#[test]
fn req_font_041_a_piece_no_column_sews_runs_along_its_middle() {
    let id = ElementId::new("glyph").unwrap();
    let mut sorted = Parts::default();
    let bar = outline(&[(0.0, 0.0), (10.0, 0.0), (10.0, 2.0), (0.0, 2.0)]);
    run_along(&id, bar, Measures::of_breadth(20.0, Breadth::Medium), corners::unmade_piece(&id), &mut sorted, &mut Budget::DEFAULT.meter()).unwrap();
    assert!(matches!(sorted.along.as_slice(), [Along::Narrow(narrow)] if (narrow.width.get() - 2.0).abs() < 0.2), "{:?}", sorted.along);
    assert_eq!(codes(&sorted), [Code::GlyphPieceNotColumn]);
    assert!(sorted.said[0].message.contains("triple run"), "{}", sorted.said[0]);
    // A piece whose centre line can't be found stays in the fill, a bug, as any part's does.
    let mut lost = Parts::default();
    run_along(&id, sliver(), Measures::of_breadth(0.1, Breadth::Medium), corners::unmade_piece(&id), &mut lost, &mut Budget::DEFAULT.meter())
        .unwrap();
    assert_eq!((lost.filled.len(), codes(&lost)), (1, vec![Code::InternalCheckFailed]));
}

#[test]
fn req_font_041_a_piece_that_crowds_sews_as_satin_and_others_run() {
    let id = ElementId::new("glyph").unwrap();
    let rules = AutoParams::defaults();
    let measures = Measures::of_breadth(10.0, Breadth::Medium);
    let mut crowded = Parts::default();
    satin_all_the_same(&id, band(), &[], (&bounds(), glyph(&rules)), (3.5, measures), &mut crowded, &mut Budget::DEFAULT.meter()).unwrap();
    assert!(matches!(crowded.along.as_slice(), [Along::Columns(_)]), "{:?}", crowded.said);
    assert_eq!(codes(&crowded), [Code::GlyphPieceNotColumn]);
    assert!(crowded.said[0].message.contains("3.5 mm of one edge"), "{}", crowded.said[0]);
    // A square 8 mm across sews too long a stitch as a column, and runs.
    let mut long = Parts::default();
    let square = outline(&[(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)]);
    satin_all_the_same(&id, square, &[], (&bounds(), glyph(&rules)), (3.0, measures), &mut long, &mut Budget::DEFAULT.meter()).unwrap();
    assert!(matches!(long.along.as_slice(), [Along::Narrow(_)]), "{:?}", long.said);
    assert!(long.said[0].message.contains("mm long"), "{}", long.said[0]);
    // A sliver makes no column: it would run, and its centre line is lost.
    let mut none = Parts::default();
    satin_all_the_same(&id, sliver(), &[], (&bounds(), glyph(&rules)), (3.0, measures), &mut none, &mut Budget::DEFAULT.meter()).unwrap();
    assert!(none.along.is_empty() && none.filled.len() == 1, "{:?}", none.said);
}

#[test]
fn req_font_041_a_piece_still_refused_for_a_long_stitch_or_its_rails_runs() {
    // Sorted as pieces: the ring's column sews too long a stitch, and a ring whose round hole touches its
    // outline has a column that would touch itself (as `parts_as_wide_as_a_satin_column_…` draws it).
    let id = ElementId::new("glyph").unwrap();
    let rules = AutoParams::defaults();
    let stroke = stroke(&bounds());
    let clockwise = |mut corners: Vec<Point>| {
        corners.reverse();
        geom::closed(&corners)
    };
    let pinched = Polygon { outline: clockwise(circle(20.0, 4.0, 32)), holes: vec![geom::closed(&circle(22.0, 2.0, 16))] };
    for (part, cause, said) in [(ring(), Cause::Corner, "mm long"), (pinched, Cause::Rails, "can't be drawn")] {
        let mut piece = Parts::default();
        sort(&id, part, &stroke, glyph(&rules), Sorting::Corner(&[]), &mut piece, &mut Budget::DEFAULT.meter()).unwrap();
        assert!(piece.filled.is_empty() && matches!(piece.along.as_slice(), [Along::Narrow(_)]), "{:?}", piece.said);
        assert_eq!(piece.refused, [Refused { cause, hole: true, piece: true, cut: false }]);
        assert_eq!(codes(&piece), [Code::GlyphPieceNotColumn]);
        assert!(piece.said[0].message.contains(said), "{}", piece.said[0]);
    }
}

#[test]
fn req_font_041_a_piece_is_judged_as_a_stretch_of_a_stroke() {
    // The rules compact, uneven and arms don't judge a piece; the others stand as they are.
    let piece = stroke(&bounds());
    assert_eq!((piece.min_slenderness, piece.fill_uneven, piece.max_reach), (0.0, false, f64::INFINITY));
    assert!(bounds().min_slenderness > 0.0 && bounds().fill_uneven && bounds().max_reach.is_finite());
    assert_eq!((piece.narrowest, piece.max_satin), (bounds().narrowest, bounds().max_satin));
}
