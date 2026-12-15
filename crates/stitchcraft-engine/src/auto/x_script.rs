//! EXPERIMENT (x/script-joins, never merged): `SC_X_SCRIPT=join` joins the glyphs of one text whose outlines
//! overlap into one glyph before they are digitized.
//!
//! Each glyph of a text is a shape of its own and is digitized alone in its frame (`REQ-FONT-047`), so where
//! the letters of a connected script overlap, at every join, both glyphs sew their own rows over the same
//! cloth. C sets a text as one shape: every glyph's outline in one fill under the non-zero rule, so letters
//! that overlap are one area and sew once. Here the glyphs of one text, thread and settings whose areas
//! overlap (by more than [`OVERLAP_MM2`]) and that sew as rows become one glyph: its outline is every member's
//! outline under the non-zero rule, in the first member's frame, and it is digitized and sewn as one glyph
//! is. Glyphs that don't overlap, a text not sewn as rows, and every other shape are left as they are.

use std::borrow::Cow;
use std::sync::Arc;

use stitchcraft_core::{Budget, Meter, Point};

use super::{AutoParams, Sewing, glyph, held, letters, rows, split_after};
use crate::design::{Design, Element, FillRule, Frame, Lettered, Path, Segment, Shape, Subpath};
use crate::normalize::region::{self, Polygon, ops};

/// The least common area, in square millimetres, for two glyphs to count as overlapping: less is a touch.
const OVERLAP_MM2: f64 = 0.01;

/// Whether the switch is on.
fn on() -> bool {
    word("join")
}

fn word(w: &str) -> bool {
    std::env::var("SC_X_SCRIPT").is_ok_and(|v| v.split(',').any(|x| x == w))
}

/// Whether `element`, a shape whose parts are all filled, sews them as rows when its rules sew rows
/// (`SC_X_SCRIPT=whole`): a glyph. Main sews such a shape as itself, a fill with its underlay and outline.
pub(super) fn whole_rows(element: &Element) -> bool {
    word("whole") && glyph(element)
}

/// What starts the name of a joined glyph.
const JOINED: &str = "joined ";

/// Whether `element` is a joined glyph that keeps the rules' way (`SC_X_SCRIPT=join,rules`): it is not
/// digitized again as any shape for its thickness (`REQ-FONT-062`), nor with its text's heavy strokes
/// (`REQ-FONT-064`).
pub(super) fn keeps_rules(element: &Element) -> bool {
    word("rules") && element.name.as_deref().is_some_and(|name| name.starts_with(JOINED))
}

/// `design` with the overlapping glyphs of each text joined, or `None` when the switch is off or nothing joins.
pub(super) fn joined(design: &Design, budget: &Budget) -> Option<Design> {
    if !on() {
        return None;
    }
    let elements = design.elements();
    let glyphs: Vec<usize> = (0..elements.len()).filter(|&n| elements.get(n).is_some_and(|e| e.automatic && glyph(e))).collect();
    if glyphs.len() < 2 {
        return None;
    }
    let refs: Vec<&Element> = glyphs.iter().filter_map(|&n| elements.get(n)).collect();
    let mut meter = budget.meter();
    // Each glyph's area in the design, when it sews as rows with a non-zero outline.
    let areas: Vec<Option<Vec<Polygon>>> = refs.iter().map(|e| area(e, &mut meter)).collect();
    // A group per glyph, by union: the smallest index of its group.
    let mut group: Vec<usize> = (0..refs.len()).collect();
    for text in letters::texts_of(&refs) {
        for a in text.clone() {
            for b in a + 1..text.end {
                let (Some(Some(pa)), Some(Some(pb)), Some(ea), Some(eb)) = (areas.get(a), areas.get(b), refs.get(a), refs.get(b)) else { continue };
                if ea.thread != eb.thread || split_after(&ea.params).0 != split_after(&eb.params).0 || !boxes_meet(pa, pb) {
                    continue;
                }
                let Ok(Ok(common)) = ops::intersection(pa, pb, &mut meter) else { continue };
                if ops::area_of(&common) > OVERLAP_MM2 {
                    let (ra, rb) = (root(&group, a), root(&group, b));
                    let (lo, hi) = (ra.min(rb), ra.max(rb));
                    if let Some(slot) = group.get_mut(hi) {
                        *slot = lo;
                    }
                }
            }
        }
    }
    let roots: Vec<usize> = (0..refs.len()).map(|n| root(&group, n)).collect();
    if roots.iter().enumerate().all(|(n, &r)| n == r) {
        return None;
    }
    // The design's elements, each group's glyphs as one at its first glyph's place.
    let mut out = Vec::with_capacity(elements.len());
    let glyph_at: std::collections::BTreeMap<usize, usize> = glyphs.iter().enumerate().map(|(g, &n)| (n, g)).collect();
    for (n, element) in elements.iter().enumerate() {
        let Some(&g) = glyph_at.get(&n) else {
            out.push(element.clone());
            continue;
        };
        let root = roots.get(g).copied().unwrap_or(g);
        if root != g {
            continue;
        }
        let members: Vec<&Element> = (0..refs.len()).filter(|&m| roots.get(m) == Some(&root)).filter_map(|m| refs.get(m).copied()).collect();
        if members.len() < 2 {
            out.push(element.clone());
            continue;
        }
        out.push(merged(&members).unwrap_or_else(|| element.clone()));
    }
    let mut joined = Design::new(out, design.settings).ok()?;
    (joined.sort_colours, joined.marks, joined.guides) = (design.sort_colours, design.marks.clone(), design.guides.clone());
    Some(joined)
}

/// [`Sewing`] made of a joined design, owned.
pub(super) fn owned(sewing: Sewing<'_>) -> Sewing<'static> {
    let Sewing { elements, diagnostics, base, made, limits, leaning, once, framed, crowding } = sewing;
    Sewing { elements: Cow::Owned(elements.into_owned()), diagnostics, base, made, limits, leaning, once, framed, crowding }
}

fn root(group: &[usize], mut n: usize) -> usize {
    while let Some(&up) = group.get(n) {
        if up == n {
            break;
        }
        n = up;
    }
    n
}

/// The area of `element`, a glyph, when it sews as rows and fills under the non-zero rule.
fn area(element: &Element, meter: &mut Meter) -> Option<Vec<Polygon>> {
    let rules = AutoParams::from_set(&element.params).ok()?.params;
    if !rows::on(&held(element, rules)) {
        return None;
    }
    let Shape::Fill { path, rule: FillRule::NonZero, .. } = &element.shape else { return None };
    let built = region::build(path, FillRule::NonZero, meter).ok()?;
    Some(built.region.parts)
}

fn boxes_meet(a: &[Polygon], b: &[Polygon]) -> bool {
    let bounds = |parts: &[Polygon]| {
        parts.iter().flat_map(|p| p.outline.iter()).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |[x0, y0, x1, y1], p| {
            [x0.min(p.x()), y0.min(p.y()), x1.max(p.x()), y1.max(p.y())]
        })
    };
    let ([ax0, ay0, ax1, ay1], [bx0, by0, bx1, by1]) = (bounds(a), bounds(b));
    ax0 <= bx1 && bx0 <= ax1 && ay0 <= by1 && by0 <= ay1
}

/// One glyph of `members`, glyphs of one text that overlap: the first's, with every member's outline, in the
/// design and in the first's frame, and the settings after the last.
fn merged(members: &[&Element]) -> Option<Element> {
    let (first, last) = (members.first()?, members.last()?);
    let Some(Lettered::Glyph(frame)) = &first.lettered else { return None };
    let mut placed = Path::default();
    let mut local = Path::default();
    for member in members {
        let (Shape::Fill { path, .. } | Shape::Stroke { path, .. }) = &member.shape;
        placed.subpaths.extend(path.subpaths.iter().cloned());
        let Some(Lettered::Glyph(own)) = &member.lettered else { return None };
        local.subpaths.extend(own.outline().subpaths.iter().map(|s| mapped(s, &|p| frame.local(own.place(p)))));
    }
    // The joined glyph moves the pen to where its last member's advance ends.
    let advance = match &last.lettered {
        Some(Lettered::Glyph(own)) => own.advance().map(|a| frame.local(own.place(Point::new(a, 0.0).unwrap_or_default())).x()),
        _ => None,
    };
    let mut joined = Frame::new(frame.origin(), frame.along(), Arc::new(local))?;
    if let Some(advance) = advance.or(frame.advance()) {
        joined = joined.with_advance(advance);
    }
    if let Some((at, height)) = frame.text() {
        joined = joined.with_text(at, height);
    }
    let (mut params, _) = split_after(&first.params);
    for (key, value) in split_after(&last.params).1 {
        params.set(key.as_str(), value.as_str());
    }
    let gradient = match &first.shape {
        Shape::Fill { gradient, .. } => gradient.clone(),
        Shape::Stroke { .. } => None,
    };
    let names: String = members.iter().map(|m| m.name.as_deref().unwrap_or("?")).collect();
    Some(Element {
        name: Some(format!("{JOINED}{names}")),
        shape: Shape::Fill { path: placed, rule: FillRule::NonZero, gradient },
        params,
        lettered: Some(Lettered::Glyph(joined)),
        ..Element::clone(first)
    })
}

fn mapped(subpath: &Subpath, to: &dyn Fn(Point) -> Point) -> Subpath {
    Subpath {
        start: to(subpath.start),
        segments: subpath
            .segments
            .iter()
            .map(|segment| match *segment {
                Segment::Line(p) => Segment::Line(to(p)),
                Segment::Quad(c, p) => Segment::Quad(to(c), to(p)),
                Segment::Cubic(c1, c2, p) => Segment::Cubic(to(c1), to(c2), to(p)),
            })
            .collect(),
        closed: subpath.closed,
    }
}
