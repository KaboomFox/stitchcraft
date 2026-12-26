//! Frames sewn as satin (`REQ-AUTO-250` to `REQ-AUTO-252`, M13.121): which rings of a picture are frames, the column each
//! sews as, how it lies beside its neighbours, and what leaves a ring its rows. And how far the ground reaches under them
//! (`REQ-AUTO-254`, M13.125). The cases draw their shapes in code, in
//! millimetres, each a rectangle with a hole unless it says otherwise.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Point};
use stitchcraft_engine::auto::{AutoParams, digitized, expand};
use stitchcraft_engine::design::mark::Mark;
use stitchcraft_engine::design::{Design, DesignSettings, Element, Segment, Shape};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Role, SewnStitch, Thread};
use stitchcraft_testkit::designs::{BLUE, GREEN, RED, fill, in_place, in_rows, messages, planned, polylines};

/// The switch.
const FRAMES: &str = "auto_satin_frames";

/// The corners of a rectangle at (`x`, `y`), `w` wide and `h` high.
fn rect((x, y): (f64, f64), (w, h): (f64, f64)) -> [(f64, f64); 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

/// The corners of the rectangle of [`rect`], `by` inside it all round.
fn inside((x, y): (f64, f64), (w, h): (f64, f64), by: f64) -> [(f64, f64); 4] {
    rect((x + by, y + by), (w - 2.0 * by, h - 2.0 * by))
}

/// `points` the other way round, as a hole runs in a fill by the nonzero rule.
fn hole(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    points.iter().rev().copied().collect()
}

/// The frame `id` round the rectangle at `at` of the size `size`, `width` wide inwards.
fn frame(id: &str, at: (f64, f64), size: (f64, f64), width: f64, thread: &Thread, params: &[(&str, &str)]) -> Element {
    in_rows(fill(id, &[&rect(at, size), &hole(&inside(at, size, width))], thread, params))
}

/// A rectangle of one colour.
fn block(id: &str, at: (f64, f64), size: (f64, f64), thread: &Thread) -> Element {
    in_rows(fill(id, &[&rect(at, size)], thread, &[]))
}

/// What digitizing makes of `elements`, the base layer left out, and what it says, with `budget`. The lowest shape sews
/// though it goes round all the others, as a picture's background does.
fn made_with(mut elements: Vec<Element>, guides: Vec<Mark>, budget: &Budget) -> (Vec<Element>, Vec<Diagnostic>) {
    elements[0].params.set("auto_ignore_background", "false");
    let mut design = Design::new(elements, DesignSettings::default()).unwrap();
    design.guides = guides;
    let (elements, said) = digitized(&design, budget);
    (elements.iter().filter(|element| !element.id.as_str().starts_with("stitchcraft:")).cloned().collect(), said)
}

fn made(elements: Vec<Element>) -> (Vec<Element>, Vec<Diagnostic>) {
    made_with(elements, Vec::new(), &Budget::DEFAULT)
}

/// The messages of the code `code` in `said`, each after its shape's id.
fn of(said: &[Diagnostic], code: Code) -> Vec<String> {
    let id = |said: &Diagnostic| said.element.as_ref().map_or("design", |id| id.as_str()).to_string();
    said.iter().filter(|said| said.code == code).map(|said| format!("{}: {}", id(said), said.message)).collect()
}

/// The ids of `elements` that are satin columns, in the order they sew.
fn columns(elements: &[Element]) -> Vec<&str> {
    let satin = |element: &&Element| matches!(element.shape, Shape::Stroke { .. }) && element.params.get("satin_column") == Some("true");
    elements.iter().filter(satin).map(|element| element.id.as_str()).collect()
}

/// Whether the one frame `element` sews as satin: a column alone, or rows alone.
fn satin(element: Element) -> bool {
    let (elements, said) = made(vec![element]);
    assert!(elements.len() == 1 && of(&said, Code::AutoFrameRows).is_empty(), "{said:?}");
    columns(&elements).len() == 1
}

/// The box round the column `element`'s rails and rungs, as its least and its greatest x and y.
fn line_box(element: &Element) -> [f64; 4] {
    let Shape::Stroke { path, .. } = &element.shape else { panic!("{} is no line", element.id) };
    let points = path.subpaths.iter().flat_map(|subpath| {
        let ends = subpath.segments.iter().map(|segment| if let Segment::Line(to) = segment { *to } else { panic!("a curve") });
        std::iter::once(subpath.start).chain(ends)
    });
    points.fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[a, b, c, d], q| {
        [a.min(q.x()), b.min(q.y()), c.max(q.x()), d.max(q.y())]
    })
}

/// How far the column `id` among `elements` sews past each of its rails, in millimetres to the micrometre, the least first.
fn reaches(elements: &[Element], id: &str) -> [f64; 2] {
    let column = elements.iter().find(|element| element.id.as_str() == id).unwrap();
    let each: Vec<f64> = column.params.get("pull_compensation_mm").unwrap().split_whitespace().map(|each| each.parse().unwrap()).collect();
    let [one, other] = [each[0], each[each.len() - 1]].map(|each| (each * 1000.0).round() / 1000.0);
    [one.min(other), one.max(other)]
}

#[test]
fn req_auto_250_a_frame_sews_as_one_column_along_its_middle() {
    let (elements, said) = made(vec![frame("edge", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[])]);
    assert_eq!((elements.len(), columns(&elements)), (1, vec!["edge"]));
    let Shape::Stroke { path, width, .. } = &elements[0].shape else { panic!() };
    // Its 2 rails, and the rungs of its corners, which cross them by a hair.
    assert!(path.subpaths.len() > 6 && width.get() == 3.0, "{}", path.subpaths.len());
    for (found, drawn) in line_box(&elements[0]).into_iter().zip([0.0, 0.0, 60.0, 40.0]) {
        assert!((found - drawn).abs() < 0.05, "{found} {drawn}");
    }
    // Its corners are mitred, as a drawn line's are.
    assert_eq!(elements[0].params.get("mitred_corners"), Some("sharp"));
    assert_eq!(of(&said, Code::AutoRule), ["edge: This shape sews by the rule frame (3 mm wide)."]);
    assert!(of(&said, Code::AutoDigitized)[0].contains("satin column"), "{said:?}");
    // Its stitches lie across it, and none leans or is long.
    let outcome = planned(vec![frame("edge", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[])]);
    assert!(!messages(&outcome).iter().any(|said| said.contains("SC-W0208") || said.contains("SC-W0209")), "{:?}", messages(&outcome));
}

#[test]
fn req_auto_250_a_frame_has_a_room_inside_and_a_width_between_bounds() {
    let alone = |size: (f64, f64), width: f64| satin(frame("edge", (0.0, 0.0), size, width, &RED, &[]));
    // The room inside is 15 mm across its smaller side, or a micrometre too small.
    assert!(alone((40.0, 21.0), 3.0) && alone((21.0, 40.0), 3.0));
    assert!(!alone((40.0, 20.998), 3.0) && !alone((20.998, 40.0), 3.0));
    // The width, from 0.8 to 5.5 mm.
    assert!(alone((60.0, 40.0), 0.8) && alone((60.0, 40.0), 5.5));
    assert!(!alone((60.0, 40.0), 0.798) && !alone((60.0, 40.0), 5.502));
    // The narrowest is a column a thousandth wider than the narrowest satin column, 1 mm.
    let (elements, _) = made(vec![frame("edge", (0.0, 0.0), (60.0, 40.0), 0.8, &RED, &[])]);
    let Shape::Stroke { width, .. } = &elements[0].shape else { panic!() };
    assert_eq!(width.get(), 1.001);
}

#[test]
fn req_auto_250_a_frame_is_about_as_wide_all_along_and_has_one_hole() {
    let outer = rect((0.0, 0.0), (60.0, 40.0));
    let ring = |inner: &[(f64, f64)]| satin(in_rows(fill("edge", &[&outer, &hole(inner)], &RED, &[])));
    // Rounded corners inside, and a side a little wider than the others.
    assert!(ring(&[(3.0, 7.0), (4.2, 4.2), (7.0, 3.0), (57.0, 3.0), (57.0, 37.0), (3.0, 37.0)]));
    assert!(ring(&rect((3.0, 3.0), (54.0, 33.8))));
    // The top 3 times as wide as the sides: a ground with a window in it.
    assert!(!ring(&rect((3.0, 9.0), (54.0, 28.0))));
    // 2 windows.
    let windows = [&outer[..], &hole(&rect((3.0, 3.0), (26.0, 34.0))), &hole(&rect((31.0, 3.0), (26.0, 34.0)))];
    let (elements, _) = made(vec![in_rows(fill("edge", &windows, &RED, &[]))]);
    assert!(!elements.is_empty() && columns(&elements).is_empty());
}

#[test]
fn req_auto_250_the_other_parts_of_a_shape_sew_before_its_frames() {
    let (at, size) = ((0.0, 0.0), (60.0, 40.0));
    let (dot, second) = (rect((20.0, 15.0), (12.0, 10.0)), (80.0, 0.0));
    let holes = [hole(&inside(at, size, 3.0)), hole(&inside(second, size, 2.0))];
    let rings = [&rect(at, size)[..], &holes[0], &dot, &rect(second, size), &holes[1]];
    let shape = |params: &[(&str, &str)]| in_rows(fill("edge", &rings, &RED, params));
    let (elements, said) = made(vec![shape(&[("trim_after", "true")])]);
    let ids: Vec<&str> = elements.iter().map(|element| element.id.as_str()).collect();
    assert_eq!((ids, columns(&elements)), (vec!["edge", "edge#2", "edge#3"], vec!["edge#2", "edge#3"]));
    let rules = of(&said, Code::AutoRule);
    assert_eq!(rules.len(), 1, "{rules:?}");
    assert!(rules[0].starts_with("edge: This shape's 3 parts sew by these rules, part 1: ") && rules[0].ends_with("(2 mm wide)."), "{rules:?}");
    assert!(rules[0].contains("part 2: frame (3 mm wide), part 3: frame"), "{rules:?}");
    // The trim comes after the whole shape.
    let trims: Vec<_> = elements.iter().map(|element| element.params.get("trim_after")).collect();
    assert_eq!(trims, [None, None, Some("true")]);
}

#[test]
fn req_auto_250_a_shape_with_settings_of_its_own_has_no_frames() {
    let with = |params: &[(&str, &str)]| {
        let (elements, said) = made(vec![frame("edge", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, params)]);
        assert!(!elements.is_empty() && of(&said, Code::AutoFrameRows).is_empty());
        elements
    };
    // Off, it sews as rows.
    assert!(columns(&with(&[(FRAMES, "false")])).is_empty());
    // So it does where a person names the stitch, and with its narrow parts as columns the switch changes nothing.
    assert_eq!(with(&[("auto_stitch", "fill")])[0].shape, with(&[("auto_stitch", "fill"), (FRAMES, "false")])[0].shape);
    let [on, off] = ["true", "false"].map(|frames| with(&[("auto_narrow_rows", "false"), (FRAMES, frames)]));
    assert_eq!(on.iter().map(|element| &element.shape).collect::<Vec<_>>(), off.iter().map(|element| &element.shape).collect::<Vec<_>>());
    // A guide across a side tells its rows where to go.
    let mark = |points: &[(f64, f64)]| Mark { id: ElementId::new("along").unwrap(), shape: Shape::stroke(polylines(&[points])) };
    let guided = |points: &[(f64, f64)]| {
        columns(&made_with(vec![frame("edge", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[])], vec![mark(points)], &Budget::DEFAULT).0).len()
    };
    assert_eq!((guided(&[(20.0, -1.0), (30.0, 4.0)]), guided(&[(20.0, 10.0), (30.0, 14.0)])), (0, 1));
}

#[test]
fn req_auto_250_an_expanded_design_plans_the_same_stitches() {
    let elements = vec![frame("edge", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[]), frame("line", (3.0, 3.0), (54.0, 34.0), 2.0, &BLUE, &[])];
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let expanded = expand(&design, REFERENCE, &Budget::DEFAULT).unwrap().0;
    // Where each stitch ends, in micrometres.
    let at = |to: Point| format!("{:.3} {:.3}", to.x(), to.y());
    let stitches = |design: &Design| in_place(design).plan.unwrap().sewn_stitches().into_iter().map(|stitch| at(stitch.to)).collect::<Vec<_>>();
    assert_eq!(stitches(&design), stitches(&expanded));
}

#[test]
fn req_auto_251_a_frame_reaches_under_the_frame_beside_it_as_far_as_its_corners_lie_past_its_column() {
    // 2 frames, one round the other, in the order red, blue. Square, the red reaches `auto_column_reach_mm` under it.
    let pair = |edge: &[(f64, f64)], params: &[(&str, &str)]| {
        let red = in_rows(fill("red", &[&rect((0.0, 0.0), (60.0, 40.0)), &hole(edge)], &RED, params));
        let blue = in_rows(fill("blue", &[edge, &hole(&inside((3.0, 3.0), (54.0, 34.0), 3.0))], &BLUE, &[]));
        let (elements, _) = made(vec![red, blue]);
        assert_eq!(columns(&elements), ["red", "blue"]);
        reaches(&elements, "red")
    };
    // Its other rail keeps the pull compensation of a column 3 mm wide.
    assert_eq!(pair(&rect((3.0, 3.0), (54.0, 34.0)), &[]), [0.3, 0.4]);
    // Cut across its inner corners, whose middles lie `cut`/√2 past the column's edge there.
    let cut = |by: f64| {
        let [l, t, r, b] = [3.0, 3.0, 57.0, 37.0];
        [(l + by, t), (r - by, t), (r, t + by), (r, b - by), (r - by, b), (l + by, b), (l, b - by), (l, t + by)]
    };
    let [own, past] = pair(&cut(1.0), &[]);
    assert!((own - 0.3).abs() < 0.01 && past > 0.5 && past < 1.0, "{own} {past}");
    // It reaches no farther than the overlap.
    assert_eq!(pair(&cut(4.0), &[])[1], 1.0);
    assert_eq!(pair(&cut(2.0), &[("auto_overlap_mm", "0.6")])[1], 0.6);
}

#[test]
fn req_auto_251_a_frame_reaches_under_shapes_along_most_of_a_rail_alone() {
    // A blue band 2 mm wide along the frame's inner rail, which is 176 mm long: along the top, down both sides, and
    // along `foot` millimetres of the foot from the left.
    let beside = |foot: f64| {
        let [l, t, r, b, x] = [2.8, 2.8, 57.2, 37.2, 3.0 + foot];
        let around = [(l, t), (r, t), (r, b), (r - 2.0, b), (r - 2.0, t + 2.0), (l + 2.0, t + 2.0), (l + 2.0, b - 2.0), (x, b - 2.0), (x, b), (l, b)];
        // A person's own fill drawn over the frame's edge by 0.2 mm, so it sews after it.
        let blue = fill("blue", &[&around], &BLUE, &[]);
        let (elements, _) = made(vec![frame("red", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[]), blue]);
        assert_eq!((elements[0].id.as_str(), columns(&elements)), ("red", vec!["red"]));
        reaches(&elements, "red")
    };
    // The rail as it is sewn runs into the mitred corners, so it is some 195 mm long, and 75 % of it is 146. The 3 sides
    // are 122 mm, more than the half of it that another column goes by.
    assert_eq!(beside(16.0), [0.3, 0.3]);
    assert_eq!(beside(30.0), [0.3, 1.0]);
}

#[test]
fn req_auto_251_a_thin_line_sews_after_the_frame_it_touches() {
    // A blue block in the middle, the largest area, so blue sews first but where the line has to follow the frame.
    let order = |width: f64, gap: f64| {
        let line = frame("line", (3.0 + gap, 3.0 + gap), (54.0 - 2.0 * gap, 34.0 - 2.0 * gap), width, &BLUE, &[]);
        let shapes = vec![line, block("block", (15.0, 8.0), (30.0, 24.0), &BLUE), frame("edge", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[])];
        made(shapes).0.iter().map(|element| element.id.as_str().to_string()).collect::<Vec<_>>()
    };
    assert_eq!(order(0.5, 0.0)[0], "edge");
    // One apart from it sews in its own turn, and so does a wider one.
    assert_eq!(order(0.5, 1.0)[2], "edge");
    assert_eq!(order(1.5, 0.0)[2], "edge");
}

#[test]
fn diag_sc_i0932_scraps_along_a_frame_leave_it_its_rows() {
    // The edges of the red frame are 376 mm long, and 5 % of that is 18.8 mm.
    let lined = |long: f64, thick: f64, thread: &Thread| {
        let scrap = block("scrap", (10.0, 3.0), (long, thick), thread);
        let (elements, said) = made(vec![frame("edge", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[]), scrap]);
        (columns(&elements).contains(&"edge"), of(&said, Code::AutoFrameRows))
    };
    let why = "edge: This frame, 3 mm wide, sews as rows and not as a satin column: thin scraps of other threads lie along it and would stand on the satin.";
    assert_eq!(lined(20.0, 0.4, &BLUE), (false, vec![why.to_string()]));
    assert_eq!(lined(18.8, 0.4, &BLUE), (true, vec![]));
    // A frame that so short a line touches doesn't reach under it.
    let scrap = block("scrap", (10.0, 3.0), (18.0, 0.4), &BLUE);
    let (elements, _) = made(vec![frame("edge", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[]), scrap]);
    assert_eq!(reaches(&elements, "edge"), [0.3, 0.3]);
    // A thicker one is a shape of the picture, and one in the frame's own thread doesn't stand out.
    assert_eq!(lined(20.0, 1.0, &BLUE), (true, vec![]));
    assert_eq!(lined(20.0, 0.4, &RED), (true, vec![]));
    // A thin line drawn round the whole room is no scrap.
    let line = frame("line", (3.0, 3.0), (54.0, 34.0), 0.4, &BLUE, &[]);
    let (elements, said) = made(vec![frame("edge", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[]), line]);
    assert!(columns(&elements).contains(&"edge") && of(&said, Code::AutoFrameRows).is_empty(), "{said:?}");
}

#[test]
fn req_auto_252_a_frame_keeps_its_rows_beside_one_that_does() {
    // Scraps line the red frame, and the blue one lies in its hole.
    let scene = |blue: f64| {
        let scrap = block("scrap", (10.0, -0.4), (40.0, 0.4), &GREEN);
        let blue = frame("blue", (3.0 + blue, 3.0 + blue), (54.0 - 2.0 * blue, 34.0 - 2.0 * blue), 3.0, &BLUE, &[]);
        let (elements, said) = made(vec![frame("red", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[]), blue, scrap]);
        let said = of(&said, Code::AutoFrameRows);
        (columns(&elements).into_iter().map(str::to_string).collect::<Vec<_>>(), said)
    };
    let (columns, said) = scene(0.0);
    assert_eq!((columns.len(), said.len()), (0, 2), "{said:?}");
    assert!(said[0].starts_with("red: ") && said[1].starts_with("blue: ") && said[1].contains("a frame it touches keeps its rows"), "{said:?}");
    // With 2 mm of cloth between them it is a frame of its own.
    let (columns, said) = scene(2.0);
    assert_eq!((columns, said.len()), (vec!["blue".to_string()], 1), "{said:?}");
}

/// How far the ground reaches under the red frame, `width` wide round 60 by 40 mm, to the micrometre: a green block that
/// fills the left half of its room and lies under it there, with the settings `params`, and `others` drawn on both. Were the
/// room filled whole, a shape round the frame would sew whole under them all, without its window.
fn under_frame(width: f64, others: Vec<Element>, params: &[(&str, &str)]) -> f64 {
    let ground = in_rows(fill("ground", &[&rect((0.0, 0.0), (30.0, 40.0))], &GREEN, params));
    let mut shapes = vec![ground, frame("red", (0.0, 0.0), (60.0, 40.0), width, &RED, &[])];
    shapes.extend(others);
    let (elements, _) = made(shapes);
    assert!(columns(&elements).contains(&"red"), "{elements:?}");
    let Shape::Fill { path, .. } = &elements.iter().find(|element| element.id.as_str() == "ground").unwrap().shape else { panic!() };
    // The left side of the ground's box, which lies under the red frame alone.
    let left = path.points().map(|point| point.x()).fold(f64::INFINITY, f64::min);
    ((width - left) * 1000.0).round() / 1000.0
}

/// The settings that say how far an area reaches under what is sewn after it, and how far its rows pull in.
fn reach_and_pull() -> [f64; 2] {
    let set = AutoParams::from_set(&ParamSet::default()).unwrap().params;
    [set.auto_overlap_mm.get(), set.auto_pull_compensation_mm.get()]
}

#[test]
fn req_auto_254_the_ground_stops_short_under_a_frame_that_touches_another_ring() {
    let [overlap, pull] = reach_and_pull();
    assert!(pull < overlap);
    // Alone, the frame has the whole overlap under it.
    assert_eq!(under_frame(3.0, vec![], &[]), overlap);
    // With another frame round it, or a line too thin for one, the ground reaches no farther than its rows pull in.
    let round = |width: f64| frame("round", (-width, -width), (60.0 + 2.0 * width, 40.0 + 2.0 * width), width, &BLUE, &[]);
    assert_eq!([2.0, 0.5].map(|width| under_frame(3.0, vec![round(width)], &[])), [pull; 2]);
    // How far that is, is the ground's own pull compensation, and never more than its overlap.
    let set = |set: &[(&str, &str)]| under_frame(3.0, vec![round(2.0)], set);
    assert_eq!(set(&[("auto_pull_compensation_mm", "0.6")]), 0.6);
    assert_eq!(set(&[("auto_pull_compensation_mm", "0.6"), ("auto_overlap_mm", "0.5")]), 0.5);
}

#[test]
fn req_auto_254_a_frame_that_touches_no_other_ring_keeps_the_whole_overlap() {
    let [overlap, _] = reach_and_pull();
    // One a millimetre wide, so that it fills its own hole to a millimetre.
    assert_eq!(under_frame(1.0, vec![], &[]), overlap);
    // Another frame 2 mm away from it, on the cloth.
    let far = frame("far", (-5.0, -5.0), (70.0, 50.0), 3.0, &BLUE, &[]);
    assert_eq!(under_frame(3.0, vec![far], &[]), overlap);
    // In the window of a picture's ground, which is no ring: it is wider than a frame.
    let window = in_rows(fill("window", &[&rect((-20.0, -20.0), (100.0, 80.0)), &hole(&rect((0.0, 0.0), (60.0, 40.0)))], &BLUE, &[]));
    assert_eq!(under_frame(3.0, vec![window], &[]), overlap);
}

#[test]
fn req_auto_254_a_persons_own_overlap_under_a_column_wins() {
    let round = || vec![frame("round", (-2.0, -2.0), (64.0, 44.0), 2.0, &BLUE, &[])];
    // Set, it holds under every frame, more than the pull compensation or less.
    for (own, reach) in [("0.8", 0.8), ("0.2", 0.2)] {
        let set = [("auto_column_overlap_mm", own)];
        assert_eq!([under_frame(3.0, round(), &set), under_frame(3.0, vec![], &set)], [reach; 2], "{own}");
    }
}

#[test]
fn req_auto_254_the_frames_of_one_shape_go_together() {
    let [overlap, pull] = reach_and_pull();
    // A second frame of the red shape's, on the cloth beside it, and a line round the one or the other.
    let reach = |line: Option<f64>| {
        let (one, two, size) = ((0.0, 0.0), (80.0, 0.0), (60.0, 40.0));
        let holes = [one, two].map(|at| hole(&inside(at, size, 3.0)));
        let red = in_rows(fill("red", &[&rect(one, size), &holes[0], &rect(two, size), &holes[1]], &RED, &[]));
        let mut shapes = vec![in_rows(fill("ground", &[&rect(one, size)], &GREEN, &[])), red];
        shapes.extend(line.map(|x| frame("line", (x - 0.5, -0.5), (61.0, 41.0), 0.5, &BLUE, &[])));
        let (elements, _) = made(shapes);
        let Shape::Fill { path, .. } = &elements.iter().find(|element| element.id.as_str() == "ground").unwrap().shape else { panic!() };
        let left = path.points().map(|point| point.x()).fold(f64::INFINITY, f64::min);
        ((3.0 - left) * 1000.0).round() / 1000.0
    };
    assert_eq!([reach(None), reach(Some(0.0)), reach(Some(80.0))], [overlap, pull, pull]);
}

#[test]
fn req_auto_252_a_strip_of_the_ground_between_2_frames_is_none() {
    // Red, 2 mm of the green ground, blue, and the ground again inside, `wide` of its 44 mm.
    let scene = |wide: f64| {
        let shapes = vec![
            frame("red", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[]),
            frame("strip", (3.0, 3.0), (54.0, 34.0), 2.0, &GREEN, &[]),
            frame("blue", (5.0, 5.0), (50.0, 30.0), 3.0, &BLUE, &[]),
            block("ground", (8.0, 8.0), (44.0, wide), &GREEN),
        ];
        let (elements, said) = made(shapes);
        assert_eq!(of(&said, Code::AutoFrameRows), Vec::<String>::new());
        columns(&elements).contains(&"strip")
    };
    // The room inside the strip is 30 mm high, and 80 % of that is 24.
    assert!(!scene(24.0));
    assert!(scene(23.0));
    // A frame round its own ground that lies in no other frame is one, with another beside it on the cloth.
    let shapes = vec![
        frame("own", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[]),
        block("ground", (5.0, 5.0), (50.0, 30.0), &RED),
        frame("far", (80.0, 0.0), (60.0, 40.0), 3.0, &BLUE, &[]),
    ];
    let mut both: Vec<String> = columns(&made(shapes).0).into_iter().map(str::to_string).collect();
    both.sort();
    assert_eq!(both, ["far", "own"]);
}

#[test]
fn diag_sc_i0932_a_frame_whose_column_would_lean_keeps_its_rows() {
    // A roof whose top is 5 short turns lies midway between 2 corners, where the piece between them is parted.
    let outline = [(52.5, 33.22), (28.24, -1.93), (26.26, -2.96), (24.04, -2.96), (22.06, -1.94), (-2.5, 33.21), (-2.5, 60.5), (52.5, 60.5)];
    let inner = [(25.15, 2.38), (2.5, 34.79), (2.5, 55.5), (47.5, 55.5), (47.5, 34.78)];
    let (elements, said) = made(vec![in_rows(fill("roof", &[&outline, &hole(&inner)], &RED, &[]))]);
    let why = "roof: This frame, 5 mm wide, sews as rows and not as a satin column: the stitches of its satin column would lean along it.";
    assert_eq!((columns(&elements).len(), of(&said, Code::AutoFrameRows)), (0, vec![why.to_string()]));
}

#[test]
fn diag_sc_i0932_a_spent_budget_leaves_every_frame_its_rows() {
    let elements = || vec![frame("red", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[]), frame("blue", (100.0, 0.0), (60.0, 40.0), 3.0, &BLUE, &[])];
    // The least of these budgets that digitizes both shapes doesn't find their frames.
    let (said, columns) = (10..30)
        .find_map(|n| {
            let (elements, said) = made_with(elements(), Vec::new(), &Budget { max_work: 1 << n, ..Budget::DEFAULT });
            let whole = elements.len() == 2 && !said.iter().any(|said| said.code == Code::BudgetExhausted);
            whole.then(|| (of(&said, Code::AutoFrameRows), columns(&elements).len()))
        })
        .unwrap();
    assert_eq!((said.len(), columns), (1, 0), "{said:?}");
    assert!(said[0].starts_with("design: Finding the frames of the design needed more than the work budget of "), "{said:?}");
}

#[test]
fn req_auto_251_a_frame_does_not_show_past_the_far_side_of_a_line_it_reaches_under() {
    // How far the frame, 3 mm wide, reaches under a line `wide` that touches it all round, and how far its deepest needle
    // point lies past the line's far side.
    let line = |wide: f64| {
        let shapes = || {
            let mut edge = frame("edge", (0.0, 0.0), (60.0, 40.0), 3.0, &RED, &[]);
            edge.params.set("auto_ignore_background", "false");
            vec![edge, frame("line", (3.0, 3.0), (54.0, 34.0), wide, &BLUE, &[])]
        };
        let plan = in_place(&Design::new(shapes(), DesignSettings::default()).unwrap()).plan.unwrap();
        let own = |stitch: &SewnStitch| {
            let element = plan.blocks[stitch.block].stitches[stitch.index].origin.element.and_then(|element| plan.element(element));
            stitch.role == Role::Top && element.is_some_and(|id| id.as_str() == "edge")
        };
        let depth = |at: Point| at.x().min(at.y()).min(60.0 - at.x()).min(40.0 - at.y());
        let deepest = plan.sewn_stitches().into_iter().filter(own).map(|stitch| depth(stitch.to)).fold(0.0, f64::max);
        (reaches(&made(shapes()).0, "edge")[1], deepest - 3.0 - wide)
    };
    // The points end at the line's far side, so half the thread's width, 0.2 mm, is all that can show there.
    for wide in [0.3, 0.5, 0.7] {
        let (reach, past) = line(wide);
        assert!((reach - wide).abs() < 0.002 && past < 0.01, "{wide}: {reach}, {past}");
    }
}
