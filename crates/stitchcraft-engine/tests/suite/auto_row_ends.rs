//! Automatic digitizing keeps the needle points of the pieces sewn as rows clear of their rows' ends
//! (`REQ-AUTO-230`): each piece of `auto::rows` sews with `clear_row_ends` when the shape's `auto_clear_row_ends`
//! is on, its default. The other fills sew as before, and with the setting off so does everything.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Rect};
use stitchcraft_engine::auto::{ROW_ENDS, digitized};
use stitchcraft_engine::design::{Design, DesignSettings, Element, Shape};
use stitchcraft_plan::StitchPlan;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_testkit::designs::{BLUE, RED, automatic, fill, in_rows, planned, planned_with};
use stitchcraft_testkit::metrics::edge_coverage;

/// An area a square 12 mm across, its sides 0.3 mm off the grid of its rows' needle points, which fills, and a
/// T of strokes 2 mm wide, which sews as rows, both automatic, with the rules `rules`.
fn shapes(rules: &[(&str, &str)]) -> Vec<Element> {
    let square = fill("square", &[&[(0.3, 0.0), (12.3, 0.0), (12.3, 12.0), (0.3, 12.0)]], &RED, rules);
    let tee = [(20.3, 0.0), (40.3, 0.0), (40.3, 2.0), (31.3, 2.0), (31.3, 15.0), (29.3, 15.0), (29.3, 2.0), (20.3, 2.0)];
    let tee = fill("tee", &[&tee], &BLUE, rules);
    vec![automatic(square), in_rows(tee)]
}

/// The value of `clear_row_ends` on each element automatic digitizing makes of `elements`, with whether it is a
/// piece sewn as rows (its rows reach 0.2 mm past their ends, `auto::rows`), but the base layer's.
fn made(elements: Vec<Element>) -> Vec<(bool, Option<String>)> {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let (elements, _) = digitized(&design, &Budget::DEFAULT);
    let fills = elements.iter().filter(|e| matches!(e.shape, Shape::Fill { .. }) && !e.id.as_str().starts_with("stitchcraft:"));
    fills
        .map(|e| {
            (
                e.params.get("fill_underlay") == Some("false") && e.params.get("expand_mm") == Some("0"),
                e.params.get("clear_row_ends").map(str::to_string),
            )
        })
        .collect()
}

/// `elements` with the setting `value` on each.
fn with(mut elements: Vec<Element>, value: &str) -> Vec<Element> {
    for element in &mut elements {
        element.params.set(ROW_ENDS, value);
    }
    elements
}

#[test]
fn req_auto_230_only_the_pieces_sewn_as_rows_keep_their_row_ends_clear() {
    // By default the T's piece sews with the switch on, and the square's fill without it.
    assert_eq!(made(shapes(&[])), [(false, None), (true, Some("true".to_string()))]);
    // Off, neither takes it.
    assert_eq!(made(shapes(&[(ROW_ENDS, "false")])), [(false, None), (true, None)]);
}

/// Checks that no side of `on`'s box lies inside `off`'s, and that none lies more than the shortest stitch outside
/// it: a row reaches out to its own last point where the cleanup of points too near each other left it out.
fn reaches_as_far(off: &StitchPlan, on: &StitchPlan) {
    let (a, b) = (off.bounds().unwrap(), on.bounds().unwrap());
    let sides = |r: Rect| {
        let (c, w, h) = (r.center(), r.width() / 2.0, r.height() / 2.0);
        [c.x() - w, c.y() - h, -(c.x() + w), -(c.y() + h)]
    };
    let most = REFERENCE.min_stitch.get();
    for (before, after) in sides(a).into_iter().zip(sides(b)) {
        assert!(after <= before + 1e-9 && after >= before - most - 1e-9, "{a:?} {b:?}");
    }
}

#[test]
fn req_auto_230_a_wide_fill_sews_as_before_and_a_piece_of_rows_reaches_as_far() {
    let plan = |elements: Vec<Element>| planned(elements).plan.unwrap();
    // The square alone, a wide fill: the same stitches with the setting on as off.
    let square = |value: &str| with(shapes(&[]).into_iter().take(1).collect(), value);
    assert_eq!(plan(square("true")), plan(square("false")));
    // The T, sewn as rows: its stitches change, and its box doesn't move inward.
    let tee = |value: &str| with(shapes(&[]).into_iter().skip(1).collect(), value);
    let (off, on) = (plan(tee("false")), plan(tee("true")));
    assert_ne!(off, on);
    reaches_as_far(&off, &on);
}

#[test]
fn req_auto_230_the_test_pictures_and_a_traced_photo_sew_as_before_or_reach_as_far() {
    // The test pictures as the sheets draw them, their narrow parts as columns and lines: no piece is sewn as
    // rows, and they sew the same with the setting on as off.
    let mut changed = 0;
    for picture in stitchcraft_testkit::pictures::all() {
        let (off, on) = (planned(with(picture.elements.clone(), "false")), planned(with(picture.elements.clone(), "true")));
        assert_eq!(off.plan, on.plan, "{}", picture.name);
        // With their narrow parts as rows, the default for a picture: no side of the box moves inward. The cap
        // may take needle points of a piece sewn as rows, as of any fill digitizing makes (`auto::cap`): the
        // edges the shapes share stay covered once pulled in by the overlap as well as with the setting off
        // (`REQ-AUTO-007`).
        let rows: Vec<Element> = picture
            .elements
            .iter()
            .cloned()
            .map(|e| {
                let mut e = in_rows(e);
                e.params.set("auto_narrow_rows", "true");
                e
            })
            .collect();
        let (off, on) = (planned(with(rows.clone(), "false")).plan.unwrap(), planned(with(rows, "true")).plan.unwrap());
        reaches_as_far(&off, &on);
        let overlap = stitchcraft_testkit::designs::rules().auto_overlap_mm.get();
        let covered = |plan: &StitchPlan| edge_coverage(&picture.edges, plan, overlap);
        assert!(covered(&on) >= covered(&off), "{}: {} against {}", picture.name, covered(&on), covered(&off));
        changed += usize::from(off != on);
    }
    assert!(changed > 0, "a picture sews pieces as rows");
    // The traced pear in the photo style, which fills every shape whole (`REQ-AUTO-222`): no piece is sewn as
    // rows, and it sews the same.
    let pear = |value: &str| {
        let design = stitchcraft_testkit::pictures::pear();
        let elements = with(design.elements().to_vec(), value).into_iter().map(|mut e| {
            e.params.set("auto_stitch", "fill");
            e
        });
        planned_with(elements.collect(), design.settings).plan.unwrap()
    };
    assert_eq!(pear("true"), pear("false"));
}
