//! The measures a patch's border goes by: the ground stitches cover, the band round a line, a rectangle's corners and the size of a design in a room.

use stitchcraft_plan::{PlanBuilder, Provenance, Role};

use super::*;
use crate::design::{DesignSettings, FillRule};

const TOP: Provenance = Provenance::plan(Role::Top);

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// Whether `found` and `wanted` are the same to a millionth of a millimetre.
fn near(found: &[f64], wanted: &[f64]) -> bool {
    found.len() == wanted.len() && found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-6)
}

/// A rectangle from (`x0`, `y0`) to (`x1`, `y1`).
fn block([x0, y0, x1, y1]: [f64; 4]) -> Polygon {
    Polygon { outline: [(x0, y0), (x0, y1), (x1, y1), (x1, y0), (x0, y0)].map(|(x, y)| p(x, y)).to_vec(), holes: Vec::new() }
}

/// A plan with stitches from the first of `needle` to each next.
fn sewn(needle: &[(f64, f64)]) -> StitchPlan {
    let mut plan = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
    for (x, y) in needle {
        plan.stitch(p(*x, *y), TOP);
    }
    plan.finish()
}

/// The ground that `plan` covers.
fn ground(plan: &StitchPlan) -> Vec<Polygon> {
    covered(plan, &mut Budget::DEFAULT.meter()).unwrap()
}

#[test]
fn a_colour_is_as_light_as_the_eye_sees_its_parts() {
    assert_eq!(light(Rgb::new(1, 2, 3)), 299 + 2 * 587 + 3 * 114);
}

#[test]
fn stitches_cover_every_square_on_their_way_and_no_other() {
    // Squares are 0.4 mm a side round multiples of 0.4 mm, so the ground of a stitch goes half of one past its ends.
    for [from, to] in [[(12.0, 20.0), (16.0, 20.0)], [(12.0, 20.0), (12.0, 28.0)], [(16.0, 28.0), (12.0, 20.0)]] {
        let ground = ground(&sewn(&[from, to]));
        // Squares of a slanted stitch may meet at a corner alone.
        assert!(ground.len() == 1 || from.0 != to.0 && from.1 != to.1, "{from:?} to {to:?}: one piece");
        let wanted = [from.0.min(to.0) - 0.2, from.1.min(to.1) - 0.2, from.0.max(to.0) + 0.2, from.1.max(to.1) + 0.2];
        assert!(near(&box_of(&ground).unwrap(), &wanted), "{from:?} to {to:?}: {:?}", box_of(&ground));
    }
    // The way of a jump stays bare.
    let mut plan = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
    plan.stitch(p(0.0, 0.0), TOP);
    plan.stitch(p(4.0, 0.0), TOP);
    plan.jump(p(20.0, 0.0), TOP);
    plan.stitch(p(24.0, 0.0), TOP);
    let mut parts: Vec<[f64; 4]> = ground(&plan.finish()).iter().filter_map(|part| box_of(std::slice::from_ref(part))).collect();
    parts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert!(parts.len() == 2 && near(&parts.concat(), &[-0.2, -0.2, 4.2, 0.2, 19.8, -0.2, 24.2, 0.2]), "{parts:?}");
    // What a ring of stitches goes round is inside the patch.
    let ring = ground(&sewn(&[(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0), (0.0, 0.0)]));
    assert!(ring.len() == 1 && ring[0].holes.is_empty(), "{ring:?}");
    // A cell a step: one shorter than a cell takes one, and the first stitch, from where the needle is, none.
    assert_eq!([0.0, 0.1, 0.4, 1.0, 4.1].map(stitch_steps), [0, 1, 1, 3, 11]);
    assert_eq!(runs(&BTreeSet::from([-2, -1, 0, 3, 5, 6])), [[-2, 0], [3, 3], [5, 6]]);
}

#[test]
fn a_line_s_side_covers_the_rectangle_half_its_width_round_it() {
    let corners = band([p(1.0, 2.0), p(4.0, 6.0)], 2.0).unwrap();
    let found: Vec<f64> = corners.iter().flat_map(|p| [p.x(), p.y()]).collect();
    assert!(near(&found, &[1.2, 0.6, -0.4, 1.8, 3.8, 7.4, 5.4, 6.2]), "{found:?}");
    assert_eq!(band([p(1.0, 2.0), p(1.0, 2.0)], 2.0), None);
}

#[test]
fn a_rectangle_round_a_narrow_design_is_as_far_outside_it_as_round_a_wide_one() {
    // With how round its corners are: a border 4 mm wide turns in 6 mm, and in less where the design leaves less room.
    for ([x0, y0, x1, y1], radius) in [([10.0, 10.0, 12.0, 40.0], 4.0), ([10.0, 10.0, 40.0, 12.0], 4.0), ([10.0, 10.0, 60.0, 50.0], 6.0)] {
        let ring = rectangle(&[block([x0, y0, x1, y1])], 3.5, 4.0, [0.0; 2], &mut Budget::DEFAULT.meter()).unwrap().unwrap();
        let points: Vec<Point> = std::iter::once(ring.start).chain(ring.segments.iter().flat_map(|s| s.points())).collect();
        let found = box_of(&[Polygon { outline: points, holes: Vec::new() }]).unwrap();
        let wanted = [x0 - 3.5, y0 - 3.5, x1 + 3.5, y1 + 3.5];
        assert!(found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 0.02), "{found:?}, not {wanted:?}");
        // The corner of the box is as far from a round corner as from its circle.
        let corner = p(x0 - 3.5, y0 - 3.5);
        let nearest = ring.segments.iter().flat_map(|s| s.points()).map(|p| p.distance(corner)).fold(f64::INFINITY, f64::min);
        let away = radius * (std::f64::consts::SQRT_2 - 1.0);
        assert!((nearest - away).abs() < 0.2, "{nearest}, not {away}");
    }
}

#[test]
fn req_patch_001_a_patch_is_no_smaller_than_its_least_and_what_is_in_it_stays_in_its_middle() {
    let mm = |mm: f64| Mm::new(mm).unwrap();
    // 20 mm wide and 10 mm high round (30, 45). The border takes 11 mm of the patch each way, and its middle line lies 2 mm inside its edge.
    let design = [block([20.0, 40.0, 40.0, 50.0])];
    let edge = |shape: PatchShape, least: Option<[f64; 2]>| {
        let patch = Patch { shape, width: mm(4.0), gap: mm(1.5), thread: None, fabric: false, least: least.map(|least| least.map(mm)) };
        let thread = Thread::new(Rgb::new(0, 0, 0));
        let made = round_all(&design, std::iter::once(&thread), &patch, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
        let Shape::Stroke { path, .. } = made.shape else { panic!("a border is a line") };
        let [x0, y0, x1, y1] = box_of(&[Polygon { outline: path.points().collect(), holes: Vec::new() }]).unwrap();
        [x0 - 2.0, y0 - 2.0, x1 + 2.0, y1 + 2.0]
    };
    let rectangle = |least| edge(PatchShape::Rectangle, least);
    let close = |found: [f64; 4], wanted: [f64; 4]| found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 0.05);
    assert!(close(rectangle(None), [14.5, 34.5, 45.5, 55.5]) && rectangle(Some([5.0, 9.0])) == rectangle(None));
    // Each side by itself: 60 mm across, and 41 down.
    assert!(close(rectangle(Some([60.0, 5.0])), [0.0, 34.5, 60.0, 55.5]), "{:?}", rectangle(Some([60.0, 5.0])));
    assert!(close(rectangle(Some([5.0, 41.0])), [14.5, 24.5, 45.5, 65.5]), "{:?}", rectangle(Some([5.0, 41.0])));
    // A circle goes by the larger.
    for least in [[50.0, 8.0], [8.0, 50.0]] {
        assert!(close(edge(PatchShape::Circle, Some(least)), [5.0, 20.0, 55.0, 70.0]), "{:?}", edge(PatchShape::Circle, Some(least)));
    }
    assert_eq!(edge(PatchShape::Circle, Some([30.0; 2])), edge(PatchShape::Circle, None));
}

#[test]
fn an_outline_follows_a_quarter_of_the_longer_side_and_a_border_can_turn_in_it() {
    assert!(near(&[bays([100.0, 40.0], 4.0), bays([40.0, 60.0], 4.0), bays([8.0, 12.0], 4.0)], &[25.0, 15.0, 6.0]));
    assert!(near(&sides([10.0, 20.0, 70.0, 50.0]), &[60.0, 30.0]), "wherever it lies");
}

#[test]
fn an_outline_goes_once_round_one_part_and_round_parts_apart() {
    let of = |parts: &[Polygon]| {
        let ring = outline(parts, 3.5, 4.0, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
        let points = std::iter::once(ring.start).chain(ring.segments.iter().flat_map(|s| s.points())).collect();
        box_of(&[Polygon { outline: points, holes: Vec::new() }]).unwrap()
    };
    let round = |found: [f64; 4], wanted: [f64; 4]| found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 0.2);
    let (left, right) = (block([0.0, 0.0, 10.0, 10.0]), block([60.0, 0.0, 70.0, 10.0]));
    assert!(round(of(std::slice::from_ref(&left)), [-3.5, -3.5, 13.5, 13.5]));
    assert!(round(of(&[left, right]), [-3.5, -3.5, 73.5, 13.5]));
}

#[test]
fn req_patch_002_the_side_of_a_design_that_fills_the_room_first_says_its_size() {
    // 20 mm wide and 10 mm high, away from the origin.
    let line = line(&block([30.0, 50.0, 50.0, 60.0]).outline).unwrap();
    let mut params = ParamSet::new();
    params.set("fill_method", "auto_fill");
    let fill = Element {
        id: ElementId::new("block").unwrap(),
        name: None,
        shape: Shape::Fill { path: Path { subpaths: vec![line] }, rule: FillRule::EvenOdd, gradient: None },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        params,
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    };
    let design = Design::new(vec![fill], DesignSettings::default()).unwrap();
    let patch =
        Patch { shape: PatchShape::Rectangle, width: Mm::new(4.0).unwrap(), gap: Mm::new(1.5).unwrap(), thread: None, fabric: false, least: None };
    // The border takes 11 mm of the room each way.
    let times = |room| factor(&design, &patch, room, &Budget::DEFAULT).unwrap();
    assert!(near(&[times([51.0, 61.0]).unwrap(), times([111.0, 41.0]).unwrap()], &[2.0, 3.0]));
    assert_eq!(times([11.0, 61.0]), None, "the border alone fills it");
}

#[test]
fn req_patch_001_the_border_of_a_finished_design_goes_round_its_stitches_after_the_lines_of_its_fabric() {
    let square = sewn(&[(20.0, 40.0), (32.0, 40.0), (32.0, 52.0), (20.0, 52.0), (20.0, 40.0)]);
    let mut patch =
        Patch { shape: PatchShape::Circle, width: Mm::new(4.0).unwrap(), gap: Mm::new(1.5).unwrap(), thread: None, fabric: false, least: None };
    let made = round_stitches(&square, &patch, &Budget::DEFAULT).unwrap();
    let [Element { shape: Shape::Stroke { path, .. }, .. }] = made.as_slice() else { panic!("{made:?}") };
    let points: Vec<Point> = path.points().collect();
    // Its ends lie on the circle: 12.4 mm of squares across, and 3.5 mm from their corner to the border's middle, round (26, 46).
    let radius = 6.2 * std::f64::consts::SQRT_2 + 3.5;
    let found = box_of(&[Polygon { outline: points, holes: Vec::new() }]).unwrap();
    assert!(near(&found, &[26.0 - radius, 46.0 - radius, 26.0 + radius, 46.0 + radius]), "{found:?}");
    // It starts at the top and goes to the right first.
    let ring = &path.subpaths[0];
    let first = ring.segments[0].points().last().unwrap();
    assert!(near(&[ring.start.x(), ring.start.y(), first.x(), first.y()], &[26.0, 46.0 - radius, 26.0 + radius, 46.0]), "{ring:?}");
    patch.fabric = true;
    let made = round_stitches(&square, &patch, &Budget::DEFAULT).unwrap();
    assert_eq!((made.len(), made.last().map(|last| last.id.as_str())), (3, Some("patch-border")));
    assert_eq!(round_stitches(&sewn(&[]), &patch, &Budget::DEFAULT).unwrap(), [], "nothing to go round");
}
