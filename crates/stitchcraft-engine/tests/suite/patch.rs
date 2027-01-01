//! A patch's conformance cases (`REQ-PATCH-001`, `REQ-PATCH-002`): the border that goes round a whole design, and the size of design and border together.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Mm, Point};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_engine::patch::{Patch, PatchShape, factor};
use stitchcraft_engine::plan;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Stitch, StitchKind, StitchPlan, Thread};
use stitchcraft_testkit::designs::{BLUE, RED, automatic, fill, unbased};

/// How wide the borders here are.
const WIDTH: f64 = 4.0;
/// How far outside the design they start.
const GAP: f64 = 1.5;
const SHAPES: [PatchShape; 3] = [PatchShape::Outline, PatchShape::Circle, PatchShape::Rectangle];

fn patch(shape: PatchShape) -> Patch {
    Patch { shape, width: Mm::new(WIDTH).unwrap(), gap: Mm::new(GAP).unwrap(), thread: None, fabric: false, least: None }
}

/// A square `side` mm a side with its least corner at (`x`, `y`), a fill in `thread`.
fn square(id: &str, (x, y): (f64, f64), side: f64, thread: &Thread) -> Element {
    fill(id, &[&[(x, y), (x + side, y), (x + side, y + side), (x, y + side)]], thread, &[])
}

/// `elements` as a patch, planned where they are drawn.
fn patched(elements: Vec<Element>, patch: Patch) -> StitchPlan {
    let mut design = Design::new(elements, DesignSettings { origin: Some(Point::ORIGIN), ..DesignSettings::default() }).unwrap();
    design.patch = Some(patch);
    let outcome = plan(&design, REFERENCE, &Budget::DEFAULT);
    outcome.plan.unwrap_or_else(|| panic!("{:?}", outcome.diagnostics))
}

/// Whether `stitch` of `plan` is of the element `id`.
fn is(plan: &StitchPlan, stitch: &Stitch, id: &str) -> bool {
    stitch.origin.element.is_some_and(|element| plan.elements[element.index()].as_str() == id)
}

/// The needle points of the element `id` of `plan`.
fn points(plan: &StitchPlan, id: &str) -> Vec<Point> {
    let of = |stitch: &&Stitch| is(plan, stitch, id);
    plan.stitches().filter(|stitch| stitch.kind == StitchKind::Normal).filter(of).map(|stitch| stitch.at).collect()
}

/// The least and the greatest of `away` over the needle points of the border of `plan`.
fn border(plan: &StitchPlan, away: impl Fn(Point) -> f64) -> [f64; 2] {
    let found: Vec<f64> = points(plan, "patch-border").into_iter().map(away).collect();
    [found.iter().copied().fold(f64::INFINITY, f64::min), found.iter().copied().fold(f64::NEG_INFINITY, f64::max)]
}

/// How far `p` lies from the square `side` mm a side round the origin's right and below.
fn from_square(p: Point, side: f64) -> f64 {
    let past = |at: f64| (at - side).max(-at).max(0.0);
    stitchcraft_core::math::hypot(past(p.x()), past(p.y()))
}

#[test]
fn req_patch_001_the_border_goes_round_the_design_and_sews_last() {
    let shapes = || vec![square("a", (0.0, 0.0), 30.0, &RED), square("b", (10.0, 10.0), 10.0, &BLUE)];
    let near = |got: [f64; 2], least: f64, most: f64| assert!((got[0] - least).abs() < 0.2 && (got[1] - most).abs() < 0.2, "{got:?}");
    for shape in SHAPES {
        let plan = patched(shapes(), patch(shape));
        assert_eq!(plan.elements.last().unwrap().as_str(), "patch-border", "{shape:?}");
        match shape {
            // As far outside the design everywhere: its gap, and its width more.
            PatchShape::Outline => near(border(&plan, |p| from_square(p, 30.0)), GAP, GAP + WIDTH),
            // Past the corners of the square, 21.2 mm from its middle.
            PatchShape::Circle => {
                let corner = 15.0 * std::f64::consts::SQRT_2;
                near(border(&plan, |p| p.distance(Point::new(15.0, 15.0).unwrap())), corner + GAP, corner + GAP + WIDTH);
            }
            // The gap beside each side, and round corners, whose middle line turns in 1.5 widths.
            PatchShape::Rectangle => {
                let side = |p: Point| (p.x() - 15.0).abs().max((p.y() - 15.0).abs()) - 15.0;
                assert!((border(&plan, side)[1] - GAP - WIDTH).abs() < 0.2);
                let least = border(&plan, |p| from_square(p, 30.0))[0];
                assert!(least > 0.2, "it clears the design's corners, by {least}");
                let corner = border(&plan, |p| p.x() + p.y())[0];
                let radius = 1.5 * WIDTH + WIDTH / 2.0;
                let expected = 2.0 * (-GAP - WIDTH + radius) - radius * std::f64::consts::SQRT_2;
                assert!((corner - expected).abs() < 0.3, "{corner} for {expected}");
            }
        }
    }
}

#[test]
fn req_patch_001_a_design_in_parts_gets_one_border_without_tight_bays() {
    // 2 squares 36 mm apart, and one with a slot 2 mm wide: with what lies in the middle of each bay.
    let apart = vec![square("a", (-33.0, 0.0), 15.0, &RED), square("b", (18.0, 0.0), 15.0, &RED)];
    let slot = [(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (21.0, 40.0), (21.0, 5.0), (19.0, 5.0), (19.0, 40.0), (0.0, 40.0)];
    for (elements, bay) in [(apart, (0.0, 7.5)), (vec![fill("slot", &[&slot], &RED, &[])], (20.0, 30.0))] {
        let plan = patched(elements, patch(PatchShape::Outline));
        // The thread runs round once and is never cut: one closed line, with no way in between the parts or into the slot.
        let first = plan.stitches().position(|stitch| is(&plan, stitch, "patch-border") && stitch.kind == StitchKind::Normal).unwrap();
        assert!(plan.stitches().skip(first + 1).all(|stitch| stitch.kind == StitchKind::Normal));
        let bay = Point::new(bay.0, bay.1).unwrap();
        assert!(points(&plan, "patch-border").iter().all(|p| p.distance(bay) > 3.0), "{bay:?}");
    }
}

#[test]
fn req_patch_001_the_border_sews_in_the_darkest_thread_or_the_one_given() {
    let shapes = || vec![square("a", (0.0, 0.0), 30.0, &RED), square("b", (10.0, 10.0), 10.0, &BLUE)];
    let sewn = |patch: Patch| patched(shapes(), patch).blocks.last().unwrap().thread.color;
    // Of red and blue as the eye sees them, blue is the darker.
    assert_eq!(sewn(patch(PatchShape::Outline)), BLUE.color);
    let gold = Thread::new(Rgb::new(0xe8, 0xa9, 0x00));
    assert_eq!(sewn(Patch { thread: Some(gold.clone()), ..patch(PatchShape::Outline) }), gold.color);
}

#[test]
fn req_patch_001_a_patch_s_fabric_is_laid_first() {
    let plan = patched(vec![square("a", (0.0, 0.0), 30.0, &RED)], Patch { fabric: true, ..patch(PatchShape::Rectangle) });
    let elements: Vec<&str> = plan.elements.iter().map(|id| id.as_str()).collect();
    assert_eq!(elements, ["patch-border/placement", "patch-border/tack-down", "a", "patch-border"]);
    assert_eq!(plan.stats().stops, 2);
}

#[test]
fn req_patch_001_a_design_with_nothing_to_sew_gets_no_border() {
    let mut design = Design::new(Vec::new(), DesignSettings::default()).unwrap();
    design.patch = Some(patch(PatchShape::Circle));
    assert!(plan(&design, REFERENCE, &Budget::DEFAULT).plan.is_none_or(|plan| plan.elements.is_empty()));
}

#[test]
fn req_patch_002_the_size_is_the_patch_s_without_a_picture_s_paper() {
    let white = Thread::new(Rgb::new(255, 255, 255));
    let paper = || automatic(fill("paper", &[&[(-20.0, -20.0), (80.0, -20.0), (80.0, 60.0), (-20.0, 60.0)]], &white, &[]));
    let art = || automatic(square("art", (0.0, 0.0), 30.0, &RED));
    for shape in SHAPES {
        for elements in [vec![art()], vec![paper(), art()]] {
            let mut design = Design::new(unbased(elements), DesignSettings::default()).unwrap();
            design.patch = Some(patch(shape));
            let times = factor(&design, design.patch.as_ref().unwrap(), [80.0, 100.0], &Budget::DEFAULT).unwrap().unwrap();
            let sewn = plan(&design.scaled(times).unwrap(), REFERENCE, &Budget::DEFAULT).plan.unwrap().bounds().unwrap();
            assert!((sewn.width() - 80.0).abs() < 0.5, "{shape:?}: {} mm wide", sewn.width());
        }
    }
    // A room that the border alone fills holds no design.
    let design = Design::new(vec![art()], DesignSettings::default()).unwrap();
    assert_eq!(factor(&design, &patch(PatchShape::Outline), [10.0, 100.0], &Budget::DEFAULT).unwrap(), None);
}

#[test]
fn req_patch_001_a_shape_named_as_the_border_is_sews_beside_it() {
    let made = patched(vec![square("patch-border", (0.0, 0.0), 20.0, &RED)], patch(PatchShape::Circle));
    let ids: std::collections::BTreeSet<&str> = made.elements.iter().map(|id| id.as_str()).collect();
    assert_eq!(ids.len(), made.elements.len(), "{ids:?}");
    assert!(ids.len() == 2 && made.stitches().any(|stitch| from_square(stitch.at, 20.0) > 5.0), "the border sews");
}
