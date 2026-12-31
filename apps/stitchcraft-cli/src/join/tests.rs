//! Plans written here, joined and looked at one entry at a time.

use stitchcraft_plan::{invariants, profiles};

use super::*;

const RED: Rgb = Rgb::new(0xc0, 0, 0);
const BLUE: Rgb = Rgb::new(0, 0, 0xc0);
const GREEN: Rgb = Rgb::new(0, 0xc0, 0);

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn entry(kind: StitchKind, x: f64, y: f64) -> Stitch {
    Stitch { at: p(x, y), kind, origin: Provenance::plan(Role::Top) }
}

/// A plan with a part in each of `threads`: the frame moves in 2 jumps to x = 10 at the part's own height, 10 mm further down each
/// time, and sews 2 stitches of 2 mm.
fn plan(threads: &[Rgb]) -> StitchPlan {
    let block = |(place, rgb): (usize, &Rgb)| {
        let y = place as f64 * 10.0;
        let jumps = [entry(StitchKind::Jump, 5.0, y), entry(StitchKind::Jump, 10.0, y)];
        let stitches = jumps.into_iter().chain([10.0, 12.0, 14.0].map(|x| entry(StitchKind::Normal, x, y))).collect();
        ColorBlock { thread: Thread::new(*rgb), stitches }
    };
    StitchPlan { blocks: threads.iter().enumerate().map(block).collect(), elements: Vec::new() }
}

fn rect(corners: [(f64, f64); 2]) -> Rect {
    Rect::around(corners.map(|(x, y)| p(x, y))).unwrap()
}

/// The thread of each part, and where its needle goes down first.
fn order(plan: &StitchPlan) -> Vec<(Rgb, f64, f64)> {
    let first = |block: &ColorBlock| block.stitches.iter().find(|entry| entry.kind == StitchKind::Normal).unwrap().at;
    plan.blocks.iter().map(|block| (block.thread.color, first(block).x(), first(block).y())).collect()
}

#[test]
fn req_cli_069_the_added_design_lies_on_the_side_asked_so_far_from_the_first() {
    // 4 mm across and 10 mm down, and 4 mm across and 20 mm down.
    let (first, added) = (plan(&[RED, BLUE]), plan(&[RED, BLUE, RED]));
    let there = sewn_box(&first).unwrap();
    let on = |place: Place| {
        let here = sewn_box(&placed(&first, added.clone(), place)).unwrap();
        (here.center().x() - there.center().x(), here.center().y() - there.center().y(), touch(there, here))
    };
    assert_eq!(on(Place::Beside(Side::Below, 3.0)), (0.0, 18.0, false));
    assert_eq!(on(Place::Beside(Side::Above, 3.0)), (0.0, -18.0, false));
    assert_eq!(on(Place::Beside(Side::Left, 3.0)), (-7.0, 0.0, false));
    assert_eq!(on(Place::Beside(Side::Right, 3.0)), (7.0, 0.0, false));
    assert_eq!(on(Place::Beside(Side::On, 3.0)), (0.0, 0.0, true));
    assert_eq!(on(Place::At([1.0, -2.5])), (1.0, -2.5, true));
    assert!(on(Place::Beside(Side::Below, 0.0)).2 && on(Place::Beside(Side::Right, -1.0)).2);
}

#[test]
fn boxes_touch_when_they_have_a_point_in_common() {
    let first = rect([(0.0, 0.0), (10.0, 10.0)]);
    for (corners, touches) in [
        ([(10.0, 0.0), (20.0, 10.0)], true),
        ([(10.1, 0.0), (20.0, 10.0)], false),
        ([(-9.0, 0.0), (-0.1, 10.0)], false),
        ([(-9.0, -9.0), (0.0, 0.0)], true),
        ([(0.0, 10.1), (10.0, 20.0)], false),
        ([(0.0, -9.0), (10.0, -0.1)], false),
        ([(2.0, 2.0), (3.0, 3.0)], true),
    ] {
        let other = rect(corners);
        assert_eq!((touch(first, other), touch(other, first)), (touches, touches), "{corners:?}");
    }
}

#[test]
fn req_cli_069_the_added_design_sews_last_where_the_2_touch() {
    let after = joined(plan(&[RED, BLUE]), plan(&[RED, GREEN]), false, TrimSupport::Command);
    assert_eq!(order(&after).iter().map(|part| part.0).collect::<Vec<_>>(), [RED, BLUE, RED, GREEN]);
    // A part that follows the one before it in its own file keeps the 2 jumps it had.
    let jumps: Vec<usize> = after.blocks.iter().map(|block| block.stitches.iter().filter(|entry| entry.kind == StitchKind::Jump).count()).collect();
    assert_eq!(jumps, [1, 2, 1, 2]);
    // Its first thread is on the machine already when it is the first design's last.
    let after = joined(plan(&[RED, BLUE]), plan(&[BLUE, GREEN]), false, TrimSupport::Command);
    assert_eq!(order(&after).iter().map(|part| part.0).collect::<Vec<_>>(), [RED, BLUE, GREEN]);
}

#[test]
fn req_cli_069_designs_apart_put_a_thread_on_the_machine_once_and_keep_each_its_own_order() {
    let threads = |first: &[Rgb], added: &[Rgb]| {
        let after = joined(plan(first), moved(plan(added), [40.0, 0.0]), true, TrimSupport::Command);
        // A plan read from a file has no elements to name (REQ-PLAN-007).
        let broken: Vec<_> = invariants::check(&after, profiles::REFERENCE).into_iter().filter(|v| v.requirement != "REQ-PLAN-007").collect();
        assert_eq!(broken, []);
        // Each design's own parts sew in its order: their first stitches go down the cloth.
        for own in [10.0, 50.0] {
            let of = |entry: &&Stitch| entry.kind == StitchKind::Normal && (entry.at.x() - own).abs() < 0.01;
            let downward: Vec<f64> = after.stitches().filter(of).map(|entry| entry.at.y()).collect();
            assert!(downward.is_sorted() && downward.len() == if own == 10.0 { first.len() } else { added.len() }, "{downward:?}");
        }
        after.blocks.iter().map(|block| block.thread.color).collect::<Vec<_>>()
    };
    assert_eq!(threads(&[RED, BLUE, GREEN], &[BLUE]), [RED, BLUE, GREEN]);
    assert_eq!(threads(&[RED, BLUE, GREEN], &[RED, GREEN]), [RED, BLUE, GREEN]);
    // Blue comes before red in the added one, so its red can't sew with the first's.
    assert_eq!(threads(&[RED, BLUE], &[BLUE, RED]), [RED, BLUE, RED]);
    // One that finds no thread sews before the next that does, or last.
    assert_eq!(threads(&[RED, BLUE], &[GREEN, BLUE]), [RED, GREEN, BLUE]);
    assert_eq!(threads(&[RED], &[GREEN, BLUE]), [RED, GREEN, BLUE]);
    // In a thread both have, the first design's part sews before the added one's.
    let after = joined(plan(&[RED, BLUE]), moved(plan(&[GREEN, BLUE]), [40.0, 0.0]), true, TrimSupport::Command);
    let sewn: Vec<f64> = after.blocks[2].stitches.iter().filter(|entry| entry.kind == StitchKind::Normal).map(|entry| entry.at.x()).collect();
    assert_eq!(sewn, [10.0, 12.0, 14.0, 50.0, 52.0, 54.0]);
    assert_eq!(threads(&[RED, BLUE, RED], &[RED, BLUE, RED]), [RED, BLUE, RED]);
}

#[test]
fn req_cli_069_the_needle_goes_down_where_both_designs_have_it_with_the_thread_cut_between() {
    let (first, added) = (plan(&[RED, BLUE]), moved(plan(&[RED]), [40.0, 0.0]));
    for (trims, cut) in [(TrimSupport::Command, StitchKind::Trim), (TrimSupport::None, StitchKind::Stop)] {
        let after = joined(first.clone(), added.clone(), true, trims);
        assert_eq!(order(&after), [(RED, 10.0, 0.0), (BLUE, 10.0, 10.0)]);
        let kinds: Vec<_> = after.blocks[0].stitches.iter().map(|entry| (entry.kind, entry.at.x())).collect();
        let sewn = |x: f64| [x, x + 2.0, x + 4.0].map(|x| (StitchKind::Normal, x));
        // One jump leads to each part, in place of the 2 it had.
        let expected = [&[(StitchKind::Jump, 10.0)][..], &sewn(10.0), &[(cut, 14.0), (StitchKind::Jump, 50.0)], &sewn(50.0)].concat();
        assert_eq!(kinds, expected);
        assert!(after.sewn_stitches().iter().all(|sewn| sewn.length() == 2.0), "no thread runs between the 2");
    }
}

#[test]
fn a_part_that_sewed_on_from_the_one_before_starts_where_its_own_file_had_the_needle() {
    // The frame moves to the second part at the end of the first, as some programs write it, and home at the end of the file.
    let mut first = plan(&[RED, BLUE]);
    first.blocks[1].stitches.drain(..2);
    first.blocks[0].stitches.push(entry(StitchKind::Jump, 9.0, 10.0));
    let mut home = first.clone();
    home.blocks[1].stitches.push(entry(StitchKind::Jump, 0.0, 0.0));
    assert_eq!(sewn_box(&home), sewn_box(&first), "going home is no part of the design");

    let after = joined(home, moved(plan(&[RED]), [40.0, 0.0]), true, TrimSupport::Command);
    let [red, blue] = &after.blocks[..] else { panic!("{after:?}") };
    assert!(red.stitches.iter().all(|entry| entry.at != p(9.0, 10.0)), "the frame goes to the added part instead");
    assert_eq!((blue.stitches[0].kind, blue.stitches[0].at), (StitchKind::Jump, p(9.0, 10.0)));
    // Nothing follows the first design's last part, so its file ends as it did.
    assert_eq!(blue.stitches.last().unwrap().at, Point::ORIGIN);
    // A design follows another from its own start.
    let mut added = plan(&[GREEN]);
    added.blocks[0].stitches.drain(..2);
    let after = joined(plan(&[RED]), moved(added, [40.0, 0.0]), false, TrimSupport::Command);
    assert_eq!((after.blocks[1].stitches[0].kind, after.blocks[1].stitches[0].at), (StitchKind::Jump, Point::ORIGIN));
}

#[test]
fn a_joined_design_lies_in_the_middle_of_the_hoop_on_the_grid_of_a_file() {
    let mut odd = plan(&[RED, BLUE]);
    odd.blocks[0].stitches.push(entry(StitchKind::Normal, 14.3, 0.0));
    let sewn = sewn_box(&centred(odd)).unwrap();
    assert!(sewn.center().x().abs() <= 0.05 + 1e-9 && sewn.center().y() == 0.0, "{sewn:?}");
    assert!([sewn.min().x(), sewn.max().x()].iter().all(|x| ((x * 10.0).round() / 10.0 - x).abs() < 1e-12), "{sewn:?}");
    let nothing = StitchPlan::default();
    assert_eq!(centred(nothing.clone()), nothing);
    assert_eq!(placed(&nothing, plan(&[RED]), Place::At([5.0, 5.0])), plan(&[RED]), "beside nothing it stays");
    let on_its_side = sewn_box(&turned(plan(&[RED]), Turn::RIGHT)).unwrap();
    assert_eq!((on_its_side.width(), on_its_side.height()), (0.0, 4.0));
}

#[test]
fn threads_without_a_name_are_numbered_on_with_their_stops() {
    let mut nameless = plan(&[RED, RED]);
    nameless.blocks[0].stitches.push(entry(StitchKind::Stop, 14.0, 0.0));
    let names = numbered_on(nameless, 3).blocks.into_iter().map(|block| block.thread.name.unwrap()).collect::<Vec<_>>();
    assert_eq!(names, ["thread 4", "thread 6"]);
}

#[test]
fn a_distance_and_a_place_are_read_or_refused() {
    assert_eq!((distance(" -2.5 "), at("3, -4.5")), (Ok(-2.5), Ok([3.0, -4.5])));
    assert_eq!((distance("1000"), distance("-1000")), (Ok(1000.0), Ok(-1000.0)));
    for wrong in ["", "far", "1000.1", "-1001", "inf", "NaN"] {
        assert!(distance(wrong).is_err() && at(&format!("1,{wrong}")).is_err() && at(&format!("{wrong},1")).is_err(), "{wrong}");
    }
    assert!(at("5").is_err() && at("1,2,3").is_err());
}

#[test]
fn a_design_made_larger_keeps_its_middle() {
    // From (10, 0) to (14, 10), round (12, 5).
    let larger = sewn_box(&scaled(plan(&[RED, BLUE]), 110.0)).unwrap();
    assert_eq!(larger, rect([(9.8, -0.5), (14.2, 10.5)]));
}

#[test]
fn req_cli_079_designs_shown_together_lie_in_rows_apart_from_each_other() {
    // Squares of these sizes, each somewhere else.
    let square = |size: f64| {
        let corners = [(0.0, 0.0), (size, 0.0), (size, size)].map(|(x, y)| entry(StitchKind::Normal, x - size, y + 2.0 * size));
        StitchPlan { blocks: vec![ColorBlock { thread: Thread::new(RED), stitches: corners.to_vec() }], elements: Vec::new() }
    };
    let plans: Vec<StitchPlan> = [30.0, 10.0, 20.0, 10.0].map(square).to_vec();
    let rows = beside_each_other(plans);
    let boxes: Vec<Rect> =
        rows.blocks.iter().map(|block| sewn_box(&StitchPlan { blocks: vec![block.clone()], elements: Vec::new() }).unwrap()).collect();
    assert_eq!(boxes.iter().map(|sewn| sewn.width()).collect::<Vec<_>>(), [30.0, 10.0, 20.0, 10.0]);
    for (place, one) in boxes.iter().enumerate() {
        assert!(boxes.iter().skip(place + 1).all(|other| !touch(*one, *other)), "{boxes:?}");
    }
    let all = sewn_box(&rows).unwrap();
    // Each row starts at the left, and what is in one starts at one height: 30 and 10 mm, and then 20 and 10.
    let corners: Vec<(f64, f64)> = boxes.iter().map(|sewn| (sewn.min().x(), sewn.min().y())).collect();
    assert_eq!(corners, [(0.0, 0.0), (38.0, 0.0), (0.0, 38.0), (28.0, 38.0)]);
    assert!(boxes[0].min().y() < boxes[3].min().y() && all.width() < 60.0, "{boxes:?}");
    // One much wider than it is tall is the first of the first row.
    let wide = [(0.0, 0.0), (100.0, 0.0)].map(|(x, y)| entry(StitchKind::Normal, x, y)).to_vec();
    let wide = StitchPlan { blocks: vec![ColorBlock { thread: Thread::new(RED), stitches: wide }], elements: Vec::new() };
    assert_eq!(sewn_box(&beside_each_other(vec![wide])).unwrap().min().y(), 0.0);
    // 2 of 12 mm with 8 between them are as wide as the row may be: 32 mm, the root of twice 20 by 25.6.
    let tall = [(0.0, 0.0), (12.0, 0.0), (12.0, 17.6)].map(|(x, y)| entry(StitchKind::Normal, x, y)).to_vec();
    let tall = StitchPlan { blocks: vec![ColorBlock { thread: Thread::new(RED), stitches: tall }], elements: Vec::new() };
    let row = sewn_box(&beside_each_other(vec![tall.clone(), tall])).unwrap();
    assert_eq!((row.width(), row.height()), (32.0, 17.6));
    assert_eq!(beside_each_other(Vec::new()), StitchPlan { blocks: Vec::new(), elements: Vec::new() });
}
