//! Areas that touch sew their rows at angles apart (`REQ-AUTO-280`, `REQ-AUTO-281`,
//! `docs/src/design/image-to-embroidery.md` › Areas that touch sew at angles apart).

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::collections::BTreeMap;

use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::auto::rules::PRESETS;
use stitchcraft_engine::auto::{FILL_ANGLE, STITCH, TURN_FILLS, digitized};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_plan::Thread;
use stitchcraft_testkit::designs::{BLUE, RED, automatic, fill, planned};

/// A corner, in millimetres.
type Corner = (f64, f64);

/// The rectangle from (`x`, `y`), `w` wide and `h` high.
fn rect((x, y): Corner, (w, h): Corner) -> Vec<Corner> {
    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

/// The setting that fills a shape whole, where the rules would sew it as satin columns.
const FILLED: [(&str, &str); 1] = [(STITCH, "fill")];

/// A comb from (`x`, `y`): a back 24 mm long and 5 mm wide with 3 teeth 5 mm wide and 15 mm long, the teeth `down`
/// from a level back, or level from an upright one.
fn comb((x, y): Corner, down: bool) -> Vec<Corner> {
    let teeth = [(0.0, 20.0), (5.0, 20.0), (5.0, 5.0), (9.5, 5.0), (9.5, 20.0), (14.5, 20.0), (14.5, 5.0), (19.0, 5.0), (19.0, 20.0), (24.0, 20.0)];
    let turned = |(a, b): Corner| if down { (x + a, y + b) } else { (x + b, y + a) };
    [(24.0, 0.0), (0.0, 0.0)].into_iter().chain(teeth).map(turned).collect()
}

/// An automatic area with the outline `points`.
fn area(id: &str, points: &[Corner], thread: &Thread, params: &[(&str, &str)]) -> Element {
    automatic(fill(id, &[points], thread, params))
}

/// The design of `elements`.
fn design(elements: Vec<Element>) -> Design {
    Design::new(elements, DesignSettings::default()).unwrap()
}

/// The angle of the rows of each fill that sews `elements`, by its id, the base layer's too: 0 where none is set.
fn angles(elements: Vec<Element>) -> BTreeMap<String, f64> {
    let design = design(elements);
    let (elements, _) = digitized(&design, &Budget::DEFAULT);
    let angle = |element: &Element| element.params.get("angle").map_or(0.0, |angle| angle.parse().unwrap());
    elements.iter().filter(|element| !element.id.as_str().contains('#')).map(|element| (element.id.to_string(), angle(element))).collect()
}

/// The angle between rows at `a` and at `b` degrees.
fn between(a: f64, b: f64) -> f64 {
    let turned = (a - b).rem_euclid(180.0);
    turned.min(180.0 - turned)
}

/// The base layer's id.
const BASE: &str = "stitchcraft:base";

#[test]
fn req_auto_280_areas_that_touch_sew_at_angles_30_degrees_or_more_apart() {
    // A row of 3 squares side by side, and one apart from them.
    let green = Thread::new(stitchcraft_plan::Rgb::new(0, 128, 0));
    let square = |id: &str, x: f64, thread: &Thread| area(id, &rect((x, 0.0), (20.0, 20.0)), thread, &[]);
    let found = angles(vec![square("a", 0.0, &RED), square("b", 20.0, &BLUE), square("c", 40.0, &green), square("far", 80.0, &RED)]);
    assert!(between(found["a"], found["b"]) >= 30.0 && between(found["b"], found["c"]) >= 30.0, "{found:?}");
    // Nothing turns the one apart, whose rows break nowhere: it is level.
    assert_eq!(found["far"], 0.0);
    // The rows of the second lie on the slant once it is planned: few of its stitches run level.
    let level = |params: &[(&str, &str)]| {
        let pair = vec![area("a", &rect((0.0, 0.0), (20.0, 20.0)), &RED, params), area("b", &rect((20.0, 0.0), (15.0, 15.0)), &BLUE, params)];
        let plan = planned(pair).plan.unwrap();
        let long = |stitch: &&stitchcraft_plan::SewnStitch| stitch.from.distance(stitch.to) > 1.0 && stitch.from.x().min(stitch.to.x()) > 0.0;
        let stitches = plan.sewn_stitches();
        let long: Vec<_> = stitches.iter().filter(long).collect();
        long.iter().filter(|stitch| (stitch.to.y() - stitch.from.y()).abs() < 0.05).count() as f64 / long.len() as f64
    };
    assert!(level(&[]) < 0.7 * level(&[(TURN_FILLS, "false")]), "{} {}", level(&[]), level(&[(TURN_FILLS, "false")]));
}

#[test]
fn req_auto_280_an_area_takes_the_angle_that_breaks_its_rows_least() {
    // Level rows break at both gaps between the teeth of a comb that hangs down, and not between level ones.
    let alone = |down: bool| angles(vec![area("comb", &comb((0.0, 0.0), down), &RED, &FILLED)])["comb"];
    assert_eq!((alone(true), alone(false)), (60.0, 0.0));
}

#[test]
fn req_auto_280_areas_of_one_colour_on_one_ground_share_an_angle() {
    // Alone the 2 combs sew at 60° and level. On one ground, or on bare cloth, they share an angle, as a word's letters do.
    let combs = |other: &Thread| vec![area("down", &comb((5.0, 5.0), true), &RED, &FILLED), area("level", &comb((40.0, 5.0), false), other, &FILLED)];
    let bare = angles(combs(&RED));
    assert_eq!(bare["down"], bare["level"]);
    let green = Thread::new(stitchcraft_plan::Rgb::new(0, 128, 0));
    let on = |other: &Thread| {
        let ground = area("ground", &rect((0.0, 0.0), (70.0, 40.0)), &BLUE, &[]);
        angles([vec![ground], combs(other)].concat())
    };
    let shared = on(&RED);
    assert_eq!(shared["down"], shared["level"]);
    assert!(between(shared["down"], shared["ground"]) >= 30.0, "{shared:?}");
    // 2 colours are 2 groups, each with its own angle.
    assert!(angles(combs(&green))["down"] != angles(combs(&green))["level"]);
}

#[test]
fn req_auto_280_parts_with_strokes_up_to_3_mm_wide_keep_their_rows() {
    // A bar on a ground: 3 mm wide it keeps its rows, and 8 mm wide it is turned from the ground's.
    let on = |high: f64| {
        let ground = area("ground", &rect((0.0, 0.0), (40.0, 40.0)), &BLUE, &[]);
        angles(vec![ground, area("bar", &rect((5.0, 10.0), (30.0, high)), &RED, &[])])
    };
    let (narrow, wide) = (on(3.0), on(8.0));
    assert_eq!((narrow["ground"], narrow["bar"]), (0.0, 0.0));
    assert!(between(wide["ground"], wide["bar"]) >= 30.0, "{wide:?}");
}

#[test]
fn req_auto_280_where_broad_parts_are_under_2_fifths_of_the_design_none_is_turned() {
    // 2 areas of 200 mm² that touch, and under them bars of 100 mm² each, 2.5 mm wide.
    let beside = |bars: u8| {
        let bar = |k: u8| area(&format!("bar{k}"), &rect((0.0, 25.0 + 5.0 * f64::from(k)), (40.0, 2.5)), &RED, &[]);
        let broad = [area("left", &rect((0.0, 0.0), (10.0, 20.0)), &BLUE, &[]), area("right", &rect((10.0, 0.0), (10.0, 20.0)), &RED, &[])];
        let found = angles(broad.into_iter().chain((0..bars).map(bar)).collect());
        between(found["left"], found["right"])
    };
    // 400 of 900 mm², and 400 of 1,100.
    assert!(beside(5) >= 30.0);
    assert_eq!(beside(7), 0.0);
}

#[test]
fn req_auto_280_an_angle_that_is_set_is_kept_and_the_rest_turn_from_it() {
    let pair = |first: &[(&str, &str)], second: &[(&str, &str)]| {
        let found = angles(vec![area("a", &rect((0.0, 0.0), (20.0, 20.0)), &RED, first), area("b", &rect((20.0, 0.0), (15.0, 15.0)), &BLUE, second)]);
        (found["a"], found["b"])
    };
    // The smaller one sets its angle, and the larger is turned from it though it comes first.
    let (a, b) = pair(&[], &[(FILL_ANGLE, "10")]);
    assert!(b == 10.0 && between(a, b) >= 30.0, "{a} {b}");
    // One that isn't to be turned keeps level rows, and both do with the switch off.
    let (a, b) = pair(&[], &[(TURN_FILLS, "false")]);
    assert!(b == 0.0 && between(a, b) >= 30.0, "{a} {b}");
    assert_eq!(pair(&[(TURN_FILLS, "false")], &[(TURN_FILLS, "false")]), (0.0, 0.0));
    assert_eq!(pair(&[(FILL_ANGLE, "45")], &[(FILL_ANGLE, "45")]), (45.0, 45.0));
    // The photo style turns no fill, and the logo style leaves the default, which does.
    let of = |style: &str| PRESETS.iter().find(|preset| preset.name == style).unwrap().values.iter().find(|(key, _)| *key == TURN_FILLS);
    assert_eq!((of("photo"), of("logo")), (Some(&(TURN_FILLS, "false")), None));
}

#[test]
fn req_auto_281_every_fill_crosses_the_base_layer_at_30_degrees_or_more() {
    // 5 areas that all touch the ground and each other in a row, and a comb whose rows would break least upright.
    let shades = [40_u8, 80, 120, 160, 200].map(|shade| Thread::new(stitchcraft_plan::Rgb::new(shade, 0, 0)));
    let mut elements = vec![area("ground", &rect((0.0, 0.0), (70.0, 40.0)), &BLUE, &[])];
    elements
        .extend(shades.iter().enumerate().map(|(n, thread)| area(&format!("s{n}"), &rect((5.0 + 6.0 * n as f64, 5.0), (6.0, 25.0)), thread, &[])));
    elements.push(area("comb", &comb((40.0, 5.0), true), &RED, &FILLED));
    let found = angles(elements.clone());
    assert_eq!(found[BASE], 90.0);
    let crossing = |found: &BTreeMap<String, f64>| found.iter().filter(|(id, _)| *id != BASE).all(|(_, angle)| between(*angle, found[BASE]) >= 30.0);
    assert!(found.len() == 8 && crossing(&found), "{found:?}");
    // The base layer lies across the lowest shape's own angle, and the others cross it there too.
    elements[0].params.set(FILL_ANGLE, "20");
    let found = angles(elements);
    assert_eq!((found["ground"], found[BASE]), (20.0, -70.0));
    assert!(crossing(&found), "{found:?}");
}

#[test]
fn diag_sc_i0937_says_that_finding_the_angles_needs_more_than_the_budget() {
    let pair = |params: &[(&str, &str)]| {
        design(vec![area("a", &rect((0.0, 0.0), (90.0, 90.0)), &RED, params), area("b", &rect((90.0, 0.0), (30.0, 30.0)), &BLUE, params)])
    };
    let said = |params: &[(&str, &str)], work: u64| {
        let pair = pair(params);
        let (elements, said) = digitized(&pair, &Budget { max_work: work, ..Budget::DEFAULT });
        let said: Vec<String> = said.iter().filter(|said| said.code == Code::AutoAngles).map(ToString::to_string).collect();
        (said, elements.iter().filter(|element| !element.id.as_str().starts_with(BASE)).all(|element| element.params.get("angle").is_none()))
    };
    // The grid of 480 by 360 cells alone costs more than 2 million units.
    let short = "info SC-I0937: Finding an angle for each fill needed more than the work budget of 2000000 units, so every fill sews at the angle its shape sets.";
    assert_eq!(said(&[], 2_000_000), (vec![short.to_string()], true));
    assert_eq!(said(&[], Budget::DEFAULT.max_work), (Vec::new(), false));
    assert_eq!(said(&[(TURN_FILLS, "false")], 2_000_000), (Vec::new(), true));
}
