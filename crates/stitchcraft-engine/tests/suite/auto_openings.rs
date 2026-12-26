//! The openings of small letters (`REQ-AUTO-249`): the letters of a word sewn as rows turn their rows upright, all of
//! them, where level rows end on more openings under 1 mm. A turned letter's rows sew in sections and leave 0.2 mm of
//! cloth in the gaps they still end on, and the thread goes on to the next letter at their foot or their head.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Point};
use stitchcraft_engine::auto::{digitized, expand};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{StitchKind, StitchPlan, Thread};
use stitchcraft_testkit::designs::{BLUE, RED, fill, in_place, in_rows, letter, planned};

/// The outline `points` moved by `by`.
fn moved(points: Vec<(f64, f64)>, by: (f64, f64)) -> Vec<(f64, f64)> {
    points.into_iter().map(|(x, y)| (x + by.0, y + by.1)).collect()
}

/// The shape `id` with the outline `points`, digitized with its narrow parts as rows and `params`, in `thread`.
fn shape(id: &str, points: &[(f64, f64)], thread: &Thread, params: &[(&str, &str)]) -> Element {
    in_rows(fill(id, &[points], thread, params))
}

/// A word of `letters`, each `height` mm tall with strokes a sixth as wide, `gap` mm apart from the origin on.
fn word(letters: &str, height: f64, gap: f64, params: &[(&str, &str)]) -> Vec<Element> {
    let place = |(at, name): (usize, char)| {
        let x = at as f64 * (0.6 * height + gap);
        shape(&format!("{name}{at}"), &moved(letter(name, height, height / 6.0), (x, 0.0)), &BLUE, params)
    };
    letters.chars().enumerate().map(place).collect()
}

/// What digitizing makes of `elements`, the base layer left out.
fn made(elements: Vec<Element>) -> Vec<Element> {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let (elements, _) = digitized(&design, &Budget::DEFAULT);
    elements.iter().filter(|element| !element.id.as_str().starts_with("stitchcraft:")).cloned().collect()
}

/// Whether each of `elements` turned, by its id: with all 3 settings of a turned letter, or with none.
fn turned(elements: &[Element]) -> Vec<(String, bool)> {
    let of = |element: &Element| {
        let get = |key: &str| element.params.get(key).map(str::to_string);
        let turned = get("open_gaps_mm").is_some();
        if turned {
            let set = [get("angle"), get("rows_order"), get("open_gaps_mm")];
            assert_eq!(set, ["90", "sections", "0.2"].map(|value| Some(value.to_string())));
        } else {
            assert_ne!(get("rows_order").as_deref(), Some("sections"));
        }
        (element.id.as_str().to_string(), turned)
    };
    let mut found: Vec<_> = elements.iter().map(of).collect();
    found.sort();
    found
}

/// Whether the elements digitizing makes of `elements` turned, all of them or none.
fn turns(elements: Vec<Element>) -> bool {
    let found = turned(&made(elements));
    assert!(!found.is_empty() && found.iter().all(|(_, turned)| *turned == found[0].1), "{found:?}");
    found[0].1
}

#[test]
fn req_auto_249_a_word_turns_where_level_rows_end_on_more_narrow_openings() {
    // Stems 0.7 mm apart: the level rows of all 3 letters end on the gaps between them.
    assert!(turns(word("HTH", 5.0, 0.7, &[])));
    // The same letters 1.1 mm apart, and with every measure 3 times as large: no opening is narrow.
    assert!(!turns(word("HTH", 5.0, 1.1, &[])));
    assert!(!turns(word("HTH", 15.0, 2.1, &[])));
    // 2 letters alone are no word.
    assert!(!turns(word("HT", 5.0, 0.7, &[])));
    // The slots of an E lie: level rows run along them, and upright ones would end on them.
    assert!(!turns(word("EEE", 3.0, 0.7, &[])));
}

#[test]
fn req_auto_249_a_word_that_keeps_its_rows_sews_as_with_openings_too_wide_to_matter() {
    // What a word that doesn't turn is told is nothing at all: no angle, no order of its rows, no gap, no place.
    for element in made(word("HTH", 5.0, 1.1, &[("auto_join_letters", "false")])) {
        assert_eq!((element.params.get("angle"), element.params.get("open_gaps_mm")), (None, None));
        assert_eq!((element.hints.start, element.hints.end), (None, None));
    }
}

#[test]
fn req_auto_249_the_letters_of_a_word_turn_together_and_each_word_by_itself() {
    // An E with no narrow opening of its own turns with the letters beside it.
    let ids = |elements: Vec<Element>| turned(&made(elements)).into_iter().filter(|(_, turned)| *turned).map(|(id, _)| id).collect::<Vec<_>>();
    assert_eq!(ids(word("HTHEH", 5.0, 0.7, &[])).len(), 5);
    // Another word 20 mm on, wide apart, keeps its rows.
    let far = "HTH"
        .char_indices()
        .map(|(at, name)| shape(&format!("far{at}"), &moved(letter(name, 5.0, 5.0 / 6.0), (40.0 + 4.1 * at as f64, 0.0)), &BLUE, &[]));
    let both: Vec<Element> = word("HTH", 5.0, 0.7, &[]).into_iter().chain(far).collect();
    assert_eq!(ids(both), ["H0", "H2", "T1"]);
    // A word in another thread right under it is another word.
    let under = |at: usize| shape(&format!("red{at}"), &moved(letter('E', 5.0, 5.0 / 6.0), (4.1 * at as f64, 6.0)), &RED, &[]);
    let both: Vec<Element> = word("HTH", 5.0, 0.7, &[]).into_iter().chain((0..3).map(under)).collect();
    assert_eq!(ids(both), ["H0", "H2", "T1"]);
}

#[test]
fn req_auto_249_what_a_person_set_stays() {
    // The setting off.
    assert!(!turns(word("HTH", 5.0, 0.7, &[("auto_open_letters", "false")])));
    // An angle of one's own, narrow parts as columns, and a stitch of one's own.
    assert!(!turns(word("HTH", 5.0, 0.7, &[("auto_fill_angle", "45")])));
    let columns = made(word("HTH", 5.0, 0.7, &[("auto_narrow_rows", "false")]));
    assert!(columns.iter().all(|element| element.params.get("open_gaps_mm").is_none()));
    assert!(!turns(word("HTH", 5.0, 0.7, &[("auto_stitch", "fill")])));
}

#[test]
fn req_auto_249_a_line_under_a_word_keeps_its_level_rows() {
    let mut elements = word("HTH", 5.0, 0.7, &[]);
    elements.push(shape("line", &[(0.0, 5.7), (5.0, 5.7), (5.0, 6.5), (0.0, 6.5)], &BLUE, &[]));
    let found = turned(&made(elements));
    assert_eq!(found.iter().filter(|(_, turned)| !turned).map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["line"]);
}

#[test]
fn req_auto_249_letters_that_lie_on_several_colours_keep_their_rows() {
    let ground = |id: &str, x: f64, thread: &Thread| shape(id, &[(x, -4.0), (x + 12.0, -4.0), (x + 12.0, 9.0), (x, 9.0)], thread, &[]);
    let green = Thread::new(stitchcraft_plan::Rgb::new(0, 120, 0));
    let of = |grounds: Vec<Element>| {
        let elements: Vec<Element> = grounds.into_iter().chain(word("HTH", 5.0, 0.7, &[])).collect();
        turned(&made(elements)).into_iter().filter(|(id, _)| id.starts_with(['H', 'T'])).map(|(_, turned)| turned).collect::<Vec<_>>()
    };
    // On one ground the word turns.
    assert_eq!(of(vec![ground("a", -4.0, &RED), ground("b", 8.0, &RED)]), [true; 3]);
    // Across the edge of 2 grounds, under the T, the whole word keeps its rows.
    assert_eq!(of(vec![ground("a", -7.0, &RED), ground("b", 5.0, &green)]), [false; 3]);
}

/// The places digitizing told the letters `letters`, 5 mm tall and `gap` mm apart, to go on from one to the next by, up to
/// 1.5 mm: farther with `auto_join_letters` on (`REQ-AUTO-253`).
fn joins(letters: &str, gap: f64) -> Vec<Option<[Point; 2]>> {
    let elements = made(word(letters, 5.0, gap, &[("auto_join_letters", "false")]));
    elements.windows(2).map(|pair| pair[0].hints.end.zip(pair[1].hints.start).map(|(from, to)| [from, to])).collect()
}

#[test]
fn req_auto_249_the_thread_goes_on_at_the_letters_foot_or_their_head() {
    // The stems of 2 Hs stand beside each other from head to foot: the thread crosses at the foot, straight.
    for join in joins("HHH", 0.7) {
        let [from, to] = join.unwrap();
        assert!((from.distance(to) - 0.7).abs() < 0.1 && from.y() > 4.8 && to.y() > 4.8, "{from:?} {to:?}");
    }
    // A T comes near an H only at its bar, at the head.
    for join in joins("HTH", 0.7) {
        let [from, to] = join.unwrap();
        assert!(from.distance(to) < 0.8 && from.y() < 0.9 && to.y() < 0.9, "{from:?} {to:?}");
    }
}

/// How many jumps `plan` has.
fn jumps(plan: &StitchPlan) -> usize {
    plan.blocks.iter().flat_map(|block| &block.stitches).filter(|stitch| stitch.kind == StitchKind::Jump).count()
}

#[test]
fn req_auto_249_the_thread_between_2_letters_is_sewn_up_to_a_millimetre_and_a_half() {
    // 2 pairs of Hs, the pairs side by side `gap` mm apart; within a pair the gap is narrow, so the word turns.
    let pairs = |gap: f64| -> Vec<Element> {
        let at = [0.0, 3.6, 6.6 + gap, 10.2 + gap];
        // Farther with `auto_join_letters` on (`REQ-AUTO-253`).
        let off = &[("auto_join_letters", "false")];
        at.iter().enumerate().map(|(k, &x)| shape(&format!("H{k}"), &moved(letter('H', 5.0, 5.0 / 6.0), (x, 0.0)), &BLUE, off)).collect()
    };
    assert!(turns(pairs(1.4)) && turns(pairs(1.7)));
    let (near, far) = (planned(pairs(1.4)).plan.unwrap(), planned(pairs(1.7)).plan.unwrap());
    assert_eq!((jumps(&far) - jumps(&near)), 1, "{} and {} jumps", jumps(&near), jumps(&far));
}

#[test]
fn req_auto_249_an_expanded_word_sews_the_same() {
    let design = Design::new(word("HTHEH", 5.0, 0.7, &[]), DesignSettings::default()).unwrap();
    let (expanded, _) = expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    assert_eq!(in_place(&expanded).plan, in_place(&design).plan);
}

#[test]
fn req_auto_249_a_word_turned_leaves_cloth_between_its_letters() {
    // The level rows of the word one hundredth of a millimetre too wide to turn reach 0.2 mm past the stems; the
    // turned one's thread lies as the stems are drawn.
    let farthest = |gap: f64| {
        let plan = planned(word("HHH", 5.0, gap, &[])).plan.unwrap();
        let ys = 1.0..1.8;
        let inside = plan.blocks.iter().flat_map(|block| &block.stitches).map(|stitch| stitch.at).filter(|at| ys.contains(&at.y()));
        inside.map(|at| at.x()).filter(|x| (2.5..3.0 + gap / 2.0).contains(x)).fold(f64::NEG_INFINITY, f64::max) - 3.0
    };
    assert!(farthest(0.99) < 0.01 && farthest(1.01) > 0.19, "{} {}", farthest(0.99), farthest(1.01));
}
