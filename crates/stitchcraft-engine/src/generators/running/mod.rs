//! Running stitch: single stitches along a path, for outlines, details, travel and underlay.
//!
//! Design: `docs/src/design/algorithms/strokes.md` › Running stitch. A stroke is stitched in five steps:
//!
//! 1. **Flatten** the path ([`crate::normalize::stroke`]) to within a tenth of the curve tolerance, and
//!    mark its corners. The other nine tenths are left for the stitches.
//! 2. **Cut at the corners.** Every corner gets a needle penetration, so sharp shapes stay sharp. The
//!    exception is a corner closer than the shortest stitch to the previous penetration or to the end,
//!    measured along the path: the spans on either side of it are joined.
//! 3. **Spread the stitches evenly.** Each span gets as many stitches of the pattern as it takes to
//!    reach its length, all shortened by one factor so that the last one ends exactly on the corner: no
//!    stitch is longer than its pattern length, and none is a short leftover. Pattern lengths are raised
//!    to at least twice the shortest stitch (`SC-W0402`). A span longer than the longest pattern length
//!    then shortens its stitches by less than half, which keeps every one at or above the shortest
//!    stitch; in a shorter span, a stitch shortened below it joins its shorter neighbour, and the joined
//!    stitch is no longer than the span. With random length, each stitch is drawn from its length
//!    ± the jitter and each span starts at a random phase, then the same scaling applies. Each span draws
//!    from its own stream of the element's generator, keyed by its subpath and its place there, so a
//!    change to one span leaves the others' lengths as they were. Where the
//!    stitches stray from the path by more than nine tenths of the tolerance, as on a curve too tight for
//!    them, the span is spread again in one stitch more, and one more, as long as that takes no more
//!    stitches than step 5 would make of it, until they keep to it: a small circle is sewn in even stitches
//!    as long as the tolerance allows, where splitting would halve them. With random length the draws are
//!    made again from where the span's started.
//! 4. **Measure straight.** Steps 2 and 3 measure along the path, but a stitch is the straight line
//!    between two needle points, and where the path bends back on itself within less than the shortest
//!    stitch (a cusp, a tight loop) two points far apart along it can be close together. So the needle
//!    points that would make a stitch shorter than the shortest stitch are dropped, and points are added
//!    along the path where a drop would make one longer than the longest pattern length.
//! 5. **Follow the curve.** A stitch whose straight line strays from the path by more than the remaining
//!    nine tenths of the tolerance is split at the point of the path farthest from it, as often as needed,
//!    and a part longer than the longest pattern length is split along the path as in step 4. A point
//!    closer than the shortest stitch to an end of the stitch is passed over: it strays from the stitch by
//!    less than that.
//!
//! Each run is then sewn its repeats and bean stitch ([`crate::generators::passes`]).
//!
//! When the rules disagree, the shortest stitch wins (a shorter stitch hammers one spot and can break
//! the thread), then corners, then the tolerance. A piece of the path that is a single point, shorter
//! than the shortest stitch, or all within it of its ends, is not stitched (`SC-W0401`). Only arithmetic and square
//! roots are used: every platform places the same stitches.
//!
//! A satin column's underlays walk lines the satin generator builds point by point, and `along_line`
//! sews them with the same steps 2 to 5, as Ink/Stitch sews its underlays with its running stitch.

mod params;

pub use params::RunningParams;
use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::units::at_least;
use stitchcraft_core::{Code, Diagnostic, Exhausted, Meter, Mm, Point};

use crate::design::{Path, Subpath};
use crate::generators::passes::{self, RepeatParams, Turn};
use crate::generators::{Stitched, TooSmall, made, mm, settled, too_small};
use crate::normalize::along::Along;
use crate::normalize::stroke::{self, Piece, distance_to_segment};

/// The key of a running stitch's tolerance.
pub(crate) const TOLERANCE: &str = "running_stitch_tolerance_mm";

/// The length of a running stitch, a parameter's key.
pub(crate) const LENGTH: &str = "running_stitch_length_mm";

/// The share of the curve tolerance that flattening may use; the stitches have the rest.
const FLATTEN_SHARE: f64 = 0.1;

/// The running stitch along `path`, sewn as `passes` say, with no stitch shorter than `min_stitch` (the
/// element's shortest stitch, or the machine's). `rng` is the element's generator
/// ([`SplitMix64::for_element`], seeded with `random_seed`): random length keys a stream of it for each
/// span ([`SplitMix64::stream`]), and draws nothing from it directly. Every point of the flattened path
/// costs work from `meter`, and every needle point a stitch.
pub fn running_stitch(
    path: &Path,
    params: &RunningParams,
    passes: &RepeatParams,
    min_stitch: Mm,
    rng: &SplitMix64,
    meter: &mut Meter,
) -> Result<Stitched, Exhausted> {
    settled(meter, |meter| sewn(path, params, passes, min_stitch, rng, meter))
}

/// [`running_stitch`], before its stitches are settled.
fn sewn(
    path: &Path,
    params: &RunningParams,
    passes: &RepeatParams,
    min_stitch: Mm,
    rng: &SplitMix64,
    meter: &mut Meter,
) -> Result<Stitched, Exhausted> {
    let min = min_stitch.get();
    let mut warnings = Vec::new();
    let pattern = pattern(LENGTH, &params.running_stitch_length_mm, min, &mut warnings);
    let jitter = params.random_stitch_length_jitter_percent / 100.0;
    let random = params.enable_random_stitch_length.then(|| Random::new(jitter, rng));
    let mut lengths = Lengths { pattern, next: 0, random };
    let tolerance = params.running_stitch_tolerance_mm.get();
    let stroke = stroke::flatten(path, tolerance * FLATTEN_SHARE, meter)?;
    let mut runs = Vec::with_capacity(stroke.pieces.len());
    for (index, piece) in stroke.pieces.iter().enumerate() {
        match stitched(piece, index, &mut lengths, (min, tolerance), meter)? {
            Ok(run) => runs.push(passes::sew(&run, passes.repeats, &passes.bean_stitch_repeats, Turn::Listed, meter)?),
            Err(skipped) => warnings.push(too_small(skipped, min)),
        }
    }
    Ok(Stitched { runs, colours: Vec::new(), warnings })
}

/// The needle points of `piece`, the `index`-th of a stroke flattened within a tenth of `tolerance`, with
/// stitches of `lengths` no shorter than `min` that keep within the rest of it; or why it is not stitched.
fn stitched(
    piece: &Piece,
    index: usize,
    lengths: &mut Lengths,
    (min, tolerance): (f64, f64),
    meter: &mut Meter,
) -> Result<Result<Vec<Point>, TooSmall>, Exhausted> {
    let along = Along::new(&piece.points, meter)?;
    let length = along.length();
    Ok(if piece.points.len() < 2 {
        Err(TooSmall::Point)
    } else if !at_least(length, min) {
        Err(TooSmall::Short(length))
    } else {
        stitch_piece(&along, (&piece.corners, index), lengths, min, tolerance * (1.0 - FLATTEN_SHARE), meter)?.ok_or(TooSmall::Curled(length))
    })
}

/// The needle points of the running stitch along `subpath`, placed as a stroke's are, in stitches of the
/// lengths of `pattern` within `tolerance`, no shorter than `min_stitch`, without random length; or why it
/// is too small for a stitch. A ripple stitch shrinks this outline towards its target point
/// (`crate::generators::ripple`), as Ink/Stitch shrinks the running stitch along the stroke.
pub(crate) fn outline(
    subpath: &Subpath,
    pattern: &[f64],
    (tolerance, min_stitch): (f64, f64),
    meter: &mut Meter,
) -> Result<Result<Vec<Point>, TooSmall>, Exhausted> {
    let piece = stroke::piece(subpath, tolerance * FLATTEN_SHARE, meter)?;
    stitched(&piece, 0, &mut Lengths { pattern: pattern.to_vec(), next: 0, random: None }, (min_stitch, tolerance), meter)
}

/// The pattern of stitch lengths the parameter `key` gives, each raised to at least twice the shortest
/// stitch, with `SC-W0402` for the ones that were.
pub(crate) fn pattern(key: &str, lengths: &[Mm], min: f64, warnings: &mut Vec<Diagnostic>) -> Vec<f64> {
    let floor = 2.0 * min;
    let short: Vec<String> = lengths.iter().map(|l| l.get()).filter(|l| !at_least(*l, floor)).map(mm).collect();
    let pattern: Vec<f64> = lengths.iter().map(|l| l.get().max(floor)).collect();
    let message = match short.as_slice() {
        [] if !pattern.is_empty() => None,
        // The registry never gives an empty list; a direct caller that does gets the shortest safe length.
        [] => Some(format!("No stitch length is given (`{key}`), so {} mm, twice the shortest stitch, is used.", mm(floor))),
        [one] => Some(format!(
            "The stitch length {one} mm (`{key}`) is shorter than twice the shortest stitch ({} mm), so {} mm is used.",
            mm(min),
            mm(floor)
        )),
        many => Some(format!(
            "The stitch lengths {} mm (`{key}`) are shorter than twice the shortest stitch ({} mm), so {} mm is used for each.",
            many.join(", "),
            mm(min),
            mm(floor)
        )),
    };
    if let Some(message) = message {
        warnings.push(Diagnostic::new(Code::StitchLengthRaised, message));
    }
    if pattern.is_empty() { vec![floor] } else { pattern }
}

/// A running stitch's length, the parameter `key`'s, raised to twice the shortest stitch `min` with
/// `SC-W0402` where shorter: for each walk of a satin column's underlays, which [`along_line`] sews.
pub(crate) fn raised(key: &str, length: Mm, min: f64, warnings: &mut Vec<Diagnostic>) -> f64 {
    pattern(key, &[length], min, warnings).into_iter().fold(2.0 * min, f64::max)
}

/// The running stitch along the polyline `points`, for the walks of a satin column's underlays: placed as a
/// stroke's is between its corners, in stitches of `length` (at least twice `min_stitch`, see [`raised`])
/// within `tolerance` of the line. A line too small for a stitch of `min_stitch` is sewn as its ends, as
/// Ink/Stitch sews it, and finalizing merges what is too short (`SC-I0504`). Every point costs work from
/// `meter`.
pub(crate) fn along_line(points: &[Point], length: f64, tolerance: f64, min_stitch: f64, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    sewn_along(points, Lengths { pattern: vec![length], next: 0, random: None }, 0, tolerance, min_stitch, meter)
}

/// [`along_line`] at random lengths when `jitter` is set: each stitch drawn from `length` ± `jitter` times
/// it, and each span started at a random phase, from streams of `rng` that `piece` and the span's place
/// key, as a stroke's pieces draw theirs. A contour fill sews its path so.
pub(crate) fn along_line_varied(
    points: &[Point],
    (length, tolerance, min_stitch): (f64, f64, f64),
    jitter: Option<f64>,
    (rng, piece): (&SplitMix64, usize),
    meter: &mut Meter,
) -> Result<Vec<Point>, Exhausted> {
    along_pattern(points, (&[length], tolerance, min_stitch), jitter, (rng, piece), meter)
}

/// The running stitch along a guided fill's row, the polyline `points`, its corners where Ink/Stitch's running
/// stitch takes them ([`stroke::polyline_wide`]), in stitches of `length` (at least twice `min_stitch`, see
/// [`raised`]) within `tolerance` of the row (`crate::generators::guided`). With `jitter`, at random lengths
/// from streams of `rng` that `piece` and the span's place key, as [`along_line_varied`] sews them. Otherwise
/// spread evenly between the corners, or with `in_step` in whole stitches from the row's start, measured
/// along it, the last one whatever is left: the stitches don't start again at a corner, which is a needle
/// point of its own, so neighbouring rows started a stagger apart keep it round their corners. Then, as along
/// any running stitch, a needle point nearer the one before than `min_stitch` is left out, the end and the
/// corners kept first, and a stitch that strays from the row by more than `tolerance` is split at the row's
/// point farthest from it. A row too small for a stitch of `min_stitch` is sewn as its ends. Every point
/// costs work from `meter`, and every needle point a stitch.
pub(crate) fn along_row(
    points: &[Point],
    (length, tolerance, min_stitch): (f64, f64, f64),
    jitter: Option<f64>,
    (rng, piece): (&SplitMix64, usize),
    in_step: bool,
    meter: &mut Meter,
) -> Result<Vec<Point>, Exhausted> {
    let line = stroke::polyline_wide(points, 2.0 * tolerance);
    let (Some(&first), Some(&last)) = (line.points.first(), line.points.last()) else { return Ok(Vec::new()) };
    let along = Along::new(&line.points, meter)?;
    if jitter.is_some() || !in_step {
        let mut lengths = Lengths { pattern: vec![length], next: 0, random: jitter.map(|jitter| Random::new(jitter, rng)) };
        return Ok(stitch_piece(&along, (&line.corners, piece), &mut lengths, min_stitch, tolerance, meter)?.unwrap_or_else(|| vec![first, last]));
    }
    let total = along.length();
    let longest = length.max(2.0 * min_stitch);
    let mut needles = vec![along.vertex(0)];
    let mut corners = line.corners.iter().map(|&corner| Needle { corner: true, ..along.vertex(corner) }).peekable();
    let mut step = 1_u32;
    loop {
        meter.charge(1)?;
        let at = f64::from(step) * longest;
        while let Some(corner) = corners.next_if(|corner| corner.at < at) {
            needles.push(corner);
        }
        if !at_least(total, at) {
            break;
        }
        needles.push(along.needle(at));
        step = step.saturating_add(1);
    }
    needles.push(along.vertex(line.points.len().saturating_sub(1)));
    made(meter, needles.len())?;
    let Some(needles) = space(needles, &along, min_stitch, longest, meter)? else { return Ok(vec![first, last]) };
    let needles = follow(needles, &along, tolerance, min_stitch, longest, meter)?;
    Ok(needles.into_iter().map(|needle| needle.point).collect())
}

/// [`along_line_varied`] in stitches of the lengths of `pattern`, taken in turn from the line's start: a
/// ripple stitch's lines and the straight runs that join them (`crate::generators::ripple`).
pub(crate) fn along_pattern(
    points: &[Point],
    (pattern, tolerance, min_stitch): (&[f64], f64, f64),
    jitter: Option<f64>,
    (rng, piece): (&SplitMix64, usize),
    meter: &mut Meter,
) -> Result<Vec<Point>, Exhausted> {
    let random = jitter.map(|jitter| Random::new(jitter, rng));
    sewn_along(points, Lengths { pattern: pattern.to_vec(), next: 0, random }, piece, tolerance, min_stitch, meter)
}

/// The running stitch along the polyline `points` with `lengths`, its random draws keyed by `piece`.
fn sewn_along(
    points: &[Point],
    mut lengths: Lengths,
    piece: usize,
    tolerance: f64,
    min_stitch: f64,
    meter: &mut Meter,
) -> Result<Vec<Point>, Exhausted> {
    let line = stroke::polyline(points);
    let (Some(&first), Some(&last)) = (line.points.first(), line.points.last()) else { return Ok(Vec::new()) };
    let along = Along::new(&line.points, meter)?;
    Ok(stitch_piece(&along, (&line.corners, piece), &mut lengths, min_stitch, tolerance, meter)?.unwrap_or_else(|| vec![first, last]))
}

/// A needle penetration: how far along the piece it is, where it is, and whether it is on a corner.
#[derive(Clone, Copy, Debug)]
struct Needle {
    at: f64,
    point: Point,
    corner: bool,
}

// Needles along a piece: the running stitch's own uses of the distances `Along` measures.
impl Along<'_> {
    /// The needle on the piece's point `index`, exactly.
    fn vertex(&self, index: usize) -> Needle {
        let at = self.at.get(index).copied().unwrap_or(0.0);
        Needle { at, point: self.points.get(index).copied().unwrap_or(Point::ORIGIN), corner: false }
    }

    /// The needle `at` along the piece.
    fn needle(&self, at: f64) -> Needle {
        Needle { at, point: self.point(at), corner: false }
    }

    /// The indices of the piece's points between two needles: after `from` and before `to`, a point
    /// within the length slack of either counting as on it.
    fn between(&self, from: &Needle, to: &Needle) -> std::ops::Range<usize> {
        self.at.partition_point(|a| at_least(from.at, *a))..self.at.partition_point(|a| !at_least(*a, to.at))
    }

    /// The first point of the piece after `from`, and no later than `to`, that is `radius` from it in a
    /// straight line.
    fn crossing(&self, from: &Needle, radius: f64, to: &Needle, meter: &mut Meter) -> Result<Option<Needle>, Exhausted> {
        let mut p = (from.point, from.at);
        let points = self.between(from, to).filter_map(|i| Some((*self.points.get(i)?, *self.at.get(i)?)));
        for q in points.chain(std::iter::once((to.point, to.at))) {
            meter.charge(1)?;
            if let Some(t) = leaves(from.point, radius, p.0, q.0) {
                return Ok(Some(Needle { at: p.1 + t * (q.1 - p.1), point: p.0.lerp(q.0, t), corner: false }));
            }
            p = q;
        }
        Ok(None)
    }

    /// The point of the piece farthest from both `start` and `end` (the first along the piece, on a tie),
    /// with its distance to the nearer of them. Along a side, the distance to a point is greatest at one of
    /// the side's ends, so the candidates are the piece's points and, where a side crosses the line of
    /// points as far from `start` as from `end`, the crossing (where the nearer of the two changes).
    fn farthest(&self, start: Point, end: Point, meter: &mut Meter) -> Result<Option<(f64, Needle)>, Exhausted> {
        let (ux, uy) = (end.x() - start.x(), end.y() - start.y());
        let middle = start.lerp(end, 0.5);
        let mut best: Option<(f64, Needle)> = None;
        let mut previous: Option<Needle> = None;
        for q in (0..self.points.len()).map(|index| self.vertex(index)) {
            meter.charge(1)?;
            // Where the side from the previous point crosses the line, if it does. A side parallel to
            // the line (or no line: `start` is `end`) gives an infinite or NaN `t`.
            let crossing = previous.and_then(|p| {
                let across = (q.point.x() - p.point.x()) * ux + (q.point.y() - p.point.y()) * uy;
                let t = ((middle.x() - p.point.x()) * ux + (middle.y() - p.point.y()) * uy) / across;
                (0.0..=1.0).contains(&t).then(|| Needle { at: p.at + t * (q.at - p.at), point: p.point.lerp(q.point, t), corner: false })
            });
            for candidate in crossing.into_iter().chain(std::iter::once(q)) {
                let distance = candidate.point.distance(start).min(candidate.point.distance(end));
                if best.is_none_or(|(b, _)| distance > b) {
                    best = Some((distance, candidate));
                }
            }
            previous = Some(q);
        }
        Ok(best)
    }
}

/// How far along the segment from `p` to `q` it leaves the circle of `radius` round `centre`, as a
/// fraction of the way, for `p` inside the circle; `None` when `q` is inside too.
fn leaves(centre: Point, radius: f64, p: Point, q: Point) -> Option<f64> {
    if q.distance(centre) < radius {
        return None;
    }
    // |p − centre + t (q − p)| = radius: a t² + 2 b t + c = 0 with c ≤ 0, so the larger root is where it
    // leaves. Rounding moves that point by at most about the radius times the float precision.
    let (dx, dy) = (q.x() - p.x(), q.y() - p.y());
    let (ex, ey) = (p.x() - centre.x(), p.y() - centre.y());
    let (a, b, c) = (dx * dx + dy * dy, ex * dx + ey * dy, ex * ex + ey * ey - radius * radius);
    if a == 0.0 {
        // `q` is `p`, so `p` is on the circle.
        return Some(0.0);
    }
    Some((((b * b - a * c).max(0.0).sqrt() - b) / a).clamp(0.0, 1.0))
}

/// The needle points of one piece at least `min` long, or `None` if it lies all within `min` of its ends.
/// `piece` is its corners and its place in the path, which keys its spans' random lengths.
fn stitch_piece(
    along: &Along,
    (corners, piece): (&[usize], usize),
    lengths: &mut Lengths,
    min: f64,
    budget: f64,
    meter: &mut Meter,
) -> Result<Option<Vec<Point>>, Exhausted> {
    let total = along.length();
    let (start, end) = (along.vertex(0), along.vertex(along.points.len().saturating_sub(1)));
    // The penetrations that bound the spans: the start, the corners far enough along from the previous
    // one and from the end, and the end.
    let mut cuts = vec![start];
    for corner in corners {
        meter.charge(1)?;
        let cut = Needle { corner: true, ..along.vertex(*corner) };
        if cuts.last().is_some_and(|previous| at_least(cut.at - previous.at, min)) && at_least(total - cut.at, min) {
            cuts.push(cut);
        }
    }
    cuts.push(end);
    // Each span's stitches, with the pattern carrying on from span to span (each piece starts it afresh).
    let longest = lengths.longest(min);
    made(meter, 1)?;
    let mut needles = vec![start];
    lengths.next = 0;
    for (index, span) in cuts.windows(2).enumerate() {
        let [from, to] = span else { continue };
        lengths.start(piece, index);
        let spread = spread(along, (*from, *to), lengths, (min, longest, budget), meter)?;
        made(meter, spread.len().saturating_sub(1))?;
        needles.extend(spread.into_iter().skip(1));
    }
    let Some(needles) = space(needles, along, min, longest, meter)? else { return Ok(None) };
    let needles = follow(needles, along, budget, min, longest, meter)?;
    Ok(Some(needles.into_iter().map(|needle| needle.point).collect()))
}

/// The needles of the span between the needles `from` and `to`, both included: its stitches spread
/// evenly ([`fit`]), in more of them where those stray from the piece by more than `budget` and that
/// takes no more than [`follow`] would make of them. `limits` are the shortest stitch, the longest and
/// the `budget`. Every try costs work from `meter`.
fn spread(
    along: &Along,
    (from, to): (Needle, Needle),
    lengths: &mut Lengths,
    limits: (f64, f64, f64),
    meter: &mut Meter,
) -> Result<Vec<Needle>, Exhausted> {
    let (min, longest, budget) = limits;
    let length = to.at - from.at;
    let before = lengths.mark();
    let even = placed(along, (from, to), &fit(length, lengths, min, None, meter)?);
    if keeps_to(&even, along, budget, meter)? {
        return Ok(even);
    }
    let after = lengths.mark();
    let split = follow(even.clone(), along, budget, min, longest, meter)?.len();
    for count in even.len()..split {
        lengths.rewind(&before);
        let more = placed(along, (from, to), &fit(length, lengths, min, Some(count), meter)?);
        if keeps_to(&more, along, budget, meter)? {
            return Ok(more);
        }
    }
    lengths.rewind(&after);
    Ok(even)
}

/// The needles from `from` to `to` that `stitches`, laid end to end along the piece, give.
fn placed(along: &Along, (from, to): (Needle, Needle), stitches: &[f64]) -> Vec<Needle> {
    let mut needles = vec![from];
    let mut at = from.at;
    for length in stitches.iter().take(stitches.len().saturating_sub(1)) {
        at += length;
        needles.push(along.needle(at));
    }
    needles.push(to);
    needles
}

/// Whether no point of the piece strays more than `budget` from the stitch between the needles around
/// it. A unit of `meter`'s work for every point.
fn keeps_to(needles: &[Needle], along: &Along, budget: f64, meter: &mut Meter) -> Result<bool, Exhausted> {
    for pair in needles.windows(2) {
        let [from, to] = pair else { continue };
        for index in along.between(from, to) {
            meter.charge(1)?;
            if along.points.get(index).is_some_and(|&point| distance_to_segment(point, from.point, to.point) > budget) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Where stitch lengths come from: the pattern, taken in turn, and with random length the draws that vary
/// each one.
struct Lengths {
    pattern: Vec<f64>,
    next: usize,
    random: Option<Random>,
}

/// Random length's draws: the jitter, the element's generator, and the stream of the span being sewn,
/// which [`Lengths::start`] keys from it.
struct Random {
    jitter: f64,
    element: SplitMix64,
    span: SplitMix64,
}

impl Random {
    /// Draws varied by `jitter` (a share of each length), from streams of the element's generator.
    fn new(jitter: f64, element: &SplitMix64) -> Self {
        Random { jitter, element: element.clone(), span: element.clone() }
    }
}

/// Where the draws of [`Lengths`] stand: the pattern's next place, and the span's stream.
type Mark = (usize, Option<SplitMix64>);

impl Lengths {
    /// Starts span `span` of piece `piece`: random length draws from the stream of the element's generator
    /// that the two places key, so a span's lengths do not depend on what the spans before it drew.
    fn start(&mut self, piece: usize, span: usize) {
        let key = |place: usize| u64::try_from(place).unwrap_or(u64::MAX);
        if let Some(random) = &mut self.random {
            random.span = random.element.stream(key(piece)).stream(key(span));
        }
    }

    /// Where the draws stand now.
    fn mark(&self) -> Mark {
        (self.next, self.random.as_ref().map(|random| random.span.clone()))
    }

    /// The draws back to where `mark` says they stood.
    fn rewind(&mut self, (next, span): &Mark) {
        self.next = *next;
        if let (Some(random), Some(span)) = (&mut self.random, span) {
            random.span = span.clone();
        }
    }

    /// The longest a stitch can be: the pattern's longest length (at least twice the shortest stitch,
    /// `min`), plus the jitter.
    fn longest(&self, min: f64) -> f64 {
        let jitter = self.random.as_ref().map_or(0.0, |random| random.jitter);
        self.pattern.iter().copied().fold(2.0 * min, f64::max) * (1.0 + jitter)
    }

    /// The next stitch length, `otherwise` with no pattern. With random length it is drawn from the
    /// pattern's length ± the jitter, and the first of a span is a random fraction of that, so that lines
    /// sewn side by side start at different phases.
    fn draw(&mut self, first: bool, otherwise: f64) -> f64 {
        let base = self.next.checked_rem(self.pattern.len()).and_then(|i| self.pattern.get(i)).copied().unwrap_or(otherwise);
        self.next += 1;
        let Some(Random { jitter, span, .. }) = &mut self.random else { return base };
        let length = base * (1.0 + *jitter * (2.0 * span.next_f64() - 1.0));
        if first { length * span.next_f64() } else { length }
    }
}

/// The stitch lengths for a span `length` long: the next lengths from `source`, as many as it takes to
/// reach `length`, or `count` of them, all scaled by one factor to end exactly there; then each one shorter
/// than `min` joined to its shorter neighbour. With no pattern, the span is one stitch. Each length must
/// fit in `meter`'s stitches left, a needle point for each.
fn fit(length: f64, source: &mut Lengths, min: f64, count: Option<usize>, meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
    let mut lengths = Vec::new();
    let mut sum = 0.0;
    while lengths.is_empty() || count.map_or(!at_least(sum, length), |count| lengths.len() < count) {
        meter.charge(1)?;
        meter.room(lengths.len() + 1)?;
        let stitch = source.draw(lengths.is_empty(), length);
        lengths.push(stitch);
        sum += stitch;
    }
    let scale = length / sum;
    for stitch in &mut lengths {
        *stitch *= scale;
    }
    while let Some((short, neighbour)) = joinable(&lengths, min) {
        meter.charge(1)?;
        let (keep, gone) = (short.min(neighbour), short.max(neighbour));
        let joined = lengths.get(keep).copied().unwrap_or(0.0) + lengths.get(gone).copied().unwrap_or(0.0);
        if let Some(slot) = lengths.get_mut(keep) {
            *slot = joined;
        }
        lengths.remove(gone);
    }
    Ok(lengths)
}

/// The shortest of `lengths`, if it is shorter than `min` and has a neighbour, with the neighbour it
/// joins: the shorter one, the earlier on a tie.
fn joinable(lengths: &[f64], min: f64) -> Option<(usize, usize)> {
    let (short, length) = lengths.iter().copied().enumerate().min_by(|a, b| a.1.total_cmp(&b.1))?;
    if at_least(length, min) {
        return None;
    }
    let before = short.checked_sub(1).and_then(|i| lengths.get(i).map(|l| (i, *l)));
    let after = lengths.get(short + 1).map(|l| (short + 1, *l));
    let (neighbour, _) = before.into_iter().chain(after).min_by(|a, b| a.1.total_cmp(&b.1))?;
    Some((short, neighbour))
}

/// `needles` with every stitch, measured straight, from `min` to `longest` long, or `None` when the
/// piece lies all within `min` of its ends.
///
/// A stitch is never longer straight than along the path, so spacing along it already keeps every stitch
/// within `longest`; only stitches that are too short need work. Going along the needles:
///
/// - a needle closer than `min` to the last one kept is dropped;
/// - a corner drops the needles kept since the previous corner instead, as many as it takes; if it is
///   still too close, it is dropped itself (the shortest stitch comes before corners);
/// - the end is always kept, and drops whatever it takes, corners too. When only the start is left and
///   the end is too close to it (a closed piece, or one that comes back to where it started), the stitch
///   goes by way of the point farthest from both ends, if that is far enough; if not, the piece lies all
///   within `min` of its ends.
///
/// A drop makes the stitch over the dropped needle longer; [`reach`] splits it if it is longer than
/// `longest`.
fn space(needles: Vec<Needle>, along: &Along, min: f64, longest: f64, meter: &mut Meter) -> Result<Option<Vec<Needle>>, Exhausted> {
    let too_close = |a: &Needle, b: &Needle| !at_least(a.point.distance(b.point), min);
    let mut needles = needles.into_iter();
    let (Some(start), Some(end)) = (needles.next(), needles.next_back()) else { return Ok(None) };
    let mut kept = vec![start];
    for needle in needles {
        meter.charge(1)?;
        while needle.corner && kept.len() > 1 && kept.last().is_some_and(|last| !last.corner && too_close(last, &needle)) {
            kept.pop();
        }
        if kept.last().is_some_and(|last| !too_close(last, &needle)) {
            reach(&mut kept, needle, along, longest, meter)?;
        }
    }
    while kept.len() > 1 && kept.last().is_some_and(|last| too_close(last, &end)) {
        meter.charge(1)?;
        kept.pop();
    }
    if kept.len() == 1 && too_close(&start, &end) {
        match along.farthest(start.point, end.point, meter)? {
            Some((distance, far)) if at_least(distance, min) => reach(&mut kept, far, along, longest, meter)?,
            _ => return Ok(None),
        }
    }
    reach(&mut kept, end, along, longest, meter)?;
    Ok(Some(kept))
}

/// Appends `to` to `kept`, first splitting the stitch to it while that is longer than `longest`: at the
/// first needle along the piece half the stitch's straight length from its start, or `longest` if that
/// is less. Both parts are then longer than half of `longest`, and `longest` is at least twice the
/// shortest stitch.
fn reach(kept: &mut Vec<Needle>, to: Needle, along: &Along, longest: f64, meter: &mut Meter) -> Result<(), Exhausted> {
    while let Some(from) = kept.last().copied() {
        meter.charge(1)?;
        let gap = from.point.distance(to.point);
        if at_least(longest, gap) {
            break;
        }
        // Always found: `to` itself is farther than that from `from`.
        let Some(step) = along.crossing(&from, (gap / 2.0).min(longest), &to, meter)? else { break };
        kept.push(step);
    }
    kept.push(to);
    Ok(())
}

/// `needles` with more added wherever a stitch strays from the piece by more than `budget`: each split
/// is at the piece's point farthest from the stitch (the first, on a tie) among those at least `min` from
/// both its ends, measured straight, and a half longer than `longest` is split along the piece as
/// [`reach`] splits it. A point passed over lies nearer than `min` to an end of the stitch, so it strays
/// from the stitch by less than `min`.
fn follow(needles: Vec<Needle>, along: &Along, budget: f64, min: f64, longest: f64, meter: &mut Meter) -> Result<Vec<Needle>, Exhausted> {
    let apart = |a: Point, b: Point| at_least(a.distance(b), min);
    let mut done: Vec<Needle> = Vec::with_capacity(needles.len());
    // The needles still to reach, the next one last.
    let mut pending: Vec<Needle> = Vec::new();
    for needle in needles {
        let Some(&from) = done.last() else {
            done.push(needle);
            continue;
        };
        let mut from = from;
        pending.push(needle);
        while let Some(&to) = pending.last() {
            let mut worst: Option<(f64, usize)> = None;
            for index in along.between(&from, &to) {
                meter.charge(1)?;
                let Some(&point) = along.points.get(index) else { continue };
                let off = distance_to_segment(point, from.point, to.point);
                if worst.is_none_or(|(w, _)| off > w) && apart(from.point, point) && apart(point, to.point) {
                    worst = Some((off, index));
                }
            }
            match worst {
                Some((off, index)) if off > budget => {
                    // From `from` by way of the point to `to`, each half split as `reach` splits it.
                    let mut way = vec![from];
                    reach(&mut way, along.vertex(index), along, longest, meter)?;
                    reach(&mut way, to, along, longest, meter)?;
                    pending.extend(way.iter().skip(1).rev().skip(1));
                }
                _ => {
                    done.push(to);
                    pending.pop();
                    from = to;
                }
            }
        }
    }
    Ok(done)
}

#[cfg(test)]
mod tests;
