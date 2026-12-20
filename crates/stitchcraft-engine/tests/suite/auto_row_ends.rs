//! Automatic digitizing keeps its fills' needle points clear of their rows' ends (`REQ-AUTO-230`): each fill it
//! makes sews with `clear_row_ends` when the shape's `auto_clear_row_ends` is on, its default, and as before when
//! it is off.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::Budget;
use stitchcraft_engine::auto::{ROW_ENDS, digitized};
use stitchcraft_engine::design::{Design, DesignSettings, Element, Shape};
use stitchcraft_testkit::designs::{BLUE, RED, along, automatic, fill, planned, polylines, widened};

/// A square 12 mm across, its sides 0.3 mm off the grid of its rows' needle points, which sews as a fill, and a line 1.5 mm wide, which sews as a
/// satin column, both automatic, with the rules `rules`.
fn shapes(rules: &[(&str, &str)]) -> Vec<Element> {
    let square = fill("square", &[&[(0.3, 0.0), (12.3, 0.0), (12.3, 12.0), (0.3, 12.0)]], &RED, rules);
    let line = widened(along("line", polylines(&[&[(16.0, 0.0), (16.0, 12.0)]]), &BLUE, rules), 1.5);
    vec![automatic(square), automatic(line)]
}

/// The value of `clear_row_ends` on each element automatic digitizing makes of [`shapes`], with whether it is a
/// fill, but the base layer's: it sews no rows of a fill but underlay (`REQ-AUTO-028`).
fn made(rules: &[(&str, &str)]) -> Vec<(bool, Option<String>)> {
    let design = Design::new(shapes(rules), DesignSettings::default()).unwrap();
    let (elements, _) = digitized(&design, &Budget::DEFAULT);
    elements
        .iter()
        .filter(|e| !e.id.as_str().starts_with("stitchcraft:"))
        .map(|e| (matches!(e.shape, Shape::Fill { .. }), e.params.get("clear_row_ends").map(str::to_string)))
        .collect()
}

#[test]
fn req_auto_230_the_fills_automatic_digitizing_makes_keep_their_row_ends_clear() {
    // By default the square's fill sews with the switch on; the line's column, which sews no rows of a fill,
    // doesn't take it.
    let on = made(&[]);
    assert_eq!(on.iter().filter(|(fill, _)| *fill).count(), 1, "a fill and a column: {on:?}");
    assert_eq!(on.len(), 2, "a fill and a column: {on:?}");
    for (fill, clear) in &on {
        assert_eq!(clear.as_deref(), fill.then_some("true"), "{on:?}");
    }
    // Off, no element takes it.
    assert!(made(&[(ROW_ENDS, "false")]).iter().all(|(_, clear)| clear.is_none()));
}

#[test]
fn req_auto_230_off_sews_as_the_same_fill_drawn_by_hand_without_it() {
    // Off, the shapes sew as before; on, their fill's rows end otherwise. A fill drawn by hand, not automatic,
    // sews as its settings say whatever the rule's setting.
    let plan = |rules: &[(&str, &str)]| planned(shapes(rules)).plan.unwrap();
    assert_ne!(plan(&[]), plan(&[(ROW_ENDS, "false")]));
    let by_hand = |rules: &[(&str, &str)]| planned(vec![fill("square", &[&[(0.3, 0.0), (12.3, 0.0), (12.3, 12.0), (0.3, 12.0)]], &RED, rules)]);
    assert_eq!(by_hand(&[]).plan, by_hand(&[(ROW_ENDS, "true")]).plan);
}
