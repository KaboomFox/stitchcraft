//! The thin letters of a picture and the dots of its letters are sewn (`REQ-AUTO-255` to `REQ-AUTO-257`), each beside its
//! letter. Every case draws its shapes in code: letters are rectangles, dots are squares.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing, clippy::cast_possible_truncation, clippy::cast_sign_loss)]

use stitchcraft_core::math::sin_cos;
use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::auto::{digitized, expand};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, StitchPlan, Thread};
use stitchcraft_testkit::designs::{BLUE, RED, fill, in_place, in_rows, planned};

type Pt = (f64, f64);

const OFF: &[(&str, &str)] = &[("auto_keep_letters", "false")];

/// The corners of a rectangle from (`x`, `y`), `w` wide and `h` high.
fn rect((x, y): Pt, (w, h): (f64, f64)) -> Vec<Pt> {
    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

/// The shape `id` of `rings`, digitized with its narrow parts as rows and `params`.
fn shape(id: &str, rings: &[Vec<Pt>], thread: &Thread, params: &[(&str, &str)]) -> Element {
    let rings: Vec<&[Pt]> = rings.iter().map(Vec::as_slice).collect();
    in_rows(fill(id, &rings, thread, params))
}

/// The stems of a word, 0.8 mm wide and 4 mm high, 1.2 mm apart from the origin on, as shapes `l0`, `l1` and so on.
fn stems(count: usize, params: &[(&str, &str)]) -> Vec<Element> {
    (0..count).map(|at| shape(&format!("l{at}"), &[rect((2.0 * at as f64, 0.0), (0.8, 4.0))], &BLUE, params)).collect()
}

/// A dot with sides of `side`, 1.4 mm over the stem at `at`.
fn dot(at: usize, side: f64) -> Vec<Pt> {
    rect((2.0 * at as f64 + 0.4 - side / 2.0, -1.4 - side), (side, side))
}

fn with(mut elements: Vec<Element>, last: Element) -> Vec<Element> {
    elements.push(last);
    elements
}

/// The ids of what digitizing makes of `elements`, in the order it sews, the base layer left out, and what it says.
fn made(elements: Vec<Element>) -> (Vec<String>, Vec<(Code, String)>) {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let (elements, said) = digitized(&design, &Budget::DEFAULT);
    let ids = elements.iter().map(|element| element.id.as_str().to_string()).filter(|id| !id.starts_with("stitchcraft:")).collect();
    (ids, said.into_iter().map(|said| (said.code, said.message)).collect())
}

fn sews(elements: Vec<Element>, id: &str) -> bool {
    made(elements).0.iter().any(|sewn| sewn == id)
}

/// How long the thread is that `plan` sews within `ring`'s box, in millimetres, looked at every 0.1 mm.
fn thread_in(plan: &StitchPlan, ring: &[Pt]) -> f64 {
    let ((x0, y0), (x1, y1)) = (ring[0], ring[2]);
    let inside = |p: &stitchcraft_core::Point| (x0..=x1).contains(&p.x()) && (y0..=y1).contains(&p.y());
    let along = |from: stitchcraft_core::Point, to: stitchcraft_core::Point| {
        let steps = (from.distance(to) / 0.1).ceil() as usize;
        (0..steps).map(move |k| from.lerp(to, (k as f64 + 0.5) / steps as f64))
    };
    plan.sewn_stitches().iter().flat_map(|stitch| along(stitch.from, stitch.to)).filter(inside).count() as f64 * 0.1
}

#[test]
fn req_auto_255_a_thin_letter_of_a_word_is_sewn() {
    // An I as high as its neighbours and 0.2 mm wide, 0.8 mm².
    let thin = |params: &[(&str, &str)]| {
        let light = |at: usize| shape(&format!("l{at}"), &[rect((2.0 * at as f64, 0.0), (0.35, 4.0))], &BLUE, params);
        vec![light(0), light(1), shape("i", &[rect((4.0, 0.0), (0.2, 4.0))], &BLUE, params)]
    };
    assert!(sews(thin(&[]), "i"));
    // Without the rule it is a speck, and said to be left out.
    assert!(!sews(thin(OFF), "i"));
    assert!(made(thin(OFF)).1.iter().any(|(code, message)| *code == Code::AutoSpeck && message.contains("left out")));
}

#[test]
fn req_auto_255_the_dot_and_the_accent_of_a_picture_are_sewn() {
    // Drawn as a trace draws them, all of a word one shape, and each a shape of its own.
    let accent = rect((3.7, -1.9), (1.6, 0.4));
    let whole = |params: &[(&str, &str)]| {
        let rings: Vec<Vec<Pt>> = (0..3).map(|at| rect((2.0 * at as f64, 0.0), (0.8, 4.0))).chain([dot(1, 0.7), accent.clone()]).collect();
        planned(vec![shape("word", &rings, &BLUE, params)]).plan.unwrap()
    };
    for ring in [dot(1, 0.7), accent.clone()] {
        assert!(thread_in(&whole(&[]), &ring) > 1.0);
        assert_eq!(thread_in(&whole(OFF), &ring), 0.0);
    }
    assert!(sews(with(stems(3, &[]), shape("dot", &[dot(1, 0.7)], &BLUE, &[])), "dot"));
    assert!(!sews(with(stems(3, OFF), shape("dot", &[dot(1, 0.7)], &BLUE, OFF)), "dot"));
}

#[test]
fn req_auto_255_a_speck_with_no_word_beside_it_is_left_out() {
    // Alone, beside 2 letters, which are no word, and as far over a word as its letters are high.
    let speck = || shape("dot", &[dot(1, 0.7)], &BLUE, &[]);
    assert!(!sews(vec![speck()], "dot"));
    assert!(!sews(with(stems(2, &[]), speck()), "dot"));
    assert!(!sews(with(stems(3, &[]), shape("dot", &[rect((2.0, -4.7), (0.7, 0.7))], &BLUE, &[])), "dot"));
    // And in another thread than the word's.
    assert!(!sews(with(stems(3, &[]), shape("dot", &[dot(1, 0.7)], &RED, &[])), "dot"));
}

/// A word of 3 stems and a dot in `thread` on a ground of `under`.
fn on_ground(under: Rgb, thread: &Thread, params: &[(&str, &str)]) -> Vec<Element> {
    // Sewn, and not left out as the picture's background.
    let mut ground = shape("ground", &[rect((-6.0, -8.0), (18.0, 18.0))], &Thread::new(under), params);
    ground.params.set("auto_ignore_background", "false");
    let word = with(stems(3, params), shape("dot", &[dot(1, 0.7)], &BLUE, params));
    std::iter::once(ground).chain(word.into_iter().map(|element| Element { thread: thread.clone(), ..element })).collect()
}

#[test]
fn req_auto_255_a_dot_on_a_coloured_ground_is_sewn_and_the_ground_lies_whole_under_it() {
    let cream = Rgb::new(245, 235, 210);
    assert!(sews(on_ground(cream, &BLUE, &[]), "dot"));
    // Without the rule it merges into the ground.
    assert!(!sews(on_ground(cream, &BLUE, OFF), "dot"));
    let plan = planned(on_ground(cream, &BLUE, &[])).plan.unwrap();
    let ground = StitchPlan { blocks: plan.blocks.iter().filter(|block| block.thread.color == cream).cloned().collect(), ..plan.clone() };
    let (dot, beside) = (thread_in(&ground, &dot(1, 0.7)), thread_in(&ground, &rect((8.0, -4.0), (0.7, 0.7))));
    assert!(dot > 0.5 * beside, "{dot} {beside}");
}

#[test]
fn req_auto_255_a_fringe_near_the_colour_of_its_ground_is_left_out() {
    // The shades that a JPEG file leaves beside a shape on a dark ground.
    let ground = Rgb::new(48, 48, 48);
    assert!(!sews(on_ground(ground, &Thread::new(Rgb::new(51, 54, 61)), &[]), "dot"));
    assert!(sews(on_ground(ground, &Thread::new(Rgb::new(113, 146, 50)), &[]), "dot"));
}

#[test]
fn req_auto_255_the_search_has_the_work_of_one_budget() {
    let design = Design::new(with(stems(3, &[]), shape("dot", &[dot(1, 0.7)], &BLUE, &[])), DesignSettings::default()).unwrap();
    let said = |max_work: u64| digitized(&design, &Budget { max_work, ..Budget::DEFAULT }).1;
    assert!(said(400).iter().any(|said| said.code == Code::AutoSpeck && said.message.contains("pieces of letters")));
    assert!(!said(500_000).iter().any(|said| said.message.contains("pieces of letters")));
}

/// Whether the thread goes sideways above the middle of the stems, between the stems at 0 and 2, in the plan of `elements`.
fn crosses(elements: Vec<Element>) -> bool {
    let plan = planned(elements).plan.unwrap();
    let points: Vec<_> = plan.stitches().map(|stitch| stitch.at).collect();
    points.windows(2).any(|pair| {
        let [from, to] = [pair[0], pair[1]];
        let middle = from.lerp(to, 0.5);
        (from.x() < 1.0) != (to.x() < 1.0) && middle.y() < 2.0
    })
}

#[test]
fn req_auto_256_a_dot_sews_right_before_its_letter_and_no_thread_lies_over_the_word() {
    let word = || with(stems(3, &[]), shape("dot", &[dot(1, 0.7)], &BLUE, &[]));
    let (ids, _) = made(word());
    let at = |id: &str| ids.iter().position(|sewn| sewn == id).unwrap();
    assert_eq!(at("dot") + 1, at("l1"), "{ids:?}");
    // The other letters keep the order they have without the dot.
    let without: Vec<String> = ids.iter().filter(|id| *id != "dot").cloned().collect();
    assert_eq!(without, made(stems(3, &[])).0);
    // The way to the dot goes up the stem: with the letters joined nowhere it lies over the word.
    assert!(!crosses(word()));
    let unjoined = with(stems(3, &[("auto_join_letters", "false")]), shape("dot", &[dot(1, 0.7)], &BLUE, &[("auto_join_letters", "false")]));
    assert!(crosses(unjoined));
}

#[test]
fn req_auto_256_a_shape_with_settings_keeps_its_place() {
    // A person's own dot, first in paint order and as large as the one that digitizing keeps.
    let own = fill("own", &[&dot(1, 0.7)], &BLUE, &[("fill_underlay", "false")]);
    let word = with(stems(3, &[]), shape("dot", &[dot(1, 0.7)], &BLUE, &[]));
    let (ids, _) = made(std::iter::once(own).chain(word).collect());
    assert_eq!(ids[..3], ["own", "dot", "l1"], "{ids:?}");
}

#[test]
fn req_auto_256_an_expanded_design_tells_no_letter_the_way_to_a_dot() {
    let design = Design::new(with(stems(3, &[]), shape("dot", &[dot(1, 0.7)], &BLUE, &[])), DesignSettings::default()).unwrap();
    let told = |elements: &[Element]| elements.iter().find(|element| element.id.as_str() == "l0").unwrap().hints.end.is_some();
    assert!(told(&digitized(&design, &Budget::DEFAULT).0));
    let (expanded, _) = expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    assert!(!told(expanded.elements()));
    // The dot still sews before its letter.
    let ids: Vec<&str> = expanded.elements().iter().map(|element| element.id.as_str()).filter(|id| !id.starts_with("stitchcraft:")).collect();
    assert_eq!(ids, ["l0", "dot", "l1", "l2"]);
    assert!(in_place(&expanded).plan.is_some());
}

#[test]
fn req_auto_257_a_round_dot_sews_as_rows_and_a_tiny_one_round_its_outline() {
    let plan = |side: f64, params: &[(&str, &str)]| planned(with(stems(3, params), shape("dot", &[dot(1, side)], &BLUE, params))).plan.unwrap();
    // Too short for a line along its middle, a dot of 0.7 mm sews as rows that cover it.
    assert!(thread_in(&plan(0.7, &[]), &dot(1, 0.7)) > 1.5);
    // One under 0.21 mm² is too small for a row, and still sews: a dot of light letters.
    let light = (0..3).map(|at| shape(&format!("l{at}"), &[rect((2.0 * at as f64, 0.0), (0.5, 4.0))], &BLUE, &[])).collect();
    let tiny = rect((2.0, -1.9), (0.44, 0.44));
    let plan = planned(with(light, shape("dot", std::slice::from_ref(&tiny), &BLUE, &[]))).plan.unwrap();
    assert!(thread_in(&plan, &tiny) > 0.8);
    // So does a round one, which has no centre line at all.
    let round: Vec<Pt> =
        (0..16).map(|k| sin_cos(std::f64::consts::TAU * f64::from(k) / 16.0)).map(|(s, c)| (2.25 + 0.22 * c, -1.7 + 0.22 * s)).collect();
    let light = (0..3).map(|at| shape(&format!("l{at}"), &[rect((2.0 * at as f64, 0.0), (0.5, 4.0))], &BLUE, &[])).collect();
    let plan = planned(with(light, shape("dot", &[round], &BLUE, &[]))).plan.unwrap();
    assert!(thread_in(&plan, &rect((2.0, -1.95), (0.5, 0.5))) > 0.8);
    // Alone and kept by its smallest area it sews the same way, where it sewed as a line along its middle of next to no length.
    let square = rect((0.0, 0.0), (0.7, 0.7));
    let lone = |keep: &str| {
        let params = [("auto_min_area_mm2", "0"), ("auto_keep_letters", keep)];
        planned(vec![shape("dot", std::slice::from_ref(&square), &BLUE, &params)]).plan.map_or(0.0, |plan| thread_in(&plan, &square))
    };
    let (on, off) = (lone("true"), lone("false"));
    assert!(on > 2.0 * off, "{on} {off}");
}
