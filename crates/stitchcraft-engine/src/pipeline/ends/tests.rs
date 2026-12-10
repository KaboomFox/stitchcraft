//! The order chooses an open column's ends (`REQ-AUTO-221`).

use stitchcraft_core::{Budget, ElementId, Mm, Point};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, StitchKind, Thread};

use super::*;
use crate::design::{Cap, Design, FillRule, Hints, Join, Path, Segment, Subpath};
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
    column(points, &[("contour_underlay", "false"), ("center_walk_underlay", "true"), ("center_walk_underlay_repeats", "1"), ("start_at_nearest_point", "false")])
}

const ACROSS: [(f64, f64); 2] = [(0.0, 0.0), (20.0, 0.0)];

/// The turn `changes` say, read back from the settings they set.
fn turn_of(changes: Option<Vec<(&'static str, String)>>) -> Turn {
    let changes = changes.unwrap_or_default();
    let get = |key: &str| changes.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_str());
    Turn { reversed: get("reverse_rails") == Some("both"), swapped: get("swap_satin_rails") == Some("true") }
}

fn chosen_for(element: &Element, around: &Around) -> Turn {
    turn_of(chosen(element, &DesignSettings::default(), &Budget::DEFAULT, around))
}

fn point_after(x: f64, y: f64) -> Around {
    Around { next: vec![Approach::Point(p(x, y))], ..Around::default() }
}

#[test]
fn req_auto_221_a_column_ends_at_the_end_nearer_what_sews_next() {
    let drawn = column(&ACROSS, &[]);
    // As drawn it ends at its drawn end, on its second rail, the one below: it is kept there.
    assert_eq!(chosen_for(&drawn, &point_after(24.0, 1.0)), Turn::default());
    // What comes next lies past its start: it is sewn from its drawn end.
    assert_eq!(chosen_for(&drawn, &point_after(-4.0, 1.0)), Turn { reversed: true, swapped: false });
    // Past its end above it, on the first rail's side: its rails are swapped.
    assert_eq!(chosen_for(&drawn, &point_after(21.0, -5.0)), Turn { reversed: false, swapped: true });
    assert_eq!(chosen_for(&drawn, &point_after(-1.0, -5.0)), Turn { reversed: true, swapped: true });
    // It starts near the needle whichever way, so where the needle is chooses nothing.
    let needle = Around { needle: Some(p(-6.0, 0.0)), ..point_after(24.0, 1.0) };
    assert_eq!(chosen_for(&drawn, &needle), Turn::default());
}

#[test]
fn req_auto_221_with_nothing_to_weigh_a_column_is_sewn_as_drawn() {
    assert_eq!(chosen(&column(&ACROSS, &[]), &DesignSettings::default(), &Budget::DEFAULT, &Around::default()), None);
    // Every way as near: the drawn way is kept.
    assert_eq!(chosen_for(&column(&ACROSS, &[]), &point_after(10.0, 0.0)), Turn::default());
    // A start near the needle with no needle starts where it is drawn to, and the needle's absence weighs nothing.
    assert_eq!(chosen_for(&column(&ACROSS, &[]), &Around { lines: [Some(25.0), None], ..Around::default() }), Turn::default());
}

#[test]
fn req_auto_221_a_column_that_starts_where_it_is_drawn_to_weighs_the_join_from_the_needle() {
    // It ends where it starts, so the needle near its drawn end sews it from there.
    let around = Around { needle: Some(p(23.0, 0.0)), ..Around::default() };
    assert_eq!(chosen_for(&walked(&ACROSS), &around), Turn { reversed: true, swapped: false });
    assert_eq!(chosen_for(&walked(&ACROSS), &Around { needle: Some(p(-3.0, 0.0)), ..Around::default() }), Turn::default());
}

#[test]
fn req_auto_221_fewer_jump_threads_come_before_less_length() {
    // Drawn, it starts 3.5 mm from the needle, a jump thread, and ends at the next element. Reversed, it
    // starts 2.9 mm from the needle and ends 2.9 mm from the next element: longer, without a jump thread.
    let column = walked(&[(0.0, 0.0), (5.0, 0.0)]);
    let around = Around { needle: Some(p(-3.5, 0.0)), next: vec![Approach::Point(p(0.0, 0.0)), Approach::Point(p(7.9, 0.0))], ..Around::default() };
    assert_eq!(chosen_for(&column, &around), Turn { reversed: true, swapped: false });
    // A join exactly the jump length long leaves no jump thread: then the shorter way is kept.
    let around = Around { needle: Some(p(-3.0, 0.0)), ..around };
    assert_eq!(chosen_for(&column, &around), Turn::default());
}

#[test]
fn req_auto_221_a_glyph_s_column_weighs_its_frame_s_lines_where_it_has_no_neighbour() {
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
}

#[test]
fn req_auto_221_only_an_open_column_sewn_by_the_satin_column_method_with_no_start_or_end_set_is_chosen() {
    let after = point_after(-4.0, 1.0);
    let none = |element: &Element| chosen(element, &DesignSettings::default(), &Budget::DEFAULT, &after);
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
        Shape::Stroke { path: line(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)], true), width: Mm::new(2.0).unwrap(), join: Join::UNSET, cap: Cap::Butt },
        &[("satin_column", "true")],
    );
    assert_eq!(none(&ring), None);
    let fill = element("fill", Shape::Fill { path: line(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)], true), rule: FillRule::NonZero, gradient: None }, &[]);
    assert_eq!(none(&fill), None);
    let running = element("run", Shape::Stroke { path: line(&ACROSS, false), width: Mm::new(2.0).unwrap(), join: Join::UNSET, cap: Cap::Butt }, &[]);
    assert_eq!(none(&running), None);
}

#[test]
fn req_auto_221_the_next_element_offers_where_it_may_start_in_every_way() {
    let settings = DesignSettings::default();
    let starts = |element: &Element, may: bool| offers(element, may, &settings, &Budget::DEFAULT);
    // A column that starts where it is drawn to, chosen too: the start of each of its 4 ways.
    let walked_column = walked(&ACROSS);
    let points: Vec<Approach> = starts(&walked_column, true);
    assert_eq!(points.len(), 4);
    assert!(points.contains(&Approach::Point(p(0.0, 0.0))) && points.contains(&Approach::Point(p(20.0, 0.0))));
    // Not chosen, or one that starts near the needle: what it offers as it is.
    assert_eq!(starts(&walked_column, false), approach(&walked_column, &settings, &Budget::DEFAULT).into_iter().collect::<Vec<_>>());
    let near = column(&ACROSS, &[]);
    assert!(matches!(starts(&near, true).as_slice(), [Approach::Shape(_)]));
}

#[test]
fn req_auto_221_a_join_is_measured_to_the_nearest_place_offered() {
    let meter = &mut Budget::DEFAULT.meter();
    let square = Polygon { outline: vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0), p(0.0, 0.0)], holes: Vec::new() };
    let offers = [Approach::Area(vec![square]), Approach::Shape(vec![vec![p(20.0, 0.0), p(20.0, 10.0)]]), Approach::Point(p(30.0, 30.0))];
    // Inside the area, 0; beside it, to its ring; nearer the line, to the line; nearer the point, to it.
    assert_eq!(nearest(p(5.0, 5.0), &offers, meter), Some(Some(0.0)));
    assert_eq!(nearest(p(12.0, 5.0), &offers, meter), Some(Some(2.0)));
    assert_eq!(nearest(p(19.0, 5.0), &offers, meter), Some(Some(1.0)));
    assert_eq!(nearest(p(30.0, 29.0), &offers, meter), Some(Some(1.0)));
    assert_eq!(nearest(p(30.0, 29.0), &[], meter), Some(None));
}

/// The needle points and jumps of the plan of `design`.
fn sewn(design: &Design) -> Vec<(StitchKind, Point)> {
    let plan = crate::plan(design, REFERENCE, &Budget::DEFAULT).plan.unwrap();
    plan.stitches().map(|stitch| (stitch.kind, stitch.at)).collect()
}

/// An automatic line, 1.5 mm wide, along `points`: digitizing sews it as a satin column.
fn stroke(id: &str, points: &[(f64, f64)]) -> Element {
    element(id, Shape::Stroke { path: line(points, false), width: Mm::new(1.5).unwrap(), join: Join::UNSET, cap: Cap::Butt }, &[])
}

#[test]
fn req_auto_221_a_column_drawn_either_way_between_the_same_neighbours_sews_the_same() {
    // 3 strokes in a row, the middle one drawn either way: the plan is the same, underlay and ties included.
    let design = |middle: &[(f64, f64)]| {
        let elements = vec![stroke("a", &[(0.0, 0.0), (0.0, 12.0)]), stroke("b", middle), stroke("c", &[(12.0, 12.0), (12.0, 0.0)])];
        Design::new(elements, DesignSettings::default()).unwrap()
    };
    let forwards = sewn(&design(&[(4.0, 0.0), (8.0, 12.0)]));
    let backwards = sewn(&design(&[(8.0, 12.0), (4.0, 0.0)]));
    assert_eq!(forwards.len(), backwards.len());
    assert!(forwards.iter().zip(&backwards).all(|(a, b)| a.0 == b.0 && a.1.distance(b.1) < 1e-6), "{forwards:?}\n{backwards:?}");
}
