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

/// A small fill sewn as rows, as `auto::rows` sets it: 1.2 by 3 mm, in sections, with its shape moved by `by`.
fn drawn(by: f64) -> Element {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let ring = Subpath {
        start: p(by, 0.0),
        segments: vec![Segment::Line(p(1.2 + by, 0.0)), Segment::Line(p(1.2 + by, 3.0)), Segment::Line(p(by, 3.0))],
        closed: true,
    };
    Element {
        id: ElementId::new("piece").unwrap(),
        name: None,
        shape: Shape::Fill { path: Path { subpaths: vec![ring] }, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        params: [(ROWS_ORDER, IN_SECTIONS), (FILL_UNDERLAY, "false")].into_iter().collect(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// What [`drawn`] sews where it stands.
fn piece() -> Generated {
    let element = drawn(0.0);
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

#[test]
fn req_font_070_a_way_of_2_groups_is_read_with_its_jump_and_the_locks_at_it() {
    // A group of rows, then one a jump away: the jump runs back over the first and lays no thread, and where the
    // thread is cut at it, the first is tied off and the second tied in there.
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let rows = |x: f64| -> Vec<Point> { (0..8).flat_map(|k| [p(x, 0.4 * f64::from(k)), p(x + 2.0, 0.4 * f64::from(k))]).collect() };
    let one = |group: Vec<Point>| Generated { groups: vec![group], ..piece() };
    let two = Generated { groups: vec![rows(0.0), rows(-4.0)], ..piece() };
    let read =
        |sewn: &Generated, gaps: Vec<bool>| thickest(sewn, &Cuts { tied: (false, false), gaps, count: 0, end: 0 }, 4.0, &Budget::DEFAULT).unwrap();
    let alone = read(&one(rows(0.0)), Vec::new()).max(read(&one(rows(-4.0)), Vec::new()));
    let sewn_over = read(&one([rows(0.0), rows(-4.0)].concat()), Vec::new());
    assert!(sewn_over > alone, "{sewn_over} {alone}");
    assert_eq!(read(&two, vec![false]), alone);
    let cut = read(&two, vec![true]);
    assert!(cut > alone, "{cut} against {alone}");
    // Each side of the cut alone: the first group tied off, the second tied in.
    let half = |tied: (bool, bool), group: Vec<Point>| {
        thickest(&one(group), &Cuts { tied, gaps: Vec::new(), count: 0, end: 0 }, 4.0, &Budget::DEFAULT).unwrap()
    };
    assert_eq!(cut, half((false, true), rows(0.0)).max(half((true, false), rows(-4.0))));
}

/// [`drawn`] planned with `left` stitches left, its neighbours none, with what `planned` keeps.
fn choose(element: &Element, left: u32, planned: &mut Planned) -> Result<Generation, Vec<Diagnostic>> {
    let sides = Sides { alone: Neighbours::default(), beside: Neighbours::default() };
    chosen(element, (&DesignSettings::default(), REFERENCE, &Budget::DEFAULT), left, (&sides, 4.0), planned)
}

#[test]
fn req_font_070_a_way_is_generated_once_for_like_pieces_and_counts_against_the_stitches_left() {
    let mut planned = Planned::default();
    let first = choose(&drawn(0.0), u32::MAX, &mut planned).unwrap();
    assert_eq!((planned.generations.len(), planned.thickest.len(), planned.past.len()), (2, 2, 2));
    // A piece whose points differ by less than half a ten-thousandth of a millimetre is a like one, and sews what
    // is kept: here each way kept has a needle point more at its end.
    let more = |generation: &mut Generation| generation.generated.as_mut().unwrap().groups[0].push(Point::new(0.5, 9.0).unwrap());
    planned.generations.values_mut().for_each(more);
    let again = choose(&drawn(0.000_01), u32::MAX, &mut planned).unwrap();
    assert_eq!((points(&again), planned.generations.len()), (points(&first) + 1, 2));
    // With as many stitches left as it has it is kept, and with one less generated again.
    let enough = u32::try_from(planned.generations.values().map(points).max().unwrap()).unwrap();
    assert_eq!(points(&choose(&drawn(0.0), enough, &mut planned).unwrap()), points(&again));
    assert!(choose(&drawn(0.0), 5, &mut planned).is_err());
    // Other pieces, a hundredth of a millimetre or a whole millimetre off, are not like it.
    for by in [0.01, 1.0] {
        let before = planned.generations.len();
        choose(&drawn(by), u32::MAX, &mut planned).unwrap();
        assert_eq!(planned.generations.len(), before + 2, "{by}");
    }
}

#[test]
fn req_font_070_the_route_s_way_is_kept_where_it_can_t_be_read() {
    // Work enough to generate the piece as the route sews it, and too little to read it on 25 grids.
    let sides = Sides { alone: Neighbours::default(), beside: Neighbours::default() };
    let route = with(&drawn(0.0), &[(ROWS_ORDER, BY_ROUTE.to_string())]);
    let settings = DesignSettings::default();
    let mut spent = Budget::DEFAULT.meter();
    let expected = generate_with(&route, &settings, REFERENCE, &Neighbours::default(), &Budget::DEFAULT, &mut spent).unwrap();
    let budget = Budget { max_work: Budget::DEFAULT.max_work - spent.work_left(), ..Budget::DEFAULT };
    let sewn = chosen(&drawn(0.0), (&settings, REFERENCE, &budget), u32::MAX, (&sides, 4.0), &mut Planned::default()).unwrap();
    assert!(
        thickest(expected.generated.as_ref().unwrap(), &cuts(expected.generated.as_ref().unwrap(), (None, None), &budget).unwrap(), 4.0, &budget)
            .is_none()
    );
    assert_eq!(sewn.generated.map(|sewn| sewn.groups), expected.generated.map(|sewn| sewn.groups));
}

#[test]
fn req_font_070_ways_are_like_only_with_the_same_neighbours() {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let line = |x: f64| vec![p(x, 0.0), p(x, 1.0)];
    let area = |x: f64, hole: f64| Approach::Area(vec![crate::normalize::region::Polygon { outline: line(x), holes: vec![line(hole)] }]);
    let nexts = [
        None,
        Some(Approach::Point(p(1.0, 0.0))),
        Some(Approach::Point(p(1.0, 0.001))),
        Some(Approach::Shape(vec![line(1.0)])),
        Some(Approach::Shape(vec![line(1.001)])),
        Some(area(1.0, 2.0)),
        Some(area(1.0, 2.001)),
        Some(area(1.001, 2.0)),
    ];
    let element = drawn(0.0);
    let mut keys = std::collections::BTreeSet::new();
    for next in &nexts {
        for needle in [None, Some(p(3.0, 0.0)), Some(p(3.001, 0.0))] {
            for sections in [false, true] {
                keys.insert(Planned::key(&element, &Neighbours { needle, next: next.clone() }, sections));
            }
        }
    }
    assert_eq!(keys.len(), 8 * 3 * 2);
    let of = |next: Approach| Planned::key(&element, &Neighbours { needle: None, next: Some(next) }, true);
    assert_eq!(of(area(1.0, 2.0)), of(area(1.000_01, 2.0)));
}
