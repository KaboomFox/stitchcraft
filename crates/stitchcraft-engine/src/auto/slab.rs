//! A glyph's short slab serif is the end of its stem's column (M15.6, `REQ-FONT-067`).
//!
//! Design: `docs/src/design/fonts.md` › Ends and serifs. A slab serif is a thin bar across a stem's end, as at
//! the foot of an l or the arms of an E. Its centre line runs across the stem's, so it was a column of its own
//! and the stem ended under it: the stem's last stitches lay under the serif's, a second layer of thread at the
//! letter's foot, and a serif too thin for satin ran as a line along the letter's edge. A person digitizing
//! the letter sews the stem on to the serif's end, its stitches across the stem reaching out along the serif.
//!
//! So where a glyph's column ends under another that is a short slab serif, the 2 become one: the stem's
//! column runs on along the serif's outline to its far side, its foot, and ends flat along it. A serif is
//! short when it reaches no more than [`REACH`] times the stem's width past either side of the stem, and slab
//! when it is narrower than the narrowest lettering column (`auto_min_lettering_column_mm`). It must end at
//! its own ends on both sides and have only that stem ending under it. A rung square to the stem across the
//! serif's middle spreads the stitches out to the serif's ends there. The serif then makes no column of its
//! own.
//!
//! Every step costs a unit of work.

use stitchcraft_core::{Exhausted, Meter, Point};

use super::ends::{crossing, dot, unit};
use crate::normalize::strips::Column;

/// How far past either side of its stem a slab serif reaches at most, in widths of the stem.
pub(super) const REACH: f64 = 1.5;

/// How far short of the farthest point along the stem's way, in shares of the serif's width, a point of its
/// outline still lies on its foot.
const FOOT: f64 = 0.25;

/// `found`, a glyph's columns, each as wide as `widths` says, with each short slab serif made the end of the
/// stem that ends under it, for a text whose narrowest lettering column is `narrowest`: the columns and each's
/// width, `width` reading a width's millimetres.
pub(super) fn merged<W: Copy>(
    found: Vec<Column>,
    widths: Vec<W>,
    width: impl Fn(&W) -> f64,
    narrowest: f64,
    meter: &mut Meter,
) -> Result<(Vec<Column>, Vec<W>), Exhausted> {
    let mut found = found;
    let mut widths = widths;
    // Each stem end under a serif, found once: a merge renumbers the columns after the serif.
    loop {
        meter.charge(u64::try_from(found.len()).unwrap_or(u64::MAX))?;
        let mut done = false;
        for t in 0..found.len() {
            for place in 0..2 {
                let Some(s) = found.get(t).and_then(|column| column.under.get(place).copied().flatten()) else { continue };
                let (Some(stem), Some(serif)) = (found.get(t), found.get(s)) else { continue };
                let (Some(stem_width), Some(serif_width)) = (widths.get(t).map(&width), widths.get(s).map(&width)) else { continue };
                if s == t || serif.closed || stem.closed || serif.under.iter().any(Option::is_some) || serif_width >= narrowest {
                    continue;
                }
                // Only the stem ends under the serif.
                let others = found.iter().enumerate().filter(|(k, column)| *k != t && column.under.contains(&Some(s))).count();
                if others > 0 {
                    continue;
                }
                let Some(column) = slab(stem, serif, place == 0, (stem_width, serif_width), meter)? else { continue };
                if let Some(slot) = found.get_mut(t) {
                    *slot = column;
                }
                found.remove(s);
                widths.remove(s);
                // The columns after the serif move up by one, and so do the ends under them.
                for column in &mut found {
                    for under in &mut column.under {
                        *under = under.map(|k| if k > s { k - 1 } else { k });
                    }
                }
                done = true;
                break;
            }
            if done {
                break;
            }
        }
        if !done {
            break;
        }
    }
    Ok((found, widths))
}

/// The column of `stem`, `widths` its width and the serif's, run on at its start when `start`, else at its
/// finish, along `serif`'s outline to the serif's foot: `None` when the serif isn't a short slab across the
/// stem's end.
fn slab(stem: &Column, serif: &Column, start: bool, (width, thick): (f64, f64), meter: &mut Meter) -> Result<Option<Column>, Exhausted> {
    let mut rails = stem.rails.clone();
    if start {
        rails.iter_mut().for_each(|rail| rail.reverse());
    }
    let (Some(&c0), Some(&c1)) = (rails[0].last(), rails[1].last()) else { return Ok(None) };
    // The stem's way at its end: from the middle of its rails a width back to the middle of their ends.
    let back = |rail: &[Point]| rail.iter().rev().find(|p| p.distance(*rail.last().unwrap_or(p)) >= width).copied().or(rail.first().copied());
    let (Some(b0), Some(b1)) = (back(&rails[0]), back(&rails[1])) else { return Ok(None) };
    let Some(way) = unit(b0.lerp(b1, 0.5), c0.lerp(c1, 0.5)) else { return Ok(None) };
    // The serif's outline, from the stem's first corner round to its second, without the chord between them.
    let ring = serif.outline().outline;
    meter.charge(u64::try_from(ring.len()).unwrap_or(u64::MAX))?;
    let at = |q: Point| ring.iter().position(|p| p.distance(q) <= 1e-9);
    let (Some(i), Some(j)) = (at(c0), at(c1)) else { return Ok(None) };
    let n = ring.len().saturating_sub(1);
    if n < 3 {
        return Ok(None);
    }
    // The ring's last point repeats its first.
    let forward = |from: usize, to: usize| -> Vec<Point> {
        let steps = (to + n - from) % n;
        (0..=steps).filter_map(|k| ring.get((from + k) % n).copied()).collect()
    };
    let (one, other) = (forward(i, j), forward(j, i));
    // The way round that isn't the chord: the longer.
    let path = if one.len() >= other.len() { one } else {
        let mut back = other;
        back.reverse();
        back
    };
    if path.len() < 3 {
        return Ok(None);
    }
    // Short: the serif reaches no more than REACH widths past either side of the stem.
    let Some(across) = unit(c0, c1) else { return Ok(None) };
    let chord = c0.distance(c1);
    let side = |p: Point| (p.x() - c0.x()) * across.0 + (p.y() - c0.y()) * across.1;
    let (least, most) = path.iter().fold((0.0_f64, chord), |(lo, hi), p| (lo.min(side(*p)), hi.max(side(*p))));
    if -least > REACH * width || most - chord > REACH * width {
        return Ok(None);
    }
    // The foot: the points of the path farthest along the way.
    let station = |p: Point| p.x() * way.0 + p.y() * way.1;
    let far = path.iter().map(|p| station(*p)).fold(f64::NEG_INFINITY, f64::max);
    let on_foot: Vec<bool> = path.iter().map(|p| station(*p) >= far - FOOT * thick).collect();
    let (Some(first), Some(last)) = (on_foot.iter().position(|&f| f), on_foot.iter().rposition(|&f| f)) else { return Ok(None) };
    if first >= last || on_foot.get(first..=last).is_some_and(|stretch| stretch.contains(&false)) {
        return Ok(None);
    }
    // The serif lies beyond the chord, along the way.
    if far <= station(c0).max(station(c1)) {
        return Ok(None);
    }
    let (Some(foot0), Some(foot1)) = (path.get(..=first), path.get(last..)) else { return Ok(None) };
    let mut rail0 = rails[0].clone();
    rail0.extend(foot0.iter().skip(1));
    let mut rail1 = rails[1].clone();
    rail1.extend(foot1.iter().rev().skip(1));
    let mut rungs: Vec<[Point; 2]> = stem.rungs.clone();
    // A rung square to the stem across the serif's middle, where it crosses both rails.
    let middle = (station(c0).max(station(c1)) + far) / 2.0;
    let (Some(p), Some(q)) = (crossing(&rail0, way, middle, meter)?, crossing(&rail1, way, middle, meter)?) else { return Ok(None) };
    let added = (p.distance(q) > 1e-3 && dot(unit(p, q).unwrap_or((0.0, 0.0)), way).abs() < 0.1).then_some([p, q]);
    let mut rails = [rail0, rail1];
    if start {
        rails.iter_mut().for_each(|rail| rail.reverse());
        rungs.splice(0..0, added);
    } else {
        rungs.extend(added);
    }
    let mut under = stem.under;
    if let Some(slot) = under.get_mut(usize::from(!start)) {
        *slot = None;
    }
    let mut column = stem.clone();
    (column.rails, column.rungs, column.under) = (rails, rungs, under);
    Ok(Some(column))
}
