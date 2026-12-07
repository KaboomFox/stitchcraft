//! `REQ-SVG-001`: what an SVG file draws becomes the design exactly. Every element a viewer shows is
//! there, in document order (a shape's fill before its stroke) and in its colours, at its position to
//! within a micrometre; what a viewer hides is not.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used)]

use crate::common;

use common::{all_at, at, ends, fixture, ids, svg, warnings};
use stitchcraft_core::units::MM_PER_SVG_PX as MM;
use stitchcraft_core::{Budget, Code, Mm, math};
use stitchcraft_engine::design::{FillRule, Segment, Shape};
use stitchcraft_engine::generators::manual::manual_stitch;
use stitchcraft_engine::generators::passes::RepeatParams;
use stitchcraft_params::ParamSet;
use stitchcraft_plan::Rgb;

#[test]
fn req_svg_001_an_inkscape_document_in_millimetres() {
    let svg = svg(fixture("inkscape-mm.svg"));
    assert_eq!(ids(&svg), ["svg:rect1:fill", "svg:rect1:stroke", "svg:circle1:fill", "svg:path1:stroke", "svg:ellipse1:fill"]);
    let e = svg.design.elements();
    // The rectangle, moved by its layer's translate(10,5): a fill and a stroke along the same outline.
    assert_eq!(e[0].shape, Shape::Fill { path: e[1].shape.path().clone(), rule: FillRule::NonZero, gradient: None });
    assert!(matches!(e[1].shape, Shape::Stroke { .. }));
    all_at(&ends(&e[0])[0], &[(10.0, 5.0), (40.0, 5.0), (40.0, 25.0), (10.0, 25.0)]);
    assert!(e[0].shape.path().subpaths[0].closed);
    assert_eq!((e[0].thread.color, e[1].thread.color), (Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)));
    assert_eq!((e[0].name.as_deref(), e[2].name.as_deref()), (Some("Red box"), None));
    // The circle: centre (60, 15), radius 8, from its top round to its right and back, as inkex draws it,
    // every node on it.
    let circle = &ends(&e[2])[0];
    assert_eq!(circle.len(), 7);
    all_at(&[circle[0], circle[4], circle[6]], &[(60.0, 7.0), (68.0, 15.0), (60.0, 7.0)]);
    for p in circle {
        assert!((math::hypot(p.x() - 60.0, p.y() - 15.0) - 8.0).abs() <= common::UM, "{p:?} is off the circle");
    }
    assert_eq!(e[2].thread.color, Rgb::new(0, 255, 0));
    // The path: the curve's control points exactly, the arc ending exactly where it says, closed.
    let path = &e[3].shape.path().subpaths[0];
    at(path.start, 10.0, 35.0);
    let Segment::Cubic(c1, c2, end) = path.segments[0] else { panic!("{:?}", path.segments[0]) };
    all_at(&[c1, c2, end], &[(20.0, 30.0), (30.0, 40.0), (40.0, 35.0)]);
    at(path.segments.last().unwrap().end(), 60.0, 45.0);
    assert!(path.closed);
    assert_eq!(e[3].thread.color, Rgb::new(0, 0, 0));
    // The gradient is stitched in its first colour, and says so; the hidden layer is not there.
    assert_eq!(e[4].thread.color, Rgb::new(0x00, 0xaa, 0x00));
    assert_eq!(warnings(&svg), ["warning SC-W0802: The fill of `ellipse1` is a gradient; it is stitched in the gradient's first colour, #00aa00."]);
}

#[test]
fn req_svg_001_arcs_are_read_in_the_pieces_inkex_cuts_them_into() {
    // inkex, which Ink/Stitch reads files with, cuts an arc into equal pieces, one more than the whole
    // quarter turns it makes, each a cubic curve. Manual stitch puts a needle point on each piece's end, so
    // a file sews the same in both.
    let drawn =
        |body: &str| svg(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="100mm" viewBox="0 0 100 100">{body}</svg>"#));
    let pieces =
        |data: &str| drawn(&format!(r#"<path d="{data}" fill="none" stroke="red"/>"#)).design.elements()[0].shape.path().subpaths[0].segments.len();
    // A quarter turn, a half, 3 quarters, and a turn of 30°.
    let arcs = ["M 10 50 A 20 20 0 0 1 30 30", "M 10 50 A 20 20 0 0 1 50 50", "M 30 30 A 20 20 0 1 0 50 50", "M 10 50 A 20 20 0 0 1 12.68 40"];
    assert_eq!(arcs.map(pieces), [2, 3, 4, 1]);
    // A circle as inkex draws it: from its top, 3 quarters round to its right and a quarter back, turning
    // left on screen, in 4 pieces and 2.
    let circle = drawn(r#"<circle cx="50" cy="50" r="20" fill="none" stroke="red"/>"#);
    let element = &circle.design.elements()[0];
    let (a, b) = (18.477_590_650_225_736, 7.653_668_647_301_796);
    let nodes = [(50.0, 30.0), (50.0 - a, 50.0 - b), (50.0 - 14.142_135_623_730_95, 64.142_135_623_730_95), (50.0 + b, 50.0 + a), (70.0, 50.0)];
    let back = [(64.142_135_623_730_95, 50.0 - 14.142_135_623_730_95), (50.0, 30.0)];
    all_at(&ends(element)[0], &[&nodes[..], &back[..]].concat());
    // Manual stitch sews 6 stitches round it, and 2 round each corner of a rounded rectangle.
    let manual = |element: &stitchcraft_engine::design::Element| {
        let once = RepeatParams::from_set(&ParamSet::new()).unwrap().params;
        manual_stitch(element.shape.path(), None, &once, Mm::new(0.3).unwrap(), &mut Budget::DEFAULT.meter()).unwrap().runs
    };
    assert_eq!(manual(element)[0].len(), 7);
    let rounded = drawn(r#"<rect x="10" y="10" width="40" height="20" rx="5" fill="none" stroke="red"/>"#);
    assert_eq!(manual(&rounded.design.elements()[0])[0].len(), 13);
}

#[test]
fn req_svg_001_a_path_has_the_subpaths_a_viewer_draws() {
    // A move-to with nothing drawn after it is no subpath, and a line after a closepath starts a new one at
    // the closed subpath's start, as SVG has it. inkex keeps the first as a subpath of 1 point and runs the
    // second on in the closed subpath, so Ink/Stitch counts other subpaths (DEV-SVG-011).
    let svg = svg(r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="100mm" viewBox="0 0 100 100" fill="none" stroke="red">
          <path id="lone" d="M 0 0 L 40 0 M 20 20"/>
          <path id="after" d="M 0 0 L 10 0 L 10 10 Z L 5 5"/>
        </svg>"#);
    let e = svg.design.elements();
    let [lone, after] = [ends(&e[0]), ends(&e[1])];
    assert_eq!(lone.len(), 1, "{lone:?}");
    all_at(&lone[0], &[(0.0, 0.0), (40.0, 0.0)]);
    assert_eq!(after.len(), 2, "{after:?}");
    all_at(&after[0], &[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]);
    all_at(&after[1], &[(0.0, 0.0), (5.0, 5.0)]);
    assert_eq!(e[1].shape.path().subpaths.iter().map(|s| s.closed).collect::<Vec<_>>(), [true, false]);
    assert!(svg.warnings.is_empty(), "{:?}", warnings(&svg));
}

#[test]
fn req_svg_001_pixels_nested_transforms_and_basic_shapes() {
    let svg = svg(fixture("px-document.svg"));
    // A line has no inside to fill, so only its stroke is there.
    assert_eq!(ids(&svg), ["svg:line:stroke", "svg:triangle:fill", "svg:zigzag:stroke"]);
    assert_eq!(warnings(&svg), Vec::<String>::new());
    let e = svg.design.elements();
    // Without a viewBox a user unit is a CSS pixel, 1/96 inch. The inner transform applies first:
    // (0, 0) moves to (96, 0), and the quarter turn takes that to (0, 96) px, (0, 25.4) mm.
    all_at(&ends(&e[0])[0], &[(0.0, 25.4), (0.0, 50.8)]);
    assert_eq!(e[0].thread.color, Rgb::new(0x80, 0x00, 0x80));
    all_at(&ends(&e[1])[0], &[(0.0, 0.0), (25.4, 0.0), (25.4, 25.4)]);
    assert!(e[1].shape.path().subpaths[0].closed);
    assert_eq!(e[1].thread.color, Rgb::new(0xff, 0x88, 0x00));
    // `currentColor` is the element's own `color`.
    all_at(&ends(&e[2])[0], &[(0.0, 0.0), (12.7, 12.7), (25.4, 0.0)]);
    assert!(!e[2].shape.path().subpaths[0].closed);
    assert_eq!(e[2].thread.color, Rgb::new(0x00, 0x80, 0x80));
}

#[test]
fn req_svg_001_viewbox_scale_and_aspect_ratio() {
    let line = |attributes: &str| {
        let svg = svg(format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="100mm" viewBox="0 0 200 100" {attributes}><path d="M 0 0 L 200 100" stroke="red" fill="none"/></svg>"#
        ));
        ends(&svg.design.elements()[0])[0].clone()
    };
    // A 200 × 100 viewBox in a 100 mm square: halved to fit, and centred vertically.
    all_at(&line(""), &[(0.0, 25.0), (100.0, 75.0)]);
    all_at(&line(r#"preserveAspectRatio="none""#), &[(0.0, 0.0), (100.0, 100.0)]);
    all_at(&line(r#"preserveAspectRatio="xMaxYMax slice""#), &[(-100.0, 0.0), (100.0, 100.0)]);
    // Units inside the drawing are CSS units of its user space: 1in is 96 user units, here 96 mm.
    let svg = svg(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="100mm" viewBox="0 0 100 100"><rect x="1in" width="10%" height="5" /></svg>"#,
    );
    all_at(&ends(&svg.design.elements()[0])[0], &[(96.0, 0.0), (106.0, 0.0), (106.0, 5.0), (96.0, 5.0)]);
}

#[test]
fn req_svg_001_a_root_with_one_size_takes_the_other_from_its_viewbox_s_shape() {
    // A viewer sizes the side not given by the viewBox's shape (SVG 2): a 100 × 50 viewBox 100 mm wide is
    // 50 mm high, and its diagonal line is 100 × 50 mm. Ink/Stitch takes both sides from the viewBox, in
    // pixels (DEV-SVG-009).
    let line = |attributes: &str| {
        let svg = svg(format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50" {attributes}><path d="M 0 0 L 100 50" stroke="red" fill="none"/></svg>"#
        ));
        ends(&svg.design.elements()[0])[0].clone()
    };
    all_at(&line(r#"width="100mm""#), &[(0.0, 0.0), (100.0, 50.0)]);
    all_at(&line(r#"height="25mm""#), &[(0.0, 0.0), (50.0, 25.0)]);
    all_at(&line(r#"width="100mm" preserveAspectRatio="none""#), &[(0.0, 0.0), (100.0, 50.0)]);
    // A percentage is of a viewport a file does not have, and counts as not given.
    all_at(&line(r#"width="50%" height="25mm""#), &[(0.0, 0.0), (50.0, 25.0)]);
}

#[test]
fn req_svg_001_colours_and_paint_order() {
    let svg = svg(r##"<svg xmlns="http://www.w3.org/2000/svg" color="#123456">
          <g fill="#f00" stroke="currentColor">
            <rect id="a" width="1" height="1"/>
            <rect id="b" width="1" height="1" fill="rgb(0, 128, 255)" stroke="hsl(120, 100%, 50%)" paint-order="stroke"/>
            <rect id="c" width="1" height="1" style="fill:darkorange;stroke:none" fill="blue"/>
          </g>
        </svg>"##);
    // The fill is sewn before the stroke, as Ink/Stitch sews them, even where `paint-order` paints the
    // stroke first.
    assert_eq!(ids(&svg), ["svg:a:fill", "svg:a:stroke", "svg:b:fill", "svg:b:stroke", "svg:c:fill"]);
    let colours: Vec<_> = svg.design.elements().iter().map(|e| e.thread.color.to_string()).collect();
    assert_eq!(colours, ["#ff0000", "#123456", "#0080ff", "#00ff00", "#ff8c00"]);
    assert_eq!(warnings(&svg), ["warning SC-W0802: `b` paints its stroke first (`paint-order`); its fill is sewn first, as Ink/Stitch sews them."]);
}

#[test]
fn req_svg_001_what_a_viewer_hides_is_left_out_quietly() {
    let svg = svg(r#"<svg xmlns="http://www.w3.org/2000/svg">
          <defs><rect id="in-defs" width="1" height="1"/></defs>
          <rect id="none" width="1" height="1" display="none"/>
          <g style="display:none"><rect id="in-hidden-group" width="1" height="1"/><text>hidden</text></g>
          <g visibility="hidden"><rect id="hidden" width="1" height="1"/><rect id="shown" width="1" height="1" visibility="visible"/></g>
          <g opacity="0"><rect id="transparent" width="1" height="1" visibility="visible"/></g>
          <rect id="clear-fill" width="1" height="1" fill-opacity="0" stroke="red"/>
          <rect id="no-paint" width="1" height="1" fill="none"/>
          <defs>
            <linearGradient id="clear"><stop offset="0" stop-color="red" stop-opacity="0"/><stop offset="1" stop-color="blue" stop-opacity="0%"/></linearGradient>
            <linearGradient id="clear-swatch"><stop stop-color="transparent"/></linearGradient>
            <linearGradient id="clear-current" color="transparent"><stop stop-color="currentColor"/></linearGradient>
          </defs>
          <rect id="clear-gradient" width="1" height="1" fill="url(#clear)"/>
          <rect id="clear-swatch-fill" width="1" height="1" fill="url(#clear-swatch)"/>
          <rect id="clear-current-fill" width="1" height="1" fill="url(#clear-current)"/>
          <rect id="clear-colour" width="1" height="1" fill="currentColor" color="transparent"/>
          <g color="rgba(0, 0, 255, 0)"><rect id="clear-inherited" width="1" height="1" stroke="currentColor" fill="none"/></g>
          <switch>
            <text requiredExtensions="http://example.org/extension">not chosen</text>
            <rect id="chosen" width="1" height="1"/>
            <rect id="not-chosen" width="1" height="1"/>
          </switch>
          <text id="hidden-text" visibility="hidden">invisible</text>
        </svg>"#);
    assert_eq!(ids(&svg), ["svg:shown:fill", "svg:clear-fill:stroke", "svg:chosen:fill"]);
    assert_eq!(warnings(&svg), Vec::<String>::new());
}

#[test]
fn req_svg_001_ids_name_the_svg_elements() {
    let svg = svg(r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape">
          <path d="M 0 0 L 1 1" stroke="red" fill="none"/>
          <path id="twin" d="M 0 0 L 1 1" stroke="red" fill="none" inkscape:label=" Left eye "/>
          <path d="M 0 0 L 1 1" stroke="red" fill="none"/>
          <path id="twin" d="M 0 0 L 1 1" stroke="red" fill="none"/>
          <path id="path@1" d="M 0 0 L 1 1" stroke="red" fill="none"/>
          <path id="LONG" d="M 0 0 L 1 1" stroke="red" fill="none"/>
        </svg>"#
        .replace("LONG", &"x".repeat(300)));
    // Without an id (or with one too long for an element id), the n-th element of its kind; a repeated
    // id gets a suffix.
    let expected = ["svg:path@1:stroke", "svg:twin:stroke", "svg:path@3:stroke", "svg:twin~2:stroke", "svg:path@1~2:stroke", "svg:path@6:stroke"];
    assert_eq!(ids(&svg), expected);
    let names: Vec<_> = svg.design.elements().iter().map(|e| e.name.as_deref()).collect();
    assert_eq!(names, [None, Some("Left eye"), None, None, None, None]);
}

#[test]
fn req_svg_001_paint_servers_become_colours() {
    let svg = svg(r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink">
          <defs>
            <linearGradient id="stops" color="#00ff00"><stop offset="0" style="stop-color:currentColor"/><stop offset="1" stop-color="red"/></linearGradient>
            <radialGradient id="via" href="#stops"/>
            <linearGradient id="to-pattern" xlink:href="#dots"/>
            <linearGradient id="empty"/>
            <linearGradient id="loop-a" xlink:href="#loop-b"/><linearGradient id="loop-b" xlink:href="#loop-a"/>
            <pattern id="dots" width="2" height="2"/>
            <linearGradient id="odd-stop"><stop offset="0" stop-color="not-a-colour"/></linearGradient>
            <linearGradient id="first"><stop offset="0" stop-color="#ff0000"/></linearGradient>
            <linearGradient id="first"><stop offset="0" stop-color="#0000ff"/></linearGradient>
            <linearGradient id="fading"><stop offset="0" stop-color="#0000ff" stop-opacity="0"/><stop offset="1" stop-color="#ff0000"/></linearGradient>
          </defs>
          <rect id="a" width="1" height="1" fill="url(#via)"/>
          <rect id="b" width="1" height="1" fill="url(#to-pattern) blue"/>
          <rect id="c" width="1" height="1" fill="url(#empty)"/>
          <rect id="d" width="1" height="1" fill="url(#loop-a)"/>
          <rect id="e" width="1" height="1" fill="url(#odd-stop)"/>
          <rect id="f" width="1" height="1" fill="url(#missing) green"/>
          <rect id="g" width="1" height="1" fill="url(#missing)"/>
          <rect id="h" width="1" height="1" fill="url(#dots)"/>
          <rect id="i" width="1" height="1" fill="none" stroke="url(#stops)"/>
          <rect id="j" width="1" height="1" fill="url(#first)"/>
          <rect id="k" width="1" height="1" fill="url(#fading)"/>
        </svg>"##);
    // A gradient's first colour (currentColor there is the gradient's own `color`); a gradient without
    // stops, an `href` to something else or a loop paints nothing, as in a viewer; so does a reference
    // to nothing, unless it has a fallback; the first element with an id is the one used. A gradient of
    // one colour is that colour without a note, unless the colour does not read and black is used. A
    // gradient that fades in from a stop a viewer doesn't show is stitched in the first colour it shows.
    assert_eq!(ids(&svg), ["svg:a:fill", "svg:e:fill", "svg:f:fill", "svg:i:stroke", "svg:j:fill", "svg:k:fill"]);
    let colours: Vec<_> = svg.design.elements().iter().map(|e| e.thread.color.to_string()).collect();
    assert_eq!(colours, ["#00ff00", "#000000", "#008000", "#00ff00", "#ff0000", "#ff0000"]);
    assert_eq!(
        warnings(&svg),
        [
            "warning SC-W0802: The fill of `a` is a gradient; it is stitched in the gradient's first colour, #00ff00.",
            "warning SC-W0802: The fill of `e` is a gradient; it is stitched in the gradient's first colour, #000000.",
            "warning SC-W0802: The fill of `h` is a `<pattern>`, which is not stitched; the fill is left out.",
            "warning SC-W0802: The stroke of `i` is a gradient; it is stitched in the gradient's first colour, #00ff00.",
            "warning SC-W0802: The fill of `k` is a gradient; it is stitched in the gradient's first colour, #ff0000.",
        ]
    );
}

#[test]
fn req_svg_001_a_transform_that_flattens_a_shape_leaves_it_out() {
    // A viewer shows nothing of a shape or a group whose transform flattens it to a line or a point (CSS
    // Transforms 1, transform function lists); a shape mirrored or turned is shown (DEV-SVG-012).
    let svg = svg(r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="100mm" viewBox="0 0 100 100">
          <rect id="squashed" width="10" height="10" fill="red" stroke="black" transform="scale(0 1)"/>
          <g id="slanted" transform="matrix(1 1 1 1 0 0)"><path id="diagonal" d="M 0 0 L 10 0 L 10 10" stroke="black" fill="none"/></g>
          <g transform="rotate(30)"><rect id="dot" width="10" height="10" fill="red" transform="scale(0)"/></g>
          <rect id="mirrored" x="-20" width="10" height="10" fill="red" transform="scale(-1 1) rotate(90 -15 5)"/>
        </svg>"#);
    assert_eq!(ids(&svg), ["svg:mirrored:fill"]);
    assert_eq!(
        warnings(&svg),
        [
            "warning SC-W0804: The transform of `squashed` flattens it to a line or a point, which a viewer doesn't show, so it is left out.",
            "warning SC-W0804: The transform of `slanted` flattens it to a line or a point, which a viewer doesn't show, so it is left out with everything inside it.",
            "warning SC-W0804: The transform of `dot` flattens it to a line or a point, which a viewer doesn't show, so it is left out.",
        ]
    );
}

#[test]
fn req_svg_001_basic_shape_attributes() {
    let svg = svg(r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="100mm" viewBox="0 0 100 100">
          <rect id="one-radius" x="10" y="10" width="20" height="10" rx="2"/>
          <ellipse id="one-ellipse-radius" cx="50" cy="50" ry="5"/>
          <circle id="relative" cx="50" cy="50" r="10%"/>
          <polyline id="odd" points="0,0 10,0 10" stroke="red" fill="none"/>
          <rect id="no-size" width="10"/>
          <circle id="no-radius" r="-1"/>
        </svg>"#);
    assert_eq!(ids(&svg), ["svg:one-radius:fill", "svg:one-ellipse-radius:fill", "svg:relative:fill", "svg:odd:stroke"]);
    let e = svg.design.elements();
    // One radius given: the other is the same, so the corners are round, not square.
    let rounded = &ends(&e[0])[0];
    assert_eq!(rounded.len(), 13);
    at(rounded[0], 12.0, 10.0);
    // An ellipse with one radius is a circle of that radius (SVG 2's `auto`), from its top.
    at(ends(&e[1])[0][0], 50.0, 45.0);
    // A percentage radius is of the viewport's diagonal over √2: 10 % of 100 here.
    at(ends(&e[2])[0][0], 50.0, 40.0);
    // A point list that runs out mid-point keeps the points before it, and says so.
    all_at(&ends(&e[3])[0], &[(0.0, 0.0), (10.0, 0.0)]);
    assert_eq!(svg.warnings.len(), 3, "odd is cut, no-size and no-radius draw nothing: {:?}", warnings(&svg));
}

#[test]
fn diag_sc_w0804_a_list_of_points_with_an_error_is_stitched_up_to_the_error() {
    // A viewer draws a polyline up to an error in its points, and the adapter stitches it so and says so.
    // inkex skips what is not a number, and Ink/Stitch sews all 4 points (DEV-SVG-010).
    let svg = svg(r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="100mm" viewBox="0 0 100 100" fill="none" stroke="red">
          <polyline id="cut" points="0,0 10,0 10,10 x 0,10"/>
          <polyline id="early" points="0,0 x 10,0 10,10"/>
          <polygon id="odd" points="0,0 10,0 10"/>
        </svg>"#);
    assert_eq!(ids(&svg), ["svg:cut:stroke", "svg:odd:stroke"]);
    all_at(&ends(&svg.design.elements()[0])[0], &[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]);
    let said = warnings(&svg);
    assert_eq!(said.len(), 3, "{said:?}");
    assert!(said[0].starts_with("warning SC-W0804: The list of points of `cut` has an error ("), "{}", said[0]);
    assert!(said[0].ends_with("); it is stitched up to the error."), "{}", said[0]);
    assert!(said[1].starts_with("warning SC-W0804: The list of points of `early` has an error before it draws anything ("), "{}", said[1]);
    assert_eq!(said[2], "warning SC-W0804: The list of points of `odd` has an error (an odd number of coordinates); it is stitched up to the error.");
}

#[test]
fn req_svg_001_circles_and_ellipses_start_at_the_top_and_turn_left() {
    // Ink/Stitch reads a circle or an ellipse as a path that starts at its top and turns left on screen, and
    // a running stitch starts where its path starts: the tie-in and the way round follow.
    let svg = svg(r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="100mm" viewBox="0 0 100 100" fill="none" stroke="red">
          <circle cx="50" cy="50" r="10"/><ellipse cx="50" cy="50" rx="20" ry="10"/>
        </svg>"#);
    for (element, (rx, ry)) in svg.design.elements().iter().zip([(10.0, 10.0), (20.0, 10.0)]) {
        let points = &ends(element)[0];
        // As inkex draws it: from the top 3 quarters round to the right, in 4 pieces, and a quarter on back
        // to the top, in 2.
        assert_eq!(points.len(), 7, "{points:?}");
        all_at(&[points[0], points[4], points[6]], &[(50.0, 50.0 - ry), (50.0 + rx, 50.0), (50.0, 50.0 - ry)]);
        // Turning left on screen, past the left to below the centre.
        assert!(points[1].x() < 50.0 && points[2].y() > 50.0, "{points:?}");
    }
}

#[test]
fn req_svg_001_percentages_without_a_viewbox() {
    // Of the root's size in pixels, when it has one…
    let sized = svg(r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><rect width="50%" height="50%"/></svg>"#);
    all_at(&ends(&sized.design.elements()[0])[0], &[(0.0, 0.0), (100.0 * MM, 0.0), (100.0 * MM, 50.0 * MM), (0.0, 50.0 * MM)]);
    // …else of a viewer's default size, 300 × 150 pixels.
    let relative = svg(r#"<svg xmlns="http://www.w3.org/2000/svg" width="50%"><rect width="50%" height="10%"/></svg>"#);
    all_at(&ends(&relative.design.elements()[0])[0], &[(0.0, 0.0), (150.0 * MM, 0.0), (150.0 * MM, 15.0 * MM), (0.0, 15.0 * MM)]);
}

#[test]
fn req_svg_001_radii_follow_the_specification() {
    let svg = svg(r#"<svg xmlns="http://www.w3.org/2000/svg">
          <rect id="square" width="10" height="10" rx="0" ry="2"/>
          <rect id="negative" width="10" height="10" rx="-2" ry="1"/>
          <ellipse id="zero" cx="5" cy="5" rx="0" ry="5"/>
          <ellipse id="flat" cx="5" cy="5" rx="5" ry="0"/>
          <circle id="dot" cx="5" cy="5" r="0"/>
        </svg>"#);
    // A radius of zero means square corners; a negative one is as if missing, so the other one is used.
    assert_eq!(ids(&svg), ["svg:square:fill", "svg:negative:fill"]);
    let segments = |i: usize| svg.design.elements()[i].shape.path().subpaths[0].segments.len();
    assert_eq!((segments(0), segments(1)), (3, 12));
    // An ellipse or circle with a zero radius draws nothing.
    assert_eq!(
        warnings(&svg),
        [
            "warning SC-W0804: `zero` draws nothing: its size or its data is empty. It is left out.",
            "warning SC-W0804: `flat` draws nothing: its size or its data is empty. It is left out.",
            "warning SC-W0804: `dot` draws nothing: its size or its data is empty. It is left out.",
        ]
    );
}

#[test]
fn req_svg_001_only_svg_elements_draw_and_gradient_stops_are_stops() {
    let svg = svg(r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:x="http://example.org/x">
          <x:rect width="1" height="1"/>
          <linearGradient id="described"><desc>first comes a description</desc><stop stop-color="blue"/></linearGradient>
          <pattern id="odd"><stop stop-color="lime"/></pattern>
          <linearGradient id="to-odd" href="#odd"/>
          <rect id="a" width="1" height="1" fill="url(#described)"/>
          <rect id="b" width="1" height="1" fill="url(#to-odd)"/>
        </svg>"##);
    // The rect in another namespace is not SVG's; a stop is found past other children, and only in
    // gradients.
    assert_eq!(ids(&svg), ["svg:a:fill"]);
    assert_eq!(svg.design.elements()[0].thread.color, Rgb::new(0, 0, 255));
}

#[test]
fn req_svg_001_paints_as_editors_write_them() {
    let svg = svg(r##"<svg xmlns="http://www.w3.org/2000/svg" color="#123456">
          <defs>
            <linearGradient id="swatch"><stop offset="0" stop-color="#2a7a3a"/></linearGradient>
            <linearGradient id="current"><stop offset="0" stop-color="CurrentColor"/><stop offset="1" stop-color="red"/></linearGradient>
          </defs>
          <rect id="icc" width="1" height="1" fill="#cd853f icc-color(sRGB-IEC61966-2.1, 0.8, 0.52, 0.25)" stroke="#ff0000 icc-color(p, 1, 0, 0)"/>
          <rect id="lower" width="1" height="1" fill="none" stroke="currentcolor"/>
          <rect id="upper" width="1" height="1" style="fill:none;stroke:CURRENTCOLOR"/>
          <rect id="fallback" width="1" height="1" fill="url(#missing) currentcolor"/>
          <rect id="attribute" width="1" height="1" style="fill:bogus" fill="#00ff00"/>
          <rect id="last-valid" width="1" height="1" style="fill:#0000ff;fill:bogus"/>
          <rect id="solid" width="1" height="1" fill="url(#swatch)"/>
          <rect id="stop" width="1" height="1" fill="url(#current)"/>
        </svg>"##);
    // Inkscape's colour-managed colours are sewn in their sRGB colour, keywords ignore case, an invalid
    // declaration gives way to the next valid one, as in CSS, and a gradient of one colour (an Inkscape
    // swatch) is that colour.
    assert_eq!(
        ids(&svg),
        [
            "svg:icc:fill",
            "svg:icc:stroke",
            "svg:lower:stroke",
            "svg:upper:stroke",
            "svg:fallback:fill",
            "svg:attribute:fill",
            "svg:last-valid:fill",
            "svg:solid:fill",
            "svg:stop:fill"
        ]
    );
    let colours: Vec<_> = svg.design.elements().iter().map(|e| e.thread.color.to_string()).collect();
    assert_eq!(colours, ["#cd853f", "#ff0000", "#123456", "#123456", "#123456", "#00ff00", "#0000ff", "#2a7a3a", "#123456"]);
    assert_eq!(warnings(&svg), ["warning SC-W0802: The fill of `stop` is a gradient; it is stitched in the gradient's first colour, #123456."]);
}

#[test]
fn req_svg_001_lengths_with_spaces_around_them() {
    let svg = svg(r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="100mm" viewBox="0 0 100 100">
          <line id="line" x1="0" y1=" 80 " x2="10 " y2="0" stroke="red"/>
          <rect id="rect" x=" 5" y="5" width="10 " height="	10"/>
        </svg>"#);
    all_at(&ends(&svg.design.elements()[0])[0], &[(0.0, 80.0), (10.0, 0.0)]);
    all_at(&ends(&svg.design.elements()[1])[0], &[(5.0, 5.0), (15.0, 5.0), (15.0, 15.0), (5.0, 15.0)]);
    assert_eq!(warnings(&svg), Vec::<String>::new());
}

#[test]
fn req_svg_001_files_that_say_they_are_latin_1() {
    let mut file = br#"<?xml version="1.0" encoding="ISO-8859-1"?><svg xmlns="http://www.w3.org/2000/svg"><rect id="Z"#.to_vec();
    file.push(0xfc);
    file.extend_from_slice(br#"rich" width="1" height="1"/></svg>"#);
    let svg = svg(file);
    assert_eq!(ids(&svg), ["svg:Z\u{fc}rich:fill"]);
}

#[test]
fn req_svg_001_illustrator_s_entities() {
    // Illustrator's "Preserve Illustrator Editing Capabilities" declares its namespaces as entities.
    let svg = svg(r#"<?xml version="1.0" encoding="utf-8"?>
        <!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd" [
            <!ENTITY ns_extend "http://ns.adobe.com/Extensibility/1.0/">
            <!ENTITY ns_ai "http://ns.adobe.com/AdobeIllustrator/10.0/">
        ]>
        <svg xmlns:x="&ns_extend;" xmlns:i="&ns_ai;" xmlns="http://www.w3.org/2000/svg" width="10mm" height="10mm" viewBox="0 0 10 10">
          <rect id="square" x="1" y="1" width="2" height="2" i:knockout="Off"/>
        </svg>"#);
    assert_eq!(ids(&svg), ["svg:square:fill"]);
    assert_eq!(warnings(&svg), Vec::<String>::new());
}

#[test]
fn reading_is_bounded_by_the_budget() {
    let file = format!(r#"<svg xmlns="http://www.w3.org/2000/svg">{}</svg>"#, r#"<path d="M 0 0 L 1 1" stroke="red"/>"#.repeat(100));
    let d = stitchcraft_svg::read(file.as_bytes(), &Budget { max_stitches: 1, max_work: 50 }).unwrap_err();
    assert_eq!(d.code, Code::BudgetExhausted);
    assert_eq!(d.to_string(), "error SC-E0004: Reading the SVG file needed more than the work budget of 50 units.");
    assert!(stitchcraft_svg::read(file.as_bytes(), &Budget { max_stitches: 1, max_work: 500 }).is_ok());
    // Exactly: two units per XML node (one to find ids and Ink/Stitch's commands, the root included, and
    // one to read it), and one more per 8 bytes of a point list (here 15 bytes: 2).
    let exact = |file: &str, units: u64| {
        let budget = |max_work| Budget { max_stitches: 1, max_work };
        assert!(stitchcraft_svg::read(file.as_bytes(), &budget(units)).is_ok(), "{units} units are enough for {file}");
        assert!(stitchcraft_svg::read(file.as_bytes(), &budget(units - 1)).is_err(), "{} units are not enough for {file}", units - 1);
    };
    exact(r#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="1" height="1"/><rect width="1" height="1"/></svg>"#, 3 + 2);
    exact(r#"<svg xmlns="http://www.w3.org/2000/svg"><polyline points="0,0 1,1 2,2 3,3" stroke="red" fill="none"/></svg>"#, 2 + 1 + 2);
    // An `ignore_layer` command costs one more unit per step up from it: here the group, the `<svg>`
    // element and the document. The root is not read, so 4 to find, 3 to look for layers, 3 to read.
    exact(
        r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><symbol id="inkstitch_ignore_layer"/><g><use xlink:href="#inkstitch_ignore_layer"/></g></svg>"##,
        4 + 3 + 3,
    );
    // A `style` attribute costs a unit per 8 bytes each time it is read, and a gradient's stop is read
    // again for each shape the gradient paints: 8,000 bytes more in its style cost 10 shapes 10,000 units.
    let painted = |comment: &str| {
        let gradient = format!(r#"<linearGradient id="g"><stop style="stop-color:red;/*{comment}*/"/></linearGradient>"#);
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg">{gradient}{}</svg>"#, r#"<rect width="1" height="1" fill="url(#g)"/>"#.repeat(10))
    };
    exact(&painted(""), 65);
    exact(&painted(&"x".repeat(8_000)), 65 + 10 * 1_000);
}
