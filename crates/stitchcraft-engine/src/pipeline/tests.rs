//! Thickness before threading (`REQ-AUTO-189`): which plans the guard may plan again, and whose thickest spot counts.

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Point};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Thread};

use super::again::Again;
use super::{PlanOutcome, Thickest, kept, most_strictly, planned, strictly};
use crate::design::{Design, DesignSettings, Element, FillRule, Hints, Path, Segment, Shape, Subpath};
use crate::names::Names;

const NAVY: Rgb = Rgb::new(29, 53, 87);
const CREAM: Rgb = Rgb::new(244, 232, 201);
const GOLD: Rgb = Rgb::new(232, 169, 0);

/// An automatic area `id` of the rectangles `rings`, in `color`, whose warning's limit of thread is 0.5 fills:
/// every plan of it sews above that limit.
fn area(id: &str, rings: &[[f64; 4]], color: Rgb) -> Element {
    let ring = |&[x0, y0, x1, y1]: &[f64; 4], hole: bool| {
        let p = |x: f64, y: f64| Point::new(x, y).unwrap();
        let corners = if hole { [p(x0, y0), p(x0, y1), p(x1, y1), p(x1, y0)] } else { [p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)] };
        Subpath { start: corners[0], segments: corners[1..].iter().map(|&at| Segment::Line(at)).collect(), closed: true }
    };
    let subpaths = rings.iter().enumerate().map(|(at, rect)| ring(rect, at > 0)).collect();
    // The navy line is a narrow part sewn as a column, as the sew-out piece sewed it (`auto_narrow_rows` off).
    let params: ParamSet = [("auto_thick_warn_fills", "0.5"), ("auto_fill_outline", "false"), ("auto_narrow_rows", "false")].into_iter().collect();
    Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape: Shape::Fill { path: Path { subpaths }, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(color),
        params,
        automatic: true,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// Whether the plan of `elements` may be planned again with each line after its fills.
fn guarded(elements: Vec<Element>) -> bool {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    planned(&design, REFERENCE, &Budget::DEFAULT, false, &mut Again::default()).once.is_some()
}

#[test]
fn req_auto_189_an_order_the_strict_rules_allow_is_planned_once() {
    // A navy and a gold square apart: their order threads each thread once and is one that the strict rules
    // allow, so the design, above its limit, isn't planned again.
    assert!(!guarded(vec![area("navy", &[[0.0, 0.0, 20.0, 20.0]], NAVY), area("gold", &[[40.0, 0.0, 60.0, 20.0]], GOLD)]));
    // The sew-out piece: its navy line sews with the navy fill, before the cream fill it borders, which the
    // strict rules don't allow, so the design, above its limit, may be planned again.
    assert!(guarded(piece()));
}

/// The sew-out piece.
fn piece() -> Vec<Element> {
    vec![
        area("dark", &[[2.0, 2.0, 58.0, 42.0]], NAVY),
        area("line", &[[15.2, 11.2, 44.8, 32.8], [16.0, 12.0, 44.0, 32.0]], NAVY),
        area("light", &[[16.0, 12.0, 44.0, 32.0]], CREAM),
        area("gold", &[[62.0, 32.0, 70.0, 42.0]], GOLD),
    ]
}

#[test]
fn req_auto_246_a_strict_order_of_more_changes_than_a_design_may_take_is_no_way_out_of_its_thickness() {
    // Threaded once, the piece's 3 threads change twice. Strictly its navy line sews after the cream fill.
    let piece = |tour: &str| {
        let mut elements = piece();
        for element in &mut elements {
            element.params.set("auto_tour", tour);
        }
        Design::new(elements, DesignSettings::default()).unwrap()
    };
    let changes = |design: &Design, most: Option<usize>| {
        let mut again = Again::default();
        let strict = strictly(design, REFERENCE, &Budget::DEFAULT, most, &mut again);
        // What is planned next may take any number.
        assert!(again.order.most.is_none() && again.order.stopped.is_none());
        strict.map(|strict| strict.outcome.plan.unwrap().stats().color_changes)
    };
    let whole = piece("true");
    assert_eq!([changes(&whole, None), changes(&whole, Some(3)), changes(&whole, Some(2))], [Some(3), Some(3), None]);
    // Only a design whose turns are ordered whole has other ways to sew thinner.
    assert_eq!(changes(&piece("false"), Some(2)), Some(3));
    // Up to 9 it stays there, and one that takes more anyway may take more still.
    assert_eq!([0, 9, 10].map(most_strictly), [Some(9), Some(9), None]);
}

#[test]
fn req_auto_243_the_thickest_spot_that_counts_is_that_of_the_plan_kept() {
    // Planned a second time, a design keeps the second plan where `SC-W0927` says so, and is planned again by that
    // plan's thickest spot; the warning of thickness alone says nothing of it.
    let spot = |fills: f64| Some(Thickest { fills, elements: Vec::new(), over: Vec::new() });
    let outcome = |codes: &[Code]| PlanOutcome {
        plan: None,
        diagnostics: codes.iter().map(|&code| Diagnostic::new(code, "said")).collect(),
        names: Names::default(),
        laid: None,
    };
    assert_eq!(kept(&outcome(&[Code::AutoThick, Code::AutoThreadedForThickness]), spot(6.0), spot(3.5)), spot(3.5));
    assert_eq!(kept(&outcome(&[Code::AutoThick]), spot(6.0), spot(4.5)), spot(6.0));
    assert_eq!(kept(&outcome(&[]), spot(3.0), None), spot(3.0));
}
