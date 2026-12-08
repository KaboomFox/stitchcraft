//! Which of automatic digitizing's satin columns sew an even zigzag (`REQ-AUTO-219`): a ring narrower than
//! `auto_even_zigzag_below_mm`, a stroke's or an area's, and an open column only with `auto_even_zigzag_open`.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, math};
use stitchcraft_engine::auto::{EVEN_BELOW, EVEN_OPEN, digitize};
use stitchcraft_engine::design::{DesignSettings, Element};
use stitchcraft_testkit::designs::{RED, along, automatic, fill, polylines, rings, widened};

/// A polygon of 96 corners round (20, 20) of radius `radius`, clockwise when `turned`.
fn circle(radius: f64, turned: bool) -> Vec<(f64, f64)> {
    let mut points: Vec<(f64, f64)> = (0..96)
        .map(|k| {
            let (sin, cos) = math::sin_cos(math::to_radians(f64::from(k) * 3.75));
            (20.0 + radius * cos, 20.0 + radius * sin)
        })
        .collect();
    if turned {
        points.reverse();
    }
    points
}

/// The `even_zigzag` of each satin column `element`, automatic, sews as with the rules `rules`.
fn columns(element: Element, rules: &[(&str, &str)]) -> Vec<Option<String>> {
    let mut element = automatic(element);
    for (key, value) in rules {
        element.params.set(*key, *value);
    }
    let made = digitize(&element, &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap();
    made.elements.iter().filter(|e| e.params.get("satin_column") == Some("true")).map(|e| e.params.get("even_zigzag").map(str::to_string)).collect()
}

const BOUND: (&str, &str) = (EVEN_BELOW, "2.5");

#[test]
fn req_auto_219_an_area_s_ring_sews_an_even_zigzag_and_its_open_column_doesn_t() {
    // An annulus 1.5 mm wide sews as one closed column, drawn with rails that are open paths; a bar 1.5 mm
    // wide as an open one.
    let annulus = fill("annulus", &[&circle(6.0, false), &circle(4.5, true)], &RED, &[]);
    assert_eq!(columns(annulus, &[BOUND]), [Some("true".to_string())]);
    let bar = fill("bar", &[&[(0.0, 0.0), (20.0, 0.0), (20.0, 1.5), (0.0, 1.5)]], &RED, &[]);
    assert_eq!(columns(bar.clone(), &[BOUND]), [None]);
    assert_eq!(columns(bar, &[BOUND, (EVEN_OPEN, "true")]), [Some("true".to_string())]);
}

#[test]
fn req_auto_219_a_stroke_s_ring_sews_an_even_zigzag_and_its_open_line_doesn_t() {
    let ring = widened(along("ring", rings(&[&circle(6.0, false)]), &RED, &[]), 1.5);
    assert_eq!(columns(ring, &[BOUND]), [Some("true".to_string())]);
    let line = widened(along("line", polylines(&[&[(0.0, 0.0), (20.0, 0.0)]]), &RED, &[]), 1.5);
    assert_eq!(columns(line.clone(), &[BOUND]), [None]);
    assert_eq!(columns(line, &[BOUND, (EVEN_OPEN, "true")]), [Some("true".to_string())]);
}
