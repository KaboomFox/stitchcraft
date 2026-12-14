//! A picture's hairlines (`REQ-AUTO-224`, `docs/src/design/image-to-embroidery.md` › Hairlines): a part of an
//! automatic area narrower than the design's narrowest satin stroke everywhere, or a centre line among a part's
//! columns too narrow for satin, sews as narrow satin columns as wide as it is drawn, 0.6 mm at the least, cut
//! at its sharp corners; a stretch too tight for a column runs and says so (`SC-I0930`); a glyph of a font file
//! keeps its runs.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::sync::Arc;

use stitchcraft_core::math::{cos, sin, sin_cos};
use stitchcraft_core::{Budget, Code, Fix};
use stitchcraft_engine::auto::{Digitized, Stitches, digitize};
use stitchcraft_engine::design::{DesignSettings, Element, FillRule, Frame, Lettered, Shape};
use stitchcraft_engine::generators::passes::BEAN_STITCH_REPEATS;
use stitchcraft_engine::generators::pull::PULL_COMPENSATION;
use stitchcraft_engine::generators::satin::{CENTER_WALK_UNDERLAY, CONTOUR_UNDERLAY, SATIN_COLUMN, ZIGZAG_UNDERLAY};
use stitchcraft_testkit::designs::{BLUE, RED, automatic, fill, messages, p, planned};

/// What the automatic area of the ring `ring` sews as, in a design with the default settings.
fn made(ring: &[(f64, f64)]) -> Digitized {
    let area = fill("area", &[ring], &RED, &[]);
    digitize(&automatic(area), &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap()
}

/// The setting `key` of `element`.
fn setting<'e>(element: &'e Element, key: &str) -> Option<&'e str> {
    element.params.iter().find(|(k, _)| *k == key).map(|(_, value)| value)
}

/// The columns among `made`'s elements, each with its width.
fn columns(made: &Digitized) -> Vec<(&Element, f64)> {
    made.elements
        .iter()
        .filter(|element| setting(element, SATIN_COLUMN) == Some("true"))
        .map(|element| match &element.shape {
            Shape::Stroke { width, .. } => (element, width.get()),
            other => panic!("`{}` is no stroke: {other:?}", element.id),
        })
        .collect()
}

/// A bar `width` wide and 20 mm long, from (0, 0).
fn bar(width: f64) -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (20.0, 0.0), (20.0, width), (0.0, width)]
}

/// A bent bar 0.6 mm wide: 10 mm along x, then 10 mm on, turned by `degrees`, its outline offset from its
/// middle line by 0.3 mm on each side and mitred at the bend.
fn bent(degrees: f64) -> Vec<(f64, f64)> {
    let turn = degrees.to_radians();
    let (h, (s, c)) = (0.3, sin_cos(turn));
    // The middle line: (0, 0) to (10, 0) to the bend's end; the mitre lies along the bisector.
    let end = (10.0 + 10.0 * c, 10.0 * s);
    let (nx, ny) = (-s, c); // the second leg's left normal
    let miter = h / cos(turn / 2.0);
    let (bx, by) = (-sin(turn / 2.0), cos(turn / 2.0)); // the bisector's left normal
    vec![
        (0.0, -h),
        (10.0 - miter * bx, -miter * by),
        (end.0 - h * nx, end.1 - h * ny),
        (end.0 + h * nx, end.1 + h * ny),
        (10.0 + miter * bx, miter * by),
        (0.0, h),
    ]
}

#[test]
fn req_auto_224_a_picture_s_thin_part_sews_a_column_as_wide_as_it_is_drawn() {
    // A bar 0.8 mm wide, under the narrowest satin stroke of 1 mm: on main a running stitch along its middle,
    // which left half of it bare. Now one bare column 0.8 mm wide, spacing 0.4 mm, with no pull compensation.
    let out = made(&bar(0.8));
    assert_eq!(out.stitches, Some(Stitches::Satin));
    let found = columns(&out);
    let [(column, width)] = found.as_slice() else { panic!("{:?}", out.elements) };
    assert!((width - 0.8).abs() < 0.02, "{width}");
    assert_eq!(setting(column, "zigzag_spacing_mm"), Some("0.4"));
    assert_eq!(setting(column, PULL_COMPENSATION), Some("0"));
    for underlay in [CENTER_WALK_UNDERLAY, CONTOUR_UNDERLAY, ZIGZAG_UNDERLAY] {
        assert_ne!(setting(column, underlay), Some("true"), "{underlay}");
    }
    assert!(out.diagnostics.iter().all(|d| d.code != Code::AutoHairlineRuns), "{:?}", out.diagnostics);
}

#[test]
fn req_auto_224_a_hairline_never_sews_narrower_than_0_6_mm() {
    // Bars 0.4 and 0.5 mm wide sew 0.6 mm wide; one 0.7 mm wide sews as drawn.
    for (drawn, sewn) in [(0.4, 0.6), (0.5, 0.6), (0.7, 0.7)] {
        let out = made(&bar(drawn));
        let found = columns(&out);
        let [(_, width)] = found.as_slice() else { panic!("{drawn}: {:?}", out.elements) };
        assert!((width - sewn).abs() < 0.02, "{drawn} mm sews {width}");
    }
}

#[test]
fn req_auto_224_a_hairline_is_cut_at_a_turn_sharper_than_55_degrees() {
    // Bent by 45 degrees, the bar is one column round the bend; by 90 and 120 degrees, a column on each side.
    for (degrees, pieces) in [(45.0, 1), (90.0, 2), (120.0, 2)] {
        let out = made(&bent(degrees));
        let found = columns(&out);
        assert_eq!(found.len(), pieces, "{degrees}: {:?}", out.elements);
        assert!(found.iter().all(|(_, width)| (width - 0.6).abs() < 0.05), "{degrees}: {found:?}");
    }
}

#[test]
fn req_auto_224_a_thin_centre_line_among_a_part_s_columns_sews_a_column() {
    // A T in strokes 0.9 mm wide is no narrow part, since its junction holds a circle 1.13 mm wide, but each
    // of its centre lines is under 1 mm on average: on main 2 running stitches, now 2 hairline columns.
    let t = [(0.0, 0.0), (8.0, 0.0), (8.0, 0.9), (4.45, 0.9), (4.45, 14.5), (3.55, 14.5), (3.55, 0.9), (0.0, 0.9)];
    let out = made(&t);
    assert_eq!(out.stitches, Some(Stitches::Satin));
    let found = columns(&out);
    assert!(found.len() >= 2, "{:?}", out.elements);
    assert!(found.iter().all(|(column, width)| setting(column, "zigzag_spacing_mm") == Some("0.4") && *width >= 0.6 - 1e-9), "{found:?}");
}

#[test]
fn diag_sc_i0930_a_hairline_too_tight_for_a_column_runs_there() {
    // A V 3 mm tall in strokes 0.5 mm wide: its legs sew as columns, but at its point the stretch folds over
    // itself even halved, and runs along its middle there, as a hairline sewed before.
    let v = [(5.0, 5.0), (5.5, 5.0), (6.3, 7.4), (7.1, 5.0), (7.6, 5.0), (6.55, 8.0), (6.05, 8.0)];
    let out = made(&v);
    let said: Vec<_> = out.diagnostics.iter().filter(|d| d.code == Code::AutoHairlineRuns).collect();
    assert!(!said.is_empty(), "{:?}", out.diagnostics);
    assert_eq!(
        said[0].to_string(),
        "info SC-I0930: A satin column cannot follow this hairline where it turns, so it sews there as a running stitch along its middle."
    );
    assert_eq!(said[0].fix, Some(Fix::Hint("Draw the hairline with gentler turns, or wider than the design's narrowest satin stroke.".to_string())));
    // Its centre line, as the cases measure it: a column down the left leg, the point halved twice and still
    // folding, a run of 5 points, then 2 columns up the right leg, one of them a half of a half.
    let pieces: Vec<(bool, Vec<usize>)> = out
        .elements
        .iter()
        .map(|element| {
            let Shape::Stroke { path, .. } = &element.shape else { panic!("{element:?}") };
            (setting(element, SATIN_COLUMN).is_some(), path.subpaths.iter().map(|subpath| subpath.segments.len() + 1).take(2).collect())
        })
        .collect();
    assert_eq!(pieces, [(true, vec![15, 15]), (false, vec![5]), (true, vec![5, 5]), (true, vec![8, 8])]);
    assert_eq!(said.len(), 1, "{said:?}");
    let runs: Vec<_> = out.elements.iter().filter(|element| setting(element, SATIN_COLUMN).is_none()).collect();
    // The V's strokes are under 0.5 mm wide on average, the narrowest triple run, so its run is single.
    assert!(!runs.is_empty() && runs.iter().all(|run| setting(run, BEAN_STITCH_REPEATS).is_none()), "{:?}", out.elements);
    assert!(!columns(&out).is_empty(), "{:?}", out.elements);
}

#[test]
fn req_auto_224_a_glyph_of_a_font_file_keeps_its_running_stitch() {
    // The same bar 0.4 mm wide, as a glyph's part: it runs along its middle, as before.
    let mut glyph = fill("glyph", &[&bar(0.4)], &RED, &[]);
    let Shape::Fill { path, .. } = &glyph.shape else { panic!("a fill") };
    let frame = Frame::new(p(0.0, 0.0), [1.0, 0.0], Arc::new(path.clone())).unwrap();
    glyph.lettered = Some(Lettered::Glyph(frame));
    glyph.shape = Shape::Fill { path: path.clone(), rule: FillRule::NonZero, gradient: None };
    let out = digitize(&automatic(glyph), &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(out.stitches, Some(Stitches::Running), "{:?}", out.elements);
    assert!(columns(&out).is_empty(), "{:?}", out.elements);
}

#[test]
fn req_auto_224_a_shape_that_asks_to_run_keeps_its_running_stitch() {
    // The bar 0.8 mm wide that asks to run (`auto_stitch`, REQ-AUTO-036): a running stitch along its middle,
    // tripled, as before.
    let area = fill("area", &[&bar(0.8)], &RED, &[("auto_stitch", "run")]);
    let out = digitize(&automatic(area), &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(out.stitches, Some(Stitches::Running), "{:?}", out.elements);
    assert!(columns(&out).is_empty() && setting(&out.elements[0], BEAN_STITCH_REPEATS) == Some("1"), "{:?}", out.elements);
}

#[test]
fn req_auto_224_a_run_asked_for_sews_before_the_column_of_another_shape_beside_it() {
    // A red bar 0.8 mm wide that asks to run, and beside it a blue bar 2 mm wide, a satin column: the column sews
    // after the running line it borders, as a column does after a part's running line with `auto_thread_once` on.
    let red = automatic(fill("run", &[&[(0.0, 0.0), (20.0, 0.0), (20.0, 0.8), (0.0, 0.8)]], &RED, &[("auto_stitch", "run")]));
    let blue = automatic(fill("column", &[&[(0.0, 0.8), (20.0, 0.8), (20.0, 2.8), (0.0, 2.8)]], &BLUE, &[]));
    let design = stitchcraft_engine::design::Design::new(vec![red, blue], DesignSettings::default()).unwrap();
    let (out, _) = stitchcraft_engine::auto::digitized(&design, &Budget::DEFAULT);
    let at = |id: &str| out.iter().position(|element| element.id.as_str().starts_with(id)).unwrap();
    assert!(
        setting(&out[at("column")], SATIN_COLUMN) == Some("true") && at("run") < at("column"),
        "{:?}",
        out.iter().map(|e| e.id.as_str()).collect::<Vec<_>>()
    );
}

/// A red square and a blue hairline 0.6 mm wide drawn across it, each shape with the warning's limit of
/// thickness `limit`, planned.
fn crossing(limit: &str) -> stitchcraft_engine::PlanOutcome {
    let square = fill("square", &[&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]], &RED, &[("auto_thick_warn_fills", limit)]);
    let hairline = fill("hairline", &[&[(-2.0, 4.7), (12.0, 4.7), (12.0, 5.3), (-2.0, 5.3)]], &BLUE, &[("auto_thick_warn_fills", limit)]);
    planned(vec![automatic(square), automatic(hairline)])
}

#[test]
fn diag_sc_i0931_a_plan_too_thick_with_its_hairlines_sews_them_as_runs() {
    // At the default limit of 4 fills the hairline sews as a column over the square, and nothing is said.
    let column = crossing("4");
    assert!(column.diagnostics.iter().all(|said| said.code != Code::AutoHairlinesRun), "{:?}", messages(&column));
    // Held to 2 fills, its column over the square's rows sews above the limit, as the machine file reads it, which
    // the cap can't lower where they cross. Planned again with the hairline run along its middle, the design sews
    // thinner, so it sews that way, and says so.
    let run = crossing("2");
    let said: Vec<_> = run.diagnostics.iter().filter(|said| said.code == Code::AutoHairlinesRun).collect();
    assert_eq!(said.len(), 1, "{:?}", messages(&run));
    let message = said[0].to_string();
    assert!(
        message.starts_with("info SC-I0931: With its narrow parts sewn as hairlines' columns, the design sews ")
            && message.contains(" mm² at 2 fills or more. Sewn as running stitches along their middles, as before, it sews ")
            && message.ends_with(" mm², so it sews that way."),
        "{message}"
    );
    let stitches = |outcome: &stitchcraft_engine::PlanOutcome| outcome.plan.as_ref().unwrap().stats().stitches;
    assert!(stitches(&run) < stitches(&column), "{} {}", stitches(&run), stitches(&column));
}
