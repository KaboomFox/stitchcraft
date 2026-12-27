//! The least thick way to digitize a glyph of a text (`REQ-FONT-062`): the order, the cap and the message.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use stitchcraft_core::{ElementId, Point};
use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{Hints, Path, Shape};

/// The ways, in the order they are tried.
const ORDER: [Way; 2] = [Way::Rules, Way::Shape];

/// The warning's limit of thread the readings are held to.
const LIMIT: f64 = 4.0;

/// What [`least`] keeps when each way reads as `readings` says, in [`ORDER`], and the ways it asked for.
fn kept(readings: [Option<f64>; 2]) -> (Way, Vec<Way>) {
    let mut asked = Vec::new();
    let (made, way) = least(|way| {
        asked.push(way);
        let at = ORDER.iter().position(|order| *order == way).unwrap();
        (way, readings[at].map(|most| (most, LIMIT)))
    });
    assert_eq!(made, way, "what was made that way is kept with it");
    (way, asked)
}

#[test]
fn req_font_062_a_glyph_under_the_limit_keeps_the_rules_and_is_digitized_once() {
    assert_eq!(kept([Some(3.999), Some(1.0)]), (Way::Rules, vec![Way::Rules]));
    // The cap, 3.25, is no fault: a glyph that reaches it keeps the rules.
    assert_eq!(kept([Some(3.625), Some(1.0)]), (Way::Rules, vec![Way::Rules]));
    assert_eq!(kept([Some(0.0), None]), (Way::Rules, vec![Way::Rules]));
}

#[test]
fn req_font_062_a_glyph_at_the_limit_keeps_a_shape_s_digitizing_when_it_reads_lower() {
    assert_eq!(kept([Some(4.0), Some(3.999)]), (Way::Shape, ORDER.to_vec()));
    assert_eq!(kept([Some(4.375), Some(4.25)]), (Way::Shape, ORDER.to_vec()), "lower, though at the limit too");
    assert_eq!(kept([Some(4.375), Some(4.375)]), (Way::Rules, ORDER.to_vec()), "as thick: the rules");
    assert_eq!(kept([Some(4.125), Some(4.5)]), (Way::Rules, ORDER.to_vec()));
}

#[test]
fn req_font_062_a_way_that_cant_be_read_is_passed_over() {
    assert_eq!(kept([None, Some(1.0)]), (Way::Rules, vec![Way::Rules]));
    assert_eq!(kept([Some(4.5), None]), (Way::Rules, ORDER.to_vec()));
}

#[test]
fn req_font_062_each_way_sews_its_strokes_as_it_says() {
    let text = Strokes::Columns { median: 1.35 };
    assert_eq!(Way::Rules.strokes(text), text);
    assert_eq!(Way::Rules.strokes(Strokes::Run), Strokes::Run);
    assert_eq!(Way::Shape.strokes(text), Strokes::Shape);
}

fn first() -> Element {
    Element {
        id: ElementId::new("glyph-3").unwrap(),
        name: Some("C".to_string()),
        shape: Shape::stroke(Path { subpaths: Vec::new() }),
        thread: Thread::new(Rgb::new(0, 0, 0)),
        // The rules of glyphs' columns, as a text sews them with its narrow parts not as rows (`REQ-AUTO-226`).
        params: [(crate::auto::NARROW_ROWS, "false")].into_iter().collect(),
        automatic: true,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

#[test]
fn diag_sc_w1135_names_each_letter_of_a_text_once() {
    let kept = [("a", Way::Shape), ("k", Way::Shape), ("a", Way::Shape), ("E", Way::Rules)];
    let said = told(&first(), &kept).unwrap();
    assert_eq!(said.code, Code::LettersSewnOtherWay);
    assert_eq!(said.element, Some(ElementId::new("glyph-3").unwrap()));
    assert_eq!(
        said.to_string(),
        "warning SC-W1135: In this text, the letters `a` and `k` sew as a picture's shape: by the rules of small lettering, each laid \
         thread on a spot up to the warning's limit, auto_thick_warn_fills, and more than as a picture's shape."
    );
    let only = told(&first(), &[("k", Way::Shape)]).unwrap();
    assert!(only.message.starts_with("In this text, the letter `k` sews as a picture's shape: "), "{}", only.message);
    assert_eq!(told(&first(), &[("E", Way::Rules)]), None);
    assert_eq!(told(&first(), &[]), None);
}

/// The automatic glyph `name`, a stem 1.5 mm wide and `tall` mm tall, the `at`th glyph of a text 8 mm tall, its
/// pen point `pen` mm along the baseline from (3.5, 20.5).
fn stem(name: &str, tall: f64, pen: f64, at: usize) -> Element {
    use std::sync::Arc;

    use crate::design::{FillRule, Frame, Lettered, Segment, Subpath};
    let ring = [(0.25, 0.0), (1.75, 0.0), (1.75, -tall), (0.25, -tall)];
    let p = |(x, y): (f64, f64)| Point::new(x, y).unwrap();
    let outline =
        Path { subpaths: vec![Subpath { start: p(ring[0]), segments: ring[1..].iter().map(|&at| Segment::Line(p(at))).collect(), closed: true }] };
    let frame = Frame::at(p((3.5 + pen, 20.5)), Arc::new(outline.clone())).with_text(at, 8.0);
    let placed = Path {
        subpaths: outline
            .subpaths
            .iter()
            .map(|s| Subpath {
                start: frame.place(s.start),
                segments: s.segments.iter().map(|g| Segment::Line(frame.place(g.end()))).collect(),
                closed: true,
            })
            .collect(),
    };
    Element {
        id: ElementId::new(format!("glyph-{at}")).unwrap(),
        name: Some(name.to_string()),
        shape: Shape::Fill { path: placed, rule: FillRule::NonZero, gradient: None },
        automatic: true,
        lettered: Some(Lettered::Glyph(frame)),
        ..first()
    }
}

/// The way the glyph alone in `one` is digitized, by the strokes its frame carries, and its name.
fn way_of(one: &crate::design::Design) -> (String, Way) {
    let glyph = one.elements().first().unwrap();
    let Some(crate::design::Lettered::Glyph(frame)) = &glyph.lettered else { panic!("a glyph") };
    let way = if frame.strokes() == Some(Strokes::Shape) { Way::Shape } else { Way::Rules };
    (glyph.name.clone().unwrap(), way)
}

/// What digitizing the text `glyphs` makes, each glyph's way read as `readings` says by its name, in
/// [`ORDER`], against the limit of 4 fills: what was sewn, and each glyph's ways routed and read, in order.
fn planned(glyphs: Vec<Element>, readings: &[(&str, [f64; 2])]) -> (Vec<Element>, Vec<Diagnostic>, Asked, Asked) {
    use std::cell::RefCell;

    use stitchcraft_core::Budget;

    use crate::auto::{Sewing, sewing};
    use crate::design::{Design, DesignSettings};
    let (routed, read) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let route = |one: &Design, sewn: Sewing<'static>| {
        routed.borrow_mut().push(way_of(one));
        sewn
    };
    let reading = |one: &Design, _: &Sewing<'static>| {
        let (name, way) = way_of(one);
        let at = ORDER.iter().position(|order| *order == way).unwrap();
        let most = readings.iter().find(|(named, _)| *named == name).map(|(_, most)| most[at]);
        read.borrow_mut().push((name, way));
        most.map(|most| (most, LIMIT))
    };
    let design = Design::new(glyphs, DesignSettings::default()).unwrap();
    let planner = crate::auto::glyphs::Planner { route: &route, read: &reading };
    let sewn = sewing(&design, &Budget::DEFAULT, false, Some(&planner));
    (sewn.elements.into_owned(), sewn.diagnostics, routed.into_inner(), read.into_inner())
}

/// The glyphs and ways asked for, in order, by name.
type Asked = Vec<(String, Way)>;

/// How far apart the satin column of the glyph `id` sews its stitches among `elements`.
fn spacing_of(elements: &[Element], id: &str) -> String {
    let column = elements.iter().find(|element| element.id.as_str().starts_with(id) && element.params.get("satin_column") == Some("true"));
    // Lettering spaces a narrow column's stitches wider (`REQ-FONT-059`), and a picture's shape doesn't.
    column.and_then(|column| column.params.get("zigzag_spacing_mm")).unwrap_or_default().to_string()
}

fn ways(names: &[(&str, Way)]) -> Vec<(String, Way)> {
    names.iter().map(|&(name, way)| (name.to_string(), way)).collect()
}

#[test]
fn req_font_062_a_text_digitizes_a_shape_s_way_only_for_a_glyph_at_the_limit() {
    let text = || vec![stem("l", 6.0, 0.0, 0), stem("i", 4.5, 3.0, 1), stem("l", 6.0, 6.0, 2), stem("t", 5.0, 9.0, 3)];
    // l under the limit, digitized once for both; i at it but no thinner as a shape; t thinner as a shape.
    let readings = [("l", [3.5, 1.0]), ("i", [4.0, 4.0]), ("t", [4.25, 3.0])];
    let (elements, said, routed, read) = planned(text(), &readings);
    let tried = ways(&[("l", Way::Rules), ("i", Way::Rules), ("i", Way::Shape), ("t", Way::Rules), ("t", Way::Shape)]);
    assert_eq!((&routed, &read), (&tried, &tried));
    // The rules space the stitches of a stem 1.5 mm wide wider, and a picture's shape doesn't.
    let pulls: Vec<String> = ["glyph-0", "glyph-1", "glyph-2", "glyph-3"].iter().map(|id| spacing_of(&elements, id)).collect();
    assert_eq!(pulls[0], pulls[1]);
    assert_eq!(pulls[0], pulls[2]);
    assert_ne!(pulls[0], pulls[3]);
    let told: Vec<&Diagnostic> = said.iter().filter(|said| said.code == Code::LettersSewnOtherWay).collect();
    assert_eq!(told.len(), 1, "{said:?}");
    assert!(told[0].message.starts_with("In this text, the letter `t` sews as a picture's shape: "), "{}", told[0].message);
    assert_eq!(told[0].element, Some(ElementId::new("glyph-0").unwrap()));
    // Under the limit everywhere: each glyph digitized once, and nothing said.
    let (_, said, routed, _) = planned(text(), &[("l", [3.75; 2]), ("i", [3.75; 2]), ("t", [3.75; 2])]);
    assert_eq!(routed, ways(&[("l", Way::Rules), ("i", Way::Rules), ("t", Way::Rules)]));
    assert!(!said.iter().any(|said| said.code == Code::LettersSewnOtherWay), "{said:?}");
}

#[test]
fn req_font_064_a_column_s_thread_is_its_length_times_its_width_crowded_where_it_crowds() {
    assert_eq!(Crowding::column([3.5, 1.5], 1.3, true), Crowding { crowded: 3.25, all: 3.25, whole: 0.0 });
    assert_eq!(Crowding::column([4.5, 2.5], 0.7, false), Crowding { crowded: 0.0, all: 2.4499999999999997, whole: 0.0 });
    let both = Crowding { crowded: 1.5, all: 6.25, whole: 1.5 }.and(Crowding { crowded: 0.75, all: 3.5, whole: 0.75 });
    assert_eq!(both, Crowding { crowded: 2.25, all: 9.75, whole: 2.25 });
    // What a picture's digitizing crowds as well is the glyph's own: none of it counts.
    let rules = Crowding { crowded: 2.25, all: 9.75, whole: 0.0 };
    assert_eq!(rules.beside(Some(Crowding { crowded: 0.001, all: 7.0, whole: 0.0 })), Crowding { crowded: 0.0, all: 9.75, whole: 0.0 });
    assert_eq!(rules.beside(Some(Crowding { crowded: 0.0, all: 7.0, whole: 0.0 })), rules);
    assert_eq!((rules.share(), Crowding::default().share()), (Some(0.23076923076923078), None));
}

#[test]
fn req_font_064_crowding_only_in_parts_kept_whole_beside_no_satin_of_a_picture_s_is_the_glyph_s_own() {
    let whole = Crowding { crowded: 5.4, all: 5.4, whole: 5.4 };
    let none = Crowding { crowded: 0.0, all: 0.0, whole: 0.0 };
    // All of its crowded thread in a part kept whole, and a picture's digitizing that sews no satin: excused.
    assert_eq!(whole.beside(Some(none)), Crowding { crowded: 0.0, all: 5.4, whole: 0.0 });
    // A picture's digitizing whose satin doesn't crowd: counted, as on main.
    assert_eq!(whole.beside(Some(Crowding { crowded: 0.0, all: 3.0, whole: 0.0 })), whole);
    // Some of it crowded outside a part kept whole: counted.
    let partly = Crowding { crowded: 5.4, all: 8.0, whole: 2.0 };
    assert_eq!(partly.beside(Some(none)), partly);
    // Crowded with no part kept whole: counted, as on main.
    let cut = Crowding { crowded: 5.4, all: 5.4, whole: 0.0 };
    assert_eq!(cut.beside(Some(none)), cut);
    // No picture's digitizing to set it beside: counted.
    assert_eq!(whole.beside(None), whole);
}

#[test]
fn req_font_064_a_text_keeps_a_picture_s_digitizing_from_half_its_thread_crowded() {
    assert_eq!(heavy(Crowding { crowded: 3.0, all: 6.0, whole: 0.0 }), Some(0.5));
    assert_eq!(heavy(Crowding { crowded: 2.999, all: 6.0, whole: 0.0 }), None);
    assert_eq!(heavy(Crowding { crowded: 5.25, all: 7.0, whole: 0.0 }), Some(0.75));
    assert_eq!(heavy(Crowding::default()), None);
}

#[test]
fn diag_sc_w1135_a_text_of_heavy_strokes_is_named_once() {
    let said = heavy_told(&first(), "Cab", 0.8657);
    assert_eq!((said.code, said.element), (Code::LettersSewnOtherWay, Some(ElementId::new("glyph-3").unwrap())));
    assert_eq!(
        said.message,
        "The text `Cab` sews as a picture's shapes: by the rules of small lettering, 87 % of the thread of its satin columns would sew in \
         columns that crowd more than 2 mm of one edge to 1 mm of the other, where a picture's shapes sew none, and their stitches would fan."
    );
    assert!(matches!(said.fix, Some(Fix::Hint(_))));
}
