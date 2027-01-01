//! The fabric's colour, left unsewn wherever a picture has it (`REQ-AUTO-284`,
//! `docs/src/design/image-to-embroidery.md` › The fabric's colour).
//!
//! **Why.** A logo with black letters goes on a black cap. Sewn, the letters are black thread on black cloth: stitches nobody sees, stiff to
//! wear, in a black that isn't quite the cap's. A person who says what colour the cap has wants the cap itself to show there.
//!
//! **What it is.** The settings of a design may name the fabric's colour ([`crate::design::DesignSettings::fabric`]). An automatic shape within
//! [`ALIKE`] of it isn't sewn. What shows of it is cut out of every automatic area under it as well: a trace that stacks its colours draws the
//! areas below whole, and they would sew where the fabric is to show. What lies over it stays as it is, and so does a line under it.
//!
//! It comes after the paper and the background are found (`super::paper`), which go by all of the picture.

use stitchcraft_core::{Budget, Code, Diagnostic, Fix, Meter};
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::{Lab, ciede2000};

use super::paper::Cleared;
use super::{Failed, joined, near, no_area, parts_of, stroked};
use crate::auto::{AutoParams, Style, outline};
use crate::design::{Design, Element, FillRule, Shape};
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops;

/// The farthest a shape's colour lies from the fabric's and is still left unsewn (CIEDE2000): a shade off. A trace's colours are the picture's,
/// and black in a picture is seldom quite black: #1d1d1d is 6.5 from it. On 57 drawings of 2026-12-31 each colour from 6.8 to 10 from the one
/// left bare was a detail of its own, such as the shaded side of a red box.
pub const ALIKE: f64 = 6.6;

/// What the host's settings call the fabric's colour.
pub const NAME: &str = "fabric_colour";
/// What a dialog calls it.
pub const LABEL: &str = "Fabric color";
/// What it does, for people.
pub const HELP: &str = "Leaves what has the fabric's color unsewn, so that the fabric shows there: a black logo on a black cap. A thread's name, such as black, or #rrggbb. Empty sews every color.";

/// How far the colour of `element` lies from that of `fabric`.
fn away(element: &Element, fabric: Rgb) -> f64 {
    ciede2000(Lab::from_rgb(element.thread.color), Lab::from_rgb(fabric))
}

/// `design` without what has the colour of the fabric that its settings name. `rules` are each shape's settings of the rules, none for a
/// shape with settings of its own, which sews as they say. With `background` the lowest shape is the picture's background, which is left out already
/// and stays the lowest.
pub(in crate::auto) fn bared(design: &Design, rules: &[Option<AutoParams>], background: bool, budget: &Budget) -> Cleared {
    let Some(fabric) = design.settings.fabric else { return Cleared::untouched(design, Vec::new()) };
    let bare: Vec<usize> = design
        .elements()
        .iter()
        .zip(rules)
        .enumerate()
        .filter(|(at, (element, rules))| !(background && *at == 0) && rules.is_some() && away(element, fabric) <= ALIKE)
        .map(|(at, _)| at)
        .collect();
    if bare.is_empty() {
        return Cleared::untouched(design, vec![nothing_alike(design, fabric)]);
    }
    cut_out(design, rules, &bare, &mut budget.meter()).unwrap_or_else(|failed| {
        let said = failed.said_of_all(Code::AutoFabric, "what has the fabric's colour", "all of it sews", budget.max_work);
        Cleared::untouched(design, vec![said])
    })
}

/// The region `element` paints.
fn region(element: &Element, meter: &mut Meter) -> Result<Vec<Polygon>, Failed> {
    match &element.shape {
        Shape::Fill { path, rule, .. } => parts_of(path, *rule, meter)?.map_err(|_| Failed::Unjoined),
        Shape::Stroke { path, width, join, cap } => {
            let style = Style { width: *width, join: *join, cap: *cap, split: false, least: 0.0 };
            Ok(stroked(path, style, meter)?.map(|(_, parts)| parts).unwrap_or_default())
        }
    }
}

/// `design` without its shapes at the places `bare`, and without what lies under what shows of them.
fn cut_out(design: &Design, rules: &[Option<AutoParams>], bare: &[usize], meter: &mut Meter) -> Result<Cleared, Failed> {
    // From the highest shape down: what is painted over so far, and where the fabric is to show.
    let (mut over, mut open): (Vec<Polygon>, Vec<Polygon>) = (Vec::new(), Vec::new());
    let mut left = Vec::with_capacity(design.elements().len());
    for (at, (element, rules)) in design.elements().iter().zip(rules).enumerate().rev() {
        let region = region(element, meter)?;
        if bare.contains(&at) {
            let shows = joined(ops::difference(&region, &over, meter))?;
            open = joined(ops::union([open.as_slice(), shows.as_slice()], meter))?;
            continue;
        }
        over = joined(ops::union([over.as_slice(), region.as_slice()], meter))?;
        let (Some(_), Shape::Fill { gradient, .. }, true) = (rules, &element.shape, meets(&region, &open)) else {
            left.push((element.clone(), at));
            continue;
        };
        let rest = joined(ops::difference(&region, &open, meter))?;
        // An area wholly under what isn't sewn is gone with it. One that only touches it stays as it is drawn.
        if no_area(ops::area_of(&rest)) {
            continue;
        }
        let element = if no_area(ops::area_of(&region) - ops::area_of(&rest)) {
            element.clone()
        } else {
            let shape = Shape::Fill { path: outline(&rest), rule: FillRule::NonZero, gradient: gradient.clone() };
            Element { shape, ..element.clone() }
        };
        left.push((element, at));
    }
    left.reverse();
    let (elements, kept): (Vec<Element>, Vec<usize>) = left.into_iter().unzip();
    let Ok(design) = design.with_elements(elements) else { return Err(Failed::Unjoined) };
    Ok(Cleared::left(design, kept, vec![left_bare(bare.len())]))
}

/// Whether one of `parts` may meet one of `others`, by their boxes.
fn meets(parts: &[Polygon], others: &[Polygon]) -> bool {
    parts.iter().map(|part| Envelope::of(&part.outline)).any(|part| others.iter().any(|other| near(&part, 0.0, &Envelope::of(&other.outline))))
}

/// `SC-I0938` of the `n` shapes left unsewn.
fn left_bare(n: usize) -> Diagnostic {
    let what = if n == 1 {
        "1 shape has the fabric's colour, and isn't sewn".to_string()
    } else {
        format!("{n} shapes have the fabric's colour, and aren't sewn")
    };
    Diagnostic::new(Code::AutoFabric, format!("{what}: the fabric shows there."))
}

/// `SC-I0938` when nothing in `design` has the colour `fabric`, with the nearest that there is.
fn nothing_alike(design: &Design, fabric: Rgb) -> Diagnostic {
    let nearest = design.elements().iter().min_by(|a, b| away(a, fabric).total_cmp(&away(b, fabric))).map(|element| element.thread.color);
    let hint = nearest.map_or_else(String::new, |nearest| format!("The nearest colour in it is {nearest}. Name that one if it is the fabric's."));
    Diagnostic::new(Code::AutoFabric, format!("Nothing in the picture has the fabric's colour, {fabric}, so all of it sews."))
        .with_fix(Fix::Hint(hint))
}

#[cfg(test)]
mod tests;
