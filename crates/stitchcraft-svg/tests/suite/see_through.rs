//! `REQ-SVG-019`, `REQ-SVG-020` and `REQ-SVG-026`: an automatic element that a viewer sees through, or that a gradient paints,
//! sews in the colour the drawing shows there. The files are drawn 1 user unit to the millimetre.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use crate::common;

use common::{automatic, element, ids, millimetres, svg, warnings};
use stitchcraft_core::Budget;
use stitchcraft_engine::design::Reading;
use stitchcraft_plan::Rgb;
use stitchcraft_svg::{Svg, read_with};

const WHITE: Rgb = Rgb::new(255, 255, 255);

/// The colour of the element `id` of `body`.
#[track_caller]
fn colour(body: &str, id: &str) -> Rgb {
    element(&automatic(body), id).thread.color
}

/// The colours are the same to within `by` in each channel.
#[track_caller]
fn near(a: Rgb, b: Rgb, by: i32) {
    let apart = [(a.r, b.r), (a.g, b.g), (a.b, b.b)].map(|(a, b)| (i32::from(a) - i32::from(b)).abs());
    assert!(apart.iter().all(|apart| *apart <= by), "{a} is not {b}");
}

/// `over`, covering `alpha`, laid over `under`.
fn laid(over: Rgb, alpha: f64, under: Rgb) -> Rgb {
    let mix = |over: u8, under: u8| {
        let mixed = (f64::from(over) * alpha + f64::from(under) * (1.0 - alpha)).round();
        (0..=u8::MAX).find(|channel| f64::from(*channel) >= mixed).unwrap()
    };
    Rgb::new(mix(over.r, under.r), mix(over.g, under.g), mix(over.b, under.b))
}

const RED: Rgb = Rgb::new(255, 0, 0);
const BLUE: Rgb = Rgb::new(0, 0, 255);
const BLACK: Rgb = Rgb::new(0, 0, 0);

#[test]
fn req_svg_019_a_see_through_shape_sews_in_the_colour_it_shows_on_white() {
    let half = laid(RED, 0.5, WHITE);
    // However the drawing says it: the paint's opacity, the element's, a group's, or the colour's alpha.
    for shape in [
        r#"<rect id="r" width="20" height="20" fill="red" fill-opacity="0.5"/>"#,
        r#"<rect id="r" width="20" height="20" fill="red" opacity="50%"/>"#,
        r#"<g opacity="0.5"><rect id="r" width="20" height="20" fill="red"/></g>"#,
        r#"<svg opacity="0.5"><rect id="r" width="20" height="20" fill="red"/></svg>"#,
        r#"<rect id="r" width="20" height="20" fill="rgba(255,0,0,0.5)"/>"#,
        r#"<g color="rgba(255,0,0,0.5)"><rect id="r" width="20" height="20" fill="currentColor"/></g>"#,
    ] {
        let read = automatic(shape);
        near(element(&read, "svg:r:fill").thread.color, half, 1);
        let said = warnings(&read);
        assert!(said.len() == 1 && said[0].contains("The fill of `r` is see-through") && said[0].contains(&half.to_string()[..3]), "{said:?}");
    }
    // Together they fade it further. A quarter of a half of a half is left.
    let deep = r#"<g opacity="0.5"><g opacity="0.5"><rect id="r" width="20" height="20" fill="rgba(255,0,0,0.5)" fill-opacity="0.5"/></g></g>"#;
    near(colour(deep, "svg:r:fill"), laid(RED, 0.0625, WHITE), 1);
    // A stroke by its own opacity, whatever the fill's.
    let both = r#"<rect id="r" x="5" y="5" width="20" height="20" fill="blue" stroke="red" stroke-width="0.6" stroke-opacity="0.25"/>"#;
    let read = automatic(both);
    assert_eq!(element(&read, "svg:r:fill").thread.color, BLUE);
    near(element(&read, "svg:r:stroke").thread.color, laid(RED, 0.25, WHITE), 1);
    // An opaque shape keeps its colour, and nothing is said.
    let read = automatic(r#"<rect id="r" width="20" height="20" fill="red" opacity="7" fill-opacity="1"/>"#);
    assert_eq!((element(&read, "svg:r:fill").thread.color, read.warnings.len()), (RED, 0));
    // One nobody sees isn't sewn, and `context-fill` in a clone keeps the clone's alpha.
    assert!(
        automatic(r#"<rect width="20" height="20" opacity="0"/><rect width="20" height="20" fill="rgba(1,2,3,0)"/>"#).design.elements().is_empty()
    );
    let clone = r##"<defs><rect id="r" width="20" height="20" fill="context-fill"/></defs><g color="rgba(255,0,0,0.5)"><use id="u" href="#r" fill="currentColor"/></g>"##;
    near(colour(clone, "svg:u/r:fill"), half, 1);
}

#[test]
fn req_svg_019_a_see_through_shape_takes_in_what_lies_beneath_most_of_it() {
    // Over blue for `over` of its 20 mm, and over white for the rest.
    let across = |over: u32, more: &str| {
        format!(r#"<rect id="under" width="{over}" height="40" fill="blue"/>{more}<rect id="r" width="20" height="20" fill="red" opacity="0.5"/>"#)
    };
    near(colour(&across(12, ""), "svg:r:fill"), laid(RED, 0.5, BLUE), 1);
    near(colour(&across(8, ""), "svg:r:fill"), laid(RED, 0.5, WHITE), 1);
    // What is beneath keeps its own colour.
    assert_eq!(colour(&across(12, ""), "svg:under:fill"), BLUE);
    // Of 2 that show over as much of it, the lighter.
    near(colour(&across(10, ""), "svg:r:fill"), laid(RED, 0.5, WHITE), 1);
    // Only what is beneath, and the topmost of it: a shape drawn later doesn't count.
    near(colour(&across(20, r#"<rect width="20" height="20" fill="black"/>"#), "svg:r:fill"), laid(RED, 0.5, BLACK), 1);
    let later = r#"<rect id="r" width="20" height="20" fill="red" opacity="0.5"/><rect width="20" height="20" fill="blue"/>"#;
    near(colour(later, "svg:r:fill"), laid(RED, 0.5, WHITE), 1);
    // The 10th shape down still counts where 9 half see-through ones leave 1/512 of it: a black one there keeps the
    // blue of the second, a quarter of a step, from rounding up with the page's half a step.
    let deep = |under: &str| {
        let red = r#"<rect width="20" height="20" fill="red" opacity="0.5"/>"#;
        let second = r##"<rect width="20" height="20" fill="#ff0001" opacity="0.5"/>"##;
        let body = format!(r#"{under}{}{second}<rect id="r" width="20" height="20" fill="red" opacity="0.5"/>"#, red.repeat(7));
        element(&automatic(&body), "svg:r:fill").thread.color.b
    };
    assert_eq!([deep(""), deep(r#"<rect width="20" height="20"/>"#)], [1, 0]);
    // See-through shapes on one another each add to what shows.
    let stack = r#"<rect width="20" height="20" fill="blue" opacity="0.5"/><rect id="r" width="20" height="20" fill="red" opacity="0.5"/>"#;
    near(colour(stack, "svg:r:fill"), laid(RED, 0.5, laid(BLUE, 0.5, WHITE)), 1);
}

#[test]
fn req_svg_019_what_lies_beneath_is_found_by_its_shape_its_rule_and_its_clips() {
    let red = r#"<rect id="r" x="10" y="10" width="20" height="20" fill="red" opacity="0.5"/>"#;
    let over = |under: &str| {
        let shown = colour(&format!("{under}{red}"), "svg:r:fill");
        let blue = laid(RED, 0.5, BLUE);
        assert!(shown == blue || shown == laid(RED, 0.5, WHITE), "{shown}");
        shown == blue
    };
    // A frame round it has nothing beneath it, by the even-odd rule or by its winding, unless both turn alike.
    let frame = |rule: &str, inner: &str| over(&format!(r#"<path fill-rule="{rule}" fill="blue" d="M 0 0 H 40 V 40 H 0 Z {inner}"/>"#));
    let (alike, against) = ("M 5 5 H 35 V 35 H 5 Z", "M 5 5 V 35 H 35 V 5 Z");
    assert_eq!([frame("evenodd", alike), frame("nonzero", alike), frame("nonzero", against), frame("nonzero", "")], [false, true, false, true]);
    // A wide line covers what lies within half its width of it, and a closed one closes.
    let line = |width: u32| over(&format!(r#"<path d="M 0 20 H 40" fill="none" stroke="blue" stroke-width="{width}"/>"#));
    assert_eq!([line(18), line(8)], [true, false]);
    let ring = |end: &str| over(&format!(r#"<path d="M 20 60 L 20 90 L 20 5 {end}" fill="none" stroke="blue" stroke-width="18"/>"#));
    assert!(ring("Z"));
    // A clip cuts what is beneath, and a shape beside it covers nothing of it.
    let clipped =
        |clip: &str| over(&format!(r##"<clipPath id="c">{clip}</clipPath><rect width="40" height="40" fill="blue" clip-path="url(#c)"/>"##));
    assert_eq!([clipped(r#"<rect width="40" height="40"/>"#), clipped(r#"<rect width="15" height="40"/>"#), clipped("")], [true, false, false]);
    assert!(!over(r#"<rect x="60" width="30" height="40" fill="blue"/>"#));
    // Of the shape itself, only what its own clip leaves is looked at.
    let own = |x: u32| {
        let body = format!(
            r##"<clipPath id="c"><rect x="{x}" width="10" height="20"/></clipPath><rect width="10" height="20" fill="blue"/><rect id="r" width="30" height="20" fill="red" opacity="0.5" clip-path="url(#c)"/>"##
        );
        colour(&body, "svg:r:fill")
    };
    near(own(0), laid(RED, 0.5, BLUE), 1);
    near(own(20), laid(RED, 0.5, WHITE), 1);
    // What lies under a part the clip cuts off doesn't count, however much of it there is.
    let sliver = r##"<clipPath id="c"><rect x="24" width="4" height="20"/></clipPath><rect width="20" height="20" fill="blue"/><rect id="r" width="30" height="20" fill="red" opacity="0.5" clip-path="url(#c)"/>"##;
    near(colour(sliver, "svg:r:fill"), laid(RED, 0.5, WHITE), 1);
    // A mark for automatic digitizing is no part of the drawing.
    let mark =
        r##"<rect xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" inkscape:label="stitch:keep" width="40" height="40" fill="blue"/>"##;
    assert!(!over(mark) && over(&mark.replace("stitch:keep", "sky")));
    // An outline that isn't drawn back to its start closes all the same.
    assert!(over(r#"<path d="M 0 0 H 60 L 0 60" fill="blue"/>"#) && !over(r#"<path d="M 35 0 H 60 V 60" fill="blue"/>"#));
}

#[test]
fn req_svg_019_an_opacity_fades_a_group_as_one_picture() {
    // In a group, the opaque shape on top hides the one under it: both fade over white.
    let group = |opacity: &str| {
        format!(
            r#"<rect width="40" height="40" fill="black"/><g opacity="{opacity}"><rect id="a" width="20" height="20" fill="blue"/><rect id="r" width="20" height="20" fill="red"/></g>"#
        )
    };
    near(colour(&group("0.5"), "svg:r:fill"), laid(RED, 0.5, BLACK), 1);
    near(colour(&group("0.5"), "svg:a:fill"), laid(BLUE, 0.5, BLACK), 1);
    // A shape after the group lies over the group's picture.
    let after =
        r#"<g opacity="0.5"><rect width="20" height="20" fill="blue"/></g><g opacity="0.5"><rect id="r" width="20" height="20" fill="red"/></g>"#;
    near(colour(after, "svg:r:fill"), laid(RED, 0.5, laid(BLUE, 0.5, WHITE)), 1);
    // A group in a group is laid in the outer one's picture first.
    let nested =
        r#"<g opacity="0.5"><rect width="20" height="20" fill="blue"/><g opacity="0.5"><rect id="r" width="20" height="20" fill="red"/></g></g>"#;
    near(colour(nested, "svg:r:fill"), laid(laid(RED, 0.5, BLUE), 0.5, WHITE), 1);
    // A shape's fill and stroke fade as one too: the line hides the fill under it.
    let own = r#"<rect id="r" x="10" y="10" width="20" height="20" fill="blue" stroke="red" stroke-width="12" opacity="0.5"/>"#;
    near(colour(own, "svg:r:stroke"), laid(RED, 0.5, WHITE), 1);
    // The root may fade the whole drawing. 40 groups deep the colours still add up.
    let root =
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" opacity="0.5"><rect id="r" width="20" height="20" fill="red"/></svg>"#;
    let read = read_with(root.as_bytes(), &Budget::DEFAULT, Reading { auto: true, ..Reading::default() }).unwrap();
    near(read.design.elements()[0].thread.color, laid(RED, 0.5, WHITE), 1);
    let deep = format!(r#"{}<rect id="r" width="20" height="20" fill="red"/>{}"#, r#"<g opacity="0.98">"#.repeat(40), "</g>".repeat(40));
    near(colour(&deep, "svg:r:fill"), laid(RED, (0..40).fold(1.0, |faded, _| faded * 0.98), WHITE), 1);
}

#[test]
fn req_svg_019_a_see_through_line_takes_in_what_lies_beneath_its_width() {
    // Two thirds of the line's length lie over blue, and in the second both its sides do.
    let line = |under: &str, width: &str| {
        colour(
            &format!(r#"{under}<path id="r" d="M 0 20 H 30" fill="none" stroke="red" stroke-width="{width}" stroke-opacity="0.5"/>"#),
            "svg:r:stroke",
        )
    };
    near(line(r#"<rect width="20" height="40" fill="blue"/>"#, "1"), laid(RED, 0.5, BLUE), 1);
    near(line(r#"<rect width="10" height="40" fill="blue"/>"#, "1"), laid(RED, 0.5, WHITE), 1);
    // A thin line under the middle of a wide one shows through little of it. Half on it and half beside it, the
    // lighter counts.
    near(line(r#"<rect y="19" width="30" height="2" fill="blue"/>"#, "12"), laid(RED, 0.5, WHITE), 1);
    near(line(r#"<rect y="15" width="30" height="10" fill="blue"/>"#, "12"), laid(RED, 0.5, BLUE), 1);
    near(line(r#"<rect y="20" width="30" height="20" fill="blue"/>"#, "12"), laid(RED, 0.5, WHITE), 1);
}

#[test]
fn req_svg_019_a_drawing_with_too_much_beneath_is_laid_over_white_and_says_so() {
    // 300 see-through shapes on one another, each of many corners.
    let points: String = (0..200).map(|i| format!("{},{} ", i % 2 * 5 + i / 10, i / 4)).collect();
    let shape = format!(r#"<polygon points="{points}" fill="red" opacity="0.6"/>"#);
    let body = millimetres(&format!(r#"<rect width="50" height="60" fill="blue"/>{}"#, shape.repeat(300)));
    let read =
        |max_work: u64| read_with(body.as_bytes(), &Budget { max_work, ..Budget::DEFAULT }, Reading { auto: true, ..Reading::default() }).unwrap();
    let few = read(2_000_000);
    let said = warnings(&few);
    assert!(said.iter().any(|said| said.contains("see-through shapes are laid over white")), "{said:?}");
    assert_eq!(few.design.elements().len(), 301);
    near(few.design.elements()[300].thread.color, laid(RED, 0.6, WHITE), 1);
    // Those found before the work ran out keep what they show.
    near(few.design.elements()[1].thread.color, laid(RED, 0.6, BLUE), 1);
    // With the whole budget, the last shows red laid over red.
    let whole = read(Budget::DEFAULT.max_work);
    near(whole.design.elements()[300].thread.color, RED, 1);
    assert!(!warnings(&whole).iter().any(|said| said.contains("laid over white")));
}

#[test]
fn req_svg_019_see_through_text_says_it_sews_in_its_full_colour() {
    let said = |attributes: &str| warnings(&automatic(&format!(r#"<text id="t" x="5" y="20" font-size="10" {attributes}>a</text>"#)));
    let full = "warning SC-W0802: `t` is see-through; its lettering is stitched in its full colour.";
    for sheer in [r#"opacity="0.5""#, r#"fill-opacity="0.5""#, r#"fill="rgba(1,2,3,0.5)""#] {
        assert_eq!(said(sheer), [full], "{sheer}");
    }
    assert!(said("").is_empty() && said(r#"fill-opacity="0" stroke="red""#).is_empty());
}

/// A square of 20 from (10, 10), filled with the gradient `gradient`, of `kind`, with `stops`, and `more`.
fn graded(kind: &str, gradient: &str, stops: &[(&str, &str)], more: &str) -> String {
    let stops: String = stops.iter().map(|(offset, colour)| format!(r#"<stop offset="{offset}" stop-color="{colour}"/>"#)).collect();
    format!(r##"<{kind} id="g" {gradient}>{stops}</{kind}><rect id="r" x="10" y="10" width="20" height="20" fill="url(#g)" {more}/>"##)
}

#[test]
fn req_svg_020_a_gradient_sews_in_the_colour_it_shows_on_average() {
    let linear = |gradient: &str, stops: &[(&str, &str)]| colour(&graded("linearGradient", gradient, stops, ""), "svg:r:fill");
    let ends = [("0", "red"), ("1", "blue")];
    // Half red and half blue, which way it ever runs, and wherever in the drawing the square lies.
    let purple = laid(RED, 0.5, BLUE);
    for way in ["", r#"x2="0" y2="1""#, r#"x1="1" x2="0""#, r#"gradientUnits="userSpaceOnUse" x1="10" x2="30""#, r#"gradientTransform="rotate(90)""#]
    {
        near(linear(way, &ends), purple, 2);
    }
    // A stop counts as far as its colour reaches: red to a quarter, and blue from there on.
    near(linear("", &[("0", "red"), ("0.25", "red"), ("0.25", "blue"), ("1", "blue")]), laid(RED, 0.25, BLUE), 5);
    // What lies outside the shape doesn't count. The square is the vector's first quarter, or past its end.
    near(linear(r#"gradientUnits="userSpaceOnUse" x1="10" x2="90""#, &ends), laid(RED, 0.875, BLUE), 2);
    near(linear(r#"gradientUnits="userSpaceOnUse" x1="-20" x2="5""#, &ends), BLUE, 0);
    near(linear(r#"gradientUnits="userSpaceOnUse" x1="40" x2="60""#, &ends), RED, 0);
    // Repeated or reflected past its end, it shows both again; the last stop's colour alone without a length.
    for spread in ["repeat", "reflect"] {
        near(linear(&format!(r#"spreadMethod="{spread}" x2="0.25""#), &ends), purple, 5);
    }
    near(linear(r#"spreadMethod="reflect" gradientUnits="userSpaceOnUse" x1="30" x2="50""#, &ends), purple, 5);
    near(linear(r#"spreadMethod="reflect" gradientUnits="userSpaceOnUse" x1="30" x2="70""#, &ends), laid(RED, 0.75, BLUE), 5);
    near(linear(r#"spreadMethod="repeat" gradientUnits="userSpaceOnUse" x1="30" x2="70""#, &ends), laid(RED, 0.25, BLUE), 5);
    near(linear(r#"x1="0.5" x2="0.5""#, &ends), BLUE, 0);
    near(linear("", &[("0", "red")]), RED, 0);
    // It says so. A gradient of one colour needn't be, but its average is that colour.
    let read = automatic(&graded("linearGradient", "", &ends, ""));
    let own = element(&read, "svg:r:fill").thread.color;
    assert_eq!(
        warnings(&read),
        [format!("warning SC-W0802: The fill of `r` is a gradient; it is stitched in the colour the gradient shows on average, {own}.")]
    );
    // Without `--auto`, and on a shape with settings, its first colour, as before.
    let first = |read: &Svg| element(read, "svg:r:fill").thread.color;
    assert_eq!(first(&svg(millimetres(&graded("linearGradient", "", &ends, "")))), RED);
    assert_eq!(first(&automatic(&graded("linearGradient", "", &ends, r#"inkstitch:angle="10""#))), RED);
}

#[test]
fn req_svg_020_a_radial_gradient_sews_in_the_colour_it_shows_on_average() {
    let radial = |gradient: &str, stops: &[(&str, &str)]| colour(&graded("radialGradient", gradient, stops, ""), "svg:r:fill");
    let sharp = [("0", "red"), ("0.5", "red"), ("0.5", "blue"), ("1", "blue")];
    // Red to half of the radius: a disc of a quarter of the box's width, π/16 of its area.
    let disc = |radius: f64| std::f64::consts::PI * radius * radius;
    near(radial("", &sharp), laid(RED, disc(0.25), BLUE), 5);
    near(radial(r#"r="0.8""#, &sharp), laid(RED, disc(0.4), BLUE), 5);
    // In user units, on a corner of the square: a quarter of the disc.
    near(radial(r#"gradientUnits="userSpaceOnUse" cx="10" cy="30" r="30""#, &sharp), laid(RED, disc(0.75) / 4.0, BLUE), 5);
    // A focus beside the centre, which `fx` and `fy` give, moves the red with it, half the way to the rim: a disc
    // of the radius 10 round (17.5, 20), cut by the square's left side.
    near(radial(r#"gradientUnits="userSpaceOnUse" cx="10" cy="20" r="20" fx="25""#, &sharp), laid(RED, 0.7287, BLUE), 5);
    // From a circle of its own radius on: all red in it, and blue from half-way to the rim.
    near(radial(r#"fr="0.25""#, &sharp), laid(RED, disc(0.375), BLUE), 5);
    // A circle within the one it ends in runs the other way: the last colour inside.
    near(radial(r#"r="0.2" fr="0.4""#, &sharp), laid(BLUE, disc(0.3), RED), 5);
    // No radius is all the last colour.
    near(radial(r#"r="0""#, &sharp), BLUE, 0);
    // A focus outside the circle lights a cone, and nothing outside it: over white, what it paints counts alone.
    let cone = r#"gradientUnits="userSpaceOnUse" cx="30" cy="20" r="4" fx="10""#;
    let shown = radial(cone, &[("0", "blue"), ("1", "blue")]);
    assert!(shown.b == 255 && shown.r > 80 && shown.r < 240 && shown.r == shown.g, "{shown}");
}

#[test]
fn req_svg_020_a_gradient_fading_out_shows_what_is_beneath_it() {
    let fades = |gradient: &str, under: &str| {
        let stops = r##"<stop offset="0" stop-color="red"/><stop offset="1" stop-color="red" stop-opacity="0"/>"##;
        let body =
            format!(r##"{under}<linearGradient id="g" {gradient}>{stops}</linearGradient><rect id="r" width="20" height="20" fill="url(#g)"/>"##);
        automatic(&body)
    };
    let read = fades("", "");
    near(element(&read, "svg:r:fill").thread.color, laid(RED, 0.5, WHITE), 3);
    let said = warnings(&read);
    assert!(said.len() == 2 && said[0].contains("taken for the colour the gradient shows on average, #ff0000") && said[1].contains("see-through"));
    let half = r##"<linearGradient id="g"><stop stop-color="red" stop-opacity="0.5"/></linearGradient><rect width="9" height="9" fill="url(#g)" fill-opacity="0.5"/>"##;
    assert!(warnings(&automatic(half))[0].contains("taken for the colour"));
    let blue = r#"<rect width="20" height="20" fill="blue"/>"#;
    near(element(&fades("", blue), "svg:r:fill").thread.color, laid(RED, 0.5, BLUE), 3);
    // Where a stop shows more, it colours more of the average.
    let uneven = r##"<linearGradient id="g"><stop offset="0" stop-color="red"/><stop offset="1" stop-color="blue" stop-opacity="0"/></linearGradient><rect id="r" width="20" height="20" fill="url(#g)"/>"##;
    let shown = colour(uneven, "svg:r:fill");
    assert!(shown.r > shown.b, "{shown}");
    // All of it faded out isn't sewn.
    assert!(fades(r#"gradientUnits="userSpaceOnUse" x1="-9" x2="-1""#, "").design.elements().is_empty());
}

#[test]
fn req_svg_020_a_gradient_that_has_no_place_leaves_the_colour_written_after_it() {
    // A level line has a box of no height, which a gradient in shares of it can't paint.
    let line = |gradient: &str, stroke: &str| {
        let gradient = format!(r#"<linearGradient id="g" {gradient}><stop stop-color="red"/><stop offset="1" stop-color="red"/></linearGradient>"#);
        let read = automatic(&format!(r##"{gradient}<path id="r" d="M 0 9 H 20" fill="none" stroke="{stroke}"/>"##));
        read.design.elements().first().map(|line| line.thread.color)
    };
    assert_eq!(line("", "url(#g) blue"), Some(BLUE));
    assert_eq!(line("", "url(#g)"), None);
    assert_eq!(line(r#"gradientUnits="userSpaceOnUse" x2="9""#, "url(#g) blue"), Some(RED));
    // The gradient of a line is its colour along the line, dashes and all.
    let read = automatic(
        r##"<linearGradient id="g" gradientUnits="userSpaceOnUse" x1="0" x2="40"><stop offset="0.5" stop-color="red"/><stop offset="0.5" stop-color="blue"/></linearGradient>
        <path id="r" d="M 0 9 H 40" fill="none" stroke="url(#g)" stroke-dasharray="20 100"/>"##,
    );
    assert_eq!((ids(&read), read.design.elements()[0].thread.color), (vec!["svg:r:stroke"], RED));
    // Its `transform-origin` keeps a place still under its transform.
    let turned = |origin: &str| {
        let gradient = format!(r#"x1="0" x2="1" gradientTransform="scale(-1 1)" {origin}"#);
        colour(&graded("linearGradient", &gradient, &[("0", "red"), ("0.5", "red"), ("0.5", "blue")], ""), "svg:r:fill")
    };
    near(turned(""), RED, 0);
    near(turned(r#"transform-origin="0.5 0.5""#), laid(RED, 0.5, BLUE), 2);
    // A place that is none is named.
    let said = warnings(&automatic(&graded("radialGradient", r#"cx="x""#, &[("0", "red")], "")));
    assert!(said[0].starts_with("warning SC-W0804") && said[0].contains("cx of the gradient `g`") && said[0].contains("50%"), "{said:?}");
}

/// Squares of 20, each from its x and y and in its grey, by a gradient when it is `true`: a colour worked out.
fn greys(squares: &[(u32, u32, u8, bool)]) -> Svg {
    let one = |(at, (x, y, grey, graded)): (usize, &(u32, u32, u8, bool))| {
        let grey = Rgb::new(*grey, *grey, *grey);
        let stops = format!(r#"<stop stop-color="{grey}"/><stop offset="1" stop-color="{grey}"/>"#);
        let paint = if *graded { format!("url(#g{at})") } else { grey.to_string() };
        format!(r#"<linearGradient id="g{at}">{stops}</linearGradient><rect id="r{at}" x="{x}" y="{y}" width="20" height="20" fill="{paint}"/>"#)
    };
    automatic(&squares.iter().enumerate().map(one).collect::<String>())
}

#[test]
fn req_svg_026_colours_worked_out_nearly_alike_share_a_thread() {
    // By CIEDE2000 the grey 0x83 is 1.1 from 0x80, 0x86 2.2 and 0x8a 3.7.
    let sewn = |squares: &[(u32, u32, u8, bool)]| greys(squares).design.elements().iter().map(|e| e.thread.color.r).collect::<Vec<_>>();
    // The first keeps its colour, and the next takes it where it is near.
    assert_eq!(sewn(&[(0, 0, 0x80, true), (30, 0, 0x83, true), (60, 0, 0x8a, true)]), [0x80, 0x80, 0x8a]);
    // Of 2 near threads the nearer, whichever comes first.
    assert_eq!(sewn(&[(0, 0, 0x80, false), (30, 0, 0x86, false), (60, 0, 0x84, true)]), [0x80, 0x86, 0x86]);
    assert_eq!(sewn(&[(0, 0, 0x86, false), (30, 0, 0x7f, false), (60, 0, 0x84, true)]), [0x86, 0x7f, 0x86]);
    // A thread the drawing names later counts too, and one it names is never changed.
    assert_eq!(sewn(&[(0, 0, 0x83, true), (30, 0, 0x80, false)]), [0x80, 0x80]);
    assert_eq!(sewn(&[(0, 0, 0x80, false), (30, 0, 0x83, false)]), [0x80, 0x83]);
    // Shapes that touch keep their shades, on whichever side they touch, and so do shapes that touch another
    // that the thread sews.
    for (x, y) in [(50, 30), (10, 30), (30, 50), (30, 10), (45, 45)] {
        assert_eq!(sewn(&[(30, 30, 0x80, true), (x, y, 0x83, true)]), [0x80, 0x83], "at ({x}, {y})");
    }
    for (x, y) in [(51, 30), (9, 30), (30, 51), (30, 9)] {
        assert_eq!(sewn(&[(30, 30, 0x80, true), (x, y, 0x83, true)]), [0x80, 0x80], "at ({x}, {y})");
    }
    assert_eq!(sewn(&[(0, 0, 0x80, true), (60, 0, 0x81, true), (60, 10, 0x82, true)]), [0x80, 0x80, 0x82]);
    // A line reaches half its width to its sides.
    let line = |y: u32| {
        let read = automatic(&format!(
            r##"<rect width="40" height="20" fill="#808080"/><path id="r" d="M 0 {y} H 40" fill="none" stroke="#070707" stroke-width="10" stroke-opacity="0.5"/>"##
        ));
        element(&read, "svg:r:stroke").thread.color.r
    };
    assert_eq!([line(24), line(26)], [0x83, 0x80]);
}

#[test]
fn req_svg_026_a_thread_that_takes_a_colour_s_place_is_said() {
    let read = greys(&[(0, 0, 0x80, false), (30, 0, 0x83, true)]);
    assert_eq!(
        warnings(&read),
        ["warning SC-W0802: The fill of `r1` is a gradient; it is stitched in the colour the gradient shows on average, #838383. Another shape's \
          thread, #808080, is nearly that colour and sews it."]
    );
    let sheer =
        automatic(r##"<rect width="20" height="20" fill="#808080"/><rect id="r" x="30" width="20" height="20" fill="#070707" opacity="0.5"/>"##);
    let said = warnings(&sheer);
    assert!(
        said.len() == 1 && said[0].ends_with("beneath it, #838383. Another shape's thread, #808080, is nearly that colour and sews it."),
        "{said:?}"
    );
}

/// A red square and a blue one beside it, 20 mm each, with `over` drawn over them.
fn two(over: &str) -> Svg {
    automatic(&format!(r#"<rect id="a" width="20" height="20" fill="red"/><rect id="b" x="20" width="20" height="20" fill="blue"/>{over}"#))
}

#[test]
fn req_svg_028_a_sheen_over_shapes_of_several_colours_is_left_out_and_one_over_one_colour_sews() {
    let sheen = r#"<rect id="sheen" width="40" height="20" fill="white" opacity="0.1"/>"#;
    let read = two(sheen);
    assert_eq!(ids(&read), ["svg:a:fill", "svg:b:fill"]);
    let expected = "warning SC-W0802: The fill of `sheen` is so faint that the shapes beneath it look more like the drawing without it than under one \
                    thread; it is left out.";
    assert_eq!(warnings(&read), [expected]);
    // A shade as well as a gloss, one that fades, and a line.
    let gradient = r##"<linearGradient id="g"><stop stop-color="#000" stop-opacity="0.2"/><stop offset="1" stop-opacity="0"/></linearGradient><rect width="40" height="20" fill="url(#g)"/>"##;
    let line = r#"<path d="M0,10 H40" fill="none" stroke="black" stroke-width="6" opacity="0.1"/>"#;
    for over in [r#"<rect width="40" height="20" opacity="0.1"/>"#, gradient, line] {
        assert_eq!(ids(&two(over)), ["svg:a:fill", "svg:b:fill"], "{over}");
    }
    // Over the red alone one thread is exact, so it sews. So does one that hides more than it lets through.
    let half = two(r#"<rect id="sheen" width="20" height="20" fill="white" opacity="0.1"/>"#);
    near(element(&half, "svg:sheen:fill").thread.color, laid(WHITE, 0.1, RED), 1);
    assert_eq!(ids(&two(r#"<rect id="fog" width="40" height="20" fill="white" opacity="0.9"/>"#)), ["svg:a:fill", "svg:b:fill", "svg:fog:fill"]);
    // Its own shape in a drawing without automatic digitizing sews in its full colour, as in Ink/Stitch.
    let body = format!(r#"<rect width="20" height="20" fill="red"/><rect x="20" width="20" height="20" fill="blue"/>{sheen}"#);
    assert_eq!(svg(millimetres(&body)).design.elements().len(), 3);
}

#[test]
fn req_svg_028_sheens_over_one_another_are_weighed_against_what_sews() {
    // Each of 12 is faint, and together they are white. Each is weighed against the threads beneath, not against the picture
    // with the sheens left out, so once enough are left out one sews.
    let read = two(&r#"<rect width="40" height="20" fill="white" opacity="0.3"/>"#.repeat(12));
    let sewn = read.design.elements();
    assert!(sewn.len() > 2 && sewn.len() < 14, "{}", sewn.len());
    assert!(read.design.elements()[2].thread.color.g > 100, "{}", read.design.elements()[2].thread.color);
}

#[test]
fn req_svg_028_a_sheen_is_weighed_against_the_colour_a_see_through_shape_sews_in() {
    // Beneath 3 quarters of the sheen lies red that is half see-through and sews in pink, much nearer than red.
    let body = r#"<rect id="a" width="30" height="20" fill="red" opacity="0.5"/><rect id="b" x="30" width="10" height="20" fill="blue"/>
        <rect width="40" height="20" fill="white" opacity="0.1"/>"#;
    let read = automatic(body);
    assert_eq!(ids(&read), ["svg:a:fill", "svg:b:fill"]);
    near(element(&read, "svg:a:fill").thread.color, laid(RED, 0.5, WHITE), 1);
}

#[test]
fn req_svg_028_a_part_that_lies_on_bare_fabric_sews() {
    // A pale bar over 2 lines of a grid: a tenth of it or less on the fabric is an edge, and more is a part of its own.
    let bar = |height: u32| {
        let read = two(&format!(r#"<rect id="bar" width="40" height="{height}" fill="black" opacity="0.1"/>"#));
        ids(&read).len()
    };
    assert_eq!([bar(21), bar(24)], [2, 3]);
    // A white gloss over an open part of the drawing doesn't show there, and sewn it would close it.
    let gloss = r#"<rect width="40" height="30" fill="white" opacity="0.1"/>"#;
    assert_eq!(ids(&two(gloss)), ["svg:a:fill", "svg:b:fill"]);
}

#[test]
fn req_svg_028_a_text_keeps_its_place_when_a_sheen_before_it_is_left_out() {
    let sheen = r#"<rect width="40" height="20" fill="white" opacity="0.1"/>"#;
    let text = r#"<text x="1" y="30" font-size="8">a</text>"#;
    let after = |body: &str| two(body).texts.iter().map(|text| text.after).collect::<Vec<_>>();
    assert_eq!([after(&format!("{sheen}{text}")), after(&format!("{text}{sheen}"))], [[2], [2]]);
    assert_eq!(after(&format!(r#"{sheen}<rect x="50" width="9" height="9"/>{text}"#)), [3]);
}

#[test]
fn req_svg_028_a_sheen_with_a_command_tied_to_it_sews() {
    // Its trim would be lost with it.
    let file = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape"
        xmlns:inkstitch="http://inkstitch.org/namespace" width="100mm" height="100mm" viewBox="0 0 100 100">
        <metadata><inkstitch:inkstitch_svg_version>4</inkstitch:inkstitch_svg_version></metadata><defs><symbol id="inkstitch_trim"><circle r="1"/></symbol></defs>
        <rect id="a" width="20" height="20" fill="red"/><rect id="b" x="20" width="20" height="20" fill="blue"/>
        <rect id="sheen" width="40" height="20" fill="white" opacity="0.1"/>
        <g><path d="M 50,50 50,50" style="fill:none;stroke:#000" inkscape:connection-start="#t" inkscape:connection-end="#END"/><use id="t" xlink:href="#inkstitch_trim" x="50" y="50"/></g></svg>"##;
    let sewn = |end: &str| {
        let read = read_with(file.replace("END", end).as_bytes(), &Budget::DEFAULT, Reading { auto: true, ..Reading::default() }).unwrap();
        read.design.elements().len()
    };
    assert_eq!([sewn("sheen"), sewn("a")], [3, 2]);
}
