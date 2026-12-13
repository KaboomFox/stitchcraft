//! A column sewn from its end lays the needle points it lays from its start (`REQ-SAT-034`), and a column
//! turned by its settings sews as the order means it to (`REQ-AUTO-223`).

use stitchcraft_core::{Budget, ElementId, Mm, Point};
use stitchcraft_params::{Kind, ParamSet};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{Cap, DesignSettings, Element, Hints, Join, Path, Segment, Shape, Subpath};
use crate::generate::generate;
use crate::generators::Neighbours;
use crate::generators::pull::PullParams;
use crate::generators::satin::rails;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// A satin column along the centre line through `points`, 3 mm wide, with `params`.
fn column(points: &[(f64, f64)], params: &[(&str, &str)]) -> Element {
    let start = p(points[0].0, points[0].1);
    let segments = points[1..].iter().map(|&(x, y)| Segment::Line(p(x, y))).collect();
    let path = Path { subpaths: vec![Subpath { start, segments, closed: false }] };
    let mut set: ParamSet = [("satin_column", "true")].into_iter().collect();
    for (key, value) in params {
        set.set(*key, *value);
    }
    Element {
        id: ElementId::new("column").unwrap(),
        name: None,
        shape: Shape::Stroke { path, width: Mm::new(3.0).unwrap(), join: Join::UNSET, cap: Cap::Butt },
        thread: Thread::new(Rgb::new(200, 30, 30)),
        params: set,
        automatic: true,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// The needle points `element` sews with `neighbours`.
fn sewn_with(element: &Element, neighbours: &Neighbours) -> Vec<Point> {
    let generation = generate(element, &DesignSettings::default(), REFERENCE, neighbours, &Budget::DEFAULT);
    generation.generated.unwrap().groups.concat()
}

/// The needle points `element` sews with no neighbour.
fn sewn(element: &Element) -> Vec<Point> {
    sewn_with(element, &Neighbours::default())
}

/// `element` with `more` settings.
fn with(element: &Element, more: &[(&str, &str)]) -> Element {
    let mut changed = element.clone();
    for (key, value) in more {
        changed.params.set(*key, *value);
    }
    changed
}

/// `element` with the settings that sew it as `turn` says.
fn turned_to(element: &Element, turn: Turn) -> Element {
    let Shape::Stroke { path, width, join, .. } = &element.shape else { panic!() };
    let satin = rails(path, *width, *join, &mut Vec::new(), &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let params = SatinParams::from_set_as(&element.params, StitchType::SatinColumn).unwrap().params;
    let mut turned_element = element.clone();
    for (key, value) in turned(&element.params, &satin, &params, turn, &mut Budget::DEFAULT.meter()).unwrap() {
        turned_element.params.set(key, value);
    }
    turned_element
}

/// The points of `a` that lie farther than `within` from every point of `b`.
fn apart(a: &[Point], b: &[Point], within: f64) -> usize {
    a.iter().filter(|p| b.iter().all(|q| p.distance(*q) > within)).count()
}

/// Every underlay, compensation on each side and at each end, the walks' lines off the middle.
const SETTINGS: [(&str, &str); 8] = [
    ("center_walk_underlay", "true"),
    ("contour_underlay", "true"),
    ("zigzag_underlay", "true"),
    ("pull_compensation_mm", "0.2 0.4"),
    ("contour_underlay_inset_mm", "0.3 0.5"),
    ("push_compensation_mm", "0.1 0.3"),
    ("running_stitch_position", "30"),
    ("center_walk_underlay_position", "40"),
];

const BENT: [(f64, f64); 3] = [(0.0, 0.0), (12.0, 2.0), (20.0, 9.0)];

#[test]
fn req_sat_034_a_column_sewn_from_its_end_lays_the_needle_points_it_lays_from_its_start() {
    // A bent column 20.3 mm long, whose zigzag underlay at its spacing doesn't reach its end in whole steps.
    for repeats in ["2", "1"] {
        let drawn = column(&BENT, &[&SETTINGS[..], &[("center_walk_underlay_repeats", repeats)]].concat());
        let (there, back) = (sewn(&drawn), sewn(&with(&drawn, &[(SEWN_FROM_END, "true")])));
        // The same needle points, within the precision grid: only the stitches joining 2 parts lie elsewhere,
        // and those are no more than a part's ends.
        assert!(
            apart(&back, &there, 1e-6) <= 6 && apart(&there, &back, 1e-6) <= 6,
            "{repeats}: {} {}",
            apart(&back, &there, 1e-6),
            apart(&there, &back, 1e-6)
        );
        assert!(back.len().abs_diff(there.len()) <= 6, "{repeats}: {} {}", back.len(), there.len());
        // From its end: it starts where the column sewn from its start ends its walk or its top stitches, and
        // ends where it starts them.
        let (first, last) = (back[0], back[back.len() - 1]);
        assert!(first.distance(p(20.0, 9.0)) < 2.0 && there[0].distance(p(0.0, 0.0)) < 2.0, "{repeats}: {first:?}");
        let ends_at = if repeats == "1" { p(20.0, 9.0) } else { p(0.0, 0.0) };
        assert!(last.distance(ends_at) < 2.0, "{repeats}: {last:?}");
    }
    // Drawn the other way, the column places its pairs from its other end, and its zigzag underlay lays its
    // needle points elsewhere: what M13.83 measured on a ray of the sun.
    let drawn = column(&BENT, &SETTINGS);
    let other_way = with(&drawn, &[("reverse_rails", "both")]);
    assert!(apart(&sewn(&other_way), &sewn(&drawn), 0.05) > 10);
    // Another method sews as its settings say.
    let e_stitch = with(&drawn, &[("satin_method", "e_stitch")]);
    assert_eq!(sewn(&with(&e_stitch, &[(SEWN_FROM_END, "true")])), sewn(&e_stitch));
}

#[test]
fn req_sat_034_a_column_sewn_from_its_end_starts_near_the_needle_and_ends_near_what_comes_next() {
    let drawn = column(&BENT, &[("contour_underlay", "true"), ("zigzag_underlay", "true")]);
    let back = with(&drawn, &[(SEWN_FROM_END, "true")]);
    // Near the needle beside its end, it starts there and sews its first part from the end.
    let needle = Neighbours { needle: Some(p(22.0, 10.0)), next: None };
    let points = sewn_with(&back, &needle);
    assert!(points[0].distance(p(20.0, 9.0)) < 2.0, "{:?}", points[0]);
    // With an end near its middle, it is sewn in 2 passes and ends there; the way between them runs to the
    // line's start, the end it is sewn to.
    for repeats in [None, Some("1")] {
        let walked = repeats
            .map_or_else(|| back.clone(), |repeats| with(&back, &[("center_walk_underlay", "true"), ("center_walk_underlay_repeats", repeats)]));
        let next = Neighbours { needle: None, next: Some(crate::generators::Approach::Point(p(12.0, 6.0))) };
        let points = sewn_with(&walked, &next);
        // It ends on its outline, at the point nearest what comes next.
        let last = points[points.len() - 1];
        assert!(last.distance(p(12.0, 6.0)) < 2.0, "{repeats:?}: {last:?}");
        let near_start = points.iter().filter(|q| q.distance(p(0.0, 0.0)) < 1.5).count();
        assert!(near_start > 0, "{repeats:?}");
        // The same needle points as sewn from its start, but where the passes are joined.
        let there = sewn_with(&with(&walked, &[(SEWN_FROM_END, "false")]), &next);
        assert!(apart(&points, &there, 1e-6) <= 12, "{repeats:?}: {}", apart(&points, &there, 1e-6));
        // Between its passes the needle follows the line to its start, the end it is sewn to, as far as it
        // follows it to its end sewn from its start. After a walk once it goes to where the second pass starts.
        let thread = |run: &[Point]| run.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>();
        assert!(repeats.is_some() || (thread(&points) - thread(&there)).abs() < 5.0, "{} {}", thread(&points), thread(&there));
    }
}

/// The needle points of the column `element`'s top stitches and underlays, in sewing order, planned between 2
/// lines of running stitch in its thread, above and below its middle, and fitted to the reference machine, all without ties: the needle
/// runs on into the column and out of it, as it does in a run of a picture's shapes.
fn planned_between(element: &Element) -> Vec<Point> {
    let line = |id: &str, from: f64, to: f64| Element {
        id: ElementId::new(id).unwrap(),
        shape: Shape::Stroke {
            path: Path { subpaths: vec![Subpath { start: p(6.0, from), segments: vec![Segment::Line(p(6.0, to))], closed: false }] },
            width: Mm::new(0.1).unwrap(),
            join: Join::UNSET,
            cap: Cap::Butt,
        },
        params: [("ties", "3"), ("min_jump_stitch_length_mm", "20")].into_iter().collect(),
        ..element.clone()
    };
    let design =
        crate::design::Design::new(vec![line("before", 8.0, 3.0), element.clone(), line("after", -3.0, -8.0)], DesignSettings::default()).unwrap();
    let plan = crate::pipeline::plan(&design, REFERENCE, &Budget::DEFAULT).plan.unwrap();
    let stitches = plan.blocks.iter().flat_map(|block| &block.stitches);
    let own = |stitch: &&stitchcraft_plan::Stitch| stitch.origin.element.and_then(|e| plan.element(e)) == Some(&element.id);
    let sewn = |stitch: &&stitchcraft_plan::Stitch| matches!(stitch.origin.role, stitchcraft_plan::Role::Top | stitchcraft_plan::Role::Underlay);
    stitches.filter(own).filter(sewn).map(|stitch| stitch.at).collect()
}

#[test]
fn req_sat_034_a_column_whose_rails_end_closer_than_the_shortest_stitch_keeps_its_end_points_sewn_from_its_end() {
    // Rails 3 mm apart at the start that end 0.2 mm apart, a pointed end, as a traced letter's flat-cut
    // stroke: the top stitch across that end is shorter than the shortest stitch, 0.3 mm, and finalize leaves
    // out its second point. Sewn from its start that is one rail's end; turned round, it would be the other's.
    let rail = |y0: f64, y1: f64| Subpath { start: p(0.0, y0), segments: vec![Segment::Line(p(12.0, y1))], closed: false };
    let path = Path { subpaths: vec![rail(-1.5, -0.1), rail(1.5, 0.1)] };
    let shape = Shape::Stroke { path, width: Mm::new(3.0).unwrap(), join: Join::UNSET, cap: Cap::Butt };
    // Drawn by a person, so that the order keeps the way its settings say.
    let settings = [("ties", "3"), ("min_jump_stitch_length_mm", "20"), ("start_at_nearest_point", "false"), ("end_at_nearest_point", "false")];
    let drawn = Element { shape, automatic: false, ..column(&BENT, &settings) };
    let shortest = REFERENCE.min_stitch.get();
    // An even and an odd count of top stitches, each ending with the short stitch, and with a walk under them.
    for more in [[("zigzag_spacing_mm", "0.4"), ("center_walk_underlay", "false")], [("zigzag_spacing_mm", "0.45"), ("center_walk_underlay", "true")]]
    {
        let there = planned_between(&with(&drawn, &more));
        let back = planned_between(&with(&with(&drawn, &more), &[(SEWN_FROM_END, "true")]));
        // Sewn from its end, no stitch of it is shorter than the shortest stitch either.
        assert!(back.windows(2).all(|w| w[0].distance(w[1]) >= shortest - 1e-9), "{more:?}");
        // It lays the needle points finalize keeps of it sewn from its start, the one at the pointed end
        // included, and no other.
        assert_eq!((apart(&back, &there, 1e-6), apart(&there, &back, 1e-6)), (0, 0), "{more:?}");
    }
}

#[test]
fn req_auto_223_a_column_turned_by_its_settings_lays_the_same_needle_points() {
    let drawn = column(&[(0.0, 0.0), (20.0, 0.0)], &SETTINGS);
    let points = sewn(&drawn);
    for turn in Turn::ALL {
        let turned_points = sewn(&turned_to(&drawn, turn));
        assert!(apart(&turned_points, &points, 0.01) <= 6, "{turn:?}: {}", apart(&turned_points, &points, 0.01));
    }
    // Turned twice, it is as its settings sewed it; and not turned, nothing changes.
    let twice = turned_to(&turned_to(&drawn, Turn { reversed: true, swapped: true }), Turn { reversed: true, swapped: true });
    assert_eq!(sewn(&twice), points);
    assert_eq!(turned_to(&drawn, Turn::default()), drawn);
}

#[test]
fn req_auto_223_a_turn_changes_only_the_settings_given_on_the_column() {
    let drawn = column(&BENT, &[("pull_compensation_mm", "0.2"), ("point_taper_mm", "1 2"), ("random_width_increase_percent", "5 9")]);
    let swapped = turned_to(&drawn, Turn { reversed: false, swapped: true });
    // 1 value is both sides': it stays. A setting not given stays unset, and the ends' settings stay.
    assert_eq!(swapped.params.get("pull_compensation_mm"), Some("0.2"));
    assert_eq!(swapped.params.get("random_width_increase_percent"), Some("9 5"));
    assert_eq!(swapped.params.get("point_taper_mm"), Some("1 2"));
    assert_eq!(swapped.params.get("running_stitch_position"), None);
    assert_eq!(swapped.params.get("swap_satin_rails"), Some("true"));
    assert_eq!(swapped.params.get(SEWN_FROM_END), None);
    // The rails turn as they were turned, here neither.
    assert_eq!(swapped.params.get("reverse_rails"), Some("none"));
    let reversed = turned_to(&drawn, Turn { reversed: true, swapped: false });
    assert_eq!((reversed.params.get(SEWN_FROM_END), reversed.params.get("point_taper_mm")), (Some("true"), Some("1 2")));
    assert_eq!((reversed.params.get("swap_satin_rails"), reversed.params.get("reverse_rails")), (None, None));
    assert_eq!(turned_to(&reversed, Turn { reversed: true, swapped: false }).params.get(SEWN_FROM_END), Some("false"));
    // A rail the settings turn goes with its place.
    let first = column(&BENT, &[("reverse_rails", "first")]);
    assert_eq!(turned_to(&first, Turn { reversed: false, swapped: true }).params.get("reverse_rails"), Some("second"));
    let second = column(&BENT, &[("reverse_rails", "second")]);
    assert_eq!(turned_to(&second, Turn { reversed: true, swapped: true }).params.get("reverse_rails"), Some("first"));
    let both = column(&BENT, &[("reverse_rails", "both")]);
    assert_eq!(turned_to(&both, Turn { reversed: false, swapped: true }).params.get("reverse_rails"), Some("both"));
    // A value of 3 parts is no pair, and stays.
    assert_eq!(swapped_value("1 2 3"), None);
    assert_eq!(swapped_value("1"), None);
}

fn swapped_value(value: &str) -> Option<String> {
    swapped(value)
}

#[test]
fn req_auto_223_every_setting_given_for_each_side_turns_with_the_rails() {
    // The settings of a pair are a side's or an end's: the sides' turn with the rails, and the ends' stay.
    const ENDS: [&str; 2] = ["push_compensation_mm", "point_taper_mm"];
    let pairs: Vec<&str> = SatinParams::SPECS
        .iter()
        .chain(PullParams::SPECS)
        .filter(|spec| matches!(spec.kind, Kind::LengthPair { .. } | Kind::PercentPair { .. }))
        .map(|spec| spec.key)
        .collect();
    let mut listed: Vec<&str> = SIDES.iter().chain(&ENDS).copied().collect();
    let mut found = pairs.clone();
    listed.sort_unstable();
    found.sort_unstable();
    assert_eq!(listed, found);
    // And the lines placed across it are the satin's settings of a share.
    assert!(ACROSS.iter().all(|key| SatinParams::SPECS.iter().any(|spec| spec.key == *key && matches!(spec.kind, Kind::Percent { .. }))));
}

/// Where `element`, a column, starts and ends sewn as `turn` says, as [`ends`] reads it.
fn read_ends(element: &Element, turn: Turn) -> Option<[Point; 2]> {
    let Shape::Stroke { path, width, join, .. } = &element.shape else { panic!() };
    let satin = rails(path, *width, *join, &mut Vec::new(), &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let stitch_type = crate::generate::stitch_type_of(element, &DesignSettings::default()).unwrap();
    let params = SatinParams::from_set_as(&element.params, stitch_type).unwrap().params;
    let (_, ends) = ends(&satin, &params, &mut Budget::DEFAULT.meter()).unwrap()?;
    Some(ends[Turn::ALL.iter().position(|t| *t == turn).unwrap()])
}

#[test]
fn req_auto_223_a_column_s_ends_are_read_from_its_rails_where_it_sews_them() {
    // Each way, with a walk there and back, a walk once, which sews the top stitches back, a contour alone, a
    // zigzag underlay alone, an even zigzag and nothing under it, from its start and from its end: the first
    // and last needle points of the column turned by its settings lie within the compensation and the
    // underlays' insets of where they are read, and a zigzag underlay's first point from the end within half
    // the column's width.
    let ways: [(&[(&str, &str)], f64); 7] = [
        (&[("center_walk_underlay", "true")], 0.6),
        (&[("center_walk_underlay", "true"), ("center_walk_underlay_repeats", "1"), ("center_walk_underlay_position", "30")], 0.6),
        (&[("contour_underlay", "true")], 0.7),
        (&[("zigzag_underlay", "true")], 1.6),
        (&[("even_zigzag", "true")], 0.6),
        (&[(SEWN_FROM_END, "true"), ("center_walk_underlay", "true"), ("center_walk_underlay_repeats", "1")], 0.6),
        (&[], 0.6),
    ];
    for (settings, within) in ways {
        for turn in Turn::ALL {
            let mut set = settings.to_vec();
            set.push(("pull_compensation_mm", "0.2"));
            let drawn = column(&BENT, &set);
            let points = sewn(&turned_to(&drawn, turn));
            let [start, end] = read_ends(&drawn, turn).unwrap();
            let (first, last) = (points[0], points[points.len() - 1]);
            assert!(first.distance(start) < within && last.distance(end) < 0.6, "{settings:?} {turn:?}: {first:?} {start:?}, {last:?} {end:?}");
        }
    }
    // Another method's ends aren't read, nor those of rails without points.
    assert_eq!(read_ends(&column(&BENT, &[("satin_method", "e_stitch")]), Turn::default()), None);
}

#[test]
fn req_sat_034_a_column_sewn_from_its_end_offers_its_end_to_the_element_before_it() {
    // Started where it is drawn to, it offers its first rail's start, or its end sewn from its end; another
    // method sews from its start whatever the setting says.
    let offer = |more: &[(&str, &str)]| {
        let mut set = vec![("start_at_nearest_point", "false")];
        set.extend_from_slice(more);
        match crate::generate::approach(&column(&BENT, &set), &DesignSettings::default(), &Budget::DEFAULT) {
            Some(crate::generators::Approach::Point(at)) => at,
            other => panic!("{other:?}"),
        }
    };
    assert!(offer(&[]).distance(p(0.0, 0.0)) < 2.0);
    assert!(offer(&[(SEWN_FROM_END, "true")]).distance(p(20.0, 9.0)) < 2.0);
    assert!(offer(&[(SEWN_FROM_END, "true"), ("satin_method", "e_stitch")]).distance(p(0.0, 0.0)) < 2.0);
}
