//! Which plan of a design that sews too thick is kept, and what each plan again gives up (`REQ-AUTO-243`), on plans
//! made up here; and that nothing is generated twice.

use std::cell::Cell;

use stitchcraft_core::Point;
use stitchcraft_plan::{PlanBuilder, Provenance, Rgb, Role, Thread};

use super::*;
use crate::auto::thick::Thickest;
use crate::design::Turn;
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
    let outcome =
        PlanOutcome { plan: Some(builder.finish()), diagnostics: vec![Diagnostic::new(Code::AutoThick, name)], names: Names::default(), laid: None };
    Planned {
        outcome,
        once: None,
        whole: Some(LIMIT),
        thickest: Some(Thickest { fills, elements: on.iter().map(|on| id(on)).collect(), over: vec![spot(fills)] }),
    }
}

/// The warning's limit under which plans again aim at 4 fills.
const LIMIT: f64 = 4.25;

/// The names of the plans again, in turn.
const NAMES: [&str; 6] = ["fills", "half", "quarter", "none", "none again", "none at last"];

/// What a plan again was asked: the fills to sew thin, and the spots near which areas reach less, with the share.
type Asked = (BTreeSet<ElementId>, Option<Thick>);

/// What [`thinner`] keeps of the plan `first` sews and those after it, in turn, as fills and the elements on the
/// spot: the name of the plan and what is said of it, and what each plan again was asked.
fn kept(first: (f64, &[&str]), next: &[(f64, &[&str])]) -> (Vec<String>, Vec<Asked>) {
    let mut asked: Vec<Asked> = Vec::new();
    let outcome = thinner(planned("first", first.0, first.1), LIMIT, &mut Again::default(), |again| {
        let (fills, on) = next[asked.len()];
        let name = NAMES[asked.len()];
        asked.push((again.thin.clone(), again.order.thick.clone()));
        planned(name, fills, on)
    });
    (outcome.diagnostics.into_iter().map(|said| said.message).collect(), asked)
}

/// The spots of plans of so many `fills`, near which areas keep `share` of their reach.
fn near(fills: &[f64], share: f64) -> Option<Thick> {
    Some(Thick { spots: fills.iter().map(|fills| spot(*fills)).collect(), share })
}

#[test]
fn req_auto_243_a_design_at_the_limit_or_under_it_is_planned_once() {
    assert_eq!(kept((4.0, &["a"]), &[]), (vec!["first".to_string()], vec![]));
    // So is one whose thickness wasn't measured.
    let first = Planned { thickest: None, ..planned("first", 9.0, &[]) };
    let outcome = thinner(first, LIMIT, &mut Again::default(), |_| panic!("planned again"));
    assert_eq!(outcome.diagnostics.len(), 1);
}

#[test]
fn req_auto_243_the_fills_on_the_spot_are_sewn_thin_first_and_that_may_be_enough() {
    assert_eq!(kept((4.5, &["a", "b"]), &[(4.0, &[])]), (vec!["fills".to_string()], vec![(ids(&["a", "b"]), None)]));
}

#[test]
fn req_auto_244_then_areas_reach_less_near_the_first_plan_s_spots_and_those_found_since() {
    // Half as far, from what the first plan went by: what the plan between them found is no part of it.
    let (said, asked) = kept((5.0, &["a"]), &[(4.8, &["b"]), (3.9, &[])]);
    assert_eq!(asked[1], (ids(&["a"]), near(&[5.0], 0.5)));
    let half = "Where shapes reach under each other a spot of the design sews 5.00 fills, so near such spots they reach only half as far: 3.90 \
                fills at the most.";
    assert_eq!(said, ["half", half]);
    // Then a quarter as far, also near the spots that the plan before left, and with the fills on its thickest sewn thin.
    let (said, asked) = kept((5.0, &["a"]), &[(4.8, &["b"]), (4.5, &["c"]), (3.9, &[])]);
    assert_eq!(asked[2], (ids(&["a", "c"]), near(&[5.0, 4.5], 0.25)));
    assert!(said[0] == "quarter" && said[1].contains("so near such spots they reach only a quarter as far: 3.90 fills"), "{said:?}");
    // And then not at all, as long as there is another spot, 3 times at the most.
    let (said, asked) = kept((5.0, &["a"]), &[(4.8, &["b"]), (4.5, &["c"]), (4.4, &["b"]), (4.3, &[]), (3.9, &[])]);
    assert_eq!(asked[3], (ids(&["a", "b", "c"]), near(&[5.0, 4.5, 4.4], 0.0)));
    assert_eq!(asked[4], (ids(&["a", "b", "c"]), near(&[5.0, 4.5, 4.4, 4.3], 0.0)));
    assert!(said[0] == "none again" && said[1].contains("so near such spots they only meet: 3.90 fills"), "{said:?}");
    assert_eq!(kept((5.0, &["a"]), &[(5.0, &["a"][..]); 6]).1.len(), 6);
}

#[test]
fn req_auto_243_the_least_thick_plan_is_kept_and_one_as_thick_is_not() {
    let least = |next: [f64; 6]| kept((5.0, &["a"]), &next.map(|fills| (fills, &["a"][..]))).0[0].clone();
    // A plan thicker than the one before, or thinner by 0.1 fills or less, isn't kept.
    assert_eq!(least([6.0, 5.0, 4.95, 4.91, 5.0, 5.0]), "first");
    assert_eq!(least([5.0 - LESS, 5.0, 5.0, 5.0 - LESS, 5.0, 5.0]), "first");
    assert_eq!(least([4.875, 4.75, 4.75, 5.0, 5.0, 5.0]), "half");
    assert_eq!(least([4.5, 4.75, 4.5, 4.45, 4.41, 4.6]), "fills");
    // One whose areas reach less is kept too where it brings the design to the limit, and one that sews fills thin isn't.
    assert_eq!((least([4.0625, 4.0, 9.0, 9.0, 9.0, 9.0]), least([4.0625, 4.015625, 4.5, 4.5, 4.5, 4.5])), ("half".into(), "fills".into()));
    assert_eq!(kept((4.0625, &["a"]), &[(4.0, &[]), (4.0, &[])]).0[0], "half");
    // One that can't be planned or measured is passed over.
    let outcome = thinner(planned("first", 5.0, &["a"]), LIMIT, &mut Again::default(), |_| Planned { thickest: None, ..planned("none", 0.0, &[]) });
    assert_eq!(outcome.diagnostics[0].message, "first");
}

/// How many times a design of so many `stitches` is planned again, whose first plan sews `first` fills and the others
/// `next`, and which plan is kept.
fn times(stitches: usize, first: f64, next: [f64; 6]) -> (usize, String) {
    let mut builder = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
    let element = builder.element(id("a")).unwrap();
    for _ in 0..stitches {
        builder.stitch(spot(0.0), Provenance::new(element, Role::Top));
    }
    let mut plan = planned("first", first, &["a"]);
    plan.outcome.plan = Some(builder.finish());
    let mut made = 0;
    let outcome = thinner(plan, LIMIT, &mut Again::default(), |_| {
        made += 1;
        planned(NAMES[made - 1], next[made - 1], &["a"])
    });
    (made, outcome.diagnostics[0].message.clone())
}

#[test]
fn req_auto_245_a_large_design_at_the_limit_is_planned_again_twice_at_the_most() {
    let there = [4.2; 6];
    assert_eq!((times(60_000, 4.2, there).0, times(60_001, 4.2, there).0), (6, 2));
    // Brought to the limit by the third plan again, it stops there, and above it, it goes on.
    let (at, above) = ([4.5, 4.5, 4.25, 4.2, 4.2, 4.2], [4.5, 4.5, 4.3125, 4.3125, 4.3125, 4.3125]);
    assert_eq!((times(60_001, 5.0, at), times(60_001, 5.0, above)), ((3, "quarter".into()), (6, "quarter".into())));
    assert_eq!(times(60_000, 5.0, at).0, 6);
}

#[test]
fn req_auto_243_digitizing_is_done_again_only_when_areas_reach_less() {
    let sewn = || crate::auto::sewing(&DESIGN, &stitchcraft_core::Budget::DEFAULT, false, None);
    static DESIGN: std::sync::LazyLock<crate::design::Design> =
        std::sync::LazyLock::new(|| crate::design::Design::new(Vec::new(), crate::design::DesignSettings::default()).unwrap());
    let mut again = Again { digitized: [Some(sewn()), None], ..Again::default() };
    let mut there = Vec::new();
    let _ = thinner(planned("first", 5.0, &["a"]), LIMIT, &mut again, |again| {
        there.push(again.digitized[0].is_some());
        planned("next", 5.0, &["a"])
    });
    assert_eq!(there, [true, false, false, false, false, false]);
}

/// What `made` gives of `element` when the needle is at `x`, or else a generation named `name`.
fn generated(made: &mut Made, element: &Element, (x, asked): (f64, bool), name: &str) -> String {
    let neighbours = Neighbours { needle: Some(Point::new(x, 0.0).unwrap()), next: None };
    let generation = made.once(element, &neighbours, asked, |_| {
        Ok::<_, ()>(Generation { generated: None, diagnostics: vec![Diagnostic::new(Code::AutoOrder, name)] })
    });
    generation.unwrap().diagnostics[0].message.clone()
}

#[test]
fn req_auto_243_an_element_that_is_as_it_was_keeps_its_stitches_wherever_the_needle_is() {
    let (plain, other) = (element(&[]), element(&[("trim_after", "true")]));
    // The first plan, and then 4 again: each time the needle comes from elsewhere. What each generates is named after it.
    let sewn = |elements: [&Element; 4], asked: [bool; 4]| {
        let mut again = Again::default();
        generated(&mut again.made, &plain, (0.0, false), "first");
        let mut got = Vec::new();
        let _ = thinner(planned("first", 5.0, &["b"]), LIMIT, &mut again, |again| {
            let at = got.len();
            if at < 4 {
                got.push(generated(&mut again.made, elements[at], (at as f64 + 1.0, asked[at]), NAMES[at]));
            }
            planned("next", 5.0, &["b"])
        });
        got
    };
    assert_eq!(sewn([&plain; 4], [false; 4]), ["first"; 4]);
    // Changed, or asked to sew thin, it is generated anew. The first 2 plans go on from the first, and the others each
    // from the one before.
    assert_eq!(sewn([&other, &other, &other, &plain], [false; 4]), ["fills", "half", "half", "none"]);
    assert_eq!(sewn([&plain; 4], [true, true, true, false]), ["fills", "half", "half", "none"]);
    assert_eq!(sewn([&other, &plain, &other, &other], [false; 4]), ["fills", "first", "quarter", "quarter"]);
}

#[test]
fn req_auto_244_a_spot_is_found_where_the_design_is_drawn() {
    // The pen starts at (10, 20) as drawn, and at (-3, 4) on the hoop, the design turned right by a quarter: a spot 1 mm
    // below the pen on the hoop lies 1 mm to its right as drawn.
    let at = |x: f64, y: f64| Point::new(x, y).unwrap();
    let mut spots = [at(-3.0, 5.0), at(-3.0, 4.0)];
    drawn(&mut spots, Laid::new(at(10.0, 20.0), at(-3.0, 4.0), Turn::RIGHT));
    assert_eq!(spots, [at(11.0, 20.0), at(10.0, 20.0)]);
    let mut spots = [at(-1.0, 4.5)];
    drawn(&mut spots, Laid::new(at(10.0, 20.0), at(-3.0, 4.0), Turn::NONE));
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
        let generation = made.once(element, neighbours, asked, |_| {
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
        assert_eq!(made.once(&plain, &alone, true, |_| Err(7)), Err(7));
    }
}

#[test]
fn req_auto_243_a_changed_element_is_told_what_it_was_unless_it_is_asked_to_sew_thin() {
    let (plain, other) = (element(&[]), element(&[("trim_after", "true")]));
    let mut made = Made::default();
    // Generated with the needle at `x`: the name of what it is told it was.
    let told = |made: &mut Made, element: &Element, (x, asked): (f64, bool), name: &str| {
        let mut was = None;
        let neighbours = Neighbours { needle: Some(Point::new(x, 0.0).unwrap()), next: None };
        let _ = made.once(element, &neighbours, asked, |before| {
            was = before.map(|before| before.diagnostics[0].message.clone());
            Ok::<_, ()>(Generation { generated: None, diagnostics: vec![Diagnostic::new(Code::AutoOrder, name)] })
        });
        was
    };
    // The first plan is told nothing, however often it is made.
    assert_eq!((told(&mut made, &plain, (0.0, false), "one"), told(&mut made, &plain, (1.0, false), "two")), (None, None));
    made.go_on();
    // Changed in a plan again, it is told the last there was that wasn't asked, and nothing when it is.
    assert_eq!(told(&mut made, &other, (2.0, false), "three"), Some("two".to_string()));
    assert_eq!(told(&mut made, &other, (2.0, true), "four"), None);
    assert_eq!(told(&mut made, &plain, (3.0, true), "five"), None);
    assert_eq!(told(&mut made, &other, (4.0, false), "six"), Some("three".to_string()));
}
