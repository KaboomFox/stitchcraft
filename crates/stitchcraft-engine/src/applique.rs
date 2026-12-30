//! Appliqué: a piece of fabric sewn on under a satin border, in the order a person needs it (`REQ-SAT-039`).
//!
//! **Why.** The machine first draws where the fabric goes, and stops for it. Then it tacks the fabric down, and stops for its edge to be cut. The border
//! covers both lines and the raw edge last. Drawn by hand that is 3 objects of one outline, 2 of them with a stop, and each change to the shape is made 3
//! times. With `applique` on, a border says it all.
//!
//! **How.** Before anything is digitized or ordered, a border with `applique` becomes 3 elements in its thread ([`expanded`]): the placement line,
//! the tack-down line and the border itself. Both lines are running stitch as any other, so nothing after this knows of appliqué. They run inside the border's middle
//! line, by a quarter of its width where the person doesn't say. The border then covers the line, and the fabric cut close outside it.
//!
//! The 2 lines sew before whatever is drawn on the fabric, so a border can lie on top of the details it goes round, as the edge of a patch does: the
//! first element drawn inside the border's outer edge has them before it. Something larger, the ground the fabric lies on, sews before them.
//!
//! A border is a satin column drawn as one closed line. An open one, or one drawn as 2 rails, encloses no piece of fabric that could be told, so it
//! sews as if `applique` were off, and says so (`SC-W0220`).

use std::borrow::Cow;

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Fix, Labels, Meter};
use stitchcraft_params::{ParamSet, toggle};

use crate::auto::suffixed;
use crate::common::{STOP_AFTER, TRIM_AFTER};
use crate::design::{Design, Element, FillRule, Hints, Path, Segment, Shape, Subpath};
use crate::generators::next::covers;
use crate::generators::satin::{APPLIQUE, SATIN_COLUMN, START_AT_NEAREST_POINT, SatinParams};
use crate::normalize::region::{self, Polygon};

/// The part of the border's width that the 2 lines run inside its middle, where `applique_inset_mm` doesn't say how far.
const INSET: f64 = 0.25;
/// The 2 lines before a border, in the order they sew: what each adds to the border's id and to its name.
const LINES: [(&str, &str); 2] = [("/placement", "placement line"), ("/tack-down", "tack-down line")];

/// `design` with each border that asks for appliqué made into the 3 elements it sews as, and what is said of them.
pub(crate) fn expanded<'d>(design: &'d Design, budget: &Budget) -> (Cow<'d, Design>, Vec<Diagnostic>) {
    let on = |element: &Element, key: &str| element.params.get(key).and_then(toggle) == Some(true);
    let asks = |element: &Element| !element.automatic && on(element, APPLIQUE) && on(element, SATIN_COLUMN);
    if !design.elements().iter().any(asks) {
        return (Cow::Borrowed(design), Vec::new());
    }
    let mut said = Vec::new();
    let mut taken = taken(design.elements(), &mut budget.meter());
    let mut elements = Vec::with_capacity(design.elements().len() + 2);
    for element in design.elements() {
        if !asks(element) {
            elements.push(element.clone());
            continue;
        }
        let mut params = element.params.clone();
        params.set(APPLIQUE, "false");
        let meter = &mut budget.meter();
        match fabric(element, &elements, meter).and_then(|fabric| fabric.map(|fabric| fabric.named(&mut taken, meter)).transpose()) {
            Ok(Some(Fabric { lines, before })) => {
                let _ = elements.splice(before..before, lines);
                // The thread is trimmed after the lines, so the border starts at its own start: the point nearest them can lie just before it, a lap away.
                if params.get(START_AT_NEAREST_POINT).is_none() {
                    params.set(START_AT_NEAREST_POINT, "false");
                }
                said.push(told(element));
            }
            Ok(None) => said.push(refused(element)),
            Err(exhausted) => said.push(exhausted.diagnostic(budget, Some(element.id.clone()))),
        }
        elements.push(Element { params, ..element.clone() });
    }
    // The lines lie inside a border the design checked, and their ids are new, so an error is a bug.
    or_as_drawn(design, design.with_elements(elements), said)
}

/// The design `made` with what was `said` of it, or else `design` with why it couldn't be made.
fn or_as_drawn(design: &Design, made: Result<Design, Diagnostic>, said: Vec<Diagnostic>) -> (Cow<'_, Design>, Vec<Diagnostic>) {
    match made {
        Ok(made) => (Cow::Owned(made), said),
        Err(bug) => (Cow::Borrowed(design), vec![bug]),
    }
}

/// The ids of `elements`, which no element made beside them may have.
pub(crate) fn taken(elements: &[Element], meter: &mut Meter) -> Labels {
    let mut taken = Labels::default();
    for element in elements {
        // Each is there once, so none costs work.
        let _ = taken.claim(element.id.as_str().to_string(), meter);
    }
    taken
}

/// `made` with an id that isn't `taken`: its own, or its own with a number.
pub(crate) fn named(made: Element, taken: &mut Labels, meter: &mut Meter) -> Result<Element, Exhausted> {
    let claimed = taken.claim(made.id.as_str().to_string(), meter)?;
    // The ids made here leave room for a number (`suffixed`).
    Ok(Element { id: ElementId::new(claimed).unwrap_or(made.id), ..made })
}

/// How a border's fabric is laid.
pub(crate) struct Fabric {
    /// The placement line and the tack-down line, each trimmed and with a stop after it.
    pub(crate) lines: Vec<Element>,
    /// The element they sew before: the first that lies on the fabric, or the border.
    before: usize,
}

impl Fabric {
    /// Its lines with ids that aren't `taken`.
    fn named(self, taken: &mut Labels, meter: &mut Meter) -> Result<Fabric, Exhausted> {
        let lines = self.lines.into_iter().map(|line| named(line, taken, meter)).collect::<Result<_, _>>()?;
        Ok(Fabric { lines, ..self })
    }
}

/// How the fabric of the border `element` is laid, which sews after the elements `below`; nothing for a border that isn't one closed line, or so small
/// that no line fits in it.
pub(crate) fn fabric(element: &Element, below: &[Element], meter: &mut Meter) -> Result<Option<Fabric>, Exhausted> {
    let Shape::Stroke { path, width, join, cap } = &element.shape else { return Ok(None) };
    let [Subpath { closed: true, .. }] = path.subpaths.as_slice() else { return Ok(None) };
    let own = SatinParams::from_set(&element.params).ok().and_then(|read| read.params.applique_inset_mm);
    let inset = own.map_or(width.get() * INSET, |mm| mm.get());
    let parts = region::build(path, FillRule::NonZero, meter)?.region.parts;
    let Some(line) = inside(&parts, inset, meter)? else { return Ok(None) };
    let mut params = ParamSet::new();
    params.set(TRIM_AFTER, "true");
    params.set(STOP_AFTER, "true");
    let made = LINES.iter().map(|(suffix, called)| {
        Some(Element {
            id: suffixed(&element.id, suffix)?,
            name: element.name.as_ref().map(|name| format!("{name}, {called}")),
            shape: Shape::Stroke { path: line.clone(), width: *width, join: *join, cap: *cap },
            params: params.clone(),
            lettered: None,
            hints: Hints::default(),
            ..element.clone()
        })
    });
    let Some(lines) = made.collect() else { return Ok(None) };
    let Ok(under) = region::ops::buffered(&parts, width.get() / 2.0, meter)? else { return Ok(None) };
    let mut before = below.len();
    for (at, other) in below.iter().enumerate() {
        if lies_on(&under, other.shape.path(), meter)? {
            before = at;
            break;
        }
    }
    Ok(Some(Fabric { lines, before }))
}

/// Whether the drawn points of `path` all lie in `parts`.
fn lies_on(parts: &[Polygon], path: &Path, meter: &mut Meter) -> Result<bool, Exhausted> {
    for subpath in &path.subpaths {
        for point in std::iter::once(subpath.start).chain(subpath.segments.iter().map(|segment| segment.end())) {
            let mut held = false;
            for part in parts {
                held = held || covers(part, point, meter)?;
            }
            if !held {
                return Ok(false);
            }
        }
    }
    Ok(!path.subpaths.is_empty())
}

/// The line `inset` millimetres inside `parts`: more than one where a narrow part closes. Nothing when none is left.
fn inside(parts: &[Polygon], inset: f64, meter: &mut Meter) -> Result<Option<Path>, Exhausted> {
    let Ok(parts) = region::ops::buffered(parts, -inset, meter)? else { return Ok(None) };
    let subpaths: Vec<Subpath> = parts
        .iter()
        .filter_map(|part| {
            // A ring's first point is its last too.
            let (start, rest) = part.outline.split_first()?;
            let (_, rest) = rest.split_last()?;
            Some(Subpath { start: *start, segments: rest.iter().map(|point| Segment::Line(*point)).collect(), closed: true })
        })
        .collect();
    Ok((!subpaths.is_empty()).then_some(Path { subpaths }))
}

/// `SC-I0221`: what to do at the 2 stops of the border `element`.
fn told(element: &Element) -> Diagnostic {
    let message =
        "This appliqué stops twice. At the first stop lay the fabric over the line. At the second cut it close outside the line that holds it.";
    Diagnostic::new(Code::AppliqueStops, message).with_element(element.id.clone())
}

/// `SC-W0220`: the border `element` sews without its lines.
fn refused(element: &Element) -> Diagnostic {
    let message = "Appliqué is on, and this satin column isn't one closed line with room for a line inside it, so it sews without the lines that place the fabric.";
    let hint = "Draw the edge of the fabric as one closed line with a stroke as wide as the border.";
    Diagnostic::new(Code::AppliqueNeedsClosedLine, message).with_element(element.id.clone()).with_fix(Fix::Hint(hint.to_string()))
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::{Mm, Point};
    use stitchcraft_plan::{Rgb, Thread};

    use super::*;
    use crate::design::{Cap, DesignSettings, Join, Lettered, Path, Segment};

    #[test]
    fn a_design_whose_lines_could_not_be_added_stays_as_drawn_and_says_why() {
        let design = Design::new(Vec::new(), DesignSettings::default()).unwrap();
        let bug = Diagnostic::new(Code::InternalCheckFailed, "2 elements have one id.");
        let (kept, said) = or_as_drawn(&design, Err(bug.clone()), Vec::new());
        assert!(matches!(kept, Cow::Borrowed(_)) && said == [bug]);
        let (made, said) = or_as_drawn(&design, Ok(design.clone()), Vec::new());
        assert!(matches!(made, Cow::Owned(_)) && said.is_empty());
    }

    #[test]
    fn the_lines_of_a_fabric_are_named_for_their_border_and_are_elements_of_their_own() {
        let p = |x: f64, y: f64| Point::new(x, y).unwrap();
        let sides = [(30.0, 0.0), (30.0, 30.0), (0.0, 30.0)].map(|(x, y)| Segment::Line(p(x, y))).to_vec();
        let path = Path { subpaths: vec![Subpath { start: p(0.0, 0.0), segments: sides, closed: true }] };
        let border = Element {
            id: ElementId::new("heart").unwrap(),
            name: Some("Heart".to_string()),
            shape: Shape::Stroke { path, width: Mm::new(4.0).unwrap(), join: Join::Round, cap: Cap::Butt },
            thread: Thread::new(Rgb::new(0, 0, 0)),
            params: ParamSet::new(),
            automatic: false,
            lettered: Some(Lettered::Set),
            hints: Hints { start: Some(p(30.0, 30.0)), ..Hints::default() },
            clips: Vec::new(),
        };
        let lines = fabric(&border, &[], &mut Budget::DEFAULT.meter()).unwrap().unwrap().lines;
        assert_eq!(lines.len(), LINES.len());
        for (line, (_, called)) in lines.iter().zip(LINES) {
            assert_eq!(line.name, Some(format!("Heart, {called}")));
            assert!(line.lettered.is_none() && line.hints == Hints::default(), "{line:?}");
        }
    }
}
