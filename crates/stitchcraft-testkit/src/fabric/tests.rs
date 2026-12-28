use std::f64::consts::PI;

use stitchcraft_core::ElementId;
use stitchcraft_engine::design::{Cap, DesignSettings};
use stitchcraft_plan::{ColorBlock, ElementRef, Provenance, Rgb, StitchKind, Thread};

use super::likeness::{KEPT, Part};
use super::*;
use crate::designs::{BLUE, RED, automatic, fill, line, p, widened};

/// A run of needle points, each sewn, or `None` for a jump to the next.
type Run = Vec<Option<(f64, f64)>>;

/// A plan of `blocks`, each a thread and its run.
fn plan(blocks: &[(&Thread, Run)]) -> StitchPlan {
    let origin = Provenance::new(ElementRef::from_index(0).unwrap(), Role::Top);
    let blocks = blocks
        .iter()
        .map(|(thread, points)| {
            let mut stitches = Vec::new();
            let mut jump = false;
            for point in points {
                match point {
                    None => jump = true,
                    Some((x, y)) => {
                        let kind = if std::mem::take(&mut jump) { StitchKind::Jump } else { StitchKind::Normal };
                        stitches.push(stitchcraft_plan::Stitch { at: p(*x, *y), kind, origin });
                        if kind == StitchKind::Jump {
                            stitches.push(stitchcraft_plan::Stitch { at: p(*x, *y), kind: StitchKind::Normal, origin });
                        }
                    }
                }
            }
            ColorBlock { thread: (*thread).clone(), stitches }
        })
        .collect();
    StitchPlan { blocks, elements: vec![ElementId::new("a").unwrap()] }
}

/// Rows 0.25 mm apart from y = `top` to `bottom`, each from x = `left` to `right` and back the next, as the
/// needle points of one run.
fn rows(left: f64, right: f64, top: f64, bottom: f64) -> Run {
    let count = crate::metrics::index(((bottom - top) / 0.25).round());
    (0..=count)
        .flat_map(|k| {
            let y = top + 0.25 * k as f64;
            if k % 2 == 0 { [Some((left, y)), Some((right, y))] } else { [Some((right, y)), Some((left, y))] }
        })
        .collect()
}

#[test]
fn the_sheets_thick_area_counts_from_3_fills_whatever_the_warnings_limit() {
    // 3 layers of rows 0.25 mm apart sew between 3 and 4 fills: under the warning's limit of 4, where the
    // sheet's row read 0, and thick by the sheet's measure.
    let thrice: Run = (0..3).flat_map(|_| rows(0.0, 10.0, 0.0, 10.0)).collect();
    let sewn = plan(&[(&RED, thrice)]);
    let report = thickness(&sewn, &Limits::DEFAULT);
    assert!(report.fills.value > THICK_FILLS && report.fills.value < Limits::DEFAULT.warn_fills, "{}", report.fills.value);
    assert_eq!(report.thick.area, 0.0);
    assert!(thick_area(&sewn) > 50.0, "{}", thick_area(&sewn));
    // One layer is under 3 fills: nothing is thick.
    assert_eq!(thick_area(&plan(&[(&RED, rows(0.0, 10.0, 0.0, 10.0))])), 0.0);
}

/// A design of `elements`, its origin where the coordinates are.
fn design(elements: Vec<Element>) -> Design {
    Design::new(elements, DesignSettings { origin: Some(p(0.0, 0.0)), ..DesignSettings::default() }).unwrap()
}

/// A square `side` millimetres wide from (`x`, `y`), a fill sewn in `thread`.
fn square(id: &str, (x, y): (f64, f64), side: f64, thread: &Thread) -> Element {
    fill(id, &[&[(x, y), (x + side, y), (x + side, y + side), (x, y + side)]], thread, &[])
}

#[test]
fn rows_that_cover_a_square_leave_no_fabric_and_a_gap_in_them_leaves_a_patch() {
    let square = design(vec![square("square", (0.0, 0.0), 10.0, &RED)]);
    let whole = unsewn(&square, &plan(&[(&RED, rows(0.0, 10.0, 0.0, 10.0))]));
    assert_eq!((whole.largest, whole.patches, whole.share, whole.at), (0.0, 0, 0.0, None));
    // The rows from y = 4.25 to 5.75 jump from x = 3 to x = 7: the thread leaves 3.6 by 1.6 mm bare, its
    // corners rounded by the disc a thread across.
    let mut gapped = Vec::new();
    for pair in rows(0.0, 10.0, 0.0, 10.0).chunks(2) {
        let (Some(a), Some(b)) = (pair[0], pair[1]) else { continue };
        if (4.2..5.8).contains(&a.1) {
            let (from, to) = if a.0 < b.0 { (3.0, 7.0) } else { (7.0, 3.0) };
            gapped.extend([Some(a), Some((from, a.1)), None, Some((to, a.1)), Some(b)]);
        } else {
            gapped.extend([Some(a), Some(b)]);
        }
    }
    let gap = unsewn(&square, &plan(&[(&RED, gapped)]));
    assert_eq!(gap.patches, 1);
    assert!((gap.largest - (3.6 * 1.6 - (4.0 - PI) * 0.04)).abs() < 0.15, "{gap:?}");
    assert!((gap.share - gap.largest / 100.0).abs() < 0.002, "{gap:?}");
    let at = gap.at.unwrap();
    assert!((at.min().x() - 3.2).abs() < 0.06 && (at.max().y() - 5.8).abs() < 0.06, "{at:?}");
    // Nothing sewn, the whole square is one patch.
    let bare = unsewn(&square, &plan(&[(&RED, Vec::new())]));
    assert!((bare.largest - 100.0).abs() < 0.5 && bare.share > 0.99, "{bare:?}");
}

#[test]
fn a_sliver_narrower_than_a_thread_beside_a_running_stitch_is_no_patch() {
    // A line 0.9 mm wide with a round cap, run along its middle: 0.25 mm of it is bare either side, and the
    // caps beyond its ends, narrower than a thread.
    let running = plan(&[(&RED, vec![Some((0.0, 0.0)), Some((10.0, 0.0))])]);
    let narrow = design(vec![widened(line("line", (0.0, 0.0), 10.0, &RED, &[]), 0.9)]);
    assert_eq!(unsewn(&narrow, &running).patches, 0);
    // 1.5 mm wide, 0.55 mm either side is bare: a patch along each side.
    let wide = design(vec![widened(line("line", (0.0, 0.0), 10.0, &RED, &[]), 1.5)]);
    let sides = unsewn(&wide, &running);
    assert_eq!(sides.patches, 2, "{sides:?}");
    assert!((sides.largest - 0.55 * 10.0).abs() < 0.6, "{sides:?}");
}

#[test]
fn a_line_paints_its_caps_and_corners_as_drawn() {
    // Nothing sewn: the line's whole area is bare, a band 1 mm wide and 10 mm long, past its ends as its cap
    // reaches, a half disc each with a round cap and half a square with a square one.
    let bare = |cap: Cap| {
        let element = widened(line("line", (0.0, 0.0), 10.0, &RED, &[]), 1.0);
        let Shape::Stroke { path, width, join, .. } = element.shape else { panic!() };
        unsewn(&design(vec![Element { shape: Shape::Stroke { path, width, join, cap }, ..element }]), &plan(&[(&RED, Vec::new())])).largest
    };
    // The disc a thread across rounds a butt or a square end's corners, (4 - π) 0.2² mm² each.
    let corners = 4.0 * (4.0 - PI) * 0.04;
    assert!((bare(Cap::Butt) - (10.0 - corners)).abs() < 0.1, "{}", bare(Cap::Butt));
    assert!((bare(Cap::Round) - (10.0 + PI / 4.0)).abs() < 0.1, "{}", bare(Cap::Round));
    assert!((bare(Cap::Square) - (11.0 - corners)).abs() < 0.1, "{}", bare(Cap::Square));
    // A path that turns a corner is round there, and a closed one at each corner.
    let corner = Element {
        shape: Shape::Stroke {
            path: crate::designs::polylines(&[&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]]),
            width: stitchcraft_core::Mm::new(1.0).unwrap(),
            join: Join::Round,
            cap: Cap::Butt,
        },
        ..line("corner", (0.0, 0.0), 1.0, &RED, &[])
    };
    // 2 bands 10 mm by 1 mm that share a square of 0.5 by 0.5 mm, and the quarter of the round corner's disc
    // that lies outside both.
    let turned = unsewn(&design(vec![corner.clone()]), &plan(&[(&RED, Vec::new())])).largest;
    assert!((turned - (20.0 - 0.25 + PI / 16.0 - corners)).abs() < 0.15, "{turned}");
    // Round a rectangle 10 mm by 6 mm: a band 1 mm wide, its outer corners round and its inner ones square,
    // the rectangle grown by half a millimetre less the rectangle shrunk by as much.
    let Shape::Stroke { width, join, cap, .. } = corner.shape else { panic!() };
    let rectangle = crate::designs::rings(&[&[(0.0, 0.0), (10.0, 0.0), (10.0, 6.0), (0.0, 6.0)]]);
    let ring = Element { shape: Shape::Stroke { path: rectangle, width, join, cap }, ..corner };
    let round = unsewn(&design(vec![ring]), &plan(&[(&RED, Vec::new())])).largest;
    let band = (60.0 + 32.0 * 0.5 + PI * 0.25) - 9.0 * 5.0;
    assert!((round - band).abs() < 0.15, "{round} {band}");
}

#[test]
fn the_background_is_bare_fabric_but_for_what_shows_of_it_inside_the_picture() {
    // A white square 40 mm wide under a red ring round (20, 20), 20 mm across round a hole 10 mm across, all
    // automatic: the square is the picture's background, and the ring's hole shows it inside the picture.
    let disc = |r: f64| {
        (0..72)
            .map(|k| {
                (20.0 + r * stitchcraft_core::math::cos(f64::from(k) * PI / 36.0), 20.0 + r * stitchcraft_core::math::sin(f64::from(k) * PI / 36.0))
            })
            .collect::<Vec<_>>()
    };
    let (outer, mut inner) = (disc(10.0), disc(5.0));
    inner.reverse();
    let ring = automatic(fill("ring", &[&outer, &inner], &RED, &[]));
    let picture = design(vec![automatic(square("backdrop", (0.0, 0.0), 40.0, &Thread::new(Rgb::new(255, 255, 255)))), ring.clone()]);
    // Nothing sewn: the ring and its hole are bare, but not the backdrop round the ring.
    let bare = unsewn(&picture, &plan(&[(&RED, Vec::new())]));
    assert!((bare.largest - PI * 100.0).abs() < 2.0, "{bare:?}");
    // Without the backdrop, the hole shows no colour.
    let alone = unsewn(&design(vec![ring.clone()]), &plan(&[(&RED, Vec::new())]));
    assert!((alone.largest - PI * 75.0).abs() < 2.0, "{alone:?}");
    // Sewn with settings, the backdrop is no background: all of it is bare.
    let drawn = design(vec![square("backdrop", (0.0, 0.0), 40.0, &BLUE), Element { automatic: false, ..ring }]);
    let all = unsewn(&drawn, &plan(&[(&RED, Vec::new())]));
    assert!((all.largest - 1600.0).abs() < 2.0, "{all:?}");
}

#[test]
fn a_stitch_that_shows_on_another_colour_is_astray() {
    // A red square and a blue one beside it, each sewn in rows.
    let squares = design(vec![square("red", (0.0, 0.0), 10.0, &RED), square("blue", (10.0, 0.0), 10.0, &BLUE)]);
    let (red, blue) = (rows(0.0, 10.0, 0.125, 9.875), rows(10.0, 20.0, 0.125, 9.875));
    // The rows only step along the edge where they meet, a quarter of a millimetre at a time.
    let neat = astray(&squares, &plan(&[(&RED, red.clone()), (&BLUE, blue.clone())]));
    assert!(neat.stitches.is_empty() && neat.longest <= 0.3 && neat.jumps.is_empty(), "{neat:?}");
    // A red running stitch across the blue square after it is sewn shows on it for 5 mm, and a red stitch
    // 0.45 mm into it, as a satin column's reaches past its rail, doesn't count.
    let mut over = red;
    over.extend([None, Some((9.0, 5.1)), Some((10.45, 5.1)), None, Some((5.0, 5.1)), Some((15.0, 5.1))]);
    let travel = astray(&squares, &plan(&[(&BLUE, blue.clone()), (&RED, over.clone())]));
    assert_eq!(travel.stitches, [[p(5.0, 5.1), p(15.0, 5.1)]]);
    assert!((travel.longest - 5.0).abs() < 0.06, "{travel:?}");
    // The jumps to its stitches leave threads on a machine that cuts none.
    assert_eq!(travel.jumps.len(), 2);
    // Sewn before the blue rows, the blue covers it.
    let hidden = astray(&squares, &plan(&[(&RED, over), (&BLUE, blue)]));
    assert!(hidden.stitches.is_empty() && hidden.longest < 0.6, "{hidden:?}");
    // Past the squares, on bare fabric, it shows too: 2 mm of it is astray, and half a millimetre isn't.
    let out = |to: f64| astray(&squares, &plan(&[(&RED, vec![Some((5.0, 5.0)), Some((to, 5.0))])])).stitches.len();
    assert_eq!((out(-2.0), out(-0.5)), (1, 0));
}

/// The needle points `points` of the element at place `element` in the plan, sewn one after another in the
/// role `role`.
fn sewn(points: &[(f64, f64)], element: usize, role: Role) -> Vec<stitchcraft_plan::Stitch> {
    let origin = Provenance::new(ElementRef::from_index(element).unwrap(), role);
    points.iter().map(|&(x, y)| stitchcraft_plan::Stitch { at: p(x, y), kind: StitchKind::Normal, origin }).collect()
}

/// A plan of `blocks`, each a thread and its stitches, of elements with the ids `ids`.
fn blocks(blocks: Vec<(&Thread, Vec<stitchcraft_plan::Stitch>)>, ids: &[&str]) -> StitchPlan {
    let blocks = blocks.into_iter().map(|(thread, stitches)| ColorBlock { thread: thread.clone(), stitches }).collect();
    StitchPlan { blocks, elements: ids.iter().map(|id| ElementId::new(*id).unwrap()).collect() }
}

/// Rows across the square `side` millimetres wide from x = `left`, y = 0, inset by half a row, as needle
/// points.
fn across(left: f64, side: f64) -> Vec<(f64, f64)> {
    rows(left, left + side, 0.125, side - 0.125).into_iter().flatten().collect()
}

#[test]
fn a_move_from_one_element_to_the_next_is_counted_apart_from_their_stitches() {
    // Red squares either side of a blue one, the blue sewn first. The red thread sews the left square's rows,
    // then on to the right square's, across the blue: a move.
    let squares =
        design(vec![square("left", (0.0, 0.0), 10.0, &RED), square("middle", (10.0, 0.0), 10.0, &BLUE), square("right", (20.0, 0.0), 10.0, &RED)]);
    let red = [sewn(&across(0.0, 10.0), 0, Role::Top), sewn(&across(20.0, 10.0), 2, Role::Top)].concat();
    let moved = astray(&squares, &blocks(vec![(&BLUE, sewn(&across(10.0, 10.0), 1, Role::Top)), (&RED, red)], &["left", "middle", "right"]));
    assert_eq!(moved.moves, [[p(0.0, 9.875), p(20.0, 0.125)]]);
    assert!(moved.stitches.is_empty() && moved.longest <= 0.3, "{moved:?}");
}

#[test]
fn an_underlay_stitch_is_astray_wherever_it_shows() {
    // A red square's rows, and an underlay row across its middle: sewn after the rows it shows, on its own
    // colour, and so does the stitch to it.
    let red = design(vec![square("red", (0.0, 0.0), 10.0, &RED)]);
    let (top, under) = (sewn(&across(0.0, 10.0), 0, Role::Top), sewn(&[(1.0, 5.0), (9.0, 5.0)], 0, Role::Underlay));
    let shown = astray(&red, &blocks(vec![(&RED, [top.clone(), under.clone()].concat())], &["red"]));
    assert_eq!(shown.stitches, [[p(0.0, 9.875), p(1.0, 5.0)], [p(1.0, 5.0), p(9.0, 5.0)]]);
    // Sewn before them, the rows cover it.
    let hidden = astray(&red, &blocks(vec![(&RED, [under, top].concat())], &["red"]));
    assert!(hidden.stitches.is_empty() && hidden.moves.is_empty(), "{hidden:?}");
}

#[test]
fn a_travel_stitch_is_astray_on_another_colour_and_not_on_its_own() {
    // A red square and a blue one beside it, and a red travel stitch over each after their rows.
    let squares = design(vec![square("red", (0.0, 0.0), 10.0, &RED), square("blue", (10.0, 0.0), 10.0, &BLUE)]);
    let blue = sewn(&across(10.0, 10.0), 1, Role::Top);
    let travelled = |to: &[(f64, f64)]| {
        let red = [sewn(&across(0.0, 10.0), 0, Role::Top), sewn(to, 0, Role::Travel)].concat();
        astray(&squares, &blocks(vec![(&BLUE, blue.clone()), (&RED, red)], &["red", "blue"]))
    };
    let own = travelled(&[(1.0, 5.0), (9.0, 5.0)]);
    assert!(own.stitches.is_empty() && own.longest <= 0.3, "{own:?}");
    let other = travelled(&[(9.0, 5.0), (15.0, 5.0)]);
    assert_eq!(other.stitches, [[p(9.0, 5.0), p(15.0, 5.0)]]);
}

#[test]
fn a_strip_of_bare_fabric_a_thread_wide_is_a_gap_and_no_patch() {
    let square = design(vec![square("square", (0.0, 0.0), 10.0, &RED)]);
    let whole = cover(&square, &plan(&[(&RED, rows(0.0, 10.0, 0.0, 10.0))]), GAP);
    assert_eq!((whole.gaps, whole.open_gaps, whole.bare, whole.open, whole.slits, whole.at), (0, 0, 0.0, 0.0, 0.0, None));
    assert!((whole.design - 100.0).abs() < 0.5 && whole.bare_share() == 0.0 && whole.shapes.is_empty(), "{whole:?}");
    // Rows up to y = 4.75 and from y = 5.55: their threads' edges lie 0.4 mm apart, a strip of 8 pixels.
    let mut split = rows(0.0, 10.0, 0.0, 4.75);
    split.push(None);
    split.extend(rows(0.0, 10.0, 5.55, 10.05));
    let split = plan(&[(&RED, split)]);
    assert_eq!(unsewn(&square, &split).patches, 0);
    let strip = cover(&square, &split, GAP);
    assert_eq!((strip.gaps, strip.open_gaps), (1, 1), "{strip:?}");
    // Of the strip's 10 mm, the design's edge takes 0.2 mm at each end.
    assert!((strip.bare - 3.84).abs() < 0.01 && (strip.in_gaps - 3.84).abs() < 0.1 && strip.largest == strip.in_gaps, "{strip:?}");
    assert!((strip.bare_share() - 0.0384).abs() < 0.001 && strip.open == strip.bare, "{strip:?}");
    assert_eq!(strip.shapes, vec![("square".to_string(), strip.bare)]);
    let at = strip.at.unwrap();
    assert!((at.min().y() - 4.975).abs() < 0.001 && (at.max().y() - 5.325).abs() < 0.001, "{at:?}");
    // A disc a thread across, 9 pixels, doesn't fit in the strip, and the strip is no gap that wide.
    assert_eq!(cover(&square, &split, THREAD).gaps, 0);
    // One row less, the strip is 0.65 mm wide, and a gap by either disc.
    let mut wider = rows(0.0, 10.0, 0.0, 4.5);
    wider.push(None);
    wider.extend(rows(0.0, 10.0, 5.55, 10.05));
    assert_eq!(cover(&square, &plan(&[(&RED, wider)]), THREAD).gaps, 1);
}

#[test]
fn a_slit_narrower_than_a_thread_is_the_designs_and_an_underlay_leaves_fabric_bare_but_not_open() {
    let pair = |apart: f64| design(vec![square("a", (0.0, 0.0), 10.0, &RED), square("b", (10.0 + apart, 0.0), 12.0, &BLUE)]);
    let nothing = blocks(Vec::new(), &["a", "b"]);
    // 0.3 mm apart, the slit between the squares, 10 mm long, is the design's, and 1 mm apart it is fabric.
    let near = cover(&pair(0.3), &nothing, GAP);
    assert!((near.slits - 3.0).abs() < 0.2 && (near.design - 247.0).abs() < 1.0, "{near:?}");
    // Nothing is sewn: all of the design is bare but its edge, 0.2 mm along an outline of 68.6 mm.
    assert!((near.bare - (247.0 - 0.2 * 68.6)).abs() < 1.0 && near.open == near.bare && near.gaps == 1, "{near:?}");
    assert_eq!(near.shapes.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["b", "a", "between shapes"]);
    let far = cover(&pair(1.0), &nothing, GAP);
    assert!(far.slits == 0.0 && (far.design - 244.0).abs() < 1.0 && far.gaps == 2, "{far:?}");
    // The picture paints more blue than red. Of 2 colours as large, the one painted first comes first.
    let colours = |design: &Design| painted(design, &nothing).into_iter().map(|(colour, _)| colour).collect::<Vec<_>>();
    assert_eq!(colours(&pair(1.0)), [BLUE.color, RED.color]);
    let even = design(vec![square("a", (0.0, 0.0), 10.0, &RED), square("b", (11.0, 0.0), 10.0, &BLUE)]);
    assert_eq!(colours(&even), [RED.color, BLUE.color]);
    assert!((painted(&even, &nothing)[0].1 - 100.0).abs() < 0.5);
    // An underlay's rows cover the red square: no top stitch does, so it is bare, and nothing of it is open.
    let rows: Vec<(f64, f64)> = rows(0.0, 10.0, 0.0, 10.0).into_iter().flatten().collect();
    let under = cover(&even, &blocks(vec![(&RED, sewn(&rows, 0, Role::Underlay))], &["a", "b"]), GAP);
    assert!((under.bare - 2.0 * 9.6 * 9.6).abs() < 0.5 && (under.open - 9.6 * 9.6).abs() < 0.5, "{under:?}");
    assert_eq!((under.gaps, under.open_gaps), (2, 1), "{under:?}");
    assert_eq!(Cover { design: 0.0, ..under }.bare_share(), 0.0);
}

#[test]
fn a_cover_faults_each_gap_that_is_no_sliver_and_a_bare_share_over_its_limit() {
    let rules = crate::designs::rules();
    // A design of 1,000 mm² with `gaps`, each its area and how far inside the outline its farthest place
    // without the base layer lies, `bare` mm² bare, and `base` mm² over the base layer.
    let cover = |gaps: &[(f64, f64)], bare: f64, base: f64| Cover {
        design: 1000.0,
        slits: 0.0,
        bare,
        gaps: gaps.len(),
        in_gaps: gaps.iter().map(|gap| gap.0).sum(),
        largest: gaps.iter().map(|gap| gap.0).fold(0.0, f64::max),
        at: None,
        open: 0.0,
        open_gaps: 0,
        places: gaps.iter().map(|gap| (Rect::around([p(1.0, 2.0), p(2.0, 4.0)]).unwrap(), gap.0, "fur".to_string())).collect(),
        beyond: gaps.iter().map(|gap| gap.1).collect(),
        base,
        shapes: Vec::new(),
    };
    // A gap of 0.4 mm² over the base layer is a sliver, and one a pixel larger is not. A gap with a place the
    // base layer isn't under is one in the rim, 0.4 mm and a pixel wide, and not further inside.
    let slivers = cover(&[(0.4025, 0.0), (0.4, 0.0), (0.3, 0.45), (0.2, 0.46), (0.1, f64::INFINITY), (0.0025, 0.0)], 2.0, 900.0);
    assert_eq!((slivers.slivers(&rules), slivers.at_the_rim(&rules)), (vec![0.4, 0.3, 0.0025], 1));
    assert_eq!(
        slivers.faults(&rules),
        [
            "a gap of 0.403 mm² at (1.5, 3.0) in fur: larger than a sliver of 0.4 mm²",
            "a gap of 0.200 mm² at (1.5, 3.0) in fur: no base layer under all of it",
            "a gap of 0.100 mm² at (1.5, 3.0) in fur: no base layer under all of it"
        ]
    );
    // A base layer that lies outside the design's outline leaves no rim but the pixel.
    let mut outside = crate::designs::rules();
    outside.auto_base_offset_mm = stitchcraft_core::Mm::new(0.5).unwrap();
    assert_eq!((cover(&[(0.3, 0.05)], 0.0, 900.0).slivers(&outside), cover(&[(0.3, 0.06)], 0.0, 900.0).slivers(&outside)), (vec![0.3], Vec::new()));
    // Over the base layer the top thread may leave 0.5 % of the design bare, and no more.
    assert_eq!((cover(&[], 5.0, 900.0).limit(&rules), cover(&[], 5.0, 900.0).faults(&rules)), (0.005, Vec::new()));
    assert_eq!(cover(&[], 5.01, 900.0).faults(&rules), ["0.501 % of the design bare, 5.01 of 1000 mm², over 0.500 %"]);
    // A design without a base layer may leave 0.15 % bare, and a sliver fails it, in the rim too.
    assert_eq!((cover(&[], 1.5, 0.0).limit(&rules), cover(&[], 1.5, 0.0).faults(&rules)), (BARE, Vec::new()));
    assert_eq!(cover(&[], 1.51, 0.0).faults(&rules), ["0.151 % of the design bare, 1.51 of 1000 mm², over 0.150 %"]);
    let bare = cover(&[(0.1, 0.3)], 0.0, 0.0);
    assert_eq!(
        (bare.faults(&rules), bare.at_the_rim(&rules)),
        (vec!["a gap of 0.100 mm² at (1.5, 3.0) in fur: no base layer under all of it".to_string()], 0)
    );
    // A design that paints nothing has no share bare.
    assert_eq!(Cover { design: 0.0, ..cover(&[], 0.0, 0.0) }.faults(&rules), Vec::<String>::new());
}

#[test]
fn a_hole_sewn_round_stays_open_and_one_sewn_over_shows_its_shapes_thread() {
    // A red square 10 mm wide with a hole 4 mm wide in its middle, on a blue field drawn first.
    let hole = [(3.0, 3.0), (3.0, 7.0), (7.0, 7.0), (7.0, 3.0)];
    let field = square("field", (-2.0, -2.0), 14.0, &BLUE);
    let ring = fill("ring", &[&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], &hole], &RED, &[]);
    let picture = design(vec![field, ring]);
    // The field's rows everywhere, then the ring's round the hole: the hole shows the field but for half a
    // thread along each edge, where the ring's thread spreads into it.
    let mut ring_rows = rows(0.0, 10.0, 0.0, 2.75);
    ring_rows.push(None);
    ring_rows.extend(rows(0.0, 3.0, 3.0, 7.0));
    ring_rows.push(None);
    ring_rows.extend(rows(7.0, 10.0, 3.0, 7.0));
    ring_rows.push(None);
    ring_rows.extend(rows(0.0, 10.0, 7.25, 10.0));
    let open = shown(&picture, &plan(&[(&BLUE, rows(-2.0, 12.0, -2.0, 12.0)), (&RED, ring_rows)]));
    let [field, ring] = open.as_slice() else { panic!("{open:?}") };
    assert!(field.holes.is_empty() && (field.open_share() - 1.0).abs() < 1e-12 && field.largest_gap() == 0.0, "{field:?}");
    let [(drawn, shows)] = ring.holes.as_slice() else { panic!("{ring:?}") };
    assert!((drawn - 16.0).abs() < 0.3 && *shows > 0.8 * drawn && *shows < *drawn, "{ring:?}");
    assert!(ring.gaps.is_empty() && ring.notches.is_empty() && ring.other < 0.5 && (ring.area - 84.0).abs() < 0.5, "{ring:?}");
    // The ring's rows across the hole close it: its thread shows there, not the field's.
    let closed = shown(&picture, &plan(&[(&BLUE, rows(-2.0, 12.0, -2.0, 12.0)), (&RED, rows(0.0, 10.0, 0.0, 10.0))]));
    assert!(closed[1].open_share() < 0.01, "{closed:?}");
    // Rows of the ring that stop 1 mm short of its right edge leave a gap and a notch inside its outline.
    let cut = shown(&picture, &plan(&[(&BLUE, rows(-2.0, 12.0, -2.0, 12.0)), (&RED, rows(0.0, 9.0, 0.0, 10.0))]));
    let ring = &cut[1];
    assert!(ring.gaps.len() == 1 && ring.largest_gap() > 7.0 && ring.notches.len() == 1 && ring.other > 7.0, "{ring:?}");
    let at = ring.gaps[0].0;
    assert!(at.min().x() > 9.0 && at.max().x() < 10.0, "{at:?}");
}

/// A red field 20 mm wide with a blue eye 1.2 mm wide in its middle, drawn over it.
fn face() -> Design {
    design(vec![square("field", (0.0, 0.0), 20.0, &RED), square("eye", (9.4, 9.4), 1.2, &BLUE)])
}

#[test]
fn req_auto_093_a_part_lost_shows_however_small_it_is() {
    // Sewn as drawn: the field's rows, then the eye's, over them.
    let kept = likeness(&face(), &plan(&[(&RED, rows(0.0, 20.0, 0.0, 20.0)), (&BLUE, rows(9.4, 10.6, 9.4, 10.6))]));
    assert_eq!(kept.likeness(), 1.0, "{kept:?}");
    let [field, eye] = kept.colours.as_slice() else { panic!("{kept:?}") };
    assert_eq!((field.thread, field.parts, field.kept, eye.thread, eye.parts, eye.kept), (RED.color, 1, 1, BLUE.color, 1, 1));
    assert!((field.area - 398.56).abs() < 0.5 && (eye.area - 1.44).abs() < 0.1 && eye.shown == 1.0, "{kept:?}");
    // The eye merged into the field: 0.36 % of the picture's area, and half its likeness, the
    // field's colour kept and the eye's lost.
    let merged = likeness(&face(), &plan(&[(&RED, rows(0.0, 20.0, 0.0, 20.0))]));
    assert_eq!(merged.likeness(), 0.5, "{merged:?}");
    let lost: Vec<&Part> = merged.lost().collect();
    let [eye] = lost.as_slice() else { panic!("{merged:?}") };
    assert_eq!((eye.colour, eye.shown, merged.colours[1].shown, merged.colours[1].likeness()), (BLUE.color, 0.0, 0.0, 0.0));
    assert!((eye.at.min().x() - 9.425).abs() < 1e-9 && (eye.at.max().y() - 10.575).abs() < 1e-9, "{eye:?}");
    assert!((merged.colours[0].shown - 1.0).abs() < 1e-12 && merged.colours[0].likeness() == 1.0, "{merged:?}");
}

#[test]
fn req_auto_093_a_change_that_keeps_every_part_scores_the_same() {
    let drawn = likeness(&face(), &plan(&[(&RED, rows(0.0, 20.0, 0.0, 20.0)), (&BLUE, rows(9.4, 10.6, 9.4, 10.6))]));
    // The eye's rows half a millimetre short of its right edge, and the field's 1 mm short of its left one: the shares
    // shown move, the parts kept don't.
    let moved = likeness(&face(), &plan(&[(&RED, rows(1.0, 20.0, 0.0, 20.0)), (&BLUE, rows(9.4, 10.1, 9.4, 10.6))]));
    assert_eq!(moved.likeness(), drawn.likeness());
    assert_eq!(moved.parts.iter().map(Part::kept).collect::<Vec<_>>(), [true, true]);
    assert!(moved.colours[0].shown < 0.99 && moved.colours[1].shown < 1.0, "{moved:?}");
}

#[test]
fn req_auto_093_a_line_run_along_its_middle_is_kept_and_one_too_narrow_for_a_thread_is_no_part() {
    let field = || square("field", (-5.0, -5.0), 20.0, &BLUE);
    let running = || plan(&[(&BLUE, rows(-5.0, 15.0, -5.0, 15.0)), (&RED, vec![Some((0.0, 0.0)), Some((10.0, 0.0))])]);
    // 1.6 mm wide, its core is 1.2 mm wide, and a running stitch shows its colour within half a thread on 0.8
    // mm of it.
    let wide = likeness(&design(vec![field(), widened(line("line", (0.0, 0.0), 10.0, &RED, &[]), 1.6)]), &running());
    let run = &wide.parts[1];
    assert!(run.kept() && run.colour == RED.color && (run.shown - 0.8 / 1.2).abs() < 0.05, "{wide:?}");
    // 0.3 mm wide, no disc a thread across fits in it: its colour has no part, and nothing to lose. Nor has a
    // square smaller than the smallest area sewn, 0.9 mm wide.
    let thin = likeness(&design(vec![field(), widened(line("line", (0.0, 0.0), 10.0, &RED, &[]), 0.3)]), &running());
    assert_eq!((thin.parts.len(), thin.colours[1].parts, thin.colours[1].likeness(), thin.likeness()), (1, 0, 1.0, 1.0));
    assert!(thin.colours[1].area > 2.5, "{thin:?}");
    let speck = likeness(&design(vec![field(), square("speck", (4.5, 4.5), 0.9, &RED)]), &running());
    assert_eq!((speck.parts.len(), speck.colours[1].parts), (1, 0));
    let square = likeness(&design(vec![field(), square("square", (4.5, 4.5), 1.0, &RED)]), &running());
    assert_eq!((square.parts.len(), square.colours[1].parts), (2, 1));
}

#[test]
fn req_auto_093_a_part_is_kept_from_half_of_it_shown() {
    let part = |shown: f64| Part { colour: RED.color, area: 1.0, shown, at: Rect::around([p(0.0, 0.0)]).unwrap() };
    assert!(part(KEPT).kept() && !part(KEPT - 1e-9).kept() && KEPT == 0.5);
    let colour = |parts: usize, kept: usize| likeness::Colour { thread: RED.color, area: 1.0, shown: 1.0, parts, kept };
    assert_eq!((colour(0, 0).likeness(), colour(4, 3).likeness()), (1.0, 0.75));
    let none = Likeness { colours: Vec::new(), parts: Vec::new() };
    assert_eq!(none.likeness(), 1.0);
    let two = Likeness { colours: vec![colour(4, 3), colour(2, 0)], parts: vec![part(0.25), part(0.5)] };
    assert_eq!((two.likeness(), two.lost().count()), (0.375, 1));
}

#[test]
fn a_likeness_map_draws_each_part_kept_in_its_colour_and_each_lost_one_red() {
    let merged = plan(&[(&RED, rows(0.0, 20.0, 0.0, 20.0))]);
    let (width, height, pixels) = likeness::map(&face(), &merged, 1, None);
    assert_eq!(pixels.len(), width * height);
    let colours = |pixels: &[[u8; 3]]| pixels.iter().copied().collect::<std::collections::BTreeSet<[u8; 3]>>();
    let all = colours(&pixels);
    let (red, blue) = ([RED.color.r, RED.color.g, RED.color.b], [BLUE.color.r, BLUE.color.g, BLUE.color.b]);
    assert!(all.contains(&[230, 0, 0]) && all.contains(&red) && !all.contains(&blue), "{all:?}");
    // A map of the eye's colour alone draws the field pale grey, and every 2nd pixel each way of it a quarter
    // as many.
    let (half, _, eye) = likeness::map(&face(), &merged, 2, Some(BLUE.color));
    assert_eq!(half, width.div_ceil(2));
    assert_eq!(colours(&eye).into_iter().collect::<Vec<_>>(), [[230, 0, 0], [235, 235, 235], [255, 255, 255]]);
}
