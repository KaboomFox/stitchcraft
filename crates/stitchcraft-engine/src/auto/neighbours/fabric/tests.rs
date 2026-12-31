//! Unit tests of the fabric's colour, on squares drawn over each other as a trace draws them.

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_core::{ElementId, Mm, Point};
use stitchcraft_plan::Thread;

use super::*;
use crate::design::{Cap, DesignSettings, Hints, Join, Path, Segment, Subpath};

const BLACK: Rgb = Rgb::new(0, 0, 0);
const NEARLY: Rgb = Rgb::new(24, 24, 26);
const GOLD: Rgb = Rgb::new(230, 180, 40);
const RED: Rgb = Rgb::new(200, 0, 0);

/// The automatic square `id` from `from` to `to` millimetres both ways, in `rgb`.
fn square(id: &str, rgb: Rgb, from: f64, to: f64) -> Element {
    let at = |x: f64, y: f64| Point::new(x, y).unwrap();
    let ring = vec![at(from, from), at(to, from), at(to, to), at(from, to), at(from, from)];
    Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape: Shape::Fill { path: outline(&[Polygon { outline: ring, holes: Vec::new() }]), rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(rgb),
        params: Default::default(),
        automatic: true,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// What is left of the `elements` on `fabric`: each shape's name and its area in square millimetres, and what is said.
fn left(elements: &[Element], fabric: Option<Rgb>, background: bool) -> (Vec<(String, f64)>, Vec<String>) {
    let design = Design::new(elements.to_vec(), DesignSettings { fabric, ..DesignSettings::default() }).unwrap();
    let rules: Vec<Option<AutoParams>> = elements.iter().map(|element| element.automatic.then(AutoParams::defaults)).collect();
    let cleared = bared(&design, &rules, background, &Budget::DEFAULT);
    let sews = cleared.design.as_ref().unwrap_or(&design).elements();
    assert_eq!(cleared.of(rules).len(), sews.len());
    let area = |element: &Element| ops::area_of(&region(element, &mut Budget::DEFAULT.meter()).unwrap()).round();
    (sews.iter().map(|element| (element.id.as_str().to_string(), area(element))).collect(), cleared.said.into_iter().map(|d| d.message).collect())
}

fn named(left: &[(&str, f64)]) -> Vec<(String, f64)> {
    left.iter().map(|(name, area)| ((*name).to_string(), *area)).collect()
}

#[test]
fn req_auto_284_the_fabric_shows_where_the_picture_has_its_colour() {
    // Gold drawn whole, black on it and a red square on the black, as a trace stacks its colours.
    let badge = [square("gold", GOLD, 0.0, 20.0), square("black", NEARLY, 5.0, 15.0), square("red", RED, 8.0, 12.0)];
    let (sews, said) = left(&badge, Some(BLACK), false);
    assert_eq!(sews, named(&[("gold", 316.0), ("red", 16.0)]));
    assert_eq!(said, ["1 shape has the fabric's colour, and isn't sewn: the fabric shows there."]);
    // Without a colour named, all of it sews, and nothing is said.
    assert_eq!(left(&badge, None, false), (named(&[("gold", 400.0), ("black", 100.0), ("red", 16.0)]), Vec::new()));
}

#[test]
fn req_auto_284_a_shape_with_settings_or_another_colour_sews() {
    let mut badge = [square("gold", GOLD, 0.0, 20.0), square("black", BLACK, 5.0, 15.0), square("under", RED, 16.0, 18.0)];
    let (sews, said) = left(&badge, Some(Rgb::new(0, 90, 200)), false);
    assert_eq!(sews.len(), 3);
    assert!(said.len() == 1 && said[0].contains("Nothing in the picture has the fabric's colour, #005ac8"), "{said:?}");
    badge[1].automatic = false;
    assert_eq!(left(&badge, Some(BLACK), false).0.len(), 3);
}

#[test]
fn req_auto_284_a_shade_off_is_the_fabric_s_colour_and_the_shaded_side_of_a_box_is_not() {
    let box_in = |rgb: Rgb| left(&[square("front", RED, 0.0, 20.0), square("side", rgb, 20.0, 24.0)], Some(Rgb::new(255, 42, 35)), false).0;
    assert_eq!((box_in(Rgb::new(250, 45, 40)).len(), box_in(Rgb::new(224, 15, 31)).len()), (1, 2));
    // On black a dark grey sews, and the one who named black is told of it.
    let dark = Design::new(vec![square("dark", Rgb::new(34, 34, 34), 0.0, 9.0), square("gold", GOLD, 9.0, 12.0)], DesignSettings::default()).unwrap();
    let hint = nothing_alike(&dark, BLACK).fix;
    assert!(matches!(&hint, Some(Fix::Hint(hint)) if hint.contains("The nearest colour in it is #222222.")), "{hint:?}");
}

#[test]
fn req_auto_284_what_lies_wholly_under_it_is_gone_and_the_background_stays_the_lowest() {
    let badge =
        [square("paper", BLACK, 0.0, 20.0), square("hidden", RED, 6.0, 9.0), square("black", BLACK, 5.0, 15.0), square("beside", GOLD, 15.0, 18.0)];
    assert_eq!(left(&badge, Some(BLACK), true).0, named(&[("paper", 300.0), ("beside", 9.0)]));
    assert_eq!(left(&badge, Some(BLACK), false).0, named(&[("beside", 9.0)]));
}

#[test]
fn req_auto_284_a_shape_that_only_comes_near_keeps_its_drawing() {
    // A quarter disc round the black square's corner: their boxes meet, and they don't.
    let at = |x: f64, y: f64| Point::new(x, y).unwrap();
    let curved = Subpath {
        start: at(20.0, 0.0),
        segments: vec![Segment::Line(at(20.0, 20.0)), Segment::Line(at(0.0, 20.0)), Segment::Quad(at(20.0, 20.0), at(20.0, 0.0))],
        closed: true,
    };
    let shape = Shape::Fill { path: Path { subpaths: vec![curved] }, rule: FillRule::EvenOdd, gradient: None };
    let near = Element { shape, ..square("near", RED, 0.0, 1.0) };
    let settings = DesignSettings { fabric: Some(BLACK), ..DesignSettings::default() };
    let design = Design::new(vec![near.clone(), square("black", BLACK, 0.0, 9.0)], settings).unwrap();
    let cleared = bared(&design, &vec![Some(AutoParams::defaults()); 2], false, &Budget::DEFAULT);
    assert_eq!(cleared.design.unwrap().elements(), [near]);
}

#[test]
fn diag_sc_i0938_without_work_for_it_all_of_the_picture_sews_and_that_is_said() {
    let settings = DesignSettings { fabric: Some(BLACK), ..DesignSettings::default() };
    let design = Design::new(vec![square("gold", GOLD, 0.0, 20.0), square("black", BLACK, 5.0, 15.0)], settings).unwrap();
    let rules = vec![Some(AutoParams::defaults()); 2];
    let cleared = bared(&design, &rules, false, &Budget { max_work: 3, ..Budget::DEFAULT });
    assert_eq!(cleared.said[0].code, Code::AutoFabric);
    assert!(cleared.design.is_none() && cleared.said[0].message.contains("so all of it sews"), "{:?}", cleared.said);
}

/// A line of a drawing covers the area it is drawn in, and the fabric shows there as it does in the place of a filled shape.
#[test]
fn req_auto_284_a_line_in_the_fabric_s_colour_is_left_bare_as_wide_as_it_is_drawn() {
    let line = |id: &str, rgb: Rgb| {
        let ends = [2.0, 18.0].map(|x| Point::new(x, 10.0).unwrap());
        let shape = Shape::Stroke {
            path: Path { subpaths: vec![Subpath { start: ends[0], segments: vec![Segment::Line(ends[1])], closed: false }] },
            width: Mm::new(2.0).unwrap(),
            join: Join::Round,
            cap: Cap::Butt,
        };
        Element { shape, ..square(id, rgb, 0.0, 1.0) }
    };
    let on_gold = |line: Element| left(&[square("gold", GOLD, 0.0, 20.0), line], Some(BLACK), false).0;
    assert_eq!(on_gold(line("black", BLACK)), named(&[("gold", 368.0)]));
    // One of another colour sews, over what is left of the shape under it.
    assert_eq!(on_gold(line("red", RED)), named(&[("gold", 400.0), ("red", 32.0)]));
}
