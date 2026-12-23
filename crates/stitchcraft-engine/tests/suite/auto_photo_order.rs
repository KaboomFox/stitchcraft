//! A photo's sewing order, planned whole (`REQ-AUTO-240` to `REQ-AUTO-243`, M13.108): each thread's turn ordered as one,
//! with the runs hidden under later shapes known and each fill's start and end chosen for the shapes beside it.
//!
//! Design: `docs/src/design/image-to-embroidery.md` › A photo's turns ordered whole. Every design here is drawn in code.
//! `src/auto/neighbours/order/tour/` and `src/pipeline/{calm,again}/` have the cases of each step alone.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::auto::rules::PRESETS;
use stitchcraft_engine::auto::{TOUR, digitized};
use stitchcraft_engine::common::STOP_AFTER;
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_engine::{PlanOutcome, plan};
use stitchcraft_plan::invariants;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{SewnStitch, StitchKind, StitchPlan, Thread};
use stitchcraft_testkit::designs::{BLUE, GREEN, RED, automatic, fill, letter, p};

type Pt = (f64, f64);

/// The rectangle `id` from `(x, y)`, `wide` by `high` mm.
fn rect(id: &str, (x, y): Pt, (wide, high): Pt, thread: &Thread) -> Element {
    automatic(fill(id, &[&[(x, y), (x + wide, y), (x + wide, y + high), (x, y + high)]], thread, &[]))
}

/// `elements` as a design that sews where they are drawn, each automatic one set as `style` sets it and then as `params`
/// say.
fn styled(mut elements: Vec<Element>, style: &str, params: &[(&str, &str)]) -> Design {
    let preset = PRESETS.iter().find(|preset| preset.name == style).unwrap();
    for element in elements.iter_mut().filter(|element| element.automatic) {
        for (key, value) in preset.values.iter().chain(&[("auto_base_layer", "false")]).chain(params) {
            element.params.set(*key, *value);
        }
    }
    Design::new(elements, DesignSettings { origin: Some(p(0.0, 0.0)), ..DesignSettings::default() }).unwrap()
}

/// `elements` in the photo style.
fn photo(elements: Vec<Element>) -> Design {
    styled(elements, "photo", &[])
}

/// `elements` in the photo style, sewn the nearest next.
fn nearest(elements: Vec<Element>) -> Design {
    styled(elements, "photo", &[(TOUR, "false")])
}

fn sewn(design: &Design) -> PlanOutcome {
    plan(design, REFERENCE, &Budget::DEFAULT)
}

/// The ids of the elements of `design` in the order they sew.
fn order(design: &Design) -> Vec<String> {
    digitized(design, &Budget::DEFAULT).0.iter().map(|element| element.id.to_string()).collect()
}

/// The jumps of `plan` inside one thread longer than 1 mm, in mm.
fn jumps(plan: &StitchPlan) -> Vec<f64> {
    let mut found = Vec::new();
    for block in &plan.blocks {
        let mut from = None;
        for pair in block.stitches.windows(2) {
            if pair[1].kind == StitchKind::Jump {
                from = from.or(Some(pair[0].at));
            } else if let Some(left) = from.take() {
                found.push(left.distance(pair[0].at));
            }
        }
    }
    found.retain(|jump| *jump > 1.0);
    found
}

/// 5 red squares 4 mm wide in a row, the first drawn in the middle: the nearest next goes to the left end, and from there
/// back over the row to the 2 on the right.
fn scattered() -> Vec<Element> {
    let at = [20.0, 11.0, 0.0, 30.0, 41.0];
    at.iter().enumerate().map(|(k, &x)| rect(&format!("s{k}"), (x, 0.0), (4.0, 4.0), &RED)).collect()
}

#[test]
fn req_auto_240_a_photos_thread_goes_round_its_shapes_with_less_thread_between_them() {
    let (whole, before) = (sewn(&photo(scattered())).plan.unwrap(), sewn(&nearest(scattered())).plan.unwrap());
    let sum = |plan: &StitchPlan| jumps(plan).iter().sum::<f64>();
    assert!(jumps(&whole).len() == 4 && jumps(&before).len() == 4, "{:?} {:?}", jumps(&whole), jumps(&before));
    assert!(sum(&whole) < 28.0 && sum(&before) > 44.0, "{:?} {:?}", jumps(&whole), jumps(&before));
    assert_eq!(whole.stats().color_changes, before.stats().color_changes);
    assert_eq!(invariants::check(&whole, REFERENCE), Vec::new());
    // The same design sews the same.
    assert_eq!(sewn(&photo(scattered())).plan.unwrap(), whole);
}

#[test]
fn req_auto_240_only_the_photo_style_orders_a_turn_whole() {
    let values = |style: &str| PRESETS.iter().find(|preset| preset.name == style).unwrap().values;
    assert!(values("photo").contains(&(TOUR, "true")) && !values("logo").iter().any(|(key, _)| *key == TOUR));
    // The logo style, and a design without a style, sew as with the setting off.
    let off = |style| sewn(&styled(scattered(), style, &[(TOUR, "false")])).plan;
    assert_eq!(sewn(&styled(scattered(), "logo", &[])).plan, off("logo"));
    let plain = |params: &[(&str, &str)]| {
        let mut elements = scattered();
        for element in &mut elements {
            for (key, value) in params {
                element.params.set(*key, *value);
            }
        }
        order(&Design::new(elements, DesignSettings::default()).unwrap())
    };
    assert_eq!(plain(&[]), plain(&[(TOUR, "false")]));
    assert!(plain(&[]) != plain(&[(TOUR, "true")]));
    // The design goes by its lowest automatic shape.
    let mut elements = scattered();
    elements[0].params.set(TOUR, "true");
    assert_eq!(order(&Design::new(elements, DesignSettings::default()).unwrap()), plain(&[(TOUR, "true")]));
}

#[test]
fn req_auto_240_nothing_moves_across_a_stop() {
    // The third square stops the machine after it: what is drawn before it sews before it. 4 more are drawn after it.
    let mut elements = scattered();
    elements[2].params.set(STOP_AFTER, "true");
    elements.extend([15.0, 0.0, 41.0, 28.0].iter().enumerate().map(|(k, &x)| rect(&format!("s{}", k + 5), (x, 20.0), (4.0, 4.0), &RED)));
    let order = order(&photo(elements));
    let at = |id: &str| order.iter().position(|other| other == id).unwrap();
    assert_eq!(at("s2"), 2, "{order:?}");
    assert!((3..9).all(|k| at(&format!("s{k}")) > 2), "{order:?}");
}

/// 2 lines of 6 letters 6 mm high, filled.
fn letters() -> Vec<Element> {
    let mut elements = Vec::new();
    for (line, word) in ["CAMPEL", "KFJORD"].iter().enumerate() {
        for (k, _) in word.chars().enumerate() {
            let shape = letter(['H', 'T', 'E'][(k + line) % 3], 6.0, 1.4);
            let moved: Vec<Pt> = shape.iter().map(|&(x, y)| (x + k as f64 * 7.0, y + line as f64 * 9.0)).collect();
            elements.push(automatic(fill(&format!("l{line}{k}"), &[&moved], &RED, &[])));
        }
    }
    elements
}

#[test]
fn req_auto_240_two_rows_of_letters_sew_one_row_after_the_other() {
    let rows = |order: &[String]| order.windows(2).filter(|pair| pair[0][..2] != pair[1][..2]).count();
    // A design without a style sews its letters as it did.
    let plain = |params: &[(&str, &str)]| {
        let elements = letters().into_iter().map(|mut element| {
            for (key, value) in params {
                element.params.set(*key, *value);
            }
            element
        });
        order(&Design::new(elements.collect(), DesignSettings::default()).unwrap())
    };
    assert_eq!(plain(&[]), plain(&[(TOUR, "false")]));
    // In a photo too they don't go to and fro between the rows more than the nearest next does.
    assert!(rows(&order(&photo(letters()))) <= rows(&order(&nearest(letters()))));
}

/// 2 red squares 12 mm apart with a blue field over the way between them, lapping over both, and a green square far
/// off.
fn under_a_field() -> Vec<Element> {
    vec![
        rect("a", (0.0, 0.0), (6.0, 6.0), &RED),
        rect("b", (18.0, 0.0), (6.0, 6.0), &RED),
        rect("field", (4.0, -6.0), (16.0, 18.0), &BLUE),
        rect("far", (40.0, 0.0), (6.0, 6.0), &GREEN),
    ]
}

#[test]
fn req_auto_241_a_run_hidden_under_a_later_shape_joins_2_fills_without_a_thread_to_cut() {
    let design = photo(under_a_field());
    let outcome = sewn(&design);
    assert_eq!(jumps(outcome.plan.as_ref().unwrap()), Vec::<f64>::new());
    // The first is told to end under the field and the second to start there, and no other shape is told.
    let elements = digitized(&design, &Budget::DEFAULT).0;
    let hints = |id: &str| elements.iter().find(|element| element.id.as_str() == id).map(|element| (element.hints.start, element.hints.end)).unwrap();
    let ((None, Some(out)), (Some(into), None)) = (hints("a"), hints("b")) else { panic!("{:?} {:?}", hints("a"), hints("b")) };
    assert!((out.x(), into.x()) == (4.0, 20.0), "{out:?} {into:?}");
    assert_eq!((hints("field"), hints("far")), ((None, None), (None, None)));
    // With an order that needs more work than the budget allows the nearest next is said.
    let little = plan(&design, REFERENCE, &Budget { max_work: 9_000, ..Budget::DEFAULT });
    assert!(little.diagnostics.iter().any(|said| said.code == Code::AutoOrder && said.message.contains("so the nearest shape sews next")));
}

#[test]
fn req_auto_241_a_start_and_an_end_that_are_drawn_stand() {
    let mut elements = under_a_field();
    let (start, end) = (p(0.0, 6.0), p(0.0, 0.0));
    (elements[0].hints.start, elements[0].hints.end) = (Some(start), Some(end));
    let design = photo(elements);
    let digitized = digitized(&design, &Budget::DEFAULT).0;
    let a = digitized.iter().find(|element| element.id.as_str() == "a").unwrap();
    assert_eq!((a.hints.start, a.hints.end), (Some(start), Some(end)));
}

/// 3 narrow navy blades that meet in a thin middle, between 2 red squares: from most starts to most ends the needle goes
/// through the middle again and again.
fn blades() -> Vec<Element> {
    let blades: [Pt; 11] = [
        (10.8, 11.0),
        (16.2, 12.6),
        (21.6, 13.2),
        (26.4, 13.6),
        (25.6, 14.2),
        (19.2, 14.0),
        (16.0, 15.6),
        (17.6, 17.8),
        (15.4, 15.6),
        (19.4, 13.8),
        (12.0, 14.8),
    ];
    vec![rect("p", (32.0, 4.0), (4.0, 4.0), &RED), automatic(fill("blades", &[&blades], &BLUE, &[])), rect("q", (30.0, 28.0), (4.0, 4.0), &RED)]
}

/// The most thread that the blue shapes of `plan` lay on a spot by themselves, in fills.
fn alone(plan: &StitchPlan) -> f64 {
    let blue = |stitch: &SewnStitch| plan.blocks[stitch.block].thread == BLUE;
    let own: Vec<SewnStitch> = plan.sewn_stitches().into_iter().filter(blue).collect();
    Thickness::of_stitches(&own, &mut Budget::DEFAULT.meter()).unwrap().unwrap().most(Measure::Fills).value
}

/// The blades between the squares in the photo style, with `params`, and what the cap at the end of planning takes left in.
fn sewn_blades(params: &[(&str, &str)]) -> PlanOutcome {
    sewn(&styled(blades(), "photo", &[&[("auto_thick_cap_fills", "50")], params].concat()))
}

#[test]
fn req_auto_242_a_shape_with_a_narrow_neck_sews_from_where_the_neck_is_crossed_least() {
    // From the last square to nothing after it the blades sew 3.88 fills on a spot of the middle.
    let plan = sewn_blades(&[]).plan.unwrap();
    assert!(alone(&plan) < 3.0, "{}", alone(&plan));
    assert_eq!(invariants::check(&plan, REFERENCE), Vec::new());
    // Drawn to start on the tip of one blade and to end on another's, they sew so, however thick.
    let mut elements = blades();
    let (start, end) = (p(26.4, 13.6), p(10.8, 11.0));
    (elements[1].hints.start, elements[1].hints.end) = (Some(start), Some(end));
    let drawn = sewn(&styled(elements, "photo", &[("auto_thick_cap_fills", "50")])).plan.unwrap();
    let blue: Vec<_> = drawn.blocks.iter().filter(|block| block.thread == BLUE).flat_map(|block| &block.stitches).collect();
    let sewn: Vec<_> = blue.iter().filter(|stitch| stitch.kind == StitchKind::Normal).collect();
    assert!(sewn[0].at.distance(start) < 1.0 && sewn[sewn.len() - 1].at.distance(end) < 1.0, "{:?} {:?}", sewn[0].at, sewn[sewn.len() - 1].at);
}

#[test]
fn req_auto_242_a_fill_drawn_with_settings_sews_as_it_is_set() {
    // The blades with the settings that digitizing gives them, as settings of their own, after one square: they sew the
    // same whether a photo's turns are ordered whole or not.
    let made = digitized(&photo(blades()), &Budget::DEFAULT).0.iter().find(|element| element.id.as_str() == "blades").unwrap().clone();
    let elements = || vec![blades().remove(0), Element { automatic: false, ..made.clone() }];
    let plan = |params: &[(&str, &str)]| sewn(&styled(elements(), "photo", &[&[("auto_thick_cap_fills", "50")], params].concat())).plan.unwrap();
    assert!(alone(&plan(&[])) > 3.25, "{}", alone(&plan(&[])));
    assert_eq!(plan(&[]), plan(&[(TOUR, "false")]));
}

#[test]
fn req_auto_243_a_design_that_still_sews_too_thick_is_planned_again_and_the_least_thick_plan_is_kept() {
    let again = |outcome: &PlanOutcome| {
        let said = outcome.diagnostics.iter().filter(|said| said.code == Code::AutoOrder && said.message.starts_with("With each thread's"));
        said.map(|said| said.message.clone()).collect::<Vec<_>>()
    };
    // Under a limit of 2 fills the blades' second way, 2.7 fills alone, is too thick: they are asked to sew the least
    // thick way they can, and every turn to give up its order.
    let (first, lower) = (sewn_blades(&[]), sewn_blades(&[("auto_thick_warn_fills", "2")]));
    let (before, after) = (alone(first.plan.as_ref().unwrap()), alone(lower.plan.as_ref().unwrap()));
    assert!(after < before - 0.4, "{before} {after}");
    assert_eq!(again(&first), Vec::<String>::new());
    let said = again(&lower);
    assert!(said.len() == 1 && said[0].contains("so every thread sewed the nearest shape next"), "{said:?}");
    // Planned again, it sews the same.
    assert_eq!(sewn_blades(&[("auto_thick_warn_fills", "2")]), lower);
    // Without the photo's order nothing is planned again.
    assert_eq!(again(&sewn_blades(&[("auto_thick_warn_fills", "2"), (TOUR, "false")])), Vec::<String>::new());
}
