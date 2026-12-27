//! Viewports inside the drawing, and where an element's own transform puts it (`REQ-SVG-022`, `REQ-SVG-023`).
//!
//! **A nested `<svg>`** draws what is in it in a viewport of its own, as a viewer draws it: at its `x` and `y`, as
//! wide and high as it says, or as the viewport round it, with its `viewBox` fitted as its `preserveAspectRatio`
//! says. A percentage in it is of that viewport. What lies outside the viewport doesn't show, unless its
//! `overflow` is `visible` or `auto`: the viewport is a clip round its content (`super::clip`). A symbol's
//! content outside its viewport is sewn, as Inkscape draws it ([`super::clone`]).
//!
//! **Transforms.** An element's `transform` is an attribute, or CSS's property of the same name in a `style`
//! attribute or a style sheet, which overrides the attribute and has units of its own
//! ([`crate::transform::parse_css`]). `transform-origin` moves the point a transform leaves in place. A
//! `transform-box` other than the viewport isn't applied, which `SC-W0802` says.

use std::str::FromStr;

use roxmltree::Node;
use stitchcraft_core::Diagnostic;
use stitchcraft_engine::design::{Clip, FillRule};
use svgtypes::{AspectRatio, ViewBox};

use super::{Axis, Drawing, Reader};
use crate::path;
use crate::style::Declared;
use crate::transform::{self, Affine};

impl<'a, 'input> Reader<'_, 'a, 'input> {
    /// What the content of the nested `<svg>` element `node`, `label`, is drawn with, where `drawing` is what the
    /// element is, its own transform and clip path applied: the map of its viewport and its viewBox, and the clip
    /// of the viewport. `None` when the viewport has no area, in which a viewer draws nothing (`SC-W0804`).
    pub(super) fn nested(
        &mut self,
        node: Node<'a, 'input>,
        label: &str,
        declared: &Declared<'a, 'input>,
        drawing: Drawing<'a>,
    ) -> Result<Option<Drawing<'a>>, Diagnostic> {
        // A clone that shows it gives it its size.
        let user = self.frames.last().filter(|frame| frame.source == node).and_then(|frame| frame.user).unwrap_or(node);
        let (width, height) = (self.size(user, node, "width", Axis::X, label), self.size(user, node, "height", Axis::Y, label));
        if !(width > 0.0 && height > 0.0) {
            let message = format!("`{label}` is a nested `<svg>` element {width} by {height}, which a viewer draws nothing in; it is left out.");
            self.unusable(label, message);
            return Ok(None);
        }
        let map = drawing.map.after(Affine::translate(self.at(node, "x", Axis::X, label), self.at(node, "y", Axis::Y, label)));
        let clipped = if hides(declared) { self.window(map, (width, height), drawing.clipped) } else { drawing.clipped };
        let (fit, viewport) = match self.view_box(node, &format!("`{label}`"), label) {
            Some((vb, aspect)) => (transform::fit(width, height, vb, aspect), (vb.w, vb.h)),
            None => (Affine::IDENTITY, (width, height)),
        };
        Ok(Some(Drawing { map: map.after(fit), clipped, viewport, ..drawing }))
    }

    /// The chain `up` with the viewport from the origin of `map`'s user space, `width` by `height`, added as a clip:
    /// `up` itself when the viewport reaches beyond the design, and cuts nothing in it.
    pub(super) fn window(&mut self, map: Affine, (width, height): (f64, f64), up: Option<usize>) -> Option<usize> {
        match path::to_mm(&path::rect(0.0, 0.0, width, height, 0.0, 0.0), map) {
            Ok(path) => Some(self.link(Clip::of(path, FillRule::NonZero), up)),
            Err(_) => up,
        }
    }

    /// The `viewBox` of `node`, which messages about `label` call `whose`, and its `preserveAspectRatio`: `None`
    /// without a viewBox. What doesn't read is ignored, as a viewer ignores it, and named with `SC-W0804`.
    pub(super) fn view_box(&mut self, node: Node<'a, 'input>, whose: &str, label: &str) -> Option<(ViewBox, AspectRatio)> {
        let text = node.attribute("viewBox")?;
        let Ok(vb) = ViewBox::from_str(text) else {
            self.unusable(label, format!("The viewBox of {whose}, \"{text}\", is not 4 numbers of an area; it is ignored."));
            return None;
        };
        let aspect =
            node.attribute("preserveAspectRatio").map_or(Ok(AspectRatio::default()), |text| AspectRatio::from_str(text.trim()).map_err(|_| text));
        Some((
            vb,
            aspect.unwrap_or_else(|text| {
                let message = format!(
                    "The preserveAspectRatio of {whose}, \"{text}\", is not an aspect ratio SVG names; it is ignored, as a viewer ignores it."
                );
                self.unusable(label, message);
                AspectRatio::default()
            }),
        ))
    }

    /// The map from the user space of `node`, `label`, to that of its parent, from the transform it declares: `None`
    /// without one, and the reason when its `transform` attribute doesn't read. A `transform` property that
    /// doesn't read is ignored, as a viewer ignores it, and named with `SC-W0804`.
    pub(super) fn own_transform(
        &mut self,
        node: Node<'a, 'input>,
        label: &str,
        declared: &Declared<'a, 'input>,
    ) -> Result<Option<Result<Affine, String>>, Diagnostic> {
        let (mut found, mut unread) = (None, None);
        for text in declared.in_css("transform") {
            self.charge_text(text)?;
            match transform::parse_css(text, self.viewport) {
                Ok(map) => {
                    found = Some(map);
                    break;
                }
                Err(reason) => {
                    unread.get_or_insert((text, reason));
                }
            }
        }
        if let (None, Some((text, reason))) = (found, unread) {
            let message =
                format!("The transform property of `{label}`, \"{text}\", cannot be used ({reason}); it is ignored, as a viewer ignores it.");
            self.unusable(label, message);
        }
        let map = match (found, node.attribute("transform")) {
            (Some(map), _) => map,
            (None, None) => return Ok(None),
            (None, Some(text)) => {
                self.charge_text(text)?;
                match transform::parse(text) {
                    Ok(map) => map,
                    Err(reason) => return Ok(Some(Err(reason))),
                }
            }
        };
        if declared.get("transform-box").is_some_and(|value| !value.eq_ignore_ascii_case("view-box")) {
            self.note(Some(label), format!("The transform-box of `{label}` is not applied: its transform is taken in the viewport."), None);
        }
        Ok(Some(Ok(self.about(map, declared.get("transform-origin"), self.viewport, label))))
    }

    /// `map`, a transform of `label`, about the point its `transform-origin`, `origin`, names in the box `size`. One
    /// that doesn't read is ignored, as a viewer ignores it, and named with `SC-W0804`.
    pub(super) fn about(&mut self, map: Affine, origin: Option<&str>, size: (f64, f64), label: &str) -> Affine {
        let Some(text) = origin else { return map };
        match transform::origin(text, size) {
            Some(at) => map.about(at),
            None => {
                let message = format!("The transform-origin of `{label}`, \"{text}\", is not a place; it is ignored, as a viewer ignores it.");
                self.unusable(label, message);
                map
            }
        }
    }
}

/// Whether what lies outside the viewport that `declared` declares is hidden: `overflow` is `hidden`, as a viewer
/// takes it to be when nothing sets it, or `scroll`. Inherited it is `visible`, which it is round a viewport.
pub(super) fn hides(declared: &Declared<'_, '_>) -> bool {
    !declared.get("overflow").is_some_and(|value| ["visible", "auto", "inherit"].iter().any(|shows| value.eq_ignore_ascii_case(shows)))
}
