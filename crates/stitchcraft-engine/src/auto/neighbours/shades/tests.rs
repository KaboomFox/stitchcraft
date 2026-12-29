//! Unit tests of the small letters drawn in 2 shades, on their bounds; the conformance cases are in
//! `tests/suite/auto_shades.rs`.

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

mod inside;

use stitchcraft_core::{ElementId, Point};
use stitchcraft_plan::Thread;

use super::*;
use crate::design::{DesignSettings, Gradient, GradientStop, Hints};

const DARK: Rgb = Rgb::new(15, 25, 78);
const BLUE: Rgb = Rgb::new(24, 44, 143);
const PURPLE: Rgb = Rgb::new(50, 40, 140);
const GREY: Rgb = Rgb::new(208, 213, 218);
const RED: Rgb = Rgb::new(200, 0, 0);

type Ring = Vec<(f64, f64)>;

/// The rectangle at `(x, y)`, `w` wide and `h` high.
fn rect((x, y): (f64, f64), (w, h): (f64, f64)) -> Ring {
    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

/// The automatic area `id` of `rings`, those that run the other way its holes, in `rgb`.
fn area(id: &str, rgb: Rgb, rings: &[Ring]) -> Element {
    let ring = |ring: &Ring| -> Vec<Point> { ring.iter().chain(ring.first()).map(|&(x, y)| Point::new(x, y).unwrap()).collect() };
    let parts: Vec<Polygon> = rings.iter().map(|one| Polygon { outline: ring(one), holes: Vec::new() }).collect();
    Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape: Shape::Fill { path: outline(&parts), rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(rgb),
        params: Default::default(),
        automatic: true,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// The letter `at`, an upright stroke 3 mm high of upright `shades` side by side, each so wide; 2 mm from one letter to the next.
fn letter(at: usize, shades: &[(Rgb, f64)]) -> Vec<Element> {
    let mut x = 2.0 * at as f64;
    let side = |(place, &(rgb, w)): (usize, &(Rgb, f64))| {
        x += w;
        area(&format!("{at}{}", ['a', 'b', 'c'][place]), rgb, &[rect((x - w, 0.0), (w, 3.0))])
    };
    shades.iter().enumerate().map(side).collect()
}

/// 3 letters alike.
fn word(shades: &[(Rgb, f64)]) -> Vec<Element> {
    (0..3).flat_map(|at| letter(at, shades)).collect()
}

/// The usual letter's shades.
const USUAL: [(Rgb, f64); 2] = [(DARK, 0.3), (BLUE, 0.5)];

fn sewn(elements: Vec<Element>, budget: &Budget) -> Cleared {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let rules: Vec<Option<AutoParams>> =
        design.elements().iter().map(|element| element.automatic.then(|| AutoParams::from_set(&element.params).unwrap().params)).collect();
    whole(&design, &rules, budget)
}

/// What is left of `elements`: each shape's id, colour and size in hundredths of a square millimetre; `None` where nothing changes.
fn left(elements: Vec<Element>) -> Option<Vec<(String, Rgb, String)>> {
    let design = sewn(elements, &Budget::DEFAULT).design?;
    let size = |element: &Element| {
        let parts = parts_of(element.shape.path(), FillRule::NonZero, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
        format!("{:.0}", 100.0 * ops::area_of(&parts))
    };
    Some(design.elements().iter().map(|element| (element.id.as_str().to_string(), element.thread.color, size(element))).collect())
}

/// [`left`], as text to compare.
fn told(elements: Vec<Element>) -> String {
    let name = |rgb: Rgb| match rgb {
        DARK => "dark",
        BLUE => "blue",
        PURPLE => "purple",
        GREY => "grey",
        RED => "red",
        _ => "other",
    };
    let Some(left) = left(elements) else { return "as drawn".to_string() };
    left.into_iter().map(|(id, rgb, size)| format!("{id} {} {size}", name(rgb))).collect::<Vec<_>>().join(", ")
}

/// Whether a word of 3 letters in `shades` sews whole.
fn joins(shades: &[(Rgb, f64)]) -> bool {
    left(word(shades)).is_some()
}

#[test]
fn each_letter_sews_whole_in_the_shade_farthest_from_its_ground() {
    assert_eq!(told(word(&USUAL)), "0a dark 240, 1a dark 240, 2a dark 240");
    // The other way round, the thin line is the lighter one.
    assert_eq!(told(word(&[(BLUE, 0.3), (DARK, 0.5)])), "0b dark 240, 1b dark 240, 2b dark 240");
    // On a dark ground it is the light one.
    let (white, pale, black) = (Rgb::new(255, 255, 255), Rgb::new(225, 228, 232), Rgb::new(0, 0, 0));
    let mut elements = word(&[(pale, 0.3), (white, 0.5)]);
    elements.insert(0, ground("ground", black, 3));
    let threads: Vec<Rgb> = left(elements).unwrap().into_iter().map(|(_, rgb, _)| rgb).collect();
    assert_eq!(threads, [black, white, white, white]);
}

/// A ground of `rgb` round `letters` letters of the usual width, cut out where they lie.
fn ground(id: &str, rgb: Rgb, letters: usize) -> Element {
    let hole = |at: usize| rect((2.0 * at as f64, 0.0), (0.8, 3.0)).into_iter().rev().collect::<Ring>();
    let rings: Vec<Ring> = std::iter::once(rect((-4.0, -4.0), (20.0, 11.0))).chain((0..letters).map(hole)).collect();
    area(id, rgb, &rings)
}

#[test]
fn a_shade_and_a_letter_are_as_thin_as_their_bounds() {
    // A bar 3 mm high and w wide is 3 w / (3 + w) wide on average: 0.35 at 0.396, 0.8 at 1.09 and 1.2 at 2.
    assert_eq!([0.39, 0.40].map(|hair| joins(&[(DARK, hair), (BLUE, 0.6)])), [true, false]);
    assert_eq!([1.08, 1.10].map(|wide| joins(&[(DARK, 0.3), (BLUE, wide)])), [true, false]);
    // Both may be as thin as a hair.
    assert!(joins(&[(DARK, 0.3), (BLUE, 0.3)]));
    assert_eq!([0.55, 0.65].map(|last| joins(&[(DARK, 0.39), (BLUE, 1.0), (DARK, last)])), [true, false]);
}

#[test]
fn the_shades_are_twice_as_near_each_other_as_the_ground() {
    let grey = |level: u8| Rgb::new(level, level, level);
    let joined = |level: u8| joins(&[(grey(0), 0.3), (grey(level), 0.5)]);
    let near = |level: u8| off(grey(level), CLOTH) >= 2.0 * off(grey(0), grey(level));
    let last = (1..=255).take_while(|level| near(*level)).last().unwrap();
    assert!((20..200).contains(&last), "{last}");
    assert_eq!((joined(last), joined(last + 1)), (true, false));
    // The colours alone say as much, before any region is built.
    let found = |level: u8, ground: Rgb| {
        let design = Design::new(vec![area("a", ground, &[rect((0.0, 0.0), (9.0, 9.0))])], DesignSettings::default()).unwrap();
        paired([grey(0), grey(level)].into_iter(), &design, &mut Budget::DEFAULT.meter()).unwrap()
    };
    assert_eq!((found(last, grey(0)).len(), found(last + 1, grey(0)).len()), (2, 0));
    // A colour of the design may be their ground as well.
    assert_eq!((found(255, RED).len(), found(255, grey(1)).len()), (0, 0));
    let design = Design::new(vec![area("a", grey(0), &[rect((0.0, 0.0), (9.0, 9.0))])], DesignSettings::default()).unwrap();
    let light = paired([grey(230), CLOTH].into_iter(), &design, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(light, BTreeSet::from([grey(230), CLOTH]));
    // They go by the ground they lie on, and not by another area of the design that they would stand out from.
    let mut elements = word(&[(grey(0), 0.3), (grey(last + 1), 0.5)]);
    elements.push(area("far", Rgb::new(0, 255, 0), &[rect((60.0, 0.0), (9.0, 9.0))]));
    assert_eq!((found(last + 1, Rgb::new(0, 255, 0)).len(), left(elements).is_some()), (2, false));
    // 2 parts of one colour are no 2 shades.
    assert!(!joins(&[(DARK, 0.3), (DARK, 0.5)]));
}

#[test]
fn a_word_has_3_letters_on_one_ground_with_a_shade_in_common() {
    let of = |letters: &[[(Rgb, f64); 2]]| letters.iter().enumerate().flat_map(|(at, shades)| letter(at, shades)).collect::<Vec<_>>();
    assert_eq!(told(of(&[USUAL; 2])), "as drawn");
    let other = [(Rgb::new(120, 0, 0), 0.3), (Rgb::new(150, 10, 10), 0.5)];
    assert_eq!(told(of(&[USUAL, other, USUAL])), "as drawn");
    // The third letter shares the blue alone, and its shapes are all its own: one of them changes its thread.
    assert_eq!(told(of(&[USUAL, USUAL, [(PURPLE, 0.3), (BLUE, 0.5)]])), "0a dark 240, 1a dark 240, 2b dark 240");
    // One of them on another ground.
    let mut elements = of(&[USUAL; 3]);
    elements.insert(0, ground("ground", GREY, 2));
    let cut = vec![
        rect((-4.0, -4.0), (7.0, 11.0)),
        rect((0.0, 0.0), (0.8, 3.0)).into_iter().rev().collect(),
        rect((2.0, 0.0), (0.8, 3.0)).into_iter().rev().collect(),
    ];
    elements[0] = area("ground", GREY, &cut);
    assert_eq!(told(elements), "as drawn");
    // And one far from the rest.
    let mut far = of(&[USUAL; 2]);
    far.extend(letter(9, &USUAL));
    assert_eq!(told(far), "as drawn");
}

#[test]
fn a_letter_lies_on_its_ground_nearly_all_round() {
    // An orange area along `run` mm of each letter's 7.6 mm of edge, let into the ground; 3.6 mm from one letter to the next.
    let beside = |run: f64| {
        let mut elements = Vec::new();
        let mut rings = vec![rect((-4.0, -4.0), (20.0, 11.0))];
        for at in 0..3 {
            let x = 3.6 * at as f64;
            let round = vec![(x, 0.0), (x + 3.4, 0.0), (x + 3.4, run), (x + 0.8, run), (x + 0.8, 3.0), (x, 3.0)];
            rings.push(round.into_iter().rev().collect());
            elements.push(area(&format!("{at}a"), DARK, &[rect((x, 0.0), (0.3, 3.0))]));
            elements.push(area(&format!("{at}b"), BLUE, &[rect((x + 0.3, 0.0), (0.5, 3.0))]));
            elements.push(area(&format!("{at}c"), Rgb::new(240, 120, 0), &[rect((x + 0.8, 0.0), (2.6, run))]));
        }
        elements.insert(0, area("ground", GREY, &rings));
        left(elements).is_some()
    };
    assert_eq!([1.4, 1.65].map(beside), [true, false]);
}

#[test]
fn a_letter_is_at_most_9_mm_across() {
    // An L of 2 shades with both sides `size` long, away from the origin.
    let of = |size: f64| {
        let bend = |at: usize, inner: f64, wide: f64| -> Ring {
            let (x, i, o) = (50.0 + 1.5 * size * at as f64, inner, inner + wide);
            let ring = [(x + i, 0.0), (x + o, 0.0), (x + o, size - o), (x + size, size - o), (x + size, size - i), (x + i, size - i)];
            ring.into_iter().map(|(x, y)| (x, 50.0 + y)).collect()
        };
        let l = |at: usize| [area(&format!("{at}a"), DARK, &[bend(at, 0.0, 0.3)]), area(&format!("{at}b"), BLUE, &[bend(at, 0.3, 0.5)])];
        left((0..3).flat_map(l).collect()).is_some()
    };
    assert_eq!([8.9, 9.1].map(of), [true, false]);
    // One 12 mm long and 0.8 mm wide is as small as its shorter side, upright or level.
    let long = |level: bool| {
        let side = |at: usize, (name, rgb, from, wide): (&str, Rgb, f64, f64)| {
            let across = 50.0 + 2.0 * at as f64 + from;
            let ring = if level { rect((50.0, across), (12.0, wide)) } else { rect((across, 50.0), (wide, 12.0)) };
            area(&format!("{at}{name}"), rgb, &[ring])
        };
        left((0..3).flat_map(|at| [side(at, ("a", DARK, 0.0, 0.3)), side(at, ("b", BLUE, 0.3, 0.5))]).collect()).is_some()
    };
    assert_eq!([false, true].map(long), [true, true]);
}

#[test]
fn a_slit_between_the_shades_closes_and_an_opening_of_the_letter_stays() {
    // The blue lies 0.04 mm off the dark, and has a slot 0.1 mm wide and 2 mm deep.
    let letters = (0..3).flat_map(|at| {
        let x = 2.0 * at as f64;
        let slotted =
            vec![(x + 0.34, 0.0), (x + 0.6, 0.0), (x + 0.6, 2.0), (x + 0.7, 2.0), (x + 0.7, 0.0), (x + 0.96, 0.0), (x + 0.96, 3.0), (x + 0.34, 3.0)];
        [area(&format!("{at}a"), DARK, &[rect((x, 0.0), (0.3, 3.0))]), area(&format!("{at}b"), BLUE, &[slotted])]
    });
    // 0.96 by 3 mm less the slot, 268 hundredths; its foot's corners round by less than one.
    assert_eq!(told(letters.collect()), "0a dark 268, 1a dark 268, 2a dark 268");
}

#[test]
fn only_plain_areas_that_ask_for_it_and_are_set_alike_are_joined() {
    let with = |all: bool, change: &dyn Fn(&mut Element)| {
        let mut elements = word(&USUAL);
        for element in elements.iter_mut().skip(1).take(if all { 6 } else { 1 }) {
            change(element);
        }
        if all {
            change(&mut elements[0]);
        }
        told(elements)
    };
    let whole = "0a dark 240, 1a dark 240, 2a dark 240";
    let set = |key: &'static str, to: &'static str| move |element: &mut Element| drop(element.params.set(key, to));
    assert_eq!(with(true, &set("auto_whole_letters", "false")), "as drawn");
    assert_eq!(with(true, &|element| element.automatic = false), "as drawn");
    // One shape that a person set is no letter's, however thin.
    assert_eq!(with(false, &|element| element.automatic = false), "as drawn");
    assert_eq!(with(true, &set("trim_after", "true")), "as drawn");
    let fades = |element: &mut Element| {
        let Shape::Fill { gradient, .. } = &mut element.shape else { panic!("a fill") };
        let stops = [0.0, 1.0].map(|offset| GradientStop { offset, colour: BLUE, opacity: 1.0 }).to_vec();
        *gradient = Some(Gradient { start: Point::new(0.0, 0.0).unwrap(), end: Point::new(1.0, 0.0).unwrap(), stops });
    };
    assert_eq!(with(true, &fades), "as drawn");
    // All set the same otherwise, and one set by a person.
    let overlap = set("auto_overlap_mm", "0.5");
    assert_eq!((with(true, &overlap).as_str(), with(false, &overlap).as_str()), (whole, "as drawn"));
}

#[test]
fn a_lone_letter_of_the_word_takes_its_shade() {
    let and = |others: Vec<Element>| told(word(&USUAL).into_iter().chain(others).collect());
    let whole = "0a dark 240, 1a dark 240, 2a dark 240";
    let bar = |x: f64, w: f64| rect((x, 0.0), (w, 3.0));
    // In the word's other shade it changes its thread, and so does the next one along.
    assert_eq!(and(vec![area("x", BLUE, &[bar(6.0, 0.5)]), area("y", BLUE, &[bar(9.5, 0.5)])]), format!("{whole}, x dark 150, y dark 150"));
    // A shape with a part elsewhere keeps that, and the letter joins the shape of the word with the most of its thread.
    assert_eq!(and(vec![area("x", BLUE, &[bar(6.0, 0.5), bar(30.0, 0.5)])]), "0a dark 240, 1a dark 240, 2a dark 390, x blue 150");
    // The most of it, not the last of it: the first letter's dark line is wider here.
    let first = letter(0, &[(DARK, 0.39), (BLUE, 0.41)]);
    let rest = [letter(1, &USUAL), letter(2, &USUAL), vec![area("x", BLUE, &[bar(6.0, 0.5), bar(30.0, 0.5)])]].concat();
    assert_eq!(told([first, rest].concat()), "0a dark 390, 1a dark 240, 2a dark 240, x blue 150");
    // One that is far, too wide, of another colour, on another ground or set otherwise stays.
    assert_eq!(and(vec![area("x", BLUE, &[bar(30.0, 0.5)])]), format!("{whole}, x blue 150"));
    assert_eq!(and(vec![area("x", BLUE, &[bar(6.0, 1.2)])]), format!("{whole}, x blue 360"));
    assert_eq!(and(vec![area("x", RED, &[bar(6.0, 0.5)])]), format!("{whole}, x red 150"));
    let mut set = area("x", BLUE, &[bar(6.0, 0.5)]);
    set.params.set("auto_overlap_mm", "0.5");
    assert_eq!(and(vec![set]), format!("{whole}, x blue 150"));
    let on = area("on", GREY, &[rect((5.5, -1.0), (3.0, 5.0)), bar(6.0, 0.5).into_iter().rev().collect()]);
    assert_eq!(and(vec![on, area("x", BLUE, &[bar(6.0, 0.5)])]), format!("{whole}, on grey 1350, x blue 150"));
}

#[test]
fn the_lone_letters_are_counted_with_the_others() {
    let mut elements = word(&USUAL);
    elements.push(area("x", BLUE, &[rect((6.0, 0.0), (0.5, 3.0))]));
    let said = sewn(elements, &Budget::DEFAULT).said;
    assert!(said.len() == 1 && said[0].message.starts_with("4 small letters drawn in 2 shades"), "{said:?}");
}

#[test]
fn a_shape_keeps_its_other_parts_and_one_without_any_goes() {
    // The blue of all 3 letters is one shape, with a square of its own.
    let blue: Vec<Ring> = (0..3).map(|at| rect((2.0 * at as f64 + 0.3, 0.0), (0.5, 3.0))).chain([rect((20.0, 0.0), (5.0, 5.0))]).collect();
    let mut elements: Vec<Element> = (0..3).map(|at| area(&format!("{at}a"), DARK, &[rect((2.0 * at as f64, 0.0), (0.3, 3.0))])).collect();
    elements.insert(1, area("blue", BLUE, &blue));
    assert_eq!(told(elements.clone()), "0a dark 240, blue blue 2500, 1a dark 240, 2a dark 240");
    elements[1] = area("blue", BLUE, &blue[..3]);
    let cleared = sewn(elements, &Budget::DEFAULT);
    assert_eq!(cleared.of(vec!['a', 'b', 'c', 'd']), ['a', 'c', 'd']);
    assert_eq!(cleared.said.len(), 1);
}

#[test]
fn a_design_with_no_such_letters_is_left_as_it_is_and_nothing_is_said() {
    let cleared = sewn(vec![area("a", RED, &[rect((0.0, 0.0), (20.0, 20.0))])], &Budget::DEFAULT);
    assert!(cleared.design.is_none() && cleared.said.is_empty());
}
