//! A fill's linear gradient, placed as a viewer places it, for a linear gradient fill to sew
//! (`docs/src/design/svg-input.md` › Gradients, M10.12).
//!
//! **Why as a viewer places it.** The engine sews the gradient the drawing shows: its start and end in the
//! design's millimetres, and its stops. So the reader applies what SVG says of a gradient before it hands it
//! on. A gradient takes what it doesn't say itself from the gradient its `href` names: its vector, its units
//! and its `gradientTransform` from the nearest one that says them, and its stops from the nearest one that
//! has any. Its vector is in user units with `gradientUnits="userSpaceOnUse"`, as Inkscape writes it, and
//! otherwise in shares of the shape's bounding box, SVG's default. Ink/Stitch reads neither the vector
//! another gradient gives nor the bounding box's shares (`DEV-SVG-027`).
//!
//! **The stops.** Each stop's offset is a number or a percentage, kept from 0 to 1 and never before the stop
//! before, as SVG keeps it. Its colour is its `stop-color`, black where it says nothing usable, and its
//! opacity its `stop-opacity` times its colour's alpha. A stop of opacity 0 is transparent.
//!
//! **The colour it shows on average** (`REQ-SVG-020`). An automatic element sews in one thread, so a gradient that
//! paints it, a linear or a radial one, gives it the average of what it shows over the shape: the gradient is
//! read at points spread evenly over the shape ([`super::shown::points`]), and a colour counts there as far as it
//! covers what is beneath it. So a stop counts by the length its colour reaches over, and one outside the shape
//! not at all.
//!
//! **What costs.** Each gradient followed and each stop read is a unit of the budget, and each stop's style
//! costs as an element's does. An average costs a unit for each stop at each point.

use std::str::FromStr;

use roxmltree::Node;
use stitchcraft_core::{Diagnostic, Point};
use stitchcraft_engine::design::{Gradient, GradientStop, within_working_limit};
use stitchcraft_plan::Rgb;
use svgtypes::{Color, Length, LengthUnit};

use super::shown::channel;
use super::{Axis, MAX_HOPS, Reader};
use crate::inkstitch;
use crate::path::{self, Sub};
use crate::style::{rgb, share, without_icc};
use crate::transform::{self, Affine, user_units};

/// The vector a linear gradient says nothing of: from its box's left side to its right, along its top.
const VECTOR: [(&str, &str, Axis); 4] = [("x1", "0%", Axis::X), ("y1", "0%", Axis::Y), ("x2", "100%", Axis::X), ("y2", "0%", Axis::Y)];

/// The circle a radial gradient says nothing of, and the circle it starts at.
const CIRCLE: [(&str, &str, Axis); 4] = [("cx", "50%", Axis::X), ("cy", "50%", Axis::Y), ("r", "50%", Axis::Other), ("fr", "0%", Axis::Other)];

/// A radial gradient's focus, which is its circle's centre when it says nothing of it.
const FOCUS: [(&str, &str, Axis); 2] = [("fx", "50%", Axis::X), ("fy", "50%", Axis::Y)];

impl<'a, 'input> Reader<'_, 'a, 'input> {
    /// The linear gradient `server` paints the shape `label` with, whose outline is `subs` in its user units,
    /// which `map` takes to millimetres: its start and end placed as the module's docs say, and its stops.
    /// `None` when it places none: it has fewer than 2 stops, or its units are the shape's box and the box
    /// has no width or no height, which a viewer paints nothing with. A part of it that can't be used is named
    /// with `SC-W0804` and left as a viewer leaves it.
    pub(super) fn gradient(&mut self, server: Node<'a, 'input>, subs: &[Sub], map: Affine, label: &str) -> Result<Option<Gradient>, Diagnostic> {
        let chain = self.gradients(server)?;
        let Some(stops) = self.gradient_stops(&chain)?.filter(|stops| stops.len() >= 2) else { return Ok(None) };
        let id = server.attribute("id").unwrap_or_default();
        let [x1, y1, x2, y2] = self.numbers(&chain, "linearGradient", VECTOR, id, label);
        let Some(placed) = self.placed_by(&chain, subs, map, id, label)? else { return Ok(None) };
        let point = |(x, y): (f64, f64)| Point::new(x, y).ok().filter(|p| within_working_limit(*p));
        let (Some(start), Some(end)) = (point(placed.apply(x1, y1)), point(placed.apply(x2, y2))) else {
            let message = format!(
                "The gradient `{id}` that `{label}` is filled with reaches more than 10 m from the origin, or its place is no number, so the \
                 fill is sewn without it."
            );
            self.unusable(label, message);
            return Ok(None);
        };
        Ok(Some(Gradient { start, end, stops }))
    }

    /// What the paint server `server` shows of the shape `label` on average, as the module's docs say, when its
    /// outline is `subs` in its user units, which `map` takes to millimetres, and `at` are points spread over it: a
    /// colour, and how far it covers what is beneath it. `None` when it paints nothing.
    pub(super) fn average(
        &mut self,
        server: Node<'a, 'input>,
        (subs, map): (&[Sub], Affine),
        at: &[Point],
        label: &str,
    ) -> Result<Option<(Rgb, f64)>, Diagnostic> {
        let chain = self.gradients(server)?;
        let Some(stops) = self.gradient_stops(&chain)? else { return Ok(None) };
        let id = server.attribute("id").unwrap_or_default();
        let way = if server.tag_name().name() == "radialGradient" {
            let [cx, cy, r, fr] = self.numbers(&chain, "radialGradient", CIRCLE, id, label);
            // The focus is the centre, unless it is given.
            let said = |name: &str| chain.iter().any(|g| g.tag_name().name() == "radialGradient" && g.has_attribute(name));
            let [fx, fy] = self.numbers(&chain, "radialGradient", FOCUS, id, label);
            Way::Radial { centre: (cx, cy), radius: r, focus: (if said("fx") { fx } else { cx }, if said("fy") { fy } else { cy }), inner: fr }
        } else {
            let [x1, y1, x2, y2] = self.numbers(&chain, "linearGradient", VECTOR, id, label);
            Way::Linear { from: (x1, y1), to: (x2, y2) }
        };
        let Some(placed) = self.placed_by(&chain, subs, map, id, label)? else { return Ok(None) };
        let Some(back) = placed.inverse() else { return Ok(None) };
        let spread = chain.iter().find_map(|g| g.attribute("spreadMethod")).unwrap_or_default().trim();
        let (mut channels, mut covers) = ([0.0; 3], 0.0);
        for point in at {
            self.charge(stops.len() as u64)?;
            let (x, y) = back.apply(point.x(), point.y());
            // Outside the cone of a focus beyond its circle a gradient paints nothing.
            let Some(along) = way.along(x, y) else { continue };
            let along = match spread {
                "repeat" => along - along.floor(),
                "reflect" => 1.0 - (along.rem_euclid(2.0) - 1.0).abs(),
                _ => along,
            };
            let (colour, alpha) = painted_at(&stops, along);
            covers += alpha;
            for (sum, channel) in channels.iter_mut().zip(colour) {
                *sum += channel * alpha;
            }
        }
        if covers <= 0.0 {
            return Ok(None);
        }
        let [r, g, b] = channels.map(|sum| channel(sum / covers));
        Ok(Some((Rgb::new(r, g, b), covers / at.len() as f64)))
    }

    /// The numbers `wanted` of the gradients `chain`, each a name, its default and the way it runs: from the nearest
    /// gradient named `kind` that says it, in user units, or in shares of the shape's box as the gradient's units
    /// say. One of the gradient `id` that `label` is painted with that doesn't read is named with `SC-W0804`, and
    /// its default used.
    fn numbers<const N: usize>(
        &mut self,
        chain: &[Node<'a, 'input>],
        kind: &str,
        wanted: [(&str, &str, Axis); N],
        id: &str,
        label: &str,
    ) -> [f64; N] {
        let in_box = in_box(chain);
        wanted.map(|(name, default, axis)| {
            let text = chain.iter().filter(|g| g.tag_name().name() == kind).find_map(|g| g.attribute(name)).unwrap_or(default);
            let length = Length::from_str(text.trim()).unwrap_or_else(|_| {
                let message = format!(
                    "The {name} of the gradient `{id}` that `{label}` is filled with, \"{text}\", is not a length; {default} is used, as a \
                     viewer uses it."
                );
                self.unusable(label, message);
                Length::from_str(default).unwrap_or(Length::new_number(0.0))
            });
            match length.unit {
                LengthUnit::Percent if in_box => length.number / 100.0,
                _ => user_units(length, self.reference(axis)),
            }
        })
    }

    /// The map from the space of the gradients `chain` to millimetres, for the shape `label`, whose outline is
    /// `subs` in its user units, which `map` takes to millimetres: the box of the shape, when the gradient's units
    /// are, after the gradient's own transform. `None` when the box has no width or no height, which a viewer
    /// paints nothing with.
    fn placed_by(&mut self, chain: &[Node<'a, 'input>], subs: &[Sub], map: Affine, id: &str, label: &str) -> Result<Option<Affine>, Diagnostic> {
        let own = match chain.iter().find_map(|g| g.attribute("gradientTransform")) {
            None => Affine::IDENTITY,
            Some(text) => {
                self.charge_text(text)?;
                let own = transform::parse(text).unwrap_or_else(|reason| {
                    let message = format!(
                        "The transform of the gradient `{id}` that `{label}` is filled with cannot be used ({reason}); the gradient is placed \
                         without it."
                    );
                    self.unusable(label, message);
                    Affine::IDENTITY
                });
                let size = if in_box(chain) { (1.0, 1.0) } else { self.viewport };
                self.about(own, chain.iter().find_map(|g| g.attribute("transform-origin")), size, id)
            }
        };
        if !in_box(chain) {
            return Ok(Some(map.after(own)));
        }
        Ok(match path::bounds(subs) {
            Some((x, y, width, height)) if width > 0.0 && height > 0.0 => {
                Some(map.after(Affine::translate(x, y).after(Affine::scale(width, height))).after(own))
            }
            _ => None,
        })
    }

    /// `server` and the gradients it names in turn by their `href`s, as far as they name gradients, each once.
    pub(super) fn gradients(&mut self, server: Node<'a, 'input>) -> Result<Vec<Node<'a, 'input>>, Diagnostic> {
        let mut chain = vec![server];
        let mut current = server;
        for _ in 0..MAX_HOPS {
            self.charge(1)?;
            let named = inkstitch::href(current).and_then(|h| h.trim().strip_prefix('#')).and_then(|id| self.by_id(id));
            let Some(next) = named.filter(|next| matches!(next.tag_name().name(), "linearGradient" | "radialGradient") && !chain.contains(next))
            else {
                break;
            };
            chain.push(next);
            current = next;
        }
        Ok(chain)
    }

    /// The stops of the first gradient of `chain` that has any, as the module's docs read them; `None` when none
    /// has, which paints nothing.
    pub(super) fn gradient_stops(&mut self, chain: &[Node<'a, 'input>]) -> Result<Option<Vec<GradientStop>>, Diagnostic> {
        for gradient in chain {
            let mut stops: Vec<GradientStop> = Vec::new();
            for child in gradient.children() {
                self.charge(1)?;
                if !(self.is_svg(child) && child.tag_name().name() == "stop") {
                    continue;
                }
                let before = stops.last().map_or(0.0, |stop| stop.offset);
                let offset = child.attribute("offset").and_then(share).unwrap_or(0.0).max(before);
                let (colour, alpha) = self.stop_paint(child)?;
                let opacity = self.declared(child)?.get("stop-opacity").and_then(share).unwrap_or(1.0);
                stops.push(GradientStop { offset, colour, opacity: opacity * alpha });
            }
            if !stops.is_empty() {
                return Ok(Some(stops));
            }
        }
        Ok(None)
    }

    /// A stop's `stop-color`, its `color` for `currentColor`, and the colour's alpha from 0 to 1: black where
    /// it says nothing usable, as in a viewer.
    fn stop_paint(&mut self, stop: Node<'a, 'input>) -> Result<(Rgb, f64), Diagnostic> {
        let black = Color::black();
        let declared = self.declared(stop)?;
        let value = declared.get("stop-color").map(without_icc).unwrap_or("black");
        let colour = if value.trim().eq_ignore_ascii_case("currentColor") {
            let mut found = None;
            // `color` inherits: the nearest element from the stop up that sets it.
            for node in stop.ancestors() {
                self.charge(1)?;
                found = self.declared(node)?.get("color").and_then(|v| Color::from_str(without_icc(v)).ok());
                if found.is_some() {
                    break;
                }
            }
            found.unwrap_or(black)
        } else {
            Color::from_str(value).unwrap_or(black)
        };
        Ok((rgb(colour), f64::from(colour.alpha) / 255.0))
    }
}

/// Whether the gradients `chain` are in shares of the shape's box, SVG's default, and not in user units.
fn in_box(chain: &[Node<'_, '_>]) -> bool {
    chain.iter().find_map(|g| g.attribute("gradientUnits")).is_none_or(|units| units.trim() != "userSpaceOnUse")
}

/// Which way a gradient's colours run, in its own space.
enum Way {
    /// Along a vector.
    Linear { from: (f64, f64), to: (f64, f64) },
    /// From the circle of the radius `inner` round `focus` out to the circle of `radius` round `centre`.
    Radial { centre: (f64, f64), radius: f64, focus: (f64, f64), inner: f64 },
}

impl Way {
    /// How far along the gradient the point (`x`, `y`) lies, 0 at its first stop's end and 1 at its last's: `None`
    /// where the gradient paints nothing. A gradient of no length is all its last stop, past its end.
    fn along(&self, x: f64, y: f64) -> Option<f64> {
        match *self {
            Way::Linear { from, to } => {
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                let along = ((x - from.0) * dx + (y - from.1) * dy) / (dx * dx + dy * dy);
                Some(if along.is_finite() { along } else { 1.0 })
            }
            Way::Radial { radius, .. } if radius <= 0.0 => Some(1.0),
            Way::Radial { centre, radius, focus, inner } => {
                // The largest t whose circle, inner + t·(radius - inner) round focus + t·(centre - focus), goes through
                // the point: a·t² - 2·b·t + c = 0.
                let (dx, dy, dr) = (centre.0 - focus.0, centre.1 - focus.1, radius - inner);
                let (px, py) = (x - focus.0, y - focus.1);
                let (a, b, c) = (dx * dx + dy * dy - dr * dr, px * dx + py * dy + inner * dr, px * px + py * py - inner * inner);
                let roots = if a == 0.0 {
                    [c / b / 2.0; 2]
                } else {
                    let root = (b * b - a * c).sqrt();
                    [(b + root) / a, (b - root) / a]
                };
                roots.into_iter().filter(|t| t.is_finite() && inner + t * dr >= 0.0).max_by(f64::total_cmp)
            }
        }
    }
}

/// The colour's channels and the opacity of `stops` at `along`, between the 2 stops round it, or the nearest
/// stop's outside them.
fn painted_at(stops: &[GradientStop], along: f64) -> ([f64; 3], f64) {
    let of = |stop: &GradientStop| ([stop.colour.r, stop.colour.g, stop.colour.b].map(f64::from), stop.opacity);
    // Of stops at one offset, the last paints from there on.
    let after = stops.partition_point(|stop| stop.offset <= along);
    let before = after.checked_sub(1).and_then(|at| stops.get(at));
    match (before, stops.get(after)) {
        (Some(a), Some(b)) => {
            let share = (along - a.offset) / (b.offset - a.offset);
            let (([r, g, b_], alpha), (to, opacity)) = (of(a), of(b));
            let mix = |from: f64, to: f64| from + (to - from) * share;
            let [to_r, to_g, to_b] = to;
            ([mix(r, to_r), mix(g, to_g), mix(b_, to_b)], mix(alpha, opacity))
        }
        (Some(one), None) | (None, Some(one)) => of(one),
        (None, None) => ([0.0; 3], 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far along `way` the point lies, to a billionth.
    fn along(way: &Way, x: f64, y: f64) -> Option<f64> {
        way.along(x, y).map(|t| (t * 1e9).round() / 1e9)
    }

    #[test]
    fn req_svg_020_a_point_lies_as_far_along_a_vector_as_square_across_to_it() {
        // 2 fifths of the way along (3, 4) from (2, 3), and twice (-4, 3) aside.
        let way = Way::Linear { from: (2.0, 3.0), to: (5.0, 7.0) };
        assert_eq!(along(&way, 2.0 + 1.2 - 8.0, 3.0 + 1.6 + 6.0), Some(0.4));
    }

    #[test]
    fn req_svg_020_a_point_lies_as_far_along_a_radial_gradient_as_the_largest_circle_through_it() {
        // Circles from the radius 2 round the focus (2, 3) to `radius` round (5, 7), 5 away.
        let way = |radius: f64| Way::Radial { centre: (5.0, 7.0), radius, focus: (2.0, 3.0), inner: 2.0 };
        // At 0.4 the circle's centre is (3.2, 4.6), and its radius is 4.8, or 4 where the circles all touch.
        assert_eq!(along(&way(9.0), 3.2 + 4.8 * 0.6, 4.6 - 4.8 * 0.8), Some(0.4));
        assert_eq!(along(&way(7.0), 3.2 + 4.0 * 0.6, 4.6 - 4.0 * 0.8), Some(0.4));
        // Circles that open a cone: straight on from the focus, 14.8 away, the circle at 1.6 reaches the point with its
        // front, and the one at 8.4 with its back. A point beside the cone is on none.
        assert_eq!(along(&way(5.0), 2.0 + 14.8 * 0.6, 3.0 + 14.8 * 0.8), Some(8.4));
        assert_eq!(along(&way(5.0), 2.0 - 40.0, 3.0 + 30.0), None);
    }

    #[test]
    fn req_svg_020_between_2_stops_the_colour_and_the_opacity_lie_between_theirs() {
        let stop = |offset: f64, colour: [u8; 3], opacity: f64| GradientStop { offset, colour: Rgb::new(colour[0], colour[1], colour[2]), opacity };
        let stops = [stop(0.2, [10, 20, 30], 0.3), stop(0.7, [60, 130, 200], 0.8)];
        let (colour, opacity) = painted_at(&stops, 0.3);
        for (a, b) in colour.into_iter().chain([opacity]).zip([20.0, 42.0, 64.0, 0.4]) {
            assert!((a - b).abs() < 1e-9, "{a} is not {b}");
        }
        assert_eq!([painted_at(&stops, 0.1).1, painted_at(&stops, 0.9).1], [0.3, 0.8]);
    }
}
