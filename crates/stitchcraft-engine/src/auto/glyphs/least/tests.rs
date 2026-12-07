//! The least thick way to digitize a glyph of a text (`REQ-FONT-062`): the order, the cap and the message.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use stitchcraft_core::{ElementId, Point};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{Hints, Path, Shape};

/// The cap the readings are held to.
const CAP: f64 = 3.25;

/// What [`least`] keeps when each way reads as `readings` says, in [`Way::ORDER`], and the ways it asked for.
fn kept(readings: [Option<f64>; 3]) -> (Way, Vec<Way>) {
    let mut asked = Vec::new();
    let (made, way) = least(|way| {
        asked.push(way);
        let at = Way::ORDER.iter().position(|order| *order == way).unwrap();
        (way, readings[at].map(|most| (most, CAP)))
    });
    assert_eq!(made, way, "what was made that way is kept with it");
    (way, asked)
}

#[test]
fn req_font_062_a_glyph_under_the_cap_keeps_the_rules_and_is_digitized_once() {
    assert_eq!(kept([Some(3.249), Some(1.0), Some(1.0)]), (Way::Rules, vec![Way::Rules]));
    assert_eq!(kept([Some(0.0), None, None]), (Way::Rules, vec![Way::Rules]));
}

#[test]
fn req_font_062_a_glyph_at_the_cap_by_the_rules_keeps_its_own_strokes_under_it() {
    assert_eq!(kept([Some(3.25), Some(3.249), Some(1.0)]), (Way::Own, vec![Way::Rules, Way::Own]));
    assert_eq!(kept([Some(4.1), Some(2.75), Some(3.0)]), (Way::Own, vec![Way::Rules, Way::Own]));
}

#[test]
fn req_font_062_a_glyph_under_the_cap_only_as_a_shape_keeps_the_shape() {
    assert_eq!(kept([Some(3.5), Some(3.25), Some(3.249)]), (Way::Shape, Way::ORDER.to_vec()));
    assert_eq!(kept([Some(3.5), Some(3.75), Some(2.0)]), (Way::Shape, Way::ORDER.to_vec()));
}

#[test]
fn req_font_062_a_glyph_at_the_cap_every_way_keeps_the_least_thick_and_the_earliest_of_those() {
    assert_eq!(kept([Some(3.75), Some(3.5), Some(3.625)]).0, Way::Own);
    assert_eq!(kept([Some(3.75), Some(3.625), Some(3.5)]).0, Way::Shape);
    assert_eq!(kept([Some(3.5), Some(3.75), Some(3.625)]).0, Way::Rules);
    assert_eq!(kept([Some(3.5), Some(3.5), Some(3.5)]).0, Way::Rules, "as thick: the earliest");
    assert_eq!(kept([Some(3.75), Some(3.5), Some(3.5)]).0, Way::Own, "as thick: the earliest");
    assert_eq!(kept([Some(3.75), Some(3.875), Some(3.75)]).0, Way::Rules, "as thick: the earliest");
}

#[test]
fn req_font_062_a_way_that_cant_be_read_is_passed_over_but_the_first() {
    assert_eq!(kept([None, Some(1.0), Some(1.0)]), (Way::Rules, vec![Way::Rules]));
    assert_eq!(kept([Some(3.5), None, Some(3.75)]), (Way::Rules, Way::ORDER.to_vec()));
    assert_eq!(kept([Some(3.5), None, Some(3.0)]), (Way::Shape, Way::ORDER.to_vec()));
    assert_eq!(kept([Some(3.5), Some(3.375), None]), (Way::Own, Way::ORDER.to_vec()));
}

#[test]
fn req_font_062_each_way_sews_its_strokes_as_it_says() {
    let text = Strokes::Columns { median: 1.35 };
    assert_eq!(Way::Rules.strokes(text), text);
    assert_eq!(Way::Rules.strokes(Strokes::Run), Strokes::Run);
    assert_eq!(Way::Own.strokes(text), Strokes::Own);
    assert_eq!(Way::Shape.strokes(text), Strokes::Shape);
}

fn first() -> Element {
    Element {
        id: ElementId::new("glyph-3").unwrap(),
        name: Some("C".to_string()),
        shape: Shape::stroke(Path { subpaths: Vec::new() }),
        thread: Thread::new(Rgb::new(0, 0, 0)),
        params: ParamSet::default(),
        automatic: true,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

#[test]
fn diag_sc_w1135_names_each_letter_of_a_text_once_by_the_way_it_keeps() {
    let kept = [("a", Way::Own), ("k", Way::Shape), ("a", Way::Own), ("m", Way::Own), ("E", Way::Rules), ("k", Way::Shape)];
    let said = told(&first(), &kept).unwrap();
    assert_eq!(said.code, Code::LettersSewnOtherWay);
    assert_eq!(said.element, Some(ElementId::new("glyph-3").unwrap()));
    assert_eq!(
        said.to_string(),
        "warning SC-W1135: In this text, the letters `a` and `m` sew each stroke as a column or a run as a picture's shape would, and \
         the letter `k` sews as a picture's shape: by the rules of small lettering, each laid more thread on a spot than the cap, \
         auto_thick_cap_fills, allows."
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
    let way = match frame.strokes() {
        Some(Strokes::Own) => Way::Own,
        Some(Strokes::Shape) => Way::Shape,
        _ => Way::Rules,
    };
    (glyph.name.clone().unwrap(), way)
}

/// What digitizing the text `glyphs` makes, each glyph's way read as `readings` says by its name, in
/// [`Way::ORDER`], against a cap of 3.25: what was sewn, and each glyph's ways routed and read, in order.
fn planned(glyphs: Vec<Element>, readings: &[(&str, [f64; 3])]) -> (Vec<Element>, Vec<Diagnostic>, Asked, Asked) {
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
        let at = Way::ORDER.iter().position(|order| *order == way).unwrap();
        let most = readings.iter().find(|(named, _)| *named == name).map(|(_, most)| most[at]);
        read.borrow_mut().push((name, way));
        most.map(|most| (most, CAP))
    };
    let design = Design::new(glyphs, DesignSettings::default()).unwrap();
    let planner = crate::auto::glyphs::Planner { route: &route, read: &reading };
    let sewn = sewing(&design, &Budget::DEFAULT, false, Some(&planner));
    (sewn.elements.into_owned(), sewn.diagnostics, routed.into_inner(), read.into_inner())
}

/// The glyphs and ways asked for, in order, by name.
type Asked = Vec<(String, Way)>;

/// The pull compensation of the satin column of the glyph `id` among `elements`.
fn pull(elements: &[Element], id: &str) -> String {
    let column = elements.iter().find(|element| element.id.as_str().starts_with(id) && element.params.get("satin_column") == Some("true"));
    column.and_then(|column| column.params.get(crate::generators::pull::PULL_COMPENSATION)).unwrap_or_default().to_string()
}

fn ways(names: &[(&str, Way)]) -> Vec<(String, Way)> {
    names.iter().map(|&(name, way)| (name.to_string(), way)).collect()
}

#[test]
fn req_font_062_a_text_digitizes_each_glyph_until_a_way_lies_under_the_cap() {
    let text = || vec![stem("l", 6.0, 0.0, 0), stem("i", 4.5, 3.0, 1), stem("l", 6.0, 6.0, 2), stem("t", 5.0, 9.0, 3)];
    // l under the cap by the rules, digitized once for both; i under it with its own strokes; t only as a shape.
    let readings = [("l", [3.0, 1.0, 1.0]), ("i", [3.5, 3.125, 1.0]), ("t", [3.5, 3.375, 3.0])];
    let (elements, said, routed, read) = planned(text(), &readings);
    let tried = ways(&[("l", Way::Rules), ("i", Way::Rules), ("i", Way::Own), ("t", Way::Rules), ("t", Way::Own), ("t", Way::Shape)]);
    assert_eq!((&routed, &read), (&tried, &tried));
    // The rules give a stem 1.5 mm wide 0.15 mm a side; a picture's shape gives it auto_pull_compensation_mm.
    let pulls: Vec<String> = ["glyph-0", "glyph-1", "glyph-2", "glyph-3"].iter().map(|id| pull(&elements, id)).collect();
    assert_eq!(pulls[0], pulls[1]);
    assert_eq!(pulls[0], pulls[2]);
    assert_ne!(pulls[0], pulls[3]);
    let told: Vec<&Diagnostic> = said.iter().filter(|said| said.code == Code::LettersSewnOtherWay).collect();
    assert_eq!(told.len(), 1, "{said:?}");
    assert!(told[0].message.starts_with("In this text, the letter `i` sews each stroke as a column or a run"), "{}", told[0].message);
    assert!(told[0].message.contains("and the letter `t` sews as a picture's shape: "), "{}", told[0].message);
    assert_eq!(told[0].element, Some(ElementId::new("glyph-0").unwrap()));
    // Each way at the cap: the least thick is kept, said once for the text though 2 glyphs keep it.
    let readings = [("l", [3.75, 3.5, 3.625]), ("i", [3.0, 1.0, 1.0]), ("t", [3.0, 1.0, 1.0])];
    let (_, said, _, read) = planned(text(), &readings);
    assert_eq!(read.iter().filter(|(name, _)| name == "l").count(), 3);
    let told: Vec<&Diagnostic> = said.iter().filter(|said| said.code == Code::LettersSewnOtherWay).collect();
    assert_eq!(told.len(), 1, "{said:?}");
    assert!(
        told[0].message.starts_with("In this text, the letter `l` sews each stroke as a column or a run as a picture's shape would: "),
        "{}",
        told[0].message
    );
    // Under the cap everywhere: each glyph digitized once, and nothing said.
    let (_, said, routed, _) = planned(text(), &[("l", [3.0; 3]), ("i", [3.0; 3]), ("t", [3.0; 3])]);
    assert_eq!(routed, ways(&[("l", Way::Rules), ("i", Way::Rules), ("t", Way::Rules)]));
    assert!(!said.iter().any(|said| said.code == Code::LettersSewnOtherWay), "{said:?}");
}
