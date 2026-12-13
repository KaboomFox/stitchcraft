//! The order chooses an open column's ends (`REQ-AUTO-223`).

use stitchcraft_core::{Budget, ElementId, Meter, Mm, Point};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{Cap, FillRule, Hints, Join, Path, Segment, Subpath};
use crate::generate::approach;
use crate::normalize::region::Polygon;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn line(points: &[(f64, f64)], closed: bool) -> Path {
    let start = p(points[0].0, points[0].1);
    let segments = points[1..].iter().map(|&(x, y)| Segment::Line(p(x, y))).collect();
    Path { subpaths: vec![Subpath { start, segments, closed }] }
}

/// An element `id` of `shape` with `params`, automatic.
fn element(id: &str, shape: Shape, params: &[(&str, &str)]) -> Element {
    Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape,
        thread: Thread::new(Rgb::new(200, 30, 30)),
        params: params.iter().copied().collect::<ParamSet>(),
        automatic: true,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// A satin column 2 mm wide along `points`, with a contour under it, which starts near the needle, and `more`.
fn column(points: &[(f64, f64)], more: &[(&str, &str)]) -> Element {
    let mut params = vec![("satin_column", "true"), ("contour_underlay", "true"), ("end_at_nearest_point", "false")];
    params.extend_from_slice(more);
    element("column", Shape::Stroke { path: line(points, false), width: Mm::new(2.0).unwrap(), join: Join::UNSET, cap: Cap::Butt }, &params)
}

/// A column that walks its middle once and starts where it is drawn to: it ends where it starts.
fn walked(points: &[(f64, f64)]) -> Element {
    column(
        points,
        &[
            ("contour_underlay", "false"),
            ("center_walk_underlay", "true"),
            ("center_walk_underlay_repeats", "1"),
            ("start_at_nearest_point", "false"),
        ],
    )
}

const ACROSS: [(f64, f64); 2] = [(0.0, 0.0), (20.0, 0.0)];

/// What a column is weighed against: the needle before it, what comes next, and a glyph's lines.
#[derive(Default)]
struct Around {
    needle: Option<Point>,
    next: Vec<Approach>,
    lines: [Option<f64>; 2],
}

/// The way `column`, a run of its own, is sewn, by its place in [`Turn::ALL`].
fn way_of(column: Column, around: &Around) -> usize {
    let run = Run::new(0, vec![column], around.next.clone(), around.lines, &mut Budget::DEFAULT.meter()).unwrap();
    run.chosen(0, around.needle, &mut Budget::DEFAULT.meter()).unwrap().unwrap().1
}

fn chosen_for(element: &Element, around: &Around) -> Turn {
    let column = Column::of(element, &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    Turn::ALL[way_of(column, around)]
}

fn point_after(x: f64, y: f64) -> Around {
    Around { next: vec![Approach::Point(p(x, y))], ..Around::default() }
}

#[test]
fn req_auto_223_a_column_ends_at_the_end_nearer_what_sews_next() {
    let drawn = column(&ACROSS, &[]);
    // From its start it ends at its end, on its second rail, the one below: it is kept so.
    assert_eq!(chosen_for(&drawn, &point_after(24.0, 1.0)), Turn::default());
    // What comes next lies past its start above it: sewn from its end, it ends on its first rail there.
    assert_eq!(chosen_for(&drawn, &point_after(-4.0, -1.0)), Turn { reversed: true, swapped: false });
    // Past its end above it, on the first rail's side: its rails are swapped.
    assert_eq!(chosen_for(&drawn, &point_after(21.0, -5.0)), Turn { reversed: false, swapped: true });
    // Past its start below it: sewn from its end with its rails swapped.
    assert_eq!(chosen_for(&drawn, &point_after(-1.0, 5.0)), Turn { reversed: true, swapped: true });
    // It starts near the needle whichever way, so where the needle is chooses nothing.
    let needle = Around { needle: Some(p(-6.0, 0.0)), ..point_after(24.0, 1.0) };
    assert_eq!(chosen_for(&drawn, &needle), Turn::default());
}

/// A column of 2 rails drawn 2 mm apart along `ACROSS`, the first above, with `more`.
fn railed(more: &[(&str, &str)]) -> Element {
    let rail = |y: f64| Subpath { start: p(0.0, y), segments: vec![Segment::Line(p(20.0, y))], closed: false };
    let path = Path { subpaths: vec![rail(-1.0), rail(1.0)] };
    let mut params = vec![("satin_column", "true"), ("contour_underlay", "true"), ("end_at_nearest_point", "false")];
    params.extend_from_slice(more);
    element("rails", Shape::Stroke { path, width: Mm::new(0.1).unwrap(), join: Join::UNSET, cap: Cap::Butt }, &params)
}

#[test]
fn req_auto_223_only_a_column_made_from_a_centre_line_sews_its_other_rail_first() {
    // Past its end above it, on its first rail's side: a column made from its centre line swaps its rails.
    assert_eq!(chosen_for(&column(&ACROSS, &[]), &point_after(21.0, -5.0)), Turn { reversed: false, swapped: true });
    // Drawn as rails, whose pairs may lie skewed to its line, it doesn't: its other rail first would lean its
    // stitches the other way. It keeps its way, and sewn from its end ends on its first rail past its start.
    assert_eq!(chosen_for(&railed(&[]), &point_after(21.0, -5.0)), Turn::default());
    assert_eq!(chosen_for(&railed(&[]), &point_after(-4.0, -1.0)), Turn { reversed: true, swapped: false });
    let ways = |element: &Element| Column::of(element, &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap().unwrap().ways.len();
    assert_eq!((ways(&column(&ACROSS, &[])), ways(&railed(&[]))), (4, 2));
    // As the element after a run, it offers the start of its 2 ways.
    let starting = railed(&[("start_at_nearest_point", "false")]);
    let points = offers(&starting, true, &DesignSettings::default(), || None, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(points.len(), 2);
}

#[test]
fn req_auto_223_a_column_entered_near_the_needle_runs_under_itself_no_farther_than_its_settings_sew_it() {
    // What comes next lies past its start, so sewn from its end it would end nearer it.
    let drawn = column(&ACROSS, &[]);
    let from = |x: f64, y: f64| Around { needle: Some(p(x, y)), ..point_after(-4.0, -1.0) };
    // The needle behind its start: it is entered at its start, and from its end it would run under its whole
    // length to its end and back. It is sewn from its start.
    assert!(!chosen_for(&drawn, &from(-6.0, 0.0)).reversed);
    // Entered nearer its end, it is sewn from its end, and nearer its start, it isn't.
    assert!(chosen_for(&drawn, &from(15.0, -3.0)).reversed);
    assert!(!chosen_for(&drawn, &from(5.0, -3.0)).reversed);
    // The way its settings sew it runs as far as it does: entered nearer its end, with what comes next past
    // its end, it is sewn from its start.
    assert!(!chosen_for(&drawn, &Around { needle: Some(p(15.0, -3.0)), ..point_after(24.0, 1.0) }).reversed);
    // Set to sew from its end, it runs to its end: entered nearer its start, it is sewn from its start.
    let back = column(&ACROSS, &[(crate::generators::satin::SEWN_FROM_END, "true")]);
    let after_end = |x: f64| Around { needle: Some(p(x, -3.0)), ..point_after(24.0, 1.0) };
    assert_eq!(chosen_for(&back, &after_end(5.0)), Turn { reversed: true, swapped: false });
    assert!(!chosen_for(&back, &after_end(15.0)).reversed);
}

#[test]
fn req_auto_223_the_share_along_a_rail_is_where_its_nearest_point_lies() {
    let rails = [vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0)], vec![p(0.0, 5.0), p(0.0, 5.0)]];
    let meter = &mut Budget::DEFAULT.meter();
    // Beside the first rail's second side, 3/4 of the way along it; before its start, at its start.
    assert_eq!(entry(&rails[..1], p(12.0, 5.0), meter).unwrap(), (2.0, 0.75));
    assert_eq!(entry(&rails[..1], p(-2.0, 0.0), meter).unwrap(), (2.0, 0.0));
    // As near 2 rails, the first: the second, drawn the other way, would put it 0.8 of the way along.
    let both = [vec![p(0.0, 0.0), p(10.0, 0.0)], vec![p(10.0, 4.0), p(0.0, 4.0)]];
    assert_eq!(entry(&both, p(2.0, 2.0), meter).unwrap(), (2.0, 0.2));
    // A rail of no length is at its start; without a rail, infinitely far.
    assert_eq!(entry(&rails[1..], p(0.0, 7.0), meter).unwrap(), (2.0, 0.0));
    assert_eq!(entry(&[], p(0.0, 7.0), meter).unwrap(), (f64::INFINITY, 0.0));
}

#[test]
fn req_auto_223_with_nothing_to_weigh_a_column_is_sewn_as_drawn() {
    assert_eq!(chosen_for(&column(&ACROSS, &[]), &Around::default()), Turn::default());
    // A start near the needle with no needle starts where it is drawn to: a line before it weighs that start.
    assert_eq!(
        chosen_for(&column(&ACROSS, &[]), &Around { lines: [Some(25.0), None], ..Around::default() }),
        Turn { reversed: true, swapped: false }
    );
}

#[test]
fn req_auto_223_a_column_that_starts_where_it_is_drawn_to_weighs_the_join_from_the_needle() {
    // It ends where it starts, so the needle near its drawn end sews it from there.
    let around = Around { needle: Some(p(23.0, 0.0)), ..Around::default() };
    assert_eq!(chosen_for(&walked(&ACROSS), &around), Turn { reversed: true, swapped: false });
    assert_eq!(chosen_for(&walked(&ACROSS), &Around { needle: Some(p(-3.0, 0.0)), ..Around::default() }), Turn::default());
}

#[test]
fn req_auto_223_a_glyph_s_column_weighs_its_frame_s_lines_where_it_has_no_neighbour() {
    // A glyph's first column, drawn from its right, starts where it is drawn to: the pen point's line on its
    // left sews it from there.
    let back = walked(&[(20.0, 0.0), (0.0, 0.0)]);
    assert_eq!(chosen_for(&back, &Around { lines: [Some(0.0), None], ..Around::default() }), Turn { reversed: true, swapped: false });
    // The needle, where there is one, is weighed instead.
    assert_eq!(chosen_for(&back, &Around { needle: Some(p(21.0, 0.0)), lines: [Some(0.0), None], ..Around::default() }), Turn::default());
    // A glyph's last column ends nearer the advance's line on its right.
    let drawn = column(&ACROSS, &[]);
    assert_eq!(chosen_for(&drawn, &Around { lines: [None, Some(-2.0)], ..Around::default() }), Turn { reversed: true, swapped: false });
    // What comes next, where something does, is weighed instead.
    assert_eq!(chosen_for(&drawn, &Around { lines: [None, Some(-2.0)], ..point_after(22.0, 1.0) }), Turn::default());
    // With the advance's line past its end, it keeps its way.
    assert_eq!(chosen_for(&drawn, &Around { lines: [None, Some(25.0)], ..Around::default() }), Turn::default());
}

#[test]
fn req_auto_223_only_an_open_column_sewn_by_the_satin_column_method_with_no_start_or_end_set_is_chosen() {
    let none = |element: &Element| Column::of(element, &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap().map(|_| ());
    assert!(none(&column(&ACROSS, &[])).is_some());
    assert_eq!(none(&column(&ACROSS, &[("satin_method", "e_stitch")])), None);
    let mut started = column(&ACROSS, &[]);
    started.hints.start = Some(p(0.0, 0.0));
    assert_eq!(none(&started), None);
    let mut ended = column(&ACROSS, &[]);
    ended.hints.end = Some(p(20.0, 0.0));
    assert_eq!(none(&ended), None);
    let ring = element(
        "ring",
        Shape::Stroke {
            path: line(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)], true),
            width: Mm::new(2.0).unwrap(),
            join: Join::UNSET,
            cap: Cap::Butt,
        },
        &[("satin_column", "true")],
    );
    assert_eq!(none(&ring), None);
    let fill =
        element("fill", Shape::Fill { path: line(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)], true), rule: FillRule::NonZero, gradient: None }, &[]);
    assert_eq!(none(&fill), None);
    let running = element("run", Shape::Stroke { path: line(&ACROSS, false), width: Mm::new(2.0).unwrap(), join: Join::UNSET, cap: Cap::Butt }, &[]);
    assert_eq!(none(&running), None);
}

#[test]
fn req_auto_223_the_next_element_offers_where_it_may_start_in_every_way() {
    let settings = DesignSettings::default();
    let starts = |element: &Element, may: bool| {
        offers(element, may, &settings, || approach(element, &settings, &Budget::DEFAULT), &mut Budget::DEFAULT.meter()).unwrap()
    };
    // A column that starts where it is drawn to, chosen too: the start of each of its 4 ways.
    let walked_column = walked(&ACROSS);
    let points: Vec<Approach> = starts(&walked_column, true);
    assert_eq!(points.len(), 4);
    let near = |q: Point| points.iter().any(|offer| matches!(offer, Approach::Point(at) if at.distance(q) < 0.5));
    assert!(near(p(0.0, 0.0)) && near(p(20.0, 0.0)), "{points:?}");
    // Not chosen, or one that starts near the needle: what it offers as it is.
    assert_eq!(starts(&walked_column, false), approach(&walked_column, &settings, &Budget::DEFAULT).into_iter().collect::<Vec<_>>());
    let near = column(&ACROSS, &[]);
    assert!(matches!(starts(&near, true).as_slice(), [Approach::Shape(_)]));
}

#[test]
fn req_auto_223_a_join_is_measured_to_the_nearest_place_offered() {
    let meter = &mut Budget::DEFAULT.meter();
    let square = Polygon { outline: vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0), p(0.0, 0.0)], holes: Vec::new() };
    let offers = [Approach::Area(vec![square]), Approach::Shape(vec![vec![p(20.0, 0.0), p(20.0, 10.0)]]), Approach::Point(p(30.0, 30.0))];
    // Inside the area, 0; beside it, to its ring; nearer the line, to the line; nearer the point, to it.
    assert_eq!(nearest(p(5.0, 5.0), &offers, meter), Ok(Some(0.0)));
    assert_eq!(nearest(p(12.0, 5.0), &offers, meter), Ok(Some(2.0)));
    assert_eq!(nearest(p(19.0, 5.0), &offers, meter), Ok(Some(1.0)));
    assert_eq!(nearest(p(30.0, 29.0), &offers, meter), Ok(Some(1.0)));
    assert_eq!(nearest(p(30.0, 29.0), &[], meter), Ok(None));
}

#[test]
fn req_auto_223_fewer_jump_threads_come_first_then_less_length() {
    assert!(less((0, 9.0), (1, 1.0)));
    assert!(!less((1, 1.0), (0, 9.0)));
    assert!(less((1, 3.0), (1, 5.0)));
    assert!(!less((1, 5.0), (1, 3.0)));
    // As cheap is not less: the way found first stays.
    assert!(!less((1, 3.0), (1, 3.0)));
    // A way's cost is coming to it and the rest after it, jump threads and length alike: the second way here
    // leaves 1 jump thread in all where the first leaves 2, though the first is shorter.
    assert_eq!(plus((1, 2.0), (2, 3.5)), (3, 5.5));
    let ways = [(Some((1, 0.5)), (1, 0.5)), (Some((0, 9.0)), (1, 0.5)), (None, (0, 0.0))];
    assert_eq!(cheapest(ways.into_iter()), Some((1, (1, 9.5))));
    assert_eq!(cheapest([(None, (0, 0.0))].into_iter()), None);
}

#[test]
fn req_auto_223_a_join_as_long_as_the_jump_length_leaves_no_jump_thread() {
    // A column that starts where it is drawn to, weighed from a needle the jump length from its start, and a
    // hundredth more.
    let column = Column::of(&walked(&ACROSS), &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let way = &column.ways[0];
    let at = |d: f64| Some(p(way.start.x() - d, way.start.y()));
    let meter = &mut Budget::DEFAULT.meter();
    let first = |from: Option<Point>, line: Option<f64>, meter: &mut Meter| column.entered(from, line, meter).unwrap()[0];
    assert_eq!(first(at(column.jump), None, meter).map(|cost| cost.0), Some(0));
    assert_eq!(first(at(column.jump + 0.01), None, meter).map(|cost| cost.0), Some(1));
    // With no needle, the distance across to the pen point's line, either side of it.
    assert_eq!(first(None, Some(way.start.x() - 2.0), meter), Some((0, 2.0)));
    assert_eq!(first(None, Some(way.start.x() + 2.0), meter), Some((0, 2.0)));
    assert_eq!(first(None, None, meter), Some((0, 0.0)));
}

#[test]
fn req_auto_223_a_column_whose_rails_close_within_a_hundredth_of_a_pixel_is_a_ring() {
    // 2 rails drawn as open squares round each other, each ending `gap` from its start.
    let rails = |gap: f64| {
        let outer = [(0.0, 0.0), (0.0, 10.0), (10.0, 10.0), (10.0, 0.0), (gap, 0.0)];
        let inner = [(2.0, 2.0), (2.0, 8.0), (8.0, 8.0), (8.0, 2.0), (2.0 + gap, 2.0)];
        let subpath = |points: &[(f64, f64)]| Subpath {
            start: p(points[0].0, points[0].1),
            segments: points[1..].iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(),
            closed: false,
        };
        let path = Path { subpaths: vec![subpath(&outer), subpath(&inner)] };
        element("rails", Shape::Stroke { path, width: Mm::new(0.1).unwrap(), join: Join::UNSET, cap: Cap::Butt }, &[("satin_column", "true")])
    };
    let of = |gap: f64| Column::of(&rails(gap), &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap().is_some();
    // The rails are read on the precision grid, so the bound is checked a hundredth of it either side.
    assert!(of(RING * 1.01) && of(1.0));
    // A hundredth of a CSS pixel is 0.0026 mm: rails ending a fiftieth of a millimetre apart are no ring.
    assert!(of(0.02));
    assert!(!of(RING * 0.99));
}

#[test]
fn req_auto_223_a_run_holds_the_steps_of_its_columns() {
    let column = || Column::of(&column(&ACROSS, &[]), &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let run = Run::new(3, vec![column(), column()], Vec::new(), [None, None], &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!((2..6).map(|at| run.holds(at)).collect::<Vec<_>>(), [false, true, true, false]);
    // A step before it, or past it, sews as its settings say.
    let meter = &mut Budget::DEFAULT.meter();
    assert_eq!(run.way(2, None, meter).unwrap(), Vec::<(&str, String)>::new());
    assert_eq!(run.way(5, None, meter).unwrap(), Vec::<(&str, String)>::new());
    // Its second column, with what comes next past its start, sews from its end.
    let next = vec![Approach::Point(p(-4.0, -1.0))];
    let ending = Run::new(3, vec![column(), column()], next, [None, None], &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(ending.chosen(4, Some(p(26.0, 0.0)), meter).unwrap().map(|(_, way)| Turn::ALL[way].reversed), Some(true));
    // Out of work, it says so.
    let mut none = Budget { max_work: 0, ..Budget::DEFAULT }.meter();
    assert!(run.way(3, Some(p(-5.0, 0.0)), &mut none).is_err());
}

#[test]
fn req_auto_223_a_join_to_what_comes_next_as_long_as_the_jump_length_leaves_no_jump_thread() {
    // A column that walks once, as long as its jump length. Sewn from its start, it ends the jump length from
    // what comes next and starts near the needle. Sewn from its end with its rails swapped, it starts just
    // past the jump length from the needle and ends at what comes next: shorter in all, with a jump thread.
    let jump = Column::of(&walked(&ACROSS), &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap().unwrap().jump;
    let element = walked(&[(0.0, 0.0), (jump, 0.0)]);
    let column = Column::of(&element, &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let (start, end) = (column.ways[0].start, column.ways[0].end);
    let next = p(end.x() + jump, end.y());
    assert!(column.ways[3].end.distance(next) < 1e-3, "{:?}", column.ways[3].end);
    // The needle half the jump length from the first way's start and 1.02 times it from the last's.
    let (a, b, d) = (0.5 * jump, 1.02 * jump, column.ways[3].start.distance(start));
    let x = (a * a - b * b + d * d) / (2.0 * d);
    let needle = p(start.x() + x, start.y() + (a * a - x * x).sqrt());
    let around = Around { needle: Some(needle), next: vec![Approach::Point(next)], ..Around::default() };
    assert_eq!(Turn::ALL[way_of(column, &around)], Turn::default());
}
