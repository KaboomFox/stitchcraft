//! The way between 2 sections under the rows still to sew (`super`): over a grid of cells of the piece, a step
//! onto a cell under a row already sewn costing many times a step elsewhere, the way found then straightened.
//! Where it crosses as many sewn rows as the ways round the edge, they are as good.

use stitchcraft_core::math::hypot;
use stitchcraft_core::{Exhausted, Meter, Point};

use super::super::super::rings::Rings;
use super::{Frame, Span};
use crate::normalize::region::Polygon;

/// How many of the sewn `rows` (each with its ends as sewn) the polyline `way` crosses.
pub(super) fn crossings(way: &[Point], rows: &[(Span, [Point; 2])], frame: Frame, meter: &mut Meter) -> Result<usize, Exhausted> {
    let mut count = 0;
    for w in way.windows(2) {
        let (Some(&p), Some(&q)) = (w.first(), w.get(1)) else { continue };
        meter.charge(1 + rows.len() as u64)?;
        let (pu, pv, qu, qv) = (frame.u(p), frame.v(p), frame.u(q), frame.v(q));
        for (span, [s, e]) in rows {
            let v = span.across;
            if (pv < v) == (qv < v) {
                continue;
            }
            let t = (v - pv) / (qv - pv);
            let u = pu + t * (qu - pu);
            let (lo, hi) = (frame.u(*s).min(frame.u(*e)), frame.u(*s).max(frame.u(*e)));
            if u >= lo - 1e-6 && u <= hi + 1e-6 {
                count += 1;
            }
        }
    }
    Ok(count)
}

/// Cells this big at least, in millimetres, for the way under the rows still to sew.
const CELL: f64 = 0.1;
/// And no more cells than this in a piece.
const MOST_CELLS: f64 = 60_000.0;
/// What a step onto a cell under rows already sewn costs, times its length.
const ON_SEWN: f64 = 50.0;

/// The piece as a grid of cells in its rows' frame (rows of cells along the rows), for the way under the rows
/// still to sew. Which cells lie in the piece is found when first needed.
pub(super) struct Grid<'p> {
    part: &'p Polygon,
    frame: Frame,
    spacing: f64,
    u0: f64,
    v0: f64,
    cell: f64,
    w: usize,
    h: usize,
    inside: Option<Vec<bool>>,
}

// The grid's cells are counted from a box no bigger than `MOST_CELLS` cells, so every cast of a cell's number
// or place is a small whole number, and a place outside the grid is refused before it is cast.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, clippy::cast_possible_wrap)]
impl<'p> Grid<'p> {
    pub(super) fn new(part: &'p Polygon, frame: &Frame, spacing: f64) -> Grid<'p> {
        let us = part.outline.iter().map(|&p| frame.u(p));
        let vs = part.outline.iter().map(|&p| frame.v(p));
        let (u0, u1) = us.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), u| (a.min(u), b.max(u)));
        let (v0, v1) = vs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
        let (bw, bh) = ((u1 - u0).max(CELL), (v1 - v0).max(CELL));
        let cell = CELL.max((bw * bh / MOST_CELLS).sqrt());
        let (w, h) = ((bw / cell).ceil() as usize + 3, (bh / cell).ceil() as usize + 3);
        Grid { part, frame: *frame, spacing, u0: u0 - cell, v0: v0 - cell, cell, w, h, inside: None }
    }

    fn centre(&self, c: usize) -> (f64, f64) {
        let (i, j) = (c % self.w.max(1), c / self.w.max(1));
        (self.u0 + (i as f64 + 0.5) * self.cell, self.v0 + (j as f64 + 0.5) * self.cell)
    }

    fn at(&self, u: f64, v: f64) -> Option<usize> {
        let (i, j) = (((u - self.u0) / self.cell).floor(), ((v - self.v0) / self.cell).floor());
        if i < 0.0 || j < 0.0 || i >= self.w as f64 || j >= self.h as f64 {
            return None;
        }
        Some(j as usize * self.w + i as usize)
    }

    /// The way from `p` to `q` over the cells in the piece, steps onto cells under `sewn` rows costing
    /// `ON_SEWN` times more, straightened where a straight stitch crosses no more of those rows; `None` where
    /// no way joins them.
    pub(super) fn under(
        &mut self,
        p: Point,
        q: Point,
        sewn: &[(Span, [Point; 2])],
        rings: &Rings<'_>,
        meter: &mut Meter,
    ) -> Result<Option<Vec<Point>>, Exhausted> {
        let count = self.w.saturating_mul(self.h);
        if self.inside.is_none() {
            let mut inside = Vec::with_capacity(count);
            for c in 0..count {
                meter.charge(1)?;
                let (u, v) = self.centre(c);
                inside.push(match self.frame.point(u, v) {
                    Some(pt) => rings.covers(pt, meter)?,
                    None => false,
                });
            }
            self.inside = Some(inside);
        }
        let Some(inside) = self.inside.as_ref() else { return Ok(None) };
        // Cells under rows already sewn.
        let mut on = vec![false; count];
        let half = 0.5 * self.spacing;
        for (span, [s, e]) in sewn {
            let (lo, hi) = (self.frame.u(*s).min(self.frame.u(*e)), self.frame.u(*s).max(self.frame.u(*e)));
            let j0 = ((span.across - half - self.v0) / self.cell).floor().max(0.0) as usize;
            let j1 = (((span.across + half - self.v0) / self.cell).ceil().max(0.0) as usize).min(self.h);
            let i0 = ((lo - self.u0) / self.cell).floor().max(0.0) as usize;
            let i1 = (((hi - self.u0) / self.cell).ceil().max(0.0) as usize).min(self.w);
            for j in j0..j1 {
                meter.charge(1 + (i1.saturating_sub(i0)) as u64)?;
                for i in i0..i1 {
                    if let Some(c) = on.get_mut(j * self.w + i) {
                        *c = true;
                    }
                }
            }
        }
        // The cells in the piece nearest the 2 ends (they lie on its outline, or just past it).
        let snap = |pt: Point| -> Option<usize> {
            let (u, v) = (self.frame.u(pt), self.frame.v(pt));
            let start = self.at(u, v)?;
            if inside.get(start).copied().unwrap_or(false) {
                return Some(start);
            }
            let (ci, cj) = ((start % self.w) as i64, (start / self.w) as i64);
            let mut best: Option<(f64, usize)> = None;
            for dj in -3_i64..=3 {
                for di in -3_i64..=3 {
                    let (i, j) = (ci + di, cj + dj);
                    if i < 0 || j < 0 || i >= self.w as i64 || j >= self.h as i64 {
                        continue;
                    }
                    let c = j as usize * self.w + i as usize;
                    if inside.get(c).copied().unwrap_or(false) {
                        let (cu, cv) = self.centre(c);
                        let d = hypot(cu - u, cv - v);
                        if best.is_none_or(|(b, _)| d < b) {
                            best = Some((d, c));
                        }
                    }
                }
            }
            best.map(|(_, c)| c)
        };
        let (Some(from), Some(to)) = (snap(p), snap(q)) else { return Ok(None) };
        // The cheapest way over the cells (8 neighbours).
        let mut cost = vec![f64::INFINITY; count];
        let mut came = vec![usize::MAX; count];
        let mut heap = std::collections::BinaryHeap::new();
        if let Some(c) = cost.get_mut(from) {
            *c = 0.0;
        }
        heap.push((std::cmp::Reverse(0_u64), from));
        let w = self.w as i64;
        while let Some((std::cmp::Reverse(bits), c)) = heap.pop() {
            meter.charge(1)?;
            let here = f64::from_bits(bits);
            if cost.get(c).is_none_or(|&k| here > k) {
                continue;
            }
            if c == to {
                break;
            }
            let (ci, cj) = ((c % self.w) as i64, (c / self.w) as i64);
            for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (i, j) = (ci + di, cj + dj);
                if i < 0 || j < 0 || i >= w || j >= self.h as i64 {
                    continue;
                }
                let d = j as usize * self.w + i as usize;
                if !inside.get(d).copied().unwrap_or(false) {
                    continue;
                }
                let step = if di != 0 && dj != 0 { std::f64::consts::SQRT_2 } else { 1.0 } * self.cell;
                let k = here + step * if on.get(d).copied().unwrap_or(false) { ON_SEWN } else { 1.0 };
                if let Some(old) = cost.get_mut(d)
                    && k < *old
                {
                    *old = k;
                    if let Some(back) = came.get_mut(d) {
                        *back = c;
                    }
                    heap.push((std::cmp::Reverse(k.to_bits()), d));
                }
            }
        }
        if cost.get(to).is_none_or(|k| !k.is_finite()) {
            return Ok(None);
        }
        let mut cells = vec![to];
        let mut at = to;
        while at != from {
            meter.charge(1)?;
            let Some(&back) = came.get(at) else { return Ok(None) };
            if back == usize::MAX || cells.len() > count {
                return Ok(None);
            }
            cells.push(back);
            at = back;
        }
        cells.reverse();
        let mut pts: Vec<Point> = vec![p];
        pts.extend(cells.iter().filter_map(|&c| {
            let (u, v) = self.centre(c);
            self.frame.point(u, v)
        }));
        pts.push(q);
        // Straightened: from each point, as far on as a straight stitch stays in the piece and crosses no more
        // rows already sewn than the cells' way did.
        let mut kept = vec![p];
        let mut i = 0;
        while i + 1 < pts.len() {
            let mut j = (i + 200).min(pts.len() - 1);
            while j > i + 1 {
                meter.charge(1)?;
                let (Some(&a), Some(&b)) = (pts.get(i), pts.get(j)) else { break };
                let along = pts.get(i..=j).unwrap_or(&[]);
                let straight = crossings(&[a, b], sewn, self.frame, meter)?;
                if straight <= crossings(along, sewn, self.frame, meter)? {
                    let mut ok = true;
                    let steps = ((a.distance(b) / self.cell).ceil() as usize).max(2);
                    for k in 1..steps {
                        if !rings.covers(a.lerp(b, k as f64 / steps as f64), meter)? {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        break;
                    }
                }
                j -= 1;
            }
            if let Some(&b) = pts.get(j) {
                kept.push(b);
            }
            i = j;
        }
        let _ = self.part;
        Ok(Some(kept))
    }
}
