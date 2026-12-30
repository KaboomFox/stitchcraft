//! A photo's sewing order, planned whole (`REQ-AUTO-240` to `REQ-AUTO-243`, M13.108): each thread's turn ordered as one,
//! with the runs hidden under later shapes known and each fill's start and end chosen for the shapes beside it. And
//! what becomes of a design that sews too thick in every order (`REQ-AUTO-244`, M13.110).
//!
//! Design: `docs/src/design/image-to-embroidery.md` › A photo's turns ordered whole. Every design here is drawn in code.
//! `src/auto/neighbours/order/tour/` and `src/pipeline/{calm,again}/` have the cases of each step alone.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Point};
use stitchcraft_engine::auto::rules::PRESETS;
use stitchcraft_engine::auto::{TOUR, digitized};
use stitchcraft_engine::common::STOP_AFTER;
use stitchcraft_engine::design::{Design, DesignSettings, Element, Turn};
use stitchcraft_engine::{InTurn, PlanOutcome, plan, plan_within};
use stitchcraft_plan::invariants;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{Rgb, SewnStitch, StitchKind, StitchPlan, Thread};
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
    // Under a limit of 2 fills the strips are too thick wherever they lie on each other, and sew thinner planned again.
    let (first, lower) = (sewn_strips("photo", &[("auto_thick_warn_fills", "20")]), sewn_strips("photo", &[("auto_thick_warn_fills", "2")]));
    let (before, after) = (first.plan.as_ref().unwrap(), lower.plan.as_ref().unwrap());
    assert!(thickest(after) < thickest(before) - 1.0, "{} {}", thickest(before), thickest(after));
    // The threads sew in the order they had.
    let threads = |plan: &StitchPlan| plan.blocks.iter().map(|block| block.thread.color).collect::<Vec<_>>();
    assert_eq!(threads(before), threads(after));
    // The blades cross their own neck, which no plan again thins: the first is kept.
    let blades = |params: &[(&str, &str)]| sewn_blades(params).plan.unwrap();
    assert_eq!(points(&blades(&[("auto_thick_warn_fills", "2")]), "blades"), points(&blades(&[]), "blades"));
    // Planned again, it sews the same.
    assert_eq!(sewn_strips("photo", &[("auto_thick_warn_fills", "2")]), lower);
    // Without the photo's order nothing is planned again.
    let nearest = |limit: &str| sewn_strips("photo", &[("auto_thick_warn_fills", limit), (TOUR, "false")]).plan.unwrap();
    assert_eq!(points(&nearest("20"), "s"), points(&nearest("2"), "s"));
}

#[test]
fn req_auto_248_a_design_just_under_the_limit_is_planned_again_near_its_spots_and_one_well_under_it_is_not() {
    let plan = |limit: f64| sewn_strips("photo", &[("auto_thick_warn_fills", &limit.to_string())]);
    let whole = plan(20.0);
    let most = thickest(whole.plan.as_ref().unwrap());
    // The aim lies a quarter of a fill under the limit: at a limit 0.26 above its thickest spot a design is planned once.
    let well = plan(most + 0.26);
    assert_eq!((points(well.plan.as_ref().unwrap(), "s"), reaching_less(&well).len()), (points(whole.plan.as_ref().unwrap(), "s"), 0));
    // At 0.2 above it no spot is over the limit, and its areas reach less all the same.
    let just = plan(most + 0.2);
    assert_eq!(reaching_less(&just).len(), 1);
    assert!(thickest(just.plan.as_ref().unwrap()) <= most - 0.05, "{most} {}", thickest(just.plan.as_ref().unwrap()));
}

/// 6 strips about 1 mm high one above the other, drawn over each other as a tracer draws them, on a block; and 2 green
/// and brown squares side by side far below, whose overlap is no concern of the strips'.
fn strips() -> Vec<Element> {
    let shapes = [
        ("s1", (1.8, 5.4), 0x33_41_5c),
        ("s2", (0.0, 1.8), 0xd9_a4_41),
        ("s3", (1.8, 3.6), 0x7a_2f_2a),
        ("block", (5.4, 13.4), 0x24_1b_18),
        ("s4", (2.7, 4.5), 0xc0_56_2f),
        ("s5", (0.9, 1.8), 0xe8_d9_b0),
        ("s6", (4.5, 5.4), 0x5a_7d_4a),
    ];
    let thread = |rgb: u32| {
        let [_, r, g, b] = rgb.to_be_bytes();
        Thread::new(Rgb::new(r, g, b))
    };
    let strip = |(id, (top, bottom), rgb): (&str, Pt, u32)| rect(id, (0.0, top), (36.0, bottom - top), &thread(rgb));
    let mut drawn: Vec<Element> = shapes.into_iter().map(strip).collect();
    drawn.extend([rect("left", (0.0, 40.0), (12.0, 12.0), &GREEN), rect("right", (12.0, 40.0), (12.0, 12.0), &RED)]);
    drawn
}

/// The settings of the strips: over a base layer, with no thread taken by the cap at the end of planning.
const STACKED: [(&str, &str); 2] = [("auto_base_layer", "true"), ("auto_thick_cap_fills", "50")];

/// The strips in `style` with `params`.
fn sewn_strips(style: &str, params: &[(&str, &str)]) -> PlanOutcome {
    sewn(&styled(strips(), style, &[&STACKED, params].concat()))
}

/// The most thread that `plan` lays on a spot, in fills.
fn thickest(plan: &StitchPlan) -> f64 {
    Thickness::of(plan, &mut Budget::DEFAULT.meter()).unwrap().unwrap().most(Measure::Fills).value
}

/// What `SC-I0904` says of areas that reach less near a spot that sewed too thick.
fn reaching_less(outcome: &PlanOutcome) -> Vec<String> {
    let said = outcome.diagnostics.iter().filter(|said| said.code == Code::AutoUnder && said.message.starts_with("Where shapes reach"));
    said.map(|said| said.message.clone()).collect()
}

/// The needle points of the element `id` of `plan`.
fn points(plan: &StitchPlan, id: &str) -> Vec<Point> {
    let is = |stitch: &&stitchcraft_plan::Stitch| {
        stitch.origin.element.and_then(|element| plan.elements.get(element.index())).is_some_and(|element| element.as_str().starts_with(id))
    };
    plan.stitches().filter(is).map(|stitch| stitch.at).collect()
}

#[test]
fn req_cli_035_a_design_in_more_thread_changes_than_it_may_is_told_by_its_order_alone() {
    let within = |design: &Design, most: usize| plan_within(design, REFERENCE, &Budget::DEFAULT, most, &InTurn);
    // With and without a base layer, whose thread counts too, planned once or again for its thickness.
    for params in [&STACKED[..], &[], &[("auto_thick_warn_fills", "20")]] {
        let design = styled(strips(), "photo", params);
        let whole = sewn(&design);
        let changes = whole.plan.as_ref().unwrap().stats().color_changes;
        assert!(changes > 3, "{changes}");
        let stopped = |most: usize| within(&design, most).unwrap_err();
        assert_eq!((stopped(changes - 1).changes(), stopped(0).changes()), (changes, changes), "{params:?}");
        // One that may take as many sews as it does without a limit.
        assert!(within(&design, changes) == Ok(whole), "{params:?}");
    }
    // Only a design whose turns are ordered whole stops there.
    assert!(within(&nearest(strips()), 0) == Ok(sewn(&nearest(strips()))));
}

#[test]
fn req_cli_036_a_design_told_by_its_order_gives_each_turn_and_which_area_lies_over_which() {
    // A blue square on a red one on a large blue one, a green one beside them, and a red speck that joins it.
    let squares = [
        ("beside", (30.0, 0.0), 8.0, &GREEN),
        ("speck", (30.0, 8.0), 0.5, &RED),
        ("low", (0.0, 0.0), 20.0, &BLUE),
        ("middle", (5.0, 5.0), 10.0, &RED),
        ("top", (8.0, 8.0), 4.0, &BLUE),
    ];
    let design = photo(squares.map(|(id, at, side, thread)| rect(id, at, (side, side), thread)).to_vec());
    let stopped = plan_within(&design, REFERENCE, &Budget::DEFAULT, 0, &InTurn).unwrap_err();
    let place = |id: &str| stopped.areas.iter().position(|area| area.element.as_str().starts_with(id));
    let [beside, low, middle, top] = ["beside", "low", "middle", "top"].map(|id| place(id).unwrap());
    let mut turns = vec![BLUE.color, RED.color, BLUE.color];
    turns.insert(if beside == 0 { 0 } else { 3 }, GREEN.color);
    assert_eq!((&stopped.turns, stopped.changes()), (&turns, 3));
    assert_eq!((stopped.areas.len(), place("speck")), (4, None));
    let of = |at: usize| {
        let area = &stopped.areas[at];
        (area.thread, area.mm2.round(), area.over.clone())
    };
    assert_eq!([of(beside), of(low)], [(GREEN.color, 64.0, vec![]), (BLUE.color, 400.0, vec![])]);
    assert_eq!([of(middle), of(top)], [(RED.color, 100.0, vec![low]), (BLUE.color, 16.0, vec![low, middle])]);
    let [corner] = &stopped.areas[top].parts[..] else { panic!("{:?}", stopped.areas[top].parts) };
    assert!(corner.outline.contains(&p(8.0, 8.0)) && corner.outline.contains(&p(12.0, 12.0)), "{:?}", corner.outline);
}

#[test]
fn req_auto_244_shapes_that_stack_in_every_order_reach_less_where_they_stack() {
    let (thick, thin) = (sewn_strips("photo", &[("auto_thick_warn_fills", "20")]), sewn_strips("photo", &[]));
    let (before, after) = (thick.plan.as_ref().unwrap(), thin.plan.as_ref().unwrap());
    assert!(thickest(before) > 4.0 && thickest(after) <= 3.75, "{} {}", thickest(before), thickest(after));
    assert_eq!(reaching_less(&thick), Vec::<String>::new());
    let said = reaching_less(&thin);
    assert!(said.len() == 1 && said[0].contains("so near such spots they reach only half as far"), "{said:?}");
    assert_eq!(invariants::check(after, REFERENCE), Vec::new());
    // Every shape that sewed still does, and the squares far from the strips sew just as they did.
    for id in ["block", "s1", "s2", "s3", "s4", "s5", "s6", "left", "right"] {
        assert_eq!(points(before, id).is_empty(), points(after, id).is_empty(), "{id}");
    }
    assert!(!points(after, "left").is_empty());
    assert_eq!(points(before, "left"), points(after, "left"));
    // Planned again, it sews the same.
    assert_eq!(sewn_strips("photo", &[]), thin);
}

#[test]
fn req_auto_244_the_spots_are_found_wherever_the_design_lies_in_the_hoop() {
    // Centred on its stitches, or turned as it is written: the strips reach less all the same.
    let design = styled(strips(), "photo", &STACKED);
    for (origin, rotate_on_export) in [(None, Turn::NONE), (Some(p(3.0, 20.0)), Turn::RIGHT), (Some(p(3.0, 20.0)), Turn::LEFT)] {
        let settings = DesignSettings { origin, rotate_on_export, ..DesignSettings::default() };
        let outcome = sewn(&Design::new(design.elements().to_vec(), settings).unwrap());
        assert_eq!(reaching_less(&outcome).len(), 1, "{rotate_on_export:?}");
        assert!(thickest(outcome.plan.as_ref().unwrap()) <= 4.0, "{rotate_on_export:?}");
    }
}

#[test]
fn req_auto_244_only_a_design_whose_turns_are_ordered_whole_has_areas_reach_less() {
    // In the logo style, and in the photo style with the order off, a design above the limit sews as it did.
    let low = ("auto_thick_warn_fills", "1.5");
    for (style, params) in [("logo", vec![low]), ("photo", vec![low, (TOUR, "false")])] {
        assert_eq!(reaching_less(&sewn_strips(style, &params)), Vec::<String>::new(), "{style}");
    }
}
