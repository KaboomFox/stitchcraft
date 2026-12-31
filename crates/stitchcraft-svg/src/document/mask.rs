//! Masks (`REQ-SVG-027`): a shape digitized automatically sews what its `mask` shows of it.
//!
//! A viewer shows a shape through its mask: whole where the mask is white, nothing where it is black or empty,
//! and in between it is see-through. With `mask-type: alpha` how opaque the mask is counts, and no colour. Thread can't be
//! see-through, and most masks aren't either: drawing programs write a clip path as a mask of one white shape, or
//! cut a black shape out of a white one. Such a mask is read into clips ([`Clip`]), which the engine cuts to already
//! (`REQ-GEN-005`), so no other stage knows of masks.
//!
//! **From a painted mask to clips.** What a mask shows at a point is what its last shape there says. A point is
//! shown exactly when a white shape covers it, and after each black shape that covers it comes a white one that does. So
//! the clips are the white shapes together, and for each black shape all but its area, together with the white shapes
//! painted after it. An element lies in every one of its clips.
//!
//! **What isn't read** is said (`SC-W0802`), and the shape is sewn whole, as it was before masks were read: a mask that is
//! see-through in places, fading from white to black, with a line, text or a picture in it, or one in units of a box that isn't
//! known. Half a mask would cut in the wrong place. A `mask` that names nothing masks nothing, as in a viewer.
//!
//! Ink/Stitch reads no mask, so a shape with its settings is sewn whole (`REQ-SVG-011`), inside a masked group too.

use roxmltree::Node;
use stitchcraft_core::{Diagnostic, Point};
use stitchcraft_engine::design::{Clip, ClipShape, FillRule, Path, Segment, Subpath};
use stitchcraft_engine::normalize::region;
use stitchcraft_plan::Rgb;

use super::clip::Bbox;
use super::{Axis, Geometry, Kind, MAX_HOPS, Reader};
use crate::inkstitch;
use crate::path;
use crate::style::{self, Declared, Paint, Style, names_something};
use crate::transform::Affine;

/// From this share of what is masked on, a mask shows it, and up to 1 less this share it hides it. What lies
/// between is see-through, which thread can't be.
const SHOWN: f64 = 0.75;

/// Why a mask gives no clips.
enum Unread {
    /// What it has that isn't read, as `SC-W0802` says it.
    Has(&'static str),
    /// Reading the file ends.
    Ends(Diagnostic),
}

impl From<Diagnostic> for Unread {
    fn from(ends: Diagnostic) -> Self {
        Unread::Ends(ends)
    }
}

/// A shape of a mask, and whether it shows what lies under it or hides it.
struct Painted {
    shape: ClipShape,
    shows: bool,
}

/// What a mask is read with: whether its opacity alone counts, `mask-type: alpha`.
#[derive(Clone, Copy)]
struct Alpha(bool);

/// What a colour painted in a mask says of what it covers.
#[derive(Clone, Copy, PartialEq)]
enum Says {
    /// That it shows, or that it is hidden.
    Paints { shows: bool },
    /// Nothing: what is painted before it still counts.
    Nothing,
}

impl Alpha {
    /// What `colour`, `opaque` from 0 to 1, says; `None` when what it covers would be see-through.
    fn says(self, colour: Rgb, opaque: f64) -> Option<Says> {
        let light = (0.2126 * f64::from(colour.r) + 0.7152 * f64::from(colour.g) + 0.0722 * f64::from(colour.b)) / 255.0;
        if opaque <= 1.0 - SHOWN {
            return Some(Says::Nothing);
        }
        if opaque < SHOWN {
            return None;
        }
        match if self.0 { opaque } else { light * opaque } {
            seen if seen >= SHOWN => Some(Says::Paints { shows: true }),
            seen if seen <= 1.0 - SHOWN => Some(Says::Paints { shows: false }),
            _ => None,
        }
    }
}

impl<'a, 'input> Reader<'_, 'a, 'input> {
    /// The clips that the `mask` property of `label`, as `declared`, cuts it to, in the user space `map` takes to
    /// millimetres, and with `bbox`, its box in those units, when it is a shape. None when it names no mask, as in a
    /// viewer, and none, with `SC-W0802`, when the mask isn't read.
    pub(super) fn masks(&mut self, label: &str, declared: &Declared<'a, 'input>, map: Affine, bbox: Option<Bbox>) -> Result<Vec<Clip>, Diagnostic> {
        let Some(value) = declared.get("mask").filter(|value| names_something(value)) else { return Ok(Vec::new()) };
        let read = match style::reference(value) {
            Some((id, "")) => match self.by_id(id).filter(|n| self.is_svg(*n) && n.tag_name().name() == "mask") {
                Some(mask) => self.mask(mask, map, bbox),
                None => return Ok(Vec::new()),
            },
            _ => Err(Unread::Has("isn't a reference to a mask alone")),
        };
        match read {
            Ok(clips) => Ok(clips),
            Err(Unread::Ends(ends)) => Err(ends),
            Err(Unread::Has(what)) => {
                self.note(Some(label), format!("`{label}` has a mask that {what}; it is not applied, so all of it is stitched."), None);
                Ok(Vec::new())
            }
        }
    }

    /// The clips that say what `mask` shows of an element whose user space `map` takes to millimetres and whose box
    /// is `bbox`, if it is a shape.
    fn mask(&mut self, mask: Node<'a, 'input>, map: Affine, bbox: Option<Bbox>) -> Result<Vec<Clip>, Unread> {
        let declared = self.declared(mask)?;
        if declared.uses("mask") || declared.uses("clip-path") {
            return Err(Unread::Has("is masked or clipped itself"));
        }
        let in_box = |name: &str, unset: bool| mask.attribute(name).map_or(unset, |units| units.trim() == "objectBoundingBox");
        let boxed = bbox.map(|(x, y, width, height)| map.after(Affine::translate(x, y)).after(Affine::scale(width, height)));
        let content = if in_box("maskContentUnits", false) {
            boxed.ok_or(Unread::Has("is in units of the box round what it masks, which StitchCraft doesn't measure for a group"))?
        } else {
            map
        };
        let mut clips = Vec::new();
        // The region a mask is drawn in cuts it too. The default reaches a tenth of the box past it on each side.
        if let Some(region) = self.mask_region(mask, in_box("maskUnits", true), map, boxed)? {
            clips.push(region);
        }
        let alpha = Alpha(declared.get("mask-type").is_some_and(|kind| kind.eq_ignore_ascii_case("alpha")));
        // It inherits from what it lies in, whether that is displayed or not.
        let mut style = Style::default();
        let mut round: Vec<_> = mask.ancestors().skip(1).filter(|n| self.is_svg(*n)).collect();
        while let Some(node) = round.pop() {
            let declared = self.declared(node)?;
            style = style.inherited(&declared);
        }
        // Nor does it matter how faint any of them is.
        let style = Style { transparent: false, ..style.inherited(&declared) };
        let mut painted = Vec::new();
        self.painted_in(mask, content, alpha, &style, &mut painted, 0)?;
        clips.extend(self.shown_by(&painted)?);
        Ok(clips)
    }

    /// The clip of the region `mask` is drawn in, its `x`, `y`, `width` and `height`: shares of the box `boxed` takes
    /// from 0 to 1 when `in_box`, else in the user space of `map`. None when it isn't given, or cuts nothing of the box.
    fn mask_region(&mut self, mask: Node<'a, 'input>, in_box: bool, map: Affine, boxed: Option<Affine>) -> Result<Option<Clip>, Unread> {
        if ["x", "y", "width", "height"].iter().all(|name| mask.attribute(*name).is_none()) {
            return Ok(None);
        }
        let side = |name: &str, axis: Axis, unset: f64| -> Result<f64, Unread> {
            let Some(text) = mask.attribute(name) else { return Ok(unset) };
            let value = if in_box { style::portion(text) } else { self.length(mask, name, axis).ok().flatten() };
            value.ok_or(Unread::Has("is drawn in a region that doesn't read"))
        };
        let (x, y) = (side("x", Axis::X, -0.1)?, side("y", Axis::Y, -0.1)?);
        let (width, height) = (side("width", Axis::X, 1.2)?, side("height", Axis::Y, 1.2)?);
        if in_box && x <= 0.0 && y <= 0.0 && x + width >= 1.0 && y + height >= 1.0 {
            return Ok(None);
        }
        let partly = mask.attribute("x").and(mask.attribute("y")).and(mask.attribute("width")).and(mask.attribute("height")).is_none();
        if !in_box && partly {
            return Err(Unread::Has("is drawn in a region given in part"));
        }
        let map =
            if in_box { boxed.ok_or(Unread::Has("is drawn in a share of the box round a group, which StitchCraft doesn't measure"))? } else { map };
        // One without a width or a height shows nothing, and one that reaches beyond the design cuts nothing in it.
        Ok(path::to_mm(&path::rect(x, y, width.max(0.0), height.max(0.0), 0.0, 0.0), map).ok().map(|path| Clip::of(path, FillRule::NonZero)))
    }

    /// The shapes of the children of `parent`, a mask, a group in one or what a `<use>` in one shows, in `painted`:
    /// each under `map` after its own transform, drawn with the style it inherits from `inherited`.
    fn painted_in(
        &mut self,
        parent: Node<'a, 'input>,
        map: Affine,
        alpha: Alpha,
        inherited: &Style<'a>,
        painted: &mut Vec<Painted>,
        depth: u32,
    ) -> Result<(), Unread> {
        for child in parent.children() {
            self.charge(1)?;
            if self.is_svg(child) {
                self.paints(child, map, alpha, inherited, painted, depth)?;
            }
        }
        Ok(())
    }

    /// What `node`, in a mask, paints in it: [`Self::painted_in`] of one child.
    fn paints(
        &mut self,
        node: Node<'a, 'input>,
        map: Affine,
        alpha: Alpha,
        inherited: &Style<'a>,
        painted: &mut Vec<Painted>,
        depth: u32,
    ) -> Result<(), Unread> {
        let declared = self.declared(node)?;
        let Some(style) = inherited.child(&declared).filter(|style| !style.transparent) else { return Ok(()) };
        let tag = node.tag_name().name();
        if matches!(tag, "defs" | "title" | "desc" | "metadata" | "style" | "clipPath" | "mask" | "symbol" | "linearGradient" | "radialGradient") {
            return Ok(());
        }
        if ["mask", "clip-path", "filter"].iter().any(|property| declared.uses(property)) {
            return Err(Unread::Has("holds a shape that is masked, clipped or filtered itself"));
        }
        if style.opacity < 1.0 {
            return Err(Unread::Has("is see-through in places"));
        }
        let map = match self.own_transform(node, tag, &declared)? {
            None => map,
            Some(Ok(own)) => map.after(own),
            Some(Err(_)) => return Err(Unread::Has("holds a transform that doesn't read")),
        };
        match (tag, Kind::of(tag)) {
            ("g" | "a" | "use", _) if depth >= MAX_HOPS => Err(Unread::Has("holds groups or clones more than 16 deep")),
            ("g" | "a", _) => self.painted_in(node, map, alpha, &style, painted, depth + 1),
            ("use", _) => {
                let target = inkstitch::href(node).and_then(|href| href.trim().strip_prefix('#')).and_then(|target| self.by_id(target));
                let Some(target) = target.filter(|t| self.is_svg(*t)) else { return Ok(()) };
                let name = target.tag_name().name();
                if !(matches!(name, "g" | "a" | "use") || matches!(Kind::of(name), Some(Kind::Shape(_)))) {
                    return Err(Unread::Has("shows something that isn't a shape or a group"));
                }
                let at = |name, axis| self.length(node, name, axis).ok().flatten().unwrap_or(0.0);
                let map = map.after(Affine::translate(at("x", Axis::X), at("y", Axis::Y)));
                self.charge(1)?;
                self.paints(target, map, alpha, &style, painted, depth + 1)
            }
            (_, Some(Kind::Shape(geometry))) => {
                if style.visible {
                    self.paint(node, geometry, map, alpha, &style, painted)?;
                }
                Ok(())
            }
            _ if !style.visible => Ok(()),
            _ => Err(Unread::Has("holds more than shapes, such as text or a picture")),
        }
    }

    /// The shape `node` paints in a mask, in `painted`: its outline under `map`, when its fill shows or hides what
    /// lies under it.
    fn paint(
        &mut self,
        node: Node<'a, 'input>,
        geometry: Geometry,
        map: Affine,
        alpha: Alpha,
        style: &Style<'a>,
        painted: &mut Vec<Painted>,
    ) -> Result<(), Unread> {
        if !style.unstroked && !self.colours(style.stroke, style.stroke_opacity, style)?.is_empty() {
            return Err(Unread::Has("holds a line"));
        }
        let colours = if geometry == Geometry::Line { Vec::new() } else { self.colours(style.fill, style.fill_opacity, style)? };
        // Each colour of a gradient has to say the same.
        let mut said = None;
        for (colour, opaque) in colours {
            let says = alpha.says(colour, opaque).ok_or(Unread::Has("is see-through in places"))?;
            if said.replace(says).is_some_and(|before| before != says) {
                return Err(Unread::Has("fades from one shade to another"));
            }
        }
        let Some(Says::Paints { shows }) = said else { return Ok(()) };
        let own = node.attribute("id").map_or_else(|| node.tag_name().name().to_string(), str::to_string);
        let Some(subs) = self.outline(node, geometry, &own)? else { return Ok(()) };
        let path = path::to_mm(&subs, map).map_err(|_| Unread::Has("holds a shape beyond the design's reach"))?;
        painted.push(Painted { shape: ClipShape { path, rule: style.fill_rule }, shows });
        Ok(())
    }

    /// The colours that `paint` paints a shape of the style `style` with, each with how opaque it is with the paint's own
    /// `opacity`: a colour's one, a gradient's of each stop, and none of what a viewer doesn't show.
    fn colours(&mut self, paint: Paint<'a>, opacity: f64, style: &Style<'a>) -> Result<Vec<(Rgb, f64)>, Unread> {
        if opacity <= 0.0 {
            return Ok(Vec::new());
        }
        match paint {
            Paint::Plain(plain) => {
                Ok(plain.colour(style.color).map(|colour| (colour, plain.alpha(style.color_alpha) * opacity)).into_iter().collect())
            }
            Paint::Server { id, .. } => {
                let unread = Unread::Has("is painted with a pattern, or a gradient that doesn't read");
                let gradient = self.by_id(id).filter(|n| self.is_svg(*n) && matches!(n.tag_name().name(), "linearGradient" | "radialGradient"));
                let Some(gradient) = gradient else { return Err(unread) };
                let chain = self.gradients(gradient)?;
                let stops = self.gradient_stops(&chain)?.ok_or(unread)?;
                Ok(stops.into_iter().map(|stop| (stop.colour, stop.opacity * opacity)).collect())
            }
        }
    }

    /// The clips that together say what `painted`, a mask's shapes in the order they are painted, shows: the module's
    /// documentation says why these.
    fn shown_by(&mut self, painted: &[Painted]) -> Result<Vec<Clip>, Unread> {
        let showing = |shapes: &[Painted]| shapes.iter().filter(|p| p.shows).map(|p| p.shape.clone()).collect::<Vec<_>>();
        let shown = showing(painted);
        let frame = frame(&shown);
        let mut clips = vec![Clip { shapes: shown.into() }];
        let Some(frame) = frame else { return Ok(clips) };
        for (at, hiding) in painted.iter().enumerate().filter(|(_, p)| !p.shows) {
            let (before, after) = painted.split_at(at);
            if !before.iter().any(|p| p.shows) {
                continue;
            }
            self.charge(painted.len() as u64)?;
            let area = region::build(&hiding.shape.path, hiding.shape.rule, &mut self.meter).map_err(|_| self.exhausted())?.region;
            // The area's rings don't cross, so within a frame round all the mask shows, all but the area is what an odd
            // number of them go round.
            let rings = area.parts.iter().flat_map(|part| std::iter::once(&part.outline).chain(&part.holes)).filter_map(|ring| closed(ring));
            let but = Path { subpaths: std::iter::once(frame.clone()).chain(rings).collect() };
            let shapes: Vec<_> = std::iter::once(ClipShape { path: but, rule: FillRule::EvenOdd }).chain(showing(after)).collect();
            clips.push(Clip { shapes: shapes.into() });
        }
        Ok(clips)
    }
}

/// The closed outline through `points`; `None` without one.
fn closed(points: &[Point]) -> Option<Subpath> {
    let (&start, rest) = points.split_first()?;
    Some(Subpath { start, segments: rest.iter().copied().map(Segment::Line).collect(), closed: true })
}

/// A rectangle a millimetre outside every point of `shapes`; `None` without a point.
fn frame(shapes: &[ClipShape]) -> Option<Subpath> {
    let points = || shapes.iter().flat_map(|shape| shape.path.points());
    points().next()?;
    let (x0, y0) = points().fold((f64::INFINITY, f64::INFINITY), |(x, y), p| (x.min(p.x()), y.min(p.y())));
    let (x1, y1) = points().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |(x, y), p| (x.max(p.x()), y.max(p.y())));
    let corners = [(x0 - 1.0, y0 - 1.0), (x1 + 1.0, y0 - 1.0), (x1 + 1.0, y1 + 1.0), (x0 - 1.0, y1 + 1.0)];
    let corners: Vec<Point> = corners.iter().filter_map(|&(x, y)| Point::new(x, y).ok()).collect();
    closed(&corners)
}
