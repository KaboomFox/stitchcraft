//! Cases of the cheapest way to sew areas in a row of threads (`REQ-CLI-036`), worked out by hand, and beside every way
//! there is.

use stitchcraft_core::Budget;
use stitchcraft_core::rng::SplitMix64;

use super::*;

/// The cheapest way to sew `areas`, each its prices and what lies under it, in `row` for less than `under`.
fn cheapest(areas: &[(&[Option<u64>], &[usize])], row: &[usize], under: u64) -> Option<(u64, Vec<usize>)> {
    let (prices, over) = areas.iter().map(|(prices, over)| (prices.to_vec(), over.to_vec())).unzip();
    let found = Areas { prices, over }.cheapest(row, under, &mut Budget::DEFAULT.meter()).unwrap();
    found.map(|Cheapest { cost, turns }| (cost, turns))
}

#[test]
fn req_cli_036_of_2_areas_that_overlap_the_cheaper_takes_the_other_s_thread() {
    // The lower in thread 0 and the upper in thread 1, and thread 1 sews first.
    let two = |lower, upper| [(&[Some(0), lower][..], &[][..]), (&[upper, Some(0)][..], &[0][..])].map(|(prices, over)| (prices.to_vec(), over));
    let sewn = |lower, upper, row: &[usize], under| {
        let areas = two(lower, upper);
        cheapest(&areas.each_ref().map(|(prices, over)| (prices.as_slice(), *over)), row, under)
    };
    assert_eq!(sewn(Some(5), Some(3), &[1, 0], u64::MAX), Some((3, vec![1, 1])));
    assert_eq!(sewn(Some(3), Some(5), &[1, 0], u64::MAX), Some((3, vec![0, 0])));
    // One that can't take the other's thread leaves it to the other, and 2 that can't have no way.
    assert_eq!(sewn(Some(5), None, &[1, 0], u64::MAX), Some((5, vec![0, 0])));
    assert_eq!(sewn(None, None, &[1, 0], u64::MAX), None);
    // The other way round, or with a turn more, neither changes.
    assert_eq!(sewn(Some(5), Some(3), &[0, 1], u64::MAX), Some((0, vec![0, 1])));
    assert_eq!(sewn(Some(5), Some(3), &[1, 0, 1], u64::MAX), Some((0, vec![1, 2])));
    // It must cost less than asked.
    assert_eq!(sewn(Some(5), Some(3), &[1, 0], 4), Some((3, vec![1, 1])));
    assert_eq!(sewn(Some(5), Some(3), &[1, 0], 3), None);
    assert_eq!(sewn(Some(5), Some(3), &[0, 1], 0), None);
}

#[test]
fn req_cli_036_an_area_alone_sews_in_the_first_turn_of_its_thread() {
    let own = |thread: usize| (0..2).map(|other| (other == thread).then_some(0)).collect::<Vec<Option<u64>>>();
    assert_eq!(cheapest(&[(&own(0), &[])], &[1, 0], 1), Some((0, vec![1])));
    assert_eq!(cheapest(&[(&own(1), &[])], &[1, 0, 1], 1), Some((0, vec![0])));
}

#[test]
fn req_cli_036_many_cheap_areas_change_together_or_the_one_they_lie_on_does() {
    // A face, a cheek on it in another thread, and highlights on the cheek in the face's.
    let sewn = |highlight: u64, count: usize| {
        let (highlight, cheek) = ([Some(0), Some(highlight)], [Some(4), Some(0)]);
        let mut areas: Vec<(&[Option<u64>], &[usize])> = vec![(&[Some(0), None], &[]), (&cheek, &[0])];
        areas.extend(std::iter::repeat_n((&highlight[..], &[1][..]), count));
        cheapest(&areas, &[0, 1], u64::MAX).unwrap()
    };
    assert_eq!(sewn(1, 3), (3, vec![0, 1, 1, 1, 1]));
    assert_eq!(sewn(2, 3), (4, vec![0, 0, 0, 0, 0]));
}

#[test]
fn req_cli_036_the_cheapest_way_costs_no_more_than_any_other() {
    let mut rng = SplitMix64::new(36);
    let mut below = |count: u64| usize::try_from(rng.next_u64() % count).unwrap();
    let (mut ways_found, mut none) = (0, 0);
    for _ in 0..300 {
        // 5 areas in 3 threads, each over some of those before it, in 4 turns.
        let own: Vec<usize> = (0..5).map(|_| below(3)).collect();
        let price = |below: &mut dyn FnMut(u64) -> usize| (below(4) > 0).then(|| below(9) as u64 + 1);
        let prices: Vec<Vec<Option<u64>>> =
            own.iter().map(|&own| (0..3).map(|thread| if thread == own { Some(0) } else { price(&mut below) }).collect()).collect();
        let over: Vec<Vec<usize>> = (0..5).map(|area| (0..area).filter(|_| below(2) == 0).collect()).collect();
        let row: Vec<usize> = (0..4).map(|_| below(3)).collect();
        let areas = Areas { prices, over };
        let cost = |turns: &[usize]| -> Option<u64> {
            let held = areas.over.iter().enumerate().all(|(upper, lowers)| lowers.iter().all(|&lower| turns[lower] <= turns[upper]));
            if held { turns.iter().enumerate().map(|(area, &turn)| areas.prices[area][row[turn]]).sum() } else { None }
        };
        let every = (0..4_usize.pow(5)).map(|way| (0..5).map(|area| way / 4_usize.pow(area) % 4).collect::<Vec<_>>());
        let least = every.filter_map(|turns| cost(&turns)).min();
        let found = areas.cheapest(&row, u64::MAX, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(found.as_ref().map(|found| found.cost), least, "{areas:?} {row:?}");
        assert_eq!(found.as_ref().and_then(|found| cost(&found.turns)), least, "{areas:?} {row:?}: {found:?}");
        ways_found += usize::from(least.is_some_and(|least| least > 0));
        none += usize::from(least.is_none());
    }
    assert!(ways_found > 50 && none > 5, "{ways_found} {none}");
}

#[test]
fn req_cli_036_the_cheapest_way_charges_each_link_it_looks_at() {
    let areas = Areas { prices: vec![vec![Some(0), Some(5)], vec![Some(3), Some(0)]], over: vec![vec![], vec![0]] };
    let spent = |work: u64| areas.cheapest(&[1, 0], u64::MAX, &mut Budget { max_work: work, ..Budget::DEFAULT }.meter());
    assert_eq!(spent(3), Err(Exhausted::Work));
    assert_eq!(spent(100).unwrap().unwrap().cost, 3);
}
