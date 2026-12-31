//! The engine's input: a design, independent of the host it came from.
//!
//! Hosts (the SVG adapter, the VectorCraft adapter) translate their documents into a [`Design`]: elements
//! in paint order, each with its geometry in millimetres (y down), a thread and its parameters. The
//! engine never sees a host document, so every host gets the same stitches for the same design
//! (`docs/src/design/data-model.md`).
//!
//! Geometry stays exact here: lines and Bézier curves with their control points, already transformed
//! into millimetres. Flattening to stitches is the generators' job, with the tolerance their parameters
//! give, and a fill's region is normalized into polygons with holes ([`crate::normalize::region`]).

use std::collections::BTreeSet;
use std::sync::Arc;

use stitchcraft_core::units::MACHINE_LIMIT;
use stitchcraft_core::{Code, Diagnostic, ElementId, Mm, Point, Rect};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::{Rgb, Thread};

use crate::patch::Patch;

use crate::auto::Held;

pub mod mark;
mod scaled;
mod turn;

use mark::Mark;
pub use turn::Turn;

/// How far from the design's origin geometry may lie, in millimetres: the reach of machine-file
/// coordinates (10 m), beyond which no position can be written.
pub const WORKING_LIMIT_MM: f64 = MACHINE_LIMIT as f64 / 10.0;

/// Whether `p` lies within [`WORKING_LIMIT_MM`] of the origin along each axis, where every point of a design
/// lies ([`Design::new`]).
pub fn within_working_limit(p: Point) -> bool {
    p.x().abs() <= WORKING_LIMIT_MM && p.y().abs() <= WORKING_LIMIT_MM
}

/// One piece of a subpath, from where the previous piece ended. Points are the control points and the
/// end point, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    /// A straight line to the point.
    Line(Point),
    /// A quadratic Bézier curve: control point, end point.
    Quad(Point, Point),
    /// A cubic Bézier curve: first control point, second control point, end point.
    Cubic(Point, Point, Point),
}

impl Segment {
    /// Where the segment ends.
    pub const fn end(self) -> Point {
        match self {
            Segment::Line(end) | Segment::Quad(_, end) | Segment::Cubic(_, _, end) => end,
        }
    }

    /// Its control points and end point, in order.
    pub fn points(self) -> impl Iterator<Item = Point> {
        let (a, b, c) = match self {
            Segment::Line(end) => (None, None, end),
            Segment::Quad(control, end) => (Some(control), None, end),
            Segment::Cubic(first, second, end) => (Some(first), Some(second), end),
        };
        a.into_iter().chain(b).chain(std::iter::once(c))
    }
}

/// A connected run of segments from `start`; a closed subpath returns to `start` at its end.
#[derive(Clone, Debug, PartialEq)]
pub struct Subpath {
    /// Where it starts.
    pub start: Point,
    /// Its segments, in order.
    pub segments: Vec<Segment>,
    /// Whether it closes back to `start`.
    pub closed: bool,
}

/// One or more subpaths: an outline to stitch along, or the boundary of an area to fill.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    /// The subpaths, in drawing order.
    pub subpaths: Vec<Subpath>,
}

impl Path {
    /// Every point that defines the path: starts, control points and end points. The curves lie within
    /// their control points' hull, so these bound the path.
    pub fn points(&self) -> impl Iterator<Item = Point> + '_ {
        self.subpaths.iter().flat_map(|s| std::iter::once(s.start).chain(s.segments.iter().flat_map(|seg| seg.points())))
    }

    /// The same path, each of its points moved by `f`, or `f`'s error, as [`Hints::map`] moves positions: a
    /// design moved ([`Design::moved`]), or a test sheet's clone of a fill.
    pub fn map<E>(&self, f: impl Fn(Point) -> Result<Point, E>) -> Result<Path, E> {
        let segment = |segment: &Segment| -> Result<Segment, E> {
            Ok(match *segment {
                Segment::Line(end) => Segment::Line(f(end)?),
                Segment::Quad(control, end) => Segment::Quad(f(control)?, f(end)?),
                Segment::Cubic(first, second, end) => Segment::Cubic(f(first)?, f(second)?, f(end)?),
            })
        };
        let subpaths = self.subpaths.iter().map(|subpath| {
            Ok(Subpath {
                start: f(subpath.start)?,
                segments: subpath.segments.iter().map(segment).collect::<Result<_, E>>()?,
                closed: subpath.closed,
            })
        });
        Ok(Path { subpaths: subpaths.collect::<Result<_, E>>()? })
    }
}

/// Which parts of a self-overlapping outline are inside an area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FillRule {
    /// Inside where the outline winds around a point a non-zero number of times (SVG's default).
    #[default]
    NonZero,
    /// Inside where a ray from a point crosses the outline an odd number of times.
    EvenOdd,
}

/// How a stroke turns its corners, as Ink/Stitch reads `stroke-linejoin` and `stroke-miterlimit`
/// (`REQ-SVG-004`). A satin column drawn as one path turns its rails' corners so.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Join {
    /// A sharp corner, cut square where its point would lie farther from the path than `limit` times half
    /// the stroke's width: 4 when the join is `miter` and no limit is set, as SVG says, and 5 when the
    /// join is not set at all, as Ink/Stitch reads it.
    Miter {
        /// How far the point may reach, in half widths; at least 1.
        limit: f64,
    },
    /// A rounded corner.
    Round,
    /// A corner cut square.
    Bevel,
}

impl Join {
    /// The join of a stroke whose `stroke-linejoin` is not set, or names a join Ink/Stitch does not: a
    /// miter limited at 5.
    pub const UNSET: Join = Join::Miter { limit: 5.0 };
}

/// How a stroke ends where an open subpath ends, as SVG's `stroke-linecap` and VectorCraft's cap say. Ink/Stitch
/// sews no cap, and neither does StitchCraft, except on a stroke it digitizes automatically
/// (`docs/src/design/image-to-embroidery.md`), whose stitches cover the line as it is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cap {
    /// Ends square at the path's end: SVG's initial cap.
    #[default]
    Butt,
    /// A half disc past the path's end, half the stroke's width across.
    Round,
    /// Ends square half the stroke's width past the path's end.
    Square,
}

/// What an element is, geometrically.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// An outline stitched along: running stitch and the other stroke methods.
    Stroke {
        /// The outline.
        path: Path,
        /// The stroke's width, as the transforms scale it: how wide a satin column drawn as one path is.
        width: Mm,
        /// How the stroke turns its corners.
        join: Join,
        /// How the stroke ends where an open subpath ends.
        cap: Cap,
    },
    /// An area to fill, bounded by `path` under `rule`.
    Fill {
        /// The boundary.
        path: Path,
        /// Which parts are inside.
        rule: FillRule,
        /// The linear gradient it is painted with, since M10.12: the colours a linear gradient fill sews.
        /// `None` for a fill of one colour, the element's thread's.
        gradient: Option<Gradient>,
    },
}

/// A linear gradient a fill is painted with, as its host draws it, in the design's millimetres (M10.12): the
/// way its colours lie, which a linear gradient fill sews in threads of their own
/// (`docs/src/design/algorithms/gradient.md`). Its host places it with every transform applied, so it moves
/// with the fill's path.
#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    /// Where its stops' offsets start, at 0.
    pub start: Point,
    /// Where they end, at 1. A gradient whose end is its start has no way of its own.
    pub end: Point,
    /// Its stops, in order: 2 or more, their offsets from 0 to 1, each at or after the one before.
    pub stops: Vec<GradientStop>,
}

/// One stop of a [`Gradient`]: where its colour lies, the colour, and how opaque it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientStop {
    /// How far from the gradient's start towards its end, from 0 to 1.
    pub offset: f64,
    /// Its colour.
    pub colour: Rgb,
    /// How opaque it is, from 0 to 1. A stop of 0 is transparent, and a gradient fill leaves its rows out.
    pub opacity: f64,
}

impl Gradient {
    /// Whether its stops are as [`Gradient::stops`] says: 2 or more, their offsets and opacities numbers from
    /// 0 to 1, each offset at or after the one before.
    pub fn is_ordered(&self) -> bool {
        let unit = |value: f64| (0.0..=1.0).contains(&value);
        self.stops.len() >= 2
            && self.stops.iter().all(|stop| unit(stop.offset) && unit(stop.opacity))
            && self.stops.windows(2).all(|pair| pair.first().map(|s| s.offset) <= pair.get(1).map(|s| s.offset))
    }

    /// The same gradient, its start and end moved by `f`, or `f`'s error, as [`Hints::map`] moves hints.
    pub fn map<E>(&self, f: impl Fn(Point) -> Result<Point, E>) -> Result<Gradient, E> {
        Ok(Gradient { start: f(self.start)?, end: f(self.end)?, stops: self.stops.clone() })
    }
}

impl Shape {
    /// A stroke along `path` whose style says nothing: 1 SVG user unit wide, SVG's initial width, with the
    /// join of a stroke that sets none and SVG's initial cap.
    pub fn stroke(path: Path) -> Shape {
        Shape::Stroke { path, width: Mm::SVG_PX, join: Join::UNSET, cap: Cap::Butt }
    }

    /// The geometry, whichever kind of shape this is.
    pub fn path(&self) -> &Path {
        match self {
            Shape::Stroke { path, .. } | Shape::Fill { path, .. } => path,
        }
    }

    /// The same shape, each point of its path and gradient moved by `f`, or `f`'s error.
    pub(crate) fn map<E>(&self, f: impl Fn(Point) -> Result<Point, E>) -> Result<Shape, E> {
        Ok(match self {
            Shape::Stroke { path, width, join, cap } => Shape::Stroke { path: path.map(&f)?, width: *width, join: *join, cap: *cap },
            Shape::Fill { path, rule, gradient } => {
                Shape::Fill { path: path.map(&f)?, rule: *rule, gradient: gradient.as_ref().map(|gradient| gradient.map(&f)).transpose()? }
            }
        })
    }
}

/// One object of the design, stitched as a unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// The host's stable id (`svg:path7:fill`).
    pub id: ElementId,
    /// The name the user gave it, if any.
    pub name: Option<String>,
    /// Its geometry.
    pub shape: Shape,
    /// The thread it is sewn with.
    pub thread: Thread,
    /// Its embroidery parameters, as the host stores them.
    pub params: ParamSet,
    /// Whether StitchCraft chooses its stitches, by its width ([`crate::auto`]): a shape without settings,
    /// read with `--auto`. Its `params` then choose no stitch type; those that every stitch type shares, such
    /// as the trim after it that an Ink/Stitch command asks for, still apply.
    pub automatic: bool,
    /// Whether it is lettering, and whose (`REQ-AUTO-119`, `REQ-AUTO-124`): `None` for every other element. No
    /// file says so: the passes that set lettering mark the elements they place.
    pub lettered: Option<Lettered>,
    /// Where it starts and ends, and the point it aims at, when the design gives them (`REQ-GEN-001`).
    pub hints: Hints,
    /// The areas it is cut to: it sews only what lies inside every one (`REQ-GEN-005`). None cuts nothing.
    pub clips: Vec<Clip>,
}

impl Element {
    /// The same element, each point of its shape, its hints and its clips moved by `f`, and a glyph's frame's
    /// origin, or `f`'s error.
    pub(crate) fn map<E>(&self, f: impl Fn(Point) -> Result<Point, E>) -> Result<Element, E> {
        let shapes =
            |clip: &Clip| clip.shapes.iter().map(|shape| Ok(ClipShape { path: shape.path.map(&f)?, rule: shape.rule })).collect::<Result<_, E>>();
        let clips = self.clips.iter().map(|clip| Ok(Clip { shapes: shapes(clip)? })).collect::<Result<_, E>>()?;
        // A glyph's outline is in its frame, which moves with its origin.
        let lettered = match &self.lettered {
            Some(Lettered::Glyph(frame)) => Some(Lettered::Glyph(Frame { origin: f(frame.origin)?, ..frame.clone() })),
            other => other.clone(),
        };
        Ok(Element { shape: self.shape.map(&f)?, hints: self.hints.map(&f)?, clips, lettered, ..self.clone() })
    }
}

/// Whose lettering an element is ([`Element::lettered`]). Both sew by their font's settings. Planning
/// measures a design that has either for its thickness (`SC-W0913`), and the cap at the end of planning
/// takes thread only from lettering that automatic digitizing placed (`docs/src/design/image-to-embroidery.md`
/// › The cap and lettering).
#[derive(Clone, Debug, PartialEq)]
pub enum Lettered {
    /// Set in a font as a person asked: planning changes nothing of it.
    Set,
    /// Placed by automatic digitizing, for the text a marker names in a picture or a text object it letters:
    /// in the reach of the last pass and the cap, as the shapes digitizing made are.
    Digitized,
    /// A glyph of a font file, an automatic element that lettering set (M15.3): digitized by the rules with no
    /// part a speck and no glyph the background, its refused parts cut at their corners, and sewn in the
    /// order it was set in, the text's reading order (`docs/src/design/fonts.md` › Glyphs digitized). Each
    /// distinct glyph is digitized once, alone, in its frame, and every glyph sews its stitches moved there,
    /// so that a glyph sews the same wherever it stands (M15.15, `REQ-FONT-047`).
    Glyph(Frame),
}

/// Where a glyph of a font file stands in the design ([`Lettered::Glyph`]): its own millimetres, whose
/// origin is the pen point lettering places the glyph from, on its baseline, and whose x runs along its
/// baseline, with y down, as the design's. It carries the glyph's outline there, as lettering made it before
/// placing it: the glyph is digitized and sewn from that outline in its frame, and its stitches are moved
/// into the design from there (`docs/src/design/fonts.md` › A glyph sews the same wherever it stands).
/// Instances of a glyph can share their outline.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// Its origin in the design.
    origin: Point,
    /// The direction its x runs in the design, of length 1.
    along: [f64; 2],
    /// The glyph's outline in the frame.
    outline: Arc<Path>,
    /// How far along its x the glyph moves the pen before kerning, when lettering knows it.
    advance: Option<f64>,
    /// Its place in the text it is set in, counted from 0 for the text's first glyph, and the text's capitals'
    /// height in millimetres, when lettering gave them (`REQ-FONT-060`).
    text: Option<(usize, f64)>,
    /// How the strokes of its text sew, once automatic digitizing has measured the text (`REQ-FONT-060`).
    strokes: Option<crate::auto::letters::Strokes>,
}

impl Frame {
    /// The frame of a glyph with `outline`, set on a straight line, its baseline along the design's x, at
    /// `origin`.
    pub const fn at(origin: Point, outline: Arc<Path>) -> Frame {
        Frame { origin, along: [1.0, 0.0], outline, advance: None, text: None, strokes: None }
    }

    /// The frame of a glyph with `outline` at `origin`, whose x runs in the direction `along`, as a glyph set
    /// along a path turns: `None` when `along` has no direction.
    pub fn new(origin: Point, along: [f64; 2], outline: Arc<Path>) -> Option<Frame> {
        let [dx, dy] = along;
        let length = stitchcraft_core::math::hypot(dx, dy);
        (length > 0.0 && length.is_finite()).then_some(Frame {
            origin,
            along: [dx / length, dy / length],
            outline,
            advance: None,
            text: None,
            strokes: None,
        })
    }

    /// Its origin in the design: the glyph's pen point.
    pub const fn origin(&self) -> Point {
        self.origin
    }

    /// The direction its x runs in the design, of length 1.
    pub const fn along(&self) -> [f64; 2] {
        self.along
    }

    /// The glyph's outline in the frame, as lettering made it.
    pub fn outline(&self) -> &Arc<Path> {
        &self.outline
    }

    /// The frame with the glyph's `advance`: how far along the frame's x it moves the pen, before kerning, as
    /// its font gives it. Where the outline reaches left of the origin or right of the advance, a neighbour's
    /// thread can lie: routing inside the glyph adds none there (M15.8). An advance that is no number, or
    /// below 0, is not taken.
    #[must_use]
    pub fn with_advance(self, advance: f64) -> Frame {
        Frame { advance: (advance.is_finite() && advance >= 0.0).then_some(advance).or(self.advance), ..self }
    }

    /// How far along the frame's x the glyph moves the pen before kerning, when lettering gave it.
    pub const fn advance(&self) -> Option<f64> {
        self.advance
    }

    /// The frame of the `at`th glyph of a text, counted from 0, whose capitals are `height` millimetres tall.
    /// Automatic digitizing sews the strokes of a text alike: all of them as satin columns, or all as runs
    /// (`REQ-FONT-060`). A height that is no number, or not above 0, is not taken, and the frame stays as it was.
    #[must_use]
    pub fn with_text(self, at: usize, height: f64) -> Frame {
        Frame { text: (height.is_finite() && height > 0.0).then_some((at, height)).or(self.text), ..self }
    }

    /// The glyph's place in its text, counted from 0, and the text's capitals' height in millimetres, when
    /// lettering gave them.
    pub const fn text(&self) -> Option<(usize, f64)> {
        self.text
    }

    /// The frame with the strokes of its text sewn as `strokes` says.
    pub(crate) fn with_strokes(self, strokes: crate::auto::letters::Strokes) -> Frame {
        Frame { strokes: Some(strokes), ..self }
    }

    /// How the strokes of the glyph's text sew, once measured.
    pub(crate) const fn strokes(&self) -> Option<crate::auto::letters::Strokes> {
        self.strokes
    }

    /// The point `local` of the frame, in the design. A frame and the points it places lie within the
    /// working limit ([`within_working_limit`]), as the glyphs of a design do, so every point it gives is a
    /// number: one that wouldn't be stays at the origin.
    pub fn place(&self, local: Point) -> Point {
        let ([ax, ay], (x, y)) = (self.along, (local.x(), local.y()));
        // y runs a quarter turn from x, down where x runs right; a frame along the design's x moves by the origin only.
        Point::new(self.origin.x() + x * ax - y * ay, self.origin.y() + x * ay + y * ax).unwrap_or(self.origin)
    }

    /// The point `placed` of the design, in the frame: the inverse of [`Frame::place`], within the same
    /// limits.
    pub fn local(&self, placed: Point) -> Point {
        let ([ax, ay], (dx, dy)) = (self.along, (placed.x() - self.origin.x(), placed.y() - self.origin.y()));
        Point::new(dx * ax + dy * ay, dy * ax - dx * ay).unwrap_or_default()
    }
}

/// An area an element is cut to, as an SVG file's clip path or a VectorCraft document's clipping object cuts
/// what it holds: the areas of its shapes together, in the design's millimetres. A fill sews the part of its
/// area inside it, a stroke the pieces of its lines inside it, and a satin column is sewn whole
/// (`REQ-GEN-005`). With no shapes, it has no area, and leaves nothing of what it cuts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clip {
    /// The shapes whose areas, together, it is: a clip path's children. They are shared, so that every
    /// element a clip cuts holds the clip without a copy of its shapes: a clip group of many objects holds
    /// its clipping object's paths once.
    pub shapes: Arc<[ClipShape]>,
}

/// One shape of a [`Clip`]: the region `path` bounds by `rule`, as a fill's ([`crate::normalize::region`]).
#[derive(Clone, Debug, PartialEq)]
pub struct ClipShape {
    /// Its outline.
    pub path: Path,
    /// Which parts of its outline are inside it.
    pub rule: FillRule,
}

impl Clip {
    /// The clip of one shape: the region `path` bounds by `rule`.
    pub fn of(path: Path, rule: FillRule) -> Clip {
        Clip { shapes: Arc::new([ClipShape { path, rule }]) }
    }

    /// The points of its shapes' outlines.
    pub fn points(&self) -> impl Iterator<Item = Point> + '_ {
        self.shapes.iter().flat_map(|shape| shape.path.points())
    }
}

/// Where an element starts and ends, the point it aims at and the lines that guide it, as a design gives
/// them: Ink/Stitch's `starting_point`, `ending_point` and `target_point` commands and its guide-line and
/// anchor-line markers, or a VectorCraft document's `stitch:start`, `stitch:end`, `stitch:target`,
/// `stitch:guide` and `stitch:anchor` markers. Each is in the design's millimetres, and need not lie on the
/// element. A start or end position takes the place of the needle before the element, or of what the
/// element after it offers, for the stitch types that use them (`REQ-GEN-001`, [`crate::generate`]). A
/// circular fill's spirals turn round its target point (`REQ-FILL-CIR-008`), and a ripple stitch's lines
/// shrink towards it (`REQ-RIP-002`). A ripple stitch's copies follow its guide line, set across it as its
/// anchor line says (`REQ-RIP-012` to `REQ-RIP-014`). A guided fill's rows follow its guide line, and those
/// that close start where its anchor line crosses them (`REQ-FILL-GDD-012`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hints {
    /// Where it starts.
    pub start: Option<Point>,
    /// Where it ends.
    pub end: Option<Point>,
    /// The point it aims at.
    pub target: Option<Point>,
    /// The line its copies follow.
    pub guide: Option<Guide>,
    /// The anchor line, as the design draws it, every subpath of it. The start and the end of its first
    /// subpath say where a ripple stitch's copy's ends lie between a satin guide's rails
    /// ([`Hints::anchor_ends`]), and a guided fill's closed rows start where any of it crosses them.
    pub anchor: Option<Path>,
}

impl Hints {
    /// Each point it has: its positions, and its guide line's and its anchor line's points.
    pub fn points(&self) -> impl Iterator<Item = Point> + '_ {
        let guide = self.guide.iter().flat_map(|guide| guide.path.points());
        [self.start, self.end, self.target].into_iter().flatten().chain(guide).chain(self.anchor.iter().flat_map(Path::points))
    }

    /// The start and the end of its anchor line's first subpath, which is its start again where it closes:
    /// what a ripple stitch reads of it. `None` without an anchor line, or with one of no subpath.
    pub fn anchor_ends(&self) -> Option<[Point; 2]> {
        let first = self.anchor.as_ref()?.subpaths.first()?;
        let end = if first.closed { first.start } else { first.segments.last().map_or(first.start, |segment| segment.end()) };
        Some([first.start, end])
    }

    /// The same hints, each point moved by `f`, or `f`'s error.
    pub fn map<E>(&self, f: impl Fn(Point) -> Result<Point, E>) -> Result<Hints, E> {
        let guide = match &self.guide {
            Some(guide) => Some(Guide { path: guide.path.map(&f)?, ..guide.clone() }),
            None => None,
        };
        let anchor = match &self.anchor {
            Some(anchor) => Some(anchor.map(&f)?),
            None => None,
        };
        Ok(Hints {
            start: self.start.map(&f).transpose()?,
            end: self.end.map(&f).transpose()?,
            target: self.target.map(&f).transpose()?,
            guide,
            anchor,
        })
    }
}

/// A guide line, as a design draws it: Ink/Stitch's guide-line marker on a shape grouped with the element, or a
/// VectorCraft document's `stitch:guide` marker. It is never stitched itself. A ripple stitch's copies follow
/// it (`REQ-RIP-012`), or lie between its rails when it is a satin column or has several subpaths
/// (`REQ-RIP-013`).
#[derive(Clone, Debug, PartialEq)]
pub struct Guide {
    /// Its path, in millimetres.
    pub path: Path,
    /// Its stroke's width, which gives a satin column drawn as one path its rails.
    pub width: Mm,
    /// How its stroke turns its corners, for the same rails.
    pub join: Join,
    /// Its own settings, as the design gives them: whether it is a satin column (`satin_column`), how its
    /// rails are read, and its `stroke_method`, whose manual stitch makes its nodes its points.
    pub params: ParamSet,
}

/// What a host is asked when it reads a document into a design, the same for every host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    /// Whether each shape without settings is an [automatic](Element::automatic) element (`--auto`).
    pub auto: bool,
    /// Whether a shape without settings that a start or an end marker is grouped with sews as drawn, from
    /// where its markers say, though `auto` is on: a VectorCraft document read by default, where such a
    /// marker sets its shape by hand (`REQ-AUTO-166`). With `--auto` it is off, and the marker is unused.
    pub marked_as_drawn: bool,
    /// Whether the design sews every element in the order automatic digitizing chooses
    /// ([`Design::sort_colours`], `--sort-colours`), which the reader passes on to it.
    pub sort_colours: bool,
}

/// Settings for the whole design. Ink/Stitch keeps them in the document. The SVG adapter reads the
/// collapse length, the shortest stitch, the narrowest satin stroke and the turn on export from the file's
/// metadata, and the origin and stop position from Ink/Stitch's `origin` and `stop_position` commands; the
/// VectorCraft adapter reads those from objects named `stitch:origin` and `stitch:stop-position`, and the
/// rest from what the Design Settings filter keeps with the document.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DesignSettings {
    /// Moves between groups of the same thread no longer than this are sewn on rather than jumped, for
    /// elements that set no `min_jump_stitch_length_mm` (Ink/Stitch's `collapse_len_mm`).
    pub collapse_len: Mm,
    /// The design's shortest stitch, for elements that set no `min_stitch_length_mm` (Ink/Stitch's
    /// `min_stitch_len_mm`); the machine's is used when it is longer.
    pub min_stitch_len: Option<Mm>,
    /// The point that goes to the hoop's centre (Ink/Stitch's origin command); without one, the centre of
    /// the box around the stitches.
    pub origin: Option<Point>,
    /// Where the frame moves before each stop (Ink/Stitch's stop position command); without one, it stays.
    pub stop_position: Option<Point>,
    /// A satin column drawn as one path whose stroke is no wider than this is sewn as a stroke (Ink/Stitch's
    /// `min_satin_stroke_width_mm`).
    pub min_satin_stroke_width: Mm,
    /// How far the plan turns about the hoop's centre as it is written, once its origin is there
    /// (Ink/Stitch's `rotate_on_export`); none unless the design says.
    pub rotate_on_export: Turn,
    /// What the cap at the end of planning holds the elements set as digitizing's own to (`REQ-AUTO-143`):
    /// the limits of the design's thickness and the overlap of its areas, which Expand keeps from the
    /// automatic design's lowest automatic shape. `None` leaves them to that shape, or else to the Auto
    /// effect's defaults.
    pub cap: Option<Held>,
    /// Whether a basting line sews round the design first ([`crate::baste`]).
    pub basting: bool,
    /// The colour of the fabric it goes on, which automatic digitizing leaves unsewn wherever a picture has it ([`crate::auto::FABRIC_ALIKE`]).
    /// Without one every colour sews.
    pub fabric: Option<Rgb>,
}

impl DesignSettings {
    /// The collapse length a design has unless it says otherwise: 3 mm, as in Ink/Stitch.
    pub const COLLAPSE_LEN: Mm = Mm::from_tenths(30);
    /// The narrowest stroke a satin column drawn as one path is sewn across, unless the design says
    /// otherwise: 1 mm, as in Ink/Stitch.
    pub const MIN_SATIN_STROKE_WIDTH: Mm = Mm::from_tenths(10);
}

impl Default for DesignSettings {
    fn default() -> Self {
        DesignSettings {
            collapse_len: DesignSettings::COLLAPSE_LEN,
            min_stitch_len: None,
            origin: None,
            stop_position: None,
            min_satin_stroke_width: DesignSettings::MIN_SATIN_STROKE_WIDTH,
            rotate_on_export: Turn::NONE,
            cap: None,
            basting: false,
            fabric: None,
        }
    }
}

/// One of the lengths a design keeps for itself rather than for one element, which Ink/Stitch keeps in an
/// SVG file's metadata and StitchCraft's Design Settings filter with a VectorCraft document. The hosts read
/// them by [`SETTINGS`], and the filter's dialog shows them from it.
#[derive(Clone, Copy, Debug)]
pub struct Setting {
    /// Its name, Ink/Stitch's.
    pub name: &'static str,
    /// What a dialog calls it.
    pub label: &'static str,
    /// What it does, for people.
    pub help: &'static str,
    /// The longest a dialog takes, in millimetres, as for the element setting it stands in for. A host
    /// reads any length of 0 or more.
    pub max: f64,
    /// Its value in a design's settings: 0 for a shortest stitch the design leaves to the machine.
    get: fn(&DesignSettings) -> Mm,
    /// Sets it.
    set: fn(&mut DesignSettings, Mm),
}

impl Setting {
    /// The setting called `name`, if there is one.
    pub fn named(name: &str) -> Option<&'static Setting> {
        SETTINGS.iter().find(|setting| setting.name == name)
    }

    /// Its value in `settings`.
    pub fn get(&self, settings: &DesignSettings) -> Mm {
        (self.get)(settings)
    }

    /// Sets it in `settings` to `value`.
    pub fn set(&self, settings: &mut DesignSettings, value: Mm) {
        (self.set)(settings, value);
    }
}

/// The design settings a host reads, in Ink/Stitch's order.
pub const SETTINGS: [Setting; 3] = [
    Setting {
        name: "collapse_len_mm",
        label: "Shortest jump",
        help: "A move between 2 groups of stitches of one thread no longer than this is sewn straight on, without a jump, \
               for the elements that set no shortest jump of their own.",
        max: 20.0,
        get: |settings| settings.collapse_len,
        set: |settings, value| settings.collapse_len = value,
    },
    Setting {
        name: "min_stitch_len_mm",
        label: "Shortest stitch",
        help: "The shortest stitch, for the elements that set none of their own. The machine's is used when it is longer, \
               and 0 leaves it to the machine.",
        max: 10.0,
        get: |settings| settings.min_stitch_len.unwrap_or(Mm::ZERO),
        set: |settings, value| settings.min_stitch_len = (value.get() > 0.0).then_some(value),
    },
    Setting {
        name: "min_satin_stroke_width_mm",
        label: "Narrowest satin stroke",
        help: "A satin column drawn as one path whose stroke is no wider than this is sewn as a running stitch, as too \
               narrow to stitch across. Automatic digitizing runs a line this narrow too.",
        max: 10.0,
        get: |settings| settings.min_satin_stroke_width,
        set: |settings, value| settings.min_satin_stroke_width = value,
    },
];

/// A design: elements in the host's paint order, bottom first, which is the order they sew in unless
/// automatic digitizing chooses another (`crate::auto`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Design {
    elements: Vec<Element>,
    /// Settings for the whole design.
    pub settings: DesignSettings,
    /// Whether every element sews in the order automatic digitizing chooses for automatic elements, its
    /// elements with settings too (`--sort-colours`, `REQ-AUTO-011`): what overlaps keeps its paint order,
    /// and each thread then sews as long as it can. Without it, the elements with settings keep their
    /// order among themselves. [`Design::new`] leaves it off, and a reader sets it as its [`Reading`] asks.
    pub sort_colours: bool,
    /// The marks that keep the parts of automatic areas lying wholly inside them (`REQ-AUTO-104`), which are
    /// never sewn. [`Design::new`] leaves them empty, and a reader gives the ones it takes out of its
    /// elements ([`mark::taken_out`]).
    pub marks: Vec<Mark>,
    /// The guides whose lines the filled parts of automatic areas they cross follow (`REQ-AUTO-109`), which
    /// are never sewn, in paint order. [`Design::new`] leaves them empty, and a reader gives the ones it takes
    /// out of its elements ([`mark::taken_out`]).
    pub guides: Vec<Mark>,
    /// The border that makes it a patch (`REQ-PATCH-001`). [`Design::new`] leaves it out, and a host sets it as a person asks.
    pub patch: Option<Patch>,
}

impl Design {
    /// A design of `elements`, checked: every id is unique, every point (the settings' too) lies within
    /// [`WORKING_LIMIT_MM`] of the origin, no stroke is narrower than 0 or limits its miters below 1, and
    /// the settings' lengths are not negative. A failure is a bug in the host adapter that built it, so it
    /// is `SC-E0009`; adapters drop or correct what they cannot represent, with a diagnostic of their own.
    pub fn new(elements: Vec<Element>, settings: DesignSettings) -> Result<Design, Diagnostic> {
        let far = |p: Point| !within_working_limit(p);
        let mut ids = BTreeSet::new();
        for element in &elements {
            if !ids.insert(&element.id) {
                return Err(Diagnostic::new(Code::InternalCheckFailed, format!("Two elements of the design have the id `{}`.", element.id)));
            }
            let clips = element.clips.iter().flat_map(Clip::points);
            let gradient = match &element.shape {
                Shape::Fill { gradient: Some(gradient), .. } => Some(gradient),
                _ => None,
            };
            let painted = gradient.into_iter().flat_map(|gradient| [gradient.start, gradient.end]);
            if element.shape.path().points().chain(element.hints.points()).chain(clips).chain(painted).any(far) {
                return Err(Diagnostic::new(Code::InternalCheckFailed, format!("Element `{}` lies more than 10 m from the origin.", element.id))
                    .with_element(element.id.clone()));
            }
            if let Shape::Stroke { width, join, .. } = element.shape
                && (width.get() < 0.0 || matches!(join, Join::Miter { limit } if !(limit >= 1.0 && limit.is_finite())))
            {
                let message = format!("Element `{}` has a stroke narrower than 0, or a miter limit below 1.", element.id);
                return Err(Diagnostic::new(Code::InternalCheckFailed, message).with_element(element.id.clone()));
            }
            if gradient.is_some_and(|gradient| !gradient.is_ordered()) {
                let message = format!(
                    "Element `{}` has a gradient with fewer than 2 stops, or with an offset or an opacity outside 0 to 1 or before the stop \
                     before it.",
                    element.id
                );
                return Err(Diagnostic::new(Code::InternalCheckFailed, message).with_element(element.id.clone()));
            }
        }
        if settings.origin.into_iter().chain(settings.stop_position).any(far) {
            return Err(Diagnostic::new(Code::InternalCheckFailed, "The design's origin or stop position lies more than 10 m from the origin."));
        }
        if settings.collapse_len.get() < 0.0 || settings.min_stitch_len.is_some_and(|m| m.get() < 0.0) || settings.min_satin_stroke_width.get() < 0.0
        {
            let message = "The design's collapse length, shortest stitch or narrowest satin stroke is negative.";
            return Err(Diagnostic::new(Code::InternalCheckFailed, message));
        }
        Ok(Design { elements, settings, sort_colours: false, marks: Vec::new(), guides: Vec::new(), patch: None })
    }

    /// The design, its elements sewing in the order `reading` asks for: the design as it is, with
    /// [`Design::sort_colours`] as the reading says.
    pub fn read_as(self, reading: Reading) -> Design {
        Design { sort_colours: reading.sort_colours, ..self }
    }

    /// The design with each of `rules`, settings of automatic digitizing's rules by their keys, set on every
    /// [automatic](Element::automatic) element that doesn't set it itself: what a host's option for the whole
    /// design asks (`stitch plan --set`, `--style`). A shape's own setting stays, and so does every element
    /// with settings.
    pub fn automatic_with(mut self, rules: &[(String, String)]) -> Design {
        for element in self.elements.iter_mut().filter(|element| element.automatic) {
            for (key, value) in rules {
                if element.params.get(key).is_none() {
                    element.params.set(key.as_str(), value.as_str());
                }
            }
        }
        self
    }

    /// The design with `elements` in the place of its own, checked as [`Design::new`] checks them, keeping its
    /// settings, its sorting of colours, its marks and its guides: what a pass that replaces shapes gives back.
    pub fn with_elements(&self, elements: Vec<Element>) -> Result<Design, Diagnostic> {
        let (marks, guides) = (self.marks.clone(), self.guides.clone());
        Ok(Design { sort_colours: self.sort_colours, marks, guides, patch: self.patch.clone(), ..Design::new(elements, self.settings)? })
    }

    /// The elements, in the host's paint order.
    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    /// The smallest rectangle around every element's defining points, if there are any.
    pub fn bounds(&self) -> Option<Rect> {
        Rect::around(self.elements.iter().flat_map(|e| e.shape.path().points()))
    }

    /// The design moved by `by`, `[dx, dy]` in millimetres: every point of its elements, their hints,
    /// gradients and glyphs' frames, its marks, and its origin and stop position, as a host draws a design somewhere else (`REQ-VC-015`). `SC-E0009`, as from
    /// [`Design::new`], when a point would lie more than 10 m from the origin.
    pub fn moved(&self, [dx, dy]: [f64; 2]) -> Result<Design, Diagnostic> {
        let point = |p: Point| {
            Point::new(p.x() + dx, p.y() + dy).map_err(|e| {
                Diagnostic::new(Code::InternalCheckFailed, format!("The design moved by ({dx}, {dy}) mm has a point that is no number: {e}."))
            })
        };
        let elements = self.elements.iter().map(|element| element.map(point));
        let marked = |marks: &[Mark]| {
            marks.iter().map(|mark| Ok(Mark { id: mark.id.clone(), shape: mark.shape.map(point)? })).collect::<Result<_, Diagnostic>>()
        };
        let (marks, guides) = (marked(&self.marks)?, marked(&self.guides)?);
        let settings = DesignSettings {
            origin: self.settings.origin.map(point).transpose()?,
            stop_position: self.settings.stop_position.map(point).transpose()?,
            ..self.settings
        };
        Ok(Design {
            sort_colours: self.sort_colours,
            marks,
            guides,
            patch: self.patch.clone(),
            ..Design::new(elements.collect::<Result<_, Diagnostic>>()?, settings)?
        })
    }
}

#[cfg(test)]
mod tests {
    use stitchcraft_params::{Family, Kind, find_for};
    use stitchcraft_plan::Rgb;

    use super::*;
    use crate::patch::PatchShape;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    #[test]
    fn req_font_055_a_frame_takes_an_advance_that_is_a_number_at_or_above_0() {
        let frame = Frame::at(p(4.5, -7.25), std::sync::Arc::new(Path { subpaths: Vec::new() }));
        assert_eq!(frame.clone().with_advance(6.75).advance(), Some(6.75));
        assert_eq!(frame.clone().with_advance(0.0).advance(), Some(0.0));
        let set = frame.with_advance(6.75);
        assert_eq!(set.clone().with_advance(f64::INFINITY).advance(), Some(6.75), "no number");
        assert_eq!(set.clone().with_advance(f64::NAN).advance(), Some(6.75));
        assert_eq!(set.with_advance(-5.5).advance(), Some(6.75), "below 0");
    }

    #[test]
    fn req_font_060_a_frame_takes_a_text_s_height_that_is_a_number_above_0() {
        let frame = Frame::at(p(4.5, -7.25), std::sync::Arc::new(Path { subpaths: Vec::new() }));
        assert_eq!(frame.clone().with_text(3, 6.5).text(), Some((3, 6.5)));
        assert_eq!(frame.clone().with_text(0, 0.0).text(), None, "0");
        let set = frame.with_text(2, 8.25);
        assert_eq!(set.clone().with_text(4, 0.0).text(), Some((2, 8.25)), "0");
        assert_eq!(set.clone().with_text(4, -6.5).text(), Some((2, 8.25)), "below 0");
        assert_eq!(set.clone().with_text(4, f64::INFINITY).text(), Some((2, 8.25)), "no number");
        assert_eq!(set.clone().with_text(4, f64::NAN).text(), Some((2, 8.25)));
        assert_eq!(set.with_text(5, 0.25).text(), Some((5, 0.25)));
    }

    fn element(id: &str, path: Path) -> Element {
        Element {
            id: ElementId::new(id).unwrap(),
            name: None,
            shape: Shape::stroke(path),
            thread: Thread::new(Rgb::new(0, 0, 0)),
            params: ParamSet::new(),
            automatic: false,
            lettered: None,
            hints: Default::default(),
            clips: Vec::new(),
        }
    }

    fn line(from: Point, to: Point) -> Path {
        Path { subpaths: vec![Subpath { start: from, segments: vec![Segment::Line(to)], closed: false }] }
    }

    #[test]
    fn a_frame_places_and_takes_back_its_points() {
        let outline = Arc::new(line(p(0.0, 0.0), p(1.0, -2.0)));
        let frame = Frame::new(p(10.0, 5.0), [3.0, 4.0], Arc::clone(&outline)).unwrap();
        assert_eq!((frame.origin(), frame.along(), frame.outline()), (p(10.0, 5.0), [0.6, 0.8], &outline));
        // x runs along (0.6, 0.8) and y a quarter turn on, along (-0.8, 0.6).
        let placed = frame.place(p(5.0, 10.0));
        assert!((placed.x() - (10.0 + 3.0 - 8.0)).abs() < 1e-12 && (placed.y() - (5.0 + 4.0 + 6.0)).abs() < 1e-12, "{placed:?}");
        let back = frame.local(placed);
        assert!((back.x() - 5.0).abs() < 1e-12 && (back.y() - 10.0).abs() < 1e-12, "{back:?}");
        // A frame along the design's x moves a point by its origin, exactly.
        let straight = Frame::at(p(0.25, -3.5), Arc::clone(&outline));
        assert_eq!((straight.place(p(1.5, 2.0)), straight.local(p(1.75, -1.5))), (p(1.75, -1.5), p(1.5, 2.0)));
        assert_eq!(straight.along(), [1.0, 0.0]);
        let none = |along| Frame::new(p(0.0, 0.0), along, Arc::clone(&outline));
        assert_eq!((none([0.0, 0.0]), none([f64::INFINITY, 0.0])), (None, None));
        // A point too far to be a number stays at the origin.
        let far = Frame::at(p(f64::MAX, 0.0), outline);
        assert_eq!((far.place(p(f64::MAX, 0.0)), far.local(p(-f64::MAX, 0.0))), (p(f64::MAX, 0.0), p(0.0, 0.0)));
    }

    #[test]
    fn a_design_keeps_its_order_and_knows_its_bounds() {
        let curve = Path {
            subpaths: vec![Subpath { start: p(0.0, 0.0), segments: vec![Segment::Cubic(p(0.0, -5.0), p(10.0, 5.0), p(10.0, 0.0))], closed: true }],
        };
        let design = Design::new(vec![element("b", curve), element("a", line(p(-2.0, 1.0), p(3.0, 1.0)))], DesignSettings::default()).unwrap();
        assert_eq!(design.elements().iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["b", "a"]);
        let bounds = design.bounds().unwrap();
        assert_eq!((bounds.width(), bounds.height()), (12.0, 10.0));
        assert_eq!(Segment::Quad(p(1.0, 1.0), p(2.0, 0.0)).points().count(), 2);
    }

    #[test]
    fn req_auto_011_a_design_sorts_its_threads_as_its_reading_asks_and_moved_still_does() {
        let design = Design::new(vec![element("a", line(p(0.0, 0.0), p(3.0, 1.0)))], DesignSettings::default()).unwrap();
        assert!(!design.sort_colours, "a design leaves it off");
        let sorted = design.clone().read_as(Reading { sort_colours: true, ..Reading::default() });
        // The design as it was, but sorting its threads, and moved it still sorts them.
        assert_eq!(Design { sort_colours: false, ..sorted.clone() }, design);
        assert!(sorted.sort_colours && sorted.moved([1.0, 1.0]).unwrap().sort_colours);
        assert!(!sorted.read_as(Reading::default()).sort_colours);
    }

    #[test]
    fn a_design_moved_has_every_point_moved_and_nothing_else_changed() {
        let curve = Path {
            subpaths: vec![Subpath { start: p(0.0, 0.0), segments: vec![Segment::Cubic(p(0.0, -5.0), p(10.0, 5.0), p(10.0, 0.0))], closed: true }],
        };
        let quad = Path { subpaths: vec![Subpath { start: p(1.0, 1.0), segments: vec![Segment::Quad(p(2.0, 3.0), p(4.0, 1.0))], closed: false }] };
        // A guide keeps its width, its join and its settings.
        let guide = Guide { path: line(p(0.0, 1.0), p(2.0, 3.0)), width: Mm::new(1.0).unwrap(), join: Join::Round, params: ParamSet::new() };
        let (start, end, target) = (Some(p(1.0, 1.0)), Some(p(4.0, 1.0)), Some(p(2.0, 2.0)));
        let hints = Hints { start, end, target, guide: Some(guide.clone()), anchor: Some(line(p(0.0, 0.0), p(1.0, 1.0))) };
        let clips = vec![Clip::of(line(p(0.0, 0.0), p(1.0, 2.0)), FillRule::EvenOdd)];
        let fill =
            Element { shape: Shape::Fill { path: quad, rule: FillRule::EvenOdd, gradient: None }, hints, clips, ..element("q", Path::default()) };
        let settings = DesignSettings { origin: Some(p(5.0, 5.0)), stop_position: Some(p(-1.0, 0.0)), ..DesignSettings::default() };
        let mut design = Design::new(vec![element("c", curve), fill, element("l", line(p(-2.0, 1.0), p(3.0, 1.0)))], settings).unwrap();
        // Its marks move too, and keep their ids.
        design.marks = vec![Mark { id: ElementId::new("m").unwrap(), shape: Shape::stroke(line(p(1.0, 1.0), p(2.0, 2.0))) }];
        design.guides = vec![Mark { id: ElementId::new("g").unwrap(), shape: Shape::stroke(line(p(1.0, 2.0), p(2.0, 1.0))) }];
        let moved = design.moved([3.0, -2.0]).unwrap();
        assert_eq!(moved.marks, [Mark { id: ElementId::new("m").unwrap(), shape: Shape::stroke(line(p(4.0, -1.0), p(5.0, 0.0))) }]);
        assert_eq!(moved.guides, [Mark { id: ElementId::new("g").unwrap(), shape: Shape::stroke(line(p(4.0, 0.0), p(5.0, -1.0))) }]);
        // A patch goes round the design wherever it is.
        let border =
            Patch { shape: PatchShape::Circle, width: Mm::new(4.0).unwrap(), gap: Mm::new(1.0).unwrap(), thread: None, fabric: true, least: None };
        let patched = Design { patch: Some(border.clone()), ..design.clone() };
        assert_eq!(patched.moved([3.0, -2.0]).unwrap().patch, Some(border.clone()));
        assert_eq!(patched.with_elements(Vec::new()).unwrap().patch, Some(border));
        // Given other elements, a design keeps its marks, its settings and its sorting of colours.
        let sorted = Design { sort_colours: true, ..design.clone() };
        let other = sorted.with_elements(vec![element("x", line(p(0.0, 0.0), p(1.0, 0.0)))]).unwrap();
        assert_eq!((other.elements().len(), &other.marks, other.settings, other.sort_colours), (1, &design.marks, design.settings, true));
        assert_eq!(other.guides, design.guides);
        assert!(sorted.with_elements(vec![element("x", Path::default()), element("x", Path::default())]).is_err());
        // Every point, the hints' and the clips' among them.
        let points = |design: &Design| {
            let clips = |e: &Element| e.clips.iter().flat_map(Clip::points).collect::<Vec<_>>();
            design.elements().iter().flat_map(|e| e.shape.path().points().chain(e.hints.points()).chain(clips(e))).collect::<Vec<_>>()
        };
        assert_eq!(points(&moved).len(), points(&design).len());
        assert!(points(&moved).iter().zip(points(&design)).all(|(a, b)| (a.x(), a.y()) == (b.x() + 3.0, b.y() - 2.0)));
        let (start, end, target) = (Some(p(4.0, -1.0)), Some(p(7.0, -1.0)), Some(p(5.0, 0.0)));
        let guide = Some(Guide { path: line(p(3.0, -1.0), p(5.0, 1.0)), ..guide });
        assert_eq!(moved.elements()[1].hints, Hints { start, end, target, guide, anchor: Some(line(p(3.0, -2.0), p(4.0, -1.0))) });
        assert_eq!(moved.elements()[1].hints.anchor_ends(), Some([p(3.0, -2.0), p(4.0, -1.0)]));
        assert_eq!(moved.elements()[1].clips, [Clip::of(line(p(3.0, -2.0), p(4.0, 0.0)), FillRule::EvenOdd)]);
        assert_eq!((moved.settings.origin, moved.settings.stop_position), (Some(p(8.0, 3.0)), Some(p(2.0, -2.0))));
        // Each element as it was but for its points: its id, kind of shape, thread and settings.
        assert_eq!(moved.moved([-3.0, 2.0]).unwrap(), design);
        assert!(matches!(&moved.elements()[1].shape, Shape::Fill { rule: FillRule::EvenOdd, .. }));
        // Moved past the working limit, it is no design.
        assert_eq!(design.moved([WORKING_LIMIT_MM, 0.0]).unwrap_err().code, Code::InternalCheckFailed);
        assert_eq!(design.moved([f64::NAN, 0.0]).unwrap_err().code, Code::InternalCheckFailed);
    }

    #[test]
    fn duplicate_ids_and_far_geometry_are_adapter_bugs() {
        let twice = vec![element("a", line(p(0.0, 0.0), p(1.0, 0.0))), element("a", line(p(0.0, 0.0), p(2.0, 0.0)))];
        assert_eq!(Design::new(twice, DesignSettings::default()).unwrap_err().code, Code::InternalCheckFailed);
        let far = vec![element("far", line(p(0.0, 0.0), p(WORKING_LIMIT_MM + 1.0, 0.0)))];
        let problem = Design::new(far, DesignSettings::default()).unwrap_err();
        assert_eq!((problem.code, problem.element.map(|e| e.to_string())), (Code::InternalCheckFailed, Some("far".to_string())));
        let edge = vec![element("edge", line(p(-WORKING_LIMIT_MM, 0.0), p(WORKING_LIMIT_MM, 0.0)))];
        assert!(Design::new(edge, DesignSettings::default()).is_ok());
        // A hint is a point of the design too, though it need not lie on its element.
        for hints in [
            Hints { start: Some(p(0.0, WORKING_LIMIT_MM + 1.0)), ..Hints::default() },
            Hints { end: Some(p(0.0, WORKING_LIMIT_MM + 1.0)), ..Hints::default() },
            Hints { target: Some(p(0.0, WORKING_LIMIT_MM + 1.0)), ..Hints::default() },
            Hints { anchor: Some(line(p(0.0, 0.0), p(0.0, WORKING_LIMIT_MM + 1.0))), ..Hints::default() },
            Hints {
                guide: Some(Guide {
                    path: line(p(0.0, 0.0), p(0.0, WORKING_LIMIT_MM + 1.0)),
                    width: Mm::ZERO,
                    join: Join::UNSET,
                    params: ParamSet::new(),
                }),
                ..Hints::default()
            },
        ] {
            let far = vec![Element { hints: hints.clone(), ..element("hinted", line(p(0.0, 0.0), p(1.0, 0.0))) }];
            assert_eq!(Design::new(far, DesignSettings::default()).unwrap_err().code, Code::InternalCheckFailed, "{hints:?}");
        }
        let near = Hints { start: Some(p(0.0, WORKING_LIMIT_MM)), end: Some(p(5.0, 5.0)), target: Some(p(-5.0, 5.0)), ..Hints::default() };
        assert!(Design::new(vec![Element { hints: near, ..element("near", line(p(0.0, 0.0), p(1.0, 0.0))) }], DesignSettings::default()).is_ok());
        // So is a clip's.
        let clips = vec![Clip::of(line(p(0.0, 0.0), p(WORKING_LIMIT_MM + 1.0, 0.0)), FillRule::NonZero)];
        let far = vec![Element { clips, ..element("clipped", line(p(0.0, 0.0), p(1.0, 0.0))) }];
        assert_eq!(Design::new(far, DesignSettings::default()).unwrap_err().code, Code::InternalCheckFailed);
        // The limit is the reach of machine files: 10 m either way.
        assert_eq!(WORKING_LIMIT_MM, 10_000.0);
    }

    /// A fill of the unit square painted with a gradient from `start` to `end` through `stops`, each an offset
    /// and an opacity, in red.
    fn painted(start: Point, end: Point, stops: &[(f64, f64)]) -> Element {
        let red = Rgb::new(237, 23, 31);
        let stops = stops.iter().map(|&(offset, opacity)| GradientStop { offset, colour: red, opacity }).collect();
        let shape = Shape::Fill { path: line(p(0.0, 0.0), p(1.0, 1.0)), rule: FillRule::NonZero, gradient: Some(Gradient { start, end, stops }) };
        Element { shape, ..element("painted", Path::default()) }
    }

    #[test]
    fn a_gradient_has_2_stops_or_more_in_order_from_0_to_1_and_lies_within_reach() {
        let checked = |element: Element| Design::new(vec![element], DesignSettings::default()).map_err(|problem| problem.code);
        let (start, end) = (p(0.0, 0.0), p(10.0, 0.0));
        // 2 stops at one offset, the offsets and opacities at their ends, and a start that is its end.
        for stops in [&[(0.0, 1.0), (1.0, 1.0)][..], &[(0.0, 0.0), (0.5, 1.0), (0.5, 0.0), (1.0, 1.0)], &[(0.3, 1.0), (0.3, 1.0)]] {
            assert!(checked(painted(start, end, stops)).is_ok(), "{stops:?}");
        }
        assert!(checked(painted(start, start, &[(0.0, 1.0), (1.0, 1.0)])).is_ok());
        // Fewer than 2 stops, an offset or an opacity outside 0 to 1 or not a number, and an offset before the
        // one before.
        for stops in [
            &[][..],
            &[(0.0, 1.0)],
            &[(-0.01, 1.0), (1.0, 1.0)],
            &[(0.0, 1.0), (1.01, 1.0)],
            &[(f64::NAN, 1.0), (1.0, 1.0)],
            &[(0.0, 1.0), (1.0, 1.01)],
            &[(0.0, -0.01), (1.0, 1.0)],
            &[(0.0, 1.0), (0.6, 1.0), (0.5, 1.0)],
        ] {
            let problem = Design::new(vec![painted(start, end, stops)], DesignSettings::default()).unwrap_err();
            assert_eq!((problem.code, problem.element.map(|e| e.to_string())), (Code::InternalCheckFailed, Some("painted".to_string())), "{stops:?}");
        }
        // Its start and end are points of the design, within its reach.
        let far = p(0.0, WORKING_LIMIT_MM + 1.0);
        assert_eq!(checked(painted(far, end, &[(0.0, 1.0), (1.0, 1.0)])), Err(Code::InternalCheckFailed));
        assert_eq!(checked(painted(start, far, &[(0.0, 1.0), (1.0, 1.0)])), Err(Code::InternalCheckFailed));
        // They don't widen its bounds: a viewer draws none of them.
        let design = Design::new(vec![painted(start, p(50.0, 0.0), &[(0.0, 1.0), (1.0, 1.0)])], DesignSettings::default()).unwrap();
        assert_eq!(design.bounds().map(|b| (b.width(), b.height())), Some((1.0, 1.0)));
        // Moved, a gradient's start and end move with its path, and its stops stay as they were.
        let moved = design.moved([2.0, -1.0]).unwrap();
        let Shape::Fill { gradient: Some(gradient), .. } = &moved.elements()[0].shape else { panic!("a gradient") };
        assert_eq!((gradient.start, gradient.end), (p(2.0, -1.0), p(52.0, -1.0)));
        assert_eq!(moved.moved([-2.0, 1.0]).unwrap(), design);
        assert_eq!(design.moved([0.0, WORKING_LIMIT_MM]).unwrap_err().code, Code::InternalCheckFailed);
    }

    #[test]
    fn strokes_are_never_narrower_than_0_nor_limit_their_miters_below_1() {
        let stroke = |width: f64, join: Join| {
            let Shape::Stroke { path, .. } = element("a", line(p(0.0, 0.0), p(1.0, 0.0))).shape else { panic!("a stroke") };
            Element { shape: Shape::Stroke { path, width: Mm::new(width).unwrap(), join, cap: Cap::Butt }, ..element("a", Path::default()) }
        };
        for (width, join) in [
            (-0.1, Join::Round),
            (1.0, Join::Miter { limit: 0.9 }),
            (1.0, Join::Miter { limit: f64::INFINITY }),
            (1.0, Join::Miter { limit: f64::NAN }),
        ] {
            let problem = Design::new(vec![stroke(width, join)], DesignSettings::default()).unwrap_err();
            assert_eq!(
                (problem.code, problem.element.map(|e| e.to_string())),
                (Code::InternalCheckFailed, Some("a".to_string())),
                "{width} {join:?}"
            );
        }
        for (width, join) in [(0.0, Join::Miter { limit: 1.0 }), (2.0, Join::Bevel), (2.0, Join::UNSET)] {
            assert!(Design::new(vec![stroke(width, join)], DesignSettings::default()).is_ok(), "{width} {join:?}");
        }
        // Unless a host says otherwise, a stroke is 1 SVG user unit wide, with the join Ink/Stitch gives one
        // that sets none.
        assert_eq!(
            element("a", Path::default()).shape,
            Shape::Stroke { path: Path::default(), width: Mm::SVG_PX, join: Join::Miter { limit: 5.0 }, cap: Cap::Butt }
        );
    }

    #[test]
    fn settings_default_to_ink_stitch_s_and_are_checked_too() {
        let settings = DesignSettings::default();
        assert_eq!((settings.collapse_len.get(), settings.min_stitch_len, settings.origin, settings.stop_position), (3.0, None, None, None));
        assert_eq!((settings.min_satin_stroke_width.get(), settings.rotate_on_export), (1.0, Turn::NONE));
        let one = || vec![element("a", line(p(0.0, 0.0), p(1.0, 0.0)))];
        let at = |x: f64| Some(p(x, 0.0));
        let bad = [
            DesignSettings { origin: at(WORKING_LIMIT_MM + 1.0), ..settings },
            DesignSettings { stop_position: at(-WORKING_LIMIT_MM - 1.0), ..settings },
            DesignSettings { collapse_len: Mm::new(-1.0).unwrap(), ..settings },
            DesignSettings { min_stitch_len: Some(Mm::new(-0.1).unwrap()), ..settings },
            DesignSettings { min_satin_stroke_width: Mm::new(-0.1).unwrap(), ..settings },
        ];
        for settings in bad {
            assert_eq!(Design::new(one(), settings).unwrap_err().code, Code::InternalCheckFailed, "{settings:?}");
        }
        let edge = DesignSettings {
            origin: at(WORKING_LIMIT_MM),
            stop_position: at(0.0),
            collapse_len: Mm::ZERO,
            min_stitch_len: Some(Mm::ZERO),
            min_satin_stroke_width: Mm::ZERO,
            rotate_on_export: Turn::LEFT,
            basting: false,
            fabric: None,
            cap: None,
        };
        assert!(Design::new(one(), edge).is_ok());
    }

    #[test]
    fn each_design_setting_reads_and_sets_its_own_field() {
        let mut settings = DesignSettings::default();
        let values = [2.0, 0.4, 1.5];
        for (setting, value) in SETTINGS.iter().zip(values) {
            setting.set(&mut settings, Mm::new(value).unwrap());
        }
        assert_eq!((settings.collapse_len.get(), settings.min_stitch_len.map(Mm::get), settings.min_satin_stroke_width.get()), (2.0, Some(0.4), 1.5));
        assert_eq!(SETTINGS.map(|setting| setting.get(&settings).get()), values);
        // A shortest stitch left to the machine reads as 0, and 0 leaves it to the machine. An element's setting
        // is not the design's.
        let shortest = Setting::named("min_stitch_len_mm").unwrap();
        assert_eq!(shortest.get(&DesignSettings::default()), Mm::ZERO);
        shortest.set(&mut settings, Mm::ZERO);
        assert_eq!(settings.min_stitch_len, None);
        assert!(Setting::named("min_stitch_length_mm").is_none());
    }

    #[test]
    fn a_design_setting_s_dialog_takes_what_the_element_setting_it_stands_in_for_takes() {
        // An element's shortest jump and shortest stitch default to the design's.
        for (design, element) in [("collapse_len_mm", "min_jump_stitch_length_mm"), ("min_stitch_len_mm", "min_stitch_length_mm")] {
            let spec = find_for(crate::registry::PARAMETERS, element, Family::Stroke).unwrap();
            let Kind::Length { max, .. } = spec.kind else { panic!("{element} is {:?}", spec.kind) };
            assert_eq!(Setting::named(design).map(|setting| setting.max), Some(max), "{design}");
        }
    }
}
