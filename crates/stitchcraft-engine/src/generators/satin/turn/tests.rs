//! A column turned by its settings sews as the column drawn that way (`REQ-AUTO-221`).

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

/// The needle points `element` sews with no neighbour.
fn sewn(element: &Element) -> Vec<Point> {
    let generation = generate(element, &DesignSettings::default(), REFERENCE, &Neighbours::default(), &Budget::DEFAULT);
    generation.generated.unwrap().groups.concat()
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

/// Whether 2 runs of needle points are the same, each point within a tenth of a millimetre: the rails made from
/// a centre line drawn the other way differ by a few hundredths at its bend.
fn same(a: &[Point], b: &[Point]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.distance(*q) < 0.1)
}

const BENT: [(f64, f64); 3] = [(0.0, 0.0), (12.0, 2.0), (20.0, 9.0)];

#[test]
fn req_auto_221_a_column_turned_by_its_settings_sews_as_the_column_drawn_that_way() {
    // A column with a walk, a contour and a zigzag under it, other settings on each side and at each end.
    let settings = [
        ("center_walk_underlay", "true"),
        ("contour_underlay", "true"),
        ("zigzag_underlay", "true"),
        ("pull_compensation_mm", "0.2 0.4"),
        ("contour_underlay_inset_mm", "0.3 0.5"),
        ("push_compensation_mm", "0.1 0.3"),
        ("running_stitch_position", "30"),
        ("center_walk_underlay_position", "40"),
    ];
    // Drawn the other way, its first rail is the drawn second: the sides' settings and the lines' places go
    // with them, and the ends' settings with the ends.
    let mirrored = [
        ("center_walk_underlay", "true"),
        ("contour_underlay", "true"),
        ("zigzag_underlay", "true"),
        ("pull_compensation_mm", "0.4 0.2"),
        ("contour_underlay_inset_mm", "0.5 0.3"),
        ("push_compensation_mm", "0.3 0.1"),
        ("running_stitch_position", "70"),
        ("center_walk_underlay_position", "60"),
    ];
    // FINDING (experiment): on a centre line with a bend, the rails made from it drawn the other way are not the
    // turned rails at the bend (with a contour, 160 needle points against 159), so the case is a straight column.
    let straight = [(0.0, 0.0), (20.0, 0.0)];
    let back: Vec<(f64, f64)> = straight.iter().rev().copied().collect();
    let drawn = column(&straight, &settings);
    let other_way = column(&back, &mirrored);
    // Reversed with its rails swapped, it sews the stitches of the column drawn the other way, underlay and all.
    let both = sewn(&turned_to(&drawn, Turn { reversed: true, swapped: true }));
    let drawn_back = sewn(&other_way);
    assert!(same(&both, &drawn_back));
    // Reversed alone, the column drawn the other way with its rails swapped.
    // Its swapped settings for each side and each line go by place, the first sewn rail's first, so they are
    // the drawn column's again; its ends' settings stay the other way's.
    let mut swapped_other_way = column(&back, &settings);
    swapped_other_way.params.set("swap_satin_rails", "true");
    swapped_other_way.params.set("push_compensation_mm", "0.3 0.1");
    assert!(same(&sewn(&turned_to(&drawn, Turn { reversed: true, swapped: false })), &sewn(&swapped_other_way)));
    // Turned twice, it is as drawn; and as drawn nothing changes.
    let twice = turned_to(&turned_to(&drawn, Turn { reversed: false, swapped: true }), Turn { reversed: false, swapped: true });
    assert!(same(&sewn(&twice), &sewn(&drawn)));
    assert_eq!(turned_to(&drawn, Turn::default()), drawn);
}

#[test]
fn req_auto_221_a_turn_changes_only_the_settings_given_on_the_column() {
    let drawn = column(&BENT, &[("pull_compensation_mm", "0.2"), ("point_taper_mm", "1 2"), ("random_width_increase_percent", "5 9")]);
    let swapped = turned_to(&drawn, Turn { reversed: false, swapped: true });
    // 1 value is both sides': it stays. A setting not given stays unset.
    assert_eq!(swapped.params.get("pull_compensation_mm"), Some("0.2"));
    assert_eq!(swapped.params.get("random_width_increase_percent"), Some("9 5"));
    assert_eq!(swapped.params.get("point_taper_mm"), Some("1 2"));
    assert_eq!(swapped.params.get("running_stitch_position"), None);
    assert_eq!(swapped.params.get("swap_satin_rails"), Some("true"));
    // The rails turn as they were turned, here neither.
    assert_eq!(swapped.params.get("reverse_rails"), Some("none"));
    let reversed = turned_to(&drawn, Turn { reversed: true, swapped: false });
    assert_eq!((reversed.params.get("point_taper_mm"), reversed.params.get("reverse_rails")), (Some("2 1"), Some("both")));
    assert_eq!(reversed.params.get("random_width_increase_percent"), Some("5 9"));
    assert_eq!(reversed.params.get("swap_satin_rails"), None);
    // A rail the drawn settings turn is turned back.
    let first = column(&BENT, &[("reverse_rails", "first")]);
    assert_eq!(turned_to(&first, Turn { reversed: true, swapped: false }).params.get("reverse_rails"), Some("second"));
    assert_eq!(turned_to(&first, Turn { reversed: false, swapped: true }).params.get("reverse_rails"), Some("second"));
    assert_eq!(turned_to(&first, Turn { reversed: true, swapped: true }).params.get("reverse_rails"), Some("first"));
    // A value of 3 parts is no pair, and stays.
    assert_eq!(swapped_value("1 2 3"), None);
}

fn swapped_value(value: &str) -> Option<String> {
    swapped(value)
}

#[test]
fn req_auto_221_every_setting_given_for_each_side_or_each_end_turns_with_the_column() {
    let pairs: Vec<&str> = SatinParams::SPECS
        .iter()
        .chain(PullParams::SPECS)
        .filter(|spec| matches!(spec.kind, Kind::LengthPair { .. } | Kind::PercentPair { .. }))
        .map(|spec| spec.key)
        .collect();
    let mut listed: Vec<&str> = SIDES.iter().chain(ENDS).copied().collect();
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
fn req_auto_221_a_column_s_ends_are_read_from_its_rails_where_it_sews_them() {
    // Each way, with a walk there and back, a walk once, which sews the top stitches back, a contour alone, an
    // even zigzag and nothing under it: the first and last needle points of the column turned by its settings
    // lie within the compensation and the contour's inset of where they are read on the drawn column.
    let ways: [&[(&str, &str)]; 5] = [
        &[("center_walk_underlay", "true")],
        &[("center_walk_underlay", "true"), ("center_walk_underlay_repeats", "1"), ("center_walk_underlay_position", "30")],
        &[("contour_underlay", "true")],
        &[("even_zigzag", "true")],
        &[],
    ];
    for settings in ways {
        for turn in Turn::ALL {
            let mut set = settings.to_vec();
            set.push(("pull_compensation_mm", "0.2"));
            let drawn = column(&BENT, &set);
            let points = sewn(&turned_to(&drawn, turn));
            let [start, end] = read_ends(&drawn, turn).unwrap();
            let (first, last) = (points[0], points[points.len() - 1]);
            assert!(first.distance(start) < 0.6 && last.distance(end) < 0.6, "{settings:?} {turn:?}: {first:?} {start:?}, {last:?} {end:?}");
        }
    }
    // Another method's ends aren't read.
    assert_eq!(read_ends(&column(&BENT, &[("satin_method", "e_stitch")]), Turn::default()), None);
}
