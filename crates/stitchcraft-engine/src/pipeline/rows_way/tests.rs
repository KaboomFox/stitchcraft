//! Which way a letter's piece sewn as rows keeps (`REQ-FONT-070`), and what its reading counts.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_core::ElementId;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{FillRule, Hints, Path, Segment, Shape, Subpath};
use crate::generators::tatami::{FILL_UNDERLAY, IN_SECTIONS};

/// A reading of `most` fills, `cuts` cuts, its end `end` tenths of a millimetre from the next element, `stitches`
/// needle points, `past` mm outside the outline.
fn read(most: f64, cuts: usize, end: i64, stitches: usize, past: f64) -> Reading {
    Reading { most, cuts, end, stitches, past }
}

/// The ways of the route, the sections and the sections beside, as read.
fn three(route: Reading, sections: Reading, beside: Reading) -> Vec<(Way, Reading)> {
    vec![(Way::Route, route), (Way::Sections, sections), (Way::Beside, beside)]
}

#[test]
fn req_font_070_the_least_thick_way_within_reach_of_the_route_is_kept() {
    // Sections read lowest; the route is 0.1 fills higher, beyond the reach of the lowest: sections, whatever
    // their cuts.
    let tried = three(read(1.6, 0, 0, 50, 0.2), read(1.5, 2, 10, 60, 0.2), read(1.56, 0, 0, 40, 0.2));
    assert_eq!(pick(&tried), Some(1));
    // Within reach of the lowest, the fewest cuts, then the end nearest the next element, then the fewest
    // stitches, then the route before the sections.
    let tried = three(read(1.54, 1, 0, 50, 0.2), read(1.5, 1, 3, 60, 0.2), read(1.54, 0, 9, 70, 0.2));
    assert_eq!(pick(&tried), Some(2));
    let tried = three(read(1.5, 0, 4, 50, 0.2), read(1.5, 0, 3, 60, 0.2), read(1.5, 0, 3, 55, 0.2));
    assert_eq!(pick(&tried), Some(2));
    let tried = three(read(1.5, 0, 3, 55, 0.2), read(1.5, 0, 3, 55, 0.2), read(1.5, 0, 3, 56, 0.2));
    assert_eq!(pick(&tried), Some(0));
    // Exactly the reach of the lowest is within it; just past it is not.
    let tried = three(read(1.55, 0, 0, 50, 0.2), read(1.5, 1, 0, 50, 0.2), read(1.5501, 0, 0, 40, 0.2));
    assert_eq!(pick(&tried), Some(0));
}

#[test]
fn req_font_070_no_way_thicker_than_the_route_or_farther_outside_is_kept() {
    // A way 0.05 fills over the route's is kept for its cuts; one just more over is not.
    let tried = three(read(1.5, 2, 0, 50, 0.2), read(1.55, 0, 0, 50, 0.2), read(1.5501, 0, 0, 40, 0.2));
    assert_eq!(pick(&tried), Some(1));
    // A way 0.1 mm farther outside the outline than the route's is kept; one just farther is not, and it does
    // not count as the lowest either: the route is then within reach.
    let tried = three(read(1.5, 1, 0, 50, 0.2), read(1.2, 0, 0, 50, 0.2 + PAST_ROUTE), read(1.0, 0, 0, 40, 0.3001));
    assert_eq!(pick(&tried), Some(1));
    let tried = three(read(1.5, 1, 0, 50, 0.2), read(1.5, 1, 0, 60, 0.3001), read(1.0, 0, 0, 40, 0.31));
    assert_eq!(pick(&tried), Some(0));
    // Without the route read there is nothing to hold the others to.
    assert_eq!(pick(&[(Way::Sections, read(1.0, 0, 0, 1, 0.0))]), None);
}

/// A small fill sewn as rows, as `auto::rows` sets it: 1.2 by 3 mm, in sections.
fn piece() -> Generated {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let ring = Subpath {
        start: p(0.0, 0.0),
        segments: vec![Segment::Line(p(1.2, 0.0)), Segment::Line(p(1.2, 3.0)), Segment::Line(p(0.0, 3.0))],
        closed: true,
    };
    let element = Element {
        id: ElementId::new("piece").unwrap(),
        name: None,
        shape: Shape::Fill { path: Path { subpaths: vec![ring] }, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        params: [(ROWS_ORDER, IN_SECTIONS), (FILL_UNDERLAY, "false")].into_iter().collect(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    };
    let budget = Budget::DEFAULT;
    let generation = generate_with(&element, &DesignSettings::default(), REFERENCE, &Neighbours::default(), &budget, &mut budget.meter()).unwrap();
    generation.generated.unwrap()
}

#[test]
fn req_font_070_a_way_is_read_with_the_locks_its_cuts_add() {
    let sewn = piece();
    let start = sewn.groups[0][0];
    let finish = *sewn.groups.last().unwrap().last().unwrap();
    let far = Point::new(start.x() + 5.0, start.y()).unwrap();
    // A needle beside its start and the next element at its end: nothing is cut, nothing tied.
    let next = Approach::Point(finish);
    let joined = cuts(&sewn, (Some(start), Some(&next)), &Budget::DEFAULT).unwrap();
    assert_eq!((joined.tied, joined.count), ((false, false), 0));
    // A needle 5 mm away and nothing next: the move in is cut and counted, and both ends are tied.
    let apart = cuts(&sewn, (Some(far), None), &Budget::DEFAULT).unwrap();
    assert_eq!((apart.tied, apart.count), ((true, true), 1));
    // The next element beyond a sewn move: the move out is cut too.
    let away = Approach::Point(Point::new(finish.x(), finish.y() + 1.5).unwrap());
    assert_eq!(cuts(&sewn, (Some(start), Some(&away)), &Budget::DEFAULT).unwrap().tied, (false, true));
    // The locks lay thread where the piece starts and ends: the tied reading is the thicker.
    let cap = 4.0;
    let (untied, tied) = (thickest(&sewn, &joined, cap, &Budget::DEFAULT).unwrap(), thickest(&sewn, &apart, cap, &Budget::DEFAULT).unwrap());
    assert!(tied > untied, "{tied} against {untied}");
    // Each lock alone lays thread too.
    let tied_in = cuts(&sewn, (Some(far), Some(&next)), &Budget::DEFAULT).unwrap();
    let tied_off = cuts(&sewn, (Some(start), None), &Budget::DEFAULT).unwrap();
    assert_eq!((tied_in.tied, tied_off.tied), ((true, false), (false, true)));
    for one in [tied_in, tied_off] {
        let most = thickest(&sewn, &one, cap, &Budget::DEFAULT).unwrap();
        assert!(most > untied, "{most} against {untied}");
    }
}

#[test]
fn req_font_070_a_move_of_exactly_a_millimetre_is_sewn_and_one_more_is_cut() {
    let p = |x: f64| Point::new(x, 0.0).unwrap();
    let sewn = Generated { groups: vec![vec![p(0.0), p(1.0)], vec![p(2.0), p(3.0)]], ..piece() };
    let next = |x: f64| Approach::Point(p(x));
    // 1 mm from the needle, between the groups and to the next element: nothing is cut.
    let exact = cuts(&sewn, (Some(p(-1.0)), Some(&next(4.0))), &Budget::DEFAULT).unwrap();
    assert_eq!((exact.tied, exact.gaps.clone(), exact.count, exact.end), ((false, false), vec![false], 0, 10));
    // A little more each way: each move is cut, 3 cuts.
    let sewn = Generated { groups: vec![vec![p(0.0), p(1.0)], vec![p(2.001), p(3.0)]], ..sewn };
    let more = cuts(&sewn, (Some(p(-1.001)), Some(&next(4.001))), &Budget::DEFAULT).unwrap();
    assert_eq!((more.tied, more.gaps, more.count), ((true, true), vec![true], 3));
}
