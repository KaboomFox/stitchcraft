//! The rules of thin strokes and small letters on glyphs built in code, planned whole (`REQ-FONT-058` to
//! `REQ-FONT-061`): each glyph's outline in its frame, set as lettering sets a font file's text.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use std::sync::Arc;

use stitchcraft_core::{Budget, Code, ElementId, Point};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Role, StitchKind, StitchPlan, Thread};

use crate::design::{Design, DesignSettings, Element, FillRule, Frame, Hints, Lettered, Path, Segment, Shape, Subpath};
use crate::pipeline::{PlanOutcome, plan};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// The outline of the rings `rings`, as they are.
fn outline(rings: &[&[(f64, f64)]]) -> Path {
    let subpaths = rings
        .iter()
        .map(|ring| Subpath {
            start: p(ring[0].0, ring[0].1),
            segments: ring[1..].iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(),
            closed: true,
        })
        .collect();
    Path { subpaths }
}

/// A rectangle from `left` to `right` and from the baseline up to `top`, in a glyph's frame.
fn bar(left: f64, right: f64, top: f64) -> Vec<(f64, f64)> {
    vec![(left, 0.0), (right, 0.0), (right, -top), (left, -top)]
}

/// The automatic glyph `id` of the rings `rings`, the `at`th glyph of a text 8 mm tall, its pen point at
/// `pen` mm along the baseline from (3.5, 20.5), as lettering sets a font file's glyph.
fn glyph(id: &str, rings: &[&[(f64, f64)]], pen: f64, at: Option<usize>) -> Element {
    glyph_of(id, rings, pen, at, 8.0)
}

/// [`glyph`] in a text whose capitals are `height` mm tall.
fn glyph_of(id: &str, rings: &[&[(f64, f64)]], pen: f64, at: Option<usize>, height: f64) -> Element {
    let frame = Frame::at(p(3.5 + pen, 20.5), Arc::new(outline(rings)));
    let frame = match at {
        Some(at) => frame.with_text(at, height),
        None => frame,
    };
    let path = Path { subpaths: frame.outline().subpaths.clone() };
    let placed = Path {
        subpaths: path
            .subpaths
            .iter()
            .map(|s| Subpath {
                start: frame.place(s.start),
                segments: s.segments.iter().map(|g| Segment::Line(frame.place(g.end()))).collect(),
                closed: s.closed,
            })
            .collect(),
    };
    Element {
        id: ElementId::new(id).unwrap(),
        name: Some(id.to_string()),
        shape: Shape::Fill { path: placed, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        // The rules of glyphs' columns, as a text sews them with its narrow parts not as rows (`REQ-AUTO-226`).
        params: [(crate::auto::NARROW_ROWS, "false")].into_iter().collect(),
        automatic: true,
        lettered: Some(Lettered::Glyph(frame)),
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

fn planned(elements: Vec<Element>) -> (StitchPlan, PlanOutcome) {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let outcome = plan(&design, REFERENCE, &Budget::DEFAULT);
    (outcome.plan.clone().unwrap(), outcome)
}

/// The needle points of `plan` sewn in `role`, from `bottom` mm above the foot of the plan's stitches to `top`,
/// the plan's stitches standing on the baseline.
fn points(plan: &StitchPlan, role: Role, (bottom, top): (f64, f64)) -> Vec<Point> {
    let sewn = || plan.blocks.iter().flat_map(|block| &block.stitches).filter(|s| s.kind == StitchKind::Normal);
    let foot = sewn().map(|s| s.at.y()).fold(f64::NEG_INFINITY, f64::max);
    sewn().filter(|s| s.origin.role == role && (foot - top..=foot - bottom).contains(&s.at.y())).map(|s| s.at).collect()
}

/// How far apart along y the middles of the stitches between `points` lie, in order along y.
fn crossings(points: &[Point]) -> Vec<f64> {
    let mut middles: Vec<f64> = points.windows(2).map(|w| (w[0].y() + w[1].y()) / 2.0).collect();
    middles.sort_by(f64::total_cmp);
    middles.windows(2).map(|w| w[1] - w[0]).collect()
}

/// How wide the needle points `points` lie across, from the least x to the greatest.
fn across(points: &[Point]) -> f64 {
    let xs = points.iter().map(|p| p.x());
    xs.clone().fold(f64::NEG_INFINITY, f64::max) - xs.fold(f64::INFINITY, f64::min)
}

/// The kinds of the elements Expand makes of `elements`: satin columns, runs and fills.
fn kinds(elements: Vec<Element>) -> [usize; 3] {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let (expanded, _) = crate::auto::expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    let mut kinds = [0; 3];
    for element in expanded.elements() {
        let satin = element.params.get("satin_column") == Some("true");
        // The outline round a fill sews with the fill.
        let outline = element.id.as_str().contains('~');
        kinds[match element.shape {
            Shape::Fill { .. } => 2,
            Shape::Stroke { .. } if satin => 0,
            Shape::Stroke { .. } if outline => 2,
            Shape::Stroke { .. } => 1,
        }] += 1;
    }
    kinds
}

/// How many of the elements Expand makes of `elements` run along a stroke narrower than `under` mm.
fn runs_under(elements: Vec<Element>, under: f64) -> usize {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let (expanded, _) = crate::auto::expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    let thin = |element: &&Element| matches!(element.shape, Shape::Stroke { width, .. } if width.get() < under);
    expanded.elements().iter().filter(|e| e.params.get("satin_column").is_none() && !e.id.as_str().contains('~')).filter(thin).count()
}

#[test]
fn req_font_058_a_stem_1_71_mm_wide_sews_no_wider_than_2_06_mm() {
    let stem = bar(0.25, 1.96, 8.0);
    let (glyph_plan, _) = planned(vec![glyph("I", &[&stem], 0.0, Some(0))]);
    let wide = across(&points(&glyph_plan, Role::Top, (2.5, 5.5)));
    // 0.171 mm on each side.
    assert!((2.04..=2.06).contains(&wide), "{wide}");
    // The same area as a picture's shape sews 0.4 mm on each side, as before.
    let picture = Element { lettered: None, ..glyph("I", &[&stem], 0.0, Some(0)) };
    let (picture_plan, _) = planned(vec![picture]);
    let wide = across(&points(&picture_plan, Role::Top, (2.5, 5.5)));
    assert!((wide - 2.51).abs() < 0.01, "{wide}");
}

#[test]
fn req_font_059_a_column_1_2_mm_wide_has_no_walk_and_its_crossings_are_0_25_mm_apart() {
    let (plan, _) = planned(vec![glyph("I", &[&bar(0.25, 1.45, 8.0)], 0.0, Some(0))]);
    assert!(points(&plan, Role::Underlay, (-1.0, 9.0)).is_empty());
    // Each stitch crosses the column 0.25 mm on from the one before: across, then on to the next pair 0.5 mm on.
    let steps = crossings(&points(&plan, Role::Top, (1.0, 7.0)));
    assert!(steps.iter().all(|step| *step >= 0.249), "{steps:?}");
    // A picture's column as wide has a walk and its points lie 0.2 mm apart.
    let (picture, _) = planned(vec![Element { lettered: None, ..glyph("I", &[&bar(0.25, 1.45, 8.0)], 0.0, Some(0)) }]);
    assert!(crossings(&points(&picture, Role::Top, (1.0, 7.0))).iter().any(|step| *step < 0.21));
}

/// A stem `wide` mm wide, 8 mm tall, and an N whose diagonal is `diagonal` mm wide across it, between stems as
/// wide, as the glyphs `at` places in a text.
fn i_and_n(wide: f64, diagonal: f64, at: [Option<usize>; 2]) -> Vec<Element> {
    let i = bar(0.3, 0.3 + wide, 8.0);
    // The diagonal runs from the left stem's top to the right stem's foot, 4.5 mm across and 8 tall: its width
    // across is its width along the baseline times 8 over its length.
    let along = diagonal * (4.5_f64 * 4.5 + 64.0).sqrt() / 8.0;
    let (left, right) = (0.3, 0.3 + wide + 4.5);
    let n = vec![
        (left, 0.0),
        (left + wide, 0.0),
        (left + wide, -6.0),
        (right - along, 0.0),
        (right + wide, 0.0),
        (right + wide, -8.0),
        (right, -8.0),
        (right, -2.0),
        (left + along, -8.0),
        (left, -8.0),
    ];
    vec![glyph("glyph-0", &[&i], 0.0, at[0]), glyph("glyph-1", &[&n], 2.5, at[1])]
}

#[test]
fn req_font_060_a_text_sews_its_strokes_alike_and_widens_a_narrow_one() {
    // At 0.95 mm the I's stem ran, and the N's diagonal sewed satin: now both are satin columns.
    // The corners of the N where its diagonal meets its stems are too wide for a column, and fill.
    // The slivers left where the diagonal meets the stems, under a third of the median stroke, run.
    let [satin, run, _] = kinds(i_and_n(0.95, 1.05, [Some(0), Some(1)]));
    assert!(satin >= 3 && run == runs_under(i_and_n(0.95, 1.05, [Some(0), Some(1)]), 0.3), "{satin} {run}");
    // So do glyphs that lettering placed in no text: a row of them is one text.
    let [satin, run, _] = kinds(i_and_n(0.95, 1.05, [None, None]));
    assert!(satin >= 3 && run == runs_under(i_and_n(0.95, 1.05, [None, None]), 0.3), "{satin} {run}");
    // A stem 0.45 mm wide beside one 1 mm wide sews 0.8 mm wide: 0.1 mm on each side and what it lacks shared.
    let (plan, _) = planned(vec![glyph("Il", &[&bar(0.3, 1.3, 8.0), &bar(3.8, 4.25, 6.0)], 0.0, Some(0))]);
    let top = points(&plan, Role::Top, (2.0, 4.0));
    let middle = (top.iter().map(|p| p.x()).fold(f64::INFINITY, f64::min) + top.iter().map(|p| p.x()).fold(f64::NEG_INFINITY, f64::max)) / 2.0;
    let thin: Vec<Point> = top.into_iter().filter(|p| p.x() > middle).collect();
    assert!((across(&thin) - 0.8).abs() < 0.01, "{}", across(&thin));
}

/// 2 glyphs of a stem 1.5 mm wide and 8 mm tall, then one of a stem `thin` mm wide and 6 mm tall: a text whose
/// median stroke is 1.5 mm wide.
fn stems_and(thin: f64) -> Vec<Element> {
    let wide = |id: &str, pen: f64, at: usize| glyph(id, &[&bar(0.3, 1.8, 8.0)], pen, Some(at));
    vec![wide("I", 0.0, 0), wide("H", 3.0, 1), glyph("l", &[&bar(0.3, 0.3 + thin, 6.0)], 6.0, Some(2))]
}

#[test]
fn req_font_060_a_hairline_of_a_text_of_columns_runs_as_any_shape_does() {
    // 0.45 mm, under a third of the 1.5 mm median: it runs, as any shape's stroke narrower than the narrowest
    // satin stroke does.
    assert_eq!(kinds(stems_and(0.45)), [2, 1, 0]);
    // 0.68 mm, 0.45 of the median: it sews a column with its text.
    assert_eq!(kinds(stems_and(0.68)), [3, 0, 0]);
    // An L whose foot falls from 0.7 mm at its stem to 0.1 at its end, 0.4 on average: the foot of the stem's
    // part runs, as any shape's column under the narrowest satin stroke on average, at its widest and its reach.
    let wide = |id: &str, pen: f64, at: usize| glyph(id, &[&bar(0.3, 1.8, 8.0)], pen, Some(at));
    let l = [(0.3, 0.0), (5.0, 0.0), (5.0, -0.1), (1.8, -0.7), (1.8, -8.0), (0.3, -8.0)];
    let [satin, run, fill] = kinds(vec![wide("I", 0.0, 0), wide("H", 3.0, 1), glyph("L", &[&l], 6.0, Some(2))]);
    // Its stem is a column, as a glyph's part is never filled for its uneven width (`REQ-FONT-063`), and its
    // foot runs.
    assert_eq!((satin, run > 0, fill), (3, true, 0));
}

#[test]
fn diag_sc_w1133_a_text_whose_median_stroke_is_under_0_6_mm_sews_rows_whole() {
    // No part sews satin: its narrow parts sew rows (`REQ-FONT-068`; on main it ran along its strokes, no fill).
    let [satin, _, fill] = kinds(i_and_n(0.45, 0.5, [Some(3), Some(4)]));
    assert_eq!((satin, fill > 0), (0, true));
    let (_, outcome) = planned(i_and_n(0.45, 0.5, [Some(3), Some(4)]));
    let said: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::TextRuns).collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].message.starts_with("The text `glyph-0glyph-1` sews its strokes as rows: its median stroke is 0.4"), "{}", said[0].message);
    assert_eq!(said[0].element.as_ref().map(ElementId::as_str), Some("glyph-0"));
    // 2 texts of a glyph each as thin, the second's glyph the first of its text: both run, each said.
    let (_, outcome) = planned(i_and_n(0.45, 0.5, [Some(3), Some(0)]));
    assert_eq!(outcome.diagnostics.iter().filter(|d| d.code == Code::TextRuns).count(), 2);
}

#[test]
fn req_font_060_a_thin_word_in_a_text_of_wider_strokes_sews_columns_as_the_text_does() {
    // A stem 1.2 mm wide 8 mm tall, then 2 glyphs whose stems are 0.5 mm wide and 3 mm tall: a word of its own,
    // they would run. In one text, the text's median stroke is the wide stem's, and every stroke is a column.
    let thin = |id: &str, pen: f64, at: usize| glyph(id, &[&bar(0.3, 0.8, 3.0)], pen, Some(at));
    let text = vec![glyph("I", &[&bar(0.3, 1.5, 8.0)], 0.0, Some(0)), thin("i", 4.0, 1), thin("l", 6.0, 2)];
    let [satin, run, _] = kinds(text);
    assert_eq!((satin, run), (3, 0));
    // The same 2 thin glyphs as a text of their own run, with the wide stem a text of its own.
    let apart = vec![glyph("I", &[&bar(0.3, 1.5, 8.0)], 0.0, Some(0)), thin("i", 4.0, 0), thin("l", 6.0, 1)];
    let [satin, run, _] = kinds(apart);
    assert_eq!((satin, run), (1, 2));
}

#[test]
fn req_font_061_strokes_and_counters_keep_the_narrowest_column_between_them() {
    // 2 stems 0.62 mm wide, 0.9 apart: with 0.1 mm on each side, they would leave 0.7 between them.
    let (plan, _) = planned(vec![glyph("ll", &[&bar(0.3, 0.92, 8.0), &bar(1.82, 2.44, 8.0)], 0.0, Some(0))]);
    let top = points(&plan, Role::Top, (2.5, 5.5));
    let middle = (top.iter().map(|p| p.x()).fold(f64::INFINITY, f64::min) + top.iter().map(|p| p.x()).fold(f64::NEG_INFINITY, f64::max)) / 2.0;
    let (left, right): (Vec<Point>, Vec<Point>) = top.iter().partition(|p| p.x() < middle);
    let gap = right.iter().map(|p| p.x()).fold(f64::INFINITY, f64::min) - left.iter().map(|p| p.x()).fold(f64::NEG_INFINITY, f64::max);
    assert!(gap >= 0.8 - 1e-9, "{gap}");
    // An O whose sides are 0.62 mm wide round a counter 1 mm across keeps the counter as drawn, and is widened
    // outward by what it lacks of 0.8 mm: 0.18 mm. Its corners crowd: after an I, under half of the text's
    // satin thread, it sews by the rules (`REQ-FONT-064`).
    let outer = [(0.3, 0.0), (2.54, 0.0), (2.54, -8.0), (0.3, -8.0)];
    let hole = [(0.92, -0.5), (0.92, -7.5), (1.92, -7.5), (1.92, -0.5)];
    let (plan, _) = planned(vec![stem_i("I", 0.0, 0), glyph("O", &[&outer, &hole], 4.0, Some(1))]);
    let both = points(&plan, Role::Top, (3.0, 5.0));
    // The I's points lie within 2 mm of the left edge sewn, the O's from 3.7 mm on.
    let start = both.iter().map(|p| p.x()).fold(f64::INFINITY, f64::min);
    let top: Vec<Point> = both.into_iter().filter(|p| p.x() > start + 3.0).collect();
    let left = top.iter().map(|p| p.x()).fold(f64::INFINITY, f64::min);
    let inside: Vec<f64> = top.iter().map(|p| p.x() - left).filter(|x| *x > 0.3 && *x < 2.0).collect();
    // The counter lies from 0.5 + 0.3 (the side widened outward by 0.3) to 1.5 + 0.3 from the left edge sewn.
    assert!(inside.iter().all(|x| *x <= 0.81 || *x >= 1.79), "{inside:?}");
    assert!(inside.iter().any(|x| *x <= 0.81) && inside.iter().any(|x| *x >= 1.79), "{inside:?}");
    assert!(across(&top) > 2.24 + 0.3 && across(&top) < 2.7, "{}", across(&top));
}

#[test]
fn diag_sc_w1134_strokes_drawn_nearer_than_the_narrowest_column() {
    let (plan, outcome) = planned(vec![glyph("ll", &[&bar(0.3, 1.5, 8.0), &bar(2.1, 3.3, 8.0)], 0.0, None)]);
    let said: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::LetterStrokesNear).collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].message.starts_with("Strokes of the glyph `ll` are drawn nearer than the narrowest lettering column, 0.8 mm, in 1 place 0."),
        "{}",
        said[0].message
    );
    // In a text, it is said once, for the text, naming each letter once, at the first one's place.
    let ll =
        |id: &str, pen: f64, at: usize| Element { name: Some("ll".into()), ..glyph(id, &[&bar(0.3, 1.5, 8.0), &bar(2.1, 3.3, 8.0)], pen, Some(at)) };
    let (_, outcome) = planned(vec![ll("a", 0.0, 0), ll("b", 5.0, 1)]);
    let said: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::LetterStrokesNear).collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(
        said[0].message,
        "Strokes of the letter `ll` of this text are drawn nearer than the narrowest lettering column, 0.8 mm: no pull compensation is sewn between them, and they may sew into each other."
    );
    assert_eq!(said[0].element.as_ref().map(ElementId::as_str), Some("a"));
    assert!(said[0].at.is_some_and(|at| at.x() > 3.5 && at.x() < 7.0), "{:?}", said[0].at);
    // No compensation between them: they sew 0.6 apart, and 0.12 outside.
    let top = points(&plan, Role::Top, (2.5, 5.5));
    assert!((across(&top) - 3.24).abs() < 0.01, "{}", across(&top));
}

/// A rectangle `w` wide and `h` tall whose top left corner lies at (`x`, `y`) in the study's drawing (y down,
/// the glyph's foot at y 10), moved left by `left`, in a glyph's frame.
fn rect(left: f64, (x, y): (f64, f64), (w, h): (f64, f64)) -> Vec<(f64, f64)> {
    let (x, y) = (x - left, y - 10.0);
    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

/// An E 8 mm tall drawn in rectangles: a stem 1.2 by 8 mm, arms 0.55 mm thick and 4.4, 3.0 and 4.6 mm long
/// from the stem, the top and bottom arms running on 0.6 mm past the stem's left side as slab serifs, and beaks
/// 0.4 by 1.6 mm down from the top arm's end and up from the bottom arm's end.
fn slab_e() -> Element {
    let r = |at: (f64, f64), size: (f64, f64)| rect(1.4, at, size);
    let rings = [
        r((2.0, 2.0), (1.2, 8.0)),
        r((1.4, 2.0), (6.2, 0.55)),
        r((3.2, 5.75), (3.0, 0.55)),
        r((1.4, 9.45), (6.4, 0.55)),
        r((7.2, 2.0), (0.4, 1.6)),
        r((7.4, 8.4), (0.4, 1.6)),
    ];
    let rings: Vec<&[(f64, f64)]> = rings.iter().map(Vec::as_slice).collect();
    glyph("E", &rings, 2.5, Some(1))
}

/// An l 8 mm tall drawn in rectangles: a stem 1.0 by 8 mm, a foot serif 2.6 by 0.42 mm under its middle, and a
/// head serif 1.6 by 0.42 mm to the left at its top.
fn slab_l() -> Element {
    let r = |at: (f64, f64), size: (f64, f64)| rect(2.2, at, size);
    let rings = [r((3.0, 2.0), (1.0, 8.0)), r((2.2, 9.58), (2.6, 0.42)), r((2.4, 2.0), (1.6, 0.42))];
    let rings: Vec<&[(f64, f64)]> = rings.iter().map(Vec::as_slice).collect();
    glyph("l", &rings, 2.5, Some(1))
}

/// A text of an I, a stem 1.2 mm wide and 8 mm tall, and then `letter`.
fn after_i(letter: Element) -> Vec<Element> {
    vec![glyph("I", &[&bar(0.3, 1.5, 8.0)], 0.0, Some(0)), letter]
}

/// The most thread on a spot of `plan`, in fills.
fn thickest(plan: &StitchPlan) -> f64 {
    let reading = stitchcraft_plan::thickness::Thickness::of(plan, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    reading.values(stitchcraft_plan::thickness::Measure::Fills).iter().copied().fold(0.0, f64::max)
}

/// `element` as an automatic shape of the same outline that is no glyph.
fn no_glyph(element: Element) -> Element {
    Element { lettered: None, ..element }
}

/// `value` to the thousandth.
fn thousandths(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

#[test]
fn req_font_063_a_glyph_s_part_is_not_filled_for_the_unevenness_of_its_width() {
    // The E's stem, arms and serifs are a part of 5 centre lines whose width varies by 0.41 of itself: drawn as
    // a picture's shape, that part is filled by the rule `uneven`.
    let (_, outcome) = planned(vec![no_glyph(slab_e())]);
    assert!(outcome.diagnostics.iter().any(|d| d.code == Code::AutoRule && d.message.contains("part 1: uneven")), "{:?}", outcome.diagnostics);
    assert!(kinds(vec![no_glyph(slab_e())])[2] > 0);
    // As a glyph's, it goes by its columns: 7 columns (the I is the eighth), 2 corner pieces too short for a
    // column run, nothing is filled, and the most thread on a spot falls from 3.114 fills. The beaks' ends,
    // cut on the slant, end flat along their cuts (`REQ-FONT-065`). The corner pieces' centre lines are too
    // short for a run along them, so they run round their outlines (`REQ-FONT-067`), where they sewed nothing
    // and the spot read 2.381 fills.
    let (plan, outcome) = planned(after_i(slab_e()));
    assert_eq!(kinds(after_i(slab_e())), [8, 2, 0]);
    // Since M13.83 chose the columns' ends (`REQ-AUTO-223`): 2.570 fills where main read 2.513.
    assert_eq!(thousandths(thickest(&plan)), 2.570);
    assert!(!outcome.diagnostics.iter().any(|d| d.message.contains("uneven")), "{:?}", outcome.diagnostics);
    // No other style sews a glyph otherwise for it: the photo style's `auto_fill_uneven` doesn't hold a glyph.
    assert!(!outcome.diagnostics.iter().any(|d| d.code == Code::AutoStyle), "{:?}", outcome.diagnostics);
    // The l, a stem with a slab serif at its foot and its head, is 3 columns and no fill.
    let (plan, _) = planned(after_i(slab_l()));
    assert_eq!(kinds(after_i(slab_l())), [4, 0, 0]);
    // Since M13.83 chose the columns' ends (`REQ-AUTO-223`): 2.324 fills where main read 2.540.
    assert_eq!(thousandths(thickest(&plan)), 2.324);
}

/// A stroke `width` mm wide from (`x0`, 0) on the baseline to (`x1`, -`tall`), its ends cut level.
fn diagonal(x0: f64, x1: f64, tall: f64, width: f64) -> Vec<(f64, f64)> {
    let half = width / 2.0 * stitchcraft_core::math::hypot(tall, x1 - x0) / tall;
    vec![(x0 - half, 0.0), (x0 + half, 0.0), (x1 + half, -tall), (x1 - half, -tall)]
}

#[test]
fn req_font_062_a_glyph_whose_columns_cross_at_the_limit_keeps_a_picture_s_digitizing() {
    // An X of strokes 2.2 mm wide crossing, after an I, in a text whose warning's limit is `warn` fills. Main's X
    // of strokes 2.0 and 1.6 mm wide reads 2.342 fills by the rules since M13.83 chose its columns' ends
    // (`REQ-AUTO-223`), and as a picture's shape no lower at any limit from 1.5 to 4 fills: it no longer shows
    // the second branch. Of 8 glyphs tried, this X does.
    let text = |warn: &str| {
        let set = |mut element: Element| {
            element.params.set("auto_thick_warn_fills", warn);
            element
        };
        let x = glyph("X", &[&diagonal(0.6, 5.2, 8.0, 2.2), &diagonal(5.2, 0.6, 8.0, 2.2)], 2.5, Some(1));
        vec![set(glyph("I", &[&bar(0.3, 1.5, 8.0)], 0.0, Some(0))), set(x)]
    };
    let told = |outcome: &PlanOutcome| -> Vec<String> {
        outcome.diagnostics.iter().filter(|d| d.code == Code::LettersSewnOtherWay).map(|d| d.message.clone()).collect()
    };
    // Under the default limit, 4 fills, both columns sew by the rules where they cross. Their ends, cut level
    // across the slanted strokes, end flat along their cuts (`REQ-FONT-065`).
    let (plan, outcome) = planned(text("4"));
    // Main's X read 2.696 fills.
    assert_eq!((thousandths(thickest(&plan)), told(&outcome)), (3.061, Vec::<String>::new()));
    // At a limit of 2 fills the rules' crossing reaches it, and as a picture's shape the X reads lower: it keeps
    // that, and the text says so.
    let (plan, outcome) = planned(text("2"));
    // Main's X read 2.351 fills.
    assert_eq!(thousandths(thickest(&plan)), 2.515);
    assert_eq!(
        told(&outcome),
        ["In this text, the letter `X` sews as a picture's shape: by the rules of small lettering, each laid thread on a spot up to the \
          warning's limit, auto_thick_warn_fills, and more than as a picture's shape."]
    );
}

/// The points of an arc round (`cx`, `cy`), `r` mm from it, from `from` to `to` degrees (y down), in 60 steps.
fn arc((cx, cy): (f64, f64), r: f64, (from, to): (f64, f64)) -> Vec<(f64, f64)> {
    use stitchcraft_core::math::{cos, sin, to_radians};
    (0..=60_u32)
        .map(|k| {
            let a = to_radians(from + (to - from) * f64::from(k) / 60.0);
            (cx + r * cos(a), cy + r * sin(a))
        })
        .collect()
}

/// A b of a heavy face: a stem `stem` mm wide and 8 mm tall, and a bowl of radius `bowl` that reaches `into` mm
/// into the stem, its counter a hole `hole` mm across and `tall` mm tall whose centre lies `off` mm right of the
/// bowl's.
fn heavy_b(name: &str, (stem, bowl, into): (f64, f64, f64), (hole, tall, off): (f64, f64, f64), pen: f64, at: usize) -> Element {
    let (cx, cy) = (stem + bowl - into, -bowl);
    // Where the stem's right side meets the bowl, above and below its centre.
    let rise = (bowl * bowl - (cx - stem) * (cx - stem)).sqrt();
    let top = stitchcraft_core::math::to_degrees(stitchcraft_core::math::atan2(-rise, stem - cx));
    let mut ring = vec![(0.0, 0.0), (0.0, -8.0), (stem, -8.0)];
    // From the upper meeting round the right to the lower meeting.
    ring.extend(arc((cx, cy), bowl, (top + 360.0, 360.0 - top)).into_iter().rev());
    ring.push((stem, 0.0));
    let mut counter: Vec<(f64, f64)> =
        arc((0.0, 0.0), 1.0, (0.0, 354.0)).into_iter().map(|(x, y)| (cx + off + x * hole / 2.0, cy + y * tall / 2.0)).collect();
    // A hole winds against its outline, so that the fill rule leaves it out.
    let area = |ring: &[(f64, f64)]| ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f64>();
    if area(&ring).signum() == area(&counter).signum() {
        counter.reverse();
    }
    glyph(name, &[&ring, &counter], pen, Some(at))
}

/// An o: a ring round (2.8, -2.8) `outer` mm from it outside and `inner` mm inside.
fn ring_o(name: &str, (outer, inner): (f64, f64), pen: f64, at: usize) -> Element {
    let ring = arc((outer, -outer), outer, (0.0, 354.0));
    let hole: Vec<(f64, f64)> = arc((outer, -outer), inner, (0.0, 354.0)).into_iter().rev().collect();
    glyph(name, &[&ring, &hole], pen, Some(at))
}

/// A b of a heavy face as [`heavy_b`] draws it: a stem 1.6 mm wide, a bowl 2.8 mm round, and a counter 1 mm
/// across and 4.2 mm tall, so that the bowl's sides are 2.3 mm wide round a turn 0.5 mm round inside.
fn fat_b(name: &str, pen: f64, at: usize) -> Element {
    heavy_b(name, (1.6, 2.8, 0.9), (1.0, 4.2, 0.0), pen, at)
}

/// The letter `name`, a stem 1.2 mm wide and 8 mm tall as an I is, the `at`th glyph of a text.
fn stem_i(name: &str, pen: f64, at: usize) -> Element {
    glyph(name, &[&bar(0.3, 1.5, 8.0)], pen, Some(at))
}

/// What `SC-W1135` says of `outcome`'s texts.
fn other_way(outcome: &PlanOutcome) -> Vec<String> {
    outcome.diagnostics.iter().filter(|d| d.code == Code::LettersSewnOtherWay).map(|d| d.message.clone()).collect()
}

#[test]
fn req_font_064_a_text_of_heavy_bowls_keeps_a_picture_s_digitizing_for_every_glyph() {
    // Each b, d and p is a bowl whose sides, 2.3 mm wide, turn round a counter 0.5 mm round: by the rules its
    // column crowds, where a picture's rules fill the letter for the unevenness of its width. All of the text's
    // satin thread would crowd, so every glyph keeps a picture's digitizing: fills and their outlines and
    // runs, no satin column.
    let heavy = vec![fat_b("b", 0.0, 0), fat_b("d", 8.0, 1), fat_b("p", 16.0, 2)];
    let (plan, outcome) = planned(heavy.clone());
    assert_eq!((kinds(heavy), thousandths(thickest(&plan))), ([0, 27, 6], 3.084));
    assert_eq!(
        other_way(&outcome),
        ["The text `bdp` sews as a picture's shapes: by the rules of small lettering, 100 % of the thread of its satin columns would sew in \
          columns that crowd more than 2 mm of one edge to 1 mm of the other, where a picture's shapes sew none, and their stitches would fan."]
    );
    // With an I among them, a stem of 9.6 mm² of thread that doesn't crowd, the bowls' thread is 87 % of the
    // text's: the I too keeps a picture's digitizing, one column as by the rules.
    let with_i = vec![fat_b("b", 0.0, 0), stem_i("I", 8.0, 1), fat_b("d", 10.5, 2)];
    let (plan, outcome) = planned(with_i.clone());
    assert_eq!((kinds(with_i), thousandths(thickest(&plan))), ([1, 18, 4], 3.24));
    assert_eq!(other_way(&outcome).len(), 1);
    assert!(other_way(&outcome)[0].starts_with("The text `bId` sews as a picture's shapes: by the rules of small lettering, 87 % of"));
    // Each distinct glyph is digitized by the rules, then as a picture's shape: the b and the d are one glyph.
    let design = Design::new(vec![fat_b("b", 0.0, 0), stem_i("I", 8.0, 1), fat_b("d", 10.5, 2)], DesignSettings::default()).unwrap();
    assert_eq!(crate::auto::sewing(&design, &Budget::DEFAULT, false, None).framed.digitized, 4);
}

#[test]
fn req_font_064_a_text_of_stems_and_light_rings_keeps_the_rules() {
    // Stems 1.2 mm wide and rings 0.8 and 0.9 mm wide round counters 2 mm and more round: nothing crowds.
    let plain = vec![stem_i("I", 0.0, 0), ring_o("o", (2.8, 2.0), 2.5, 1), stem_i("l", 9.0, 2), ring_o("c", (2.8, 1.9), 11.5, 3)];
    let (plan, outcome) = planned(plain.clone());
    // Since M13.83 chose the columns' ends (`REQ-AUTO-223`): 1.430 fills where main read 1.496.
    assert_eq!((kinds(plain), thousandths(thickest(&plan)), other_way(&outcome)), ([4, 0, 0], 1.430, Vec::<String>::new()));
}

#[test]
fn req_font_064_one_heavy_bowl_among_five_plain_letters_keeps_the_rules() {
    // The b's crowded thread is under half of the text's: 4 stems of 9.6 mm² each and a ring.
    let one = vec![
        stem_i("I", 0.0, 0),
        stem_i("l", 2.5, 1),
        ring_o("o", (2.8, 2.0), 5.0, 2),
        stem_i("i", 11.5, 3),
        stem_i("j", 14.0, 4),
        fat_b("b", 16.5, 5),
    ];
    let (plan, outcome) = planned(one.clone());
    // Since M13.83 chose the columns' ends (`REQ-AUTO-223`): 2.317 fills where main read 1.940.
    assert_eq!((kinds(one), thousandths(thickest(&plan)), other_way(&outcome)), ([7, 0, 0], 2.317, Vec::<String>::new()));
}

#[test]
fn req_font_064_rings_that_a_picture_s_digitizing_crowds_as_well_keep_the_rules() {
    // Rings 1.9 mm wide round counters 0.9 mm round crowd by the rules and as a picture's shapes alike: what
    // crowds is the letter's own, and the text keeps the rules.
    let rings = vec![ring_o("o", (2.8, 0.9), 0.0, 0), ring_o("O", (2.8, 0.9), 6.5, 1)];
    let (plan, outcome) = planned(rings.clone());
    assert_eq!((kinds(rings), thousandths(thickest(&plan)), other_way(&outcome)), ([2, 0, 0], 3.17, Vec::<String>::new()));
}

/// An open ring of capitals 16 mm tall: its outer edge `outer` mm from the centre and its inner `inner` mm, open
/// on the right between 45° above and below, each end cut `slant` degrees from square, its outer corner turned
/// toward the opening.
fn open_ring(outer: f64, inner: f64, slant: f64) -> Vec<(f64, f64)> {
    use stitchcraft_core::math::{cos, sin, to_radians};
    let (cx, cy) = (outer + 0.5, -outer - 0.5);
    // The outer corner of the end whose inner corner lies at `angle` degrees, the cut turned `turn` degrees off the radius.
    let corner = |angle: f64, turn: f64| {
        let (a, t) = (to_radians(angle), to_radians(angle + turn));
        let (inner_x, inner_y) = (inner * cos(a), inner * sin(a));
        let (dx, dy) = (cos(t), sin(t));
        // |i + s d| = outer: s² + 2 s (i·d) + |i|² - outer² = 0.
        let b = inner_x * dx + inner_y * dy;
        let s = -b + (b * b + outer * outer - inner * inner).sqrt();
        (inner_x + s * dx, inner_y + s * dy)
    };
    let (start, end) = (45.0, 315.0);
    let mut ring = Vec::new();
    let (ox, oy) = corner(start, -slant);
    let first = stitchcraft_core::math::to_degrees(stitchcraft_core::math::atan2(oy, ox));
    let (ex, ey) = corner(end, slant);
    let last = stitchcraft_core::math::to_degrees(stitchcraft_core::math::atan2(ey, ex)).rem_euclid(360.0);
    for k in 0..=90_u32 {
        let a = to_radians(first + (last - first) * f64::from(k) / 90.0);
        ring.push((cx + outer * cos(a), cy - outer * sin(a)));
    }
    for k in 0..=90_u32 {
        let a = to_radians(end + (start - end) * f64::from(k) / 90.0);
        ring.push((cx + inner * cos(a), cy - inner * sin(a)));
    }
    ring
}

/// How far apart the 2 rails of the satin column Expand makes of `element`, after an I, end at its start and
/// at its end: 0 where they meet at a point.
fn rail_ends(element: Element) -> Vec<[f64; 2]> {
    let design = Design::new(after_i(element), DesignSettings::default()).unwrap();
    let (expanded, _) = crate::auto::expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    let ends = |rail: &Subpath| (rail.start, rail.segments.last().map_or(rail.start, |segment| segment.end()));
    expanded
        .elements()
        .iter()
        .filter(|e| e.params.get("satin_column") == Some("true") && e.id.as_str().starts_with('C'))
        .map(|e| {
            let rails = &e.shape.path().subpaths;
            let ((a0, a1), (b0, b1)) = (ends(&rails[0]), ends(&rails[1]));
            [thousandths(a0.distance(b0)), thousandths(a1.distance(b1))]
        })
        .collect()
}

#[test]
fn req_font_065_a_stroke_cut_40_degrees_from_square_ends_flat_along_its_cut() {
    // An open ring 1.6 mm wide, its ends cut 40° from square to the radius at their inner corner: each cut is
    // 1.95 mm long.
    let ring = open_ring(7.5, 5.9, 40.0);
    let c = glyph_of("C", &[&ring], 2.5, Some(1), 16.0);
    let ends = rail_ends(c.clone());
    assert_eq!(ends.len(), 1, "{ends:?}");
    for end in ends[0] {
        assert!((end - 1.95).abs() < 0.01, "{ends:?}");
    }
    // Nothing of it is refused, filled or run.
    let (_, outcome) = planned(after_i(c.clone()));
    assert!(!outcome.diagnostics.iter().any(|d| d.code == Code::GlyphPieceNotColumn), "{:?}", outcome.diagnostics);
    assert_eq!(kinds(after_i(c)), [2, 0, 0]);
    // Cut 60° from square, past 55°, the ends close to a point as any shape's do.
    let pointed = rail_ends(glyph_of("C", &[&open_ring(7.5, 5.9, 60.0)], 2.5, Some(1), 16.0));
    assert!(pointed.iter().flatten().any(|&end| end < 0.01), "{pointed:?}");
}

/// The share of the glyphs `elements` draw that no thread of `plan` covers: of the points every 0.05 mm inside
/// their outlines (even-odd), those farther than half a thread's width from every stitch.
fn bare(elements: &[Element], plan: &StitchPlan) -> f64 {
    let rings: Vec<Vec<Point>> = elements
        .iter()
        .flat_map(|element| match &element.shape {
            Shape::Fill { path, .. } => {
                path.subpaths.iter().map(|s| std::iter::once(s.start).chain(s.segments.iter().map(|g| g.end())).collect()).collect()
            }
            Shape::Stroke { .. } => Vec::new(),
        })
        .collect();
    let inside = |q: Point| {
        let mut odd = false;
        for ring in &rings {
            for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                if (a.y() > q.y()) != (b.y() > q.y()) && q.x() < a.x() + (q.y() - a.y()) / (b.y() - a.y()) * (b.x() - a.x()) {
                    odd = !odd;
                }
            }
        }
        odd
    };
    let mut stitches = Vec::new();
    for block in &plan.blocks {
        for pair in block.stitches.windows(2) {
            if pair.iter().all(|s| s.kind == StitchKind::Normal) {
                stitches.push((pair[0].at, pair[1].at));
            }
        }
    }
    let all: Vec<Point> = rings.iter().flatten().copied().collect();
    // The plan's needle points lie about the design's middle: lined up with the outlines by the middles of both.
    let sewn: Vec<Point> = stitches.iter().flat_map(|&(a, b)| [a, b]).collect();
    let middle = |points: &[Point]| {
        let (xs, ys) = (points.iter().map(|p| p.x()), points.iter().map(|p| p.y()));
        let x = (xs.clone().fold(f64::INFINITY, f64::min) + xs.fold(f64::NEG_INFINITY, f64::max)) / 2.0;
        let y = (ys.clone().fold(f64::INFINITY, f64::min) + ys.fold(f64::NEG_INFINITY, f64::max)) / 2.0;
        (x, y)
    };
    let ((ax, ay), (bx, by)) = (middle(&all), middle(&sewn));
    let stitches: Vec<(Point, Point)> =
        stitches.iter().map(|&(a, b)| (p(a.x() - bx + ax, a.y() - by + ay), p(b.x() - bx + ax, b.y() - by + ay))).collect();
    let near = |q: Point| {
        stitches.iter().any(|&(a, b)| {
            let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
            let t = (((q.x() - a.x()) * dx + (q.y() - a.y()) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
            let (x, y) = (a.x() + t * dx, a.y() + t * dy);
            stitchcraft_core::math::hypot(q.x() - x, q.y() - y) <= stitchcraft_plan::thickness::THREAD / 2.0
        })
    };
    let (x0, x1) = (all.iter().map(|p| p.x()).fold(f64::INFINITY, f64::min), all.iter().map(|p| p.x()).fold(f64::NEG_INFINITY, f64::max));
    let (y0, y1) = (all.iter().map(|p| p.y()).fold(f64::INFINITY, f64::min), all.iter().map(|p| p.y()).fold(f64::NEG_INFINITY, f64::max));
    let (mut points, mut uncovered) = (0, 0);
    let mut y = y0 + 0.025;
    while y < y1 {
        let mut x = x0 + 0.025;
        while x < x1 {
            let q = p(x, y);
            if inside(q) {
                points += 1;
                if !near(q) {
                    uncovered += 1;
                }
            }
            x += 0.05;
        }
        y += 0.05;
    }
    f64::from(uncovered) / f64::from(points.max(1))
}

#[test]
fn req_font_068_a_running_text_s_narrow_parts_sew_rows_with_no_underlay() {
    // A stem 0.45 mm wide and an N of the same stems with a diagonal 0.5 mm wide: the text runs (`REQ-FONT-060`).
    // Its narrow parts sew as a plain tatami fill: no underlay, no pull compensation, no expansion. On main they
    // ran along their middles, and nothing was filled. The I is one narrow part: one fill.
    let text = i_and_n(0.45, 0.5, [Some(3), Some(4)]);
    let [satin, _, fill] = kinds(text.clone());
    assert_eq!((satin, fill > 0), (0, true));
    let design = Design::new(text.clone(), DesignSettings::default()).unwrap();
    let (expanded, _) = crate::auto::expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    let of_i: Vec<&Element> = expanded.elements().iter().filter(|e| e.id.as_str().starts_with("glyph-0")).collect();
    // Its fill keeps the outline run any automatic fill sews along its edge (`auto_fill_outline`), named `#2`.
    let ids: Vec<(&str, bool)> = of_i.iter().map(|e| (e.id.as_str(), matches!(e.shape, Shape::Fill { .. }))).collect();
    assert_eq!(ids, [("glyph-0", true), ("glyph-0#2", false)]);
    for element in expanded.elements().iter().filter(|e| matches!(e.shape, Shape::Fill { .. })) {
        assert_eq!(element.params.get("fill_method"), Some("tatami_fill"), "{:?}", element.params);
        assert_eq!(element.params.get("fill_underlay"), Some("false"));
        assert_eq!(element.params.get("pull_compensation_mm"), Some("0"));
        assert_eq!(element.params.get("expand_mm"), Some("0"));
    }
    let (plan, _) = planned(text);
    let underlay = plan.blocks.iter().flat_map(|block| &block.stitches).filter(|s| s.origin.role == Role::Underlay).count();
    assert_eq!(underlay, 0);
}

#[test]
fn req_font_068_the_thread_covers_a_small_letter() {
    // The same text: its rows reach its strokes' edges, so under 5 % of the letters is left bare. On main a run
    // 0.4 mm wide along a stroke 0.45 to 0.5 mm wide left more than that.
    let text = i_and_n(0.45, 0.5, [Some(3), Some(4)]);
    let (plan, _) = planned(text.clone());
    let left = bare(&text, &plan);
    assert!(left < 0.05, "{left}");
}

#[test]
fn req_font_068_a_dot_too_short_for_its_lines_still_runs_round() {
    // An i of a stem 0.45 mm wide and a dot 0.45 mm square 1 mm above it, after the I and N of a running text:
    // the stem sews rows, and the dot, too short for a run along its middle, runs round its outline
    // (`REQ-FONT-067`), as it did on main.
    let mut text = i_and_n(0.45, 0.5, [Some(3), Some(4)]);
    let dot = [(0.3, -5.0), (0.75, -5.0), (0.75, -5.45), (0.3, -5.45)];
    text.push(glyph("i", &[&bar(0.3, 0.75, 4.0), &dot], 12.0, Some(5)));
    let design = Design::new(text, DesignSettings::default()).unwrap();
    let (expanded, _) = crate::auto::expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    let of_i: Vec<&Element> = expanded.elements().iter().filter(|e| e.id.as_str().starts_with('i')).collect();
    let fills = of_i.iter().filter(|e| matches!(e.shape, Shape::Fill { .. })).count();
    let runs = of_i.iter().filter(|e| matches!(e.shape, Shape::Stroke { .. }) && !e.id.as_str().contains('~')).count();
    assert_eq!((fills, runs), (1, 1), "{of_i:?}");
}

#[test]
fn req_font_068_a_text_that_sews_columns_and_a_picture_s_thin_shape_sew_no_rows() {
    // A text of stems 1.5 mm wide with one 0.45 mm wide: it sews columns, and its hairline still runs as any
    // shape's stroke does (`REQ-FONT-060`).
    assert_eq!(kinds(stems_and(0.45)), [2, 1, 0]);
    assert_eq!(kinds(stems_and(0.68)), [3, 0, 0]);
    // The I and N that run as a text, drawn as a picture's shapes: they run along their middles, as before, and
    // nothing of them is set as rows.
    let picture: Vec<Element> = i_and_n(0.45, 0.5, [None, None]).into_iter().map(no_glyph).collect();
    let [satin, run, _] = kinds(picture.clone());
    assert_eq!((satin, run > 0), (0, true));
    let design = Design::new(picture, DesignSettings::default()).unwrap();
    let (expanded, _) = crate::auto::expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    assert!(expanded.elements().iter().all(|e| e.params.get("fill_underlay") != Some("false")), "{:?}", expanded.elements());
}

/// `elements` with their narrow parts sewn as rows: `auto_narrow_rows` at its default (`REQ-AUTO-226`).
fn in_rows(elements: Vec<Element>) -> Vec<Element> {
    elements
        .into_iter()
        .map(|mut element| {
            element.params.remove(crate::auto::NARROW_ROWS);
            element
        })
        .collect()
}

#[test]
fn req_auto_226_a_glyph_s_columns_and_a_running_text_s_parts_sew_rows() {
    // The text of stems 1.5 mm wide sews 3 satin columns with the rows off, and with them on, its default, 3
    // fills, each glyph one piece.
    assert_eq!(kinds(stems_and(0.68)), [3, 0, 0]);
    assert_eq!(kinds(in_rows(stems_and(0.68))), [0, 0, 3]);
    // The running text's I and N, a fill each, as the rows of a shape: no underlay, 0.2 mm of pull, and no
    // outline run round them.
    let text = in_rows(i_and_n(0.45, 0.5, [Some(3), Some(4)]));
    let design = Design::new(text, DesignSettings::default()).unwrap();
    let (expanded, _) = crate::auto::expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    let ids: Vec<&str> = expanded.elements().iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["glyph-0", "glyph-1"], "{:?}", expanded.elements());
    assert!(expanded.elements().iter().all(|e| e.params.get("pull_compensation_mm") == Some("0.2")));
}

#[test]
fn req_auto_226_a_glyph_s_dot_too_short_for_its_lines_still_runs_round() {
    // The i of a stem and a dot 0.45 mm square, its narrow parts as rows: the stem is a fill, and the dot runs
    // round its outline (`REQ-FONT-067`).
    let dot = [(0.3, -5.0), (0.75, -5.0), (0.75, -5.45), (0.3, -5.45)];
    let mut text = i_and_n(0.45, 0.5, [Some(3), Some(4)]);
    text.push(glyph("i", &[&bar(0.3, 0.75, 4.0), &dot], 12.0, Some(5)));
    let design = Design::new(in_rows(text), DesignSettings::default()).unwrap();
    let (expanded, _) = crate::auto::expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    let of_i: Vec<&Element> = expanded.elements().iter().filter(|e| e.id.as_str().starts_with('i')).collect();
    let fills = of_i.iter().filter(|e| matches!(e.shape, Shape::Fill { .. })).count();
    let runs = of_i.iter().filter(|e| matches!(e.shape, Shape::Stroke { .. })).count();
    assert_eq!((fills, runs), (1, 1), "{of_i:?}");
}

#[test]
fn diag_sc_w1134_a_text_sewn_as_rows_says_how_far_its_rows_reach() {
    // The text of the 2 strokes 0.6 mm apart, its narrow parts sewn as rows: the warning, said once for the text,
    // speaks of the rows, which reach 0.2 mm past each edge (`REQ-AUTO-228`).
    let ll =
        |id: &str, pen: f64, at: usize| Element { name: Some("ll".into()), ..glyph(id, &[&bar(0.3, 1.5, 8.0), &bar(2.1, 3.3, 8.0)], pen, Some(at)) };
    let (_, outcome) = planned(in_rows(vec![ll("a", 0.0, 0), ll("b", 5.0, 1)]));
    let said: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::LetterStrokesNear).collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(
        said[0].message,
        "Strokes of the letter `ll` of this text are drawn nearer than the narrowest lettering column, 0.8 mm: sewn as rows, their rows reach 0.2 mm past each edge, and they may sew into each other."
    );
    // Alone, a glyph says it of itself.
    let (_, outcome) = planned(in_rows(vec![glyph("ll", &[&bar(0.3, 1.5, 8.0), &bar(2.1, 3.3, 8.0)], 0.0, None)]));
    let said: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::LetterStrokesNear).collect();
    assert!(said.len() == 1 && said[0].message.contains("apart: sewn as rows, their rows reach 0.2 mm"), "{said:?}");
}
