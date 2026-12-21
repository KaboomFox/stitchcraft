//! The letters of a text that overlap sew once (`REQ-FONT-069`), and a glyph filled whole sews as rows
//! (`REQ-AUTO-229`): glyphs built in code, set as lettering sets a font file's text.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use std::convert::Infallible;
use std::sync::Arc;

use stitchcraft_core::{Budget, Code, ElementId, Point};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{Rgb, StitchKind, StitchPlan, Thread};

use super::{Apart, OVERLAP_MM2, joined, joins_of, said};
use crate::auto::{NARROW_ROWS, STITCH};
use crate::common::TRIM_AFTER;
use crate::design::{Clip, Design, DesignSettings, Element, FillRule, Frame, Hints, Lettered, Path, Segment, Shape, Subpath};
use crate::generators::pull::PULL_COMPENSATION;
use crate::generators::tatami::FILL_UNDERLAY;
use crate::normalize::region::ops;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// A rectangle in a glyph's frame from `left` to `right` along its baseline and from the baseline up to `top`.
fn bar(left: f64, right: f64, top: f64) -> Vec<(f64, f64)> {
    vec![(left, 0.0), (right, 0.0), (right, -top), (left, -top)]
}

/// The outline of the rings `rings`.
fn outline(rings: &[Vec<(f64, f64)>]) -> Path {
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

/// The automatic glyph `id`, the `at`th of its text, of the rings `rings` in its frame, whose pen point is
/// `origin` and whose baseline runs along `along`, with the settings `params`: as lettering sets a font
/// file's glyph, its rows on by default.
fn glyph_at(id: &str, rings: &[Vec<(f64, f64)>], (origin, along): (Point, [f64; 2]), at: usize, params: &[(&str, &str)]) -> Element {
    let frame = Frame::new(origin, along, Arc::new(outline(rings))).unwrap().with_text(at, 8.0).with_advance(5.0);
    let Ok(path) = frame.outline().map(|local| Ok::<_, Infallible>(frame.place(local)));
    Element {
        id: ElementId::new(id).unwrap(),
        name: Some(id.to_string()),
        shape: Shape::Fill { path, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        params: params.iter().copied().collect(),
        automatic: true,
        lettered: Some(Lettered::Glyph(frame)),
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// [`glyph_at`] on a straight baseline 20 mm down, its pen point `pen` mm along it.
fn glyph(id: &str, rings: &[Vec<(f64, f64)>], pen: f64, at: usize, params: &[(&str, &str)]) -> Element {
    glyph_at(id, rings, (p(pen, 20.0), [1.0, 0.0]), at, params)
}

/// A bar 1.2 mm tall from `left` to `right` along its frame, its top 1.2 mm above the baseline: a connecting
/// stroke of a script.
fn stroke(left: f64, right: f64) -> Vec<(f64, f64)> {
    bar(left, right, 1.2)
}

/// The design of `elements` whose plan keeps the design's coordinates.
fn design(elements: Vec<Element>) -> Design {
    Design::new(elements, DesignSettings { origin: Some(p(0.0, 0.0)), ..DesignSettings::default() }).unwrap()
}

/// The glyphs of the design that joining makes of `elements`: their names.
fn names(elements: Vec<Element>) -> Vec<String> {
    let design = design(elements);
    let (out, _) = joined(&design, &Budget::DEFAULT);
    let elements = out.as_ref().map_or(design.elements(), |out| out.elements());
    elements.iter().map(|e| e.name.clone().unwrap_or_default()).collect()
}

fn planned(elements: Vec<Element>) -> StitchPlan {
    let outcome = crate::plan(&design(elements), REFERENCE, &Budget::DEFAULT);
    outcome.plan.unwrap_or_else(|| panic!("{:?}", outcome.diagnostics))
}

/// The box round the needle points of `plan`: least x, least y, greatest x, greatest y.
fn extent(plan: &StitchPlan) -> [f64; 4] {
    let sewn = plan.blocks.iter().flat_map(|block| &block.stitches).filter(|s| s.kind == StitchKind::Normal);
    sewn.fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |[x0, y0, x1, y1], s| {
        [x0.min(s.at.x()), y0.min(s.at.y()), x1.max(s.at.x()), y1.max(s.at.y())]
    })
}

/// 2 letters joined by a stroke: the first's stroke reaches `reach` mm into the second, which starts 5 mm on.
fn word(reach: f64, first: &[(&str, &str)], second: &[(&str, &str)], at: usize) -> Vec<Element> {
    let a = glyph("a", &[bar(0.0, 1.2, 6.0), stroke(1.2, 5.0 + reach)], 0.0, 0, first);
    let b = glyph("b", &[bar(0.0, 1.2, 6.0), stroke(1.2, 3.0)], 5.0, at, second);
    vec![a, b]
}

#[test]
fn req_font_069_glyphs_of_a_text_that_overlap_sew_as_one_glyph() {
    // The first letter's stroke reaches 0.5 mm into the second's stem: 0.6 mm² in common.
    let elements = word(0.5, &[], &[(TRIM_AFTER, "true")], 1);
    let areas: Vec<Vec<_>> = elements.iter().map(|e| super::area(e, &mut Budget::DEFAULT.meter()).unwrap().unwrap()).collect();
    let (out, said) = joined(&design(elements), &Budget::DEFAULT);
    let out = out.unwrap();
    assert!(said.is_empty(), "{said:?}");
    let [one] = out.elements() else { panic!("{:?}", out.elements()) };
    assert_eq!((one.name.as_deref(), one.id.as_str(), one.params.get(TRIM_AFTER)), (Some("ab"), "a", Some("true")));
    // Its outline is the union of theirs: their areas, less what they share once.
    let Shape::Fill { path, rule, .. } = &one.shape else { panic!() };
    let union = crate::auto::parts_of(path, *rule, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let common = ops::intersection(&areas[0], &areas[1], &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let sum = ops::area_of(&areas[0]) + ops::area_of(&areas[1]) - ops::area_of(&common);
    assert!((ops::area_of(&union) - sum).abs() < 1e-6, "{} against {sum}", ops::area_of(&union));
    assert_eq!(union.len(), 1);
    // In the first glyph's frame, and moving the pen as far as the second does.
    let Some(Lettered::Glyph(frame)) = &one.lettered else { panic!() };
    assert_eq!((frame.origin(), frame.advance(), frame.text()), (p(0.0, 20.0), Some(10.0), Some((0, 8.0))));
    let Ok(placed) = frame.outline().map(|local| Ok::<_, Infallible>(frame.place(local)));
    assert!(placed.points().zip(path.points()).all(|(a, b)| (a.x() - b.x()).abs() < 1e-9 && (a.y() - b.y()).abs() < 1e-9));
}

#[test]
fn req_font_069_a_joined_word_sews_one_layer_of_rows_at_its_join() {
    // The stroke reaches 1 mm into the next stem. Apart, as 2 texts, both glyphs sew rows over the join; joined,
    // once. Both read the same thread elsewhere.
    // Apart, the first reaches under the second as any neighbours do, so the join reads less than twice. The
    // join is where the glyphs apart read thickest: there the joined word lays less thread by more than a tenth
    // of a fill (1.35 fills against 2.58 on the machine's grid). The joined word reads thickest elsewhere, on its
    // stem, and with its rows' ends clear (`REQ-AUTO-230`) the measure reads the same thread there higher than
    // without, by how it steps its stitches.
    let (joined, apart) = (planned(word(1.0, &[], &[], 1)), planned(word(1.0, &[], &[], 0)));
    let reading = |plan: &StitchPlan| Thickness::of(plan, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let join = reading(&apart).most(Measure::Fills);
    let there = reading(&joined).at(Measure::Fills, join.at);
    assert!(join.value > there + 0.1, "joined {there}, apart {} at the join", join.value);
}

#[test]
fn req_font_069_a_joined_word_is_the_size_of_the_word_sewn_apart() {
    // Joining places and scales nothing: the needle points of a joined word lie where the 2 letters' do sewn
    // apart, within the room each letter's own start and end take (a stitch, 0.3 mm).
    let joined = extent(&planned(word(1.0, &[], &[], 1)));
    let apart = extent(&planned(word(1.0, &[], &[], 0)));
    for (j, a) in joined.iter().zip(&apart) {
        assert!((j - a).abs() <= 0.3, "joined {joined:?}, apart {apart:?}");
    }
}

#[test]
fn req_font_069_glyphs_that_only_touch_stay_apart() {
    // A stroke 1.2 mm tall reaching `w` mm into the next stem shares 1.2 w mm²: the bound is a strip
    // OVERLAP_MM2 / 1.2 mm wide.
    let strip = OVERLAP_MM2 / 1.2;
    assert_eq!(names(word(strip * 0.95, &[], &[], 1)), ["a", "b"]);
    assert_eq!(names(word(strip * 1.05, &[], &[], 1)), ["ab"]);
}

#[test]
fn req_font_069_an_overlap_of_exactly_the_bound_stays_apart() {
    // The region code puts points on its grid, so no drawing shares exactly the bound: the comparison is.
    assert!(!super::overlaps(OVERLAP_MM2));
    assert!(super::overlaps(OVERLAP_MM2 + 1e-12));
}

#[test]
fn req_font_069_glyphs_that_differ_stay_apart() {
    let reach = 1.0;
    let red = |mut glyphs: Vec<Element>| {
        glyphs[1].thread = Thread::new(Rgb::new(200, 0, 0));
        glyphs
    };
    assert_eq!(names(red(word(reach, &[], &[], 1))), ["a", "b"], "thread");
    assert_eq!(names(word(reach, &[], &[("fill_underlay", "false")], 1)), ["a", "b"], "settings");
    let clipped = |mut glyphs: Vec<Element>| {
        glyphs[1].clips = vec![Clip::of(outline(&[bar(-50.0, 50.0, 50.0)]), FillRule::NonZero)];
        glyphs
    };
    assert_eq!(names(clipped(word(reach, &[], &[], 1))), ["a", "b"], "clips");
    // A trim after one of them is no setting it sews by: they join, and the trim follows the last.
    assert_eq!(names(word(reach, &[(TRIM_AFTER, "true")], &[], 1)), ["ab"], "trim");
    // The second starts a text of its own.
    assert_eq!(names(word(reach, &[], &[], 0)), ["a", "b"], "texts");
}

#[test]
fn req_font_069_glyphs_whose_rules_sew_no_rows_stay_apart() {
    let off = [(NARROW_ROWS, "false")];
    assert_eq!(names(word(1.0, &off, &off, 1)), ["a", "b"], "rows off");
    let named = [(STITCH, "fill")];
    assert_eq!(names(word(1.0, &named, &named, 1)), ["a", "b"], "a stitch named");
    // A stroke is no area: it joins nothing.
    let mut glyphs = word(1.0, &[], &[], 1);
    let Shape::Fill { path, .. } = glyphs[1].shape.clone() else { panic!() };
    glyphs[1].shape =
        Shape::Stroke { path, width: stitchcraft_core::Mm::new(1.0).unwrap(), join: crate::design::Join::Round, cap: crate::design::Cap::Round };
    assert_eq!(names(glyphs), ["a", "b"], "stroke");
    // Settings that don't read leave the glyph to the rules' own diagnostic.
    assert_eq!(names(word(1.0, &[], &[(NARROW_ROWS, "maybe")], 1)), ["a", "b"], "unread");
}

#[test]
fn req_font_069_each_text_joins_its_own_letters() {
    // A text of one letter, then a text of 2 that overlap: the second text's letters join.
    let lone = glyph("x", &[bar(0.0, 1.2, 6.0)], -30.0, 0, &[]);
    let word = word(1.0, &[], &[], 1);
    assert_eq!(names([vec![lone], word].concat()), ["x", "ab"]);
}

#[test]
fn req_font_069_only_automatic_glyphs_join() {
    let mut shape = word(1.0, &[], &[], 1);
    shape[1].lettered = None;
    assert_eq!(names(shape), ["a", "b"], "a shape that is no glyph");
    let mut set = word(1.0, &[], &[], 1);
    set[1].automatic = false;
    assert_eq!(names(set), ["a", "b"], "a glyph set by hand");
    // Nothing joins: the design is left as it is.
    assert!(joined(&design(word(-1.0, &[], &[], 1)), &Budget::DEFAULT).0.is_none());
}

#[test]
fn req_font_069_a_text_on_a_path_joins_in_its_first_glyph_s_frame() {
    // Each glyph turned as a path turns it, the second more than the first; their placed outlines overlap.
    let a = glyph_at("a", &[bar(0.0, 1.2, 6.0), stroke(1.2, 6.0)], (p(0.0, 20.0), [1.0, 0.1]), 0, &[]);
    let b = glyph_at("b", &[bar(0.0, 1.2, 6.0), stroke(1.2, 3.0)], (p(5.0, 20.6), [1.0, 0.3]), 1, &[]);
    let whole = |e: &Element| crate::auto::parts_of(e.shape.path(), FillRule::NonZero, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let (pa, pb) = (whole(&a), whole(&b));
    let (out, _) = joined(&design(vec![a, b]), &Budget::DEFAULT);
    let out = out.unwrap();
    let [one] = out.elements() else { panic!() };
    let Some(Lettered::Glyph(frame)) = &one.lettered else { panic!() };
    assert_eq!(frame.along(), Frame::new(p(0.0, 20.0), [1.0, 0.1], Arc::new(Path::default())).unwrap().along());
    // The joined area is the word, wherever its letters were turned.
    let union = ops::union([pa.as_slice(), pb.as_slice()], &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    assert!((ops::area_of(&whole(one)) - ops::area_of(&union)).abs() < 1e-6);
}

#[test]
fn req_font_069_letters_set_apart_by_their_spacing_stay_apart() {
    // Letter spacing moves the second letter's pen 1 mm on: the stroke that reached 0.5 mm into it now ends 0.5
    // mm short.
    let mut glyphs = word(0.5, &[], &[], 1);
    glyphs[1] = glyph("b", &[bar(0.0, 1.2, 6.0), stroke(1.2, 3.0)], 6.0, 1, &[]);
    assert_eq!(names(glyphs), ["a", "b"]);
}

#[test]
fn req_font_069_each_line_of_a_text_joins_its_own_letters() {
    // 2 lines of one text, 10 mm apart: each line's 2 letters join, and the lines don't.
    let line = |pen: f64, down: f64, at: usize, ids: [&str; 2]| {
        vec![
            glyph_at(ids[0], &[bar(0.0, 1.2, 6.0), stroke(1.2, 6.0)], (p(pen, 20.0 + down), [1.0, 0.0]), at, &[]),
            glyph_at(ids[1], &[bar(0.0, 1.2, 6.0), stroke(1.2, 3.0)], (p(pen + 5.0, 20.0 + down), [1.0, 0.0]), at + 1, &[]),
        ]
    };
    assert_eq!(names([line(0.0, 0.0, 0, ["a", "b"]), line(0.0, 10.0, 2, ["c", "d"])].concat()), ["ab", "cd"]);
}

#[test]
fn req_font_069_glyphs_that_overlap_through_a_third_are_one_group_where_the_first_stood() {
    // a overlaps c, b lies apart between them in the order: a and c are one glyph where a stood, then b.
    let a = glyph("a", &[bar(0.0, 1.2, 6.0), stroke(1.2, 13.0)], 0.0, 0, &[]);
    let b = glyph("b", &[bar(0.0, 1.2, 6.0).into_iter().map(|(x, y)| (x, y - 8.0)).collect()], 5.0, 1, &[]);
    let c = glyph("c", &[bar(0.0, 1.2, 6.0)], 12.0, 2, &[]);
    assert_eq!(names(vec![a, b, c]), ["ac", "b"]);
    // A chain: each overlaps the next.
    let chain: Vec<Element> = (0..3).map(|n| glyph(&format!("g{n}"), &[bar(0.0, 1.2, 6.0), stroke(1.2, 6.0)], 5.0 * n as f64, n, &[])).collect();
    assert_eq!(names(chain), ["g0g1g2"]);
}

#[test]
fn req_auto_229_a_glyph_filled_whole_sews_rows() {
    // A block 10 mm square has no part narrow enough to sew along its middle.
    let block = || glyph("o", &[bar(0.0, 10.0, 10.0)], 0.0, 0, &[]);
    let designed = design(vec![block()]);
    let sewing = crate::auto::sewing(&designed, &Budget::DEFAULT, false, None);
    // The design's base layer aside, the glyph is one fill.
    let fills: Vec<&Element> = sewing.elements.iter().filter(|e| e.id.as_str() == "o" || e.id.as_str().starts_with("o#2")).collect();
    let [fill] = fills.as_slice() else { panic!("{fills:?}") };
    assert_eq!((fill.params.get(FILL_UNDERLAY), fill.params.get(PULL_COMPENSATION)), (Some("false"), Some("0.2")));
    assert!(!matches!(fill.lettered, Some(Lettered::Glyph(_))), "a piece of rows, not the glyph itself");
    // With rows off it sews as itself, a fill with a run round its outline and no row pull, as before. On a design
    // with a base layer neither has an underlay of its own: the base layer is it.
    let off = glyph("o", &[bar(0.0, 10.0, 10.0)], 0.0, 0, &[(NARROW_ROWS, "false")]);
    let designed = design(vec![off]);
    let sewing = crate::auto::sewing(&designed, &Budget::DEFAULT, false, None);
    assert!(sewing.elements.iter().any(|e| matches!(e.shape, Shape::Stroke { .. })), "{:?}", sewing.elements);
    let own = sewing.elements.iter().find(|e| e.id.as_str() == "o").unwrap();
    assert_eq!((own.params.get(PULL_COMPENSATION), matches!(own.lettered, Some(Lettered::Glyph(_)))), (None, true));
}

#[test]
fn req_auto_229_a_glyph_filled_whole_sews_wider_by_its_rows_pull_and_no_taller() {
    // Its rows reach 0.2 mm past each side, where its outline run lay on the edge; its top and bottom are its
    // first and last rows, inside the edge, where the run lay on it.
    let rows = extent(&planned(vec![glyph("o", &[bar(0.0, 10.0, 10.0)], 0.0, 0, &[])]));
    let fill = extent(&planned(vec![glyph("o", &[bar(0.0, 10.0, 10.0)], 0.0, 0, &[(NARROW_ROWS, "false")])]));
    let size = |[x0, y0, x1, y1]: [f64; 4]| (x1 - x0, y1 - y0);
    let ((rows_wide, rows_tall), (fill_wide, fill_tall)) = (size(rows), size(fill));
    assert!((rows_wide - (fill_wide + 0.4)).abs() < 0.05, "rows {rows_wide}, fill {fill_wide}");
    assert!(rows_tall <= fill_tall && fill_tall - rows_tall < 0.25, "rows {rows_tall}, fill {fill_tall}");
}

#[test]
fn req_auto_229_a_shape_that_is_no_glyph_sews_as_before() {
    let mut block = glyph("o", &[bar(0.0, 10.0, 10.0)], 0.0, 0, &[]);
    block.lettered = None;
    let designed = design(vec![block]);
    let sewing = crate::auto::sewing(&designed, &Budget::DEFAULT, false, None);
    assert!(sewing.elements.iter().any(|e| matches!(e.shape, Shape::Stroke { .. })), "{:?}", sewing.elements);
}

#[test]
fn req_auto_229_a_glyph_with_no_parts_sews_as_itself() {
    let element = glyph("o", &[bar(0.0, 10.0, 10.0)], 0.0, 0, &[]);
    let rules = crate::auto::AutoParams::defaults();
    assert!(super::whole(
        &element,
        &[crate::normalize::region::Polygon { outline: vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 0.0)], holes: Vec::new() }],
        &rules
    ));
    assert!(!super::whole(&element, &[], &rules));
}

#[test]
fn diag_sc_w0930_letters_whose_join_needs_more_work_than_the_budget_sew_apart() {
    let budget = Budget { max_work: 3, ..Budget::DEFAULT };
    let outcome = crate::plan(&design(word(1.0, &[], &[], 1)), REFERENCE, &budget);
    let said: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::LettersSewnApart).collect();
    assert_eq!(said.iter().map(|d| d.element.as_ref().map(ElementId::as_str)).collect::<Vec<_>>(), [Some("a")]);
    assert_eq!(
        said.iter().map(|d| d.to_string()).collect::<Vec<_>>(),
        ["warning SC-W0930: Joining the letters of this text that overlap needed more than the work budget of 3 units, so each of its \
          letters sews alone, and where they overlap both sew."]
    );
}

#[test]
fn a_region_the_join_cannot_build_is_a_bug_said_as_such() {
    let first = glyph("a", &[bar(0.0, 1.2, 6.0)], 0.0, 0, &[]);
    let said = said(&Apart::Unjoined, &first, 10);
    assert_eq!(said.element.as_ref().map(ElementId::as_str), Some("a"));
    assert_eq!(
        said.to_string(),
        "error SC-E0009: Joining the letters of this text that overlap, the edges of a region could not be joined into rings, so each \
         of its letters sews alone, and where they overlap both sew. This is a bug in StitchCraft."
    );
    assert_eq!(Apart::from(stitchcraft_core::Exhausted::Work), Apart::Work);
    let none: Vec<(Vec<usize>, Element)> = joins_of(&[], &mut Budget::DEFAULT.meter()).unwrap();
    assert!(none.is_empty());
}
