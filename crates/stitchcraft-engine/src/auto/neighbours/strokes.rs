//! What shows of each drawn line, found with the layers (`REQ-AUTO-258`, `REQ-AUTO-259`).
//! Design: `docs/src/design/image-to-embroidery.md` › Clean lines.
//!
//! People draw what other shapes hide. A line runs on under the shape beside it, 2 rooms' outlines share a wall, a path
//! goes back over itself, and a shape has a border in its own colour exactly under its black outline. On the screen none
//! of that shows. Sewn, each of them is a satin column under another, and the planner then has to take thread out of the
//! column on top. So with `auto_clean_lines` a line sews what shows of it, as an area does ([`super::layers`]):
//!
//! 1. **A fill's own border** ([`joined_borders`]). A stroke along a fill's own path in the fill's own colour looks like
//!    part of the fill. What shows of it becomes part of it, and the stroke isn't sewn.
//! 2. **What shows of a line** ([`cut`]). A line is looked at every [`STEP`] along it. It shows where some of its width
//!    lies outside the shapes drawn after it, its own later subpaths, and the lines of its colour already sewn there. Where
//!    it comes back over itself, the later pass is the one that sews.
//! 3. **What sews of it** ([`pieces`]). Each stretch that shows sews [`KEEP`] farther at both ends, so that no cloth opens
//!    beside what hides it, and an end that was cut has no cap. A gap too short to be worth a cut is sewn through, so a
//!    line that only crosses another stays whole.
//!
//! A line that stays whole keeps its path as drawn, curves and all. One that needs more work than the budget allows is sewn
//! as it is drawn, and that is said (`SC-I0908`).

use std::borrow::Cow;
use std::collections::BTreeMap;

use stitchcraft_core::{Diagnostic, Meter, Point};
use stitchcraft_plan::Rgb;

use super::layers::Work;
use super::under::covered;
use super::{Failed, TOUCHING, envelope, joined, near, parts_of, speck, stroked};
use crate::auto::{AutoParams, Style, along, outline};
use crate::design::{Cap, Element, FillRule, Path, Segment, Shape, Subpath};
use crate::generate::trim_or_stop_left_out;
use crate::normalize::along::Along;
use crate::normalize::region::Polygon;
use crate::normalize::region::cut::inside;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops::{area_of, buffered, difference, intersection, union};
use crate::normalize::stroke::{end_directions, flattened};

/// How far under what hides it a line sews on, in millimetres: more than its thread pulls in lengthwise, and less than a
/// second column's width.
const KEEP: f64 = 0.6;

/// How far a line's edge may look out from under what hides it and still be hidden, in millimetres: half a thread.
const SLIP: f64 = 0.2;

/// How far apart the places looked at along a line lie at the most, in millimetres.
const STEP: f64 = 0.2;

/// The least length that a cut takes out of a line, in millimetres, besides what sews on under at its 2 ends.
const SAVES: f64 = 1.0;

/// The least length that a cut takes off the end of a line, in millimetres.
const SHORTENS: f64 = 0.4;

/// The sine of the largest angle at which a line that comes back lies along itself: 17°.
const ALONG_ITSELF: f64 = 0.3;

/// How much narrower than 2 of this, in millimetres, a strip of a border that shows is no part of its fill: a sliver
/// that the outline over it leaves.
const SLIVER: f64 = 0.15;

/// The least length of a side of a line that is cut, in millimetres: a shorter one is what rounding leaves.
const LEAST: f64 = 1e-6;

/// What of the lines sews ([`shown`]).
pub(super) struct Shown<'d> {
    /// The elements that sew, in their order, each with its place in the design.
    pub(super) elements: Vec<(usize, Cow<'d, Element>)>,
    /// Which ends of the lines that were cut have no cap.
    pub(super) ends: Ends,
    /// How many lines sew only what shows of them.
    pub(super) cut: usize,
}

/// Which ends of each subpath of a line were cut, the start and the end, by the line's place in the design.
pub(in crate::auto) type Ends = BTreeMap<usize, Vec<[bool; 2]>>;

/// What a shape covers of those drawn before it.
struct Cover {
    parts: Vec<Polygon>,
    bounds: Envelope,
}

impl Cover {
    fn of(parts: Vec<Polygon>) -> Option<Cover> {
        let bounds = envelope(&parts)?;
        Some(Cover { parts, bounds })
    }
}

/// What each shape of a design covers, by its place there: as drawn, and once a line was cut, as it sews.
type Covers = BTreeMap<usize, Cover>;

/// The path and the style of `element` when it is a line that automatic digitizing sews.
fn line(element: &Element) -> Option<(&Path, Style)> {
    let (true, Shape::Stroke { path, width, join, cap }) = (element.automatic, &element.shape) else { return None };
    Some((path, Style { width: *width, join: *join, cap: *cap, split: false, slim: false }))
}

/// What the line along `path` drawn with `style` covers, with `meter`'s work.
fn band(path: &Path, style: Style, meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    Ok(stroked(path, style, meter)?.map_or_else(Vec::new, |(_, parts)| parts))
}

/// What `subpath` alone covers, drawn with `style`.
fn covering(subpath: &Subpath, style: Style, meter: &mut Meter) -> Result<Option<Cover>, Failed> {
    Ok(Cover::of(band(&Path { subpaths: vec![subpath.clone()] }, style, meter)?))
}

/// `sewing`, the `elements` of a design that sew, with what shows of each line whose `rules` ask for it. `areas` are the
/// regions of the design's automatic areas as drawn. Each line has its share of `work`, and what is said goes to `said`.
pub(super) fn shown<'d>(
    mut sewing: Vec<(usize, Cow<'d, Element>)>,
    elements: &[Element],
    rules: &[Option<AutoParams>],
    areas: Vec<Option<Vec<Polygon>>>,
    (work, said): (&mut Work<'_>, &mut Vec<Diagnostic>),
) -> Shown<'d> {
    if !rules.iter().flatten().any(|rules| rules.auto_clean_lines) {
        return Shown { elements: sewing, ends: Ends::new(), cut: 0 };
    }
    // A line whose cover needs more work than the budget allows hides nothing. Cutting it needs that work too, and says so.
    let mut covers = Covers::new();
    for (index, ((element, area), rules)) in elements.iter().zip(areas).zip(rules).enumerate() {
        let parts = area.or_else(|| line(element).and_then(|(path, style)| work.step(|meter| band(path, style, meter)).ok()));
        let smallest = rules.as_ref().map_or(0.0, |rules| rules.auto_min_area_mm2);
        // What is too small to sew hides nothing.
        let sewn = parts.into_iter().flatten().filter(|part| !speck(part.area(), smallest)).collect();
        covers.extend(Cover::of(sewn).map(|cover| (index, cover)));
    }
    joined_borders(&mut sewing, elements, rules, &covers, (work, said));
    let mut found = Shown { elements: Vec::with_capacity(sewing.len()), ends: Ends::new(), cut: 0 };
    let mut lines = Vec::new();
    for (index, element) in sewing {
        let (Some((path, style)), Some(rules)) = (line(&element), clean(rules, index)) else {
            found.elements.push((index, element));
            continue;
        };
        let colour = element.thread.color;
        let cut = work.step(|meter| cut((path, style), index, &covers, &in_its_colour(&lines, colour), rules.auto_min_area_mm2, meter));
        lines.push((index, colour));
        let cut = cut.unwrap_or_else(|failed| {
            said.extend(failed.said("what of this line shows", "it is sewn as it is drawn", work.each, Some(element.id.clone())));
            None
        });
        let Some(Cut { path, ends, parts }) = cut else {
            found.elements.push((index, element));
            continue;
        };
        covers.remove(&index);
        covers.extend(Cover::of(parts).map(|cover| (index, cover)));
        if path.subpaths.is_empty() {
            said.push(covered(element.id.clone(), "This line lies under other shapes and lines, so it sews nothing."));
            said.extend(trim_or_stop_left_out(&element).map(|left| left.with_element(element.id.clone())));
            continue;
        }
        let shape = Shape::Stroke { path, width: style.width, join: style.join, cap: style.cap };
        found.elements.push((index, Cow::Owned(Element { shape, ..element.into_owned() })));
        found.ends.insert(index, ends);
        found.cut += 1;
    }
    found
}

/// The rules of the element at the place `index` when they ask for clean lines.
fn clean(rules: &[Option<AutoParams>], index: usize) -> Option<&AutoParams> {
    rules.get(index)?.as_ref().filter(|rules| rules.auto_clean_lines)
}

/// The places of the `lines` cut already that sew in `colour`.
fn in_its_colour(lines: &[(usize, Rgb)], colour: Rgb) -> Vec<usize> {
    lines.iter().filter(|(_, other)| *other == colour).map(|(index, _)| *index).collect()
}

/// Makes what shows of each fill's own border part of the fill in `sewing`: of a line drawn after it along the same path in
/// the same colour, both by `rules` that ask for clean lines. A border or a fill with a trim or a stop after it stays apart.
fn joined_borders(
    sewing: &mut Vec<(usize, Cow<'_, Element>)>,
    elements: &[Element],
    rules: &[Option<AutoParams>],
    covers: &Covers,
    (work, said): (&mut Work<'_>, &mut Vec<Diagnostic>),
) {
    let ends = |element: &Element| trim_or_stop_left_out(element).is_some();
    let mut gone = Vec::new();
    for (index, element) in sewing.iter_mut() {
        let (Some(own), Some(drawn), Shape::Fill { rule, .. }) = (clean(rules, *index), elements.get(*index), &element.shape) else { continue };
        let borders = |(at, other): &(usize, &Element)| {
            line(other).is_some()
                && other.shape.path() == drawn.shape.path()
                && other.thread.color == drawn.thread.color
                && clean(rules, *at).is_some()
                && !ends(drawn)
                && !ends(other)
        };
        let Some((border, _)) = elements.iter().enumerate().skip(*index).find(borders) else { continue };
        let Some(cover) = covers.get(&border) else { continue };
        let grown = work.step(|meter| {
            let over = over(covers.range(border + 1..).map(|(_, cover)| cover), &cover.bounds, meter)?;
            let left = joined(difference(&cover.parts, &joined(union([over.as_slice()], meter))?, meter))?;
            // Without its slivers, and as wide again as it was.
            let core = joined(buffered(&left, -SLIVER, meter))?;
            let mut parts = joined(intersection(&joined(buffered(&core, SLIVER + TOUCHING, meter))?, &left, meter))?;
            parts.retain(|part| !speck(part.area(), own.auto_min_area_mm2));
            parts.extend(joined(parts_of(element.shape.path(), *rule, meter))?);
            joined(union([parts.as_slice()], meter))
        });
        match grown {
            Ok(parts) => {
                element.to_mut().shape = Shape::Fill { path: outline(&parts), rule: FillRule::NonZero, gradient: None };
                gone.push(border);
            }
            Err(failed) => {
                let (finding, consequence) = ("what of this area's border shows", "the border sews as a line");
                said.extend(failed.said(finding, consequence, work.each, Some(drawn.id.clone())));
            }
        }
    }
    sewing.retain(|(index, _)| !gone.contains(index));
}

/// The parts of `covers` that come near `bounds`, a unit of `meter` for each cover looked at.
fn over<'c>(covers: impl Iterator<Item = &'c Cover>, bounds: &Envelope, meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    let mut over = Vec::new();
    for cover in covers {
        meter.charge(1)?;
        if near(bounds, TOUCHING, &cover.bounds) {
            over.extend_from_slice(&cover.parts);
        }
    }
    Ok(over)
}

/// A line cut to what shows of it ([`cut`]).
struct Cut {
    path: Path,
    /// Which ends of its subpaths were cut.
    ends: Vec<[bool; 2]>,
    /// What it covers.
    parts: Vec<Polygon>,
}

/// The line along a path drawn with a style, at the place `index` in the design, cut to what shows of it among `covers`;
/// `None` when it is sewn as drawn. The `lines` before it sew in its colour, and a part of it under `smallest` square
/// millimetres doesn't show.
fn cut(
    (path, style): (&Path, Style),
    index: usize,
    covers: &Covers,
    lines: &[usize],
    smallest: f64,
    meter: &mut Meter,
) -> Result<Option<Cut>, Failed> {
    let mut bands = Vec::with_capacity(path.subpaths.len());
    for subpath in &path.subpaths {
        bands.push(covering(subpath, style, meter)?);
    }
    let (mut made, mut changed) = (Cut { path: Path { subpaths: Vec::new() }, ends: Vec::new(), parts: Vec::new() }, false);
    for (at, (subpath, own)) in path.subpaths.iter().zip(&bands).enumerate() {
        // The shapes after it, its own subpaths after this one, those before as they sew, and the lines in its colour.
        let cut = if let Some(own) = own {
            let mut hiding = over(covers.range(index + 1..).map(|(_, cover)| cover), &own.bounds, meter)?;
            hiding.extend(over(bands.iter().skip(at + 1).flatten(), &own.bounds, meter)?);
            hiding.extend_from_slice(&made.parts);
            for &line in lines {
                hiding.extend(still(covers, line, index, &own.bounds, meter)?);
            }
            pieces(subpath, style, (own, &hiding, smallest), meter)?
        } else {
            None
        };
        changed |= cut.is_some();
        for (subpath, ends) in cut.unwrap_or_else(|| vec![(subpath.clone(), [false; 2])]) {
            // An end that was cut has no cap.
            let cap = if ends == [false; 2] { style.cap } else { Cap::Butt };
            made.parts.extend(covering(&subpath, Style { cap, ..style }, meter)?.into_iter().flat_map(|cover| cover.parts));
            made.path.subpaths.push(subpath);
            made.ends.push(ends);
        }
    }
    Ok(changed.then_some(made))
}

/// What the line at the place `line` still covers near `bounds` where the element at `index` sews: what no shape drawn
/// between them hides.
fn still(covers: &Covers, line: usize, index: usize, bounds: &Envelope, meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    let Some(cover) = covers.get(&line) else { return Ok(Vec::new()) };
    if !near(bounds, TOUCHING, &cover.bounds) {
        return Ok(Vec::new());
    }
    let since = over(covers.range(line + 1..index).map(|(_, cover)| cover), bounds, meter)?;
    joined(difference(&cover.parts, &joined(union([since.as_slice()], meter))?, meter))
}

/// What a place along a line is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    /// Some of its width shows.
    Shows,
    /// Other shapes hide it, or a later pass of the line that goes the same way.
    Hidden,
    /// The line comes back over it, so that what shows next starts where the line folds.
    Folded,
}

/// Whether a gap `long` of a line that reaches `half` its width to each side is worth a cut. A shorter one is sewn through.
fn worth(long: f64, half: f64) -> bool {
    long >= 2.0 * (KEEP + half) + SAVES
}

/// Whether an end of a line stays as drawn when the line shows from `shows` on, measured from where its `cap` ends: what sews
/// on from there reaches the cap, or a cut would shorten the line by next to nothing.
fn stays(shows: f64, cap: f64) -> bool {
    shows < KEEP + cap.max(SHORTENS)
}

/// Whether a gap from `a` to `b` leads back to where it left. A place lies on a later pass of its line within the slip, and
/// the places are a step apart.
fn returns(a: Point, b: Point) -> bool {
    a.distance(b) < SLIP + STEP
}

/// A piece of a line that sews, and which of its ends were cut.
type Piece = (Subpath, [bool; 2]);

/// A run of places along a line that show, sewn as one piece.
struct Run {
    /// Whether it starts where the line folds back on itself, which is an end of the line.
    folded: bool,
    /// How far along the line it starts and ends.
    from: f64,
    to: f64,
    /// Where the line only goes away and comes back in it, which isn't sewn.
    detours: Vec<(f64, f64)>,
}

/// The pieces of `subpath`, drawn with `style`, that sew, each with which of its ends were cut; `None` when it sews as drawn.
/// It covers `own`, `hiding` lies over it, and a part of it under `smallest` square millimetres doesn't show.
fn pieces(
    subpath: &Subpath,
    style: Style,
    (own, hiding, smallest): (&Cover, &[Polygon], f64),
    meter: &mut Meter,
) -> Result<Option<Vec<Piece>>, Failed> {
    let hiding = joined(buffered(&joined(union([hiding], meter))?, SLIP, meter))?;
    let mut shows = joined(difference(&own.parts, &hiding, meter))?;
    // A subpath too small to sew isn't hidden: what sews it says that it is left out.
    if !speck(area_of(&own.parts), smallest) {
        shows.retain(|part| !speck(part.area(), smallest));
    }
    if shows.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let half = style.width.get() / 2.0;
    // As far as its caps paint, straight on, so that a cap that shows keeps its end.
    let cap = if subpath.closed || style.cap == Cap::Butt { 0.0 } else { half };
    let Some((start, end)) = end_directions(subpath, meter)? else { return Ok(None) };
    let mut points = flattened(subpath, meter)?;
    points.splice(0..0, points.first().and_then(|&first| along(first, start, -cap)));
    points.extend(points.last().and_then(|&last| along(last, end, cap)));
    let mut line = Along::new(&points, meter)?;
    let long = line.length();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A length in steps, from 1 on.
    let count = (long / STEP).ceil().max(1.0) as usize;
    let step = long / count as f64;
    let mut looks = looks(&line, (count, step), (subpath.closed, cap), (&shows, half), meter)?;
    let turned;
    if subpath.closed {
        // A closed line is taken from the middle of its longest gap round to it again.
        let (gap, middle) = longest(&looks);
        if !worth(gap as f64 * step, half) {
            return Ok(None);
        }
        looks.rotate_left(middle);
        let middle = middle as f64 * step;
        turned = [line.part(middle, long), line.part(0.0, middle)].concat();
        line = Along::new(&turned, meter)?;
    }
    let mut runs: Vec<Run> = Vec::new();
    let mut from = 0;
    for same in looks.chunk_by(|a, b| a == b) {
        let (first, last) = (from, from + same.len());
        from = last;
        if same.first() != Some(&Look::Shows) {
            continue;
        }
        let folded = looks.get(..first).and_then(<[Look]>::last) == Some(&Look::Folded);
        let (first, last) = (first as f64 * step, last as f64 * step);
        // The line folds at a point of its own.
        let first = if folded { line.snapped(first, STEP) } else { first };
        match runs.last_mut() {
            Some(run) if !worth(first - run.to, half) => {
                let left = line.point(run.to);
                if returns(left, line.point(first)) {
                    // It goes on from where it passes the place that it left, and never back.
                    let on = line.part(first, last);
                    run.detours.push((run.to, first + Along::new(&on, meter)?.project(left, meter)?));
                }
                run.to = last;
            }
            _ => runs.push(Run { folded, from: first, to: last, detours: Vec::new() }),
        }
    }
    let ends = |run: &Run| [!run.folded && !stays(run.from, cap), !stays(long - run.to, cap)];
    let whole = |run: &Run| !run.folded && run.detours.is_empty() && ends(run) == [false; 2];
    if runs.len() == 1 && runs.iter().all(whole) {
        return Ok(None);
    }
    let mut sewn = Vec::with_capacity(runs.len());
    for run in &runs {
        let cut = ends(run);
        let from = match (run.folded, cut[0]) {
            (true, _) => run.from,
            (_, true) => run.from - KEEP,
            _ => cap,
        };
        let to = if cut[1] { run.to + KEEP } else { long - cap };
        // Between its detours.
        let starts = std::iter::once(from).chain(run.detours.iter().map(|detour| detour.1));
        let stops = run.detours.iter().map(|detour| detour.0).chain(std::iter::once(to));
        let mut points: Vec<Point> = starts.zip(stops).flat_map(|(from, to)| line.part(from, to)).collect();
        // A stretch that ends where a side does would add a side of no length, which has no way of its own.
        points.dedup_by(|a, b| a.distance(*b) < LEAST);
        sewn.extend(
            points
                .split_first()
                .map(|(&start, rest)| (Subpath { start, segments: rest.iter().map(|&p| Segment::Line(p)).collect(), closed: false }, cut)),
        );
    }
    Ok(Some(sewn))
}

/// A place looked at along a line.
#[derive(Clone, Copy)]
struct Spot {
    /// How far along the line it lies.
    at: f64,
    here: Point,
    /// Which way the line goes there, a unit long.
    way: (f64, f64),
    /// Whether it lies on the cap at the line's end.
    cap: bool,
}

impl Spot {
    /// How this place looks because the line passes `later` too, `apart` along the line: folded when the line goes back
    /// over it, and hidden when it goes over it again the same way. The places next to it lie near it as well and hide
    /// nothing. Nor does a cap that goes the same way, so a line that ends where it starts keeps both its ends.
    fn under(&self, later: &Spot, apart: f64) -> Option<Look> {
        let ((x, y), (u, v)) = (self.way, later.way);
        if self.here.distance(later.here) >= SLIP || (x * v - y * u).abs() > ALONG_ITSELF {
            None
        } else if x * u + y * v < 0.0 {
            Some(Look::Folded)
        } else {
            (apart > SAVES && !later.cap).then_some(Look::Hidden)
        }
    }
}

/// Whether the place `at` along a line lies on the `cap` that it ends with, `long` with that.
fn past(at: f64, long: f64, cap: f64) -> bool {
    at > long - cap
}

/// How far apart 2 places lie along a line, the shorter way round one that is `closed` and that long: its last places lie
/// next to its first.
fn apart(from: f64, to: f64, closed: Option<f64>) -> f64 {
    let on = to - from;
    closed.map_or(on, |long| on.min(long - on))
}

/// How each of the `count` places along `line`, whose ends paint a `cap`, looks, each in the middle of a stretch `step` long,
/// with only `shows` of the line, which reaches `half` its width to each side, outside what hides it.
fn looks(
    line: &Along<'_>,
    (count, step): (usize, f64),
    (closed, cap): (bool, f64),
    (shows, half): (&[Polygon], f64),
    meter: &mut Meter,
) -> Result<Vec<Look>, Failed> {
    let long = line.length();
    let spot = |nth: usize| {
        let at = (nth as f64 + 0.5) * step;
        Spot { at, here: line.point(at), way: line.way(at).unwrap_or_default(), cap: past(at, long, cap) }
    };
    meter.charge(count as u64)?;
    let spots: Vec<Spot> = (0..count).map(spot).collect();
    let mut looks = Vec::with_capacity(count);
    for (nth, spot) in spots.iter().enumerate() {
        let side = (-spot.way.1, spot.way.0);
        let across: Vec<Point> = [-half, half].iter().filter_map(|&by| along(spot.here, side, by)).collect();
        let mut look = if inside(&across, shows, meter)?.is_empty() { Look::Hidden } else { Look::Shows };
        for later in spots.iter().skip(nth) {
            meter.charge(1)?;
            look = spot.under(later, apart(spot.at, later.at, closed.then_some(long))).unwrap_or(look);
            if look == Look::Folded {
                break;
            }
        }
        looks.push(look);
    }
    Ok(looks)
}

/// The longest gap of a closed line's `looks`, the first of equal ones: how many places long it is, and which place its
/// second half starts with.
fn longest(looks: &[Look]) -> (usize, usize) {
    let count = looks.len();
    let (mut best, mut gap) = ((0, 0), 0);
    for (at, look) in looks.iter().chain(looks).enumerate() {
        gap = if *look == Look::Shows { 0 } else { gap + 1 };
        if gap > best.0 && gap <= count {
            best = (gap, (at + 1 - gap / 2) % count);
        }
    }
    best
}

#[cfg(test)]
mod tests;
