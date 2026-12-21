//! The pieces of letters sewn as rows, sewn the least thick way (`REQ-FONT-070`), and what stays of a glyph
//! sewing the same wherever it stands (`REQ-FONT-047`): glyphs built in code, as `super::tests` builds them.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use stitchcraft_plan::{StitchKind, StitchPlan};

use super::tests::{Stand, at, design, frame, glyph, planned, same, sewn};
use super::*;
use crate::auto::{NARROW_ROWS, ROWS_LEAST_THICK, sewing};
use crate::generators::tatami::{LEAST_THICK, ROWS_ORDER};

/// A letter like an `n`, of strokes 0.4 mm wide, 2 mm wide and 3 mm tall: it sews as rows.
const ENN: [&[(f64, f64)]; 1] = [&[(0.0, 0.0), (0.4, 0.0), (0.4, -2.6), (1.6, -2.6), (1.6, 0.0), (2.0, 0.0), (2.0, -3.0), (0.0, -3.0)]];

/// The glyph `id`, an [`ENN`], at `stand`, its narrow parts sewn as rows, with `auto_rows_least_thick` `least`.
fn enn(id: &str, stand: Stand, least: &str) -> Element {
    let mut element = glyph(id, &ENN, stand);
    element.params.set(NARROW_ROWS, "true");
    element.params.set(ROWS_LEAST_THICK, least);
    element
}

/// A line of `count` [`ENN`]s 3 mm apart, 1 mm between them, with `auto_rows_least_thick` `least`.
fn line(count: usize, least: &str) -> Vec<Element> {
    (0..count).map(|n| enn(&format!("g{n}"), at(3.0 * n as f64, 0.0), least)).collect()
}

/// The jumps and trims of `plan`: each a cut thread.
fn cut(plan: &StitchPlan) -> usize {
    plan.blocks.iter().flat_map(|block| &block.stitches).filter(|stitch| matches!(stitch.kind, StitchKind::Jump | StitchKind::Trim)).count()
}

#[test]
fn req_font_070_digitizing_marks_the_pieces_of_letters_it_sews_as_rows() {
    let marks = |least: &str| {
        let design = design(line(2, least));
        let sewn = sewing(&design, &Budget::DEFAULT, false, None);
        sewn.elements.iter().map(|element| element.params.get(ROWS_ORDER).map(str::to_string)).collect::<Vec<_>>()
    };
    let on = marks("true");
    assert!(!on.is_empty() && on.iter().all(|mark| mark.as_deref() == Some(LEAST_THICK)), "{on:?}");
    // Off, no piece is marked, and each sews its rows as the route does.
    assert!(marks("false").iter().all(Option::is_none));
    // A glyph whose narrow parts don't sew as rows has no piece to mark.
    let design = design(vec![glyph("b", &ENN, at(0.0, 0.0))]);
    assert!(sewing(&design, &Budget::DEFAULT, false, None).elements.iter().all(|element| element.params.get(ROWS_ORDER).is_none()));
}

#[test]
fn req_font_047_off_a_letter_sewn_as_rows_sews_the_same_wherever_it_stands() {
    // Far enough apart that every move between them is cut, as for a letter alone.
    let stands = [at(0.0, 0.0), at(10.63, 0.0), at(21.21, 0.4)];
    let text = planned(stands.iter().enumerate().map(|(n, stand)| enn(&format!("g{n}"), *stand, "false")).collect());
    let lone = at(7.77, 3.1);
    let alone = sewn(&planned(vec![enn("g", lone, "false")]), "g", &frame(&ENN, lone));
    for (n, stand) in stands.into_iter().enumerate() {
        let id = format!("g{n}");
        if let Err(differs) = same(&sewn(&text, &id, &frame(&ENN, stand)), &alone) {
            panic!("{id}: {differs}");
        }
    }
}

#[test]
fn req_font_070_letters_sewn_the_least_thick_way_join_by_sewn_moves() {
    // Each letter starts near the one before and ends near the next, so the moves between them are sewn: alone
    // in its frame each starts and ends where its route does, and every move is cut.
    let (on, off) = (planned(line(6, "true")), planned(line(6, "false")));
    assert!(cut(&on) < cut(&off), "{} against {}", cut(&on), cut(&off));
    // And no letter is lost: every glyph sews.
    for n in 0..6 {
        let id = format!("g{n}");
        let of = |plan: &StitchPlan| sewn(plan, &id, &frame(&ENN, at(3.0 * n as f64, 0.0))).len();
        assert!(of(&on) > 10, "{id}");
    }
}
