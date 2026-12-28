//! The smallest letters (`REQ-AUTO-275`, `REQ-AUTO-276`): the rows of letters that lean lean with them, and the letters of a word up
//! to 3.4 mm high sew as lines of thread along the middle of their strokes.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::auto::{digitized, expand};
use stitchcraft_engine::design::{Design, DesignSettings, Element, Shape};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Role, StitchKind, Thread};
use stitchcraft_testkit::designs::{BLUE, RED, fill, in_place, in_rows, letter, planned};

/// A word of `letters`, `height` mm tall in strokes a sixth as wide, `gap` mm apart, leaning over by `lean` of their height, with
/// `params`.
fn word(letters: &str, (height, gap): (f64, f64), lean: f64, params: &[(&str, &str)]) -> Vec<Element> {
    let place = |(at, name): (usize, char)| {
        let x = at as f64 * (0.6 * height + gap);
        let points: Vec<(f64, f64)> = letter(name, height, height / 6.0).into_iter().map(|(u, v)| (x + u + lean * (height - v), v)).collect();
        shape(&format!("{name}{at}"), &points, &BLUE, params)
    };
    letters.chars().enumerate().map(place).collect()
}

/// The shape `id` with the outline `points`, digitized with its narrow parts as rows, as wide as by default.
fn shape(id: &str, points: &[(f64, f64)], thread: &Thread, params: &[(&str, &str)]) -> Element {
    let params: Vec<(&str, &str)> = params.iter().copied().chain([("auto_extra_width_mm", "0.1")]).collect();
    in_rows(fill(id, &[points], thread, &params))
}

/// What digitizing makes of `elements`, the base layer left out, by its ids, and whether it says that letters sew as lines.
fn made(elements: Vec<Element>) -> (Vec<Element>, bool) {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let (elements, said) = digitized(&design, &Budget::DEFAULT);
    let mut elements: Vec<Element> = elements.iter().filter(|element| !element.id.as_str().starts_with("stitchcraft:")).cloned().collect();
    elements.sort_by(|a, b| a.id.as_str().cmp(b.id.as_str()));
    (elements, said.iter().any(|said| said.code == Code::AutoLetterLines))
}

/// Which of `elements` are lines.
fn lines(elements: &[Element]) -> Vec<bool> {
    elements.iter().map(|element| matches!(element.shape, Shape::Stroke { .. })).collect()
}

#[test]
fn req_auto_275_the_rows_of_a_word_that_leans_lean_with_it() {
    let angles = |lean: f64, params: &[(&str, &str)]| -> Vec<Option<String>> {
        made(word("HTHH", (5.0, 0.5), lean, params)).0.iter().map(|element| element.params.get("angle").map(str::to_string)).collect()
    };
    // A fifth of the height is 78.7 degrees, and back 101.3.
    assert_eq!(angles(0.2, &[]), vec![Some("79".to_string()); 4]);
    assert_eq!(angles(-0.2, &[]), vec![Some("101".to_string()); 4]);
    // Upright letters, and those that lean by less than 4 degrees, sew upright rows.
    assert_eq!((angles(0.0, &[]), angles(0.05, &[])), (vec![Some("90".to_string()); 4], vec![Some("90".to_string()); 4]));
    assert_eq!(angles(0.2, &[("auto_open_letters", "false")]), vec![None; 4]);
}

#[test]
fn req_auto_276_the_letters_of_a_word_up_to_3_4_mm_high_sew_as_lines() {
    let (found, said) = made(word("HTEH", (3.0, 0.5), 0.0, &[]));
    assert_eq!((lines(&found), said), (vec![true; 4], true));
    // As high as 3.4 mm, and 3.5.
    assert_eq!(lines(&made(word("HTEH", (3.4, 0.5), 0.0, &[])).0), [true; 4]);
    let (found, said) = made(word("HTEH", (3.5, 0.5), 0.0, &[]));
    assert_eq!((lines(&found), said), (vec![false; 4], false));
    // 2 letters are no word.
    assert_eq!(lines(&made(word("HT", (3.0, 0.5), 0.0, &[])).0), [false; 2]);
}

#[test]
fn req_auto_276_what_a_person_set_stays() {
    let of = |params: &[(&str, &str)], height: f64| lines(&made(word("HTEH", (height, 0.5), 0.0, params)).0);
    assert_eq!(of(&[("auto_line_letters_mm", "0")], 3.0), [false; 4]);
    assert_eq!(of(&[("auto_line_letters_mm", "3.8")], 3.7), [true; 4]);
    assert_eq!(of(&[("auto_open_letters", "false")], 3.0), [false; 4]);
    assert_eq!(of(&[("auto_fill_angle", "45")], 3.0), [false; 4]);
    assert_eq!(of(&[("auto_stitch", "fill")], 3.0), [false; 4]);
}

#[test]
fn req_auto_276_letters_that_lie_on_several_colours_keep_their_rows() {
    let green = Thread::new(stitchcraft_plan::Rgb::new(0, 120, 0));
    let ground = |id: &str, x: f64, thread: &Thread| shape(id, &[(x, -4.0), (x + 12.0, -4.0), (x + 12.0, 7.0), (x, 7.0)], thread, &[]);
    let of = |other: &Thread| {
        let elements = [ground("a", -7.2, &RED), ground("b", 4.8, other)].into_iter().chain(word("HTEH", (3.0, 0.5), 0.0, &[]));
        lines(&made(elements.collect()).0.into_iter().filter(|element| element.id.as_str().starts_with(['H', 'T', 'E'])).collect::<Vec<_>>())
    };
    assert_eq!((of(&RED), of(&green)), (vec![true; 4], vec![false; 4]));
}

#[test]
fn diag_sc_i0935_a_word_sewn_as_lines_stays_inside_its_letters() {
    let outcome = in_place(&Design::new(word("HTEH", (3.0, 0.5), 0.0, &[]), DesignSettings::default()).unwrap());
    let said = outcome.diagnostics.iter().find(|said| said.code == Code::AutoLetterLines).unwrap();
    assert!(said.message.starts_with("4 small letters sew as lines of thread along the middle of the strokes"), "{}", said.message);
    // The needle stays off the drawn edge, where rows would reach it: every opening stays open.
    let plan = outcome.plan.unwrap();
    let needle: Vec<_> = plan
        .blocks
        .iter()
        .flat_map(|block| &block.stitches)
        .filter(|stitch| stitch.kind == StitchKind::Normal && stitch.origin.role == Role::Top)
        .map(|stitch| stitch.at)
        .collect();
    let (top, foot) = needle.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(top, foot), at| (top.min(at.y()), foot.max(at.y())));
    assert!(top > 0.05 && foot < 2.95, "{top} {foot}");
    // Between the stems of the first H, 0.5 to 1.3 mm along, only its bar is sewn.
    assert!(needle.iter().filter(|at| at.x() > 0.6 && at.x() < 1.2).all(|at| (at.y() - 1.5).abs() < 0.35), "{needle:?}");
    assert!(planned(word("HTEH", (5.0, 0.5), 0.0, &[])).diagnostics.iter().all(|said| said.code != Code::AutoLetterLines));
}

#[test]
fn req_auto_276_an_expanded_word_sews_the_same() {
    for (size, lean) in [((3.0, 0.5), 0.0), ((5.0, 0.5), 0.2)] {
        let design = Design::new(word("HTEH", size, lean, &[]), DesignSettings::default()).unwrap();
        let (expanded, _) = expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
        assert_eq!(in_place(&expanded).plan, in_place(&design).plan);
    }
}
