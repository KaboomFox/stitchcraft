//! Which way a letter's piece sewn as rows keeps (`REQ-FONT-070`), and what its reading counts.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_core::ElementId;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{FillRule, Hints, Path, Segment, Shape, Subpath};
use crate::generators::tatami::{FILL_UNDERLAY, IN_SECTIONS};

/// A way that leaves `shows` half millimetres of thread showing and needs `cuts` cuts, its end `end` tenths of a
/// millimetre from the next element, of `stitches` needle points, `past` mm outside the outline.
fn left(shows: i64, cuts: usize, end: i64, stitches: usize, past: f64) -> Reading {
    Reading { shows, cuts, end, stitches, past }
}

/// The way kept of the route, the sections and the route onward, left as `tried` says and each reading `most`
/// fills, and the ways read for it, in order.
fn kept(tried: [Reading; 3], most: [Option<f64>; 3]) -> (Option<Way>, Vec<Way>) {
    let ways = [Way::Route, Way::Sections, Way::Onward];
    let tried: Vec<(Way, Reading)> = ways.into_iter().zip(tried).collect();
    let mut read = Vec::new();
    let at = pick(&tried, |at| {
        read.push(ways[at]);
        most[at]
    });
    (at.map(|at| ways[at]), read)
}

#[test]
fn req_font_070_the_way_that_leaves_the_least_thread_showing_is_kept() {
    let thin = [Some(1.9), Some(2.2), Some(1.5)];
    // The least thread showing, whatever the cuts, the ends and the thickness, up to the thickness that is thin
    // enough; the others are not read.
    let tried = [left(9, 0, 0, 10, 0.2), left(3, 2, 9, 90, 0.2), left(4, 0, 0, 10, 0.2)];
    assert_eq!(kept(tried, thin), (Some(Way::Sections), vec![Way::Sections]));
    // Then the fewest cuts, then the end nearest the next element, then the fewest stitches, then the route.
    let tried = [left(3, 1, 0, 10, 0.2), left(3, 1, 0, 10, 0.2), left(3, 0, 9, 90, 0.2)];
    assert_eq!(kept(tried, thin).0, Some(Way::Onward));
    let tried = [left(3, 1, 5, 10, 0.2), left(3, 1, 4, 90, 0.2), left(3, 1, 5, 10, 0.2)];
    assert_eq!(kept(tried, thin).0, Some(Way::Sections));
    let tried = [left(3, 1, 5, 11, 0.2), left(3, 1, 5, 12, 0.2), left(3, 1, 5, 10, 0.2)];
    assert_eq!(kept(tried, thin).0, Some(Way::Onward));
    let tried = [left(3, 1, 5, 10, 0.2); 3];
    assert_eq!(kept(tried, thin).0, Some(Way::Route));
}

#[test]
fn req_font_070_a_way_that_sews_thick_is_kept_only_where_the_others_do_too() {
    // The sections leave the least showing, then the route onward, and the route the most.
    let tried = [left(9, 0, 0, 10, 0.2), left(1, 0, 0, 10, 0.2), left(2, 0, 0, 10, 0.2)];
    let kept = |route: f64, sections: f64, onward: f64| kept(tried, [Some(route), Some(sections), Some(onward)]);
    // Just over the thickness that is thin enough: the next way that is, is kept.
    assert_eq!(kept(1.9, 2.201, 2.2), (Some(Way::Onward), vec![Way::Sections, Way::Onward]));
    assert_eq!(kept(1.9, 2.201, 2.201).0, Some(Way::Route));
    // With none thin, one no thicker than the route's, or within 0.15 fills of the thinnest, is as thin.
    assert_eq!(kept(2.5, 2.5, 2.4), (Some(Way::Sections), vec![Way::Sections, Way::Onward, Way::Route]));
    assert_eq!(kept(2.5, 2.7, 2.501).0, Some(Way::Onward));
    assert_eq!(kept(2.5, 2.7, 2.7).0, Some(Way::Route));
    // 2.625 is 0.125 over the thinnest and 2.75 is 0.25 over it.
    assert_eq!(kept(2.5, 2.625, 2.9).0, Some(Way::Sections));
    assert_eq!(kept(2.5, 2.75, 2.9).0, Some(Way::Route));
}

#[test]
fn req_font_070_no_way_farther_outside_than_the_route_and_none_unread_is_kept() {
    let thin = [Some(1.9); 3];
    // Exactly 0.1 mm farther outside the outline than the route's farthest point is kept, a little more is not,
    // and is not read.
    let tried = [left(9, 0, 0, 10, 0.2), left(1, 0, 0, 10, 0.2 + PAST_ROUTE), left(0, 0, 0, 10, 0.3001)];
    assert_eq!(kept(tried, thin), (Some(Way::Sections), vec![Way::Sections]));
    // A way that can't be read is passed over.
    let tried = [left(9, 0, 0, 10, 0.2), left(1, 0, 0, 10, 0.2), left(2, 0, 0, 10, 0.2)];
    assert_eq!(kept(tried, [Some(1.9), None, Some(1.9)]).0, Some(Way::Onward));
    // Where none before it is thin and the route's can't be read, there is nothing to hold the others to.
    assert_eq!(kept(tried, [None, Some(2.5), Some(2.5)]).0, None);
    assert_eq!(pick(&[(Way::Sections, left(0, 0, 0, 1, 0.0))], |_| Some(1.0)), None);
}

#[test]
fn req_font_070_the_thread_showing_is_what_no_later_stitch_of_the_piece_covers() {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let shown = |groups: Vec<Vec<Point>>, needle: Option<Point>, next: Option<Approach>| {
        showing(&Generated { groups, ..piece() }, (needle, next.as_ref()), &Budget::DEFAULT).unwrap()
    };
    let row = vec![p(0.0, 0.0), p(4.0, 0.0)];
    // 3 mm in, over cloth, in half millimetres; a move of 1 mm is sewn and shows nothing; nor does no needle.
    assert!((5..=6).contains(&shown(vec![row.clone()], Some(p(-3.0, 0.0)), None)));
    assert_eq!(shown(vec![row.clone()], Some(p(-1.0, 0.0)), None), 0);
    assert_eq!(shown(vec![row.clone()], None, None), 0);
    // In along the row it then sews: covered but for the thread's half width past its end.
    assert_eq!(shown(vec![row.clone()], Some(p(4.0, 0.0)), None), 0);
    // Out to the next element 2 mm away: all of it shows, over the piece's own stitches too.
    let point = |x: f64| Some(Approach::Point(p(x, 0.0)));
    assert_eq!((shown(vec![row.clone()], None, point(6.0)), shown(vec![row.clone()], None, point(5.0))), (4, 0));
    assert_eq!(shown(vec![row.clone()], None, point(0.0)), 8);
    // Between 2 groups, over cloth; and over a group sewn before, which covers nothing.
    let below = vec![p(4.0, 3.0), p(0.0, 3.0)];
    assert_eq!(shown(vec![row.clone(), below.clone()], None, None), shown(vec![below], Some(p(4.0, 0.0)), None));
    assert!(shown(vec![row, vec![p(0.0, 3.0), p(4.0, 3.0)]], None, None) >= 9);
}

#[test]
fn req_font_070_a_way_lies_outside_by_its_farthest_needle_point() {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let square = Approach::Area(vec![crate::normalize::region::Polygon {
        outline: vec![p(0.0, 0.0), p(4.0, 0.0), p(4.0, 4.0), p(0.0, 4.0), p(0.0, 0.0)],
        holes: Vec::new(),
    }]);
    let past = |groups: Vec<Vec<Point>>| outside(&Generated { groups, ..piece() }, &square, &Budget::DEFAULT);
    // Inside and on the outline it lies 0 out; outside, as far as the farthest point of any group.
    assert_eq!(past(vec![vec![p(1.0, 1.0), p(4.0, 2.0)]]), Some(0.0));
    assert_eq!(past(vec![vec![p(1.0, 1.0), p(4.25, 2.0)], vec![p(-0.5, 1.0), p(2.0, 2.0)]]), Some(0.5));
    // With no work left it can't be read.
    let sewn = Generated { groups: vec![vec![p(1.0, 1.0)]], ..piece() };
    assert_eq!(outside(&sewn, &square, &Budget { max_work: 0, ..Budget::DEFAULT }), None);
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
    // The 2 ways are generated and measured, and only the one kept is read on the grids.
    assert_eq!((planned.generations.len(), planned.thickest.len(), planned.past.len()), (2, 1, 2));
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
fn req_font_070_the_route_is_tried_onward_only_with_a_letter_beside() {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let beside = Neighbours { needle: Some(p(-2.0, 0.0)), next: Some(Approach::Point(p(3.0, 0.0))) };
    let ways = |beside: Neighbours| {
        let mut planned = Planned::default();
        let sides = Sides { alone: Neighbours::default(), beside: beside.clone() };
        chosen(&drawn(0.0), (&DesignSettings::default(), REFERENCE, &Budget::DEFAULT), u32::MAX, (&sides, 4.0), &mut planned).unwrap();
        let onward = Planned::key(&drawn(0.0), &beside, false);
        (planned.generations.len(), planned.generations.contains_key(&onward))
    };
    // The route alone, the sections and the route from letter to letter; with none beside, that last is the first.
    assert_eq!(ways(beside), (3, true));
    assert_eq!(ways(Neighbours::default()), (2, true));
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
