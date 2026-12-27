//! A satin line's sharp corners sewn mitred in its one column (`REQ-AUTO-233`), and a closed line's end that stops
//! short of its start (`REQ-AUTO-234`), its bends closed outside (`REQ-AUTO-235`), and thinned inside over a fill
//! (`REQ-AUTO-236`), M13.90.
//!
//! Design: `docs/src/design/image-to-embroidery.md` › A line's corners. Each case draws its lines in code: an
//! angle of 2 sides, squares, a slim diamond, a comb. What is compared is relations, square against leaning and with
//! the rule against without it, so that no case pins the needle points of a corner.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::math::{atan2, hypot, sin_cos, to_degrees};
use stitchcraft_core::{Budget, Code, Diagnostic};
use stitchcraft_engine::auto::{CORNERS_MITRED, digitize, digitized};
use stitchcraft_engine::design::{Design, DesignSettings, Element, Join, Shape};
use stitchcraft_engine::generators::satin::{BEND_OPEN, CLOSED_BENDS, EVEN_ZIGZAG, MITRED_CORNERS, PUSH_COMPENSATION};
use stitchcraft_plan::Role;
use stitchcraft_testkit::designs::{BLUE, RED, along, automatic, columns, fill, in_place, planned, polylines, rings, widened};
use stitchcraft_testkit::fabric;

type Pt = (f64, f64);

const MITER: Join = Join::Miter { limit: 4.0 };

/// An automatic red line `width` wide through `points`, closed or open, its corners drawn with `join`.
fn line(points: &[Pt], closed: bool, width: f64, join: Join, params: &[(&str, &str)]) -> Element {
    let path = if closed { rings(&[points]) } else { polylines(&[points]) };
    let mut element = widened(along("line", path, &RED, params), width);
    if let Shape::Stroke { join: drawn, .. } = &mut element.shape {
        *drawn = join;
    }
    automatic(element)
}

/// 2 sides 20 mm long that meet at (30, 30), where the line turns by `turn` degrees: along x, then on.
fn angle(turn: f64) -> [Pt; 3] {
    let (s, c) = sin_cos(turn.to_radians());
    [(10.0, 30.0), (30.0, 30.0), (30.0 + 20.0 * c, 30.0 + 20.0 * s)]
}

/// A square with sides 20 mm long.
const SQUARE: [Pt; 4] = [(10.0, 10.0), (30.0, 10.0), (30.0, 30.0), (10.0, 30.0)];

/// What the automatic `element` sews as, and what is said of corners that can't be mitred.
fn made(element: &Element) -> (Vec<Element>, Vec<Diagnostic>) {
    let made = digitize(element, &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap();
    (made.elements, made.diagnostics.into_iter().filter(|d| d.code == Code::SatinCornerNotMitred).collect())
}

/// The setting `key` of the one element that `element` sews as.
fn setting(element: &Element, key: &str) -> Option<String> {
    let (made, _) = made(element);
    assert_eq!(made.len(), 1, "one column");
    made[0].params.get(key).map(str::to_string)
}

/// Whether `element` sews as one column with its corners mitred.
fn mitred(element: &Element) -> bool {
    setting(element, MITRED_CORNERS).is_some()
}

/// The needle points of `element`, sewn where it is drawn.
fn needles(element: Element) -> Vec<Pt> {
    let outcome = in_place(&Design::new(vec![element], DesignSettings::default()).unwrap());
    outcome.plan.as_ref().unwrap().sewn_stitches().iter().map(|s| (s.to.x(), s.to.y())).collect()
}

fn apart(a: Pt, b: Pt) -> f64 {
    hypot(b.0 - a.0, b.1 - a.1)
}

/// The stitches across a satin column among those through `points`, at least `shortest` long, as (from, to): a top
/// stitch ends beside the point 2 before it, and an underlay's doesn't.
fn across(points: &[Pt], shortest: f64) -> Vec<(Pt, Pt)> {
    let beside = points.windows(3).filter(|three| apart(three[0], three[2]) < 0.8);
    beside.map(|three| (three[1], three[2])).filter(|&(a, b)| apart(a, b) >= shortest).collect()
}

/// How far each stitch across the line within 6 mm of `corner` leans from square to the nearer of the ways `sides`, in
/// degrees: the most.
fn most_lean(points: &[Pt], corner: Pt, sides: &[Pt]) -> f64 {
    across(points, 2.0)
        .into_iter()
        .filter(|&(a, b)| apart((f64::midpoint(a.0, b.0), f64::midpoint(a.1, b.1)), corner) < 6.0)
        .map(|(a, b)| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let lean = |way: &Pt| to_degrees(atan2((dx * way.0 + dy * way.1).abs(), (dx * way.1 - dy * way.0).abs()));
            sides.iter().map(lean).fold(f64::MAX, f64::min)
        })
        .fold(0.0, f64::max)
}

#[test]
fn req_auto_233_stitches_stay_square_to_each_side_of_a_corner() {
    for join in [MITER, Join::Round, Join::Bevel] {
        for turn in [45.0, 90.0, 120.0] {
            for width in [3.0, 5.0] {
                let points = angle(turn);
                let (s, c) = sin_cos(f64::to_radians(turn));
                let ways = [(1.0, 0.0), (c, s)];
                let sewn = |on: &str| {
                    let element = line(&points, false, width, join, &[(CORNERS_MITRED, on)]);
                    // The measure paints every join round, so a bevel's flat edge isn't told from cloth.
                    if on == "true" && join != Join::Bevel {
                        let design = Design::new(vec![element.clone()], DesignSettings::default()).unwrap();
                        let cover = fabric::cover(&design, in_place(&design).plan.as_ref().unwrap(), fabric::GAP);
                        assert_eq!(cover.gaps, 0, "{join:?}, {turn}°, {width} mm: {cover:?}");
                    }
                    needles(element)
                };
                // 2 stitches in one spacing, 0.4 mm: those 2 mm long or longer lean 11° or less on a straight side.
                let lean = most_lean(&sewn("true"), points[1], &ways);
                assert!(lean < 16.0, "{join:?}, {turn}°, {width} mm: {lean:.1}°");
                if join == Join::Round {
                    let fan = most_lean(&sewn("false"), points[1], &ways);
                    assert!(fan > lean + 5.0, "{turn}°, {width} mm: a fan leans {fan:.1}°, mitred {lean:.1}°");
                }
            }
        }
    }
}

#[test]
fn req_auto_233_a_line_with_corners_is_one_column_open_and_closed() {
    for join in [MITER, Join::Round, Join::Bevel] {
        for element in [line(&angle(90.0), false, 3.0, join, &[]), line(&SQUARE, true, 3.0, join, &[]), line(&SQUARE, true, 1.2, join, &[])] {
            let (made, said) = made(&element);
            assert_eq!(made.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["line"], "{join:?}");
            assert!(said.is_empty() && mitred(&element), "{join:?}: {said:?}");
        }
    }
}

#[test]
fn req_auto_233_a_line_turning_29_degrees_is_the_least_corner() {
    for (turn, corner) in [(28.9, false), (29.1, true)] {
        assert_eq!(mitred(&line(&angle(turn), false, 3.0, Join::Round, &[])), corner, "{turn}°");
    }
    // Nor is a step in a drawn line a corner, 0.12 mm long, whose 2 ends turn by 45° and back.
    let step = [(2.0, 30.0), (30.0, 30.0), (30.085, 30.085), (58.0, 30.085)];
    assert!(!mitred(&line(&step, false, 3.0, Join::Round, &[])));
    // What lies outside a corner is said for the column: a point or a rounded edge.
    for (join, outside) in [(MITER, "sharp"), (Join::Round, "round"), (Join::Bevel, "round")] {
        assert_eq!(setting(&line(&angle(90.0), false, 3.0, join, &[]), MITRED_CORNERS).as_deref(), Some(outside));
    }
    // A gentle bend has the shape it has without the rule.
    let gentle = |on| made(&line(&angle(25.0), false, 3.0, MITER, &[(CORNERS_MITRED, on)]));
    let ([on], [off]) = (&gentle("true").0[..], &gentle("false").0[..]) else { panic!("one column each") };
    assert_eq!(on.shape, off.shape);
}

#[test]
fn req_auto_233_a_miter_past_its_limit_ends_in_a_point_a_width_past_its_bevel() {
    // Turning by 160° a miter reaches 5.8 half widths, past the limit of 4.
    let (points, width) = (angle(160.0), 3.0);
    // Outside the corner along its bisector: the way in less the way out, halfway round.
    let (sine, cosine) = sin_cos(80.0_f64.to_radians());
    let outward = (sine, -cosine);
    let reach = |on: &str| {
        let points = needles(line(&points, false, width, MITER, &[(CORNERS_MITRED, on)]));
        points.iter().map(|q| (q.0 - 30.0) * outward.0 + (q.1 - 30.0) * outward.1).fold(f64::MIN, f64::max)
    };
    let (point, bevel) = (reach("true"), width / 2.0 * cosine);
    // Its stitches reach the point to within one of the shortest, 0.3 mm, and their pull compensation past it.
    assert!(point > bevel + width - 0.3 && point < bevel + width + 0.5, "{point:.2} mm, the bevel at {bevel:.2}");
    assert!(reach("false") > point + 1.0, "without the rule a spike 4 half widths long: {:.2} mm", reach("false"));
}

/// How far the last pair of needle points of a closed line's column lies from its first, in millimetres, on the edge
/// where they lie farther apart.
fn closing_gap(element: Element) -> f64 {
    let points = needles(element);
    // The top: every 2 stitches across that end beside each other.
    let top: Vec<&[Pt]> = points.windows(3).filter(|three| apart(three[0], three[2]) < 0.8 && apart(three[1], three[2]) > 2.5).collect();
    let (first, last) = (&top[0][..2], &top[top.len() - 1][1..]);
    first.iter().map(|&p| last.iter().map(|&q| apart(p, q)).fold(f64::MAX, f64::min)).fold(0.0, f64::max)
}

#[test]
fn req_auto_234_a_closed_line_s_column_stops_short_of_its_start() {
    let circle: Vec<Pt> =
        (0..90).map(|k| sin_cos(f64::from(k) * std::f64::consts::TAU / 90.0)).map(|(s, c)| (30.0 + 12.0 * c, 30.0 + 12.0 * s)).collect();
    for (name, points) in [("a square", &SQUARE[..]), ("a circle", &circle)] {
        let gap = |on| closing_gap(line(points, true, 3.0, Join::Round, &[(CORNERS_MITRED, on)]));
        let (with, without) = (gap("true"), gap("false"));
        // The last pair may be left out where it lies within 0.1 mm of the one before.
        assert!((0.25..=0.55).contains(&with) && without < 0.15, "{name}: {with:.2} mm with the rule, {without:.2} without");
    }
    assert_eq!(setting(&line(&SQUARE, true, 3.0, MITER, &[]), PUSH_COMPENSATION).as_deref(), Some("0 0.3"));
}

#[test]
fn req_auto_234_only_a_closed_column_of_the_rule_s_own_stops_short() {
    let push = |element: &Element| setting(element, PUSH_COMPENSATION);
    assert_eq!(push(&line(&angle(90.0), false, 3.0, MITER, &[])), None, "an open line");
    assert_eq!(push(&line(&SQUARE, true, 3.0, MITER, &[(CORNERS_MITRED, "false")])), None, "without the rule");
    assert_eq!(push(&line(&SQUARE, true, 3.0, MITER, &[(PUSH_COMPENSATION, "0.1")])).as_deref(), Some("0.1"), "a shape that sets its own");
    // One whose corner can't be made may start leaning.
    let step = [(10.0, 30.0), (30.0, 30.0), (30.0, 31.0), (50.0, 31.0), (50.0, 50.0), (10.0, 50.0)];
    let step = line(&step, true, 3.0, MITER, &[]);
    assert_eq!((made(&step).1.len(), push(&step)), (1, None));
    // An even zigzag closes with no stitch on its first, and is no ring once it stops short.
    let even = line(&SQUARE, true, 1.5, MITER, &[("auto_even_zigzag_below_mm", "2")]);
    assert_eq!((setting(&even, EVEN_ZIGZAG).as_deref(), push(&even)), (Some("true"), None));
}

/// A slim diamond, 6 mm by `long` mm: closed, its corners turning far and little.
fn diamond(long: f64) -> [Pt; 4] {
    [(30.0, 30.0 - long / 2.0), (33.0, 30.0), (30.0, 30.0 + long / 2.0), (27.0, 30.0)]
}

#[test]
fn req_auto_233_sides_hardly_long_enough_are_made_at_the_second_try() {
    let element = line(&diamond(22.0), true, 3.4, MITER, &[]);
    let (made, said) = made(&element);
    assert!(said.is_empty() && mitred(&element), "{said:?}");
    // It may start leaning, so its last stitches lie on its first, as without the rule.
    assert_eq!(made[0].params.get(PUSH_COMPENSATION), None);
    // The same corners on longer sides are made at the first.
    let long = diamond(22.0).map(|(x, y)| (30.0 + 2.0 * (x - 30.0), 30.0 + 2.0 * (y - 30.0)));
    assert_eq!(setting(&line(&long, true, 3.4, MITER, &[]), PUSH_COMPENSATION).as_deref(), Some("0 0.3"));
}

#[test]
fn diag_sc_w0219_a_line_whose_corner_can_t_be_made_sews_as_without_the_rule() {
    // A side 1 mm long between 2 corners of a line 3 mm wide, and a line that turns back on itself.
    let step = [(10.0, 30.0), (30.0, 30.0), (30.0, 31.0), (50.0, 31.0)];
    let back = [(10.0, 30.0), (30.0, 30.0), (12.0, 30.0)];
    for (points, why) in [(&step[..], "its sides are too short"), (&back, "it turns back on itself")] {
        for join in [MITER, Join::Round] {
            let (on, said) = made(&line(points, false, 3.0, join, &[]));
            let (off, before) = made(&line(points, false, 3.0, join, &[(CORNERS_MITRED, "false")]));
            let [told] = &said[..] else { panic!("{why}: {said:?}") };
            assert!(told.message.contains(why) && told.element.as_ref().is_some_and(|id| id.as_str() == "line"), "{told:?}");
            assert!(before.is_empty(), "{before:?}");
            let shapes = |made: &[Element]| made.iter().map(|e| (e.id.to_string(), e.shape.clone())).collect::<Vec<_>>();
            assert_eq!(shapes(&on), shapes(&off), "{why}");
        }
    }
}

#[test]
fn req_auto_233_points_drawn_twice_change_nothing() {
    let [a, b, c, d] = SQUARE;
    let once = made(&line(&SQUARE, true, 3.0, MITER, &[]));
    let twice = made(&line(&[a, a, b, b, b, c, d, d, a], true, 3.0, MITER, &[]));
    let ([once], [twice]) = (&once.0[..], &twice.0[..]) else { panic!("one column each") };
    assert_eq!(once.shape, twice.shape);
}

/// A comb of `teeth` sharp teeth 8 mm high, 6 mm apart.
fn comb(teeth: i32) -> Vec<Pt> {
    (0..2 * teeth).map(|k| (3.0 * f64::from(k), if k % 2 == 0 { 10.0 } else { 18.0 })).collect()
}

#[test]
fn req_auto_233_hundreds_of_corners_are_the_line_s_work() {
    let element = line(&comb(150), false, 1.5, MITER, &[]);
    let mut meter = Budget::DEFAULT.meter();
    digitize(&element, &DesignSettings::default(), &mut meter).unwrap();
    assert!(mitred(&element));
    let work = Budget::DEFAULT.max_work - meter.work_left();
    assert!(work < Budget::DEFAULT.max_work / 10, "298 corners cost {work} units");
    // With less than its work the line isn't sewn half: digitizing it stops.
    for part in [0, work / 7, work / 3, work / 2, work - 1] {
        assert!(digitize(&element, &DesignSettings::default(), &mut Budget { max_work: part, ..Budget::DEFAULT }.meter()).is_err(), "{part} units");
    }
}

/// How far out from the line's middle `q` lies, on the side of it where the tip is, at a corner whose sides' ways away
/// from it are `sides`: from the side it is farther from.
fn edge_past(q: Pt, corner: Pt, tip: Pt, sides: [Pt; 2]) -> f64 {
    let off = |way: Pt| {
        let across = |q: Pt| (q.0 - corner.0) * way.1 - (q.1 - corner.1) * way.0;
        across(q) * across(tip).signum()
    };
    off(sides[0]).max(off(sides[1]))
}

/// The needle points of `points` outside a miter's tip at `tip`, within `reach` of it, in order round it: those no nearer
/// than `half`, half the line's width, to either side of the line, whose ways away from the corner are `sides`.
fn round_the_tip(points: &[Pt], corner: Pt, tip: Pt, sides: [Pt; 2], half: f64, reach: f64) -> Vec<Pt> {
    let mut edge: Vec<Pt> = points.iter().copied().filter(|&q| apart(q, tip) < reach && edge_past(q, corner, tip, sides) > half - 0.15).collect();
    // The divider runs from the corner to the tip; the edge's points lie in order across it.
    let out = ((tip.0 - corner.0) / apart(corner, tip), (tip.1 - corner.1) / apart(corner, tip));
    let across = |q: &Pt| (q.0 - corner.0) * out.1 - (q.1 - corner.1) * out.0;
    edge.sort_by(|p, q| across(p).total_cmp(&across(q)));
    edge
}

#[test]
fn req_sat_036_a_corner_s_edge_is_closed_and_its_tip_centred() {
    for turn in [72.0, 90.0, 120.0, 140.0] {
        for width in [1.5, 2.4, 4.0] {
            let points = angle(turn);
            let (sine, cosine) = sin_cos(f64::to_radians(turn / 2.0));
            let out = (sine, -cosine);
            // Within the limit of 4 at every turn here.
            let tip = (30.0 + out.0 * width / 2.0 / cosine, 30.0 + out.1 * width / 2.0 / cosine);
            let (s, c) = sin_cos(f64::to_radians(turn));
            let sewn = needles(line(&points, false, width, MITER, &[]));
            let edge = round_the_tip(&sewn, points[1], tip, [(-1.0, 0.0), (c, s)], width / 2.0, 1.6);
            let widest = edge.windows(2).map(|two| apart(two[0], two[1])).fold(0.0, f64::max);
            assert!(edge.len() >= 5 && widest < 0.62, "{turn}°, {width} mm: {widest:.2} mm apart, {edge:?}");
            // The farthest point out lies on the corner's bisector.
            let depth = |q: &Pt| (q.0 - 30.0) * out.0 + (q.1 - 30.0) * out.1;
            let far = edge.iter().max_by(|p, q| depth(p).total_cmp(&depth(q))).unwrap();
            let off = (far.0 - 30.0) * out.1 - (far.1 - 30.0) * out.0;
            assert!(off.abs() < 0.03, "{turn}°, {width} mm: the tip's stitch ends {off:.2} mm off its middle");
            assert!(depth(far) > apart(points[1], tip) - 0.02, "{turn}°, {width} mm: it reaches the drawn tip");
            // Away from the tip the needle goes down on the drawn sides.
            let past = |q: Pt| edge_past(q, points[1], tip, [(-1.0, 0.0), (c, s)]) - width / 2.0;
            let some = edge.iter().filter(|q| apart(**q, tip) > 0.4).map(|q| past(*q)).fold(f64::MAX, f64::min);
            assert!(some > -0.03, "{turn}°, {width} mm: {some:.2} mm past the drawn side");
        }
    }
}

/// How far apart the needle points on the outside of a half circle of radius 9.5 mm, a line 3 mm wide, lie: the most, but
/// for the ends.
fn bend(element: Element) -> f64 {
    let points = needles(element);
    let far = |q: &Pt| hypot(q.0 - 30.0, q.1 - 30.0);
    let outside: Vec<Pt> = points.iter().copied().filter(|q| far(q) > 10.9 && q.1 > 32.0).collect();
    outside.windows(2).map(|two| apart(two[0], two[1])).fold(0.0, f64::max)
}

#[test]
fn req_auto_235_a_line_s_bend_is_closed_outside_and_thinned_inside() {
    let half: Vec<Pt> =
        (0..=90).map(|k| sin_cos(f64::from(k) * std::f64::consts::PI / 90.0)).map(|(s, c)| (30.0 + 9.5 * c, 30.0 + 9.5 * s)).collect();
    let closed = bend(line(&half, false, 3.0, Join::Round, &[]));
    let open = bend(line(&half, false, 3.0, Join::Round, &[(CORNERS_MITRED, "false")]));
    assert!(closed < 0.43 && open > 0.47, "{closed:.2} mm apart with the rule, {open:.2} without");
    assert_eq!(setting(&line(&SQUARE, true, 3.0, MITER, &[]), CLOSED_BENDS).as_deref(), Some("true"));
    assert_eq!(setting(&line(&SQUARE, true, 3.0, MITER, &[(CORNERS_MITRED, "false")]), CLOSED_BENDS), None);
    assert_eq!(setting(&line(&SQUARE, true, 3.0, MITER, &[(CLOSED_BENDS, "false")]), CLOSED_BENDS).as_deref(), Some("false"), "its own");
}

#[test]
fn req_auto_235_an_area_s_columns_keep_their_bends() {
    // A ring drawn as an area, sewn as a satin column: no line, so nothing of the rule's.
    let hole: Vec<Pt> = ring(8.0).into_iter().rev().collect();
    let (made, _) = made(&columns(fill("area", &[&ring(11.0), &hole], &RED, &[])));
    assert!(
        !made.is_empty() && made.iter().all(|e| e.params.get("satin_column") == Some("true") && e.params.get(CLOSED_BENDS).is_none()),
        "{made:?}"
    );
}

/// A circle of `radius` round (30, 30), by 60 points.
fn ring(radius: f64) -> Vec<Pt> {
    (0..60).map(|k| sin_cos(f64::from(k) * std::f64::consts::TAU / 60.0)).map(|(s, c)| (30.0 + radius * c, 30.0 + radius * s)).collect()
}

/// A disc of `radius` round (30, 30), filled in blue, automatic.
fn disc(id: &str, radius: f64) -> Element {
    automatic(fill(id, &[&ring(radius)], &BLUE, &[]))
}

/// How far the bends of `line` open outside, in percent, as digitizing sets it in a
/// design of `under`, the line and `after`, in that order.
fn open_over(under: Vec<Element>, line: Element, after: Vec<Element>) -> Option<String> {
    let id = line.id.clone();
    let design = Design::new([under, vec![line], after].concat(), DesignSettings::default()).unwrap();
    let (elements, _) = digitized(&design, &Budget::DEFAULT);
    elements.iter().find(|element| element.id == id).unwrap().params.get(BEND_OPEN).map(str::to_string)
}

#[test]
fn req_auto_236_a_line_over_a_fill_opens_its_bends_a_little() {
    let circle = |params: &[(&str, &str)]| line(&ring(8.0), true, 3.0, Join::Round, params);
    let opened = Some("15".to_string());
    // Over a larger disc, and on the edge of one, where only its inner edge lies on the fill.
    assert_eq!(open_over(vec![disc("under", 14.0)], circle(&[]), Vec::new()), opened);
    assert_eq!(open_over(vec![disc("under", 8.0)], circle(&[]), Vec::new()), opened);
    // Its inner edge lies 6.5 mm from the middle: a disc that reaches past it, and one that doesn't.
    assert_eq!(open_over(vec![disc("under", 6.8)], circle(&[]), Vec::new()), opened);
    assert_eq!(open_over(vec![disc("under", 6.2)], circle(&[]), Vec::new()), None);
    // Over cloth, over a disc inside it that it doesn't touch, and under a fill its bends stay closed.
    assert_eq!(open_over(Vec::new(), circle(&[]), Vec::new()), None);
    assert_eq!(open_over(vec![disc("under", 5.0)], circle(&[]), Vec::new()), None);
    assert_eq!(open_over(Vec::new(), circle(&[]), vec![disc("after", 5.0)]), None);
    // Nor over the base layer alone, which sews across an area's hole here: it lies under everything.
    let hole: Vec<Pt> = ring(10.0).into_iter().rev().collect();
    let holed = automatic(fill("under", &[&ring(22.0), &hole], &BLUE, &[("auto_base_keep_holes", "false")]));
    assert_eq!(open_over(vec![holed], circle(&[]), Vec::new()), None);
    // A straight line over a fill along three quarters of it, and along a quarter.
    let straight = || line(&[(10.0, 30.0), (50.0, 30.0)], false, 3.0, Join::Round, &[]);
    let reaching = |x: f64| automatic(fill("under", &[&[(5.0, 25.0), (x, 25.0), (x, 35.0), (5.0, 35.0)]], &BLUE, &[]));
    assert_eq!(open_over(vec![reaching(40.0)], straight(), Vec::new()), opened);
    assert_eq!(open_over(vec![reaching(20.0)], straight(), Vec::new()), None);
    // A line with mitred corners is looked at where its rails run: over a disc past its corners, and one inside it.
    let square = || line(&[(24.0, 24.0), (36.0, 24.0), (36.0, 36.0), (24.0, 36.0)], true, 3.0, MITER, &[]);
    assert_eq!(open_over(vec![disc("under", 14.0)], square(), Vec::new()), opened);
    assert_eq!(open_over(vec![disc("under", 4.0)], square(), Vec::new()), None);
    // Its own setting stays, and with the rule off a line has every column's.
    assert_eq!(open_over(vec![disc("under", 14.0)], circle(&[(BEND_OPEN, "3")]), Vec::new()).as_deref(), Some("3"));
    assert_eq!(open_over(vec![disc("under", 14.0)], circle(&[(CORNERS_MITRED, "false")]), Vec::new()).as_deref(), Some("25"));
}

#[test]
fn req_auto_236_a_ring_over_a_fill_sews_thinner_with_every_stitch_from_edge_to_edge() {
    // A ring 2 mm wide round a circle 10 mm across, on a disc 24 mm across.
    let sewn = |own: &[(&str, &str)]| {
        let plan = planned(vec![disc("under", 12.0), line(&ring(5.0), true, 2.0, Join::Round, own)]).plan.unwrap();
        // The ring's own: the disc's rows have needle points there too.
        let own = |s: &&stitchcraft_plan::Stitch| s.origin.element.is_some_and(|e| plan.elements[e.index()].as_str() == "line");
        let ends = |radius: f64| -> Vec<Pt> {
            let tops = plan.stitches().filter(own).filter(|s| s.origin.role == Role::Top).map(|s| (s.at.x() - 30.0, s.at.y() - 30.0));
            tops.filter(|q| (hypot(q.0, q.1) - radius).abs() < 0.1).collect()
        };
        let area = fabric::thickness(&plan, &fabric::Limits { warn_fills: 2.5, ..fabric::Limits::DEFAULT }).thick.area;
        (area, ends(6.0), ends(4.0))
    };
    let ((thin, outside, inside), (thick, closed, _)) = (sewn(&[]), sewn(&[(BEND_OPEN, "0")]));
    assert!(thin < thick, "{thin:.2} mm² at 2.5 fills or more, {thick:.2} closed");
    assert!(outside.len() < closed.len() && inside.len().abs_diff(outside.len()) <= 3, "{} outside, {} inside", outside.len(), inside.len());
    let mut apart: Vec<f64> = outside.windows(2).map(|two| hypot(two[0].0 - two[1].0, two[0].1 - two[1].1)).collect();
    apart.sort_by(f64::total_cmp);
    assert!(apart[apart.len() * 9 / 10] < 0.49, "{apart:?}");
}

/// How far `q` lies outside what a line of half width `half` paints along the closed or open `points`, its joins sharp up
/// to 4 half widths: past its sides, but for a corner's point, which lies between the 2 sides carried on.
fn outside(q: Pt, points: &[Pt], closed: bool, half: f64) -> f64 {
    let count = points.len();
    let sides = if closed { count } else { count - 1 };
    let unit = |a: Pt, b: Pt| ((b.0 - a.0) / apart(a, b), (b.1 - a.1) / apart(a, b));
    let mut least = f64::MAX;
    for k in 0..sides {
        let (a, b) = (points[k], points[(k + 1) % count]);
        let way = unit(a, b);
        let on = ((q.0 - a.0) * way.0 + (q.1 - a.1) * way.1).clamp(0.0, apart(a, b));
        least = least.min(apart(q, (a.0 + way.0 * on, a.1 + way.1 * on)) - half);
        if closed || k + 1 < sides {
            let next = unit(b, points[(k + 2) % count]);
            let off = |way: Pt| ((q.0 - b.0) * way.1 - (q.1 - b.1) * way.0).abs() - half;
            if apart(q, b) < 4.0 * half + 2.0 {
                least = least.min(off(way).max(off(next)));
            }
        }
    }
    least
}

/// Points along the circle through angle `from` to `to`, in degrees, of `radius` round (`x`, 30), 40 to it.
fn arc_of(x: f64, radius: f64, from: f64, to: f64) -> Vec<Pt> {
    (0..=40).map(|k| sin_cos((from + (to - from) * f64::from(k) / 40.0).to_radians())).map(|(s, c)| (x + radius * c, 30.0 + radius * s)).collect()
}

/// A crescent open to the right, its tips `half` degrees to each side of there on a circle of radius 16 mm round (30, 30),
/// and hollowed from them by `deep` millimetres.
fn crescent(half: f64, deep: f64) -> Vec<Pt> {
    let (s, c) = sin_cos(half.to_radians());
    let (x, up) = (30.0 + 16.0 * c, 16.0 * s);
    let radius = (up * up + deep * deep) / (2.0 * deep);
    let turn = to_degrees(atan2(up, deep - radius));
    let mut points = arc_of(30.0, 16.0, half, 360.0 - half);
    points.extend(arc_of(x - deep + radius, radius, -turn, turn - 360.0)[1..40].iter().copied());
    points
}

#[test]
fn req_auto_233_no_stitch_of_a_line_leaves_what_it_paints() {
    // A closed line's 2 tips can lie either side of an open middle, which nothing sews across: neither the tops nor an
    // underlay.
    let star: Vec<Pt> = (0..10)
        .map(|k| (sin_cos(f64::from(k) * std::f64::consts::PI / 5.0), if k % 2 == 0 { 14.0 } else { 6.0 }))
        .map(|((s, c), r)| (30.0 + r * s, 30.0 - r * c))
        .collect();
    let drop: Vec<Pt> = std::iter::once((30.0, 8.0)).chain(arc_of(30.0, 9.0, -20.0, 200.0)).collect();
    // 2 round lobes with a notch between them, and a point below.
    let heart: Vec<Pt> =
        std::iter::once((30.0, 48.0)).chain(arc_of(22.0, 8.0, 160.0, 360.0)).chain(arc_of(38.0, 8.0, 180.0, 380.0).split_off(1)).collect();
    // Crescents whose stitches lean for most of the way beside their tips, 2 that end more bluntly, and other lines.
    let shapes = [
        ("a crescent", crescent(50.0, 18.0), true, 4.0),
        ("a slim crescent", crescent(60.0, 18.0), true, 4.0),
        ("a wide line's crescent", crescent(60.0, 15.0), true, 5.0),
        ("a blunt crescent", crescent(30.0, 8.0), true, 3.0),
        ("a thin line's crescent", crescent(40.0, 12.0), true, 1.5),
        ("a star", star, true, 3.0),
        ("a heart", heart, true, 3.0),
        ("a drop", drop, true, 4.0),
        ("a V", vec![(20.0, 12.0), (30.0, 45.0), (40.0, 12.0)], false, 5.0),
    ];
    let mut far = Vec::new();
    for (name, points, closed, width) in &shapes {
        let plan = planned(vec![line(points, *closed, *width, MITER, &[])]).plan.unwrap();
        let along = plan.sewn_stitches().iter().flat_map(|s| (0..=10).map(|k| s.from.lerp(s.to, f64::from(k) / 10.0))).collect::<Vec<_>>();
        let most = along.iter().map(|q| outside((q.x(), q.y()), points, *closed, width / 2.0)).fold(f64::MIN, f64::max);
        // Pull compensation lays the edges 0.4 mm farther out, and nothing sews a millimetre past them.
        if most > 1.4 {
            far.push(format!("{name}: {most:.1} mm"));
        }
    }
    assert!(far.is_empty(), "sewn outside: {far:?}");
}
