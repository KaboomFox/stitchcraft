//! Reading a VectorCraft document into a [`Design`]: which objects are stitched, how, and in which thread.
//!
//! The reader walks the layers once, bottom first, and each container's children in order: VectorCraft's
//! paint order, and so the stitching order. Every path is already in document coordinates (VectorCraft
//! moves a group's anchors when it moves the group), in points with y down, so the reader only scales
//! them into millimetres. Layers, groups and compound paths carry no transform.
//!
//! **What an object sews** (`REQ-VC-004`). An object with visible StitchCraft effects sews what they say,
//! one element for each, in their order: a `fill` effect fills its shape, a `stroke` effect stitches
//! along it, a `satin` effect makes a satin column of it, with the effect's parameters. A fill takes the
//! colour of the topmost fill VectorCraft paints over the object, and the others that of the topmost
//! stroke, whose width and join they follow, falling back on the other kind. An opaque paint comes before
//! one that lets what is under it show ([`topmost`]). An object without them sews as Ink/Stitch sews an
//! SVG shape: the fills VectorCraft draws, then its strokes as running stitch, each in its paint's colour.
//!
//! **A group's effects** (`REQ-VC-006`). VectorCraft runs a group's or a layer's geometry effects on each
//! path and compound path inside it, however deep, and paints what they return with the path's own paints.
//! A group's own paints paint the shapes it holds too, over them unless its Contents row is moved up, and
//! give an effect its thread and stroke when they are on top ([`painting`]). Applying a graphic style to a
//! group puts its effects and paints there. So the paths inside sew by the StitchCraft effects of the
//! group, as the previews show them, unless a name leaves one out (below). A path that neither its own paints nor a group's paint is invisible,
//! and is left out without a word. A clip group's first object is its clipping object. VectorCraft paints a
//! path, a compound path or text there with its own paints alone, and nothing else. The group's effects run
//! on a path or a compound path there too. A path those effects reach from more than one level, its own and
//! a group's, or 2 groups', is drawn in VectorCraft as one effect run on the stitches of another, which a
//! machine cannot sew. It sews by the nearest, and `SC-W0807` says so.
//!
//! **Clip groups** (`REQ-VC-017`). What a clip group or a clipping layer holds is cut to its clipping object,
//! and to those of the clip groups around it, as VectorCraft clips it: each element made of it holds those
//! clips ([`Clips`]), and the engine cuts it to them (`REQ-GEN-005`). [`clip`] reads a clipping object's
//! area, and names what it can't read of it.
//!
//! **The Auto effect** (`REQ-VC-016`). StitchCraft's Auto effect asks StitchCraft to choose the stitches:
//! an object it reaches sews by its paints, as an object without effects does, and each of its fills and
//! strokes is an automatic element (`REQ-AUTO-001`), with or without `--auto`, the effect's parameters its
//! settings of the rules (`REQ-AUTO-020`). It reaches as far as a stitch effect does: the object it is on,
//! or the paths inside the group or the layer, unless they are nearer to other StitchCraft effects. A
//! stitch effect says how an object sews, so an Auto effect beside one isn't used, and `SC-W0807` says
//! so.
//!
//! **Ids.** A design element is `vc:<label>:<what>`. The label is the object's id, which VectorCraft keeps
//! when it saves, or `#<n>` when it has none (the n-th object read), with `~2`, `~3`, … when it repeats
//! ([`Labels`]). `<what>` is `fill` or `stroke` for a paint, `fill.2` and so on from an object's second,
//! and the family for an effect. The reader's own diagnostics name the object: `vc:<label>`.
//!
//! **Nothing is dropped silently** (`REQ-VC-005`). `SC-W0807` names what is not stitched, and what adds
//! nothing to a clip, `SC-W0808` geometry that cannot be used and `SC-I0809` the layers and guides
//! VectorCraft does not print, and `SC-I0823` a trace's seam fills, which only a screen needs ([`seams`]). What
//! VectorCraft does not draw is left out without a word: a hidden object, an object or a paint of opacity
//! 0, a paint turned off, and a stroke of width 0. What it draws of a stroke and the stitches don't
//! follow is named as well. A stroke's arrowheads are not stitched, a dashed stroke is stitched along all
//! of its path, and a stroke painted below a fill is sewn over it. A satin column or a zigzag made of a
//! stroke is as wide as the stroke and centred on the path, whatever the stroke's alignment, width
//! profile or caps ([`Reader::followed`]). So are an object's or a group's 2 or more StitchCraft effects,
//! each sewn on the shape as it is drawn, where VectorCraft draws each on what the one before drew.
//!
//! **Names** (`REQ-VC-009`). ABI v1 has no command objects, so a name gives Ink/Stitch's commands, read
//! once the objects VectorCraft draws nothing of are left out ([`marker`]). `stitch:ignore` leaves an object
//! or a layer out with everything in it, and `SC-I0811` lists it. `stitch:start` and `stitch:end` mark
//! where the shape grouped with them starts or ends, and `stitch:target` the point its ripple stitch or
//! circular fill aims at: the marker is never stitched, and `SC-W0807` names one that isn't used
//! ([`Reader::markers`]). `stitch:origin` and `stitch:stop-position`, anywhere
//! in the document, give the design its origin and its stop position (`REQ-ASM-005`), as Ink/Stitch's commands
//! do in an SVG file, and 2 origins, or 2 stop positions in a design that stops, are an error (`SC-E0819`).
//! `stitch:route-start` and `stitch:route-end` mark where the routing filters start and end a route
//! ([`route_marker`], `REQ-VC-019`), and are left out without a word. `stitch:text` and a text marks text in
//! a picture: the path is read with its name, and once the design is read, lettering of the text takes
//! the place of what lies inside it ([`stitchcraft_svg::lettering::pictures`], `REQ-VC-028`). A group or a layer is never a marker,
//! and a word
//! after `stitch:` that names none is ignored: `SC-W0807` names both, in case of a slip. A live effect
//! is never given a name, so its preview shows what a name leaves out.
//!
//! **Work is bounded.** Besides the bytes [`crate::container`] charges, each object, appearance item,
//! effect and effect parameter costs one unit, and each subpath one unit and one more for each anchor. An
//! element costs one unit and one more for each segment of its path, which it holds a copy of, so that
//! many paints or effects on one long path cost what they make, and one more for every 64 bytes of the
//! name and settings it holds a copy of, and one more for each clip that cuts it and for each segment of
//! those clips ([`clip`]). An object with StitchCraft effects costs one more for each group or layer around
//! it that paints. Gathering the lettered texts first costs one for each object and each of their bytes.
//!
//! **Copies are bounded.** An object's name goes into each element made of it, and a group's or a
//! layer's StitchCraft settings into each element of the paths in it. Those copies may come to as many
//! bytes as the JSON read ([`MAX_BYTES`]), and a file that asks for more is refused with `SC-E0806`:
//! a megabyte of name on an object of a hundred fills would otherwise hold a hundred megabytes. Each
//! element holds a copy of its object's path too, which the budget counts as work but which a long path
//! under many paints makes far larger than the file: 4 MB drawing 2,500 fills on a path of 200,000 anchors
//! would hold 28 GB before 500 million units ran out. So the paths copied may come to [`HELD_PER_BYTE`]
//! bytes for each byte of JSON read, checked before each copy, and no more (`SC-E0806`). A segment held
//! takes 56 bytes, drawn in at least about 12, so that an object's fill and stroke hold fewer than 10 bytes
//! for each, and an object of 6 paints on its most compact path still reads.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use serde_json::Value;
use stitchcraft_core::Point;
use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Fix, Labels, Meter, Mm};
use stitchcraft_engine::auto::{self, Stitches};
use stitchcraft_engine::design::{
    Cap, Clip, Design, DesignSettings, Element, FillRule, Gradient, Guide, Hints, Join, Path, Reading, Segment, Shape, mark, mark::Mark,
};
use stitchcraft_engine::generate::stops_after;
use stitchcraft_engine::generators::satin::SATIN_COLUMN;
use stitchcraft_params::stitch_type::Family;
use stitchcraft_params::{ParamSet, StitchType};
use stitchcraft_plan::{MachineProfile, Rgb, Thread};
use stitchcraft_svg::lettering::pictures;

use crate::container::{self, BYTES_PER_UNIT, MAX_BYTES, unreadable};

mod clip;
mod replaced;
mod seams;
mod text;
mod written;

/// The bytes the elements' copies of their objects' paths may take, in all, for each byte of JSON read
/// ([the module](self)).
pub const HELD_PER_BYTE: usize = 32;
use crate::geometry::{self, UNUSABLE_HINT};
use crate::gradient;
use crate::lettering::{BuiltIn, Fonts};
use crate::values::{sews, text};
use crate::wire::{self, Dash, Effect, Item, Kind, Node, Paint, PathData, Profile, Stop, shows};
use crate::{AUTO, FORMAT, color, effect_name, settings};

/// A stroke's miter limit when the file leaves it out: VectorCraft's, as Illustrator's.
const MITER_LIMIT: f64 = 10.0;

/// How many characters of a name or a value a message quotes.
const QUOTED: usize = 64;

/// The thread of a paint whose colour cannot be known.
const BLACK: Rgb = Rgb::new(0, 0, 0);

/// How an object VectorCraft computes as it draws it becomes paths.
const EXPAND: &str = "Make paths of it with Object › Expand.";

/// How what one of VectorCraft's effects draws becomes paths.
const EXPAND_EFFECT: &str = "Make paths of what the effect draws with Object › Expand Appearance.";

/// Where StitchCraft's effects sew: not on one of an object's fills or strokes, which VectorCraft lets an
/// effect sit on too.
pub(crate) const ON_THE_OBJECT: &str = "Apply StitchCraft's effects to the object itself.";

/// How a stroke as VectorCraft draws it becomes shapes.
const OUTLINE: &str = "Make shapes of the stroke as it is drawn with Object › Path › Outline Stroke, and stitch those.";

/// What a `.vectorcraft` file holds for StitchCraft.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorCraft {
    /// Every object that sews, in stitching order, with the settings the document keeps.
    pub design: Design,
    /// The machine the document keeps, when it keeps one StitchCraft has ([`crate::settings`]).
    pub machine: Option<&'static MachineProfile>,
    /// What was left out or simplified, in document order, and then what of the settings didn't read.
    pub warnings: Vec<Diagnostic>,
    /// How many of the design's elements are automatic only because the reading's `auto` asked: those of
    /// objects no StitchCraft effect reaches, the Auto effect included. A host that digitizes a document
    /// automatically by default ([`crate::AUTO_BY_DEFAULT`]) says how many (`REQ-AUTO-165`).
    pub by_default: usize,
}

/// The design in the `.vectorcraft` file `bytes`, read within `budget`. Fails with `SC-E0806` when the file
/// cannot be read, and with `SC-E0004` when reading it needs more work than the budget allows.
pub fn read(bytes: &[u8], budget: &Budget) -> Result<VectorCraft, Diagnostic> {
    read_with(bytes, budget, Reading::default())
}

/// The design in the `.vectorcraft` file `bytes`, read within `budget` as `reading` asks: with `auto`, an
/// object without StitchCraft effects, its own or a group's or a layer's around it, is an automatic element
/// (`REQ-AUTO-001`), as one the Auto effect reaches is without it (`REQ-VC-016`), and with `sort_colours`
/// every element sews in the order automatic digitizing chooses (`REQ-AUTO-011`). Fails as [`read`] does.
pub fn read_with(bytes: &[u8], budget: &Budget, reading: Reading) -> Result<VectorCraft, Diagnostic> {
    read_in(bytes, budget, reading, &mut BuiltIn::new(&[]))
}

/// As [`read_with`], with the embroidery fonts of `fonts`: a text object with StitchCraft's Lettering effect
/// sews as lettering sets its text in the font the effect names (`REQ-VC-026`). A text whose font `fonts`
/// doesn't have is left out with `SC-W1111`, as every such text is by [`read_with`], which has no fonts.
pub fn read_in(bytes: &[u8], budget: &Budget, reading: Reading, fonts: &mut dyn Fonts) -> Result<VectorCraft, Diagnostic> {
    let mut meter = budget.meter();
    let json = container::json(bytes, &mut meter)?;
    let file: wire::File = serde_json::from_slice(&json).map_err(|e| unreadable(&format!("Its JSON does not read: {e}.")))?;
    let (settings, labels, read) = (DesignSettings::default(), Labels::default(), json.len());
    let mut fonts = written::Written::of(fonts, file.document.as_ref().map_or(&[][..], |document| &document.layers), &mut meter)?;
    let mut reader = Reader {
        meter,
        budget,
        fonts: &mut fonts,
        labels,
        objects: 0,
        elements: Vec::new(),
        warnings: Vec::new(),
        auto: reading.auto,
        marked_as_drawn: reading.marked_as_drawn,
        settings,
        copied: 0,
        read,
        held: 0,
        places: Vec::new(),
        lettered: BTreeSet::new(),
        guides: Vec::new(),
        ungrouped: BTreeSet::new(),
        by_default: BTreeSet::new(),
    };
    reader.header(file.format.as_deref(), file.version.as_ref())?;
    let document = file.document.ok_or_else(|| unreadable("It holds no document."))?;
    let mut unread = Vec::new();
    let kept = settings::kept(document.unknown.plugin_data.as_ref(), &mut unread);
    reader.settings = kept.settings;
    for layer in &document.layers {
        reader.node(layer, &Around::default())?;
    }
    reader.placed();
    let (mut warnings, ungrouped, by_default) = (reader.warnings, reader.ungrouped, reader.by_default);
    warnings.extend(unread);
    // The objects named stitch:keep are marks, never sewn (`REQ-VC-031`), and the paths named stitch:guide
    // are guides of the design (`REQ-VC-032`).
    let taken = mark::taken_out(reader.elements);
    let mut design = Design::new(taken.elements, reader.settings)?.read_as(reading);
    design.marks = taken.marks;
    design.guides = reader.guides.into_iter().chain(taken.guides).collect();
    // A guide its group doesn't use is unused only when no automatic area can follow it.
    if design.elements().iter().any(|element| element.automatic) {
        warnings = warnings.into_iter().enumerate().filter(|(at, _)| !ungrouped.contains(at)).map(|(_, warning)| warning).collect();
    }
    // Text in pictures: what lies inside each object named `stitch:text` becomes lettering (`REQ-VC-028`).
    let (fonts, mut lettered) = (reader.fonts, reader.lettered);
    let choices = fonts.choices();
    let mut found = |name: &str, text: &str, budget: &Budget| crate::lettering::found_for(&mut *fonts, name, text, budget);
    let (design, said) = pictures::replace_among(design, &[], &mut found, &choices, &mut lettered, budget)?;
    warnings.extend(said);
    let by_default = design.elements().iter().filter(|element| element.automatic && by_default.contains(&element.id)).count();
    Ok(VectorCraft { design, machine: kept.machine, warnings, by_default })
}

/// The machine the VectorCraft document `bytes` keeps, read within `budget` before the document itself, so
/// that the design can be planned for it; `None` when it keeps none StitchCraft has, or doesn't read.
/// [`read`] says what doesn't.
pub fn machine(bytes: &[u8], budget: &Budget) -> Option<&'static MachineProfile> {
    let json = container::json(bytes, &mut budget.meter()).ok()?;
    let file: wire::Kept = serde_json::from_slice(&json).ok()?;
    settings::kept(file.document?.unknown.plugin_data.as_ref(), &mut Vec::new()).machine
}

/// `SC-E0004` for a file that needs more work than the budget allows.
pub(crate) fn exhausted() -> Diagnostic {
    Diagnostic::new(Code::BudgetExhausted, "Reading the VectorCraft file needed more work than the budget allows.")
}

/// A StitchCraft live effect, by the stitch family its id names.
enum Ours<'a> {
    /// One of the stitch families, with the effect's parameters.
    Family(Family, &'a Value),
    /// The Auto effect ([`AUTO`]), with its parameters: the settings of automatic digitizing's rules.
    Auto(&'a Value),
    /// A StitchCraft effect that names neither, such as a newer version's.
    Other(&'a str),
}

/// The StitchCraft effect `effect` is, if it is one.
fn ours(effect: &Effect) -> Option<Ours<'_>> {
    let name = effect_name(&effect.id)?;
    if name == AUTO {
        return Some(Ours::Auto(&effect.params));
    }
    Some(Family::ALL.iter().find(|f| f.id() == name).map_or(Ours::Other(name), |f| Ours::Family(*f, &effect.params)))
}

/// What an Auto effect beside a stitch effect on `who`, an object, a group or a layer, says: the stitch
/// effect says how it sews (`REQ-VC-016`).
fn beside_auto(who: &str) -> String {
    format!("{who} has StitchCraft's Auto effect beside a stitch effect, which says how it sews: the Auto effect is not used.")
}

/// How an Auto effect beside a stitch effect is used.
const BESIDE_AUTO: &str = "Remove the Auto effect, or the stitch effects to let StitchCraft choose the stitches.";

/// An object's style of stroke: its width, how it turns corners and how it ends.
type Style = (Mm, Join, Cap);

/// The visible StitchCraft effects of an object, or of the groups and layers around it, in their order,
/// each with its parameters.
type Effects<'a> = Vec<(Family, &'a Value)>;

/// What the groups and layers around an object give it.
#[derive(Default)]
struct Around<'a> {
    /// The StitchCraft stitch effects of the nearest that has any, shared by everything inside it.
    effects: Rc<[(Family, &'a Value)]>,
    /// The parameters of the Auto effect of the nearest that has a StitchCraft effect, if it has one:
    /// without stitch effects there, which say how what is inside it sews, everything inside it is
    /// automatic, with these settings (`REQ-VC-016`).
    auto: Option<&'a Value>,
    /// How many of them have StitchCraft effects.
    levels: u32,
    /// The paints of the groups and layers around that paint, the outermost first: none for a clip group's
    /// clipping object, which no group paints.
    painters: Rc<[Rc<Paints<'a>>]>,
    /// Whether the object is a clip group's clipping object, which VectorCraft paints only when it is a
    /// path, a compound path or text.
    clipping: bool,
    /// Where the nearest start and end markers grouped with it place its fills and satin columns
    /// (`REQ-VC-009`).
    hints: Hints,
    /// The markers that give those places, which are said nothing of.
    markers: Rc<[&'a Node]>,
    /// The clips of the clip groups and clipping layers around it, which cut its elements.
    clips: Clips,
}

/// The clips of the clip groups and the clipping layers around an object, the nearest first, each its
/// clipping object's area ([`clip`]), and what each element they cut is charged for holding them: a unit for
/// each clip, and one for each segment of the clips, which the engine cuts the element by.
#[derive(Clone, Default)]
struct Clips {
    /// The clips.
    list: Rc<[Clip]>,
    /// The units each element they cut is charged.
    cost: u64,
}

impl Clips {
    /// These clips with `clip`, of `segments` segments, the nearest.
    fn with(&self, clip: &Clip, segments: u64) -> Clips {
        let list = std::iter::once(clip).chain(self.list.iter()).cloned().collect();
        Clips { list, cost: self.cost.saturating_add(segments).saturating_add(1) }
    }
}

/// A group's or a layer's own paints, which VectorCraft paints its contents with: the items before the
/// Contents row of its Appearance panel (`contents_index`) under them, and the others over them, all of
/// them by default. What is said of them is said of the group.
struct Paints<'a> {
    /// The group's label.
    label: String,
    /// The paints under its contents.
    below: Part<'a>,
    /// The paints over its contents.
    above: Part<'a>,
}

/// Paints in the order VectorCraft draws them, the last on top, and the fill and the stroke an effect
/// takes from them ([`Reader::fill_of`], [`Reader::stroke_of`]).
struct Part<'a> {
    /// The topmost fill VectorCraft draws, an opaque one before others, and whether it is opaque.
    fill: Option<(&'a Item, bool)>,
    /// The topmost stroke, the same way.
    stroke: Option<(&'a Item, bool)>,
    /// The thread of `fill`, found once.
    fill_thread: OnceCell<Option<Thread>>,
    /// The thread of `stroke`, with its width and join, found once.
    stroke_thread: OnceCell<Option<(Thread, Style)>>,
}

impl<'a> Part<'a> {
    fn new(items: &'a [Item]) -> Self {
        Part { fill: topmost(items, "fill"), stroke: topmost(items, "stroke"), fill_thread: OnceCell::new(), stroke_thread: OnceCell::new() }
    }

    /// Whether it paints anything.
    fn paints(&self) -> bool {
        self.fill.is_some() || self.stroke.is_some()
    }
}

/// The topmost of `items` of the `kind` given, `fill` or `stroke`, that VectorCraft draws: the topmost
/// opaque one if there is one, as one of opacity under 1 lets what is under it show. With whether it is
/// opaque.
fn topmost<'a>(items: &'a [Item], kind: &str) -> Option<(&'a Item, bool)> {
    let candidates = || items.iter().rev().filter(move |item| item.kind == kind && drawn(item));
    let opaque = |item: &&Item| item.opacity.is_none_or(|opacity| opacity >= 1.0);
    candidates().find(opaque).map(|item| (item, true)).or_else(|| candidates().next().map(|item| (item, false)))
}

/// The paints the StitchCraft effects on one object take their thread and stroke from, in the order
/// VectorCraft draws them, the topmost first, each with the label of the object or the group whose they
/// are ([`painting`]).
type Painting<'p, 'a> = Vec<(&'p str, &'p Part<'a>)>;

/// The paints over the object `label`, whose own are `own`, the topmost first: the paints of the groups
/// around it over their contents, the outermost first, then its own, then the groups' paints under their
/// contents, the innermost first. Each group paints what it holds after the effects of the groups around
/// it have run, and the object's own paints what its own effects draw too.
fn painting<'p, 'a>(label: &'p str, own: &'p Part<'a>, around: &'p Around<'a>) -> Painting<'p, 'a> {
    let above = |p: &'p Rc<Paints<'a>>| (p.label.as_str(), &p.above);
    let below = |p: &'p Rc<Paints<'a>>| (p.label.as_str(), &p.below);
    around.painters.iter().map(above).chain(std::iter::once((label, own))).chain(around.painters.iter().rev().map(below)).collect()
}

/// The first of `painting`'s paints whose fill or stroke, as `of` takes it, is opaque, or else the first
/// that has one.
fn first_of<'p, 'a>(painting: &Painting<'p, 'a>, of: impl Fn(&Part<'a>) -> Option<(&'a Item, bool)>) -> Option<(&'p str, &'p Part<'a>)> {
    let opaque = painting.iter().find(|(_, part)| of(part).is_some_and(|(_, opaque)| opaque));
    opaque.or_else(|| painting.iter().find(|(_, part)| of(part).is_some())).copied()
}

/// Whether VectorCraft draws nothing of `node`, a path or a compound path that the StitchCraft effects of
/// the groups `around` reach: it has none of its own, and neither its own paints nor the groups' paint it.
fn unseen(node: &Node, around: &Around) -> bool {
    node.kind.as_ref().is_some_and(|kind| !kind.guide && matches!(kind.name.as_str(), "path" | "compound"))
        && !around.effects.is_empty()
        && !node.appearance.effects.iter().any(|effect| effect.visible && matches!(ours(effect), Some(Ours::Family(..))))
        && !Part::new(&node.appearance.items).paints()
        && !around.painters.iter().any(|p| p.above.paints() || p.below.paints())
}

/// What a name that begins with `stitch:` asks of StitchCraft (`REQ-VC-009`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Marker {
    /// Leave the object out, with everything in it.
    Ignore,
    /// Where the shape grouped with the marker starts.
    Start,
    /// Where it ends.
    End,
    /// The point it aims at: where its ripple stitch shrinks to (`REQ-RIP-002`), or what its circular fill
    /// turns round (`REQ-FILL-CIR-008`).
    Target,
    /// The line its ripple stitch's copies follow (`REQ-RIP-012`, `REQ-RIP-013`), and its guided fill's rows
    /// (`REQ-VC-023`).
    Guide,
    /// The line across its ripple stitch that sets a satin guide's copies (`REQ-RIP-014`).
    Anchor,
    /// The design's origin, which goes to the hoop's centre.
    Origin,
    /// The design's stop position, where the frame moves before each stop.
    StopPosition,
    /// Where the routing filters start a route (`REQ-VC-019`), which `stitch export` leaves out.
    RouteStart,
    /// Where they end it.
    RouteEnd,
    /// Text in a picture: what lies inside the object is replaced by lettering of the note after the word
    /// (`REQ-VC-028`).
    Text,
    /// A mark: the parts of automatic areas wholly inside the object sew by their width where they would
    /// merge into a neighbour, and the object is never sewn (`REQ-VC-031`).
    Keep,
    /// No marker StitchCraft reads.
    Unknown,
}

/// The word after `stitch:` of each marker StitchCraft reads.
const MARKERS: [(&str, Marker); 12] = [
    ("ignore", Marker::Ignore),
    ("start", Marker::Start),
    ("end", Marker::End),
    ("target", Marker::Target),
    ("guide", Marker::Guide),
    ("anchor", Marker::Anchor),
    ("origin", Marker::Origin),
    ("stop-position", Marker::StopPosition),
    ("route-start", Marker::RouteStart),
    ("route-end", Marker::RouteEnd),
    ("text", Marker::Text),
    ("keep", Marker::Keep),
];

/// Which end of a route an object marks, as the routing filters read its name (`REQ-VC-019`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteMarker {
    /// `stitch:route-start`: where a route starts.
    Start,
    /// `stitch:route-end`: where it ends.
    End,
}

/// The end of a route an object named `name` marks, read as every marker's name is read;
/// `None` for any other name.
pub fn route_marker(name: &str) -> Option<RouteMarker> {
    match marker(name)? {
        Marker::RouteStart => Some(RouteMarker::Start),
        Marker::RouteEnd => Some(RouteMarker::End),
        _ => None,
    }
}

/// The marker `name` is: `stitch:` and a word, after any white space, alone or followed by white space and a
/// note, in any mix of upper and lower case. `None` for a name that doesn't begin with `stitch:`.
fn marker(name: &str) -> Option<Marker> {
    const PREFIX: &str = "stitch:";
    let name = name.trim_start();
    if !name.get(..PREFIX.len())?.eq_ignore_ascii_case(PREFIX) {
        return None;
    }
    let word = name.get(PREFIX.len()..)?.split(char::is_whitespace).next().unwrap_or_default();
    Some(MARKERS.iter().find(|(known, _)| word.eq_ignore_ascii_case(known)).map_or(Marker::Unknown, |&(_, marker)| marker))
}

/// The paths of a marker of kind `own`: its own, or a compound path's paths, which are its subpaths.
fn marker_data(own: Option<&Kind>) -> Vec<&PathData> {
    let Some(own) = own else { return Vec::new() };
    match own.name.as_str() {
        "compound" => own.children.iter().filter_map(|c| c.kind.as_ref()).filter(|k| k.name == "path").filter_map(|k| k.path.as_ref()).collect(),
        _ => own.path.iter().collect(),
    }
}

/// The kind of `node`, unless it is a layer or a group, which is never a marker.
fn kind_of(node: &Node) -> Option<&Kind> {
    node.kind.as_ref().filter(|kind| !matches!(kind.name.as_str(), "layer" | "group"))
}

/// The markers StitchCraft reads, as a sentence names them: `stitch:ignore, stitch:start and stitch:end`.
fn markers_read() -> String {
    let names: Vec<String> = MARKERS.iter().map(|(word, _)| format!("stitch:{word}")).collect();
    names.split_last().map(|(last, rest)| format!("{} and {last}", rest.join(", "))).unwrap_or_default()
}

struct Reader<'f> {
    meter: Meter,
    /// The budget the document is read within, which setting a text has again, as a routing filter has.
    budget: &'f Budget,
    /// Where the fonts are that the texts with the Lettering effect name ([`crate::lettering`]).
    fonts: &'f mut dyn Fonts,
    labels: Labels,
    /// How many objects the walk has met: the number of an object without an id.
    objects: u64,
    elements: Vec<Element>,
    warnings: Vec<Diagnostic>,
    /// Whether an object without StitchCraft effects is an automatic element (`--auto`).
    auto: bool,
    /// Whether such an object grouped with a start or an end marker sews as drawn all the same.
    marked_as_drawn: bool,
    /// The design's settings, which the document keeps ([`settings`]): automatic digitizing chooses a
    /// stroke's stitches by them.
    settings: DesignSettings,
    /// The bytes of the names and settings copied into the elements so far, at most [`MAX_BYTES`].
    copied: usize,
    /// The bytes of JSON read.
    read: usize,
    /// The bytes of the paths copied into the elements so far, at most [`HELD_PER_BYTE`] for each byte read.
    held: usize,
    /// The origin and stop position markers met, in order, each with its label and its place, if it reads.
    places: Vec<(Marker, String, Option<Point>)>,
    /// The folders of the fonts whose reader's words were passed on, each once.
    lettered: BTreeSet<String>,
    /// The paths named stitch:guide, the design's guides wherever they lie (`REQ-VC-032`).
    guides: Vec<Mark>,
    /// The ids of the elements that are automatic only because `auto` asked.
    by_default: BTreeSet<ElementId>,
    /// Where among the warnings each guide its group doesn't use is said: said only when the design has no
    /// automatic shape.
    ungrouped: BTreeSet<usize>,
}

impl Reader<'_> {
    /// Checks the file's format and its version, which may be newer than the adapter reads.
    fn header(&mut self, format: Option<&str>, version: Option<&Value>) -> Result<(), Diagnostic> {
        match format {
            Some("vectorcraft" | "drawcraft") => {}
            Some(other) => return Err(unreadable(&format!("It names the format {}, where VectorCraft names `vectorcraft`.", quoted(other)))),
            None => return Err(unreadable("It names no format, where VectorCraft names `vectorcraft`.")),
        }
        let version =
            version.and_then(Value::as_u64).filter(|v| *v >= 1).ok_or_else(|| unreadable("Its format version is not a whole number from 1."))?;
        if version > FORMAT {
            let message = format!(
                "The file is in format {version}, newer than format {FORMAT}, the newest StitchCraft reads: it is read as format {FORMAT}, and what is newer may be left out."
            );
            self.warn(Code::VcNewerFormat, None, message, Some("Compare the stitches with the drawing."));
        }
        Ok(())
    }

    fn charge(&mut self, units: u64) -> Result<(), Diagnostic> {
        self.meter.charge(units).map_err(|_| exhausted())
    }

    /// The design's origin and stop position from the markers met (`REQ-ASM-005`): the one of each kind, at
    /// the middle of its anchors, where one with no point that reads is named and places nothing. 2 origins,
    /// or 2 stop positions in a design that stops, are an error (`SC-E0819`), as Ink/Stitch's commands are.
    fn placed(&mut self) {
        reach!("REQ-ASM-005");
        let stops = self.elements.iter().any(stops_after);
        for (marked, noun) in [(Marker::Origin, "origin"), (Marker::StopPosition, "stop-position")] {
            let found: Vec<(String, Option<Point>)> =
                self.places.iter().filter(|(kind, _, _)| *kind == marked).map(|(_, label, at)| (label.clone(), *at)).collect();
            match found.as_slice() {
                [] => {}
                [(_, Some(at))] if marked == Marker::Origin => self.settings.origin = Some(*at),
                [(_, Some(at))] => self.settings.stop_position = Some(*at),
                [(label, None)] => {
                    let message = format!("The object named stitch:{noun} has no point that reads, so it places nothing.");
                    self.feature(label, message, Some(UNUSABLE_HINT));
                }
                several if marked == Marker::Origin || stops => {
                    let has = if marked == Marker::Origin { "" } else { ", and the design stops" };
                    let message = format!("The document has {} objects named stitch:{noun}{has}: which one counts isn't known.", several.len());
                    self.warn(Code::OriginOrStopPositionTwice, None, message, Some("Rename all but one."));
                }
                _ => {}
            }
        }
    }

    /// One object and what is inside it, inside groups and layers whose StitchCraft effects are `around`.
    fn node<'a>(&mut self, node: &'a Node, around: &Around<'a>) -> Result<(), Diagnostic> {
        let appearance = &node.appearance;
        let effects = appearance.effects.len() + appearance.items.iter().map(|item| item.effects.len()).sum::<usize>();
        self.charge(1 + (appearance.items.len() + effects) as u64)?;
        self.objects += 1;
        let base = node.id.map_or_else(|| format!("#{}", self.objects), |id| id.to_string());
        let label = self.labels.claim(base, &mut self.meter).map_err(|_| exhausted())?;
        // VectorCraft draws nothing for these, and nothing is said.
        let clipped_away = around.clipping && !node.kind.as_ref().is_some_and(|kind| matches!(kind.name.as_str(), "path" | "compound" | "text"));
        if !node.visible || !shows(node.opacity) || clipped_away || unseen(node, around) {
            return Ok(());
        }
        // Then the name, which can leave the object out or mark where a shape starts or ends. A group or a
        // layer holds the shapes, and is never a marker itself.
        if let Some(marked) = node.name.as_deref().and_then(marker) {
            let container = node.kind.as_ref().map(|kind| kind.name.as_str()).filter(|kind| matches!(*kind, "layer" | "group"));
            let shown = called(node, &container.map_or_else(|| "The object".to_string(), |kind| format!("The {kind}")));
            let (what, noun) = match marked {
                Marker::Start => ("where the shapes grouped with it start", "start"),
                Marker::Target => ("the point the shapes grouped with it aim at", "target"),
                Marker::Guide => ("the line the ripple stitches and guided fills grouped with it follow", "guide"),
                Marker::Anchor => ("the line across the ripple stitches and guided fills grouped with it", "anchor"),
                Marker::Origin => ("", "origin"),
                Marker::StopPosition => ("", "stop-position"),
                Marker::RouteStart => ("", "route-start"),
                Marker::RouteEnd => ("", "route-end"),
                _ => ("where the shapes grouped with it end", "end"),
            };
            match (marked, container) {
                // The routing filters read it, and it is never stitched.
                (Marker::RouteStart | Marker::RouteEnd, None) => return Ok(()),
                (Marker::Origin | Marker::StopPosition, None) => {
                    // It places the design's origin or stop position, wherever it is, and is not stitched.
                    let data: Vec<&PathData> = node.kind.iter().flat_map(|kind| &kind.path).collect();
                    let at = geometry::middle(&data, &mut self.meter).map_err(|_| exhausted())?;
                    self.places.push((marked, label, at));
                    return Ok(());
                }
                (Marker::Ignore, _) => {
                    let message = format!("{shown} is named stitch:ignore, and is left out with everything in it.");
                    self.warn(Code::VcObjectIgnored, Some(&label), message, Some("Rename it to stitch it."));
                    return Ok(());
                }
                (Marker::Guide, None) => {
                    // It is a guide of the design too, wherever it lies, which needs no paint, and it is not
                    // stitched (`REQ-VC-032`).
                    let data = marker_data(kind_of(node));
                    if let Ok(path) = geometry::path(&data, &mut self.meter).map_err(|_| exhausted())?
                        && !path.subpaths.is_empty()
                        && let Ok(id) = ElementId::new(format!("vc:{label}"))
                    {
                        self.guides.push(Mark { id, shape: Shape::stroke(path) });
                    }
                    if !around.markers.iter().any(|used| std::ptr::eq(*used, node)) {
                        let message = format!(
                            "{shown} would mark {what}, and is not stitched. It is not used: it has no point that reads, or another \
                             {noun} marker in its group comes first."
                        );
                        self.ungrouped.insert(self.warnings.len());
                        self.feature(&label, message, Some(&format!("Keep one {noun} marker in a group, drawn as a small path.")));
                    }
                    return Ok(());
                }
                (Marker::Start | Marker::End | Marker::Target | Marker::Anchor, None) => {
                    // The group it is in places its shapes there, and it is not stitched.
                    if !around.markers.iter().any(|used| std::ptr::eq(*used, node)) {
                        let message = format!(
                            "{shown} would mark {what}, and is not stitched. It is not used: it has no point that reads, or another \
                             {noun} marker in its group comes first."
                        );
                        self.feature(&label, message, Some(&format!("Keep one {noun} marker in a group, drawn as a small path.")));
                    }
                    return Ok(());
                }
                (Marker::Start | Marker::End | Marker::Target | Marker::Guide | Marker::Anchor, Some(kind)) => {
                    let message = format!("{shown} is named as a {noun} marker, which a {kind} can't be, and the name is ignored.");
                    self.feature(&label, message, Some(&format!("Name a small path grouped with the shape stitch:{noun}.")));
                }
                (Marker::Origin | Marker::StopPosition | Marker::RouteStart | Marker::RouteEnd, Some(kind)) => {
                    let message = format!("{shown} is named stitch:{noun}, which a {kind} can't be, and the name is ignored.");
                    self.feature(&label, message, Some(&format!("Name a small path stitch:{noun}.")));
                }
                // The path is read as any is, with its name: its text is set once the design is read.
                (Marker::Text, None) => {}
                (Marker::Text, Some(kind)) => {
                    let message = format!("{shown} is named as a text marker, which a {kind} can't be, and the name is ignored.");
                    self.feature(
                        &label,
                        message,
                        Some("Name a shape drawn round the letters, or a line drawn through them, stitch:text and the text."),
                    );
                }
                // The path is read as any is, with its name, and taken out as a mark once the design is read.
                (Marker::Keep, None) => {}
                (Marker::Keep, Some(kind)) => {
                    let message = format!("{shown} is named stitch:keep, which a {kind} can't be, and the name is ignored.");
                    self.feature(&label, message, Some("Name a shape drawn round the parts to keep, or a line drawn along them, stitch:keep."));
                }
                (Marker::Unknown, _) => {
                    let message = format!("{shown} begins with stitch:, which names no marker StitchCraft reads, and the name is ignored.");
                    self.feature(&label, message, Some(&format!("StitchCraft reads {}.", markers_read())));
                }
            }
        }
        if node.mask.is_some() {
            self.feature(&label, format!("{} has an opacity mask, which is not applied: it is stitched whole.", called(node, "The object")), None);
        }
        let Some(kind) = &node.kind else {
            self.feature(&label, format!("{} has no kind, and is not stitched.", called(node, "An object")), None);
            return Ok(());
        };
        match kind.name.as_str() {
            "layer" if kind.template => {
                let message =
                    format!("{} is a template, which VectorCraft shows dimmed and doesn't print, so it is not stitched.", called(node, "A layer"));
                self.warn(Code::VcNotPrinted, Some(&label), message, Some("Turn its Template option off in Layer Options to stitch it."));
            }
            "layer" if !kind.printable => {
                let message = format!("{} doesn't print, so it is not stitched.", called(node, "A layer"));
                self.warn(Code::VcNotPrinted, Some(&label), message, Some("Turn its Print option on in Layer Options to stitch it."));
            }
            "group" if self.seam_fills(node, kind, &label) => {}
            "layer" | "group" => self.container(node, kind, &label, around)?,
            "path" if kind.guide => {
                let message = format!("{} is a guide, which VectorCraft doesn't print, so it is not stitched.", called(node, "A path"));
                self.warn(Code::VcNotPrinted, Some(&label), message, Some("Release the guide to stitch it."));
            }
            "path" => self.shape(node, &label, &kind.path.iter().collect::<Vec<_>>(), kind.rule.as_deref(), around)?,
            "compound" => self.compound(node, kind, &label, around)?,
            "text" => self.text(node, kind, &label, around)?,
            "image" => {
                let message = format!("{} is not stitched.", called(node, "An image"));
                self.feature(&label, message, Some("Trace it, or draw over it, to stitch it."));
            }
            "symbolinstance" => {
                let message = format!("{} is not stitched.", called(node, "A symbol"));
                self.feature(&label, message, Some("Make paths of it with Break Link to Symbol, in the Symbols panel."));
            }
            "blend" | "envelope" | "mesh" | "repeat" | "placeddocument" | "intertwine" => {
                let (what, hint) = match kind.name.as_str() {
                    "blend" => ("A blend", EXPAND),
                    "envelope" => ("An envelope", EXPAND),
                    "mesh" => ("A gradient mesh", "Draw over it to stitch it."),
                    "repeat" => ("A repeat", EXPAND),
                    "placeddocument" => ("A placed document", EXPAND),
                    _ => ("An Intertwine object", "Give its objects back with Object › Intertwine › Release to stitch them."),
                };
                let message = format!("{} is not stitched: VectorCraft computes what it draws as it draws it.", called(node, what));
                self.feature(&label, message, Some(hint));
            }
            other => {
                let message =
                    format!("{} is of the kind {}, which StitchCraft doesn't read, and is not stitched.", called(node, "An object"), quoted(other));
                self.feature(&label, message, None);
            }
        }
        Ok(())
    }

    /// A layer or a group: its children in order, but a Shaper group's first, the sources it shows the
    /// shapes of. Its StitchCraft effects reach the paths inside it, which `around` adds to.
    fn container<'a>(&mut self, node: &'a Node, kind: &'a Kind, label: &str, around: &Around<'a>) -> Result<(), Diagnostic> {
        let who = called(node, if kind.name == "layer" { "A layer" } else { "A group" });
        // A clip group's or a clipping layer's first object clips the others.
        let clipped = self.clip(kind, label, &who)?;
        let appearance = &node.appearance;
        let paints = appearance.items.iter().any(drawn).then(|| {
            let message = format!(
                "{who} has fills or strokes of its own, which VectorCraft paints what it holds with. They are not stitched as shapes \
                 of their own, and give their thread and stroke to the StitchCraft effects they paint."
            );
            self.feature(label, message, Some("Make objects of them with Object › Expand Appearance."));
            let (below, above) = appearance.items.split_at(appearance.contents_index.unwrap_or(0).min(appearance.items.len()));
            Rc::new(Paints { label: label.to_string(), below: Part::new(below), above: Part::new(above) })
        });
        let unused = |id: &str| format!("{who} has the effect {id}, which is not applied to what it holds.");
        let hint = "Apply effects to the paths inside, or make paths of what they draw with Object › Expand Appearance.";
        let (effects, auto) = self.effects(node, label, unused, hint);
        self.chained(label, &who, effects.len());
        if auto.is_some() && !effects.is_empty() {
            self.feature(label, beside_auto(&who), Some(BESIDE_AUTO));
        }
        let gives = !effects.is_empty() || auto.is_some();
        // Its own markers place what it holds, before those of the groups around it. Its hints differ from
        // theirs only where it has markers of its own.
        let (hints, markers) = self.markers(kind)?;
        let hints = Hints {
            start: hints.start.or(around.hints.start),
            end: hints.end.or(around.hints.end),
            target: hints.target.or(around.hints.target),
            guide: hints.guide.or_else(|| around.hints.guide.clone()),
            anchor: hints.anchor.or_else(|| around.hints.anchor.clone()),
        };
        let placed = !markers.is_empty();
        let markers: Rc<[&'a Node]> = if markers.is_empty() { Rc::clone(&around.markers) } else { markers.into() };
        let inside = (gives || paints.is_some() || placed || clipped.is_some()).then(|| Around {
            auto: if gives { auto } else { around.auto },
            effects: if gives { effects.into() } else { Rc::clone(&around.effects) },
            levels: around.levels.saturating_add(u32::from(gives)),
            painters: match paints {
                Some(paints) => around.painters.iter().cloned().chain([paints]).collect(),
                None => Rc::clone(&around.painters),
            },
            clipping: false,
            hints,
            markers: Rc::clone(&markers),
            clips: match &clipped {
                Some((clip, segments)) => around.clips.with(clip, *segments),
                None => around.clips.clone(),
            },
        });
        let inside = inside.as_ref().unwrap_or(around);
        // VectorCraft runs the StitchCraft effects that reach the clipping object on it, and clips to the
        // stitches they draw ([`clip`]).
        if clipped.as_ref().is_some_and(|(clip, _)| !clip.shapes.is_empty()) && (!inside.effects.is_empty() || inside.auto.is_some()) {
            let message = format!(
                "{who} clips what it holds to an object that StitchCraft's effects reach too. VectorCraft clips to the stitches they \
                 draw of it, and what sews is cut to the object as it is drawn, which the preview doesn't show."
            );
            self.feature(label, message, Some("Apply StitchCraft's effects to the objects it clips, not to it or to a group around it."));
        }
        for (k, child) in kind.children.iter().enumerate() {
            match (k, kind.clip, node.shaper.is_some()) {
                // A clip group's first object is its clipping object. VectorCraft runs the effects of the
                // groups around it on it too, and paints it with its own paints alone. Its own clip doesn't
                // cut it, and the clips around the group do.
                (0, true, _) => {
                    let clipping = Around {
                        effects: Rc::clone(&inside.effects),
                        auto: inside.auto,
                        levels: inside.levels,
                        painters: Rc::default(),
                        clipping: true,
                        hints: inside.hints.clone(),
                        markers: Rc::clone(&inside.markers),
                        clips: around.clips.clone(),
                    };
                    self.node(child, &clipping)?;
                }
                // A Shaper group's first object holds the sources it shows the shapes of.
                (0, false, true) => {}
                _ => self.node(child, inside)?,
            }
        }
        Ok(())
    }

    /// The start, end, target, guide and anchor markers among `kind`'s children, a group's or a layer's
    /// (`REQ-VC-009`): the first of each kind that shows and has a point that reads gives where the fills and
    /// satin columns it holds start or end, or the point its ripple stitches and circular fills aim at, the
    /// middle of its anchors ([`geometry::middle`]). A guide gives the line its ripple stitches' copies follow,
    /// its path, a satin guide where it has several subpaths, and the line its guided fills copy, its first
    /// subpath, and an anchor its path, whose first subpath's start and end place a ripple's copies and which
    /// starts a guided fill's closed rows where it crosses them (`REQ-RIP-012` to `REQ-RIP-014`, `REQ-VC-023`,
    /// `REQ-FILL-GDD-012`). Each such marker is used.
    fn markers<'a>(&mut self, kind: &'a Kind) -> Result<(Hints, Vec<&'a Node>), Diagnostic> {
        let (mut hints, mut used) = (Hints::default(), Vec::new());
        for child in &kind.children {
            let Some(marked @ (Marker::Start | Marker::End | Marker::Target | Marker::Guide | Marker::Anchor)) =
                child.name.as_deref().and_then(marker)
            else {
                continue;
            };
            // A group or a layer is never a marker, and one that doesn't show places nothing.
            let Some(own) = child.kind.as_ref().filter(|k| !matches!(k.name.as_str(), "layer" | "group")) else { continue };
            let taken = match marked {
                Marker::Start => hints.start.is_some(),
                Marker::End => hints.end.is_some(),
                Marker::Target => hints.target.is_some(),
                Marker::Guide => hints.guide.is_some(),
                _ => hints.anchor.is_some(),
            };
            if taken || !child.visible || !shows(child.opacity) {
                continue;
            }
            let data = marker_data(Some(own));
            let found = match marked {
                Marker::Guide | Marker::Anchor => {
                    let Ok(path) = geometry::path(&data, &mut self.meter).map_err(|_| exhausted())? else { continue };
                    if path.subpaths.is_empty() {
                        continue;
                    }
                    if marked == Marker::Anchor {
                        hints.anchor = Some(path);
                    } else {
                        let (_, join, _) = stroke_style(None, None, None, None);
                        hints.guide = Some(Guide { path, width: Mm::ZERO, join, params: ParamSet::new() });
                    }
                    true
                }
                _ => {
                    let at = geometry::middle(&data, &mut self.meter).map_err(|_| exhausted())?;
                    let place = match marked {
                        Marker::Start => &mut hints.start,
                        Marker::End => &mut hints.end,
                        _ => &mut hints.target,
                    };
                    *place = at;
                    at.is_some()
                }
            };
            if found {
                used.push(child);
            }
        }
        Ok((hints, used))
    }

    /// The visible StitchCraft stitch effects of `node`, in their order, and the parameters of its first
    /// visible Auto effect. A StitchCraft effect that is neither is named, and so is each of VectorCraft's
    /// own effects: `unused` says what becomes of the one whose quoted id it is given, and `hint` how to
    /// stitch what it draws. An Auto effect after the first is named too, unused.
    fn effects<'a>(&mut self, node: &'a Node, label: &str, unused: impl Fn(&str) -> String, hint: &str) -> (Effects<'a>, Option<&'a Value>) {
        let (mut effects, mut auto) = (Vec::new(), None);
        for effect in node.appearance.effects.iter().filter(|e| e.visible) {
            match ours(effect) {
                Some(Ours::Family(family, params)) => effects.push((family, params)),
                Some(Ours::Auto(params)) if auto.is_none() => auto = Some(params),
                Some(Ours::Auto(_)) => self.feature(label, "A second StitchCraft Auto effect is not used: the first is.".to_string(), None),
                Some(Ours::Other(name)) => {
                    let message = format!("The StitchCraft effect {} stitches nothing, and is not used.", quoted(name));
                    self.feature(label, message, Some("Use StitchCraft's Fill, Stroke, Satin or Auto effect."));
                }
                None => self.feature(label, unused(&quoted(&effect.id)), Some(hint)),
            }
        }
        (effects, auto)
    }

    /// A compound path: its paths' subpaths, one shape with the compound's appearance and fill rule.
    fn compound<'a>(&mut self, node: &'a Node, kind: &'a Kind, label: &str, around: &Around<'a>) -> Result<(), Diagnostic> {
        let mut paths = Vec::new();
        for child in &kind.children {
            self.charge(1)?;
            match child.kind.as_ref() {
                Some(Kind { name, path, .. }) if name == "path" => paths.extend(path.iter()),
                _ => {
                    let message = format!("{} holds something that isn't a path, which is left out of it.", called(node, "A compound path"));
                    self.feature(label, message, None);
                }
            }
        }
        self.shape(node, label, &paths, kind.rule.as_deref(), around)
    }

    /// A path's or a compound path's elements: by the StitchCraft effects that reach it if any do, its own
    /// or else those `around` it, and by its paints if not.
    fn shape<'a>(&mut self, node: &'a Node, label: &str, data: &[&PathData], rule: Option<&str>, around: &Around<'a>) -> Result<(), Diagnostic> {
        let Some(path) = self.path(node, label, data)? else { return Ok(()) };
        let rule = self.rule(label, rule);
        let unused = |id: &str| format!("The effect {id} is not applied: the object is stitched as it is drawn without it.");
        let (own, own_auto) = self.effects(node, label, unused, EXPAND_EFFECT);
        let who = called(node, "The object");
        self.chained(label, &who, own.len());
        if own_auto.is_some() && !own.is_empty() {
            self.feature(label, beside_auto(&who), Some(BESIDE_AUTO));
        }
        let gives = !own.is_empty() || own_auto.is_some();
        let levels = around.levels.saturating_add(u32::from(gives));
        // Its own Auto effect inside an automatic group is said with the settings it loses (`REQ-VC-034`).
        let replaced = own_auto.filter(|_| own.is_empty()).zip(around.auto.filter(|_| around.effects.is_empty()));
        if let Some((own, group)) = replaced {
            self.warn(Code::AutoOwnReplaces, Some(label), replaced::message(&who, own, group), Some(replaced::HINT));
        }
        if levels > 1 + u32::from(replaced.is_some()) {
            let message = format!(
                "{} gets StitchCraft effects from more than one level, its own or those of the groups and layers around it, and \
                 VectorCraft runs each on the stitches of the one before: it is sewn as the nearest say.",
                called(node, "The object")
            );
            self.feature(label, message, Some("Keep StitchCraft's effects on the object or on one group around it."));
        }
        for effect in node.appearance.items.iter().filter(|item| drawn(item)).flat_map(|item| &item.effects).filter(|e| e.visible) {
            let (message, hint) = match ours(effect) {
                Some(_) => ("A StitchCraft effect on one fill or stroke of the appearance is not used.".to_string(), ON_THE_OBJECT),
                None => (format!("The effect {} on one of its fills or strokes is not applied.", quoted(&effect.id)), EXPAND_EFFECT),
            };
            self.feature(label, message, Some(hint));
        }
        // The nearest StitchCraft effects say how it sews: its own, or else those of the groups around it.
        let (effects, auto) = if gives { (own.as_slice(), own_auto) } else { (&around.effects[..], around.auto) };
        let made = self.elements.len();
        if effects.is_empty() {
            self.by_paints(node, label, &path, rule, auto, around.hints.clone())?;
        } else {
            // Each group around that paints is a step more in finding the thread and the stroke.
            self.charge(around.painters.len() as u64)?;
            let paints = Part::new(&node.appearance.items);
            self.by_effects(node, label, &path, rule, effects, &painting(label, &paints, around), &around.hints)?;
        }
        self.cut(made, &around.clips)
    }

    /// The fill rule VectorCraft names `rule`, which `None` leaves at its default, nonzero. One StitchCraft
    /// doesn't read is said, and nonzero is used.
    fn rule(&mut self, label: &str, rule: Option<&str>) -> FillRule {
        match rule {
            None | Some("NonZero") => FillRule::NonZero,
            Some("EvenOdd") => FillRule::EvenOdd,
            Some(other) => {
                self.feature(label, format!("The fill rule {} is not one StitchCraft reads, and nonzero is used.", quoted(other)), None);
                FillRule::NonZero
            }
        }
    }

    /// Gives the elements made from the `made`-th on the `clips` around their object, which cut them, each
    /// charged what holding them costs.
    fn cut(&mut self, made: usize, clips: &Clips) -> Result<(), Diagnostic> {
        let count = self.elements.len().saturating_sub(made) as u64;
        self.charge(count.saturating_mul(clips.cost))?;
        for element in self.elements.iter_mut().skip(made) {
            element.clips = clips.list.to_vec();
        }
        Ok(())
    }

    /// The elements of an object without StitchCraft stitch effects: the fills VectorCraft draws, then its
    /// strokes. Each is automatic with `--auto`, and when an Auto effect reaches the object, its own or a
    /// group's, whose parameters `auto` are then its settings of the rules (`REQ-VC-016`).
    fn by_paints(&mut self, node: &Node, label: &str, path: &Path, rule: FillRule, auto: Option<&Value>, hints: Hints) -> Result<(), Diagnostic> {
        // This is the one place that decides what becomes of the markers grouped with a shape without
        // StitchCraft effects. Under a VectorCraft document's default a start or an end marker sets its shape
        // by hand, which then sews as drawn from where the marker says (`REQ-AUTO-166`). With `--auto` or the
        // Auto effect the shape is automatic all the same.
        let marked = (Hints { guide: None, ..hints.clone() }) != Hints::default();
        let automatic = auto.is_some() || (self.auto && !(self.marked_as_drawn && marked));
        let made = self.elements.len();
        // Automatic digitizing places where an automatic shape's parts start and end. A guide grouped with it
        // is the design's guide, which steers the parts it crosses (`REQ-VC-032`), and needs no word.
        let hints = if automatic {
            if marked {
                let message = "It is digitized automatically, which places where its parts start and end: the markers grouped with it are not used.";
                self.feature(label, message.to_string(), None);
            }
            Hints::default()
        } else {
            hints
        };
        let params = match auto {
            Some(params) => self.params(label, AUTO, params)?,
            None => ParamSet::new(),
        };
        for item in node.appearance.items.iter().filter(|item| !matches!(item.kind.as_str(), "fill" | "stroke")) {
            self.feature(label, format!("An appearance item of the kind {} is not stitched.", quoted(&item.kind)), None);
        }
        let mut fills = 0;
        for item in node.appearance.items.iter().filter(|item| item.kind == "fill" && drawn(item)) {
            let Some(thread) = self.thread(label, item.paint.as_ref()) else { continue };
            fills += 1;
            let shape = Shape::Fill { path: self.copy(path)?, rule, gradient: None };
            self.element(node, label, &rank("fill", fills), shape, thread, params.clone(), automatic, hints.clone())?;
        }
        // VectorCraft paints the items in order, the first lowest, and the fills are sewn first.
        let items = &node.appearance.items;
        let lowest_stroke = items.iter().position(|item| item.kind == "stroke" && drawn(item));
        if lowest_stroke.is_some_and(|stroke| items.iter().skip(stroke).any(|item| item.kind == "fill" && drawn(item))) {
            let message = "Its stroke is painted below its fill, and is sewn after the fill, over it.".to_string();
            self.feature(label, message, Some("Move the stroke above the fill in the Appearance panel, where it is sewn."));
        }
        let mut strokes = 0;
        for item in items.iter().filter(|item| item.kind == "stroke" && drawn(item)) {
            let Some(thread) = self.thread(label, item.paint.as_ref()) else { continue };
            let (Some(width), join, cap) = self.style(label, item) else {
                let message = "A stroke's width is not a number, and the stroke is left out.".to_string();
                self.warn(Code::VcGeometryUnusable, Some(label), message, None);
                continue;
            };
            if let Some(brush) = &item.brush {
                let message = format!("A stroke drawn with the brush {} is stitched along its path, without the brush's art.", quoted(brush));
                self.feature(label, message, Some("Make paths of the brush's art with Object › Expand Appearance."));
            }
            self.stroke_marks(label, item);
            // An automatic stroke sewn across its width follows its caps, and not what VectorCraft draws
            // across it (`REQ-AUTO-005`), by its settings of the rules.
            let stitches = auto::rules(&params).map(|rules| Stitches::of_stroke(width, &self.settings, &rules));
            if let Some(stitches) = stitches.filter(|stitches| automatic && stitches.across()) {
                let what = if stitches == Stitches::Satin { "satin column" } else { "fill" };
                self.across(label, what, item, path, false);
            }
            strokes += 1;
            let shape = Shape::Stroke { path: self.copy(path)?, width, join, cap };
            self.element(node, label, &rank("stroke", strokes), shape, thread, params.clone(), automatic, hints.clone())?;
        }
        // Each element made here was charged as it was made.
        if automatic && auto.is_none() {
            self.by_default.extend(self.elements.iter().skip(made).map(|element| element.id.clone()));
        }
        Ok(())
    }

    /// The elements of an object with StitchCraft effects: one for each, in their order, in the thread and
    /// with the stroke they take from `painting`. A fill takes its thread from the fills first, the others
    /// from the strokes, the stroke a stroke or a satin column follows. Each takes the shape's `hints`.
    #[allow(clippy::too_many_arguments)]
    fn by_effects(
        &mut self,
        node: &Node,
        label: &str,
        path: &Path,
        rule: FillRule,
        effects: &[(Family, &Value)],
        painting: &Painting,
        hints: &Hints,
    ) -> Result<(), Diagnostic> {
        let (mut counts, mut black): (BTreeMap<Family, u32>, _) = (BTreeMap::new(), None);
        // Found when the first effect that needs it comes, each once.
        for (family, params) in effects {
            // A linear gradient fill sews the topmost fill's linear gradient, which its thread is the first
            // colour of, and which is no paint it doesn't sew.
            let method = params.get("fill_method").and_then(Value::as_str);
            let sewn = if *family == Family::Fill && gradient::sews(method) { self.gradient_of(painting, path)? } else { None };
            let (thread, style) = match family {
                Family::Fill if sewn.is_some() => (sewn.as_ref().map(|(thread, _)| thread.clone()), None),
                Family::Fill => (self.fill_of(painting).or_else(|| self.stroke_of(painting).map(|(thread, _)| thread)), None),
                Family::Stroke | Family::Satin => match self.stroke_of(painting) {
                    Some((thread, style)) => (Some(thread), Some(style)),
                    None => (self.fill_of(painting), None),
                },
            };
            // Only the object's own effects can find no paint ([`Reader::shape`]).
            let thread = thread.unwrap_or_else(|| black.get_or_insert_with(|| self.unpainted(node, label)).clone());
            let mut set = self.params(label, family.id(), params)?;
            if *family != Family::Fill {
                self.followed(label, *family, &set, path, painting);
            }
            let shape = match family {
                Family::Fill => Shape::Fill { path: self.copy(path)?, rule, gradient: sewn.map(|(_, gradient)| gradient) },
                Family::Stroke | Family::Satin => {
                    set.set(SATIN_COLUMN, if *family == Family::Satin { "true" } else { "false" });
                    let (width, join, cap) = style.unwrap_or_else(|| {
                        // Without a stroke, as a stroke whose width, join and cap are not given.
                        let (_, join, cap) = stroke_style(None, None, None, None);
                        (Mm::ZERO, join, cap)
                    });
                    Shape::Stroke { path: self.copy(path)?, width, join, cap }
                }
            };
            let count = counts.entry(*family).or_default();
            *count = count.saturating_add(1);
            let what = rank(family.id(), *count);
            self.element(node, label, &what, shape, thread, set, false, hints.clone())?;
        }
        Ok(())
    }

    /// A copy of `path` for an element, charged a unit for each segment, or `SC-E0806` when the paths
    /// copied would come to more than [`HELD_PER_BYTE`] bytes for each byte read ([the module](self)).
    fn copy(&mut self, path: &Path) -> Result<Path, Diagnostic> {
        let segments: usize = path.subpaths.iter().map(|sub| sub.segments.len()).sum();
        self.charge(segments as u64)?;
        self.held = self.held.saturating_add(segments.saturating_mul(size_of::<Segment>()));
        if self.held > self.read.saturating_mul(HELD_PER_BYTE) {
            let what = format!(
                "Its objects' paths, copied into each fill and stroke made of them, come to more than {HELD_PER_BYTE} bytes for each byte of \
                 its JSON."
            );
            return Err(unreadable(&what));
        }
        Ok(path.clone())
    }

    /// Adds the element `vc:<label>:<what>`, charged for the copies of the name and the settings it holds,
    /// its path's copy charged already ([`Reader::copy`]), automatic or not. `SC-E0806` once the names and
    /// settings copied come to more than [`MAX_BYTES`] ([the module](self)).
    #[allow(clippy::too_many_arguments)]
    fn element(
        &mut self,
        node: &Node,
        label: &str,
        what: &str,
        shape: Shape,
        thread: Thread,
        params: ParamSet,
        automatic: bool,
        hints: Hints,
    ) -> Result<(), Diagnostic> {
        let copied = node.name.as_ref().map_or(0, String::len) + params.iter().map(|(key, value)| key.len() + value.len()).sum::<usize>();
        self.charge(1 + (copied / BYTES_PER_UNIT) as u64)?;
        self.copied = self.copied.saturating_add(copied);
        if self.copied > MAX_BYTES {
            let what = format!(
                "Its objects' names and StitchCraft settings, copied into each fill and stroke they apply to, come to more than the {} MiB \
                 StitchCraft reads.",
                MAX_BYTES >> 20
            );
            return Err(unreadable(&what));
        }
        let id = ElementId::new(format!("vc:{label}:{what}"))
            .map_err(|e| Diagnostic::new(Code::InternalCheckFailed, format!("The VectorCraft object `vc:{label}` makes no element id: {e}.")))?;
        self.elements.push(Element { id, name: node.name.clone(), shape, thread, params, automatic, lettered: None, hints, clips: Vec::new() });
        Ok(())
    }

    /// `SC-W0807` for what VectorCraft draws of `stroke` that no stitch follows: its arrowheads, and its
    /// dashes, sewn as one line.
    fn stroke_marks(&mut self, label: &str, stroke: &Item) {
        if stroke.start_arrow.is_some() || stroke.end_arrow.is_some() {
            self.feature(label, "A stroke's arrowheads are not stitched.".to_string(), Some(OUTLINE));
        }
        if stroke.dash.as_ref().is_some_and(Dash::dashes) {
            self.feature(label, "A dashed stroke is stitched along all of its path, gaps included.".to_string(), Some(OUTLINE));
        }
    }

    /// `SC-W0807` for what VectorCraft draws of the stroke that the `family` effect with the parameters
    /// `set` follows along `path`, among `painting`'s paints, and the effect does not. A stroke's arrowheads
    /// and dashes are not stitched. A satin column or a zigzag is as wide as the stroke and centred on the
    /// path: it does not follow the stroke's alignment inside or outside a closed path, its width profile or
    /// the caps of an open path. A zigzag of an object with no stroke is 0 mm wide.
    fn followed(&mut self, label: &str, family: Family, set: &ParamSet, path: &Path, painting: &Painting) {
        let what = match family {
            Family::Satin => "satin column",
            _ if set.get("stroke_method") == Some(StitchType::ZigzagStitch.id()) => "zigzag",
            _ => "",
        };
        let Some((stroke, _)) = first_of(painting, |part| part.stroke).and_then(|(_, part)| part.stroke) else {
            if what == "zigzag" {
                let message = "Its zigzag is as wide as its stroke, and it has none, so the zigzag is 0 mm wide.".to_string();
                self.feature(label, message, Some("Give the object a stroke as wide as the zigzag."));
            }
            return;
        };
        self.stroke_marks(label, stroke);
        if !what.is_empty() {
            self.across(label, what, stroke, path, true);
        }
    }

    /// `SC-W0807` for what VectorCraft draws across `stroke`, of the object `label` with `path`, that the
    /// `what` sewn across its width does not follow: it is as wide as the stroke and centred on the path, so it
    /// does not follow the stroke's alignment inside or outside a closed path, nor its width profile. With
    /// `caps`, it ends where the path ends, and does not follow an open path's caps either.
    fn across(&mut self, label: &str, what: &str, stroke: &Item, path: &Path, caps: bool) {
        if path.subpaths.last().is_some_and(|subpath| subpath.closed)
            && let Some(side) = stroke.align.as_deref().and_then(|align| match align {
                "Inside" => Some("inside"),
                "Outside" => Some("outside"),
                _ => None,
            })
        {
            let message = format!("The {what} is centred on its path, where VectorCraft draws the stroke {side} it.");
            self.feature(label, message, Some("Align the stroke to its centre in the Stroke panel."));
        }
        if stroke.profile.as_ref().is_some_and(Profile::varies) {
            let message = format!("The {what} is as wide as the stroke all along, without its width profile.");
            let instead = if what == "fill" { "make a shape of it with Object › Path › Outline Stroke" } else { "draw the column with 2 rails" };
            self.feature(label, message, Some(&format!("Set the stroke's profile to Uniform in the Stroke panel, or {instead}.")));
        }
        if caps
            && path.subpaths.iter().any(|subpath| !subpath.closed)
            && let Some(cap) = stroke.cap.as_deref().and_then(|cap| match cap {
                "Round" => Some("round"),
                "Square" => Some("square"),
                _ => None,
            })
        {
            let message = format!("The {what} ends where its path ends, and VectorCraft draws the stroke's {cap} caps past them.");
            self.feature(label, message, Some("Set the stroke's cap to Butt in the Stroke panel."));
        }
    }

    /// `SC-W0807` for `who`, whose `count` StitchCraft effects VectorCraft runs each on what the one before
    /// drew, when it has more than one: each is sewn on the shape as it is drawn, which the preview doesn't
    /// show.
    fn chained(&mut self, label: &str, who: &str, count: usize) {
        if count > 1 {
            let message = format!(
                "{who} has {count} StitchCraft effects. Each is sewn on the shape as it is drawn, but VectorCraft draws each on the \
                 stitches of the one before, so the preview is not what is sewn."
            );
            self.feature(
                label,
                message,
                Some("Give each effect an object of its own: copy the object, paste it with Edit › Paste in Front, and keep one effect on each."),
            );
        }
    }

    /// The parameters of the StitchCraft effect `name`, a stitch family's id or [`AUTO`], as the element's:
    /// each value written as the parameters read it. VectorCraft's own keys and the plug-in's preview level
    /// are not the element's ([`sews`]).
    fn params(&mut self, label: &str, name: &str, params: &Value) -> Result<ParamSet, Diagnostic> {
        let mut set = ParamSet::new();
        let hint = Some("Set the parameter again in the effect's dialog.");
        match params {
            Value::Null => {}
            Value::Object(map) => {
                for (key, value) in map.iter().filter(|(key, _)| sews(key)) {
                    self.charge(1)?;
                    match text(value) {
                        Some(text) => {
                            set.set(key.clone(), text);
                        }
                        None => {
                            let message = format!(
                                "The parameter {} of its StitchCraft {name} effect is not a number, a toggle, a choice or a list of them, and keeps its default.",
                                quoted(key)
                            );
                            self.feature(label, message, hint);
                        }
                    }
                }
            }
            _ => {
                let message = format!("The parameters of its StitchCraft {name} effect are not names and values, and all keep their defaults.");
                self.feature(label, message, hint);
            }
        }
        Ok(set)
    }

    /// The thread of the topmost fill among `painting`'s paints, an opaque one before others.
    fn fill_of(&mut self, painting: &Painting) -> Option<Thread> {
        let (label, part) = first_of(painting, |part| part.fill)?;
        part.fill_thread.get_or_init(|| self.thread(label, part.fill?.0.paint.as_ref())).clone()
    }

    /// The thread of the topmost stroke among `painting`'s paints, an opaque one before others, with its
    /// width and join.
    fn stroke_of(&mut self, painting: &Painting) -> Option<(Thread, Style)> {
        let (label, part) = first_of(painting, |part| part.stroke)?;
        part.stroke_thread
            .get_or_init(|| {
                let (stroke, _) = part.stroke?;
                Some((self.thread(label, stroke.paint.as_ref())?, self.stroke_style(label, stroke)))
            })
            .clone()
    }

    /// The width and join of `stroke`, one of the paints of `label`. A width that is not a number is taken as
    /// 0, and said.
    fn stroke_style(&mut self, label: &str, stroke: &Item) -> Style {
        let (width, join, cap) = self.style(label, stroke);
        let width = width.unwrap_or_else(|| {
            let message = "Its stroke's width is not a number, and its effects take it as 0.".to_string();
            self.warn(Code::VcGeometryUnusable, Some(label), message, None);
            Mm::ZERO
        });
        (width, join, cap)
    }

    /// A black thread for an object whose own StitchCraft effects no paint paints, and why.
    fn unpainted(&mut self, node: &Node, label: &str) -> Thread {
        let message = format!("{} has no paint to take a thread colour from, and is sewn in black.", called(node, "The object"));
        self.feature(label, message, Some("Give it a fill or a stroke in the thread's colour."));
        Thread::new(BLACK)
    }

    /// The linear gradient of the topmost fill among `painting`'s paints, an opaque one before others, placed
    /// on `path` as VectorCraft places it ([`gradient::linear`]), and the thread of its first stop VectorCraft
    /// shows, which a fill of one colour would sew. What of it isn't sewn is said. `None` when that fill is no
    /// linear gradient of 2 stops or more, lies too far away to sew, or VectorCraft shows none of its stops;
    /// `SC-E0004` when fitting it to `path` needs more work than the budget allows.
    fn gradient_of(&mut self, painting: &Painting, path: &Path) -> Result<Option<(Thread, Gradient)>, Diagnostic> {
        let Some((label, part)) = first_of(painting, |part| part.fill) else { return Ok(None) };
        let Some(paint) = part.fill.and_then(|(item, _)| item.paint.as_ref()) else { return Ok(None) };
        let Some(linear) = gradient::linear(paint, path, &mut self.meter).map_err(|_| exhausted())? else { return Ok(None) };
        for note in linear.notes {
            self.feature(label, note, None);
        }
        let first = linear.gradient.as_ref().and_then(|gradient| gradient.stops.iter().find(|stop| stop.opacity > 0.0)).map(|stop| stop.colour);
        Ok(first.zip(linear.gradient).map(|(first, gradient)| (Thread::new(first), gradient)))
    }

    /// The thread of `paint`: `None` for no paint, and for a gradient without a stop VectorCraft shows,
    /// which it draws nothing for. A gradient gives the colour of the first stop it shows.
    fn thread(&mut self, label: &str, paint: Option<&Paint>) -> Option<Thread> {
        let paint = paint?;
        match paint.kind.as_str() {
            "none" => None,
            "solid" => Some(match paint.color.as_ref().and_then(color::rgb) {
                Some(rgb) => Thread { color: rgb, name: paint.swatch.clone() },
                None => self.black(label, "Its colour does not read, and it is sewn in black."),
            }),
            "gradient" => {
                // A stop VectorCraft doesn't show has no colour that is sewn.
                let colour = |stop: &Stop| stop.color.as_ref().filter(|_| stop.shown()).and_then(color::rgb);
                let stops: Vec<&Stop> = paint.gradient.iter().flat_map(|g| &g.stops).collect();
                match colour(stops.iter().find(|stop| stop.shown())?) {
                    Some(first) => {
                        if stops.iter().any(|stop| colour(stop) != Some(first)) {
                            self.feature(
                                label,
                                "A gradient is sewn in its first colour.".to_string(),
                                Some("Fill it with one colour, or split it into shapes of one colour each."),
                            );
                        }
                        Some(Thread::new(first))
                    }
                    None => Some(self.black(label, "A gradient's first colour does not read, and it is sewn in black.")),
                }
            }
            "pattern" => Some(self.black(label, "A pattern is sewn in black.")),
            other => Some(self.black(label, &format!("A paint of the kind {} is sewn in black.", quoted(other)))),
        }
    }

    /// A black thread, and why.
    fn black(&mut self, label: &str, why: &str) -> Thread {
        self.feature(label, why.to_string(), Some("Give it a plain colour."));
        Thread::new(BLACK)
    }

    /// A stroke's width, `None` when it is not a number (VectorCraft writes `null` for one), its join and its
    /// cap. A width below 0 is 0.
    fn style(&mut self, label: &str, item: &Item) -> (Option<Mm>, Join, Cap) {
        if let Some(name) = item.join.as_deref().filter(|j| !matches!(*j, "Miter" | "Round" | "Bevel")) {
            self.feature(label, format!("The stroke join {} is not one StitchCraft reads, and a miter is used.", quoted(name)), None);
        }
        stroke_style(item.width, item.join.as_deref(), item.miter_limit, item.cap.as_deref())
    }

    /// The object's path in millimetres; `None`, said, when it cannot be used.
    fn path(&mut self, node: &Node, label: &str, data: &[&PathData]) -> Result<Option<Path>, Diagnostic> {
        match geometry::path(data, &mut self.meter).map_err(|_| exhausted())? {
            Ok(path) => Ok(Some(path)),
            Err(why) => {
                self.unusable(node, label, why.why());
                Ok(None)
            }
        }
    }

    /// `SC-W0808` about the object, which is left out because of `why`.
    fn unusable(&mut self, node: &Node, label: &str, why: &str) {
        let message = format!("{why}, and {} is left out.", called(node, "the object"));
        self.warn(Code::VcGeometryUnusable, Some(label), message, Some(UNUSABLE_HINT));
    }

    /// `SC-W0807` (a feature that is not stitched) about the object `label`.
    fn feature(&mut self, label: &str, message: String, hint: Option<&str>) {
        self.warn(Code::VcFeatureIgnored, Some(label), message, hint);
    }

    fn warn(&mut self, code: Code, label: Option<&str>, message: String, hint: Option<&str>) {
        let mut diagnostic = Diagnostic::new(code, message);
        if let Some(id) = label.and_then(|l| ElementId::new(format!("vc:{l}")).ok()) {
            diagnostic = diagnostic.with_element(id);
        }
        if let Some(hint) = hint {
            diagnostic = diagnostic.with_fix(Fix::Hint(hint.to_string()));
        }
        self.warnings.push(diagnostic);
    }
}

/// A stroke's style as VectorCraft draws it, from its width in points, its join, its miter limit and its cap:
/// the width in millimetres, `None` when it is not a number (VectorCraft writes `null` for one), a width
/// below 0 being 0; a miter unless the join is round or bevel; and a butt cap unless it is round or square.
/// A document names joins and caps as VectorCraft's code does (`Round`), and a plug-in's input as SVG does
/// (`round`), so any case reads.
pub(crate) fn stroke_style(width: Option<f64>, join: Option<&str>, limit: Option<f64>, cap: Option<&str>) -> (Option<Mm>, Join, Cap) {
    let named = |given: Option<&str>, name: &str| given.is_some_and(|given| given.eq_ignore_ascii_case(name));
    let join = if named(join, "round") {
        Join::Round
    } else if named(join, "bevel") {
        Join::Bevel
    } else {
        // A limit below 1 bevels every corner, as a limit of 1 does.
        Join::Miter { limit: limit.filter(|l| l.is_finite()).unwrap_or(MITER_LIMIT).max(1.0) }
    };
    let cap = if named(cap, "round") {
        Cap::Round
    } else if named(cap, "square") {
        Cap::Square
    } else {
        Cap::Butt
    };
    (width.and_then(|w| Mm::from_points(w.max(0.0)).ok()), join, cap)
}

/// Whether VectorCraft draws an appearance item: it is turned on and not of opacity 0, its paint is neither
/// none nor a gradient without stops, and a stroke is wider than 0. A width that is not a number is said
/// where it is used.
fn drawn(item: &Item) -> bool {
    item.visible
        && shows(item.opacity)
        && item.paint.as_ref().is_some_and(Paint::paints)
        && (item.kind != "stroke" || item.width.is_none_or(|w| w > 0.0))
}

/// `what` for the first of its kind, `what.n` for the n-th.
fn rank(what: &str, n: u32) -> String {
    if n > 1 { format!("{what}.{n}") } else { what.to_string() }
}

/// The object's name in quotes after `what` (`Text "Title"`), or `what` alone when it has none.
fn called(node: &Node, what: &str) -> String {
    match node.name.as_deref() {
        Some(name) => format!("{what} {}", quoted(name)),
        None => what.to_string(),
    }
}

/// `text` in quotes, cut after [`QUOTED`] characters.
pub(crate) fn quoted(text: &str) -> String {
    let mut chars = text.chars();
    let cut: String = chars.by_ref().take(QUOTED).collect();
    if chars.next().is_some() { format!("\"{cut}…\"") } else { format!("\"{cut}\"") }
}
