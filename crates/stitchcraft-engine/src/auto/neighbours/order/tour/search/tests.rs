//! The search for a turn's cheapest order (`REQ-AUTO-240`), against every order of small turns drawn at random, and
//! each of its steps alone.

use stitchcraft_core::Budget;

use super::*;

/// The search over `count` places whose moves cost whole numbers from 0 to 99 drawn from `seed`, about 1 pair in
/// `held` of which must sew in the order given; none for 0.
fn drawn(count: usize, seed: u64, held: u64) -> Search {
    let mut random = SplitMix64::new(seed);
    let side = count + 1;
    let cost: Vec<f64> = (0..side * side).map(|_| (random.next_u64() % 100) as f64).collect();
    let first: Vec<bool> = (0..count * count).map(|at| at / count < at % count && held > 0 && random.next_u64().is_multiple_of(held)).collect();
    let at = |place: Option<usize>| place.unwrap_or(count);
    Search::new(count, |a, b| cost[at(a) * side + at(b)], |a, b| first[a * count + b])
}

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

/// The work that `run` costs.
fn work(run: impl Fn(&mut Meter)) -> u64 {
    let mut meter = meter();
    run(&mut meter);
    Budget::DEFAULT.max_work - meter.work_left()
}

/// `order` with the turn's end on both sides.
fn row(search: &Search, order: &[usize]) -> Vec<usize> {
    [&[search.end()], order, &[search.end()]].concat()
}

/// Whether every place of `order` is there once and none sews before one it must sew after.
fn stands(search: &Search, order: &[usize]) -> bool {
    let mut places = order.to_vec();
    places.sort_unstable();
    places == (0..search.count).collect::<Vec<_>>() && !order.iter().enumerate().any(|(k, &b)| order[k..].iter().any(|&a| search.must(a, b)))
}

/// Every order of `left` after `begun`.
fn every(begun: &[usize], left: &[usize]) -> Vec<Vec<usize>> {
    if left.is_empty() {
        return vec![begun.to_vec()];
    }
    let next = |&place: &usize| {
        let rest: Vec<usize> = left.iter().copied().filter(|&other| other != place).collect();
        every(&[begun, &[place]].concat(), &rest)
    };
    left.iter().flat_map(next).collect()
}

#[test]
fn req_auto_240_the_order_found_is_the_cheapest_of_all_in_small_turns() {
    for count in 1..=6 {
        for seed in 0..40 {
            for held in [0, 4] {
                let search = drawn(count, seed, held);
                let found = search.best(&mut meter()).unwrap();
                assert!(stands(&search, &found), "{count} {seed}: {found:?}");
                let places: Vec<usize> = (0..count).collect();
                let least = every(&[], &places).into_iter().filter(|order| stands(&search, order)).map(|order| search.total(&row(&search, &order)));
                let least = least.fold(f64::INFINITY, f64::min);
                assert_eq!(search.total(&row(&search, &found)), least, "{count} {seed} {held}: {found:?}");
            }
        }
    }
}

#[test]
fn req_auto_240_a_larger_turn_gets_an_order_no_change_makes_cheaper_and_always_the_same() {
    for seed in 0..12 {
        let search = drawn(14, seed, 9);
        let found = search.best(&mut meter()).unwrap();
        assert!(stands(&search, &found));
        assert_eq!(found, search.best(&mut meter()).unwrap());
        let (row, least) = (row(&search, &found), search.total(&row(&search, &found)));
        // Every stretch turned round, and every one of up to 3 moved anywhere, either way round.
        for from in 1..row.len() - 1 {
            for to in from + 1..row.len() {
                let mut turned = row.clone();
                turned[from..to].reverse();
                let mut others = vec![turned.clone()];
                if to - from <= 3 {
                    for way in [&row, &turned] {
                        let rest = [&row[..from], &row[to..]].concat();
                        others.extend((1..rest.len()).map(|at| [&rest[..at], &way[from..to], &rest[at..]].concat()));
                    }
                }
                for other in others.iter().filter(|other| stands(&search, &other[1..other.len() - 1])) {
                    assert!(!cheaper(search.total(other), least), "{seed}: {row:?} {other:?}");
                }
            }
        }
    }
}

#[test]
fn req_auto_240_cheaper_is_cheaper_by_more_than_rounding() {
    assert!(cheaper(1.0, 1.1) && cheaper(0.0, 2e-6));
    assert!(!cheaper(1.0, 1.0) && !cheaper(1.1, 1.0));
    // By exactly as much as rounding may make it isn't.
    assert!(!cheaper(0.0, LEAST) && !cheaper(1.0 - LEAST, 1.0));
}

/// 4 places in a line, 1 mm apart, in the order 0, 1, 2, 3, the way into the turn and out of it free, `held` the
/// pairs of which the first must sew before the second.
fn line(held: &[(usize, usize)]) -> Search {
    Search::new(4, |a, b| a.zip(b).map_or(0.0, |(a, b)| a.abs_diff(b) as f64), |a, b| held.contains(&(a, b)))
}

#[test]
fn req_auto_240_a_greedy_order_takes_the_nearest_free_shape_next() {
    let free = line(&[]);
    // From 1 both 0 and 2 are as near: the first of them.
    assert_eq!(free.greedy(1, &mut meter()).unwrap(), Some(vec![4, 1, 0, 2, 3, 4]));
    assert_eq!(work(|meter| drop(free.greedy(1, meter).unwrap())), 4 + 3 + 2 + 1);
    // 0 waits for 3, and 3 can't come after what it must sew before.
    let held = line(&[(3, 0)]);
    assert_eq!(held.greedy(1, &mut meter()).unwrap(), Some(vec![4, 1, 2, 3, 0, 4]));
    assert_eq!(held.greedy(0, &mut meter()).unwrap(), None);
}

#[test]
fn req_auto_240_a_stretch_moves_to_the_first_place_where_it_is_cheaper_and_never_past_what_holds_it() {
    let free = line(&[]);
    // 0 past 3 is cheaper already, 5 mm in place of 6: the first change found is made, for 4 units, one for each shape.
    assert_eq!(free.moved(&[4, 0, 3, 1, 2, 4], &mut meter()).unwrap(), Some(vec![4, 3, 0, 1, 2, 4]));
    assert_eq!(work(|meter| drop(free.moved(&[4, 0, 3, 1, 2, 4], meter).unwrap())), 4);
    // 3 goes past 1, where it is cheaper already, and no further; past both from between 1 and 2, turned about.
    assert_eq!(free.elsewhere(&[4, 0, 3, 1, 2, 4], 2, 1), Some(vec![4, 0, 1, 3, 2, 4]));
    assert_eq!(free.moved(&[4, 0, 1, 2, 3, 4], &mut meter()).unwrap(), None);
    // 4 stretches of 1, 3 of 2 and 2 of 3.
    assert_eq!(work(|meter| drop(free.moved(&[4, 0, 1, 2, 3, 4], meter).unwrap())), 9 * 4);
    // 3 held before 1 can't go past it, and held after 0 not before that.
    assert_eq!(line(&[(3, 1)]).elsewhere(&[4, 0, 3, 1, 2, 4], 2, 1), Some(vec![4, 3, 0, 1, 2, 4]));
    assert_eq!(line(&[(3, 1), (0, 3)]).elsewhere(&[4, 0, 3, 1, 2, 4], 2, 1), None);
    // Earlier: 0 at the end goes back past 3, where it costs more, and past 2, unless it must sew after 2.
    assert_eq!(free.elsewhere(&[4, 1, 2, 3, 0, 4], 4, 1), Some(vec![4, 1, 0, 2, 3, 4]));
    assert_eq!(line(&[(2, 0)]).elsewhere(&[4, 1, 2, 3, 0, 4], 4, 1), None);
    // A stretch of 2 goes there turned round, unless its first must sew before its second.
    assert_eq!(free.elsewhere(&[4, 3, 2, 0, 1, 4], 1, 2), Some(vec![4, 0, 1, 2, 3, 4]));
    assert_eq!(line(&[(3, 2)]).elsewhere(&[4, 3, 2, 0, 1, 4], 1, 2), None);
}

#[test]
fn req_auto_240_a_stretch_turns_round_where_that_is_cheaper_and_nothing_holds_it() {
    let free = line(&[]);
    assert_eq!(free.turned(&[4, 0, 3, 2, 1, 4], &mut meter()).unwrap(), Some(vec![4, 0, 1, 2, 3, 4]));
    assert_eq!(free.turned(&[4, 0, 1, 2, 3, 4], &mut meter()).unwrap(), None);
    assert_eq!(work(|meter| drop(free.turned(&[4, 0, 1, 2, 3, 4], meter).unwrap())), 3 + 2 + 1);
    // The move out of the stretch counts as the one into it does.
    let five = Search::new(5, |a, b| a.zip(b).map_or(0.0, |(a, b)| a.abs_diff(b) as f64), |_, _| false);
    assert_eq!(five.turned(&[5, 0, 3, 2, 1, 4, 5], &mut meter()).unwrap(), Some(vec![5, 0, 1, 2, 3, 4, 5]));
    // Any 2 of the stretch may hold it, and a pair apart from it doesn't.
    for held in [(3, 2), (2, 1), (3, 1)] {
        assert_eq!(line(&[held]).turned(&[4, 0, 3, 2, 1, 4], &mut meter()).unwrap(), None, "{held:?}");
    }
    assert!(line(&[(0, 3)]).turned(&[4, 0, 3, 2, 1, 4], &mut meter()).unwrap().is_some());
}

#[test]
fn req_auto_240_a_shaken_order_has_2_stretches_changed_about_between_its_first_shape_and_its_last() {
    let shaken = |held: &[(usize, usize)]| -> std::collections::BTreeSet<Vec<usize>> {
        let search = Search::new(5, |_, _| 0.0, |a, b| held.contains(&(a, b)));
        let mut random = SplitMix64::new(3);
        (0..200).filter_map(|_| search.shaken(&row(&search, &[0, 1, 2, 3, 4]), &mut random)).collect()
    };
    let expected = |orders: &[[usize; 5]]| orders.iter().map(|order| [&[5], &order[..], &[5]].concat()).collect();
    assert_eq!(shaken(&[]), expected(&[[0, 2, 1, 3, 4], [0, 1, 3, 2, 4], [0, 2, 3, 1, 4], [0, 3, 1, 2, 4]]));
    // With 1 held before 3 no stretch with 1 goes past one with 3.
    assert_eq!(shaken(&[(1, 3)]), expected(&[[0, 2, 1, 3, 4], [0, 1, 3, 2, 4]]));
}

#[test]
fn req_auto_240_the_search_costs_its_work_and_stops_where_that_runs_out() {
    let search = drawn(9, 5, 6);
    let all = work(|meter| drop(search.best(meter).unwrap()));
    assert!(search.best(&mut Budget { max_work: all, ..Budget::DEFAULT }.meter()).is_ok());
    assert!(search.best(&mut Budget { max_work: all - 1, ..Budget::DEFAULT }.meter()).is_err());
    // A turn of fewer than 5 isn't shaken: its work is that of the given order and of a greedy one from each shape.
    let few = line(&[]);
    let alone = work(|meter| drop(few.improved(row(&few, &[0, 1, 2, 3]), meter).unwrap()));
    let greedy = |start: usize| work(|meter| drop(few.greedy(start, meter).unwrap().map(|row| few.improved(row, meter).unwrap())));
    assert_eq!(work(|meter| drop(few.best(meter).unwrap())), alone + (0..4).map(greedy).sum::<u64>());
    // One of 5 is.
    let five = Search::new(5, |a, b| a.zip(b).map_or(0.0, |(a, b)| a.abs_diff(b) as f64), |_, _| false);
    let alone = work(|meter| drop(five.improved(row(&five, &[0, 1, 2, 3, 4]), meter).unwrap()));
    let greedy = |start: usize| work(|meter| drop(five.greedy(start, meter).unwrap().map(|row| five.improved(row, meter).unwrap())));
    assert!(work(|meter| drop(five.best(meter).unwrap())) > alone + (0..5).map(greedy).sum::<u64>());
}
