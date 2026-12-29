//! Unit tests of the small letters drawn with a line round them, on their bounds.

use super::*;

/// `ring` the other way round, as a hole.
fn hole(ring: Ring) -> Ring {
    ring.into_iter().rev().collect()
}

/// The area `id` of `rings` in `rgb`, of a drawing in flat colours: its thin parts stay as drawn, as in the logo style.
fn flat(id: &str, rgb: Rgb, rings: &[Ring]) -> Element {
    let mut element = area(id, rgb, rings);
    element.params.set("auto_fill_uneven", "false");
    element
}

/// The letter `at`, a bar `w` by `h` mm of `inside` with a line of `line` as wide as `t` round it; 2 mm from one letter to the next.
fn lined(at: usize, (inside, line): (Rgb, Rgb), (w, h): (f64, f64), t: f64) -> Vec<Element> {
    let x = 2.0 * at as f64;
    let round = [rect((x - t, -t), (w + 2.0 * t, h + 2.0 * t)), hole(rect((x, 0.0), (w, h)))];
    vec![flat(&format!("{at}line"), line, &round), flat(&format!("{at}"), inside, &[rect((x, 0.0), (w, h))])]
}

/// 3 blue letters with a dark line round them.
fn dark_lined(size: (f64, f64), t: f64) -> Vec<Element> {
    (0..3).flat_map(|at| lined(at, (BLUE, DARK), size, t)).collect()
}

/// The colour that the 3 letters of `size` with a line as wide as `t` sew in, with their line in dark or without it in blue.
fn sews_in(size: (f64, f64), t: f64) -> &'static str {
    match told(dark_lined(size, t)) {
        told if told == "as drawn" => "both",
        told if told.contains("dark") => "dark",
        _ => "blue",
    }
}

/// An area `id` of `rgb` from -4 to 16 mm across and -4 to 7 mm down, without the 3 letters of `size` and their lines as wide as `t`.
fn round(id: &str, rgb: Rgb, (w, h): (f64, f64), t: f64) -> Element {
    let holes = (0..3).map(|at| hole(rect((2.0 * at as f64 - t, -t), (w + 2.0 * t, h + 2.0 * t))));
    let rings: Vec<Ring> = std::iter::once(rect((-4.0, -4.0), (20.0, 11.0))).chain(holes).collect();
    area(id, rgb, &rings)
}

const SIZE: (f64, f64) = (0.5, 3.0);

#[test]
fn the_line_round_a_small_letter_goes_to_the_ground() {
    // On bare cloth nothing is left of it.
    assert_eq!(told(dark_lined(SIZE, 0.2)), "0 blue 150, 1 blue 150, 2 blue 150");
    // An area under the letters has it: 220 mm² but for the 3 letters of 1.5.
    let mut elements = dark_lined(SIZE, 0.2);
    elements.insert(0, round("ground", GREY, SIZE, 0.2));
    assert_eq!(told(elements), "ground grey 21550, 0 blue 150, 1 blue 150, 2 blue 150");
}

#[test]
fn a_ground_that_a_person_set_keeps_the_line_in_the_letter() {
    let mut elements = dark_lined(SIZE, 0.2);
    elements.insert(0, Element { automatic: false, ..round("ground", GREY, SIZE, 0.2) });
    // 0.9 by 3.4 mm each.
    assert_eq!(told(elements), "ground grey 21082, 0line dark 306, 1line dark 306, 2line dark 306");
}

#[test]
fn ground_that_shows_through_a_letter_is_one_with_the_ground_round_it() {
    // Letters 1.5 mm wide with a hole of 0.5 by 2 mm, with a line inside it too; what is left of the hole is a shape of the ground's
    // colour, 0.2 mm wide.
    let word = |inside: Rgb, line: Rgb, on: Rgb| {
        let letters = (0..3).flat_map(|at| {
            let x = 3.0 * at as f64;
            let ring = |by: f64| rect((x - by, -by), (1.5 + 2.0 * by, 3.0 + 2.0 * by));
            let inner = |by: f64| rect((x + 0.5 + by, 0.5 + by), (0.5 - 2.0 * by, 2.0 - 2.0 * by));
            [
                flat(&format!("{at}line"), line, &[ring(0.2), hole(ring(0.0))]),
                flat(&format!("{at}inner"), line, &[inner(0.0), hole(inner(0.15))]),
                flat(&format!("{at}"), inside, &[ring(0.0), hole(inner(0.0))]),
                flat(&format!("{at}hole"), on, &[inner(0.15)]),
            ]
        });
        let holes = (0..3).map(|at| hole(rect((3.0 * at as f64 - 0.2, -0.2), (1.9, 3.4))));
        let rings: Vec<Ring> = std::iter::once(rect((-4.0, -4.0), (20.0, 11.0))).chain(holes).collect();
        std::iter::once(area("ground", on, &rings)).chain(letters).collect::<Vec<_>>()
    };
    // 220 mm² but for 3 letters of 3.5.
    assert_eq!(told(word(BLUE, DARK, GREY)), "ground grey 20950, 0 blue 350, 1 blue 350, 2 blue 350");
    // White letters with a pale line on a dark ground, which only a thin hole shows inside them: they aren't taken for letters on white cloth.
    let (white, pale) = (Rgb::new(250, 250, 250), Rgb::new(149, 169, 199));
    let left = left(word(white, pale, Rgb::new(20, 40, 90))).unwrap();
    assert_eq!(left.iter().map(|(id, _, size)| format!("{id} {size}")).collect::<Vec<_>>(), ["ground 20950", "0 350", "1 350", "2 350"]);
}

#[test]
fn the_line_stays_where_thin_parts_merge_into_their_ground() {
    let mut elements = dark_lined(SIZE, 0.2);
    elements[3].params.set("auto_fill_uneven", "true");
    assert_eq!(told(elements.clone()), "as drawn");
    for element in &mut elements {
        element.params.set("auto_fill_uneven", "true");
    }
    assert_eq!(told(elements), "0line dark 306, 1line dark 306, 2line dark 306");
}

#[test]
fn slits_between_the_line_and_the_ground_close() {
    // The ground ends 0.04 mm off the lines: all of it is one part, with a hole for each letter.
    let mut elements = dark_lined(SIZE, 0.2);
    elements.insert(0, round("ground", GREY, SIZE, 0.24));
    let left = sewn(elements, &Budget::DEFAULT).design.unwrap();
    let parts = parts_of(left.elements()[0].shape.path(), FillRule::NonZero, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    assert_eq!(parts.iter().map(|part| part.holes.len()).collect::<Vec<_>>(), [3]);
}

#[test]
fn a_letter_sews_without_its_line_within_its_bounds() {
    // Up to 5 mm high, the line included.
    assert_eq!([4.59, 4.61].map(|h| sews_in((0.5, h), 0.2)), ["blue", "dark"]);
    // A bar w wide and 3 mm high is 3 w / (3 + w) wide on average: 0.28 at 0.3088.
    assert_eq!([0.30, 0.32].map(|w| sews_in((w, 3.0), 0.15)), ["dark", "blue"]);
    // A bar of 0.35 by 2 mm is a quarter of itself and a line 0.3451 mm wide.
    assert_eq!([0.340, 0.348].map(|t| sews_in((0.35, 2.0), t)), ["blue", "dark"]);
}

#[test]
fn a_line_goes_nearly_all_round_its_letter() {
    // Open at the head of a bar 1 mm wide: along an eighth of its edges at 3 mm high, and along a fifth at 1.4 mm.
    let open = |h: f64| {
        let letters = (0..3).flat_map(|at| {
            let x = 2.0 * at as f64;
            let line = [(x - 0.2, 0.0), (x, 0.0), (x, h), (x + 1.0, h), (x + 1.0, 0.0), (x + 1.2, 0.0), (x + 1.2, h + 0.2), (x - 0.2, h + 0.2)];
            [flat(&format!("{at}line"), DARK, &[line.into_iter().rev().collect()]), flat(&format!("{at}"), BLUE, &[rect((x, 0.0), (1.0, h))])]
        });
        // The ground lies along the open heads, and counts as no line.
        let holes = (0..3).map(|at| hole(rect((2.0 * at as f64 - 0.2, 0.0), (1.4, h + 0.2))));
        let rings: Vec<Ring> = std::iter::once(rect((-4.0, -4.0), (20.0, 11.0))).chain(holes).collect();
        [told(letters.clone().collect()), told(std::iter::once(area("ground", GREY, &rings)).chain(letters).collect())]
    };
    assert_eq!(open(3.0)[0], "0 blue 300, 1 blue 300, 2 blue 300");
    assert!(open(3.0)[1].ends_with(", 0 blue 300, 1 blue 300, 2 blue 300"), "{:?}", open(3.0));
    assert!(open(1.4).iter().all(|told| told.contains("0line dark 2")), "{:?}", open(1.4));
}

#[test]
fn letters_too_wide_for_one_thread_with_their_line_sew_without_it() {
    // 1 by 4 mm with a line of 0.34 is 1.68 by 4.68 mm, 1.24 wide on average.
    assert_eq!(sews_in((1.0, 4.0), 0.34), "blue");
    // Too high for it, they keep both shades, and one a little narrower is dark.
    assert_eq!([0.86, 0.9].map(|w| sews_in((w, 4.5), 0.34)), ["dark", "both"]);
}

#[test]
fn both_ways_are_said_apart() {
    let mut elements = dark_lined(SIZE, 0.2);
    // A word of the other kind far away: its shades lie side by side.
    elements.extend((20..23).flat_map(|at| letter(at, &USUAL)));
    let said: Vec<String> = sewn(elements, &Budget::DEFAULT).said.iter().map(ToString::to_string).collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("3 small letters drawn with a thin line round them sew without it"), "{said:?}");
    assert!(said[1].contains("3 small letters drawn in 2 shades of a colour sew in the one"), "{said:?}");
}

#[test]
fn a_scrap_of_a_line_goes_and_a_letter_in_its_shade_stays() {
    // The word's last letter ends at 4.5 mm and its line at 4.6.
    let beside = |x: f64, w: f64| {
        let mut elements = dark_lined(SIZE, 0.1);
        elements.push(flat("bar", DARK, &[rect((x, 0.0), (w, 3.0))]));
        told(elements)
    };
    assert_eq!(beside(4.7, 0.15), "0 blue 150, 1 blue 150, 2 blue 150");
    // Up to 0.4 mm from the letter, and a crumb of 0.1 mm² farther.
    assert_eq!(beside(4.7, 0.22), "0 blue 150, 1 blue 150, 2 blue 150");
    assert_eq!(beside(4.7, 0.25), "0 blue 150, 1 blue 150, 2 blue 150, bar dark 75");
    assert_eq!(beside(5.5, 0.3), "0 blue 150, 1 blue 150, 2 blue 150, bar dark 90");
}

#[test]
fn a_word_keeps_its_lines_where_a_letter_would_go_with_them() {
    let other = Rgb::new(42, 63, 159);
    // The letters of `insides`, each in its own blue.
    let word = |insides: &[Rgb]| told(insides.iter().enumerate().flat_map(|(at, inside)| lined(at, (*inside, DARK), SIZE, 0.15)).collect());
    let dark = |count: usize| (0..count).map(|at| format!("{at}line dark 264")).collect::<Vec<_>>().join(", ");
    assert_eq!(word(&[BLUE, BLUE, BLUE]), "0 blue 150, 1 blue 150, 2 blue 150");
    assert_eq!(word(&[BLUE, other, BLUE]), dark(3));
    assert_eq!(word(&[BLUE, other, BLUE, other]), dark(4));
}
