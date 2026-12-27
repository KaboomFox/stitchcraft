use std::collections::BTreeSet;

use super::*;
use crate::auto::MIN_LIKENESS;
use crate::auto::neighbours::tests::{filled, square};
use crate::design::DesignSettings;
use crate::normalize::fixture::part;
use stitchcraft_plan::{Rgb, Thread};

/// The narrowest satin stroke of a design that sets none.
const NARROWEST: Mm = DesignSettings::MIN_SATIN_STROKE_WIDTH;

/// A line 10 mm long from `x` = `left` to the right, straight on its left and ragged on its right: 0.4 mm
/// wide every millimetre and 0.7 mm wide half way between.
fn strand(left: f64) -> Polygon {
    let mut ring = vec![(left, 0.0), (left, 10.0)];
    ring.extend((0..=20).map(|i| (left + if i % 2 == 0 { 0.4 } else { 0.7 }, 10.0 - f64::from(i) * 0.5)));
    part(&ring, &[])
}

/// The square from `(x0, 0)` to `(x1, 10)`, its left side cut into `n` pieces, which a line along it looks
/// at one by one.
fn finely(x0: f64, x1: f64, n: u32) -> Polygon {
    let mut ring = vec![(x1, 0.0), (x1, 10.0)];
    ring.extend((0..=n).map(|i| (x0, 10.0 - 10.0 * f64::from(i) / f64::from(n))));
    part(&ring, &[])
}

/// `elements` as the layers give them, each automatic with the default settings of the rules but for those
/// in `params` by its place.
fn flattened(elements: Vec<Element>) -> (Flattened<'static>, Vec<Option<AutoParams>>) {
    let rules = elements.iter().map(|element| element.automatic.then(|| crate::auto::rules(&element.params).unwrap())).collect();
    let elements = elements.into_iter().enumerate().map(|(index, element)| (index, Cow::Owned(element))).collect();
    (Flattened { elements, kept: 0, said: Vec::new(), shown: Default::default(), ends: Default::default() }, rules)
}

/// An automatic area `id` of `parts`, with `params`.
fn auto(id: &str, parts: &[Polygon], params: &[(&str, &str)]) -> Element {
    let mut element = filled(id, parts);
    element.automatic = true;
    element.params = params.iter().copied().collect();
    element
}

/// The ids of what `merged` gives, and what it says.
fn run(elements: Vec<Element>, budget: &Budget) -> (Vec<String>, Vec<String>) {
    marked(elements, &Marks::default(), budget)
}

/// The ids of what `merged` gives, its lines kept by `marks`, and what it says.
fn marked(elements: Vec<Element>, marks: &Marks, budget: &Budget) -> (Vec<String>, Vec<String>) {
    let (flattened, rules) = flattened(elements);
    let (out, ..) = merged(flattened, (&rules, &[]), NARROWEST, marks, budget);
    (out.elements.iter().map(|(_, element)| element.id.to_string()).collect(), out.said.iter().map(ToString::to_string).collect())
}

#[test]
fn req_auto_105_a_line_a_mark_holds_stays_and_an_area_too_costly_to_test_keeps_its_lines() {
    let elements = || vec![auto("left", &[square((0.0, 0.0), (10.0, 10.0))], &[]), auto("line", &[strand(10.0)], &[])];
    let near = |n| Marks::of(&[crate::auto::marks::tests::edged("strand", [9.9, -0.1, 10.8, 10.1], n)], &Budget::DEFAULT);
    let (ids, said) = marked(elements(), &near(1), &Budget::DEFAULT);
    assert_eq!((ids, said.len()), (vec!["left".to_string(), "line".to_string()], 0), "{said:?}");
    // The line's 24 points against a mark of 4,000 segments cost more than 20,000 units.
    let (ids, said) = marked(elements(), &near(1_000), &Budget { max_work: 20_000, ..Budget::DEFAULT });
    assert_eq!(ids, ["left", "line"]);
    assert_eq!(
        said,
        ["info SC-I0916: Finding which parts of this area a mark holds needed more than the work budget of 20000 units, so it keeps its thin lines."]
    );
}

#[test]
fn req_auto_090_an_area_that_turns_merging_off_keeps_its_line_and_still_counts_what_a_mark_holds() {
    let elements = vec![auto("left", &[square((0.0, 0.0), (10.0, 10.0))], &[]), auto("line", &[strand(10.0)], &[("auto_fill_uneven", "false")])];
    let marks = Marks::of(&[crate::auto::marks::tests::edged("strand", [9.9, -0.1, 10.8, 10.1], 1)], &Budget::DEFAULT);
    let (ids, said) = marked(elements, &marks, &Budget::DEFAULT);
    assert_eq!((ids, said.len()), (vec!["left".to_string(), "line".to_string()], 0), "{said:?}");
    let said = marks.said(true);
    assert!(said[0].message.contains("holds 1 part of automatic areas wholly. Of them, 0 specks and 0 thin lines"), "{}", said[0]);
}

#[test]
fn a_line_whose_area_merges_whole_sews_nothing_and_its_trim_has_no_place() {
    let set = filled("set", &[square((30.0, 0.0), (40.0, 10.0))]);
    let elements = vec![auto("left", &[square((0.0, 0.0), (10.0, 10.0))], &[]), auto("line", &[strand(10.0)], &[("trim_after", "true")]), set];
    let (ids, said) = run(elements, &Budget::DEFAULT);
    assert_eq!(ids, ["left", "set"]);
    assert_eq!(
        said,
        [
            "info SC-I0915: A line of this area, of 5.5 mm², is narrower than the narrowest satin stroke, so it is merged into `left`, which \
             it shares the longest edge with.",
            "warning SC-W0505: This element sews no stitch, so the trim after it is left out."
        ]
    );
}

#[test]
fn a_line_a_hair_from_the_rest_of_its_own_area_rejoins_it_across_the_gap() {
    // 0.02 mm apart, nearer than twice the shapes' tolerance.
    let (flattened, rules) = flattened(vec![auto("a", &[square((0.0, 0.0), (10.0, 10.0)), strand(10.02)], &[])]);
    let (out, merges, _) = merged(flattened, (&rules, &[]), NARROWEST, &Marks::default(), &Budget::DEFAULT);
    let said: Vec<String> = out.said.iter().map(ToString::to_string).collect();
    assert_eq!(
        said,
        ["info SC-I0915: A line of this area, of 5.5 mm², is narrower than the narrowest satin stroke, so it is joined to the rest of this \
          area, which it shares the longest edge with."]
    );
    assert_eq!(merges.iter().map(|merge| merge.into).collect::<Vec<_>>(), [0]);
    // One part, the gap bridged.
    let Some((_, element)) = out.elements.first() else { panic!("no element") };
    let Shape::Fill { path, rule, .. } = &element.shape else { panic!("no fill") };
    let parts = parts_of(path, *rule, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    assert_eq!(parts.len(), 1);
    assert!(ops::area_of(&parts) > 105.5, "{}", ops::area_of(&parts));
}

#[test]
fn a_line_on_a_tie_goes_into_the_area_that_sews_first() {
    // An even square's edge on each side: `right`'s is the line's ragged side, touched at its widest places
    // only, so `left` and a copy of it drawn after it tie.
    let elements = vec![
        auto("left", &[square((0.0, 0.0), (10.0, 10.0))], &[]),
        auto("again", &[square((0.0, 0.0), (10.0, 10.0))], &[]),
        auto("line", &[strand(10.0)], &[]),
    ];
    let (_, said) = run(elements, &Budget::DEFAULT);
    assert!(said.first().is_some_and(|said| said.contains("merged into `left`")), "{said:?}");
}

#[test]
fn a_shape_that_needs_more_work_than_the_budget_allows_keeps_its_lines_and_says_so() {
    // The line looks at each of the 3,000 pieces of `right`'s side beside it, which costs more than finding
    // that it is a line. It keeps no likeness, at 0, so that only the search for where it merges runs out
    // of work here: the next case runs the measure of its part out.
    let elements = || {
        vec![
            auto("left", &[square((0.0, 0.0), (10.0, 10.0))], &[]),
            auto("line", &[strand(10.0)], &[(MIN_LIKENESS, "0")]),
            auto("right", &[finely(10.7, 20.0, 3000)], &[]),
        ]
    };
    let full = run(elements(), &Budget::DEFAULT);
    let (mut seen, mut work) = (BTreeSet::new(), 0);
    loop {
        let (ids, said) = run(elements(), &Budget { max_work: work, ..Budget::DEFAULT });
        if (ids.clone(), said.clone()) == full {
            break;
        }
        // A line that can't be merged stays where it is.
        assert_eq!(ids, ["left", "line", "right"], "{work}");
        seen.extend(said.iter().filter_map(|said| said.split(" needed more").next().map(str::to_string)));
        work += 1;
    }
    assert_eq!(
        seen.into_iter().collect::<Vec<_>>(),
        // At 0, merging keeps no likeness, and no line is measured as a part (REQ-AUTO-095).
        ["info SC-I0915: Finding the thin lines of this area", "info SC-I0915: Finding where to merge this line"]
    );
}

#[test]
fn lines_whose_parts_need_more_work_than_the_budget_allows_sew_as_lines_and_say_so() {
    // 2 gold lines side by side between a red and a blue area: gold's one part, which sews as lines.
    let coloured = |id: &str, parts: &[Polygon], color: Rgb| Element { thread: Thread::new(color), ..auto(id, parts, &[]) };
    let keeping = |id: &str, parts: &[Polygon]| Element { thread: Thread::new(Rgb::new(230, 180, 30)), ..auto(id, parts, &[(MIN_LIKENESS, "0.85")]) };
    let elements = || {
        vec![
            coloured("left", &[square((0.0, 0.0), (10.0, 10.0))], Rgb::new(200, 0, 0)),
            keeping("line", &[strand(10.0)]),
            keeping("line2", &[strand(10.7)]),
            coloured("right", &[square((11.4, 0.0), (20.0, 10.0))], Rgb::new(0, 0, 200)),
        ]
    };
    let full = run(elements(), &Budget::DEFAULT);
    assert_eq!(full.1.len(), 2, "{:?}", full.1);
    assert!(full.1.iter().all(|said| said.contains("but sews as a line")), "{:?}", full.1);
    let (mut seen, mut work) = (BTreeSet::new(), 0);
    loop {
        let (ids, said) = run(elements(), &Budget { max_work: work, ..Budget::DEFAULT });
        if (ids.clone(), said.clone()) == full {
            break;
        }
        assert_eq!(ids, ["left", "line", "line2", "right"], "{work}");
        seen.extend(said.iter().filter_map(|said| said.split(" needed more").next().map(str::to_string)));
        work += 1;
    }
    assert!(seen.contains("info SC-I0915: Finding whether this line is a part of its colour"), "{seen:?}");
    // The least work with which both lines are measured: each looks at the lines after it, not at itself.
    assert_eq!(work, 4724, "{seen:?}");
}

#[test]
fn a_line_that_is_a_part_of_its_own_merges_while_the_picture_keeps_its_share() {
    // A gold line between a red and a blue area, with gold squares far off, that keeps 0.85 of the likeness. With
    // 2 squares, merged it costs gold a third of its likeness and the picture a ninth, within the 0.15 it may
    // lose. With 1, a sixth.
    let coloured = |id: &str, parts: &[Polygon], color: Rgb| Element { thread: Thread::new(color), ..auto(id, parts, &[]) };
    let gold = Rgb::new(230, 180, 30);
    for (squares, line) in [(2, false), (1, true)] {
        let mut elements = vec![
            coloured("left", &[square((0.0, 0.0), (10.0, 10.0))], Rgb::new(200, 0, 0)),
            Element { thread: Thread::new(gold), ..auto("line", &[strand(10.0)], &[(MIN_LIKENESS, "0.85")]) },
            coloured("right", &[square((10.7, 0.0), (20.0, 10.0))], Rgb::new(0, 0, 200)),
        ];
        let far = [square((40.0, 0.0), (45.0, 5.0)), square((50.0, 0.0), (55.0, 5.0))];
        elements.push(coloured("far", &far[..squares], gold));
        let (ids, said) = run(elements, &Budget::DEFAULT);
        assert_eq!(ids.iter().any(|id| id == "line"), line, "{squares}: {said:?}");
    }
}

#[test]
fn a_line_that_touches_a_piece_of_its_colour_merges_whatever_share_is_kept() {
    // The 2 areas and the line are of one colour: the line belongs to their part, and merging it loses none.
    let elements = vec![
        auto("left", &[square((0.0, 0.0), (10.0, 10.0))], &[]),
        auto("line", &[strand(10.0)], &[(MIN_LIKENESS, "1")]),
        auto("right", &[square((10.7, 0.0), (20.0, 10.0))], &[]),
    ];
    let (ids, said) = run(elements, &Budget::DEFAULT);
    assert_eq!(ids, ["left", "right"], "{said:?}");
}

#[test]
fn a_part_is_no_speck_and_holds_a_thread() {
    let rules = AutoParams::defaults();
    let smallest = rules.auto_min_area_mm2;
    assert_eq!(
        [is_part(smallest, true, &rules), is_part(smallest - 1e-9, true, &rules), is_part(smallest * 10.0, false, &rules)],
        [true, false, false]
    );
}

#[test]
fn a_line_is_ragged_from_the_least_unevenness_on() {
    let line = strand(10.0);
    let mut meter = Budget::DEFAULT.meter();
    let cell = piece(&line);
    let lines = centre_lines(&line, cell, &mut meter).unwrap().unwrap();
    let spread = spread(&Edges::of(&line, cell, &mut meter).unwrap(), &lines, &mut meter).unwrap().unwrap();
    // The line's own unevenness: it is ragged at it, and not above it.
    let least = spread.deviation / spread.mean.get();
    assert!(ragged(&line, least, &mut Budget::DEFAULT.meter()).unwrap());
    assert!(!ragged(&line, least * 1.001, &mut Budget::DEFAULT.meter()).unwrap());
}

#[test]
fn a_line_merges_into_no_area_whose_box_only_is_near_it() {
    // An L round the line's top and right side, 1 mm and more away from it: its box holds the line.
    let around = part(&[(0.0, 12.0), (20.0, 12.0), (20.0, -5.0), (12.0, -5.0), (12.0, 11.0), (0.0, 11.0)], &[]);
    // Whatever share of the likeness the picture keeps: with all of it the line, a part of its own, shares no
    // edge with the L, so nothing is said of it either (REQ-AUTO-095).
    for share in ["0", "1"] {
        let line = auto("line", &[strand(10.0)], &[(MIN_LIKENESS, share)]);
        let (ids, said) = run(vec![auto("around", std::slice::from_ref(&around), &[]), line], &Budget::DEFAULT);
        assert_eq!((ids, said), (vec!["around".to_string(), "line".to_string()], Vec::<String>::new()), "{share}");
    }
}

#[test]
fn a_line_beside_no_area_stays_in_its_area_when_another_line_of_it_merges() {
    let elements = vec![auto("left", &[square((0.0, 0.0), (10.0, 10.0))], &[]), auto("lines", &[strand(10.0), strand(40.0)], &[])];
    let (flattened, rules) = flattened(elements);
    let (out, merges, _) = merged(flattened, (&rules, &[]), NARROWEST, &Marks::default(), &Budget::DEFAULT);
    assert_eq!(merges.len(), 1);
    // `lines` keeps its far line, and sews it.
    let Some((_, element)) = out.elements.get(1) else { panic!("{} elements", out.elements.len()) };
    let Shape::Fill { path, rule, .. } = &element.shape else { panic!("no fill") };
    let parts = parts_of(path, *rule, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    assert_eq!((element.id.as_str(), parts.len()), ("lines", 1));
    assert!((ops::area_of(&parts) - 5.5).abs() < 1e-6, "{}", ops::area_of(&parts));
}

#[test]
fn req_auto_151_an_area_that_keeps_its_lines_counts_those_that_the_other_style_merges() {
    let off = [(crate::auto::FILL_UNEVEN, "false")];
    let elements = || vec![auto("left", &[square((0.0, 0.0), (10.0, 10.0))], &off), auto("line", &[strand(10.0)], &off)];
    // The other settings merge it: the rules with `auto_fill_uneven` on and no stitch asked, as a shape sets
    // them. The photo style asks every shape to be filled (REQ-AUTO-222), and fills the line instead.
    let merging = |rules: &[Option<crate::auto::AutoParams>]| -> Vec<Option<crate::auto::AutoParams>> {
        rules.iter().map(|rules| rules.clone().map(|rules| crate::auto::AutoParams { auto_fill_uneven: true, ..rules })).collect()
    };
    let count = |budget: &Budget, other: bool| {
        let (flattened, rules) = flattened(elements());
        let others = if other { merging(&rules) } else { Vec::new() };
        let (out, merges, would) = merged(flattened, (&rules, &others), NARROWEST, &Marks::default(), budget);
        let ids: Vec<String> = out.elements.iter().map(|(_, element)| element.id.to_string()).collect();
        (ids, merges.len(), would, out.said.iter().map(ToString::to_string).collect::<Vec<_>>())
    };
    // The line stays, and is counted once: the other settings would merge it.
    let full = count(&Budget::DEFAULT, true);
    assert_eq!(full, (vec!["left".to_string(), "line".to_string()], 0, 1, Vec::new()));
    assert_eq!(count(&Budget::DEFAULT, false).2, 0);
    // The photo style would fill it, and merges none.
    let (layers, rules) = flattened(elements());
    let photo = crate::auto::style::others(&elements(), &rules);
    assert_eq!(merged(layers, (&rules, &photo), NARROWEST, &Marks::default(), &Budget::DEFAULT).2, 0);
    // A line of an area that names its stitch sews so in both styles, and isn't counted.
    let named = [(crate::auto::FILL_UNEVEN, "false"), (crate::auto::STITCH, "fill")];
    let elements = vec![auto("left", &[square((0.0, 0.0), (10.0, 10.0))], &named), auto("line", &[strand(10.0)], &named)];
    let (flattened, rules) = flattened(elements.clone());
    let others = crate::auto::style::others(&elements, &rules);
    assert_eq!(merged(flattened, (&rules, &others), NARROWEST, &Marks::default(), &Budget::DEFAULT).2, 0);
    // With too little work, the count says so, and the line stays all the same.
    let (mut seen, mut work) = (BTreeSet::new(), 0);
    loop {
        let (ids, merges, would, said) = count(&Budget { max_work: work, ..Budget::DEFAULT }, true);
        if (ids.clone(), merges, would, said.clone()) == full {
            break;
        }
        assert_eq!((ids, merges), (vec!["left".to_string(), "line".to_string()], 0), "{work}");
        seen.extend(said.iter().filter_map(|said| said.split(" needed more").next().map(str::to_string)));
        work += 1;
    }
    assert!(seen.contains("info SC-I0923: Finding the thin lines that the other style would merge"), "{seen:?}");
}
