//! The letters of a text joined at their foot (`REQ-FONT-071`), planned: glyphs built in code, as `super::tests` builds
//! them.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use stitchcraft_plan::{Rgb, Role, Stitch, StitchKind, StitchPlan, Thread};

use super::tests::{Stand, at, glyph, planned};
use super::*;
use crate::auto::{JOIN_LETTERS, NARROW_ROWS};
use crate::common::TRIM_AFTER;

/// A rectangle's ring in a glyph's frame, from `x` on the height `y` up, `w` wide and `h` high.
fn block(x: f64, y: f64, w: f64, h: f64) -> [(f64, f64); 4] {
    [(x, -y), (x + w, -y), (x + w, -y - h), (x, -y - h)]
}

/// The glyph `id` of the rings `parts` at `stand`, its narrow parts sewn as rows, with `auto_join_letters` `join`.
fn letter(id: &str, parts: &[&[(f64, f64)]], stand: Stand, join: &str) -> Element {
    let mut element = glyph(id, parts, stand);
    element.params.set(NARROW_ROWS, "true");
    element.params.set(JOIN_LETTERS, join);
    element
}

/// An `l`, 1.2 mm wide and 6 mm high.
fn ell(id: &str, x: f64, join: &str) -> Element {
    letter(id, &[&block(0.0, 0.0, 1.2, 6.0)], at(x, 0.0), join)
}

/// An `i`, its stem 1.2 mm wide and 4 mm high and its dot 1 mm above it, the dot drawn last.
fn eye(id: &str, x: f64, join: &str) -> Element {
    letter(id, &[&block(0.0, 0.0, 1.2, 4.0), &block(0.0, 5.0, 1.2, 1.2)], at(x, 0.0), join)
}

/// The stitches of `plan` in the order they sew.
fn stitches(plan: &StitchPlan) -> Vec<&Stitch> {
    plan.blocks.iter().flat_map(|block| &block.stitches).collect()
}

/// The moves of `plan` over the upright line at `x`, y down: how high above the baseline each crosses it, and whether as a stitch.
fn crossings(plan: &StitchPlan, x: f64) -> Vec<(f64, bool)> {
    let all = stitches(plan);
    let pairs = all.windows(2).filter(|pair| (pair[0].at.x() - x) * (pair[1].at.x() - x) < 0.0);
    pairs
        .map(|pair| {
            let [from, to] = [pair[0].at, pair[1].at];
            (-from.lerp(to, (x - from.x()) / (to.x() - from.x())).y(), pair[1].kind == StitchKind::Normal)
        })
        .collect()
}

#[test]
fn req_font_071_the_thread_goes_on_at_the_foot_of_2_letters() {
    // 1.8 mm apart, the thread between them is one stitch at their foot.
    let of = |gap: f64, join: &str| planned(vec![ell("a", 0.0, join), ell("b", 1.2 + gap, join)]);
    let on = crossings(&of(1.8, "true"), 2.1);
    assert!(matches!(on[..], [(height, true)] if height < 0.3), "{on:?}");
    // Up to 2.5 mm between their needles, 0.1 mm inside each edge, it is sewn, and farther a jump goes from foot to foot.
    let (near, far) = (crossings(&of(2.25, "true"), 2.4), crossings(&of(2.4, "true"), 2.4));
    assert!(matches!(near[..], [(height, true)] if height < 0.3), "{near:?}");
    assert!(matches!(far[..], [(height, false)] if height < 0.5), "{far:?}");
    // Off, 1.8 mm is a jump.
    let off = crossings(&of(1.8, "false"), 2.1);
    assert!(matches!(off[..], [(_, false)]), "{off:?}");
}

#[test]
fn req_font_071_letters_whose_own_thread_hides_the_join_sew_as_with_the_setting_off() {
    let of = |gap: f64, join: &str| planned(vec![ell("a", 0.0, join), ell("b", 1.2 + gap, join)]);
    assert_eq!(of(0.35, "true"), of(0.35, "false"));
    // And so do letters 10 mm apart, before whose jump the machine is given a stop.
    assert_eq!(of(10.2, "true"), of(10.2, "false"));
    assert_ne!(of(9.5, "true"), of(9.5, "false"));
}

#[test]
fn req_font_071_the_dot_of_an_i_is_reached_from_its_foot() {
    let of = |gap: f64, join: &str| planned(vec![ell("a", 0.0, join), eye("i", 1.2 + gap, join), ell("b", 2.4 + 2.0 * gap, join)]);
    let ways = |plan: &StitchPlan, gap: f64| [crossings(plan, 1.2 + gap / 2.0), crossings(plan, 2.4 + 1.5 * gap)];
    let low = |at: &[(f64, bool)], sewn: bool| matches!(at, [(height, stitched)] if *height < 0.6 && *stitched == sewn);
    // One thread into the i and one out of it, both at the foot: the dot is reached up the stem.
    let on = of(1.6, "true");
    let [into, out] = ways(&on, 1.6);
    assert!(low(&into, true) && low(&out, true), "{into:?} {out:?}");
    // Across a word space the jump lands at the foot, and the dot is reached all the same.
    let [into, out] = ways(&of(5.0, "true"), 5.0);
    assert!(low(&into, false) && low(&out, false), "{into:?} {out:?}");
    // Off, one of the 2 lies at the dot's height or the stem's head.
    let [into, out] = ways(&of(1.6, "false"), 1.6);
    assert!(into.iter().chain(&out).any(|(height, _)| *height > 2.0), "{into:?} {out:?}");
    // The way up the stem lies in it, sewn before the stem's own rows, which cover it.
    let all = stitches(&on);
    let climbs: Vec<usize> =
        (0..all.len()).filter(|&k| all[k].origin.role == Role::Travel && all[k].kind == StitchKind::Normal && all[k].at.y() < -3.0).collect();
    assert!(!climbs.is_empty() && climbs.iter().all(|&k| (2.8..=4.0).contains(&all[k].at.x())), "{climbs:?}");
    let rows =
        (0..all.len()).filter(|&k| all[k].origin.role == Role::Top && (2.8..=4.0).contains(&all[k].at.x()) && (-3.9..=0.0).contains(&all[k].at.y()));
    assert!(rows.min().unwrap() > *climbs.last().unwrap());
}

#[test]
fn req_font_071_a_trim_after_a_letter_comes_after_its_last_piece() {
    // The dot is drawn after its stem, and the trim follows it: neither moves.
    let trimmed = |join: &str| {
        let mut eye = eye("i", 0.0, join);
        eye.params.set(TRIM_AFTER, "true");
        planned(vec![eye, ell("b", 2.8, join)])
    };
    let plan = trimmed("true");
    let all = stitches(&plan);
    let trim = all.iter().position(|stitch| stitch.kind == StitchKind::Trim).unwrap();
    assert!(all[..trim].iter().filter(|stitch| stitch.kind == StitchKind::Normal).all(|stitch| stitch.at.x() < 2.0));
    assert!(all[trim..].iter().filter(|stitch| stitch.kind == StitchKind::Normal).all(|stitch| stitch.at.x() > 2.0));
}

#[test]
fn req_font_071_letters_in_2_threads_and_of_another_setting_are_not_joined() {
    let mut other = ell("b", 2.6, "true");
    other.thread = Thread::new(Rgb::new(200, 0, 0));
    let mut before = ell("b", 2.6, "false");
    before.thread = other.thread.clone();
    assert_eq!(planned(vec![ell("a", 0.0, "true"), other]), planned(vec![ell("a", 0.0, "false"), before]));
    let off = planned(vec![ell("a", 0.0, "false"), ell("b", 2.6, "false")]);
    assert_eq!(planned(vec![ell("a", 0.0, "true"), ell("b", 2.6, "false")]), off);
    assert_eq!(planned(vec![ell("a", 0.0, "false"), ell("b", 2.6, "true")]), off);
}

#[test]
fn req_font_071_along_a_path_the_foot_is_the_letters_own() {
    // The text runs up the page: its baseline is upright, and the foot of each letter lies to its right.
    let up = [0.0, -1.0];
    let stand = |along: f64| (Point::new(0.0, -along).unwrap(), up);
    let of = |id: &str, along: f64| letter(id, &[&block(0.0, 0.0, 1.2, 6.0)], stand(along), "true");
    let plan = planned(vec![of("a", 0.0), of("b", 2.6)]);
    let all = stitches(&plan);
    let over: Vec<f64> = all.windows(2).filter(|pair| (pair[0].at.y() + 1.9) * (pair[1].at.y() + 1.9) < 0.0).map(|pair| pair[0].at.x()).collect();
    assert!(matches!(over[..], [x] if x > -0.3), "{over:?}");
}
