//! The way between 2 sections under the rows still to sew (`super`): over a grid of cells of the piece, a step
//! onto a cell under a row already sewn costing many times a step elsewhere, the way found then straightened.
//! It is asked only where the straight way and the ways round the edge cross too many rows already sewn.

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

/// How many cells off an end of the way its nearest cell in the piece may lie: the ends lie on the outline or
/// just past it.
const REACH: i64 = 3;
/// How many points of the way over the cells one straight stitch may take the place of.
const FAR: usize = 200;

/// The piece as a grid of cells in its rows' frame (rows of cells along the rows), for the way under the rows
/// still to sew. Which cells lie in the piece is found when first needed.
pub(super) struct Grid {
    frame: Frame,
    spacing: f64,
    u0: f64,
    v0: f64,
    /// The side of a cell, in millimetres.
    pub(super) cell: f64,
    w: usize,
    h: usize,
    inside: Option<Vec<bool>>,
}

// The grid's cells are counted from a box no bigger than `MOST_CELLS` cells, so every cast of a cell's number
// or place is a small whole number, and a place outside the grid is refused before it is cast.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, clippy::cast_possible_wrap)]
impl Grid {
    /// The grid over the box round `part` in `frame`, a cell wider all round, for rows `spacing` apart.
    pub(super) fn new(part: &Polygon, frame: &Frame, spacing: f64) -> Grid {
        let us = part.outline.iter().map(|&p| frame.u(p));
        let vs = part.outline.iter().map(|&p| frame.v(p));
        let (u0, u1) = us.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), u| (a.min(u), b.max(u)));
        let (v0, v1) = vs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
        let (bw, bh) = ((u1 - u0).max(CELL), (v1 - v0).max(CELL));
        let cell = CELL.max((bw * bh / MOST_CELLS).sqrt());
        let (w, h) = ((bw / cell).ceil() as usize + 3, (bh / cell).ceil() as usize + 3);
        Grid { frame: *frame, spacing, u0: u0 - cell, v0: v0 - cell, cell, w, h, inside: None }
    }

    /// How many cells it has.
    pub(super) fn count(&self) -> usize {
        self.w * self.h
    }

    /// The middle of cell `c`, along the rows and across them.
    pub(super) fn centre(&self, c: usize) -> (f64, f64) {
        let (i, j) = (c % self.w, c / self.w);
        (self.u0 + (i as f64 + 0.5) * self.cell, self.v0 + (j as f64 + 0.5) * self.cell)
    }

    /// The cell in column `i` and row `j`, when the grid has it.
    fn cell_at(&self, i: i64, j: i64) -> Option<usize> {
        let in_grid = (0..self.w as i64).contains(&i) && (0..self.h as i64).contains(&j);
        in_grid.then(|| j as usize * self.w + i as usize)
    }

    /// The cell that holds the place `u` along the rows and `v` across them.
    pub(super) fn at(&self, u: f64, v: f64) -> Option<usize> {
        self.cell_at(((u - self.u0) / self.cell).floor() as i64, ((v - self.v0) / self.cell).floor() as i64)
    }

    /// The cells at most `reach` columns and rows from cell `c`, itself among them, by their numbers.
    pub(super) fn round(&self, c: usize, reach: i64) -> impl Iterator<Item = usize> {
        let (ci, cj) = ((c % self.w) as i64, (c / self.w) as i64);
        (-reach..=reach).flat_map(move |dj| (-reach..=reach).filter_map(move |di| self.cell_at(ci + di, cj + dj)))
    }

    /// Which cells lie under the rows `sewn`: those a row's band, half the spacing either side of it, reaches.
    pub(super) fn under_rows(&self, sewn: &[(Span, [Point; 2])], meter: &mut Meter) -> Result<Vec<bool>, Exhausted> {
        let mut on = vec![false; self.count()];
        let half = 0.5 * self.spacing;
        // The columns or rows of cells, of `most`, that the stretch from `lo` to `hi` reaches, from `start`.
        let reached = |lo: f64, hi: f64, start: f64, most: usize| {
            let from = ((lo - start) / self.cell).floor().max(0.0) as usize;
            from..(((hi - start) / self.cell).ceil().max(0.0) as usize).min(most)
        };
        for (span, [s, e]) in sewn {
            let (lo, hi) = (self.frame.u(*s).min(self.frame.u(*e)), self.frame.u(*s).max(self.frame.u(*e)));
            let columns = reached(lo, hi, self.u0, self.w);
            for j in reached(span.across - half, span.across + half, self.v0, self.h) {
                meter.charge(1 + columns.len() as u64)?;
                for i in columns.clone() {
                    if let Some(c) = on.get_mut(j * self.w + i) {
                        *c = true;
                    }
                }
            }
        }
        Ok(on)
    }

    /// The cell of `inside` nearest `at`, a place on the piece's outline or just past it.
    pub(super) fn nearest_inside(&self, at: Point, inside: &[bool]) -> Option<usize> {
        let (u, v) = (self.frame.u(at), self.frame.v(at));
        let start = self.at(u, v)?;
        let within = |c: &usize| inside.get(*c).copied().unwrap_or(false);
        if within(&start) {
            return Some(start);
        }
        let away = |c: usize| {
            let (cu, cv) = self.centre(c);
            hypot(cu - u, cv - v)
        };
        self.round(start, REACH).filter(within).min_by(|&a, &b| away(a).total_cmp(&away(b)))
    }

    /// What stepping from cell `a` to `b` beside it costs: its length, [`ON_SEWN`] times over onto a cell `on`
    /// rows already sewn.
    pub(super) fn step(&self, a: usize, b: usize, on: &[bool]) -> f64 {
        // By the cells' numbers, not their places, so that ways of as many steps cost exactly the same wherever they lie.
        let straight = a % self.w == b % self.w || a / self.w == b / self.w;
        let length = if straight { self.cell } else { std::f64::consts::SQRT_2 * self.cell };
        length * if on.get(b).copied().unwrap_or(false) { ON_SEWN } else { 1.0 }
    }

    /// The cheapest way from cell `from` to `to` over the cells of `inside`, each step to one of the 8 round it
    /// ([`Grid::step`]); `None` where no way joins them.
    pub(super) fn cheapest(&self, [from, to]: [usize; 2], inside: &[bool], on: &[bool], meter: &mut Meter) -> Result<Option<Vec<usize>>, Exhausted> {
        let mut cost = vec![f64::INFINITY; self.count()];
        let mut came: Vec<Option<usize>> = vec![None; self.count()];
        let mut heap = std::collections::BinaryHeap::new();
        if let Some(c) = cost.get_mut(from) {
            *c = 0.0;
        }
        heap.push((std::cmp::Reverse(0_u64), from));
        while let Some((std::cmp::Reverse(bits), c)) = heap.pop() {
            meter.charge(1)?;
            let here = f64::from_bits(bits);
            // A cell reached more cheaply since is done.
            if cost.get(c).is_none_or(|&least| here > least) {
                continue;
            }
            if c == to {
                break;
            }
            for d in self.round(c, 1).filter(|&d| inside.get(d).copied().unwrap_or(false)) {
                let there = here + self.step(c, d, on);
                if let (Some(least), Some(back)) = (cost.get_mut(d), came.get_mut(d))
                    && there < *least
                {
                    (*least, *back) = (there, Some(c));
                    heap.push((std::cmp::Reverse(there.to_bits()), d));
                }
            }
        }
        // Back from the end: each cell was reached from one that costs less, down to the first.
        let mut cells = vec![to];
        let mut at = to;
        while at != from {
            meter.charge(1)?;
            let Some(&Some(back)) = came.get(at) else { return Ok(None) };
            cells.push(back);
            at = back;
        }
        cells.reverse();
        Ok(Some(cells))
    }

    /// The way `points` straightened: from each point on, one stitch to the farthest of the next [`FAR`] that a
    /// straight stitch reaches inside the piece, crossing no more of the rows `sewn` than the way to it does.
    pub(super) fn straightened(
        &self,
        points: &[Point],
        sewn: &[(Span, [Point; 2])],
        rings: &Rings<'_>,
        meter: &mut Meter,
    ) -> Result<Vec<Point>, Exhausted> {
        let mut kept: Vec<Point> = points.first().copied().into_iter().collect();
        let mut i = 0;
        while let Some((&a, ahead)) = points.get(i..).and_then(<[Point]>::split_first)
            && !ahead.is_empty()
        {
            let mut far = 1;
            for n in (2..=ahead.len().min(FAR)).rev() {
                let (Some(way), Some(&b)) = (points.get(i..=i + n), ahead.get(n - 1)) else { continue };
                if crossings(&[a, b], sewn, self.frame, meter)? <= crossings(way, sewn, self.frame, meter)? && self.clear(a, b, rings, meter)? {
                    far = n;
                    break;
                }
            }
            kept.extend(ahead.get(far - 1));
            i += far;
        }
        Ok(kept)
    }

    /// Whether the stitch from `a` to `b` stays in the piece, looked at every cell's side or nearer, but for its
    /// ends.
    fn clear(&self, a: Point, b: Point, rings: &Rings<'_>, meter: &mut Meter) -> Result<bool, Exhausted> {
        let steps = (a.distance(b) / self.cell).ceil().max(2.0) as usize;
        for k in 1..steps {
            if !rings.covers(a.lerp(b, k as f64 / steps as f64), meter)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The way from `p` to `q` over the cells in the piece ([`Grid::cheapest`]), kept off the cells under the
    /// rows `sewn` where it can be, and straightened; `None` where no way joins them.
    pub(super) fn under(
        &mut self,
        p: Point,
        q: Point,
        sewn: &[(Span, [Point; 2])],
        rings: &Rings<'_>,
        meter: &mut Meter,
    ) -> Result<Option<Vec<Point>>, Exhausted> {
        let inside = match self.inside.take() {
            Some(inside) => inside,
            None => self.covered(rings, meter)?,
        };
        let on = self.under_rows(sewn, meter)?;
        let ends = self.nearest_inside(p, &inside).zip(self.nearest_inside(q, &inside));
        let cells = ends.map_or(Ok(None), |(from, to)| self.cheapest([from, to], &inside, &on, meter))?;
        self.inside = Some(inside);
        let Some(cells) = cells else { return Ok(None) };
        let middles = cells.iter().filter_map(|&c| {
            let (u, v) = self.centre(c);
            self.frame.point(u, v)
        });
        let points: Vec<Point> = std::iter::once(p).chain(middles).chain(std::iter::once(q)).collect();
        self.straightened(&points, sewn, rings, meter).map(Some)
    }

    /// Which cells lie in the piece, by their middles.
    pub(super) fn covered(&self, rings: &Rings<'_>, meter: &mut Meter) -> Result<Vec<bool>, Exhausted> {
        let mut inside = Vec::with_capacity(self.count());
        for c in 0..self.count() {
            meter.charge(1)?;
            let (u, v) = self.centre(c);
            inside.push(self.frame.point(u, v).map_or(Ok(false), |at| rings.covers(at, meter))?);
        }
        Ok(inside)
    }
}
