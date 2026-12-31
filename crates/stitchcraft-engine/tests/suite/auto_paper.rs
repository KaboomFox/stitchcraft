//! The plain paper round a flat picture (`REQ-AUTO-264`), the holes that show it (`REQ-AUTO-265`), the holes that show a ground
//! of their own colour (`REQ-AUTO-266`), the holes that go with their word (`REQ-AUTO-289`) and those of joined script (`REQ-AUTO-285`), the setting that says how much of it is left out (`REQ-AUTO-267`), and a ground in a
//! colour that paper can't have (`REQ-AUTO-269`).

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Diagnostic, math};
use stitchcraft_engine::auto::{IGNORE_BACKGROUND, PAPER, PAPER_ANY, PAPER_INSIDE, PAPER_LOWEST, as_merged, digitized};
use stitchcraft_engine::design::{Design, DesignSettings, Element, Segment, Shape, Subpath};
use stitchcraft_engine::normalize::region;
use stitchcraft_plan::{Rgb, Thread};
use stitchcraft_testkit::designs::{BLUE, RED, automatic, fill, p, unbased};

const WHITE: Thread = Thread::new(Rgb::new(255, 255, 255));

type Corners = [(f64, f64); 4];

/// The corners of a rectangle from `(x0, y0)` to `(x1, y1)`, and of a hole of that shape.
fn of((x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> Corners {
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}
fn hole((x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> Corners {
    [(x0, y0), (x0, y1), (x1, y1), (x1, y0)]
}

/// An automatic area `id` in `thread`, bounded by `rings`.
fn area(id: &str, thread: &Thread, rings: &[&[(f64, f64)]]) -> Element {
    automatic(fill(id, rings, thread, &[]))
}

/// A picture 40 by 30 mm: a blue patch, and the `paper` round it, in that thread, drawn after it.
fn patch_on(thread: &Thread) -> Vec<Element> {
    vec![patch(), area("paper", thread, &[&of((0.0, 0.0), (40.0, 30.0)), &hole((5.0, 5.0), (35.0, 25.0))])]
}
fn patch() -> Element {
    area("patch", &BLUE, &[&of((5.0, 5.0), (35.0, 25.0))])
}

/// The shapes of `elements` that sew, by their names in order, and what is said of the background.
fn sewn(elements: Vec<Element>) -> (Vec<String>, Vec<String>) {
    let design = Design::new(unbased(elements), DesignSettings::default()).unwrap();
    let (out, said) = digitized(&design, &Budget::DEFAULT);
    let mut names: Vec<String> = out.iter().map(|element| element.id.as_str().split('#').next().unwrap().to_string()).collect();
    names.sort();
    names.dedup();
    (names, said.iter().filter(|said| said.code == Code::AutoBackground).map(ToString::to_string).collect())
}

/// The names of the shapes of `elements` that sew.
fn names(elements: Vec<Element>) -> Vec<String> {
    sewn(elements).0
}

/// `elements`, each with `key` set to `value`.
fn with(mut elements: Vec<Element>, key: &str, value: &str) -> Vec<Element> {
    for element in &mut elements {
        element.params.set(key, value);
    }
    elements
}

const LEFT_OUT: &str = "warning SC-W0906: This area is the plain paper round the picture, #ffffff, so it is left out as the picture's background.";

#[test]
fn req_auto_264_plain_paper_is_left_out_wherever_it_lies_in_the_paint_order() {
    let (names, said) = sewn(patch_on(&WHITE));
    assert_eq!((names, said), (vec!["patch".to_string()], vec![LEFT_OUT.to_string()]));
    // Cream and light grey are paper. A pale blue and a darker grey are the picture's.
    for (rgb, left) in [((248, 244, 234), true), ((238, 238, 238), true), ((200, 220, 255), false), ((200, 200, 200), false)] {
        let thread = Thread::new(Rgb::new(rgb.0, rgb.1, rgb.2));
        assert_eq!(!self::names(patch_on(&thread)).contains(&"paper".to_string()), left, "{rgb:?}");
    }
    // In several pieces it is all left out, the pieces at the sides that a shape cuts off too.
    let halves = vec![
        area("band", &RED, &[&of((18.0, 0.0), (22.0, 30.0))]),
        area("left", &WHITE, &[&of((0.0, 0.0), (18.0, 30.0))]),
        area("right", &WHITE, &[&of((22.0, 0.0), (40.0, 30.0))]),
    ];
    assert_eq!(self::names(halves), ["band"]);
}

#[test]
fn req_auto_264_paper_runs_along_more_than_half_of_the_sides_or_lies_in_2_corners() {
    // The picture lies away from the page's corner, so that its place doesn't count.
    let panel = |x: f64| {
        names(vec![area("rest", &BLUE, &[&of((10.0 + x, 20.0), (50.0, 50.0))]), area("panel", &WHITE, &[&of((10.0, 20.0), (10.0 + x, 50.0))])])
    };
    assert_eq!(panel(20.0), ["panel", "rest"], "a picture half white, half blue");
    assert_eq!(panel(21.0), ["rest"]);
    // The corners cut off a patch that fills the picture, `n` of them white and the others green.
    // Drawn before it, as a tracer draws the commonest colour first only where it is that.
    let corners = |n: usize, corner: [&[(f64, f64)]; 4], patch: &[(f64, f64)]| {
        let mut elements = Vec::new();
        for (at, corner) in corner.iter().enumerate() {
            let thread = if at < n { WHITE } else { RED };
            elements.insert(0, area(&format!("corner{at}"), &thread, &[corner]));
        }
        elements.push(area("patch", &BLUE, &[patch]));
        // With the corners the lowest shape's settings go, which the base layer goes by.
        names(with(elements, "auto_base_layer", "false")).len()
    };
    let cut = [
        &[(0.0, 0.0), (6.0, 0.0), (0.0, 6.0)][..],
        &[(40.0, 0.0), (40.0, 6.0), (34.0, 0.0)],
        &[(40.0, 30.0), (34.0, 30.0), (40.0, 24.0)],
        &[(0.0, 30.0), (0.0, 24.0), (6.0, 30.0)],
    ];
    let octagon = [(6.0, 0.0), (34.0, 0.0), (40.0, 6.0), (40.0, 24.0), (34.0, 30.0), (6.0, 30.0), (0.0, 24.0), (0.0, 6.0)];
    assert_eq!([0, 1, 2, 4].map(|n| corners(n, cut, &octagon)), [5, 5, 3, 1]);
    // Round a cross the corners run as far along the sides as inside.
    let (a, b, c, d) = (of((0.0, 0.0), (6.0, 6.0)), of((34.0, 0.0), (40.0, 6.0)), of((34.0, 24.0), (40.0, 30.0)), of((0.0, 24.0), (6.0, 30.0)));
    let cross = [
        (6.0, 0.0),
        (34.0, 0.0),
        (34.0, 6.0),
        (40.0, 6.0),
        (40.0, 24.0),
        (34.0, 24.0),
        (34.0, 30.0),
        (6.0, 30.0),
        (6.0, 24.0),
        (0.0, 24.0),
        (0.0, 6.0),
        (6.0, 6.0),
    ];
    assert_eq!(corners(2, [&a, &b, &c, &d], &cross), 3);
    // White shapes that reach in from the edge are drawn there.
    let (top, low) = (of((17.0, 0.0), (23.0, 8.0)), of((17.0, 22.0), (23.0, 30.0)));
    let between = [
        (0.0, 0.0),
        (17.0, 0.0),
        (17.0, 8.0),
        (23.0, 8.0),
        (23.0, 0.0),
        (40.0, 0.0),
        (40.0, 30.0),
        (23.0, 30.0),
        (23.0, 22.0),
        (17.0, 22.0),
        (17.0, 30.0),
        (0.0, 30.0),
    ];
    let drawn = vec![area("top", &WHITE, &[&top]), area("low", &WHITE, &[&low]), area("ground", &BLUE, &[&between])];
    assert_eq!(names(drawn), ["ground", "low", "top"]);
}

#[test]
fn req_auto_264_a_patch_of_the_papers_colour_with_corners_that_nothing_covers_is_sewn() {
    // A white patch, a notch of `notch` mm cut from one corner, with a blue drawing on it, drawn after it.
    let patch = |notch: f64| {
        let outline = [(notch, 0.0), (40.0, 0.0), (40.0, 30.0), (0.0, 30.0), (0.0, notch), (notch, notch)];
        names(vec![area("drawing", &BLUE, &[&of((15.0, 10.0), (25.0, 20.0))]), area("white", &WHITE, &[&outline, &hole((15.0, 10.0), (25.0, 20.0))])])
    };
    assert_eq!(patch(5.0), ["drawing", "white"]);
    // Inside the margin the notch is 1 mm² large, a speck that a tracer leaves out, and then a little more.
    assert_eq!(patch(1.5), ["drawing"]);
    assert_eq!(patch(1.6), ["drawing", "white"]);
}

#[test]
fn req_auto_264_a_picture_of_one_colour_and_a_shape_with_settings_of_its_own_are_sewn() {
    let white = |id: &str, rings: &[&[(f64, f64)]]| area(id, &WHITE, rings);
    let one = vec![
        white("drawing", &[&of((15.0, 10.0), (25.0, 20.0))]),
        white("round", &[&of((0.0, 0.0), (40.0, 30.0)), &hole((15.0, 10.0), (25.0, 20.0))]),
    ];
    assert_eq!(names(one), ["drawing", "round"]);
    // The paper's own settings keep it: the background is sewn, or something comes after it.
    for key in [IGNORE_BACKGROUND, "trim_after"] {
        let mut elements = patch_on(&WHITE);
        elements[1].params.set(key, if key == IGNORE_BACKGROUND { "false" } else { "true" });
        assert_eq!(names(elements), ["paper", "patch"], "{key}");
    }
    let mut elements = patch_on(&WHITE);
    elements[1].automatic = false;
    assert_eq!(names(elements), ["paper", "patch"]);
}

#[test]
fn req_auto_264_the_box_goes_round_what_the_shapes_cover_and_not_round_the_handles_of_their_curves() {
    // The patch's top is a curve that stays 0.5 mm inside the picture, with handles 1 mm outside it.
    let (a, b, c, d) = (p(5.0, 5.0), p(35.0, 5.0), p(35.0, 25.0), p(5.0, 25.0));
    let ring = |segments: Vec<Segment>| Subpath { start: a, segments, closed: true };
    let (there, back) = ((p(5.0, -1.0), p(35.0, -1.0)), (p(35.0, -1.0), p(5.0, -1.0)));
    let bent = |thread: &Thread| {
        let mut elements = patch_on(thread);
        let mut put = |element: usize, subpath: usize, ring: Subpath| {
            let Shape::Fill { path, .. } = &mut elements[element].shape else { panic!("a fill") };
            path.subpaths[subpath] = ring;
        };
        put(0, 0, ring(vec![Segment::Cubic(there.0, there.1, b), Segment::Line(c), Segment::Line(d)]));
        put(1, 1, ring(vec![Segment::Line(d), Segment::Line(c), Segment::Line(b), Segment::Cubic(back.0, back.1, a)]));
        elements
    };
    assert_eq!(names(bent(&WHITE)), ["patch"]);
    // The same of the background, the lowest shape (REQ-AUTO-009).
    let mut elements = bent(&WHITE);
    elements.reverse();
    let (names, said) = sewn(elements);
    assert_eq!(names, ["patch"]);
    assert!(said[0].contains("covers the whole design"), "{said:?}");
}

/// The paper round a letter at (10, 10), 10 mm across with strokes `stroke` mm wide, the letter in blue, and in its hole a white
/// area that fills `fills` of it; the paper lowest or not.
fn letter(stroke: f64, fills: f64, lowest: bool) -> Vec<Element> {
    let (from, to) = (10.0 + stroke, 20.0 - stroke);
    let paper = area("paper", &WHITE, &[&of((0.0, 0.0), (40.0, 30.0)), &hole((10.0, 10.0), (20.0, 20.0))]);
    let ring = area("ring", &BLUE, &[&of((10.0, 10.0), (20.0, 20.0)), &hole((from, from), (to, to))]);
    let inside = area("inside", &WHITE, &[&of((from, from), (from + (to - from) * fills, to))]);
    if lowest { vec![paper, ring, inside] } else { vec![inside, ring, paper] }
}

#[test]
fn req_auto_265_the_holes_of_letters_on_the_paper_are_left_out_with_it() {
    let hole =
        "warning SC-W0906: 1 area of the background's colour shows it through a hole of a shape on it, as inside an `o`, so it is left out too.";
    for lowest in [false, true] {
        let (names, said) = sewn(letter(2.0, 1.0, lowest));
        assert_eq!(names, ["ring"], "{lowest}");
        assert_eq!(said[usize::from(!lowest)], if lowest { said[0].clone() } else { hole.to_string() });
        assert!(said.contains(&hole.to_string()) && said.len() == 2, "{said:?}");
        // A tracer leaves slivers beside it, here of 0.7 and 0.9 mm²: 9 tenths of the hole are enough.
        assert_eq!([0.91, 0.88].map(|fills| self::names(letter(3.6, fills, lowest)).len()), [1, 2], "{lowest}");
    }
    // A ground of another colour sews, and what shows of it in the letter is a part of it (REQ-AUTO-266, REQ-AUTO-269).
    let mut elements = letter(2.0, 1.0, true);
    for at in [0, 2] {
        elements[at].thread = RED;
    }
    assert_eq!(names(elements), ["paper", "ring"]);
    // White larger than the hole, under the letter, is drawn there.
    let mut elements = letter(2.0, 1.0, false);
    elements[0] = area("inside", &WHITE, &[&of((11.0, 11.0), (19.0, 19.0))]);
    assert_eq!(names(elements), ["inside", "ring"]);
    // One in another colour is drawn there.
    let mut elements = letter(2.0, 1.0, false);
    elements[0].thread = RED;
    assert_eq!(names(elements), ["inside", "ring"]);
}

/// A blue shape `size` mm across on the paper, with holes `(from, to)` along its middle, each filled with white.
fn holed(size: f64, holes: &[(f64, f64)], tall: (f64, f64)) -> Vec<Element> {
    let (low, high) = (5.0, 5.0 + size);
    let rings: Vec<Corners> = holes.iter().map(|(from, to)| hole((5.0 + from, 5.0 + tall.0), (5.0 + to, 5.0 + tall.1))).collect();
    let mut shape: Vec<&[(f64, f64)]> = vec![];
    let outline = of((low, low), (high, high));
    shape.push(&outline);
    shape.extend(rings.iter().map(<[(f64, f64); 4]>::as_slice));
    let mut elements = vec![area("shape", &BLUE, &shape)];
    let side = size + 10.0;
    elements.push(area("paper", &WHITE, &[&of((0.0, 0.0), (side, side)), &hole((low, low), (high, high))]));
    for (n, (from, to)) in holes.iter().enumerate() {
        elements.push(area(&format!("white{n}"), &WHITE, &[&of((5.0 + from, 5.0 + tall.0), (5.0 + to, 5.0 + tall.1))]));
    }
    elements
}

#[test]
fn req_auto_265_a_hole_shows_the_paper_in_a_shape_no_wider_than_a_column_or_than_the_hole_with_2_holes_at_the_most() {
    // Rings with strokes 9 mm wide, wider than a satin column: the hole is as wide as the stroke is where it turns, or not.
    assert_eq!(names(holed(30.0, &[(9.0, 21.0)], (9.0, 21.0))), ["shape"]);
    assert_eq!(names(holed(28.0, &[(9.0, 18.0)], (9.0, 19.0))), ["shape", "white0"]);
    // A white square on a patch is drawn there, and on a small one is a hole.
    assert_eq!(names(holed(20.0, &[(8.0, 12.0)], (8.0, 12.0))), ["shape", "white0"]);
    assert_eq!(names(holed(10.0, &[(3.0, 7.0)], (3.0, 7.0))), ["shape"]);
    // A letter has 2 holes at the most.
    assert_eq!(names(holed(11.0, &[(2.0, 4.5), (6.5, 9.0)], (2.0, 9.0))), ["shape"]);
    assert_eq!(names(holed(14.0, &[(2.0, 4.0), (6.0, 8.0), (10.0, 12.0)], (2.0, 12.0))), ["shape", "white0", "white1", "white2"]);
    // A letter that doesn't touch the paper shows what it lies on: the patch.
    let on_patch = vec![
        area("patch", &RED, &[&of((3.0, 3.0), (37.0, 27.0)), &hole((10.0, 10.0), (20.0, 20.0))]),
        area("ring", &BLUE, &[&of((10.0, 10.0), (20.0, 20.0)), &hole((12.0, 12.0), (18.0, 18.0))]),
        area("inside", &WHITE, &[&of((12.0, 12.0), (18.0, 18.0))]),
        area("paper", &WHITE, &[&of((0.0, 0.0), (40.0, 30.0)), &hole((3.0, 3.0), (37.0, 27.0))]),
    ];
    assert_eq!(names(on_patch), ["inside", "patch", "ring"]);
}

/// A line of `letters` on white paper 130 by 40 mm, each its left side, its width and its white holes, in blue and 20 mm high. They are
/// far broader than a satin column, and what is in each hole is a shape of its own, `white` and 2 numbers.
fn line(letters: &[(f64, f64, &[Corners])], lowest: bool) -> Vec<Element> {
    let outer = of((0.0, 0.0), (130.0, 40.0));
    let cut: Vec<Corners> = letters.iter().map(|(x, wide, _)| hole((*x, 10.0), (x + wide, 30.0))).collect();
    let rings: Vec<&[(f64, f64)]> = std::iter::once(&outer[..]).chain(cut.iter().filter(|_| !lowest).map(|ring| &ring[..])).collect();
    let mut elements = vec![area("paper", &WHITE, &rings)];
    for (at, (x, wide, holes)) in letters.iter().enumerate() {
        let letter = of((*x, 10.0), (x + wide, 30.0));
        let rings: Vec<&[(f64, f64)]> = std::iter::once(&letter[..]).chain(holes.iter().map(|ring| &ring[..])).collect();
        elements.push(area(&format!("letter{at}"), &BLUE, &rings));
        for (n, [a, _, c, _]) in holes.iter().enumerate() {
            elements.push(area(&format!("white{at}.{n}"), &WHITE, &[&of(*a, *c)]));
        }
    }
    elements
}

/// Whether a white shape of `elements` sews.
fn white(elements: Vec<Element>) -> bool {
    names(elements).iter().any(|name| name.starts_with("white"))
}

#[test]
fn req_auto_289_the_hole_of_a_letter_too_broad_goes_with_the_other_letters_of_its_word() {
    // The first `closed` of `all` letters have a hole of 4 by 6 mm.
    let word = |closed: usize, all: usize, lowest: bool| {
        let holes: Vec<[Corners; 1]> = (0..all).map(|at| 24.0 * at as f64 + 5.0).map(|x| [hole((x + 8.0, 17.0), (x + 12.0, 23.0))]).collect();
        let letters: Vec<(f64, f64, &[Corners])> =
            holes.iter().enumerate().map(|(at, holes)| (24.0 * at as f64 + 5.0, 20.0, if at < closed { &holes[..] } else { &[] })).collect();
        line(&letters, lowest)
    };
    assert!(!white(word(1, 4, false)) && !white(word(1, 4, true)));
    assert_eq!(sewn(word(1, 4, false)).1.len(), 2, "the paper, and the area in the hole");
    // Half of the letters are too many, and 2 letters are no word.
    assert_eq!([word(1, 3, false), word(2, 5, false), word(2, 4, false), word(1, 2, false)].map(white), [false, false, true, true]);
    // The other letters are in its thread and stand by it.
    let mut others = word(1, 4, false);
    for letter in others.iter_mut().filter(|letter| ["letter2", "letter3"].contains(&letter.id.as_str())) {
        letter.thread = RED;
    }
    assert!(white(others));
    let far: [Corners; 1] = [hole((13.0, 17.0), (17.0, 23.0))];
    assert!(white(line(&[(5.0, 20.0, &far), (50.0, 20.0, &[]), (74.0, 20.0, &[]), (98.0, 20.0, &[])], false)));
}

#[test]
fn req_auto_289_letters_joined_have_more_holes_than_one_and_small_ones() {
    // 3 holes, each `wide` and 10 mm high, in a part of 44 mm, and 2 letters without one beside it.
    let script = |wide: f64| {
        let holes = [8.0, 22.0, 36.0].map(|x| hole((x, 15.0), (x + wide, 25.0)));
        line(&[(5.0, 44.0, &holes), (53.0, 20.0, &[]), (77.0, 20.0, &[])], false)
    };
    // They cover a quarter of the part at the most: 174 of 706 mm², and 177 of 703.
    assert_eq!([script(3.0), script(5.8), script(5.9)].map(white), [false, false, true]);
    // A drawing has another colour in it, or beside it within its box.
    let mut drawn = script(3.0);
    drawn.push(area("nose", &RED, &[&of((6.0, 11.0), (7.0, 12.0))]));
    assert!(white(drawn));
    let mut apart = script(3.0);
    apart.push(area("dot", &RED, &[&of((6.0, 2.0), (9.0, 5.0))]));
    assert!(!white(apart));
    // White round a dot is drawn, and the white in the other holes goes all the same.
    let mut dotted: Vec<Element> = script(3.0).into_iter().filter(|element| element.id.as_str() != "white0.0").collect();
    dotted.push(area("white0.0", &WHITE, &[&of((8.0, 15.0), (11.0, 25.0)), &hole((9.0, 19.0), (10.0, 21.0))]));
    dotted.push(area("dot", &BLUE, &[&of((9.0, 19.0), (10.0, 21.0))]));
    let left: Vec<String> = names(dotted).into_iter().filter(|name| name.starts_with("white")).collect();
    assert_eq!(left, ["white0.0"]);
}

/// Joined script on white paper: `strokes` upright ones 20 mm high and `wide`, `pitch` apart, joined at their foot. The first 4 are joined
/// at their head too, round 3 white holes.
fn joined(strokes: usize, pitch: f64, wide: f64) -> Vec<Element> {
    let (left, head, foot) = (10.0, 10.0, 30.0);
    let at = |stroke: usize| left + pitch * stroke as f64;
    let mut outline = vec![(left, head)];
    for stroke in 3..strokes - 1 {
        outline.extend([(at(stroke) + wide, head), (at(stroke) + wide, foot - wide), (at(stroke + 1), foot - wide), (at(stroke + 1), head)]);
    }
    let right = at(strokes - 1) + wide;
    outline.extend([(right, head), (right, foot), (left, foot)]);
    let inside = |stroke: usize| ((at(stroke) + wide, head + wide), (at(stroke + 1), foot - wide));
    let holes = [0, 1, 2].map(|stroke| hole(inside(stroke).0, inside(stroke).1));
    let rings: Vec<&[(f64, f64)]> = std::iter::once(&outline[..]).chain(holes.iter().map(|ring| &ring[..])).collect();
    let mut elements = vec![area("paper", &WHITE, &[&of((0.0, 0.0), (right + 10.0, 40.0))]), area("word", &BLUE, &rings)];
    elements.extend([0, 1, 2].map(|stroke| area(&format!("white{stroke}"), &WHITE, &[&of(inside(stroke).0, inside(stroke).1)])));
    elements
}

#[test]
fn req_auto_285_the_holes_of_a_word_in_joined_script_show_the_paper() {
    assert!(!white(joined(8, 6.0, 2.0)));
    // The holes cover 6 tenths of what the strokes do at the most: 55 % in 7 strokes, and 63 % in 6.
    assert_eq!([7, 6].map(|strokes| white(joined(strokes, 6.0, 2.0))), [false, true]);
    // It is a quarter longer than high or more: 25.3 mm for 20, and 24.6.
    assert_eq!([3.4, 3.3].map(|pitch| white(joined(8, pitch, 1.5))), [false, true]);
    // Its strokes are an eighth of its height wide at the most: 2.46 mm on average, and 2.57.
    assert_eq!([2.4, 2.5].map(|wide| white(joined(8, 6.0, wide))), [false, true]);
    // A drawing has another colour in its box.
    let mut drawn = joined(8, 6.0, 2.0);
    drawn.push(area("nose", &RED, &[&of((10.5, 28.5), (11.5, 29.5))]));
    assert!(white(drawn));
}

/// A seal: the paper, a blue outline 3 mm wide on it, white in the outline, and on that white a red letter with white in its hole.
fn seal() -> Vec<Element> {
    vec![
        area("paper", &WHITE, &[&of((0.0, 0.0), (50.0, 40.0)), &hole((4.0, 4.0), (46.0, 36.0))]),
        area("outline", &BLUE, &[&of((4.0, 4.0), (46.0, 36.0)), &hole((7.0, 7.0), (43.0, 33.0))]),
        area("hole", &WHITE, &[&of((22.0, 17.0), (28.0, 23.0))]),
        area("letter", &RED, &[&of((20.0, 15.0), (30.0, 25.0)), &hole((22.0, 17.0), (28.0, 23.0))]),
        area("white", &WHITE, &[&of((7.0, 7.0), (43.0, 33.0)), &hole((20.0, 15.0), (30.0, 25.0))]),
    ]
}

/// The area in square millimetres that `id` sews of `elements`, in all its pieces.
fn area_of(elements: Vec<Element>, id: &str) -> f64 {
    let design = Design::new(unbased(elements), DesignSettings::default()).unwrap();
    let (out, _) = digitized(&design, &Budget::DEFAULT);
    let pieces: Vec<f64> = (out.iter().filter(|element| element.id.as_str().split('#').next() == Some(id)))
        .map(|element| {
            let Shape::Fill { path, rule, .. } = &element.shape else { panic!("a piece of `{id}` is no fill") };
            region::build(path, *rule, &mut Budget::DEFAULT.meter()).unwrap().region.area()
        })
        .collect();
    assert!(!pieces.is_empty(), "no `{id}`");
    pieces.iter().sum()
}

#[test]
fn req_auto_266_white_that_an_outline_encloses_is_sewn_and_shows_in_the_holes_of_letters_on_it() {
    // The paper is left out, lowest here. The white sews whole under the letter, as wide as it is but for the overlap cut away.
    assert_eq!(names(seal()), ["letter", "outline", "white"]);
    // It reaches 1 mm under the letter's strokes, 2 mm wide, from either side: it sews the hole too, in one area.
    let (whole, sewn) = (36.0 * 26.0, area_of(seal(), "white"));
    assert!(sewn > whole - 1.0, "{sewn} of {whole}");
    // The paper last, and so not the background, all the same.
    let mut last = seal();
    last.rotate_left(1);
    assert_eq!(names(last), ["letter", "outline", "white"]);
}

#[test]
fn req_auto_264_white_drawn_on_a_patch_sews_without_the_paper_that_is_one_shape_with_it() {
    let white = area("white", &WHITE, &[&of((0.0, 0.0), (40.0, 30.0)), &hole((5.0, 5.0), (35.0, 25.0)), &of((15.0, 10.0), (25.0, 20.0))]);
    let sewn = area_of(vec![patch(), white], "white");
    assert!((90.0..150.0).contains(&sewn), "{sewn} mm² for a square of 100, with 600 of paper round the patch");
}

#[test]
fn req_auto_266_a_hole_shows_a_ground_of_its_own_colour_that_holds_its_letter() {
    // A green ground in place of the white, on no paper.
    let on_ground = |ground: &Thread, hole: &Thread| {
        let mut elements = seal();
        elements[4].thread = ground.clone();
        elements[2].thread = hole.clone();
        names(elements)
    };
    let green = Thread::new(Rgb::new(0, 160, 0));
    assert_eq!(on_ground(&green, &green), ["letter", "outline", "white"]);
    assert_eq!(on_ground(&green, &BLUE), ["hole", "letter", "outline", "white"]);
    // With a green patch between the white and the letter, the letter's hole isn't the white's.
    let mut between = seal();
    between.insert(4, area("patch", &green, &[&of((15.0, 10.0), (35.0, 30.0)), &hole((20.0, 15.0), (30.0, 25.0))]));
    between[5] = area("white", &WHITE, &[&of((7.0, 7.0), (43.0, 33.0)), &hole((15.0, 10.0), (35.0, 30.0))]);
    assert_eq!(names(between), ["hole", "letter", "outline", "patch", "white"]);
    // Beside a ground, and not on it, the letter's hole is a shape of its own.
    let beside = vec![
        area("ground", &RED, &[&of((0.0, 0.0), (20.0, 30.0)), &hole((2.0, 2.0), (6.0, 6.0))]),
        area("dot", &BLUE, &[&of((2.0, 2.0), (6.0, 6.0))]),
        area("letter", &BLUE, &[&of((20.0, 0.0), (30.0, 10.0)), &hole((22.0, 2.0), (28.0, 8.0))]),
        area("hole", &RED, &[&of((22.0, 2.0), (28.0, 8.0))]),
    ];
    assert_eq!(names(beside), ["dot", "ground", "hole", "letter"]);
}

/// A circle round (10, 10), its corners as an outline's or as a hole's.
fn round(radius: f64, hole: bool) -> Vec<(f64, f64)> {
    let mut ring: Vec<(f64, f64)> = (0..24)
        .map(|at| std::f64::consts::TAU * f64::from(at) / 24.0)
        .map(|turn| (10.0 + radius * math::cos(turn), 10.0 + radius * math::sin(turn)))
        .collect();
    if hole {
        ring.reverse();
    }
    ring
}

#[test]
fn req_auto_266_a_letter_sews_on_the_ground_that_its_hole_shows() {
    // A bold `o` 4 mm high, whose hole would be closed under what fills it, as a broad shape's is: it would sew first, and its
    // ground over its rim.
    let elements = vec![
        area("letter", &RED, &[&round(2.0, false), &round(0.8, true)]),
        area("hole", &WHITE, &[&round(0.8, false)]),
        area("ground", &WHITE, &[&of((0.0, 0.0), (30.0, 20.0)), &round(2.0, true)]),
        area("beside", &BLUE, &[&of((30.0, 0.0), (60.0, 20.0))]),
    ];
    let design = Design::new(unbased(elements), DesignSettings::default()).unwrap();
    let (out, _) = digitized(&design, &Budget::DEFAULT);
    let order: Vec<&str> = out.iter().map(|element| element.id.as_str().split('#').next().unwrap()).filter(|id| *id != "beside").collect();
    let (letter, ground) = (order.iter().position(|id| *id == "letter"), order.iter().rposition(|id| *id == "ground"));
    assert!(ground.is_some() && ground < letter && !order.contains(&"hole"), "{order:?}");
}

#[test]
fn req_auto_266_the_ground_in_a_frame_is_a_shape_of_its_own() {
    // A blue ring on green with green in it, 3 mm wide round a room `high` mm high: a letter, and from 15 mm on a frame.
    let green = Thread::new(Rgb::new(0, 160, 0));
    let ring = |high: f64| {
        let (inner, outer) = ((23.0, 10.0 + high), (26.0, 13.0 + high));
        names(vec![
            area("ring", &BLUE, &[&of((4.0, 7.0), outer), &hole((7.0, 10.0), inner)]),
            area("inside", &green, &[&of((7.0, 10.0), inner)]),
            area("ground", &green, &[&of((0.0, 0.0), (40.0, 40.0)), &hole((4.0, 7.0), outer)]),
        ])
    };
    assert_eq!(ring(14.9), ["ground", "ring"]);
    assert_eq!(ring(15.0), ["ground", "inside", "ring"]);
}

const CREAM: Thread = Thread::new(Rgb::new(248, 244, 233));

/// A blue patch on `paper`, 40 by 30 mm, with a strip in the thread `strip` along its top, `size` mm long and wide, between the paper and the patch; the paper lowest or not.
fn rimmed(paper: &Thread, strip: &Thread, (long, wide): (f64, f64), lowest: bool) -> Vec<Element> {
    let (top, end) = (8.0 - wide, 8.0 + long);
    let outline = [(5.0, 8.0), (5.0, 25.0), (35.0, 25.0), (35.0, 8.0), (end, 8.0), (end, top), (8.0, top), (8.0, 8.0)];
    let mut elements = vec![
        area("patch", &BLUE, &[&of((5.0, 8.0), (35.0, 25.0))]),
        area("strip", strip, &[&of((8.0, top), (end, 8.0))]),
        area("paper", paper, &[&of((0.0, 0.0), (40.0, 30.0)), &outline]),
    ];
    if lowest {
        elements.rotate_right(1);
    }
    elements
}

#[test]
fn req_auto_268_a_thin_rim_of_nearly_the_papers_colour_round_the_drawing_is_left_out_with_the_paper() {
    let rim = "warning SC-W0906: 1 thin rim of nearly the background's colour, as a JPEG file leaves round a shape, is left out with it.";
    for lowest in [false, true] {
        let (names, said) = sewn(rimmed(&CREAM, &WHITE, (24.0, 0.4), lowest));
        assert_eq!(names, ["patch"], "{lowest}");
        assert!(said.contains(&rim.to_string()) && said.len() == 2, "{said:?}");
        // Wider than 0.6 mm on average, twice its area over its edges, it is drawn: 0.615 mm wide is that along 24 mm. One of 3 by 0.75 mm is 0.6 to the digit.
        assert_eq!([0.61, 0.62].map(|wide| self::names(rimmed(&CREAM, &WHITE, (24.0, wide), lowest)).len()), [1, 2], "{lowest}");
        assert_eq!(self::names(rimmed(&CREAM, &WHITE, (3.0, 0.75), lowest)), ["patch"], "{lowest}");
        // So is one in a colour of its own. A pale blue lies 8.9 from white, and farther from cream. A grey of 84 is no paper's.
        let (pale, grey) = (Thread::new(Rgb::new(225, 227, 242)), Thread::new(Rgb::new(209, 209, 209)));
        assert_eq!([&WHITE, &CREAM].map(|paper| self::names(rimmed(paper, &pale, (24.0, 0.4), lowest)).len()), [1, 2], "{lowest}");
        assert_eq!(self::names(rimmed(&WHITE, &grey, (24.0, 0.4), lowest)), ["patch", "strip"]);
        // Nor is a shade that paper can't have, though it lies as near to a light grey one.
        let [light, darker] = [221, 205].map(|level| Thread::new(Rgb::new(level, level, level)));
        assert_eq!(self::names(rimmed(&light, &darker, (24.0, 0.4), lowest)), ["patch", "strip"], "{lowest}");
        // Only the lowest shape is left out where that is asked.
        let kept = self::names(with(rimmed(&CREAM, &WHITE, (24.0, 0.4), lowest), PAPER, PAPER_LOWEST));
        assert!(kept.contains(&"strip".to_string()), "{kept:?}");
    }
}

#[test]
fn req_auto_268_a_white_line_on_cream_paper_and_one_inside_the_drawing_are_sewn() {
    // On the paper it has the paper on both sides.
    let line = |at: f64| (of((8.0, at), (32.0, at + 0.4)), hole((8.0, at), (32.0, at + 0.4)));
    let (on, off) = line(27.0);
    let paper = |holes: &[&[(f64, f64)]]| area("paper", &CREAM, &[&[&of((0.0, 0.0), (40.0, 30.0))[..]], holes].concat());
    let patch = hole((5.0, 8.0), (35.0, 25.0));
    let mut elements = vec![area("patch", &BLUE, &[&of((5.0, 8.0), (35.0, 25.0))]), area("line", &WHITE, &[&on]), paper(&[&patch, &off])];
    assert_eq!(names(elements.clone()), ["line", "patch"]);
    // In the patch it has it on none.
    let (on, off) = line(15.0);
    elements[0] = area("patch", &BLUE, &[&of((5.0, 8.0), (35.0, 25.0)), &off]);
    elements[1] = area("line", &WHITE, &[&on]);
    elements[2] = paper(&[&patch]);
    assert_eq!(names(elements), ["line", "patch"]);
}

#[test]
fn req_auto_268_a_rim_in_the_hole_of_a_letter_goes_with_the_paper_there() {
    // A letter on cream paper, its hole cream but for a white strip along one side. 2 rims, one of them round the letter.
    let elements = vec![
        area("ring", &BLUE, &[&of((10.0, 10.0), (20.0, 20.0)), &hole((12.0, 12.0), (18.0, 18.0))]),
        area("inside", &CREAM, &[&of((12.0, 12.4), (18.0, 18.0))]),
        area("within", &WHITE, &[&of((12.0, 12.0), (18.0, 12.4))]),
        area("outside", &WHITE, &[&of((10.0, 9.6), (20.0, 10.0))]),
        area("paper", &CREAM, &[&of((0.0, 0.0), (40.0, 30.0)), &hole((10.0, 9.6), (20.0, 20.0))]),
    ];
    // Asked for only as the lowest shape, the paper goes with the cream in the hole, and the rims stay.
    let mut lowest = elements.clone();
    lowest.rotate_right(1);
    assert_eq!(names(with(lowest, PAPER, PAPER_LOWEST)), ["outside", "ring", "within"]);
    let (names, said) = sewn(elements);
    assert_eq!(names, ["ring"]);
    let rims = "warning SC-W0906: 2 thin rims of nearly the background's colour, as a JPEG file leaves round a shape, are left out with it.";
    assert!(said.contains(&rims.to_string()), "{said:?}");
}

#[test]
fn req_auto_267_the_setting_leaves_out_what_outlines_enclose_as_well_or_only_the_lowest_shape() {
    assert_eq!(names(with(seal(), PAPER, "around")), names(seal()));
    assert_eq!(names(with(seal(), PAPER, PAPER_INSIDE)), ["letter", "outline"]);
    // And so on inwards, in whatever order the shapes lie.
    let mut inwards = seal();
    inwards.reverse();
    assert_eq!(names(with(inwards, PAPER, PAPER_INSIDE)), ["letter", "outline"]);
    // A white ring no wider than a satin column is drawn, inside a border as on a patch.
    let ringed = |inner: f64| {
        let (from, to) = ((4.0 + inner, 4.0 + inner), (46.0 - inner, 36.0 - inner));
        let elements = vec![
            area("paper", &WHITE, &[&of((0.0, 0.0), (50.0, 40.0)), &hole((2.0, 2.0), (48.0, 38.0))]),
            area("border", &BLUE, &[&of((2.0, 2.0), (48.0, 38.0)), &hole((4.0, 4.0), (46.0, 36.0))]),
            area("white", &WHITE, &[&of((4.0, 4.0), (46.0, 36.0)), &hole(from, to)]),
            area("patch", &RED, &[&of(from, to)]),
        ];
        names(with(elements, PAPER, PAPER_INSIDE)).contains(&"white".to_string())
    };
    assert_eq!([ringed(3.0), ringed(9.0)], [true, false]);
    // Only the lowest shape: of a picture cut out of its paper already, white at its edge is drawn.
    assert_eq!(names(with(patch_on(&WHITE), PAPER, PAPER_LOWEST)), ["paper", "patch"]);
    let mut lowest = patch_on(&WHITE);
    lowest.reverse();
    assert_eq!(names(with(lowest, PAPER, PAPER_LOWEST)), ["patch"]);
}

#[test]
fn req_auto_264_a_search_that_needs_more_work_than_the_budget_has_leaves_the_paper_in_and_says_so() {
    let design = Design::new(unbased(patch_on(&WHITE)), DesignSettings::default()).unwrap();
    let said = |work: u64| -> Vec<String> {
        let (_, said) = digitized(&design, &Budget { max_work: work, ..Budget::DEFAULT });
        said.iter().filter(|said| said.code == Code::AutoBackground).map(ToString::to_string).collect()
    };
    let (mut low, mut high) = (0, 1 << 24);
    assert_eq!(said(high), [LEFT_OUT]);
    while high - low > 1 {
        let middle = u64::midpoint(low, high);
        if said(middle) == [LEFT_OUT] { high = middle } else { low = middle }
    }
    let least = format!("warning SC-W0906: Finding the picture's plain paper needed more than the work budget of {low} units, so none is left out.");
    assert_eq!(said(low), [least]);
    // White as the lowest shape may be the background. With a budget too small to say so, no paper is looked for.
    let mut lowest = patch_on(&WHITE);
    lowest.reverse();
    let lowest = Design::new(unbased(lowest), DesignSettings::default()).unwrap();
    let unknown = |work: u64| -> Vec<String> {
        let (_, said) = digitized(&lowest, &Budget { max_work: work, ..Budget::DEFAULT });
        said.iter().filter(|said| said.code == Code::AutoBackground).map(ToString::to_string).collect()
    };
    let unknown = (1..1000).map(unknown).find(|said| said.iter().any(|said| said.contains("whether this area"))).unwrap();
    assert!(unknown.len() == 1 && !unknown[0].contains("plain paper"), "{unknown:?}");
}

#[test]
fn req_auto_264_a_design_without_a_colour_of_papers_or_one_that_2_areas_have_costs_no_search() {
    // The lowest shape is blue, so it is no paper, and no shape lies round the picture. The budget is too small for any search.
    let said = |third: &Thread| {
        let mut elements =
            vec![patch(), area("red", &RED, &[&of((10.0, 10.0), (20.0, 20.0))]), area("third", third, &[&of((22.0, 10.0), (30.0, 20.0))])];
        elements[0].params.set(IGNORE_BACKGROUND, "false");
        let design = Design::new(unbased(elements), DesignSettings::default()).unwrap();
        let (_, said) = digitized(&design, &Budget { max_work: 5, ..Budget::DEFAULT });
        said.iter().filter(|said| said.code == Code::AutoBackground).count()
    };
    assert_eq!([&Thread::new(Rgb::new(0, 160, 0)), &RED, &WHITE].map(said), [0, 1, 1]);
    // Of 2 colours side by side, one that reaches past the middle may be a ground, and is looked at (REQ-AUTO-269).
    let halves = |at: f64| {
        let halves = vec![area("left", &BLUE, &[&of((0.0, 0.0), (at, 30.0))]), area("right", &RED, &[&of((at, 0.0), (40.0, 30.0))])];
        let design = Design::new(unbased(halves), DesignSettings::default()).unwrap();
        let (_, said) = digitized(&design, &Budget { max_work: 5, ..Budget::DEFAULT });
        said.iter().filter(|said| said.code == Code::AutoBackground).count()
    };
    assert_eq!([20.0, 21.0].map(halves), [0, 1]);
}

#[test]
fn req_auto_264_a_plan_is_compared_with_the_picture_without_its_paper() {
    // `as_merged` looks at the shapes that sew: the design it gives has the paper still, and no line merged into it.
    let design = Design::new(unbased(patch_on(&WHITE)), DesignSettings::default()).unwrap();
    assert_eq!(as_merged(&design, &Budget::DEFAULT).unwrap(), design);
}

/// What is said of the ground of `elements` in a colour that paper can't have, with how to leave it out.
fn grounds(elements: Vec<Element>) -> Vec<(String, String, String)> {
    let design = Design::new(unbased(elements), DesignSettings::default()).unwrap();
    let (_, said) = digitized(&design, &Budget::DEFAULT);
    let of = |said: &Diagnostic| (said.element.as_ref().unwrap().to_string(), said.to_string(), said.fix.as_ref().unwrap().describe());
    said.iter().filter(|said| said.code == Code::AutoGround).map(of).collect()
}

/// `elements` with a ground of any colour left out, and no base layer, which goes by the setting of the lowest shape that is left.
fn left_out(elements: Vec<Element>) -> Vec<Element> {
    with(with(elements, PAPER, PAPER_ANY), "auto_base_layer", "false")
}

const BLACK: Thread = Thread::new(Rgb::new(0, 0, 0));

/// White on black, 40 by 30 mm: a ring and a black window in it, on the ground, which lies lowest or last. In the ring, a letter.
fn on_black(lowest: bool) -> Vec<Element> {
    let mut elements = vec![
        area("ground", &BLACK, &[&of((0.0, 0.0), (40.0, 30.0)), &hole((5.0, 5.0), (35.0, 25.0))]),
        area("ring", &WHITE, &[&of((5.0, 5.0), (35.0, 25.0)), &hole((8.0, 8.0), (32.0, 22.0))]),
        area("window", &BLACK, &[&of((8.0, 8.0), (32.0, 22.0)), &hole((15.0, 12.0), (19.0, 18.0))]),
        area("letter", &WHITE, &[&of((15.0, 12.0), (19.0, 18.0))]),
    ];
    if !lowest {
        elements.rotate_left(1);
    }
    elements
}

#[test]
fn diag_sc_i0933_a_ground_in_a_colour_that_paper_cannot_have_sews_and_is_named() {
    let told = (
        "ground".to_string(),
        "info SC-I0933: This area is the ground of the picture, #000000, and it sews.".to_string(),
        "On cloth of that colour, leave it out: set `auto_paper` to `any` (`stitch plan --set auto_paper=any`).".to_string(),
    );
    for lowest in [true, false] {
        assert_eq!(sewn(on_black(lowest)), (["ground", "letter", "ring", "window"].map(String::from).to_vec(), Vec::new()));
        assert_eq!(grounds(on_black(lowest)), std::slice::from_ref(&told), "{lowest}");
    }
    assert_eq!(Code::AutoGround.id(), "SC-I0933");
}

#[test]
fn req_auto_269_any_leaves_out_a_ground_of_any_colour_and_what_shows_it() {
    let out = "warning SC-W0906: This area is the ground of the picture, #000000, so it is left out as the picture's background.";
    let window =
        "warning SC-W0906: 1 area of the background's colour shows it through a hole of a shape on it, as inside an `o`, so it is left out too.";
    for lowest in [true, false] {
        let any = left_out(on_black(lowest));
        assert_eq!(sewn(any.clone()), (vec!["letter".to_string(), "ring".to_string()], vec![out.to_string(), window.to_string()]), "{lowest}");
        assert!(grounds(any).is_empty());
    }
    let design = Design::new(unbased(with(on_black(true), PAPER, PAPER_ANY)), DesignSettings::default()).unwrap();
    let (_, said) = digitized(&design, &Budget::DEFAULT);
    let fix = said.iter().find(|said| said.code == Code::AutoBackground).unwrap().fix.as_ref().unwrap().describe();
    assert_eq!(fix, "To sew it, leave `auto_paper` as it is, without `any`.");
    // In a style that sews the background it is left out as well.
    assert_eq!(names(with(left_out(on_black(true)), IGNORE_BACKGROUND, "false")), ["letter", "ring"]);
    // Stacked, the ground lies whole under the picture and shows in the ring. It is gone there too.
    let stacked = vec![
        area("ground", &BLACK, &[&of((0.0, 0.0), (40.0, 30.0))]),
        area("ring", &WHITE, &[&of((5.0, 5.0), (35.0, 25.0)), &hole((8.0, 8.0), (32.0, 22.0))]),
    ];
    assert_eq!(names(left_out(stacked)), ["ring"]);
    // A ring of the ground's colour goes though it is no wider than a satin column, and one of white paper's.
    for (thread, ring) in [(&BLACK, &WHITE), (&WHITE, &BLUE)] {
        let elements = vec![
            area("ground", thread, &[&of((-8.0, -8.0), (58.0, 48.0)), &hole((2.0, 2.0), (48.0, 38.0))]),
            area("ring", ring, &[&of((2.0, 2.0), (48.0, 38.0)), &hole((4.0, 4.0), (46.0, 36.0))]),
            area("strip", thread, &[&of((4.0, 4.0), (46.0, 36.0)), &hole((7.0, 7.0), (43.0, 33.0))]),
            area("patch", &RED, &[&of((7.0, 7.0), (43.0, 33.0))]),
        ];
        assert_eq!(names(left_out(elements)), ["patch", "ring"]);
    }
    // Of the seal's white paper it leaves out what `inside` does.
    for paper in [seal(), patch_on(&WHITE)] {
        assert_eq!(names(with(paper.clone(), PAPER, PAPER_ANY)), names(with(paper, PAPER, PAPER_INSIDE)));
    }
    let mut lowest = seal();
    lowest.rotate_right(1);
    assert_eq!(names(with(lowest.clone(), PAPER, PAPER_ANY)), names(with(lowest, PAPER, PAPER_INSIDE)));
}

#[test]
fn req_auto_269_a_border_a_half_and_a_picture_with_its_paper_have_no_coloured_ground() {
    // A border drawn to the picture's edge, as wide as the widest satin column and a little wider.
    let bordered = |wide: f64| {
        let (from, to) = ((wide, wide), (60.0 - wide, 50.0 - wide));
        vec![area("border", &BLACK, &[&of((0.0, 0.0), (60.0, 50.0)), &hole(from, to)]), area("panel", &RED, &[&of(from, to)])]
    };
    assert_eq!([7.0, 7.1].map(|wide| grounds(bordered(wide)).len()), [0, 1]);
    assert_eq!([7.0, 7.1].map(|wide| names(left_out(bordered(wide))).len()), [2, 1]);
    // A black ground with a red line round the picture, 3 mm from its edge: what the line encloses is wider.
    let lined = vec![
        area("rim", &BLACK, &[&of((0.0, 0.0), (60.0, 50.0)), &hole((3.0, 3.0), (57.0, 47.0))]),
        area("line", &RED, &[&of((3.0, 3.0), (57.0, 47.0)), &hole((5.0, 5.0), (55.0, 45.0))]),
        area("panel", &BLACK, &[&of((5.0, 5.0), (55.0, 45.0))]),
    ];
    assert_eq!(grounds(lined.clone()).len(), 1);
    assert_eq!(names(left_out(lined)), ["line"]);
    // 2 colours side by side: neither runs along more than half of the sides.
    let halves = |at: f64| vec![area("left", &BLUE, &[&of((0.0, 0.0), (at, 30.0))]), area("right", &RED, &[&of((at, 0.0), (40.0, 30.0))])];
    assert_eq!([20.0, 21.0].map(|at| grounds(halves(at)).len()), [0, 1]);
    // A patch on its paper has none, nor a picture cut out of it, whose paper is looked for only as the lowest shape.
    assert!(grounds(patch_on(&WHITE)).is_empty());
    assert!(grounds(with(on_black(true), PAPER, PAPER_LOWEST)).is_empty());
    assert!(grounds(with(on_black(true), IGNORE_BACKGROUND, "false")).is_empty());
}

#[test]
fn req_auto_269_thin_rims_of_nearly_the_grounds_colour_go_with_it() {
    // A strip 0.4 mm wide between a letter and its black ground, a shade from black, as a JPEG file leaves it, or in red.
    let rimmed = |rim: &Thread| {
        let elements = vec![
            area("ground", &BLACK, &[&of((0.0, 0.0), (40.0, 30.0)), &hole((10.0, 9.6), (30.0, 20.0))]),
            area("rim", rim, &[&of((10.0, 9.6), (30.0, 10.0))]),
            area("letter", &WHITE, &[&of((10.0, 10.0), (30.0, 20.0))]),
        ];
        names(left_out(elements))
    };
    assert_eq!(rimmed(&Thread::new(Rgb::new(12, 12, 12))), ["letter"]);
    assert_eq!(rimmed(&RED), ["letter", "rim"]);
}
