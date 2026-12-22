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
fn number(key: &str, or: f64) -> f64 {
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
    let step = number("SC_X_TIP_STEP", 0.4);
    let mut out = Vec::with_capacity(placed.len());
    let mut next = 0;
    for (run, inner) in corners(drawn) {
        let pick = |pair: &Pair, rail: usize| if rail == 0 { pair[0] } else { pair[1] };
        let tiny = |k: &usize| drawn.get(*k).is_some_and(|[a, b]| a.distance(*b) < least);
        let (Some(i), Some(j)) = (run.clone().find(tiny), run.clone().rev().find(tiny)) else { continue };
        if i < next + 1 || j + 1 >= drawn.len() {
            continue;
        }
        let (Some(before), Some(after)) = (drawn.get(i - 1), drawn.get(j + 1)) else { continue };
        let outer = 1 - inner;
        let (a, b) = (pick(before, outer), pick(after, outer));
        // The tip: the outer rail's sharp vertex nearest both.
        let rail: Vec<Point> = {
            let mut all: Vec<Point> = sections.iter().flat_map(|s| if outer == 0 { s[0].clone() } else { s[1].clone() }).collect();
            all.dedup_by(|p, q| p.distance(*q) < 1e-6);
            all
        };
        let mut tip: Option<(f64, Point)> = None;
        for three in rail.windows(3) {
            let &[p, v, q] = three else { continue };
            let (Some(u), Some(w)) = (unit(p, v), unit(v, q)) else { continue };
            let far = v.distance(a) + v.distance(b);
            if u.0 * w.0 + u.1 * w.1 < 0.5 && far < 6.0 && tip.is_none_or(|(least, _)| far < least) {
                tip = Some((far, v));
            }
        }
        let Some((_, tip)) = tip else { continue };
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
            let hub = go(tip, way, -deep);
            for side in [0, 1] {
                for k in 1..=count {
                    let x = if side == 0 { deep * f64::from(count - k) / f64::from(count) } else { deep * f64::from(k) / f64::from(count) };
                    if side == 1 && k == count {
                        continue;
                    }
                    let [one, other] = edges(x);
                    out.push(ordered(if side == 0 { one } else { other }, hub));
                }
            }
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
pub(crate) fn thinned(pairs: &[Pair]) -> Vec<Pair> {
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
