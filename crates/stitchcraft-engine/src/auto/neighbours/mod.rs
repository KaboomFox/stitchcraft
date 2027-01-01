//! Automatic areas beside the shapes around them (`REQ-AUTO-007` to `REQ-AUTO-009`), and the order the
//! elements sew in (`REQ-AUTO-010`, `REQ-AUTO-011`). Design: `docs/src/design/image-to-embroidery.md` ›
//! Neighbours and › Sewing order.
//!
//! A traced picture is shapes of flat colour that meet: abutting, as VectorCraft's Abutting method traces
//! them, each area with a hole where the next is, or stacked, each colour a whole shape over the ones under
//! it. Sewn as drawn, they sew badly in 5 ways, and digitizing mends each in its own step, in this order:
//!
//! 1. **The background** ([`background()`]). The lowest shape is often the picture's
//!    paper. It is left out before anything is digitized (`SC-W0906`), but for what shows of
//!    it inside the picture. A ground in a colour that paper can't have sews (`SC-I0933`).
//! 2. **Layers** ([`layers`]). A stacked colour is hidden in part by the colours over it, and an area with
//!    details on it would split into narrow columns between them. Before anything is digitized, each area is
//!    given what shows of it, and an area wider than a satin column somewhere is given whole under the
//!    details in its holes and moved back before them in paint order (`SC-I0908`). A line that a person drew is cut to what shows of it
//!    ([`strokes`]).
//! 3. **Specks** ([`specks`]). Noise in the picture leaves areas of a pixel or two. A fill smaller than the
//!    smallest area sews a knot, and a hole where it was shows fabric. Each speck goes into the automatic
//!    area it shares the longest edge with. One that shares none sews as drawn when it is a letter's piece,
//!    and is left out otherwise (`SC-I0905`).
//! 4. **The order** ([`order`]). Paint order changes thread far more often than the picture needs. The
//!    elements are put in an order of their own: what overlaps keeps its paint order, a line sews after the
//!    fill it borders, and then the thread changes as seldom as it can, the nearest element next (`SC-I0907`).
//!    The order comes after the specks, so that a speck merged into an area doesn't count as an element
//!    of its own, and before the overlaps, which follow it.
//! 5. **Overlaps** ([`under`]). Thread pulls stitches in from the edges of their shape, so shapes that
//!    only meet show fabric between them. Each automatic area reaches the overlap under the shapes sewn
//!    after it, where it touches them. Where an area or a part's line or column sewn after it covers it, as
//!    its details do, it is cut away instead, the overlap inside that shape's edge, so that it is sewn once
//!    (`SC-I0904`).
//!
//! Each area goes by its own settings of the rules (`AutoParams`, `REQ-AUTO-020`): its overlap, its
//! smallest area, and for the lowest shape whether the background is left out. A shape with settings has
//! none, and is never an automatic area.
//!
//! Only automatic areas change shape: the fills automatic digitizing made, of shapes without settings. A
//! shape with settings is sewn as they say, and a column or a line sewn after an area goes over it. A
//! narrow part's line or a column of a part no wider than a satin column (`auto::narrow`, `auto::columns`)
//! paints its part, which the areas sewn before it reach under, and is left out when the areas sewn after it
//! cover the part whole ([`Kind::Part`]). The regions are combined with [`crate::normalize::region::ops`].
//! An area whose region changed is given its new outline, and one that didn't keeps its path as drawn. A
//! fill that bounds no area is left to its fill, which says so. Only automatic elements move in the order,
//! unless the design asks for every element ordered (`--sort-colours`).
//!
//! **Work.** Each automatic area has the budget's work to itself for its specks and for its overlaps, and
//! each element for where it meets the shapes drawn after it, and costs the work of the shapes near it, and
//! a unit for each other shape it looks past. What another shape paints is found once, with the budget's
//! work to itself, as each automatic area's region is built. An area whose neighbours need more work than
//! its budget allows, or whose regions the region code fails to join (a bug, `SC-E0009`), keeps the region
//! it has, and an element its place in paint order, and that is said. A fill whose paint can't be found
//! within its budget paints nothing for its neighbours, and says so itself, since its generator needs that
//! work too. The area between a satin column's rails and the area a line's stroke paints are only the
//! neighbours' to find, and are said when they can't be.

mod background;
mod base;
mod edges;
mod fabric;
#[cfg(test)]
pub(crate) use base::sewn_by_default as default_base_layer;
pub(super) use base::{across, off as base_off};
mod layers;
mod lines;
mod order;
mod outline;
mod paper;
mod shades;
mod specks;
mod stopped;
mod strokes;
mod under;

pub(super) use background::{Background, background, left_out};
pub(super) use fabric::bared;
pub use fabric::{ALIKE as FABRIC_ALIKE, HELP as FABRIC_HELP, LABEL as FABRIC_LABEL, NAME as FABRIC_NAME};
pub(super) use layers::{Flattened, flattened};
pub use lines::is_part;
pub(super) use lines::merged as lines_merged;
pub(super) use outline::ending_near;
pub(super) use paper::{Cleared, cleared};
pub(super) use shades::whole as letters_whole;
pub(super) use specks::apart;
pub use stopped::{Stopped, StoppedArea};
pub(crate) use under::Thick;

use std::collections::BTreeSet;

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Labels, Meter, Mm, Point};
use stitchcraft_params::{Family, StitchType, Validated};
use stitchcraft_plan::Rgb;

use super::frames::Lying;
use super::letter_marks::{self, Pair};
use super::letter_pieces::Letters;
use super::marks::Marks;
use super::{AutoParams, Style, edge, outline, painted};
use crate::design::{Design, DesignSettings, Element, FillRule, Path, Shape};
use crate::generate::{jump_of, stitch_type_of, trim_or_stop_left_out};
use crate::generators::pull::{PULL_COMPENSATION, PullParams};
use crate::generators::satin::{self, SatinParams};
use crate::normalize::region::geom::{self, Envelope};
use crate::normalize::region::ops::{self, Parts};
use crate::normalize::region::{self, Polygon};
use crate::normalize::strips::Line;
use crate::normalize::stroke;

/// Whether an automatic area, or a part or a piece of one, `area` square millimetres large is a speck:
/// smaller than `smallest`, the area's smallest area (`auto_min_area_mm2`). One exactly that large is sewn.
pub(super) fn speck(area: f64, smallest: f64) -> bool {
    area < smallest
}

/// How far apart 2 shapes may be and still touch, in millimetres: twice the tolerance their curves are
/// flattened to, so that a gap rounding left between edges drawn as one is closed.
pub const TOUCHING: f64 = 2.0 * stroke::SHAPE_TOLERANCE;

/// An area this small or smaller, in square millimetres, is no area: a sliver that rounding leaves where
/// regions only touch.
const NO_AREA: f64 = 1e-6;

/// What becomes of an element whose paint can't be found, as the order keeps it.
const KEPT: &str = "it keeps its place in paint order beside the shapes near it";

/// Whether `area` square millimetres is no area ([`NO_AREA`]).
pub(super) fn no_area(area: f64) -> bool {
    area <= NO_AREA
}

/// How far an automatic satin column sews past a rail that a shape sewn after it runs along, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Past {
    /// Past a rail along any shape: its area's overlap (`REQ-AUTO-029`).
    pub(super) overlap: f64,
    /// Past a rail along a satin column: `auto_column_reach_mm`, and no more than the overlap
    /// (`REQ-AUTO-167`).
    pub(super) column: f64,
    /// How far inside its drawn edge a rail lies (`auto::edge`).
    pub(super) inset: f64,
    /// Whether the column is a frame's (`auto::frames`): a shape lies along its rail when it covers [`FRAME_BESIDE`] of it
    /// within `column`, and a line beside it sews after it (`REQ-AUTO-251`).
    pub(super) frame: bool,
    /// Whether that frame touches another ring: an area under it stops short (`REQ-AUTO-254`).
    pub(super) touching: bool,
}

/// The share of a frame's rail that the shapes sewn after it must cover for it to reach under them. Its 2 rails run round
/// the whole of it, so a shape beside it lies along nearly all of one: 0.86 or more on each pair of frames measured, and
/// 0.61 or less beside scraps. A rail of any other column goes by half its length ([`RAIL_BESIDE`]).
pub(super) const FRAME_BESIDE: f64 = 0.75;

/// The share of a column's rail that the shapes sewn after it must cover for it to reach under them.
pub(super) const RAIL_BESIDE: f64 = 0.5;

impl Past {
    /// The reach of a column made of a shape with the settings `rules`.
    pub(super) fn of(rules: &AutoParams) -> Past {
        let overlap = rules.auto_overlap_mm.get();
        // A column's rails lie inside its edge, and so do those of the one it reaches under.
        let inset = edge::inset(rules);
        let column = (rules.auto_column_reach_mm.get() + 2.0 * inset.max(0.0)).min(overlap);
        Past { overlap, column, inset, frame: false, touching: false }
    }

    /// The reach of a frame, `miss` farther under a column, and no more than the overlap: a frame's drawn edge lies past its
    /// column's by so much at its rounded corners, and the cloth between it and the frame beside it showed there.
    pub(super) fn frame(self, Lying { miss, touching }: Lying) -> Past {
        Past { column: (self.column + miss).min(self.overlap), frame: true, touching, ..self }
    }
}

/// An element as automatic digitizing sews it.
#[derive(Clone, PartialEq)]
pub(super) struct Sewn {
    /// The element.
    pub(super) element: Element,
    /// Its settings of the rules when it is an automatic area, a fill that automatic digitizing made, which
    /// goes by them beside its neighbours; `None` for any other element.
    pub(super) area: Option<AutoParams>,
    /// Whether automatic digitizing made it, so that it moves in the order whether or not the design asks
    /// for every element ordered.
    pub(super) automatic: bool,
    /// How far it sews past a rail that a shape sewn after it runs along when automatic digitizing made it a
    /// line or a column, by its area's settings (`REQ-AUTO-029`, `REQ-AUTO-167`). `None` for any other
    /// element.
    pub(super) reach: Option<Past>,
    /// The place in the design of the shape it is a part of: the parts of a shape sewn as several elements
    /// keep their order, but for those of its separate lines.
    pub(super) shape: usize,
    /// The line of the shape it sews, when a stroke of several subpaths made it: its subpath's place, and 0
    /// for any other element. The lines of one shape sew in the order of the tour (`REQ-AUTO-218`).
    pub(super) line: usize,
    /// The part of an automatic area that it sews along the middle of, as a narrow part's line or a column,
    /// which it paints.
    pub(super) part: Option<Polygon>,
    /// Whether it is a part of a shape that sews its narrow parts as rows (`auto::rows`): as a fill it sews no
    /// outline, and reaches under no other fill of its shape.
    pub(super) rows: bool,
}

/// How much darker than the largest area's a thread is, by [`light`], for a base layer in it to show through that area: half of
/// the way from black to white is 1,275.
const DARKER: u32 = 500;

/// Whether a base layer in the thread `base` would show through an area sewn in `area`.
fn shows_through(base: Rgb, area: Rgb) -> bool {
    light(base) + DARKER < light(area)
}

/// How light a thread of `colour` looks, from 0 for black to 2,550 for white.
fn light(colour: Rgb) -> u32 {
    3 * u32::from(colour.r) + 6 * u32::from(colour.g) + u32::from(colour.b)
}

/// `sewn`, its specks merged into their neighbours but those the marks keep, put in the order it sews in,
/// and its areas reaching under the shapes sewn after them, as `how` asks; and what is said of them. With
/// `base`, the settings the design's base layer goes by and the ids the design has given out, the base layer
/// sews before the first element that automatic digitizing made (`base`, `REQ-AUTO-028`). A design whose turns are
/// ordered whole is, by what planning it before found, `whole`.
pub(super) fn beside(
    sewn: Vec<Sewn>,
    settings: &DesignSettings,
    budget: &Budget,
    how: How<'_>,
    (base, mut whole): (Option<(&AutoParams, &mut Labels)>, Option<&mut Again>),
) -> Beside {
    let How { sorted, outlined, last, details_first, once, marks, glyphs } = how;
    let moving: Vec<order::Moving> = sewn
        .iter()
        .map(|sewn| order::Moving {
            free: sorted || (sewn.automatic && !glyphs.contains(&sewn.shape)),
            made: sewn.automatic,
            shape: sewn.shape,
            line: sewn.line,
        })
        .collect();
    let made: BTreeSet<ElementId> = sewn.iter().filter(|sewn| sewn.automatic).map(|sewn| sewn.element.id.clone()).collect();
    let merged = |sewn: &Vec<Sewn>| {
        let mut shapes = Shapes::new(sewn.clone(), settings, budget);
        let said = specks::merged(&mut shapes, marks, budget);
        (shapes, said)
    };
    let (mut shapes, mut said) = match whole.as_deref_mut() {
        Some(again) => again.merged.once(sewn, merged),
        None => merged(&sewn),
    };
    // The base layer lies under the shapes as they are once the specks are merged, before any reaches under
    // another.
    let kept: Vec<_> = shapes.elements.iter().map(|element| (element.id.clone(), element.params.clone())).collect();
    let mut laid = base.map(|(rules, taken)| base::laid(&mut shapes, rules, taken, budget)).unwrap_or_default();
    // The base layer's thread is sewing when the elements that automatic digitizing made start. It sews in
    // the thread the order starts with, which is the largest area's where an order as good starts with it
    // (`REQ-AUTO-185`).
    let under = laid.pieces.first().map(|piece| piece.thread.color);
    let rules = order::Rules { last, details_first, once, whole: whole.is_some() };
    // A design whose turns are ordered whole takes the marks of its letters as it takes any other part.
    let pairs = if whole.is_some() { Vec::new() } else { shapes.marked(&marks.letters, budget) };
    let before = whole.as_deref_mut().map(|again| &mut again.before);
    let named = |pair: &Pair<usize>| Some(Pair { mark: shapes.id(pair.mark)?, letter: shapes.id(pair.letter)?, above: pair.above.clone() });
    let marked = pairs.iter().filter_map(named).collect();
    let ordered = order::ordered(&mut shapes, &moving, budget, (under, before), rules, &pairs);
    said.extend(ordered.said);
    if let Some(thread) = ordered.under.and_then(|colour| shapes.elements.iter().find(|element| element.thread.color == colour)) {
        laid.threaded(&thread.thread.clone());
    }
    // The details sew first in a thread that may be much darker than the largest area's: a base layer in it would show through
    // that area, so none is laid (`REQ-AUTO-274`).
    if details_first && under.zip(ordered.under).is_some_and(|(was, is)| shows_through(is, was)) {
        laid.pieces.clear();
        for element in &mut shapes.elements {
            for (_, params) in kept.iter().filter(|(id, _)| *id == element.id) {
                element.params = params.clone();
            }
        }
    }
    // A design in too many threads to go on with is only counted.
    let sews = shapes.elements.iter().enumerate().filter(|(index, _)| !shapes.left_out(*index)).map(|(_, element)| element);
    let turns = stopped::turns(laid.pieces.iter().chain(sews));
    let stopped = whole.as_deref_mut().filter(|again| again.most.is_some_and(|most| turns.len().saturating_sub(1) > most));
    let stops = stopped.map(|again| again.stopped = Some(Stopped { turns, areas: stopped::areas(&shapes, &ordered.overlaps) })).is_some();
    // An area's edge shows where no shape sewn after it covers it: found in the order they sew, on the edges as
    // they are sewn.
    let mut bold = BTreeSet::new();
    if !stops {
        // What each shape paints before any reaches under another.
        let painted = |shapes: &Shapes| (0..shapes.len()).map(|index| shapes.paint(index).map(|(_, parts)| parts.to_vec())).collect::<Vec<_>>();
        let early = painted(&shapes);
        said.extend(under::reached(&mut shapes, budget, whole));
        let (which, unmoved) = edges::moved(&mut shapes, &early, if details_first { edges::From::Whole } else { edges::From::Thin }, budget);
        said.extend(unmoved);
        bold = which;
    }
    let (outlines, unfound) = if outlined && !stops { outline::outlines(&mut shapes, &bold, budget) } else { Default::default() };
    said.extend(unfound);
    said.append(&mut shapes.said);
    said.extend(shapes.unplaced());
    said.extend(laid.said);
    let sewing = shapes.sewing();
    let mut elements = shapes.into_elements();
    let base = laid.pieces.iter().map(|piece| piece.id.clone()).collect();
    // The order leaves the base layer before the first element that automatic digitizing made.
    let first = elements.iter().position(|element| made.contains(&element.id)).unwrap_or(elements.len());
    elements.splice(first..first, laid.pieces);
    Beside { elements, said, sewing, base, outlines, strict: ordered.strict, told: ordered.told, marked }
}

/// What planning a design again, whose turns are ordered whole, goes by (`REQ-AUTO-243`).
#[derive(Default)]
pub(crate) struct Again {
    /// The spots near which areas reach less far under the shapes sewn after them (`REQ-AUTO-244`).
    pub(crate) thick: Option<Thick>,
    /// The most thread changes that planning goes on with: one ordered in more stops there (`REQ-CLI-035`).
    pub(crate) most: Option<usize>,
    /// The longest jump that the machine leaves, one that cuts longer ones by itself (`REQ-AUTO-286`).
    pub(crate) cuts: Option<Mm>,
    /// The order the design is in, when it takes more thread changes than `most`: it isn't digitized further.
    pub(crate) stopped: Option<Stopped>,
    /// The layers flattened, which none changes either.
    pub(super) layers: Option<(layers::Flattened<'static>, Letters)>,
    /// The small letters whole ([`shades`]), by the design and the settings of its shapes.
    pub(super) whole: Kept<(Design, Vec<Option<AutoParams>>), paper::Cleared>,
    /// The shapes with their specks merged ([`specks`]), and what is said of those, by the elements that digitizing made.
    /// The settings, the budget and the marks are the design's, the same each time.
    merged: Kept<Vec<Sewn>, (Shapes, Vec<Diagnostic>)>,
    /// How the shapes lie beside each other and how the turns are ordered, which no plan again changes.
    before: order::Before,
    /// What became of each area when the design was planned before.
    known: under::Known,
}

/// What a step last made and what it made it of. A detailed design is planned up to 14 times over, and a step that is given
/// the same makes the same.
pub(super) struct Kept<Given, Made>(Option<(Given, Made)>);

impl<Given, Made> Default for Kept<Given, Made> {
    fn default() -> Self {
        Kept(None)
    }
}

impl<Given: PartialEq, Made: Clone> Kept<Given, Made> {
    /// What `make` makes of `given`: made now, unless it was made of the same last time.
    pub(super) fn once(&mut self, given: Given, make: impl FnOnce(&Given) -> Made) -> Made {
        if let Some((_, made)) = self.0.as_ref().filter(|(last, _)| *last == given) {
            return made.clone();
        }
        let made = make(&given);
        self.0 = Some((given, made.clone()));
        made
    }
}

/// How the neighbours are sewn ([`beside`]).
#[derive(Clone, Copy)]
pub(super) struct How<'m> {
    /// Whether every element moves in the order, and not only the automatic ones.
    pub(super) sorted: bool,
    /// Whether each area's outline is found where its edge shows (`outline`, `REQ-AUTO-051`).
    pub(super) outlined: bool,
    /// Whether the details sew last where that costs no thread change (`order::ordered`, `REQ-AUTO-098`).
    pub(super) last: bool,
    /// Whether the details sew before the area round them, in place of last (`REQ-AUTO-274`).
    pub(super) details_first: bool,
    /// Whether each thread is threaded once where the shapes allow it: a line sews after the fill it borders
    /// only where that costs no thread change (`order::ordered`, `REQ-AUTO-184`).
    pub(super) once: bool,
    /// The marks, whose specks don't merge (`REQ-AUTO-104`).
    pub(super) marks: &'m Marks,
    /// The places in the design of the glyphs of a font file, whose elements keep their order as elements
    /// with settings do, unless every element moves: a text sews in reading order (`REQ-FONT-040`).
    pub(super) glyphs: &'m BTreeSet<usize>,
}

/// What the neighbours make of the elements ([`beside`]).
pub(super) struct Beside {
    /// The elements as they are sewn.
    pub(super) elements: Vec<Element>,
    /// What is said of them.
    pub(super) said: Vec<Diagnostic>,
    /// The places in the design of the shapes that still sew: some element of each is left.
    pub(super) sewing: BTreeSet<usize>,
    /// The ids of the base layer's pieces among the elements.
    pub(super) base: Vec<ElementId>,
    /// For each automatic area whose edge shows, when the design asks for outlines, its id and the lines of
    /// its outline. An area left out since is still listed.
    pub(super) outlines: Vec<(ElementId, Vec<Line>)>,
    /// Whether the order is one the strict rules, those of `auto_thread_once` off, allow too
    /// (`REQ-AUTO-189`).
    pub(super) strict: bool,
    /// The fills that the order told where to start or end (`REQ-AUTO-241`).
    pub(super) told: BTreeSet<ElementId>,
    /// The marks of a picture's letters, each with its letter (`REQ-AUTO-256`).
    pub(super) marked: Vec<Pair<ElementId>>,
}

/// What a shape paints, to the order and to an automatic area sewn before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// An area: the automatic area is cut away under it where it covers the automatic area, and reaches
    /// under it where they meet.
    Area,
    /// A satin column of a stroke: the automatic area reaches under it where they meet, and is sewn whole
    /// under it.
    Column,
    /// A line: the area its stroke paints as drawn, which only the order needs. An automatic area is sewn
    /// whole under it, and reaches under none.
    Line,
    /// A running stitch or a satin column along the middle of a part of an automatic area, a narrow part's
    /// line or a column: it paints the part, and an automatic area sewn before it reaches under it where they
    /// meet and is cut away under it where it covers it, as under an area.
    Part,
}

impl Kind {
    /// The kind of `shape` sewn as `stitch_type`: a fill is an area, a satin column a column, and any other
    /// stroke a line.
    fn of(shape: &Shape, stitch_type: StitchType) -> Kind {
        match shape {
            Shape::Fill { .. } => Kind::Area,
            Shape::Stroke { .. } if stitch_type.family() == Family::Satin => Kind::Column,
            Shape::Stroke { .. } => Kind::Line,
        }
    }
}

/// Why a step could not be taken.
#[derive(Debug)]
enum Failed {
    /// It needed more work than the budget allows it.
    Work,
    /// The region code could not join the edges of a region into rings (a bug).
    Unjoined,
}

impl From<Exhausted> for Failed {
    fn from(_: Exhausted) -> Self {
        Failed::Work
    }
}

impl Failed {
    /// What is said of the element `id` when finding `finding` failed, so that `consequence`: the `work`
    /// a step may use, under `code`, or `SC-E0009` for a region not joined.
    fn said(&self, code: Code, finding: &str, consequence: &str, work: u64, id: ElementId) -> Diagnostic {
        self.said_of_all(code, finding, consequence, work).with_element(id)
    }

    /// [`Self::said`] of the design, naming no element.
    fn said_of_all(&self, code: Code, finding: &str, consequence: &str, work: u64) -> Diagnostic {
        match self {
            Failed::Work => Diagnostic::new(code, format!("Finding {finding} needed more than the work budget of {work} units, so {consequence}.")),
            Failed::Unjoined => Diagnostic::new(
                Code::InternalCheckFailed,
                format!("Finding {finding}, the edges of a region could not be joined into rings, so {consequence}. This is a bug in StitchCraft."),
            ),
        }
    }
}

/// The parts of a region, or why there are none.
fn joined(parts: Result<Parts, Exhausted>) -> Result<Vec<Polygon>, Failed> {
    parts?.map_err(|_| Failed::Unjoined)
}

/// What an element paints: its kind and region, or `None` for a shape whose region cannot be built.
type Painted = Option<(Kind, Vec<Polygon>)>;

/// A satin column's 2 rails as they are sewn.
type Rails = [Vec<Point>; 2];

/// The elements of a design as automatic digitizing sews them, with the regions their neighbours need.
#[derive(Clone)]
struct Shapes {
    elements: Vec<Element>,
    /// The place in the design of the shape each element is a part of ([`Sewn::shape`]).
    of_shape: Vec<usize>,
    /// Each automatic area's settings of the rules; `None` for an element that is no automatic area.
    area: Vec<Option<AutoParams>>,
    /// Whether each element is a part of a shape sewn as rows ([`Sewn::rows`]).
    rows: Vec<bool>,
    /// Each automatic area's region as it now is: `None` when it could not be built, or bounds no area,
    /// which leaves the area as it is drawn.
    regions: Vec<Option<Vec<Polygon>>>,
    /// Whether each automatic area's region changed, so that it is given its new outline.
    changed: Vec<bool>,
    /// Whether each element is left out.
    removed: Vec<bool>,
    /// How far each automatic line or column sews past a rail ([`Sewn::reach`]).
    reach: Vec<Option<Past>>,
    /// What each element that is no automatic area paints, once found: known from the start for a part's
    /// line or column.
    painted: Vec<Option<Painted>>,
    /// The bounds of what each element paints, once found.
    bounds: Vec<Option<Option<Envelope>>>,
    /// What each element paints grown by [`TOUCHING`], once found.
    grown: Vec<Option<Vec<Polygon>>>,
    /// Each satin column's rails as they are sewn, once found, and `None` once found for an element that has
    /// none. What a column paints lies between them, and where it sews past a rail is looked for along them:
    /// finding them is most of a column's work here, and both would find them.
    rails: Vec<Option<Option<Rails>>>,
    /// The stitch type each element is sewn as, `None` when its settings can't be read, which its generator
    /// says.
    stitch_types: Vec<Option<StitchType>>,
    /// What kind of shape each element is, `None` when its settings can't be read.
    kinds: Vec<Option<Kind>>,
    /// Each element's jump length, in mm ([`jump_of`]): a move longer than this from it leaves a jump thread.
    jumps: Vec<f64>,
    /// What is said of the shapes whose paint could not be found, which only the neighbours need.
    said: Vec<Diagnostic>,
    /// The budget each shape's paint is found with.
    budget: Budget,
}

impl Shapes {
    /// The elements of `sewn`, each automatic area's region built with `budget`'s work to itself. An area
    /// that needs more, whose region the region code fails to join, or that bounds no area, is sewn as it is
    /// drawn, and its fill says what it says of it then.
    fn new(sewn: Vec<Sewn>, settings: &DesignSettings, budget: &Budget) -> Self {
        let count = sewn.len();
        let (mut painted, mut of_shape, mut reach) = (Vec::with_capacity(count), Vec::with_capacity(count), Vec::with_capacity(count));
        let mut rows = Vec::with_capacity(count);
        let (elements, area): (Vec<Element>, Vec<Option<AutoParams>>) = sewn
            .into_iter()
            .map(|sewn| {
                painted.push(sewn.part.map(|part| Some((Kind::Part, vec![part]))));
                of_shape.push(sewn.shape);
                reach.push(sewn.reach);
                rows.push(sewn.rows);
                (sewn.element, sewn.area)
            })
            .unzip();
        let regions = elements
            .iter()
            .zip(&area)
            .map(|(element, area)| match &element.shape {
                Shape::Fill { path, rule, .. } if area.is_some() => {
                    parts_of(path, *rule, &mut budget.meter()).ok()?.ok().filter(|parts| !parts.is_empty())
                }
                _ => None,
            })
            .collect();
        let stitch_types: Vec<Option<StitchType>> = elements.iter().map(|element| stitch_type_of(element, settings)).collect();
        let jumps = elements.iter().map(|element| jump_of(element, settings)).collect();
        let kinds = elements
            .iter()
            .zip(&stitch_types)
            .zip(&painted)
            .map(|((element, stitch_type), painted)| match painted {
                Some(Some((kind, _))) => Some(*kind),
                _ => stitch_type.map(|stitch_type| Kind::of(&element.shape, stitch_type)),
            })
            .collect();
        Shapes {
            elements,
            of_shape,
            area,
            rows,
            regions,
            changed: vec![false; count],
            removed: vec![false; count],
            reach,
            painted,
            bounds: vec![None; count],
            grown: vec![None; count],
            rails: vec![None; count],
            stitch_types,
            kinds,
            jumps,
            said: Vec::new(),
            budget: *budget,
        }
    }

    /// How many elements there are.
    fn len(&self) -> usize {
        self.elements.len()
    }

    /// The id of element `index`.
    fn id(&self, index: usize) -> Option<ElementId> {
        self.elements.get(index).map(|element| element.id.clone())
    }

    /// The settings of the rules of element `index` when it is an automatic area.
    fn rules(&self, index: usize) -> Option<&AutoParams> {
        self.area.get(index)?.as_ref()
    }

    /// Whether element `index` is a part of a shape sewn as rows ([`Sewn::rows`]).
    fn rows(&self, index: usize) -> bool {
        self.rows.get(index).copied().unwrap_or(false)
    }

    /// Whether element `index` sews a frame ([`Past::frame`]).
    fn framed(&self, index: usize) -> bool {
        self.satin(index) && self.reach.get(index).copied().flatten().is_some_and(|past| past.frame)
    }

    /// Whether element `index` sews a frame that touches another ring (`REQ-AUTO-254`).
    fn touching(&self, index: usize) -> bool {
        self.reach.get(index).copied().flatten().is_some_and(|past| past.touching)
    }

    /// Whether elements `a` and `b` are parts of one shape ([`Sewn::shape`]).
    fn same_shape(&self, a: usize, b: usize) -> bool {
        self.of_shape.get(a).is_some_and(|shape| self.of_shape.get(b) == Some(shape))
    }

    /// Whether element `index` is an automatic area.
    fn is_area(&self, index: usize) -> bool {
        self.rules(index).is_some()
    }

    /// Whether element `index` is left out: an automatic area whose every part went into its neighbours, or
    /// a part's line or column that the areas sewn after it cover whole.
    fn left_out(&self, index: usize) -> bool {
        self.removed.get(index).copied().unwrap_or(true)
    }

    /// The region of the automatic area `index` as it now is, unless it has none or is left out.
    fn region(&self, index: usize) -> Option<&[Polygon]> {
        if self.left_out(index) {
            return None;
        }
        self.regions.get(index)?.as_deref()
    }

    /// The marks of `letters` among the elements that digitizing made and that sew, each with its letter.
    fn marked(&self, letters: &Letters, budget: &Budget) -> Vec<Pair<usize>> {
        let sews = |(index, element)| (!self.left_out(index) && self.automatic(index)).then_some(element);
        letter_marks::pairs(&self.elements.iter().enumerate().map(sews).collect::<Vec<_>>(), letters, budget)
    }

    /// Whether automatic digitizing made element `index`: an automatic area, line or column.
    fn automatic(&self, index: usize) -> bool {
        self.is_area(index) || self.reach.get(index).is_some_and(Option::is_some)
    }

    /// How far element `index` sews past a rail when it is a satin column that automatic digitizing made and
    /// that sews.
    fn column(&self, index: usize) -> Option<Past> {
        if self.left_out(index) || !self.satin(index) {
            return None;
        }
        *self.reach.get(index)?
    }

    /// Whether element `index` sews as a satin column.
    fn satin(&self, index: usize) -> bool {
        self.stitch_types.get(index).copied().flatten().is_some_and(|stitch_type| stitch_type.family() == Family::Satin)
    }

    /// The rails of the satin column `index` as they are sewn, as they were found or with `meter`'s work;
    /// `None` when its settings or its rails can't be read.
    fn rails(&mut self, index: usize, meter: &mut Meter) -> Result<Option<Rails>, Exhausted> {
        let (Some(element), Some(&Some(stitch_type))) = (self.elements.get(index), self.stitch_types.get(index)) else { return Ok(None) };
        let Some(known) = self.rails.get_mut(index) else { return Ok(None) };
        rails_once(element, stitch_type, known, meter)
    }

    /// Makes the satin column `index` sew past each of its rails by what `reaches` gives it, in the order
    /// they are sewn, and past a rail given none by that rail's own pull compensation: Ink/Stitch's
    /// `pull_compensation_mm` takes one length for both rails or a length for each, and a glyph's
    /// may have one for each. A column whose pull compensation can't be
    /// read, or is out of its range, keeps it as it is, and planning says so when it reads it.
    fn reach_past(&mut self, index: usize, reaches: [Option<f64>; 2]) {
        let Some(element) = self.elements.get_mut(index) else { return };
        let Ok(Validated { params: pull, warnings }) = PullParams::from_set(&element.params) else { return };
        if !warnings.is_empty() {
            return;
        }
        let past: Vec<String> = reaches.iter().zip(pull.pull_compensation_mm).map(|(&reach, own)| reach.unwrap_or(own.get()).to_string()).collect();
        element.params.set(PULL_COMPENSATION, past.join(" ").as_str());
    }

    /// Leaves element `index` out.
    fn leave_out(&mut self, index: usize) {
        if let Some(removed) = self.removed.get_mut(index) {
            *removed = true;
        }
    }

    /// Tells the fill `index` where to start and to end, where `ends` says, as a drawn start or end does; gives its id.
    fn tell(&mut self, index: usize, [start, end]: [Option<Point>; 2]) -> Option<ElementId> {
        let element = self.elements.get_mut(index)?;
        (element.hints.start, element.hints.end) = (start, end);
        Some(element.id.clone())
    }

    /// Gives the automatic area `index` the region `parts`: none leaves it out, and some bring it back.
    fn set_region(&mut self, index: usize, parts: Vec<Polygon>) {
        if let Some(removed) = self.removed.get_mut(index) {
            *removed = parts.is_empty();
        }
        if let (Some(region), Some(changed)) = (self.regions.get_mut(index), self.changed.get_mut(index)) {
            (*region, *changed) = (Some(parts), true);
        }
        if let (Some(bounds), Some(grown)) = (self.bounds.get_mut(index), self.grown.get_mut(index)) {
            (*bounds, *grown) = (None, None);
        }
    }

    /// What element `index` paints, once [`Self::find`] found it: an automatic area its region as it now
    /// is, another fill its region, a satin column the area between its rails, a line the area its stroke
    /// paints, and a part's line or column the part. `None` for an automatic area left out, and for a
    /// shape whose region cannot be built. A part's line or column left out still paints its part, which the areas
    /// sewn after it cover whole: an area sewn before it that reaches under the part reaches under them.
    fn paint(&self, index: usize) -> Option<(Kind, &[Polygon])> {
        if self.is_area(index) {
            return self.region(index).map(|parts| (Kind::Area, parts));
        }
        // Of the other elements only parts' lines and columns are left out, and what they paint stays known.
        let (kind, parts) = self.painted.get(index)?.as_ref()?.as_ref()?;
        Some((*kind, parts.as_slice()))
    }

    /// What kind of shape element `index` is, known without finding what it paints; `None` when its
    /// settings can't be read.
    fn kind(&self, index: usize) -> Option<Kind> {
        *self.kinds.get(index)?
    }

    /// What element `index` paints when that is known without work: an automatic area's region, and the
    /// part a part's line or column sews along.
    fn known(&self, index: usize) -> Option<&[Polygon]> {
        if self.is_area(index) {
            return self.region(index);
        }
        match self.kind(index)? {
            Kind::Part => self.paint(index).map(|(_, parts)| parts),
            Kind::Area | Kind::Column | Kind::Line => None,
        }
    }

    /// Finds what element `index` paints, with the budget's work to itself, unless it is an automatic area,
    /// whose region is known, or was found before, or its settings can't be read.
    fn find(&mut self, index: usize) {
        if self.area.get(index).is_none_or(Option::is_some) || self.painted.get(index).is_some_and(Option::is_some) {
            return;
        }
        let (Some(element), Some(&Some(stitch_type))) = (self.elements.get(index), self.stitch_types.get(index)) else { return };
        let Some(rails) = self.rails.get_mut(index) else { return };
        let painted = paints(element, stitch_type, rails, &self.budget).unwrap_or_else(|said| {
            self.said.push(said);
            None
        });
        if let Some(slot) = self.painted.get_mut(index) {
            *slot = Some(painted);
        }
    }

    /// The bounds of what element `index` paints.
    fn bounds(&mut self, index: usize) -> Option<Envelope> {
        if let Some(Some(known)) = self.bounds.get(index) {
            return *known;
        }
        self.find(index);
        let found = self.paint(index).and_then(|(_, parts)| envelope(parts));
        if let Some(slot) = self.bounds.get_mut(index) {
            *slot = Some(found);
        }
        found
    }

    /// What element `index` paints, grown by [`TOUCHING`] with `meter`'s work, so that a shape that comes
    /// that near meets it.
    fn grown(&mut self, index: usize, meter: &mut Meter) -> Result<Option<Vec<Polygon>>, Failed> {
        if let Some(Some(grown)) = self.grown.get(index) {
            return Ok(Some(grown.clone()));
        }
        self.find(index);
        let Some((_, parts)) = self.paint(index) else { return Ok(None) };
        let grown = joined(ops::buffered(parts, TOUCHING, meter))?;
        if let Some(slot) = self.grown.get_mut(index) {
            *slot = Some(grown.clone());
        }
        Ok(Some(grown))
    }

    /// Puts the elements in `order`, which holds each element's index once.
    fn reorder(&mut self, order: &[usize]) {
        fn permuted<T>(items: Vec<T>, order: &[usize]) -> Vec<T> {
            let mut slots: Vec<Option<T>> = items.into_iter().map(Some).collect();
            order.iter().filter_map(|&index| slots.get_mut(index).and_then(Option::take)).collect()
        }
        use std::mem::take;
        self.elements = permuted(take(&mut self.elements), order);
        self.of_shape = permuted(take(&mut self.of_shape), order);
        self.area = permuted(take(&mut self.area), order);
        self.rows = permuted(take(&mut self.rows), order);
        self.regions = permuted(take(&mut self.regions), order);
        self.changed = permuted(take(&mut self.changed), order);
        self.removed = permuted(take(&mut self.removed), order);
        self.reach = permuted(take(&mut self.reach), order);
        self.painted = permuted(take(&mut self.painted), order);
        self.bounds = permuted(take(&mut self.bounds), order);
        self.grown = permuted(take(&mut self.grown), order);
        self.rails = permuted(take(&mut self.rails), order);
        self.stitch_types = permuted(take(&mut self.stitch_types), order);
        self.kinds = permuted(take(&mut self.kinds), order);
    }

    /// `SC-W0505` for each element left out that sets a trim or a stop after it, which has no place there,
    /// as after any element that sews nothing.
    fn unplaced(&self) -> Vec<Diagnostic> {
        let left_out = self.elements.iter().zip(&self.removed).filter(|(_, removed)| **removed);
        left_out.filter_map(|(element, _)| trim_or_stop_left_out(element).map(|said| said.with_element(element.id.clone()))).collect()
    }

    /// The places in the design of the shapes that still sew: some element of each is left.
    fn sewing(&self) -> BTreeSet<usize> {
        self.of_shape.iter().zip(&self.removed).filter(|(_, removed)| !**removed).map(|(shape, _)| *shape).collect()
    }

    /// The elements as they are sewn: each automatic area whose region changed given its outline, and the
    /// elements left out left out.
    fn into_elements(self) -> Vec<Element> {
        let Shapes { elements, regions, changed, removed, .. } = self;
        elements
            .into_iter()
            .zip(regions)
            .zip(changed.into_iter().zip(removed))
            .filter_map(|((element, region), (changed, removed))| match (removed, changed, region) {
                (true, ..) => None,
                (false, true, Some(parts)) => {
                    Some(Element { shape: Shape::Fill { path: outline(&parts), rule: FillRule::NonZero, gradient: None }, ..element })
                }
                _ => Some(element),
            })
            .collect()
    }
}

/// What `element`, sewn as `stitch_type`, paints, with `budget`'s work to itself: a fill its region, a satin
/// column the area between its rails as they are sewn, swapped and turned as its settings say, and a line
/// the area its stroke paints as drawn ([`Kind::of`]). A fill whose region, or a column whose settings or
/// rails, can't be read or built within the work paints nothing, and says why itself, since its generator
/// needs them too; so does a line that paints nothing, or so far from the origin that no design lies there.
/// The area between a column's rails and the area a line's stroke paints are only the neighbours' to find:
/// when they can't be, what is said of it. The areas sewn before a column then don't reach under it
/// (`SC-I0904`), and either keeps its place in paint order beside the shapes near it (`SC-I0907`).
fn paints(element: &Element, stitch_type: StitchType, rails: &mut Option<Option<Rails>>, budget: &Budget) -> Result<Painted, Diagnostic> {
    let meter = &mut budget.meter();
    let said =
        |failed: Failed, code: Code, finding: &str, consequence: &str| failed.said(code, finding, consequence, budget.max_work, element.id.clone());
    match (&element.shape, Kind::of(&element.shape, stitch_type)) {
        (Shape::Fill { path, rule, .. }, _) => Ok(parts_of(path, *rule, meter).ok().and_then(Result::ok).map(|parts| (Kind::Area, parts))),
        (Shape::Stroke { .. }, Kind::Column) => {
            let Ok(Some(rails)) = rails_once(element, stitch_type, rails, meter) else { return Ok(None) };
            let unfound = |failed| {
                let consequence = format!("the areas sewn before it don't reach under it, and {KEPT}");
                said(failed, Code::AutoUnder, "what this satin column covers", &consequence)
            };
            Ok(Some((Kind::Column, joined(between(&rails, meter)).map_err(unfound)?)))
        }
        (Shape::Stroke { path, width, join, cap }, _) => {
            let style = Style { width: *width, join: *join, cap: *cap, split: false, least: 0.0 };
            stroked(path, style, meter).map_err(|failed| said(failed, Code::AutoOrder, "what this line covers", KEPT))
        }
    }
}

/// The rails of the satin column `element`, sewn as `stitch_type`, as they are sewn, swapped and turned as
/// its settings say, with `meter`'s work; `None` for a fill, and for a column whose settings or rails can't
/// be read.
fn rails_of(element: &Element, stitch_type: StitchType, meter: &mut Meter) -> Result<Option<Rails>, Exhausted> {
    let Shape::Stroke { path, width, join, .. } = &element.shape else { return Ok(None) };
    let Ok(Validated { params, .. }) = SatinParams::from_set_as(&element.params, stitch_type) else { return Ok(None) };
    let Some(column) = satin::rails(path, *width, *join, &mut Vec::new(), meter)? else { return Ok(None) };
    Ok(Some(satin::sewn_rails(&column, &params, meter)?))
}

/// [`rails_of`] as `known` has them, or found with `meter`'s work and kept there. A column's settings that
/// its rails go by, which rail is first and which way each runs, stay as they are here: only how far it sews
/// past each rail changes ([`Shapes::reach_past`]).
fn rails_once(element: &Element, stitch_type: StitchType, known: &mut Option<Option<Rails>>, meter: &mut Meter) -> Result<Option<Rails>, Exhausted> {
    if let Some(rails) = known {
        return Ok(rails.clone());
    }
    let rails = rails_of(element, stitch_type, meter)?;
    *known = Some(rails.clone());
    Ok(rails)
}

/// What a line along `path` drawn with `style` paints, with `meter`'s work: the area its stroke paints, or
/// `None` for one that paints nothing, or so far from the origin that no design lies there.
fn stroked(path: &Path, style: Style, meter: &mut Meter) -> Result<Painted, Failed> {
    match painted(path, style, meter)? {
        super::Painted::Area { parts, .. } => Ok(Some((Kind::Line, parts.map_err(|_| Failed::Unjoined)?))),
        super::Painted::Nothing | super::Painted::TooFar => Ok(None),
    }
}

/// The region that `path` bounds under `rule`, every part kept, however small: the area a fill's region is
/// built from ([`region::build`]), before the parts too small for a row are left out.
pub(super) fn parts_of(path: &Path, rule: FillRule, meter: &mut Meter) -> Result<Parts, Exhausted> {
    let flat = stroke::flatten(path, stroke::SHAPE_TOLERANCE, meter)?;
    let rings: Vec<Vec<Point>> =
        flat.pieces.into_iter().map(|piece| geom::closed(&piece.points)).filter(|ring| geom::without_repeats(ring).len() >= 4).collect();
    Ok(region::area(&rings, |w| region::fills(rule, w), meter)?.parts)
}

/// The area between a satin column's `rails`, running the same way as they are sewn: the ring along the
/// first and back along the second. Rails that close make it a ring round the first, over to the second's
/// start, round the second the other way and back, which bounds the ring between them: the stretch over
/// and back adds nothing.
fn between(rails: &[Vec<Point>; 2], meter: &mut Meter) -> Result<Parts, Exhausted> {
    let [first, second] = rails;
    let ring: Vec<Point> = first.iter().chain(second.iter().rev()).copied().collect();
    Ok(region::area(&[ring], |w| w != 0, meter)?.parts)
}

/// The bounds of `parts`' outlines; `None` for no parts.
fn envelope(parts: &[Polygon]) -> Option<Envelope> {
    let points: Vec<Point> = parts.iter().flat_map(|part| part.outline.iter().copied()).collect();
    (!points.is_empty()).then(|| Envelope::of(&points))
}

/// Whether bounds `a`, grown by `by` on every side, and bounds `b` overlap, edges included.
pub(crate) fn near(a: &Envelope, by: f64, b: &Envelope) -> bool {
    a.min_x - by <= b.max_x && b.min_x <= a.max_x + by && a.min_y - by <= b.max_y && b.min_y <= a.max_y + by
}

#[cfg(test)]
mod tests;
