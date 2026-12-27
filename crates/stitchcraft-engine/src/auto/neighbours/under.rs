//! Each automatic area reaching under the shapes sewn after it, or cut away under the areas that cover it
//! (`REQ-AUTO-007`), said with `SC-I0904`.
//!
//! Thread pulls stitches in from the edges of their shape, so shapes that only meet show fabric between
//! them. An automatic area therefore grows by its overlap into each area, satin column or filled line sewn
//! after it, where it touches that shape, and no further than that shape. An area digitized whole under its
//! details (`layers`) runs on under them, and sewn whole it would be sewn twice there, stiff and thick. So
//! where an area or a part's line or column sewn after it covers it, it is cut away instead, its overlap
//! inside that shape's edge, and a part of it that such shapes cover whole sews nothing. A satin column or a
//! line digitized from a stroke and sewn after an area goes over it, and the area is sewn whole under it.
//! Each area's overlap is its own setting, `auto_overlap_mm` (`REQ-AUTO-020`).
//!
//! The overlap is thread under thread, and where several lie on each other a design sews thick
//! (`REQ-AUTO-067`, `docs/src/design/image-to-embroidery.md` › Less thread where areas overlap). So an area
//! reaches no further than the thread pulls ([`Reach`]): the whole overlap along its rows, whose ends the
//! thread pulls in, and its pull compensation across them. Under a part of an area narrower than [`WIDE`]
//! overlaps it reaches [`UNDER_NARROW`] of that, so that the areas on both sides of a thin part don't fill
//! it between them. And where 2 areas would both sew under a shape sewn after them, only the one sewn first
//! does ([`parted`]). Under a satin column and under a part's line or column an area reaches its whole
//! overlap whichever way its rows run, as it did: their thread doesn't cover their ends, their bends or
//! their part's width as a fill's rows cover its area, and with half the reach there fabric showed
//! (measured on the traced dogs). Across the part of a running line it reaches on under the shape beyond
//! from where it meets that shape there. The area beyond gives the line's part up to it, and their overlap
//! is whole all the same.
//!
//! Under a part's satin column an area may keep less, `auto_column_overlap_mm` (`REQ-AUTO-157`): it is cut
//! away that far inside the column's edge and reaches that far under it. The column's own stitches reach
//! its pull compensation past its rails, so the area needs to lie only about that far under it, and with
//! the whole overlap a narrow column lies whole on the area and sews thick. The setting is empty by
//! default, which is the overlap, and the area is then taken as before, step for step (`REQ-AUTO-158`).
//!
//! A frame that touches another ring is the exception (`auto::frames`, `REQ-AUTO-254`). At their corners both columns and
//! the area lie on each other, and sewed more than 4 fills. So with the setting empty the area keeps only its pull
//! compensation under such a frame, as far as its rows pull in. Under a lone frame it keeps the overlap: there the cloth
//! opened when it was pulled.
//!
//! Under a line that a person drew an area keeps [`UNDER_LINE`] or the setting (`REQ-AUTO-260`): the line covers it, and the
//! area whole under it would only make it thick.
//!
//! The areas are taken from the last to the first, so that each one meets the shapes sewn after it as they
//! are sewn, with their own overlaps. For the area `a`:
//!
//! - **Cut away.** The areas and the parts' lines and columns sewn after it that come near it are joined. A
//!   part of `a` that they cover whole is left out, and they are shrunk by the overlap and taken from the
//!   rest. A shape that only meets `a` is shrunk away from it and takes nothing.
//! - **Reaching under.** The shapes sewn after it are grown by [`TOUCHING`], so that a gap rounding left
//!   between edges drawn as one is bridged, and where `a` lies within them it touches them. `a` reaches
//!   into them within the overlap of there, outside what was cut away. So it reaches under a shape that
//!   comes near it without touching it only within the overlap of where it touches another, and a piece of
//!   that reach that doesn't touch what is left of `a` is left out, so that `a` gains no part of its own.
//!
//! A part's line or column (`auto::narrow`, `auto::columns`) paints its part, which covers the areas sewn
//! before it as an area does. It isn't cut away itself: one that the shapes sewn after it cover whole sews
//! nothing, as such an area doesn't, and one they cover in part sews whole.
//!
//! Only the shapes whose bounds come within [`TOUCHING`] of `a`'s are looked at, each for a unit of work, so
//! an area costs the work of its neighbours, not of the whole design. And of each neighbour only what lies
//! within a window round `a` is combined (`REQ-AUTO-205`, [`windowed`]): a large area beside many small
//! ones paid for all its points beside each of them, and on a traced dog that was most of the work. The
//! window reaches [`WINDOW_OVERLAPS`] overlaps past `a`'s bounds, so that what `a` keeps lies well inside
//! it, and the steps beyond a line's part and under each kind of shape have windows of their own. Nothing
//! sews otherwise for it, so there is no setting (`REQ-AUTO-206`). The areas are named in the order they are
//! sewn.

use std::borrow::Cow;
use std::collections::BTreeMap;

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Fix, Meter, Point};
use stitchcraft_params::{Family, StitchType};

use super::super::frames;
use super::{Again, FRAME_BESIDE, Failed, Kind, Past, RAIL_BESIDE, Shapes, TOUCHING, envelope, joined, near, no_area};
use crate::auto::AutoParams;
use crate::auto::edge::{JOINED, inset};
use crate::generators::mm;
use crate::generators::tatami::rows::axes;
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops::{area_of, buffered, buffered_near, difference, intersection, union, windowed};

/// The automatic areas of `shapes` reaching under the shapes sewn after them and cut away under the areas
/// that cover them, and `SC-I0904` for each area cut away whole, for each that needed more work than the
/// budget allows it and keeps the region it has, and for how many reach under others and how many are cut
/// away. In a design planned `again`, what is known of an area from planning it before is not found again, and an
/// area reaches less far near the spots that sewed too thick ([`near`]).
pub(super) fn reached(shapes: &mut Shapes, budget: &Budget, again: Option<&mut Again>) -> Vec<Diagnostic> {
    let (thick, known) = again.map(|again| (again.thick.as_ref(), &mut again.known)).unzip();
    let (mut known, mut first, kept, partings) = match known {
        Some(Known { areas, first, splits, partings }) => (Some(areas), Some(first), Some(splits), Some(partings)),
        None => (None, None, None, None),
    };
    // The overlaps of the areas that reach under others, of those cut away, and of the columns that sew
    // past a rail.
    let (mut reaching, mut cut, mut columns) = (Vec::new(), Vec::new(), Vec::new());
    let mut said = Vec::new();
    // What each area shows and what it sews under the shapes sewn after it, once it has been taken, and the
    // shapes sewn after an area split in their wide and their narrow parts, once found.
    let mut rims: Vec<Option<Rim>> = vec![None; shapes.len()];
    let mut split = Splits { here: vec![Vec::new(); shapes.len()], kept };
    for index in (0..shapes.len()).rev() {
        if shapes.kind(index) == Some(Kind::Part) {
            said.extend(hidden(shapes, index, budget));
        }
        if let (Some(id), Some(past)) = (shapes.id(index), shapes.column(index)) {
            match widened(shapes, index, past, &mut budget.meter()) {
                Ok(reaches) => columns.extend(reaches),
                Err(failed) => {
                    let (finding, consequence) =
                        ("where this satin column meets the shapes sewn after it", "it sews its pull compensation past both rails");
                    said.push(failed.said(Code::AutoUnder, finding, consequence, budget.max_work, id));
                }
            }
        }
        if shapes.region(index).is_none() {
            continue;
        }
        // An area with a region is automatic, and has its settings of the rules.
        let (Some(id), Some(rules)) = (shapes.id(index), shapes.rules(index)) else { continue };
        let mut reach = Reach::of(rules);
        // Experiment: what a larger area sewn after it covers keeps back as far as this one's thread shows, so it reaches farther.
        if let Some(more) = crate::xnumber("reach").filter(|_| larger_after(shapes, index)) {
            (reach.along, reach.across) = (reach.along + more, reach.across + more);
        }
        let overlap = reach.along;
        // Near a thick spot an area goes on from what the first plan of the design made of it: away from the spots
        // nothing beside it has changed.
        let before = thick.flatten().and_then(|_| first.as_deref()?.get(&id).cloned());
        let whole = before.map_or_else(|| beside_once(shapes, index, reach, &mut split, (budget, known.as_deref_mut())), Ok);
        if let (Some(first), None, Ok(whole)) = (first.as_deref_mut(), thick.flatten(), &whole) {
            first.entry(id.clone()).or_insert_with(|| whole.clone());
        }
        let found = whole.and_then(|whole| match (whole, thick.flatten()) {
            (Some(whole), Some(thick)) => nearer(shapes, index, (reach, whole, thick), &mut split, (budget, known.as_deref_mut())).map(Some),
            (whole, _) => Ok(whole),
        });
        match found {
            Ok(Some(found)) => {
                reaching.extend(found.reaching.then_some(overlap));
                cut.extend(found.cut.then_some(overlap));
                if found.reaching || found.cut {
                    shapes.set_region(index, found.parts);
                }
                if let Some(slot) = rims.get_mut(index) {
                    *slot = found.rim;
                }
            }
            Ok(None) => {
                said.push(covered(id, AREA_COVERED));
                shapes.set_region(index, Vec::new());
            }
            Err(failed) => {
                let (finding, consequence) =
                    ("where this area meets the shapes sewn after it", "it neither reaches under them nor is cut away under them");
                said.push(failed.said(Code::AutoUnder, finding, consequence, budget.max_work, id));
            }
        }
    }
    // Taken from the last to the first, they are named in the order they are sewn.
    said.reverse();
    said.extend(firsts(shapes, &mut rims, (budget, partings)));
    said.extend(counted(&reaching, &cut, &columns));
    said
}

/// Experiment: whether an area larger than the area `index` of `shapes` near it sews after it.
fn larger_after(shapes: &mut Shapes, index: usize) -> bool {
    let (Some(own), Some(bounds)) = (shapes.region(index).map(area_of), shapes.bounds(index)) else { return false };
    (index + 1..shapes.len())
        .any(|later| shapes.region(later).is_some_and(|parts| area_of(parts) > own) && shapes.bounds(later).is_some_and(|other| near(&bounds, TOUCHING, &other)))
}

/// From the first sewn to the last, takes from what each area of `shapes` sews under the shapes sewn after
/// it, `rims`, what an area sewn before it already sews there ([`parted`]), each with `budget`'s work to
/// itself, unless it is known from planning the design before; and `SC-I0904` for each area that needed more, which sews
/// its whole overlap.
fn firsts(shapes: &mut Shapes, rims: &mut [Option<Rim>], (budget, mut known): (&Budget, Option<&mut Partings>)) -> Vec<Diagnostic> {
    let mut said = Vec::new();
    for index in 0..shapes.len() {
        let Some((before, rest)) = rims.split_at_mut_checked(index) else { continue };
        let (Some(id), Some(Some(rim))) = (shapes.id(index), rest.first_mut()) else { continue };
        let known = known.as_mut().map(|known| known.entry(id.clone()).or_default());
        match parted(rim, before, known, &mut budget.meter()) {
            Ok(Some(parts)) => shapes.set_region(index, parts),
            Ok(None) => {}
            Err(failed) => {
                let (finding, consequence) = ("where this area's overlap lies on that of an area sewn before it", "both sew there");
                said.push(failed.said(Code::AutoUnder, finding, consequence, budget.max_work, id));
            }
        }
    }
    said
}

/// What is said of an area covered whole ([`covered`]).
pub(super) const AREA_COVERED: &str = "This area is covered by the areas sewn after it, so it sews nothing.";

/// `SC-I0904` for the shape `id`, covered whole by the shapes sewn after it, which sews nothing, as `message` says.
pub(super) fn covered(id: ElementId, message: &str) -> Diagnostic {
    let fix =
        Fix::Hint("To sew it as it is drawn, give it settings: in VectorCraft, apply StitchCraft's Fill, Stroke or Satin effect to it.".to_string());
    Diagnostic::new(Code::AutoUnder, message).with_element(id).with_fix(fix)
}

/// Leaves out the part's line or column `index` of `shapes` when the areas sewn after it cover the part whole,
/// with the budget's work, and says so; one that needs more work than that is sewn whole, and that is said.
fn hidden(shapes: &mut Shapes, index: usize, budget: &Budget) -> Option<Diagnostic> {
    let id = shapes.id(index)?;
    match covered_whole(shapes, index, &mut budget.meter()) {
        Ok(false) => None,
        Ok(true) => {
            shapes.leave_out(index);
            Some(covered(id, AREA_COVERED))
        }
        Err(failed) => Some(failed.said(Code::AutoUnder, "where this area meets the shapes sewn after it", "it is sewn whole", budget.max_work, id)),
    }
}

/// Whether the areas and the parts' lines and columns sewn after the part's line or column `index` of
/// `shapes` cover the part whole, with `meter`'s work.
fn covered_whole(shapes: &mut Shapes, index: usize, meter: &mut Meter) -> Result<bool, Failed> {
    let Some(part) = shapes.paint(index).map(|(_, parts)| parts.to_vec()) else { return Ok(false) };
    let Some(bounds) = envelope(&part) else { return Ok(false) };
    let covering = later(shapes, index, &bounds, meter)?;
    Ok(!covering.is_empty() && no_area(area_of(&uncovered(&part, &covering, meter)?)))
}

/// What the areas and the parts' lines and columns sewn after element `index` of `shapes` that come within
/// [`TOUCHING`] of `bounds` paint, with `meter`'s work: a unit for each shape looked at. A part's line or
/// column covers no element of its own shape: each column of a part paints the whole part, and the fill of
/// the area's broad parts only meets it.
fn later(shapes: &mut Shapes, index: usize, bounds: &Envelope, meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    let mut covering = Vec::new();
    for later in near_later(shapes, index, bounds, meter)? {
        covering.extend_from_slice(covers(shapes, index, later));
    }
    Ok(covering)
}

/// The shapes sewn after element `index` of `shapes` that come within [`TOUCHING`] of `bounds`, but the
/// lines, with `meter`'s work: a unit for each shape looked at. A line goes over the area, which is sewn
/// whole under it and reaches under none, so what it paints, which only the order needs, isn't looked for.
fn near_later(shapes: &mut Shapes, index: usize, bounds: &Envelope, meter: &mut Meter) -> Result<Vec<usize>, Failed> {
    let mut found = Vec::new();
    for later in index + 1..shapes.len() {
        meter.charge(1)?;
        if shapes.kind(later) != Some(Kind::Line)
            && !guided_apart(shapes, index, later)
            && shapes.bounds(later).is_some_and(|other| near(bounds, TOUCHING, &other))
        {
            found.push(later);
        }
    }
    Ok(found)
}

/// Whether the areas `index` and `later` of `shapes` are fills of one automatic area that guides split,
/// one of them a guided fill (`REQ-AUTO-110`), or that sews as rows, one of them a fill of rows
/// (`REQ-AUTO-227`): they stay one area here, as they were before the guides or the pieces split it, and
/// neither reaches under the other nor is cut away under it. Their parts lay apart in one region, each sewn to
/// its own edge, and an overlap between them would lay thread on thread where none lay.
fn guided_apart(shapes: &Shapes, index: usize, later: usize) -> bool {
    let guided = |at: usize| {
        shapes.elements.get(at).is_some_and(|element| element.params.get(Family::Fill.method_param()) == Some(StitchType::GuidedFill.id()))
    };
    shapes.is_area(index)
        && shapes.is_area(later)
        && shapes.of_shape.get(index) == shapes.of_shape.get(later)
        && (guided(index) || guided(later) || shapes.rows(index))
}

/// What the shape `later` of `shapes` covers of element `index`, sewn before it: an area what it paints, and
/// a part's line or column its part, unless it is a part of that element's own shape.
fn covers(shapes: &Shapes, index: usize, later: usize) -> &[Polygon] {
    let apart = shapes.of_shape.get(later) != shapes.of_shape.get(index);
    match shapes.paint(later) {
        Some((Kind::Area, parts)) => parts,
        Some((Kind::Part, parts)) if apart => parts,
        _ => &[],
    }
}

/// Whether element `later` of `shapes` is the satin column that automatic digitizing made of a line a person drew.
fn drawn_line(shapes: &Shapes, later: usize) -> bool {
    shapes.kind(later) == Some(Kind::Column) && shapes.automatic(later)
}

/// A shape grown to meet an area sewn before it, by how far that area reaches under it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Split {
    /// How wide a wide part is at the least, in millimetres.
    width: f64,
    /// The parts wider than that, which an area reaches its whole reach under.
    wide: Vec<Polygon>,
    /// The narrow parts, which it reaches less under.
    narrow: Vec<Polygon>,
    /// A satin column, and what a part's column sews along the middle of: its thread doesn't cover its ends
    /// and bends as a fill's rows cover its area, so an area reaches its whole overlap under it whichever
    /// way its rows run.
    open: Vec<Polygon>,
    /// What a part's running stitch sews along the middle of: a thread's width of it. An area reaches its
    /// whole overlap under it too, and across it under the shape beyond.
    lines: Vec<Polygon>,
}

/// The shapes sewn after an area split in their wide and their narrow parts, each once found and for each width: near a
/// thick spot an area asks for another than elsewhere ([`near`]).
struct Splits<'k> {
    /// Those of the plan being made, by the shapes' places in it.
    here: Vec<Vec<Split>>,
    /// Those of the plans before of a design planned again.
    kept: Option<&'k mut KeptSplits>,
}

/// Each shape's splits by its id, each with what the shape painted when it was split.
type KeptSplits = BTreeMap<ElementId, Vec<(Vec<Polygon>, Split)>>;

impl Splits<'_> {
    /// The shape `later` of `shapes` split by `width`, as it was found before when it painted the same.
    fn found(&self, shapes: &Shapes, later: usize, width: f64) -> Option<Split> {
        if let Some(known) = self.here.get(later).and_then(|found| found.iter().find(|known| known.width == width)) {
            return Some(known.clone());
        }
        let (_, parts) = shapes.paint(later)?;
        let before = self.kept.as_ref()?.get(&shapes.id(later)?)?;
        before.iter().find(|(of, known)| known.width == width && of == parts).map(|(_, known)| known.clone())
    }

    /// Keeps `split` of the shape `later` of `shapes`.
    fn keep(&mut self, shapes: &Shapes, later: usize, split: &Split) {
        if let Some(here) = self.here.get_mut(later) {
            here.push(split.clone());
        }
        if let (Some(kept), Some(id), Some((_, parts))) = (self.kept.as_mut(), shapes.id(later), shapes.paint(later)) {
            kept.entry(id).or_default().push((parts.to_vec(), split.clone()));
        }
    }
}

/// The shape `later` of `shapes` grown by [`TOUCHING`], split in its parts at least `width` wide and its
/// narrower ones, as `found` has it or with `meter`'s work. A satin column and a part's line or column are
/// open whole. Of an area, the wide parts are those a disc `width` across fits on: the area shrunk by half
/// the width and grown again by as much. A shape that paints nothing has no parts, though [`near_later`]
/// finds none such: it goes by what a shape paints, which nothing changes while an area is taken.
fn split_of(shapes: &mut Shapes, later: usize, width: f64, found: &mut Splits, meter: &mut Meter) -> Result<Split, Failed> {
    if let Some(known) = found.found(shapes, later, width) {
        return Ok(known);
    }
    let grown = shapes.grown(later, meter)?.unwrap_or_default();
    // The width is what a split found once is found again by: without it the split is made again, the same.
    let mut split = Split { width, ..Split::default() };
    match shapes.kind(later) {
        Some(Kind::Part) if !shapes.satin(later) => split.lines = grown,
        Some(Kind::Column | Kind::Part) => split.open = grown,
        _ => {
            // Grown, the shape is wider by [`TOUCHING`] on each side.
            let half = width / 2.0 + TOUCHING;
            let core = joined(buffered(&grown, -half, meter))?;
            split.wide = joined(intersection(&joined(buffered(&core, half, meter))?, &grown, meter))?;
            split.narrow = joined(difference(&grown, &split.wide, meter))?;
        }
    }
    found.keep(shapes, later, &split);
    Ok(split)
}

/// How many overlaps wide a part of an area is at the least for an area sewn before it to reach its whole
/// overlap under it: 3, so that the overlaps from both sides leave a third of a narrower part free.
pub(super) const WIDE: f64 = 3.0;

/// The share of its reach that an area reaches under a narrow shape: half.
pub(super) const UNDER_NARROW: f64 = 0.5;

/// How far an area stays under the edge of a line drawn on it, in millimetres, and reaches under one that it meets
/// (`REQ-AUTO-260`). On 60 drawings 90 mm large planning took 54 mm of satin off the top at 0.4 mm, 50 at 0.6 and 102 at
/// 0.8. On a face with thick lines no cloth opened between a fill and its line up to a pull of 0.5 mm at 0.4, and at 0.6 up
/// to 0.7.
pub(super) const UNDER_LINE: f64 = 0.6;

/// How far an area reaches under the shapes sewn after it, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reach {
    /// Along its rows, whose ends the thread pulls in: its overlap.
    along: f64,
    /// Across its rows: its pull compensation, and no more than along them.
    across: f64,
    /// Under a part's satin column, either way, and no more than its overlap: `auto_column_overlap_mm` (`REQ-AUTO-157`),
    /// or its pull compensation when that is empty.
    column: f64,
    /// Whether `column` is for the frames that touch another ring alone (`REQ-AUTO-254`), as it is with the setting empty:
    /// under any other column the area then keeps its overlap.
    touching: bool,
    /// Under a drawn line's satin column, either way, and no more than its overlap: `auto_column_overlap_mm`, or
    /// [`UNDER_LINE`] when that is empty. `None` with `auto_clean_lines` off: the area is then sewn whole under a line,
    /// and reaches its overlap under one it meets.
    line: Option<f64>,
    /// The angle of its rows, in degrees.
    angle: f64,
}

impl Reach {
    /// The reach of an area with the settings `rules`.
    fn of(rules: &AutoParams) -> Reach {
        let along = rules.auto_overlap_mm.get();
        // The edge on top draws back by its inset, and what lies under it lies as much farther in.
        let across = (JOINED + inset(rules).max(0.0)).min(along);
        let column = rules.auto_column_overlap_mm.map_or(across, |kept| kept.get().min(along));
        let line = rules.auto_clean_lines.then(|| rules.auto_column_overlap_mm.map_or(UNDER_LINE, |kept| kept.get()).min(along));
        Reach { along, across, column, touching: rules.auto_column_overlap_mm.is_none(), line, angle: rules.auto_fill_angle }
    }

    /// The window round an area with this reach whose bounds are `bounds`, which the shapes beside it are
    /// taken within ([`beside`]).
    fn window(self, bounds: &Envelope) -> Envelope {
        around(bounds, WINDOW_OVERLAPS * self.along + WINDOW_TOUCHING * TOUCHING + SLACK)
    }

    /// The reach under a narrow shape: [`UNDER_NARROW`] of it along the rows, and no more across them.
    fn narrow(self) -> Reach {
        Reach { column: self.column, line: self.line, ..self.less(UNDER_NARROW) }
    }

    /// `share` of the reach along the rows and under a part's or a line's column, and across the rows no more than that.
    fn less(self, share: f64) -> Reach {
        let along = self.along * share;
        Reach { along, across: self.across.min(along), column: self.column * share, line: self.line.map(|line| line * share), ..self }
    }

    /// `parts` grown by the reach, with `meter`'s work: every point within the ellipse round a point of
    /// `parts` whose half axes are the reach along the rows and the reach across them. The plane is
    /// squeezed along the rows until the ellipse is a circle, the parts are grown by its radius there, and
    /// the plane is stretched back.
    fn grown(self, parts: &[Polygon], meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
        if self.across >= self.along {
            return joined(buffered(parts, self.along, meter));
        }
        // No reach across the rows would squeeze the plane flat: a hundredth of a millimetre is the least.
        let (radius, stretch) = (self.across.max(LEAST), self.along / self.across.max(LEAST));
        // The way along the rows, and the way across them a quarter turn on, so that rings keep their winding.
        let ((ax, ay), _) = axes(self.angle);
        let (bx, by) = (-ay, ax);
        let squeezed = |p: &Point| Point::new((p.x() * ax + p.y() * ay) / stretch, p.x() * bx + p.y() * by).unwrap_or(*p);
        let stretched = |p: &Point| Point::new(p.x() * stretch * ax + p.y() * bx, p.x() * stretch * ay + p.y() * by).unwrap_or(*p);
        let grown = joined(buffered(&moved(parts, squeezed), radius, meter))?;
        Ok(moved(&grown, stretched))
    }
}

/// The least reach across the rows that an area's reach is grown with, in millimetres.
const LEAST: f64 = 0.01;

/// `parts` with each point moved by `to`, which keeps the rings' winding.
fn moved(parts: &[Polygon], to: impl Fn(&Point) -> Point) -> Vec<Polygon> {
    let ring = |ring: &Vec<Point>| ring.iter().map(&to).collect();
    parts.iter().map(|part| Polygon { outline: ring(&part.outline), holes: part.holes.iter().map(ring).collect() }).collect()
}

/// What an area shows and what it sews under the shapes sewn after it.
#[derive(Clone, Debug, PartialEq)]
struct Rim {
    /// What shows of it: what the areas sewn after it leave uncovered.
    shown: Vec<Polygon>,
    /// What it sews under the shapes sewn after it.
    under: Vec<Polygon>,
}

/// Takes from `rim` what the areas sewn before its area sew under the shapes sewn after them, `before`,
/// with `meter`'s work: a unit for each of them, and the work of those near. Under a shape sewn after 2
/// areas only the one sewn first sews, so that 2 overlaps never lie on each other (`REQ-AUTO-067`). The
/// area sewn first keeps its overlap whole: its rows then cross every edge it has with the shape, and an
/// edge that only the later area's overlap covered would open where the thread pulls both away from it. A
/// piece of the overlap that this cuts off from what shows of the area is left out. Returns the area's
/// region when it changes. What it did for the same area among the same others is taken from `known`, and kept there.
fn parted(rim: &mut Rim, before: &[Option<Rim>], known: Option<&mut Vec<Parting>>, meter: &mut Meter) -> Result<Option<Vec<Polygon>>, Failed> {
    let Some(bounds) = envelope(&rim.under) else { return Ok(None) };
    let mut theirs: Vec<&[Polygon]> = Vec::new();
    for other in before.iter().flatten() {
        meter.charge(1)?;
        if envelope(&other.under).is_some_and(|other| near(&bounds, 0.0, &other)) {
            theirs.push(other.under.as_slice());
        }
    }
    if theirs.is_empty() {
        return Ok(None);
    }
    let Some(known) = known else { return less_theirs(rim, theirs, meter) };
    if let Some((.., after, parts)) = known.iter().find(|(of, among, ..)| of == rim && *among == theirs) {
        rim.clone_from(after);
        return Ok(parts.clone());
    }
    let (of, among) = (rim.clone(), theirs.iter().map(|other| other.to_vec()).collect());
    let parts = less_theirs(rim, theirs, meter)?;
    known.push((of, among, rim.clone(), parts.clone()));
    Ok(parts)
}

/// What [`parted`] made of an area: what it showed and sewed under others, what those before it near there sewed there, and
/// what it shows and sews since, with its region when that changed.
type Parting = (Rim, Vec<Vec<Polygon>>, Rim, Option<Vec<Polygon>>);

/// What was made of each area so, by its id.
type Partings = BTreeMap<ElementId, Vec<Parting>>;

/// Takes from `rim` what the areas before it sew near it under others, `theirs`, as [`parted`] does.
fn less_theirs(rim: &mut Rim, theirs: Vec<&[Polygon]>, meter: &mut Meter) -> Result<Option<Vec<Polygon>>, Failed> {
    let Some(bounds) = envelope(&rim.under) else { return Ok(None) };
    // Only what lies on its own overlap is taken from it, so the others are taken within its window.
    let (window, mut near) = (around(&bounds, SLACK), Vec::new());
    for other in theirs {
        near.extend(windowed(other.to_vec(), &window, meter)?);
    }
    let theirs = joined(union([near.as_slice()], meter))?;
    let kept = joined(difference(&rim.under, &theirs, meter))?;
    if no_area(area_of(&rim.under) - area_of(&kept)) {
        return Ok(None);
    }
    let parts = attached(joined(union([rim.shown.as_slice(), kept.as_slice()], meter))?, &rim.shown, meter)?;
    rim.under = joined(difference(&parts, &rim.shown, meter))?;
    Ok(Some(parts))
}

/// How far apart the places lie where a rail is looked at for a shape beside it, at most, in millimetres.
const RAIL_STEP: f64 = 0.5;

/// Makes the automatic satin column `index` of `shapes` sew past each rail that a shape sewn after it runs
/// along for more than half the rail's length, with `meter`'s work, and returns how far it sews past one
/// when it has such a rail, the least of its 2 when they differ (`REQ-AUTO-029`). Past a rail along a satin
/// column sewn after it, it sews `past.column`, and past any other `past.overlap` (`REQ-AUTO-167`): the
/// column on top lays its own pull compensation back over the rail, and a whole overlap under it sewed 2
/// columns' tops on each other. A rail with none keeps its own pull compensation, so the column grows no
/// wider over a shape sewn before it or over fabric. A line goes over the column, and a part's line or
/// column of the column's own shape paints the part the column is in, so neither is a shape beside it. A frame's
/// column goes by a share and a reach of its own ([`Past::frame`]), and under a line it reaches no farther than the line
/// is wide.
fn widened(shapes: &mut Shapes, index: usize, past: Past, meter: &mut Meter) -> Result<Option<f64>, Failed> {
    let Some(rails) = shapes.rails(index, meter)? else { return Ok(None) };
    let points: Vec<Point> = rails.iter().flatten().copied().collect();
    let bounds = Envelope::of(&points);
    let (mut beside, mut columns) = (Vec::new(), Vec::new());
    // The lines beside a frame, and how wide the narrowest is (`REQ-AUTO-251`).
    let (mut lines, mut narrowest) = (Vec::new(), f64::INFINITY);
    for later in index + 1..shapes.len() {
        meter.charge(1)?;
        let own = shapes.kind(later) == Some(Kind::Part) && shapes.of_shape.get(later) == shapes.of_shape.get(index);
        if own || shapes.kind(later) == Some(Kind::Line) || !shapes.bounds(later).is_some_and(|other| near(&bounds, TOUCHING, &other)) {
            continue;
        }
        let mut grown = shapes.grown(later, meter)?.unwrap_or_default();
        // A frame's rail lies a little inside its drawn edge at its rounded corners, and so off the shape beside it.
        let off = if past.frame { past.column } else { past.inset };
        if off > 0.0 {
            grown = joined(buffered(&grown, off, meter))?;
        }
        let line = if past.frame { shapes.paint(later).and_then(|(_, parts)| frames::line(parts)) } else { None };
        if shapes.satin(later) {
            columns.extend(grown);
        } else if let Some(wide) = line {
            lines.extend(grown);
            narrowest = narrowest.min(wide);
        } else {
            beside.extend(grown);
        }
    }
    let share = if past.frame { FRAME_BESIDE } else { RAIL_BESIDE };
    let mut reaches = [None; 2];
    for (reach, rail) in reaches.iter_mut().zip(&rails) {
        // A rail along a column reaches the column's reach, the smaller, even where a fill lies along it too.
        let along = |shapes: &[Polygon], meter: &mut Meter| runs_along(rail, shapes, share, meter);
        *reach = if along(&columns, meter)? {
            Some(past.column)
        } else if along(&[beside.as_slice(), columns.as_slice()].concat(), meter)? {
            Some(past.overlap)
        } else if !lines.is_empty() && along(&[beside.as_slice(), columns.as_slice(), lines.as_slice()].concat(), meter)? {
            // Under a line a frame reaches no farther than the line is wide, or it would show on its other side.
            Some(past.overlap.min(narrowest))
        } else {
            None
        };
    }
    if reaches == [None; 2] {
        return Ok(None);
    }
    shapes.reach_past(index, reaches);
    Ok(reaches.into_iter().flatten().reduce(f64::min))
}

/// Whether the shapes `beside` cover more than the share `share` of the length of `rail`, with `meter`'s work: the rail is
/// looked at in the middle of each stretch of it no longer than [`RAIL_STEP`], for a unit of work and one for
/// each shape. Each shape's bounds are found first, for a unit of work each: a shape is asked only about a
/// place within its bounds, since it covers none beyond them and asking walks its whole outline.
pub(super) fn runs_along(rail: &[Point], beside: &[Polygon], share: f64, meter: &mut Meter) -> Result<bool, Exhausted> {
    meter.charge(beside.len() as u64)?;
    let bounds: Vec<Envelope> = beside.iter().map(|shape| Envelope::of(&shape.outline)).collect();
    let (mut within, mut whole) = (0.0, 0.0);
    for pair in rail.windows(2) {
        let [from, to] = pair else { continue };
        let length = from.distance(*to);
        let stretches = (length / RAIL_STEP).ceil().max(1.0);
        let mut at = 0.5;
        while at < stretches {
            meter.charge(1 + beside.len() as u64)?;
            let place = from.lerp(*to, at / stretches);
            if beside.iter().zip(&bounds).any(|(shape, bounds)| bounds.holds(place) && shape.covers(place)) {
                within += length / stretches;
            }
            at += 1.0;
        }
        whole += length;
    }
    Ok(within > share * whole)
}

/// What `covering`, the areas sewn after a shape, leave uncovered of `part`, with `meter`'s work.
fn uncovered(part: &[Polygon], covering: &[Polygon], meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    let covered = joined(union([covering], meter))?;
    joined(difference(part, &covered, meter))
}

/// What became of each automatic area beside the shapes sewn after it, by its id, kept while a design is planned
/// again in another order (`REQ-AUTO-243`): finding it is most of a photo's planning, and most areas have the
/// same shapes round them in every order. Every way an area was found is kept: each plan has 2 orders, a line after the
/// fills it borders or not (`REQ-AUTO-189`), and a plan again comes back to those of the plans before.
#[derive(Default)]
pub(crate) struct Known {
    /// What became of each area.
    areas: KnownAreas,
    /// What became of each area with its whole reach in the first plan.
    first: BTreeMap<ElementId, Option<Found>>,
    /// The shapes sewn after them, split.
    splits: KeptSplits,
    /// What each area lost of what it sews under others to those sewn before it.
    partings: Partings,
}

/// What became of each area, each time with its reach and what lay round it.
type KnownAreas = BTreeMap<ElementId, Vec<(Reach, Round, Option<Found>)>>;

/// What an area's place beside the shapes sewn after it goes by: its region, and what each of those that come near
/// it paints, in the order they are sewn. Their kinds and settings are those of the design.
type Round = (Vec<Polygon>, Vec<(Option<ElementId>, Vec<Polygon>)>);

/// [`beside`] with `budget`'s work, as `known` has it when nothing round the area changed since.
fn beside_once(
    shapes: &mut Shapes,
    index: usize,
    reach: Reach,
    split: &mut Splits,
    (budget, known): (&Budget, Option<&mut KnownAreas>),
) -> Result<Option<Found>, Failed> {
    let area = shapes.region(index).map(<[Polygon]>::to_vec).unwrap_or_default();
    let (Some(known), Some(id), Some(bounds)) = (known, shapes.id(index), envelope(&area)) else {
        return beside(shapes, index, reach, split, &mut budget.meter());
    };
    let later = near_later(shapes, index, &bounds, &mut budget.meter())?;
    let paint = |later: usize| (shapes.id(later), shapes.paint(later).map(|(_, parts)| parts.to_vec()).unwrap_or_default());
    let round = (area, later.into_iter().map(paint).collect());
    let before = known.entry(id).or_default();
    if let Some((.., found)) = before.iter().find(|(by, before, _)| *by == reach && *before == round) {
        return Ok(found.clone());
    }
    let found = beside(shapes, index, reach, split, &mut budget.meter())?;
    before.push((reach, round, found.clone()));
    Ok(found)
}

/// What became of an automatic area beside the shapes sewn after it.
#[derive(Clone)]
struct Found {
    /// Its region.
    parts: Vec<Polygon>,
    /// Whether it reaches under a shape sewn after it.
    reaching: bool,
    /// Whether it is cut away under an area sewn after it.
    cut: bool,
    /// What it shows and what it sews under the shapes sewn after it, when it sews under any.
    rim: Option<Rim>,
}

impl Found {
    /// An area with the region `parts` that sews under no shape.
    fn apart(parts: Vec<Polygon>) -> Found {
        Found { parts, reaching: false, cut: false, rim: None }
    }
}

/// The satin columns sewn after an area under which it keeps less than its overlap.
struct Columns {
    /// How much it keeps there.
    reach: f64,
    /// What they paint.
    painted: Vec<Polygon>,
    /// The same grown to meet the area.
    grown: Vec<Polygon>,
}

impl Columns {
    fn of(reach: f64) -> Columns {
        Columns { reach, painted: Vec::new(), grown: Vec::new() }
    }
}

/// The region of the automatic area `index` of `shapes` beside the shapes sewn after it, with its `reach`
/// and `meter`'s work; `None` when the areas sewn after it cover it whole. `split` keeps each shape sewn
/// after it split in its wide and its narrow parts, for the areas sewn before it.
fn beside(shapes: &mut Shapes, index: usize, reach: Reach, split: &mut Splits, meter: &mut Meter) -> Result<Option<Found>, Failed> {
    let area = shapes.region(index).map(<[Polygon]>::to_vec).unwrap_or_default();
    let Some(bounds) = envelope(&area) else { return Ok(Some(Found::apart(area))) };
    // The areas and the parts' lines and columns sewn after it that come near it, and every area, column and
    // part's line or column that does, grown to meet it, in its wide and its narrow parts.
    let (mut covering, mut wide, mut narrow, mut open, mut lines) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // With less overlap under a part's satin column than elsewhere (`REQ-AUTO-157`), or under the frames that
    // touch another ring alone (`REQ-AUTO-254`), those columns apart, and so are the drawn lines' columns
    // (`REQ-AUTO-260`): what they paint of it, and each grown to meet it. With as much, none is set apart, and
    // the area is taken as it was before the setting, step for step.
    let less = reach.column < reach.along;
    let (mut of_parts, mut of_lines) = (Columns::of(reach.column), Columns::of(reach.line.unwrap_or(reach.along)));
    for later in near_later(shapes, index, &bounds, meter)? {
        let line = reach.line.is_some() && drawn_line(shapes, later);
        let part = less && shapes.kind(later) == Some(Kind::Part) && shapes.satin(later) && (!reach.touching || shapes.touching(later));
        let mut columns = if line { Some(&mut of_lines) } else { part.then_some(&mut of_parts) };
        let over = if line { shapes.paint(later).map_or(&[][..], |(_, parts)| parts) } else { covers(shapes, index, later) };
        covering.extend_from_slice(over);
        if let Some(columns) = &mut columns {
            columns.painted.extend_from_slice(over);
        }
        let parts = split_of(shapes, later, WIDE * reach.along, split, meter)?;
        wide.extend(parts.wide);
        narrow.extend(parts.narrow);
        lines.extend(parts.lines);
        columns.map_or(&mut open, |columns| &mut columns.grown).extend(parts.open);
    }
    let mut columns = [of_parts, of_lines];
    // Every shape that comes near it is in one of the 5, and the areas and parts among them in `covering` too.
    if wide.is_empty() && narrow.is_empty() && open.is_empty() && lines.is_empty() && columns.iter().all(|columns| columns.grown.is_empty()) {
        return Ok(Some(Found::apart(area)));
    }
    // Only what lies near the area can change where it is cut away and what it reaches under, so the shapes
    // beside it are taken within its window (`REQ-AUTO-205`): it is cut away up to an overlap inside their
    // edges, reaches up to an overlap beyond its own and on under them by as much again, and each region
    // that comes of them is right up to an overlap inside the window's edge.
    let window = reach.window(&bounds);
    let covering = windowed(covering, &window, meter)?;
    let (wide, narrow) = (windowed(wide, &window, meter)?, windowed(narrow, &window, meter)?);
    let (open, lines) = (windowed(open, &window, meter)?, windowed(lines, &window, meter)?);
    for columns in &mut columns {
        columns.painted = windowed(std::mem::take(&mut columns.painted), &window, meter)?;
        columns.grown = windowed(std::mem::take(&mut columns.grown), &window, meter)?;
    }
    // What the shapes sewn after it leave of it uncovered: none, and it sews nothing.
    let covered = joined(union([covering.as_slice()], meter))?;
    let uncovered = joined(difference(&area, &covered, meter))?;
    if no_area(area_of(&uncovered)) {
        return Ok(None);
    }
    let (wide, narrow, open) =
        (joined(union([wide.as_slice()], meter))?, joined(union([narrow.as_slice()], meter))?, joined(union([open.as_slice()], meter))?);
    let lines = joined(union([lines.as_slice()], meter))?;
    for columns in &mut columns {
        columns.grown = joined(union([columns.grown.as_slice()], meter))?;
    }
    // Cut away the overlap inside their edges, but for its parts they cover whole, which only they sew. What
    // is left holds what they leave uncovered. An area sewn after it may still hold a line's part, which it
    // gives up to this one ([`parted`]): its edge is taken where the line's part ends.
    let apart = if lines.is_empty() { covered } else { joined(difference(&covered, &lines, meter))? };
    let mut cut_zone = joined(buffered(&apart, -reach.along, meter))?;
    // Under a part's satin column, or a line's, it is cut away deeper, up to its reach under the column inside the edge of
    // what covers it: that edge, not the column's own, where an area sewn after it meets the column.
    for Columns { reach, painted, .. } in columns.iter().filter(|columns| !columns.painted.is_empty()) {
        let painted = joined(union([painted.as_slice()], meter))?;
        // Its parts may overlap those of the rest: all that is done with them is to take them away.
        cut_zone.extend(joined(intersection(&joined(buffered(&apart, -reach, meter))?, &painted, meter))?);
    }
    let left = attached(joined(difference(&area, &cut_zone, meter))?, &uncovered, meter)?;
    let cut = !no_area(area_of(&area) - area_of(&left));
    // Reaching under the shapes sewn after it from where it touches them, outside what was cut away: its
    // reach under their wide parts, and less under their narrow ones.
    let set_apart = columns.iter().map(|columns| columns.grown.as_slice());
    let covers = joined(union([wide.as_slice(), narrow.as_slice(), open.as_slice()].into_iter().chain(set_apart), meter))?;
    let met = if lines.is_empty() { Cow::Borrowed(&covers) } else { Cow::Owned(joined(union([covers.as_slice(), lines.as_slice()], meter))?) };
    let contact = joined(intersection(&area, &met, meter))?;
    // Across a line's part, whose thread doesn't cover it, and on under the shapes beyond it from where it
    // meets them there: its overlap with them is then whole, whatever the line's width. A shape beyond the
    // line lies outside the line's part. What an area sewn after this one already sews of the part is no
    // such shape, and neither is the part itself where a column sews along it too: the area would reach
    // across the part and then as far again. So the shapes are taken without the part, and grown to meet it
    // again.
    //
    // Growing a region is most of an area's work here, and a design of many areas does it for each. So
    // nothing is grown to meet shapes that aren't there: an area with no line's part beside it goes across
    // none, and one with no wide part, narrow part or column beside it reaches under none of that kind.
    let across = if lines.is_empty() { Vec::new() } else { joined(intersection(&joined(buffered(&contact, reach.along, meter))?, &lines, meter))? };
    let beyond = if across.is_empty() {
        Vec::new()
    } else {
        // Only the shapes' parts whose growth reaches the line's part are grown ([`buffered_near`]), and only
        // within the window round what it crosses.
        let crossed = envelope(&across).map_or(window, |crossed| beyond(&crossed));
        let (covers, lines) = (windowed(covers.clone(), &crossed, meter)?, windowed(lines.clone(), &crossed, meter)?);
        let outside = joined(buffered_near(&joined(difference(&covers, &lines, meter))?, 2.0 * TOUCHING, &across, meter))?;
        joined(intersection(&across, &outside, meter))?
    };
    let from = if beyond.is_empty() { contact } else { joined(union([contact.as_slice(), beyond.as_slice()], meter))? };
    // Each kind of shape is reached under from what lies within its reach of it: within its window.
    let from_near = |to: &[Polygon], by: f64, meter: &mut Meter| windowed(from.clone(), &envelope(to).map_or(window, |to| within(&to, by)), meter);
    let under_wide =
        if wide.is_empty() { Vec::new() } else { joined(intersection(&reach.grown(&from_near(&wide, reach.along, meter)?, meter)?, &wide, meter))? };
    let under_narrow = if narrow.is_empty() {
        Vec::new()
    } else {
        joined(intersection(&reach.narrow().grown(&from_near(&narrow, reach.along, meter)?, meter)?, &narrow, meter))?
    };
    let under_open = if open.is_empty() {
        Vec::new()
    } else {
        joined(intersection(&joined(buffered(&from_near(&open, reach.along, meter)?, reach.along, meter))?, &open, meter))?
    };
    let mut under_columns = Vec::new();
    for Columns { reach, grown, .. } in columns.iter().filter(|columns| !columns.grown.is_empty()) {
        under_columns.push(joined(intersection(&joined(buffered(&from_near(grown, *reach, meter)?, *reach, meter))?, grown, meter))?);
    }
    let under_all = [across.as_slice(), under_wide.as_slice(), under_narrow.as_slice(), under_open.as_slice()];
    let reached = joined(union(under_all.into_iter().chain(under_columns.iter().map(Vec::as_slice)), meter))?;
    let under = joined(difference(&reached, &[area.as_slice(), cut_zone.as_slice()].concat(), meter))?;
    let parts =
        if no_area(area_of(&under)) { left.clone() } else { attached(joined(union([left.as_slice(), under.as_slice()], meter))?, &left, meter)? };
    let reaching = !no_area(area_of(&parts) - area_of(&left));
    let parts = if reaching { parts } else { left };
    let rim = Rim { under: joined(difference(&parts, &uncovered, meter))?, shown: uncovered };
    Ok(Some(Found { parts, reaching, cut, rim: Some(rim) }))
}

/// How many overlaps round an area its window reaches, past its bounds ([`beside`]): it is cut away up to an
/// overlap inside the shapes beside it, and reaches up to 2 beyond its edge.
const WINDOW_OVERLAPS: f64 = 3.0;

/// How many times [`TOUCHING`] a window reaches further, for the shapes grown to meet the area by as much,
/// and for those grown again beyond a line's part.
const WINDOW_TOUCHING: f64 = 4.0;

/// How far inside its window's edge, at the least, a step keeps what it finds, in millimetres: a region
/// clipped to the window is right there, though a cut edge may lie a grid cell apart (`REQ-AUTO-206`).
pub(super) const SLACK: f64 = 0.5;

/// The window round what an area crosses of a line's part, whose bounds are `crossed`, which the shapes
/// beyond the line's part are taken within: they are grown by twice [`TOUCHING`] to meet it.
fn beyond(crossed: &Envelope) -> Envelope {
    around(crossed, WINDOW_TOUCHING * TOUCHING + SLACK)
}

/// The window round a kind of shape whose bounds are `to`, which an area reaching `by` under it reaches
/// from.
fn within(to: &Envelope, by: f64) -> Envelope {
    around(to, by + SLACK)
}

/// `bounds` grown by `by` on every side: the window of a step that keeps only what lies within `by` of them.
pub(super) fn around(bounds: &Envelope, by: f64) -> Envelope {
    Envelope { min_x: bounds.min_x - by, min_y: bounds.min_y - by, max_x: bounds.max_x + by, max_y: bounds.max_y + by }
}

/// The parts of `parts` that overlap `of`, which lies within them and has an area: with 1 part, that one.
fn attached(parts: Vec<Polygon>, of: &[Polygon], meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    if parts.len() == 1 {
        return Ok(parts);
    }
    let mut kept = Vec::with_capacity(parts.len());
    for part in parts {
        if !no_area(area_of(&joined(intersection(std::slice::from_ref(&part), of, meter))?)) {
            kept.push(part);
        }
    }
    Ok(kept)
}

/// `SC-I0904` for the areas that reach under the shapes sewn after them, by the overlaps in `reaching`, and
/// the areas cut away under the areas sewn after them, by the overlaps in `cut`; `None` when there are
/// neither.
fn counted(reaching: &[f64], cut: &[f64], columns: &[f64]) -> Option<Diagnostic> {
    let reach = match reaching {
        [] => None,
        [one] => Some(format!("1 area reaches {} mm under the shapes sewn after it that it touches.", mm(*one))),
        many => Some(format!("{} areas reach {} mm under the shapes sewn after them that they touch.", many.len(), spread(many))),
    };
    let cut = match cut {
        [] => None,
        [one] => Some(format!("1 area is cut away under the areas sewn after it, {} mm inside their edges.", mm(*one))),
        many => Some(format!("{} areas are cut away under the areas sewn after them, {} mm inside their edges.", many.len(), spread(many))),
    };
    let columns = match columns {
        [] => None,
        [one] => Some(format!("1 satin column sews {} mm past a rail, under the shape sewn after it there.", mm(*one))),
        many => Some(format!("{} satin columns sew {} mm past a rail, under the shapes sewn after them there.", many.len(), spread(many))),
    };
    let message = [reach, cut, columns].into_iter().flatten().collect::<Vec<_>>().join(" ");
    (!message.is_empty()).then(|| Diagnostic::new(Code::AutoUnder, message))
}

/// The overlaps `overlaps`, at least one, as a message gives them in millimetres: the one they share, or the
/// least to the most.
fn spread(overlaps: &[f64]) -> String {
    let least = overlaps.iter().copied().fold(f64::INFINITY, f64::min);
    let most = overlaps.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (least, most) = (mm(least), mm(most));
    if least == most { least } else { format!("{least} to {most}") }
}

mod near;

pub(crate) use near::Thick;
use near::nearer;

#[cfg(test)]
mod tests;
