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
    By { rules, open: &|_, _| Ok(true), marks: Box::leak(Box::default()), glyph: true, hairlines: true }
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
    turned(x, r, n, 0.0)
}

/// [`circle`]'s points from `turn` of a step past the x axis.
fn turned(x: f64, r: f64, n: u32, turn: f64) -> Vec<Point> {
    (0..n)
        .map(|i| {
            let (sin, cos) = sin_cos(std::f64::consts::TAU * (f64::from(i) + turn) / f64::from(n));
            p(x + r * cos, r * sin)
        })
        .collect()
}

/// `corners` wound clockwise in y-up axes, as a region winds an outline.
fn clockwise(mut corners: Vec<Point>) -> Vec<Point> {
    corners.reverse();
    geom::closed(&corners)
}

/// A ring whose round hole touches its outline at a point: its column would touch itself there (as
/// `parts_as_wide_as_a_satin_column_…` draws it).
fn pinched() -> Polygon {
    Polygon { outline: clockwise(circle(20.0, 4.0, 32)), holes: vec![geom::closed(&circle(22.0, 2.0, 16))] }
}

/// A ring whose hole pokes out through an edge of its outline, 0.05 mm, which no region has: its centre
/// line can't be found, as a bug would make it.
fn poked() -> Polygon {
    Polygon { outline: clockwise(turned(50.0, 4.0, 20, 0.5)), holes: vec![geom::closed(&circle(51.6, 2.4, 40))] }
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
    run_along(&id, poked(), Measures::of_breadth(0.1, Breadth::Medium), corners::unmade_piece(&id), &mut lost, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!((lost.filled.len(), codes(&lost)), (1, vec![Code::InternalCheckFailed]));
}

#[test]
fn req_font_041_a_piece_that_crowds_sews_as_satin_and_others_run() {
    let id = ElementId::new("glyph").unwrap();
    let rules = AutoParams::defaults();
    let measures = Measures::of_breadth(10.0, Breadth::Medium);
    let mut crowded = Parts::default();
    satin_all_the_same(
        &id,
        band(),
        &[],
        (&bounds(), glyph(&rules)),
        (measures, corners::crowded_piece(&id, 3.5), false),
        &mut crowded,
        &mut Budget::DEFAULT.meter(),
    )
    .unwrap();
    assert!(matches!(crowded.along.as_slice(), [Along::Columns(_)]), "{:?}", crowded.said);
    assert_eq!(codes(&crowded), [Code::GlyphPieceNotColumn]);
    assert!(crowded.said[0].message.contains("3.5 mm of one edge"), "{}", crowded.said[0]);
    // A square 8 mm across sews too long a stitch as a column, and runs.
    let mut long = Parts::default();
    let square = outline(&[(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)]);
    satin_all_the_same(
        &id,
        square,
        &[],
        (&bounds(), glyph(&rules)),
        (measures, corners::crowded_piece(&id, 3.0), false),
        &mut long,
        &mut Budget::DEFAULT.meter(),
    )
    .unwrap();
    assert!(matches!(long.along.as_slice(), [Along::Narrow(_)]), "{:?}", long.said);
    assert!(long.said[0].message.contains("mm long"), "{}", long.said[0]);
    // A ring whose column would touch itself makes none: it runs.
    let mut none = Parts::default();
    satin_all_the_same(
        &id,
        pinched(),
        &[],
        (&bounds(), glyph(&rules)),
        (measures, corners::crowded_piece(&id, 3.0), false),
        &mut none,
        &mut Budget::DEFAULT.meter(),
    )
    .unwrap();
    assert!(matches!(none.along.as_slice(), [Along::Narrow(_)]) && none.said[0].message.contains("can't be drawn"), "{:?}", none.said);
}

#[test]
fn req_font_041_a_piece_still_refused_for_a_long_stitch_or_its_rails_runs() {
    // Sorted as pieces: the ring's column sews too long a stitch, and a ring whose round hole touches its
    // outline has a column that would touch itself (as `parts_as_wide_as_a_satin_column_…` draws it).
    let id = ElementId::new("glyph").unwrap();
    let rules = AutoParams::defaults();
    let stroke = stroke(&bounds());
    for (part, cause, said) in [(ring(), Cause::Corner, "mm long"), (pinched(), Cause::Rails, "can't be drawn")] {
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

#[test]
fn req_font_041_a_piece_with_a_short_edge_by_its_cut_would_lose_its_columns() {
    // A stroke of an italic N at capitals 25 mm cut at both ends, with an edge 0.018 mm long where a cut ends
    // beside a point of the outline: its columns can't be found (SC-E0009), and without that edge they
    // can. The corner rule ends a cut at such a point instead (`corners::pieces`).
    let rules = AutoParams::defaults();
    let cuts = [
        [p(18.23387422221872, -5.175768825527166), p(15.457367553763477, -3.8289998355287027)],
        [p(7.779274798793785, -19.789080281244868), p(10.526009483180461, -21.084368670215405)],
    ];
    let mut outline = vec![
        p(7.779274798793785, -19.789080281244868),
        p(15.457367553763477, -3.8289998355287027),
        p(18.23387422221872, -5.175768825527166),
        p(18.23065902577946, -5.157593123207334),
        p(10.526009483180461, -21.084368670215405),
    ];
    let made = |outline: &[Point]| {
        let part = Polygon { outline: outline.to_vec(), holes: Vec::new() };
        columns::columns(&part, &stroke(&bounds()), &rules, &cuts, &|_, _| Ok(true), &mut Budget::DEFAULT.meter()).unwrap()
    };
    assert!(matches!(made(&outline), Made::Broken));
    outline.remove(3);
    assert!(!matches!(made(&outline), Made::Broken));
}

/// Open Sans's v at capitals 12 mm, the part the column rule refuses, at the 186 mm it is set at in its line.
/// Cut at its corners, a piece's columns can't be found (`SC-E0009`), as `e0009/pieces` of M15.3 found.
fn open_sans_v() -> Polygon {
    let points = [
        (185.20383036936983, 0.0),
        (186.7633378932951, 0.0),
        (190.18604651163332, -8.995896032836754),
        (188.72503419971326, -8.995896032836754),
        (186.746922024613, -3.554035567707615),
        (186.32831737346714, -2.3269493844127283),
        (186.0, -1.239398084813729),
        (185.94254445965635, -1.239398084813729),
        (185.64705882352428, -2.322845417249482),
        (185.2284541723784, -3.554035567707615),
        (183.25034199727816, -8.995896032836754),
        (181.7893296853581, -8.995896032836754),
        (185.20383036936983, 0.0),
    ];
    Polygon { outline: points.iter().map(|&(x, y)| p(x, y)).collect(), holes: Vec::new() }
}

#[test]
fn diag_sc_w1129_a_part_whose_piece_can_t_be_measured_is_left_uncut() {
    let id = ElementId::new("glyph").unwrap();
    let rules = AutoParams::defaults();
    let sorted = sorted_with(&id, open_sans_v(), glyph(&rules));
    // No error refuses the text: the part sews as M13 fills it, and SC-W1129 says why it wasn't cut.
    assert!(!codes(&sorted).contains(&Code::InternalCheckFailed), "{:?}", sorted.said);
    assert_eq!(codes(&sorted), [Code::GlyphPartLeftUncut, Code::AutoSatinFilled]);
    assert!(sorted.said[0].message.contains("can't be found"), "{}", sorted.said[0]);
    assert_eq!(sorted.filled, [open_sans_v()]);
    assert_eq!(sorted.refused.iter().map(|r| r.cut).collect::<Vec<_>>(), [false]);
    // Cut, a piece of it can't be measured.
    let pieces = corners::cut(&open_sans_v(), &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let stroke = stroke(&bounds());
    let mut cut = Parts::default();
    for piece in pieces {
        sort(&id, piece.part, &stroke, glyph(&rules), Sorting::Corner(&piece.cuts), &mut cut, &mut Budget::DEFAULT.meter()).unwrap();
    }
    assert!(codes(&cut).contains(&Code::InternalCheckFailed), "{:?}", cut.said);
}
