//! A piece of the base layer that no automatic area lies on is left out (`REQ-AUTO-220`).
//!
//! The base layer has 2 jobs: thread, not fabric, in the slit where 2 shapes meet, and the underlay of the
//! fills on it. An area that sews as the columns of its parts needs it at the slivers where they meet. A
//! piece under stroked lines alone does neither. The failing case is a disc 17.6 mm in radius, filled, with
//! 8 rays round it, lines 5.6 mm wide from 21 to 35 mm from the middle, which sew as satin columns: the base
//! layer sewed a piece under each ray. The disc is a test case, and the rule names no picture.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Diagnostic, math};
use stitchcraft_engine::auto::digitized;
use stitchcraft_engine::design::{Cap, Design, DesignSettings, Element, Shape};
use stitchcraft_plan::{Role, SewnStitch, StitchPlan};
use stitchcraft_testkit::designs::{BLUE, RED, along, capped, columns, fill, in_place, outlined, polylines, rules, whole_lines, widened};
use stitchcraft_testkit::fabric::{self, GAP, Limits};
use stitchcraft_testkit::pictures::GOLD;

/// The id of the base layer's first piece.
const BASE: &str = "stitchcraft:base";

/// The middle of the disc.
const MIDDLE: (f64, f64) = (50.0, 50.0);

/// The point `radius` mm from the middle in the direction `degrees`.
fn at(degrees: f64, radius: f64) -> (f64, f64) {
    let (sin, cos) = math::sin_cos(degrees.to_radians());
    (MIDDLE.0 + radius * cos, MIDDLE.1 + radius * sin)
}

/// A red line without settings along `parts`, `width` mm wide with the ends `cap`.
fn line(id: &str, parts: &[&[(f64, f64)]], width: f64, cap: Cap) -> Element {
    whole_lines(outlined(capped(widened(along(id, polylines(parts), &RED, &[]), width), cap)))
}

/// A gold disc 17.6 mm in radius, filled, as a ring of 64 points, and 8 rays round it 5.6 mm wide, every
/// 45°, from `inner` to `outer` mm from the middle, with the ends `cap`.
fn sun(inner: f64, outer: f64, cap: Cap) -> Design {
    let ring: Vec<(f64, f64)> = (0..64).map(|k| at(f64::from(k) * 360.0 / 64.0, 17.6)).collect();
    let rays: Vec<[(f64, f64); 2]> = (0..8).map(|k| [at(f64::from(k) * 45.0, inner), at(f64::from(k) * 45.0, outer)]).collect();
    let parts: Vec<&[(f64, f64)]> = rays.iter().map(<[(f64, f64); 2]>::as_slice).collect();
    let shapes = vec![whole_lines(outlined(fill("disc", &[&ring], &GOLD, &[]))), line("rays", &parts, 5.6, cap)];
    Design::new(shapes, DesignSettings::default()).unwrap()
}

/// A blue square 30 mm a side from the origin, filled.
fn square() -> Element {
    whole_lines(outlined(fill("square", &[&[(0.0, 0.0), (30.0, 0.0), (30.0, 30.0), (0.0, 30.0)]], &BLUE, &[])))
}

/// The ids of `design`'s base layer's pieces and what `SC-I0909` says, digitized.
fn based(design: &Design) -> (Vec<String>, Vec<String>) {
    let (elements, said) = digitized(design, &Budget::DEFAULT);
    let pieces = elements.iter().filter(|element| element.id.as_str().starts_with(BASE)).map(|element| element.id.to_string()).collect();
    (pieces, said.iter().filter(|d| d.code == Code::AutoBase).map(Diagnostic::to_string).collect())
}

/// `design`'s plan with its stitches where it draws its shapes.
fn planned(design: &Design) -> StitchPlan {
    let outcome = in_place(design);
    outcome.plan.unwrap_or_else(|| panic!("{:?}", outcome.diagnostics))
}

/// The stitches of `plan` that the base layer sews, locks left out.
fn base(plan: &StitchPlan) -> Vec<SewnStitch> {
    let named = |stitch: &SewnStitch| {
        let element = plan.blocks.get(stitch.block)?.stitches.get(stitch.index)?.origin.element?;
        Some(plan.element(element)?.to_string())
    };
    plan.sewn_stitches().into_iter().filter(|stitch| stitch.role != Role::Lock && named(stitch).is_some_and(|name| name.starts_with(BASE))).collect()
}

/// How far from the middle the base layer of `plan` sews, at the most, in millimetres.
fn reach(plan: &StitchPlan) -> f64 {
    let far = |x: f64, y: f64| math::hypot(x - MIDDLE.0, y - MIDDLE.1);
    base(plan).iter().map(|stitch| far(stitch.from.x(), stitch.from.y()).max(far(stitch.to.x(), stitch.to.y()))).fold(0.0, f64::max)
}

/// The jump threads, the thickest spot in fills to 2 decimals, the gaps that no thread covers and the cover
/// check's faults.
fn measured(design: &Design, plan: &StitchPlan) -> (usize, String, usize, usize) {
    let thick = fabric::thickness(plan, &Limits::DEFAULT).fills.value;
    let cover = fabric::cover(design, plan, GAP);
    (fabric::astray(design, plan).jumps.len(), format!("{thick:.2}"), cover.open_gaps, cover.faults(&rules()).len())
}

#[test]
fn req_auto_220_a_base_piece_that_no_area_lies_on_is_left_out() {
    // The rays' columns paint the area between their rails, which ends 3.4 mm from the disc: 9 pieces, of
    // which 8 lie under the rays alone and are left out. The disc's piece sews, and that is said.
    let sun = sun(21.0, 35.0, Cap::Round);
    let (pieces, said) = based(&sun);
    assert_eq!(pieces, [BASE]);
    assert_eq!(
        said,
        [
            "info SC-I0909: A base layer of 927.86 mm² in 1 piece sews first under the design, in the thread #e6b41e. 8 pieces that no area lies on are left out."
        ]
    );
    // The base layer stays under the disc, 0.4 mm inside it. The cover check finds no fabric without thread,
    // with the rays over bare fabric.
    let plan = planned(&sun);
    assert!(reach(&plan) < 17.3, "{}", reach(&plan));
    // It sews 164 stitches, where it sewed 465 under the rays too, and the plan leaves 4 jump threads where
    // it left 14, and 7 before 3 of them had a stop (`REQ-AUTO-231`, M13.105). Its thickest spot reads 2.82 fills with its
    // rays 0.2 mm narrower (M13.137), 2.74 before, where it read 3.38, and 2.80 on main before M13.83 started
    // each ray at the end its run under itself allows (`REQ-AUTO-223`). With the rays' ends round (M13.81) it reads 2.75.
    assert_eq!(base(&plan).len(), 164);
    assert_eq!(measured(&sun, &plan), (4, "2.75".to_string(), 0, 0));
}

#[test]
fn req_auto_220_a_piece_that_an_area_lies_on_in_part_stays_whole() {
    // Rays that end on the disc's edge are one piece with it, since the closing joins the slit between
    // them: the disc lies on part of it, and the whole of it sews, under the rays too.
    let sun = sun(17.6, 31.6, Cap::Butt);
    let (pieces, said) = based(&sun);
    assert_eq!(pieces, [BASE]);
    assert_eq!(said, ["info SC-I0909: A base layer of 1446.26 mm² in 1 piece sews first under the design, in the thread #e6b41e."]);
    let plan = planned(&sun);
    assert!(reach(&plan) > 30.0, "{}", reach(&plan));
    assert_eq!(base(&plan).len(), 464);
    // A line 4 mm wide that turns a right angle, beside a square, with no area near it: its piece is left
    // out, and only the square's sews. No base stitch lies past the square, and no fabric shows at the corner.
    let corner =
        Design::new(vec![square(), line("corner", &[&[(60.0, 10.0), (60.0, 40.0), (90.0, 40.0)]], 4.0, Cap::Butt)], DesignSettings::default())
            .unwrap();
    let (pieces, said) = based(&corner);
    assert_eq!(pieces, [BASE]);
    assert_eq!(
        said,
        [
            "info SC-I0909: A base layer of 852.64 mm² in 1 piece sews first under the design, in the thread #0000c8. 1 piece that no area lies on is left out."
        ]
    );
    let plan = planned(&corner);
    let stitches = base(&plan);
    assert!(stitches.iter().all(|stitch| stitch.from.x().max(stitch.to.x()) < 29.7), "a base stitch lies past the square");
    assert_eq!(stitches.len(), 174);
    // Its corner, mitred since M13.90 (`REQ-AUTO-233`), is no longer the thickest spot, which read 2.80 fills. As wide as drawn
    // (M13.137) the plan reads 2.37 for 2.49.
    assert_eq!(measured(&corner, &plan), (0, "2.37".to_string(), 0, 0));
}

#[test]
fn req_auto_220_a_piece_under_an_area_sewn_as_columns_stays() {
    // A letter T drawn as an area, its bar and stem 5 mm wide, sews as satin columns along its parts, which
    // leave slivers where they meet: its piece stays, beside the square's, and the cover check finds no gap.
    let tee: &[(f64, f64)] = &[(50.0, 0.0), (80.0, 0.0), (80.0, 5.0), (67.5, 5.0), (67.5, 30.0), (62.5, 30.0), (62.5, 5.0), (50.0, 5.0)];
    let design = Design::new(vec![square(), columns(fill("tee", &[tee], &RED, &[]))], DesignSettings::default()).unwrap();
    let (pieces, said) = based(&design);
    assert_eq!(pieces, [BASE, "stitchcraft:base#2"]);
    assert_eq!(said, ["info SC-I0909: A base layer of 1080.44 mm² in 2 pieces sews first under the design, in the thread #0000c8."]);
    let (elements, _) = digitized(&design, &Budget::DEFAULT);
    let tee: Vec<&Element> = elements.iter().filter(|element| element.id.as_str().starts_with("tee")).collect();
    assert!(!tee.is_empty() && tee.iter().all(|element| matches!(element.shape, Shape::Stroke { .. })), "{tee:?}");
    let plan = planned(&design);
    assert_eq!(base(&plan).len(), 263);
    // Since M13.83 chose the columns' ends (`REQ-AUTO-223`) it leaves 2 jump threads and reads 3.19 fills, where
    // main left 3 and read 3.29. With its columns as wide as drawn (M13.137) it reads 3.05.
    // Both have a stop before them, where the machine cuts (`REQ-AUTO-231`, M13.105).
    assert_eq!(measured(&design, &plan), (0, "3.05".to_string(), 0, 0));
}

#[test]
fn req_auto_220_a_design_whose_areas_have_no_piece_under_them_sews_no_base_layer() {
    // A square 2 mm a side sews as a dot, filled, and has no room for a row. A stroked line 6 mm wide beside
    // it sews as a satin column, and its piece, with room for a row, has no area on it. So no piece sews,
    // that is said, and the dot keeps the underlay of its settings.
    let dot = fill("dot", &[&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]], &RED, &[]);
    let design = Design::new(vec![outlined(dot), line("band", &[&[(10.0, 3.0), (40.0, 3.0)]], 6.0, Cap::Butt)], DesignSettings::default()).unwrap();
    let (pieces, said) = based(&design);
    let none = "info SC-I0909: No area of the design lies on a part wide enough for a base layer, so it sews none, and each fill sews the underlay of its settings.";
    assert_eq!((pieces, said), (Vec::<String>::new(), vec![none.to_string()]));
    let (elements, _) = digitized(&design, &Budget::DEFAULT);
    let dot = elements.iter().find(|element| element.id.as_str() == "dot").unwrap();
    assert_eq!(dot.params.get("fill_underlay"), None);
}
