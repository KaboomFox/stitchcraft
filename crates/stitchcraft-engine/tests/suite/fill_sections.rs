//! A tatami fill's rows sewn in sections (`rows_order` sections, `REQ-FILL-TAT-025`): every row once, in one run,
//! and no needle point farther outside the fill than the route's by more than a machine file's step.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_core::math;
use stitchcraft_plan::{StitchKind, StitchPlan};
use stitchcraft_testkit::designs::{RED, fill, planned};

/// A piece's settings as automatic digitizing sews it as rows, its rows in `order`.
fn rows(order: &str) -> [(&'static str, &str); 5] {
    [("rows_order", order), ("fill_underlay", "false"), ("pull_compensation_mm", "0.2"), ("expand_mm", "0"), ("clear_row_ends", "true")]
}

/// The needle points of `plan`.
fn needle(plan: &StitchPlan) -> Vec<(f64, f64)> {
    plan.blocks.iter().flat_map(|block| &block.stitches).filter(|s| s.kind == StitchKind::Normal).map(|s| (s.at.x(), s.at.y())).collect()
}

/// How far `p` lies outside the convex polygon `ring` (counter-clockwise or clockwise), 0 inside.
fn outside(p: (f64, f64), ring: &[(f64, f64)]) -> f64 {
    let n = ring.len();
    let edge = |i: usize| (ring[i], ring[(i + 1) % n]);
    let cross = |(a, b): ((f64, f64), (f64, f64))| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    let sides: Vec<f64> = (0..n).map(|i| cross(edge(i))).collect();
    if sides.iter().all(|&c| c >= 0.0) || sides.iter().all(|&c| c <= 0.0) {
        return 0.0;
    }
    (0..n)
        .map(|i| {
            let (a, b) = edge(i);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            math::hypot(p.0 - (a.0 + t * dx), p.1 - (a.1 + t * dy))
        })
        .fold(f64::INFINITY, f64::min)
}

/// The plan of the fill `ring` with its rows in `order`.
fn sewn(ring: &[(f64, f64)], order: &str) -> StitchPlan {
    planned(vec![fill("piece", &[ring], &RED, &rows(order))]).plan.unwrap()
}

/// The narrow pieces of a small letter: bars and slanted strokes 0.6 to 1.6 mm wide, `n` of them.
fn pieces(n: usize) -> Vec<Vec<(f64, f64)>> {
    (0..n)
        .map(|k| {
            let (w, h, slant) = (0.6 + 0.05 * k as f64, 2.0 + 0.07 * k as f64, 0.13 * (k % 7) as f64);
            vec![(0.0, 0.0), (w, 0.0), (w + slant, h), (slant, h)]
        })
        .collect()
}

#[test]
fn req_fill_tat_025_sections_sew_every_row_in_one_run() {
    let ring = [(0.0, 0.0), (6.0, 0.0), (6.0, 3.0), (0.0, 3.0)];
    let (sections, route) = (sewn(&ring, "sections"), sewn(&ring, "route"));
    // One run: no jump inside the fill, after the move to its first stitch.
    let jumps = |plan: &StitchPlan| {
        let stitches = plan.blocks.iter().flat_map(|b| &b.stitches).skip_while(|s| s.kind != StitchKind::Normal);
        stitches.filter(|s| s.kind == StitchKind::Jump).count()
    };
    assert_eq!(jumps(&sections), 0);
    // Every row the route sews is sewn: a needle point on each, its rows 0.25 mm apart.
    let at = needle(&sections);
    for (x, y) in needle(&route) {
        assert!(at.iter().any(|&(_, v)| (v - y).abs() < 0.12), "no row near ({x}, {y})");
    }
}

#[test]
fn req_fill_tat_025_no_needle_point_lies_farther_outside_than_the_route_s() {
    for ring in pieces(30) {
        let past = |order: &str| needle(&sewn(&ring, order)).into_iter().map(|p| outside(p, &ring)).fold(0.0, f64::max);
        let (sections, route) = (past("sections"), past("route"));
        assert!(sections <= route + 0.1 + 1e-9, "{ring:?}: {sections} against the route's {route}");
    }
}

/// A comb of `teeth` teeth 0.4 mm wide and 0.4 mm apart, 2 mm tall, on a bar 0.6 mm tall: each tooth's rows are a
/// section, and the bar's another.
fn comb(teeth: usize) -> Vec<(f64, f64)> {
    let mut ring = vec![(0.0, 0.0)];
    for k in 0..teeth {
        let x = 0.8 * k as f64;
        ring.extend([(x, -2.6), (x + 0.4, -2.6), (x + 0.4, -0.6)]);
        if k + 1 < teeth {
            ring.push((x + 0.8, -0.6));
        }
    }
    ring.push((0.8 * teeth as f64 - 0.4, 0.0));
    ring
}

#[test]
fn req_fill_tat_025_a_fill_of_more_than_64_sections_sews_as_the_route() {
    let same = |teeth: usize| needle(&sewn(&comb(teeth), "sections")) == needle(&sewn(&comb(teeth), "route"));
    // 63 teeth and the bar are 64 sections, sewn in sections; 64 and the bar are 65, sewn by the route.
    assert!(!same(63));
    assert!(same(64));
}
