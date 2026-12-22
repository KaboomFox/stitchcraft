//! A satin column's needle points, placed along its sections as Ink/Stitch places them
//! (`docs/src/design/algorithms/satin.md` › Top stitches).
//!
//! The stitches go across the column in pairs of needle points, one on each rail at the same fraction of
//! its section, and the column is sewn first rail, second rail, pair after pair. Each pair is meant to lie
//! the zigzag spacing from the one before it, measured across the column: at a right angle to the previous
//! pair, at whichever end is farther (the outside of a curve), or from the previous pair's first point when
//! that pair has no length.
//!
//! In each section, a pair is placed the spacing's share of the section's longer rail past the one before.
//! A pair that lands more than 5 % off the spacing moves: the step to it is scaled by how far off it is, at
//! most twice, and the first time no farther than the section's end. The first pair of a section after the
//! first is placed as far past the section's start as the previous pair is short of the spacing from it.
//! The column starts with a pair at its start, and ends with one at its end unless the last pair is within
//! 0.1 mm of it.
//!
//! A column may keep its spacing on the inside of a bend instead (`bend_open_percent`, `REQ-SAT-030`): a
//! pair then lies the spacing from the one before at the nearer end, or at the farther end at the spacing
//! times the opening, when that is farther. The outside opens by that much at most before the inside crowds.
//!
//! With random spacing, each step's spacing is drawn at random, at each section's start and after each
//! pair, and a pair moves to lie that spacing from the one before. Pairs are measured from each other as
//! the rails place them, and each is widened by pull compensation only as it goes into the column
//! (the `compensation` module).

use stitchcraft_core::units::MM_PER_SVG_PX;
use stitchcraft_core::{Exhausted, Meter, Point};

use crate::generators::satin::column::Section;
use crate::generators::satin::compensation::Processor;
use crate::generators::satin::split::fewest_parts;
use crate::normalize::along::Along;
use crate::normalize::stroke::distance_to_segment;

/// A pair of needle points across the column: the one on the first rail, then the one on the second.
pub(crate) type Pair = [Point; 2];

/// Lengths below this, in millimetres, count as none: a hundredth of a CSS pixel, as in Ink/Stitch.
const NO_LENGTH: f64 = 0.01 * MM_PER_SVG_PX;

/// How far off the spacing a pair may land, as a fraction of it, before it moves: the cap counts a point
/// as crowded within it (`REQ-AUTO-171`).
pub(crate) const OFF: f64 = 0.05;

/// How many times a pair moves at most.
const MOVES: u32 = 2;

/// The column ends with a pair at its end unless its last pair is closer to it than this, in millimetres.
const END: f64 = 0.1;

/// The pairs of needle points along `sections`, `spacing` millimetres apart, each step and each pair as
/// `processor` makes them, at a unit of `meter`'s work per point measured and per place a pair is tried at.
/// Their points must fit in `meter`'s stitches left, though none is spent: the column's stitches come of
/// them, or the lines its underlays and its needle's travel walk.
pub(crate) fn pairs(sections: &[Section], spacing: f64, processor: &mut Processor, meter: &mut Meter) -> Result<Vec<Pair>, Exhausted> {
    opened(sections, spacing, 1.0, processor, meter)
}

/// The pairs of needle points along `sections`, as [`pairs`] places them, but measured apart as [`gap`]
/// measures them with the opening `open`: 1 keeps the spacing at the farther end, and more keeps it at the
/// nearer end, the farther opening to `open` times the spacing at the most.
pub(crate) fn opened(sections: &[Section], spacing: f64, open: f64, processor: &mut Processor, meter: &mut Meter) -> Result<Vec<Pair>, Exhausted> {
    opened_as(sections, spacing, open, processor, &mut Vec::new(), meter)
}

/// [`opened`], and each pair as its rails are drawn, in `drawn`.
pub(crate) fn opened_as(
    sections: &[Section],
    spacing: f64,
    open: f64,
    processor: &mut Processor,
    drawn: &mut Vec<Pair>,
    meter: &mut Meter,
) -> Result<Vec<Pair>, Exhausted> {
    // Where a mitred corner's stitches turn round its outer edge they sew farther out than they are drawn, and so
    // farther apart: they are measured there.
    let gap = |pair: Pair, previous: Pair, processor: &Processor| {
        let open = if processor.bends(pair, previous) { 1.0 } else { open };
        let sewn = processor.turned(pair, previous).map_or(0.0, |[pair, previous]| gap(pair, previous, open));
        gap(pair, previous, open).max(sewn)
    };
    let mut pairs: Vec<Pair> = Vec::new();
    let mut last: Option<Pair> = None;
    for [first, second] in sections {
        let (a, b) = (Along::new(first, meter)?, Along::new(second, meter)?);
        let at = |fraction: f64| [a.point(fraction * a.length()), b.point(fraction * b.length())];
        let start = at(0.0);
        let mut previous = match last {
            Some(pair) => pair,
            None => {
                drawn.push(start);
                pairs.push(processor.widened(start));
                start
            }
        };
        let step = spacing / a.length().max(b.length()).max(NO_LENGTH);
        let mut times = processor.step();
        let mut ahead = (1.0 - (gap(start, previous, processor) / spacing).min(1.0)) * step * times;
        let (mut done, mut tries) = (0.0, 0);
        while done + ahead <= 1.0 {
            meter.charge(1)?;
            tries += 1;
            let pair = at(done + ahead);
            let (apart, wanted) = (gap(pair, previous, processor), spacing * times);
            if tries <= MOVES && apart > NO_LENGTH && ((wanted - apart) / wanted).abs() > OFF {
                ahead *= wanted / apart;
                if tries == 1 {
                    ahead = ahead.min(1.0 - done);
                }
                continue;
            }
            done += ahead;
            times = processor.step();
            ahead = step * times;
            tries = 0;
            previous = pair;
            meter.room(2 * (pairs.len() + 1))?;
            drawn.push(pair);
            pairs.push(processor.widened(pair));
        }
        last = Some(previous);
    }
    if let (Some(previous), Some(end)) = (last, sections.last().map(end_of))
        && gap(end, previous, processor) > END
    {
        drawn.push(end);
        pairs.push(processor.widened(end));
    }
    Ok(pairs)
}

/// How many places per zigzag spacing the even zigzag measures its column at.
const MEASURED_PER_SPACING: f64 = 8.0;

/// The pairs of an even zigzag along `sections` (`REQ-SAT-033`), each widened by `processor`: the whole
/// column divided into the fewest equal steps no longer than `spacing`, and a pair at every half step. The
/// column is measured as [`gap`] measures pairs apart with the opening `open`, across the column, between
/// pairs at [`MEASURED_PER_SPACING`] places per spacing along each section's longer rail, each rail's point at
/// the same fraction of its part of the section. A half step falls between 2 of those places, and its pair
/// lies at the fraction between theirs that its distance is of theirs: the rungs map the steps onto the rails
/// and divide nothing. The random spacing is drawn once. A unit of `meter`'s work per place measured and per
/// pair, and room for their points in its stitches left.
pub(crate) fn even(sections: &[Section], spacing: f64, open: f64, processor: &mut Processor, meter: &mut Meter) -> Result<Vec<Pair>, Exhausted> {
    // Each place: its section, its fraction there, its pair, and how far along the column it lies.
    let mut places: Vec<(usize, f64, f64)> = Vec::new();
    let mut rails = Vec::with_capacity(sections.len());
    let mut total = 0.0;
    let mut previous: Option<Pair> = None;
    for (k, [first, second]) in sections.iter().enumerate() {
        let (a, b) = (Along::new(first, meter)?, Along::new(second, meter)?);
        let count = fewest_parts(a.length().max(b.length()), spacing / MEASURED_PER_SPACING);
        for step in u32::from(k > 0)..=count {
            meter.charge(1)?;
            let fraction = f64::from(step) / f64::from(count);
            let pair = [a.point(fraction * a.length()), b.point(fraction * b.length())];
            total += previous.map_or(0.0, |before| gap(pair, before, open));
            places.push((k, fraction, total));
            previous = Some(pair);
        }
        rails.push((a, b));
    }
    let halves = fewest_parts(total, spacing * processor.step()).saturating_mul(2);
    let (mut pairs, mut place) = (Vec::new(), 0);
    for half in 0..=halves {
        meter.charge(1)?;
        meter.room(pairs.len() + 3)?;
        let at = total * f64::from(half) / f64::from(halves);
        while place + 2 < places.len() && places.get(place + 1).is_some_and(|&(_, _, along)| along < at) {
            place += 1;
        }
        let (Some(&(k, from, start)), Some(&(next_k, to, end))) = (places.get(place), places.get(place + 1)) else { break };
        let share = if end > start { ((at - start) / (end - start)).clamp(0.0, 1.0) } else { 1.0 };
        // A place that starts a section after the first ends the one before at its fraction 1.
        let (from, to) = if next_k == k { (from, to) } else { (0.0, to) };
        let Some((a, b)) = rails.get(next_k) else { break };
        let fraction = from + (to - from) * share;
        pairs.push(processor.widened([a.point(fraction * a.length()), b.point(fraction * b.length())]));
    }
    Ok(pairs)
}

/// Whether the column of `sections` is a ring: its last section ends where its first starts, on both rails.
pub(crate) fn ring(sections: &[Section]) -> bool {
    let (Some([first, second]), Some(last)) = (sections.first(), sections.last()) else { return false };
    let (Some(a), Some(b)) = (first.first(), second.first()) else { return false };
    let [c, d] = end_of(last);
    a.distance(c) < NO_LENGTH && b.distance(d) < NO_LENGTH
}

/// The needle points of an even zigzag whose pairs at every half step are `placed`, each on the other rail
/// from the one before. An open column starts on the first rail at its first pair and goes straight across
/// it, then takes the points of the pairs in turn, on the second rail at the even ones and the first at the
/// odd, and goes straight across its last pair back to the first rail. A `ring` has no ends to go straight
/// across: it starts on the first rail at its first pair and takes the first rail's points at the even
/// pairs, back to its start.
pub(crate) fn even_run(placed: &[Pair], ring: bool) -> Vec<Point> {
    let rail = |pair: &Pair, side: usize| if side.is_multiple_of(2) { pair[0] } else { pair[1] };
    if ring {
        return placed.iter().enumerate().map(|(k, pair)| rail(pair, k)).collect();
    }
    // The pairs are an odd count, every half step of a whole number of steps: the last one's point is the
    // second rail's, and the stitch straight across it ends on the first.
    let (Some([start, _]), Some([end, _])) = (placed.first(), placed.last()) else { return Vec::new() };
    let mut run = Vec::with_capacity(placed.len() + 2);
    run.push(*start);
    run.extend(placed.iter().enumerate().map(|(k, pair)| rail(pair, k + 1)));
    run.push(*end);
    run
}

/// A zigzag satin's pairs, made from the pairs it placed at half the zigzag spacing: one point of each in
/// turn, the first rail's of the first, the second rail's of the next, and on, each 2 in a row a pair from
/// the first rail to the second. A point left over at the end is left out, as in Ink/Stitch.
pub(crate) fn zigzag(placed: &[Pair]) -> Vec<Pair> {
    let (twos, _left_over) = placed.as_chunks::<2>();
    twos.iter().map(|&[[a, _], [_, b]]| [a, b]).collect()
}

/// The pair at the end of `section`: its rails' last points.
fn end_of([first, second]: &Section) -> Pair {
    [first.last().copied().unwrap_or(Point::ORIGIN), second.last().copied().unwrap_or(Point::ORIGIN)]
}

/// How far `pair` lies from `previous` across the column: at a right angle to `previous`, at whichever end
/// is farther, or from `previous`'s first point when `previous` has no length. With an opening `open` above
/// 1, the nearer end's distance, or the farther end's divided by `open` when that is more.
fn gap([a, b]: Pair, [c, d]: Pair, open: f64) -> f64 {
    let (x, y) = (d.x() - c.x(), d.y() - c.y());
    let length = c.distance(d);
    if length < NO_LENGTH {
        return distance_to_segment(c, a, b);
    }
    let across = |p: Point, q: Point| ((q.y() - p.y()) * x - (q.x() - p.x()) * y).abs() / length;
    let (one, two) = (across(a, c), across(b, d));
    one.min(two).max(one.max(two) / open)
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;
    use stitchcraft_core::rng::SplitMix64;
    use stitchcraft_params::ParamSet;

    use super::*;
    use crate::generators::pull::PullParams;
    use crate::generators::satin::SatinParams;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// The pairs along `sections`, `spacing` apart, with no compensation and no random variation.
    fn placed(sections: &[Section], spacing: f64) -> Vec<Pair> {
        let params = SatinParams::from_set(&ParamSet::new()).unwrap().params;
        let pull = PullParams::from_set(&ParamSet::new()).unwrap().params;
        let mut rng = SplitMix64::new(0);
        pairs(sections, spacing, &mut Processor::new(&params, &pull, &mut rng), &mut Budget::DEFAULT.meter()).unwrap()
    }

    #[test]
    fn pairs_must_fit_in_the_stitches_left_and_spend_none() {
        // A column 10 mm long at a spacing of 1 mm: 11 pairs, 22 needle points.
        let section = [vec![p(0.0, 0.0), p(10.0, 0.0)], vec![p(0.0, 4.0), p(10.0, 4.0)]];
        let laid = |stitches| {
            let mut meter = Budget { max_stitches: stitches, max_work: u64::MAX }.meter();
            let processor = &mut Processor::inset([0.0; 2], [0.0; 2]);
            pairs(std::slice::from_ref(&section), 1.0, processor, &mut meter).map(|pairs| (pairs.len(), meter.stitches_left()))
        };
        assert_eq!(laid(22), Ok((11, 22)));
        assert_eq!(laid(21), Err(Exhausted::Stitches));
    }

    #[test]
    fn pairs_are_apart_across_the_previous_pair_at_its_farther_end() {
        // The previous pair across x = 0; the next one 0.5 mm on at the top, 0.3 mm at the bottom.
        let previous = [p(0.0, 0.0), p(0.0, 4.0)];
        assert_eq!(gap([p(0.3, 0.0), p(0.5, 4.0)], previous, 1.0), 0.5);
        assert_eq!(gap([p(-0.7, 0.0), p(0.2, 4.0)], previous, 1.0), 0.7, "either way");
        // A previous pair of no length: the distance from its point to the new pair. Shorter than a
        // hundredth of a CSS pixel (0.0026 mm) is no length.
        assert_eq!(gap([p(3.0, -1.0), p(3.0, 1.0)], [p(0.0, 0.0), p(0.0, 0.0)], 1.0), 3.0);
        assert_eq!(gap([p(0.3, 0.0), p(0.3, 0.4)], [p(0.0, 0.0), p(0.002, 0.0)], 1.0), 0.3);
        assert_eq!(gap([p(0.3, 0.0), p(0.3, 0.4)], [p(0.0, 0.0), p(0.003, 0.0)], 1.0), 0.4);
        // Exactly a hundredth of a CSS pixel is a length, as in Ink/Stitch.
        assert!((gap([p(0.3, 0.0), p(0.3, 0.4)], [p(0.0, 0.0), p(NO_LENGTH, 0.0)], 1.0) - 0.4).abs() < 1e-12);
    }

    #[test]
    fn an_opened_bend_measures_its_pairs_apart_at_the_nearer_end_or_the_farther_end_opened() {
        // `REQ-SAT-030`: 0.3 mm at the nearer end, 0.5 mm at the farther.
        let (previous, pair) = ([p(0.0, 0.0), p(0.0, 4.0)], [p(0.3, 0.0), p(0.5, 4.0)]);
        assert!((gap(pair, previous, 1.25) - 0.4).abs() < 1e-12, "the farther end, opened by a quarter");
        assert!((gap(pair, previous, 2.0) - 0.3).abs() < 1e-12, "the nearer end");
        assert!((gap([p(0.5, 0.0), p(0.3, 4.0)], previous, 2.0) - 0.3).abs() < 1e-12, "either end");
        // A straight column's pairs lie as far apart at both ends, whatever the opening.
        let section = [vec![p(0.0, 0.0), p(1.0, 0.0)], vec![p(0.0, 4.0), p(1.0, 4.0)]];
        let laid = |open| opened(std::slice::from_ref(&section), 0.4, open, &mut Processor::inset([0.0; 2], [0.0; 2]), &mut Budget::DEFAULT.meter());
        assert_eq!(laid(1.25), laid(1.0));
    }

    // The next 3 cases sit exactly on a limit, where Ink/Stitch compares strictly. Their rails run along
    // the axes and meet the needle points at their own points, so the arithmetic is exact.

    #[test]
    fn a_pair_a_hundredth_of_a_css_pixel_from_the_previous_one_stays_where_it_lands() {
        // At a spacing of 10 mm the next pair lands on the rails' ends. The first rail runs along the
        // start pair's line and the second runs exactly a hundredth of a CSS pixel across it, too near
        // to scale the step by.
        let section = [vec![p(0.0, 0.0), p(0.0, -10.0)], vec![p(0.0, 4.0), p(NO_LENGTH, 4.0)]];
        let sewn = placed(&[section], 10.0);
        assert_eq!(sewn, [[p(0.0, 0.0), p(0.0, 4.0)], [p(0.0, -10.0), p(NO_LENGTH, 4.0)]]);
    }

    #[test]
    fn a_pair_exactly_5_percent_off_the_spacing_stays_where_it_lands() {
        // Halfway, the first rail has run 20 mm along the start pair's line and the second 19 mm across
        // it: 5 % short of the 20 mm spacing.
        let section = [vec![p(0.0, 0.0), p(0.0, -20.0), p(0.0, -40.0)], vec![p(0.0, 4.0), p(19.0, 4.0), p(38.0, 4.0)]];
        let sewn = placed(&[section], 20.0);
        assert_eq!(sewn.get(1), Some(&[p(0.0, -20.0), p(19.0, 4.0)]), "{sewn:?}");
    }

    #[test]
    fn a_column_ending_exactly_0_1_mm_past_its_last_pair_gets_no_end_pair() {
        let section = [vec![p(0.0, 0.0), p(0.1, 0.0)], vec![p(0.0, 4.0), p(0.1, 4.0)]];
        let sewn = placed(&[section], 0.4);
        assert_eq!(sewn, [[p(0.0, 0.0), p(0.0, 4.0)]], "the start pair, with the end exactly 0.1 mm on");
    }

    #[test]
    fn a_straight_column_is_sewn_at_the_spacing_and_ends_at_its_end() {
        let section = [vec![p(0.0, 0.0), p(1.0, 0.0)], vec![p(0.0, 4.0), p(1.0, 4.0)]];
        let sewn = placed(&[section], 0.4);
        let x: Vec<f64> = sewn.iter().map(|[a, _]| a.x()).collect();
        assert_eq!(x.len(), 4, "{x:?}");
        assert!((x[1] - 0.4).abs() < 1e-12 && (x[2] - 0.8).abs() < 1e-12, "{x:?}");
        assert_eq!((x[0], x[3]), (0.0, 1.0), "the start, and the end 0.2 mm on");
        assert!(sewn.iter().all(|[a, b]| a.x() == b.x()), "straight across");
    }

    #[test]
    fn a_column_ending_within_0_1_mm_of_its_last_pair_gets_no_end_pair() {
        let section = [vec![p(0.0, 0.0), p(0.85, 0.0)], vec![p(0.0, 4.0), p(0.85, 4.0)]];
        let sewn = placed(&[section], 0.4);
        assert_eq!(sewn.len(), 3, "0, 0.4 and 0.8, and the end 0.05 mm past the last: {sewn:?}");
        assert!(placed(&[], 0.4).is_empty());
    }

    /// The even zigzag's pairs along `sections`, `spacing` apart, with no compensation and nothing random.
    fn evenly(sections: &[Section], spacing: f64) -> Vec<Pair> {
        even(sections, spacing, 1.0, &mut Processor::inset([0.0; 2], [0.0; 2]), &mut Budget::DEFAULT.meter()).unwrap()
    }

    /// A section of 2 arcs about the origin, `radii` [outer, inner], from the x axis through `angle` radians,
    /// each a polyline of 4,000 sides.
    fn arc(radii: [f64; 2], angle: f64) -> Section {
        radii.map(|radius| {
            (0..=4000)
                .map(|k| {
                    let (sin, cos) = stitchcraft_core::math::sin_cos(angle * f64::from(k) / 4000.0);
                    p(radius * cos, radius * sin)
                })
                .collect()
        })
    }

    #[test]
    fn req_sat_033_a_curve_is_measured_8_times_a_spacing_along_its_farther_rail() {
        // An outer rail of radius 10 mm through 39.004 spacings of 0.4 mm: measured across, between pairs
        // 0.05 mm apart, it is 39.0038 spacings, 40 steps and 81 pairs. Measured at every spacing, the
        // chords would make it 38.994, 39 steps.
        let pairs = evenly(&[arc([10.0, 8.0], 39.004 * 0.4 / 10.0)], 0.4);
        assert_eq!(pairs.len(), 81);
    }

    #[test]
    fn req_sat_033_a_random_spacing_is_drawn_once_and_scales_the_step() {
        let set: ParamSet = [("random_zigzag_spacing_percent", "50")].into_iter().collect();
        let params = SatinParams::from_set(&set).unwrap().params;
        let pull = PullParams::from_set(&ParamSet::new()).unwrap().params;
        let section = [vec![p(0.0, 0.0), p(10.0, 0.0)], vec![p(0.0, 2.0), p(10.0, 2.0)]];
        let (mut first, mut second) = (SplitMix64::new(7), SplitMix64::new(7));
        let step = Processor::new(&params, &pull, &mut first).step();
        assert!((step - 1.0).abs() > 0.1, "a draw far from 1: {step}");
        let pairs = even(&[section], 0.4, 1.0, &mut Processor::new(&params, &pull, &mut second), &mut Budget::DEFAULT.meter()).unwrap();
        let steps = (10.0 / (0.4 * step)).ceil();
        assert_eq!(pairs.len() as f64, 2.0 * steps + 1.0, "a step of {step} spacings");
    }

    #[test]
    fn req_sat_033_the_pairs_must_fit_in_the_stitches_left_and_spend_none() {
        // 1 mm at 0.4 mm: 3 steps, 7 pairs, and 9 needle points with the 2 straight across the ends.
        let section = [vec![p(0.0, 0.0), p(1.0, 0.0)], vec![p(0.0, 2.0), p(1.0, 2.0)]];
        let laid = |stitches| {
            let mut meter = Budget { max_stitches: stitches, max_work: u64::MAX }.meter();
            let processor = &mut Processor::inset([0.0; 2], [0.0; 2]);
            even(std::slice::from_ref(&section), 0.4, 1.0, processor, &mut meter).map(|pairs| (pairs.len(), meter.stitches_left()))
        };
        assert_eq!(laid(9), Ok((7, 9)));
        assert_eq!(laid(8), Err(Exhausted::Stitches));
    }

    #[test]
    fn req_sat_033_every_column_ends_with_a_pair_on_its_rails_ends() {
        // Columns 0.01 to 20 mm long: the last half step lands on the ends, even where multiplying the
        // length by the count of half steps and dividing by it again comes out a hair longer.
        for hundredths in 1..=2000 {
            let length = f64::from(hundredths) / 100.0;
            let section = [vec![p(0.0, 0.0), p(length, 0.0)], vec![p(0.0, 2.0), p(length, 2.0)]];
            let pairs = evenly(&[section], 0.4);
            let [a, b] = pairs.last().copied().unwrap();
            assert!(pairs.len() % 2 == 1 && a.distance(p(length, 0.0)) < 1e-9 && b.distance(p(length, 2.0)) < 1e-9, "{length}: {pairs:?}");
        }
    }

    #[test]
    fn req_sat_033_pairs_that_slide_along_their_own_line_add_no_length_and_stay_on_the_rails() {
        // The rails run along the pairs' own line: the column is no length across, and its 3 pairs lie on
        // the rails.
        let section = [vec![p(0.0, 0.0), p(0.0, 1.0)], vec![p(0.0, 2.0), p(0.0, 3.0)]];
        // Each half step falls on the first place measured, a 20th of the rails, 0.05 mm along them.
        let pairs = evenly(&[section], 0.4);
        assert_eq!(pairs, [[p(0.0, 0.05), p(0.0, 2.05)]; 3]);
    }

    #[test]
    fn req_sat_033_a_ring_ends_where_it_starts_on_both_rails() {
        let section =
            |a_end: Point, b_end: Point| [vec![p(0.0, 0.0), p(5.0, 0.0), p(5.0, 5.0), a_end], vec![p(0.0, 2.0), p(3.0, 2.0), p(3.0, 3.0), b_end]];
        assert!(ring(&[section(p(0.0, 0.0), p(0.0, 2.0))]));
        assert!(!ring(&[section(p(0.0, 0.0), p(1.0, 2.0))]), "the first rail alone closes");
        assert!(!ring(&[section(p(1.0, 0.0), p(0.0, 2.0))]), "the second rail alone closes");
        // A hundredth of a CSS pixel apart is apart, on either rail.
        assert!(!ring(&[section(p(NO_LENGTH, 0.0), p(0.0, 2.0))]));
        assert!(!ring(&[section(p(0.0, 0.0), p(NO_LENGTH, 2.0))]));
        assert!(ring(&[section(p(NO_LENGTH * 0.99, 0.0), p(NO_LENGTH * 0.99, 2.0))]));
        assert!(!ring(&[]));
    }

    /// The pairs round a corner's outer edge, a quarter circle of 1 mm about (0, 0), each from the centre's end of a
    /// divider, 0.3 mm short of it, `spacing` 0.4 mm apart, with 0.4 mm of pull compensation and `mitred_corners`.
    fn round_an_edge(mitred: &str) -> Vec<Pair> {
        let set: ParamSet = [("pull_compensation_mm", "0.4"), (crate::generators::satin::MITRED_CORNERS, mitred)].into_iter().collect();
        let (params, pull) = (SatinParams::from_set(&set).unwrap().params, PullParams::from_set(&set).unwrap().params);
        let edge: Vec<Point> = (0..=30).map(|k| stitchcraft_core::math::sin_cos(f64::from(k) * 0.05)).map(|(s, c)| p(c, s)).collect();
        let hub: Vec<Point> = edge.iter().map(|q| p(0.7 * q.x(), 0.7 * q.y())).collect();
        let mut rng = SplitMix64::new(0);
        pairs(&[[edge, hub]], 0.4, &mut Processor::new(&params, &pull, &mut rng), &mut Budget::DEFAULT.meter()).unwrap()
    }

    #[test]
    fn req_sat_035_pairs_turning_round_a_corner_are_spaced_where_they_sew() {
        // As sewn, the outer points lie 0.4 mm of compensation farther out than drawn.
        let widest = |pairs: &[Pair]| pairs.windows(2).map(|two| two[0][0].distance(two[1][0])).fold(0.0, f64::max);
        let (plain, sharp, round) = (round_an_edge("none"), round_an_edge("sharp"), round_an_edge("round"));
        assert_eq!(plain, sharp);
        assert!(widest(&plain) > 0.5 && widest(&round) < 0.47, "{} and {}", widest(&plain), widest(&round));
        assert!(round.len() > plain.len());
    }

    #[test]
    fn req_sat_035_a_straight_column_sews_the_same_with_mitred_corners_as_without() {
        let sewn = |mitred: &str| {
            let set: ParamSet = [("pull_compensation_mm", "0.4"), (crate::generators::satin::MITRED_CORNERS, mitred)].into_iter().collect();
            let (params, pull) = (SatinParams::from_set(&set).unwrap().params, PullParams::from_set(&set).unwrap().params);
            let mut rng = SplitMix64::new(0);
            let section = [vec![p(0.0, 0.0), p(20.0, 0.0)], vec![p(0.0, 3.0), p(20.0, 4.0)]];
            pairs(&[section], 0.4, &mut Processor::new(&params, &pull, &mut rng), &mut Budget::DEFAULT.meter()).unwrap()
        };
        assert_eq!(sewn("round"), sewn("none"));
    }
}
