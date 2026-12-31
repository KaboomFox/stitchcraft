//! Reading an SVG document into a [`Design`]: which elements draw, where, and in which colour.
//!
//! The reader walks the document once, in order. Document order is SVG's paint order (bottom first) and
//! so the stitching order. Each element gets its transform and inherited [`Style`] from its parent. Every
//! shape that paints becomes one design element per paint: its fill (an area), then its stroke (an
//! outline), each sewn in its paint's colour. Ink/Stitch sews them in that order whatever the shape's
//! `paint-order` says, and so does StitchCraft: in embroidery the outline covers the edge of the fill.
//! Ink/Stitch's own `stroke_first` setting turns them round (`REQ-SVG-010`).
//!
//! **Ids.** A design element is `svg:<label>:fill` or `svg:<label>:stroke`. The label is the SVG
//! element's `id`, or `<tag>@<n>` (the n-th `<tag>` in the file) when it has none. A repeated id gets
//! `~2`, `~3`, … so that ids stay unique. The reader's own diagnostics name the SVG element:
//! `svg:<label>`.
//!
//! **Style.** An element's colours and visibility come from its presentation attributes, the style sheets'
//! rules that select it ([`crate::sheet`]) and its `style` attribute, in CSS's order ([`crate::style`]).
//!
//! **Strokes and settings.** A stroke's width, join and cap come from its style ([`crate::style`]), the width
//! scaled as its transforms stretch it ([`Affine::stretch`]); they shape a satin column drawn as one path.
//! Read with `--auto`, a shape without Ink/Stitch's attributes is automatic, and its stitches follow the
//! drawing: its corners are joined as SVG draws them, and a transform that stretches a line sewn across
//! its width more one way than the other is named (`SC-W0802`, `REQ-AUTO-005`). Ink/Stitch's design
//! settings, in the file's first `<metadata>`, become the design's ([`crate::settings`]).
//!
//! **A shape's settings.** Each of Ink/Stitch's settings of a shape, an attribute in its namespace, is a
//! parameter of every element the shape makes, under its own name and with its own text (`REQ-SVG-009`):
//! the stitch type, its spacing, underlay, locks and the rest, as Ink/Stitch reads them from the shape's
//! node (`lib/elements/element.py`). The registry reads them as it reads a VectorCraft effect's, and names a
//! setting it doesn't declare, which is kept (`SC-W0105`). The reader applies 2 of them itself
//! ([`crate::inkstitch::READ_ATTRIBUTES`]): `ignore_object` and `stroke_first`. Ink/Stitch reads no setting
//! from a group but `ignore_object`, and `SC-W0802` names the others a group has, which change nothing.
//!
//! **Ink/Stitch's own objects are not the design** ([`crate::inkstitch`]): its command symbols and their
//! connectors, connector-tool lines and its helper paths are never stitched. Its trim and stop commands
//! become the shape's `trim_after` and `stop_after`, and what its ignore commands and setting leave out is
//! listed (`SC-I0805`). A file an older Ink/Stitch saved is read as Ink/Stitch updates it
//! ([`crate::version`], `SC-I0818`): the defaults that have changed since are given to the shapes that
//! relied on them, as parameters, as the trim and stop commands are.
//!
//! **Clones** (`<use>`) sew what they show where they show it ([`clone`]), in their place in the document's
//! order: the reader walks what a clone shows as it walks the document, under the clone's transform and with
//! its style, and turns the angles of its fills with it, as Ink/Stitch does.
//!
//! **What a viewer shows, for automatic elements.** A shape read with `--auto` and without settings sews its
//! dashes ([`dash`]), its markers ([`marker`]), the colour a gradient shows on average ([`gradient`]) and the
//! colour that shows through it ([`shown`]), and a stroke of no width has no line. Any other shape sews as
//! Ink/Stitch sews it, and `SC-W0802` says what differs (`REQ-SVG-025`). A nested `<svg>`, a transform CSS
//! writes ([`nested`]) and what a drawing is conditional on ([`conditions`]) are read alike for every shape.
//!
//! **Nothing is dropped silently.** `SC-W0802` reports SVG features that StitchCraft does not stitch:
//! text, images, style sheet rules it does not read, clipping, masks ([`mask`] reads the plain ones), filters, blend modes, markers,
//! gradients, patterns, a group's or a clone's Ink/Stitch settings that change nothing, the settings of
//! Ink/Stitch's early versions (`embroider_` attributes), and a file Ink/Stitch would update or warn about
//! that is read as it is (one with its settings and no file version, or from a newer Ink/Stitch).
//! `SC-W0804` reports geometry that cannot be used,
//! and `SC-E0801` a file that cannot be read at all, or whose size cannot be read. What a viewer would not
//! show either is left out without a word: `display: none`, hidden or fully transparent elements, and the
//! insides of `<defs>`.
//!
//! **Limits keep any file cheap.** A file may be at most [`MAX_BYTES`] long with a million XML nodes, and
//! its entities may expand it to no more than that ([`crate::text`] says which files are text it reads).
//! Work is charged to the budget: two units per XML node (one to find its id, style sheets and Ink/Stitch's
//! commands, one to read it), one per node searched for Ink/Stitch's file version and per step up from an
//! element of the version's name ([`crate::inkstitch::find`]), one per path segment, one per 8 bytes of a transform, point list or style
//! sheet, and for each element, one per class, per style sheet rule tested against it and per declaration
//! it takes ([`crate::sheet`]), one per 8 bytes of its `style` attribute each time it is read (a
//! gradient's stops are read again for each shape the gradient paints), and one per Ink/Stitch setting of a
//! shape or a group. Dashes, markers, average colours and what shows through a shape cost what their modules
//! say.

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use roxmltree::{Document, Node, NodeId, ParsingOptions};
use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Fix, Labels, Meter, Mm, Point};
use stitchcraft_engine::auto::{self, Stitches};
use stitchcraft_engine::common::MAX_STITCH_LENGTH;
use stitchcraft_engine::design::{Cap, Design, Element, Hints, Path, Reading, Shape, mark, within_working_limit};
use stitchcraft_engine::generate::stops_after;
use stitchcraft_params::ParamSet;
use stitchcraft_plan::{Rgb, Thread};
use svgtypes::{Color, Length, LengthUnit, Number};

use crate::BYTES_PER_UNIT;
use crate::inkstitch::{
    self, Does, Global, Helper, IGNORE_OBJECT, INKSCAPE_NS, INKSTITCH_NS, Objects, Place, READ_ATTRIBUTES, STOP_AFTER, STROKE_FIRST, TRIM_AFTER,
    place,
};
use crate::lettering::objects::Waiting;
use crate::path::{self, Seg, Sub};
use crate::settings;
use crate::sheet::{self, Sheet};
use crate::style::{self, Declaration, Declared, Paint, Plain, Style, painted, without_icc};
use crate::text::{self, unreadable};
use crate::transform::{Affine, user_units};
use crate::version::{self, Updated, Version};

mod clip;
mod clone;
mod dash;
mod gradient;
mod guides;
mod marker;
mod mask;
mod nested;
pub(crate) mod root;
mod shown;
mod typed;

use clip::Link;
use clone::{Applied, Frame};
use dash::{Cut, Pattern};
use shown::{Shown, Veil};

/// The most XML nodes a file may have.
const MAX_NODES: u32 = 1_000_000;

/// How many `href`s a gradient may follow to find its colour stops.
const MAX_HOPS: u32 = 16;

const SVG_NS: &str = "http://www.w3.org/2000/svg";

/// What a shape's fill or stroke paints with: the colour its thread takes, and the linear gradient a linear
/// gradient fill sews, which the reader places once it has read the shape's outline.
struct Painted<'a, 'input> {
    colour: Rgb,
    /// How far the paint covers what is beneath it, from 0 to 1.
    alpha: f64,
    gradient: Option<Node<'a, 'input>>,
    /// The colour written after the gradient, and how far it covers: what paints where the gradient can't.
    fallback: Option<(Rgb, f64)>,
}

/// What a shape's gradients are read for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gradients {
    /// Their first colour, in which the shape sews.
    First,
    /// A linear one, for a linear gradient fill to sew.
    Placed,
    /// The colour each shows on average over the shape, in which an automatic element sews.
    Averaged,
}

/// The one language a drawing is read in, so that a file sews the same everywhere: `systemLanguage` holds where it
/// names it.
const LANGUAGE: &str = "en";

/// Why an element isn't drawn whatever its style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Condition {
    /// It needs an extension of SVG, of which StitchCraft has none.
    Extension,
    /// It is for viewers of other languages than [`LANGUAGE`].
    Language,
}

/// The condition that keeps a viewer from drawing `node`, if one does (SVG 2, conditional processing). It needs an
/// extension when it names one, or none, and is for a language when `systemLanguage` names it or a variety of
/// it, such as `en-GB`. `requiredFeatures`, dropped in SVG 2, passes, as in today's viewers.
fn conditions(node: Node<'_, '_>) -> Option<Condition> {
    if node.has_attribute("requiredExtensions") {
        return Some(Condition::Extension);
    }
    let speaks = |tag: &str| tag.trim().split('-').next().is_some_and(|language| language.eq_ignore_ascii_case(LANGUAGE));
    node.attribute("systemLanguage").filter(|languages| !languages.split(',').any(speaks)).map(|_| Condition::Language)
}

/// The setting that chooses a fill's method, and the method that sews a fill's linear gradient.
const FILL_METHOD: &str = "fill_method";
const LINEAR_GRADIENT_FILL: &str = "linear_gradient_fill";

/// What an SVG file holds for StitchCraft.
#[derive(Clone, Debug, PartialEq)]
pub struct Svg {
    /// Every shape that paints, in stitching order.
    pub design: Design,
    /// What was left out or simplified, in document order.
    pub warnings: Vec<Diagnostic>,
    /// With `auto`, the `<text>` elements a viewer shows, each with its place in the stitching order: a
    /// host with embroidery fonts sews them as lettering ([`crate::lettering::objects::lettered`],
    /// `REQ-SVG-017`). The reader has no fonts. Without `auto` there are none, and each is a warning.
    pub texts: Vec<Waiting>,
}

/// The design in the SVG file `bytes`, read within `budget`. Fails with `SC-E0801` when the file cannot
/// be read at all, and with `SC-E0004` when reading it needs more work than the budget allows.
pub fn read(bytes: &[u8], budget: &Budget) -> Result<Svg, Diagnostic> {
    read_with(bytes, budget, Reading::default())
}

/// The design in the SVG file `bytes`, read within `budget` as `reading` asks: with `auto`, a shape with no
/// `inkstitch:` attribute is an automatic element (`REQ-AUTO-001`), and with `sort_colours` every element
/// sews in the order automatic digitizing chooses (`REQ-AUTO-011`). Fails as [`read`] does.
pub fn read_with(bytes: &[u8], budget: &Budget, reading: Reading) -> Result<Svg, Diagnostic> {
    let text = text::decode(bytes)?;
    read_text(&text, budget, &mut budget.meter(), reading)
}

/// The design in the SVG file whose text is `text`, read as [`read_with`] reads it, charging `meter`, which
/// may have been charged before. Fails as [`read`] does, with `SC-E0004` when `meter` runs out.
fn read_text(text: &str, budget: &Budget, meter: &mut Meter, reading: Reading) -> Result<Svg, Diagnostic> {
    read_counting(text, budget, meter, (reading, false)).map(|(svg, _)| svg)
}

/// The design of a font's glyph, whose file's text is `text`, and how many of its shapes are drawn dashed or see-through. A font's
/// glyphs are read one after another within one budget ([`crate::font`]), and charge `meter`. The person who sets a text didn't draw its
/// letters, so nothing is said of each such shape (`REQ-FONT-073`).
pub(crate) fn read_glyph(text: &str, budget: &Budget, meter: &mut Meter) -> Result<(Svg, usize), Diagnostic> {
    read_counting(text, budget, meter, (Reading::default(), true))
}

/// [`read_text`], and with `counts` the shapes drawn dashed or see-through counted in place of what is said of them.
fn read_counting(text: &str, budget: &Budget, meter: &mut Meter, (reading, counts): (Reading, bool)) -> Result<(Svg, usize), Diagnostic> {
    text::check_entities(text)?;
    let doc = parse(text)?;
    let mut reader = Reader::new(budget, reading);
    reader.meter = meter.clone();
    reader.unlike = counts.then_some(0);
    let read = reader.read(&doc);
    *meter = reader.meter;
    let Svg { design, warnings, texts } = read?;
    Ok((Svg { design: design.read_as(reading), warnings, texts }, reader.unlike.unwrap_or_default()))
}

/// The XML tree of the SVG text `text`, within the reader's node limit. A DTD (`<!DOCTYPE svg PUBLIC …>`,
/// common in older files) is allowed, with the entities [`text::check_entities`] lets through; roxmltree
/// never fetches external DTDs.
pub(crate) fn parse(text: &str) -> Result<Document<'_>, Diagnostic> {
    let options = ParsingOptions { allow_dtd: true, nodes_limit: MAX_NODES, ..ParsingOptions::default() };
    Document::parse_with_options(text, options).map_err(|e| match e {
        roxmltree::Error::NodesLimitReached => unreadable(format!("The file has more than {MAX_NODES} XML nodes, more than StitchCraft reads.")),
        e => unreadable(format!("The file is not well-formed XML: {e}.")),
    })
}

/// What an element's children are drawn with.
#[derive(Clone, Copy, Debug)]
enum Context<'a> {
    /// Nothing inside is drawn: a leaf, `<defs>`, `display: none`, a branch a `<switch>` did not choose.
    Hidden,
    /// Every child is drawn so.
    Shown(Drawing<'a>),
    /// Only the child a `<switch>` chose is drawn.
    Switch { chosen: Option<NodeId>, drawing: Drawing<'a> },
}

/// What an element is drawn with: what the elements round it give it, or, once its own properties are applied,
/// what it gives its children.
#[derive(Clone, Copy, Debug)]
struct Drawing<'a> {
    /// From user units to millimetres.
    map: Affine,
    style: Style<'a>,
    /// The chain of the clips it is cut to (`clip`).
    clipped: Option<usize>,
    /// The nearest viewport's width and height in user units, which percentages are of.
    viewport: (f64, f64),
}

/// The elements the reader draws, or reports; any other element draws nothing, in a viewer too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Group,
    Switch,
    /// A `<use>`: a command's symbol, or a clone of what it names.
    Use,
    Shape(Geometry),
    /// An `<svg>` element inside the drawing, with a viewport of its own.
    Nested,
    /// A `<text>` element: lettering under automatic digitizing (`typed`), and not stitched without it.
    Text,
    /// Drawn by a viewer but not stitched: what it is, and how to make it stitchable.
    Unsupported(&'static str, Option<&'static str>),
}

/// What is said of text that is not stitched, and how to make it stitchable.
const IS_TEXT: &str = "is text, which is not stitched";
const TEXT_TO_PATHS: &str = "Convert the text to paths first (in Inkscape: Path › Object to Path).";

/// The basic shapes and paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Geometry {
    Path,
    Rect,
    Circle,
    Ellipse,
    Line,
    Polyline,
    Polygon,
}

impl Kind {
    fn of(tag: &str) -> Option<Kind> {
        Some(match tag {
            "g" | "a" => Kind::Group,
            "switch" => Kind::Switch,
            "path" => Kind::Shape(Geometry::Path),
            "rect" => Kind::Shape(Geometry::Rect),
            "circle" => Kind::Shape(Geometry::Circle),
            "ellipse" => Kind::Shape(Geometry::Ellipse),
            "line" => Kind::Shape(Geometry::Line),
            "polyline" => Kind::Shape(Geometry::Polyline),
            "polygon" => Kind::Shape(Geometry::Polygon),
            "text" => Kind::Text,
            "flowRoot" => Kind::Unsupported(IS_TEXT, Some(TEXT_TO_PATHS)),
            "image" => {
                Kind::Unsupported("is a raster image, which is not stitched", Some("Trace it into paths first (in Inkscape: Path › Trace Bitmap)."))
            }
            "use" => Kind::Use,
            "svg" => Kind::Nested,
            "foreignObject" => Kind::Unsupported("holds content that is not SVG (`<foreignObject>`), which is not stitched", None),
            _ => return None,
        })
    }
}

/// Which way a length attribute runs, for percentages (SVG 1.1 § 7.10).
#[derive(Clone, Copy)]
enum Axis {
    X,
    Y,
    /// Radii and stroke widths: percentages of the viewport's diagonal over √2.
    Other,
}

struct Reader<'b, 'a, 'input> {
    budget: &'b Budget,
    meter: Meter,
    /// The root element's namespace: SVG's, or none in a file that declares none.
    ns: Option<&'a str>,
    /// The viewport round the element being read, in user units: what percentages are of.
    viewport: (f64, f64),
    /// The map from the root's user units to millimetres, which places Ink/Stitch's commands.
    root: Affine,
    elements: Vec<Element>,
    /// The text objects automatic digitizing sews as lettering, each with its place among the elements.
    texts: Vec<Waiting>,
    warnings: Vec<Diagnostic>,
    /// The labels given out.
    claimed: Labels,
    /// Elements by id, the first of each, for paint servers and Ink/Stitch's commands.
    ids: BTreeMap<&'a str, Node<'a, 'input>>,
    /// Ink/Stitch's commands.
    objects: Objects,
    /// The rules of the document's style sheets.
    sheet: Sheet<'a>,
    /// What the notes about commands call the objects and symbols they name.
    labels: BTreeMap<Place, String>,
    /// Objects with commands that a viewer shows, and those of them that are stitched.
    shown_targets: BTreeSet<Place>,
    stitched_targets: BTreeSet<Place>,
    /// Whether the file-wide notes (style sheet rules not read, Ink/Stitch settings) have been given.
    noted_style_sheet: bool,
    noted_inkstitch: bool,
    /// Ink/Stitch's design settings.
    settings: settings::Found,
    /// The Ink/Stitch file version the file is read as, and what its update changed.
    version: Version,
    updated: Updated,
    /// Whether a shape with no `inkstitch:` attribute is an automatic element (`--auto`).
    auto: bool,
    /// How many shapes are drawn dashed or see-through, where they are counted and not named ([`read_glyph`]).
    unlike: Option<usize>,
    /// The clips round the elements drawn, each a link of a chain (`clip`).
    links: Vec<Link>,
    /// The clones whose content is being drawn, the innermost last (`clone`).
    frames: Vec<Frame<'a, 'input>>,
    /// The clones in the document that sew something: a trim or a stop command on one is applied.
    sewn_clones: BTreeSet<Place>,
    /// Whether each group looked at holds a guide line or an anchor line (`guides`).
    helper_groups: BTreeMap<Place, bool>,
    /// The opacities below 1 of the elements drawn (`shown`).
    veils: Vec<Veil>,
    /// How each of `elements` shows, in their order.
    shown: Vec<Shown>,
}

impl<'b, 'a, 'input> Reader<'b, 'a, 'input> {
    fn new(budget: &'b Budget, reading: Reading) -> Self {
        Reader {
            budget,
            meter: budget.meter(),
            ns: None,
            viewport: (0.0, 0.0),
            root: Affine::IDENTITY,
            elements: Vec::new(),
            texts: Vec::new(),
            warnings: Vec::new(),
            claimed: Labels::default(),
            ids: BTreeMap::new(),
            objects: Objects::default(),
            sheet: Sheet::default(),
            labels: BTreeMap::new(),
            shown_targets: BTreeSet::new(),
            stitched_targets: BTreeSet::new(),
            noted_style_sheet: false,
            noted_inkstitch: false,
            settings: settings::Found::default(),
            version: Version::Current,
            updated: Updated::default(),
            auto: reading.auto,
            unlike: None,
            links: Vec::new(),
            frames: Vec::new(),
            sewn_clones: BTreeSet::new(),
            helper_groups: BTreeMap::new(),
            veils: Vec::new(),
            shown: Vec::new(),
        }
    }

    fn read(&mut self, doc: &'a Document<'input>) -> Result<Svg, Diagnostic> {
        let root = doc.root_element();
        let (tag, ns) = (root.tag_name().name(), root.tag_name().namespace());
        if tag != "svg" {
            return Err(unreadable(format!("The file's root element is <{tag}>, not <svg>.")));
        }
        if let Some(other) = ns.filter(|ns| *ns != SVG_NS) {
            return Err(unreadable(format!("The file's <svg> element is in the namespace {other}, not SVG's.")));
        }
        self.ns = ns;
        let found = inkstitch::find(root, ns, &mut self.meter).map_err(|_| self.exhausted())?;
        (self.ids, self.objects) = (found.ids, found.objects);
        // What tells the file's version comes first: it says how the rest is read.
        self.version = Version::of(found.version, found.content);
        if let Some((message, hint)) = self.version.warning() {
            self.note(None, message, Some(hint));
        }
        for style in found.sheets.into_iter().filter(|style| sheet::is_css(*style)) {
            for text in style.children().filter_map(|child| child.is_text().then(|| child.text()).flatten()) {
                self.charge_text(text)?;
                self.sheet.read(text).map_err(sheet::TooMany::diagnostic)?;
            }
        }
        let map = self.root_map(root)?;
        self.root = map;
        if root.has_attribute("transform") {
            self.note(None, "The root `<svg>` element's transform is not applied.".to_string(), None);
        }
        self.notice(root);
        let declared = self.declared(root)?;
        if declared.uses("clip-path") {
            self.note(None, "The root `<svg>` element's clip path is not applied.".to_string(), None);
        }
        let root_context = match Style::default().child(&declared) {
            Some(mut style) => {
                style.veil = self.veiled(style.opacity, None);
                if conditions(root) == Some(Condition::Language) {
                    let message =
                        format!("The root `<svg>` element is for viewers of another language than {LANGUAGE}; it is stitched all the same.");
                    self.note(None, message, None);
                }
                self.effects(None, &declared, false);
                Context::Shown(Drawing { map, style, clipped: None, viewport: self.viewport })
            }
            None => Context::Hidden,
        };
        self.walk(root.descendants().skip(1), root.id(), root_context)?;
        self.show();
        self.command_notes();
        self.global_settings();
        if let Some(message) = self.version.note(self.updated) {
            self.warnings.insert(0, self.diagnostic(Code::SvgInkStitchUpdated, None, message, None));
        }
        // The shapes named stitch:keep are marks and those named stitch:guide guides, never sewn
        // (`REQ-AUTO-104`, `REQ-AUTO-111`).
        let taken = mark::taken_out(std::mem::take(&mut self.elements));
        let mut design = Design::new(taken.elements, self.settings.settings)?;
        (design.marks, design.guides) = (taken.marks, taken.guides);
        Ok(Svg { design, warnings: std::mem::take(&mut self.warnings), texts: std::mem::take(&mut self.texts) })
    }

    /// Draws `nodes` in document order, the elements under the one `top` names, which are drawn in `context`:
    /// the document's, or what a clone shows ([`clone`]). The ancestors' contexts are kept on a stack: a
    /// node's parent is the nearest entry still on it once the finished subtrees above it are popped. The
    /// document's own walk also gives the file-wide notes and numbers each kind of element for the labels
    /// ([`label`]); what a clone shows is numbered on its own.
    fn walk(&mut self, nodes: impl Iterator<Item = Node<'a, 'input>>, top: NodeId, context: Context<'a>) -> Result<(), Diagnostic> {
        let document = self.frames.is_empty();
        let mut stack = vec![(top, context)];
        let mut counts: BTreeMap<&str, u32> = if document { BTreeMap::from([("svg", 1)]) } else { BTreeMap::new() };
        for node in nodes {
            self.charge(1)?;
            if !node.is_element() {
                continue;
            }
            let parent = node.parent().map(|p| p.id());
            while stack.last().is_some_and(|(id, _)| Some(*id) != parent) {
                stack.pop();
            }
            let Some(&(_, context)) = stack.last() else { continue };
            if document {
                self.notice(node);
            }
            let tag = node.tag_name().name();
            let n = if self.is_svg(node) {
                let count = counts.entry(tag).or_insert(0);
                *count += 1;
                *count
            } else {
                0
            };
            if document && self.objects.shown_by(node).is_some() {
                self.labels.insert(place(node), label(node, tag, n));
            }
            let own = match context {
                Context::Hidden => Context::Hidden,
                Context::Switch { chosen, .. } if chosen != Some(node.id()) => Context::Hidden,
                Context::Shown(drawing) | Context::Switch { drawing, .. } => {
                    self.viewport = drawing.viewport;
                    self.visit(node, n, drawing)?
                }
            };
            if node.has_children() {
                stack.push((node.id(), own));
            }
        }
        Ok(())
    }

    /// Notes on the commands that are not applied, in document order: commands that StitchCraft does
    /// not apply yet or that are not where they apply, on the objects a viewer shows. A trim, a stop, a
    /// start or an end on an object that is not a stitched shape is noted as such: Ink/Stitch applies them
    /// only to those, and the trim and the stop to a clone that sews something too, after the last of what
    /// it sews (`clone`).
    fn command_notes(&mut self) {
        let mut notes = Vec::new();
        for (target, command) in self.objects.tied() {
            if !self.shown_targets.contains(&target) {
                continue;
            }
            let label = self.labels.get(&target).cloned().unwrap_or_default();
            let name = command.name;
            let clone = self.sewn_clones.contains(&target);
            let message = match command.does {
                Does::Trim | Does::Stop if clone => continue,
                Does::StartOrEnd | Does::Positions if clone => format!(
                    "`{label}` has an Ink/Stitch `{name}` command, which is not applied: `{label}` is a clone, and of the commands tied to a \
                     clone Ink/Stitch applies only a trim and a stop."
                ),
                Does::Trim | Does::Stop | Does::StartOrEnd | Does::Positions if !self.stitched_targets.contains(&target) => {
                    format!("`{label}` has an Ink/Stitch `{name}` command, which is not applied: `{label}` is not a shape that is stitched.")
                }
                _ => continue,
            };
            notes.push((target, self.diagnostic(Code::SvgFeatureIgnored, Some(&label), message, None)));
        }
        for &(symbol, command) in self.objects.unapplied() {
            let label = self.labels.get(&symbol).cloned().unwrap_or_default();
            let message = format!("`{label}` is Ink/Stitch's `{}` command, which is not applied: it is not in a layer.", command.name);
            notes.push((symbol, self.diagnostic(Code::SvgFeatureIgnored, Some(&label), message, None)));
        }
        // Stable: two notes on one object keep the order above.
        notes.sort_by_key(|(node, _)| *node);
        self.warnings.extend(notes.into_iter().map(|(_, note)| note));
    }

    /// The design's origin and stop position, from Ink/Stitch's `origin` and `stop_position` commands, each at
    /// its symbol's place, wherever it is, as Ink/Stitch's `global_command` finds it (`REQ-ASM-005`). One whose
    /// place doesn't read, or lies beyond the design's reach, is named and left out. 2 origins, or 2 stop
    /// positions in a design with a stop, are an error (`SC-E0819`): Ink/Stitch writes no file of them either.
    fn global_settings(&mut self) {
        let stops = self.elements.iter().any(stops_after);
        for does in [Does::Origin, Does::StopPosition] {
            let found: Vec<Global> = self.objects.globals().iter().filter(|global| global.command.does == does).copied().collect();
            let Some((first, rest)) = found.split_first() else { continue };
            reach!("REQ-ASM-005");
            let name = first.command.name;
            if !rest.is_empty() {
                if does == Does::Origin || stops {
                    let has = if does == Does::Origin { String::new() } else { ", and the design stops".to_string() };
                    let message = format!(
                        "The file has {} Ink/Stitch `{name}` commands{has}, and Ink/Stitch writes no file of it: which one counts isn't known.",
                        found.len()
                    );
                    self.warn(Code::OriginOrStopPositionTwice, None, message, Some("Delete all but one."));
                }
                continue;
            }
            let label = self.labels.get(&first.place).cloned().unwrap_or_default();
            let at = first.symbol.map(|(x, y)| self.root.apply(x, y)).and_then(|(x, y)| Point::new(x, y).ok()).filter(|p| within_working_limit(*p));
            match (does, at) {
                (Does::Origin, Some(at)) => self.settings.settings.origin = Some(at),
                (_, Some(at)) => self.settings.settings.stop_position = Some(at),
                (_, None) => {
                    let message = format!(
                        "`{label}` is Ink/Stitch's `{name}` command, whose place doesn't read: a coordinate or a transform is not a number, or \
                         it lies more than 10 m from the origin. It is left out."
                    );
                    self.note(Some(&label), message, None);
                }
            }
        }
    }

    /// File-wide notes, where the reader meets their subject: the style sheet rules not read, at the first
    /// `<style>` element, and Ink/Stitch settings. Ink/Stitch's design settings are read here too, from the
    /// first `<metadata>` element's children ([`crate::settings`]).
    fn notice(&mut self, node: Node<'a, 'input>) {
        if let Some((message, hint)) = self.settings.visit(node, self.is_svg(node)) {
            self.note(None, message, hint);
        }
        if !self.noted_style_sheet && self.is_svg(node) && node.tag_name().name() == "style" {
            self.noted_style_sheet = true;
            if let Some(message) = self.sheet.unread_note() {
                self.note(None, message, Some(sheet::UNREAD_HINT));
            }
        }
        // The `embroider_` settings of Ink/Stitch's early versions, which only its update of a file without a
        // version renames as its own (`crate::version`): neither program reads them as they are.
        let early = |a: &roxmltree::Attribute<'_, '_>| a.namespace().is_none() && inkstitch::is_setting(a);
        if !self.noted_inkstitch && node.attributes().any(|a| early(&a)) {
            self.noted_inkstitch = true;
            let message = "The file has settings as early versions of Ink/Stitch wrote them (`embroider_` attributes), which Ink/Stitch reads \
                           only once its update has renamed them, and which StitchCraft doesn't read: the shapes that have them sew without them.";
            self.note(None, message.to_string(), Some("Open the file in Ink/Stitch, choose Update, and save it."));
        }
    }

    /// Draws or reports one element whose parent gives it `drawing`; returns what its children are drawn with.
    fn visit(&mut self, node: Node<'a, 'input>, n: u32, drawing: Drawing<'a>) -> Result<Context<'a>, Diagnostic> {
        let Drawing { map, style: inherited, clipped, viewport } = drawing;
        let tag = node.tag_name().name();
        // A clone draws the symbol it shows as a group, in the viewport it gives it.
        let symbol = tag == "symbol" && self.frames.last().is_some_and(|frame| frame.source == node);
        let kind = if symbol { Some(Kind::Group) } else { Kind::of(tag) };
        let Some(kind) = kind.filter(|_| self.is_svg(node)) else { return Ok(Context::Hidden) };
        let declared = self.declared(node)?;
        let Some(mut style) = inherited.child(&declared) else { return Ok(Context::Hidden) };
        let label = self.cloned_label(label(node, tag, n));
        let commands = self.commands(node)?;
        let group = (map, inherited);
        if self.own_object(node, kind, &label, (&declared, &style), &commands) {
            return Ok(Context::Hidden);
        }
        if let Some(condition) = conditions(node) {
            // An extension no viewer of drawings has is no news. A language is: a viewer set to it shows the element.
            if style.shown() && condition == Condition::Language {
                let languages = node.attribute("systemLanguage").unwrap_or_default();
                let message = format!(
                    "`{label}` is left out: it is for viewers of the language \"{languages}\", and StitchCraft reads a drawing as one set to \
                     {LANGUAGE} shows it."
                );
                self.warn(Code::SvgObjectIgnored, Some(&label), message, None);
            }
            return Ok(Context::Hidden);
        }
        if style.shown() {
            self.unreadable(&label, &declared);
        }
        style.veil = self.veiled(style.opacity, inherited.veil);
        // The objects with commands that a viewer shows in the document, for the notes on them.
        if style.shown() && self.frames.is_empty() && !commands.is_empty() {
            self.shown_targets.insert(place(node));
            self.labels.insert(place(node), label.clone());
        }
        let map = match self.own_transform(node, &label, &declared)? {
            None => map,
            Some(own) => {
                let inside = match kind {
                    Kind::Group | Kind::Switch | Kind::Nested => " with everything inside it",
                    Kind::Use => " with all it shows",
                    _ => "",
                };
                match own.map(|own| map.after(own)) {
                    // The map around it has an inverse, or it would not be drawn: its own flattened it.
                    Ok(map) if map.flattens() => {
                        let message = format!(
                            "The transform of `{label}` flattens it to a line or a point, which a viewer doesn't show, so it is left out{inside}."
                        );
                        self.unusable(&label, message);
                        return Ok(Context::Hidden);
                    }
                    Ok(map) => map,
                    Err(reason) => {
                        self.unusable(&label, format!("The transform of `{label}` cannot be used ({reason}), so it is left out{inside}."));
                        return Ok(Context::Hidden);
                    }
                }
            }
        };
        let own = Drawing { map, style, clipped, viewport };
        match kind {
            Kind::Group | Kind::Switch | Kind::Nested => {
                self.effects(Some(&label), &declared, self.auto);
                self.group_settings(node, &label)?;
                let own = Drawing { clipped: self.clipped(&label, &declared, map, clipped)?, ..own };
                Ok(match kind {
                    Kind::Switch => Context::Switch { chosen: self.chosen(node).map(|c| c.id()), drawing: own },
                    Kind::Nested => self.nested(node, &label, &declared, own)?.map_or(Context::Hidden, Context::Shown),
                    _ => Context::Shown(own),
                })
            }
            Kind::Use => {
                self.effects(Some(&label), &declared, self.auto);
                let own = Drawing { clipped: self.clipped(&label, &declared, map, clipped)?, ..own };
                self.cloned(node, &label, own, &commands)?;
                Ok(Context::Hidden)
            }
            Kind::Shape(geometry) => {
                if style.shown() {
                    self.effects(Some(&label), &declared, self.auto);
                    let label = self.claim(label, tag, n)?;
                    self.shape(node, geometry, &label, (&own, group), &declared, &commands)?;
                }
                Ok(Context::Hidden)
            }
            Kind::Text => {
                if style.shown() && self.auto {
                    self.effects(Some(&label), &declared, false);
                    let label = self.claim(label, tag, n)?;
                    let sheer = matches!(style.fill, Paint::Plain(Plain::Sheer(..))) || (style.fill_opacity > 0.0 && style.fill_opacity < 1.0);
                    if style.veil.is_some() || sheer {
                        self.note(Some(&label), format!("`{label}` is see-through; its lettering is stitched in its full colour."), None);
                    }
                    self.text(node, &label, map, &style, clipped)?;
                } else if style.shown() {
                    self.note(Some(&label), format!("`{label}` {IS_TEXT}; it is left out."), Some(TEXT_TO_PATHS));
                }
                Ok(Context::Hidden)
            }
            Kind::Unsupported(what, hint) => {
                if style.shown() {
                    self.note(Some(&label), format!("`{label}` {what}; it is left out."), hint);
                }
                Ok(Context::Hidden)
            }
        }
    }

    /// `SC-W0802` for each effect that `label`, or the root without one, declares as `declared` and thread can't
    /// have. Its mask isn't named when it is `masked`: read, and named there when it can't be (`mask`).
    fn effects(&mut self, label: Option<&str>, declared: &Declared<'a, 'input>, masked: bool) {
        let whose = label.map_or("The root `<svg>` element".to_string(), |label| format!("`{label}`"));
        for (property, plain, what) in [
            ("mask", "none", "has a mask; masks are not applied, so all of it is stitched"),
            ("filter", "none", "has filter effects (blurs, shadows and the like), which are not stitched"),
            (
                "mix-blend-mode",
                "normal",
                "is blended with what is beneath it (`mix-blend-mode`), which thread can't be; it is stitched as if it weren't",
            ),
        ] {
            if property == "mask" && masked {
                continue;
            }
            if declared.uses(property) && !declared.get(property).is_some_and(|value| value.eq_ignore_ascii_case(plain)) {
                self.note(label, format!("{whose} {what}."), None);
            }
        }
    }

    /// `SC-W0802` naming the Ink/Stitch settings of the group `node`, `label`, which change nothing:
    /// Ink/Stitch reads no setting from a group but `ignore_object` (`REQ-SVG-009`). One unit of work for each.
    fn group_settings(&mut self, node: Node<'a, 'input>, label: &str) -> Result<(), Diagnostic> {
        let names: Vec<String> = node
            .attributes()
            .filter(|a| a.namespace() == Some(INKSTITCH_NS) && a.name() != IGNORE_OBJECT)
            .map(|a| format!("`{}`", a.name()))
            .collect();
        self.charge(names.len() as u64)?;
        if !names.is_empty() {
            let message = format!(
                "The group `{label}` has Ink/Stitch settings, {}, which Ink/Stitch reads only from shapes: they change nothing.",
                names.join(", ")
            );
            self.note(Some(label), message, Some("Set them on the shapes in the group."));
        }
        Ok(())
    }

    /// Names what an element that is shown declares and a viewer ignores because it does not read: a paint
    /// as a feature not stitched, and the stroke's width, join and miter limit as geometry.
    fn unreadable(&mut self, label: &str, declared: &Declared<'a, 'input>) {
        for part in ["fill", "stroke"] {
            if let Some(value) = declared.paint(part).unreadable() {
                let message =
                    format!("The {part} of `{label}`, \"{value}\", is not a colour StitchCraft reads; it is ignored, as a viewer ignores it.");
                self.note(Some(label), message, None);
            }
        }
        for (property, value, what) in declared.unreadable_stroke() {
            // An automatic line of a width below 0 is taken for one of no width, which strokes nothing.
            let below = property == "stroke-width" && self.auto && declared.unstroked() == Declaration::Set(true);
            let then = if below { "no line is stitched" } else { "it is ignored, as a viewer ignores it" };
            self.unusable(label, format!("The {property} of `{label}`, \"{value}\", is not {what}; {then}."));
        }
    }

    /// Whether `node` is one of Ink/Stitch's own objects, or is left out as the file asks
    /// ([`crate::inkstitch`]), by the `commands` that apply to it; it is then not drawn, nor is anything inside
    /// it. Says so where that is not obvious: a connector that ties no command, an ignored object or layer, a
    /// helper path.
    fn own_object(
        &mut self,
        node: Node<'a, 'input>,
        kind: Kind,
        label: &str,
        (declared, style): (&Declared<'a, 'input>, &Style<'a>),
        commands: &[Applied],
    ) -> bool {
        if inkstitch::is_connector(node) {
            if !self.objects.ties_a_command(node) && style.shown() {
                let message =
                    format!("`{label}` is a connector (drawn with Inkscape's connector tool), which Ink/Stitch does not stitch; it is left out.");
                self.note(Some(label), message, None);
            }
            return true;
        }
        let why = if commands.iter().any(|applied| applied.tied.command.does == Does::IgnoreObject) {
            Some(format!("an Ink/Stitch `{IGNORE_OBJECT}` command is attached to it"))
        } else if node.attribute((INKSTITCH_NS, IGNORE_OBJECT)).is_some_and(inkstitch::yes) {
            Some(format!("its Ink/Stitch setting `{IGNORE_OBJECT}` is on"))
        } else if inkstitch::is_layer(node) && self.objects.layer_ignored(node) {
            Some("an Ink/Stitch `ignore_layer` command is in it".to_string())
        } else {
            None
        };
        if let Some(why) = why {
            let inside = match kind {
                Kind::Group | Kind::Switch => ", with everything in it",
                Kind::Use => ", with all it shows",
                _ => "",
            };
            let message = format!("`{label}` is left out{inside}: {why}.");
            reach!("REQ-ASM-004");
            let note = self.diagnostic(Code::SvgObjectIgnored, Some(label), message, None);
            self.warnings.push(note);
            return true;
        }
        // A command's symbol: what it does is applied, or noted after reading (`command_notes`).
        if self.objects.shown_by(node).is_some() {
            return true;
        }
        if let (Kind::Shape(_), Some(helper)) = (kind, Helper::of(declared)) {
            // A guide line or an anchor line steers the shapes of its group (`guides`), and one in no group
            // steers nothing.
            let grouped = node.parent_element().is_some_and(|parent| self.is_svg(parent) && parent.tag_name().name() == "g");
            let (what, helpers) = helper.what();
            match helper {
                Helper::Pattern => {
                    self.note(Some(label), format!("`{label}` is {what}, so it is not stitched; StitchCraft does not apply {helpers} yet."), None);
                }
                _ if !grouped => {
                    let message = format!(
                        "`{label}` is {what}, and steers nothing: it is in no group, and Ink/Stitch's helpers steer the shapes of their group."
                    );
                    self.note(Some(label), message, Some("Group it with the shapes it should steer."));
                }
                _ => {}
            }
            return true;
        }
        false
    }

    /// The child a `<switch>` draws: the first element a viewer draws whose conditions hold ([`conditions`]).
    fn chosen(&self, node: Node<'a, 'input>) -> Option<Node<'a, 'input>> {
        node.children().find(|c| self.is_svg(*c) && Kind::of(c.tag_name().name()).is_some() && conditions(*c).is_none())
    }

    /// The design elements of a shape that is shown, `label` its own: one per paint it paints with, each in
    /// millimetres and cut to its own clips and those round it (`clip`), as `drawing` says, its own transform and
    /// style applied, with the `commands` that apply to it and the guide and anchor lines of its `group`, drawn
    /// with the map and the style it gives (`guides`).
    fn shape(
        &mut self,
        node: Node<'a, 'input>,
        geometry: Geometry,
        label: &str,
        (drawing, group): (&Drawing<'a>, (Affine, Style<'a>)),
        declared: &Declared<'a, 'input>,
        commands: &[Applied],
    ) -> Result<(), Diagnostic> {
        let Drawing { map, style, clipped, .. } = *drawing;
        let style = &style;
        // A shape without Ink/Stitch's settings is digitized automatically when the user asks for it.
        let automatic = self.auto && !node.attributes().any(|a| inkstitch::is_setting(&a));
        // An automatic element sews what a gradient shows on average, and a linear gradient fill sews its fill's
        // linear gradient: both are read once the shape's outline is.
        let gradients = if automatic {
            Gradients::Averaged
        } else if node.attribute((INKSTITCH_NS, FILL_METHOD)).is_some_and(|method| method.trim() == LINEAR_GRADIENT_FILL) {
            Gradients::Placed
        } else {
            Gradients::First
        };
        // A line has no inside to fill.
        let filled = geometry != Geometry::Line && style.fill_opacity > 0.0;
        let mut fill = if filled { self.colour(label, "fill", style.fill, style, gradients)? } else { None };
        // A stroke of no width shows nothing. Ink/Stitch sews its line all the same.
        let stroked = style.stroke_opacity > 0.0 && !(automatic && style.unstroked);
        let by_line = if automatic { gradients } else { Gradients::First };
        let mut stroke = if stroked { self.colour(label, "stroke", style.stroke, style, by_line)? } else { None };
        let marked = style.has_markers() && matches!(geometry, Geometry::Path | Geometry::Line | Geometry::Polyline | Geometry::Polygon);
        if fill.is_none() && stroke.is_none() && !(marked && automatic) {
            return Ok(());
        }
        if !automatic {
            self.as_ink_stitch(label, style, marked, (fill.as_ref(), stroke.as_ref()));
        }
        let Some(subs) = self.outline(node, geometry, label)? else { return Ok(()) };
        let path = match path::to_mm(&subs, map) {
            Ok(path) => path,
            Err(reason) => {
                self.unusable(label, format!("`{label}` cannot be stitched: {reason}. It is left out."));
                return Ok(());
            }
        };
        let gradient = match fill.as_ref().and_then(|painted| painted.gradient).filter(|_| !automatic) {
            Some(server) => self.gradient(server, &subs, map, label)?,
            None => None,
        };
        let mut points = path.points();
        let first = points.next();
        if points.all(|p| Some(p) == first) {
            self.unusable(label, format!("`{label}` draws nothing: all of its points are in the same place. It is left out."));
            return Ok(());
        }
        // Its own clips, then those round it, nearest first.
        let mut clips = self.clips(label, declared, map, path::bounds(&subs))?;
        if automatic {
            clips.extend(self.masks(label, declared, map, path::bounds(&subs))?);
        }
        let (round, unmasked) = self.chain(clipped, automatic)?;
        clips.extend(round);
        // Without automatic digitizing the mask itself is named (`effects`).
        if self.auto && !automatic && (unmasked || declared.uses("mask")) {
            let message =
                format!("`{label}` has Ink/Stitch's settings, so it is stitched whole, as Ink/Stitch stitches it: no mask is applied to it.");
            self.note(Some(label), message, None);
        }
        let name = node.attribute((INKSCAPE_NS, "label")).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        // Each of Ink/Stitch's settings of the shape is a parameter of every element it makes, by its own name,
        // but those the reader applies itself (`REQ-SVG-009`). Its trim and stop commands then turn on the same
        // settings as the shape's own would, for each of its parts (`lib/elements/element.py`).
        let settings: Vec<_> = node.attributes().filter(|a| a.namespace() == Some(INKSTITCH_NS) && !READ_ATTRIBUTES.contains(&a.name())).collect();
        self.charge(settings.len() as u64)?;
        let mut params: ParamSet = settings.iter().map(|a| (a.name(), a.value())).collect();
        for applied in commands {
            match applied.tied.command.does {
                Does::Trim => params.set(TRIM_AFTER, "true"),
                Does::Stop => params.set(STOP_AFTER, "true"),
                _ => None,
            };
        }
        // An automatic shape sews by the rules; any other is updated as Ink/Stitch updates a file of its version.
        let mut hints = self.hints(label, automatic, commands);
        // A fill's guide line is never a satin column (`REQ-SVG-015`).
        let mut fill_guide = None;
        if !automatic {
            fill_guide = self.guided(node, (group.0, &group.1), &mut hints)?;
            let styled_stroke = declared.in_style("stroke").last().is_some_and(|stroke| !stroke.trim().eq_ignore_ascii_case("none"));
            let shape = version::Shape {
                fill: fill.is_some(),
                longest: node.attribute((INKSTITCH_NS, MAX_STITCH_LENGTH)),
                styled_polyline: geometry == Geometry::Polyline && styled_stroke,
            };
            // Ink/Stitch updates each shape of the file once, which is counted where the document draws it.
            let mut uncounted = Updated::default();
            let updated = if self.frames.is_empty() { &mut self.updated } else { &mut uncounted };
            self.version.update(&shape, &mut params, updated);
        }
        // A clone turns the angle of each fill it shows with it (`clone`).
        if fill.is_some() {
            self.turned(label, &mut params, automatic);
        }
        // Ink/Stitch's own setting sews the stroke first (`REQ-SVG-010`), and SVG's `paint-order` doesn't.
        let stroke_first = node.attribute((INKSTITCH_NS, STROKE_FIRST)).is_some_and(inkstitch::yes);
        if style.stroke_first && !stroke_first && fill.is_some() && stroke.is_some() {
            let message = format!("`{label}` paints its stroke first (`paint-order`); its fill is sewn first, as Ink/Stitch sews them.");
            self.note(Some(label), message, None);
        }
        let line = if automatic && stroke.is_some() { self.dashed(node, geometry, label, &subs, drawing)? } else { Some(path.clone()) };
        let parts = if stroke_first {
            [("stroke", stroke.take(), style.stroke_opacity), ("fill", fill.take(), style.fill_opacity)]
        } else {
            [("fill", fill.take(), style.fill_opacity), ("stroke", stroke.take(), style.stroke_opacity)]
        };
        for (part, painted, opacity) in parts {
            let Some(painted) = painted else { continue };
            let shape = if part == "fill" {
                Shape::Fill { path: path.clone(), rule: style.fill_rule, gradient: gradient.clone() }
            } else {
                // A dashed line whose dashes a viewer shows none of sews none.
                let Some(path) = line.clone() else { continue };
                let Some(width) = self.stroke_width(style, map) else {
                    self.unusable(label, format!("The stroke of `{label}` cannot be stitched: it is too wide to measure. It is left out."));
                    continue;
                };
                // An automatic line's stitches follow the drawing: its corners are joined as SVG draws them. Its
                // stitches go by its settings of the rules; with one that doesn't read it sews nothing, which
                // digitizing says.
                let join = if automatic { style.painted_join() } else { style.join() };
                if automatic && let Some(rules) = auto::rules(&params) {
                    self.stretched(label, Stitches::of_stroke(width, &self.settings.settings, &rules), map);
                }
                Shape::Stroke { path, width, join, cap: style.line_cap }
            };
            let Some((colour, alpha, graded)) =
                self.sewn_colour(label, part, &painted, &shape, (&subs, map), (automatic, opacity, style.veil.is_some()))?
            else {
                continue;
            };
            let id = ElementId::new(format!("svg:{label}:{part}"))
                .map_err(|e| Diagnostic::new(Code::InternalCheckFailed, format!("The SVG reader made an element id that cannot be used: {e}.")))?;
            self.elements.push(Element {
                id,
                name: name.clone(),
                shape,
                thread: Thread::new(colour),
                params: params.clone(),
                automatic,
                lettered: None,
                hints: if part == "fill" { Hints { guide: fill_guide.clone(), ..hints.clone() } } else { hints.clone() },
                clips: clips.clone(),
            });
            self.shown.push(Shown { alpha: alpha * opacity, veil: style.veil, graded });
            if self.frames.is_empty() {
                self.stitched_targets.insert(place(node));
            }
        }
        if marked && automatic { self.markers(node, geometry, label, &subs, drawing) } else { Ok(()) }
    }

    /// Says what a viewer shows of the shape `label`, drawn with `style` and painted with `fill` and `stroke`, and
    /// Ink/Stitch doesn't sew: its markers, its dashes, what shows through it, and that a stroke of no width has no
    /// line. A shape that isn't automatic sews as Ink/Stitch sews it (`REQ-SVG-025`).
    fn as_ink_stitch(
        &mut self,
        label: &str,
        style: &Style<'a>,
        marked: bool,
        (fill, stroke): (Option<&Painted<'a, 'input>>, Option<&Painted<'a, 'input>>),
    ) {
        let sheer = |painted: Option<&Painted<'_, '_>>, opacity: f64| painted.is_some_and(|painted| painted.alpha * opacity < 1.0);
        let faded = style.veil.is_some() && (fill.is_some() || stroke.is_some());
        let dashed = stroke.is_some() && style.dash_array.is_some();
        let sheer = faded || sheer(fill, style.fill_opacity) || sheer(stroke, style.stroke_opacity);
        let named = match &mut self.unlike {
            Some(unlike) => {
                *unlike += usize::from(dashed || sheer);
                false
            }
            None => true,
        };
        let says = [
            (marked, "has markers (arrowheads and the like), which are not stitched"),
            (
                stroke.is_some() && style.stroke_width.number == 0.0,
                "has a stroke of no width, which a viewer doesn't show; its line is stitched, as Ink/Stitch stitches it",
            ),
            (named && dashed, "is drawn dashed; its line is stitched without gaps, as Ink/Stitch stitches it"),
            (named && sheer, "is see-through, which thread isn't; it is stitched in its full colour, as Ink/Stitch stitches it"),
        ];
        for (_, what) in says.into_iter().filter(|(shows, _)| *shows) {
            self.note(Some(label), format!("`{label}` {what}."), None);
        }
    }

    /// The colour of the thread that sews the `part` of `label` drawn as `shape`, whose outline is `subs` in user
    /// units and `map` takes to millimetres, and how far its paint covers what is beneath it: what `painted` gives,
    /// or for an `automatic` element painted with a gradient, what the gradient shows of it on average, which
    /// `SC-W0802` says, at the place in the warnings that comes with it. The part's `opacity`, or one round it, may show what is beneath it. `None` when it shows nothing.
    fn sewn_colour(
        &mut self,
        label: &str,
        part: &str,
        painted: &Painted<'a, 'input>,
        shape: &Shape,
        placed: (&[Sub], Affine),
        (automatic, opacity, veiled): (bool, f64, bool),
    ) -> Result<Option<(Rgb, f64, Option<usize>)>, Diagnostic> {
        let Some(server) = painted.gradient.filter(|_| automatic) else { return Ok(Some((painted.colour, painted.alpha, None))) };
        let at = shown::points(shape, shown::GRADED, &mut self.meter).map_err(|_| self.exhausted())?;
        // A gradient that paints nothing leaves the shape to the colour written after it, if one is.
        let Some((colour, alpha)) = self.average(server, placed, &at, label)? else {
            return Ok(painted.fallback.map(|(colour, alpha)| (colour, alpha, None)));
        };
        // What shows through it changes the colour once more, which is said then (`shown`).
        let says = if alpha * opacity < 1.0 || veiled { "taken for" } else { "stitched in" };
        self.note(
            Some(label),
            format!("The {part} of `{label}` is a gradient; it is {says} the colour the gradient shows on average, {colour}."),
            None,
        );
        Ok(Some((colour, alpha, Some(self.warnings.len() - 1))))
    }

    /// The line of the stroke of the automatic shape `node`, `label`, whose outline is `subs`, in millimetres: the
    /// outline, or its dashes (`dash`). `None` when a viewer shows none of them.
    fn dashed(
        &mut self,
        node: Node<'a, 'input>,
        geometry: Geometry,
        label: &str,
        subs: &[Sub],
        drawing: &Drawing<'a>,
    ) -> Result<Option<Path>, Diagnostic> {
        let Drawing { map, style, .. } = drawing;
        let whole = |subs: &[Sub]| Ok(path::to_mm(subs, *map).ok());
        let Some(lengths) = style.dash_array.and_then(style::dashes) else { return whole(subs) };
        // Dashes show where a line starts: an ellipse's at its right.
        let drawn = match (geometry, path::bounds(subs)) {
            (Geometry::Circle | Geometry::Ellipse, Some((x, y, width, height))) => {
                Some(path::drawn_ellipse(x + width / 2.0, y + height / 2.0, width / 2.0, height / 2.0))
            }
            _ => None,
        };
        let subs = drawn.as_deref().unwrap_or(subs);
        self.charge(lengths.len() as u64)?;
        let font = self.font_size(node)?;
        let across = self.reference(Axis::Other);
        let units = |length: Length| if length.unit == LengthUnit::Em { length.number * font } else { user_units(length, across) };
        let width = (user_units(style.stroke_width, across), style.line_cap != Cap::Butt);
        let pattern = Pattern::new(lengths.into_iter().map(units).collect(), units(style.dash_offset), width, map.stretch());
        let Some(mut pattern) = pattern else { return whole(subs) };
        if let Some(stated) = node.attribute("pathLength").and_then(|text| Number::from_str(text.trim()).ok()).filter(|n| n.0 >= 0.0) {
            let long = dash::length(subs, &mut self.meter).map_err(|_| self.exhausted())?;
            pattern = pattern.stated(stated.0, long);
        }
        match pattern.cut(subs, &mut self.meter).map_err(|_| self.exhausted())? {
            Cut::Dashes(dashes) if dashes.is_empty() => Ok(None),
            Cut::Dashes(dashes) => whole(&dashes),
            Cut::Solid => {
                let message =
                    format!("The gaps between the dashes of `{label}` are narrower than a thread, which closes them; its line is stitched solid.");
                self.note(Some(label), message, None);
                whole(subs)
            }
        }
    }

    /// The outline of a shape element in user units; `None`, with a warning, when it draws nothing.
    fn outline(&mut self, node: Node<'a, 'input>, geometry: Geometry, label: &str) -> Result<Option<Vec<Sub>>, Diagnostic> {
        // A length that does not read is left unset, as a viewer leaves it, and named after the match.
        let mut unread = Vec::new();
        let mut length = |name, axis| match self.length(node, name, axis) {
            Ok(value) => value,
            Err(text) => {
                unread.push((name, text));
                None
            }
        };
        // What was wrong with the data, if anything: the attribute named as messages name it, and the error.
        let mut error = None;
        let subs = match geometry {
            Geometry::Path => {
                let outline = path::path_data(node.attribute("d").unwrap_or_default(), &mut self.meter).map_err(|_| self.exhausted())?;
                error = outline.error.map(|e| ("path data", e));
                outline.subs
            }
            Geometry::Rect => {
                let (x, y) = (length("x", Axis::X).unwrap_or(0.0), length("y", Axis::Y).unwrap_or(0.0));
                let (width, height) = (length("width", Axis::X).unwrap_or(0.0), length("height", Axis::Y).unwrap_or(0.0));
                // A radius not given (or negative, or `auto`) is the other one; neither means square corners.
                let (rx, ry) = (length("rx", Axis::X).filter(|r| *r >= 0.0), length("ry", Axis::Y).filter(|r| *r >= 0.0));
                let (rx, ry) = (rx.or(ry).unwrap_or(0.0), ry.or(rx).unwrap_or(0.0));
                if width > 0.0 && height > 0.0 { path::rect(x, y, width, height, rx, ry) } else { Vec::new() }
            }
            Geometry::Circle => {
                let r = length("r", Axis::Other).unwrap_or(0.0);
                let (cx, cy) = (length("cx", Axis::X).unwrap_or(0.0), length("cy", Axis::Y).unwrap_or(0.0));
                if r > 0.0 { path::ellipse(cx, cy, r, r) } else { Vec::new() }
            }
            Geometry::Ellipse => {
                let (rx, ry) = (length("rx", Axis::X).filter(|r| *r >= 0.0), length("ry", Axis::Y).filter(|r| *r >= 0.0));
                let (rx, ry) = (rx.or(ry).unwrap_or(0.0), ry.or(rx).unwrap_or(0.0));
                let (cx, cy) = (length("cx", Axis::X).unwrap_or(0.0), length("cy", Axis::Y).unwrap_or(0.0));
                if rx > 0.0 && ry > 0.0 { path::ellipse(cx, cy, rx, ry) } else { Vec::new() }
            }
            Geometry::Line => {
                let start = (length("x1", Axis::X).unwrap_or(0.0), length("y1", Axis::Y).unwrap_or(0.0));
                let end = (length("x2", Axis::X).unwrap_or(0.0), length("y2", Axis::Y).unwrap_or(0.0));
                vec![Sub { start, segs: vec![Seg::Line(end)], closed: false }]
            }
            Geometry::Polyline | Geometry::Polygon => {
                let points = node.attribute("points").unwrap_or_default();
                self.charge_text(points)?;
                let outline = path::polyline(points, geometry == Geometry::Polygon);
                error = outline.error.map(|e| ("list of points", e));
                outline.subs
            }
        };
        match (error, subs.is_empty()) {
            (Some((what, error)), true) => {
                self.unusable(label, format!("The {what} of `{label}` has an error before it draws anything ({error}). It is left out."));
            }
            (Some((what, error)), false) => {
                self.unusable(label, format!("The {what} of `{label}` has an error ({error}); it is stitched up to the error."));
            }
            (None, true) => self.unusable(label, format!("`{label}` draws nothing: its size or its data is empty. It is left out.")),
            (None, false) => {}
        }
        for (name, text) in unread {
            self.unusable(label, format!("The {name} of `{label}`, \"{text}\", is not a length; 0 is used, as a viewer uses it."));
        }
        Ok((!subs.is_empty()).then_some(subs))
    }

    /// The length attribute `name` in user units, spaces around it allowed: `None` when it is missing or
    /// `auto` (which a radius may be), and the text when it is not a length.
    fn length(&self, node: Node<'a, 'input>, name: &str, axis: Axis) -> Result<Option<f64>, &'a str> {
        let Some(text) = node.attribute(name) else { return Ok(None) };
        if text.trim().eq_ignore_ascii_case("auto") {
            return Ok(None);
        }
        let length = Length::from_str(text.trim()).map_err(|_| text)?;
        Ok(Some(user_units(length, self.reference(axis))))
    }

    /// What a percentage along `axis` is of, in user units (SVG 1.1 § 7.10).
    fn reference(&self, axis: Axis) -> f64 {
        let (w, h) = self.viewport;
        match axis {
            Axis::X => w,
            Axis::Y => h,
            Axis::Other => ((w * w + h * h) / 2.0).sqrt(),
        }
    }

    /// `SC-W0802` for the automatic line `label`, sewn as `stitches`, when they are sewn across its width
    /// and `map` stretches it more one way than the other: the stitches are as wide all along as the map
    /// stretches it on average ([`Affine::stretch`]), where it is drawn wider one way (`REQ-AUTO-005`).
    fn stretched(&mut self, label: &str, stitches: Stitches, map: Affine) {
        if !stitches.across() || map.stretches_evenly() {
            return;
        }
        let what = if stitches == Stitches::Satin { "satin column" } else { "fill" };
        let message = format!(
            "The {what} of `{label}` is as wide as its stroke all along, as wide as its transforms stretch it on average, where they \
             stretch it more one way than the other and draw it wider one way."
        );
        self.note(Some(label), message, Some("Scale the line evenly, or make a shape of its stroke (in Inkscape: Path › Stroke to Path)."));
    }

    /// How wide a stroke drawn with `style` under `map` is, in millimetres: its `stroke-width` in the
    /// shape's user units, stretched as `map` stretches strokes ([`Affine::stretch`]). `None` when that is
    /// too large to be a number.
    fn stroke_width(&self, style: &Style<'a>, map: Affine) -> Option<Mm> {
        Mm::new(user_units(style.stroke_width, self.reference(Axis::Other)) * map.stretch()).ok()
    }

    /// The colour `label`'s `part`, drawn with `style`, is sewn in, if it paints. A paint server is replaced by a
    /// colour, with a warning: a gradient by its first colour, a pattern by the fallback colour written after it. A
    /// gradient that `gradients` says is read with the shape's outline gives no warning here.
    fn colour(
        &mut self,
        label: &str,
        part: &str,
        paint: Paint<'a>,
        style: &Style<'a>,
        gradients: Gradients,
    ) -> Result<Option<Painted<'a, 'input>>, Diagnostic> {
        let sewn = |plain: Plain| plain.colour(style.color).map(|colour| (colour, plain.alpha(style.color_alpha)));
        let plain = |sewn: Option<(Rgb, f64)>| sewn.map(|(colour, alpha)| Painted { colour, alpha, gradient: None, fallback: None });
        let (id, fallback) = match paint {
            Paint::Plain(paint) => return Ok(plain(sewn(paint))),
            Paint::Server { id, fallback } => (id, fallback.and_then(sewn)),
        };
        // A reference to nothing paints the fallback, or nothing, as in a viewer.
        let Some(server) = self.by_id(id) else { return Ok(plain(fallback)) };
        let kind = server.tag_name().name();
        if kind == "linearGradient" || kind == "radialGradient" {
            let stops = self.stops(server)?;
            let read = gradients == Gradients::Averaged || (gradients == Gradients::Placed && kind == "linearGradient");
            // A gradient of one colour, such as an Inkscape swatch, is that colour, as in a viewer.
            if let (Some((Some(colour), false)), false) = (stops, read) {
                self.note(
                    Some(label),
                    format!("The {part} of `{label}` is a gradient; it is stitched in the gradient's first colour, {colour}."),
                    None,
                );
            }
            // A gradient without stops paints nothing, in a viewer too, nor does one whose stops a viewer
            // shows none of.
            let colour = stops.and_then(|(colour, _)| colour);
            return Ok(colour.map(|colour| Painted { colour, alpha: 1.0, gradient: read.then_some(server), fallback }));
        }
        let message = match fallback {
            Some((colour, _)) => {
                format!("The {part} of `{label}` is a `<{kind}>`, which is not stitched; it is stitched in the fallback colour, {colour}.")
            }
            None => format!("The {part} of `{label}` is a `<{kind}>`, which is not stitched; the {part} is left out."),
        };
        self.note(Some(label), message, Some("Give the shape a plain colour."));
        Ok(plain(fallback))
    }

    /// The colour of a gradient's first stop that a viewer shows, `None` when it shows none of them, and
    /// whether every stop is shown in that colour, read as it is written, following `href`s to the gradient
    /// that has the stops; `None` when none has any.
    fn stops(&mut self, gradient: Node<'a, 'input>) -> Result<Option<(Option<Rgb>, bool)>, Diagnostic> {
        let mut current = gradient;
        for _ in 0..MAX_HOPS {
            let mut found: Option<(Option<Rgb>, bool)> = None;
            for child in current.children() {
                self.charge(1)?;
                if self.is_svg(child) && child.tag_name().name() == "stop" {
                    let (colour, read) = self.stop_colour(child)?;
                    found = Some(match found {
                        None => (colour, read),
                        Some((first, same)) => (first.or(colour), same && read && colour == first),
                    });
                }
            }
            if found.is_some() {
                return Ok(found);
            }
            let Some(next) = inkstitch::href(current).and_then(|h| h.trim().strip_prefix('#')) else { return Ok(None) };
            match self.by_id(next) {
                Some(next) if matches!(next.tag_name().name(), "linearGradient" | "radialGradient") => current = next,
                _ => return Ok(None),
            }
        }
        Ok(None)
    }

    /// A stop's `stop-color`, its `color` for `currentColor`, and whether it reads: black when it says
    /// nothing usable, as in a viewer, and `None` when a viewer doesn't show it, its colour fully
    /// transparent or its `stop-opacity` 0.
    fn stop_colour(&mut self, stop: Node<'a, 'input>) -> Result<(Option<Rgb>, bool), Diagnostic> {
        let black = Some(Rgb::new(0, 0, 0));
        let declared = self.declared(stop)?;
        if declared.get("stop-opacity").and_then(style::share) == Some(0.0) {
            return Ok((None, true));
        }
        let value = declared.get("stop-color").map(without_icc).unwrap_or("black");
        if !value.eq_ignore_ascii_case("currentColor") {
            return Ok(Color::from_str(value).map_or((black, false), |color| (painted(color), true)));
        }
        // `color` inherits: the nearest element from the stop up that sets it.
        for node in stop.ancestors() {
            self.charge(1)?;
            if let Some(color) = self.declared(node)?.get("color").and_then(|v| Color::from_str(without_icc(v)).ok()) {
                return Ok((painted(color), true));
            }
        }
        Ok((black, true))
    }

    /// What `node` declares, with the style sheets' rules that select it.
    fn declared(&mut self, node: Node<'a, 'input>) -> Result<Declared<'a, 'input>, Diagnostic> {
        self.sheet.declared(node, &mut self.meter).map_err(|_| self.exhausted())
    }

    /// The first element with `id`, as `getElementById` finds it.
    fn by_id(&self, id: &str) -> Option<Node<'a, 'input>> {
        self.ids.get(id).copied()
    }

    /// A unique label for a shape's design elements: `label`, or `label~2`, `label~3`, … when it is taken.
    fn claim(&mut self, label: String, tag: &str, n: u32) -> Result<String, Diagnostic> {
        let unique = self.unique(label)?;
        // The suffix may make a long id too long; the element's place in the file is always short.
        if ElementId::new(format!("svg:{unique}:stroke")).is_ok() { Ok(unique) } else { self.unique(format!("{tag}@{n}")) }
    }

    fn unique(&mut self, label: String) -> Result<String, Diagnostic> {
        self.claimed.claim(label, &mut self.meter).map_err(|_| self.exhausted())
    }

    fn is_svg(&self, node: Node<'a, 'input>) -> bool {
        node.is_element() && node.tag_name().namespace() == self.ns
    }

    /// `SC-W0802` (a feature that is not stitched), about `label` when it concerns one element.
    fn note(&mut self, label: Option<&str>, message: String, hint: Option<&str>) {
        self.warn(Code::SvgFeatureIgnored, label, message, hint);
    }

    /// Where the Ink/Stitch `commands` that apply to a shape, labelled `label`, place its elements, in
    /// millimetres (`REQ-GEN-001`): each command at its symbol's place, or a start or end command in a file
    /// Ink/Stitch's update moves them in at its connector's end on the shape, as the update moves it, which
    /// `SC-I0818` counts. A command a clone copies with what it shows is moved with the clone (`clone`). With 2
    /// commands of a kind, the first counts. One whose place doesn't read, or lies beyond the design's reach, is
    /// named and left out. An `automatic` shape's parts start and end where automatic digitizing places them,
    /// and its commands are named as not applied.
    fn hints(&mut self, label: &str, automatic: bool, commands: &[Applied]) -> Hints {
        const PLACING: [&str; 3] = ["starting_point", "ending_point", "target_point"];
        let first = |name: &str| commands.iter().find(|applied| applied.tied.command.name == name).copied();
        if automatic {
            if PLACING.iter().any(|name| first(name).is_some()) {
                let message = format!(
                    "`{label}` is digitized automatically, which places where its parts start and end: its Ink/Stitch start, end and \
                     target commands are not applied."
                );
                self.note(Some(label), message, None);
            }
            return Hints::default();
        }
        let moved = self.version.moves_start_and_end();
        // The update moves each command once, which is counted where the document draws its shape.
        let counted = self.frames.is_empty();
        let clone = self.frames.last().and_then(|frame| frame.moved);
        let mut at = |name: &str, movable: bool| {
            let Applied { tied, moves } = first(name)?;
            if movable && moved && counted {
                self.updated.commands += 1;
            }
            let user = if movable && moved { tied.on_object } else { tied.symbol };
            let shift = clone.filter(|_| moves);
            let placed = user
                .map(|(x, y)| self.root.apply(x, y))
                .map(|(x, y)| shift.map_or((x, y), |map| map.apply(x, y)))
                .and_then(|(x, y)| Point::new(x, y).ok())
                .filter(|p| within_working_limit(*p));
            if placed.is_none() {
                let message = format!(
                    "`{label}` has an Ink/Stitch `{name}` command whose place doesn't read: a coordinate, a transform or its connector's path \
                     data is not a number, or it lies more than 10 m from the origin. It is left out."
                );
                self.note(Some(label), message, None);
            }
            placed
        };
        let [start, end, target] = PLACING;
        Hints { start: at(start, true), end: at(end, true), target: at(target, false), ..Hints::default() }
    }

    /// `SC-W0804` (geometry that cannot be used) about `label`.
    fn unusable(&mut self, label: &str, message: String) {
        self.warn(Code::SvgGeometryUnusable, Some(label), message, None);
    }

    fn warn(&mut self, code: Code, label: Option<&str>, message: String, hint: Option<&str>) {
        let warning = self.diagnostic(code, label, message, hint);
        self.warnings.push(warning);
    }

    /// A diagnostic with `code` and `message`, about the SVG element `label` if there is one, with `hint`.
    fn diagnostic(&self, code: Code, label: Option<&str>, message: String, hint: Option<&str>) -> Diagnostic {
        let mut diagnostic = Diagnostic::new(code, message);
        if let Some(id) = label.and_then(|l| ElementId::new(format!("svg:{l}")).ok()) {
            diagnostic = diagnostic.with_element(id);
        }
        if let Some(hint) = hint {
            diagnostic = diagnostic.with_fix(Fix::Hint(hint.to_string()));
        }
        diagnostic
    }

    fn charge(&mut self, units: u64) -> Result<(), Diagnostic> {
        self.meter.charge(units).map_err(|_| self.exhausted())
    }

    /// Charges for reading a transform or point list.
    fn charge_text(&mut self, text: &str) -> Result<(), Diagnostic> {
        self.charge(1 + (text.len() / BYTES_PER_UNIT) as u64)
    }

    /// `SC-E0004` for a file that needs more work than the budget allows.
    fn exhausted(&self) -> Diagnostic {
        Diagnostic::new(Code::BudgetExhausted, format!("Reading the SVG file needed more than the work budget of {} units.", self.budget.max_work))
            .with_fix(Fix::Hint("Simplify the drawing (fewer nodes), or split it into several files.".to_string()))
    }
}

/// What the reader calls `node` in ids and messages: its `id`, or `<tag>@<n>` (the n-th `<tag>` in the
/// file) when it has none, or one too long for an element id.
fn label(node: Node<'_, '_>, tag: &str, n: u32) -> String {
    match node.attribute("id") {
        Some(id) if ElementId::new(format!("svg:{id}:stroke")).is_ok() => id.to_string(),
        _ => format!("{tag}@{n}"),
    }
}
