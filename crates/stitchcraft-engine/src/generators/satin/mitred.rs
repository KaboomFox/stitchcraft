//! A satin column's mitred corners as it sews them (`docs/src/design/algorithms/satin.md` › Mitred corners).
//!
//! At a mitred corner one rail runs out along the corner's **divider**, the line between its 2 sides, and back
//! (`REQ-SAT-035`). [`dividers`] finds those stretches among the column's pairs, for what goes round them: the
//! underlays, the crowded needle points of a bend (`short`) and the fan of the corner's tip.
//!
//! **The tip** ([`fanned`], `REQ-SAT-036`). Near a sharp corner's tip the stitches square to each side are too short
//! to sew, and those left lean off to one side. As much of each side gives way to a **fan**: stitches from places
//! evenly apart along the edge as it sews, in to the divider, and one along the divider to the tip. The edge is where
//! the needle goes. Each side's pull compensation carries on to the corner of an open angle, where the 2 sides'
//! needle lines meet, and tapers to nothing at a sharp tip, which stays where it is drawn. The stitches end at
//! different depths, so that the fan lies as thick at its foot as at the edge and its stitches share no hole.

use stitchcraft_core::math::hypot;
use stitchcraft_core::{Exhausted, Meter, Point};

use crate::generators::satin::column::Section;
use crate::generators::satin::pairs::Pair;
use crate::normalize::along::Along;

/// A pair of a corner is shorter than this share of the column's width.
const SHORT: f64 = 0.97;

/// Pairs are of one length when the shorter is no shorter than this share of the longer.
const ALIKE: f64 = 0.995;

/// How near the tip, in millimetres, the outer point of a pair that gives way to the fan lies.
const NEAR_TIP: f64 = 1.0;

/// A pair no longer than this, in millimetres, gives way too, however far from the tip it lies.
const SHORTEST: f64 = 0.5;

/// How much farther from the tip than the nearer side's whole stitches the other side's may start, in millimetres.
const EVEN: f64 = 0.2;

/// The cosine of 50°, the least turn of the outer rail that is a tip: the pairs of a wider corner close it.
const TIP_COS: f64 = 0.642_787_609_686_539_4;

/// How far from the middle of a corner's pairs, in millimetres, its tip is looked for.
const TIP_WITHIN: f64 = 2.0;

/// The sine of half a corner's angle below which its tip is sharp, and from which it is open: 47° and 106°.
const SHARP_TO_OPEN: [f64; 2] = [0.4, 0.8];

/// The most the fan's stitches lie apart along the edge, in millimetres, at a sharp tip and at an open one.
const APART: [f64; 2] = [0.55, 0.5];

/// How far from the divider's foot to the tip the fan's stitches end, as shares of that way, the first beside the tip and
/// on in turn, each at a sharp tip and at an open one.
const DEPTHS: [[f64; 2]; 3] = [[0.4, 0.6], [0.0, 0.2], [0.4, 0.5]];

/// A corner's stretch of a column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Divider {
    /// The pairs that reach the divider.
    pub(crate) pairs: std::ops::Range<usize>,
    /// The rail that runs along it: 0 the first, 1 the second.
    pub(crate) inner: usize,
}

/// The point of `pair` on the rail `side`.
pub(crate) fn on(pair: &Pair, side: usize) -> Point {
    if side == 0 { pair[0] } else { pair[1] }
}

/// The mitred corners of a column whose pairs lie as `drawn`, as its rails are drawn: each run of pairs shorter than the
/// column is wide where one rail comes back near where it left. A column that only narrows has none.
pub(crate) fn dividers(drawn: &[Pair]) -> Vec<Divider> {
    let long: Vec<f64> = drawn.iter().map(|[a, b]| a.distance(*b)).collect();
    let width = width(&long);
    let mut found = Vec::new();
    let mut k = 0;
    while long.get(k).is_some() {
        let run = long.iter().skip(k).take_while(|&&l| l <= SHORT * width).count();
        // The short pairs, with the whole ones before and after them.
        let corner = drawn.get(k.saturating_sub(1)..(k + run + 1).min(drawn.len())).unwrap_or_default();
        if let (true, Some(before), Some(after)) = (run > 0, corner.first(), corner.last()) {
            let across = [0, 1].map(|side| on(before, side).distance(on(after, side)));
            let inner = usize::from(across[1] <= across[0]);
            let round: f64 = corner.windows(2).map(|two| on(&two[0], inner).distance(on(&two[1], inner))).sum();
            if on(before, inner).distance(on(after, inner)) <= 0.5 * round {
                found.push(Divider { pairs: k..k + run, inner });
            }
        }
        k += run + 1;
    }
    found
}

/// The width of a column whose pairs are `long`: those square to its sides are as long, and those of its corners shorter.
/// Beside a corner between curved sides many can lean, and are longer. Where those are over a tenth of all, and so much
/// longer that beside them the whole ones would count as short, the length most pairs have tells the width.
fn width(long: &[f64]) -> f64 {
    let mut sorted = long.to_vec();
    sorted.sort_by(f64::total_cmp);
    let most = sorted.get(sorted.len() * 9 / 10).copied().unwrap_or(0.0);
    let (mut from, mut alike, mut common) = (0, 0, most);
    for (k, &longest) in sorted.iter().enumerate() {
        while sorted.get(from).is_some_and(|&l| l < ALIKE * longest) {
            from += 1;
        }
        if k - from > alike {
            (alike, common) = (k - from, longest);
        }
    }
    if common < SHORT * most { common } else { most }
}

/// `placed`, the top stitches' pairs of the column along `sections` as they sew, with the tip of each sharp corner sewn as
/// a fan, and the same pairs as the rails are drawn, `drawn`, a fan's as they sew.
pub(crate) fn fanned(placed: &[Pair], drawn: &[Pair], sections: &[Section], meter: &mut Meter) -> Result<(Vec<Pair>, Vec<Pair>), Exhausted> {
    meter.charge(u64::try_from(drawn.len()).unwrap_or(u64::MAX))?;
    let (mut out, mut own) = (Vec::with_capacity(placed.len()), Vec::with_capacity(placed.len()));
    let mut next = 0;
    let mut rails: [Option<Vec<Point>>; 2] = [None, None];
    for Divider { pairs, inner } in dividers(drawn) {
        let outer = 1 - inner;
        let Some(rail) = rails.get_mut(outer) else { continue };
        let rail = rail.get_or_insert_with(|| {
            let mut rail: Vec<Point> = sections.iter().flat_map(|[a, b]| if outer == 0 { a } else { b }).copied().collect();
            rail.dedup_by(|a, b| a.distance(*b) <= 1e-6);
            rail
        });
        meter.charge(u64::try_from(rail.len()).unwrap_or(u64::MAX))?;
        // A whole pair at least lies between 2 corners, so no fan reaches into the one before.
        let Some((gone, fan)) = fan(placed, drawn, rail, (pairs, outer), meter)? else { continue };
        out.extend(placed.get(next..gone.start).unwrap_or_default());
        own.extend(drawn.get(next..gone.start).unwrap_or_default());
        out.extend(fan.iter().copied());
        own.extend(fan);
        next = gone.end;
        meter.room(2 * out.len())?;
    }
    out.extend(placed.get(next..).unwrap_or_default());
    own.extend(drawn.get(next..).unwrap_or_default());
    Ok((out, own))
}

/// The way from `a` to `b` as a unit.
fn way(a: Point, b: Point) -> Option<(f64, f64)> {
    let long = a.distance(b);
    (long >= 1e-9).then(|| ((b.x() - a.x()) / long, (b.y() - a.y()) / long))
}

/// The pairs that give way to the fan of the corner whose pairs are `pairs`, its outer rail `rail` the column's rail
/// `outer`, and the fan's own. `None` where the corner has no sharp tip, or too little of it to fan.
#[allow(clippy::type_complexity)]
fn fan(
    placed: &[Pair],
    drawn: &[Pair],
    rail: &[Point],
    (pairs, outer): (std::ops::Range<usize>, usize),
    meter: &mut Meter,
) -> Result<Option<(std::ops::Range<usize>, Vec<Pair>)>, Exhausted> {
    let long = |k: usize| drawn.get(k).map_or(f64::MAX, |[a, b]| a.distance(*b));
    // The tip: the outer rail's sharp corner nearest the shortest pair.
    let shortest = pairs.clone().min_by(|a, b| long(*a).total_cmp(&long(*b)));
    let Some(middle) = shortest.and_then(|k| drawn.get(k)).map(|pair| on(pair, outer)) else { return Ok(None) };
    let turns = |three: &[Point]| {
        let &[before, at, after] = three else { return false };
        way(before, at).zip(way(at, after)).is_some_and(|(u, v)| u.0 * v.0 + u.1 * v.1 <= TIP_COS)
    };
    let sharp = rail.windows(3).enumerate().filter(|(_, three)| turns(three)).map(|(k, three)| (three[1].distance(middle), k + 1));
    let Some((_, at)) = sharp.filter(|(far, _)| *far <= TIP_WITHIN).min_by(|a, b| a.0.total_cmp(&b.0)) else { return Ok(None) };
    let Some(&tip) = rail.get(at) else { return Ok(None) };
    // Both sides give way as near the tip as the nearer one, so that the fan is centred on the divider.
    let from = |k: usize| drawn.get(k).map_or(f64::MAX, |pair| on(pair, outer).distance(tip));
    let gives = |k: &usize| long(*k) <= SHORTEST || from(*k) <= NEAR_TIP;
    let (Some(first), Some(last)) = (pairs.clone().find(gives), pairs.rev().find(gives)) else { return Ok(None) };
    let Some(whole) = first.checked_sub(1) else { return Ok(None) };
    let near = from(whole).min(from(last + 1)) + EVEN;
    let inside = |k: &usize| from(*k) <= near;
    let (Some(first), Some(last)) = ((first..=last).find(inside), (first..=last).rev().find(inside)) else { return Ok(None) };
    let around = [first - 1, last + 1];
    let [Some(before), Some(after)] = around.map(|k| drawn.get(k).zip(placed.get(k))) else { return Ok(None) };
    let foot = on(before.0, 1 - outer).lerp(on(after.0, 1 - outer), 0.5);
    let [a, b] = [before, after].map(|(pair, _)| on(pair, outer));
    let (Some(out), Some(u), Some(v)) = (way(foot, tip), way(tip, a), way(tip, b)) else { return Ok(None) };
    // How open the corner is: 0 at a sharp tip, 1 at an open one.
    let sine = hypot(u.0 - v.0, u.1 - v.1) / 2.0;
    let [least, most] = SHARP_TO_OPEN;
    let open = ((sine - least) / (most - least)).clamp(0.0, 1.0);
    let at_open = |[sharp, wide]: [f64; 2]| sharp + (wide - sharp) * open;
    let pull = a.distance(on(before.1, outer));
    let corner = moved(tip, out, pull * open / sine);
    let ordered = |outside: Point, inside: Point| if outer == 0 { [outside, inside] } else { [inside, outside] };
    let mut sides = [Vec::new(), Vec::new()];
    for (side, (from, (_, sewn), back)) in sides.iter_mut().zip([(a, before, true), (b, after, false)]) {
        // The rail from the tip back to where this side's whole stitches start.
        let line = nearby(rail, at, back);
        let line = Along::new(&line, meter)?;
        let reach = line.project(from, meter)?;
        let mut edge = vec![corner];
        for eighth in 0..8 {
            let share = f64::from(eighth) / 8.0;
            let here = line.point(share * reach);
            let (Some((x, y)), Some(away)) = (line.way(share * reach), way(foot, here)) else { continue };
            let square = if y * away.0 - x * away.1 >= 0.0 { (y, -x) } else { (-y, x) };
            edge.push(moved(here, square, pull * (open + (1.0 - open) * share)));
        }
        edge.push(on(sewn, outer));
        let edge = Along::new(&edge, meter)?;
        let steps = (edge.length() / at_open(APART)).ceil();
        let mut step = 1.0;
        for depth in DEPTHS.iter().cycle() {
            if step >= steps {
                break;
            }
            meter.charge(1)?;
            side.push(ordered(edge.point(edge.length() * step / steps), foot.lerp(tip, at_open(*depth))));
            step += 1.0;
        }
    }
    let [mut fan, leaving] = sides;
    fan.reverse();
    fan.push(ordered(corner, foot));
    fan.extend(leaving);
    Ok(Some((first..last + 1, fan)))
}

/// `rail` from its point `at` on, or `back` toward its start, as far as a fan can reach.
fn nearby(rail: &[Point], at: usize, back: bool) -> Vec<Point> {
    /// Farther from a tip than this, in millimetres, no side gives way.
    const REACH: f64 = 5.0;
    let mut line: Vec<Point> = Vec::new();
    let mut gone = 0.0;
    let points: Box<dyn Iterator<Item = &Point>> = if back { Box::new(rail.iter().take(at + 1).rev()) } else { Box::new(rail.iter().skip(at)) };
    for &point in points {
        gone += line.last().map_or(0.0, |before| before.distance(point));
        line.push(point);
        if gone >= REACH {
            break;
        }
    }
    line
}

/// `p` moved `by` along `way`.
fn moved(p: Point, (x, y): (f64, f64), by: f64) -> Point {
    Point::new(p.x() + x * by, p.y() + y * by).unwrap_or(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use stitchcraft_core::Budget;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// The pairs of a column 3 mm wide along x to x = 20 and then along y, its corner mitred: its first rail outside
    /// the corner at (20, 0), its second running out from (17, 3) along the divider to (19.7, 0.3), and back; its pairs
    /// 0.3 mm apart, as its rails are drawn.
    fn corner() -> (Vec<Pair>, Vec<Section>) {
        let into = (0..=56).map(|k| f64::from(k) * 0.3).map(|x| [p(x, 0.0), p(x, 3.0)]);
        let out = (0..=9).map(|k| 17.0 + f64::from(k) * 0.3).map(|x| [p(x, 0.0), p(x, 20.0 - x)]);
        let back = (0..=9).map(|k| 0.3 + f64::from(k) * 0.3).map(|y| [p(20.0, y), p(20.0 - y, y)]);
        let on = (1..=56).map(|k| 3.0 + f64::from(k) * 0.3).map(|y| [p(20.0, y), p(17.0, y)]);
        let sections =
            vec![[vec![p(0.0, 0.0), p(20.0, 0.0), p(20.0, 19.8)], vec![p(0.0, 3.0), p(17.0, 3.0), p(19.7, 0.3), p(17.0, 3.0), p(17.0, 19.8)]]];
        (into.chain(out).chain(back).chain(on).collect(), sections)
    }

    /// `pairs` as they sew with `pull` compensation.
    fn sewn(pairs: &[Pair], pull: f64) -> Vec<Pair> {
        pairs.iter().map(|&pair| crate::generators::pull::offset(pair, [pull; 2], [0.0; 2])).collect()
    }

    /// Each of `pairs` with its rails swapped.
    fn swapped(pairs: &[Pair]) -> Vec<Pair> {
        pairs.iter().map(|&[a, b]| [b, a]).collect()
    }

    #[test]
    fn req_sat_035_a_corner_s_pairs_are_those_that_reach_its_divider() {
        let (pairs, _) = corner();
        // The pairs shorter than 0.97 of the 3 mm.
        let found = dividers(&pairs);
        let short: Vec<usize> = pairs.iter().enumerate().filter(|(_, [a, b])| a.distance(*b) < 2.91).map(|(k, _)| k).collect();
        assert_eq!(found, [Divider { pairs: short[0]..short[short.len() - 1] + 1, inner: 1 }]);
        assert_eq!(dividers(&swapped(&pairs)), [Divider { inner: 0, ..found[0].clone() }]);
        // A column that narrows and widens again brings no rail back.
        let waist: Vec<Pair> = (0..40).map(|k| [p(f64::from(k), 0.0), p(f64::from(k), if (10..20).contains(&k) { 2.0 } else { 3.0 })]).collect();
        assert!(dividers(&waist).is_empty() && dividers(&[]).is_empty());
        // Nor has one whose whole stitches lean by turns, so that a rail steps back between them.
        let leaning = |k: u8| if k.is_multiple_of(2) { [0.0, 3.0] } else { [0.9, 8.19_f64.sqrt()] };
        let stepping: Vec<Pair> = (0..20).map(|k| (0.3 * f64::from(k), leaning(k))).map(|(x, [on, up])| [p(x, 0.0), p(x + on, up)]).collect();
        assert!(dividers(&stepping).is_empty());
        // Of a short column most pairs are the corner's, and the column is as wide all the same: it is found whole.
        let few = pairs.get(short[0] - 2..short[short.len() - 1] + 3).unwrap();
        assert_eq!(dividers(few), [Divider { pairs: 2..few.len() - 2, inner: 1 }]);
    }

    #[test]
    fn req_sat_035_a_column_s_width_is_not_told_by_its_leaning_pairs() {
        // 10 corners' pairs, 30 whole ones and 20 longer that lean: the whole ones tell it.
        let lengths = |parts: &[(usize, f64)]| -> Vec<f64> { parts.iter().flat_map(|&(count, long)| vec![long; count]).collect() };
        assert_eq!(width(&lengths(&[(20, 4.6), (10, 1.0), (30, 4.0)])), 4.0);
        // As many of 2 lengths: the shorter. All apart: the longest but a tenth.
        assert_eq!(width(&lengths(&[(3, 2.0), (3, 3.0), (1, 4.0)])), 2.0);
        assert_eq!(width(&[5.0, 1.0, 3.0, 2.0, 4.0]), 5.0);
        assert_eq!(width(&lengths(&[(1, 1.0), (2, 2.0), (3, 3.0), (1, 4.0)])), 3.0);
        // Those within half a percent count as of one length.
        assert_eq!(width(&[0.995, 0.998, 1.0, 2.0]), 1.0);
        assert_eq!(width(&[0.99, 0.99, 0.994, 1.0, 2.0]), 0.994);
        // Pairs that aren't short beside the longest leave the width to those.
        assert_eq!(width(&[0.968, 0.97, 1.0]), 1.0);
        assert_eq!(width(&[0.968, 0.969, 1.0]), 0.969);
        // A few that lean among many whole ones, and no pair at all.
        assert_eq!(width(&lengths(&[(19, 3.0), (1, 9.0)])), 3.0);
        assert_eq!(width(&[]), 0.0);
        // 2 corners with leaning pairs between them are 2, and not one with what lies between.
        let (pairs, _) = corner();
        let leaning: Vec<Pair> = (0..60).map(|k| [p(20.0, 20.0 + 0.3 * f64::from(k)), p(17.0, 21.5 + 0.3 * f64::from(k))]).collect();
        let moved = |pair: &Pair| pair.map(|q| p(q.x() + 40.0, q.y()));
        let both: Vec<Pair> = pairs.iter().copied().chain(leaning).chain(pairs.iter().map(moved)).collect();
        assert_eq!(dividers(&both).len(), 2);
    }

    #[test]
    fn req_sat_036_a_right_angle_s_last_millimetre_sews_as_an_even_fan() {
        let (drawn, sections) = corner();
        let placed = sewn(&drawn, 0.4);
        let (made, own) = fanned(&placed, &drawn, &sections, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(made.len(), own.len());
        // The pairs whose outer point lies more than a millimetre from the tip, as drawn, stay.
        let kept = |pair: &Pair| placed.contains(pair);
        let fan: Vec<Pair> = made.iter().copied().filter(|pair| !kept(pair)).collect();
        assert_eq!(placed.iter().filter(|pair| made.contains(pair)).count() + fan.len(), made.len());
        assert!(drawn.iter().zip(&placed).all(|([a, _], pair)| made.contains(pair) == (a.distance(p(20.0, 0.0)) > 1.0)), "{fan:?}");
        // One stitch along the divider, past the tip as drawn, short of where the 2 sides' needle lines meet: a right
        // angle is less than wide open.
        let middle = fan[fan.len() / 2];
        assert!(middle.iter().all(|q| (q.x() - 20.0 + q.y()).abs() < 1e-9), "{middle:?}");
        assert!(middle[0].x() > 20.25 && middle[0].x() < 20.4, "{middle:?}");
        // The rest even on both sides of it: mirrored over the divider, the fan is itself turned round.
        assert_eq!(fan.len() % 2, 1);
        let over = |q: Point| p(20.0 - q.y(), 20.0 - q.x());
        for (one, other) in fan.iter().zip(fan.iter().rev()) {
            assert!(over(one[0]).distance(other[0]) < 1e-6 && over(one[1]).distance(other[1]) < 1e-6, "{one:?} {other:?}");
        }
        // Each starts on the edge as it sews, about 0.5 mm from the next at most, the whole stitches included.
        let around: Vec<Point> = made.iter().map(|pair| pair[0]).filter(|q| q.distance(p(20.0, 0.0)) < 2.0).collect();
        let past = |q: &Point| f64::max(-q.y(), q.x() - 20.0);
        assert!(around.iter().all(|q| past(q) > 0.25 && past(q) < 0.4 + 1e-9), "{around:?}");
        assert!(around.windows(2).all(|two| two[0].distance(two[1]) <= 0.52), "{around:?}");
        // Neighbours end at different depths, and none is shorter than the shortest stitch.
        let depth = |pair: &Pair| pair[1].distance(p(20.0, 0.0));
        assert!(fan.windows(2).all(|two| (depth(&two[0]) - depth(&two[1])).abs() > 0.05), "{fan:?}");
        // The first on each side goes in to 0.4 of the way from the divider's foot to a sharp tip, and to 0.6 to an open one.
        let open = (std::f64::consts::FRAC_1_SQRT_2 - 0.4) / 0.4;
        let first = p(18.8, 1.2).lerp(p(20.0, 0.0), 0.4 + 0.2 * open);
        assert!([fan.len() / 2 - 1, fan.len() / 2 + 1].iter().all(|k| fan[*k][1].distance(first) < 1e-9), "{fan:?}");
        assert!(fan.iter().all(|[a, b]| a.distance(*b) >= 0.3));
        // The other rail outside: the same fan, each pair the other way round.
        let turned = [[sections[0][1].clone(), sections[0][0].clone()]];
        let (other, _) = fanned(&swapped(&placed), &swapped(&drawn), &turned, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(swapped(&other), made);
    }

    #[test]
    fn req_sat_036_both_sides_give_way_as_near_the_tip_as_each_other() {
        // On the way back a pair 2.1 mm from the tip is 0.4 mm long: it is too short to sew as it is, but what lies
        // farther out than the other side's whole stitches stays, so that the fan is centred.
        let (mut drawn, sections) = corner();
        let tip = p(20.0, 0.0);
        let far = drawn.iter().rposition(|[a, _]| (a.distance(tip) - 2.1).abs() < 1e-6).unwrap();
        drawn[far][1] = p(19.6, 2.1);
        let placed = sewn(&drawn, 0.4);
        let (made, _) = fanned(&placed, &drawn, &sections, &mut Budget::DEFAULT.meter()).unwrap();
        assert!(drawn.iter().zip(&placed).filter(|([a, _], _)| a.distance(tip) > 1.5).all(|(_, pair)| made.contains(pair)));
        assert!(made.len() < placed.len() + 6 && made != placed);
    }

    #[test]
    fn req_sat_036_the_side_before_a_tip_gives_way_no_farther_than_the_one_after() {
        // The same pair too short to sew on the way in: that side's stay as far out as from 1.4 mm on, 0.2 mm more than
        // the other's whole ones, and the other side's from there.
        let (mut drawn, sections) = corner();
        let tip = p(20.0, 0.0);
        let far = drawn.iter().position(|[a, _]| (a.distance(tip) - 2.1).abs() < 1e-6).unwrap();
        drawn[far][1] = p(17.9, 0.4);
        let placed = sewn(&drawn, 0.4);
        let (made, _) = fanned(&placed, &drawn, &sections, &mut Budget::DEFAULT.meter()).unwrap();
        let stays = |from: f64, before: bool| {
            let k = drawn.iter().position(|[a, _]| (a.distance(tip) - from).abs() < 1e-6 && (a.y() == 0.0) == before).unwrap();
            made.contains(&placed[k])
        };
        assert!(stays(1.5, true) && !stays(1.2, true) && !stays(0.9, true), "{made:?}");
        assert!(stays(1.2, false) && !stays(0.9, false), "{made:?}");
    }

    #[test]
    fn req_sat_036_a_fan_is_the_same_whichever_way_the_corner_lies() {
        let (drawn, sections) = corner();
        let fan = |drawn: &[Pair], sections: &[Section]| fanned(&sewn(drawn, 0.4), drawn, sections, &mut Budget::DEFAULT.meter()).unwrap().0;
        let made = fan(&drawn, &sections);
        // Turned by 30°.
        let (s, c) = stitchcraft_core::math::sin_cos(std::f64::consts::FRAC_PI_6);
        let turned = |q: Point| p(c * q.x() - s * q.y(), s * q.x() + c * q.y());
        let other = fan(
            &drawn.iter().map(|pair| pair.map(turned)).collect::<Vec<_>>(),
            &sections.iter().map(|section| section.clone().map(|rail| rail.into_iter().map(turned).collect())).collect::<Vec<_>>(),
        );
        assert_eq!(made.len(), other.len());
        assert!(made.iter().flatten().zip(other.iter().flatten()).all(|(q, now)| turned(*q).distance(*now) < 1e-6), "{other:?}");
        // The column cut into 2 sections at the tip, whose rails share their ends there.
        let cut = vec![
            [vec![p(0.0, 0.0), p(20.0, 0.0)], vec![p(0.0, 3.0), p(17.0, 3.0), p(19.7, 0.3)]],
            [vec![p(20.0, 0.0), p(20.0, 19.8)], vec![p(19.7, 0.3), p(17.0, 3.0), p(17.0, 19.8)]],
        ];
        assert_eq!(fan(&drawn, &cut), made);
    }

    #[test]
    fn req_sat_036_a_fan_follows_an_edge_that_bends() {
        // The outer rail bends by 20° 0.6 mm before the tip, up to where the first whole stitch lies.
        let (drawn, mut sections) = corner();
        let (s, c) = stitchcraft_core::math::sin_cos(20.0_f64.to_radians());
        let before = |far: f64| p(19.4 - far * c, far * s);
        sections[0][0] = vec![before(6.0), p(19.4, 0.0), p(20.0, 0.0), p(20.0, 19.8)];
        let placed = sewn(&drawn, 0.4);
        let (made, _) = fanned(&placed, &drawn, &sections, &mut Budget::DEFAULT.meter()).unwrap();
        // Its stitches start on the rail moved out square to itself, less near the tip, as open as a right angle is.
        let half = std::f64::consts::FRAC_1_SQRT_2;
        let open = (half - 0.4) / 0.4;
        let reach = 0.6 + 0.6 * c;
        let mut edge = vec![p(20.0 + 0.4 * open, -0.4 * open)];
        for k in 0..8 {
            let share = f64::from(k) / 8.0;
            let (at, out) = if share * reach < 0.6 { (p(20.0 - share * reach, 0.0), (0.0, -1.0)) } else { (before(share * reach - 0.6), (-s, -c)) };
            edge.push(moved(at, out, 0.4 * (open + (1.0 - open) * share)));
        }
        edge.push(p(18.8, -0.4));
        let fan: Vec<Point> = made.iter().filter(|pair| !placed.contains(pair)).map(|pair| pair[0]).filter(|q| q.y() < 0.0 && q.x() < 20.0).collect();
        assert!(fan.len() >= 2, "{fan:?}");
        let off = |q: &Point| edge.windows(2).map(|two| crate::normalize::stroke::distance_to_segment(*q, two[0], two[1])).fold(f64::MAX, f64::min);
        assert!(fan.iter().all(|q| off(q) < 1e-6), "{:?} off {edge:?}", fan.iter().map(off).collect::<Vec<_>>());
    }

    #[test]
    fn req_sat_036_a_fan_looks_no_farther_along_its_rail_than_it_can_reach() {
        let rail: Vec<Point> = (0..9).map(|k| p(2.0 * f64::from(k), 0.0)).collect();
        assert_eq!(nearby(&rail, 1, false), rail[1..5]);
        assert_eq!(nearby(&rail, 5, true), rail[2..6].iter().rev().copied().collect::<Vec<_>>());
        assert_eq!(nearby(&rail, 1, true), [rail[1], rail[0]]);
        assert_eq!((way(rail[0], rail[1]), way(rail[1], rail[1])), (Some((1.0, 0.0)), None));
    }

    #[test]
    fn req_sat_036_a_corner_with_no_sharp_tip_keeps_its_pairs() {
        let (drawn, mut sections) = corner();
        let placed = sewn(&drawn, 0.4);
        // The outer rail cut round, in turns of 15°.
        let round: Vec<Point> =
            (0..=6).map(|k| stitchcraft_core::math::sin_cos(f64::from(k) * std::f64::consts::PI / 12.0)).map(|(s, c)| p(19.0 + s, 1.0 - c)).collect();
        sections[0][0] = [vec![p(0.0, 0.0)], round, vec![p(20.0, 19.8)]].concat();
        assert_eq!(fanned(&placed, &drawn, &sections, &mut Budget::DEFAULT.meter()).unwrap(), (placed.clone(), drawn.clone()));
        // A column without a corner, and one of no pair.
        let straight: Vec<Pair> = drawn.iter().copied().take(50).collect();
        let of = &sewn(&straight, 0.4);
        assert_eq!(fanned(of, &straight, &sections, &mut Budget::DEFAULT.meter()).unwrap().0, *of);
        assert!(fanned(&[], &[], &[], &mut Budget::DEFAULT.meter()).unwrap().0.is_empty());
    }

    #[test]
    fn req_sat_036_a_fan_is_the_column_s_work() {
        let (drawn, sections) = corner();
        let made = |budget: Budget| fanned(&sewn(&drawn, 0.4), &drawn, &sections, &mut budget.meter());
        for units in 0.. {
            if made(Budget { max_work: units, ..Budget::DEFAULT }).is_ok() {
                assert!(units > 100, "fanned within {units} units");
                break;
            }
        }
        for few in [10, 100] {
            assert_eq!(made(Budget { max_stitches: few, ..Budget::DEFAULT }), Err(Exhausted::Stitches));
        }
    }
}
