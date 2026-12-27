//! `REQ-SVG-021` to `REQ-SVG-023`: what a drawing is conditional on, a nested `<svg>` element's viewport, and
//! transforms CSS writes. The files are drawn 1 user unit to the millimetre.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use crate::common;

use common::{all_at, automatic, element, ends, ids, millimetres, svg, warnings};
use stitchcraft_svg::Svg;

/// The outline of the element `id` of `read` is `expected`.
#[track_caller]
fn drawn(read: &Svg, id: &str, expected: &[(f64, f64)]) {
    all_at(&ends(element(read, id))[0], expected);
}

/// The corners of the rectangle from (`x`, `y`), `w` by `h`.
fn corners(x: f64, y: f64, w: f64, h: f64) -> [(f64, f64); 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

#[test]
fn req_svg_021_a_switch_draws_the_first_child_a_viewer_set_to_english_draws() {
    let chosen = |children: &str| {
        let read = svg(millimetres(&format!("<switch>{children}</switch>")));
        ids(&read).into_iter().map(str::to_string).collect::<Vec<_>>()
    };
    let rect = |id: &str, more: &str| format!(r#"<rect id="{id}" width="9" height="9" {more}/>"#);
    // An element no viewer draws is passed over, as is one that needs an extension, whichever it names.
    let after = rect("a", "") + &rect("b", "");
    for first in ["<random/>", "<title>x</title>", r#"<foreignObject requiredExtensions="http://example.org/x"/>"#] {
        assert_eq!(chosen(&format!("{first}{after}")), ["svg:a:fill"], "{first}");
    }
    assert_eq!(chosen(&(rect("a", r#"requiredExtensions="""#) + &rect("b", ""))), ["svg:b:fill"]);
    // One for English is drawn, by any of its languages and in any case, and one for others isn't.
    for (languages, english) in
        [("en", true), ("en-US", true), ("de, EN-gb", true), ("de", false), ("de,fr", false), ("", false), ("eng", false), ("x-en", false)]
    {
        let first = rect("a", &format!(r#"systemLanguage="{languages}""#));
        assert_eq!(chosen(&(first + &rect("b", ""))), [if english { "svg:a:fill" } else { "svg:b:fill" }], "{languages}");
    }
    // The child chosen may show nothing, and no other takes its place.
    assert!(chosen(&(rect("a", r#"display="none""#) + &rect("b", ""))).is_empty());
}

#[test]
fn req_svg_021_an_element_for_another_language_is_left_out_and_listed() {
    let read = svg(millimetres(
        r#"<g id="g" systemLanguage="de"><rect width="9" height="9"/></g><rect id="en" width="9" height="9" systemLanguage="en"/>
        <rect id="ext" width="9" height="9" requiredExtensions="x"/><rect id="hidden" visibility="hidden" systemLanguage="de" width="9" height="9"/>"#,
    ));
    assert_eq!(ids(&read), ["svg:en:fill"]);
    assert_eq!(
        warnings(&read),
        ["info SC-I0805: `g` is left out: it is for viewers of the language \"de\", and StitchCraft reads a drawing as one set to en shows it."]
    );
    // The whole drawing is sewn, whoever it is for.
    let root = millimetres(r#"<rect id="r" width="9" height="9"/>"#).replacen("<svg", r#"<svg systemLanguage="ru""#, 1);
    let read = svg(root);
    assert_eq!(ids(&read), ["svg:r:fill"]);
    assert_eq!(
        warnings(&read),
        ["warning SC-W0802: The root `<svg>` element is for viewers of another language than en; it is stitched all the same."]
    );
}

#[test]
fn req_svg_022_a_nested_svg_draws_in_its_own_viewport() {
    // At its x and y, its viewBox fitted to its size: 20 by 10 user units in 40 by 40 are twice as large, and
    // centred. A percentage in it is of the viewBox, and one after it of the page again.
    let read = svg(millimetres(
        r#"<svg id="in" x="10" y="20" width="40" height="40" viewBox="100 0 20 10"><rect id="a" x="100" width="50%" height="100%"/></svg>
        <rect id="b" width="50%" height="10%"/>"#,
    ));
    drawn(&read, "svg:a:fill", &corners(10.0, 30.0, 20.0, 20.0));
    drawn(&read, "svg:b:fill", &corners(0.0, 0.0, 50.0, 10.0));
    assert!(read.warnings.is_empty(), "{:?}", warnings(&read));
    // Its preserveAspectRatio places it, and its own transform moves it.
    let read = svg(millimetres(
        r#"<svg x="10" y="20" width="40" height="40" viewBox="0 0 20 10" preserveAspectRatio="xMinYMax" transform="translate(0 5)"><rect id="a" width="1" height="1"/></svg>"#,
    ));
    drawn(&read, "svg:a:fill", &corners(10.0, 45.0, 2.0, 2.0));
    // Without a viewBox its units are those round it. Without a size it is as large as the viewport round it, and
    // its style is inherited.
    let read = svg(millimetres(r#"<svg x="10" y="5" fill="red"><rect id="a" width="50%" height="20%"/></svg>"#));
    drawn(&read, "svg:a:fill", &corners(10.0, 5.0, 50.0, 20.0));
    assert_eq!(element(&read, "svg:a:fill").thread.color.to_string(), "#ff0000");
    // One in one is in the viewport of the first.
    let read = svg(millimetres(r#"<svg width="50" height="40"><svg width="50%" height="50%"><rect id="a" width="100%" height="50%"/></svg></svg>"#));
    drawn(&read, "svg:a:fill", &corners(0.0, 0.0, 25.0, 10.0));
}

#[test]
fn req_svg_022_what_lies_outside_a_nested_viewport_is_cut_off() {
    let clips = |attributes: &str| {
        let read = svg(millimetres(&format!(r#"<svg x="10" width="20" height="10" {attributes}><rect id="a" width="90" height="90"/></svg>"#)));
        element(&read, "svg:a:fill")
            .clips
            .iter()
            .map(|clip| clip.points().map(|p| (p.x().round(), p.y().round())).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    let window = vec![vec![(10.0, 0.0), (30.0, 0.0), (30.0, 10.0), (10.0, 10.0)]];
    assert_eq!([clips(""), clips(r#"overflow="hidden""#), clips(r#"style="overflow:scroll""#)], [window.clone(), window.clone(), window]);
    assert!(clips(r#"overflow="visible""#).is_empty() && clips(r#"overflow="AUTO""#).is_empty() && clips(r#"overflow="inherit""#).is_empty());
    // Together with the clips round it. A viewport that reaches past what a machine sews cuts nothing.
    let read = svg(millimetres(
        r##"<clipPath id="c"><rect width="5" height="5"/></clipPath><svg clip-path="url(#c)" width="20" height="10"><rect id="a" width="9" height="9"/></svg>"##,
    ));
    assert_eq!(element(&read, "svg:a:fill").clips.len(), 2);
    let read = svg(millimetres(r#"<svg width="1e9" height="1e9"><rect id="a" width="9" height="9"/></svg>"#));
    assert!(element(&read, "svg:a:fill").clips.is_empty());
}

#[test]
fn req_svg_022_a_nested_viewport_without_an_area_draws_nothing_and_is_named() {
    for size in [r#"width="0""#, r#"height="0""#, r#"width="-3""#] {
        let read = svg(millimetres(&format!(r#"<svg id="in" {size}><rect width="9" height="9"/></svg>"#)));
        let said = warnings(&read);
        assert!(read.design.elements().is_empty() && said.len() == 1 && said[0].starts_with("warning SC-W0804: `in` is a nested"), "{said:?}");
    }
    // What doesn't read is ignored, and named.
    let read = svg(millimetres(r#"<svg id="in" x="x" width="w" viewBox="0 0" ><rect id="a" width="9" height="9"/></svg>"#));
    drawn(&read, "svg:a:fill", &corners(0.0, 0.0, 9.0, 9.0));
    let said = warnings(&read);
    assert!(["width", "The x of", "viewBox of `in`"].iter().all(|what| said.iter().any(|said| said.contains(what))), "{said:?}");
    // A clone of one gives it the clone's size.
    let read = svg(millimetres(
        r##"<defs><svg id="in" width="10" height="10" viewBox="0 0 1 1"><rect id="a" width="1" height="1"/></svg></defs><use id="u" href="#in" x="5" width="20" height="20"/><use id="v" href="#in"/>"##,
    ));
    drawn(&read, "svg:u/a:fill", &corners(5.0, 0.0, 20.0, 20.0));
    drawn(&read, "svg:v/a:fill", &corners(0.0, 0.0, 10.0, 10.0));
    // However deep they nest, the reader neither crashes nor hangs.
    let deep = format!("{}<rect id=\"a\" width=\"9\" height=\"9\"/>{}", r#"<svg x="0.001">"#.repeat(3000), "</svg>".repeat(3000));
    assert_eq!(automatic(&deep).design.elements().len(), 1);
}

#[test]
fn req_svg_023_a_transform_of_a_style_places_what_it_transforms() {
    let square = |style: &str| {
        let read = svg(millimetres(&format!(r#"<rect id="a" width="10" height="10" {style}/>"#)));
        assert!(read.warnings.is_empty(), "{:?}", warnings(&read));
        ends(element(&read, "svg:a:fill"))[0]
            .iter()
            .map(|p| ((p.x() * 1e6).round() / 1e6 + 0.0, (p.y() * 1e6).round() / 1e6 + 0.0))
            .collect::<Vec<_>>()
    };
    let css = |value: &str| square(&format!(r#"style="transform:{value}""#));
    let moved = |x: f64, y: f64| corners(x, y, 10.0, 10.0).to_vec();
    assert_eq!(css("none"), moved(0.0, 0.0));
    assert_eq!(css("translate(3px, 4px)"), moved(3.0, 4.0));
    assert_eq!(css("translate(3px)"), moved(3.0, 0.0));
    // A percentage is of the viewport.
    assert_eq!(css("translate(5%, 0)"), moved(5.0, 0.0));
    assert_eq!([css("translateX(3px)"), css("translateY(4px)")], [moved(3.0, 0.0), moved(0.0, 4.0)]);
    assert_eq!(css("scale(2)"), corners(0.0, 0.0, 20.0, 20.0).to_vec());
    assert_eq!(css("scale(2, 3)"), corners(0.0, 0.0, 20.0, 30.0).to_vec());
    assert_eq!([css("scaleX(2)"), css("scaleY(3)")], [corners(0.0, 0.0, 20.0, 10.0).to_vec(), corners(0.0, 0.0, 10.0, 30.0).to_vec()]);
    let quarter = vec![(0.0, 0.0), (0.0, 10.0), (-10.0, 10.0), (-10.0, 0.0)];
    assert_eq!([css("rotate(90deg)"), css("rotate(0.25turn)"), css("ROTATE(100grad)")], [quarter.clone(), quarter.clone(), quarter]);
    assert_eq!(css("matrix(1, 2, 3, 1, 5, 6)"), [(5.0, 6.0), (15.0, 26.0), (45.0, 36.0), (35.0, 16.0)]);
    assert_eq!([css("skewX(45deg)"), css("skew(45deg)")], [(); 2].map(|()| vec![(0.0, 0.0), (10.0, 0.0), (20.0, 10.0), (10.0, 10.0)]));
    assert_eq!(css("skewY(45deg)"), [(0.0, 0.0), (10.0, 10.0), (10.0, 20.0), (0.0, 10.0)]);
    assert_eq!(css("skew(45deg, 45deg)"), [(0.0, 0.0), (10.0, 10.0), (20.0, 20.0), (10.0, 10.0)]);
    // In a list the last applies first, as in the attribute.
    assert_eq!(css("translate(3px, 0) scale(2)"), corners(3.0, 0.0, 20.0, 20.0).to_vec());
    // The property overrides the attribute, and `none` takes it away.
    assert_eq!(square(r#"transform="scale(5)" style="transform:translate(1px)""#), moved(1.0, 0.0));
    assert_eq!(square(r#"transform="scale(5)" style="transform:none""#), moved(0.0, 0.0));
    // A style sheet's rule, on a group.
    let read = svg(millimetres(r#"<style>.m { transform: translate(7px, 0) }</style><g class="m"><rect id="a" width="10" height="10"/></g>"#));
    drawn(&read, "svg:a:fill", &corners(7.0, 0.0, 10.0, 10.0));
}

#[test]
fn req_svg_023_a_transform_of_a_style_that_doesn_t_read_is_ignored_and_named() {
    // CSS reads no length and no angle without a unit, and a drawing has no third dimension.
    for bad in [
        "translate(3, 4)",
        "rotate(45)",
        "scale(2px)",
        "turn(3deg)",
        "scale(1, 2, 3)",
        "scale(",
        "3px",
        "",
        "scale(1e300) scale(1e300)",
        "rotate3d(1,0,0,3deg)",
    ] {
        let read = svg(millimetres(&format!(r#"<rect id="a" width="10" height="10" transform="translate(5 0)" style="transform:{bad}"/>"#)));
        drawn(&read, "svg:a:fill", &corners(5.0, 0.0, 10.0, 10.0));
        let said = warnings(&read);
        assert!(said.len() == 1 && said[0].starts_with("warning SC-W0804: The transform property of `a`"), "{bad}: {said:?}");
    }
    // It says which part doesn't read. A list has spaces between its functions, and no commas.
    for (bad, what) in
        [("scale(2) turn(3deg)", "`turn` doesn't read"), ("scale(2), scale(3)", "`, scale` doesn't read"), ("scale(2) 3px", "`3px` is not")]
    {
        let said = warnings(&svg(millimetres(&format!(r#"<rect id="a" width="9" height="9" style="transform:{bad}"/>"#))));
        assert!(said[0].contains(what), "{said:?}");
    }
    // The next declaration that reads counts, and then nothing is said.
    let read = svg(millimetres(r#"<rect id="a" width="10" height="10" style="transform:scale(2);transform:turn(3deg)"/>"#));
    drawn(&read, "svg:a:fill", &corners(0.0, 0.0, 20.0, 20.0));
    assert!(read.warnings.is_empty());
    // An attribute that doesn't read leaves its element out, as before.
    let read = svg(millimetres(r#"<rect id="a" width="10" height="10" transform="translate(5px 0)"/>"#));
    assert!(read.design.elements().is_empty() && read.warnings.len() == 1);
}

#[test]
fn req_svg_023_a_transform_origin_stays_where_it_is() {
    // A square of 10 from (50, 60), turned half round about the origin the drawing names: it goes to the other side.
    let turned = |origin: &str| {
        let read =
            svg(millimetres(&format!(r#"<rect id="a" x="50" y="60" width="10" height="10" transform="rotate(180)" transform-origin="{origin}"/>"#)));
        assert!(read.warnings.is_empty(), "{:?}", warnings(&read));
        let first = ends(element(&read, "svg:a:fill"))[0][0];
        // The corner (50, 60) goes to twice the origin less it.
        (((first.x() + 50.0) / 2.0 * 1e6).round() / 1e6 + 0.0, ((first.y() + 60.0) / 2.0 * 1e6).round() / 1e6 + 0.0)
    };
    assert_eq!(turned("20 30"), (20.0, 30.0));
    assert_eq!(turned("20px 30%"), (20.0, 30.0));
    // Keywords name the viewport's sides, in either order, and what isn't named is the centre.
    assert_eq!([turned("left"), turned("right"), turned("top"), turned("bottom")], [(0.0, 50.0), (100.0, 50.0), (50.0, 0.0), (50.0, 100.0)]);
    assert_eq!([turned("center"), turned("20")], [(50.0, 50.0), (20.0, 50.0)]);
    assert_eq!(
        [turned("top left"), turned("Right 20"), turned("20 bottom"), turned("center left")],
        [(0.0, 0.0), (100.0, 20.0), (20.0, 100.0), (0.0, 50.0)]
    );
    assert_eq!(turned("20 30 9"), (20.0, 30.0));
    // With no transform it moves nothing.
    let read = svg(millimetres(r#"<rect id="a" width="10" height="10" transform-origin="50 50"/>"#));
    drawn(&read, "svg:a:fill", &corners(0.0, 0.0, 10.0, 10.0));
    // It moves a clip path's transform too.
    let read = svg(millimetres(
        r##"<clipPath id="c" transform="rotate(180)" transform-origin="20 30"><rect id="k" width="10" height="10"/></clipPath><rect id="a" width="90" height="90" clip-path="url(#c)"/>"##,
    ));
    let clip = element(&read, "svg:a:fill").clips[0].points().next().unwrap();
    all_at(&[clip], &[(40.0, 60.0)]);
    // A place that is none is ignored, as is another box than the viewport's, and each is named.
    for (origin, box_, code) in [
        ("here", "view-box", "SC-W0804"),
        ("1 2 3 4", "view-box", "SC-W0804"),
        ("1e308in 0", "view-box", "SC-W0804"),
        ("0 1e308in", "view-box", "SC-W0804"),
        ("0 0", "fill-box", "SC-W0802"),
    ] {
        let read = svg(millimetres(&format!(
            r#"<rect id="a" width="10" height="10" transform="scale(2)" transform-origin="{origin}" style="transform-box:{box_}"/>"#
        )));
        drawn(&read, "svg:a:fill", &corners(0.0, 0.0, 20.0, 20.0));
        assert!(warnings(&read).len() == 1 && warnings(&read)[0].contains(code), "{:?}", warnings(&read));
    }
}
