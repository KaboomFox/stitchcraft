//! A drawing's lines sewn clean (`auto_clean_lines`), in whole designs: a line is cut where other shapes hide it
//! (`REQ-AUTO-258`), a fill is cut away under the lines on it (`REQ-AUTO-260`), and a line is hardly widened for the pull
//! (`REQ-AUTO-261`). What shows of a line and a fill's own border are in `src/auto/neighbours/strokes/tests.rs`.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Point};
use stitchcraft_engine::PlanOutcome;
use stitchcraft_engine::auto::{digitized, expand};
use stitchcraft_engine::design::{Cap, Design, DesignSettings, Element, Path, Segment, Shape};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{StitchKind, Thread};
use stitchcraft_testkit::designs::{
    BLUE, GREEN, RED, along, capped, columns, fill, in_place, messages, outlined, plain, planned, polylines, widened,
};

const CLEAN: &str = "auto_clean_lines";
/// How wide the lines are.
const WIDE: f64 = 2.5;

/// The line `id` along `points`, without settings but `params`, with round ends.
fn line(id: &str, points: &[(f64, f64)], thread: &Thread, params: &[(&str, &str)]) -> Element {
    outlined(capped(widened(along(id, polylines(&[points]), thread, params), WIDE), Cap::Round))
}

/// The same line closed.
fn ring(id: &str, points: &[(f64, f64)], thread: &Thread) -> Element {
    let mut path: Path = polylines(&[points]);
    path.subpaths[0].closed = true;
    outlined(widened(along(id, path, thread, &[]), WIDE))
}

/// The corners of the box between 2 of them.
fn corners((x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> [(f64, f64); 4] {
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

/// The red square `ground` 40 mm a side from the origin, with `params`.
fn ground(params: &[(&str, &str)]) -> Element {
    outlined(fill("ground", &[&corners((0.0, 0.0), (40.0, 40.0))], &RED, params))
}

/// What digitizing makes of the element `id` among `elements`.
fn made(elements: Vec<Element>, id: &str) -> Element {
    let design = Design::new(plain(elements), DesignSettings::default()).unwrap();
    let (elements, _) = digitized(&design, &Budget::DEFAULT);
    elements.iter().find(|element| element.id.as_str() == id).unwrap_or_else(|| panic!("{id} isn't sewn")).clone()
}

/// Whether the fill `element` sews at (`x`, `y`): a ray to the right crosses its rings an odd number of times.
fn sews(element: &Element, (x, y): (f64, f64)) -> bool {
    let Shape::Fill { path, .. } = &element.shape else { panic!("{} is no fill", element.id) };
    let crossed = |(a, b): (Point, Point)| (a.y() > y) != (b.y() > y) && x < a.x() + (y - a.y()) / (b.y() - a.y()) * (b.x() - a.x());
    let rings = path.subpaths.iter().map(|ring| std::iter::once(ring.start).chain(ring.segments.iter().map(|s| s.end())).collect::<Vec<_>>());
    let count = |ring: Vec<Point>| ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)).filter(|&side| crossed(side)).count();
    rings.map(count).sum::<usize>() % 2 == 1
}

/// How far the ground sews in under a line that crosses it at x = 20, from the line's left edge, in tenths of a millimetre.
fn under(params: &[(&str, &str)], over: Element) -> u32 {
    let ground = made(vec![ground(params), over], "ground");
    let edge = 20.0 - WIDE / 2.0;
    (0..25).find(|&tenth| !sews(&ground, (edge + f64::from(tenth) / 10.0 + 0.05, 20.0))).unwrap_or(25)
}

/// A blue line across the ground.
fn across() -> Element {
    line("across", &[(20.0, -5.0), (20.0, 45.0)], &BLUE, &[])
}

#[test]
fn req_auto_260_a_fill_is_cut_away_under_a_line_drawn_on_it() {
    // It stays under the line's edge, and is whole under it with the setting off.
    assert_eq!((under(&[], across()), under(&[(CLEAN, "false")], across())), (6, 25));
    // By less where its overlap is less, and by its own overlap under columns, but not by its pull compensation.
    assert_eq!(under(&[("auto_pull_compensation_mm", "0.2")], across()), 6);
    assert_eq!(under(&[("auto_overlap_mm", "0.3")], across()), 3);
    assert_eq!(under(&[("auto_column_overlap_mm", "1")], across()), 10);
    // A column that a person set is theirs: the fill stays whole under it. So it does under a line that runs.
    let own =
        Element { automatic: false, ..widened(along("own", polylines(&[&[(20.0, -5.0), (20.0, 45.0)]]), &BLUE, &[("satin_column", "true")]), WIDE) };
    assert_eq!(under(&[], own), 25);
    assert_eq!(under(&[], widened(across(), 0.8)), 25);
}

#[test]
fn req_auto_260_a_fill_reaches_no_farther_under_the_line_round_it() {
    // An outline round the ground's edge, whose middle the ground is drawn to: the ground stops short of that middle.
    let square = corners((0.0, 0.0), (40.0, 40.0));
    let inner = made(vec![ground(&[]), ring("outline", &square, &BLUE)], "ground");
    let inside = |by: f64| sews(&inner, (by, 20.0));
    assert!(!inside(0.0) && !inside(WIDE / 2.0 - 0.7) && inside(WIDE / 2.0 - 0.5));
    // A line beside the ground, which touches it, is reached under as far.
    let beside = line("beside", &[(40.0 + WIDE / 2.0, 0.0), (40.0 + WIDE / 2.0, 40.0)], &BLUE, &[]);
    let reaching = made(vec![ground(&[]), beside], "ground");
    assert!(sews(&reaching, (40.5, 20.0)) && !sews(&reaching, (40.7, 20.0)));
}

#[test]
fn req_auto_260_a_frame_goes_by_its_own_rule() {
    // The same square ring as a line and as an area with a hole, which sews as a frame. The ground is taken once under the
    // line, and keeps its overlap under a frame that touches no other.
    let (out, mut hole) = (corners((8.75, 8.75), (31.25, 31.25)), corners((11.25, 11.25), (28.75, 28.75)));
    hole.reverse();
    // A square far from it, so that the ground isn't the picture's background.
    let far = || outlined(fill("far", &[&corners((60.0, 0.0), (70.0, 10.0))], &GREEN, &[]));
    let drawn = made(vec![ground(&[]), far(), ring("ring", &corners((10.0, 10.0), (30.0, 30.0)), &BLUE)], "ground");
    let traced = made(vec![ground(&[]), far(), outlined(fill("ring", &[&out, &hole], &BLUE, &[]))], "ground");
    // From the ring's outer edge in, and from its inner edge out.
    for at in [8.75 + 0.7, 11.25 - 0.7] {
        assert!(!sews(&drawn, (at, 20.0)) && sews(&traced, (at, 20.0)), "{at}");
    }
    for at in [8.75 + 0.3, 11.25 - 0.3] {
        assert!(sews(&drawn, (at, 20.0)) && sews(&traced, (at, 20.0)), "{at}");
    }
}

#[test]
fn req_auto_260_a_fill_under_a_line_and_a_column_of_a_part_keeps_each_its_own() {
    // A bar sewn as a satin column of its shape and a line cross the ground: it lies its overlap under the one and less under
    // the other.
    let bar = columns(fill("bar", &[&corners((8.0, -5.0), (12.0, 45.0))], &GREEN, &[]));
    let ground = made(vec![ground(&[]), bar, across()], "ground");
    let line = 20.0 - WIDE / 2.0;
    assert!(sews(&ground, (8.9, 20.0)) && !sews(&ground, (9.1, 20.0)));
    assert!(sews(&ground, (line + 0.5, 20.0)) && !sews(&ground, (line + 0.7, 20.0)));
}

#[test]
fn req_auto_261_a_line_is_hardly_widened_for_the_pull() {
    let pull = |element: Element| -> f64 {
        let id = element.id.to_string();
        made(vec![element], &id).params.get("pull_compensation_mm").unwrap().parse().unwrap()
    };
    let wide = |width: f64, params: &[(&str, &str)]| pull(widened(line("line", &[(0.0, 0.0), (30.0, 0.0)], &BLUE, params), width));
    // As wide lines as narrow ones, but a narrow one no more than its own share, nor any more than its rules ask.
    assert!(wide(2.5, &[]) == wide(6.0, &[]) && wide(1.2, &[]) < wide(2.5, &[]));
    assert_eq!(wide(1.2, &[]), wide(1.2, &[(CLEAN, "false")]));
    assert!(wide(2.5, &[]) < wide(2.5, &[(CLEAN, "false")]));
    assert_eq!(wide(2.5, &[("auto_pull_compensation_mm", "0.12")]), 0.12);
    // Its corners' columns too.
    let bent = |params: &[(&str, &str)]| pull(line("bent", &[(0.0, 0.0), (30.0, 0.0), (30.0, 30.0)], &BLUE, params));
    assert_eq!(bent(&[]), wide(2.5, &[]));
    // A frame of a traced picture isn't drawn as a line, and keeps its share.
    let mut hole = corners((2.5, 2.5), (27.5, 27.5));
    hole.reverse();
    let frame = outlined(fill("frame", &[&corners((0.0, 0.0), (30.0, 30.0)), &hole], &BLUE, &[]));
    assert_eq!(pull(frame), wide(2.5, &[(CLEAN, "false")]));
}

#[test]
fn req_auto_258_an_end_that_was_cut_sews_no_cap() {
    let patch = |at: f64| outlined(fill("patch", &[&corners((at, -5.0), (at + 40.0, 5.0))], &GREEN, &[]));
    let ends = |at: f64| -> [f64; 2] {
        let column = made(vec![line("line", &[(0.0, 0.0), (30.0, 0.0)], &BLUE, &[]), patch(at)], "line");
        let subpath = &column.shape.path().subpaths[0];
        [subpath.start.x(), subpath.segments.last().map(|s: &Segment| s.end().x()).unwrap()]
    };
    // The drawn end reaches as far as its cap, and the cut one ends under the patch.
    let [from, to] = ends(20.0);
    assert!(from == -WIDE / 2.0 && to > 20.0 && to < 21.0, "{from} {to}");
    let [from, to] = ends(-30.0);
    assert!(from < 10.0 && from > 9.0 && to == 30.0 + WIDE / 2.0, "{from} {to}");
}

/// A drawing with each fault that the rule cures: a hidden line, a fill's own border under its outline, a line on a line of
/// its colour and one that goes back over itself.
fn drawing(params: &[(&str, &str)]) -> Vec<Element> {
    let square = corners((0.0, 0.0), (20.0, 20.0));
    let mut elements = vec![
        line("hidden", &[(5.0, 10.0), (15.0, 10.0)], &BLUE, &[]),
        outlined(fill("sign", &[&square], &RED, &[])),
        ring("border", &square, &RED),
        ring("outline", &square, &BLUE),
        line("shelf", &[(20.0, 10.0), (40.0, 10.0)], &BLUE, &[]),
        line("fold", &[(40.0, 30.0), (40.0, 10.0), (40.0, 30.0)], &BLUE, &[]),
    ];
    for element in &mut elements {
        for (key, value) in params {
            element.params.set(*key, *value);
        }
    }
    elements
}

#[test]
fn req_auto_258_a_drawing_sews_no_line_under_another() {
    let plan = |params: &[(&str, &str)]| planned(drawing(params));
    let (clean, whole) = (plan(&[]), plan(&[(CLEAN, "false")]));
    let sewn = |outcome: &PlanOutcome| outcome.plan.as_ref().unwrap().elements.iter().map(ToString::to_string).collect::<Vec<_>>();
    let has = |outcome: &PlanOutcome, id: &str| sewn(outcome).iter().any(|sewn| sewn == id);
    assert!(!has(&clean, "hidden") && !has(&clean, "border") && has(&whole, "hidden") && has(&whole, "border"), "{:?}", sewn(&clean));
    // Planning then takes no thread out of the columns on top.
    let taken = |outcome: &PlanOutcome| outcome.diagnostics.iter().any(|said| said.message.contains("satin columns' top"));
    assert!(!taken(&clean) && taken(&whole), "{:?}", messages(&whole));
    let counted =
        |outcome: &PlanOutcome| outcome.diagnostics.iter().any(|said| said.code == Code::AutoLayers && said.message.contains("2 lines sew only"));
    assert!(counted(&clean) && !counted(&whole), "{:?}", messages(&clean));
}

#[test]
fn req_auto_258_an_expanded_drawing_sews_the_same() {
    let design = Design::new(drawing(&[]), DesignSettings::default()).unwrap();
    let (expanded, _) = expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    // To what rounding the border's outline leaves: the expanded design has it as a path.
    let sewn = |design: &Design| -> Vec<(String, String, StitchKind)> {
        let micrometres = |mm: f64| ((mm * 1000.0).round() + 0.0).to_string();
        in_place(design).plan.unwrap().stitches().map(|stitch| (micrometres(stitch.at.x()), micrometres(stitch.at.y()), stitch.kind)).collect()
    };
    assert_eq!(sewn(&expanded), sewn(&design));
}
