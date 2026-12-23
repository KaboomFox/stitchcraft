//! Which plan of a design that sews too thick is kept, and what each plan again gives up (`REQ-AUTO-243`), on plans
//! made up here; and that nothing is generated twice.

use std::cell::Cell;

use stitchcraft_core::Point;
use stitchcraft_plan::{PlanBuilder, Rgb, Thread};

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

/// The plan `name` of the elements `a`, `b` and `c`, whose thickest spot sews `fills` where the elements `on` lie.
fn planned(name: &'static str, fills: f64, on: &[&str]) -> Planned {
    let mut builder = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
    for element in ["a", "b", "c"] {
        builder.element(id(element)).unwrap();
    }
    let outcome = PlanOutcome { plan: Some(builder.finish()), diagnostics: vec![Diagnostic::new(Code::AutoThick, name)], names: Names::default() };
    Planned { outcome, once: None, whole: Some(4.0), thickest: Some(Thickest { fills, elements: on.iter().map(|on| id(on)).collect() }) }
}

/// What [`thinner`] keeps of the plan `first` sews and those after it, in turn, as fills and the elements on the
/// spot: the name of the plan and what is said of it, and what each plan again was asked, the fills to sew thin and
/// the shapes whose turns keep the nearest next.
fn kept(first: (f64, &[&str]), next: &[(f64, &[&str])]) -> (Vec<String>, Vec<[BTreeSet<ElementId>; 2]>) {
    let names = ["fills", "turns", "all"];
    let mut asked = Vec::new();
    let mut again = Again::default();
    let outcome = thinner(planned("first", first.0, first.1), 4.0, &mut again, |again| {
        let (fills, on) = next[asked.len()];
        let name = names[asked.len()];
        asked.push([again.thin.clone(), again.order.kept.clone()]);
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
    let (said, asked) = kept((5.0, &["a"]), &[(6.0, &["b"]), (4.95, &["c"]), (4.91, &["c"])]);
    assert_eq!((said, asked[1].clone()), (vec!["first".to_string()], [ids(&["a"]), ids(&["b"])]));
    assert_eq!(kept((5.0, &["a"]), &[(4.875, &["b"]), (4.75, &["c"]), (4.75, &["c"])]).0[0], "turns");
    let (said, _) = kept((5.0, &["a"]), &[(4.5, &["b"]), (4.75, &["c"]), (4.5, &["c"])]);
    assert_eq!(said, ["fills"]);
    assert_eq!(kept((5.0, &["a"]), &[(5.0 - LESS, &["b"]), (5.0, &["c"]), (5.0, &["c"])]).0, ["first"]);
    // One that can't be planned or measured is passed over.
    let outcome = thinner(planned("first", 5.0, &["a"]), 4.0, &mut Again::default(), |_| Planned { thickest: None, ..planned("none", 0.0, &[]) });
    assert_eq!(outcome.diagnostics[0].message, "first");
}

#[test]
fn req_auto_243_two_plans_that_come_out_the_same_keep_the_first() {
    let (said, asked) = kept((5.0, &["a"]), &[(5.0, &["a"]), (5.0, &["a"]), (5.0, &["a"])]);
    assert_eq!((said, asked.len()), (vec!["first".to_string()], 3));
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
    assert_eq!(there, [true, false, false]);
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
    // What fails is not kept.
    let failed = made.once(&plain, &alone, false, || Err(7));
    assert_eq!(failed, Err(7));
}
