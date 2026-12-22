//! What makes up for the fabric, and what varies at random (`docs/src/design/algorithms/satin.md` ›
//! Compensation).
//!
//! Thread under tension pulls the fabric in across a satin column, so a column sews narrower than it is
//! drawn, and the stitches push the fabric out at the column's ends. **Pull compensation** moves both ends
//! of every stitch outward along the stitch: by `pull_compensation_mm`, plus `pull_compensation_percent`
//! of the stitch's width, with one value for both sides or one for each. Negative values move them inward,
//! and two ends that would cross meet instead, where their moves divide the stitch. A stitch whose ends are
//! one point has no direction to move them in and stays as it is. A tatami fill lengthens its rows with
//! the same move (`generators::pull`). **Push compensation** takes
//! `push_compensation_mm` off each rail at the column's start and end, before the rails are cut into
//! sections, or adds it along the rail's first or last segment where it is negative. A rail that taking it
//! off would leave shorter than half a CSS pixel keeps its length (`SC-W0211`), as in Ink/Stitch.
//!
//! **Points** (`REQ-SAT-032`). An end whose rails meet, closer together than the shortest stitch, is a point.
//! Pull compensation moves every pair's ends out by the same amount whatever its width, so a column that
//! narrows to a point ends in a bar twice the compensation wide, with one stitch out to the point. Within
//! `point_taper_mm` of a point, a pair keeps the share of its pull compensation, in millimetres and in
//! percent, that its middle's distance from the point is of that length: none at the point, all of it from
//! that length on. The random share is drawn as before, so the draws stay as they were.
//!
//! **Random variation** comes from the element's generator. On each side, a stitch's share of the width
//! is drawn between `pull_compensation_percent` less `random_width_decrease_percent` and plus
//! `random_width_increase_percent`. Each step to the next stitch is drawn between the zigzag spacing less
//! and plus `random_zigzag_spacing_percent` of it, and never below a hundredth of it. As in Ink/Stitch, the
//! spacing is drawn at each section's start and after each stitch, and the widths with each stitch, so
//! turning one kind of variation on leaves the other's draws as they were.
//!
//! **Underlays** place their pairs the same way, moved in by their insets as by negative pull
//! compensation, and draw nothing at random, as in Ink/Stitch. Turning an underlay on leaves the top
//! stitches' draws as they were.

use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::units::MM_PER_SVG_PX;
use stitchcraft_core::{Exhausted, Meter, Point};

use crate::generators::pull::{PullParams, SAME_POINT, away, offset};
use crate::generators::satin::{ROUND_OUTSIDE, SatinParams};
use crate::generators::satin::column::Section;
use crate::generators::satin::pairs::Pair;
use crate::normalize::along::Along;

/// A rail keeps its length when push compensation would leave less of it than this, in millimetres: half
/// a CSS pixel, as in Ink/Stitch.
const SHORTEST_PUSHED: f64 = 0.5 * MM_PER_SVG_PX;

/// The shortest a step between stitches gets at random, as a multiple of the zigzag spacing.
const SHORTEST_STEP: f64 = 0.01;

/// What happens to each pair of needle points as it is placed, and to the steps between them, as a satin
/// column's parameters say: the pairs widened by pull compensation, with a share drawn at random, and the
/// steps drawn at random around the zigzag spacing. An underlay's pairs are moved in by its insets, with
/// nothing drawn.
pub(crate) struct Processor<'r> {
    /// Pull compensation on each side, in millimetres.
    pull: [f64; 2],
    /// The least share of a stitch's width each side moves out by: pull compensation less the random
    /// decrease, as fractions.
    least: [f64; 2],
    /// How much more than `least` each side may move out by at random, as a fraction of the width.
    range: [f64; 2],
    /// How far a step may be from the zigzag spacing at random, either way, as a fraction of it.
    jitter: f64,
    /// The element's generator; `None` for an underlay, which draws nothing.
    rng: Option<&'r mut SplitMix64>,
    /// The share of the width each side moves out by for pull compensation alone, as fractions: the part of
    /// `least` that a point's taper scales.
    percent: [f64; 2],
    /// The column's points, each with the length over which its pull compensation tapers.
    points: Vec<(Point, f64)>,
    /// Whether pairs that turn round a corner are measured apart as they sew (`REQ-SAT-035`).
    as_sewn: bool,
    always: bool,
}

impl<'r> Processor<'r> {
    /// The cosine of 15°: pairs that turn by less from the one before are measured apart as they are drawn.
    const TURNED: f64 = 0.965_925_826_289_068_3;

    /// The processor a satin column's `params` and `pull` compensation describe, drawing from `rng`.
    pub(crate) fn new(params: &SatinParams, pull: &PullParams, rng: &'r mut SplitMix64) -> Processor<'r> {
        let fraction = |[a, b]: [f64; 2]| [a / 100.0, b / 100.0];
        let ([pull_a, pull_b], [decrease_a, decrease_b], [increase_a, increase_b]) = (
            fraction(pull.pull_compensation_percent),
            fraction(params.random_width_decrease_percent),
            fraction(params.random_width_increase_percent),
        );
        Processor {
            pull: pull.pull_compensation_mm.map(|mm| mm.get()),
            least: [pull_a - decrease_a, pull_b - decrease_b],
            range: [decrease_a + increase_a, decrease_b + increase_b],
            jitter: params.random_zigzag_spacing_percent / 100.0,
            rng: Some(rng),
            percent: [pull_a, pull_b],
            points: Vec::new(),
            as_sewn: params.mitred_corners == ROUND_OUTSIDE,
            always: false,
        }
    }

    /// This processor with the points of the column along `sections` that its `point_taper_mm` tapers: its
    /// start and its end where the rails' points lie closer together than `shortest`, the element's shortest
    /// stitch, and the taper there is more than 0.
    pub(crate) fn pointed(mut self, sections: &[Section], params: &SatinParams, shortest: f64) -> Processor<'r> {
        let [start, end] = params.point_taper_mm.map(|mm| mm.get());
        let first = sections.first().and_then(|[a, b]| Some((*a.first()?, *b.first()?)));
        let last = sections.last().and_then(|[a, b]| Some((*a.last()?, *b.last()?)));
        for (ends, taper) in [(first, start), (last, end)] {
            // A taper of 0 is no taper: the point keeps its whole compensation, as Ink/Stitch sews it.
            if let Some((a, b)) = ends
                && taper.is_normal()
                && a.distance(b) < shortest
            {
                self.points.push((a.lerp(b, 0.5), taper));
            }
        }
        self
    }

    /// The processor of an underlay inset by `mm` millimetres plus `share` of the width on each side, which
    /// draws nothing: each step is the spacing, and each pair is moved in as negative pull compensation
    /// moves it.
    pub(crate) fn inset(mm: [f64; 2], share: [f64; 2]) -> Processor<'static> {
        Processor {
            pull: mm.map(|mm| -mm),
            least: share.map(|share| -share),
            range: [0.0; 2],
            jitter: 0.0,
            rng: None,
            percent: [0.0; 2],
            points: Vec::new(),
            as_sewn: false,
            always: false,
        }
    }

    /// The next step to a stitch, as a multiple of the zigzag spacing.
    pub(crate) fn step(&mut self) -> f64 {
        let Some(rng) = self.rng.as_deref_mut() else { return 1.0 };
        (1.0 + (rng.next_f64() - 0.5) * 2.0 * self.jitter).max(SHORTEST_STEP)
    }

    /// `pair` widened by pull compensation, with each side's random share drawn, and the pull compensation
    /// tapered near a point.
    pub(crate) fn widened(&mut self, pair: Pair) -> Pair {
        let ([least_a, least_b], [range_a, range_b]) = (self.least, self.range);
        let shares = match self.rng.as_deref_mut() {
            Some(rng) => {
                let share_a = least_a + rng.next_f64() * range_a;
                [share_a, least_b + rng.next_f64() * range_b]
            }
            None => self.least,
        };
        // Away from every point `kept` is 1, and the pair is widened by the whole compensation.
        let kept = self.kept(pair);
        let ([pull_a, pull_b], [percent_a, percent_b], [share_a, share_b]) = (self.pull, self.percent, shares);
        let lost = 1.0 - kept;
        offset(pair, [pull_a * kept, pull_b * kept], [share_a - percent_a * lost, share_b - percent_b * lost])
    }

    /// EXPERIMENT (x/border-tips): every pair is measured as it sews.
    pub(crate) fn always_as_sewn(&mut self) {
        self.always = true;
    }

    /// EXPERIMENT (x/border-tips): how far the outside of `pair` may open: not at all in a bend, and in a turn round a corner
    /// as `SC_X_TURN_OPEN` says.
    pub(crate) fn open(&self, pair: Pair, previous: Pair, open: f64) -> f64 {
        let way = |[a, b]: Pair| (b.x() - a.x(), b.y() - a.y());
        let ((ux, uy), (vx, vy)) = (way(pair), way(previous));
        if !self.always {
            open
        } else if ux * vx + uy * vy >= Self::TURNED * pair[0].distance(pair[1]) * previous[0].distance(previous[1]) {
            1.0
        } else {
            crate::generators::satin::tips::number("SC_X_TURN_OPEN", 1.0)
        }
    }

    /// `pair` and the one before it as they are measured apart where they turn round a mitred corner: widened by
    /// pull compensation alone, nothing drawn. `None` elsewhere.
    pub(crate) fn turned(&self, pair: Pair, previous: Pair) -> Option<[Pair; 2]> {
        let way = |[a, b]: Pair| (b.x() - a.x(), b.y() - a.y());
        let ((ux, uy), (vx, vy)) = (way(pair), way(previous));
        let lengths = pair[0].distance(pair[1]) * previous[0].distance(previous[1]);
        (self.always || self.as_sewn && ux * vx + uy * vy < Self::TURNED * lengths).then(|| {
            [pair, previous].map(|pair| {
                let kept = self.kept(pair);
                offset(pair, self.pull.map(|pull| pull * kept), self.percent.map(|percent| percent * kept))
            })
        })
    }

    /// The share of its pull compensation `pair` keeps: its middle's distance from the nearest point over
    /// that point's taper, 1 at the most.
    fn kept(&self, [a, b]: Pair) -> f64 {
        let middle = a.lerp(b, 0.5);
        self.points.iter().map(|&(point, taper)| (point.distance(middle) / taper).min(1.0)).fold(1.0, f64::min)
    }
}

/// Which ends of a column push compensation of `push` millimetres, at its start and its end, lengthens: those
/// where it is negative.
pub(crate) fn lengthened(push: [f64; 2]) -> [bool; 2] {
    push.map(|mm| mm < 0.0)
}

/// `rail` with push compensation, `start` millimetres off its start and `end` off its end, or added along
/// its first or last segment where negative, and whether taking it off would have left less than half a
/// CSS pixel of the rail, which then keeps its length. Measuring the rail costs `meter` a unit of work
/// per point.
pub(crate) fn pushed(rail: &[Point], [start, end]: [f64; 2], meter: &mut Meter) -> Result<(Vec<Point>, bool), Exhausted> {
    let mut points = rail.to_vec();
    let [longer_before, longer_after] = lengthened([start, end]);
    if longer_before && let Some(before) = beyond(points.iter(), -start) {
        points.insert(0, before);
    }
    if longer_after && let Some(after) = beyond(points.iter().rev(), -end) {
        points.push(after);
    }
    let (start, end) = (start.max(0.0), end.max(0.0));
    if start <= 0.0 && end <= 0.0 {
        return Ok((points, false));
    }
    let along = Along::new(&points, meter)?;
    let length = along.length();
    if start + end >= length - SHORTEST_PUSHED {
        return Ok((points, true));
    }
    Ok((along.part(start, length - end), false))
}

/// The point `by` millimetres beyond the first of `points`, straight on from the first other point after
/// it: `None` when they are all one point.
fn beyond<'p>(mut points: impl Iterator<Item = &'p Point>, by: f64) -> Option<Point> {
    let first = *points.next()?;
    let next = points.find(|p| p.distance(first) >= SAME_POINT)?;
    Some(away(first, *next, by / first.distance(*next)))
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    fn near(a: Point, b: Point) -> bool {
        a.distance(b) < 1e-12
    }

    /// Whether `pushed` gave the points `want`, to within rounding, and `kept` as whether the rail kept
    /// its length.
    fn gives(pushed: (Vec<Point>, bool), want: &[(f64, f64)], kept: bool) -> bool {
        let (points, kept_length) = pushed;
        kept_length == kept && points.len() == want.len() && points.iter().zip(want).all(|(point, &(x, y))| near(*point, p(x, y)))
    }

    #[test]
    fn push_compensation_takes_off_or_adds_at_each_end() {
        let rail = [p(0.0, 0.0), p(4.0, 0.0), p(10.0, 0.0)];
        let meter = &mut Budget::DEFAULT.meter();
        assert_eq!(pushed(&rail, [0.0, 0.0], meter).unwrap(), (rail.to_vec(), false));
        assert!(gives(pushed(&rail, [1.0, 2.0], meter).unwrap(), &[(1.0, 0.0), (4.0, 0.0), (8.0, 0.0)], false));
        assert!(gives(pushed(&rail, [-1.0, -2.0], meter).unwrap(), &[(-1.0, 0.0), (0.0, 0.0), (4.0, 0.0), (10.0, 0.0), (12.0, 0.0)], false));
        // Added on at one end and taken off at the other.
        assert!(gives(pushed(&rail, [-1.0, 1.0], meter).unwrap(), &[(-1.0, 0.0), (0.0, 0.0), (4.0, 0.0), (9.0, 0.0)], false));
    }

    #[test]
    fn a_rail_is_lengthened_along_its_end_segments() {
        // A bent rail, and a first segment of no length, whose direction is the next point's.
        let rail = [p(0.0, 0.0), p(0.0, 0.0), p(3.0, 4.0), p(10.0, 4.0)];
        let (points, _) = pushed(&rail, [-5.0, -1.0], &mut Budget::DEFAULT.meter()).unwrap();
        assert!(near(points[0], p(-3.0, -4.0)) && near(points[points.len() - 1], p(11.0, 4.0)), "{points:?}");
        // A rail of one point has no direction to lengthen it in.
        let dot = [p(1.0, 1.0), p(1.0, 1.0)];
        assert_eq!(pushed(&dot, [-1.0, -1.0], &mut Budget::DEFAULT.meter()).unwrap(), (dot.to_vec(), false));
    }

    #[test]
    fn a_rail_keeps_its_length_when_little_would_be_left() {
        let rail = [p(0.0, 0.0), p(1.0, 0.0)];
        let meter = &mut Budget::DEFAULT.meter();
        // 1 mm long: taking off 0.9 leaves 0.1 mm, less than half a CSS pixel (0.13 mm).
        assert_eq!(pushed(&rail, [0.5, 0.4], meter).unwrap(), (rail.to_vec(), true));
        assert!(gives(pushed(&rail, [0.4, 0.4], meter).unwrap(), &[(0.4, 0.0), (0.6, 0.0)], false));
        // Lengthening still applies.
        assert!(gives(pushed(&rail, [-1.0, 1.9], meter).unwrap(), &[(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0)], true));
    }

    #[test]
    fn random_steps_and_shares_fill_their_ranges() {
        let mut rng = SplitMix64::new(7);
        let mut processor = Processor {
            pull: [0.0, 0.0],
            least: [0.1, -0.2],
            range: [0.2, 0.0],
            jitter: 0.25,
            rng: Some(&mut rng),
            percent: [0.0; 2],
            points: Vec::new(),
            as_sewn: false,
            always: false,
        };
        let (mut steps, mut sides) = (Vec::new(), Vec::new());
        for _ in 0..1000 {
            steps.push(processor.step());
            let [a, b] = processor.widened([p(0.0, 0.0), p(0.0, 10.0)]);
            assert!(near(b, p(0.0, 8.0)), "{b:?}");
            sides.push(a.y());
        }
        // Steps from 0.75 to 1.25 of the spacing, and the first side 1 to 3 mm out, each range reached
        // to within 1 % at both ends.
        let range = |values: &[f64]| values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
        let ((least, most), (outmost, inmost)) = (range(&steps), range(&sides));
        assert!((0.75..0.755).contains(&least) && (1.245..=1.25).contains(&most), "{least} {most}");
        assert!((-3.0..-2.98).contains(&outmost) && (-1.02..=-1.0).contains(&inmost), "{outmost} {inmost}");
        // A step never gets shorter than a hundredth of the spacing.
        let mut rng = SplitMix64::new(7);
        let mut wild = Processor {
            pull: [0.0, 0.0],
            least: [0.0, 0.0],
            range: [0.0, 0.0],
            jitter: 5.0,
            rng: Some(&mut rng),
            percent: [0.0; 2],
            points: Vec::new(),
            as_sewn: false,
            always: false,
        };
        let steps: Vec<f64> = (0..100).map(|_| wild.step()).collect();
        assert!(steps.iter().all(|step| *step >= SHORTEST_STEP) && steps.contains(&SHORTEST_STEP), "{steps:?}");
    }

    #[test]
    fn an_underlay_s_pairs_move_in_by_its_insets_and_its_steps_are_the_spacing() {
        let mut inset = Processor::inset([0.5, 1.0], [0.1, 0.0]);
        assert_eq!((inset.step(), inset.step()), (1.0, 1.0));
        // 0.5 mm plus a tenth of the 10 mm width in from the first end, and 1 mm from the second.
        let [a, b] = inset.widened([p(0.0, 0.0), p(0.0, 10.0)]);
        assert!(near(a, p(0.0, 1.5)) && near(b, p(0.0, 9.0)), "{a:?} {b:?}");
    }

    #[test]
    fn a_roll_maps_to_a_step_and_to_shares_as_in_ink_stitch() {
        // The rolls the processor takes, in order: one for a step, then one for each side of a pair.
        let mut rolls = SplitMix64::new(3);
        let (step_roll, roll_a, roll_b) = (rolls.next_f64(), rolls.next_f64(), rolls.next_f64());
        let mut rng = SplitMix64::new(3);
        let mut processor = Processor {
            pull: [0.0, 0.0],
            least: [0.1, 0.2],
            range: [0.3, 0.4],
            jitter: 0.25,
            rng: Some(&mut rng),
            percent: [0.0; 2],
            points: Vec::new(),
            as_sewn: false,
            always: false,
        };
        assert_eq!(processor.step(), 1.0 + (step_roll - 0.5) * 2.0 * 0.25);
        let [a, b] = processor.widened([p(0.0, 0.0), p(0.0, 10.0)]);
        assert!((a.y() + 10.0 * (0.1 + roll_a * 0.3)).abs() < 1e-12, "{a:?}");
        assert!((b.y() - 10.0 - 10.0 * (0.2 + roll_b * 0.4)).abs() < 1e-12, "{b:?}");
    }

    /// A processor of `settings`, with the points of a column whose rails run from x = 0 to x = 10, 2 mm apart
    /// at x = 0 and `end` mm apart at x = 10, and `shortest` the element's shortest stitch.
    fn tapered<'r>(settings: &[(&str, &str)], end: f64, shortest: f64, rng: &'r mut SplitMix64) -> Processor<'r> {
        let set: stitchcraft_params::ParamSet = settings.iter().copied().collect();
        let (params, pull) = (SatinParams::from_set(&set).unwrap().params, PullParams::from_set(&set).unwrap().params);
        let sections = [[vec![p(0.0, -1.0), p(10.0, -end / 2.0)], vec![p(0.0, 1.0), p(10.0, end / 2.0)]]];
        Processor::new(&params, &pull, rng).pointed(&sections, &params, shortest)
    }

    /// How far each end of `pair`, a pair across x = `x` 1 mm wide, moves out once widened: negative inward.
    fn moved(processor: &mut Processor, x: f64) -> [f64; 2] {
        let [a, b] = processor.widened([p(x, -0.5), p(x, 0.5)]);
        [-0.5 - a.y(), b.y() - 0.5]
    }

    fn close([a, b]: [f64; 2], want: f64) -> bool {
        (a - want).abs() < 1e-9 && (b - want).abs() < 1e-9
    }

    #[test]
    fn req_sat_032_a_pair_near_a_point_keeps_its_share_of_the_pull_compensation() {
        let mut rng = SplitMix64::new(1);
        let mut processor = tapered(&[("pull_compensation_mm", "0.4"), ("point_taper_mm", "2")], 0.0, 0.3, &mut rng);
        // The point is (10, 0): a pair 0.5 mm from it keeps a quarter, 1 mm a half, 2 mm and more all of it.
        assert!(close(moved(&mut processor, 9.5), 0.1), "{:?}", moved(&mut processor, 9.5));
        assert!(close(moved(&mut processor, 9.0), 0.2));
        assert!(close(moved(&mut processor, 8.0), 0.4));
        assert!(close(moved(&mut processor, 3.0), 0.4));
        // The pull compensation in percent tapers alike: 50 % of 1 mm, half of it kept 1 mm from the point.
        let mut rng = SplitMix64::new(1);
        let mut processor = tapered(&[("pull_compensation_percent", "50"), ("point_taper_mm", "2")], 0.0, 0.3, &mut rng);
        assert!(close(moved(&mut processor, 9.0), 0.25));
        assert!(close(moved(&mut processor, 9.75), 0.0625));
        assert!(close(moved(&mut processor, 7.0), 0.5));
        // A taper of 0 tapers nothing, the end pair whose rails meet included.
        let mut rng = SplitMix64::new(1);
        let mut processor = tapered(&[("pull_compensation_percent", "50"), ("point_taper_mm", "0")], 0.0, 0.3, &mut rng);
        assert!(close(moved(&mut processor, 10.0), 0.5));
        assert!(close(moved(&mut processor, 9.0), 0.5));
    }

    #[test]
    fn req_sat_032_only_an_end_whose_rails_meet_closer_than_the_shortest_stitch_is_a_point() {
        let pull = ("pull_compensation_mm", "0.4");
        // Rails 0.29 mm apart at the end, with a shortest stitch of 0.3 mm: a point.
        let mut rng = SplitMix64::new(1);
        assert!(close(moved(&mut tapered(&[pull, ("point_taper_mm", "2")], 0.29, 0.3, &mut rng), 9.0), 0.2));
        // 0.3 mm apart: no point, and the pair keeps its compensation.
        let mut rng = SplitMix64::new(1);
        assert!(close(moved(&mut tapered(&[pull, ("point_taper_mm", "2")], 0.3, 0.3, &mut rng), 9.0), 0.4));
        // A taper of 0 at the end, given for the start only: none there.
        let mut rng = SplitMix64::new(1);
        assert!(close(moved(&mut tapered(&[pull, ("point_taper_mm", "2 0")], 0.0, 0.3, &mut rng), 9.0), 0.4));
        // The start, 2 mm wide, is no point either way.
        let mut rng = SplitMix64::new(1);
        assert!(close(moved(&mut tapered(&[pull, ("point_taper_mm", "2")], 0.0, 0.3, &mut rng), 0.5), 0.4));
    }

    #[test]
    fn req_sat_032_a_point_at_the_start_tapers_by_its_own_length() {
        let mut rng = SplitMix64::new(1);
        let set: stitchcraft_params::ParamSet = [("pull_compensation_mm", "0.4"), ("point_taper_mm", "1 3")].into_iter().collect();
        let (params, pull) = (SatinParams::from_set(&set).unwrap().params, PullParams::from_set(&set).unwrap().params);
        // Rails that meet at both ends, (0, 0) and (10, 0), 2 mm apart at x = 5.
        let sections = [[vec![p(0.0, 0.0), p(5.0, -1.0), p(10.0, 0.0)], vec![p(0.0, 0.0), p(5.0, 1.0), p(10.0, 0.0)]]];
        let mut processor = Processor::new(&params, &pull, &mut rng).pointed(&sections, &params, 0.3);
        // 0.5 mm from the start, whose taper is 1 mm: half. 1.5 mm from the end, whose taper is 3 mm: half.
        assert!(close(moved(&mut processor, 0.5), 0.2));
        assert!(close(moved(&mut processor, 8.5), 0.2));
        assert!(close(moved(&mut processor, 5.0), 0.4));
    }

    #[test]
    fn req_sat_035_a_pair_turned_15_degrees_or_more_is_measured_as_sewn() {
        let across = |degrees: f64| {
            let (s, c) = stitchcraft_core::math::sin_cos(degrees.to_radians());
            [Point::new(0.0, 0.0).unwrap(), Point::new(2.0 * s, 2.0 * c).unwrap()]
        };
        let turned = |mitred: &str, degrees: f64, percent: &str| {
            let set: stitchcraft_params::ParamSet =
                [("pull_compensation_mm", "0.4"), ("pull_compensation_percent", percent), (crate::generators::satin::MITRED_CORNERS, mitred)].into_iter().collect();
            let (params, pull) = (SatinParams::from_set(&set).unwrap().params, PullParams::from_set(&set).unwrap().params);
            Processor::new(&params, &pull, &mut SplitMix64::new(0)).turned(across(degrees), across(0.0))
        };
        assert!(turned("round", 14.9, "0").is_none() && turned("sharp", 40.0, "0").is_none() && turned("none", 40.0, "0").is_none());
        let [pair, previous] = turned("round", 15.1, "0").unwrap();
        // Each 2 mm long as drawn, 0.4 mm longer at both ends as sewn, and by 10 % of its width 0.2 mm more.
        assert!((pair[0].distance(pair[1]) - 2.8).abs() < 1e-9 && (previous[0].distance(previous[1]) - 2.8).abs() < 1e-9);
        let [wider, _] = turned("round", -40.0, "10").unwrap();
        assert!((wider[0].distance(wider[1]) - 3.2).abs() < 1e-9, "{wider:?}");
    }
}
