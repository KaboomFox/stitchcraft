//! Which of many bounds cover others: the bounds in groups that lie together, so that a search looks into few of them.
//!
//! **Why.** The edges of a region are cut into faces, and each ring that bounds none lies in the smallest face round it
//! (`arrange`). A traced picture's ground has thousands of both. Compared each with each, they took a fifth of the time that
//! a detailed patch took to plan.
//!
//! **How.** The bounds are sorted by their middles along x into strips, and each strip along y into groups of [`GROUP`].
//! A group whose own bounds don't cover what is sought holds none that does.

use super::geom::Envelope;

/// How many bounds a group holds: few enough to look through, and enough that there are few groups.
const GROUP: usize = 16;

/// Bounds, each with its number, in groups.
pub(super) struct Boxes(Vec<(Envelope, Vec<(usize, Envelope)>)>);

impl Boxes {
    /// `bounds`, each by its number.
    pub(super) fn of(bounds: impl Iterator<Item = (usize, Envelope)>) -> Boxes {
        let mut all: Vec<(usize, Envelope)> = bounds.collect();
        let strip = (all.len() * GROUP).isqrt().max(GROUP);
        all.sort_by(|(_, a), (_, b)| (a.min_x + a.max_x).total_cmp(&(b.min_x + b.max_x)));
        let mut groups = Vec::with_capacity(all.len().div_ceil(GROUP));
        for strip in all.chunks_mut(strip) {
            strip.sort_by(|(_, a), (_, b)| (a.min_y + a.max_y).total_cmp(&(b.min_y + b.max_y)));
            for group in strip.chunks(GROUP) {
                let Some(round) = group.iter().map(|&(_, one)| one).reduce(|a, b| a.with(&b)) else { continue };
                groups.push((round, group.to_vec()));
            }
        }
        Boxes(groups)
    }

    /// The numbers of the bounds that cover `inner`, the least first.
    pub(super) fn covering(&self, inner: &Envelope) -> Vec<usize> {
        let groups = self.0.iter().filter(|(round, _)| round.covers(inner));
        let mut found: Vec<usize> = groups.flat_map(|(_, group)| group).filter(|(_, one)| one.covers(inner)).map(|&(number, _)| number).collect();
        found.sort_unstable();
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_finds_the_bounds_that_comparing_each_would() {
        // Boxes of many sizes, scattered by a fixed rule, some of them alike and some a point.
        let box_at = |k: u32| {
            let at = |by: u32, of: u32| f64::from(k.wrapping_mul(by) % of) / 10.0;
            let (x, y, w, h) = (at(7_919, 1_000), at(104_729, 1_000), at(31, if k.is_multiple_of(9) { 900 } else { 40 }), at(17, 60));
            Envelope { min_x: x, min_y: y, max_x: x + w, max_y: y + h }
        };
        for count in [0, 1, 15, 16, 17, 300, 1_500] {
            let all: Vec<Envelope> = (0..count).map(box_at).collect();
            let boxes = Boxes::of(all.iter().copied().enumerate());
            let mut found = 0;
            for inner in (0..400).map(|k| box_at(k * 3 + 1)).chain(all.first().copied()) {
                let each: Vec<usize> = (0..all.len()).filter(|&k| all[k].covers(&inner)).collect();
                found += each.len();
                assert_eq!(boxes.covering(&inner), each, "{count}");
            }
            assert!(count < 15 || found > 0, "{count}");
        }
    }

    #[test]
    fn a_search_looks_into_few_groups() {
        // 1,600 boxes side by side in a square: one lies in the group that holds it, and in none beside it.
        let all = (0..1_600_u32).map(|k| (f64::from(k % 40), f64::from(k / 40))).map(|(x, y)| Envelope {
            min_x: x,
            min_y: y,
            max_x: x + 0.9,
            max_y: y + 0.9,
        });
        let boxes = Boxes::of(all.enumerate());
        assert_eq!(boxes.0.len(), 100);
        let inner = Envelope { min_x: 20.4, min_y: 20.4, max_x: 20.5, max_y: 20.5 };
        assert_eq!(boxes.covering(&inner), [820]);
        assert_eq!(boxes.0.iter().filter(|(round, _)| round.covers(&inner)).count(), 1);
    }
}
