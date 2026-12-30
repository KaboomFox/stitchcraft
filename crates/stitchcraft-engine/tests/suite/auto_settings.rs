//! The settings of automatic digitizing's rules (`REQ-AUTO-020`): each rule goes by the settings of the
//! shape it digitizes, StitchCraft's own parameters, which no stitch type reads. A shape that sets none takes
//! the defaults, the numbers the other requirements give.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Diagnostic, Mm, Severity};
use stitchcraft_engine::auto::rules::PRESETS;
use stitchcraft_engine::auto::{
    ADVANCED, AutoParams, Digitized, FILL_ANGLE, FILL_UNEVEN, IGNORE_BACKGROUND, MAX_SATIN_WIDTH, MAX_UNEVENNESS, MIN_AREA, MIN_FILL_WIDTH,
    MIN_SLENDERNESS, MIN_TRIPLE_RUN_WIDTH, OVERLAP, PREFER, STITCH, Stitches, digitize, digitized,
};
use stitchcraft_engine::design::{Design, DesignSettings, Element, Shape};
use stitchcraft_engine::generators::passes::BEAN_STITCH_REPEATS;
use stitchcraft_engine::generators::pull::PULL_COMPENSATION;
use stitchcraft_engine::normalize::region;
use stitchcraft_engine::registry::PARAMETERS;
use stitchcraft_params::{Family, Origin, ParamSet, Stability, find, find_for};
use stitchcraft_plan::{Rgb, Thread};
use stitchcraft_testkit::designs::{BLUE, RED, along, automatic, fill, polylines, rules, unbased, widened};

/// The key of how far a shape's thread goes past its drawn edge.
const EXTRA: &str = "auto_extra_width_mm";
/// The key of the setting it replaced, read from saved documents.
const OLD_PULL: &str = "auto_pull_compensation_mm";

/// `element` with the settings `params` added.
fn with(element: Element, params: &[(&str, &str)]) -> Element {
    let mut set: ParamSet = element.params.clone();
    for (key, value) in params {
        set.set(*key, *value);
    }
    Element { params: set, ..element }
}

/// What the automatic `element` sews as, in a design with the default settings.
fn made(element: &Element) -> Digitized {
    digitize(&automatic(element.clone()), &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap()
}

/// A red line `id` along `points`, `width` wide.
fn drawn(id: &str, points: &[(f64, f64)], width: f64) -> Element {
    widened(along(id, polylines(&[points]), &RED, &[]), width)
}

/// A fill `id` of the rectangle from `(x0, y0)` to `(x1, y1)`, sewn with `red` or else blue.
fn rectangle(id: &str, (x0, y0): (f64, f64), (x1, y1): (f64, f64), red: bool) -> Element {
    let thread = if red { RED } else { BLUE };
    fill(id, &[&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]], &thread, &[])
}

/// `element` in white, as paper is.
fn white(element: Element) -> Element {
    Element { thread: Thread::new(Rgb::new(255, 255, 255)), ..element }
}

/// The setting `key` of `element`.
fn setting<'e>(element: &'e Element, key: &str) -> Option<&'e str> {
    element.params.iter().find(|(k, _)| *k == key).map(|(_, value)| value)
}

/// The least and greatest x the fill `element` sews over.
fn across(element: &Element) -> (f64, f64) {
    let Shape::Fill { path, rule, .. } = &element.shape else { panic!("`{}` is not a fill: {:?}", element.id, element.shape) };
    let region = region::build(path, *rule, &mut Budget::DEFAULT.meter()).unwrap().region;
    let xs = region.parts.iter().flat_map(|part| part.outline.iter().map(|q| q.x()));
    xs.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), x| (low.min(x), high.max(x)))
}

/// The elements `elements`, automatic, sew as, and what is said of them.
fn sewn(elements: Vec<Element>) -> (Vec<Element>, Vec<Diagnostic>) {
    let design = Design::new(unbased(elements.into_iter().map(automatic).collect()), DesignSettings::default()).unwrap();
    let (out, said) = digitized(&design, &Budget::DEFAULT);
    (out.into_owned(), said)
}

/// The messages of `said` under `code`.
fn messages(said: &[Diagnostic], code: Code) -> Vec<String> {
    said.iter().filter(|d| d.code == code).map(|d| d.message.clone()).collect()
}

#[test]
fn req_auto_020_the_rules_settings_are_stitchcraft_s_own_and_no_stitch_type_reads_them() {
    assert!(PARAMETERS.contains(&&AutoParams::GROUP) && AutoParams::GROUP.automatic());
    let defaults: Vec<(&str, &str)> = AutoParams::SPECS.iter().map(|spec| (spec.key, spec.default)).collect();
    // Narrow parts sew as rows, on by default since M13.97 (`REQ-AUTO-226`).
    let shape = [
        (STITCH, "auto"),
        (PREFER, "balanced"),
        (FILL_UNEVEN, "true"),
        (FILL_ANGLE, "0"),
        ("auto_fill_outline", "true"),
        ("auto_narrow_rows", "true"),
    ];
    // A column's pull compensation tapers into its points over 2 mm (`REQ-AUTO-183`, M13.62).
    let neighbours = [(OVERLAP, "1"), (EXTRA, "0.1"), (OLD_PULL, ""), ("auto_point_taper_mm", "2"), (IGNORE_BACKGROUND, "true")];
    let base = [("auto_base_layer", "true"), ("auto_base_stitch_length_mm", "3"), ("auto_base_keep_holes", "true")];
    // The advanced settings: the rules' bounds, then the base layer's offset and the 2 limits of the cover's check.
    let bounds = [
        (MAX_SATIN_WIDTH, "7"),
        // The widest split satin column, at the widest satin column: no part is wide (`REQ-AUTO-152`, M13.54).
        ("auto_max_split_satin_width_mm", "7"),
        (MIN_TRIPLE_RUN_WIDTH, "0.5"),
        (MIN_SLENDERNESS, "3"),
        (MAX_UNEVENNESS, "0.3"),
        ("auto_min_line_unevenness", "0.05"),
        ("auto_min_likeness", "0.85"),
        ("auto_max_reach", "1.4"),
        (MIN_FILL_WIDTH, "4"),
        (MIN_AREA, "1"),
    ];
    let cover = [("auto_base_offset_mm", "-0.4"), ("auto_base_rows", "across"), ("auto_base_sliver_mm2", "0.4"), ("auto_base_bare_percent", "0.5")];
    // And the 4 limits of how thick the design sews (`REQ-AUTO-062`), and its cap (`REQ-AUTO-099`).
    let thick = [
        ("auto_thick_warn_fills", "4"),
        ("auto_thick_fail_fills", "6"),
        ("auto_thick_warn_points", "15"),
        ("auto_thick_fail_points", "30"),
        ("auto_thick_cap_fills", "3.25"),
        // And where a satin column's crowded points move in: only above the warning's limit (`REQ-AUTO-170`,
        // M13.58), and with `knots` below it too (`REQ-AUTO-195`, M13.64), by default since M13.73.
        ("auto_short_stitches", "knots"),
    ];
    // And the switch that sews the details last, off since it costs jump threads (`REQ-AUTO-098`, M13.48).
    // And how far an outline is smoothed, off by default (`REQ-AUTO-133`, M13.52).
    // And the overlap under a part's satin column, empty, which is the overlap (`REQ-AUTO-158`, M13.55).
    // And each thread threaded once, on by default (`REQ-AUTO-186`, M13.63), within 0.25 fills above the limit
    // too (`REQ-AUTO-215`, M13.74). And routing inside a glyph of a font file, on by default (`REQ-FONT-050`, M15.8).
    // And the narrowest lettering column, 0.8 mm, a 75/11 needle's width (`REQ-FONT-060`, M15.7). And no column
    // sews an even zigzag unless a design asks (`REQ-AUTO-219`, M15.19).
    let details = [
        ("auto_details_last", "false"),
        // And the details sew first where a picture's plan says so (`REQ-AUTO-274`, M13.139).
        ("auto_details_first", "false"),
        ("auto_thread_once", "true"),
        // And the areas that touch turned apart, on by default (`REQ-AUTO-280`, M13.149).
        ("auto_turn_fills", "true"),
        // And each thread's turn ordered whole, for photos alone (`REQ-AUTO-240`, M13.108).
        ("auto_tour", "false"),
        ("auto_thread_once_tolerance_fills", "0.25"),
        ("auto_smooth_mm", "0"),
        ("auto_column_overlap_mm", ""),
        ("auto_column_reach_mm", "0.4"),
        ("auto_glyph_route", "true"),
        ("auto_min_lettering_column_mm", "0.8"),
        ("auto_even_zigzag_below_mm", "0"),
        ("auto_even_zigzag_open", "false"),
        // And the pieces sewn as rows keep their rows' needle points clear of their ends (`REQ-AUTO-230`, M13.102).
        ("auto_clear_row_ends", "true"),
        // And the stops before the longest jump threads: from 10 mm uncovered, 3 at the most (`REQ-AUTO-232`, M13.105).
        ("auto_stop_jump_mm", "10"),
        ("auto_stops", "3"),
        // And each piece of a letter sewn as rows onward (`REQ-FONT-070`, M13.104).
        ("auto_rows_onward", "true"),
        // And a line's corners mitred, on by default (`REQ-AUTO-233`, M13.90).
        ("auto_mitred_corners", "true"),
        // And the openings of small letters kept open, on by default (`REQ-AUTO-249`, M13.117).
        ("auto_open_letters", "true"),
        // And the smallest letters sewn as lines, up to 3.4 mm high (`REQ-AUTO-276`, M13.142).
        ("auto_line_letters_mm", "3.4"),
        // And small letters drawn in 2 shades sewn in one, on by default (`REQ-AUTO-277`, M13.143).
        ("auto_whole_letters", "true"),
        // And the frames of a picture sewn as satin, on by default (`REQ-AUTO-250`, M13.121).
        ("auto_satin_frames", "true"),
        // And the letters of a word joined at their foot, on by default (`REQ-AUTO-253`, `REQ-FONT-071`, M13.122).
        ("auto_join_letters", "true"),
        // And the thin letters of a picture and the dots of its letters kept, on by default (`REQ-AUTO-255`, M13.126).
        ("auto_keep_letters", "true"),
        // And a drawing's lines sewn clean, on by default (`REQ-AUTO-258`, M13.127).
        ("auto_clean_lines", "true"),
        // How much of a picture's plain paper is left out (`REQ-AUTO-267`).
        ("auto_paper", "around"),
    ];
    assert_eq!(defaults, [&shape[..], &neighbours[..], &base[..], &bounds[..], &cover[..], &thick[..], &details[..]].concat());
    let advanced: Vec<&str> = AutoParams::SPECS.iter().filter(|spec| spec.group == ADVANCED).map(|spec| spec.key).collect();
    assert_eq!(advanced, bounds.iter().chain(&cover).chain(&thick).chain(&details).map(|(key, _)| *key).collect::<Vec<_>>());
    for spec in AutoParams::SPECS {
        let stability = if spec.key == OLD_PULL { Stability::Deprecated { use_instead: Some(EXTRA) } } else { Stability::Experimental };
        assert_eq!((spec.origin, spec.stability), (Origin::StitchCraft, stability), "{}", spec.key);
        // Registered, and so known to every host, but no family's settings show it.
        assert!(find(PARAMETERS, spec.key).is_some(), "{}", spec.key);
        assert!(Family::ALL.iter().all(|family| find_for(PARAMETERS, spec.key, *family).is_none()), "{}", spec.key);
    }
    let read = rules();
    assert_eq!((read.auto_max_satin_width_mm, read.auto_min_triple_run_width_mm), (Mm::new(7.0).unwrap(), Mm::new(0.5).unwrap()));
    assert_eq!((read.auto_overlap_mm.get(), read.auto_min_area_mm2, read.auto_ignore_background), (1.0, 1.0, true));
    assert_eq!((read.auto_extra_width_mm.get(), read.auto_base_layer, read.auto_base_keep_holes), (0.1, true, true));
    assert_eq!((read.auto_base_stitch_length_mm.get(), read.auto_base_offset_mm.get()), (3.0, -0.4));
}

#[test]
fn req_auto_020_a_line_is_a_satin_column_up_to_its_own_widest_satin_column() {
    let line = drawn("line", &[(0.0, 0.0), (30.0, 0.0)], 5.0);
    let settings = DesignSettings::default();
    for (widest, stitches) in [("7", Stitches::Satin), ("6", Stitches::Satin), ("5", Stitches::Satin), ("4.99", Stitches::FilledStroke)] {
        let element = with(line.clone(), &[(MAX_SATIN_WIDTH, widest)]);
        let own = stitchcraft_engine::auto::rules(&element.params).unwrap();
        assert_eq!(Stitches::of_stroke(Mm::new(5.0).unwrap(), &settings, &own), stitches, "{widest}");
        assert_eq!(made(&element).stitches, Some(stitches), "{widest}");
    }
    // A satin column is as wide as its line and its line's extra width ask, whatever the line's overlap: the thread 0.6 mm
    // past each edge, the needle 0.4 mm past it (REQ-AUTO-270).
    let wide = drawn("line", &[(0.0, 0.0), (30.0, 0.0)], 5.0);
    let column = made(&with(wide, &[(EXTRA, "0.6"), (OVERLAP, "1.5")]));
    let Shape::Stroke { width, .. } = &column.elements[0].shape else { panic!("{column:?}") };
    assert_eq!((width.get(), setting(&column.elements[0], PULL_COMPENSATION)), (5.8, Some("0")));
}

#[test]
fn req_auto_020_a_running_stitch_is_tripled_from_its_own_narrowest_triple_run() {
    let line = drawn("line", &[(0.0, 0.0), (30.0, 0.0)], 0.6);
    let tripled = |element: &Element| made(element).elements.iter().all(|part| setting(part, BEAN_STITCH_REPEATS) == Some("1"));
    assert!(tripled(&line));
    assert!(!tripled(&with(line.clone(), &[(MIN_TRIPLE_RUN_WIDTH, "0.8")])));
    assert!(tripled(&with(line, &[(MIN_TRIPLE_RUN_WIDTH, "0.6")])));
}

#[test]
fn req_auto_020_an_area_is_sorted_and_split_by_its_own_widest_satin_column() {
    // A band 5 mm wide sews as satin columns, and as a fill when its widest satin column is narrower.
    let band = rectangle("band", (0.0, 0.0), (30.0, 5.0), true);
    assert_eq!(made(&band).stitches, Some(Stitches::Satin));
    let filled = made(&with(band, &[(MAX_SATIN_WIDTH, "4")]));
    assert_eq!((filled.stitches, filled.elements.len()), (Some(Stitches::Fill), 1));
    // A square with a tab 3 mm wide: the tab is a narrow part, a column over the square's fill, unless its
    // widest satin column is narrower than the tab, which is then broad, filled with the square.
    let tabbed =
        fill("tabbed", &[&[(0.0, 0.0), (20.0, 0.0), (20.0, 8.5), (32.0, 8.5), (32.0, 11.5), (20.0, 11.5), (20.0, 20.0), (0.0, 20.0)]], &RED, &[]);
    assert_eq!(made(&tabbed).elements.len(), 2);
    assert_eq!(made(&with(tabbed, &[(MAX_SATIN_WIDTH, "2.5")])).elements.len(), 1);
}

#[test]
fn req_auto_020_an_area_reaches_its_own_overlap_under_the_shapes_sewn_after_it() {
    // 2 red squares one above the other, and a blue one beside both, sewn after them: each red square
    // reaches its own overlap under the blue one, and the lower red square under the upper one too.
    let lower = with(rectangle("lower", (0.0, 0.0), (10.0, 10.0), true), &[(OVERLAP, "0.8")]);
    let upper = rectangle("upper", (0.0, 10.0), (10.0, 20.0), true);
    let beside = rectangle("beside", (10.0, 0.0), (20.0, 20.0), false);
    let (out, said) = sewn(vec![lower, upper, beside]);
    let ids: Vec<&str> = out.iter().map(|element| element.id.as_str()).collect();
    assert_eq!(ids, ["lower", "upper", "beside"]);
    let reach = |id: &str| across(out.iter().find(|element| element.id.as_str() == id).unwrap()).1 - 10.0;
    assert!((reach("lower") - 0.8).abs() < 1e-6 && (reach("upper") - 1.0).abs() < 1e-6, "{} {}", reach("lower"), reach("upper"));
    assert_eq!(messages(&said, Code::AutoUnder), ["2 areas reach 0.8 to 1 mm under the shapes sewn after them that they touch."]);
}

#[test]
fn req_auto_020_an_area_s_specks_are_its_parts_smaller_than_its_own_smallest_area() {
    // A square with a part of 1.44 mm² far from it, which sews, a dot filled with the rest of the area
    // (REQ-AUTO-016), unless the area's smallest area is larger: then it is a speck that shares no edge with an
    // area, and is left out.
    let area =
        fill("area", &[&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], &[(30.0, 0.0), (31.2, 0.0), (31.2, 1.2), (30.0, 1.2)]], &RED, &[]);
    let (out, said) = sewn(vec![area.clone()]);
    assert!(messages(&said, Code::AutoSpeck).is_empty(), "{said:?}");
    assert_eq!(out.iter().map(|element| element.id.as_str()).collect::<Vec<_>>(), ["area"]);
    let (low, high) = across(&out[0]);
    assert!(low == 0.0 && (high - 31.2).abs() < 1e-9, "{low} {high}");
    let (out, said) = sewn(vec![with(area, &[(MIN_AREA, "2")])]);
    assert_eq!(
        messages(&said, Code::AutoSpeck),
        ["A part of this area, of 1.44 mm², is too small to sew and shares no edge with an automatic area, so it is left out."]
    );
    assert_eq!(across(&out[0]), (0.0, 10.0));
    // A part exactly as large as the smallest area sews: only a smaller one is a speck. A square 2 mm a side,
    // wider than a satin column of at most 1 mm, is filled with the rest of its area, and its 4 mm² are
    // exact, in binary too.
    let exact =
        fill("exact", &[&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], &[(30.0, 0.0), (32.0, 0.0), (32.0, 2.0), (30.0, 2.0)]], &RED, &[]);
    let (out, said) = sewn(vec![with(exact.clone(), &[(MAX_SATIN_WIDTH, "1"), (MIN_AREA, "4")])]);
    assert!(messages(&said, Code::AutoSpeck).is_empty(), "{said:?}");
    assert_eq!(across(&out[0]), (0.0, 32.0));
    let (out, said) = sewn(vec![with(exact, &[(MAX_SATIN_WIDTH, "1"), (MIN_AREA, "4.01")])]);
    assert_eq!(messages(&said, Code::AutoSpeck).len(), 1, "{said:?}");
    assert_eq!(across(&out[0]), (0.0, 10.0));
}

#[test]
fn req_auto_020_the_lowest_shape_sews_when_it_switches_the_background_off() {
    // A white square under a red one, covering the whole design: the background, left out unless it says not
    // to be.
    let ground = white(rectangle("ground", (0.0, 0.0), (60.0, 60.0), false));
    let badge = rectangle("badge", (20.0, 20.0), (40.0, 40.0), true);
    let (out, said) = sewn(vec![ground.clone(), badge.clone()]);
    assert_eq!((out.len(), messages(&said, Code::AutoBackground).len()), (1, 1));
    let (out, said) = sewn(vec![with(ground, &[(IGNORE_BACKGROUND, "false")]), badge]);
    assert_eq!((out.len(), messages(&said, Code::AutoBackground).len()), (2, 0));
}

/// A picture in layers, as a tracer writes a photo: a white sky over the whole picture, a hill over its lower part
/// from side to side, and a sun and a hut on them, each layer whole under the layers drawn over it. Its
/// lowest shape covers the whole picture, as a ground under a logo does.
fn layered() -> Vec<Element> {
    vec![
        white(rectangle("sky", (0.0, 0.0), (60.0, 40.0), false)),
        rectangle("hill", (0.0, 24.0), (60.0, 40.0), true),
        rectangle("sun", (8.0, 6.0), (16.0, 14.0), true),
        rectangle("hut", (36.0, 16.0), (48.0, 30.0), false),
    ]
}

/// What the automatic `elements` sew as in the style `style`, as `stitch plan --style` sets its values on
/// every automatic shape, after the settings `given`, as `--set` gives them, and after each shape's own.
fn styled(elements: Vec<Element>, style: Option<&str>, given: &[(&str, &str)]) -> (Vec<Element>, Vec<Diagnostic>) {
    styled_as(elements.into_iter().map(automatic).collect(), style, given)
}

/// What `elements`, already automatic with their own settings, sew as in the style `style` after the settings
/// `given`, as [`styled`] has them: the cases of the outline round fills draw their shapes without the
/// setting that [`automatic`] gives them.
fn styled_as(elements: Vec<Element>, style: Option<&str>, given: &[(&str, &str)]) -> (Vec<Element>, Vec<Diagnostic>) {
    let preset = style.map(|name| PRESETS.iter().find(|preset| preset.name == name).unwrap());
    let mut rules: Vec<(String, String)> = given.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
    for (key, value) in preset.map_or(&[][..], |preset| preset.values) {
        if rules.iter().all(|(set, _)| set != key) {
            rules.push((key.to_string(), value.to_string()));
        }
    }
    let design = Design::new(unbased(elements), DesignSettings::default()).unwrap().automatic_with(&rules);
    let (out, said) = digitized(&design, &Budget::DEFAULT);
    (out.into_owned(), said)
}

#[test]
fn req_auto_221_the_photo_style_sews_the_lowest_shape_and_other_styles_leave_their_ground_out() {
    let ids = |out: &[Element]| out.iter().map(|element| element.id.as_str().to_string()).collect::<Vec<_>>();
    let left = "This area covers the whole design under the other shapes, so it is left out as the picture's background.";
    // In the photo style the sky sews what shows of it, from side to side, and nothing is said of it.
    let (out, said) = styled(layered(), Some("photo"), &[]);
    assert!(ids(&out).contains(&"sky".to_string()), "{:?}", ids(&out));
    let sky = out.iter().find(|element| element.id.as_str() == "sky").unwrap();
    let (west, east) = across(sky);
    assert!(west <= 0.0 && east >= 60.0, "{west} to {east}");
    assert!(messages(&said, Code::AutoBackground).is_empty(), "{said:?}");
    // The logo style and a design without a style leave it out as the ground of a logo, and say so.
    for style in [Some("logo"), None] {
        let (out, said) = styled(layered(), style, &[]);
        assert!(!ids(&out).contains(&"sky".to_string()), "{style:?}: {:?}", ids(&out));
        assert_eq!(messages(&said, Code::AutoBackground), [left], "{style:?}");
    }
    // A setting given wins over the style's, either way: the photo style with the background left out leaves
    // it out and says so, and the logo style with it kept sews it.
    let (out, said) = styled(layered(), Some("photo"), &[(IGNORE_BACKGROUND, "true")]);
    assert!(!ids(&out).contains(&"sky".to_string()) && messages(&said, Code::AutoBackground) == [left], "{said:?}");
    let (out, said) = styled(layered(), Some("logo"), &[(IGNORE_BACKGROUND, "false")]);
    assert!(ids(&out).contains(&"sky".to_string()) && messages(&said, Code::AutoBackground).is_empty(), "{said:?}");
    // So does the shape's own setting, as the Auto effect's dialog sets it in VectorCraft.
    let mut own = layered();
    own[0] = with(own[0].clone(), &[(IGNORE_BACKGROUND, "true")]);
    let (out, said) = styled(own, Some("photo"), &[]);
    assert!(!ids(&out).contains(&"sky".to_string()) && messages(&said, Code::AutoBackground) == [left], "{said:?}");
}

/// How each element of `out` made from the shape `id` sews: `fill`, `satin` or `run`.
fn sewn_as<'e>(out: &'e [Element], id: &str) -> Vec<&'e str> {
    let kind = |element: &Element| match &element.shape {
        Shape::Fill { .. } => "fill",
        Shape::Stroke { .. } if setting(element, "satin_column") == Some("true") => "satin",
        Shape::Stroke { .. } => "run",
    };
    out.iter().filter(|element| element.id.as_str().starts_with(id)).map(kind).collect()
}

/// The layered picture with a stem 2 mm wide and a wire 0.5 mm wide drawn on its sky, as a tracer writes a
/// photo's narrow patches: by width alone, a satin column and a line on top of the sky's fill.
fn with_narrow_shapes() -> Vec<Element> {
    let mut picture = layered();
    picture.push(rectangle("stem", (24.0, 2.0), (26.0, 22.0), true));
    picture.push(rectangle("wire", (30.0, 3.0), (30.5, 15.0), true));
    picture
}

#[test]
fn req_auto_222_the_photo_style_fills_every_shape_and_other_styles_choose_by_width() {
    // In the photo style the stem and the wire are filled, as a photo's patches are.
    let (out, _) = styled(with_narrow_shapes(), Some("photo"), &[]);
    assert_eq!((sewn_as(&out, "stem"), sewn_as(&out, "wire")), (vec!["fill"], vec!["fill"]));
    // The logo style and a design without a style sew them by their width: a satin column and a line.
    for style in [Some("logo"), None] {
        let (out, _) = styled(with_narrow_shapes(), style, &[]);
        assert_eq!((sewn_as(&out, "stem"), sewn_as(&out, "wire")), (vec!["satin"], vec!["run"]), "{style:?}");
    }
    // A setting given wins over the style's, and so does the shape's own.
    let (out, _) = styled(with_narrow_shapes(), Some("photo"), &[(STITCH, "auto")]);
    assert_eq!((sewn_as(&out, "stem"), sewn_as(&out, "wire")), (vec!["satin"], vec!["run"]));
    let mut own = with_narrow_shapes();
    let stem = own.len() - 2;
    own[stem] = with(own[stem].clone(), &[(STITCH, "satin")]);
    let (out, _) = styled(own, Some("photo"), &[]);
    assert_eq!((sewn_as(&out, "stem"), sewn_as(&out, "wire")), (vec!["satin"], vec!["fill"]));
}

#[test]
fn req_auto_224_the_photo_style_sews_no_outline_round_its_fills_and_other_styles_do() {
    // The layered picture's shapes, automatic, each with every rule's setting at its default.
    let shapes = || layered().into_iter().map(|element| Element { automatic: true, ..element }).collect::<Vec<_>>();
    let outlines = |out: &[Element]| {
        out.iter().filter(|element| element.id.as_str().ends_with("#2")).map(|element| element.id.as_str().to_string()).collect::<Vec<_>>()
    };
    // In the photo style no fill is followed by an outline.
    let (out, _) = styled_as(shapes(), Some("photo"), &[]);
    assert_eq!(outlines(&out), Vec::<String>::new());
    // The logo style and a design without a style sew an outline round each fill whose edge shows, the
    // sun's and the hut's, which nothing sewn after them covers.
    for style in [Some("logo"), None] {
        let (out, _) = styled_as(shapes(), style, &[]);
        let found = outlines(&out);
        assert!(found.contains(&"sun#2".to_string()) && found.contains(&"hut#2".to_string()), "{style:?}: {found:?}");
    }
    // A setting given wins over the style's: the photo style with the outline asked for sews it.
    let (out, _) = styled_as(shapes(), Some("photo"), &[("auto_fill_outline", "true")]);
    assert!(outlines(&out).contains(&"sun#2".to_string()), "{:?}", outlines(&out));
    // And so does the lowest shape's own setting, which the design goes by (`REQ-AUTO-051`).
    let mut own = shapes();
    own[0] = with(own[0].clone(), &[("auto_fill_outline", "true")]);
    let (out, _) = styled_as(own, Some("photo"), &[]);
    assert!(outlines(&out).contains(&"sun#2".to_string()), "{:?}", outlines(&out));
}

#[test]
fn req_auto_020_a_value_out_of_range_is_its_nearest_and_one_that_doesnt_read_sews_nothing() {
    // An extra width of 5 mm is read as 2 mm, the most it takes, and said: the needle goes down 1.8 mm past a column's rails.
    let band = rectangle("band", (0.0, 0.0), (30.0, 5.0), true);
    let clamped = made(&with(band.clone(), &[(EXTRA, "5")]));
    let [warning, ..] = clamped.diagnostics.as_slice() else { panic!("{:?}", clamped.diagnostics) };
    assert_eq!(
        (warning.code, warning.severity(), warning.element.as_ref().map(|id| id.as_str())),
        (Code::ParamClamped, Severity::Warning, Some("band"))
    );
    assert!(clamped.elements.iter().all(|element| setting(element, PULL_COMPENSATION) == Some("1.8")), "{:?}", clamped.elements);
    // A widest satin column that isn't a length: the shape sews nothing, and that is said, naming it.
    let unread = made(&with(band.clone(), &[(MAX_SATIN_WIDTH, "wide")]));
    assert_eq!((unread.elements.len(), unread.stitches), (0, None));
    let [error] = unread.diagnostics.as_slice() else { panic!("{:?}", unread.diagnostics) };
    assert_eq!((error.code, error.element.as_ref().map(|id| id.as_str())), (Code::ParamInvalid, Some("band")));
    // In a design, the others still sew, on the base layer of the lowest shape whose settings read: the
    // band's, which turn it off, don't.
    let (out, said) = sewn(vec![with(band, &[(MAX_SATIN_WIDTH, "wide")]), rectangle("other", (40.0, 0.0), (50.0, 10.0), true)]);
    assert_eq!(out.iter().map(|element| element.id.as_str()).collect::<Vec<_>>(), ["stitchcraft:base", "other"]);
    assert_eq!(said.iter().filter(|d| d.code == Code::ParamInvalid).count(), 1);
}
