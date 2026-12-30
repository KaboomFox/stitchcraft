//! Where the thread of an automatic shape ends (`REQ-AUTO-270` to `REQ-AUTO-273`, M13.137, and `REQ-AUTO-283`): as far past its drawn edge whatever
//! stitch sews it, the letters of a small word a little less far inside, and a run round the edge of a bold piece.
//!
//! Design: `docs/src/design/image-to-embroidery.md` › Where the thread ends.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Diagnostic, Point};
use stitchcraft_engine::auto::{EXTRA_WIDTH, NARROW_ROWS, digitized};
use stitchcraft_engine::design::{Design, DesignSettings, Element, Shape};
use stitchcraft_plan::{Rgb, Thread};
use stitchcraft_testkit::designs::{BLUE, RED, along, fill, letter, outlined, planned, polylines, unbased, widened};

const OLD: &str = "auto_pull_compensation_mm";
const RUN: &str = "edge_run";
const BLACK: Thread = Thread::new(Rgb::new(20, 20, 20));

type Pt = (f64, f64);

/// The corners of the box from `(x0, y0)` to `(x1, y1)`.
fn rect((x0, y0): Pt, (x1, y1): Pt) -> Vec<Pt> {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

/// The same the other way round, a hole.
fn hole(from: Pt, to: Pt) -> Vec<Pt> {
    let mut ring = rect(from, to);
    ring.reverse();
    ring
}

/// What digitizing makes of `elements`, with no base layer, and what it says.
fn made(elements: Vec<Element>) -> (Vec<Element>, Vec<Diagnostic>) {
    let design = Design::new(unbased(elements), DesignSettings::default()).unwrap();
    let (elements, said) = digitized(&design, &Budget::DEFAULT);
    (elements.into_owned(), said)
}

/// The least and the greatest x and y, to a hundredth of a millimetre, of the needle points of `elements` planned with no base layer.
fn needles(elements: Vec<Element>) -> [f64; 4] {
    let outcome = planned(unbased(elements));
    let plan = outcome.plan.unwrap();
    let points: Vec<Point> = plan.stitches().map(|stitch| stitch.at).collect();
    let most = |of: fn(&Point) -> f64| points.iter().map(of).fold(f64::NEG_INFINITY, f64::max);
    [-most(|p| -p.x()), most(|p| p.x()), -most(|p| -p.y()), most(|p| p.y())].map(|v| (v * 100.0).round() / 100.0)
}

/// The box of the outline of the fill `id` of `elements`.
fn area(elements: &[Element], id: &str) -> [f64; 4] {
    let Shape::Fill { path, .. } = &elements.iter().find(|element| element.id.as_str() == id).unwrap().shape else { panic!("{id} is no fill") };
    let most = |of: fn(Point) -> f64| path.points().map(of).fold(f64::NEG_INFINITY, f64::max);
    [-most(|p| -p.x()), most(|p| p.x()), -most(|p| -p.y()), most(|p| p.y())].map(|v| (v * 100.0).round() / 100.0)
}

#[test]
fn req_auto_270_whatever_stitch_sews_a_shape_its_needle_lies_a_tenth_inside_the_edge() {
    let columns: &[(&str, &str)] = &[(NARROW_ROWS, "false")];
    // A square filled, a bar sewn as rows and as a satin column, a line and a frame: 0.2 mm of thread past the needle ends 0.1
    // mm past the edge.
    let line = |width: f64| outlined(widened(along("line", polylines(&[&[(0.0, 0.0), (30.0, 0.0)]]), &RED, &[]), width));
    let shapes = |params: &[(&str, &str)]| {
        let frame = [rect((0.0, 0.0), (60.0, 40.0)), hole((3.0, 3.0), (57.0, 37.0))];
        [
            needles(vec![outlined(fill("square", &[&rect((0.0, 0.0), (20.0, 20.0))], &RED, params))]),
            needles(vec![outlined(fill("bar", &[&rect((0.0, 0.0), (3.0, 30.0))], &RED, params))]),
            needles(vec![outlined(fill("frame", &[&frame[0], &frame[1]], &RED, params))]),
        ]
    };
    let near = |found: [f64; 4], x: [f64; 2], y: [f64; 2]| {
        // The small stitch with which a row turns may swing 0.11 mm out, where the edge lies past the drawn one.
        let turn = if x[0] < 0.0 { 0.11 } else { 0.011 };
        assert!((x[0] - turn..x[0] + 0.011).contains(&found[0]) && (x[1] - 0.011..x[1] + turn).contains(&found[1]), "{found:?}, not {x:?}");
        // Level rows lie on the grid, up to a row inside, and the first may lie a tenth of a row, 0.025 mm, outside.
        assert!(found[2] > y[0] - 0.026 && found[2] < y[0] + 0.26 && found[3] < y[1] + 0.011 && found[3] > y[1] - 0.26, "{found:?}, not {y:?}");
    };
    for (extra, past) in [("0.1", -0.1), ("0.2", 0.0), ("0.3", 0.1)] {
        let [square, bar, frame] = shapes(&[(EXTRA_WIDTH, extra)]);
        near(square, [-past, 20.0 + past], [-past, 20.0 + past]);
        near(bar, [-past, 3.0 + past], [-past, 30.0 + past]);
        near(frame, [-past, 60.0 + past], [-past, 40.0 + past]);
    }
    let [square, bar, frame] = shapes(&[]);
    near(square, [0.1, 19.9], [0.1, 19.9]);
    near(bar, [0.1, 2.9], [0.1, 29.9]);
    near(frame, [0.1, 59.9], [0.1, 39.9]);
    // As a column.
    let bar = needles(vec![outlined(fill("bar", &[&rect((0.0, 0.0), (3.0, 30.0))], &RED, columns))]);
    assert!((bar[0] - 0.1).abs() < 0.011 && (bar[1] - 2.9).abs() < 0.011, "{bar:?}");
    // A line's column, across it.
    let found = needles(vec![line(3.0)]);
    assert!((found[2] + 1.4).abs() < 0.011 && (found[3] - 1.4).abs() < 0.011, "{found:?}");
}

#[test]
fn req_auto_270_a_line_hardly_wider_than_the_narrowest_column_stays_a_column() {
    let width = |drawn: f64| {
        let line = outlined(widened(along("line", polylines(&[&[(0.0, 0.0), (30.0, 0.0)]]), &RED, &[]), drawn));
        let (elements, _) = made(vec![line]);
        let Shape::Stroke { width, .. } = elements[0].shape else { panic!("{elements:?}") };
        (elements[0].params.get("satin_column") == Some("true"), width.get())
    };
    // The narrowest satin stroke is 1 mm: one drawn wider is a column a hair wider than that at the least.
    assert_eq!([width(1.0), width(1.1), width(1.2), width(1.3)], [(false, 1.0), (true, 1.001), (true, 1.001), (true, 1.1)]);
}

#[test]
fn req_auto_270_an_edge_under_a_later_shape_does_not_move() {
    // A person's own square drawn over the right side of a red one: the red one's other sides move.
    let red = || outlined(fill("red", &[&rect((0.0, 0.0), (20.0, 20.0))], &RED, &[]));
    let blue = fill("blue", &[&rect((20.0, -5.0), (40.0, 25.0))], &BLUE, &[]);
    assert_eq!(area(&made(vec![red()]).0, "red"), [0.1, 19.9, 0.1, 19.9]);
    // It reaches its overlap, 1 mm, under the blue one, round its corners too, and its other edges move as before.
    let (elements, _) = made(vec![red(), blue]);
    let Shape::Fill { path, .. } = &elements.iter().find(|element| element.id.as_str() == "red").unwrap().shape else { panic!("red is no fill") };
    let (under, beside): (Vec<Point>, Vec<Point>) = path.points().partition(|at| at.x() > 18.9);
    let most = |points: &[Point], of: fn(&Point) -> f64| (points.iter().map(of).fold(f64::NEG_INFINITY, f64::max) * 100.0).round() / 100.0;
    assert_eq!((most(&beside, |at| -at.x()), most(&under, |at| at.x())), (-0.1, 21.0));
    assert_eq!((most(&beside, |at| -at.y()), most(&beside, |at| at.y())), (-0.1, 19.9));
}

/// A word of Hs `height` mm tall with strokes a sixth as wide, `count` of them.
fn word(height: f64, count: u32) -> Vec<Element> {
    let place = |at: u32| {
        let x = f64::from(at) * 0.9 * height;
        let points: Vec<Pt> = letter('H', height, height / 6.0).into_iter().map(|(a, b)| (a + x, b)).collect();
        outlined(fill(&format!("H{at}"), &[&points], &RED, &[]))
    };
    (0..count).map(place).collect()
}

#[test]
fn req_auto_271_the_letters_of_a_word_up_to_4_2_mm_tall_keep_their_edge() {
    let top = |height: f64, count: u32| area(&made(word(height, count)).0, "H0")[2];
    assert_eq!([top(4.0, 3), top(4.2, 3), top(4.3, 3)], [0.0, 0.0, 0.1]);
    // One letter alone is no word, and 2 are.
    assert_eq!([top(4.0, 1), top(4.0, 2)], [0.1, 0.0]);
    // The word goes by its tallest letter.
    let mut mixed = word(4.0, 3);
    let tall: Vec<Pt> = letter('H', 5.0, 0.8).into_iter().map(|(a, b)| (a + 11.0, b - 1.0)).collect();
    mixed.push(outlined(fill("tall", &[&tall], &RED, &[])));
    assert_eq!(area(&made(mixed).0, "H0")[2], 0.1);
    // A level bar up to 1.5 times as wide as a small letter is tall is one of the word's letters, and a wider one makes the word a
    // large one.
    let beside = |wide: f64| {
        let mut word = word(4.0, 3);
        word.push(outlined(fill("bar", &[&rect((11.0, 2.0), (11.0 + wide, 2.7))], &RED, &[])));
        area(&made(word).0, "H0")[2]
    };
    assert_eq!([beside(5.5), beside(7.0)], [0.0, 0.1]);
    // An extra width of one's own counts from there.
    let set = |mut element: Element| {
        element.params.set(EXTRA_WIDTH, "0");
        element
    };
    assert_eq!(area(&made(word(4.0, 3).into_iter().map(set).collect()).0, "H0")[2], 0.1);
}

/// Whether each fill of `elements` runs round its edge, by its id, and how many elements sew.
fn runs(elements: Vec<Element>) -> (Vec<(String, bool)>, usize) {
    let (elements, _) = made(elements);
    let fills = elements.iter().filter(|element| matches!(element.shape, Shape::Fill { .. }));
    (fills.map(|element| (element.id.as_str().to_string(), element.params.get(RUN) == Some("true"))).collect(), elements.len())
}

#[test]
fn req_auto_272_a_bold_letter_runs_round_its_edge_and_a_thin_one_does_not() {
    let letter = |stroke: f64, params: &[(&str, &str)]| outlined(fill("H", &[&letter('H', 12.0, stroke)], &RED, params));
    let one = |element: Element| runs(vec![element]).0[0].1;
    // Twice the area of an H over the length of its edge is a little less than its stroke.
    assert!(!one(letter(1.15, &[])) && one(letter(1.4, &[])));
    assert!(!one(letter(1.4, &[("auto_fill_outline", "false")])));
    // Under a person's shape that covers more than half of its edge there is none, and under less there is.
    let over = |to: f64| fill("over", &[&rect((-2.0, -2.0), (9.5, to))], &BLUE, &[]);
    let hidden = |to: f64| runs(vec![letter(1.4, &[]), over(to)]).0[0].1;
    assert!(hidden(4.0) && !hidden(9.0));
}

#[test]
fn req_auto_272_an_area_of_several_parts_runs_round_each_after_its_rows() {
    let parts = |second: Vec<Pt>| outlined(fill("two", &[&rect((0.0, 0.0), (10.0, 10.0)), &second], &RED, &[]));
    let (fills, sewn) = runs(vec![parts(rect((12.0, 0.0), (22.0, 10.0)))]);
    assert_eq!((fills, sewn), (vec![("two".to_string(), true)], 1));
    // One part keeps its outline as an element of its own, straight after it.
    let (fills, sewn) = runs(vec![outlined(fill("one", &[&rect((0.0, 0.0), (10.0, 10.0))], &RED, &[]))]);
    assert_eq!((fills, sewn), (vec![("one".to_string(), false)], 2));
    // Under a person's shape that hides more than half of the edge there is none.
    assert!(!runs(vec![parts(rect((-20.0, 0.0), (-2.0, 10.0))), fill("over", &[&rect((8.0, -5.0), (30.0, 30.0))], &BLUE, &[])]).0[0].1);
}

#[test]
fn diag_sc_w0107_an_old_pull_compensation_is_named_with_its_new_name() {
    let (_, said) = made(vec![outlined(fill("red", &[&rect((0.0, 0.0), (20.0, 20.0))], &RED, &[(OLD, "0.5")]))]);
    let said: Vec<String> = said.iter().filter(|said| said.code == Code::ParamRenamed).map(ToString::to_string).collect();
    assert_eq!(said, ["warning SC-W0107: `auto_pull_compensation_mm` is now `auto_extra_width_mm`: its 0.5 mm sew as an extra width of 0.2 mm."]);
}

#[test]
fn req_auto_273_a_saved_pull_compensation_is_read_as_the_extra_width_it_comes_to() {
    let square = |params: &[(&str, &str)]| {
        let (elements, said) = made(vec![outlined(fill("red", &[&rect((0.0, 0.0), (20.0, 20.0))], &RED, params))]);
        let said: Vec<String> = said.iter().filter(|said| said.code == Code::ParamRenamed).map(ToString::to_string).collect();
        (area(&elements, "red")[0], said)
    };
    // 0.4 mm, its default, is the default.
    let told = |old: &str, new: &str| {
        vec![format!("warning SC-W0107: `auto_pull_compensation_mm` is now `auto_extra_width_mm`: its {old} mm sew as an extra width of {new} mm.")]
    };
    assert_eq!(square(&[(OLD, "0.4")]), (0.1, told("0.4", "0.1")));
    assert_eq!(square(&[(OLD, "0.6")]), (-0.1, told("0.6", "0.3")));
    // Less than the least is the least.
    assert_eq!(square(&[(OLD, "0")]), (0.2, told("0", "0")));
    // Beside the new one it says nothing.
    assert_eq!(square(&[(OLD, "0.6"), (EXTRA_WIDTH, "0.1")]), (0.1, Vec::new()));
}

/// How wide the thread `colour` shows on top across `(x, y)`, in tenths of a millimetre, of `elements` planned, and in which block
/// of the plan it sews.
fn shows(elements: Vec<Element>, colour: Rgb, (x, y): Pt) -> (usize, usize) {
    let plan = planned(unbased(elements)).plan.unwrap();
    // Each thread painted 0.4 mm wide on cells of 0.1 mm of the row at `y`, the later over the earlier.
    let mut row = [None; 40];
    for stitch in plan.sewn_stitches() {
        let steps = (stitch.from.distance(stitch.to) * 20.0).ceil().max(1.0);
        let mut k = 0.0;
        while k <= steps {
            let at = stitch.from.lerp(stitch.to, k / steps);
            for (place, cell) in (0_u32..).zip(row.iter_mut()) {
                let across = x - 2.0 + (f64::from(place) + 0.5) / 10.0 - at.x();
                if stitchcraft_core::math::hypot(across, y - at.y()) <= 0.2 {
                    *cell = Some((stitch.block, plan.blocks[stitch.block].thread.color));
                }
            }
            k += 1.0;
        }
    }
    let block = row.iter().flatten().filter(|(_, is)| *is == colour).map(|(block, _)| *block).max().unwrap_or(usize::MAX);
    (row.iter().flatten().filter(|(_, is)| *is == colour).count(), block)
}

#[test]
fn req_auto_283_a_thin_line_between_two_areas_sewn_after_it_shows() {
    // A black field with a red square on it sews its thread first. A line of the same black, 0.4 mm wide, parts a red area from a
    // blue one below.
    let sewn = [
        outlined(fill("field", &[&rect((0.0, 0.0), (40.0, 20.0))], &BLACK, &[])),
        outlined(fill("square", &[&rect((10.0, 5.0), (30.0, 15.0))], &RED, &[])),
        outlined(fill("line", &[&rect((20.0, 24.0), (20.4, 54.0))], &BLACK, &[])),
        outlined(fill("left", &[&rect((0.0, 24.0), (20.0, 54.0))], &RED, &[])),
        outlined(fill("right", &[&rect((20.4, 24.0), (40.0, 54.0))], &BLUE, &[])),
    ];
    let found = [30.0, 35.2, 40.4, 45.6].map(|y| shows(sewn.to_vec(), BLACK.color, (20.2, y)));
    // It shows as wide as sewn last: its needles lie on its edges, and half a thread past each.
    assert_eq!(found, [(8, 0); 4]);
}
