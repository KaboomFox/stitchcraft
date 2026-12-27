//! `REQ-SVG-018` and `REQ-SVG-025`: an automatic element's line is sewn as its dashes, as a viewer draws them,
//! and one of no width not at all. The files are drawn 1 user unit to the millimetre.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use crate::common;

use common::{all_at, at, automatic, element, ends, ids, millimetres, svg, warnings};
use stitchcraft_core::{Budget, Code, math};
use stitchcraft_engine::design::{Reading, Segment, Shape};
use stitchcraft_svg::read_with;

/// The dashes of a path `d` with `attributes`, each its points.
fn dashes(d: &str, attributes: &str) -> Vec<Vec<(f64, f64)>> {
    let read = automatic(&format!(r#"<path id="p" d="{d}" fill="none" stroke="red" {attributes}/>"#));
    let lines = read.design.elements();
    assert!(lines.len() <= 1, "{lines:?}");
    lines.iter().flat_map(ends).map(|dash| dash.iter().map(|p| (p.x(), p.y())).collect()).collect()
}

/// The dashes of a level line from x 0 to 30, from where to where, to a micrometre.
fn level(attributes: &str) -> Vec<(f64, f64)> {
    let round = |x: f64| (x * 1e3).round() / 1e3;
    dashes("M 0 10 H 30", attributes).iter().map(|dash| (round(dash[0].0), round(dash[dash.len() - 1].0))).collect()
}

#[test]
fn req_svg_018_a_dashed_line_is_its_dashes_each_a_line_of_its_own() {
    assert_eq!(level(r#"stroke-dasharray="5 3""#), [(0.0, 5.0), (8.0, 13.0), (16.0, 21.0), (24.0, 29.0)]);
    // An odd list is taken twice, so its second gap is the first length.
    assert_eq!(level(r#"stroke-dasharray="6,2, 4""#), [(0.0, 6.0), (8.0, 12.0), (18.0, 20.0), (24.0, 30.0)]);
    // The line starts as far into the pattern as the offset says, before it when it is below 0.
    assert_eq!(level(r#"stroke-dasharray="10" stroke-dashoffset="4""#), [(0.0, 6.0), (16.0, 26.0)]);
    assert_eq!(level(r#"stroke-dasharray="10" stroke-dashoffset="10""#), [(10.0, 20.0)]);
    assert_eq!(level(r#"stroke-dasharray="10" stroke-dashoffset="14""#), [(6.0, 16.0), (26.0, 30.0)]);
    assert_eq!(level(r#"stroke-dasharray="10" stroke-dashoffset="-4""#), [(4.0, 14.0), (24.0, 30.0)]);
    // It is one element, with the line's width, and nothing is left out, so nothing is said.
    let read = automatic(r#"<path id="p" d="M 0 10 H 30" stroke="red" stroke-width="2" stroke-dasharray="5 3" fill="none"/>"#);
    assert_eq!((ids(&read), warnings(&read)), (vec!["svg:p:stroke"], Vec::new()));
    assert!(matches!(&read.design.elements()[0].shape, Shape::Stroke { width, .. } if (width.get() - 2.0).abs() < 1e-9));
    // A style sheet or a group gives dashes too, and `none` takes them away.
    let group = |own: &str| {
        let read = automatic(&format!(r#"<g style="stroke-dasharray:5 3"><path d="M 0 10 H 30" fill="none" stroke="red" {own}/></g>"#));
        ends(&read.design.elements()[0]).len()
    };
    assert_eq!((group(""), group(r#"stroke-dasharray="none""#), group(r#"stroke-dasharray="15""#)), (4, 1, 1));
}

#[test]
fn req_svg_018_dashes_are_measured_in_the_units_a_viewer_measures_them_in() {
    // A percentage is of the viewport's diagonal over √2, 100 here; an em is the element's own font size.
    assert_eq!(level(r#"stroke-dasharray="10% 5""#), level(r#"stroke-dasharray="10 5""#));
    assert_eq!(level(r#"font-size="4" stroke-dasharray="2em 5" stroke-dashoffset="1em""#), level(r#"stroke-dasharray="8 5" stroke-dashoffset="4""#));
    assert_eq!(
        level(r#"font-size="4" stroke-dasharray="2em 1em" stroke-dashoffset="1em""#),
        level(r#"stroke-dasharray="8 4" stroke-dashoffset="4""#)
    );
    // The transforms scale dashes with the line.
    let read = automatic(r#"<path id="p" transform="scale(2)" d="M 0 10 H 15" fill="none" stroke="red" stroke-dasharray="5 3"/>"#);
    let dashes = ends(&read.design.elements()[0]);
    assert_eq!(dashes.len(), 2);
    all_at(&dashes[1], &[(16.0, 20.0), (26.0, 20.0)]);
    // A path its author takes to be 3 long is 10 times as long: 0.5 is 5, and an offset 0.1 is 1.
    assert_eq!(
        level(r#"pathLength="3" stroke-dasharray="0.5 0.3" stroke-dashoffset="0.1""#),
        level(r#"stroke-dasharray="5 3" stroke-dashoffset="1""#)
    );
    // One taken to be 0 long stretches its first dash past its end, and a dash of 0 stays a dot.
    assert_eq!(level(r#"pathLength="0" stroke-dasharray="5 3""#), [(0.0, 30.0)]);
    let dot = dashes_near(r#"pathLength="0" stroke-width="2" stroke-linecap="round" stroke-dasharray="0 3""#);
    assert_eq!(dot, [0.0]);
    // One below 0 is no length, and says nothing.
    assert_eq!(level(r#"pathLength="-3" stroke-dasharray="5 3""#), level(r#"stroke-dasharray="5 3""#));
}

/// Where each dot of a level line from x 0 to 30 lies, to a tenth of a millimetre.
fn dashes_near(attributes: &str) -> Vec<f64> {
    dashes("M 0 10 H 30", attributes)
        .iter()
        .map(|dot| {
            assert!(dot.len() == 2 && dot[1].0 > dot[0].0 && dot[1].0 - dot[0].0 < 0.01, "a dot runs the way the line runs: {dot:?}");
            (f64::midpoint(dot[0].0, dot[1].0) * 10.0).round() / 10.0 + 0.0
        })
        .collect()
}

#[test]
fn req_svg_018_dashes_follow_corners_and_curves() {
    // A dash runs round a corner, and starts and ends along either side of it.
    let corner = dashes("M 0 0 H 10 V 10", r#"stroke-dasharray="4 4""#);
    assert_eq!(corner.len(), 3);
    for (dash, expected) in corner.iter().zip([&[(0.0, 0.0), (4.0, 0.0)][..], &[(8.0, 0.0), (10.0, 0.0), (10.0, 2.0)], &[(10.0, 6.0), (10.0, 10.0)]])
    {
        assert_eq!(dash.len(), expected.len(), "{dash:?}");
        assert!(dash.iter().zip(expected).all(|(a, b)| math::hypot(a.0 - b.0, a.1 - b.1) < 1e-3), "{dash:?}");
    }
    // Dashes of a circle are curves on the circle, as long as they say. It starts at its right and turns right,
    // as SVG 2 draws it, where a solid one starts at its top as Ink/Stitch's does.
    let read = automatic(r#"<circle id="c" cx="50" cy="50" r="20" fill="none" stroke="red" stroke-dasharray="10 12"/>"#);
    let path = read.design.elements()[0].shape.path();
    at(path.subpaths[0].start, 70.0, 50.0);
    let angle = |p: stitchcraft_core::Point| math::atan2(p.y() - 50.0, p.x() - 50.0);
    for (dash, turn) in path.subpaths.iter().zip(0..) {
        let points = std::iter::once(dash.start).chain(dash.segments.iter().map(|s| s.end()));
        for p in points {
            assert!((math::hypot(p.x() - 50.0, p.y() - 50.0) - 20.0).abs() < 0.01, "{p:?}");
        }
        assert!(dash.segments.iter().all(|s| matches!(s, Segment::Cubic(..))));
        let from = (f64::from(turn) * 22.0 / 20.0 + std::f64::consts::PI) % std::f64::consts::TAU - std::f64::consts::PI;
        assert!((angle(dash.start) - from).abs() < 2e-3, "dash {turn} starts at {} and not {from}", angle(dash.start));
    }
    // The part of a curve is the curve: its middle lies on the whole one's.
    let half = dashes("M 0 0 Q 20 0 20 20", r#"stroke-dasharray="100" stroke-dashoffset="85""#);
    assert_eq!(half.len(), 1);
    let read = automatic(r#"<path d="M 0 0 Q 20 0 20 20" fill="none" stroke="red" stroke-dasharray="8 100"/>"#);
    let part = &read.design.elements()[0].shape.path().subpaths[0];
    let Segment::Quad(control, end) = part.segments[0] else { panic!("{part:?}") };
    // The curve is x = 40t - 20t², y = 20t²: its tangent at the start is level, so the part's control point is.
    assert!(control.y().abs() < 1e-9 && control.x() > 0.0 && control.x() < end.x());
    let t = (end.y() / 20.0).sqrt();
    assert!((end.x() - (40.0 * t - 20.0 * t * t)).abs() < 1e-6 && (control.x() - 20.0 * t).abs() < 1e-6, "{part:?}");
}

#[test]
fn req_svg_018_a_dash_runs_on_round_the_start_of_a_closed_line() {
    // Round a square of 40, dashes of 10 with gaps of 5 end 5 before the start's dash: 2 dashes, not one.
    let square = |attributes: &str| dashes("M 0 0 H 10 V 10 H 0 Z", attributes);
    let runs = |dash: &[(f64, f64)]| dash.iter().map(|p| ((p.0 * 1e3).round() / 1e3 + 0.0, (p.1 * 1e3).round() / 1e3 + 0.0)).collect::<Vec<_>>();
    // Started 5 into a dash of 10 and a gap of 10, the last dash runs 5 up to the start and the first 5 on.
    let read = square(r#"stroke-dasharray="10" stroke-dashoffset="5""#);
    assert_eq!(read.len(), 2);
    assert_eq!(runs(&read[0]), [(0.0, 5.0), (0.0, 0.0), (5.0, 0.0)], "one dash round the corner, not 2 that meet in it");
    assert_eq!(runs(&read[1]), [(10.0, 5.0), (10.0, 10.0), (5.0, 10.0)]);
    // An open line with the same points has 2 ends there.
    assert_eq!(dashes("M 0 0 H 10 V 10 H 0 V 0", r#"stroke-dasharray="10" stroke-dashoffset="5""#).len(), 3);
    // A dash as long as the whole way round is the closed line itself.
    let read = automatic(r#"<path d="M 0 0 H 10 V 10 H 0 Z" fill="none" stroke="red" stroke-dasharray="90 5"/>"#);
    let whole = &read.design.elements()[0].shape.path().subpaths;
    assert!(whole.len() == 1 && whole[0].closed);
    // Each subpath starts the pattern again.
    let two = dashes("M 0 0 H 10 M 0 20 H 10", r#"stroke-dasharray="4 20""#);
    assert_eq!(two.iter().map(|dash| runs(dash)).collect::<Vec<_>>(), [vec![(0.0, 0.0), (4.0, 0.0)], vec![(0.0, 20.0), (4.0, 20.0)]]);
}

#[test]
fn req_svg_018_a_dash_of_no_length_is_a_dot_of_its_caps() {
    // Every 10 a dot from the start on, but none at the line's very end, as a viewer draws them.
    let dots = |cap: &str| dashes_near(&format!(r#"stroke-width="3" stroke-dasharray="0 10" stroke-linecap="{cap}""#));
    assert_eq!(dots("round"), [0.0, 10.0, 20.0]);
    assert_eq!(dots("square"), [0.0, 10.0, 20.0]);
    // An offset past a dot starts in the gap after it, and one as long as a dash at the gap: no dot of the dash is left.
    let from = |list: &str, offset: &str| {
        dashes_near(&format!(r#"stroke-width="3" stroke-dasharray="{list}" stroke-dashoffset="{offset}" stroke-linecap="round""#))
    };
    assert_eq!(from("0 10", "4"), [6.0, 16.0, 26.0]);
    assert_eq!(level(r#"stroke-width="3" stroke-dasharray="4 11" stroke-dashoffset="4" stroke-linecap="round""#), [(11.0, 15.0), (26.0, 30.0)]);
    // A dot on a corner runs the way the line goes on.
    let corner = dashes("M 0 0 H 10 V 20", r#"stroke-width="3" stroke-dasharray="0 10" stroke-linecap="square""#);
    let ways: Vec<(bool, bool)> = corner.iter().map(|dot| (dot[1].0 > dot[0].0, dot[1].1 > dot[0].1)).collect();
    assert_eq!(ways, [(true, false), (false, true), (false, true)]);
    // Without caps they show nothing, and nothing is sewn.
    let read = automatic(r#"<path d="M 0 0 H 30" stroke="red" stroke-width="3" stroke-dasharray="0 10" fill="none"/>"#);
    assert!(read.design.elements().is_empty() && read.warnings.is_empty());
}

#[test]
fn req_svg_018_a_gap_that_the_thread_closes_is_none() {
    // A thread is 0.4 mm wide. A gap as wide as that closes, and the dashes beside it are one.
    assert_eq!(level(r#"stroke-dasharray="5 0.4 5 3""#), [(0.0, 10.4), (13.4, 23.8), (26.8, 30.0)]);
    assert_eq!(level(r#"stroke-dasharray="5 0.5 5 3""#).len(), 5);
    // A pattern that ends in one runs on into its start.
    assert_eq!(level(r#"stroke-dasharray="5 3 5 0.4""#), [(0.0, 5.0), (8.0, 18.4), (21.4, 30.0)]);
    // Caps reach into a gap, half the line's width from both sides, and a scale makes it wider.
    let count = |cap: &str, more: &str| level(&format!(r#"stroke-width="3" stroke-linecap="{cap}" stroke-dasharray="5 3.3" {more}"#)).len();
    assert_eq!((count("butt", ""), count("round", ""), count("square", ""), count("round", r#"transform="scale(2)""#)), (4, 1, 1, 4));
    // A line with such gaps alone is sewn solid, and says so.
    let read = automatic(r#"<path id="p" d="M 0 10 H 30" stroke="red" stroke-dasharray="0.3" fill="none"/>"#);
    all_at(&ends(&read.design.elements()[0])[0], &[(0.0, 10.0), (30.0, 10.0)]);
    assert_eq!(
        warnings(&read),
        ["warning SC-W0802: The gaps between the dashes of `p` are narrower than a thread, which closes them; its line is stitched solid."]
    );
}

#[test]
fn req_svg_018_a_list_that_is_no_dashes_leaves_the_line_solid() {
    for solid in ["0", "0 0", "0,0,0"] {
        assert_eq!(level(&format!(r#"stroke-dasharray="{solid}""#)), [(0.0, 30.0)], "{solid}");
    }
    // One that doesn't read, or holds a length below 0, is ignored whole, and named.
    for (list, offset, name) in [("5 -3", "0", "stroke-dasharray"), ("5 x", "0", "stroke-dasharray"), ("30", "x", "stroke-dashoffset")] {
        let read =
            automatic(&format!(r#"<path id="p" d="M 0 10 H 30" stroke="red" stroke-dasharray="{list}" stroke-dashoffset="{offset}" fill="none"/>"#));
        assert_eq!(ends(&read.design.elements()[0]).len(), 1);
        let said = warnings(&read);
        assert!(said.len() == 1 && said[0].starts_with("warning SC-W0804") && said[0].contains(name), "{said:?}");
    }
}

#[test]
fn req_svg_018_hostile_dashes_neither_hang_nor_crash() {
    let line = |attributes: &str| format!(r#"<path id="p" d="M 0 10 H 100" fill="none" stroke="red" {attributes}/>"#);
    let many = "3 ".repeat(100_000);
    for (dashes, most) in [
        // Shorter than anything can be sewn, with gaps that close and gaps that don't.
        ("0.000000001", 1),
        ("0.000000001 1", 101),
        ("1e-300 1e300", 1),
        ("1e300 1e300 1e300", 1),
        ("1e308 1e308", 1),
        ("NaN", 1),
        (many.as_str(), 17),
    ] {
        for offset in ["0", "1e300", "-1e300", "NaN", "inf"] {
            let read = automatic(&line(&format!(r#"stroke-dasharray="{dashes}" stroke-dashoffset="{offset}""#)));
            let sewn: usize = read.design.elements().iter().map(|e| e.shape.path().subpaths.len()).sum();
            assert!(sewn <= most, "{sewn} dashes of {} at {offset}", &dashes[..dashes.len().min(20)]);
        }
        automatic(&line(&format!(r#"pathLength="1e-300" stroke-dasharray="{dashes}""#)));
        automatic(&line(&format!(r#"pathLength="1e300" stroke-dasharray="{dashes}""#)));
    }
    // Each dash is a unit of work, so a long line of short ones runs out of a small budget and says so.
    let back_and_forth = "H 100 H 0 ".repeat(1000);
    let long = millimetres(&format!(r#"<path d="M 0 0 {back_and_forth}" fill="none" stroke="red" stroke-dasharray="0.5"/>"#));
    let read = |max_work: u64| read_with(long.as_bytes(), &Budget { max_work, ..Budget::DEFAULT }, Reading { auto: true, ..Reading::default() });
    assert_eq!(read(100_000).unwrap_err().code, Code::BudgetExhausted);
    assert_eq!(read(10_000_000).unwrap().design.elements()[0].shape.path().subpaths.len(), 200_000);
}

#[test]
fn req_svg_025_a_stroke_of_no_width_has_no_line() {
    let file = |width: &str, more: &str| format!(r#"<rect id="r" width="20" height="10" fill="blue" stroke="red" stroke-width="{width}" {more}/>"#);
    let said = |read: &stitchcraft_svg::Svg| warnings(read);
    for width in ["0", "0mm", "0%"] {
        let read = automatic(&file(width, ""));
        assert_eq!((ids(&read), said(&read)), (vec!["svg:r:fill"], Vec::new()), "{width}");
        // With settings, or without `--auto`, it sews as Ink/Stitch sews it, and says so.
        for read in [automatic(&file(width, r#"inkstitch:angle="10""#)), svg(millimetres(&file(width, "")))] {
            assert_eq!(ids(&read), ["svg:r:fill", "svg:r:stroke"]);
            let line =
                "warning SC-W0802: `r` has a stroke of no width, which a viewer doesn't show; its line is stitched, as Ink/Stitch stitches it.";
            assert!(said(&read).iter().any(|said| said == line), "{:?}", said(&read));
        }
    }
    // One below 0 is no length, and has no line either, which is said.
    let read = automatic(&file("-2", ""));
    assert_eq!(ids(&read), ["svg:r:fill"]);
    assert_eq!(said(&read), ["warning SC-W0804: The stroke-width of `r`, \"-2\", is not a length of 0 or more; no line is stitched."]);
    // A paint of opacity 0 isn't there, and a shape that paints nothing says nothing of its outline.
    let read = automatic(r#"<rect id="r" width="9" height="9" stroke="red" stroke-opacity="0"/><path d="" fill="none"/>"#);
    assert_eq!((ids(&read), said(&read)), (vec!["svg:r:fill"], Vec::new()));
    // A child may set a width of its own again, and a width that isn't a length at all keeps the one round it.
    let inside = |round: &str, own: &str| {
        automatic(&format!(r#"<g stroke-width="{round}"><path id="p" d="M 0 0 H 9" fill="none" stroke="red" {own}/></g>"#)).design.elements().len()
    };
    let own = [r#"stroke-width="1""#, r#"stroke-width="thick""#, ""];
    assert_eq!((own.map(|own| inside("0", own)), own.map(|own| inside("2", own))), ([1, 0, 0], [1, 1, 1]));
}

#[test]
fn req_svg_025_what_a_shape_with_settings_doesn_t_sew_of_its_drawing_is_said() {
    let shape = r##"<path id="p" d="M 0 10 H 30" fill="none" stroke="red" MORE marker-end="url(#none)" stroke-dasharray="5 3" opacity="0.5"/>"##;
    let own = shape.replace("MORE", r#"inkstitch:stroke_method="running_stitch""#);
    for read in [automatic(&own), svg(millimetres(&shape.replace("MORE", "")))] {
        // The line is whole and in its full colour.
        let line = element(&read, "svg:p:stroke");
        assert_eq!((line.shape.path().subpaths.len(), line.thread.color.to_string()), (1, "#ff0000".to_string()));
        let said = warnings(&read);
        let about: Vec<&String> = said.iter().filter(|said| said.contains("`p`")).collect();
        assert_eq!(
            about,
            [
                "warning SC-W0802: `p` has markers (arrowheads and the like), which are not stitched.",
                "warning SC-W0802: `p` is drawn dashed; its line is stitched without gaps, as Ink/Stitch stitches it.",
                "warning SC-W0802: `p` is see-through, which thread isn't; it is stitched in its full colour, as Ink/Stitch stitches it.",
            ]
        );
    }
    // Dashes and a width of a line that isn't drawn are no news, nor is an opacity of 1.
    let read = svg(millimetres(r#"<rect width="9" height="9" stroke-width="0" stroke-dasharray="5" stroke-opacity="0.5" opacity="1"/>"#));
    assert!(read.warnings.is_empty(), "{:?}", warnings(&read));
    // Either paint alone may be see-through, by its opacity or its colour's alpha.
    for paint in [r#"fill-opacity="0.5""#, r#"fill="rgba(0,0,0,0.5)""#, r#"stroke="red" stroke-opacity="50%""#, r#"stroke="rgba(255,0,0,0.5)""#] {
        let read = svg(millimetres(&format!(r#"<rect id="r" width="9" height="9" {paint}/>"#)));
        assert!(warnings(&read).len() == 1 && warnings(&read)[0].contains("`r` is see-through"), "{paint}: {:?}", warnings(&read));
    }
}
