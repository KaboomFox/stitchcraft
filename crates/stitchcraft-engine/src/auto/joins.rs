//! The letters of a text that overlap sew once (`REQ-FONT-069`), and a glyph filled whole sews as rows
//! (`REQ-AUTO-229`).
//!
//! Design: `docs/src/design/fonts.md` › Letters that overlap sew once. Each glyph of a font file is digitized
//! alone in its frame (`REQ-FONT-047`), so where the letters of a connected script overlap, at every join,
//! both glyphs sewed their own rows over the same cloth: measured on 2026-12-15, at the thickest spot of 5 of
//! 6 script texts 2 neighbouring glyphs both laid top rows. So before the glyphs are framed, [`sewing`] makes
//! one glyph of the glyphs of a text that overlap by more than [`OVERLAP_MM2`], with the same thread, settings
//! and clips, and that sew as rows: its outline is the union of theirs, in its first glyph's frame, and the
//! trim or stop after the last follows it. It is digitized and sewn as one glyph is, so its rows lie once
//! over each join. Joined in the design's millimetres and moved into the first glyph's frame, it is the same
//! area wherever its letters were set: along a path the frames turn, and the union of their placed outlines
//! is still the word.
//!
//! A joined word, like a script's single letters, often has no part narrow enough to sew along its middle,
//! and the rules then sewed it as itself: a fill with its underlay and a run round its outline, 2 layers over
//! a wide area. [`whole`] sews such a glyph as rows when its rules sew rows, as its narrow parts already do
//! (`REQ-AUTO-226` to `REQ-AUTO-228`). Both go by `auto_narrow_rows` and `auto_stitch` (`rows::on`): with
//! rows off or a stitch named, the glyphs sew each alone, as before.
//!
//! When the region code can't join the glyphs, a bug, or the work runs out, the text's glyphs sew each alone,
//! as before this rule, and `SC-W1136` (or `SC-E0009` for the bug) says so.

use std::borrow::Cow;
use std::convert::Infallible;
use std::sync::Arc;

use stitchcraft_core::{Budget, Code, Diagnostic, Exhausted, Meter, Point};

use super::{AutoParams, Sewing, glyph, glyphs, held, inner, letters, outline, parts_of, rows, split_after};
use crate::design::{Design, Element, FillRule, Frame, Lettered, Shape};
use crate::normalize::region::{Polygon, ops};

/// The least area, in square millimetres, that 2 glyphs of a text must share to be joined: glyphs that share
/// this much or less only touch.
pub(crate) const OVERLAP_MM2: f64 = 0.01;

/// What automatic digitizing sews of `design` (`super::sewing`): its glyphs that overlap joined, then each
/// glyph of a font file digitized alone in its frame and placed (`REQ-FONT-047`).
pub(super) fn sewing<'d>(design: &'d Design, budget: &Budget, strict: bool, planner: Option<&glyphs::Planner<'_>>) -> Sewing<'d> {
    let (joined, said) = joined(design, budget);
    let mut sewing = match &joined {
        Some(joined) => owned(framed(joined, budget, strict, planner)),
        None => framed(design, budget, strict, planner),
    };
    sewing.diagnostics.extend(said);
    sewing
}

/// Each glyph of a font file of `design` digitized alone in its frame and placed (`REQ-FONT-047`).
fn framed<'d>(design: &'d Design, budget: &Budget, strict: bool, planner: Option<&glyphs::Planner<'_>>) -> Sewing<'d> {
    glyphs::framed(design, budget, strict, (inner, planner)).unwrap_or_else(|| inner(design, budget, strict))
}

/// Whether `element`, an automatic area none of whose parts the rules sew along its middle, and whose filled
/// parts are `filled`, sews those parts as rows (`REQ-AUTO-229`): a glyph of a font file that has parts, by
/// `rules` that sew rows.
pub(super) fn whole(element: &Element, filled: &[Polygon], rules: &AutoParams) -> bool {
    glyph(element) && rows::on(rules) && !filled.is_empty()
}

/// [`Sewing`] made of a design built here, owned.
fn owned(sewing: Sewing<'_>) -> Sewing<'static> {
    let Sewing { elements, diagnostics, base, made, limits, leaning, once, framed, crowding } = sewing;
    Sewing { elements: Cow::Owned(elements.into_owned()), diagnostics, base, made, limits, leaning, once, framed, crowding }
}

/// Why the glyphs of a text sew each alone.
#[derive(Debug, PartialEq)]
enum Apart {
    /// Joining them needed more work than the budget allows.
    Work,
    /// The region code could not join the edges of a region into rings (a bug).
    Unjoined,
}

impl From<Exhausted> for Apart {
    fn from(_: Exhausted) -> Self {
        Apart::Work
    }
}

/// What is said of a text whose glyphs sew each alone for `apart`, naming its first glyph `first`, with the
/// work `work` that joining a text may use.
fn said(apart: &Apart, first: &Element, work: u64) -> Diagnostic {
    let consequence = "so each of its letters sews alone, and where they overlap both sew";
    let said = match apart {
        Apart::Work => Diagnostic::new(
            Code::LettersSewnApart,
            format!("Joining the letters of this text that overlap needed more than the work budget of {work} units, {consequence}."),
        ),
        Apart::Unjoined => Diagnostic::new(
            Code::InternalCheckFailed,
            format!(
                "Joining the letters of this text that overlap, the edges of a region could not be joined into rings, {consequence}. This is \
                 a bug in StitchCraft."
            ),
        ),
    };
    said.with_element(first.id.clone())
}

/// `design` with the glyphs of each text that overlap joined, with what is said of the texts whose glyphs
/// couldn't be: `None` when nothing joins. Each text has the budget's work to itself.
fn joined(design: &Design, budget: &Budget) -> (Option<Design>, Vec<Diagnostic>) {
    let elements = design.elements();
    let at: Vec<usize> = (0..elements.len()).filter(|&n| elements.get(n).is_some_and(|e| e.automatic && glyph(e))).collect();
    let glyphs: Vec<&Element> = at.iter().filter_map(|&n| elements.get(n)).collect();
    let (mut joins, mut said) = (Vec::new(), Vec::new());
    for text in letters::texts_of(&glyphs) {
        let Some(of) = glyphs.get(text.clone()) else { continue };
        match joins_of(of, &mut budget.meter()) {
            Ok(found) => joins.extend(found.into_iter().map(|(members, element)| (members.into_iter().map(|m| m + text.start).collect(), element))),
            Err(apart) => said.extend(of.first().map(|first| self::said(&apart, first, budget.max_work))),
        }
    }
    if joins.is_empty() {
        return (None, said);
    }
    // Each join stands where its first glyph stood; its other glyphs are left out.
    let mut out = Vec::with_capacity(elements.len());
    for (n, element) in elements.iter().enumerate() {
        let glyph = at.binary_search(&n).ok();
        match glyph.and_then(|g| joins.iter().find(|(members, _): &&(Vec<usize>, Element)| members.contains(&g)).map(|join| (g, join))) {
            Some((g, (members, joined))) if members.first() == Some(&g) => out.push(joined.clone()),
            Some(_) => {}
            None => out.push(element.clone()),
        }
    }
    match design.with_elements(out) {
        Ok(joined) => (Some(joined), said),
        Err(diagnostic) => (None, [said, vec![diagnostic]].concat()),
    }
}

/// The joins of `text`, the glyphs of one text in the order they were set: for each group of 2 or more that
/// overlap, their places in `text` and the glyph they make, with `meter`'s work.
fn joins_of(text: &[&Element], meter: &mut Meter) -> Result<Vec<(Vec<usize>, Element)>, Apart> {
    let mut areas = Vec::with_capacity(text.len());
    for glyph in text {
        areas.push(area(glyph, meter)?);
    }
    // A group for each glyph, by union: the first glyph of its group.
    let mut group: Vec<usize> = (0..text.len()).collect();
    for (a, (one, area_a)) in text.iter().zip(&areas).enumerate() {
        for (b, (other, area_b)) in text.iter().zip(&areas).enumerate().skip(a + 1) {
            let (Some(area_a), Some(area_b)) = (area_a, area_b) else { continue };
            if !alike(one, other) || !boxes_meet(area_a, area_b) {
                continue;
            }
            let common = ops::intersection(area_a, area_b, meter)?.map_err(|_| Apart::Unjoined)?;
            if overlaps(ops::area_of(&common)) {
                let (ra, rb) = (root(&group, a), root(&group, b));
                if let Some(slot) = group.get_mut(ra.max(rb)) {
                    *slot = ra.min(rb);
                }
            }
        }
    }
    let mut joins = Vec::new();
    for first in 0..text.len() {
        let members: Vec<usize> = (first..text.len()).filter(|&m| root(&group, m) == first).collect();
        if members.len() < 2 {
            continue;
        }
        let parts: Vec<&[Polygon]> = members.iter().filter_map(|&m| areas.get(m)?.as_deref()).collect();
        let union = ops::union(parts, meter)?.map_err(|_| Apart::Unjoined)?;
        let glyphs: Vec<&Element> = members.iter().filter_map(|&m| text.get(m).copied()).collect();
        joins.extend(merged(&glyphs, &union).map(|element| (members, element)));
    }
    Ok(joins)
}

/// Whether 2 glyphs that share `common` square millimetres overlap: by more than [`OVERLAP_MM2`].
fn overlaps(common: f64) -> bool {
    common > OVERLAP_MM2
}

/// The first glyph of the group of glyph `n`.
fn root(group: &[usize], mut n: usize) -> usize {
    while let Some(&up) = group.get(n).filter(|&&up| up != n) {
        n = up;
    }
    n
}

/// The area of `element`, a glyph, in the design, when it sews as rows: `None` when it doesn't, or is no fill.
fn area(element: &Element, meter: &mut Meter) -> Result<Option<Vec<Polygon>>, Apart> {
    let Ok(rules) = AutoParams::from_set(&element.params) else { return Ok(None) };
    let Shape::Fill { path, rule, .. } = &element.shape else { return Ok(None) };
    if !rows::on(&held(element, rules.params)) {
        return Ok(None);
    }
    Ok(Some(parts_of(path, *rule, meter)?.map_err(|_| Apart::Unjoined)?))
}

/// Whether glyphs `a` and `b` sew alike, so that they may be joined: the same thread, the same settings but
/// those that act after them, and the same clips.
fn alike(a: &Element, b: &Element) -> bool {
    a.thread == b.thread && split_after(&a.params).0 == split_after(&b.params).0 && a.clips == b.clips
}

/// Whether the boxes round `a` and `b` meet.
fn boxes_meet(a: &[Polygon], b: &[Polygon]) -> bool {
    let bounds = |parts: &[Polygon]| {
        parts.iter().flat_map(|p| p.outline.iter()).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |[x0, y0, x1, y1], p| {
            [x0.min(p.x()), y0.min(p.y()), x1.max(p.x()), y1.max(p.y())]
        })
    };
    let ([ax0, ay0, ax1, ay1], [bx0, by0, bx1, by1]) = (bounds(a), bounds(b));
    ax0 <= bx1 && bx0 <= ax1 && ay0 <= by1 && by0 <= ay1
}

/// The glyph that `members`, glyphs of one text that overlap, make, whose area in the design is `union`: the
/// first's, its outline the union in the design and in the first's frame, its advance reaching where the
/// last's ends, named by its members' names, with the settings that act after the last.
fn merged(members: &[&Element], union: &[Polygon]) -> Option<Element> {
    let (first, last) = (members.first()?, members.last()?);
    let (Some(Lettered::Glyph(frame)), Some(Lettered::Glyph(own))) = (&first.lettered, &last.lettered) else { return None };
    let placed = outline(union);
    let local = placed.map(|p| Ok::<Point, Infallible>(frame.local(p))).ok()?;
    let mut joined = Frame::new(frame.origin(), frame.along(), Arc::new(local))?;
    // The joined glyph moves the pen as far as its last glyph does.
    if let Some(end) = own.advance().and_then(|advance| Point::new(advance, 0.0).ok()) {
        joined = joined.with_advance(frame.local(own.place(end)).x());
    }
    if let Some((at, height)) = frame.text() {
        joined = joined.with_text(at, height);
    }
    let (mut params, _) = split_after(&first.params);
    for (key, value) in split_after(&last.params).1 {
        params.set(key.as_str(), value.as_str());
    }
    let Shape::Fill { gradient, .. } = &first.shape else { return None };
    let name: String = members.iter().filter_map(|m| m.name.as_deref()).collect();
    Some(Element {
        name: (!name.is_empty()).then_some(name),
        shape: Shape::Fill { path: placed, rule: FillRule::NonZero, gradient: gradient.clone() },
        params,
        lettered: Some(Lettered::Glyph(joined)),
        ..Element::clone(first)
    })
}

#[cfg(test)]
mod tests;
