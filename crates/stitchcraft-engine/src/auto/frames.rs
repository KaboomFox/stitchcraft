//! Frames sewn as satin (`REQ-AUTO-250` to `REQ-AUTO-252`).
//!
//! Design: `docs/src/design/image-to-embroidery.md` › Frames sew as satin. A trace gives a patch's border as an area: a
//! ring with a hole. Sewn as rows it lay level all round, long flat rows along the top and the foot, short ones up the
//! sides, and stairs wherever it slants or bends. Drawn as a stroke the same border is one satin column with mitred
//! corners. So an area that is a frame sews as the closed line it is, along its middle.
//!
//! A frame is told from a letter by the room inside it ([`ROOM`]), and from the paper left round a rounded patch by
//! being as wide along most of its length ([`EVEN`]). 4 things leave a ring its rows, each said with `SC-I0932` but the
//! first:
//!
//! - It is a strip of the ground between 2 frames ([`strip`]). As satin it covered the thin lines beside it.
//! - Scraps line it ([`lined`]): thin bits of a third thread, as the blur of a photo file leaves them between 2 colours.
//!   They sew after the frame and stood on its satin, where rows drew them in.
//! - Its column would lean ([`laid`]). A few middles make mitred corners whose rungs miss a rail, and the satin column
//!   says so only once it is sewn, so each frame's column is sewn here first.
//! - A ring it touches keeps its rows. Sewn alone as satin, a frame hid half of it.
//!
//! Frames that touch lie on each other at their corners, with the ground beneath, and sewed more than 4 fills there. So
//! the ground stops short under a frame that touches another ring ([`touching`], `REQ-AUTO-254`).
//!
//! All the frames of a design are found together, with one budget's work, since what lies beside a ring decides. When
//! that is spent every frame keeps its rows, and `SC-I0932` says so.

use std::borrow::Cow;
use std::collections::BTreeMap;

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Meter, Mm, Point};
use stitchcraft_plan::profiles::REFERENCE;

use super::guides::Guides;
use super::neighbours::TOUCHING;
use super::rules::{self, Breadth, Fired, Measures, RuleId, thousandths};
use super::{AutoParams, Digitized, EDGE_REACH, Stitches, Style, columns, keep_after, micrometres, numbered, outline, parts_of, rows, split_after};
use crate::design::{Cap, DesignSettings, Element, FillRule, Join, Path, Segment, Shape, Subpath};
use crate::generate::generate_with;
use crate::generators::{Neighbours, mm};
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::{Polygon, ops};
use crate::normalize::simplify::simplify;
use crate::normalize::stroke::distance_to_segment;

/// The least room inside a frame, the smaller side of the box round its hole, in millimetres. Measured on 109 pictures,
/// the rings of letters and of small drawings leave 13.7 mm at the most, and those of frames 22.9 mm at the least.
pub const ROOM: f64 = 15.0;

/// The narrowest frame, in millimetres. A narrower ring is a line, which rows sew no wider than a column would: the
/// narrowest column, `min_satin_stroke_width_mm`, with its pull compensation covers more than twice such a line.
pub const NARROWEST: f64 = 0.8;

/// The widest frame, in millimetres. Its column sews a tenth more on either side, at most 0.4 mm, so its stitches stay
/// under 6.3 mm. At 6 mm they were 7 mm long, the machine's limit, and a rounded corner showed a nick.
pub const WIDEST: f64 = 5.5;

/// The share of its length along which a frame is as wide as on average. A square patch with rounded corners is wider at
/// them, and even along 0.79 to 0.86 of its length. The paper round it is even along less than 0.1.
const EVEN: f64 = 0.6;

/// How far half a frame's width may lie from the average where it is even: a share of it, and at least a distance in
/// millimetres, a quarter of a thread.
const EVEN_WITHIN: (f64, f64) = (0.2, EDGE_REACH);

/// The most of a frame's edges that scraps may line, as a share. None lines the frames of a clean picture, and those
/// they do line in a photo file are lined along 0.07 or more.
const SCRAPS: f64 = 0.05;

/// How far apart places are looked at along a ring, in millimetres.
const STEP: f64 = 0.5;

/// How far a frame's middle is smoothed in each try, in millimetres: as good as not, then by a quarter and by half a
/// thread, which the thread hides.
const SMOOTHED: [f64; 3] = [0.03, EDGE_REACH, 2.0 * EDGE_REACH];

/// How far apart the boxes of 2 rings, one inside the other, may lie for the rings to touch, in millimetres: the overlap
/// an area reaches under its neighbours with.
const BESIDE: f64 = 1.0;

/// How far outside a hole a ring's box may lie and still be in it, in millimetres: a thread and a little.
const INSIDE: f64 = 0.5;

/// The share of the room inside a ring that an area in its own thread fills when the ring is a strip of that ground.
const GROUND: f64 = 0.8;

/// The point a sharp corner of a frame is drawn to, in half widths: a miter's limit in SVG.
const MITER: f64 = 4.0;

/// Whether a shape with the rules `rules` sews its frames as satin: `auto_satin_frames` on, and its narrow parts as rows.
/// With rows off every narrow part is satin columns already.
pub(super) fn on(rules: &AutoParams) -> bool {
    rules.auto_satin_frames && rows::on(rules)
}

/// The frames of an area, and its other parts.
#[derive(Default)]
pub(super) struct Framed {
    frames: Vec<Frame>,
    rest: Vec<Polygon>,
    /// Whether one of its frames touches another ring ([`touching`]).
    touching: bool,
}

/// How the frames of an area lie beside their neighbours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lying {
    /// How far the inner edge of one of them lies past its column's at the most ([`Ring::miss`]).
    pub(super) miss: f64,
    /// Whether one of them touches another ring ([`touching`]).
    pub(super) touching: bool,
}

/// A frame, and what sews it.
struct Frame {
    part: Polygon,
    /// Its ring's [`Ring::width`].
    width: f64,
    /// Its ring's [`Ring::miss`].
    miss: f64,
    /// Its column, or a column for each side when its corners can't be mitred in one.
    sewn: Vec<Element>,
    said: Vec<Diagnostic>,
}

impl Frame {
    /// The rule it sews by, with its width.
    fn fired(&self) -> Fired {
        let measures = Measures { width: self.width, ..Measures::of_breadth(self.part.area(), Breadth::Medium) };
        Fired { rule: RuleId::Frame, measures: Some(measures) }
    }
}

/// The middle of an even ring with a frame's room and width.
struct Ring {
    middle: Vec<Point>,
    width: f64,
    /// How far its inner edge lies past half its width from its middle at the most: a rounded frame is drawn wider at its
    /// corners than on its sides, and a column has one width.
    miss: f64,
}

/// A part of an area beside the others.
struct Part<'e> {
    /// The area's place in the design.
    index: usize,
    element: &'e Element,
    rules: &'e AutoParams,
    polygon: Polygon,
    ring: Option<Ring>,
}

/// Why a ring keeps its rows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kept {
    Scraps,
    Leans,
    Beside,
}

impl Kept {
    /// What is said of the frame `width` millimetres wide of `id`.
    fn said(self, id: &ElementId, width: f64) -> Diagnostic {
        let why = match self {
            Kept::Scraps => "thin scraps of other threads lie along it and would stand on the satin",
            Kept::Leans => "the stitches of its satin column would lean along it",
            Kept::Beside => "a frame it touches keeps its rows, and the satin would cover half of that one",
        };
        let width = mm((width * 10.0).round() / 10.0);
        Diagnostic::new(Code::AutoFrameRows, format!("This frame, {width} mm wide, sews as rows and not as a satin column: {why}."))
            .with_element(id.clone())
    }
}

/// The frames of each automatic area of `elements` that has one, by its place in the design, each area by its `rules`, in a
/// design with `settings`, but those that one of `guides` steers; and what is said of the frames that keep their rows.
/// Without `auto_satin_frames` anywhere nothing is looked at.
pub(super) fn found(
    elements: &[(usize, Cow<'_, Element>)],
    rules: &[Option<AutoParams>],
    guides: &Guides,
    settings: &DesignSettings,
    budget: &Budget,
) -> (BTreeMap<usize, Framed>, Vec<Diagnostic>) {
    let mut said = Vec::new();
    match looked(elements, rules, guides, settings, (budget, &mut budget.meter()), &mut said) {
        Ok(framed) => (framed, said),
        Err(_) => {
            let message = format!(
                "Finding the frames of the design needed more than the work budget of {} units, so every frame sews as rows and not as a satin column.",
                budget.max_work
            );
            (BTreeMap::new(), vec![Diagnostic::new(Code::AutoFrameRows, message)])
        }
    }
}

/// [`found`] with `meter`'s work.
fn looked(
    elements: &[(usize, Cow<'_, Element>)],
    rules: &[Option<AutoParams>],
    guides: &Guides,
    settings: &DesignSettings,
    (budget, meter): (&Budget, &mut Meter),
    said: &mut Vec<Diagnostic>,
) -> Result<BTreeMap<usize, Framed>, Exhausted> {
    // Most designs, a photo among them, have no ring, so the others' parts are found only beside one.
    let (large, small): (Vec<_>, Vec<_>) = elements
        .iter()
        .filter_map(|(index, element)| {
            let rules = rules.get(*index)?.as_ref().filter(|rules| on(rules))?;
            let Shape::Fill { path, .. } = &element.shape else { return None };
            Some((*index, element.as_ref(), rules, across(&path.points().collect::<Vec<_>>())))
        })
        .partition(|(.., across)| *across >= ROOM);
    let mut parts = Vec::new();
    for (index, element, rules, _) in large {
        for polygon in polygons(element, meter)? {
            let steered = !guides.is_empty() && guides.crossing(&polygon, None, meter)?.is_some();
            let ring = if steered { None } else { ring(&polygon, meter)? };
            parts.push(Part { index, element, rules, polygon, ring });
        }
    }
    if parts.iter().all(|part| part.ring.is_none()) {
        return Ok(BTreeMap::new());
    }
    for (index, element, rules, _) in small {
        parts.extend(polygons(element, meter)?.into_iter().map(|polygon| Part { index, element, rules, polygon, ring: None }));
    }
    // In the order they are painted, as what is said of them is.
    parts.sort_by_key(|part| part.index);
    let mut frames: Vec<Option<Frame>> = Vec::with_capacity(parts.len());
    // The rings that keep their rows, but the strips of a ground: a frame that touches one keeps its own.
    let mut kept: Vec<Option<Kept>> = Vec::with_capacity(parts.len());
    for (at, part) in parts.iter().enumerate() {
        let (frame, why) = match &part.ring {
            None => (None, None),
            Some(_) if strip(&parts, at, meter)? => (None, None),
            Some(_) if thousandths(lined(&parts, at, meter)?) > thousandths(SCRAPS) => (None, Some(Kept::Scraps)),
            Some(ring) => match laid(part, ring, settings, (budget, meter))? {
                Some(frame) => (Some(frame), None),
                None => (None, Some(Kept::Leans)),
            },
        };
        frames.push(frame);
        kept.push(why);
    }
    // Each pass takes one frame at the most.
    for _ in &parts {
        let Some(at) = beside_rows(&parts, &frames, &kept, meter)? else { break };
        if let (Some(frame), Some(kept)) = (frames.get_mut(at), kept.get_mut(at)) {
            (*frame, *kept) = (None, Some(Kept::Beside));
        }
    }
    let touching = touching(&parts, &frames, meter)?;
    let mut framed: BTreeMap<usize, Framed> = BTreeMap::new();
    for (((part, frame), kept), touches) in parts.into_iter().zip(frames).zip(kept).zip(touching) {
        if let (Some(kept), Some(ring)) = (kept, &part.ring) {
            said.push(kept.said(&part.element.id, ring.width));
        }
        let own = framed.entry(part.index).or_default();
        match frame {
            Some(frame) => {
                own.frames.push(frame);
                if touches {
                    own.touching = true;
                }
            }
            None => own.rest.push(part.polygon),
        }
    }
    framed.retain(|_, framed| !framed.frames.is_empty());
    Ok(framed)
}

/// The parts of `element`, an area: none where the region code can't join them, a bug that its fill says.
fn polygons(element: &Element, meter: &mut Meter) -> Result<Vec<Polygon>, Exhausted> {
    let Shape::Fill { path, rule, .. } = &element.shape else { return Ok(Vec::new()) };
    Ok(parts_of(path, *rule, meter)?.unwrap_or_default())
}

/// `polygon` as a ring: one hole with a frame's room in it, and a frame's width, even along [`EVEN`] of its middle.
fn ring(polygon: &Polygon, meter: &mut Meter) -> Result<Option<Ring>, Exhausted> {
    let [hole] = polygon.holes.as_slice() else { return Ok(None) };
    let width = thickness(std::slice::from_ref(polygon));
    if !(micrometres(NARROWEST)..=micrometres(WIDEST)).contains(&micrometres(width)) || micrometres(across(hole)) < micrometres(ROOM) {
        return Ok(None);
    }
    let whole = Polygon { outline: polygon.outline.clone(), holes: Vec::new() };
    let Ok(moved) = ops::buffered(std::slice::from_ref(&whole), -width / 2.0, meter)? else { return Ok(None) };
    let [Polygon { outline: middle, .. }] = moved.as_slice() else { return Ok(None) };
    let half = width / 2.0;
    let within = (EVEN_WITHIN.0 * half).max(EVEN_WITHIN.1);
    let (mut even, mut all) = (0_u32, 0_u32);
    for place in places(middle) {
        let [outer, inner] = [away(place, &polygon.outline, meter)?, away(place, hole, meter)?];
        all += 1;
        even += u32::from((outer - half).abs() <= within && (inner - half).abs() <= within);
    }
    if !mostly(even, all) {
        return Ok(None);
    }
    // From the inner edge a sharp corner's sides are as far as any, and from the middle its inner corner is not.
    let mut miss = 0.0_f64;
    for place in places(hole) {
        miss = miss.max(away(place, middle, meter)? - half);
    }
    Ok(Some(Ring { middle: middle.clone(), width, miss }))
}

/// Whether `even` of a ring's `all` places are [`EVEN`] of them or more.
fn mostly(even: u32, all: u32) -> bool {
    f64::from(even) >= EVEN * f64::from(all)
}

/// Whether the ring `at` is a strip of the ground between 2 frames: it lies in the hole of another ring, and an area in its
/// own thread fills most of the room inside it.
fn strip(parts: &[Part<'_>], at: usize, meter: &mut Meter) -> Result<bool, Exhausted> {
    meter.charge(parts.len() as u64)?;
    let Some(part) = parts.get(at) else { return Ok(false) };
    let Some(hole) = part.polygon.holes.first() else { return Ok(false) };
    let (mine, room) = (Envelope::of(&part.polygon.outline), grown(&Envelope::of(hole), INSIDE));
    let others = || parts.iter().enumerate().filter(|(n, _)| *n != at).map(|(_, other)| other);
    let in_ring = others()
        .any(|other| other.ring.is_some() && other.polygon.holes.first().is_some_and(|hole| grown(&Envelope::of(hole), INSIDE).covers(&mine)));
    let fills = |other: &Part<'_>| room.covers(&Envelope::of(&other.polygon.outline)) && across(&other.polygon.outline) >= GROUND * across(hole);
    Ok(in_ring && others().any(|other| other.element.thread.color == part.element.thread.color && fills(other)))
}

/// How much of the edges of the ring `at` scraps line, as a share of their length: the edges of the parts of other threads
/// narrower than [`NARROWEST`] that touch it. A thin line drawn round a room of its own is no scrap.
fn lined(parts: &[Part<'_>], at: usize, meter: &mut Meter) -> Result<f64, Exhausted> {
    let Some(part) = parts.get(at) else { return Ok(0.0) };
    let bounds = grown(&Envelope::of(&part.polygon.outline), TOUCHING);
    let mut lined = 0.0;
    for other in parts {
        meter.charge(1)?;
        if rooms(other) || other.element.thread.color == part.element.thread.color || line(std::slice::from_ref(&other.polygon)).is_none() {
            continue;
        }
        for (place, length) in other.polygon.rings().flat_map(steps) {
            if bounds.holds(place) && beside(place, &part.polygon, meter)? {
                lined += length;
            }
        }
    }
    Ok(lined / part.polygon.rings().map(length).sum::<f64>())
}

/// Whether `place` lies on an edge of `polygon`.
fn beside(place: Point, polygon: &Polygon, meter: &mut Meter) -> Result<bool, Exhausted> {
    for ring in polygon.rings() {
        if away(place, ring, meter)? <= TOUCHING {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The first of `frames` that touches a ring of another thread that keeps its rows.
fn beside_rows(parts: &[Part<'_>], frames: &[Option<Frame>], kept: &[Option<Kept>], meter: &mut Meter) -> Result<Option<usize>, Exhausted> {
    let rows: Vec<&Part<'_>> = parts.iter().zip(kept).filter(|(_, kept)| kept.is_some()).map(|(part, _)| part).collect();
    for (at, (part, frame)) in parts.iter().zip(frames).enumerate() {
        meter.charge(rows.len() as u64)?;
        let touches = |other: &&Part<'_>| other.element.thread.color != part.element.thread.color && nested(&part.polygon, &other.polygon);
        if frame.is_some() && rows.iter().any(touches) {
            return Ok(Some(at));
        }
    }
    Ok(None)
}

/// Which of `frames`, those of `parts`, touch another ring: a frame, a strip of the ground or a thin line, round a room each.
/// The ground stops short under them (`REQ-AUTO-254`). The picture's ground round a frame is no ring.
fn touching(parts: &[Part<'_>], frames: &[Option<Frame>], meter: &mut Meter) -> Result<Vec<bool>, Exhausted> {
    let thin = |part: &Part<'_>| rooms(part) && line(std::slice::from_ref(&part.polygon)).is_some();
    let rings: Vec<(usize, &Part<'_>)> = parts.iter().enumerate().filter(|(_, part)| part.ring.is_some() || thin(part)).collect();
    let mut touching = Vec::with_capacity(parts.len());
    for (at, (part, frame)) in parts.iter().zip(frames).enumerate() {
        meter.charge(rings.len() as u64)?;
        // A thin ring fills its own hole to a millimetre.
        touching.push(frame.is_some() && rings.iter().any(|(other, ring)| *other != at && nested(&part.polygon, &ring.polygon)));
    }
    Ok(touching)
}

/// Whether `part` closes round a room as large as a frame's.
fn rooms(part: &Part<'_>) -> bool {
    part.polygon.holes.iter().any(|hole| across(hole) >= ROOM)
}

/// Whether one of 2 rings fills the hole of the other, by their boxes.
fn nested(a: &Polygon, b: &Polygon) -> bool {
    let fills = |ring: &Polygon, inner: &Polygon| {
        let outline = Envelope::of(&inner.outline);
        ring.holes.iter().map(|hole| Envelope::of(hole)).any(|hole| grown(&outline, BESIDE).covers(&hole) && grown(&hole, BESIDE).covers(&outline))
    };
    fills(a, b) || fills(b, a)
}

/// The frame of `part`, whose ring is `ring`, sewn as a satin column along its middle: the first of the tries of [`SMOOTHED`]
/// that sews without a leaning or an overlong stitch (`SC-W0208`, `SC-W0209`), or `None` when none does. A traced corner is
/// often several small turns a fraction of a millimetre apart, and a smoother middle has other rungs.
fn laid(part: &Part<'_>, ring: &Ring, settings: &DesignSettings, (budget, meter): (&Budget, &mut Meter)) -> Result<Option<Frame>, Exhausted> {
    let narrowest = settings.min_satin_stroke_width.get();
    // A frame as narrow as a line is a column all the same, the narrowest there is.
    let width = (ring.width * 1000.0).round().max((narrowest * 1000.0).round() + 1.0) / 1000.0;
    let Ok(width) = Mm::new(width) else { return Ok(None) };
    let style = Style { width, join: Join::Miter { limit: MITER }, cap: Cap::Butt, split: false, slim: false };
    let element = Element { params: split_after(&part.element.params).0, ..part.element.clone() };
    for tolerance in SMOOTHED {
        let Some(line) = closed(&simplify(&ring.middle, tolerance, meter)?) else { continue };
        let made = columns(&element, &line, (style, &[]), part.rules, meter)?;
        if !made.elements.is_empty() && sound(&made.elements, settings, (budget, meter))? {
            let part = part.polygon.clone();
            return Ok(Some(Frame { part, width: ring.width, miss: ring.miss, sewn: made.elements, said: made.diagnostics }));
        }
    }
    Ok(None)
}

/// The closed line through `points`, whose last is its first.
fn closed(points: &[Point]) -> Option<Path> {
    let (&start, rest) = points.split_first()?;
    let segments = rest.iter().filter(|&&point| point != start).map(|&point| Segment::Line(point)).collect();
    Some(Path { subpaths: vec![Subpath { start, segments, closed: true }] })
}

/// Whether `made` are satin columns that sew without a leaning or an overlong stitch, each sewn alone with `meter`'s work.
fn sound(made: &[Element], settings: &DesignSettings, (budget, meter): (&Budget, &mut Meter)) -> Result<bool, Exhausted> {
    for element in made {
        let Ok(sewn) = generate_with(element, settings, REFERENCE, &Neighbours::default(), budget, meter) else { return Err(Exhausted::Work) };
        let bad = sewn.diagnostics.iter().any(|said| matches!(said.code, Code::SatinStitchesLean | Code::SatinStitchLong));
        if !matches!(element.shape, Shape::Stroke { .. }) || sewn.generated.is_none() || bad {
            return Ok(false);
        }
    }
    Ok(true)
}

/// What sews `element`, whose frames and other parts are `framed`: its other parts as `rest` makes them, then the columns
/// of its frames, the last keeping a trim or a stop after the shape; and the rules its other parts sewed by. `SC-I0912` names
/// a frame's rule after theirs.
pub(super) fn made(
    element: &Element,
    framed: Framed,
    meter: &mut Meter,
    rest: impl Fn(&Element, &mut Meter) -> Result<(Digitized, Vec<Fired>), Exhausted>,
) -> Result<(Digitized, Vec<Fired>), Exhausted> {
    if framed.frames.is_empty() {
        return rest(element, meter);
    }
    let (params, after) = split_after(&element.params);
    let (mut made, fired) = if framed.rest.is_empty() {
        (Digitized::default(), Vec::new())
    } else {
        let shape = Shape::Fill { path: outline(&framed.rest), rule: FillRule::NonZero, gradient: None };
        rest(&Element { shape, params, ..element.clone() }, meter)?
    };
    let miss = framed.frames.iter().map(|frame| frame.miss).fold(0.0, f64::max);
    made.frames = Some(Lying { miss, touching: framed.touching });
    let sewn: Vec<Fired> = framed.frames.iter().map(Frame::fired).collect();
    for frame in framed.frames {
        made.diagnostics.extend(frame.said);
        for column in frame.sewn {
            let id = if made.elements.is_empty() { Some(element.id.clone()) } else { numbered(&element.id, made.elements.len() + 1) };
            // A numbered id fits by construction ([`numbered`]); one that did not would only leave the column out.
            let Some(id) = id else { continue };
            made.add(Element { id, ..column }, Some(frame.part.clone()));
        }
    }
    // One notice for the shape: the other parts' own gives way to one of them all.
    made.diagnostics.retain(|said| said.code != Code::AutoRule);
    made.diagnostics.extend(rules::said(&element.id, &[fired.as_slice(), sewn.as_slice()].concat()));
    made.stitches = made.stitches.or(Some(Stitches::Satin));
    keep_after(&mut made.elements, &after);
    Ok((made, fired))
}

/// The width of `parts` on average, were they lines: twice their area over the length of their rings.
fn thickness(parts: &[Polygon]) -> f64 {
    2.0 * ops::area_of(parts) / parts.iter().flat_map(Polygon::rings).map(length).sum::<f64>()
}

/// The width of `parts` when they are a line, narrower on average than a frame is, to the micrometre.
pub(super) fn line(parts: &[Polygon]) -> Option<f64> {
    Some(thickness(parts)).filter(|width| micrometres(*width) < micrometres(NARROWEST))
}

/// The length of `ring`.
fn length(ring: &[Point]) -> f64 {
    ring.windows(2).map(|side| if let [a, b] = side { a.distance(*b) } else { 0.0 }).sum()
}

/// Places along `ring`, no farther apart than [`STEP`], each the middle of its stretch, and how long that is.
fn steps(ring: &[Point]) -> impl Iterator<Item = (Point, f64)> + '_ {
    ring.windows(2).filter_map(|side| if let [a, b] = side { Some((*a, *b)) } else { None }).flat_map(|(a, b)| {
        let long = a.distance(b);
        let count = (long / STEP).ceil().max(1.0);
        std::iter::successors(Some(0.5), move |at| Some(at + 1.0))
            .take_while(move |at| *at < count)
            .map(move |at| (a.lerp(b, at / count), long / count))
    })
}

/// The places of [`steps`].
fn places(ring: &[Point]) -> impl Iterator<Item = Point> + '_ {
    steps(ring).map(|(place, _)| place)
}

/// How far `p` is from `ring`, a unit of `meter`'s work for every 8 of its sides.
fn away(p: Point, ring: &[Point], meter: &mut Meter) -> Result<f64, Exhausted> {
    meter.charge(1 + ring.len() as u64 / 8)?;
    Ok(ring.windows(2).filter_map(|side| if let [a, b] = side { Some(distance_to_segment(p, *a, *b)) } else { None }).fold(f64::INFINITY, f64::min))
}

/// The smaller side of the box round `ring`.
pub(super) fn across(ring: &[Point]) -> f64 {
    let bounds = Envelope::of(ring);
    (bounds.max_x - bounds.min_x).min(bounds.max_y - bounds.min_y)
}

/// `bounds`, `by` wider on each side.
fn grown(bounds: &Envelope, by: f64) -> Envelope {
    Envelope { min_x: bounds.min_x - by, min_y: bounds.min_y - by, max_x: bounds.max_x + by, max_y: bounds.max_y + by }
}

#[cfg(test)]
mod tests;
