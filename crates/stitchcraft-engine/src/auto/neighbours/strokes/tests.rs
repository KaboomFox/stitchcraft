use stitchcraft_core::{Budget, Code, ElementId, Mm};
use stitchcraft_plan::Thread;

use super::super::layers;
use super::super::tests::{filled, least_work, square};
use super::*;
use crate::design::{Design, DesignSettings, Join, Segment};

/// The setting.
const CLEAN: &str = crate::auto::CLEAN_LINES;
const BLACK: Rgb = Rgb::new(20, 20, 20);
const RED: Rgb = Rgb::new(200, 0, 0);
/// How wide the lines are.
const WIDE: f64 = 2.5;

fn p((x, y): (f64, f64)) -> Point {
    Point::new(x, y).unwrap()
}

/// The subpath through `points`.
fn through(points: &[(f64, f64)], closed: bool) -> Subpath {
    Subpath { start: p(points[0]), segments: points[1..].iter().map(|&at| Segment::Line(p(at))).collect(), closed }
}

/// The automatic element `id` that paints `shape` in `colour`, by the default rules.
fn drawn(id: &str, shape: Shape, colour: Rgb) -> Element {
    Element { shape, thread: Thread::new(colour), automatic: true, ..filled(id, &[]) }
}

/// The black line `id` along `subpaths`, with round ends.
fn line(id: &str, subpaths: Vec<Subpath>) -> Element {
    capped(id, subpaths, Cap::Round)
}

fn capped(id: &str, subpaths: Vec<Subpath>, cap: Cap) -> Element {
    drawn(id, Shape::Stroke { path: Path { subpaths }, width: Mm::new(WIDE).unwrap(), join: Join::Round, cap }, BLACK)
}

/// The red square `id` between 2 corners.
fn cover(id: &str, from: (f64, f64), to: (f64, f64)) -> Element {
    drawn(id, filled(id, &[square(from, to)]).shape, RED)
}

fn with(mut element: Element, key: &str, value: &str) -> Element {
    element.params.set(key, value);
    element
}

/// `element`, a line, `width` millimetres wide.
fn wide(element: Element, width: f64) -> Element {
    let Shape::Stroke { path, join, cap, .. } = element.shape else { panic!() };
    Element { shape: Shape::Stroke { path, width: Mm::new(width).unwrap(), join, cap }, ..element }
}

fn coloured(element: Element, colour: Rgb) -> Element {
    Element { thread: Thread::new(colour), ..element }
}

/// The elements that sew of `elements`, which ends of their subpaths were cut, and what is said, with `budget`.
fn shown_with(elements: Vec<Element>, budget: &Budget) -> (Vec<Element>, Ends, Vec<Diagnostic>) {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let rules: Vec<_> = design.elements().iter().map(|element| AutoParams::from_set(&element.params).ok().map(|read| read.params)).collect();
    let flat = layers::flattened(&design, &rules, (false, &[], false), budget).owned();
    (flat.elements.into_iter().map(|(_, element)| element.into_owned()).collect(), flat.ends, flat.said)
}

/// A piece of a line that sews: its first and its last point, its length, and whether each end was cut.
#[derive(Debug, PartialEq)]
struct Piece {
    from: (f64, f64),
    to: (f64, f64),
    length: f64,
    cut: [bool; 2],
}

/// What sews of the line `id` among `elements`, found with the default budget; nothing when it is left out.
fn pieces_of(id: &str, elements: Vec<Element>) -> Vec<Piece> {
    let index = elements.iter().position(|element| element.id.as_str() == id).unwrap();
    let (sewn, ends, _) = shown_with(elements, &Budget::DEFAULT);
    let Some(line) = sewn.iter().find(|element| element.id.as_str() == id) else { return Vec::new() };
    let subpaths = &line.shape.path().subpaths;
    let cut = ends.get(&index).cloned().unwrap_or_else(|| vec![[false; 2]; subpaths.len()]);
    assert_eq!(cut.len(), subpaths.len());
    let piece = |(subpath, cut): (&Subpath, [bool; 2])| {
        let points = flattened(subpath, &mut Budget::DEFAULT.meter()).unwrap();
        let (from, to) = (points[0], points[points.len() - 1]);
        Piece { from: (from.x(), from.y()), to: (to.x(), to.y()), length: points.windows(2).map(|w| w[0].distance(w[1])).sum(), cut }
    };
    subpaths.iter().zip(cut).map(piece).collect()
}

/// Whether `a` and `b` are the same length, to half a step.
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < STEP / 2.0
}

/// How far from a cover's edge a line cut under it ends: what sews on, less what may look out.
const IN: f64 = KEEP - SLIP;

/// A straight line from (0, 0) to (30, 0), with ends of `cap`.
fn level(cap: Cap) -> Element {
    capped("line", vec![through(&[(0.0, 0.0), (30.0, 0.0)], false)], cap)
}

#[test]
fn req_auto_258_a_line_sews_what_shows_of_it_and_a_little_on_under_what_hides_it() {
    // Under the middle of the line, in 2 pieces. The line is cut only at the cover.
    let found = pieces_of("line", vec![level(Cap::Butt), cover("on", (10.0, -5.0), (20.0, 5.0))]);
    let [one, two] = found.as_slice() else { panic!("{found:?}") };
    assert!(one.from == (0.0, 0.0) && same(one.to.0, 10.0 + IN) && one.cut == [false, true], "{one:?}");
    assert!(same(two.from.0, 20.0 - IN) && two.to == (30.0, 0.0) && two.cut == [true, false], "{two:?}");
    // The same with round ends: they stay where they were drawn.
    let found = pieces_of("line", vec![level(Cap::Round), cover("on", (10.0, -5.0), (20.0, 5.0))]);
    let [one, two] = found.as_slice() else { panic!("{found:?}") };
    assert!(one.from == (0.0, 0.0) && two.to == (30.0, 0.0) && (one.cut, two.cut) == ([false, true], [true, false]), "{found:?}");
    // The start under a cover, and the end under one.
    let found = pieces_of("line", vec![level(Cap::Round), cover("on", (-5.0, -5.0), (10.0, 5.0)), cover("off", (24.0, -5.0), (35.0, 5.0))]);
    let [one] = found.as_slice() else { panic!("{found:?}") };
    assert!(same(one.from.0, 10.0 - IN) && same(one.to.0, 24.0 + IN) && one.cut == [true, true], "{one:?}");
    // Nothing shows: it isn't sewn, and that is said, with its stop.
    let hidden = with(level(Cap::Round), "stop_after", "true");
    let (sewn, _, said) = shown_with(vec![hidden, cover("on", (-5.0, -5.0), (35.0, 5.0))], &Budget::DEFAULT);
    assert_eq!(sewn.iter().map(|element| element.id.as_str()).collect::<Vec<_>>(), ["on"]);
    assert_eq!(said.iter().map(|said| said.code).collect::<Vec<_>>(), [Code::AutoUnder, Code::TrimOrStopLeftOut]);
    assert!(said[0].message.starts_with("This line") && said.iter().all(|said| said.element.as_ref().unwrap().as_str() == "line"), "{said:?}");
}

#[test]
fn req_auto_258_a_line_that_shows_sews_as_it_is_drawn() {
    // Its path is kept, curves and all.
    let bend = Subpath { start: p((0.0, 0.0)), segments: vec![Segment::Cubic(p((5.0, 9.0)), p((25.0, 9.0)), p((30.0, 0.0)))], closed: false };
    let whole = |line: Element, others: Vec<Element>| {
        let elements: Vec<Element> = std::iter::once(line.clone()).chain(others).collect();
        let (sewn, ends, said) = shown_with(elements, &Budget::DEFAULT);
        sewn[0] == line && ends.is_empty() && said.is_empty()
    };
    let on = |from, to| vec![cover("on", from, to)];
    for cap in [Cap::Round, Cap::Butt] {
        assert!(whole(capped("line", vec![bend.clone()], cap), Vec::new()));
        // Beside it, far from it, and over too little of its middle, of its end and of its width.
        assert!(whole(level(cap), on((0.0, 1.5), (30.0, 9.0))));
        assert!(whole(level(cap), on((50.0, 0.0), (60.0, 9.0))));
        assert!(whole(level(cap), on((14.0, -5.0), (16.0, 5.0))));
        assert!(whole(level(cap), on((29.8, -5.0), (35.0, 5.0))));
        assert!(whole(level(cap), on((10.0, -5.0), (20.0, 0.9))));
    }
    // A line drawn before what it lies on, and one with the setting off, sews whole on it.
    let after = vec![cover("under", (10.0, -5.0), (20.0, 5.0)), level(Cap::Round)];
    assert_eq!(pieces_of("line", after)[0].length, 30.0);
    assert!(whole(with(level(Cap::Round), CLEAN, "false"), on((10.0, -5.0), (20.0, 5.0))));
    // Nor is a line cut with the setting off beside one that has it on, and a line with settings of its own is no line of ours.
    let off = coloured(Element { id: ElementId::new("off").unwrap(), ..with(level(Cap::Round), CLEAN, "false") }, BLACK);
    let ours = Element { automatic: false, ..level(Cap::Round) };
    assert!(whole(off, vec![cover("on", (10.0, -5.0), (20.0, 5.0)), line("far", vec![through(&[(0.0, 50.0), (9.0, 50.0)], false)])]));
    assert!(whole(ours, on((10.0, -5.0), (20.0, 5.0))));
    // A dot has no length to cut, and one without a cap covers nothing, beside a subpath that sews.
    for cap in [Cap::Round, Cap::Butt] {
        let dotted = capped("line", vec![through(&[(5.0, 5.0), (5.0, 5.0)], false), through(&[(0.0, 9.0), (9.0, 9.0)], false)], cap);
        assert!(whole(dotted, on((50.0, 0.0), (60.0, 9.0))));
    }
}

#[test]
fn req_auto_258_a_shape_too_small_to_sew_hides_nothing() {
    // 6 scraps across a thin line, together as long as a cut takes, each under the smallest area.
    let scraps = |tall: f64| {
        let squares: Vec<Polygon> = (0..20).map(|k| square((10.0 + 0.5 * f64::from(k), -tall), (10.45 + 0.5 * f64::from(k), tall))).collect();
        drawn("scraps", filled("scraps", &squares).shape, RED)
    };
    let count = |tall: f64| pieces_of("line", vec![wide(level(Cap::Butt), 0.4), scraps(tall)]).len();
    assert_eq!((count(0.3), count(5.0)), (1, 2));
}

#[test]
fn req_auto_258_a_part_of_a_line_too_small_to_sew_does_not_show() {
    // The cover leaves a corner of the line's end free, of less than the smallest area, or more of it.
    let left = |x: f64| pieces_of("line", vec![level(Cap::Butt), cover("on", (x, -5.0), (35.0, 5.0))]).len();
    assert_eq!((left(0.55), left(1.5)), (0, 1));
    // A dash too small to sew itself isn't hidden by what lies beside it: what sews it says that it is left out.
    let dash = wide(capped("dash", vec![through(&[(0.0, 0.0), (1.0, 0.0)], false)], Cap::Butt), 0.4);
    assert_eq!(pieces_of("dash", vec![dash.clone(), cover("on", (0.0, 0.45), (5.0, 5.0))]).len(), 1);
    assert_eq!(pieces_of("dash", vec![dash, cover("on", (-5.0, -5.0), (5.0, 5.0))]).len(), 0);
}

#[test]
fn req_auto_258_a_line_ends_inside_a_line_of_its_colour() {
    let bar = || line("bar", vec![through(&[(-15.0, 0.0), (15.0, 0.0)], false)]);
    let stem = || line("stem", vec![through(&[(0.0, 0.0), (0.0, 20.0)], false)]);
    let ends = |elements: Vec<Element>| {
        let found = pieces_of("stem", elements);
        let [stem] = found.as_slice() else { panic!("{found:?}") };
        (stem.from.1, stem.cut)
    };
    // Its end lies on the bar, drawn before it or after it: it stops inside the bar's edge.
    for elements in [vec![bar(), stem()], vec![stem(), bar()]] {
        let (from, cut) = ends(elements);
        assert!(same(from, WIDE / 2.0 - IN) && cut == [true, false], "{from} {cut:?}");
    }
    // In another colour it goes on over the bar drawn before it, and stops under the one drawn after it.
    let red = || coloured(bar(), RED);
    assert_eq!(ends(vec![red(), stem()]), (0.0, [false; 2]));
    assert!(ends(vec![stem(), red()]).1[0]);
    // A shape or a line of another colour between them hides the bar: the stem lies on that.
    for between in [cover("patch", (-5.0, -5.0), (5.0, 5.0)), coloured(line("other", vec![through(&[(-9.0, 0.0), (9.0, 0.0)], false)]), RED)] {
        assert_eq!(ends(vec![bar(), between, stem()]), (0.0, [false; 2]));
    }
    // One of its own colour between them hides nothing, nor does the bar once the line drawn over it isn't there.
    let again = Element { id: ElementId::new("again").unwrap(), ..bar() };
    assert!(ends(vec![bar(), again, stem()]).1[0]);
    // 2 subpaths of one line go by the same rule, whichever is drawn first.
    let tee = |subpaths: [Subpath; 2]| pieces_of("tee", vec![line("tee", subpaths.to_vec())]);
    let (across, down) = (through(&[(-15.0, 0.0), (15.0, 0.0)], false), through(&[(0.0, 0.0), (0.0, 20.0)], false));
    for (found, at) in [(tee([across.clone(), down.clone()]), 1), (tee([down, across]), 0)] {
        assert_eq!(found.iter().map(|piece| piece.cut[0]).collect::<Vec<_>>(), [at == 0, at == 1], "{found:?}");
        assert!(same(found[at].from.1, WIDE / 2.0 - IN), "{found:?}");
    }
}

#[test]
fn req_auto_258_a_line_goes_by_what_is_sewn_of_the_lines_before_it() {
    // A thin line ends on the round end of the line before it, and stops inside that.
    let first = || line("first", vec![through(&[(-20.0, 0.0), (0.0, 0.0)], false)]);
    let next = || line("next", vec![through(&[(0.0, 0.0), (20.0, 0.0)], false)]);
    let thin = |by: f64| wide(line("thin", vec![through(&[(by, 0.0), (by, 20.0)], false)]), 0.5);
    assert_eq!(pieces_of("thin", vec![first(), thin(0.7)])[0].cut, [true, false]);
    assert_eq!(pieces_of("thin", vec![first(), thin(2.0)])[0].cut, [false; 2]);
    // Of 2 lines end to end the first stops inside the second, which keeps the end that they meet at.
    let cut = |id: &str| pieces_of(id, vec![first(), next()])[0].cut;
    assert_eq!((cut("first"), cut("next")), ([false, true], [false; 2]));
    // The first is cut under a patch now, and the second, on the patch, is hidden by nothing.
    let patch = cover("patch", (-6.0, -5.0), (6.0, 5.0));
    assert_eq!(pieces_of("next", vec![first(), patch, next()])[0].cut, [false; 2]);
    // 2 lines drawn alike: the later one sews, and the earlier hides nothing of it.
    let twin = || Element { id: ElementId::new("twin").unwrap(), ..first() };
    assert_eq!(pieces_of("first", vec![first(), twin()]), []);
    assert_eq!(pieces_of("twin", vec![first(), twin()])[0].length, 20.0);
    // Both subpaths of a line are cut, each at its own cover.
    let both = line("both", vec![through(&[(0.0, 0.0), (30.0, 0.0)], false), through(&[(0.0, 20.0), (30.0, 20.0)], false)]);
    let found = pieces_of("both", vec![both, cover("on", (20.0, -5.0), (35.0, 25.0))]);
    assert_eq!(found.iter().map(|piece| piece.cut).collect::<Vec<_>>(), [[false, true]; 2]);
}

#[test]
fn req_auto_258_a_line_cut_anywhere_has_no_side_that_rounding_left() {
    // Such a side has a way of its own, and the column would end across it.
    for degrees in 0..90 {
        let (sin, cos) = stitchcraft_core::math::sin_cos(f64::from(degrees).to_radians());
        let at = |far: f64| (57.1564 + far * cos, 23.7172 + far * sin);
        let slant = line("slant", vec![through(&[at(0.0), at(10.0), at(30.0)], false)]);
        let end = at(25.0);
        let (sewn, ends, _) = shown_with(vec![slant, cover("on", (end.0 - 2.0, end.1 - 2.0), (end.0 + 9.0, end.1 + 9.0))], &Budget::DEFAULT);
        assert_eq!(ends.len(), 1, "{degrees}");
        let subpath = &sewn[0].shape.path().subpaths[0];
        let points: Vec<Point> = subpath.segments.iter().map(|segment| segment.end()).collect();
        let sides = std::iter::once(subpath.start).chain(points.iter().copied()).zip(&points).map(|(a, b)| a.distance(*b));
        assert!(sides.fold(f64::MAX, f64::min) > 1.0, "{degrees}: {subpath:?}");
    }
}

#[test]
fn req_auto_258_a_line_that_goes_back_over_itself_sews_once() {
    // Out along a spur and back: the way out isn't sewn, and the way back starts at the tip, with the line's own end.
    let spur = through(&[(0.0, 0.0), (20.0, 0.0), (20.0, 15.0), (20.0, 0.0), (40.0, 0.0)], false);
    let found = pieces_of("spur", vec![line("spur", vec![spur])]);
    let [one, two] = found.as_slice() else { panic!("{found:?}") };
    assert!(one.from == (0.0, 0.0) && one.cut == [false, true] && one.to.1 < 2.0, "{one:?}");
    assert!(two.from == (20.0, 15.0) && two.to == (40.0, 0.0) && two.cut == [false; 2], "{two:?}");
    // All the way back: one pass, from where it folds.
    let back = through(&[(0.0, 0.0), (20.0, 0.0), (0.0, 0.0)], false);
    let found = pieces_of("back", vec![line("back", vec![back])]);
    assert!(found.len() == 1 && found[0].from == (20.0, 0.0) && found[0].to == (0.0, 0.0) && found[0].cut == [false; 2], "{found:?}");
    // Back for less than a cut takes, and on: straight on.
    for (one, two, end) in [(48.2, 44.9, 47.95), (49.0, 44.5, 48.0), (50.0, 44.0, 48.0)] {
        let bent = Segment::Cubic(p((one, 60.0)), p((two, 60.0)), p((end, 60.0)));
        let mouth = Subpath { start: p((46.0, 60.0)), segments: vec![bent], closed: false };
        let found = pieces_of("mouth", vec![line("mouth", vec![mouth])]);
        assert!(found.len() == 1 && (found[0].length - (end - 46.0)).abs() < 1e-6 && found[0].cut == [false; 2], "{found:?}");
    }
    // Twice round the same ring: once.
    let square = [(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)];
    let twice: Vec<(f64, f64)> = square.iter().chain(&square).copied().collect();
    let found = pieces_of("twice", vec![line("twice", vec![through(&twice, true)])]);
    let sewn: f64 = found.iter().map(|piece| piece.length).sum();
    assert!(sewn < 80.0 + 2.0 * KEEP + STEP && sewn > 79.0, "{found:?}");
    // A ring that a person draws from a point back to it isn't closed, but it is no line that lies on itself.
    let ring = through(&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0), (0.0, 0.0)], false);
    assert_eq!(pieces_of("ring", vec![line("ring", vec![ring])])[0].length, 80.0);
    // Nor when it starts in the middle of a side, where its end goes on as it started.
    let ring = through(&[(10.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0), (0.0, 0.0), (10.0, 0.0)], false);
    let found = pieces_of("ring", vec![line("ring", vec![ring])]);
    assert!(found.len() == 1 && found[0].length == 80.0 && found[0].cut == [false; 2], "{found:?}");
}

#[test]
fn req_auto_258_a_closed_line_is_cut_wherever_it_starts() {
    let ring = [(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)];
    let found = |start: usize, on: Vec<Element>| {
        let mut points = ring.to_vec();
        points.rotate_left(start);
        pieces_of("ring", std::iter::once(line("ring", vec![through(&points, true)])).chain(on).collect())
    };
    // A cover over the middle of its lower side: one line from one of the cover's edges round to the other.
    for start in 0..4 {
        let pieces = found(start, vec![cover("on", (5.0, -5.0), (15.0, 5.0))]);
        let [one] = pieces.as_slice() else { panic!("{pieces:?}") };
        let (left, right) = (one.from.0.min(one.to.0), one.from.0.max(one.to.0));
        assert!(same(left, 5.0 + IN) && same(right, 15.0 - IN) && one.cut == [true; 2], "{one:?}");
        assert!((one.length - (80.0 - 10.0 + 2.0 * IN)).abs() < STEP, "{one:?}");
        // Over a corner, and over too little of a side to cut.
        assert_eq!(found(start, vec![cover("on", (-5.0, -5.0), (5.0, 5.0))]).len(), 1);
        assert_eq!(found(start, vec![cover("on", (9.0, -5.0), (11.0, 5.0))])[0].length, 80.0);
    }
    // 2 covers leave 2 pieces.
    assert_eq!(found(1, vec![cover("on", (5.0, -5.0), (15.0, 5.0)), cover("too", (5.0, 15.0), (15.0, 25.0))]).len(), 2);
}

#[test]
fn a_cut_has_to_be_worth_it() {
    let half = 0.5;
    let least = 2.0 * (KEEP + half) + SAVES;
    assert!(worth(least, half) && !worth(least - 0.01, half));
    // An end stays as drawn when what sews on reaches its cap, or when nearly all of the line before it shows.
    assert!(stays(KEEP + 1.99, 2.0) && !stays(KEEP + 2.0, 2.0));
    assert!(stays(KEEP + SHORTENS - 0.01, 0.0) && !stays(KEEP + SHORTENS, 0.0));
    assert!(returns(p((0.0, 0.0)), p((SLIP + STEP - 0.01, 0.0))) && !returns(p((0.0, 0.0)), p((SLIP + STEP, 0.0))));
}

#[test]
fn a_place_is_under_a_later_one_that_lies_on_it_along_the_line() {
    let spot = |x: f64, way: (f64, f64)| Spot { at: 0.0, here: p((x, 0.0)), way, cap: false };
    let first = spot(0.0, (1.0, 0.0));
    let on = |x: f64, way: (f64, f64), apart: f64| first.under(&spot(x, way), apart);
    assert_eq!(on(0.0, (1.0, 0.0), 9.0), Some(Look::Hidden));
    assert_eq!(on(0.0, (-1.0, 0.0), 0.1), Some(Look::Folded));
    // As near as it takes, and as far along the line.
    assert_eq!((on(SLIP - 0.01, (1.0, 0.0), 9.0), on(SLIP, (1.0, 0.0), 9.0)), (Some(Look::Hidden), None));
    assert_eq!((on(0.0, (1.0, 0.0), SAVES + 0.01), on(0.0, (1.0, 0.0), SAVES)), (Some(Look::Hidden), None));
    // Across it at a right angle, at the largest angle and a little past it, to either side.
    let slant = |sine: f64| ((1.0 - sine * sine).sqrt(), sine);
    assert_eq!((on(0.0, (0.0, 1.0), 9.0), on(0.0, slant(ALONG_ITSELF), 9.0)), (None, Some(Look::Hidden)));
    assert_eq!((on(0.0, slant(ALONG_ITSELF + 0.01), 9.0), on(0.0, slant(-ALONG_ITSELF - 0.01), 9.0)), (None, None));
    // A place before it, or itself, never hides it.
    assert_eq!((on(0.0, (-1.0, 0.0), 0.0), on(0.0, (-1.0, 0.0), -0.1)), (None, None));
    // The same with a line that runs aslant, or down, whose way is all in the other part.
    let aslant = Spot { way: (0.6, 0.8), ..first };
    assert_eq!(aslant.under(&aslant, 9.0), Some(Look::Hidden));
    assert_eq!(aslant.under(&Spot { way: (0.6, -0.8), ..aslant }, 9.0), None);
    let down = Spot { way: (0.0, 1.0), ..first };
    assert_eq!(down.under(&down, 9.0), Some(Look::Hidden));
    assert_eq!(down.under(&Spot { way: (0.0, -1.0), ..down }, 0.1), Some(Look::Folded));
    // A place of no way goes no other way.
    let still = Spot { way: (0.0, 0.0), ..first };
    assert_eq!(still.under(&still, 0.0), None);
    // A cap that goes on the same way hides nothing.
    assert_eq!(first.under(&Spot { cap: true, ..first }, 9.0), None);
    assert_eq!(first.under(&Spot { cap: true, ..spot(0.0, (-1.0, 0.0)) }, 9.0), Some(Look::Folded));
}

/// The black line `id` from `from` to `to`, `WIDE` millimetres wide.
fn between(id: &str, from: (f64, f64), to: (f64, f64)) -> Element {
    line(id, vec![through(&[from, to], false)])
}

#[test]
fn req_auto_288_a_line_drawn_twice_sews_once() {
    let first = || between("first", (0.0, 0.0), (40.0, 0.0));
    let again = |by: f64| between("again", (0.0, by), (40.0, by));
    let by = BESIDE * WIDE;
    // The later one sews whole, to either side, and drawn the other way.
    for later in [again(by - 0.01), again(0.01 - by), between("again", (40.0, 0.5), (0.0, 0.5))] {
        assert_eq!(pieces_of("first", vec![first(), later.clone()]), []);
        assert_eq!(pieces_of("again", vec![first(), later])[0].cut, [false; 2]);
    }
    // Farther apart they are 2 lines.
    assert_eq!(pieces_of("first", vec![first(), again(by + 0.01)])[0].cut, [false; 2]);
    // Nor does a line of another colour hide it, or one that is much slimmer.
    assert_eq!(pieces_of("first", vec![first(), coloured(again(0.5), RED)])[0].length, 40.0);
    assert_eq!(pieces_of("first", vec![first(), wide(again(0.5), AS_WIDE * WIDE - 0.01)])[0].length, 40.0);
    assert_eq!(pieces_of("first", vec![first(), wide(again(0.5), AS_WIDE * WIDE)]), []);
}

#[test]
fn req_auto_288_a_line_sews_where_the_other_leaves_it() {
    // The other one runs beside its first 20 mm.
    let half = || between("half", (0.0, 0.5), (20.0, 0.5));
    let whole = || between("whole", (0.0, 0.0), (40.0, 0.0));
    let found = pieces_of("whole", vec![whole(), half()]);
    let [rest] = found.as_slice() else { panic!("{found:?}") };
    assert!((rest.from.0 - (20.0 - KEEP)).abs() < STEP && rest.to == (40.0, 0.0) && rest.cut == [true, false], "{rest:?}");
    // Drawn before it, the other one sews nothing.
    assert_eq!(pieces_of("half", vec![half(), whole()]), []);
    // What a shape hides of a line drawn before hides nothing.
    let patch = cover("patch", (-5.0, -5.0), (45.0, 5.0));
    assert_eq!(pieces_of("whole", vec![half(), patch.clone(), whole()])[0].cut, [false; 2]);
    // Nor where that line sews on under the shape, since it isn't to be cut.
    assert_eq!(pieces_of("whole", vec![with(half(), CLEAN, "false"), patch, whole()])[0].cut, [false; 2]);
}

#[test]
fn req_auto_288_a_line_that_ends_at_another_or_crosses_it_sews_up_to_it() {
    // 2 lines end to end at an angle, one that goes on from the other a little to its side, and a cross.
    let first = || between("first", (-20.0, 0.0), (0.0, 0.0));
    for next in [between("next", (0.0, 0.0), (20.0, 5.0)), between("next", (0.0, 0.5), (20.0, 0.5))] {
        let found = pieces_of("next", vec![first(), next.clone()]);
        assert!(found.len() == 1 && found[0].length > 20.0 - WIDE, "{found:?}");
        let found = pieces_of("first", vec![first(), next]);
        assert!(found.len() == 1 && found[0].length > 20.0 - WIDE, "{found:?}");
    }
    let cross = between("cross", (-10.0, -10.0), (-10.0, 10.0));
    assert_eq!(pieces_of("cross", vec![cross.clone(), first()])[0].length, 20.0);
    assert_eq!(pieces_of("first", vec![first(), cross])[0].length, 20.0);
}

#[test]
fn req_auto_288_2_lines_that_end_beside_each_other_leave_no_gap() {
    // A cheek and a beard start side by side where the brow ends, which goes the other way, and bend apart.
    let bent = |id: &str, start: (f64, f64), [first, second, to]: [(f64, f64); 3]| {
        line(id, vec![Subpath { start: p(start), segments: vec![Segment::Cubic(p(first), p(second), p(to))], closed: false }])
    };
    let brow = || capped("brow", vec![through(&[(0.16, -0.03), (0.16, -1.28), (13.0, -10.04)], false)], Cap::Butt);
    let cheek = || bent("cheek", (0.04, 0.1), [(-0.21, 4.0), (-0.33, 8.39), (1.54, 11.79)]);
    let beard = || bent("beard", (2.16, 5.0), [(1.19, 3.51), (0.52, 1.85), (0.17, 0.1)]);
    let lines = || vec![brow(), cheek(), beard()];
    // The cheek gives way to the beard. The beard then sews to its end, though the brow hides its cap and the cheek a place before.
    assert_eq!(pieces_of("cheek", lines())[0].cut, [true, false]);
    assert_eq!(pieces_of("beard", lines())[0].cut, [false; 2]);
}

#[test]
fn req_auto_288_a_short_stretch_that_the_other_line_goes_round_is_left_out() {
    // The second line turns off square, comes back `wide` farther on, and hides the first on both sides.
    let round = |wide: f64| {
        let (from, to) = (20.0 - wide / 2.0, 20.0 + wide / 2.0);
        line("round", vec![through(&[(0.0, 0.5), (from, 0.5), (from, 4.0), (to, 4.0), (to, 0.5), (40.0, 0.5)], false)])
    };
    // Shorter than the line's 2.5 mm it isn't sewn, and longer it is.
    let first = |wide: f64| pieces_of("first", vec![between("first", (0.0, 0.0), (40.0, 0.0)), round(wide)]).len();
    assert_eq!([first(2.4), first(3.1)], [0, 1]);
}

#[test]
fn req_auto_288_what_a_cut_line_sews_on_under_another_hides_nothing() {
    // The places looked at along a line of 10 mm, with the ends in `cut` cut.
    let places = |cut: Vec<[bool; 2]>| {
        let element = between("line", (0.0, 0.0), (10.0, 0.0));
        let (path, style) = super::line(&element).unwrap();
        let cover = || covering(&path.subpaths[0], style, &mut Budget::DEFAULT.meter()).ok().flatten().unwrap();
        let covers: Covers = [0, 1].map(|index| (index, cover())).into();
        let mut lines: BTreeMap<usize, Drawn> = [0, 1].map(|index| (index, Drawn::of(&element).unwrap())).into();
        lines.get_mut(&1).unwrap().ends = cut;
        let found = beside(&lines, 0, &covers, &mut Budget::DEFAULT.meter()).ok().unwrap();
        let along: Vec<f64> = found.lines.concat().iter().map(|spot| spot.here.x()).collect();
        (along[0], along[along.len() - 1])
    };
    let near = |(from, to): (f64, f64), (start, end): (f64, f64)| (from - start).abs() < 1e-9 && (to - end).abs() < 1e-9;
    assert!(near(places(vec![]), (0.1, 9.9)) && near(places(vec![[false; 2]]), (0.1, 9.9)));
    assert!(near(places(vec![[true, false]]), (0.7, 9.9)) && near(places(vec![[false, true]]), (0.1, 9.3)));
}

#[test]
fn a_place_runs_with_another_square_to_its_way() {
    let spot = |x: f64, y: f64, way: (f64, f64)| Spot { at: 0.0, here: p((x, y)), way, cap: false };
    let first = spot(0.0, 0.0, (0.6, 0.8));
    let with = |x: f64, y: f64, way: (f64, f64)| first.runs_with(&spot(x, y, way), 1.0);
    // Square to it at (-0.8, 0.6), the same way and back.
    assert!(with(-0.4, 0.3, (0.6, 0.8)) && with(0.4, -0.3, (-0.6, -0.8)) && with(-0.79, 0.59, (0.6, 0.8)));
    assert!(!with(-0.8, 0.6, (0.6, 0.8)) && !with(-0.4, 0.3, (0.8, -0.6)));
    // On from it by up to a step.
    assert!(with(0.11, 0.15, (0.6, 0.8)) && !with(0.13, 0.17, (0.6, 0.8)) && !with(-0.13, -0.17, (0.6, 0.8)));
    let level = spot(0.0, 0.0, (1.0, 0.0));
    let slant = |sine: f64| spot(0.0, 0.0, ((1.0 - sine * sine).sqrt(), sine));
    assert!(level.runs_with(&slant(ALONG_ITSELF), 1.0) && level.runs_with(&slant(-ALONG_ITSELF), 1.0));
    assert!(!level.runs_with(&slant(ALONG_ITSELF + 0.01), 1.0) && !level.runs_with(&slant(-ALONG_ITSELF - 0.01), 1.0));
}

#[test]
fn what_shows_for_less_than_a_width_between_2_places_that_a_line_hides_is_closed_up() {
    use Look::{Folded, Hidden, Shows};
    // `looks` closed up, where lines hide the places `twice`.
    let by = |looks: &[Look], twice: &[(usize, &[usize])], sizes: (f64, f64, bool)| {
        let mut looks = looks.to_vec();
        closed_up(&mut looks, &twice.iter().map(|&(at, lines)| (at, lines.to_vec())).collect::<Vec<_>>(), sizes);
        looks
    };
    let up = |looks: &[Look], twice: &[usize], short: f64, closed: bool| {
        by(looks, &twice.iter().map(|&at| (at, [7].as_slice())).collect::<Vec<_>>(), (short, 0.0, closed))
    };
    let looks = [Hidden, Shows, Shows, Hidden, Shows, Hidden];
    assert_eq!(up(&looks, &[0, 3, 5], 2.1, false), [Hidden; 6]);
    assert_eq!(up(&looks, &[0, 3, 5], 2.0, false), [Hidden, Shows, Shows, Hidden, Hidden, Hidden]);
    // Not between 2 lines, but where one of them hides both places.
    assert_eq!(by(&looks, &[(0, &[1]), (3, &[2, 3]), (5, &[4, 3])], (9.0, 0.0, false)), [Hidden, Shows, Shows, Hidden, Hidden, Hidden]);
    // The cap at either end, and a place more that a step apart leaves, of an open line.
    let middle = [Shows, Shows, Hidden, Shows, Shows, Shows];
    let ends = |twice: &[(usize, &[usize])], cap: f64, closed: bool| by(&middle, twice, (0.0, cap, closed));
    assert_eq!(ends(&[(2, &[1])], 1.0, false), [Hidden, Hidden, Hidden, Shows, Shows, Shows]);
    assert_eq!(ends(&[(2, &[1])], 2.0, false), [Hidden; 6]);
    assert_eq!([ends(&[(2, &[1])], 0.9, false), ends(&[], 9.0, false), ends(&[(2, &[1])], 9.0, true)], [middle, middle, middle]);
    // A fold stays.
    assert_eq!(up(&[Hidden, Folded, Shows, Hidden], &[0, 3], 9.0, false), [Hidden, Folded, Hidden, Hidden]);
    // Round the start of a closed line, which has no end.
    let ring = [Shows, Hidden, Shows, Shows, Shows, Hidden, Shows];
    assert_eq!(up(&ring, &[1, 5], 3.0, true), [Hidden, Hidden, Shows, Shows, Shows, Hidden, Hidden]);
    assert_eq!(up(&ring, &[1, 5], 2.0, true), ring);
    assert_eq!(up(&ring, &[], 9.0, true), ring);
    assert_eq!(by(&ring, &[(1, &[1]), (5, &[2])], (9.0, 0.0, true)), ring);
}

#[test]
fn a_stretch_over_the_start_of_a_ring_is_taken_in_2() {
    assert_eq!(round_start(2.0, 10.0, 10.0), [(2.0, 10.0)]);
    assert_eq!(round_start(8.0, 13.0, 10.0), [(8.0, 10.0), (0.0, 3.0)]);
    // All of it after the start: the first is empty.
    assert_eq!(round_start(12.0, 13.0, 10.0), [(12.0, 10.0), (2.0, 3.0)]);
}

#[test]
fn req_auto_258_a_line_that_is_cut_keeps_its_curves() {
    // A circle of 4 curves, cut at its right side, where it starts.
    let k = 5.523;
    let quarter = |a: (f64, f64), b: (f64, f64), end: (f64, f64)| Segment::Cubic(p(a), p(b), p(end));
    let segments = vec![
        quarter((10.0, k), (k, 10.0), (0.0, 10.0)),
        quarter((-k, 10.0), (-10.0, k), (-10.0, 0.0)),
        quarter((-10.0, -k), (-k, -10.0), (0.0, -10.0)),
        quarter((k, -10.0), (10.0, -k), (10.0, 0.0)),
    ];
    let ring = Subpath { start: p((10.0, 0.0)), segments, closed: true };
    let (sewn, ends, _) = shown_with(vec![line("ring", vec![ring]), cover("on", (6.0, -4.0), (15.0, 4.0))], &Budget::DEFAULT);
    let [subpath] = sewn[0].shape.path().subpaths.as_slice() else { panic!("{sewn:?}") };
    assert!(ends.len() == 1 && subpath.segments.len() == 4, "{subpath:?}");
    assert!(subpath.segments.iter().all(|segment| matches!(segment, Segment::Cubic(..))), "{subpath:?}");
}

#[test]
fn places_lie_apart_the_shorter_way_round_a_closed_line() {
    assert_eq!((apart(2.0, 9.0, None), apart(2.0, 9.0, Some(10.0)), apart(2.0, 5.0, Some(10.0))), (7.0, 3.0, 3.0));
    assert_eq!([8.9, 9.0, 9.1].map(|at| past(at, 10.0, 1.0)), [false, false, true]);
}

#[test]
fn the_longest_gap_of_a_ring_goes_over_its_start() {
    let looks = |picture: &str| -> Vec<Look> {
        picture
            .chars()
            .map(|c| match c {
                '-' => Look::Shows,
                'f' => Look::Folded,
                _ => Look::Hidden,
            })
            .collect()
    };
    let of = |picture: &str| longest(&looks(picture));
    assert_eq!((of("----"), of("-xx-x"), of("x--fx"), of("xx--x-")), ((0, 0), (2, 2), (3, 0), (2, 1)));
    // Of 2 as long the first, and a ring with nothing to show whole.
    assert_eq!((of("-x-x"), of("xxxx")), ((1, 2), (4, 2)));
}

#[test]
fn req_auto_259_a_fills_own_border_is_part_of_the_fill() {
    let ring = || through(&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)], true);
    let shape = || Shape::Fill { path: Path { subpaths: vec![ring()] }, rule: FillRule::NonZero, gradient: None };
    let area = || drawn("area", shape(), RED);
    let border = || Element { id: ElementId::new("border").unwrap(), ..coloured(line("border", vec![ring()]), RED) };
    let ids = |elements: Vec<Element>| shown_with(elements, &Budget::DEFAULT).0.iter().map(|element| element.id.to_string()).collect::<Vec<_>>();
    // Its size and place in the design don't matter: something lies before it here.
    let far = || cover("far", (90.0, 0.0), (99.0, 9.0));
    let sizes = |elements: Vec<Element>| {
        let (sewn, ..) = shown_with(elements, &Budget::DEFAULT);
        let area = sewn.iter().find(|element| element.id.as_str() == "area").unwrap();
        let Shape::Fill { path, rule, .. } = &area.shape else { panic!() };
        let parts = parts_of(path, *rule, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
        let bounds = envelope(&parts).unwrap();
        [bounds.min_x, bounds.min_y, bounds.max_x, bounds.max_y]
    };
    let near = |found: [f64; 4], want: [f64; 4]| found.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.02);
    let (out, all) = (WIDE / 2.0, 20.0 + WIDE / 2.0);
    assert_eq!(ids(vec![far(), area(), border()]), ["far", "area"]);
    assert!(near(sizes(vec![far(), area(), border()]), [-out, -out, all, all]));
    // What a line over it hides of the border isn't sewn. The black outline here leaves a sliver of it, and a strip at the top.
    let outline = line("outline", vec![through(&[(0.1, 20.0), (0.1, 0.0), (20.0, 0.0), (20.0, 20.0)], false)]);
    let found = sizes(vec![area(), border(), outline]);
    assert!(near([found[0].max(-out), 0.0, 0.0, found[3]], [found[0], 0.0, 0.0, all]) && found[1] > -0.1 && found[0] > -out + 0.02, "{found:?}");
    // In another colour, along another path, before the fill, with the setting off or with a trim it is a line of its own.
    let apart = |elements: Vec<Element>| assert_eq!(ids(elements).len(), 2);
    apart(vec![area(), coloured(border(), BLACK)]);
    let mut wider = border();
    wider.shape = capped("w", vec![through(&[(0.0, 0.0), (21.0, 0.0), (20.0, 20.0), (0.0, 20.0)], true)], Cap::Round).shape;
    apart(vec![area(), wider]);
    apart(vec![border(), area()]);
    apart(vec![with(area(), CLEAN, "false"), border()]);
    apart(vec![area(), with(border(), CLEAN, "false")]);
    apart(vec![with(area(), "trim_after", "true"), border()]);
    apart(vec![area(), with(border(), "stop_after", "true")]);
    // The same shape drawn twice as a fill is no border.
    assert_eq!(ids(vec![drawn("twin", shape(), RED), area()]), ["area"]);
}

#[test]
fn a_line_or_a_border_that_needs_more_work_than_the_budget_allows_sews_as_drawn() {
    let ring = || through(&[(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)], true);
    let area = drawn("area", Shape::Fill { path: Path { subpaths: vec![ring()] }, rule: FillRule::NonZero, gradient: None }, RED);
    let border = coloured(line("border", vec![ring()]), RED);
    let told = |elements: &[Element], consequence: &str| {
        let least = least_work(|budget| shown_with(elements.to_vec(), budget).2);
        let (sewn, ends, said) = shown_with(elements.to_vec(), &Budget { max_work: least - 1, ..Budget::DEFAULT });
        assert!(sewn.len() == elements.len() && ends.is_empty(), "{said:?}");
        assert!(said.iter().any(|said| said.code == Code::AutoLayers && said.message.contains(consequence)), "{said:?}");
    };
    told(&[area, border], "so the border sews as a line");
    let long: Vec<(f64, f64)> = (0..200).map(|k| (f64::from(k), f64::from(k % 2))).collect();
    told(&[line("line", vec![through(&long, false)]), cover("on", (10.0, -5.0), (50.0, 5.0))], "so it is sewn as it is drawn");
}

#[test]
fn a_line_whose_cover_needs_more_work_than_the_budget_allows_sews_as_drawn_and_hides_nothing() {
    let elements = [line("under", vec![through(&[(0.0, 0.0), (30.0, 0.0)], false)]), line("over", vec![through(&[(5.0, 0.0), (25.0, 0.0)], false)])];
    let (sewn, ends, said) = shown_with(elements.to_vec(), &Budget { max_work: 1, ..Budget::DEFAULT });
    assert_eq!(sewn, elements, "{said:?}");
    assert!(ends.is_empty());
    let unfound = |said: &&Diagnostic| said.code == Code::AutoLayers && said.message.contains("so it is sewn as it is drawn");
    assert_eq!(said.iter().filter(unfound).count(), 2, "{said:?}");
}
