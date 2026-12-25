//! A fill sewn from another start to another end (`REQ-AUTO-242`): which places are tried, in which order, and which
//! way is kept, on 2 broad parts joined by a narrow neck.

use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{FillRule, Hints, Path, Segment, Subpath};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// The fill `neck` of 3 blades that meet in a thin middle, as digitizing sets a photo's: sewn alone it goes through
/// the middle again and again.
fn blades() -> Element {
    let points = [
        (10.8, 11.0),
        (16.2, 12.6),
        (21.6, 13.2),
        (26.4, 13.6),
        (25.6, 14.2),
        (19.2, 14.0),
        (16.0, 15.6),
        (17.6, 17.8),
        (15.4, 15.6),
        (19.4, 13.8),
        (12.0, 14.8),
    ];
    let segments = points[1..].iter().map(|&(x, y)| Segment::Line(p(x, y))).collect();
    let path = Path { subpaths: vec![Subpath { start: p(points[0].0, points[0].1), segments, closed: true }] };
    let photo = crate::auto::rules::PRESETS.iter().find(|preset| preset.name == "photo").unwrap();
    let drawn = Element {
        id: ElementId::new("neck").unwrap(),
        name: None,
        shape: Shape::Fill { path, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(200, 0, 0)),
        params: photo.values.iter().chain(&[("auto_base_layer", "false")]).copied().collect(),
        automatic: true,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    };
    let design = crate::design::Design::new(vec![drawn], DesignSettings::default()).unwrap();
    crate::auto::digitized(&design, &Budget::DEFAULT).0.iter().find(|element| element.id.as_str() == "neck").unwrap().clone()
}

fn generated(element: &Element, neighbours: &Neighbours) -> Generation {
    let budget = Budget::DEFAULT;
    generate_with(element, &DesignSettings::default(), REFERENCE, neighbours, &budget, &mut budget.meter()).unwrap()
}

/// Neighbours at the points `needle` and `next`.
fn between(needle: (f64, f64), next: (f64, f64)) -> Neighbours {
    Neighbours { needle: Some(p(needle.0, needle.1)), next: Some(Approach::Point(p(next.0, next.1))) }
}

/// Points round the blades: a needle or a next shape there.
const ROUND: [(f64, f64); 8] = [(30.0, 28.0), (10.0, 10.0), (28.0, 14.0), (17.6, 19.0), (12.0, 16.0), (20.0, 10.0), (22.0, 15.0), (34.0, 6.0)];

/// The most thread that `generation` lays on a spot by itself.
fn lays(generation: &Generation) -> f64 {
    alone(generation, &Budget::DEFAULT).unwrap()
}

#[test]
fn req_auto_242_a_fill_that_piles_up_its_own_thread_sews_from_elsewhere() {
    let (element, settings) = (blades(), DesignSettings::default());
    let sewn = (&settings, REFERENCE, &Budget::DEFAULT);
    let (mut thick, mut asked_thinner) = (0, 0);
    for neighbours in ROUND.iter().flat_map(|&needle| ROUND.map(|next| between(needle, next))) {
        let first = generated(&element, &neighbours);
        let own = lays(&first);
        let calm = calmed(first.clone(), &element, sewn, &neighbours, (99_999, false, None));
        if own > ALONE {
            // Among all the ways one lays no more than 3 fills.
            thick += 1;
            assert!(lays(&calm) <= STUBBORN, "{neighbours:?}: {own} {}", lays(&calm));
            // With too few stitches left it can't be sewn again, and stays.
            assert_eq!(calmed(first.clone(), &element, sewn, &neighbours, (3, false, None)), first);
        } else {
            assert_eq!(calm, first);
            // Asked to, one that is thin enough by itself is sewn thinner still where it can be.
            let asked = lays(&calmed(first, &element, sewn, &neighbours, (99_999, true, None)));
            assert!(asked <= own, "{neighbours:?}: {own} {asked}");
            asked_thinner += usize::from(asked < own - LESS);
        }
    }
    assert!(thick > 20 && asked_thinner > 10, "{thick} {asked_thinner}");
}

#[test]
fn req_auto_242_a_fill_is_sewn_again_from_more_than_its_limit_on() {
    assert_eq!([tried_to(3.25, false), tried_to(3.3, false)], [None, Some([2.0, 3.0])]);
    assert_eq!([tried_to(1.2, true), tried_to(1.3, true)], [None, Some([1.2, 3.0])]);
    // 3 mm from the point told is as far as 4.4 mm from a neighbour.
    assert!((from_told(p(1.0, 0.0), p(4.0, 0.0)) - 4.4).abs() < 1e-9);
}

#[test]
fn req_auto_243_a_fill_planned_again_sews_the_way_it_went_where_that_does_as_well() {
    let (from, to) = (p(1.0, 2.0), p(3.0, 4.0));
    // What is kept when a fill that lays `own` by itself laid 2 before, and that way now lays `now`; and the ways tried.
    let kept = |own: f64, now: Option<f64>| {
        let mut tried = Vec::new();
        let kept = as_before(own, ([from, to], 2.0), &mut |way| {
            tried.push(way);
            now.map(|lays| ("as before", lays))
        });
        (kept, tried)
    };
    let way = vec![[Some(from), Some(to)]];
    // By itself it lays as little: nothing is tried.
    assert_eq!((kept(2.0 + LESS, None), kept(1.0, None)), ((Some(None), vec![]), (Some(None), vec![])));
    assert_eq!(kept(3.0, Some(2.0 + LESS)), (Some(Some("as before")), way.clone()));
    // Neither does as well: another way is looked for.
    assert_eq!((kept(3.0, Some(2.2)), kept(3.0, None)), ((None, way.clone()), (None, way)));
    // The blades, asked to sew thin with what they sewed as before: from a needle elsewhere they go the way they went.
    let (element, settings) = (blades(), DesignSettings::default());
    let sewn = (&settings, REFERENCE, &Budget::DEFAULT);
    let calm = |needle: (f64, f64), before: Option<&Generation>| {
        let neighbours = between(needle, ROUND[3]);
        calmed(generated(&element, &neighbours), &element, sewn, &neighbours, (99_999, true, before))
    };
    let then = calm(ROUND[0], None);
    for needle in ROUND {
        assert!(lays(&calm(needle, Some(&then))) <= lays(&then) + LESS + 1e-9, "{needle:?}");
    }
}

#[test]
fn req_auto_242_each_list_of_ways_is_tried_while_the_least_lays_too_much() {
    let way = |x: f64| [Some(p(x, 0.0)), None];
    // What each way lays, by its x; and the ways tried, in order, with the one kept.
    let tried = |own: f64, near: &[f64], anywhere: &[f64]| {
        let mut tried = Vec::new();
        let lists = [near, anywhere].map(|list| list.iter().map(|&lays| way(lays)).collect::<Vec<Way>>());
        let kept = least(own, lists, [2.0, 3.0], |[start, _]| {
            let lays = start.unwrap().x();
            tried.push(lays);
            (lays < 9.0).then_some((lays, lays))
        });
        (kept, tried)
    };
    // The first list is left at 2 fills or under it, and the second not begun at 3 or under.
    assert_eq!(tried(4.0, &[3.5, 2.0, 1.0], &[1.0]), (Some(2.0), vec![3.5, 2.0]));
    assert_eq!(tried(4.0, &[3.5, 2.5, 3.0], &[1.0]), (Some(2.5), vec![3.5, 2.5, 3.0]));
    assert_eq!(tried(4.0, &[3.0], &[1.0]), (Some(3.0), vec![3.0]));
    // Else it is tried until one lays 3 fills or less.
    assert_eq!(tried(4.0, &[3.5], &[3.75, 3.25, 3.0, 1.0]), (Some(3.0), vec![3.5, 3.75, 3.25, 3.0]));
    // A way that lays less by 0.1 fills or less isn't kept, nor one that can't be sewn or measured.
    assert_eq!(tried(4.0, &[3.95, 9.5], &[4.0, 5.0]), (None, vec![3.95, 9.5, 4.0, 5.0]));
    assert_eq!(tried(4.0, &[4.0 - LESS], &[]).0, None);
}

#[test]
fn req_auto_242_only_a_fill_with_no_start_or_end_drawn_sews_from_elsewhere() {
    let told = BTreeSet::from([ElementId::new("neck").unwrap()]);
    let hinted = |start: bool, end: bool| {
        let at = |given: bool| given.then(|| p(1.0, 1.0));
        Element { hints: Hints { start: at(start), end: at(end), ..Hints::default() }, ..blades() }
    };
    assert!(free(&hinted(false, false), &BTreeSet::new()));
    for (start, end) in [(true, false), (false, true), (true, true)] {
        assert!(!free(&hinted(start, end), &BTreeSet::new()) && free(&hinted(start, end), &told), "{start} {end}");
    }
    let line = Shape::Stroke {
        path: blades().shape.path().clone(),
        width: stitchcraft_core::Mm::new(1.0).unwrap(),
        join: crate::design::Join::Round,
        cap: crate::design::Cap::Round,
    };
    assert!(!free(&Element { shape: line, ..blades() }, &BTreeSet::new()));
}

#[test]
fn req_auto_242_the_places_tried_lie_apart_and_near_the_neighbours_first() {
    // A point every mm from x 0 to 20, the fill's own start at 0 and the needle at (3, 0).
    let edge: Vec<Point> = (0..=20).map(|x| p(f64::from(x), 0.0)).collect();
    let away = |at: f64| move |q: Point| (q.x() - at).abs();
    let xs = |places: Vec<Place>| places.into_iter().map(|(more, at)| (more, at.map(Point::x))).collect::<Vec<_>>();
    // Its own first, then the nearest to the needle first, 1.5 mm or more from those before, within 4.4 mm of it.
    assert_eq!(xs(within(p(0.0, 0.0), &edge, away(3.0))), [(0.0, None), (0.0, Some(3.0)), (0.0, Some(5.0)), (1.0, Some(7.0))]);
    // From a start already 6 mm off, those within 8.2 mm: no thread is more. 5 at the most.
    let far = xs(within(p(0.0, 0.0), &edge, away(6.0)));
    assert_eq!(far, [(0.0, None), (0.0, Some(6.0)), (0.0, Some(4.0)), (0.0, Some(8.0)), (0.0, Some(2.0)), (0.0, Some(10.0))]);
    let most = xs(within(p(20.0, 0.0), &edge, away(12.0)));
    assert!(most.iter().all(|&(_, x)| x.is_none_or(|x| (x - 12.0).abs() <= 10.2)) && most.len() == 6, "{most:?}");
    // At exactly 4.4 mm a move is a loose thread already.
    let edge_of = |x: f64| xs(within(p(0.0, 0.0), &[p(x, 0.0)], |q| if q.x() == 0.0 { REACH } else { q.x() }));
    assert_eq!((edge_of(REACH + REACH / 2.0).len(), edge_of(6.7).len()), (2, 1));
    let under = xs(within(p(0.0, 0.0), &[p(4.4, 0.0), p(4.5, 9.0)], |q| if q.x() == 0.0 { 4.3 } else { q.x() }));
    assert_eq!(under.len(), 2);
    // Exactly 1.5 mm apart is apart.
    assert_eq!(within(p(0.0, 0.0), &[p(1.5, 0.0), p(1.4, 0.0)], |_| 0.0).len(), 2);
    // Anywhere: each the farthest from those before it, its own first.
    let anywhere = xs(round(p(0.0, 0.0), &edge, away(0.0)));
    assert_eq!(anywhere, [(0.0, None), (20.0, Some(20.0)), (10.0, Some(10.0)), (15.0, Some(15.0)), (5.0, Some(5.0)), (18.0, Some(18.0))]);
    assert_eq!(xs(round(p(0.0, 0.0), &[p(1.5, 0.0), p(2.9, 0.0)], away(9.0))), [(0.0, None), (0.0, Some(2.9))]);
    assert_eq!(round(p(0.0, 0.0), &[p(1.5, 0.0)], |_| 0.0).len(), 2);
    assert_eq!(round(p(0.0, 0.0), &[p(1.4, 0.0)], |_| 0.0).len(), 1);
}

#[test]
fn req_auto_242_the_ways_that_move_least_are_tried_first_and_a_set_number_of_them() {
    let (a, b) = (Some(p(1.0, 0.0)), Some(p(2.0, 0.0)));
    let (starts, ends) = ([(0.0, None), (2.0, a)], [(0.0, None), (3.0, b)]);
    // The way it has is no other way.
    assert_eq!(paired(&starts, &ends, 9), [[a, None], [None, b], [a, b]]);
    assert_eq!(paired(&starts, &ends, 2), [[a, None], [None, b]]);
}

#[test]
fn req_auto_242_the_edge_is_looked_at_every_0_75_mm_or_at_its_corners() {
    let line = |xs: &[f64]| -> Vec<Point> { xs.iter().map(|&x| p(x, 0.0)).collect() };
    let part = |outline: Vec<Point>, holes: Vec<Vec<Point>>| Polygon { outline, holes };
    let xs = |parts: &[Polygon]| edge(parts).into_iter().map(Point::x).collect::<Vec<_>>();
    // The first, and then each point whose stretch brings the way since the last to 0.75 mm.
    assert_eq!(xs(&[part(line(&[0.0, 0.25, 0.5, 0.75, 0.875, 3.0, 3.5, 4.0]), vec![])]), [0.0, 0.875, 3.5]);
    // Each ring from its own first point.
    assert_eq!(xs(&[part(line(&[0.0, 0.5]), vec![line(&[7.0, 7.5])]), part(line(&[9.0, 9.5]), vec![])]), [0.0, 7.0, 9.0]);
}

#[test]
fn req_auto_242_the_ways_start_near_the_needle_or_the_point_told_and_end_near_the_next_shape() {
    let settings = DesignSettings::default();
    let lists =
        |element: &Element, neighbours: &Neighbours| ways(&generated(element, neighbours), element, &settings, neighbours, &Budget::DEFAULT).unwrap();
    let element = blades();
    let reach = |from: Point, now: Point| if from.distance(now) < REACH { REACH } else { from.distance(now) + REACH / 2.0 };
    let (mut starts, mut ends_tried) = (0, 0);
    for (needle, next) in [((22.0, 15.0), (22.0, 15.0)), ((22.0, 15.0), (17.6, 19.0)), ((12.0, 16.0), (22.0, 15.0))] {
        let neighbours = between(needle, next);
        let [near, anywhere] = lists(&element, &neighbours);
        assert!((1..=TRIES[0]).contains(&near.len()) && anywhere.len() == TRIES[1], "{} {}", near.len(), anywhere.len());
        let first = ends(&generated(&element, &neighbours)).unwrap();
        let (needle, next) = (p(needle.0, needle.1), p(next.0, next.1));
        for [start, end] in &near {
            starts += usize::from(start.is_some());
            ends_tried += usize::from(end.is_some());
            assert!(start.is_none_or(|start| start.distance(needle) <= reach(needle, first[0])));
            assert!(end.is_none_or(|end| end.distance(next) <= reach(next, first[1])));
        }
        // Anywhere: starts or ends far from both.
        assert!(anywhere.iter().flatten().flatten().any(|at| at.distance(needle) > 5.0 && at.distance(next) > 5.0));
    }
    assert!(starts > 2 && ends_tried > 2, "{starts} {ends_tried}");
    let neighbours = between((22.0, 15.0), (22.0, 15.0));
    // Told to start and to end in its middle, it is tried from within 3 mm of there, whatever the needle.
    let tips = [p(18.0, 13.0), p(17.0, 15.0)];
    let told = Element { hints: Hints { start: Some(tips[0]), end: Some(tips[1]), ..Hints::default() }, ..blades() };
    let [near, _] = lists(&told, &between((10.0, 30.0), (30.0, 30.0)));
    assert!(near.iter().any(|way| way[0].is_some()) && near.iter().any(|way| way[1].is_some()));
    for (at, tip) in near.iter().flat_map(|way| way.iter().zip(tips)).filter_map(|(at, tip)| Some(((*at)?, tip))) {
        assert!(at.distance(tip) <= TOLD + 0.01, "{at:?} {tip:?}");
    }
    // One that sews nothing has no other way.
    let nothing = Generation { generated: None, diagnostics: Vec::new() };
    assert!(ways(&nothing, &element, &settings, &neighbours, &Budget::DEFAULT).is_none());
    assert_eq!(alone(&nothing, &Budget::DEFAULT), None);
}
