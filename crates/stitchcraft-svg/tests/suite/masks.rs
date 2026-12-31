//! Masks: a shape digitized automatically sews what its mask shows of it (`REQ-SVG-027`).

// Test code may unwrap, index and panic (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use stitchcraft_core::{Budget, Point};
use stitchcraft_engine::design::{Element, Reading};
use stitchcraft_engine::normalize::region;
use stitchcraft_svg::{Svg, read_with};

/// `body` in a file of 100 mm, a user unit to the millimetre, read with its shapes digitized automatically or not.
fn read(body: &str, auto: bool) -> Svg {
    let head = r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:inkstitch="http://inkstitch.org/namespace" width="100mm" height="100mm" viewBox="0 0 100 100">"#;
    read_with(format!("{head}{body}</svg>").as_bytes(), &Budget::DEFAULT, Reading { auto, ..Reading::default() }).unwrap()
}

/// A square 20 mm wide, `square`, masked by `mask`, a mask's whole element called `m`, digitized automatically.
fn masked(mask: &str) -> Svg {
    read(&format!(r#"<defs>{mask}</defs><rect id="square" width="20" height="20" mask="url(#m)"/>"#), true)
}

/// The area `element` covers once cut to its clips, in square millimetres.
fn area(element: &Element) -> f64 {
    let stitchcraft_engine::design::Shape::Fill { path, rule, .. } = &element.shape else { panic!("not a fill") };
    region::build_clipped(path, *rule, &element.clips, &mut Budget::DEFAULT.meter()).unwrap().region.area()
}

/// Whether `element`, once cut to its clips, covers the point `x`, `y`: a small square round it does.
fn covers(element: &Element, x: f64, y: f64) -> bool {
    let stitchcraft_engine::design::Shape::Fill { path, rule, .. } = &element.shape else { panic!("not a fill") };
    let built = region::build_clipped(path, *rule, &element.clips, &mut Budget::DEFAULT.meter()).unwrap().region;
    let inside = |ring: &[Point]| {
        ring.windows(2)
            .filter(|side| (side[0].y() > y) != (side[1].y() > y))
            .filter(|side| x < side[0].x() + (y - side[0].y()) / (side[1].y() - side[0].y()) * (side[1].x() - side[0].x()))
            .count()
            % 2
            == 1
    };
    built.parts.iter().any(|part| inside(&part.outline) && !part.holes.iter().any(|hole| inside(hole)))
}

/// What reading said, a line each.
fn said(read: &Svg) -> Vec<String> {
    read.warnings.iter().map(ToString::to_string).collect()
}

/// The area `mask` leaves of the square, with nothing said.
fn left(mask: &str) -> f64 {
    let read = masked(mask);
    assert!(said(&read).is_empty(), "{mask}: {:?}", said(&read));
    (area(&read.design.elements()[0]) * 100.0).round() / 100.0
}

#[test]
fn req_svg_027_a_mask_of_a_white_shape_cuts_as_a_clip_path_does() {
    // White of its own, of the mask's, of what the mask lies in, and through a use, as drawing programs write it.
    for mask in [
        r##"<mask id="m"><rect width="10" height="20" fill="#fff"/></mask>"##,
        r#"<mask id="m" fill="white"><rect width="10" height="20"/></mask>"#,
        r#"<g fill="white" display="none"><mask id="m"><g><rect width="10" height="20"/></g></mask></g>"#,
        r##"<rect id="half" width="10" height="20"/><mask id="m" fill="white"><use xlink:href="#half"/></mask>"##,
        r##"<g id="half"><rect width="5" height="20"/></g><mask id="m" fill="white"><use href="#half"/><use href="#half" x="5"/></mask>"##,
        r#"<mask id="m" maskContentUnits="objectBoundingBox"><rect width="0.5" height="1" fill="white"/></mask>"#,
        r#"<mask id="m"><rect width="5" height="20" transform="scale(2 1)" fill="white"/></mask>"#,
        // How faint the mask is, or what it lies in, doesn't matter.
        r#"<g opacity="0"><mask id="m" opacity="0"><rect width="10" height="20" fill="white"/></mask></g>"#,
    ] {
        assert!((left(mask) - 200.0).abs() < 0.01, "{mask}: {}", left(mask));
    }
    // One without a white shape shows nothing, black alone and none at all alike.
    for mask in [r#"<mask id="m"/>"#, r#"<mask id="m"><rect width="20" height="20"/></mask>"#] {
        assert_eq!(left(mask), 0.0, "{mask}");
    }
    // What isn't a mask masks nothing.
    assert_eq!(left(r#"<g id="m"><rect width="10" height="20" fill="white"/></g>"#), 400.0);
}

#[test]
fn req_svg_027_a_black_shape_hides_what_is_painted_before_it_alone() {
    // A hole of 10 mm in the middle, and in it a white square of 4 mm.
    let mask = r#"<mask id="m"><rect width="20" height="20" fill="white"/><rect x="5" y="5" width="10" height="10"/>
        <rect x="8" y="8" width="4" height="4" fill="white"/></mask>"#;
    assert!((left(mask) - 316.0).abs() < 0.01, "{}", left(mask));
    let read = masked(mask);
    assert_eq!([(2.0, 2.0), (6.0, 6.0), (10.0, 10.0)].map(|(x, y)| covers(&read.design.elements()[0], x, y)), [true, false, true]);
    // Black before the white hides nothing.
    assert_eq!(left(r#"<mask id="m"><rect x="5" y="5" width="10" height="10"/><rect width="20" height="20" fill="white"/></mask>"#), 400.0);
    // 2 holes that meet, and an outline that crosses itself, which hides all it goes round.
    let holes =
        r#"<mask id="m"><rect width="20" height="20" fill="white"/><rect width="10" height="10"/><rect x="5" width="10" height="10"/></mask>"#;
    assert!((left(holes) - 250.0).abs() < 0.01, "{}", left(holes));
    let twice = r#"<mask id="m"><rect width="20" height="20" fill="white"/><path d="M0,0 H10 V10 H0 Z M5,0 H15 V10 H5 Z"/></mask>"#;
    assert!((left(twice) - 250.0).abs() < 0.01, "{}", left(twice));
    // White that a black shape covers whole shows nothing.
    assert_eq!(left(r#"<mask id="m"><rect width="10" height="10" fill="white"/><rect width="20" height="20"/></mask>"#), 0.0);
}

#[test]
fn req_svg_027_a_mask_of_type_alpha_goes_by_how_opaque_it_is() {
    for kind in [r#"mask-type="alpha""#, r#"style="mask-type:alpha""#] {
        assert_eq!(left(&format!(r#"<mask id="m" {kind}><rect width="10" height="20" fill="black"/></mask>"#)), 200.0);
    }
    // What is nearly clear shows nothing, and nothing hides what is under it.
    let clear = r#"<mask id="m" mask-type="alpha"><rect width="10" height="20"/><rect width="20" height="20" fill-opacity="0.1"/></mask>"#;
    assert_eq!(left(clear), 200.0);
    // A gradient that is solid throughout shows all of its shape, as one of pale colours does by their light.
    let stops = r##"<linearGradient id="f"><stop stop-color="#ffe"/><stop offset="1" stop-color="#eff"/></linearGradient><linearGradient id="d"><stop stop-color="#48f"/><stop offset="1"/></linearGradient>"##;
    assert_eq!(left(&format!(r#"{stops}<mask id="m"><rect width="10" height="20" fill="url(#f)"/></mask>"#)), 200.0);
    assert_eq!(left(&format!(r#"{stops}<mask id="m" mask-type="alpha"><rect width="10" height="20" fill="url(#d)"/></mask>"#)), 200.0);
    // Nearly white and nearly black count as white and black.
    assert_eq!(left(r##"<mask id="m"><rect width="20" height="20" fill="#d9d9d9"/><rect width="10" height="20" fill="#222"/></mask>"##), 200.0);
    // Green gives most of a colour's light and blue the least: yellow and cyan count as white, blue and red as black.
    for (colour, area) in [("yellow", 200.0), ("cyan", 200.0), ("blue", 0.0), ("red", 0.0)] {
        assert_eq!(left(&format!(r#"<mask id="m"><rect width="10" height="20" fill="{colour}"/></mask>"#)), area, "{colour}");
    }
    // 0.75 is the least that shows.
    assert_eq!(left(r#"<mask id="m" mask-type="alpha"><rect width="10" height="20" fill-opacity="0.75"/></mask>"#), 200.0);
}

#[test]
fn req_svg_027_the_region_a_mask_is_drawn_in_cuts_it() {
    let white = r#"<rect width="20" height="20" fill="white"/></mask>"#;
    for (region, area) in [
        (r#"maskUnits="userSpaceOnUse" x="0" y="0" width="5" height="20""#, 100.0),
        (r#"x="0" y="0" width="50%" height="1""#, 200.0),
        (r#"x="-10%" y="-10%" width="120%" height="120%""#, 400.0),
        (r#"x="0" y="0" width="0" height="1""#, 0.0),
        (r#"x="1" y="0" width="-0.5" height="1""#, 0.0),
        (r#"x="0" y="1" width="1" height="-0.5""#, 0.0),
        // What isn't given is the default: from a tenth of the box before it, 1.2 of it wide and high.
        (r#"width="0.5""#, 160.0),
        (r#"height="0.5""#, 160.0),
        (r#"x="0.2""#, 320.0),
    ] {
        assert_eq!(left(&format!(r#"<mask id="m" {region}>{white}"#)), area, "{region}");
    }
}

#[test]
fn req_svg_027_the_mask_of_a_group_cuts_each_shape_in_it() {
    // In the group's own user space, here moved 10 mm right, with the clip path of the shape.
    let read = read(
        r#"<defs><mask id="m" fill="white"><rect width="10" height="20"/></mask><clipPath id="c"><rect width="20" height="10"/></clipPath></defs>
        <g mask="url(#m)" transform="translate(10 0)"><rect id="a" width="20" height="20"/><rect id="b" width="20" height="20" clip-path="url(#c)"/></g>
        <rect id="free" width="20" height="20"/><rect id="nothing" width="20" height="20" mask="url(#none)"/>"#,
        true,
    );
    assert!(said(&read).is_empty(), "{:?}", said(&read));
    let areas: Vec<f64> = read.design.elements().iter().map(|element| area(element).round()).collect();
    assert_eq!(areas, [200.0, 100.0, 400.0, 400.0]);
    assert!(covers(&read.design.elements()[0], 12.0, 2.0) && !covers(&read.design.elements()[0], 22.0, 2.0));
}

#[test]
fn req_svg_027_a_mask_that_isnt_plain_is_said_and_masks_nothing() {
    let white = r#"<rect width="10" height="20" fill="white"/>"#;
    let deep = format!(r#"<mask id="m">{}{white}{}</mask>"#, "<g>".repeat(17), "</g>".repeat(17));
    for (mask, why) in [
        (
            r#"<linearGradient id="fade"/><mask id="m"><rect width="20" height="20" fill="url(#fade)"/></mask>"#,
            "is painted with a pattern, or a gradient that doesn't read",
        ),
        (
            r##"<pattern id="dots"><stop stop-color="#fff"/></pattern><mask id="m"><rect width="20" height="20" fill="url(#dots) white"/></mask>"##,
            "is painted with a pattern, or a gradient that doesn't read",
        ),
        (
            r##"<linearGradient id="fade"><stop stop-color="#fff"/><stop offset="1"/></linearGradient><mask id="m"><rect width="20" height="20" fill="url(#fade)"/></mask>"##,
            "fades from one shade to another",
        ),
        (r##"<mask id="m"><rect width="20" height="20" fill="white" fill-opacity="0.5"/></mask>"##, "is see-through in places"),
        (r##"<mask id="m"><rect width="20" height="20" fill="#888"/></mask>"##, "is see-through in places"),
        (r#"<mask id="m"><rect width="20" height="20" fill="lime"/></mask>"#, "is see-through in places"),
        // Black that is half see-through, and a pale grey that is a little so.
        (r#"<mask id="m"><rect width="20" height="20" fill="black" fill-opacity="0.5"/></mask>"#, "is see-through in places"),
        (r##"<mask id="m"><rect width="20" height="20" fill="#ccc" fill-opacity="0.8"/></mask>"##, "is see-through in places"),
        (
            r##"<linearGradient id="pale"><stop stop-color="#fff"/></linearGradient><mask id="m"><rect width="20" height="20" fill="url(#pale)" fill-opacity="0.5"/></mask>"##,
            "is see-through in places",
        ),
        (r#"<mask id="m"><g opacity="0.5"><rect width="20" height="20" fill="white"/></g></mask>"#, "is see-through in places"),
        (r#"<mask id="m"><path d="M0,0 H20" stroke="white"/></mask>"#, "holds a line"),
        (r#"<mask id="m"><text fill="white">a</text></mask>"#, "holds more than shapes, such as text or a picture"),
        (r##"<text id="t">a</text><mask id="m"><use href="#t"/></mask>"##, "shows something that isn't a shape or a group"),
        (&format!(r#"<mask id="m" mask="url(#m)">{white}</mask>"#), "is masked or clipped itself"),
        (
            r#"<mask id="m"><rect width="10" height="20" fill="white" filter="url(#f)"/></mask>"#,
            "holds a shape that is masked, clipped or filtered itself",
        ),
        (r#"<mask id="m"><rect width="10" height="20" fill="white" transform="turn"/></mask>"#, "holds a transform that doesn't read"),
        (r#"<mask id="m"><rect width="1e9" height="20" fill="white"/></mask>"#, "holds a shape beyond the design's reach"),
        (&format!(r#"<mask id="m" x="left">{white}</mask>"#), "is drawn in a region that doesn't read"),
        (&format!(r#"<mask id="m" maskUnits="userSpaceOnUse" x="1">{white}</mask>"#), "is drawn in a region given in part"),
        (&deep, "holds groups or clones more than 16 deep"),
        (r##"<mask id="m"><use id="self" href="#self"/></mask>"##, "holds groups or clones more than 16 deep"),
        (r##"<g id="loop"><use href="#loop"/></g><mask id="m"><use href="#loop"/></mask>"##, "holds groups or clones more than 16 deep"),
    ] {
        let read = masked(mask);
        let expected = format!("warning SC-W0802: `square` has a mask that {why}; it is not applied, so all of it is stitched.");
        assert_eq!(said(&read), [expected], "{mask}");
        assert!(read.design.elements()[0].clips.is_empty(), "{mask}");
    }
    // What isn't shown in a mask, or paints nothing, changes nothing.
    let unseen = r#"<text fill="white" visibility="hidden">a</text><g opacity="0"><text>a</text></g><path d="M0,0 H20" stroke="white" stroke-width="0" fill="none"/>
        <rect width="20" height="20" fill="none"/><title>a</title><rect width="20" height="20" fill="white" display="none"/>"#;
    assert_eq!(left(&format!(r#"<mask id="m">{white}{unseen}</mask>"#)), 200.0);
    // A region that reaches past the box on each side cuts nothing of a group either, whose box isn't measured.
    let past =
        format!(r#"<mask id="m" x="-10%" y="-10%" width="120%" height="120%">{white}</mask><g mask="url(#m)"><rect width="20" height="20"/></g>"#);
    let past = read(&past, true);
    assert_eq!((said(&past), area(&past.design.elements()[0]).round()), (Vec::new(), 200.0));
    // A group's box isn't measured, and a mask written with more than its name isn't read.
    let body = r#"<mask id="b" maskContentUnits="objectBoundingBox"><rect width="1" height="1" fill="white"/></mask><mask id="r" x="0" width="0.5"/>
        <g id="g" mask="url(#b)"><rect width="9" height="9"/></g><g id="h" mask="url(#r)"><rect width="9" height="9"/></g>
        <g id="i" mask="url(#b) luminance"><rect width="9" height="9"/></g>"#;
    let whys = [
        ("g", "is in units of the box round what it masks, which StitchCraft doesn't measure for a group"),
        ("h", "is drawn in a share of the box round a group, which StitchCraft doesn't measure"),
        ("i", "isn't a reference to a mask alone"),
    ];
    let expected = whys.map(|(id, why)| format!("warning SC-W0802: `{id}` has a mask that {why}; it is not applied, so all of it is stitched."));
    assert_eq!(said(&read(body, true)), expected);
}

#[test]
fn req_svg_027_a_shape_with_ink_stitch_settings_is_sewn_whole() {
    let body = r#"<defs><mask id="m" fill="white"><rect width="10" height="20"/></mask></defs>
        <rect id="own" width="20" height="20" inkstitch:angle="10" mask="url(#m)"/>
        <g mask="url(#m)"><rect id="inside" width="20" height="20" inkstitch:angle="10"/><rect id="plain" width="20" height="20"/></g>"#;
    let auto = read(body, true);
    let whole = |id: &str| {
        format!("warning SC-W0802: `{id}` has Ink/Stitch's settings, so it is stitched whole, as Ink/Stitch stitches it: no mask is applied to it.")
    };
    let masks: Vec<String> = said(&auto).into_iter().filter(|line| line.contains("mask")).collect();
    assert_eq!(masks, [whole("own"), whole("inside")]);
    let clips = |read: &Svg| read.design.elements().iter().map(|element| element.clips.len()).collect::<Vec<_>>();
    assert_eq!(clips(&auto), [0, 0, 1]);
    // Without automatic digitizing no shape is masked, and each mask is named where it is set.
    let plain = read(body, false);
    let set = |id: &str| format!("warning SC-W0802: `{id}` has a mask; masks are not applied, so all of it is stitched.");
    let masks: Vec<String> = said(&plain).into_iter().filter(|line| line.contains("mask")).collect();
    assert_eq!((clips(&plain), masks), (vec![0, 0, 0], vec![set("own"), set("g@1")]));
}
