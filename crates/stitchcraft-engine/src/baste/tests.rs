//! A square of stitches, and the line round it.

use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{ColorBlock, Rgb, Thread};

use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// A plan in 2 threads, a jump and a square `wide` and `tall`, its middle at `middle`.
fn square([wide, tall]: [f64; 2], middle: Point) -> StitchPlan {
    let at = |dx: f64, dy: f64| p(middle.x() + dx * wide / 2.0, middle.y() + dy * tall / 2.0);
    let origin = Provenance::new(ElementRef::from_index(0).unwrap(), Role::Top);
    let entry = |kind: StitchKind, at: Point| Stitch { at, kind, origin };
    let corners = [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)];
    let block = |red: u8| ColorBlock {
        thread: Thread::new(Rgb::new(red, 0, 0)),
        stitches: std::iter::once(entry(StitchKind::Jump, corners[0])).chain(corners.map(|at| entry(StitchKind::Normal, at))).collect(),
    };
    StitchPlan { blocks: vec![block(200), block(100)], elements: vec![ElementId::new("square").unwrap()] }
}

/// The entries the line added before `plan`, whose other entries are all as they were.
fn added(plan: &StitchPlan, profile: &MachineProfile, middle: Point) -> Vec<Stitch> {
    let (with, said) = basted(plan.clone(), profile, middle);
    assert_eq!(said, None);
    let more = with.blocks[0].stitches.len() - plan.blocks[0].stitches.len();
    let mut without = with;
    let line: Vec<Stitch> = without.blocks[0].stitches.drain(..more).collect();
    // Each of its stitches names it.
    assert_eq!(without.elements.pop().unwrap().as_str(), "basting-line");
    let (_, stitches) = line.split_last().unwrap();
    assert!(stitches.iter().all(|entry| entry.origin.element.unwrap().index() == 1));
    assert_eq!(&without, plan, "in the design's first thread, and nothing else changes");
    line
}

#[test]
fn req_baste_001_a_line_of_long_stitches_goes_once_round_the_design_and_is_cut_from_it() {
    let plan = square([40.0, 20.0], p(0.0, 0.0));
    let line = added(&plan, REFERENCE, p(0.0, 0.0));
    let kinds: Vec<StitchKind> = line.iter().map(|entry| entry.kind).collect();
    // This machine cuts nothing by itself, so it stops for the person to.
    assert_eq!((kinds[0], kinds[kinds.len() - 1]), (StitchKind::Jump, StitchKind::Stop));
    let sewn: Vec<Point> = line.iter().filter(|entry| entry.kind == StitchKind::Normal).map(|entry| entry.at).collect();
    assert_eq!(sewn.len(), line.len() - 2);
    let around = Rect::around(sewn.iter().copied()).unwrap();
    assert_eq!((around.min(), around.max()), (p(-25.0, -15.0), p(25.0, 15.0)), "5 mm outside");
    // 50 mm in 9 stitches and 30 in 5, twice, and the first again.
    assert_eq!(sewn.len(), 1 + 2 * (9 + 5) + 1);
    assert_eq!((sewn[0], sewn[1], sewn[sewn.len() - 2]), (p(-25.0, -15.0), sewn[sewn.len() - 1], p(-25.0, -15.0)));
    for side in sewn.windows(2) {
        let long = side[0].distance(side[1]);
        assert!((5.0..=STITCH).contains(&long) && (side[0].x() == side[1].x() || side[0].y() == side[1].y()), "{long}");
    }
    assert!(line.iter().all(|entry| entry.origin.role != Role::Lock));
    // A machine that cuts gets a cut, and one that sews no stitch so long shorter ones.
    let cuts = MachineProfile { trims: TrimSupport::Command, max_stitch: stitchcraft_core::Mm::new(4.0).unwrap(), ..REFERENCE.clone() };
    let line = added(&plan, &cuts, p(0.0, 0.0));
    assert_eq!((line.last().unwrap().kind, line.len()), (StitchKind::Trim, 2 + 1 + 2 * (13 + 8) + 1));
}

#[test]
fn req_baste_001_the_line_lies_nearer_in_a_hoop_with_less_room_and_is_left_out_where_there_is_none() {
    // The hoop is 130 mm wide and 180 tall.
    let origin = p(0.0, 0.0);
    let gap = |size: [f64; 2], at: Point, middle: Point| {
        let line = added(&square(size, at), REFERENCE, middle);
        let around = Rect::around(line.iter().map(|entry| entry.at)).unwrap();
        ((around.width() - size[0]) * 5.0).round() / 10.0
    };
    assert_eq!([gap([124.0, 20.0], origin, origin), gap([20.0, 172.0], origin, origin)], [3.0, 4.0]);
    // The least there is.
    assert_eq!(gap([127.0, 20.0], origin, origin), NEAREST);
    // It goes by where the design lies in the hoop, on each side of it.
    for (x, y) in [(43.0, 0.0), (-43.0, 0.0), (0.0, 68.0), (0.0, -68.0)] {
        assert_eq!(gap([40.0; 2], p(x, y), origin), 2.0, "{x}, {y}");
        assert_eq!(gap([40.0; 2], p(x, y), p(x, y)), 5.0, "{x}, {y}");
    }
    for size in [[127.5, 20.0], [20.0, 178.0]] {
        let plan = square(size, origin);
        let (same, said) = basted(plan.clone(), REFERENCE, origin);
        assert_eq!((same, said.map(|said| said.code)), (plan, Some(Code::BastingLeftOut)));
    }
    let nothing = StitchPlan { blocks: Vec::new(), elements: Vec::new() };
    assert_eq!(basted(nothing.clone(), REFERENCE, origin), (nothing, None));
}

#[test]
fn req_baste_001_the_line_has_a_name_of_its_own_and_a_finished_design_gets_no_names() {
    let mut plan = square([40.0, 20.0], p(0.0, 0.0));
    plan.elements.extend(["basting-line", "basting-line-2"].map(|id| ElementId::new(id).unwrap()));
    let (with, _) = basted(plan, REFERENCE, p(0.0, 0.0));
    assert_eq!(with.elements.last().unwrap().as_str(), "basting-line-3");
    let mut finished = square([40.0, 20.0], p(0.0, 0.0));
    finished.elements.clear();
    let (with, _) = basted(finished, REFERENCE, p(0.0, 0.0));
    assert!(with.elements.is_empty() && with.blocks[0].stitches[1].origin.element.is_none());
}
