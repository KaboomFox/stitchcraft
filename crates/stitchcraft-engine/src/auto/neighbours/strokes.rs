//! What shows of each drawn line, found with the layers (`REQ-AUTO-258`, `REQ-AUTO-259`, `REQ-AUTO-288`).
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
//! **A line drawn twice** (M13.168, `REQ-AUTO-288`). An artist often draws the same edge again for the shape beside it, and not quite
//! on the first: half a millimetre off, on lines 3 mm wide. Both showed, by more than [`SLIP`], and 2 columns sewed on each other
//! until planning tore the edge of one. So a line is hidden too where a line of its colour runs beside it, their middles less than
//! [`BESIDE`] of its width apart ([`Beside`]). That asks for 2 middles side by side and not for a covered width: a line that ends
//! at another or crosses it is as near, and has to sew up to it. What shows of a line for less than its own width between 2
//! places that the same line hides so, as at a corner, isn't sewn either, nor is the cap of an end that is hidden so ([`closed_up`]).
//!
//! A line that stays whole keeps its path as drawn, curves and all. One that needs more work than the budget allows is sewn
//! as it is drawn, and that is said (`SC-I0908`).

use std::borrow::Cow;
use std::collections::BTreeMap;

use stitchcraft_core::{Diagnostic, Meter, Point};
use stitchcraft_plan::Rgb;

use super::layers::{Left, Work};
use super::under::{SLACK, around, covered};
use super::{Failed, TOUCHING, envelope, joined, near, parts_of, speck, stroked};
use crate::auto::{AutoParams, Style, along, outline};
use crate::design::{Cap, Element, FillRule, Path, Shape, Subpath};
use crate::generate::trim_or_stop_left_out;
use crate::normalize::along::Along;
use crate::normalize::offset::Corners;
use crate::normalize::region::Polygon;
use crate::normalize::region::cut::inside;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops::{area_of, buffered, difference, each_buffered, intersection, union, windowed};
use crate::normalize::stretch::Stretches;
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

/// The share of a line's width that the middle of another of its colour may lie from its own and hide it, running beside it. At 0.2
/// of it a second frame round a screen left a step in the frame, and at 0.3 a moon drawn as 2 arcs lost its shape.
const BESIDE: f64 = 0.25;

/// The share of a line's width that another has to be wide to hide it so.
const AS_WIDE: f64 = 0.9;

/// How many places in a row are looked past together where none lies near.
const TOGETHER: usize = 16;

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
    Some((path, Style { width: *width, join: *join, cap: *cap, split: false, least: 0.0 }))
}

/// What each subpath of the line along `path` drawn with `style` covers by itself.
fn bands(path: &Path, style: Style, meter: &mut Meter) -> Result<Vec<Option<Cover>>, Failed> {
    path.subpaths.iter().map(|subpath| covering(subpath, style, meter)).collect()
}

/// What `subpath` alone covers, drawn with `style`, with `meter`'s work.
fn covering(subpath: &Subpath, style: Style, meter: &mut Meter) -> Result<Option<Cover>, Failed> {
    let alone = Path { subpaths: vec![subpath.clone()] };
    Ok(stroked(&alone, style, meter)?.and_then(|(_, parts)| Cover::of(parts)))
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
    let work_each = work.each;
    let unfound = |failed: &Left, index: usize| {
        let id = elements.get(index).map(|element| element.id.clone());
        failed.said("what of this line shows", "it is sewn as it is drawn", work_each, id)
    };
    // A line whose cover needs more work than the budget allows hides nothing, and sews as drawn.
    let (mut covers, mut drawn) = (Covers::new(), BTreeMap::new());
    for (index, ((element, area), rules)) in elements.iter().zip(areas).zip(rules).enumerate() {
        let mut parts = area.unwrap_or_default();
        if let Some((path, style)) = line(element) {
            match work.step(|meter| bands(path, style, meter)) {
                Ok(bands) => {
                    parts.extend(bands.iter().flatten().flat_map(|band| band.parts.iter().cloned()));
                    drawn.insert(index, bands);
                }
                Err(failed) => said.extend(unfound(&failed, index)),
            }
        }
        // What is too small to sew hides nothing.
        let smallest = rules.as_ref().map_or(0.0, |rules| rules.auto_min_area_mm2);
        parts.retain(|part| !speck(part.area(), smallest));
        covers.extend(Cover::of(parts).map(|cover| (index, cover)));
    }
    joined_borders(&mut sewing, elements, rules, &covers, (work, said));
    let mut sewn: BTreeMap<usize, Drawn> = sewing.iter().filter_map(|(index, element)| Some((*index, Drawn::of(element)?))).collect();
    let mut found = Shown { elements: Vec::with_capacity(sewing.len()), ends: Ends::new(), cut: 0 };
    let mut lines = Vec::new();
    for (index, element) in sewing {
        let (Some((path, style)), Some(rules), Some(bands)) = (line(&element), clean(rules, index), drawn.get(&index)) else {
            found.elements.push((index, element));
            continue;
        };
        let colour = element.thread.color;
        let cut = work.step(|meter| {
            let beside = beside(&sewn, index, &covers, meter)?;
            cut((path, style, bands), index, &covers, (&in_its_colour(&lines, colour), &beside), rules.auto_min_area_mm2, meter)
        });
        lines.push((index, colour));
        let cut = cut.unwrap_or_else(|failed| {
            said.extend(unfound(&failed, index));
            None
        });
        let Some(Cut { path, ends, parts }) = cut else {
            found.elements.push((index, element));
            continue;
        };
        covers.remove(&index);
        covers.extend(Cover::of(parts).map(|cover| (index, cover)));
        if let Some(line) = sewn.get_mut(&index) {
            (line.path, line.ends) = (path.clone(), ends.clone());
        }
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
            let border = joined(union([cover.parts.as_slice()], meter))?;
            let left = joined(difference(&border, &over, meter))?;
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

/// The line along a path drawn with a style, whose subpaths cover `bands`, at the place `index` in the design, cut to what
/// shows of it among `covers`;
/// `None` when it is sewn as drawn. The `lines` before it sew in its colour, those that may run `beside` it hide it there, and a part of it under `smallest` square
/// millimetres doesn't show.
fn cut(
    (path, style, bands): (&Path, Style, &[Option<Cover>]),
    index: usize,
    covers: &Covers,
    (lines, beside): (&[usize], &Beside),
    smallest: f64,
    meter: &mut Meter,
) -> Result<Option<Cut>, Failed> {
    let (mut made, mut changed) = (Cut { path: Path { subpaths: Vec::new() }, ends: Vec::new(), parts: Vec::new() }, false);
    for (at, (subpath, own)) in path.subpaths.iter().zip(bands).enumerate() {
        // The shapes after it, its own subpaths after this one, those before as they sew, and the lines in its colour.
        let cut = if let Some(own) = own {
            let mut hiding = over(covers.range(index + 1..).map(|(_, cover)| cover), &own.bounds, meter)?;
            hiding.extend(over(bands.iter().skip(at + 1).flatten(), &own.bounds, meter)?);
            hiding.extend_from_slice(&made.parts);
            for &line in lines {
                hiding.extend(still(covers, line, index, &own.bounds, meter)?);
            }
            pieces(subpath, style, (own, &hiding, smallest), beside, meter)?
        } else {
            None
        };
        changed |= cut.is_some();
        if cut.is_none() {
            made.parts.extend(own.iter().flat_map(|own| own.parts.iter().cloned()));
        }
        for (piece, _) in cut.iter().flatten() {
            made.parts.extend(covering(piece, style, meter)?.into_iter().flat_map(|cover| cover.parts));
        }
        for (piece, ends) in cut.unwrap_or_else(|| vec![(subpath.clone(), [false; 2])]) {
            made.path.subpaths.push(piece);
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
    if since.is_empty() {
        return Ok(cover.parts.clone());
    }
    joined(difference(&joined(union([cover.parts.as_slice()], meter))?, &since, meter))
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

/// The stretch of a subpath from `from` to `to` along it: in 2 where it goes on over the start of one that is `long`.
fn round_start(from: f64, to: f64, long: f64) -> Vec<(f64, f64)> {
    if to <= long { vec![(from, to)] } else { vec![(from, long), ((from - long).max(0.0), to - long)] }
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
/// It covers `own`, `hiding` lies over it, other lines run `beside` it, and a part of it under `smallest` square millimetres doesn't show.
fn pieces(
    subpath: &Subpath,
    style: Style,
    (own, hiding, smallest): (&Cover, &[Polygon], f64),
    beside: &Beside,
    meter: &mut Meter,
) -> Result<Option<Vec<Piece>>, Failed> {
    // Only what lies near the subpath can hide it.
    let hiding = windowed(hiding.to_vec(), &around(&own.bounds, SLACK), meter)?;
    let hiding = joined(each_buffered(&hiding, SLIP, Corners::ROUND, meter))?;
    let shows = if hiding.is_empty() { own.parts.clone() } else { joined(difference(&own.parts, &hiding, meter))? };
    // A part too small to sew doesn't show, but for a subpath that is no larger: what sews it says that it is left out.
    let small = speck(area_of(&own.parts), smallest);
    let (shows, lost): (Vec<Polygon>, Vec<Polygon>) = shows.into_iter().partition(|part| small || !speck(part.area(), smallest));
    if shows.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let doubtful: Vec<Envelope> = hiding.iter().chain(&lost).map(|part| Envelope::of(&part.outline)).collect();
    let half = style.width.get() / 2.0;
    // As far as its caps paint, straight on, so that a cap that shows keeps its end.
    let cap = if subpath.closed || style.cap == Cap::Butt { 0.0 } else { half };
    let Some((start, end)) = end_directions(subpath, meter)? else { return Ok(None) };
    let mut points = flattened(subpath, meter)?;
    points.splice(0..0, points.first().and_then(|&first| along(first, start, -cap)));
    points.extend(points.last().and_then(|&last| along(last, end, cap)));
    let mut line = Along::new(&points, meter)?;
    let long = line.length();
    let (count, step) = steps(long);
    let mut looks = looks(&line, (count, step), (subpath.closed, cap), (&shows, &doubtful, half), beside, meter)?;
    // How far before the subpath's start the line starts.
    let mut offset = cap;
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
        offset = -middle;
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
    let stretches = Stretches::of(subpath, meter)?;
    let mut sewn = Vec::with_capacity(runs.len());
    for run in &runs {
        let cut = ends(run);
        let from = match (run.folded, cut[0]) {
            (true, _) => run.from,
            (_, true) => run.from - KEEP,
            _ => cap,
        };
        // The subpath ends before its cap does, and nothing is taken from beyond its end.
        let to = if cut[1] { run.to + KEEP } else { long };
        // Between its detours, from where the subpath starts.
        let starts = std::iter::once(from).chain(run.detours.iter().map(|detour| detour.1));
        let stops = run.detours.iter().map(|detour| detour.0).chain(std::iter::once(to));
        let between: Vec<(f64, f64)> = starts.zip(stops).flat_map(|(from, to)| round_start(from - offset, to - offset, long)).collect();
        sewn.extend(stretches.joined(&between, meter)?.map(|piece| (piece, cut)));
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
    /// nothing, and neither do those before it, a distance under 0 away. Nor does a cap that goes the same way, so a line that ends where it starts keeps both its ends.
    fn under(&self, later: &Spot, apart: f64) -> Option<Look> {
        let ((x, y), (u, v)) = (self.way, later.way);
        if apart <= 0.0 || self.here.distance(later.here) >= SLIP || (x * v - y * u).abs() > ALONG_ITSELF {
            None
        } else if (x * u + y * v).is_sign_negative() {
            Some(Look::Folded)
        } else {
            (apart > SAVES && !later.cap).then_some(Look::Hidden)
        }
    }

    /// Whether the place `other` of another line lies beside this one, less than `by` away and going the same way or back: square to
    /// this line's way, so that a line that ends here isn't beside it past its end.
    fn runs_with(&self, other: &Spot, by: f64) -> bool {
        let ((x, y), (u, v)) = (self.way, other.way);
        let (dx, dy) = (other.here.x() - self.here.x(), other.here.y() - self.here.y());
        self.here.distance(other.here) < by && (x * v - y * u).abs() <= ALONG_ITSELF && (dx * x + dy * y).abs() <= STEP
    }
}

/// A line of a design: as it is drawn, and once it was cut, as it sews.
struct Drawn {
    colour: Rgb,
    width: f64,
    path: Path,
    /// Which ends of its subpaths were cut; none for a line that sews as drawn.
    ends: Vec<[bool; 2]>,
}

impl Drawn {
    /// `element` when it is a line that automatic digitizing sews.
    fn of(element: &Element) -> Option<Drawn> {
        line(element).map(|(path, style)| Drawn { colour: element.thread.color, width: style.width.get(), path: path.clone(), ends: Vec::new() })
    }
}

/// The places along the other lines in a line's colour that hide it where it runs `by` millimetres or less beside them.
#[derive(Default)]
struct Beside {
    /// Those of each line, one for each of its subpaths.
    lines: Vec<Vec<Spot>>,
    by: f64,
}

/// The places of the other `lines` that may run beside the one at the place `index`: of those in its colour, about as wide as it
/// or wider, and near it. A line drawn before it counts where it sews and still shows, by `covers`: where that gave way to this one,
/// this one has to sew. A unit of `meter` for each place.
fn beside(lines: &BTreeMap<usize, Drawn>, index: usize, covers: &Covers, meter: &mut Meter) -> Result<Beside, Failed> {
    let (Some(own), Some(cover)) = (lines.get(&index), covers.get(&index)) else { return Ok(Beside::default()) };
    let mut found = Beside { lines: Vec::new(), by: BESIDE * own.width };
    for (&at, other) in lines {
        meter.charge(1)?;
        let alike = at != index && other.colour == own.colour && other.width >= AS_WIDE * own.width;
        if !alike || !covers.get(&at).is_some_and(|other| near(&cover.bounds, 0.0, &other.bounds)) {
            continue;
        }
        let shows = if at < index { Some(still(covers, at, index, &cover.bounds, meter)?) } else { None };
        for (nth, subpath) in other.path.subpaths.iter().enumerate() {
            // What it sews on past a cut lies under the line it gave way to, and hides nothing of that.
            let under = other.ends.get(nth).map_or([0.0; 2], |cut| cut.map(|cut| if cut { KEEP } else { 0.0 }));
            let points = flattened(subpath, meter)?;
            let line = Along::new(&points, meter)?;
            let (count, step) = steps(line.length());
            let mut spots = Vec::new();
            for nth in 0..count {
                meter.charge(1)?;
                let at = (nth as f64 + 0.5) * step;
                let here = line.point(at);
                if at < under[0] || at > line.length() - under[1] || !near(&cover.bounds, 0.0, &Envelope::of(&[here])) {
                    continue;
                }
                meter.charge(shows.as_ref().map_or(0, Vec::len) as u64)?;
                if shows.as_ref().is_none_or(|shows| shows.iter().any(|part| part.covers(here))) {
                    spots.push(Spot { at, here, way: line.way(at).unwrap_or_default(), cap: false });
                }
            }
            found.lines.push(spots);
        }
    }
    Ok(found)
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
/// with only `shows` of the line, which reaches `half` its width to each side, outside what hides it. Away from the
/// `doubtful` boxes and the lines `beside` it all of it shows.
fn looks(
    line: &Along<'_>,
    (count, step): (usize, f64),
    (closed, cap): (bool, f64),
    (shows, doubtful, half): (&[Polygon], &[Envelope], f64),
    beside: &Beside,
    meter: &mut Meter,
) -> Result<Vec<Look>, Failed> {
    let long = line.length();
    let spot = |nth: usize| {
        let at = (nth as f64 + 0.5) * step;
        Spot { at, here: line.point(at), way: line.way(at).unwrap_or_default(), cap: past(at, long, cap) }
    };
    meter.charge(count as u64)?;
    let spots: Vec<Spot> = (0..count).map(spot).collect();
    let rows = rows(&spots);
    let others: Vec<_> = beside.lines.iter().map(|spots| self::rows(spots)).collect();
    let (mut looks, mut twice) = (Vec::with_capacity(count), Vec::new());
    for (nth, spot) in spots.iter().enumerate() {
        let side = (-spot.way.1, spot.way.0);
        let across: Vec<Point> = [-half, half].iter().filter_map(|&by| along(spot.here, side, by)).collect();
        meter.charge(doubtful.len() as u64)?;
        let doubted = doubtful.iter().any(|bounds| near(&Envelope::of(&across), 0.0, bounds));
        let mut look = if doubted && inside(&across, shows, meter)?.is_empty() { Look::Hidden } else { Look::Shows };
        let here = Envelope::of(&[spot.here]);
        for (row, bounds) in rows.iter().skip(nth / TOGETHER) {
            meter.charge(1)?;
            if !near(&here, SLIP, bounds) {
                continue;
            }
            meter.charge(row.len() as u64)?;
            for later in *row {
                let under = spot.under(later, apart(spot.at, later.at, closed.then_some(long)));
                look = if look == Look::Folded { look } else { under.unwrap_or(look) };
            }
        }
        let mut by = Vec::new();
        for (line, rows) in others.iter().enumerate() {
            for (row, bounds) in rows {
                meter.charge(1)?;
                if near(&here, beside.by, bounds) {
                    meter.charge(row.len() as u64)?;
                    if row.iter().any(|other| spot.runs_with(other, beside.by)) {
                        by.push(line);
                        break;
                    }
                }
            }
        }
        if !by.is_empty() {
            look = Look::Hidden;
            twice.push((nth, by));
        }
        looks.push(look);
    }
    closed_up(&mut looks, &twice, (2.0 * half / step, cap / step, closed));
    Ok(looks)
}

/// Hides what shows for fewer than `short` places in a row, less than the line is wide, between 2 of the places `twice` that one line
/// beside hides both of: that line's width covers the way between. Each place comes with the lines that hide it. On a `closed` line
/// the first place comes after the last. On an open one the `cap` at an end, that many places, is hidden where the end itself is, for
/// alone it would sew as a knob. Any more that shows there sews: the corner that the line ends at may need it.
fn closed_up(looks: &mut [Look], twice: &[(usize, Vec<usize>)], (short, cap, closed): (f64, f64, bool)) {
    let count = looks.len();
    let (Some((first, before)), Some((last, after))) = (twice.first(), twice.last()) else { return };
    let share = |one: &[usize], other: &[usize]| one.iter().any(|line| other.contains(line));
    let between = twice.iter().zip(twice.iter().skip(1)).filter(|((_, one), (_, other))| share(one, other));
    let between = between.map(|((from, _), (to, _))| from + 1..*to);
    let round = (closed && share(before, after)).then_some(last + 1..first + count);
    let ends = [0..*first, last + 1..count].into_iter().filter(|end| !closed && end.len() as f64 <= cap + 1.0);
    for gap in between.chain(round).filter(|gap| (gap.len() as f64) < short).chain(ends) {
        for at in gap {
            if let Some(look) = looks.get_mut(at % count).filter(|look| **look == Look::Shows) {
                *look = Look::Hidden;
            }
        }
    }
}

/// How many places are looked at along a line `long` millimetres, and how far apart they lie.
fn steps(long: f64) -> (usize, f64) {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A length in steps, from 1 on.
    let count = (long / STEP).ceil().max(1.0) as usize;
    (count, long / count as f64)
}

/// `spots` a few in a row, each with the box round them.
fn rows(spots: &[Spot]) -> Vec<(&[Spot], Envelope)> {
    spots.chunks(TOGETHER).map(|row| (row, Envelope::of(&row.iter().map(|spot| spot.here).collect::<Vec<_>>()))).collect()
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
