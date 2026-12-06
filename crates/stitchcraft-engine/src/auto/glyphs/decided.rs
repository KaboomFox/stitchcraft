//! Each glyph routed once in a planning (M15.8, `REQ-FONT-051`; `docs/src/design/fonts.md` › Routing inside a
//! glyph).
//!
//! **Why.** Whether a glyph's route sews better than its digitized stitches is known only from a plan, and
//! planning a whole line of text again for each try multiplies its cost by the tries: a line of text in
//! VectorCraft is planned within a budget of work, and exports have run out of it before. So each glyph is
//! routed and measured alone, as the sample report plans it (`crate::pipeline`), and what is decided is kept
//! for each later use of the same glyph in the text: the same outline at the same size, with the same
//! settings. The text is then planned once, with each glyph's decided elements moved to where it stands.
//! Planning grows with the different glyphs of a text, not with its length.
//!
//! A glyph's decided elements are used only where it is digitized in the text as it was alone. A glyph that
//! touches or overlaps another can be digitized differently there, and then it keeps its jumps, and
//! `SC-W1131` says so: the thickness where 2 glyphs overlap is M15.9's.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use stitchcraft_core::{Code, Diagnostic, ElementId, Exhausted, Fix, Labels, Meter, Point};

use crate::design::{Design, DesignSettings, Element, Path, Shape};

/// How far 2 points of a glyph's elements, each measured from its glyph's lower left, may lie apart and be
/// the same, in millimetres: far below a stitch, and far above the rounding of moving a glyph.
const SAME: f64 = 1e-6;

/// A glyph's route, decided alone.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Routed {
    /// The glyph's id where it was decided.
    pub(crate) glyph: ElementId,
    /// Its lower left there.
    pub(crate) at: Point,
    /// What digitizing made of it there.
    pub(crate) digitized: Vec<Element>,
    /// Its elements routed, as they sew.
    pub(crate) made: Vec<Element>,
    /// The runs the thickness refused, which jump.
    pub(crate) refused: usize,
}

/// How a glyph sews, decided alone.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Decision {
    /// As digitized: it has no jump inside it, routing inside glyphs is off, or a route jumps as often.
    Digitized,
    /// As digitized, because its route, which jumps fewer times, sews thicker: its jumps inside it then.
    Kept { jumps: usize },
    /// Routed.
    Routed(Box<Routed>),
}

/// The decisions of a planning, by glyph.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Decided {
    /// Each decision once.
    decisions: Vec<Decision>,
    /// Each decision's place, by its glyph's [`key`].
    by_key: BTreeMap<String, usize>,
    /// Each glyph's decision's place, by its id.
    of: BTreeMap<ElementId, usize>,
}

impl Decided {
    /// The place of the decision for a glyph whose key is `key`, when one was made.
    pub(crate) fn known(&self, key: &str) -> Option<usize> {
        self.by_key.get(key).copied()
    }

    /// Keeps `decision`, for the glyphs whose key is `key` when it has one; its place.
    pub(crate) fn add(&mut self, key: Option<String>, decision: Decision) -> usize {
        let at = self.decisions.len();
        self.decisions.push(decision);
        if let Some(key) = key {
            self.by_key.insert(key, at);
        }
        at
    }

    /// Gives the glyph `id` the decision at `at`.
    pub(crate) fn assign(&mut self, id: ElementId, at: usize) {
        self.of.insert(id, at);
    }

    /// The decision for the glyph `id`.
    pub(crate) fn of(&self, id: &ElementId) -> Option<&Decision> {
        self.of.get(id).and_then(|&at| self.decisions.get(at))
    }
}

/// `element`, an element of the glyph `glyph` whose lower left is `at`, as 2 parts: what doesn't move with
/// it (its id after the glyph's, settings, thread, kind of shape and how its paths are drawn) and each of its
/// points from `at`.
fn print(element: &Element, at: Point, glyph: &str) -> (String, Vec<f64>) {
    let mut text = element.id.as_str().strip_prefix(glyph).unwrap_or(element.id.as_str()).to_string();
    let mut points = Vec::new();
    let _ = write!(text, "|{:?}|{:?}|{}|{:?}|", element.params, element.thread, element.automatic, element.lettered);
    match &element.shape {
        Shape::Stroke { path, width, join, cap } => {
            let _ = write!(text, "S{width:?}{join:?}{cap:?}");
            drawn(path, at, &mut text, &mut points);
        }
        Shape::Fill { path, rule, gradient } => {
            // A gradient is kept where it is drawn, so a glyph with one is the same only where it stands.
            let _ = write!(text, "F{rule:?}{gradient:?}");
            drawn(path, at, &mut text, &mut points);
        }
    }
    for clip in &element.clips {
        for shape in clip.shapes.iter() {
            let _ = write!(text, "C{:?}", shape.rule);
            drawn(&shape.path, at, &mut text, &mut points);
        }
    }
    let _ = write!(text, "H{}", element.hints.points().count());
    points.extend(element.hints.points().flat_map(|p| [p.x() - at.x(), p.y() - at.y()]));
    (text, points)
}

/// How `path` is drawn, into `text`, and its points from `at`, into `points`.
fn drawn(path: &Path, at: Point, text: &mut String, points: &mut Vec<f64>) {
    for subpath in &path.subpaths {
        let _ = write!(text, "[{}", subpath.closed);
        for segment in &subpath.segments {
            let _ = write!(text, "{}", segment.points().count());
        }
        text.push(']');
    }
    points.extend(path.points().flat_map(|p| [p.x() - at.x(), p.y() - at.y()]));
}

/// The key of the glyph `glyph`, whose lower left is `at`, among the glyphs of a planning: the same for the
/// same outline at the same size with the same settings wherever it stands, its points rounded to a tenth of
/// a micrometre. A glyph whose key is another's may still differ by a rounding: [`same`] tells.
pub(crate) fn key(glyph: &Element, at: Point) -> String {
    let (mut text, points) = print(glyph, at, glyph.id.as_str());
    for value in points {
        let _ = write!(text, ",{value:.4}");
    }
    text
}

/// Whether the elements `a` of the glyph `a_glyph` whose lower left is `a_at` are those `b` of `b_glyph` at
/// `b_at` moved, each point within [`SAME`], `meter` charged a unit of work for each element.
pub(crate) fn same(a: (&[Element], &str, Point), b: (&[Element], &str, Point), meter: &mut Meter) -> Result<bool, Exhausted> {
    if a.0.len() != b.0.len() {
        return Ok(false);
    }
    for (x, y) in a.0.iter().zip(b.0) {
        meter.charge(1)?;
        let ((x_text, x_points), (y_text, y_points)) = (print(x, a.2, a.1), print(y, b.2, b.1));
        if x_text != y_text || x_points.len() != y_points.len() || x_points.iter().zip(&y_points).any(|(p, q)| (p - q).abs() > SAME) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The elements of `routed` for the glyph `glyph`, whose lower left is `at` and whose elements digitizing
/// made are `own`: moved there, each element digitizing made with its id in the text, and each the route
/// made with an id of its own numbered after the glyph's, claimed from `taken`. `None` when `own` is not
/// what digitizing made of the glyph alone.
pub(crate) fn applied(
    routed: &Routed,
    own: &[Element],
    (glyph, at): (&ElementId, Point),
    taken: &mut Labels,
    meter: &mut Meter,
) -> Result<Option<Vec<Element>>, Exhausted> {
    if !same((own, glyph.as_str(), at), (&routed.digitized, routed.glyph.as_str(), routed.at), meter)? {
        return Ok(None);
    }
    let by = [at.x() - routed.at.x(), at.y() - routed.at.y()];
    let Ok(moved) = Design::new(routed.made.clone(), DesignSettings::default()).and_then(|made| made.moved(by)) else { return Ok(None) };
    let ids: BTreeSet<&ElementId> = own.iter().map(|element| &element.id).collect();
    let digitized: BTreeSet<&ElementId> = routed.digitized.iter().map(|element| &element.id).collect();
    let mut out = Vec::with_capacity(moved.elements().len());
    let mut count = 0;
    for element in moved.elements() {
        meter.charge(1)?;
        let mut element = element.clone();
        let suffix = element.id.as_str().strip_prefix(routed.glyph.as_str()).unwrap_or_default();
        let theirs = ElementId::new(format!("{glyph}{suffix}")).ok().filter(|id| digitized.contains(&element.id) && ids.contains(id));
        if let Some(id) = theirs {
            element.id = id;
        } else {
            count += 1;
            if let Some(id) = super::super::numbered(glyph, count)
                && let Ok(id) = ElementId::new(taken.claim(id.as_str().to_string(), meter)?)
            {
                element.id = id;
            }
        }
        out.push(element);
    }
    Ok(Some(out))
}

/// `SC-W1131` for the glyph `glyph` as `decision` says, routed as decided where `applied`.
pub(crate) fn said(glyph: &ElementId, decision: &Decision, applied: bool) -> Option<Diagnostic> {
    let (message, hint) = match decision {
        Decision::Digitized => return None,
        Decision::Kept { jumps } => (
            format!(
                "Routing inside this glyph would sew more thread than it sews as digitized, so it keeps its {jumps} jump{} inside it, each with locks at both ends.",
                plural(*jumps)
            ),
            "Cut the jump threads after sewing, or sew the text larger.",
        ),
        Decision::Routed(_) if !applied => (
            "This glyph is digitized differently here than alone, where it touches or overlaps another shape, so it keeps the jumps inside it, each with locks at both ends.".to_string(),
            "Cut the jump threads after sewing, or space the letters apart.",
        ),
        Decision::Routed(routed) if routed.refused > 0 => (
            format!(
                "{} {} inside this glyph would sew thread too thick where {} the stitches around {}, so the parts {} would join are joined by a jump with locks at both ends.",
                routed.refused,
                if routed.refused == 1 { "run" } else { "runs" },
                if routed.refused == 1 { "it crosses" } else { "they cross" },
                if routed.refused == 1 { "it" } else { "them" },
                if routed.refused == 1 { "it" } else { "they" },
            ),
            "Cut the jump threads after sewing, or sew the text larger.",
        ),
        Decision::Routed(_) => return None,
    };
    Some(Diagnostic::new(Code::GlyphJumpKept, message).with_element(glyph.clone()).with_fix(Fix::Hint(hint.to_string())))
}

/// "s" for a count other than 1.
fn plural(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

#[cfg(test)]
mod tests;
