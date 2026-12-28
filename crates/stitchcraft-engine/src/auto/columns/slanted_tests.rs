//! The rules judge a glyph's slanted end as it sews (`REQ-FONT-065`).

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_core::Budget;

use super::*;
use crate::auto::AutoParams;
use crate::normalize::fixture::part;

/// An open ring 1.6 mm wide round the origin, its outer edge 7.5 mm from it, open between 45° either side
/// of x, each end cut `slant` degrees from square to the radius at its inner corner.
fn open_ring(slant: f64) -> Polygon {
    use stitchcraft_core::math::{atan2, cos, sin, to_degrees, to_radians};
    let (outer, inner) = (7.5_f64, 5.9_f64);
    let corner = |angle: f64, turn: f64| {
        let (a, t) = (to_radians(angle), to_radians(angle + turn));
        let (inner_x, inner_y) = (inner * cos(a), inner * sin(a));
        let (dx, dy) = (cos(t), sin(t));
        let b = inner_x * dx + inner_y * dy;
        let s = -b + (b * b + outer * outer - inner * inner).sqrt();
        (inner_x + s * dx, inner_y + s * dy)
    };
    let (ox, oy) = corner(45.0, -slant);
    let first = to_degrees(atan2(oy, ox));
    let (ex, ey) = corner(315.0, slant);
    let last = to_degrees(atan2(ey, ex)).rem_euclid(360.0);
    let mut ring = Vec::new();
    for k in 0..=90_u32 {
        let a = to_radians(first + (last - first) * f64::from(k) / 90.0);
        ring.push((outer * cos(a), outer * sin(a)));
    }
    for k in 0..=90_u32 {
        let a = to_radians(315.0 - 270.0 * f64::from(k) / 90.0);
        ring.push((inner * cos(a), inner * sin(a)));
    }
    part(&ring, &[])
}

#[test]
fn req_font_065_the_rules_judge_a_glyph_s_slanted_end_as_it_sews() {
    let set: &[(&str, &str)] = &[];
    let rules = AutoParams::from_set(&set.iter().copied().collect()).unwrap().params;
    let shape = Bounds::of(&rules, Mm::new(1.0).unwrap());
    let glyph = Bounds { lettering: Some(crate::auto::letters::Lettering { narrowest: Mm::new(0.8).unwrap(), strokes: None }), ..shape };
    // The ring's column ends at the far corner of each cut as a shape's, and flat along it, 1.95 mm, as a
    // glyph's.
    let ring = open_ring(40.0);
    let mut meter = Budget::DEFAULT.meter();
    let found = strips::columns(&ring, piece(&ring), &[], 0.4, &mut meter).unwrap().unwrap().unwrap();
    let edges = Edges::of(&ring, piece(&ring), &mut meter).unwrap();
    let ends = |columns: &[Column]| -> Vec<f64> {
        let [one, other] = &columns[0].rails;
        vec![one[0].distance(other[0]), one.last().unwrap().distance(*other.last().unwrap())]
    };
    let as_shape = lettered(&ring, found.clone(), &edges, &shape, &mut meter).unwrap();
    assert_eq!(as_shape, found);
    assert!(ends(&as_shape).iter().all(|&apart| apart < 1e-6), "{:?}", ends(&as_shape));
    let as_glyph = lettered(&ring, found, &edges, &glyph, &mut meter).unwrap();
    assert!(ends(&as_glyph).iter().all(|&apart| (apart - 1.95).abs() < 0.01), "{:?}", ends(&as_glyph));
    // The rule the ring sews by is a column's either way.
    assert_eq!(judged(&ring, &glyph, &mut meter).unwrap(), None);
}
