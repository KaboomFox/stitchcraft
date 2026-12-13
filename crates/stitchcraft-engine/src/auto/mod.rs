//! Automatic digitizing: the stitches of a shape without settings, chosen by its width.
//!
//! Design: `docs/src/design/image-to-embroidery.md`. A host marks a shape *automatic* when it has no settings
//! and the user asked for automatic digitizing (`--auto`): a VectorCraft object with no StitchCraft effect,
//! an SVG element with no `inkstitch:` attribute (`REQ-AUTO-001`). In VectorCraft, StitchCraft's Auto effect
//! asks for it too, for the objects it reaches, its parameters their settings of the rules (`REQ-VC-016`).
//! Before anything is generated,
//! [`digitized`] turns each automatic element into ordinary elements whose settings say what to sew, so
//! every stage after it, and every host, treats them as it treats a shape set by hand. It keeps the
//! element's other settings, such as the trim after it that an Ink/Stitch command asks for; a shape sewn
//! as several elements keeps its trim and stop for the last.
//!
//! The stitches follow the shape's width at the size it sews ([`Stitches`]), measured to the micrometre,
//! so that a width written in another unit, which converts to a bound give or take a rounding error, is
//! that bound. Each rule goes by the settings of the element it digitizes, StitchCraft's own parameters
//! ([`AutoParams`], `REQ-AUTO-020`): its widest satin column, its narrowest triple run, its overlap, its
//! smallest area and whether it leaves the background out. An element that sets none takes the defaults,
//! which the requirements give as their numbers, and one with a setting that doesn't read sews nothing
//! (`SC-E0101`).
//!
//! - An area is a tatami fill, with the fill's defaults (`REQ-AUTO-002`), apart from its parts sewn along
//!   their middles. A part narrower than the design's narrowest satin stroke, `min_satin_stroke_width_mm`,
//!   everywhere is a running stitch along its centre line (`narrow`, `REQ-AUTO-013`), and a part no wider
//!   than the widest satin column everywhere is satin columns between its own outlines (`columns`,
//!   `REQ-AUTO-016`). A part wider than that in places is split (`split`, `REQ-AUTO-019`): its broad parts
//!   are filled, and its narrow parts, cut square where they meet them, are sorted by their width as a part
//!   is. They sew after the rest of the area, named after it with `#2`, `#3` and so on, or the first with
//!   the area's own name when nothing of it is filled.
//! - Every automatic satin column, a stroke's or a part's, has the underlay of its width ([`underlay`],
//!   `REQ-AUTO-018`): a centre walk below [`CONTOUR_FROM`], a contour up to [`ZIGZAG_ABOVE`], and a contour
//!   and a zigzag wider.
//! - A stroke no wider than the design's narrowest satin stroke is a running stitch along its path
//!   (`REQ-AUTO-002`): a satin column that narrow is too narrow to stitch across (`REQ-SAT-015`).
//! - A running stitch is a triple run, bean stitch 1, from the narrowest triple run (`REQ-AUTO-015`): a
//!   stroke as wide as it is drawn, a narrow part as wide as the circles that fit inside it along its
//!   centre line.
//! - A stroke up to the widest satin column is a satin column as wide as the stroke, its path the
//!   column's centre line (`REQ-AUTO-003`, `REQ-SAT-016`). A centre line is one subpath, so a stroke of
//!   several sews a column for each, in order, the second and later named after the stroke with `#2`, `#3`
//!   and so on. A traced line's ends are round or square, and the cap is part of the line drawn: an open
//!   end with such a cap reaches half the stroke's width past the path's end, as far as the cap does, along
//!   the direction the path ends in. A subpath that a column cannot follow, because it turns more tightly
//!   than the stroke is wide or is shorter than a CSS pixel, and a dot that a round or square cap draws,
//!   are filled instead, as a wider stroke is (`SC-I0902`). Whether a column can be made is found as the
//!   satin column finds it, from the rails it would make; a subpath that draws nothing, a dot with a
//!   butt cap, is left out (`SC-W0401`).
//! - A wider stroke is the tatami fill of the area it paints (`area`, `REQ-AUTO-004`): satin stitches
//!   longer than that are loose. The fill is given that area's outline, already joined into one region,
//!   so that it sews and is said of as the fill of a shape so drawn. Its parts too small to sew are kept in
//!   the outline, and are specks then, merged into a neighbour or left out (`SC-I0905`). An area that would
//!   reach more than 10 m from the origin, where no design lies, is left out (`SC-W0903`).
//!
//! A stroke that paints nothing at all, every subpath a dot with a butt cap or none, sews as it would
//! without the switch, and the running stitch says what it says of it. So a design that plans without
//! the switch plans with it (`REQ-AUTO-006`).
//!
//! [`digitized`] also says how many shapes it digitized and what they sew as (`SC-I0901`). Each automatic
//! element has the budget's work to itself, as each element has for its generator; one that needs more
//! is left out with `SC-E0004`, and the rest of the design still plans (`REQ-GEN-002`).
//!
//! An automatic shape is cut to its clips before anything else (`clips`, `REQ-GEN-005`), so that what shows
//! of it is what is digitized.
//!
//! The shapes of a traced picture meet, and [`digitized`] then sews them as neighbours (`auto::neighbours`):
//! the lowest shape is left out when it is the picture's background (`REQ-AUTO-009`), but for what shows of
//! it inside the picture, and before anything is digitized the layers are flattened (`REQ-AUTO-023`): each
//! area is given what shows of it, an area wider than a satin column somewhere is given whole under the
//! details that fill its holes, and it moves back before them. Specks then merge into the areas beside them
//! (`REQ-AUTO-008`), the elements sew in an order of their own, with few thread changes (`REQ-AUTO-010`), and
//! each automatic area reaches under the shapes sewn after it, or is cut away under the shapes that cover it
//! (`REQ-AUTO-007`). A design that asks for its threads sorted
//! (`--sort-colours`, [`Design::sort_colours`]) has every element ordered so, its elements with settings
//! too, with automatic elements or without (`REQ-AUTO-011`). A part's line or column paints the part to its
//! neighbours, and the areas sewn before it reach under it.

mod area;
pub(crate) mod cap;
mod clips;
mod columns;
mod corners;
pub use corners::{CORNER_TURN, CUT_REACH, Cause, END_REACH, Place, Refused, SHARP};
mod ends;
mod expand;
mod flat;
pub(crate) mod glyphs;
mod guides;
mod holes;
pub(crate) mod letters;
mod marks;
mod narrow;
mod neighbours;
mod params;
pub mod rules;
mod satin_settings;
mod smooth;
mod split;
mod style;
pub(crate) mod thick;
mod thin;
mod wide;
pub(crate) mod x_corners;
mod x_thin;

pub use expand::expand;
pub(crate) use glyphs::Framed;
use glyphs::least::Crowding;
use guides::Guides;
pub(crate) use holes::Open;
use holes::clear;
use marks::Marks;
#[cfg(test)]
pub(crate) use neighbours::default_base_layer;
use neighbours::{Background, Past, Sewn, no_area, parts_of, speck};
pub use neighbours::{TOUCHING, is_part};
pub use params::{
    ADVANCED, AutoParams, COLUMN_OVERLAP, COLUMN_REACH, DETAILS_LAST, EVEN_BELOW, EVEN_OPEN, FILL_ANGLE, FILL_OUTLINE, FILL_UNEVEN, GLYPH_ROUTE,
    IGNORE_BACKGROUND, LETTERING_COLUMN, LONGEST_SATIN_STITCH, MAX_REACH, MAX_SATIN_WIDTH, MAX_SPLIT_SATIN_WIDTH, MAX_UNEVENNESS, MIN_AREA,
    MIN_FILL_WIDTH, MIN_LIKENESS, MIN_LINE_UNEVENNESS, MIN_SLENDERNESS, MIN_TRIPLE_RUN_WIDTH, OVERLAP, PREFER, SHORT_STITCHES, STITCH, TAPER,
    THICK_CAP_FILLS, THICK_WARN_FILLS, THREAD_ONCE, WIDEST_SPLIT_SATIN,
};
use rules::{Asked, Bounds, Fired, Measures, RuleId};
use satin_settings::satin_params;
pub use satin_settings::underlay;
pub(crate) use satin_settings::walks_once;
pub use thick::{Held, WARNING_CHARS};

use std::borrow::Cow;
use std::collections::BTreeSet;

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Fix, Labels, Meter, Mm, Point, Rect};
use stitchcraft_params::{Family, ParamSet, StitchType, Validated};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::thickness::THREAD;

use crate::common::{LOCK_END, LOCK_END_SCALE, LOCK_START, LOCK_START_SCALE, STOP_AFTER, TRIM_AFTER};
use crate::design::{
    Cap, Design, DesignSettings, Element, FillRule, Frame, Guide, Hints, Join, Lettered, Path, Segment, Shape, Subpath, within_working_limit,
};
use crate::generate::approach;
use crate::generators::passes::BEAN_STITCH_REPEATS;
use crate::generators::running::TOLERANCE;
use crate::generators::satin::{self, PUSH_COMPENSATION};
use crate::generators::tatami::{ANGLE, TURN_STITCHES};
use crate::generators::{TooSmall, mm, too_small};
use crate::normalize::region::{self, Polygon, Unjoined};
use crate::normalize::strips::Line;
use crate::normalize::stroke;

/// The narrowest automatic satin column with a contour underlay: a narrower one has a centre walk. MC-8
/// confirms or changes it.
pub const CONTOUR_FROM: Mm = Mm::from_tenths(20);

/// The widest automatic satin column with a contour underlay alone: a wider one has a zigzag over its
/// contour. MC-8 confirms or changes it.
pub const ZIGZAG_ABOVE: Mm = Mm::from_tenths(40);

/// The width of the line an outline round a fill is drawn as (`REQ-AUTO-051`): a thread's.
pub const OUTLINE_WIDTH: Mm = Mm::from_tenths(4);

/// How far an outline round a fill may stray from the fill's edge (`REQ-AUTO-051`), its
/// `running_stitch_tolerance_mm` unless the shape sets one: half a running stitch's own 0.2 mm, a quarter of
/// a thread. At 0.2 mm, stitches 2.5 mm long keep to a circle 9.6 mm across, and it sews with 12 sides.
pub const OUTLINE_TOLERANCE: Mm = Mm::from_tenths(1);

/// How close, in millimetres, a needle point of an automatic satin column may come to the last one left in
/// place on its rail before it is moved in along its stitch, with `auto_short_stitches` `crowded` (`REQ-AUTO-173`),
/// and how close a crowded point lies where the cap may pull it in (`REQ-AUTO-171`): closer than the 0.4 mm that a
/// rail's points lie apart on a straight column, so that only the points of a curve's inside crowd, where a
/// column fans and lays up to 4 fills of thread by itself, and every stitch of a straight one spans it.
pub const CROWDED_CLOSER_THAN: f64 = 0.35;

/// How far the crowded needle points of an automatic satin column ([`CROWDED_CLOSER_THAN`]) are moved in, in
/// percent of their stitch's width, taking turns (`REQ-AUTO-171`, `REQ-AUTO-173`): a quarter and a half, so that of 3
/// stitches that fan to one point one reaches it, one ends a quarter of the column short of it and one half.
pub const CROWDED_INSETS: &str = "25 50";

/// How much farther apart than its spacing an automatic satin column's needle points may lie on the outside of
/// a bend, in percent, so that those on the inside lie the spacing apart (`REQ-AUTO-170`, `REQ-SAT-030`): its
/// `bend_open_percent`. At 25 the outside's points lie 0.5 mm apart at the most, 1.25 threads, and a bend
/// whose inside radius is 0.8 of its outside's or more doesn't crowd.
pub const BEND_OPENED: f64 = 25.0;

/// How far past its rail as drawn a crowded needle point of an automatic satin column whose rails pair evenly
/// (`columns::EVEN`) may move in, in millimetres (`REQ-AUTO-085`): a quarter of a thread. Its first inset is
/// held to the column's pull compensation and this, so that the point's thread, half a thread wide on each
/// side, still covers the column's edge, and no notch opens in it.
pub const EDGE_REACH: f64 = THREAD / 4.0;

/// How wide a hole of an automatic area must be for the satin columns along it to keep it open, in
/// millimetres (`REQ-AUTO-084`): a disc twice a thread across fits in it. A column's rail along such a hole
/// has no pull compensation on that side, so its stitches end on the hole's edge, and each edge's thread
/// spreads half a thread into it: a thread's width of what lies under the hole shows between them. A hole
/// that a shape drawn later meets is no such hole, and the column reaches under that shape as before.
pub const OPEN_HOLE: Mm = Mm::from_tenths(8);

/// The lock that automatic digitizing gives what it makes (`REQ-AUTO-072`): back and forth twice, each step
/// as long as the reference machine's shortest stitch, 0.3 mm. The half stitch goes up to 1 mm, and lays its
/// 4 stitches across a narrow shape, so that 2 or 3 locks at one spot piled up to 2.75 fills. A step as
/// short as the machine sews stays as short where the first stitch is short, as the half stitch does there.
const LOCK_SHAPE: &str = "back_forth";

/// Room left in an id made for a column of a stroke of several subpaths, for the `~2` a clash adds
/// ([`Labels::claim`]).
const CLAIM_ROOM: usize = 12;

/// The settings that act after an element: a shape sewn as several elements keeps them for its last.
const AFTER: [&str; 2] = [TRIM_AFTER, STOP_AFTER];

/// The stitches automatic digitizing gives a shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stitches {
    /// A tatami fill of the area.
    Fill,
    /// A running stitch along the stroke's path.
    Running,
    /// A satin column as wide as the stroke, along its path.
    Satin,
    /// A tatami fill of the area the stroke paints.
    FilledStroke,
}

impl Stitches {
    /// The stitches of a stroke `width` wide in a design with `settings`, whose settings of the rules are
    /// `rules`, by the rules' table (`rules::choose`): a running stitch no wider than the design's narrowest
    /// satin stroke, a satin column no wider than the widest satin column, and a fill wider than both, each
    /// width measured to the micrometre. A stroke that names its stitch (`auto_stitch`) runs or is filled at
    /// any width, and is a satin column at a width a column can have.
    pub fn of_stroke(width: Mm, settings: &DesignSettings, rules: &AutoParams) -> Stitches {
        of_stroke(width, &Bounds::of(rules, settings.min_satin_stroke_width)).1
    }

    /// Whether the stitches cover the stroke's width, as a satin column or a fill does, so that what a host
    /// draws across a stroke matters to them: its alignment and its width profile, or how unevenly its
    /// transforms stretch it (`REQ-AUTO-005`).
    pub const fn across(self) -> bool {
        matches!(self, Stitches::Satin | Stitches::FilledStroke)
    }
}

/// The rule that a stroke `width` wide sews by under `bounds`, and the stitches that gives it.
fn of_stroke(width: Mm, bounds: &Bounds) -> (Fired, Stitches) {
    let measures = Measures::of_stroke(width.get(), bounds);
    let rule = rules::choose(&measures, bounds);
    let stitches = match (rule, bounds.asked) {
        (RuleId::Line, _) | (RuleId::Asked, Asked::Run) => Stitches::Running,
        (RuleId::Column | RuleId::Wide, _) | (RuleId::Asked, Asked::Satin) => Stitches::Satin,
        _ => Stitches::FilledStroke,
    };
    (Fired { rule, measures: Some(measures) }, stitches)
}

/// Whether `width` is no wider than `bound`, both measured to the micrometre.
fn at_most(width: Mm, bound: Mm) -> bool {
    micrometres(width.get()) <= micrometres(bound.get())
}

/// `length` millimetres in whole micrometres.
fn micrometres(length: f64) -> f64 {
    (length * 1000.0).round()
}

/// Whether a running stitch `width` millimetres wide is a triple run by `rules`: from the narrowest triple
/// run, to the micrometre.
fn tripled(width: f64, rules: &AutoParams) -> bool {
    micrometres(width) >= micrometres(rules.auto_min_triple_run_width_mm.get())
}

/// The settings of the rules that `params`, an automatic element's, give it ([`AutoParams`]), each its
/// default when they set none; `None` when one doesn't read, which [`digitize`] says, and the element sews
/// nothing. A host reads them to tell how a line it reads sews ([`Stitches::of_stroke`]).
pub fn rules(params: &ParamSet) -> Option<AutoParams> {
    AutoParams::from_set(params).ok().map(|read| read.params)
}

/// The settings of the rules that the automatic `element` sets, as [`rules`] reads them, with `SC-W0102` in
/// `said` for each value read as the nearest it takes; `None`, with `SC-E0101` in `said`, when one doesn't
/// read, and the element sews nothing (`REQ-AUTO-020`).
fn read(element: &Element, said: &mut Vec<Diagnostic>) -> Option<AutoParams> {
    let (rules, diagnostics) = match AutoParams::from_set(&element.params) {
        Ok(Validated { params, warnings }) => (Some(params), warnings),
        Err(problems) => (None, problems),
    };
    // A glyph's every contour sews: no part of it is a speck, and no glyph is the background (`REQ-FONT-040`).
    let rules = rules.map(|rules| held(element, rules));
    said.extend(diagnostics.into_iter().map(|d| d.with_element(element.id.clone())));
    rules
}

/// `rules` as `element` goes by them: a glyph's as [`glyph_rules`] holds them, any other shape's as they are.
pub(super) fn held(element: &Element, rules: AutoParams) -> AutoParams {
    match &element.lettered {
        Some(Lettered::Glyph(frame)) => glyph_rules(&rules, frame),
        _ => rules,
    }
}

/// `rules` as a glyph of a font file in `frame` goes by them: no part of it is a speck and it is never the
/// background (`REQ-FONT-040`), and no part of it is filled for the unevenness of its width (`REQ-FONT-063`):
/// a glyph is drawn thick and thin on purpose, so its parts go by their columns. A glyph digitized as any shape
/// is ([`letters::Strokes::Shape`]) keeps the element's `auto_fill_uneven`. The other settings stay as the
/// element sets them.
fn glyph_rules(rules: &AutoParams, frame: &Frame) -> AutoParams {
    let fill_uneven = rules.auto_fill_uneven && frame.strokes() == Some(letters::Strokes::Shape);
    AutoParams { auto_min_area_mm2: 0.0, auto_ignore_background: false, auto_fill_uneven: fill_uneven, ..rules.clone() }
}

/// Whether `element` is a glyph of a font file ([`Lettered::Glyph`]).
pub(crate) fn glyph(element: &Element) -> bool {
    matches!(element.lettered, Some(Lettered::Glyph(_)))
}

/// Whether the cap may pull in the crowded points of an automatic satin column sewn with `set` below the
/// warning's limit as well, at its tight turns and under later shapes: with `auto_short_stitches` `knots`
/// (`REQ-AUTO-195`). A set that doesn't read pulls in nothing there.
pub(crate) fn knots(set: &ParamSet) -> bool {
    AutoParams::from_set(set).is_ok_and(|read| read.params.auto_short_stitches == params::KNOTS)
}

/// `params`, an element's that automatic digitizing made, with the locks of [`LOCK_SHAPE`] at each end whose
/// lock its shape doesn't set, neither its shape nor its step (`REQ-AUTO-072`).
fn small_locks(params: &mut ParamSet) {
    let step = REFERENCE.min_stitch.get().to_string();
    for (lock, scale) in [(LOCK_START, LOCK_START_SCALE), (LOCK_END, LOCK_END_SCALE)] {
        if params.get(lock).is_none() && params.get(scale).is_none() {
            params.set(lock, LOCK_SHAPE);
            params.set(scale, step.as_str());
        }
    }
}

/// What [`digitize`] makes of an automatic element.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Digitized {
    /// The ordinary elements that sew it, in order; none when it is left out.
    pub elements: Vec<Element>,
    /// For each of the elements, in order, the part of an area that it sews along the middle of, as a narrow
    /// part's line or a column, which it paints to its neighbours; `None` for any other element.
    pub parts: Vec<Option<Polygon>>,
    /// What is said of it: `SC-I0902` for each part filled because a satin column cannot follow it,
    /// `SC-W0401` for each part that draws nothing, `SC-W0903` for an area that reaches too far, and
    /// `SC-E0009` for a part of an area whose width or centre line could not be found, a bug.
    pub diagnostics: Vec<Diagnostic>,
    /// Each part that the column rule refused, and each piece of a glyph's part cut at its corners that it
    /// would still refuse, with why: what the later steps of lettering are measured by (`REQ-FONT-042`).
    pub refused: Vec<Refused>,
    /// The stitches it sews as, as `SC-I0901` counts them: a stroke whose every part is filled is a fill, an
    /// area whose every part runs is a running stitch, and one with no part filled and a satin column among
    /// its parts' columns is satin columns. `None` when it sews nothing, or as it would without the switch
    /// because it paints nothing.
    pub stitches: Option<Stitches>,
    /// The thread of its satin columns, and of those whose stitches crowd (`REQ-FONT-064`).
    pub(crate) crowding: Crowding,
    /// Each element's line, its subpath's place in a stroke of several subpaths: the lines of one shape tour
    /// as shapes do (`REQ-AUTO-218`). An element past its end is of the first line, as any other shape's.
    pub(crate) lines: Vec<usize>,
}

impl Digitized {
    /// Adds `element`, which sews along the middle of the part `part` when it has one.
    fn add(&mut self, element: Element, part: Option<Polygon>) {
        self.elements.push(element);
        self.parts.push(part);
    }

    /// Adds `element`, a part of the line `line` of a stroke of several subpaths, whose every part is added so.
    fn add_on(&mut self, line: usize, element: Element) {
        self.lines.push(line);
        self.add(element, None);
    }
}

/// The elements of `design` as they are generated, in the order they sew: each automatic element cut to its
/// clips (`auto::clips`), turned into the elements its stitches need ([`digitize`]) and named, the others as
/// they are, and the elements then sewn as neighbours (`auto::neighbours`); and what was said of them:
/// `SC-W0013` for a shape its clips leave nothing of, `SC-I0901` for the shapes
/// digitized, what [`digitize`] says of each, its settings of the rules first, `SC-E0004` for each one left
/// out because digitizing and naming it needs more work than `budget` allows an element, and what is said of
/// the background, the layers, the specks, the order and the overlaps (`SC-W0906`, `SC-I0908`, `SC-I0905`,
/// `SC-I0907`, `SC-I0904`). A design without automatic elements that doesn't ask for its threads sorted
/// comes back as it is.
pub fn digitized<'d>(design: &'d Design, budget: &Budget) -> (Cow<'d, [Element]>, Vec<Diagnostic>) {
    let Sewing { elements, diagnostics, .. } = sewing(design, budget, false, None);
    (elements, diagnostics)
}

/// What [`sewing`] makes of a design.
#[derive(Clone)]
pub(crate) struct Sewing<'d> {
    /// The elements as they are generated, in the order they sew.
    pub(crate) elements: Cow<'d, [Element]>,
    /// What was said of them.
    pub(crate) diagnostics: Vec<Diagnostic>,
    /// The ids of the base layer's pieces among the elements (`REQ-AUTO-028`): planning makes every stitch
    /// of theirs underlay.
    pub(crate) base: Vec<ElementId>,
    /// The limits of the design's thickness, by its lowest automatic shape's settings (`REQ-AUTO-062`);
    /// `None` for a design without an automatic shape, which is not measured.
    pub(crate) limits: Option<thick::Held>,
    /// The ids of the elements that digitizing made, the base layer's pieces and the outlines among them:
    /// every element but those with settings. Planning runs the thread under later shapes between them
    /// where it would jump (`REQ-AUTO-053`).
    pub(crate) made: BTreeSet<ElementId>,
    /// The ids of the elements digitizing made of shapes that lean to satin columns as the logo style sets
    /// them, where the photo style would sew the design otherwise ([`style::leaning`]): the thickness
    /// warning names the photo style where one lays thread at the thickest spot (`REQ-AUTO-169`).
    pub(crate) leaning: BTreeSet<ElementId>,
    /// Whether each thread is threaded once where the shapes allow it (`auto_thread_once`, `REQ-AUTO-184`) in
    /// an order that the strict rules, those of the setting off, wouldn't allow: a design so sewn that is too
    /// thick is planned again with each line after the fills it borders (`REQ-AUTO-189`), unless it sews no
    /// more than the tolerance it holds above the limit (`auto_thread_once_tolerance_fills`, `REQ-AUTO-215`).
    /// `None` for an order they allow, which is itself a strict order with as few thread changes, so there is
    /// nothing to weigh.
    pub(crate) once: Option<f64>,
    /// The elements that sew a font file's glyphs, each in its glyph's frame (`REQ-FONT-047`): planning
    /// generates them there and moves their stitches into the design.
    pub(crate) framed: Framed,
    /// The thread of the satin columns digitizing made, and of those whose stitches crowd (`REQ-FONT-064`).
    pub(crate) crowding: Crowding,
}

/// [`digitized`], with the ids of the base layer's pieces. When `strict`, each line sews after the fills it
/// borders, as with `auto_thread_once` off (`REQ-AUTO-189`).
/// Each glyph of a font file is planned alone by `planner`, when there is one: routed inside it (`REQ-FONT-050`),
/// and digitized the least thick way (`REQ-FONT-062`).
pub(crate) fn sewing<'d>(design: &'d Design, budget: &Budget, strict: bool, planner: Option<&glyphs::Planner<'_>>) -> Sewing<'d> {
    // A font file's glyphs are digitized each alone in its frame and placed (`REQ-FONT-047`).
    glyphs::framed(design, budget, strict, (inner, planner)).unwrap_or_else(|| inner(design, budget, strict))
}

/// [`sewing`] of a design whose glyphs, if any, are digitized where they stand: a glyph alone in its frame.
fn inner<'d>(design: &'d Design, budget: &Budget, strict: bool) -> Sewing<'d> {
    let automatic = design.elements().iter().any(|element| element.automatic);
    if !design.sort_colours && !automatic {
        let diagnostics = marks::unused_all(&design.marks, &design.guides);
        let (mut base, mut made) = (Vec::new(), BTreeSet::new());
        // The elements set as digitizing's own sew as it made them (`REQ-AUTO-143`).
        let elements = expand::marked(Cow::Borrowed(design.elements()), &mut base, &mut made);
        let limits = expand::limits(None, &made, &design.settings);
        return Sewing {
            elements,
            diagnostics,
            base,
            made,
            limits,
            leaning: BTreeSet::new(),
            once: None,
            framed: Framed::default(),
            crowding: Crowding::default(),
        };
    }
    let mut diagnostics = Vec::new();
    // Each mark's area and each guide's line are read once, before the shapes are cut to their clips.
    let marks = Marks::of(&design.marks, budget).guided(&design.guides, budget);
    // Each automatic shape is cut to its clips first, so that what shows of it is digitized and hides others.
    let cut = clips::cut(design, budget, &mut diagnostics);
    let design = cut.as_ref().unwrap_or(design);
    let elements = design.elements();
    // Each automatic element's settings of the rules, read once: none for an element with settings, or with a
    // setting that doesn't read, which sews nothing.
    let rules: Vec<Option<AutoParams>> =
        elements.iter().map(|element| if element.automatic { read(element, &mut diagnostics) } else { None }).collect();
    // The outlines of the areas that ask for it are smoothed before anything is measured (`REQ-AUTO-131`).
    let smoothed = smooth::outlines(design, &rules, budget, &mut diagnostics);
    let design = smoothed.as_ref().unwrap_or(design);
    let elements = design.elements();
    // Each automatic element's settings in the other style, for the notice that the style matters (`REQ-AUTO-151`).
    let others = style::others(elements, &rules);
    // The ids given out: the design's, then each part's that a stroke of several subpaths adds. A design's
    // ids are unique (`Design::new`), so each is taken as it is, which costs no work and cannot fail.
    let mut taken = Labels::default();
    for element in elements {
        let _ = taken.claim(element.id.as_str().to_string(), &mut budget.meter());
    }
    // The picture's background is left out before anything is digitized, unless the lowest shape sews it, and
    // the layers are flattened: what shows of the background inside the picture is sewn.
    let background = neighbours::background(design, rules.first().and_then(Option::as_ref), budget);
    let layers = neighbours::flattened(design, &rules, matches!(background, Some(Background::Found)), budget);
    // Thin lines, such as the strands of fur a photo traces into, merge into the areas beside them.
    let (layers, merges, would) = neighbours::lines_merged(layers, (&rules, &others), design.settings.min_satin_stroke_width, &marks, budget);
    let mut tally = style::Tally::default();
    tally.lines(merges.len(), would);
    // How each shape digitized sews, by its place in the design.
    let mut digitized = Vec::new();
    let mut crowding = Crowding::default();
    let mut sewn = Vec::with_capacity(layers.elements.len());
    for (index, element) in layers.elements {
        if !element.automatic {
            sewn.push(Sewn { element: element.into_owned(), area: None, automatic: false, reach: None, shape: index, line: 0, part: None });
            continue;
        }
        // An automatic element with a setting that doesn't read sews nothing, as `SC-E0101` said.
        let Some(rules) = rules.get(index).and_then(Option::as_ref) else { continue };
        let mut meter = budget.meter();
        // A hole of an area that a shape drawn later meets is not kept open (`REQ-AUTO-084`).
        let later = elements.get(index + 1..).unwrap_or_default();
        let open = |hole: Rect, meter: &mut Meter| clear(later, hole, meter);
        // A guide steers an area digitized whole under its details only where it shows (`REQ-AUTO-109`).
        let shown = layers.shown.get(&index).map(Vec::as_slice);
        let made = match made_by(&element, &design.settings, rules, (&open, &marks, shown), &mut meter)
            .and_then(|(made, fired)| Ok((named(made, &element, &mut taken, &mut meter)?, fired)))
        {
            Ok((made, fired)) => {
                if let Some(other) = others.get(index).and_then(Option::as_ref) {
                    let narrowest = design.settings.min_satin_stroke_width;
                    tally.parts(&element.id, &fired, (&Bounds::of(rules, narrowest), &Bounds::of(other, narrowest)), budget);
                }
                made
            }
            Err(exhausted) => {
                diagnostics.push(exhausted.diagnostic(budget, Some(element.id.clone())));
                continue;
            }
        };
        digitized.push((index, made.stitches));
        crowding = crowding.and(made.crowding);
        diagnostics.extend(made.diagnostics);
        let part = |(at, (element, part)): (usize, (Element, Option<Polygon>))| Sewn {
            area: matches!(element.shape, Shape::Fill { .. }).then(|| rules.clone()),
            reach: matches!(element.shape, Shape::Stroke { .. }).then(|| Past::of(rules)),
            element: turning(element),
            automatic: true,
            shape: index,
            line: made.lines.get(at).copied().unwrap_or_default(),
            part,
        };
        sewn.extend(made.elements.into_iter().zip(made.parts).enumerate().map(part));
    }
    match (background, elements.first()) {
        (Some(Background::Found), Some(lowest)) => diagnostics.push(neighbours::left_out(lowest, layers.kept)),
        (Some(Background::Unknown(said)), _) => diagnostics.push(said),
        _ => {}
    }
    diagnostics.extend(layers.said);
    // The design goes by its lowest automatic shape's settings of the base layer.
    let lowest = rules.iter().flatten().next();
    let base = lowest.filter(|rules| rules.auto_base_layer);
    // A design that turns the base layer off is told that fabric may show (`SC-I0911`).
    diagnostics.extend(lowest.filter(|rules| !rules.auto_base_layer).map(|_| neighbours::base_off()));
    let outlined = lowest.is_some_and(|rules| rules.auto_fill_outline);
    // The details sew last only when the lowest automatic shape asks for it (`REQ-AUTO-098`).
    let last = lowest.is_some_and(|rules| rules.auto_details_last);
    // Each thread is threaded once where the shapes allow it unless the lowest automatic shape turns it off
    // (`REQ-AUTO-184`, `REQ-AUTO-186`).
    let once = !strict && lowest.is_none_or(|rules| rules.auto_thread_once);
    let limits = lowest.map(thick::held);
    // A font file's glyphs sew in the order they were set in, the text's reading order (`REQ-FONT-040`).
    let glyphs: BTreeSet<usize> = elements.iter().enumerate().filter(|(_, element)| glyph(element)).map(|(index, _)| index).collect();
    let how = neighbours::How { sorted: design.sort_colours, outlined, last, once, marks: &marks, glyphs: &glyphs };
    let mut beside = neighbours::beside(sewn, &design.settings, budget, how, base.map(|rules| (rules, &mut taken)));
    diagnostics.extend(std::mem::take(&mut beside.said));
    diagnostics.extend(marks.said(automatic));
    for (id, lines) in std::mem::take(&mut beside.outlines) {
        diagnostics.extend(outline_after(&mut beside.elements, &id, lines, &mut taken, &design.settings, budget));
    }
    // Of the shapes digitized, those that sew: the areas sewn after one may cover it whole.
    let mut counts = Counts::default();
    for (_, stitches) in digitized.into_iter().filter(|(index, _)| beside.sewing.contains(index)) {
        counts.add(stitches);
    }
    diagnostics.splice(0..0, counts.said());
    let set: BTreeSet<&ElementId> = elements.iter().filter(|element| !element.automatic).map(|element| &element.id).collect();
    let mut elements = beside.elements;
    let mut made: BTreeSet<ElementId> = elements.iter().filter(|element| !set.contains(&element.id)).map(|element| element.id.clone()).collect();
    for element in elements.iter_mut().filter(|element| made.contains(&element.id)) {
        small_locks(&mut element.params);
    }
    // The elements with settings that are set as digitizing's own sew as it made them too (`REQ-AUTO-143`).
    let mut base = beside.base;
    let elements = expand::marked(Cow::Owned(elements), &mut base, &mut made);
    let limits = expand::limits(limits, &made, &design.settings);
    let leaning = style::leaning(&tally, &elements, &made);
    diagnostics.extend(tally.said());
    // Only an order that the strict rules wouldn't allow can be thicker than the strict one (`REQ-AUTO-189`).
    let once = lowest.filter(|_| once && !beside.strict).map(|rules| rules.auto_thread_once_tolerance_fills);
    Sewing { elements, diagnostics, base, made, limits, leaning, once, framed: Framed::default(), crowding }
}

/// `design` as automatic digitizing sews its colours: each thin line that merges into a neighbour
/// (`REQ-AUTO-090`) drawn over in the thread of the area it merges into, as a fill of its own after every
/// other shape, named after that area with `~line` and a number. A measure of where thread shows on a colour
/// it shouldn't compares a plan with this design, since a line merged into its neighbour sews in the
/// neighbour's thread by the rules. A design without automatic elements, or whose lines don't merge, comes
/// back as it is. Each step has `budget`'s work, as it has when the design is digitized. The error is
/// `Design::new`'s, which the lines' names, unique among the design's ids, never give.
pub fn as_merged(design: &Design, budget: &Budget) -> Result<Design, Diagnostic> {
    let mut diagnostics = Vec::new();
    let cut = clips::cut(design, budget, &mut diagnostics);
    let cut = cut.as_ref().unwrap_or(design);
    let elements = cut.elements();
    let rules: Vec<Option<AutoParams>> =
        elements.iter().map(|element| if element.automatic { read(element, &mut diagnostics) } else { None }).collect();
    let smoothed = smooth::outlines(cut, &rules, budget, &mut diagnostics);
    let cut = smoothed.as_ref().unwrap_or(cut);
    let elements = cut.elements();
    let background = neighbours::background(cut, rules.first().and_then(Option::as_ref), budget);
    let layers = neighbours::flattened(cut, &rules, matches!(background, Some(Background::Found)), budget);
    let marks = Marks::of(&design.marks, budget);
    let (_, merges, _) = neighbours::lines_merged(layers, (&rules, &[]), cut.settings.min_satin_stroke_width, &marks, budget);
    let mut drawn = design.elements().to_vec();
    let mut taken = Labels::default();
    for element in &drawn {
        let _ = taken.claim(element.id.as_str().to_string(), &mut budget.meter());
    }
    for (n, merge) in merges.iter().enumerate() {
        let Some(area) = elements.get(merge.into) else { continue };
        let name = format!("{}~line{}", area.id.as_str(), n + 1);
        let Ok(Ok(id)) = taken.claim(name, &mut budget.meter()).map(ElementId::new) else { continue };
        let shape = Shape::Fill { path: outline(std::slice::from_ref(&merge.line)), rule: FillRule::NonZero, gradient: None };
        drawn.push(Element { id, shape, ..area.clone() });
    }
    Design::new(drawn, design.settings)
}

/// Adds the outline of the fill `id` among `elements` after it, when it still sews: a running stitch along
/// `lines` in the fill's thread, named after the fill with `#2`, or the next name free among `taken`, found
/// with `budget`'s work. It has the fill's settings but those of a fill, keeps to the edge within
/// [`OUTLINE_TOLERANCE`] unless the fill sets a tolerance, and takes over a trim or a stop after the fill,
/// which follows the last element of a shape. Its last line ends nearest where the element after the fill
/// starts, in a design with `settings` ([`neighbours::ending_near`]), each with `budget`'s work to itself; an
/// outline that needs more is not sewn, which the diagnostic returned says.
fn outline_after(
    elements: &mut Vec<Element>,
    id: &ElementId,
    lines: Vec<Line>,
    taken: &mut Labels,
    settings: &DesignSettings,
    budget: &Budget,
) -> Option<Diagnostic> {
    let at = elements.iter().position(|element| element.id == *id)?;
    let lines = match elements.get(at + 1).and_then(|next| approach(next, settings, budget)) {
        Some(target) => match neighbours::ending_near(lines, &target, budget, id) {
            Ok(lines) => lines,
            Err(said) => return Some(said),
        },
        None => lines,
    };
    let fill = elements.get_mut(at)?;
    let path = Path { subpaths: lines.iter().filter_map(subpath).collect() };
    // A name that fits by construction ([`numbered`]); an outline without one is left out.
    let named = numbered(id, 2).and_then(|name| taken.claim(name.as_str().to_string(), &mut budget.meter()).ok());
    let name = named.and_then(|name| ElementId::new(name).ok())?;
    let (rest, after) = split_after(&fill.params);
    fill.params = rest.clone();
    let mut params: ParamSet = rest.iter().filter(|(key, _)| ![TURN_STITCHES, ANGLE].contains(key)).collect();
    if params.get(TOLERANCE).is_none() {
        params.set(TOLERANCE, OUTLINE_TOLERANCE.get().to_string());
    }
    let shape = Shape::Stroke { path, width: OUTLINE_WIDTH, join: Join::Round, cap: Cap::Round };
    let mut outline = [part(fill, name, shape, params)];
    keep_after(&mut outline, &after);
    elements.splice(at + 1..at + 1, outline);
    None
}

/// `element` as automatic digitizing made it, a fill with its turns kept as stitches (`turn_stitches`,
/// `REQ-FILL-TAT-014`): its rows lie closer together than a machine's shortest stitch, and a row that
/// starts inside the outline leaves a notch of bare fabric in the fill's edge (`REQ-AUTO-027`).
fn turning(mut element: Element) -> Element {
    if matches!(element.shape, Shape::Fill { .. }) {
        element.params.set(TURN_STITCHES, "true");
    }
    element
}

/// `made`, the parts of the automatic `element`, named for the plan with `meter`'s work: each keeps its id,
/// the element's own for the first, unless another element of the design has it, when [`Labels::claim`]
/// steps it aside. Naming the parts is part of the work of digitizing the element, so an element whose
/// parts need more work to name than is left is left out whole, as one that needs more to digitize is.
fn named(made: Digitized, element: &Element, taken: &mut Labels, meter: &mut Meter) -> Result<Digitized, Exhausted> {
    let mut parts = Vec::with_capacity(made.elements.len());
    for part in made.elements {
        if part.id == element.id {
            parts.push(part);
            continue;
        }
        let label = taken.claim(part.id.as_str().to_string(), meter)?;
        // A label a clash steps aside to fits in an id: `numbered` leaves room for a suffix of 11 digits,
        // and a clash steps only past labels already taken, far fewer than 10^11.
        let id = ElementId::new(label).ok().ok_or(Exhausted::Work)?;
        parts.push(Element { id, ..part });
    }
    Ok(Digitized { elements: parts, ..made })
}

/// The ordinary elements that sew the automatic `element` of a design with `settings`, by the element's own
/// settings of the rules, with `meter`'s work, and what is said of them: an area's fill, a running stitch for
/// each of its narrow parts and the columns of each of its parts no wider than a satin column, a stroke that
/// runs as it is, tripled from the narrowest triple run, a satin column for each of a stroke's subpaths, or
/// the fill of a part a column cannot follow, when it is a satin column, and the area it paints when it is
/// filled. A stroke that paints nothing is itself as it is. What is said of its settings comes first, and
/// one that doesn't read leaves it sewing nothing (`SC-E0101`).
pub fn digitize(element: &Element, settings: &DesignSettings, meter: &mut Meter) -> Result<Digitized, Exhausted> {
    let mut said = Vec::new();
    let Some(rules) = read(element, &mut said) else { return Ok(Digitized { diagnostics: said, ..Digitized::default() }) };
    // Alone, an element has no shape drawn after it, each of its holes wide enough to read is open, and no
    // mark keeps its specks.
    let (mut made, _) = made_by(element, settings, &rules, (&|_, _| Ok(true), &Marks::default(), None), meter)?;
    made.diagnostics.splice(0..0, said);
    Ok(made)
}

/// The ordinary elements that sew the automatic `element` of a design with `settings` by `rules`, its
/// settings of the rules, a hole of it kept open as `open` says, its specks inside `marks` measured
/// (`REQ-AUTO-104`) and its filled parts steered by the guides read with them where `shown`, what shows of
/// it when it is digitized whole under its details, shows (`REQ-AUTO-109`), as [`digitize`] makes them: each fill at the angle the rules give the design's
/// fills, and `SC-I0912` last, naming the rule each part of it sewed by, when it sews by the rules; and the
/// rule each part sewed by.
fn made_by(
    element: &Element,
    settings: &DesignSettings,
    rules: &AutoParams,
    (open, marks, shown): (&Open<'_>, &Marks, Option<&[Polygon]>),
    meter: &mut Meter,
) -> Result<(Digitized, Vec<Fired>), Exhausted> {
    let bounds = Bounds { lettering: letters::of(element, rules), ..Bounds::of(rules, settings.min_satin_stroke_width) };
    let (mut made, fired) = match &element.shape {
        Shape::Stroke { path, width, join, cap } => {
            let (fired, mut stitches) = of_stroke(*width, &bounds);
            // EXPERIMENT (x/narrow, `SC_X_THIN=column`): an automatic stroke about 1 mm wide, that would run or
            // sew a picture's column, sews a narrow column of its own instead (`satin_settings::x_thin`).
            let thin = x_corners::thin().is_some()
                && bounds.lettering.is_none()
                && matches!(fired.rule, RuleId::Line | RuleId::Column)
                && micrometres(width.get()) >= micrometres(x_corners::THIN_FROM)
                && micrometres(width.get()) <= micrometres(x_corners::THIN_TO);
            if thin {
                stitches = Stitches::Satin;
            }
            let style = Style { width: *width, join: *join, cap: *cap, split: fired.rule == RuleId::Wide, thin };
            (stroke(element, path, style, stitches, rules, meter)?, vec![fired])
        }
        Shape::Fill { .. } => areas(element, &bounds, (narrow::By { rules, open, marks, glyph: glyph(element) }, shown), meter)?,
    };
    if made.stitches.is_some() {
        made.diagnostics.extend(rules::said(&element.id, &fired));
    }
    // A fill's own default is the rules' default too, and is left unset.
    if rules.auto_fill_angle != 0.0 {
        for fill in made.elements.iter_mut().filter(|made| matches!(made.shape, Shape::Fill { .. })) {
            fill.params.set(ANGLE, rules.auto_fill_angle.to_string().as_str());
        }
    }
    Ok((made, fired))
}

/// The ordinary elements that sew `element`, an automatic stroke along `path` drawn with `style`, as
/// `stitches`, by `rules`, with `meter`'s work: itself when it runs, tripled from the narrowest triple run, a
/// satin column for each of its subpaths, or the fill of the area it paints.
fn stroke(element: &Element, path: &Path, style: Style, stitches: Stitches, rules: &AutoParams, meter: &mut Meter) -> Result<Digitized, Exhausted> {
    let as_it_is = |stitches| itself(element, stitches);
    let made = match stitches {
        Stitches::Fill | Stitches::Running => {
            let mut made = as_it_is(Some(Stitches::Running));
            if tripled(style.width.get(), rules) {
                for element in &mut made.elements {
                    element.params.set(BEAN_STITCH_REPEATS, "1");
                }
            }
            return Ok(made);
        }
        Stitches::Satin => columns(element, path, style, rules, meter)?,
        Stitches::FilledStroke => filled(element, path, style, meter)?,
    };
    // A stroke that paints nothing sews as it would without the switch, and says what it would say then.
    if made.elements.is_empty() && made.diagnostics.iter().all(|d| d.code == Code::StrokeTooSmall) {
        return Ok(as_it_is(None));
    }
    Ok(made)
}

/// The elements that sew `element`, an automatic area held to `bounds`, by `by`, its shape's settings of the rules, whether a hole may be kept open and the marks, with `meter`'s work: its
/// parts sorted by the rules (`narrow`) and [`sewn`], and the rule each part sewed by. An area whose region
/// the region code can't join, a bug, is itself as it is, and its fill says so.
fn areas(
    element: &Element,
    bounds: &Bounds,
    (by, shown): (narrow::By<'_>, Option<&[Polygon]>),
    meter: &mut Meter,
) -> Result<(Digitized, Vec<Fired>), Exhausted> {
    let as_it_is = itself(element, Some(Stitches::Fill));
    let Shape::Fill { path, rule, .. } = &element.shape else { return Ok((as_it_is, Vec::new())) };
    let Ok(parts) = parts_of(path, *rule, meter)? else { return Ok((as_it_is, Vec::new())) };
    let mut sorted = narrow::sorted(&element.id, parts, bounds, by, meter)?;
    let fired = std::mem::take(&mut sorted.fired);
    let refused = std::mem::take(&mut sorted.refused);
    let guided = guided(&mut sorted, by.rules, (&by.marks.guides, shown), meter)?;
    // A glyph's columns keep its letters open (`REQ-FONT-061`).
    let rooms = match bounds.lettering {
        Some(lettering) => Some((lettering, letters::rooms(&sorted, lettering.narrowest.get(), meter)?)),
        None => None,
    };
    let near = rooms.as_ref().and_then(|(lettering, rooms)| letters::crowded(&element.id, &rooms.near, lettering.narrowest.get()));
    let mut made = sewn(element, sorted, by.rules, (guided, &by.marks.guides), rooms.as_ref(), meter)?;
    made.diagnostics.extend(near);
    Ok((Digitized { refused, ..made }, fired))
}

/// The filled parts of `sorted`, an automatic area's parts by `rules`, that follow the guides of `guides`,
/// taken out of its fill, with `meter`'s work: each part that is no speck and that a guide's line crosses
/// where the area shows, all of it or `shown` when it is digitized whole under its details, goes to the last
/// such guide, by that guide's place, the guides in their order (`REQ-AUTO-109`,
/// `REQ-AUTO-110`). Each part sewn along its middle that a guide crosses is counted for the last such guide,
/// and keeps its stitches. Without guides nothing is tested.
fn guided(
    sorted: &mut narrow::Parts,
    rules: &AutoParams,
    (guides, shown): (&Guides, Option<&[Polygon]>),
    meter: &mut Meter,
) -> Result<Vec<(usize, Vec<Polygon>)>, Exhausted> {
    if guides.is_empty() {
        return Ok(Vec::new());
    }
    let mut steered: Vec<(usize, Vec<Polygon>)> = Vec::new();
    let mut filled = Vec::with_capacity(sorted.filled.len());
    for part in std::mem::take(&mut sorted.filled) {
        let by = if speck(part.area(), rules.auto_min_area_mm2) { None } else { guides.crossing(&part, shown, meter)? };
        match by {
            None => filled.push(part),
            Some(at) => match steered.iter_mut().find(|(guide, _)| *guide == at) {
                Some((_, parts)) => parts.push(part),
                None => steered.push((at, vec![part])),
            },
        }
    }
    sorted.filled = filled;
    steered.sort_by_key(|(at, _)| *at);
    for along in &sorted.along {
        let part = match along {
            narrow::Along::Narrow(narrow) => &narrow.part,
            narrow::Along::Columns(found) => &found.part,
        };
        if let Some(at) = guides.crossing(part, shown, meter)? {
            guides.kept(at);
        }
    }
    for (at, parts) in &steered {
        guides.steered(*at, parts.len());
    }
    Ok(steered)
}

/// The elements that sew `element`, an automatic area whose parts are `sorted` by their width, by `rules`:
/// itself as it is when no part of it is sewn along its middle, or else the fill of its other parts, if any,
/// then for each narrow part a running stitch along its centre lines, and for each part no wider than a satin
/// column its columns, a running stitch along each too narrow for satin, each running stitch tripled from the
/// narrowest triple run, then for each guide that parts of it follow (`guided`, by their guide's place among
/// `guides`) a guided fill of those parts along it. The first keeps the area's name and those after it are
/// numbered, and a trim or a stop after the area follows the last. What was said of its parts is said either
/// way.
fn sewn(
    element: &Element,
    sorted: narrow::Parts,
    rules: &AutoParams,
    (guided, guides): (Vec<(usize, Vec<Polygon>)>, &Guides),
    glyph: Option<&(letters::Lettering, letters::Rooms)>,
    meter: &mut Meter,
) -> Result<Digitized, Exhausted> {
    if sorted.along.is_empty() && guided.is_empty() {
        return Ok(Digitized { diagnostics: sorted.said, ..itself(element, Some(Stitches::Fill)) });
    }
    let (rest, after) = split_after(&element.params);
    let mut made = Digitized { diagnostics: sorted.said, ..Digitized::default() };
    if !sorted.filled.is_empty() {
        let shape = Shape::Fill { path: outline(&sorted.filled), rule: FillRule::NonZero, gradient: None };
        made.add(part(element, element.id.clone(), shape, rest.clone()), None);
    }
    let mut satin = false;
    let mut rooms = glyph.map(|(_, rooms)| rooms.beside.iter());
    for along in sorted.along {
        let (pieces, painted) = match along {
            // EXPERIMENT (x/thin-parts, `SC_X_THIN_PARTS`): a narrow part of a picture sews about as wide as drawn.
            narrow::Along::Narrow(narrow) if glyph.is_none() && x_thin::way().is_some() => {
                let way = x_thin::way().unwrap_or(x_thin::Way::Triple);
                let (pieces, said) = x_thin::sewn(&element.id, &rest, &narrow, rules, way, meter)?;
                if pieces.iter().any(|(_, params)| params.get(crate::generators::satin::SATIN_COLUMN).is_some()) {
                    satin = true;
                }
                made.diagnostics.extend(said);
                (pieces, narrow.part)
            }
            narrow::Along::Narrow(narrow) => {
                let mut path = Path { subpaths: narrow.lines.iter().filter_map(subpath).collect() };
                // EXPERIMENT (x/small-letters, `SC_X_DOTS`): a glyph's part whose centre lines are too short for
                // 2 of the shortest stitches (a dot) runs round its outline instead, which the shortest stitch
                // can sew, where its centre lines would sew nothing (`SC-W0401`) and the glyph lose the part.
                #[allow(clippy::disallowed_methods)]
                if glyph.is_some() && std::env::var("SC_X_DOTS").is_ok() {
                    let length: f64 = narrow.lines.iter().map(|line| line.points.windows(2).map(|w| w.first().zip(w.last()).map_or(0.0, |(a, b)| a.distance(*b))).sum::<f64>()).sum();
                    if length < 2.0 * REFERENCE.min_stitch.get() {
                        path = outline(std::slice::from_ref(&narrow.part));
                    }
                }
                (vec![x_small(running(&rest, path, narrow.width, rules), glyph, rules)], narrow.part)
            }
            narrow::Along::Columns(found) => {
                let split = found.wide;
                // EXPERIMENT (x/thin-parts, `SC_X_THIN_PARTS`): a run among a picture's columns, too narrow for satin,
                // sews about as wide as its part is drawn there.
                let mut thin = Vec::new();
                let kept = match x_thin::way().filter(|_| glyph.is_none()) {
                    Some(way) => {
                        let mut kept = Vec::with_capacity(found.sewn.len());
                        for sewn in found.sewn {
                            match sewn {
                                columns::Sewn::Running { line, width } => {
                                    let one = narrow::Narrow { part: found.part.clone(), lines: vec![line], width };
                                    let (pieces, said) = x_thin::sewn(&element.id, &rest, &one, rules, way, meter)?;
                                    thin.extend(pieces);
                                    made.diagnostics.extend(said);
                                }
                                other => kept.push(other),
                            }
                        }
                        kept
                    }
                    None => found.sewn,
                };
                if thin.iter().any(|(_, params)| params.get(crate::generators::satin::SATIN_COLUMN).is_some()) {
                    satin = true;
                }
                let pieces = kept.into_iter().map(|sewn| match sewn {
                    columns::Sewn::Satin { path, width, push, even, holes, thread, closed } => {
                        satin = true;
                        made.crowding = made.crowding.and(thread);
                        // A glyph's column goes by its own rules (`REQ-FONT-058` to `REQ-FONT-061`).
                        let room = rooms.as_mut().and_then(Iterator::next).copied().unwrap_or([None; 2]);
                        let own = glyph.map(|(lettering, _)| letters::column(&rest, width, rules, lettering, (holes, room)));
                        let mut params = satin_settings::column(&rest, width, rules, (even, holes), own.as_ref(), closed);
                        if split {
                            wide::split(&mut params);
                        }
                        if push != [0.0, 0.0] {
                            params.set(PUSH_COMPENSATION, format!("{} {}", push[0], push[1]).as_str());
                        }
                        (Shape::Stroke { path, width, join: Join::Round, cap: Cap::Round }, params)
                    }
                    columns::Sewn::Running { line, width } => {
                        x_small(running(&rest, Path { subpaths: subpath(&line).into_iter().collect() }, width, rules), glyph, rules)
                    }
                });
                (pieces.chain(thin).collect(), found.part)
            }
        };
        for (shape, params) in pieces {
            let id = if made.elements.is_empty() { Some(element.id.clone()) } else { numbered(&element.id, made.elements.len() + 1) };
            // A numbered id fits by construction ([`numbered`]); one that did not would only leave the part out.
            let Some(id) = id else { continue };
            made.add(part(element, id, shape, params), Some(painted.clone()));
        }
    }
    for (at, parts) in &guided {
        let id = if made.elements.is_empty() { Some(element.id.clone()) } else { numbered(&element.id, made.elements.len() + 1) };
        // A numbered id fits by construction, and a guide that read has a path: either missing would only
        // leave the parts out.
        let (Some(id), Some(path)) = (id, guides.path(*at)) else { continue };
        let mut params = rest.clone();
        params.set(Family::Fill.method_param(), StitchType::GuidedFill.id());
        let shape = Shape::Fill { path: outline(parts), rule: FillRule::NonZero, gradient: None };
        let mut fill = part(element, id, shape, params);
        fill.hints.guide = Some(Guide { path: path.clone(), width: Mm::ZERO, join: Join::Round, params: ParamSet::new() });
        made.add(fill, None);
    }
    made.stitches = Some(match (sorted.filled.is_empty() && guided.is_empty(), satin) {
        (false, _) => Stitches::Fill,
        (true, true) => Stitches::Satin,
        (true, false) => Stitches::Running,
    });
    keep_after(&mut made.elements, &after);
    Ok(made)
}

/// A running stitch along `path` with the settings `params`, as wide as `width`: tripled from the narrowest
/// triple run of `rules`.
fn running(params: &ParamSet, path: Path, width: Mm, rules: &AutoParams) -> (Shape, ParamSet) {
    let mut params = params.clone();
    if tripled(width.get(), rules) {
        params.set(BEAN_STITCH_REPEATS, "1");
    }
    (Shape::Stroke { path, width, join: Join::Round, cap: Cap::Round }, params)
}

/// EXPERIMENT (branch x/small-letters, never merged): a glyph's run with the run-time switches read: the
/// tolerance `SC_X_RUN_TOL`, stitch length `SC_X_RUN_LEN` and shortest jump `SC_X_RUN_JUMP` of any glyph's run,
/// and in a text that runs (`letters::Strokes::Run`) its weight: `SC_X_RUN_WEIGHT` forces it, whatever its
/// width, `single` (one pass), `bean` (each stitch 3 times) or `double` (the run there and back); else, with
/// `SC_X_TEXT_WEIGHT`, every run of the text takes the weight its median stroke takes by the narrowest triple
/// run (`auto_min_triple_run_width_mm`), where `running` decides it by each run's own width.
#[allow(clippy::disallowed_methods)]
fn x_small((shape, mut params): (Shape, ParamSet), glyph: Option<&(letters::Lettering, letters::Rooms)>, rules: &AutoParams) -> (Shape, ParamSet) {
    let Some((lettering, _)) = glyph else { return (shape, params) };
    if let Ok(tolerance) = std::env::var("SC_X_RUN_TOL") {
        params.set(TOLERANCE, tolerance.as_str());
    }
    if let Ok(jump) = std::env::var("SC_X_RUN_JUMP") {
        params.set(crate::common::MIN_JUMP_STITCH_LENGTH, jump.as_str());
    }
    if let Ok(length) = std::env::var("SC_X_RUN_LEN") {
        params.set("running_stitch_length_mm", length.as_str());
    }
    if let Some(letters::Strokes::Run { median }) = lettering.strokes {
        // One pass, each stitch 3 times (bean), or the whole run there and back (double).
        let (bean, repeats) = match std::env::var("SC_X_RUN_WEIGHT").as_deref() {
            Ok("single") => ("0", "1"),
            Ok("bean") => ("1", "1"),
            Ok("double") => ("0", "2"),
            _ if std::env::var("SC_X_TEXT_WEIGHT").is_ok() => (if tripled(median, rules) { "1" } else { "0" }, "1"),
            _ => return (shape, params),
        };
        params.set(BEAN_STITCH_REPEATS, bean);
        params.set("repeats", repeats);
    }
    (shape, params)
}

/// The automatic `element` sewn as itself, an ordinary element, counted as `stitches`.
fn itself(element: &Element, stitches: Option<Stitches>) -> Digitized {
    Digitized { elements: vec![Element { automatic: false, ..element.clone() }], parts: vec![None], stitches, ..Digitized::default() }
}

/// The centre line `line` as a subpath.
fn subpath(line: &Line) -> Option<Subpath> {
    let (&start, rest) = line.points.split_first()?;
    Some(Subpath { start, segments: rest.iter().map(|&p| Segment::Line(p)).collect(), closed: line.closed })
}

/// How a stroke is drawn across its path.
#[derive(Clone, Copy)]
struct Style {
    width: Mm,
    join: Join,
    cap: Cap,
    /// Whether a satin column's stitches are split: a wide line's (`REQ-AUTO-156`).
    split: bool,
    /// EXPERIMENT (x/narrow): whether it sews as `SC_X_THIN=column` asks.
    thin: bool,
}

/// The satin columns of `element`, a stroke along `path` drawn with `style`, by `rules`: one for each
/// subpath, whose open ends reach as far as their caps do, each with the settings of `element`,
/// `satin_column` on, the underlay of the stroke's width and the pull compensation of its overlap. A subpath
/// a column cannot follow is the fill of the area it paints, with `SC-I0902`, and one that draws nothing is
/// left out, with `SC-W0401`.
fn columns(element: &Element, path: &Path, style: Style, rules: &AutoParams, meter: &mut Meter) -> Result<Digitized, Exhausted> {
    let (rest, after) = split_after(&element.params);
    let mut column = if style.thin { satin_settings::x_thin(&rest, style.width, rules) } else { satin_params(&rest, style.width, rules) };
    // Open columns, legs too, sew the even zigzag only when the rules ask for it; a ring is set below.
    satin_settings::even_zigzag(&mut column, &rest, style.width, rules, false);
    if style.split {
        wide::split(&mut column);
    }
    let mut made = Digitized::default();
    let (mut satin, mut fill) = (false, false);
    for (n, subpath) in path.subpaths.iter().enumerate() {
        // A unit for the subpath; its segments cost what the code that walks them charges.
        meter.charge(1)?;
        let id = if n == 0 { Some(element.id.clone()) } else { numbered(&element.id, n + 1) };
        // A numbered id fits by construction ([`numbered`]); one that did not would only leave the part out.
        let Some(id) = id else { continue };
        // A subpath that does not move is a dot, which no column sews.
        let directions = stroke::end_directions(subpath, meter)?;
        // EXPERIMENT (x/corners, `SC_X_CORNERS`): a closed outline with sharp corners sews a column per side.
        // EXPERIMENT (x/point): a thin stroke (`SC_X_THIN`) takes a column per side too, from the width
        // `x_corners::THIN_SIDES_FROM`.
        if let Some((corners, directions)) = x_corners::corners().filter(|_| x_corners::takes_sides(style)).zip(directions) {
            let line = centre_line(subpath, directions, style);
            let sides = x_corners::sides(element, &id, &line, style, corners, (&column, &rest), meter)?;
            if !sides.is_empty() {
                for side in sides {
                    made.add_on(n, side);
                }
                satin = true;
                continue;
            }
        }
        if let Some(directions) = directions {
            let line = Path { subpaths: vec![centre_line(subpath, directions, style)] };
            // The column's rails as the satin column makes them; what it would say of them it says itself.
            if let Some(found) = satin::rails(&line, style.width, style.join, &mut Vec::new(), meter)? {
                if let Some(sub) = line.subpaths.first() {
                    let centre: Vec<Point> = std::iter::once(sub.start).chain(sub.segments.iter().map(|s| s.end())).collect();
                    let rungs: Vec<[Point; 2]> = match &found.pairing {
                        crate::normalize::satin::Pairing::Rungs(rungs) => rungs.iter().map(|r| r.points).collect(),
                        crate::normalize::satin::Pairing::Nodes => Vec::new(),
                    };
                    x_corners::dump(id.as_str(), &centre, &found.rails, &rungs);
                }
                // A line that turns sharply sews a column per leg, mitred (`REQ-AUTO-178`).
                // EXPERIMENT (x/narrow): a thin column has no underlay, which legs that walk once would lay.
                let legs = if style.thin { Vec::new() } else { ends::mitred(element, &id, &line, &found.rails, style, (&column, &rest), meter)? };
                if legs.is_empty() {
                    let mut params = column.clone();
                    satin_settings::even_zigzag(&mut params, &rest, style.width, rules, subpath.closed);
                    // EXPERIMENT (x/narrow): a thin column is drawn by its rails, as a glyph's column is, so that a
                    // column no wider than the design's narrowest satin stroke is not sewn as a run (`SC-W0212`).
                    let mut line = line;
                    if style.thin {
                        let rungs: Vec<[Point; 2]> = match &found.pairing {
                            crate::normalize::satin::Pairing::Rungs(rungs) => rungs.iter().map(|r| r.points).collect(),
                            crate::normalize::satin::Pairing::Nodes => Vec::new(),
                        };
                        if let Ok(drawn) = crate::generators::satin::drawn::from_rails(found.rails.clone(), rungs, [0.0, 0.0], meter)? {
                            line = drawn.path();
                        }
                    }
                    let shape = Shape::Stroke { path: line, width: style.width, join: style.join, cap: style.cap };
                    made.add_on(n, part(element, id, shape, params));
                }
                for leg in legs {
                    made.add_on(n, leg);
                }
                satin = true;
                continue;
            }
        }
        let alone = Path { subpaths: vec![subpath.clone()] };
        match painted(&alone, style, meter)? {
            Painted::Area { rings, parts } => {
                made.diagnostics.push(cannot_follow(&id, directions.is_none()));
                made.add_on(
                    n,
                    part(element, id, Shape::Fill { path: fill_path(parts, &rings), rule: FillRule::NonZero, gradient: None }, rest.clone()),
                );
                fill = true;
            }
            Painted::Nothing => made.diagnostics.push(too_small(TooSmall::Point, 0.0).with_element(element.id.clone())),
            Painted::TooFar => made.diagnostics.push(too_far(element, style.width)),
        }
    }
    keep_after(&mut made.elements, &after);
    made.stitches = if satin { Some(Stitches::Satin) } else { fill.then_some(Stitches::FilledStroke) };
    Ok(made)
}

/// The centre line of the satin column along `subpath`, drawn with `style`, which starts and ends in the
/// `directions` given: the subpath, its open ends reaching as far as a round or a square cap does,
/// straight on.
fn centre_line(subpath: &Subpath, (start, end): stroke::Ends, style: Style) -> Subpath {
    // A butt cap ends at the path's end, and a closed subpath has no end.
    if subpath.closed || style.cap == Cap::Butt {
        return subpath.clone();
    }
    let reach = style.width.get() / 2.0;
    let finish = subpath.segments.last().map_or(subpath.start, |s| s.end());
    let (Some(before), Some(after)) = (along(subpath.start, start, -reach), along(finish, end, reach)) else { return subpath.clone() };
    let mut segments = Vec::with_capacity(subpath.segments.len() + 2);
    segments.push(Segment::Line(subpath.start));
    segments.extend(subpath.segments.iter().copied());
    segments.push(Segment::Line(after));
    Subpath { start: before, segments, closed: false }
}

/// The point `by` millimetres from `at` in `direction` (of any length), backwards for a negative `by`.
fn along(at: Point, (dx, dy): (f64, f64), by: f64) -> Option<Point> {
    let length = stitchcraft_core::math::hypot(dx, dy);
    (length > 0.0).then(|| Point::new(at.x() + dx / length * by, at.y() + dy / length * by).ok()).flatten()
}

/// `element`, a stroke along `path` drawn with `style`, as the fill of the area it paints; left out with
/// `SC-W0903` when that area reaches too far.
fn filled(element: &Element, path: &Path, style: Style, meter: &mut Meter) -> Result<Digitized, Exhausted> {
    let mut made = Digitized::default();
    match painted(path, style, meter)? {
        Painted::Area { rings, parts } => {
            let shape = Shape::Fill { path: fill_path(parts, &rings), rule: FillRule::NonZero, gradient: None };
            made.add(part(element, element.id.clone(), shape, element.params.clone()), None);
            made.stitches = Some(Stitches::FilledStroke);
        }
        Painted::Nothing => made.diagnostics.push(too_small(TooSmall::Point, 0.0).with_element(element.id.clone())),
        Painted::TooFar => made.diagnostics.push(too_far(element, style.width)),
    }
    Ok(made)
}

/// What a stroke paints.
enum Painted {
    /// An area: the rings round the pieces of the stroke, and every part of the area they bound by the
    /// nonzero rule, unless the region code could not join them (a bug).
    Area { rings: Vec<Vec<Point>>, parts: Result<Vec<Polygon>, Unjoined> },
    /// Nothing: every subpath is a dot with a butt cap, or only a move.
    Nothing,
    /// An area that would reach more than 10 m from the origin, where no design lies.
    TooFar,
}

/// What the stroke along `path` drawn with `style` paints ([`area::stroke_area`]): every part of its area,
/// parts too small to sew included, so that they are specks as a shape's are. A wide line is filled with it,
/// and the sewing order finds a line's neighbours by it (`auto::neighbours`).
fn painted(path: &Path, style: Style, meter: &mut Meter) -> Result<Painted, Exhausted> {
    let rings = area::stroke_area(path, style.width.get(), style.join, style.cap, meter)?;
    if rings.is_empty() {
        return Ok(Painted::Nothing);
    }
    if !rings.iter().flatten().all(|&p| within_working_limit(p)) {
        return Ok(Painted::TooFar);
    }
    let parts = region::area(&rings, |winding| region::fills(FillRule::NonZero, winding), meter)?.parts;
    Ok(Painted::Area { rings, parts })
}

/// The path a fill is given for the area that `rings` bound: the outline of each of its `parts`. An area
/// that cannot be joined is a bug in the region code; the fill is then given the rings, meets it there and
/// says so itself.
fn fill_path(parts: Result<Vec<Polygon>, Unjoined>, rings: &[Vec<Point>]) -> Path {
    match parts {
        Ok(parts) => outline(&parts),
        Err(_) => Path { subpaths: rings.iter().map(Vec::as_slice).filter_map(ring_subpath).collect() },
    }
}

/// The rings of `parts` as a path: each part's outline, then its holes, wound as [`Polygon`] winds them,
/// so that the nonzero rule leaves the holes empty.
fn outline(parts: &[Polygon]) -> Path {
    Path { subpaths: parts.iter().flat_map(Polygon::rings).filter_map(ring_subpath).collect() }
}

/// The closed ring `ring`, its first point repeated at its end, as a closed subpath.
fn ring_subpath(ring: &[Point]) -> Option<Subpath> {
    let (&start, rest) = ring.split_first()?;
    let rest = rest.strip_suffix(&[start]).unwrap_or(rest);
    Some(Subpath { start, segments: rest.iter().map(|&q| Segment::Line(q)).collect(), closed: true })
}

/// An ordinary element that sews `shape` as a part of `element`, named `id`, with `params`. It starts and
/// ends where automatic digitizing's order puts it: an automatic element's hints are the reader's to name.
/// It is cut to the element's clips, as the element would be (`REQ-GEN-005`).
fn part(element: &Element, id: ElementId, shape: Shape, params: ParamSet) -> Element {
    let clips = element.clips.clone();
    Element {
        id,
        name: element.name.clone(),
        shape,
        thread: element.thread.clone(),
        params,
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips,
    }
}

/// `params` without the settings that act after an element, and those settings.
fn split_after(params: &ParamSet) -> (ParamSet, Vec<(String, String)>) {
    let rest = params.iter().filter(|(key, _)| !AFTER.contains(key)).collect();
    let after = params.iter().filter(|(key, _)| AFTER.contains(key)).map(|(key, value)| (key.to_string(), value.to_string())).collect();
    (rest, after)
}

/// Gives the last of `elements` the settings `after` it.
fn keep_after(elements: &mut [Element], after: &[(String, String)]) {
    if let Some(last) = elements.last_mut() {
        for (key, value) in after {
            last.params.set(key.as_str(), value.as_str());
        }
    }
}

/// `SC-I0902` for the part `id` of a line, filled because a satin column cannot follow it: a `dot` its cap
/// draws, or a line that turns too tightly or is too short.
fn cannot_follow(id: &ElementId, dot: bool) -> Diagnostic {
    let message = if dot {
        "This part of the line is a dot, which its cap draws and a satin column cannot sew, so the dot is filled."
    } else {
        "A satin column cannot follow this part of the line, which turns more tightly than the line is wide or is shorter than a CSS \
         pixel, so the area it paints is filled."
    };
    Diagnostic::new(Code::AutoSatinFilled, message)
        .with_element(id.clone())
        .with_fix(Fix::Hint("To sew it as a satin column, draw the line with gentler turns or narrower.".to_string()))
}

/// `SC-W0903` for `element`, a line `width` wide whose area reaches too far to fill.
fn too_far(element: &Element, width: Mm) -> Diagnostic {
    let message = format!(
        "This line is {} mm wide, and the area it paints would reach more than 10 m from the origin, beyond what machine files can \
         record, so it is left out.",
        mm(width.get())
    );
    Diagnostic::new(Code::AutoAreaTooLarge, message)
        .with_element(element.id.clone())
        .with_fix(Fix::Hint("Check the line's stroke width.".to_string()))
}

/// `id` with `#n` after it, shortened as needed to leave room for the `~2` a clash adds: the id of an
/// element made from the one with `id`, as a route's pieces are too (`crate::route`).
pub(crate) fn numbered(id: &ElementId, n: usize) -> Option<ElementId> {
    suffixed(id, &format!("#{n}"))
}

/// `id` with `suffix`, its start kept as [`numbered`] keeps it.
fn suffixed(id: &ElementId, suffix: &str) -> Option<ElementId> {
    let room = ElementId::MAX_LEN.saturating_sub(suffix.len() + CLAIM_ROOM);
    let mut base = String::new();
    for c in id.as_str().chars() {
        if base.len() + c.len_utf8() > room {
            break;
        }
        base.push(c);
    }
    ElementId::new(base + suffix).ok()
}

/// How many shapes were digitized, by the stitches they sew as, as `SC-I0901` names them.
#[derive(Default)]
struct Counts {
    running: usize,
    satin: usize,
    fills: usize,
}

impl Counts {
    fn add(&mut self, stitches: Option<Stitches>) {
        let count = match stitches {
            None => return,
            Some(Stitches::Running) => &mut self.running,
            Some(Stitches::Satin) => &mut self.satin,
            Some(Stitches::Fill | Stitches::FilledStroke) => &mut self.fills,
        };
        *count = count.saturating_add(1);
    }

    /// `SC-I0901`, saying how many shapes were digitized and how each sews; `None` when none were.
    fn said(&self) -> Option<Diagnostic> {
        let kinds: Vec<(usize, &str, &str)> = [
            (self.running, "a running stitch", "running stitches"),
            (self.satin, "a satin column", "satin columns"),
            (self.fills, "a tatami fill", "tatami fills"),
        ]
        .into_iter()
        .filter(|(count, ..)| *count > 0)
        .collect();
        let total: usize = kinds.iter().map(|(count, ..)| count).sum();
        let how = match kinds.as_slice() {
            [] => return None,
            [(1, one, _)] => format!("it sews as {one}"),
            [(2, _, many)] => format!("both sew as {many}"),
            [(_, _, many)] => format!("all sew as {many}"),
            [(count, one, many), rest @ ..] => {
                let (count, one, many) = (*count, *one, *many);
                let form = |count: usize, one: &str, many: &str| if count == 1 { one.to_string() } else { many.to_string() };
                let verb = if count == 1 { "sews" } else { "sew" };
                let mut parts = vec![format!("{count} {verb} as {}", form(count, one, many))];
                parts.extend(rest.iter().map(|&(count, one, many)| format!("{count} as {}", form(count, one, many))));
                // At least 2 parts: "a and b", or "a, b and c".
                let last = parts.pop().unwrap_or_default();
                format!("{} and {last}", parts.join(", "))
            }
        };
        let shapes = if total == 1 { "1 shape is".to_string() } else { format!("{total} shapes are") };
        Some(Diagnostic::new(Code::AutoDigitized, format!("{shapes} digitized automatically: {how}.")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_auto_084_a_hole_is_clear_of_the_shapes_whose_painted_boxes_it_does_not_meet() {
        let p = |x: f64, y: f64| Point::new(x, y).unwrap();
        // A line 1 mm wide from (0, 0) to (10, 2) paints the box from (-0.5, -0.5) to (10.5, 2.5).
        let line = Element {
            id: ElementId::new("line").unwrap(),
            name: None,
            shape: Shape::Stroke {
                path: Path { subpaths: vec![Subpath { start: p(0.0, 0.0), segments: vec![Segment::Line(p(10.0, 2.0))], closed: false }] },
                width: Mm::new(1.0).unwrap(),
                join: Join::Round,
                cap: Cap::Round,
            },
            thread: stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(0, 0, 0)),
            params: ParamSet::default(),
            automatic: false,
            lettered: None,
            hints: Hints::default(),
            clips: Vec::new(),
        };
        let clear = |(x0, y0): (f64, f64), (x1, y1): (f64, f64)| {
            clear(std::slice::from_ref(&line), Rect::around([p(x0, y0), p(x1, y1)]).unwrap(), &mut Budget::DEFAULT.meter()).unwrap()
        };
        // Touching each side of the painted box, and a micrometre clear of it.
        for (touching, apart) in [
            (((10.5, 0.0), (11.0, 1.0)), ((10.501, 0.0), (11.0, 1.0))),
            (((-1.0, 0.0), (-0.5, 1.0)), ((-1.0, 0.0), (-0.501, 1.0))),
            (((2.0, 2.5), (3.0, 3.0)), ((2.0, 2.501), (3.0, 3.0))),
            (((2.0, -1.0), (3.0, -0.5)), ((2.0, -1.0), (3.0, -0.501))),
        ] {
            assert!(!clear(touching.0, touching.1), "{touching:?}");
            assert!(clear(apart.0, apart.1), "{apart:?}");
        }
        assert!(!clear((0.0, 0.0), (1.0, 1.0)) && super::clear(&[], Rect::around([p(0.0, 0.0)]).unwrap(), &mut Budget::DEFAULT.meter()).unwrap());
        // A unit of work for each point.
        let tight = Budget { max_work: 1, ..Budget::DEFAULT };
        assert!(super::clear(std::slice::from_ref(&line), Rect::around([p(20.0, 20.0)]).unwrap(), &mut tight.meter()).is_err());
    }

    #[test]
    fn an_id_numbered_for_a_column_fits_with_room_for_a_clash() {
        // As long as an id can be, it is shortened just enough to leave the room, and never within a
        // character.
        for (long, kept) in [("a".repeat(256), 241), ("é".repeat(128), 240)] {
            let numbered = numbered(&ElementId::new(long.as_str()).unwrap(), 12).unwrap();
            assert_eq!(numbered.as_str(), format!("{}#12", &long[..kept]));
            assert!(numbered.as_str().len() + CLAIM_ROOM <= ElementId::MAX_LEN);
        }
        assert_eq!(numbered(&ElementId::new("a").unwrap(), 2).unwrap().as_str(), "a#2");
    }

    #[test]
    fn req_auto_051_an_outline_is_a_running_stitch_after_its_fill_in_the_fill_s_thread() {
        let p = |x: f64, y: f64| Point::new(x, y).unwrap();
        let ring = Line { points: vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)], closed: true };
        let side = Line { points: vec![p(20.0, 0.0), p(30.0, 0.0)], closed: false };
        let square = Polygon { outline: vec![p(0.0, 0.0), p(0.0, 10.0), p(10.0, 10.0), p(10.0, 0.0), p(0.0, 0.0)], holes: Vec::new() };
        let fill = |id: &str, settings: &[(&str, &str)]| Element {
            id: ElementId::new(id).unwrap(),
            name: None,
            shape: Shape::Fill { path: outline(std::slice::from_ref(&square)), rule: FillRule::NonZero, gradient: None },
            thread: stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(200, 30, 30)),
            params: settings.iter().copied().collect(),
            automatic: false,
            lettered: None,
            hints: Hints::default(),
            clips: Vec::new(),
        };
        let settings = [(TURN_STITCHES, "true"), (ANGLE, "30"), (OVERLAP, "0.5"), (TRIM_AFTER, "true")];
        let mut elements = vec![fill("a", &settings), fill("b", &[(TOLERANCE, "0.3")])];
        let mut taken = Labels::default();
        let (design, budget) = (DesignSettings::default(), Budget::DEFAULT);
        let (a, b) = (elements[0].id.clone(), elements[1].id.clone());
        assert_eq!(outline_after(&mut elements, &a, vec![ring, side.clone()], &mut taken, &design, &budget), None);
        let ids: Vec<&str> = elements.iter().map(|element| element.id.as_str()).collect();
        assert_eq!(ids, ["a", "a#2", "b"]);
        // The outline is a line a thread wide along both lines, in the fill's thread, with the fill's settings
        // but a fill's own, and the trim after the fill follows it now. It keeps to the edge within 0.1 mm.
        // The ring goes last, and starts at the first of its corners on the edge of the fill sewn next.
        let (filled, outline) = (&elements[0], &elements[1]);
        let Shape::Stroke { path, width, .. } = &outline.shape else { panic!("{:?}", outline.shape) };
        assert_eq!((path.subpaths.len(), path.subpaths[0].closed, path.subpaths[1].closed, *width), (2, false, true, OUTLINE_WIDTH));
        assert_eq!((path.subpaths[0].start, path.subpaths[1].start), (p(20.0, 0.0), p(0.0, 0.0)));
        assert_eq!((outline.thread.clone(), outline.automatic, OUTLINE_WIDTH.get()), (filled.thread.clone(), false, 0.4));
        assert_eq!((OUTLINE_TOLERANCE.get(), TOLERANCE), (0.1, "running_stitch_tolerance_mm"));
        assert_eq!(outline.params.iter().collect::<Vec<_>>(), [(OVERLAP, "0.5"), (TOLERANCE, "0.1"), (TRIM_AFTER, "true")]);
        assert_eq!(filled.params.iter().collect::<Vec<_>>(), [(ANGLE, "30"), (OVERLAP, "0.5"), (TURN_STITCHES, "true")]);
        // A name another element has steps aside, and a fill that no longer sews has no outline.
        assert_eq!(outline_after(&mut elements, &a, vec![side.clone()], &mut taken, &design, &budget), None);
        assert_eq!(elements[1].id.as_str(), "a#2~2");
        // That one is followed by an outline, a line, which offers its first point: the side ends at its end
        // nearest that, turned round.
        let Shape::Stroke { path, .. } = &elements[1].shape else { panic!("{:?}", elements[1].shape) };
        assert_eq!(path.subpaths[0].start, p(30.0, 0.0));
        let gone = ElementId::new("gone").unwrap();
        assert_eq!(outline_after(&mut elements, &gone, vec![side.clone()], &mut taken, &design, &budget), None);
        // The last element's outline ends where its lines do, and needs no work. It keeps the tolerance its
        // fill sets.
        assert_eq!(outline_after(&mut elements, &b, vec![side], &mut taken, &design, &Budget { max_work: 0, ..Budget::DEFAULT }), None);
        assert_eq!(elements.iter().map(|element| element.id.as_str()).collect::<Vec<_>>(), ["a", "a#2~2", "a#2", "b", "b#2"]);
        assert_eq!(elements[4].params.get(TOLERANCE), Some("0.3"));
    }

    #[test]
    fn req_auto_052_an_outline_whose_end_needs_more_work_than_its_budget_allows_is_not_sewn_and_says_so() {
        let p = |x: f64, y: f64| Point::new(x, y).unwrap();
        let square = Polygon { outline: vec![p(0.0, 0.0), p(0.0, 10.0), p(10.0, 10.0), p(10.0, 0.0), p(0.0, 0.0)], holes: Vec::new() };
        let fill = |id: &str| Element {
            id: ElementId::new(id).unwrap(),
            name: None,
            shape: Shape::Fill { path: outline(std::slice::from_ref(&square)), rule: FillRule::NonZero, gradient: None },
            thread: stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(200, 30, 30)),
            params: ParamSet::new(),
            automatic: false,
            lettered: None,
            hints: Hints::default(),
            clips: Vec::new(),
        };
        // A ring of 4,000 corners before a fill: each corner costs the 5 units of the fill's ring, 20,000 in
        // all, far more than the fill's area costs to find.
        let ring = Line { points: (0..4000).map(|k| p(f64::from(k % 2000), f64::from(k / 2000))).collect(), closed: true };
        let after = |work: u64| {
            let mut elements = vec![fill("a"), fill("b")];
            let id = elements[0].id.clone();
            let budget = Budget { max_work: work, ..Budget::DEFAULT };
            (outline_after(&mut elements, &id, vec![ring.clone()], &mut Labels::default(), &DesignSettings::default(), &budget), elements.len())
        };
        assert_eq!(after(20_000), (None, 3));
        let (said, sewn) = after(19_999);
        assert_eq!(sewn, 2);
        let said = said.unwrap();
        assert_eq!((said.code, said.element.as_ref().map(|id| id.as_str())), (Code::AutoUnder, Some("a")));
        assert!(said.message.ends_with("needed more than the work budget of 19999 units, so it sews no outline."), "{said}");
    }

    #[test]
    fn a_fill_is_given_the_outline_of_its_area_or_else_its_rings() {
        let p = |x: f64, y: f64| Point::new(x, y).unwrap();
        let triangle = |points: [(f64, f64); 3]| {
            let [start, rest @ ..] = points.map(|(x, y)| p(x, y));
            Path { subpaths: vec![Subpath { start, segments: rest.into_iter().map(Segment::Line).collect(), closed: true }] }
        };
        // A triangle wound counter-clockwise in y-up axes.
        let rings = [vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 0.0)]];
        let found = region::area(&rings, |winding| region::fills(FillRule::NonZero, winding), &mut Budget::DEFAULT.meter()).unwrap();
        // Joined: the area's outline, wound clockwise as a `Polygon` winds it.
        assert_eq!(fill_path(found.parts, &rings), triangle([(0.0, 0.0), (10.0, 10.0), (10.0, 0.0)]));
        // An area that cannot be joined, a bug in the region code: the rings as they are.
        assert_eq!(fill_path(Err(Unjoined), &rings), triangle([(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]));
    }

    #[test]
    fn what_is_said_of_an_areas_parts_is_said_whether_a_part_is_narrow_or_not() {
        // SC-E0009 for a part whose centre line could not be found, a bug that no drawn area reaches: the part
        // stays in the fill, beside a narrow part or not, and what was said of it is said of the area.
        let p = |x: f64, y: f64| Point::new(x, y).unwrap();
        let rect = |(x0, y0): (f64, f64), (x1, y1): (f64, f64)| Polygon {
            outline: vec![p(x0, y0), p(x0, y1), p(x1, y1), p(x1, y0), p(x0, y0)],
            holes: Vec::new(),
        };
        let (square, strip) = (rect((0.0, 0.0), (10.0, 10.0)), rect((20.0, 0.0), (30.0, 0.6)));
        let shape = Shape::Fill { path: outline(&[square.clone(), strip.clone()]), rule: FillRule::NonZero, gradient: None };
        let thread = stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(0, 0, 0));
        let area = Element {
            id: ElementId::new("area").unwrap(),
            name: None,
            shape,
            thread,
            params: ParamSet::default(),
            automatic: true,
            lettered: None,
            hints: Default::default(),
            clips: Vec::new(),
        };
        let said = vec![Diagnostic::new(Code::InternalCheckFailed, "A part could not be measured.").with_element(area.id.clone())];
        let filled = narrow::Parts { filled: vec![square.clone()], along: Vec::new(), said: said.clone(), fired: Vec::new(), refused: Vec::new() };
        assert_eq!(sewn(&area, filled, &AutoParams::defaults(), (Vec::new(), &Guides::default()), None).diagnostics, said);
        let line = Line { points: vec![p(20.3, 0.3), p(29.7, 0.3)], closed: false };
        let thin = narrow::Narrow { part: strip, lines: vec![line], width: Mm::new(0.6).unwrap() };
        let both = narrow::Parts {
            filled: vec![square],
            along: vec![narrow::Along::Narrow(thin)],
            said: said.clone(),
            fired: Vec::new(),
            refused: Vec::new(),
        };
        let made = sewn(&area, both, &AutoParams::defaults(), (Vec::new(), &Guides::default()), None);
        assert_eq!((made.elements.len(), made.diagnostics), (2, said));
    }

    #[test]
    fn the_explanations_give_the_rules_defaults_and_name_their_settings() {
        // Each explanation that gives a rule's value gives the registry's default, in its unit, and names the
        // setting that changes it.
        let explained = [
            (Code::AutoDigitized, &[MAX_SATIN_WIDTH, MIN_TRIPLE_RUN_WIDTH][..]),
            (Code::AutoSatinFilled, &[MAX_SATIN_WIDTH]),
            (Code::AutoAreaTooLarge, &[MAX_SATIN_WIDTH]),
            (Code::AutoUnder, &[OVERLAP]),
            (Code::AutoSpeck, &[MIN_AREA]),
            (Code::AutoBackground, &[IGNORE_BACKGROUND]),
            (Code::AutoLayers, &[MAX_SATIN_WIDTH]),
            (
                Code::AutoBase,
                &["auto_base_layer", "auto_base_stitch_length_mm", "auto_base_offset_mm", "auto_base_sliver_mm2", "auto_base_bare_percent"],
            ),
            (Code::AutoBaseOff, &["auto_base_layer"]),
            (
                Code::AutoThick,
                &["auto_thick_warn_fills", "auto_thick_fail_fills", "auto_thick_warn_points", "auto_thick_fail_points", "auto_thick_cap_fills"],
            ),
            (Code::AutoThinned, &["auto_thick_cap_fills"]),
            (Code::AutoThreadedOnceAbove, &["auto_thick_warn_fills", "auto_thread_once_tolerance_fills"]),
        ];
        for (code, keys) in explained {
            let text = code.explanation();
            for spec in keys.iter().map(|key| AutoParams::SPECS.iter().find(|spec| spec.key == *key).unwrap()) {
                assert!(text.contains(&format!("`{}`", spec.key)), "{code:?}: {}", spec.key);
                let unit = spec.kind.unit();
                assert!(unit.is_empty() || text.contains(&format!("{} {unit}", spec.default)), "{code:?}: {} {unit}", spec.default);
            }
        }
    }
}
