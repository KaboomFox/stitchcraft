//! A glyph of a font file sews the same wherever it stands (`REQ-FONT-047` to `REQ-FONT-049`): glyphs built
//! in code, placed in frames of their own.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use stitchcraft_params::ParamSet;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, StitchKind, StitchPlan, Thread};

use super::*;
use crate::auto::sewing;
use crate::common::TRIM_AFTER;
use crate::design::{FillRule, Hints, Path, Segment, Shape, Subpath};

pub(super) fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// A block 12 mm wide and 10 mm tall on its baseline, filled, and a stem 2 mm wide beside it: a glyph of 2
/// parts, in its frame.
const BLOCK: [&[(f64, f64)]; 2] =
    [&[(0.0, 0.0), (12.0, 0.0), (12.0, -10.0), (0.0, -10.0)], &[(14.0, 0.0), (16.0, 0.0), (16.0, -10.0), (14.0, -10.0)]];
/// A wide glyph, 45 mm by 25 mm, as a wide capital is at a large height.
const WIDE: [&[(f64, f64)]; 1] = [&[(0.0, 0.0), (45.0, 0.0), (45.0, -25.0), (0.0, -25.0)]];
/// A stem 1.5 mm wide and 10 mm tall.
const STEM: [&[(f64, f64)]; 1] = [&[(0.0, 0.0), (1.5, 0.0), (1.5, -10.0), (0.0, -10.0)]];

/// Where a glyph stands: its pen point and the direction its baseline runs.
pub(super) type Stand = (Point, [f64; 2]);

/// The outline of the rings `parts`, as they are.
fn outline(parts: &[&[(f64, f64)]]) -> Path {
    let subpaths = parts
        .iter()
        .map(|ring| Subpath {
            start: p(ring[0].0, ring[0].1),
            segments: ring[1..].iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(),
            closed: true,
        })
        .collect();
    Path { subpaths }
}

/// The frame of the glyph of the rings `parts` where it stands.
pub(super) fn frame(parts: &[&[(f64, f64)]], (origin, along): Stand) -> Frame {
    Frame::new(origin, along, Arc::new(outline(parts))).unwrap()
}

/// The automatic glyph `id` of the rings `parts`, drawn in its frame, standing at `stand`, as lettering sets a
/// font file's glyph: its frame carries the rings, and its shape is placed from them.
pub(super) fn glyph(id: &str, parts: &[&[(f64, f64)]], stand: Stand) -> Element {
    let frame = frame(parts, stand);
    let Ok(path) = frame.outline().map(|at| Ok::<_, Infallible>(frame.place(at)));
    Element {
        id: ElementId::new(id).unwrap(),
        name: Some(id.to_string()),
        shape: Shape::Fill { path, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        // The rules of glyphs' columns, as a text sews them with its narrow parts not as rows (`REQ-AUTO-226`).
        params: [(crate::auto::NARROW_ROWS, "false")].into_iter().collect(),
        automatic: true,
        lettered: Some(Lettered::Glyph(frame)),
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

pub(super) fn at(x: f64, y: f64) -> Stand {
    (p(x, y), [1.0, 0.0])
}

/// A design of `glyphs` whose plan keeps the design's coordinates.
pub(super) fn design(glyphs: Vec<Element>) -> Design {
    Design::new(glyphs, DesignSettings { origin: Some(p(0.0, 0.0)), ..DesignSettings::default() }).unwrap()
}

pub(super) fn planned(glyphs: Vec<Element>) -> StitchPlan {
    let outcome = crate::plan(&design(glyphs), REFERENCE, &Budget::DEFAULT);
    outcome.plan.unwrap_or_else(|| panic!("{:?}", outcome.diagnostics))
}

/// The needle points of the elements of the glyph `id` in `plan` from its first stitch, moved back into its
/// `frame`, with their kinds. A stop before the jump to the next glyph is the text's (`REQ-AUTO-231`).
pub(super) fn sewn(plan: &StitchPlan, id: &str, frame: &Frame) -> Vec<(StitchKind, Point)> {
    let of = |element: &str| element == id || element.starts_with(&format!("{id}#"));
    let stitches = plan.blocks.iter().flat_map(|block| &block.stitches);
    stitches
        .filter(|stitch| stitch.origin.element.is_some_and(|element| of(plan.elements[element.index()].as_str())))
        .filter(|stitch| stitch.kind != StitchKind::Stop)
        .map(|stitch| (stitch.kind, frame.local(stitch.at)))
        // The moves to the glyph's first stitch come from where the needle was.
        .skip_while(|(kind, _)| *kind != StitchKind::Normal)
        .collect()
}

/// Whether `a` and `b` are the same stitches, each needle point within 0.1 mm, the grid of a machine file.
pub(super) fn same(a: &[(StitchKind, Point)], b: &[(StitchKind, Point)]) -> Result<(), String> {
    if a.len() != b.len() {
        return Err(format!("{} stitches against {}", a.len(), b.len()));
    }
    for (n, ((kind, at), (other, there))) in a.iter().zip(b).enumerate() {
        let apart = stitchcraft_core::math::hypot(at.x() - there.x(), at.y() - there.y());
        if kind != other || apart > 0.1 {
            return Err(format!("stitch {n}: {kind:?} at {at:?} against {other:?} at {there:?}"));
        }
    }
    Ok(())
}

#[test]
fn req_font_047_a_glyph_sews_the_same_wherever_it_stands() {
    let stands = [at(-60.0, 0.0), at(-20.37, 0.0), (p(20.3, -12.9), [0.6, 0.8])];
    let text = planned(vec![glyph("g1", &BLOCK, stands[0]), glyph("g2", &BLOCK, stands[1]), glyph("g3", &BLOCK, stands[2])]);
    let lone = at(7.77, 3.1);
    let alone = sewn(&planned(vec![glyph("g", &BLOCK, lone)]), "g", &frame(&BLOCK, lone));
    assert!(alone.iter().filter(|(kind, _)| *kind == StitchKind::Normal).count() > 100, "{}", alone.len());
    for (n, stand) in stands.into_iter().enumerate() {
        let id = format!("g{}", n + 1);
        if let Err(differs) = same(&sewn(&text, &id, &frame(&BLOCK, stand)), &alone) {
            panic!("{id}: {differs}");
        }
    }
}

#[test]
fn req_font_048_a_wide_neighbour_leaves_a_glyph_its_underlay() {
    let made = |glyphs: Vec<Element>| {
        let design = design(glyphs);
        let sewn = sewing(&design, &Budget::DEFAULT, false, None);
        let of = |element: &&Element| element.id.as_str() == "b" || element.id.as_str().starts_with("b#");
        sewn.elements.iter().filter(of).map(|element| (element.id.clone(), element.params.clone())).collect::<Vec<_>>()
    };
    let beside = made(vec![glyph("w", &WIDE, at(0.0, 0.0)), glyph("b", &BLOCK, at(50.0, 0.0))]);
    let alone = made(vec![glyph("b", &BLOCK, at(0.0, 0.0))]);
    // The block's elements, its underlay and its base layer are its own, decided by its own parts.
    assert_eq!(beside, alone);
}

#[test]
fn req_font_048_a_glyph_alone_keeps_the_marks_digitizing_gives_its_elements() {
    // Digitizing a glyph makes its stem a column of its own, which is no glyph: assembly keeps every stitch of
    // it top and the cap may pull its crowded points in, as for a picture's column. Digitized in its frame and
    // placed, the glyph's elements keep those marks.
    let design = design(vec![glyph("g", &BLOCK, at(0.0, 0.0))]);
    let marks = |sewn: Sewing<'_>| sewn.elements.iter().map(|element| element.lettered.clone()).collect::<Vec<_>>();
    let before = marks(crate::auto::inner(&design, &Budget::DEFAULT, false));
    assert!(before.iter().any(Option::is_none), "{before:?}");
    assert_eq!(marks(sewing(&design, &Budget::DEFAULT, false, None)), before);
}

#[test]
fn req_font_049_a_text_digitizes_each_distinct_glyph_once() {
    // 8 glyphs of 3 kinds: a trim after one, and a turn, make no glyph another.
    let mut trimmed = glyph("g4", &BLOCK, at(120.0, 0.0));
    trimmed.params.set(TRIM_AFTER, "true");
    let glyphs = vec![
        glyph("g1", &BLOCK, at(0.0, 0.0)),
        glyph("g2", &WIDE, at(20.0, 0.0)),
        glyph("g3", &STEM, at(70.0, 0.0)),
        trimmed,
        glyph("g5", &BLOCK, (p(140.0, 0.0), [0.0, 1.0])),
        glyph("g6", &WIDE, at(160.0, 0.0)),
        glyph("g7", &STEM, at(210.0, 0.0)),
        glyph("g8", &BLOCK, at(220.3, 0.0)),
    ];
    let design = design(glyphs);
    let sewn = sewing(&design, &Budget::DEFAULT, false, None);
    assert_eq!(sewn.framed.digitized, 3);
    // Each glyph sews, in the order it was set in, and the trim comes after the last element of its glyph.
    let firsts: Vec<&str> = sewn.elements.iter().map(|element| element.id.as_str()).filter(|id| !id.contains('#')).collect();
    assert_eq!(firsts, ["g1", "g2", "g3", "g4", "g5", "g6", "g7", "g8"]);
    let trims: Vec<&str> = sewn.elements.iter().filter(|e| e.params.get(TRIM_AFTER) == Some("true")).map(|e| e.id.as_str()).collect();
    let last = sewn.elements.iter().rev().find(|e| e.id.as_str().starts_with("g4")).unwrap();
    assert_eq!(trims, [last.id.as_str()]);
    assert_eq!(sewn.framed.placings.len(), sewn.elements.len());
}

#[test]
fn a_glyph_whose_rules_don_t_read_is_digitized_as_it_is_and_says_so() {
    // Its text can't be measured without the rules' settings, so the glyph is digitized as it is: the rules
    // refuse it with SC-E0101, once for the 2 glyphs alike.
    let unread = |id: &str, x: f64| {
        let mut glyph = glyph(id, &STEM, at(x, 0.0));
        glyph.params.set("auto_pull_compensation_mm", "wide");
        glyph
    };
    let design = design(vec![unread("u1", 0.0), unread("u2", 5.0)]);
    let sewn = sewing(&design, &Budget::DEFAULT, false, None);
    assert_eq!(sewn.framed.digitized, 1);
    let refused: Vec<(Code, Option<&str>)> = sewn.diagnostics.iter().map(|d| (d.code, d.element.as_ref().map(ElementId::as_str))).collect();
    assert_eq!(refused, [(Code::ParamInvalid, Some("u1")), (Code::ParamInvalid, Some("u2"))]);
}

#[test]
fn a_shape_that_is_no_glyph_has_no_strokes_of_a_text_to_take() {
    let mut plain = glyph("plain", &STEM, at(0.0, 0.0));
    plain.lettered = None;
    assert_eq!(with_strokes(&plain, letters::Strokes::Run), plain);
    let set = Element { lettered: Some(Lettered::Set), ..plain };
    assert_eq!(with_strokes(&set, letters::Strokes::Run), set);
}

#[test]
fn a_glyph_far_from_its_frame_is_left_out_with_sc_e0009() {
    // A frame past the working limit, and a glyph whose outline lies 12 m from its frame, can't be digitized there.
    let past = glyph("past", &STEM, at(10_001.0, 0.0));
    let past = Element { shape: glyph("x", &STEM, at(9_995.0, 0.0)).shape, ..past };
    let far_stem: [&[(f64, f64)]; 1] = [&[(12_000.0, 0.0), (12_001.5, 0.0), (12_001.5, -10.0), (12_000.0, -10.0)]];
    let away = glyph("away", &far_stem, at(-9_000.0, 0.0));
    let kept = glyph("kept", &STEM, at(9_990.0, 0.0));
    let design = design(vec![past, away, kept]);
    let sewn = sewing(&design, &Budget::DEFAULT, false, None);
    let far: Vec<&str> =
        sewn.diagnostics.iter().filter(|d| d.code == Code::InternalCheckFailed).filter_map(|d| d.element.as_ref()).map(ElementId::as_str).collect();
    assert_eq!(far, ["past", "away"]);
    assert!(sewn.elements.iter().all(|element| element.id.as_str().starts_with("kept")), "{:?}", sewn.elements);
    assert_eq!(sewn.framed.digitized, 1);
}

#[test]
fn a_glyph_beside_other_shapes_sews_after_them_and_long_ids_are_numbered() {
    // A shape of the design's own sews first; glyphs whose ids leave no room for a suffix number their elements.
    let long = |c: char| c.to_string().repeat(254);
    let mut shape = glyph("shape", &STEM, at(-20.0, 0.0));
    shape.lettered = None;
    let glyphs = vec![glyph(&long('x'), &BLOCK, at(0.0, 0.0)), shape, glyph(&long('y'), &BLOCK, at(30.0, 0.0))];
    let design = design(glyphs);
    let sewn = sewing(&design, &Budget::DEFAULT, false, None);
    let ids: Vec<&str> = sewn.elements.iter().map(|element| element.id.as_str()).collect();
    assert_eq!(ids[0], "shape", "{ids:?}");
    let unique: BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len());
    assert!(ids.iter().filter(|id| id.starts_with('y')).count() >= 2, "{ids:?}");
    assert!(ids.iter().all(|id| id.len() <= ElementId::MAX_LEN));
    assert!(sewn.framed.placings.keys().all(|id| id.as_str() != "shape"));
}

#[test]
fn req_auto_223_a_run_of_a_shape_s_columns_ends_before_a_glyph() {
    // A stem of the design's own, digitized as a column whose ends the order chooses, sews before a glyph: its
    // run ends there, and the glyph sews as it sews alone (`REQ-FONT-047`).
    let mut shape = glyph("shape", &STEM, at(-20.0, 0.0));
    shape.lettered = None;
    let lone = at(0.0, 0.0);
    let both = planned(vec![shape, glyph("g", &BLOCK, lone)]);
    let alone = planned(vec![glyph("g", &BLOCK, lone)]);
    if let Err(differs) = same(&sewn(&both, "g", &frame(&BLOCK, lone)), &sewn(&alone, "g", &frame(&BLOCK, lone))) {
        panic!("{differs}");
    }
}

#[test]
fn moved_stitches_keep_all_but_their_places() {
    let frame = frame(&STEM, (p(10.0, 5.0), [0.0, 1.0]));
    let generated = Generated {
        common: crate::common::CommonParams::from_set(&ParamSet::new()).unwrap().params,
        stitch_type: stitchcraft_params::StitchType::RunningStitch,
        groups: vec![vec![p(1.0, 0.0), p(0.0, 2.0)]],
        colours: Vec::new(),
        min_stitch: stitchcraft_core::Mm::from_tenths(3),
        layer: crate::generators::Layer::Whole,
        underlay_points: 4,
    };
    let said = vec![Diagnostic::new(Code::InternalCheckFailed, "kept")];
    let moved = moved(Generation { generated: Some(generated.clone()), diagnostics: said.clone() }, &frame);
    let groups = vec![vec![p(10.0, 6.0), p(8.0, 5.0)]];
    assert_eq!(moved, Generation { generated: Some(Generated { groups, ..generated }), diagnostics: said });
    assert_eq!(super::moved(Generation { generated: None, diagnostics: Vec::new() }, &frame).generated, None);
    assert_eq!(last(None), None);
}

#[test]
fn a_design_moved_moves_its_glyphs_frames() {
    let moved =
        design(vec![glyph("g", &STEM, at(1.0, 2.0)), Element { lettered: None, ..glyph("s", &STEM, at(9.0, 0.0)) }]).moved([3.0, -1.0]).unwrap();
    let lettered: Vec<Option<Lettered>> = moved.elements().iter().map(|element| element.lettered.clone()).collect();
    // The frame moves with the design, and the outline it carries, in the frame, stays as it was.
    assert_eq!(lettered, [Some(Lettered::Glyph(frame(&STEM, at(4.0, 1.0)))), None]);
}

#[test]
fn req_font_047_a_glyph_is_digitized_from_its_outline_as_lettering_made_it() {
    // A glyph whose points lie on no grid, standing at thirds of a millimetre and in a turned frame.
    let ring: [&[(f64, f64)]; 2] =
        [&[(0.3, 0.0), (5.7, -0.1), (5.2, -7.35), (0.15, -6.9)], &[(7.0 / 3.0, -1.0 / 3.0), (8.9, -0.2), (9.1, -20.0 / 3.0), (7.1, -6.95)]];
    let stands = [at(100.0 / 3.0, -7.0 / 3.0), at(-200.0 / 3.0, 13.0 / 3.0), (p(10.0 / 3.0, 20.0 / 3.0), [1.0, 2.0])];
    // Its outline in each frame is the one it carries, bit for bit, not the placed outline taken back.
    for stand in stands {
        let (local, _) = in_frame(&glyph("g", &ring, stand), &frame(&ring, stand));
        assert_eq!(local.shape.path(), &outline(&ring));
    }
    // Every instance's elements in its frame are those of the glyph alone at the design's origin, bit for bit.
    let locals = |glyphs: Vec<Element>, id: &str| {
        let design = design(glyphs);
        let sewn = sewing(&design, &Budget::DEFAULT, false, None);
        let of = |(name, _): &(&ElementId, &Placing)| name.as_str() == id || name.as_str().starts_with(&format!("{id}#"));
        let made: Vec<Element> = sewn.framed.placings.iter().filter(of).map(|(_, placing)| placing.local.clone()).collect();
        made.into_iter().map(|local| (local.shape, local.params, local.hints, local.clips)).collect::<Vec<_>>()
    };
    let alone = locals(vec![glyph("g", &ring, at(0.0, 0.0))], "g");
    assert!(alone.len() >= 2, "{alone:?}");
    let text = vec![glyph("a", &ring, stands[0]), glyph("b", &ring, stands[1]), glyph("c", &ring, stands[2])];
    for id in ["a", "b", "c"] {
        assert_eq!(locals(text.clone(), id), alone, "{id}");
    }
}

#[test]
fn an_element_of_a_glyph_is_named_after_it_while_its_name_leaves_room() {
    let id = |n: usize| ElementId::new("e".repeat(n)).unwrap();
    // A name with room to claim it is kept, at the limit too; one longer is numbered from 1.
    let at_limit = ElementId::MAX_LEN - CLAIM_ROOM - "#2".len();
    let kept = label(&ElementId::new("g#2").unwrap(), "g", &id(at_limit), 0);
    assert_eq!(kept, Some(format!("{}#2", "e".repeat(at_limit))));
    let over = label(&ElementId::new("g#2").unwrap(), "g", &id(at_limit + 1), 0);
    assert_eq!(over, numbered(&id(at_limit + 1), 1).map(|id| id.as_str().to_string()));
    assert!(over.unwrap().ends_with("#1"));
    // An element digitizing named otherwise is numbered after the glyph, by its place.
    assert_eq!(label(&ElementId::new("other").unwrap(), "g", &id(3), 4), Some("eee#5".to_string()));
}

#[test]
fn what_digitizing_a_glyph_said_is_renamed_moved_and_said_once() {
    let frame = frame(&STEM, at(10.0, 5.0));
    let ids = BTreeMap::from([(ElementId::new("g#1").unwrap(), ElementId::new("a#1").unwrap())]);
    let said = [
        Diagnostic::new(Code::InternalCheckFailed, "part").with_element(ElementId::new("g#1").unwrap()).located(p(1.0, 2.0)),
        Diagnostic::new(Code::InternalCheckFailed, "unnamed part").with_element(ElementId::new("g#9").unwrap()),
        Diagnostic::new(Code::InternalCheckFailed, "the text"),
    ];
    let mut told = BTreeSet::new();
    let first = retold(&said, (&ElementId::new("a").unwrap(), &frame), &ids, &mut told);
    let named = |d: &Diagnostic| (d.element.as_ref().map(ElementId::as_str).map(str::to_string), d.at);
    assert_eq!(
        first.iter().map(named).collect::<Vec<_>>(),
        [(Some("a#1".to_string()), Some(p(11.0, 7.0))), (Some("a".to_string()), None), (None, None)]
    );
    // The next glyph like it says again what names its elements, and not what names none.
    let second = retold(&said, (&ElementId::new("b").unwrap(), &frame), &ids, &mut told);
    assert_eq!(second.iter().map(|d| d.message.as_str()).collect::<Vec<_>>(), ["part", "unnamed part"]);
}

#[test]
fn what_is_still_the_glyph_stands_in_the_glyphs_frame() {
    let stand = at(30.0, 4.0);
    // A wide glyph's fill is still the glyph.
    let design = design(vec![glyph("g", &WIDE, stand)]);
    let sewn = sewing(&design, &Budget::DEFAULT, false, None);
    let marks: Vec<Option<Lettered>> = sewn.elements.iter().map(|element| element.lettered.clone()).collect();
    assert!(marks.iter().any(Option::is_some), "{marks:?}");
    assert!(marks.iter().flatten().all(|mark| *mark == Lettered::Glyph(frame(&WIDE, stand))), "{marks:?}");
}

#[test]
fn a_glyphs_element_ends_toward_the_next_of_the_same_glyph() {
    // A stem left of a block: each of the glyph's elements ends at its place nearest the next one sewn, the
    // stem at its end nearest the block since M13.83 (`REQ-AUTO-223`), the block's top at its corner nearest
    // what follows it.
    let parts: [&[(f64, f64)]; 2] = [&[(4.0, 0.0), (16.0, 0.0), (16.0, -10.0), (4.0, -10.0)], &[(0.0, 0.0), (1.5, 0.0), (1.5, -10.0), (0.0, -10.0)]];
    let plan = planned(vec![glyph("g", &parts, at(0.0, 0.0))]);
    let stitches: Vec<_> = plan.blocks.iter().flat_map(|block| &block.stitches).filter(|stitch| stitch.kind == StitchKind::Normal).collect();
    let mut changes = 0;
    for pair in stitches.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if a.origin.element != b.origin.element {
            changes += 1;
            assert!(a.at.distance(b.at) < 4.0, "{:?} to {:?}", a.at, b.at);
        }
    }
    assert!(changes >= 2, "{changes}");
}

// ---- M15.8 routing inside a glyph (REQ-FONT-050 to REQ-FONT-054) ----

/// An L of strokes 2 mm wide, 10 mm tall and 8 mm along its foot: columns wide enough for their underlay
/// (`REQ-FONT-059`), which sew in one go.
const ELL: [&[(f64, f64)]; 1] = [&[(0.0, 0.0), (8.0, 0.0), (8.0, -2.0), (2.0, -2.0), (2.0, -10.0), (0.0, -10.0)]];
/// A T of strokes 1.5 mm wide, 10 mm tall and 8 mm across.
const TEE: [&[(f64, f64)]; 1] = [&[(3.25, 0.0), (4.75, 0.0), (4.75, -8.5), (8.0, -8.5), (8.0, -10.0), (0.0, -10.0), (0.0, -8.5), (3.25, -8.5)]];
/// An H of strokes 1.5 mm wide, 10 mm tall and 8 mm across.
const AITCH: [&[(f64, f64)]; 1] = [&[
    (0.0, 0.0),
    (1.5, 0.0),
    (1.5, -4.25),
    (6.5, -4.25),
    (6.5, 0.0),
    (8.0, 0.0),
    (8.0, -10.0),
    (6.5, -10.0),
    (6.5, -5.75),
    (1.5, -5.75),
    (1.5, -10.0),
    (0.0, -10.0),
]];
/// An i: a stem 1.5 mm wide and 6 mm tall, and its dot 3 mm above it.
const EYE: [&[(f64, f64)]; 2] = [&[(0.0, 0.0), (1.5, 0.0), (1.5, -6.0), (0.0, -6.0)], &[(0.0, -9.0), (1.5, -9.0), (1.5, -10.5), (0.0, -10.5)]];

/// The glyph `id` of the rings `parts` at `stand`, routed inside it when `route`.
fn routing(id: &str, parts: &[&[(f64, f64)]], stand: Stand, route: bool) -> Element {
    let mut element = glyph(id, parts, stand);
    element.params.set(crate::auto::GLYPH_ROUTE, if route { "true" } else { "false" });
    element
}

/// The glyph `id` of the rings `parts` at `stand`, routed inside it, whose thread may reach 4.5 fills before
/// the cap: room for the runs of a glyph of plain strokes, which lie on its columns.
fn roomy(id: &str, parts: &[&[(f64, f64)]], stand: Stand) -> Element {
    let mut element = routing(id, parts, stand, true);
    element.params.set(crate::auto::THICK_CAP_FILLS, "4.5");
    element.params.set(crate::auto::THICK_WARN_FILLS, "5");
    element
}

/// The jumps between 2 stitches of `plan`, a row of jumps counted once.
fn jumps(plan: &StitchPlan) -> usize {
    kept::jumps(plan, &mut Budget::DEFAULT.meter()).unwrap()
}

/// The stitches of the design of `glyphs` planned without routing inside a glyph, as before M15.8.
fn unrouted(glyphs: Vec<Element>) -> StitchPlan {
    let design = design(glyphs);
    let sewn = sewing(&design, &Budget::DEFAULT, false, None);
    crate::pipeline::from_sewing(&design, sewn, REFERENCE, &Budget::DEFAULT, &mut crate::pipeline::again::Again::default()).outcome.plan.unwrap()
}

#[test]
fn req_font_050_a_glyph_whose_columns_meet_sews_without_a_jump() {
    for (name, parts) in [("T", &TEE[..]), ("H", &AITCH[..])] {
        let off = planned(vec![routing("g", parts, at(0.0, 0.0), false)]);
        let on = planned(vec![roomy("g", parts, at(0.0, 0.0))]);
        assert_eq!(jumps(&on), 0, "{name} routed");
        // Since M13.83 a T's 2 columns, digitized, meet without a jump: their ends are chosen (`REQ-AUTO-223`).
        // The H's still jump, and its route adds runs and cuts columns: more pieces than digitizing made.
        if name == "T" {
            assert_eq!(jumps(&off), 0, "T digitized");
        } else {
            assert!(jumps(&off) >= 1, "{name} jumps as digitized");
            assert!(on.elements.len() > off.elements.len(), "{name}: {:?}", on.elements);
        }
    }
}

/// The plan of an H whose limits of thickness refuse every piece its route adds.
fn refusing() -> crate::PlanOutcome {
    let mut h = routing("g", &AITCH, at(0.0, 0.0), true);
    h.params.set(crate::auto::THICK_CAP_FILLS, "1");
    h.params.set(crate::auto::THICK_WARN_FILLS, "1.5");
    crate::plan(&design(vec![h]), REFERENCE, &Budget::DEFAULT)
}

#[test]
fn req_font_051_a_piece_the_thickness_refuses_is_left_out() {
    let outcome = refusing();
    let routed = planned(vec![roomy("g", &AITCH, at(0.0, 0.0))]);
    assert!(outcome.plan.unwrap().elements.len() < routed.elements.len());
}

#[test]
fn diag_sc_w1131_a_run_the_thickness_refuses_leaves_its_jump() {
    let outcome = refusing();
    let said: Vec<_> = outcome.diagnostics.iter().filter(|said| said.code == Code::GlyphJumpKept).collect();
    assert_eq!(said.len(), 1, "{:?}", outcome.diagnostics);
    assert_eq!(said[0].element.as_ref().map(ElementId::as_str), Some("g"));
    assert!(said[0].message.contains("`g`"), "{}", said[0].message);
}

#[test]
fn req_font_053_a_routed_glyph_sews_the_same_wherever_it_stands() {
    let stands = [at(-60.0, 0.0), at(-20.37, 0.0), (p(20.3, -12.9), [0.6, 0.8])];
    let text = planned(stands.iter().enumerate().map(|(n, &stand)| roomy(&format!("g{}", n + 1), &AITCH, stand)).collect());
    let lone = at(7.77, 3.1);
    let alone = sewn(&planned(vec![roomy("g", &AITCH, lone)]), "g", &frame(&AITCH, lone));
    let off = sewn(&planned(vec![routing("g", &AITCH, lone, false)]), "g", &frame(&AITCH, lone));
    assert!(same(&alone, &off).is_err(), "the H is routed");
    for (n, stand) in stands.into_iter().enumerate() {
        let id = format!("g{}", n + 1);
        if let Err(differs) = same(&sewn(&text, &id, &frame(&AITCH, stand)), &alone) {
            panic!("{id}: {differs}");
        }
    }
}

#[test]
fn req_auto_231_a_glyph_s_trial_plans_count_the_jumps_a_stop_would_hide() {
    // An H 40 mm tall jumps farther than 10 mm inside it as digitized, where its plan has a stop. Its route is
    // chosen by its jumps, which its trial plans count: it is routed with the stops as without them.
    let tall: Vec<(f64, f64)> = AITCH[0].iter().map(|&(x, y)| (x * 2.0, y * 4.0)).collect();
    let sewn_with = |stops: &str, route: bool| {
        let mut aitch = roomy("g", &[&tall], at(0.0, 0.0));
        aitch.params.set(crate::auto::GLYPH_ROUTE, if route { "true" } else { "false" });
        aitch.params.set(crate::auto::STOPS, stops);
        planned(vec![aitch])
    };
    let points = |plan: &StitchPlan| sewn(plan, "g", &frame(&[&tall], at(0.0, 0.0)));
    let digitized = sewn_with("3", false);
    assert!(digitized.stats().stops > 0);
    let routed = points(&sewn_with("0", true));
    assert!(same(&routed, &points(&digitized)).is_err(), "the H is routed");
    assert_eq!(same(&points(&sewn_with("3", true)), &routed), Ok(()));
}

#[test]
fn req_font_053_routing_off_sews_as_digitized() {
    for parts in [&TEE[..], &AITCH[..], &EYE[..]] {
        let off = planned(vec![routing("g", parts, at(3.0, 2.0), false)]);
        let before = unrouted(vec![routing("g", parts, at(3.0, 2.0), true)]);
        assert_eq!(off.blocks, before.blocks);
    }
}

#[test]
fn req_font_052_a_glyph_that_jumps_nowhere_keeps_its_stitches() {
    for parts in [&ELL[..], &BLOCK[..]] {
        let on = planned(vec![routing("g", parts, at(3.0, 2.0), true)]);
        let before = unrouted(vec![routing("g", parts, at(3.0, 2.0), true)]);
        assert_eq!(on.blocks, before.blocks);
    }
}

#[test]
fn req_font_052_a_move_after_a_trim_is_no_jump_between_2_stitches() {
    // An H, which jumps as digitized: since M13.83 a T's columns meet without one (`REQ-AUTO-223`).
    let mut plan = planned(vec![routing("g", &AITCH, at(0.0, 0.0), false)]);
    let before = jumps(&plan);
    assert!(before >= 1);
    // The first jump that leaves a stitch becomes a trim.
    let mut stitches: Vec<&mut _> = plan.blocks.iter_mut().flat_map(|block| block.stitches.iter_mut()).collect();
    let k = (1..stitches.len()).find(|&k| matches!((stitches[k - 1].kind, stitches[k].kind), (StitchKind::Normal, StitchKind::Jump))).unwrap();
    stitches[k].kind = StitchKind::Trim;
    assert_eq!(jumps(&plan), before - 1);
}

#[test]
fn req_font_051_readings_that_dont_pair_up_refuse_nothing_more() {
    let plan = planned(vec![glyph("g", &STEM, at(0.0, 0.0))]);
    let mut meter = Budget::DEFAULT.meter();
    let reading = stitchcraft_plan::thickness::Thickness::of(&plan, &mut meter).unwrap().unwrap();
    let before = BTreeSet::from([ElementId::new("g").unwrap()]);
    let refused = guard::refused(&plan, (vec![reading], &[]), &[], (1.0, before.clone()), &mut meter).unwrap();
    assert_eq!(refused, before);
}

#[test]
fn req_font_054_a_mark_apart_from_its_letter_gets_no_run_across_the_fabric() {
    let plan = planned(vec![routing("g", &EYE, at(0.0, 0.0), true)]);
    let stitches: Vec<_> = plan.blocks.iter().flat_map(|block| &block.stitches).collect();
    // The gap between the stem and its dot runs from 6 mm to 9 mm above the baseline: the needle jumps it.
    let crossing = stitches.windows(2).filter(|pair| {
        let (a, b) = (pair[0], pair[1]);
        a.kind == StitchKind::Normal && b.kind == StitchKind::Normal && (a.at.y() + 7.5).signum() != (b.at.y() + 7.5).signum()
    });
    assert_eq!(crossing.count(), 0);
    assert_eq!(jumps(&plan), 1);
    assert!(stitches.iter().any(|stitch| stitch.at.y() < -9.0) && stitches.iter().any(|stitch| stitch.at.y() > -6.0));
}

#[test]
fn req_font_052_a_route_whose_thickest_spot_at_the_cap_rises_is_not_kept() {
    // A route that sews a stretch twice can raise the glyph's thickest spot without adding a spot at the cap:
    // the same count, a higher peak. Below the cap a higher peak is kept, at the cap it is not.
    let cap = 3.25;
    let sewn = |jumps: usize, thick: usize, most: f64| kept::Sewn { jumps, grids: vec![kept::OnGrid { thick, most }], near: 0.0 };
    let before = sewn(2, 1, 3.3);
    assert!(!sewn(1, 1, 3.31).better_than(&before, cap), "a peak at the cap that rises");
    assert!(sewn(1, 1, 3.3).better_than(&before, cap), "a peak at the cap as high as before");
    assert!(!sewn(1, 2, 3.3).better_than(&before, cap), "a spot more at the cap");
    assert!(!sewn(2, 1, 3.3).better_than(&before, cap), "as many jumps");
    assert!(sewn(1, 0, 3.249).better_than(&sewn(2, 0, 2.0), cap), "a peak that rises below the cap");
    assert!(sewn(1, 0, 3.25).better_than(&sewn(2, 0, 3.25), cap), "a peak at the cap as high as before");
    assert!(!sewn(1, 0, 3.25).better_than(&sewn(2, 0, 3.249), cap), "a peak that reaches the cap");
}

#[test]
fn req_font_052_a_route_is_kept_only_where_it_reads_no_thicker_on_every_shared_grid() {
    // The same glyph read on 2 grids: better on the first, a spot more at the cap on the second.
    let grids = |grids: &[(usize, f64)]| grids.iter().map(|&(thick, most)| kept::OnGrid { thick, most }).collect::<Vec<_>>();
    let before = kept::Sewn { jumps: 2, grids: grids(&[(2, 3.4), (1, 3.3)]), near: 0.0 };
    let routed = |second: (usize, f64)| kept::Sewn { jumps: 1, grids: grids(&[(1, 3.3), second]), near: 0.0 };
    assert!(routed((1, 3.3)).better_than(&before, 3.25));
    assert!(!routed((2, 3.3)).better_than(&before, 3.25), "a spot more on the second grid");
    assert!(!routed((1, 3.31)).better_than(&before, 3.25), "a higher peak on the second grid");
    assert!(!kept::Sewn { jumps: 1, grids: grids(&[(1, 3.3)]), near: 0.0 }.better_than(&before, 3.25), "read on fewer grids");
    // The grids are laid every 0.1 mm across a spot's spacing, from the glyph's pen point.
    let laid = kept::grids(p(-1.0, 2.0));
    assert_eq!(laid.len(), 25);
    let near = |a: Point, b: Point| a.distance(b) < 1e-9;
    assert!(near(laid[0], p(-1.0, 2.0)) && near(laid[1], p(-1.0, 2.1)) && near(laid[5], p(-0.9, 2.0)) && near(laid[24], p(-0.6, 2.4)));
}

#[test]
fn req_font_055_a_route_that_sews_more_thread_past_the_advance_is_not_kept() {
    // Thread near the outline outside the advance, in millimetres: as much as digitized is kept, more is not.
    let sewn = |jumps: usize, near: f64| kept::Sewn { jumps, grids: vec![kept::OnGrid { thick: 0, most: 1.0 }], near };
    assert!(sewn(1, 4.0).better_than(&sewn(2, 4.0), 3.25));
    assert!(!sewn(1, 4.01).better_than(&sewn(2, 4.0), 3.25));
    assert!(sewn(1, 0.0).better_than(&sewn(2, 0.0), 3.25));
}

#[test]
fn req_font_052_a_route_no_thicker_on_its_own_grid_but_thicker_on_another_is_not_kept() {
    // The H's route lays its runs on its stems and its bar. Against a cap above the thickest spot of the route
    // on the grid it lays from its own stitches, the route reaches the cap nowhere there, as the H digitized
    // does not, and jumps nowhere: read on its own grid, it would be kept. On some of the grids it shares with
    // the H digitized it reaches the cap, and the H digitized on none, so it is not. Since M13.83 a T's
    // columns meet without a jump (`REQ-AUTO-223`), so the case is an H. Its route reads 2.43 fills on its own
    // grid, and on the shared grids up to 3.06 where the H digitized reads up to 2.73: the cap lies between,
    // where main's T took the route's own reading.
    let with = |route: bool| {
        let mut element = routing("g", &AITCH, at(0.0, 0.0), route);
        // Its needle 0.1 mm past its strokes' edges, as when it was measured.
        element.params.set(crate::auto::EXTRA_WIDTH, "0.3");
        element.params.set(crate::auto::THICK_CAP_FILLS, "5.9");
        element.params.set(crate::auto::THICK_WARN_FILLS, "5.95");
        planned(vec![element])
    };
    let (whole, off) = (with(true), with(false));
    let fills = stitchcraft_plan::thickness::Measure::Fills;
    let own = |plan: &StitchPlan| stitchcraft_plan::thickness::Thickness::of(plan, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let cap = 2.9;
    assert!(own(&whole).most(fills).value < cap);
    let thick = |plan: &StitchPlan| own(plan).values(fills).iter().filter(|value| **value >= cap).count();
    assert_eq!((thick(&whole), thick(&off), jumps(&whole)), (0, 0, 0));
    assert!(jumps(&off) >= 1);
    let read = |plan: &StitchPlan| {
        let mut meter = Budget::DEFAULT.meter();
        let grids = kept::on_grids(plan, cap, p(0.0, 0.0), &mut meter).unwrap().unwrap().0;
        kept::Sewn { jumps: kept::jumps(plan, &mut meter).unwrap(), grids, near: 0.0 }
    };
    let (routed, digitized) = (read(&whole), read(&off));
    assert!(routed.grids.iter().any(|grid| grid.thick > 0) && digitized.grids.iter().all(|grid| grid.thick == 0));
    assert!(!routed.better_than(&digitized, cap));
}

/// `element`, a glyph, whose frame carries `advance`.
/// `element`, a glyph, placed `at`th in a text whose capitals are 10 mm tall.
fn in_text(mut element: Element, at: usize) -> Element {
    if let Some(Lettered::Glyph(frame)) = element.lettered.take() {
        element.lettered = Some(Lettered::Glyph(frame.with_text(at, 10.0)));
    }
    element
}

fn advancing(mut element: Element, advance: f64) -> Element {
    if let Some(Lettered::Glyph(frame)) = element.lettered.take() {
        element.lettered = Some(Lettered::Glyph(frame.with_advance(advance)));
    }
    element
}

/// The thread the glyph `g` of the rings `parts` standing at (0, 0) sews in `plan` right of `x` in its frame,
/// in millimetres: each stitch's length between 2 normal stitches whose needle points both lie there.
fn sewn_right_of(plan: &StitchPlan, parts: &[&[(f64, f64)]], x: f64) -> f64 {
    let stitches = sewn(plan, "g", &frame(parts, at(0.0, 0.0)));
    let right = |a: Point, b: Point| {
        let (lo, hi) = if a.x() <= b.x() { (a, b) } else { (b, a) };
        if hi.x() <= x {
            0.0
        } else if lo.x() >= x {
            lo.distance(hi)
        } else {
            lo.distance(hi) * (hi.x() - x) / (hi.x() - lo.x())
        }
    };
    stitches.windows(2).filter(|pair| pair.iter().all(|(kind, _)| *kind == StitchKind::Normal)).map(|pair| right(pair[0].1, pair[1].1)).sum()
}

#[test]
fn req_font_055_a_route_adds_no_run_where_the_outline_reaches_past_the_advance() {
    // The H's right stem, from 6.5 mm to 8 mm, lies past an advance of 6.5 mm, where the next glyph's thread
    // can lie. The pieces the route adds within a millimetre of its outline there are left out, and
    // `SC-W1131` says so; with no advance, nothing is left out.
    let said = |element: Element| {
        let outcome = crate::plan(&design(vec![element]), REFERENCE, &Budget::DEFAULT);
        let kept = outcome.diagnostics.iter().filter(|said| said.code == Code::GlyphJumpKept).count();
        (outcome.plan.unwrap(), kept)
    };
    let (free, free_kept) = said(roomy("g", &AITCH, at(0.0, 0.0)));
    let (narrow, narrow_kept) = said(advancing(roomy("g", &AITCH, at(0.0, 0.0)), 6.5));
    let (wide, wide_kept) = said(advancing(roomy("g", &AITCH, at(0.0, 0.0)), 8.0));
    assert_eq!((free_kept, narrow_kept, wide_kept), (0, 1, 0));
    assert_eq!(free.blocks, wide.blocks);
    assert!(sewn_right_of(&narrow, &AITCH, 7.0) < sewn_right_of(&free, &AITCH, 7.0) - 1.0);
    // And the route there, whose re-cut right stem sews more thread past the advance, is not kept: the H
    // sews as digitized.
    let mut unrouted = advancing(roomy("g", &AITCH, at(0.0, 0.0)), 6.5);
    unrouted.params.set(crate::auto::GLYPH_ROUTE, "false");
    assert_eq!(narrow.blocks, said(unrouted).0.blocks);
    // Left of the pen point likewise: the H set 1 mm to the right of its frame's origin reaches past it.
    let shifted: Vec<Vec<(f64, f64)>> = AITCH.iter().map(|ring| ring.iter().map(|&(x, y)| (x - 1.5, y)).collect()).collect();
    let rings: Vec<&[(f64, f64)]> = shifted.iter().map(Vec::as_slice).collect();
    let (_, left_kept) = said(roomy("g", &rings, at(0.0, 0.0)));
    assert_eq!(left_kept, 1);
}

// ---- M15.23 a glyph sewn as lines keeps every stroke (REQ-FONT-066) ----

/// A V of hairlines 0.4 mm wide, 10 mm tall, with a serif 2.6 mm wide atop each arm: a glyph that sews as
/// lines, in parts that meet, and whose right serif reaches to 9.8 mm.
const VEE: [&[(f64, f64)]; 1] = [&[
    (4.8, 0.0),
    (5.2, 0.0),
    (8.7, -9.7),
    (9.8, -9.7),
    (9.8, -10.0),
    (7.2, -10.0),
    (7.2, -9.7),
    (8.3, -9.7),
    (5.0, -1.1),
    (1.7, -9.7),
    (2.8, -9.7),
    (2.8, -10.0),
    (0.2, -10.0),
    (0.2, -9.7),
    (1.3, -9.7),
]];

/// The farthest a needle point of `of` lies from every stitch of `on` sewn between 2 normal stitches, each
/// plan's glyph standing at (0, 0): how much of `of`'s thread `on` leaves unsewn.
fn farthest_unsewn(of: &StitchPlan, on: &StitchPlan) -> f64 {
    let frame = frame(&VEE, at(0.0, 0.0));
    let (of, on) = (sewn(of, "g", &frame), sewn(on, "g", &frame));
    let segments: Vec<(Point, Point)> =
        on.windows(2).filter(|pair| pair.iter().all(|(kind, _)| *kind == StitchKind::Normal)).map(|pair| (pair[0].1, pair[1].1)).collect();
    let to = |q: Point, (a, b): (Point, Point)| {
        let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
        let len = dx * dx + dy * dy;
        let t = if len > 0.0 { (((q.x() - a.x()) * dx + (q.y() - a.y()) * dy) / len).clamp(0.0, 1.0) } else { 0.0 };
        stitchcraft_core::math::hypot(q.x() - a.x() - t * dx, q.y() - a.y() - t * dy)
    };
    let normal = of.iter().filter(|(kind, _)| *kind == StitchKind::Normal);
    normal.map(|&(_, q)| segments.iter().map(|&s| to(q, s)).fold(f64::MAX, f64::min)).fold(0.0, f64::max)
}

#[test]
fn req_font_066_a_glyph_sewn_as_lines_keeps_every_stroke_its_route_passes_twice() {
    // The V sews as lines: a hairline of a text of columns, after an I 1.5 mm wide and 40 mm tall, the text's
    // median stroke (`REQ-FONT-060`). Alone, it would be a text that runs, which sews rows since M15.30
    // (`REQ-FONT-068`). Its right serif reaches past an advance of 9 mm, where the pieces its route adds are left
    // out: the stretches the route runs under and the runs joining its groups, never its own lines.
    let text = |route: bool| {
        let stem: [&[(f64, f64)]; 1] = [&[(0.0, 0.0), (1.5, 0.0), (1.5, -40.0), (0.0, -40.0)]];
        vec![in_text(routing("i", &stem, at(-20.0, 0.0), route), 0), in_text(advancing(routing("g", &VEE, at(0.0, 0.0), route), 9.0), 1)]
    };
    let digitized = planned(text(false));
    let outcome = crate::plan(&design(text(true)), REFERENCE, &Budget::DEFAULT);
    let routed = outcome.plan.unwrap();
    let of_v = sewn(&digitized, "g", &frame(&VEE, at(0.0, 0.0)));
    assert!(of_v.iter().any(|(kind, _)| *kind == StitchKind::Jump), "the V jumps as digitized, so it is routed");
    let unsewn = farthest_unsewn(&digitized, &routed);
    assert!(unsewn < 0.5, "a needle point of the V lies {unsewn:.2} mm from every stitch routed: {:?}", outcome.diagnostics);
}

/// An i of a hairline 0.4 mm wide and 6 mm tall, and its dot, a square 0.5 mm wide 1 mm above it: its dot's centre
/// line is shorter than 2 shortest stitches.
const DOTTED: [&[(f64, f64)]; 2] = [&[(0.0, 0.0), (0.4, 0.0), (0.4, -6.0), (0.0, -6.0)], &[(-0.05, -7.0), (0.45, -7.0), (0.45, -7.5), (-0.05, -7.5)]];

/// The needle points of `plan` sewn between 2 normal stitches higher than `y`, up from the baseline.
fn sewn_above(plan: &StitchPlan, y: f64) -> usize {
    let stitches: Vec<_> = plan.blocks.iter().flat_map(|block| &block.stitches).collect();
    stitches.windows(2).filter(|pair| pair.iter().all(|stitch| stitch.kind == StitchKind::Normal && stitch.at.y() < y)).count()
}

#[test]
fn req_font_067_a_glyphs_dot_too_short_for_its_line_runs_round_its_outline() {
    let outcome = crate::plan(&design(vec![glyph("g", &DOTTED, at(0.0, 0.0))]), REFERENCE, &Budget::DEFAULT);
    let said: Vec<Code> = outcome.diagnostics.iter().map(|said| said.code).collect();
    assert!(said.contains(&Code::TextRuns) && !said.contains(&Code::StrokeTooSmall), "{said:?}");
    let plan = outcome.plan.unwrap();
    assert!(sewn_above(&plan, -6.8) >= 3, "the dot sews round: {:?}", plan.blocks);
    // Its needle points lie round it, not along a line: 0.1 mm or more apart across and up.
    let dot: Vec<Point> =
        plan.blocks.iter().flat_map(|block| &block.stitches).filter(|stitch| stitch.at.y() < -6.8).map(|stitch| stitch.at).collect();
    let spread = |f: fn(Point) -> f64| dot.iter().copied().map(f).fold(f64::MIN, f64::max) - dot.iter().copied().map(f).fold(f64::MAX, f64::min);
    assert!(spread(Point::x) >= 0.1 && spread(Point::y) >= 0.1, "{dot:?}");
}

#[test]
fn req_font_067_lines_twice_the_shortest_stitch_long_run_along_and_shorter_run_round() {
    let shortest = REFERENCE.min_stitch.get();
    let line = |length: f64| crate::normalize::strips::Line { points: vec![p(0.0, 0.0), p(length, 0.0)], closed: false };
    assert!(!crate::auto::letters::round(&[line(2.0 * shortest)], shortest));
    assert!(crate::auto::letters::round(&[line(2.0 * shortest - 0.01)], shortest));
    // Lines are counted together.
    assert!(!crate::auto::letters::round(&[line(shortest), line(shortest)], shortest));
    assert!(crate::auto::letters::round(&[], shortest));
}
