//! How a line's corners are measured and its rails cut: each part of the work on lines small enough to say by hand what
//! it gives. How the corners sew is in `tests/suite/auto_mitre.rs`.

use stitchcraft_core::Budget;
use stitchcraft_core::math::sin_cos;

use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn close(a: Point, b: Point) -> bool {
    a.distance(b) < 1e-9
}

/// `points`, those of a closed line twice and back at its start, as [`Line`] holds them.
fn held(points: &[(f64, f64)], closed: bool) -> Vec<Point> {
    let once: Vec<Point> = points.iter().map(|&(x, y)| p(x, y)).collect();
    if closed { [&once[..], &once, &once[..1]].concat() } else { once }
}

/// The line `width` wide through `points` as [`held`], closed when it has a `start`, its corners drawn with `join`, its
/// pull compensation 0.4 mm.
fn line(points: &[Point], start: Option<f64>, width: f64, join: Join) -> Line<'_> {
    let along = Along::new(points, &mut meter()).unwrap();
    let total = if start.is_some() { along.length() / 2.0 } else { along.length() };
    Line { along, total, start, width, join, pull: 0.4 }
}

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

fn found(line: &Line) -> Vec<Corner> {
    corners(line, &mut meter()).unwrap()
}

const MITER: Join = Join::Miter { limit: 4.0 };

/// The corner at the origin, `along` its line, of a line that comes in along x and turns by `turn` degrees, to the left
/// when it is positive.
fn corner(along: f64, turn: f64, past: bool) -> Corner {
    let (s, c) = sin_cos(turn.to_radians());
    let (sin, cos) = sin_cos(turn.abs().to_radians() / 2.0);
    let outward = unit(Point::ORIGIN, p(1.0 - c, -s)).unwrap();
    Corner { at: Point::ORIGIN, along, ways: [(1.0, 0.0), (c, s)], outward, cos, sin, past }
}

/// Why `made` failed.
fn why<T>(made: &Result<T, Halt>) -> &'static str {
    match made {
        Err(Halt::Cant(why)) => why,
        Err(Halt::Spent(_)) => "spent",
        Ok(_) => "made",
    }
}

#[test]
fn req_auto_233_a_corner_is_where_a_line_turns_sharply_over_a_quarter_width() {
    let square = held(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)], false);
    let [one] = found(&line(&square, None, 4.0, MITER))[..] else { panic!("one corner") };
    assert!(close(one.at, p(10.0, 0.0)) && one.along == 10.0 && one.ways == [(1.0, 0.0), (0.0, 1.0)] && !one.past);
    let half = std::f64::consts::FRAC_1_SQRT_2;
    assert!((one.cos - half).abs() < 1e-9 && (one.sin - half).abs() < 1e-9 && (one.outward.0 - half).abs() < 1e-9 && one.outward.1 < 0.0);
    assert!(found(&line(&square, None, 4.0, Join::Miter { limit: 1.2 }))[0].past);
    // Half its turn is measured whichever way the line runs: here up both sides of a peak.
    let peak = held(&[(0.0, 0.0), (6.0, 8.0), (0.0, 16.0)], false);
    let [one] = found(&line(&peak, None, 4.0, MITER))[..] else { panic!("one corner") };
    assert!((one.cos - 0.8).abs() < 1e-9 && (one.sin - 0.6).abs() < 1e-9 && one.inner() == 1, "{} {}", one.cos, one.sin);
    // A tight curve of many small turns is none, however far it turns within a quarter width.
    let curve: Vec<(f64, f64)> = (0..=9).map(|k| sin_cos(f64::from(k * 10).to_radians())).map(|(s, c)| (10.0 + 0.3 * s, 0.3 - 0.3 * c)).collect();
    let curved = held(&[&[(0.0, 0.0)][..], &curve, &[(10.3, 10.0)]].concat(), false);
    assert!(found(&line(&curved, None, 4.0, MITER)).is_empty());
    // A closed line's corners are found once each.
    let ring = held(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], true);
    let at: Vec<f64> = found(&line(&ring, Some(0.0), 4.0, MITER)).iter().map(|c| c.along).collect();
    assert_eq!(at, [10.0, 20.0, 30.0, 40.0]);
}

#[test]
fn req_auto_233_a_corner_s_ways_are_taken_over_a_quarter_width() {
    // The line comes to its corner over a last hair 0.5 mm long. Its way there is taken over a millimetre.
    let hair = held(&[(0.0, 0.0), (9.6, 0.3), (10.0, 0.0), (10.0, 10.0)], false);
    let [one] = found(&line(&hair, None, 4.0, MITER))[..] else { panic!("one corner") };
    let before = unit(p(0.0, 0.0), p(9.6, 0.3)).unwrap();
    let into = unit(p(9.6 - 0.5 * before.0, 0.3 - 0.5 * before.1), p(10.0, 0.0)).unwrap();
    assert!((one.ways[0].0 - into.0).abs() < 1e-9 && (one.ways[0].1 - into.1).abs() < 1e-9, "{:?}", one.ways);
    // An open line that starts 0.5 mm before its corner has no more of a way there.
    let short = held(&[(9.5, 0.0), (10.0, 0.0), (10.0, 10.0)], false);
    assert_eq!(found(&line(&short, None, 4.0, MITER))[0].ways, [(1.0, 0.0), (0.0, 1.0)]);
    // A closed line that starts 0.5 mm before a corner: its way there is taken from before its start.
    let ring = held(&[(9.5, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, -2.0)], true);
    let all = found(&line(&ring, Some(0.0), 4.0, MITER));
    assert_eq!(all.len(), 4);
    let before = unit(p(0.0, -2.0), p(9.5, 0.0)).unwrap();
    let into = unit(p(9.5 - 0.5 * before.0, -0.5 * before.1), p(10.0, 0.0)).unwrap();
    assert!((all[0].ways[0].0 - into.0).abs() < 1e-9 && (all[0].ways[0].1 - into.1).abs() < 1e-9, "{:?}", all[0].ways);
}

#[test]
fn req_auto_233_points_nearer_than_a_millionth_are_one() {
    assert!(same(p(0.0, 0.0), p(5e-7, 0.0)) && !same(p(0.0, 0.0), p(2e-6, 0.0)));
}

/// Where each of `line`'s pieces starts and ends on both rails, and how far along the line its corner lies.
fn cut(line: &Line, corners: &[Corner], tried: Try) -> Vec<(f64, f64, Option<f64>)> {
    let pieces = pieces(line, corners, tried);
    assert!(pieces.iter().all(|(from, to, _)| from[0] == from[1] && to[0] == to[1]));
    pieces.into_iter().map(|(from, to, corner)| (from[0], to[0], corner.map(|c| c.along))).collect()
}

#[test]
fn req_auto_233_a_line_is_cut_into_a_piece_round_each_corner() {
    // Open, its last side twice as long: the pieces end where it does.
    let open = held(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (30.0, 10.0)], false);
    let of = line(&open, None, 3.0, MITER);
    assert_eq!(cut(&of, &found(&of), Try::Measured), [(0.0, 15.0, Some(10.0)), (15.0, 40.0, Some(20.0))]);
    // A closed one from the piece that starts nearest its start, 28 mm round.
    let ring = held(&[(0.0, 0.0), (10.0, 0.0), (10.0, 4.0), (0.0, 4.0)], true);
    let round = [(5.0, 12.0, Some(10.0)), (12.0, 19.0, Some(14.0)), (19.0, 26.0, Some(24.0)), (26.0, 33.0, Some(28.0))];
    for (start, first) in [(6.0, 0), (8.0, 0), (9.0, 1), (20.0, 2), (24.0, 3), (1.0, 3), (2.0, 0)] {
        let of = line(&ring, Some(start), 3.0, MITER);
        let mut wanted = round;
        wanted.rotate_left(first);
        assert_eq!(cut(&of, &found(&of), Try::Measured), wanted, "{start}");
    }
    // None starts before the line's first point: a millimetre before its first corner, it is taken a round later.
    let near = held(&[(9.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)], true);
    let of = line(&near, Some(37.0), 3.0, MITER);
    assert_eq!(cut(&of, &found(&of), Try::Measured)[..2], [(36.0, 46.0, Some(41.0)), (6.0, 16.0, Some(11.0))]);
    // With one corner a ring has a piece round it, a quarter of it to each side, and one without.
    let of = line(&ring, Some(3.0), 3.0, MITER);
    assert_eq!(cut(&of, &[corner(10.0, 90.0, false)], Try::Measured), [(3.0, 17.0, Some(10.0)), (17.0, 31.0, None)]);
    assert!(cut(&of, &[], Try::Measured).is_empty());
    // At the second try both rails are cut in the middle of what the corners leave free, here half their side.
    let of = line(&open, None, 3.0, MITER);
    let tight = cut(&of, &found(&of), Try::Tight);
    assert!((tight[0].1 - 15.0).abs() < 1e-9 && tight[1].0 == tight[0].1, "{tight:?}");
    // Where one corner turns less, not where the first try would cut.
    let (s, c) = sin_cos(60.0_f64.to_radians());
    let less = held(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (10.0 - 9.0 * s, 10.0 + 9.0 * c)], false);
    let of = line(&less, None, 3.0, MITER);
    let (one, other) = (corner(10.0, 90.0, false), corner(20.0, 60.0, false));
    assert!((cut(&of, &found(&of), Try::Tight)[0].1 - cut_apart(&one, &other, 1.5)[0]).abs() < 1e-9);
    assert!((cut(&of, &found(&of), Try::Measured)[0].1 - cut_between(&one, &other)).abs() < 1e-9);
}

#[test]
fn req_auto_233_a_side_is_shared_as_its_corners_need_it() {
    // A turn of 90° takes the tangent of 45° of its side, and one of 60° that of 30°.
    let at = cut_between(&corner(3.0, 90.0, false), &corner(13.0, 60.0, false));
    assert!((at - (3.0 + 10.0 / (1.0 + 1.0 / 3.0_f64.sqrt()))).abs() < 1e-9, "{at}");
}

#[test]
fn req_auto_233_a_short_side_s_rails_are_cut_where_their_own_corner_needs_it() {
    // Half the width of 3 mm. A left turn of 90° needs 1.69 mm of the second rail, and one of 60° 1.04 mm.
    let (wide, less) = (1.5 + 0.05 * 2.0_f64.sqrt() + 0.12, (0.75 + 0.05) / (3.0_f64.sqrt() / 2.0) + 0.12);
    let cuts = |a: f64, b: f64, long: f64| cut_apart(&corner(2.0, a, false), &corner(2.0 + long, b, false), 1.5).map(|at| at - 2.0);
    let near = |found: Ends, wanted: Ends| found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-9);
    // Room for both: in the middle of what they leave free.
    let middle = f64::midpoint(wide, 10.0 - less);
    assert!(near(cuts(90.0, 60.0, 10.0), [middle; 2]), "{:?}", cuts(90.0, 60.0, 10.0));
    // Turning the same way with no room: shared as they need it.
    let shared = 2.0 * wide / (wide + less);
    assert!(near(cuts(90.0, 60.0, 2.0), [shared; 2]), "{:?}", cuts(90.0, 60.0, 2.0));
    // Turning to either side: each rail where its own corner lets go of it.
    assert!(near(cuts(90.0, -60.0, 2.0), [2.0 - less, wide]), "{:?}", cuts(90.0, -60.0, 2.0));
    assert!(near(cuts(-90.0, 60.0, 2.0), [wide, 2.0 - less]), "{:?}", cuts(-90.0, 60.0, 2.0));
}

#[test]
fn req_auto_233_a_line_is_cut_off_its_nodes() {
    let points = held(&[(0.0, 0.0), (10.0, 0.0), (10.4, 0.0), (20.0, 0.0)], false);
    let open = line(&points, None, 3.0, MITER);
    let near = |at: f64, tried: Try, wanted: f64| {
        let found = off_nodes(&open, at, tried);
        assert!((found - wanted).abs() < 1e-9, "{at}: {found}, not {wanted}");
    };
    near(9.9, Try::Measured, 9.7);
    near(5.0, Try::Measured, 5.0);
    near(10.5, Try::Measured, 10.7);
    near(10.41, Try::Tight, 10.45);
    near(10.6, Try::Tight, 10.6);
    // A side shorter than twice that is cut in its middle.
    near(10.1, Try::Measured, 10.2);
    near(10.0, Try::Measured, 10.2);
    // Its own ends stay, and a closed line has none.
    near(0.0, Try::Measured, 0.0);
    near(20.0, Try::Measured, 20.0);
    near(0.1, Try::Measured, 0.3);
    let points = held(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)], true);
    assert_eq!(off_nodes(&line(&points, Some(0.0), 3.0, MITER), 0.0, Try::Measured), 0.3);
}

#[test]
fn req_auto_233_each_rail_of_a_piece_is_cut_at_its_own_ends() {
    let points = held(&[(0.0, 0.0), (20.0, 0.0)], false);
    let of = line(&points, None, 2.0, MITER);
    let rails = [vec![p(0.0, -1.0), p(20.0, -1.0)], vec![p(0.0, 1.0), p(20.0, 1.0)]];
    let rung = |(a, b): (f64, f64)| [p(a, -1.0), p(b, 1.0)];
    // A rung goes that lies within 0.1 mm of an end of either rail, or past it.
    let rungs = [(1.0, 5.0), (2.05, 5.0), (2.15, 5.0), (5.0, 3.05), (5.0, 3.15), (12.0, 14.85), (12.0, 14.95), (15.85, 12.0), (15.95, 12.0)];
    let drawn = (rails, rungs.map(rung).to_vec());
    let Ok((cut, kept)) = trimmed(drawn.clone(), &of, [[2.0, 3.0], [16.0, 15.0]], &mut meter()) else { panic!("cut") };
    assert_eq!(cut, [vec![p(2.0, -1.0), p(16.0, -1.0)], vec![p(3.0, 1.0), p(15.0, 1.0)]]);
    assert_eq!(kept, [(2.15, 5.0), (5.0, 3.15), (12.0, 14.85), (15.85, 12.0)].map(rung));
    // An end no farther along than the start leaves nothing.
    for ends in [[[5.0; 2], [4.0, 9.0]], [[5.0; 2], [9.0, 5.0]]] {
        assert_eq!(why(&trimmed(drawn.clone(), &of, ends, &mut meter())), NO_ROOM);
    }
    // A piece is cut so when its rails start or end apart.
    for (from, to) in [([2.0, 3.0], [16.0, 16.0]), ([2.0, 2.0], [16.0, 15.0]), ([2.0, 3.0], [16.0, 15.0])] {
        let Ok((rails, _)) = made(&of, (from, to, None), Try::Measured, &mut meter()) else { panic!("made") };
        let ends = |k: usize| [rails[k][0].x(), rails[k][rails[k].len() - 1].x()];
        for k in 0..2 {
            assert!((ends(k)[0] - from[k]).abs() < 1e-3 && (ends(k)[1] - to[k]).abs() < 1e-3, "{rails:?}");
        }
    }
}

#[test]
fn req_auto_233_a_rung_ends_where_it_first_meets_a_rail() {
    let mut rail = [(1.0, -1.0), (1.0, 1.0), (3.0, 1.0), (3.0, -1.0)].map(|(x, y)| p(x, y));
    let from = |rail: &[Point], reach: f64| {
        let Ok(on) = hit(rail, Point::ORIGIN, (1.0, 0.0), reach, &mut meter()) else { panic!("looked") };
        on
    };
    assert_eq!((from(&rail, 9.0), from(&rail, 0.5)), (Some(p(1.0, 0.0)), None));
    rail.reverse();
    assert_eq!(from(&rail, 9.0), Some(p(1.0, 0.0)));
}

#[test]
fn req_auto_233_the_inner_corner_is_the_sharpest_turn_near_where_the_edges_meet() {
    // Inside a left turn at (10, 0) of a line 3 mm wide the edges meet at (8.5, 1.5). The rail turns there by 60°, and
    // more beside it: by 90° far off, and by 70° the other way.
    let at = Corner { at: p(10.0, 0.0), ..corner(10.0, 90.0, false) };
    let mut rail = vec![p(0.0, 4.0), p(0.0, 1.5), p(7.6, 1.5)];
    for (degrees, long) in [(-70.0, 0.2), (-35.0, 0.3), (0.0, 0.4), (60.0, 0.3), (90.0, 8.0)] {
        let (s, c) = sin_cos(f64::to_radians(degrees));
        let last = rail[rail.len() - 1];
        rail.push(p(last.x() + long * c, last.y() + long * s));
    }
    let along = Along::new(&rail, &mut meter()).unwrap();
    let Ok((distance, there)) = inner_corner(&along, at, 1.5, &mut meter()) else { panic!("a corner") };
    assert!(close(there, rail[5]) && (distance - along.at[5]).abs() < 1e-9, "{there:?} of {rail:?}");
    // A side's bend of 10° is none.
    let (s, c) = sin_cos(10.0_f64.to_radians());
    let bent = [p(0.0, 1.5), p(8.5, 1.5), p(8.5 + 5.0 * c, 1.5 + 5.0 * s)];
    assert_eq!(why(&inner_corner(&Along::new(&bent, &mut meter()).unwrap(), at, 1.5, &mut meter())), NO_ROOM);
}

#[test]
fn req_auto_233_a_divider_ends_short_of_the_edge_its_join_draws() {
    let points = held(&[(0.0, 0.0), (20.0, 0.0)], false);
    let of = |turn: f64, past: bool, join: Join, tried: Try| Depths::of(corner(5.0, turn, past), &line(&points, None, 3.0, join), tried);
    let is = |found: Depths, [tip, end, gap, room]: [f64; 4]| {
        let wanted = Depths { tip, end, gap, room, reach: 2.0 * tip + 3.0 };
        let parts = |d: Depths| [d.tip, d.end, d.gap, d.room, d.reach];
        assert!(parts(found).iter().zip(parts(wanted)).all(|(a, b)| (a - b).abs() < 1e-9), "{found:?}, not {wanted:?}");
    };
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let gap = 0.4 * half - 0.2;
    is(of(90.0, false, MITER, Try::Measured), [1.5 / half, 1.5 / half - 0.3, gap, 0.3]);
    is(of(90.0, false, Join::Round, Try::Measured), [1.5, 1.2, gap, 0.3]);
    is(of(90.0, false, Join::Bevel, Try::Measured), [1.5 * half, 1.5 * half - 0.3, gap, 0.3]);
    // At a gentle corner the divider's rails keep apart all the same.
    let (sin, cos) = sin_cos(20.0_f64.to_radians());
    assert!(0.4 * sin - 0.2 < 0.05);
    is(of(40.0, false, Join::Round, Try::Measured), [1.5, 1.2, 0.05, 0.3]);
    is(of(40.0, false, MITER, Try::Tight), [1.5 / cos, 1.5 / cos - 0.3, 0.05, 0.1]);
    // Past its limit a miter ends in a point a width past its bevel, but no farther than uncut.
    let (sin, cos) = sin_cos(80.0_f64.to_radians());
    is(of(160.0, true, MITER, Try::Measured), [1.5 * cos + 3.0, 1.5 * cos + 2.7, 0.4 * sin - 0.2, 0.3]);
    is(of(90.0, true, MITER, Try::Measured), [1.5 / half, 1.5 / half - 0.3, gap, 0.3]);
    // At the second try a sharp tip's divider ends where the edges leave its 2 rails 0.15 mm, and a round one's as ever.
    let (sin, cos) = sin_cos(70.0_f64.to_radians());
    let (tip, bevel) = (1.5 / cos, 1.5 * cos);
    is(of(140.0, false, MITER, Try::Tight), [tip, tip - 0.15 * (tip - bevel) / (1.5 * sin), 0.05, 0.1]);
    is(of(140.0, false, Join::Round, Try::Tight), [1.5, 1.2, 0.05, 0.1]);
}

#[test]
fn req_auto_233_a_divider_leaves_rail_on_both_sides() {
    assert!(fits(5.0, 1.0, 10.0, 0.3));
    assert!(!fits(1.2, 1.0, 10.0, 0.3) && fits(1.4, 1.0, 10.0, 0.3));
    assert!(!fits(8.8, 1.0, 10.0, 0.3) && fits(8.6, 1.0, 10.0, 0.3));
}

#[test]
fn req_auto_233_a_line_s_own_rungs_stay_clear_of_a_corner_s() {
    let of = |outside: f64, inside: f64| beside([outside, inside], [10.0, 7.0], [14.0, 8.0]);
    assert_eq!(of(9.5, 6.5), Some(Ordering::Less));
    assert_eq!((of(9.7, 6.5), of(9.5, 6.7), of(12.0, 7.5)), (None, None, None));
    assert_eq!(of(14.5, 8.5), Some(Ordering::Greater));
    assert_eq!((of(14.3, 8.5), of(14.5, 8.3), of(9.5, 8.5)), (None, None, None));
}

#[test]
fn req_auto_233_a_side_s_rungs_are_square_to_it_from_its_body_to_the_corner() {
    let rungs = |away: &[Point], spur: [Point; 2], edge: &[Point], width: f64| {
        side_rungs(away, (Point::ORIGIN, (1.0, 0.0), (0.0, -1.0)), spur, edge, (width, 20.0), &mut meter())
    };
    // A straight side of a line 4 mm wide, in along x, its divider from (-2, 2) to (1.2, -1.2).
    let away = [p(0.0, 0.0), p(-10.0, 0.0)];
    let edge = [p(-10.0, -2.0), p(2.0, -2.0), p(2.0, 10.0)];
    let spur = [p(-2.0, 2.0), p(1.2, -1.2)];
    let Ok(made) = rungs(&away, spur, &edge, 4.0) else { panic!("made") };
    // Every half millimetre at the most, past the corner too, each from the edge to the divider.
    assert_eq!(made.len(), 8);
    assert!(made.iter().all(|[a, b]| (a.x() - b.x()).abs() < 1e-9 && (a.y() + 2.0).abs() < 1e-9 && (b.x() + b.y()).abs() < 1e-9), "{made:?}");
    assert!(made.windows(2).all(|two| two[1][1].x() - two[0][1].x() < 0.5 && two[1][1].x() > two[0][1].x()));
    // A side that bends 2 mm from its corner: a rung's way is the side's over the millimetre behind it.
    let (bend, foot) = ([p(0.0, 0.0), p(-2.0, 0.0), p(-10.0, -6.0)], p(-3.6 - 1.2, -1.2 + 1.6));
    let place = |s: f64| if s <= 2.0 { p(-s, 0.0) } else { p(-2.0 - 0.8 * (s - 2.0), -0.6 * (s - 2.0)) };
    let below = [p(-10.0, -20.0), p(20.0, -20.0)];
    let Ok(made) = side_rungs(&bend, (Point::ORIGIN, (1.0, 0.0), (0.0, -1.0)), [foot, p(1.2, -1.2)], &below, (4.0, 60.0), &mut meter()) else {
        panic!("made")
    };
    let steps = (5.2_f64 / 0.5).ceil();
    assert_eq!(made.len(), 12);
    for (k, [outside, inside]) in made.iter().enumerate() {
        let s = 4.0 - 5.2 * f64::from(u8::try_from(k).unwrap()) / steps;
        let along = if s > 0.0 { unit(place(s + 1.0), place(s)).unwrap() } else { (1.0, 0.0) };
        let way = unit(*inside, *outside).unwrap();
        assert!((way.0 - along.1).abs() < 1e-6 && (way.1 + along.0).abs() < 1e-6, "{k}: {way:?} square to {along:?}");
    }
    // A divider that ends behind its foot has none, and neither has a side whose edge lies out of reach.
    assert_eq!(why(&rungs(&away, [spur[1], spur[0]], &edge, 4.0)), NO_ROOM);
    assert_eq!(why(&rungs(&away, spur, &[p(-10.0, -30.0), p(2.0, -30.0)], 4.0)), NO_ROOM);
}

#[test]
fn req_auto_233_a_corner_whose_edge_runs_back_can_t_be_made() {
    let points = held(&[(-20.0, 0.0), (0.0, 0.0), (0.0, 20.0)], false);
    let (inner, outer) = (vec![p(-20.0, 1.5), p(-1.5, 1.5), p(-1.5, 20.0)], vec![p(-20.0, -1.5), p(1.5, -1.5), p(1.5, 20.0)]);
    // Of the line's own rungs one stays on each side of the corner. Those with a point across from less than 0.4 mm
    // before the divider's foot on the inner rail go, and across from less than that after it.
    let near = [[p(-1.9, -1.5), p(-10.0, 1.5)], [p(1.5, 1.9), p(-1.5, 12.0)]];
    let own = vec![[p(-15.0, -1.5), p(-15.0, 1.5)], near[0], near[1], [p(1.5, 12.0), p(-1.5, 12.0)]];
    for (past, limit) in [(false, 4.0), (true, 1.2)] {
        let of = line(&points, None, 3.0, Join::Miter { limit });
        let at = Corner { along: 20.0, ..corner(20.0, 90.0, past) };
        let mitred = |outer: &[Point]| {
            let piece = Along::new(&points, &mut meter()).unwrap();
            cornered(&([outer.to_vec(), inner.clone()], own.clone()), &piece, at, &of, Try::Measured, &mut meter())
        };
        let Ok((rails, rungs)) = mitred(&outer) else { panic!("made") };
        assert!(rungs[0] == own[0] && rungs[rungs.len() - 1] == own[3] && near.iter().all(|rung| !rungs.contains(rung)), "{rungs:?}");
        // The inner rail runs out along the divider to 0.3 mm from the tip and back, as far to each side of it as the
        // pull compensation reaches past it less 0.2 mm.
        let half = std::f64::consts::FRAC_1_SQRT_2;
        let gap = 0.4 * half - 0.2;
        let end = 1.5 - 0.3 * half;
        let (back, side) = (gap / half, gap * half);
        let wanted = [(-20.0, 1.5), (-1.5 - back, 1.5), (end - side, -end - side), (end + side, -end + side), (-1.5, 1.5 + back), (-1.5, 20.0)];
        assert!(rails[1].len() == 6 && rails[1].iter().zip(wanted).all(|(q, (x, y))| close(*q, p(x, y))), "{rails:?}, not {wanted:?}");
        // The same corner to the right: its rails and rungs the other way round.
        let over = |q: Point| p(q.x(), -q.y());
        let flipped = |line: &[Point]| line.iter().copied().map(over).collect::<Vec<_>>();
        let turned = |rungs: &[[Point; 2]]| rungs.iter().map(|&[a, b]| [over(b), over(a)]).collect::<Vec<_>>();
        let right = flipped(&points);
        let made = cornered(
            &([flipped(&inner), flipped(&outer)], turned(&own)),
            &Along::new(&right, &mut meter()).unwrap(),
            Corner { ways: at.ways.map(|way| (way.0, -way.1)), outward: (at.outward.0, -at.outward.1), ..at },
            &line(&right, None, 3.0, Join::Miter { limit }),
            Try::Measured,
            &mut meter(),
        );
        let Ok((mirrored, across)) = made else { panic!("made") };
        let alike = |one: &[Point], other: &[Point]| one.len() == other.len() && one.iter().zip(other).all(|(a, b)| close(*a, *b));
        assert!(alike(&mirrored[0], &flipped(&rails[1])) && alike(&mirrored[1], &flipped(&rails[0])), "{mirrored:?}");
        assert!(alike(across.as_flattened(), turned(&rungs).as_flattened()), "{across:?}");
        // With 0.2 mm of the inner rail before its corner the divider has no room.
        let short = [p(-1.7, 1.5), p(-1.5, 1.5), p(-1.5, 20.0)];
        let piece = Along::new(&points, &mut meter()).unwrap();
        assert_eq!(why(&cornered(&([outer.clone(), short.to_vec()], own.clone()), &piece, at, &of, Try::Measured, &mut meter())), NO_ROOM);
        let back: Vec<Point> = outer.iter().rev().copied().collect();
        assert_eq!(why(&mitred(&back)), NO_ROOM, "{past}");
    }
}

#[test]
fn req_auto_233_a_corner_s_2_sides_are_made_alike() {
    // In along x and out up a slope of 60°, 20 mm each.
    let (s, c) = sin_cos(60.0_f64.to_radians());
    let points = held(&[(-20.0, 0.0), (0.0, 0.0), (20.0 * c, 20.0 * s)], false);
    let of = line(&points, None, 3.0, MITER);
    let Ok((_, rungs)) = made(&of, ([0.0; 2], [40.0; 2], Some(found(&of)[0])), Try::Measured, &mut meter()) else { panic!("made") };
    // Turned over its bisector the corner is itself turned round, and so are its rungs near it.
    let (s, c) = sin_cos(-60.0_f64.to_radians());
    let over = |q: Point| p(-(c * q.x() - s * q.y()), s * q.x() + c * q.y());
    let near: Vec<&[Point; 2]> = rungs.iter().filter(|rung| rung[0].distance(Point::ORIGIN) < 5.0).collect();
    assert!(near.len() >= 10, "{rungs:?}");
    for (one, other) in near.iter().zip(near.iter().rev()) {
        assert!(over(one[0]).distance(other[0]) < 1e-3 && over(one[1]).distance(other[1]) < 1e-3, "{one:?} {other:?}");
    }
}

#[test]
fn req_auto_233_rungs_that_can_t_say_what_they_pair_go() {
    // The first rail runs back under itself: 0.5 mm off from x = 10 to 7.5, then 0.01 mm off to 6.5.
    let first = [(0.0, 0.0), (10.0, 0.0), (10.0, -0.5), (7.5, -0.5), (7.5, -0.01), (6.5, -0.01)].map(|(x, y)| p(x, y)).to_vec();
    let rails = [first, vec![p(0.0, 2.0), p(12.0, 2.0)]];
    let rung = |a: (f64, f64), b: f64| [p(a.0, a.1), p(b, 2.0)];
    let laid = vec![
        rung((1.0, 0.0), 1.0),
        rung((2.0, 0.0), 0.5), // Across the one before.
        rung((3.0, 0.0), 3.5),
        rung((4.0, 0.0005), 4.0), // Short of its rail by a hair.
        rung((5.0, 0.005), 5.0),  // Short by more.
        rung((7.0, 0.0), 7.0),    // Meets the rail twice.
        rung((8.0, 0.0), 9.0),
    ];
    let Ok(kept) = clear(&rails, laid, &mut meter()) else { panic!("cleared") };
    let wanted = [rung((1.0, 0.0), 1.0), rung((3.0, 0.0), 3.5), rung((4.0, 0.0), 4.0), rung((8.0, 0.0), 9.0)];
    assert_eq!(kept.len(), wanted.len(), "{kept:?}");
    assert!(kept.iter().flatten().zip(wanted.iter().flatten()).all(|(a, b)| close(*a, *b)), "{kept:?}");
}

/// The rungs of `line` made as `tried` says, as its path draws them.
fn rungs_of(line: &Line, tried: Try) -> Vec<[Point; 2]> {
    let Ok(path) = column(line, &found(line), tried, &mut meter()) else { panic!("made") };
    let points = |k: usize| stroke::flattened(&path.subpaths[k], &mut meter()).unwrap();
    (2..path.subpaths.len()).map(points).map(|two| [two[0], two[two.len() - 1]]).collect()
}

#[test]
fn req_auto_233_a_column_has_a_rung_where_its_pieces_meet() {
    let points = held(&[(0.0, 0.0), (10.0, 0.0), (10.0, 14.0), (30.0, 14.0)], false);
    let of = line(&points, None, 3.0, MITER);
    let met = rungs_of(&of, Try::Measured).iter().filter(|rung| rung.iter().all(|q| (q.y() - 7.0).abs() < 1e-3)).count();
    assert_eq!(met, 1);
}

#[test]
fn req_auto_233_a_column_made_at_the_second_try_leaves_out_the_rungs_that_cross() {
    // A slim diamond whose rungs would cross where it starts.
    let points = held(&[(30.0, 18.0), (33.0, 30.0), (30.0, 42.0), (27.0, 30.0)], true);
    let of = line(&points, Some(0.0), 3.0, MITER);
    let corners = found(&of);
    assert_eq!(why(&column(&of, &corners, Try::Measured, &mut meter())), "its rails would cross");
    let Ok((_, laid)) = joined(&of, &corners, Try::Tight, &mut meter()) else { panic!("made") };
    let kept = rungs_of(&of, Try::Tight);
    assert!(kept.len() < laid.len() && kept.len() > laid.len() / 2, "{} of {}", kept.len(), laid.len());
}
