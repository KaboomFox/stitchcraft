//! The entries of least total difference: which free entry each of a design's threads is written as.
//!
//! A machine shows each thread as its palette entry, so each thread wants the entry that looks most like
//! it. When 2 threads want the same entry, only one can have it, and giving it to the nearer one first can
//! leave the other far worse off than it need be: of 2 blues that both want Sky Blue, the lighter one was
//! named Silver. So the threads get the entries whose differences add up to the least, an assignment
//! problem, solved exactly by the Hungarian method with shortest augmenting paths. The threads are placed
//! one by one in their order, each by the cheapest chain of moves of the threads already placed, and a
//! lower entry wins between equal chains. Threads of one colour, told apart by their names, cost the same
//! at every entry, so they take the entries they were given in their order, nearest first, then lower index.
//!
//! The differences are counted in millionths of a CIEDE2000 unit, as whole numbers, so that sums and ties
//! are exact on every platform. The method's work is `n² · m` for `n` threads and `m` entries, at most
//! 61 × 61 × 61 for the Brother palette, and each step is charged to the meter.

use std::collections::BTreeMap;

use stitchcraft_core::{Exhausted, Meter};

use crate::thread::Rgb;

/// A difference no assignment reaches: more than all the threads' differences together.
const NONE: i64 = i64::MAX / 4;

/// A CIEDE2000 difference as the whole number of millionths the assignment adds.
pub(super) fn cost(difference: f64) -> i64 {
    // CIEDE2000 between 2 colours of 8 bits a channel stays under 200, so the product fits with room.
    #[allow(clippy::cast_possible_truncation)] // a whole number under 2·10⁸
    let millionths = (difference.clamp(0.0, 1.0e3) * 1.0e6).round() as i64;
    millionths
}

/// For each row of `costs` (one for each thread, `columns` entries each), the column it takes, such that
/// no 2 rows take one column and the sum of their costs is the least. `None` when there are more rows than
/// columns. Charges the meter a unit for each cell each step visits.
pub(super) fn least_total(costs: &[Vec<i64>], columns: usize, meter: &mut Meter) -> Result<Option<Vec<usize>>, Exhausted> {
    let rows = costs.len();
    if rows > columns {
        return Ok(None);
    }
    let at = |row: usize, column: usize| costs.get(row.wrapping_sub(1)).and_then(|r| r.get(column.wrapping_sub(1))).copied().unwrap_or(NONE);
    // Rows and columns count from 1, and column 0 holds the row being placed. `owner[j]` is the row in
    // column `j` (0 for none), `row_potential` and `column_potential` the dual, `back[j]` the column the
    // cheapest path to `j` came from.
    let (mut row_potential, mut column_potential) = (vec![0_i64; rows + 1], vec![0_i64; columns + 1]);
    let (mut owner, mut back) = (vec![0_usize; columns + 1], vec![0_usize; columns + 1]);
    for row in 1..=rows {
        set(&mut owner, 0, row);
        let mut column = 0;
        let mut least = vec![NONE; columns + 1];
        let mut used = vec![false; columns + 1];
        loop {
            meter.charge(u64::try_from(columns).map_or(u64::MAX, |c| c.saturating_add(1)))?;
            set(&mut used, column, true);
            let placed = get(&owner, column);
            let (mut delta, mut next) = (NONE, 0);
            for j in 1..=columns {
                if get(&used, j) {
                    continue;
                }
                let reduced = at(placed, j) - get(&row_potential, placed) - get(&column_potential, j);
                if reduced < get(&least, j) {
                    set(&mut least, j, reduced);
                    set(&mut back, j, column);
                }
                if get(&least, j) < delta {
                    delta = get(&least, j);
                    next = j;
                }
            }
            for j in 0..=columns {
                if get(&used, j) {
                    let r = get(&owner, j);
                    let raised = get(&row_potential, r) + delta;
                    set(&mut row_potential, r, raised);
                    let lowered = get(&column_potential, j) - delta;
                    set(&mut column_potential, j, lowered);
                } else {
                    let lowered = get(&least, j) - delta;
                    set(&mut least, j, lowered);
                }
            }
            column = next;
            if get(&owner, column) == 0 {
                break;
            }
        }
        while column != 0 {
            meter.charge(1)?;
            let previous = get(&back, column);
            let moved = get(&owner, previous);
            set(&mut owner, column, moved);
            column = previous;
        }
    }
    let mut taken = vec![0_usize; rows];
    for (column, &row) in owner.iter().enumerate().skip(1).filter(|&(_, &row)| row != 0) {
        set(&mut taken, row - 1, column - 1);
    }
    Ok(Some(taken))
}

/// Gives threads of one colour, rows whose costs differ only by the share they sew, the columns they took: the cheapest, then
/// the lower, to the one that sews most, then to the first. `colors` has each row's colour and `shares` its share.
pub(super) fn in_order(taken: &mut [usize], costs: &[Vec<i64>], colors: &[Rgb], shares: &[f64]) {
    let mut alike: BTreeMap<Rgb, Vec<usize>> = BTreeMap::new();
    for (row, &color) in colors.iter().enumerate() {
        alike.entry(color).or_default().push(row);
    }
    for rows in alike.values_mut() {
        rows.sort_by(|&a, &b| get(shares, b).total_cmp(&get(shares, a)));
        let cost_of = |row: usize, column: usize| costs.get(row).and_then(|r| r.get(column)).copied().unwrap_or(NONE);
        let mut columns: Vec<usize> = rows.iter().map(|&row| get(taken, row)).collect();
        columns.sort_by_key(|&column| (rows.first().map_or(NONE, |&row| cost_of(row, column)), column));
        for (&row, column) in rows.iter().zip(columns) {
            set(taken, row, column);
        }
    }
}

/// `values[i]`, or the default for a place past the end, which the method never asks for.
fn get<T: Copy + Default>(values: &[T], i: usize) -> T {
    values.get(i).copied().unwrap_or_default()
}

/// Sets `values[i]`, where there is such a place.
fn set<T>(values: &mut [T], i: usize, value: T) {
    if let Some(slot) = values.get_mut(i) {
        *slot = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stitchcraft_core::Budget;

    fn solve(costs: &[Vec<i64>], columns: usize) -> Option<Vec<usize>> {
        least_total(costs, columns, &mut Budget::DEFAULT.meter()).unwrap()
    }

    #[test]
    fn the_least_total_is_found_where_nearest_first_fails() {
        // Row 0 is nearest column 0 (1), row 1 wants it too (2) and is far from column 1 (10): nearest
        // first costs 1 + 10, the least total 3 + 2.
        assert_eq!(solve(&[vec![1, 3], vec![2, 10]], 2), Some(vec![1, 0]));
        // Without a contest every row keeps its nearest.
        assert_eq!(solve(&[vec![1, 5, 9], vec![7, 2, 9], vec![9, 9, 4]], 3), Some(vec![0, 1, 2]));
        // More columns than rows, and no rows.
        assert_eq!(solve(&[vec![5, 4, 1, 7]], 4), Some(vec![2]));
        assert_eq!(solve(&[], 3), Some(vec![]));
        assert_eq!(solve(&[vec![1], vec![1]], 1), None);
    }

    #[test]
    fn the_least_total_matches_every_assignment_tried() {
        // Every assignment of 3 rows to 4 columns, against the method, on costs from a fixed sequence.
        let mut seed = 7_i64;
        for _ in 0..50 {
            let costs: Vec<Vec<i64>> = (0..3)
                .map(|_| {
                    (0..4)
                        .map(|_| {
                            seed = (seed * 1_103_515_245 + 12_345) % 2_147_483_648;
                            seed % 97
                        })
                        .collect()
                })
                .collect();
            let taken = solve(&costs, 4).unwrap();
            let total = |t: &[usize]| t.iter().enumerate().map(|(r, &c)| costs[r][c]).sum::<i64>();
            let mut best = i64::MAX;
            for a in 0..4 {
                for b in (0..4).filter(|&b| b != a) {
                    for c in (0..4).filter(|&c| c != a && c != b) {
                        best = best.min(total(&[a, b, c]));
                    }
                }
            }
            assert_eq!(total(&taken), best, "{costs:?}");
            assert!(taken[0] != taken[1] && taken[1] != taken[2] && taken[0] != taken[2]);
        }
    }

    #[test]
    fn equal_costs_go_to_the_lower_column() {
        assert_eq!(solve(&[vec![4, 4, 4]], 3), Some(vec![0]));
        // Between equal chains the first found stays: the earlier row keeps the lower column.
        assert_eq!(solve(&[vec![3, 3], vec![3, 3]], 2), Some(vec![0, 1]));
        assert_eq!(solve(&[vec![2, 3, 1], vec![1, 1, 0]], 3), Some(vec![2, 0]));
    }

    #[test]
    fn every_charge_can_run_out() {
        // A meter that runs out at each step in turn, up to one that is enough.
        let costs = [vec![1, 3], vec![2, 10]];
        let mut ran_out = 0;
        for work in 0..40 {
            let mut meter = Budget { max_stitches: 0, max_work: work }.meter();
            match least_total(&costs, 2, &mut meter) {
                Err(Exhausted::Work) => ran_out += 1,
                Ok(taken) => {
                    assert_eq!(taken, Some(vec![1, 0]));
                    break;
                }
                Err(other) => panic!("{other}"),
            }
        }
        // Row 1 costs 3 and its move 1, row 2 twice 3 and its 2 moves: each of the 12 units can be the one short.
        assert_eq!(ran_out, 12);
    }

    #[test]
    fn threads_of_one_colour_take_their_columns_in_order() {
        let red = Rgb::new(200, 0, 0);
        let blue = Rgb::new(0, 0, 200);
        let costs = [vec![5, 1, 3], vec![5, 1, 3], vec![0, 9, 9]];
        let mut taken = vec![2, 1, 0];
        in_order(&mut taken, &costs, &[red, red, blue], &[0.0; 3]);
        assert_eq!(taken, [1, 2, 0]);
        // The one that sews more comes first.
        in_order(&mut taken, &costs, &[red, red, blue], &[0.1, 0.2, 0.7]);
        assert_eq!(taken, [2, 1, 0]);
        // Equal costs: the lower column first.
        let costs = [vec![2, 2], vec![2, 2]];
        let mut taken = vec![1, 0];
        in_order(&mut taken, &costs, &[red, red], &[0.0; 2]);
        assert_eq!(taken, [0, 1]);
    }

    #[test]
    fn a_difference_is_counted_in_millionths() {
        assert_eq!(cost(12.962_345_4), 12_962_345);
        assert_eq!(cost(0.000_000_4), 0);
        assert_eq!(cost(0.000_000_6), 1);
        assert_eq!(cost(-1.0), 0);
        assert_eq!(cost(f64::NAN), 0);
        assert_eq!(cost(5.0e3), 1_000_000_000);
    }

    #[test]
    fn places_past_the_end_are_left_alone() {
        let mut values = [1, 2];
        set(&mut values, 5, 9);
        assert_eq!((values, get(&values, 5), get(&values, 1)), ([1, 2], 0, 2));
    }
}
