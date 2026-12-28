//! The layers of a traced picture flattened before it is digitized (`REQ-AUTO-023`), said with `SC-I0908`.
//! Design: `docs/src/design/image-to-embroidery.md` › Layers.
//!
//! VectorCraft's Image Trace draws a picture's colours one of 2 ways. Its Overlapping method stacks each
//! colour whole under the colours drawn over it, and its Abutting method cuts a hole in each area for each
//! shape on it. Digitized as drawn, a stacked colour's stitches would be chosen for its whole shape, most of
//! it hidden, and a broad area with details on it splits into narrow columns between them, traced either
//! way. A digitizer fills such an area whole and sews the details on top. So before anything is digitized,
//! each automatic area is given what it sews, in 3 steps:
//!
//! 1. **What shows** ([`shown`]). The automatic areas drawn after an area are taken from it where they
//!    overlap it by more than [`TOUCHING`], as the order measures an overlap (`order::overlap`). A part of
//!    what is left no wider than [`TOUCHING`] anywhere is a hairline that rounding leaves where edges drawn
//!    as one meet, and shows nothing ([`hairlines`]). One that they cover whole sews nothing (`SC-I0904`).
//!    The picture's background is left out but for what shows of it inside the picture: its parts that come
//!    no nearer than the margin to the box's sides (`background`), as an abutting trace draws such a part as
//!    a shape of its own.
//! 2. **Details** ([`details`]). An area wider than its widest satin column somewhere, as it shows, has
//!    details: the automatic areas that fill one of its holes, what they leave of it no wider than
//!    [`TOUCHING`] or smaller than the area's smallest area. The hole is closed, so that the area's
//!    stitches are chosen for it whole. An area no wider than a satin column everywhere, such as a letter or
//!    an outline, keeps its holes: closed, it would be a broad fill under the shape inside it. Only the parts
//!    whose boxes meet the hole's are looked at, so a hole costs the work of the parts near it, not of the
//!    whole picture.
//! 3. **Moved back** ([`moved`]). An area sews before its details, so that they lie on it and the steps
//!    after this one cut it away under them (`under`). It moves back in paint order past its details, past
//!    the automatic areas whose part that shows doesn't overlap it, and past the other shapes whose boxes
//!    don't come within [`TOUCHING`] of its box, but never past a stop, nor when it has a stop after it. The
//!    areas move the largest first, so that an area moves before the areas inside it, which may then follow
//!    it. Once all have moved, a hole whose details don't all sew after its area stays open: sewn after
//!    them, the area would cover them. The area couldn't move back past them, or another area that holds one
//!    of them moved back past it.
//!
//! An area whose region changed is given its new outline. One whose region is what it was keeps its path as
//! drawn, so that a trace whose colours abut sews as before but for the holes its details fill.
//!
//! **Work.** Each area has the budget's work to itself for each step: what shows of it, its holes, its move
//! and what it is given to sew. It costs a unit for each shape and each part it looks past, and the work of
//! those near it. One that needs more for a step does without it, and that is said: one whose part that
//! shows can't be found is sewn as it is drawn, in its place, or left out whole when it is the background;
//! one whose holes can't be found keeps them open; one that can't be moved keeps its place; and one whose
//! region can't be given is sewn as it is drawn.
//!
//! **The whole design.** A picture traced in thousands of shapes has thousands of areas, and each may look past every
//! other. So all of them together have the work of [`WHOLE`] budgets ([`Work`]), which no design of the size people sew
//! comes near. Once that is spent the areas left do without the step they are at and those after it, each as one that
//! needs more than its own budget does, and one `SC-I0908` says of how many.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Fix, Meter, Mm};
use stitchcraft_plan::Rgb;

use super::background::{BACKGROUND_MARGIN, box_of, inside};
use super::order::{drawn, overlap};
use super::strokes::{self, Ends};
use super::under::{AREA_COVERED, covered};
use super::{Failed, TOUCHING, envelope, joined, near, no_area, parts_of, speck};
use crate::auto::columns::{filled, ring_crowds};
use crate::auto::narrow::within;
use crate::auto::openings::{Part, words};
use crate::auto::rules::Bounds;
use crate::auto::{AutoParams, outline};
use crate::design::{Design, Element, FillRule, Shape};
use crate::generate::{colours, stops_after, trim_or_stop_left_out};
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops::{area_of, buffered, difference, intersection, union};

/// How many budgets of work all the areas of a design have together ([`Work`]).
const WHOLE: u64 = 4;

/// A detail whose strokes are narrower than this everywhere, in millimetres, stays on top of the area round it (`REQ-AUTO-274`).
const SLIM: f64 = 1.0;
/// A part smaller than this, in square millimetres, is too small to tell its strokes from a dot.
const SPECK: f64 = 0.3;
/// How many letters make a word at the least, for their thread to stay on top.
const WORD: usize = 3;

/// The work that flattening a design's layers may take: each step of an area has the `each` budget to itself, and all of
/// them together have what is `left`.
pub(super) struct Work<'b> {
    pub(super) each: &'b Budget,
    left: u64,
    /// How many steps went without for the design's sake.
    without: usize,
}

/// Why a step of an area, or of a line, gave nothing.
pub(super) enum Left {
    /// The step itself failed.
    Step(Failed),
    /// The areas before it spent what the design has, which is said once for all.
    Design,
}

impl Work<'_> {
    /// `step` with the work it may take: the budget's, or what the design has left when that is less.
    pub(super) fn step<T>(&mut self, step: impl FnOnce(&mut Meter) -> Result<T, Failed>) -> Result<T, Left> {
        let most = self.each.max_work.min(self.left);
        let mut meter = Budget { max_work: most, ..*self.each }.meter();
        let done = step(&mut meter);
        self.left -= most - meter.work_left();
        done.map_err(|failed| match failed {
            Failed::Work if most < self.each.max_work => {
                self.without += 1;
                Left::Design
            }
            failed => Left::Step(failed),
        })
    }

    /// `SC-I0908` when the areas of a design of so many `shapes` spent all that it has.
    fn said(&self, shapes: usize) -> Option<Diagnostic> {
        let steps = if self.without == 1 { "1 step of it was".to_string() } else { format!("{} steps of it were", self.without) };
        let message = format!(
            "Finding what the design's {shapes} shapes sew under each other needed more than {WHOLE} times the work budget of {} units, so {steps} left out: the areas {} of sew as they are drawn, or keep their holes and their places.",
            self.each.max_work,
            if self.without == 1 { "it is" } else { "they are" },
        );
        let hint = Fix::Hint("If it is a photo, plan the picture with --style photo. Else trace it in fewer colours, or smaller.".to_string());
        (self.without > 0).then(|| Diagnostic::new(Code::AutoLayers, message).with_fix(hint))
    }
}

/// The design's elements as the layers are flattened ([`flattened`]).
#[derive(Clone)]
pub(in crate::auto) struct Flattened<'d> {
    /// The elements that sew, in the order they are digitized, each with its place in the design: an area
    /// moved back under its details, and given what it sews when that isn't its region as drawn.
    pub(in crate::auto) elements: Vec<(usize, Cow<'d, Element>)>,
    /// How many parts of the picture's background are sewn, which show inside the picture: none when it is
    /// left out whole.
    pub(in crate::auto) kept: usize,
    /// What is said: `SC-I0904` for each area covered whole, `SC-W0505` for a trim or a stop after one,
    /// `SC-I0908` for each area whose layers need more work than the budget allows, and `SC-I0908` counting
    /// the areas that sew only what shows of them and those digitized whole under their details.
    pub(in crate::auto) said: Vec<Diagnostic>,
    /// What shows of each area digitized whole under its details, by its place in the design: a guide
    /// steers such an area only where it shows (`REQ-AUTO-109`).
    pub(in crate::auto) shown: BTreeMap<usize, Vec<Polygon>>,
    /// Which ends of its subpaths a line cut to what shows of it was cut at (`strokes`).
    pub(in crate::auto) ends: Ends,
}

impl Flattened<'_> {
    /// These, with elements of their own, to keep while the design is planned again.
    pub(in crate::auto) fn owned(&self) -> Flattened<'static> {
        let Flattened { elements, kept, said, shown, ends } = self.clone();
        let elements = elements.into_iter().map(|(index, element)| (index, Cow::Owned(element.into_owned()))).collect();
        Flattened { elements, kept, said, shown, ends }
    }
}

/// An automatic area as the layers are flattened.
struct Layer {
    /// Its settings of the rules.
    rules: AutoParams,
    /// Its region as drawn.
    drawn: Vec<Polygon>,
    /// The box round its region as drawn.
    bounds: Envelope,
    /// What shows of it: its region less the areas drawn after it.
    shown: Vec<Polygon>,
    /// Its holes closed under its details.
    closed: Vec<Hole>,
    /// Whether its layers need more work to find than the budget allows: it is sewn as drawn, in its place.
    unfound: bool,
}

/// A hole of an area that its details fill.
struct Hole {
    /// The place of the part it is a hole of among the parts of what shows of the area.
    part: usize,
    /// Its place among that part's holes.
    hole: usize,
    /// The places in the design of the areas that fill it.
    details: BTreeSet<usize>,
}

/// The elements of `design`, each automatic area's settings of the rules in `rules`, as the layers are
/// flattened ([the module](self)), its lowest shape left out as the picture's `background` but for what of
/// it shows inside the picture. The holes of the shapes at the places `open` show the ground they lie on (`REQ-AUTO-266`), so
/// they aren't closed. With `details_first` neither are those of [`opened`]. Each area has `budget`'s work to itself, and all of them that of [`WHOLE`].
// Never inlined, so that `cargo xtask perf` counts it as a stage (`xtask/src/pictures.rs`).
#[inline(never)]
pub(in crate::auto) fn flattened<'d>(
    design: &'d Design,
    rules: &[Option<AutoParams>],
    (background, open, details_first): (bool, &[usize], bool),
    budget: &Budget,
) -> Flattened<'d> {
    flattened_within(design, rules, (background, open, details_first), (budget, budget.max_work.saturating_mul(WHOLE)))
}

/// [`flattened`], with `left` units of work for all the areas together.
fn flattened_within<'d>(
    design: &'d Design,
    rules: &[Option<AutoParams>],
    (background, open, details_first): (bool, &[usize], bool),
    (budget, left): (&Budget, u64),
) -> Flattened<'d> {
    let elements = design.elements();
    let mut layers: Vec<Option<Layer>> =
        elements.iter().enumerate().map(|(index, element)| layer(element, rules.get(index).and_then(Option::as_ref), budget)).collect();
    let mut said = Vec::new();
    let mut work = Work { each: budget, left, without: 0 };
    // What shows of each area, found from the areas as drawn.
    let found: Vec<Result<Option<Vec<Polygon>>, Left>> = (0..layers.len()).map(|index| work.step(|meter| shown(&layers, index, meter))).collect();
    for ((index, layer), found) in layers.iter_mut().enumerate().zip(found) {
        let Some(layer) = layer else { continue };
        match found {
            Ok(Some(parts)) => layer.shown = parts,
            Ok(None) => {}
            Err(failed) => {
                let left_out = background && index == 0;
                let consequence =
                    if left_out { "it is left out whole as the picture's background" } else { "it is sewn as it is drawn, in its place" };
                said.extend(failed.said("what of this area shows", consequence, budget, id(elements, index)));
                layer.unfound = true;
            }
        }
    }
    let kept = if background { inner(design, &mut layers) } else { 0 };
    // Each area's holes that its details fill, found from what shows of the areas.
    let boxes = boxes(&layers);
    let narrowest = design.settings.min_satin_stroke_width;
    let holes: Vec<Result<Vec<Hole>, Left>> = (0..layers.len())
        .map(|index| if open.contains(&index) { Ok(Vec::new()) } else { work.step(|meter| details(&layers, &boxes, index, narrowest, meter)) })
        .collect();
    for ((index, layer), holes) in layers.iter_mut().enumerate().zip(holes) {
        let Some(layer) = layer.as_mut().filter(|layer| !layer.unfound) else { continue };
        layer.closed = holes.unwrap_or_else(|failed| {
            said.extend(failed.said("the holes of this area", "it keeps them", budget, id(elements, index)));
            Vec::new()
        });
    }
    if details_first {
        opened(elements, &mut layers, budget);
    }
    // The elements that sew, in paint order: an area covered whole sews nothing, and so does the background
    // when nothing of it shows inside the picture.
    let mut order = Vec::with_capacity(elements.len());
    for (index, element) in elements.iter().enumerate() {
        let lowest = background && index == 0;
        match layers.get(index).and_then(Option::as_ref) {
            Some(layer) if !layer.shown.is_empty() => order.push(index),
            None if !lowest => order.push(index),
            Some(_) if !lowest => {
                said.push(covered(element.id.clone(), AREA_COVERED));
                said.extend(trim_or_stop_left_out(element).map(|left| left.with_element(element.id.clone())));
            }
            // The background, left out whole.
            _ => {}
        }
    }
    moved(elements, &mut layers, &mut order, &mut work, &mut said);
    let (mut flattened, mut whole) = (0_usize, 0_usize);
    let mut sewing = Vec::with_capacity(order.len());
    let mut shown = BTreeMap::new();
    for index in order {
        let Some(element) = elements.get(index) else { continue };
        let layer = layers.get(index).and_then(Option::as_ref).filter(|layer| !layer.unfound);
        let Some(layer) = layer else {
            sewing.push((index, Cow::Borrowed(element)));
            continue;
        };
        let given = work.step(|meter| given(layer, meter));
        // An area whose holes are closed is digitized whole under its details, drawn whole or not; one that
        // can't be given what it sews is sewn as it is drawn.
        whole += usize::from(given.is_ok() && !layer.closed.is_empty());
        // A guide steers an area whose holes its details fill only where the area shows, whether it is given
        // its region or sewn as drawn.
        if !layer.closed.is_empty() {
            shown.insert(index, layer.shown.clone());
        }
        let given = given.unwrap_or_else(|failed| {
            said.extend(failed.said("what this area sews", "it is sewn as it is drawn", budget, Some(element.id.clone())));
            Given::Drawn
        });
        match given {
            Given::Drawn => sewing.push((index, Cow::Borrowed(element))),
            Given::Region { parts, hidden } => {
                flattened += usize::from(hidden && !(background && index == 0));
                let shape = Shape::Fill { path: outline(&parts), rule: FillRule::NonZero, gradient: None };
                sewing.push((index, Cow::Owned(Element { shape, ..element.clone() })));
            }
        }
    }
    let areas = layers.into_iter().map(|layer| layer.map(|layer| layer.drawn)).collect();
    let lines = strokes::shown(sewing, elements, rules, areas, (&mut work, &mut said));
    said.extend(work.said(elements.len()));
    said.extend(summary(flattened, whole, lines.cut));
    Flattened { elements: lines.elements, kept, said, shown, ends: lines.ends }
}

impl Left {
    /// What is said of the element `id`, for whom finding `finding` gave nothing, so that `consequence`; nothing when the
    /// design's work was spent, which [`Work::said`] says once.
    pub(super) fn said(&self, finding: &str, consequence: &str, budget: &Budget, id: Option<ElementId>) -> Option<Diagnostic> {
        match self {
            Left::Step(failed) => id.map(|id| failed.said(Code::AutoLayers, finding, consequence, budget.max_work, id)),
            Left::Design => None,
        }
    }
}

/// The id of element `index` of `elements`.
fn id(elements: &[Element], index: usize) -> Option<ElementId> {
    elements.get(index).map(|element| element.id.clone())
}

/// `element` as a layer when it is an automatic area, whose settings of the rules are `rules`, with its
/// region built with `budget`'s work to itself. An area that needs more, whose region the region code fails
/// to join, or that bounds no area, is no layer: it is sewn as it is drawn, and its fill says what it says
/// of it then.
fn layer(element: &Element, rules: Option<&AutoParams>, budget: &Budget) -> Option<Layer> {
    let (true, Some(rules), Shape::Fill { path, rule, .. }) = (element.automatic, rules, &element.shape) else { return None };
    let drawn = parts_of(path, *rule, &mut budget.meter()).ok()?.ok().filter(|parts| !parts.is_empty())?;
    let bounds = envelope(&drawn)?;
    Some(Layer { rules: rules.clone(), shown: drawn.clone(), drawn, bounds, closed: Vec::new(), unfound: false })
}

/// What shows of the area `index` of `layers` under the areas drawn after it, its [`hairlines`] dropped,
/// with `meter`'s work: a unit for each shape drawn after it, and the work of those near it. `None` when
/// they overlap it nowhere by more than [`TOUCHING`], and it shows whole; no parts when they cover it whole.
fn shown(layers: &[Option<Layer>], index: usize, meter: &mut Meter) -> Result<Option<Vec<Polygon>>, Failed> {
    let Some(Some(layer)) = layers.get(index) else { return Ok(None) };
    let mut over = Vec::new();
    for other in layers.iter().skip(index + 1) {
        meter.charge(1)?;
        if let Some(other) = other.as_ref().filter(|other| near(&layer.bounds, TOUCHING, &other.bounds)) {
            over.extend_from_slice(&other.drawn);
        }
    }
    if over.is_empty() {
        return Ok(None);
    }
    let over = joined(union([over.as_slice()], meter))?;
    if !overlap(&layer.drawn, &over, meter)? {
        return Ok(None);
    }
    let parts = joined(difference(&layer.drawn, &over, meter))?;
    Ok(Some(hairlines(parts, meter)?))
}

/// `parts` but for those no wider than [`TOUCHING`] anywhere, measured as a narrow part is (`narrow::within`),
/// with `meter`'s work: hairlines that rounding leaves where edges drawn as one meet, as along the rim of a
/// disc drawn a hair larger than the disc drawn on it. A part whose width can't be found (a bug, which its
/// stitches say) is kept.
fn hairlines(parts: Vec<Polygon>, meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    // TOUCHING is a finite length, so this is never left: no part is dropped then.
    let Ok(touching) = Mm::new(TOUCHING) else { return Ok(parts) };
    let mut kept = Vec::with_capacity(parts.len());
    for part in parts {
        if within(&part, touching, meter)? != Some(true) {
            kept.push(part);
        }
    }
    Ok(kept)
}

/// Keeps of the background, the lowest of `layers`, what shows of it inside the picture of `design`: its
/// parts that come no nearer than [`BACKGROUND_MARGIN`] to the sides of the box round the design. Gives how
/// many parts are kept.
fn inner(design: &Design, layers: &mut [Option<Layer>]) -> usize {
    let Some(Some(lowest)) = layers.first_mut() else { return 0 };
    let bounds = box_of(design, &mut Budget::DEFAULT.meter()).ok().flatten();
    let sides = bounds.and_then(|bounds| inside(bounds, BACKGROUND_MARGIN)).map(|inner| Envelope::of(&inner.outline));
    let Some(sides) = sides.filter(|_| !lowest.unfound) else {
        lowest.shown.clear();
        return 0;
    };
    lowest.shown.retain(|part| sides.covers(&Envelope::of(&part.outline)));
    lowest.shown.len()
}

/// The box round each part that shows of each of `layers`, by place, so that a hole is filled only from the
/// parts near it ([`details`]).
fn boxes(layers: &[Option<Layer>]) -> Vec<Vec<Envelope>> {
    layers
        .iter()
        .map(|layer| layer.as_ref().map_or_else(Vec::new, |layer| layer.shown.iter().map(|part| Envelope::of(&part.outline)).collect()))
        .collect()
}

/// Opens the holes of `layers`, those of `elements`, whose details sew before the area round them (`REQ-AUTO-274`), each area with
/// `budget`'s work: those with a detail in a thread that sews 2 parts or more, between which its thread would lie loose on the area. A
/// thread stays on top with a detail that is [`slim`], and one whose details are a word: the area's thread sewn after them would
/// eat into their strokes. A hole that needs more work stays closed.
fn opened(elements: &[Element], layers: &mut [Option<Layer>], budget: &Budget) {
    let thread = |index: usize| elements.get(index).and_then(|element| colours(element).first().copied());
    let mut parts: BTreeMap<Rgb, usize> = BTreeMap::new();
    for (index, layer) in layers.iter().enumerate() {
        if let Some((thread, layer)) = thread(index).zip(layer.as_ref()) {
            *parts.entry(thread).or_default() += layer.shown.len();
        }
    }
    let details: BTreeSet<usize> = layers.iter().flatten().flat_map(|layer| &layer.closed).flat_map(|hole| hole.details.iter().copied()).collect();
    let mut letters = Vec::new();
    for (index, colour, layer) in details.iter().filter_map(|&index| Some((index, thread(index)?, layers.get(index)?.as_ref()?))) {
        let meter = &mut budget.meter();
        if layer.shown.iter().any(|part| slim(part, meter).unwrap_or(true)) {
            parts.remove(&colour);
        }
        letters.extend(layer.shown.iter().map(|area| (index, colour, area)));
    }
    // Each part is a letter of its own.
    let letter = |(at, (_, colour, area)): (usize, &(usize, Rgb, &Polygon))| Part {
        at,
        colour: *colour,
        bounds: Envelope::of(&area.outline),
        area: (*area).clone(),
    };
    let letters: Vec<Part> = letters.iter().enumerate().map(letter).collect();
    match words(&letters.iter().collect::<Vec<_>>(), &mut budget.meter()) {
        Ok(words) => words.iter().filter(|word| word.len() >= WORD).flatten().for_each(|letter| {
            parts.remove(&letter.colour);
        }),
        Err(_) => return,
    }
    let several = |index: &usize| thread(*index).is_some_and(|thread| parts.get(&thread).is_some_and(|&parts| parts > 1));
    for layer in layers.iter_mut().flatten() {
        layer.closed.retain(|hole| !hole.details.iter().any(several));
    }
}

/// Whether nothing is left of `part` shrunk by half of [`SLIM`], with `meter`'s work: its strokes are narrower than that everywhere.
/// A speck is none.
pub(super) fn slim(part: &Polygon, meter: &mut Meter) -> Result<bool, Failed> {
    Ok(!speck(part.area(), SPECK) && no_area(area_of(&joined(buffered(std::slice::from_ref(part), -SLIM / 2.0, meter))?)))
}

/// The holes of what shows of the area `index` of `layers` that the areas fill, each with those areas, its
/// details, with `meter`'s work: a unit for each area and each part looked at for each hole, and the work of
/// the parts whose boxes, in `boxes` ([`boxes`]), meet the hole's. None when the area is no wider than its
/// widest satin column everywhere, nor for a part of it that narrow, but for a ring whose one column would
/// crowd its stitches (`REQ-AUTO-182`). A speck in a hole is no detail: a hole that only specks fill stays
/// open, and the specks merge into the area round them (`specks`), which closes it as a speck does. An area
/// whose layers weren't found, sewn as drawn in its place, has no holes closed and fills none.
fn details(layers: &[Option<Layer>], boxes: &[Vec<Envelope>], index: usize, narrowest: Mm, meter: &mut Meter) -> Result<Vec<Hole>, Failed> {
    let Some(layer) = layers.get(index).and_then(Option::as_ref).filter(|layer| !layer.unfound) else { return Ok(Vec::new()) };
    let mut holes = Vec::new();
    for (p, part) in layer.shown.iter().enumerate() {
        // A part that sews along its middle, as lines or as columns, keeps its holes, and so does one whose
        // width can't be found (a bug, which its stitches say). A ring whose one column would crowd its
        // stitches is held to the bound that other parts are (`REQ-AUTO-182`): what fills its holes is
        // looked for, as for a part that is filled.
        let bounds = Bounds::of(&layer.rules, narrowest);
        if part.holes.is_empty() || (filled(part, &bounds, meter)?.is_none() && !ring_crowds(part, &bounds, meter)?) {
            continue;
        }
        for (h, ring) in part.holes.iter().enumerate() {
            // The hole as a part of its own, its ring the other way round.
            let hole = [Polygon { outline: ring.iter().rev().copied().collect(), holes: Vec::new() }];
            let around = Envelope::of(ring);
            // The parts whose boxes meet the hole's, but for the part it is a hole of, and for each other area
            // where its parts lie among them.
            let (mut filling, mut near_it) = (Vec::new(), Vec::new());
            for (other, layer) in layers.iter().enumerate() {
                meter.charge(1)?;
                let Some(layer) = layer.as_ref().filter(|layer| !layer.unfound && near(&around, 0.0, &layer.bounds)) else { continue };
                let first = filling.len();
                for (q, (piece, bounds)) in layer.shown.iter().zip(boxes.get(other).map_or(&[][..], Vec::as_slice)).enumerate() {
                    meter.charge(1)?;
                    if (other, q) != (index, p) && near(&around, 0.0, bounds) {
                        filling.push(piece.clone());
                    }
                }
                if other != index && filling.len() > first {
                    near_it.push((other, first..filling.len(), layer.rules.auto_min_area_mm2));
                }
            }
            // What the areas leave of it: none wider than TOUCHING, but for specks.
            let left = joined(difference(&hole, &joined(union([filling.as_slice()], meter))?, meter))?;
            let wide = joined(buffered(&left, -TOUCHING / 2.0, meter))?;
            if wide.iter().any(|piece| !speck(piece.area(), layer.rules.auto_min_area_mm2)) {
                continue;
            }
            let mut details = BTreeSet::new();
            for (other, parts, smallest) in near_it {
                if detail(&hole, filling.get(parts).unwrap_or_default(), smallest, meter)? {
                    details.insert(other);
                }
            }
            if !details.is_empty() {
                holes.push(Hole { part: p, hole: h, details });
            }
        }
    }
    Ok(holes)
}

/// Whether `parts`, of an area whose smallest area is `smallest`, fill the hole `hole` in part, as a detail
/// does, with `meter`'s work: some of them lies in the hole, wider than [`TOUCHING`] and no speck.
fn detail(hole: &[Polygon], parts: &[Polygon], smallest: f64, meter: &mut Meter) -> Result<bool, Failed> {
    let inside = joined(intersection(hole, parts, meter))?;
    if inside.iter().all(|piece| speck(piece.area(), smallest)) {
        return Ok(false);
    }
    Ok(!no_area(area_of(&joined(buffered(&inside, -TOUCHING / 2.0, meter))?)))
}

/// Moves each area of `layers` with holes closed back in `order`, the places of the `elements` that sew,
/// before its details, the largest first ([the module](self)), then opens again each area's holes whose
/// details don't all sew after it. Each area has its share of `work`; one that needs more keeps its
/// place, which is said in `said`.
fn moved(elements: &[Element], layers: &mut [Option<Layer>], order: &mut Vec<usize>, work: &mut Work<'_>, said: &mut Vec<Diagnostic>) {
    // The areas to move, the largest first, as their holes closed make them.
    let mut moving: Vec<(f64, usize)> = Vec::new();
    for (index, layer) in layers.iter().enumerate() {
        let Some(layer) = layer.as_ref().filter(|layer| !layer.closed.is_empty() && !layer.unfound) else { continue };
        if let Ok(region) = work.step(|meter| closed(layer, meter)) {
            moving.push((area_of(&region), index));
        }
    }
    moving.sort_by(|(a, i), (b, j)| b.total_cmp(a).then(i.cmp(j)));
    for (_, index) in moving {
        if let Err(failed) = work.step(|meter| move_back(elements, layers, order, index, meter)) {
            said.extend(failed.said("where this area sews", "it keeps its place", work.each, id(elements, index)));
        }
    }
    // Once all have moved: an area that moved back past another may have taken a detail of that one along.
    // Reopening a hole moves nothing, so one pass will do. Its work is that of the order and of the details,
    // which finding them was charged for.
    let mut at = vec![usize::MAX; layers.len()];
    for (place, &index) in order.iter().enumerate() {
        if let Some(slot) = at.get_mut(index) {
            *slot = place;
        }
    }
    let sews = |index: usize| at.get(index).copied().unwrap_or(usize::MAX);
    for (index, layer) in layers.iter_mut().enumerate() {
        if let Some(layer) = layer {
            layer.closed.retain(|hole| hole.details.iter().all(|&detail| sews(detail) > sews(index)));
        }
    }
}

/// Moves the area `index` of `layers` back in `order` before its details, as far as the shapes between
/// them let it ([the module](self)), with `meter`'s work: a unit for each element looked at to find where it
/// and its details sew, one for each shape it moves past, and the work of finding whether an area's part
/// that shows overlaps it.
fn move_back(elements: &[Element], layers: &[Option<Layer>], order: &mut Vec<usize>, index: usize, meter: &mut Meter) -> Result<(), Failed> {
    let Some(Some(layer)) = layers.get(index) else { return Ok(()) };
    let details: BTreeSet<usize> = layer.closed.iter().flat_map(|hole| hole.details.iter().copied()).collect();
    meter.charge(2 * order.len() as u64)?;
    // An area that sews before its details keeps its place, and so does one that sews nothing, or whose
    // details sew nothing, as none does. Nothing moves across a stop, and an element with a stop after it
    // keeps its place.
    let from = order.iter().position(|&at| at == index).unwrap_or(0);
    let earliest = order.iter().position(|at| details.contains(at)).unwrap_or(usize::MAX);
    if earliest >= from || elements.get(index).is_none_or(stops_after) {
        return Ok(());
    }
    let region = closed(layer, meter)?;
    let Some(bounds) = envelope(&region) else { return Ok(()) };
    let mut to = from;
    while to > earliest {
        let Some(&before) = order.get(to - 1) else { break };
        meter.charge(1)?;
        let Some(element) = elements.get(before) else { break };
        let passed = if stops_after(element) {
            false
        } else if details.contains(&before) {
            true
        } else if let Some(Some(other)) = layers.get(before) {
            !overlap(&other.shown, &region, meter)?
        } else {
            drawn(element).is_none_or(|other| !near(&bounds, TOUCHING, &other))
        };
        if !passed {
            break;
        }
        to -= 1;
    }
    if to < from {
        let moved = order.remove(from);
        order.insert(to, moved);
    }
    Ok(())
}

/// What shows of `layer` with the holes its details fill closed, with `meter`'s work: a part of it inside
/// such a hole lies inside the outline round the hole too, and joined they are one part.
fn closed(layer: &Layer, meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    if layer.closed.is_empty() {
        return Ok(layer.shown.clone());
    }
    let parts: Vec<Polygon> = layer
        .shown
        .iter()
        .enumerate()
        .map(|(p, part)| {
            let open = part.holes.iter().enumerate().filter(|(h, _)| !layer.closed.iter().any(|hole| hole.part == p && hole.hole == *h));
            Polygon { outline: part.outline.clone(), holes: open.map(|(_, ring)| ring.clone()).collect() }
        })
        .collect();
    joined(union([parts.as_slice()], meter))
}

/// What an area is given to sew.
enum Given {
    /// Its region as drawn, its path kept.
    Drawn,
    /// Another region; `hidden` when the areas drawn over it hide some of its region as drawn.
    Region { parts: Vec<Polygon>, hidden: bool },
}

/// What `layer` is given to sew, with `meter`'s work: what shows of it with the holes its details fill
/// closed, or its path as drawn when that is its region as drawn, to within no area.
fn given(layer: &Layer, meter: &mut Meter) -> Result<Given, Failed> {
    let parts = closed(layer, meter)?;
    let hidden = !no_area(area_of(&joined(difference(&layer.drawn, &parts, meter))?));
    let added = !no_area(area_of(&joined(difference(&parts, &layer.drawn, meter))?));
    Ok(if hidden || added { Given::Region { parts, hidden } } else { Given::Drawn })
}

/// `SC-I0908` counting the areas that sew only what shows of them, `flattened`, and those digitized whole
/// under their details, `whole`, and the lines that sew only what shows of them, `cut`; `None` when there are none.
fn summary(flattened: usize, whole: usize, cut: usize) -> Option<Diagnostic> {
    let shown = match flattened {
        0 => None,
        1 => Some("1 area sews only what shows of it under the areas drawn over it.".to_string()),
        n => Some(format!("{n} areas sew only what shows of them under the areas drawn over them.")),
    };
    let whole = match whole {
        0 => None,
        1 => Some("1 area is digitized whole under the areas that fill its holes, which sew after it.".to_string()),
        n => Some(format!("{n} areas are digitized whole under the areas that fill their holes, which sew after them.")),
    };
    let cut = match cut {
        0 => None,
        1 => Some("1 line sews only what shows of it.".to_string()),
        n => Some(format!("{n} lines sew only what shows of them.")),
    };
    let message = [shown, whole, cut].into_iter().flatten().collect::<Vec<_>>().join(" ");
    (!message.is_empty()).then(|| Diagnostic::new(Code::AutoLayers, message))
}

#[cfg(test)]
mod tests;
