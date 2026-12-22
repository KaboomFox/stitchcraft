//! EXPERIMENT (branch x/border-tips, never merged): the tips of mitred corners and the bends of automatic satin
//! columns. `SC_X_BORDER_TIPS`, words joined by commas:
//!
//! - `tip`: near a sharp corner's tip the stitches of each side are too short to sew. The last of them give way to a
//!   few stitches across both sides, shorter and shorter, to the tip, and one stitch back along the divider.
//! - `tipfan`: a small fan from the divider to both edges instead.
//! - `curve`: pairs are spaced where they sew, a bend's outside isn't opened, and the crowded points inside move in
//!   further, every 2nd, 4th and 8th by its own share.
#![allow(clippy::disallowed_methods)]

use stitchcraft_core::Point;
use stitchcraft_core::math::hypot;

use crate::generators::satin::column::Section;
use crate::generators::satin::pairs::Pair;

/// Whether `word` is on.
pub(crate) fn on(word: &str) -> bool {
    std::env::var("SC_X_BORDER_TIPS").is_ok_and(|v| v.split(',').any(|w| w == word))
}

/// A number of the experiment, `or` unless the environment sets it.
pub(crate) fn number(key: &str, or: f64) -> f64 {
    std::env::var(key).ok().and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(or)
}

fn unit(a: Point, b: Point) -> Option<(f64, f64)> {
    let (x, y) = (b.x() - a.x(), b.y() - a.y());
    let l = hypot(x, y);
    (l > 1e-9).then(|| (x / l, y / l))
}

fn go(p: Point, (x, y): (f64, f64), by: f64) -> Point {
    Point::new(p.x() + x * by, p.y() + y * by).unwrap_or(p)
}

/// `line` from its start to its point nearest `to`, within its first 5 mm.
fn cut(line: &[Point], to: Point) -> Vec<Point> {
    let mut best = (f64::MAX, vec![to]);
    let (mut sofar, mut kept) = (0.0, Vec::new());
    for side in line.windows(2) {
        let &[p, q] = side else { continue };
        kept.push(p);
        let (dx, dy) = (q.x() - p.x(), q.y() - p.y());
        let t = (((to.x() - p.x()) * dx + (to.y() - p.y()) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
        let on = p.lerp(q, t);
        if on.distance(to) < best.0 - 1e-6 {
            let mut line = kept.clone();
            line.push(on);
            best = (on.distance(to), line);
        }
        sofar += p.distance(q);
        if sofar > 5.0 {
            break;
        }
    }
    best.1
}

fn length(line: &[Point]) -> f64 {
    line.windows(2).map(|two| two[0].distance(two[1])).sum()
}

/// The point `at` along `line` and the way it goes there.
fn walk(line: &[Point], at: f64) -> (Point, (f64, f64)) {
    let mut left = at;
    let mut last = (line.first().copied().unwrap_or(Point::ORIGIN), (1.0, 0.0));
    for two in line.windows(2) {
        let (long, way) = (two[0].distance(two[1]), unit(two[0], two[1]).unwrap_or((1.0, 0.0)));
        if left <= long {
            return (go(two[0], way, left), way);
        }
        left -= long;
        last = (two[1], way);
    }
    last
}

/// The runs of `drawn` along mitred corners' dividers, each with its inner rail.
fn corners(drawn: &[Pair]) -> Vec<(std::ops::Range<usize>, usize)> {
    let long: Vec<f64> = drawn.iter().map(|[a, b]| a.distance(*b)).collect();
    let mut sorted = long.clone();
    sorted.sort_by(f64::total_cmp);
    let short = 0.97 * sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
    let mut found = Vec::new();
    let mut k = 0;
    while k < long.len() {
        let run = long.iter().skip(k).take_while(|&&l| l < short).count();
        let corner = drawn.get(k.saturating_sub(1)..(k + run + 1).min(drawn.len())).unwrap_or_default();
        if let (true, Some(before), Some(after)) = (run > 0, corner.first(), corner.last()) {
            let inner = usize::from(before[1].distance(after[1]) < before[0].distance(after[0]));
            let on = |pair: &Pair| if inner == 0 { pair[0] } else { pair[1] };
            let round: f64 = corner.windows(2).map(|two| on(&two[0]).distance(on(&two[1]))).sum();
            if on(before).distance(on(after)) < 0.5 * round {
                found.push((k..k + run, inner));
            }
        }
        k += run + 1;
    }
    found
}

/// `placed`, the column's pairs as they sew, with the tips of its mitred corners sewn anew; `drawn` are the pairs as the
/// rails of `sections` have them, one for each.
pub(crate) fn tips(placed: Vec<Pair>, drawn: &[Pair], sections: &[Section], pull: f64) -> Vec<Pair> {
    let fan = on("tipfan");
    if !(fan || on("tip")) || placed.len() != drawn.len() {
        return placed;
    }
    let least = number("SC_X_TIP_FROM", 0.5);
    let step = number("SC_X_TIP_STEP", 0.5);
    let mut out = Vec::with_capacity(placed.len());
    let mut next = 0;
    for (run, inner) in corners(drawn) {
        let pick = |pair: &Pair, rail: usize| if rail == 0 { pair[0] } else { pair[1] };
        let outer = 1 - inner;
        // The tip: the outer rail's sharp vertex nearest the run's middle pair.
        let long = |k: usize| drawn.get(k).map_or(f64::MAX, |[a, b]| a.distance(*b));
        let Some(middle) = run.clone().min_by(|a, b| long(*a).total_cmp(&long(*b))).and_then(|k| drawn.get(k)).map(|pair| pick(pair, outer)) else { continue };
        let rail: Vec<Point> = {
            let mut all: Vec<Point> = sections.iter().flat_map(|s| if outer == 0 { s[0].clone() } else { s[1].clone() }).collect();
            all.dedup_by(|p, q| p.distance(*q) < 1e-6);
            all
        };
        let mut tip: Option<(f64, Point)> = None;
        for three in rail.windows(3) {
            let &[p, v, q] = three else { continue };
            let (Some(u), Some(w)) = (unit(p, v), unit(v, q)) else { continue };
            let far = v.distance(middle);
            if u.0 * w.0 + u.1 * w.1 < number("SC_X_TIP_TURN", 0.64) && far < 2.0 && tip.is_none_or(|(least, _)| far < least) {
                tip = Some((far, v));
            }
        }
        let Some((_, tip)) = tip else { continue };
        // The pairs that give way: too short, or their outer point near the tip.
        let edge = number("SC_X_TIP_EDGE", 1.0);
        let tiny = |k: &usize| long(*k) < least || drawn.get(*k).is_some_and(|pair| pick(pair, outer).distance(tip) < edge);
        let (Some(i), Some(j)) = (run.clone().find(tiny), run.clone().rev().find(tiny)) else { continue };
        if i < next + 1 || j + 1 >= drawn.len() {
            continue;
        }
        // Both sides give way as near the tip as the nearer one, so that the fan is centred on the divider.
        let from = |k: usize| drawn.get(k).map_or(f64::MAX, |pair| pick(pair, outer).distance(tip));
        let near = from(i - 1).min(from(j + 1)) + 0.2;
        let inside = |k: &usize| from(*k) < near;
        let (Some(i), Some(j)) = ((i..=j).find(inside), (i..=j).rev().find(inside)) else { continue };
        let (Some(before), Some(after)) = (drawn.get(i - 1), drawn.get(j + 1)) else { continue };
        let (a, b) = (pick(before, outer), pick(after, outer));
        let foot = pick(before, inner).lerp(pick(after, inner), 0.5);
        let Some(way) = unit(foot, tip) else { continue };
        let depth = |p: Point| (tip.x() - p.x()) * way.0 + (tip.y() - p.y()) * way.1;
        let (da, db) = (depth(a), depth(b));
        let deep = da.min(db);
        if deep < 0.3 {
            continue;
        }
        out.extend(placed.get(next..i).unwrap_or_default());
        next = j + 1;
        let square = {
            let s = (-way.1, way.0);
            if (a.x() - tip.x()) * s.0 + (a.y() - tip.y()) * s.1 > 0.0 { s } else { (way.1, -way.0) }
        };
        // The 2 edges at a depth, as far out as they sew.
        let edges = |x: f64| {
            let wide = pull * (x / deep).min(1.0);
            [go(tip.lerp(a, x / da), square, wide), go(tip.lerp(b, x / db), square, -wide)]
        };
        let ordered = |outside: Point, inside: Point| if outer == 0 { [outside, inside] } else { [inside, outside] };
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let count = (deep / step).round().max(1.0) as u32;
        if fan {
            // The outer rail from the tip back to where each side starts to give way.
            let at = rail.iter().position(|p| p.distance(tip) < 1e-9).unwrap_or(0);
            let back: Vec<Point> = rail.get(..=at).unwrap_or_default().iter().rev().copied().collect();
            let sides = [(cut(&back, a), a), (cut(rail.get(at..).unwrap_or_default(), b), b)];
            // How open the corner is: 0 for a sharp tip, which stays where it is drawn, 1 for one near a right angle, whose
            // edges sew as far out as the sides do.
            let sine = {
                let (Some(u), Some(w)) = (unit(tip, a), unit(tip, b)) else { continue };
                hypot(u.0 - w.0, u.1 - w.1) / 2.0
            };
            let blunt = ((sine - 0.4) / 0.4).clamp(0.0, 1.0);
            let at = |sharp: f64, open: f64| sharp + (open - sharp) * blunt;
            // The corner of the edge as it sews: where the 2 sides' needle points, their compensation out, would meet.
            let corner = go(tip, way, pull * blunt / sine.max(0.1));
            // The stitches start from places along that edge no farther apart than this, between the corner and the last
            // stitch of each side.
            let apart = at(number("SC_X_TIP_GAP_SHARP", 0.5), number("SC_X_TIP_GAP_OPEN", 0.42));
            // Where they end along the divider, from its foot to the tip, in turn from the corner out: at different places,
            // so that the fan is as thick at its foot as at the edge and its stitches don't share one needle hole.
            let open = [number("SC_X_TIP_IN1", 0.55), number("SC_X_TIP_IN2", 0.2), number("SC_X_TIP_IN3", 0.4)];
            let mut fans: [Vec<Pair>; 2] = [Vec::new(), Vec::new()];
            for (((line, _), last), made) in sides.iter().zip([i - 1, j + 1]).zip(&mut fans) {
                let long = length(line);
                let mut sewn = vec![corner];
                for k in 0..8 {
                    let share = f64::from(k) / 8.0;
                    let (on, ahead) = walk(line, share * long);
                    let normal = (ahead.1, -ahead.0);
                    let normal = if normal.0 * (on.x() - foot.x()) + normal.1 * (on.y() - foot.y()) >= 0.0 { normal } else { (-normal.0, -normal.1) };
                    sewn.push(go(on, normal, pull * (blunt + (1.0 - blunt) * share)));
                }
                sewn.extend(placed.get(last).map(|pair| pick(pair, outer)));
                let long = length(&sewn);
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let count = (long / apart).ceil().clamp(1.0, 12.0) as usize;
                for k in 1..count {
                    #[allow(clippy::cast_precision_loss)]
                    let (on, _) = walk(&sewn, long * k as f64 / count as f64);
                    let sharp = if k % 2 == 1 { 0.4 } else { 0.0 };
                    made.push(ordered(on, foot.lerp(tip, at(sharp, open.get((k - 1) % 3).copied().unwrap_or(0.0)))));
                }
            }
            let [first, second] = fans;
            out.extend(first.into_iter().rev());
            out.push(ordered(corner, foot));
            out.extend(second);
            continue;
        }
        for k in 1..count {
            let [one, other] = edges(deep * f64::from(count - k) / f64::from(count));
            // From the outside rail's own side, whichever point the needle leaves.
            out.push(if outer == 0 { [one, other] } else { [other, one] });
        }
        out.push([tip, if outer == 0 { pick(after, inner) } else { go(tip, way, -0.5 * deep) }]);
    }
    out.extend(placed.get(next..).unwrap_or_default());
    out
}

/// `pairs` with their crowded needle points moved in along their stitches: a point goes in until those that reach at least as far
/// lie as far apart there as the points of the other rail, every 2nd point furthest, every 4th less and every 8th least.
pub(crate) fn thinned(pairs: &[Pair], mitred: bool) -> Vec<Pair> {
    // Along a mitred corner's divider the inner rail's points lie farther apart than the outer's, which don't crowd.
    let mut corner = vec![false; pairs.len()];
    for (run, _) in if mitred { corners(pairs) } else { Vec::new() } {
        for slot in corner.iter_mut().skip(run.start.saturating_sub(2)).take(run.len() + 4) {
            *slot = true;
        }
    }
    const MOST: f64 = 0.5;
    // How far apart a rail's points lie about the `k`th, over 2 steps either side.
    let apart = |k: usize, rail: usize| {
        let near = pairs.get(k.saturating_sub(2)..(k + 3).min(pairs.len())).unwrap_or_default();
        let on = |pair: &Pair| if rail == 0 { pair[0] } else { pair[1] };
        let steps = near.windows(2).map(|two| on(&two[0]).distance(on(&two[1])));
        let (sum, n) = steps.fold((0.0, 0.0), |(sum, n), d| (sum + d, n + 1.0));
        if n > 0.0 { sum / n } else { 0.0 }
    };
    let shortest = number("SC_X_CURVE_SHORTEST", 1.0);
    let share = |near: f64, far: f64, every: f64, long: f64| {
        if far <= 1e-9 || near * every >= far || long < shortest { 0.0 } else { ((far / every - near) / (far - near)).clamp(0.0, MOST).min(1.0 - shortest / long) }
    };
    pairs
        .iter()
        .enumerate()
        .map(|(k, &[a, b])| {
            if corner.get(k).copied().unwrap_or(false) {
                return [a, b];
            }
            let every = match k % 8 {
                0 => return [a, b],
                4 => 8.0,
                2 | 6 => 4.0,
                _ => 2.0,
            };
            let (da, db, long) = (apart(k, 0), apart(k, 1), a.distance(b));
            [a.lerp(b, share(da, db, every, long)), b.lerp(a, share(db, da, every, long))]
        })
        .collect()
}
