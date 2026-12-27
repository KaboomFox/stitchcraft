//! Areas reaching less near a thick spot (`REQ-AUTO-244`): only there, by the share asked, each by its own reach,
//! and with every shape still sewn. Shapes are squares and strips made up here.

use stitchcraft_core::Budget;

use super::*;
use crate::auto::AutoParams;
use crate::auto::neighbours::tests::{area, area_with, filled, square as drawn};
use crate::auto::neighbours::under::reached;
use crate::auto::neighbours::{Again, Sewn};
use crate::design::DesignSettings;
use crate::normalize::region::ops::area_of;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// The regions of `sewn` beside each other, each area reaching the `share` of its reach near `spots`, and how many
/// notices were said.
fn beside_spots(sewn: Vec<Sewn>, spots: &[Point], share: f64) -> (Vec<Vec<Polygon>>, usize) {
    with_work(sewn, spots, share, Budget::DEFAULT.max_work)
}

fn with_work(sewn: Vec<Sewn>, spots: &[Point], share: f64, max_work: u64) -> (Vec<Vec<Polygon>>, usize) {
    let mut shapes = Shapes::new(sewn, &DesignSettings::default(), &Budget::DEFAULT);
    let mut again = Again { thick: Some(Thick { spots: spots.to_vec(), share }), ..Again::default() };
    let said = reached(&mut shapes, &Budget { max_work, ..Budget::DEFAULT }, Some(&mut again));
    ((0..shapes.len()).map(|index| shapes.region(index).unwrap().to_vec()).collect(), said.len())
}

/// Whether the parts of the first region reach just as far as `x` at the height `y`.
fn ends_at(regions: &[Vec<Polygon>], x: f64, y: f64) -> bool {
    let holds = |x: f64| regions[0].iter().any(|part| part.covers(p(x, y)));
    holds(x - 0.05) && !holds(x + 0.05)
}

/// 2 tall areas side by side, the first reaching under the second to its right.
fn pair(params: &[(&str, &str)]) -> Vec<Sewn> {
    vec![area_with("a", (0.0, 0.0), (10.0, 20.0), params), area("b", (10.0, 0.0), (20.0, 20.0))]
}

#[test]
fn req_auto_244_an_area_reaches_a_share_as_far_near_a_spot_and_its_whole_reach_elsewhere() {
    let (near, _) = beside_spots(pair(&[]), &[p(10.0, 5.0)], 0.5);
    // Near is 1.5 mm to each side: half the millimetre a spot is read in, and the reach of 1 mm.
    assert!(ends_at(&near, 10.5, 5.0) && ends_at(&near, 10.5, 3.6) && ends_at(&near, 10.5, 6.4));
    assert!(ends_at(&near, 11.0, 3.4) && ends_at(&near, 11.0, 6.6) && ends_at(&near, 11.0, 15.0));
    let (quarter, _) = beside_spots(pair(&[]), &[p(10.0, 5.0), p(10.0, 15.0)], 0.25);
    assert!(ends_at(&quarter, 10.25, 5.0) && ends_at(&quarter, 10.25, 15.0) && ends_at(&quarter, 11.0, 10.0));
    // An area of a smaller reach has less near it.
    let (smaller, _) = beside_spots(pair(&[("auto_overlap_mm", "0.6")]), &[p(10.0, 5.0)], 0.5);
    assert!(ends_at(&smaller, 10.3, 5.0) && ends_at(&smaller, 10.3, 4.0) && ends_at(&smaller, 10.6, 3.8));
}

#[test]
fn req_auto_244_near_is_as_far_to_each_side_of_a_spot() {
    assert_eq!(square(p(7.0, 3.0), 2.0).outline, [p(5.0, 1.0), p(9.0, 1.0), p(9.0, 5.0), p(5.0, 5.0)]);
}

#[test]
fn req_auto_244_an_area_away_from_every_spot_is_as_it_was() {
    let whole = beside_spots(pair(&[]), &[], 0.5);
    assert!(ends_at(&whole.0, 11.0, 5.0));
    assert_eq!(beside_spots(pair(&[]), &[p(40.0, 5.0), p(-3.0, -3.0)], 0.5), whole);
    assert_eq!(whole.0[1], [drawn((10.0, 0.0), (20.0, 20.0))]);
}

#[test]
fn req_auto_244_an_area_of_2_parts_far_apart_is_as_it_was_with_a_spot_between_them() {
    let apart = || {
        let mut sewn = pair(&[]);
        sewn[0].element = filled("a", &[drawn((0.0, 0.0), (10.0, 20.0)), drawn((60.0, 0.0), (70.0, 20.0))]);
        sewn
    };
    let whole = beside_spots(apart(), &[], 0.5);
    assert!(ends_at(&whole.0, 11.0, 5.0) && whole.0[0].len() == 2);
    // Nor is it said to be cut away.
    assert_eq!(beside_spots(apart(), &[p(40.0, 10.0)], 0.5), whole);
}

#[test]
fn req_auto_244_an_area_under_another_is_cut_away_nearer_its_edge_there() {
    let over = || vec![area("a", (0.0, 0.0), (15.0, 20.0)), area("b", (10.0, 0.0), (30.0, 20.0))];
    let (near, _) = beside_spots(over(), &[p(10.0, 5.0)], 0.5);
    assert!(ends_at(&near, 10.5, 5.0) && ends_at(&near, 11.0, 15.0));
    // One that lies 0.7 mm under it, no further than its reach, is cut away there alone, and is said to be.
    let little = || vec![area("a", (0.0, 0.0), (10.7, 20.0)), area("b", (10.0, 0.0), (30.0, 20.0))];
    let cut = |spots: &[Point]| {
        let mut shapes = Shapes::new(little(), &DesignSettings::default(), &Budget::DEFAULT);
        let mut again = Again { thick: Some(Thick { spots: spots.to_vec(), share: 0.5 }), ..Again::default() };
        reached(&mut shapes, &Budget::DEFAULT, Some(&mut again)).iter().any(|said| said.message.contains("cut away"))
    };
    assert_eq!((cut(&[]), cut(&[p(10.0, 5.0)])), (false, true));
}

#[test]
fn req_auto_244_every_shape_still_sews_and_shows_what_it_showed() {
    // 5 strips 1 mm high side by side, the last beside none sewn after it, and spots all along them.
    let strips = || (0..5).map(|k| area(&format!("s{k}"), (0.0, f64::from(k)), (20.0, f64::from(k) + 1.0))).collect::<Vec<_>>();
    let spots: Vec<Point> = (0..20).flat_map(|x| (0..5).map(move |y| p(f64::from(x) + 0.5, f64::from(y) + 0.5))).collect();
    let (whole, less) = (beside_spots(strips(), &[], 0.5).0, beside_spots(strips(), &spots, 0.5).0);
    for (k, (whole, less)) in whole.iter().zip(&less).enumerate() {
        let strip = [drawn((0.0, k as f64), (20.0, k as f64 + 1.0))];
        let left = |parts: &[Polygon]| area_of(&intersection(parts, &strip, &mut Budget::DEFAULT.meter()).unwrap().unwrap());
        assert!((left(less) - 20.0).abs() < 1e-3 && (left(whole) - 20.0).abs() < 1e-3, "strip {k}: {}", left(less));
        // All but the last lie less far under the next.
        assert_eq!(area_of(less) < area_of(whole) - 1.0, k < 4, "strip {k}: {} {}", area_of(less), area_of(whole));
    }
}

/// What `sewn` gives planned again and again, near each of `near` in turn: `None` for its whole reach. What was found of
/// each area is kept from one to the next, each with `max_work`.
fn one_after_another(sewn: impl Fn() -> Vec<Sewn>, near: &[Option<(&[Point], f64)>], max_work: impl Fn(usize) -> u64) -> Vec<Vec<Vec<Polygon>>> {
    let mut again = Again::default();
    let turn = |(at, near): (usize, &Option<(&[Point], f64)>)| {
        again.thick = near.map(|(spots, share)| Thick { spots: spots.to_vec(), share });
        let mut shapes = Shapes::new(sewn(), &DesignSettings::default(), &Budget::DEFAULT);
        reached(&mut shapes, &Budget { max_work: max_work(at), ..Budget::DEFAULT }, Some(&mut again));
        (0..shapes.len()).map(|index| shapes.region(index).unwrap().to_vec()).collect()
    };
    near.iter().enumerate().map(turn).collect()
}

#[test]
fn req_auto_244_an_area_planned_again_goes_on_from_its_whole_reach_and_not_from_the_plan_before() {
    // Near one spot and then near another: the first plan's reach is back where the first spot was.
    let [first, second] = [[p(10.0, 5.0)], [p(10.0, 15.0)]];
    let plans = one_after_another(|| pair(&[]), &[None, Some((&first[..], 0.5)), Some((&second[..], 0.25))], |_| Budget::DEFAULT.max_work);
    assert!(ends_at(&plans[0], 11.0, 5.0) && ends_at(&plans[1], 10.5, 5.0) && ends_at(&plans[1], 11.0, 15.0));
    assert!(ends_at(&plans[2], 11.0, 5.0) && ends_at(&plans[2], 10.25, 15.0));
    assert_eq!((&plans[1], &plans[2]), (&beside_spots(pair(&[]), &first, 0.5).0, &beside_spots(pair(&[]), &second, 0.25).0));
    // With no reach at all the areas only meet near the spot.
    let none = beside_spots(pair(&[]), &first, 0.0).0;
    assert!(ends_at(&none, 10.0, 5.0) && ends_at(&none, 11.0, 15.0));
}

#[test]
fn req_auto_244_an_area_is_taken_again_only_round_the_spots() {
    // A long area over a row of others. Near a spot at its first one it costs the same however many lie farther on.
    let row = |count: u32| {
        move || {
            let mut sewn = vec![area("a", (0.0, 0.0), (10.0 * f64::from(count), 10.0))];
            sewn.extend((0..count).map(|k| area(&format!("b{k}"), (10.0 * f64::from(k), 10.0), (10.0 * f64::from(k) + 9.0, 20.0))));
            sewn
        }
    };
    let least = |count: u32| {
        let near = [None, Some((&[p(5.0, 10.0)][..], 0.0))];
        let full = one_after_another(row(count), &near, |_| Budget::DEFAULT.max_work).pop();
        let enough = |work: u64| one_after_another(row(count), &near, |at| if at == 0 { Budget::DEFAULT.max_work } else { work }).pop() == full;
        let (mut low, mut high) = (0, 1 << 22);
        assert!(enough(high) && !enough(low));
        while high - low > 1 {
            let middle = (low + high) / 2;
            if enough(middle) { high = middle } else { low = middle }
        }
        high
    };
    let (few, many) = (least(4), least(24));
    assert!(many < 3 * few, "{few} {many}");
    // Away from the spot its region is the first plan's to the last point, and near it no edge of the part taken shows.
    let plans = one_after_another(row(4), &[None, Some((&[p(5.0, 10.0)][..], 0.0))], |_| Budget::DEFAULT.max_work);
    let apart = |a: &[Polygon], b: &[Polygon]| area_of(&difference(a, b, &mut Budget::DEFAULT.meter()).unwrap().unwrap());
    let (whole, near) = (&plans[0][0], &plans[1][0]);
    assert!(apart(near, whole) < 1e-6, "{}", apart(near, whole));
    // Across its rows it reaches 0.4 mm, and as far as the edge on top draws back, and gives that up along 3 mm of its edge.
    let across = Reach::of(&AutoParams::defaults()).across;
    assert!((apart(whole, near) - 3.0 * across).abs() < 0.1, "{} {across}", apart(whole, near));
}

#[test]
fn req_auto_244_an_area_that_needs_more_work_near_a_spot_keeps_its_region_and_is_said_to() {
    let spots = [p(10.0, 5.0)];
    let full = beside_spots(pair(&[]), &spots, 0.5);
    let enough = |work: u64| with_work(pair(&[]), &spots, 0.5, work) == full;
    let (mut low, mut high) = (0, 1 << 20);
    assert!(enough(high) && !enough(low));
    while high - low > 1 {
        let middle = (low + high) / 2;
        if enough(middle) { high = middle } else { low = middle }
    }
    // One unit short, it is drawn as it was, and one notice more or another says so.
    let (short, said) = with_work(pair(&[]), &spots, 0.5, high - 1);
    assert_eq!(short[0], [drawn((0.0, 0.0), (10.0, 20.0))]);
    assert!(said > 0);
    // Each spot costs a unit, near or not.
    let many: Vec<Point> = (0..100).map(|k| p(100.0 + f64::from(k), 0.0)).collect();
    let far = |work: u64| round(&short[0], &many, 1.5, &mut Budget { max_work: work, ..Budget::DEFAULT }.meter()).ok();
    assert_eq!((far(100), far(99)), (Some(Vec::new()), None));
}
