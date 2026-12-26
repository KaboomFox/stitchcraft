//! Markers (`REQ-SVG-024`): the arrowheads and the like that a line's `marker-start`, `marker-mid` and
//! `marker-end` name, sewn after the line on an automatic element, at each place a viewer draws them.
//!
//! **Where.** The first corner of the outline has the start marker, the last the end marker, and every other the
//! middle one. A corner is where a command of the path ends, and a closed subpath comes back to its first. An arc
//! is one command, however many curves the reader cuts it into.
//!
//! **How.** A marker is a small drawing with a viewport of its own, `markerWidth` by `markerHeight`, 3 by 3 when
//! nothing says otherwise, its `viewBox` fitted to it, `refX` and `refY` the point of it that lies on the corner.
//! It is as many times larger as the stroke is wide, unless `markerUnits` is `userSpaceOnUse`. With `orient`
//! `auto` it turns the way the line runs there, half-way between the 2 directions at a corner, and with
//! `auto-start-reverse` a start marker looks back. What lies outside its viewport doesn't show, unless its
//! `overflow` lets it.
//!
//! **What is drawn.** The reader draws the marker's content as it draws what a clone shows, in a [`Frame`] of its
//! own, so its elements are named after the line: `arrow/head`. Their style comes from the marker and the
//! elements round it, not from the line, but `context-fill` and `context-stroke` are the line's paints. The
//! line's opacity covers its markers. A marker inside itself isn't drawn, as in a viewer.
//!
//! A shape with settings, and any shape without `--auto`, sews no markers, as Ink/Stitch sews none, and
//! `SC-W0802` says so.

use std::str::FromStr;

use roxmltree::Node;
use stitchcraft_core::{Diagnostic, math};
use svgtypes::{Angle, Length};

use super::clone::Frame;
use super::nested::hides;
use super::{Axis, Context, Drawing, Geometry, MAX_HOPS, Reader};
use crate::path::{self, Seg, Sub, V};
use crate::style::{self, Style};
use crate::transform::{self, Affine, user_units};

/// How wide and high a marker's viewport is when nothing says otherwise.
const SIDE: &str = "3";

/// A corner of an outline: where it is, and the way the outline comes to it and goes on from it, if it does.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Corner {
    at: V,
    comes: Option<V>,
    goes: Option<V>,
}

impl<'a, 'input> Reader<'_, 'a, 'input> {
    /// Draws the markers of the shape `node`, `label`, whose outline is `subs`, over what `drawing` is drawn with,
    /// its own transform and style among it.
    pub(super) fn markers(
        &mut self,
        node: Node<'a, 'input>,
        geometry: Geometry,
        label: &str,
        subs: &[Sub],
        drawing: &Drawing<'a>,
    ) -> Result<(), Diagnostic> {
        let style = &drawing.style;
        // What an arc's own curves meet at is no corner of the path.
        let inner = match (geometry, node.attribute("d")) {
            (Geometry::Path, Some(data)) if style.markers.iter().any(Option::is_some) => {
                path::path_data(data, &mut self.meter).map_err(|_| self.exhausted())?.inner
            }
            _ => Vec::new(),
        };
        let corners = corners(subs, &inner);
        self.charge(corners.len() as u64)?;
        let width = user_units(style.stroke_width, self.reference(Axis::Other));
        let viewport = self.viewport;
        let [start, mid, end] = style.markers.map(|value| value.and_then(style::reference).map(|(id, _)| id));
        let last = corners.len().saturating_sub(1);
        // As a viewer draws them: the first, the last and then the others.
        let ends = [(0, start), (last, end)].into_iter();
        for (at, id) in ends.chain((1..last).map(|at| (at, mid))) {
            let (Some(id), Some(corner)) = (id, corners.get(at)) else { continue };
            let Some(marker) = self.by_id(id).filter(|marker| self.is_svg(*marker) && marker.tag_name().name() == "marker") else { continue };
            self.viewport = viewport;
            self.marked(marker, label, corner, (at == 0, width), drawing)?;
        }
        Ok(())
    }

    /// Draws `marker` on `corner` of the shape `label`, the outline's first when `first`, whose stroke is `width`
    /// wide in the user units of `drawing`, what the shape is drawn with.
    fn marked(
        &mut self,
        marker: Node<'a, 'input>,
        label: &str,
        corner: &Corner,
        (first, width): (bool, f64),
        drawing: &Drawing<'a>,
    ) -> Result<(), Diagnostic> {
        if self.frames.iter().any(|frame| frame.source == marker) {
            return Ok(());
        }
        let id = marker.attribute("id").unwrap_or_default();
        if self.frames.len() >= MAX_HOPS as usize {
            self.note(Some(label), format!("The marker `{id}` of `{label}` lies in more than {MAX_HOPS} clones and markers, and is left out."), None);
            return Ok(());
        }
        let side = |reader: &mut Self, name: &str, axis: Axis| {
            reader.length(marker, name, axis).unwrap_or_else(|text| {
                let message =
                    format!("The {name} of the marker `{id}` of `{label}`, \"{text}\", is not a length; {SIDE} is used, as a viewer uses it.");
                reader.unusable(label, message);
                None
            })
        };
        let default = f64::from_str(SIDE).unwrap_or_default();
        let wide = side(self, "markerWidth", Axis::X).unwrap_or(default);
        let high = side(self, "markerHeight", Axis::Y).unwrap_or(default);
        if !(wide > 0.0 && high > 0.0) {
            return Ok(());
        }
        let (fit, viewport) = match self.view_box(marker, &format!("the marker `{id}`, which `{label}` has,"), label) {
            Some((vb, aspect)) => (transform::fit(wide, high, vb, aspect), (vb.w, vb.h)),
            None => (Affine::IDENTITY, (wide, high)),
        };
        // The point of the marker that lies on the corner, in its viewport.
        let point = |name: &str, (least, most): (&str, &str), size: f64| match marker.attribute(name).map(str::trim) {
            None => 0.0,
            Some("center") => size / 2.0,
            Some(word) if word == least => 0.0,
            Some(word) if word == most => size,
            Some(text) => Length::from_str(text).map_or(0.0, |length| user_units(length, size)),
        };
        let (x, y) = fit.apply(point("refX", ("left", "right"), viewport.0), point("refY", ("top", "bottom"), viewport.1));
        let scale = if marker.attribute("markerUnits").is_some_and(|units| units.trim() == "userSpaceOnUse") { 1.0 } else { width };
        let map = drawing
            .map
            .after(Affine::translate(corner.at.0, corner.at.1))
            .after(corner.turn(marker.attribute("orient").map(str::trim), first))
            .after(Affine::scale(scale, scale))
            .after(Affine::translate(-x, -y));
        if map.flattens() || !map.is_finite() {
            return Ok(());
        }
        let Some(style) = self.marker_style(marker, &drawing.style)? else { return Ok(()) };
        let clipped = if hides(&self.declared(marker)?) { self.window(map, (wide, high), drawing.clipped) } else { drawing.clipped };
        let frame = Frame {
            label: label.to_string(),
            source: marker,
            user: None,
            within: self.within(marker)?,
            moved: None,
            turn: None,
            angle: None,
            flip: false,
        };
        self.frames.push(frame);
        let content = Drawing { map: map.after(fit), style, clipped, viewport };
        let walked = self.walk(marker.descendants().skip(1), marker.id(), Context::Shown(content));
        self.frames.pop();
        walked
    }

    /// The style the content of `marker` inherits: from the marker and the elements round it, with the paints of
    /// the shape it marks, drawn with `shape`, for `context-fill` and `context-stroke`, under the shape's veil.
    /// `None` when the marker's own `opacity` is 0.
    fn marker_style(&mut self, marker: Node<'a, 'input>, shape: &Style<'a>) -> Result<Option<Style<'a>>, Diagnostic> {
        let mut round: Vec<Node<'a, 'input>> = marker.ancestors().filter(Node::is_element).collect();
        round.reverse();
        let mut style = Style::default();
        for element in round {
            // An element round a marker hides nothing of it, whatever its `display`: no marker shows where it is.
            style = style.inherited(&self.declared(element)?);
        }
        let own = style.opacity;
        style.transparent = false;
        style.veil = self.veiled(own, shape.veil);
        style.context = shape.context().context;
        Ok((own > 0.0).then_some(style))
    }
}

impl Corner {
    /// The turn of a marker whose `orient` is `orient` on this corner, the outline's `first` or not.
    fn turn(&self, orient: Option<&str>, first: bool) -> Affine {
        let way = match (orient, self.comes, self.goes) {
            (Some("auto" | "auto-start-reverse"), Some(comes), Some(goes)) => {
                let (x, y) = (comes.0 + goes.0, comes.1 + goes.1);
                // A line that turns right back on itself has no half-way: the marker looks aside.
                unit(x, y).unwrap_or((-comes.1, comes.0))
            }
            (Some("auto" | "auto-start-reverse"), Some(way), None) | (Some("auto" | "auto-start-reverse"), None, Some(way)) => way,
            (Some("auto" | "auto-start-reverse"), None, None) | (None, ..) => return Affine::IDENTITY,
            (Some(angle), ..) => return Angle::from_str(angle).map_or(Affine::IDENTITY, |angle| Affine::rotate(angle.to_degrees())),
        };
        if first && orient == Some("auto-start-reverse") { Affine::towards(-way.0, -way.1) } else { Affine::towards(way.0, way.1) }
    }
}

/// The corners of `subs` in order. `inner` are the segments that end inside an arc, each by its subpath and its
/// place in it.
fn corners(subs: &[Sub], inner: &[(usize, usize)]) -> Vec<Corner> {
    let mut found: Vec<Corner> = Vec::new();
    for (sub, at) in subs.iter().zip(0..) {
        let begins = found.len();
        found.push(Corner { at: sub.start, comes: None, goes: None });
        let mut from = sub.start;
        for (seg, place) in sub.segs.iter().copied().chain(sub.closed.then_some(Seg::Line(sub.start))).zip(0..) {
            let (first, second, end) = match seg {
                Seg::Line(end) => (from, end, end),
                Seg::Quad(control, end) => (control, control, end),
                Seg::Cubic(first, second, end) => (first, second, end),
            };
            let way = |points: [(V, V); 3]| points.into_iter().find_map(|(a, b)| unit(b.0 - a.0, b.1 - a.1));
            let goes = way([(from, first), (from, second), (from, end)]);
            let comes = way([(second, end), (first, end), (from, end)]);
            if let Some(corner) = found.last_mut()
                && corner.goes.is_none()
            {
                corner.goes = goes;
            }
            if inner.binary_search(&(at, place)).is_ok() {
                // The next curve of the arc goes on from here, and the corner is where the arc ends.
                from = end;
                continue;
            }
            found.push(Corner { at: end, comes, goes: None });
            from = end;
        }
        // A closed subpath runs on from its end into its start.
        if sub.closed {
            let goes = found.get(begins).and_then(|corner| corner.goes);
            // Drawn back to its start before it closes, it closes with a line of no length, which has no direction.
            let comes = found.iter().rev().take(2).find_map(|corner| corner.comes);
            for corner in [begins, found.len() - 1] {
                if let Some(corner) = found.get_mut(corner) {
                    (corner.comes, corner.goes) = (comes, goes);
                }
            }
        }
    }
    found
}

/// The direction (`x`, `y`), 1 long; `None` without a length.
fn unit(x: f64, y: f64) -> Option<V> {
    let long = math::hypot(x, y);
    (long > 0.0 && long.is_finite()).then(|| (x / long, y / long))
}
