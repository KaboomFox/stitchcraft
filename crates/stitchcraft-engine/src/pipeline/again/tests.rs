//! Which plan of a design that sews too thick is kept, and what each plan again gives up (`REQ-AUTO-243`), on plans
//! made up here; and that nothing is generated twice.

use std::cell::Cell;

use stitchcraft_core::Point;
use stitchcraft_plan::{PlanBuilder, Provenance, Rgb, Role, Thread};

use super::*;
use crate::auto::thick::Thickest;
use crate::design::{Hints, Path, Shape};
use crate::generators::Approach;
use crate::names::Names;

fn id(name: &str) -> ElementId {
    ElementId::new(name).unwrap()
}

fn ids(names: &[&str]) -> BTreeSet<ElementId> {
    names.iter().map(|name| id(name)).collect()
}

/// The spot of a plan that sews `fills`: a place of its own for each thickness.
fn spot(fills: f64) -> Point {
    Point::new(fills, 0.0).unwrap()
}

/// The plan `name` of the elements `a`, `b` and `c`, whose thickest spot sews `fills` where the elements `on` lie.
fn planned(name: &'static str, fills: f64, on: &[&str]) -> Planned {
    let mut builder = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
    for element in ["a", "b", "c"] {
        builder.element(id(element)).unwrap();
    }
    let outcome = PlanOutcome { plan: Some(builder.finish()), diagnostics: vec![Diagnostic::new(Code::AutoThick, name)], names: Names::default() };
    Planned {
        outcome,
        once: None,
        whole: Some(4.0),
        thickest: Some(Thickest { fills, elements: on.iter().map(|on| id(on)).collect(), over: vec![spot(fills)] }),
    }
}

/// The names of the plans again, in turn.
const NAMES: [&str; 6] = ["fills", "turns", "all", "half", "quarter", "turns less"];

/// What a plan again was asked: the fills to sew thin and the shapes whose turns keep the nearest next, and the spots
/// near which areas reach less, with the share.
type Asked = ([BTreeSet<ElementId>; 2], Option<Thick>);

/// What [`thinner`] keeps of the plan `first` sews and those after it, in turn, as fills and the elements on the
/// spot: the name of the plan and what is said of it, and what each plan again was asked but for the spots.
fn kept(first: (f64, &[&str]), next: &[(f64, &[&str])]) -> (Vec<String>, Vec<[BTreeSet<ElementId>; 2]>) {
    let (said, asked) = kept_near(first, next);
    (said, asked.into_iter().map(|(asked, _)| asked).collect())
}

/// [`kept`], with the spots.
fn kept_near(first: (f64, &[&str]), next: &[(f64, &[&str])]) -> (Vec<String>, Vec<Asked>) {
    let mut asked: Vec<Asked> = Vec::new();
    let mut again = Again::default();
    let outcome = thinner(planned("first", first.0, first.1), 4.0, &mut again, |again| {
        let (fills, on) = next[asked.len()];
        let name = NAMES[asked.len()];
        asked.push(([again.thin.clone(), again.order.kept.clone()], again.order.thick.clone()));
        planned(name, fills, on)
    });
    (outcome.diagnostics.into_iter().map(|said| said.message).collect(), asked)
}

#[test]
fn req_auto_243_a_design_at_the_limit_or_under_it_is_planned_once() {
    assert_eq!(kept((4.0, &["a"]), &[]), (vec!["first".to_string()], vec![]));
    // So is one whose thickness wasn't measured.
    let first = Planned { thickest: None, ..planned("first", 9.0, &[]) };
    let outcome = thinner(first, 4.0, &mut Again::default(), |_| panic!("planned again"));
    assert_eq!(outcome.diagnostics.len(), 1);
}

#[test]
fn req_auto_243_each_plan_again_gives_up_more_until_one_sews_at_the_limit() {
    // The fills on the spot are sewn thin, and that is enough.
    let (said, asked) = kept((4.5, &["a", "b"]), &[(4.0, &[])]);
    assert_eq!((said, asked), (vec!["fills".to_string()], vec![[ids(&["a", "b"]), ids(&[])]]));
    // It isn't: the turns of the shapes on the spot that is left keep the nearest next too.
    let (said, asked) = kept((5.0, &["a", "b"]), &[(4.5, &["b"]), (3.9, &[])]);
    assert_eq!(asked, [[ids(&["a", "b"]), ids(&[])], [ids(&["a", "b"]), ids(&["b"])]]);
    let turns = "With each thread's shapes ordered together a spot of the design sews 5.00 fills, so the threads that sew the shapes there sewed the \
                 nearest shape next: 3.90 fills at the most, with more threads to cut.";
    assert_eq!(said, ["turns", turns]);
    // Then every turn does.
    let (said, asked) = kept((5.0, &["a"]), &[(4.5, &["b"]), (4.4, &["c"]), (3.0, &[])]);
    assert_eq!(asked[2], [ids(&["a"]), ids(&["a", "b", "c"])]);
    assert!(said[0] == "all" && said[1].contains("so every thread sewed the nearest shape next: 3.00 fills"), "{said:?}");
}

#[test]
fn req_auto_243_the_least_thick_plan_is_kept_and_one_as_thick_is_not() {
    // A plan thicker than the one before, or thinner by 0.1 fills or less, isn't kept, but the next goes by its spot.
    let (said, asked) = kept((5.0, &["a"]), &[(6.0, &["b"]), (4.95, &["c"]), (4.91, &["c"]), (5.0, &[]), (5.0, &[]), (5.0, &[])]);
    assert_eq!((said, asked[1].clone()), (vec!["first".to_string()], [ids(&["a"]), ids(&["b"])]));
    assert_eq!(kept((5.0, &["a"]), &[(4.875, &["b"]), (4.75, &["c"]), (4.75, &["c"]), (5.0, &[]), (5.0, &[]), (5.0, &[])]).0[0], "turns");
    let (said, _) = kept((5.0, &["a"]), &[(4.5, &["b"]), (4.75, &["c"]), (4.5, &["c"]), (4.5, &[]), (4.45, &[]), (4.41, &[])]);
    assert_eq!(said, ["fills"]);
    assert_eq!(kept((5.0, &["a"]), &[(5.0 - LESS, &["b"]), (5.0, &["c"]), (5.0, &["c"]), (5.0, &[]), (5.0 - LESS, &[]), (5.0, &[])]).0, ["first"]);
    // One that can't be planned or measured is passed over.
    let outcome = thinner(planned("first", 5.0, &["a"]), 4.0, &mut Again::default(), |_| Planned { thickest: None, ..planned("none", 0.0, &[]) });
    assert_eq!(outcome.diagnostics[0].message, "first");
}

#[test]
fn req_auto_243_two_plans_that_come_out_the_same_keep_the_first() {
    let (said, asked) = kept((5.0, &["a"]), &[(5.0, &["a"][..]); 6]);
    assert_eq!((said, asked.len()), (vec!["first".to_string()], 6));
}

#[test]
fn req_auto_243_digitizing_is_done_again_only_when_an_order_is_given_up() {
    let sewn = || crate::auto::sewing(&DESIGN, &stitchcraft_core::Budget::DEFAULT, false, None);
    static DESIGN: std::sync::LazyLock<crate::design::Design> =
        std::sync::LazyLock::new(|| crate::design::Design::new(Vec::new(), crate::design::DesignSettings::default()).unwrap());
    let mut again = Again { digitized: [Some(sewn()), None], ..Again::default() };
    let mut there = Vec::new();
    let _ = thinner(planned("first", 5.0, &["a"]), 4.0, &mut again, |again| {
        there.push(again.digitized[0].is_some());
        planned("next", 5.0, &["a"])
    });
    assert_eq!(there, [true, false, false, false, false, false]);
}

/// 3 plans again that give up the order and stay above the limit, with `less` after them.
fn after_three<'a>(less: &[(f64, &'a [&'a str])]) -> Vec<(f64, &'a [&'a str])> {
    [&[(4.8, &["b"][..]), (4.7, &["c"][..]), (4.6, &["c"][..])], less].concat()
}

#[test]
fn req_auto_244_areas_reach_less_only_once_giving_up_the_order_did_not_do_and_in_the_first_order() {
    // The third plan again sews at the limit: no area reaches less.
    let (said, asked) = kept_near((5.0, &["a"]), &[(4.8, &["b"]), (4.7, &["c"]), (4.0, &["c"])]);
    assert_eq!((said[0].as_str(), asked.len()), ("all", 3));
    assert!(asked.iter().all(|(_, near)| near.is_none()));
    // It doesn't: the next starts from what the first plan went by, its spot's fills asked to sew thin and its spots
    // the ones near which areas reach half as far.
    let (said, asked) = kept_near((5.0, &["a"]), &after_three(&[(3.9, &[])]));
    assert_eq!(asked[3], ([ids(&["a"]), ids(&[])], Some(Thick { spots: vec![spot(5.0)], share: 0.5 })));
    let half = "Where shapes reach under each other a spot of the design sews 5.00 fills, so near such spots they reach only half as far: 3.90 \
                fills at the most.";
    assert_eq!(said, ["half", half]);
    // Then a quarter as far, near the spots that the plan before left too.
    let (said, asked) = kept_near((5.0, &["a"]), &after_three(&[(4.5, &["b"]), (3.9, &[])]));
    assert_eq!(asked[4], ([ids(&["a", "b"]), ids(&[])], Some(Thick { spots: vec![spot(5.0), spot(4.5)], share: 0.25 })));
    assert!(said[0] == "quarter" && said[1].contains("so near such spots they reach only a quarter as far: 3.90 fills"), "{said:?}");
    // And then the turns of the shapes on the spot keep the nearest next as well.
    let (said, asked) = kept_near((5.0, &["a"]), &after_three(&[(4.5, &["b"]), (4.3, &["c"]), (3.9, &[])]));
    assert_eq!(asked[5], ([ids(&["a", "b"]), ids(&["c"])], asked[4].1.clone()));
    assert!(said[0] == "turns less" && said[1].contains("a quarter as far, and the threads that sew the shapes there"), "{said:?}");
}

#[test]
fn req_auto_244_the_least_thick_of_all_the_plans_is_kept_or_the_first_at_the_limit() {
    // None of the plans whose areas reach less is as thin as the one that gave up every order.
    let (said, _) = kept((5.0, &["a"]), &after_three(&[(4.9, &[]), (4.65, &[]), (4.55, &[])]));
    assert!(said[0] == "all" && said[1].contains("every thread"), "{said:?}");
    // One that is thinner by 0.1 fills or less is kept only where it brings the design to the limit.
    let from = |all: f64, half: f64| kept((5.0, &["a"]), &[(4.8, &[]), (4.6, &[]), (all, &[]), (half, &[]), (4.5, &[]), (4.5, &[])]).0[0].clone();
    assert_eq!((from(4.0625, 4.0), from(4.0625, 4.015625)), ("half".to_string(), "all".to_string()));
}

/// The plans that a design of so many `stitches` is given again, by the share of their reach that its areas keep, with
/// the fills that each sews in turn after the first's 5, and what is said of the one kept.
fn large(stitches: usize, next: &[f64]) -> (Vec<Option<f64>>, Vec<String>) {
    let mut builder = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
    let element = builder.element(id("a")).unwrap();
    for _ in 0..stitches {
        builder.stitch(spot(0.0), Provenance::new(element, Role::Top));
    }
    let mut first = planned("first", 5.0, &["a"]);
    first.outcome.plan = Some(builder.finish());
    let mut asked = Vec::new();
    let outcome = thinner(first, 4.0, &mut Again::default(), |again| {
        asked.push(again.order.thick.as_ref().map(|thick| thick.share));
        planned(NAMES[asked.len() - 1], next[asked.len() - 1], &["a"])
    });
    (asked, outcome.diagnostics.into_iter().map(|said| said.message).collect())
}

#[test]
fn req_auto_245_a_large_design_is_planned_again_three_times_and_gives_up_no_order() {
    let every = [4.8; 6];
    assert_eq!(large(40_000, &every).0, [None, None, None, Some(0.5), Some(0.25), Some(0.25)]);
    let (asked, said) = large(40_001, &every);
    assert_eq!(asked, [None, Some(0.5), Some(0.25)]);
    let left = "The design has 40001 stitches, more than 40000, so it was planned again 3 times to sew its thickest spot thinner, and not 6 times: \
                4.80 fills at the most.";
    assert_eq!(said, ["fills", left]);
    // Nothing is said of a smaller design, nor of one that comes to the limit.
    assert_eq!(large(40_000, &every).1, ["fills"]);
    let (asked, said) = large(40_001, &[4.8, 4.0]);
    assert_eq!((asked.len(), said.len(), said[0].as_str()), (2, 2, "turns"));
    assert!(said[1].starts_with("Where shapes reach under each other"), "{said:?}");
}

#[test]
fn req_auto_244_a_spot_is_found_where_the_design_is_drawn() {
    // The pen starts at (10, 20) as drawn, and at (-3, 4) on the hoop, the design turned right by a quarter: a spot 1 mm
    // below the pen on the hoop lies 1 mm to its right as drawn.
    let at = |x: f64, y: f64| Point::new(x, y).unwrap();
    let mut spots = [at(-3.0, 5.0), at(-3.0, 4.0)];
    drawn(&mut spots, (at(10.0, 20.0), at(-3.0, 4.0)), Turn::RIGHT);
    assert_eq!(spots, [at(11.0, 20.0), at(10.0, 20.0)]);
    let mut spots = [at(-1.0, 4.5)];
    drawn(&mut spots, (at(10.0, 20.0), at(-3.0, 4.0)), Turn::NONE);
    assert_eq!(spots, [at(12.0, 20.5)]);
}

/// A line of no stitches, with `params`.
fn element(params: &[(&str, &str)]) -> Element {
    Element {
        id: id("a"),
        name: None,
        shape: Shape::Fill { path: Path { subpaths: Vec::new() }, rule: crate::design::FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        params: params.iter().copied().collect(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

#[test]
fn req_auto_243_an_element_is_generated_again_only_when_what_it_goes_by_changed() {
    let (mut made, count) = (Made::default(), Cell::new(0));
    let mut once = |element: &Element, neighbours: &Neighbours, asked: bool| {
        let generation = made.once(element, neighbours, asked, || {
            count.set(count.get() + 1);
            Ok::<_, ()>(Generation { generated: None, diagnostics: vec![Diagnostic::new(Code::AutoOrder, count.get().to_string())] })
        });
        generation.unwrap().diagnostics[0].message.clone()
    };
    let (plain, alone) = (element(&[]), Neighbours::default());
    let at = |x: f64| Point::new(x, 0.0).unwrap();
    assert_eq!((once(&plain, &alone, false), once(&plain, &alone, false)), ("1".to_string(), "1".to_string()));
    // Another needle, another next, other settings, or asked to sew thin.
    let needle = Neighbours { needle: Some(at(1.0)), next: None };
    assert_eq!((once(&plain, &needle, false), once(&plain, &needle, false)), ("2".to_string(), "2".to_string()));
    let next = Neighbours { next: Some(Approach::Point(at(1.0))), ..needle };
    assert_eq!(once(&plain, &next, false), "3");
    assert_eq!(once(&element(&[("trim_after", "true")]), &next, false), "4");
    assert_eq!(once(&element(&[("trim_after", "true")]), &next, true), "5");
    // Each is kept: a plan that comes back to one of them generates nothing.
    assert_eq!((once(&plain, &alone, false), once(&plain, &needle, false), once(&plain, &next, false)), ("1".into(), "2".into(), "3".into()));
    // What fails is not kept.
    for _ in 0..2 {
        assert_eq!(made.once(&plain, &alone, true, || Err(7)), Err(7));
    }
}
