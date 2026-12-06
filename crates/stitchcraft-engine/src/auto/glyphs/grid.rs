//! The cells a run inside a glyph's part may pass through, and the shortest way through them (M15.8,
//! `docs/src/design/fonts.md` › Routing inside a glyph): a grid of [`CELL`] over the part, searched from the
//! cheapest cell first (Dijkstra), and the way pulled straight wherever the straight line keeps to the cells.

use stitchcraft_core::{Exhausted, Meter, Point};

/// The side of a cell of the grid a run inside a part is found on, in millimetres.
pub(crate) const CELL: f64 = 0.25;

/// How far outside a part's outline a run may pass, in millimetres: a column's end reaches past the outline
/// by its pull compensation.
pub(crate) const REACH: f64 = 0.5;

/// What a step into the cell whose middle is the point costs for each cell's width: `None` where it may not go.
pub(crate) type Cost<'c> = &'c dyn Fn(Point) -> Option<f64>;
use crate::normalize::region::Polygon;

/// How far `p` lies from the segment from `a` to `b`.
pub(super) fn to_segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 { (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (a.x() + t * dx - p.x(), a.y() + t * dy - p.y());
    (x * x + y * y).sqrt()
}

/// The cells of a part, [`CELL`] wide, that a run may pass through: those whose middle lies inside the part
/// or within [`REACH`] of its outline.
pub(crate) struct Grid {
    origin: Point,
    across: usize,
    rows: usize,
    open: Vec<bool>,
}

impl Grid {
    /// The grid of `part`, a unit of work for each cell and each side of its rings for each cell near them.
    pub(crate) fn of(part: &Polygon, meter: &mut Meter) -> Result<Grid, Exhausted> {
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &part.outline {
            (min_x, min_y, max_x, max_y) = (min_x.min(p.x()), min_y.min(p.y()), max_x.max(p.x()), max_y.max(p.y()));
        }
        let origin = Point::new(min_x - REACH - CELL, min_y - REACH - CELL).unwrap_or(Point::ORIGIN);
        let count = |span: f64| if span.is_finite() && span > 0.0 { (span / CELL).ceil() as usize + 1 } else { 1 };
        let (across, rows) = (count(max_x - min_x + 2.0 * (REACH + CELL)), count(max_y - min_y + 2.0 * (REACH + CELL)));
        let cells = across.saturating_mul(rows);
        meter.charge(u64::try_from(cells).unwrap_or(u64::MAX))?;
        let sides: Vec<[Point; 2]> = part.rings().flat_map(|ring| ring.windows(2)).filter_map(|side| side.try_into().ok()).collect();
        let mut open = Vec::with_capacity(cells);
        for cell in 0..cells {
            let at = Self::middle(origin, across, cell);
            let inside = part.covers(at);
            let near = !inside && {
                meter.charge(u64::try_from(sides.len()).unwrap_or(u64::MAX))?;
                sides.iter().any(|&[a, b]| to_segment(at, a, b) <= REACH)
            };
            open.push(inside || near);
        }
        Ok(Grid { origin, across, rows, open })
    }

    fn middle(origin: Point, across: usize, cell: usize) -> Point {
        let (row, column) = (cell / across.max(1), cell % across.max(1));
        Point::new(origin.x() + (column as f64 + 0.5) * CELL, origin.y() + (row as f64 + 0.5) * CELL).unwrap_or(origin)
    }

    fn cell(&self, p: Point) -> Option<usize> {
        let (column, row) = ((p.x() - self.origin.x()) / CELL, (p.y() - self.origin.y()) / CELL);
        if !(column >= 0.0 && row >= 0.0) {
            return None;
        }
        let (column, row) = (column as usize, row as usize);
        (column < self.across && row < self.rows).then_some(row * self.across + column)
    }

    fn is_open(&self, p: Point, cost: Cost<'_>) -> bool {
        self.cell(p).is_some_and(|cell| self.open.get(cell).copied().unwrap_or(false)) && cost(p).is_some()
    }

    /// Whether the straight line from `a` to `b` keeps to open cells, sampled a fifth of a cell apart.
    fn clear(&self, a: Point, b: Point, cost: Cost<'_>, meter: &mut Meter) -> Result<bool, Exhausted> {
        let steps = (a.distance(b) / (CELL / 5.0)).ceil().max(1.0) as usize;
        meter.charge(u64::try_from(steps).unwrap_or(u64::MAX))?;
        Ok((0..=steps).all(|k| {
            let t = k as f64 / steps as f64;
            Point::new(a.x() + (b.x() - a.x()) * t, a.y() + (b.y() - a.y()) * t)
                .is_ok_and(|p| p.distance(a) <= CELL || p.distance(b) <= CELL || self.is_open(p, cost))
        }))
    }

    /// The shortest way from `a` to `b` through the open cells, pulled straight: its corners, from `a` to
    /// `b`. `None` when the cells don't join them.
    pub(crate) fn way(&self, a: Point, b: Point, meter: &mut Meter) -> Result<Option<Vec<Point>>, Exhausted> {
        self.way_by(a, b, &|_| Some(1.0), meter)
    }

    /// The cheapest way from `a` to `b` through the open cells that `cost` doesn't close, each step costing its
    /// length times `cost` at the cell it enters, pulled straight where the straight line keeps to such cells:
    /// its corners, from `a` to `b`. `a`'s cell and `b`'s are always open. `None` when no such cells join them.
    pub(crate) fn way_by(&self, a: Point, b: Point, cost: Cost<'_>, meter: &mut Meter) -> Result<Option<Vec<Point>>, Exhausted> {
        if self.clear(a, b, cost, meter)? {
            return Ok(Some(vec![a, b]));
        }
        let (Some(from), Some(to)) = (self.cell(a), self.cell(b)) else { return Ok(None) };
        let cells = self.open.len();
        let mut best = vec![f64::INFINITY; cells];
        let mut back = vec![usize::MAX; cells];
        let mut queue: std::collections::BTreeSet<(u64, usize)> = std::collections::BTreeSet::new();
        if let Some(slot) = best.get_mut(from) {
            *slot = 0.0;
        }
        queue.insert((0, from));
        while let Some((_, cell)) = queue.pop_first() {
            meter.charge(8)?;
            if cell == to {
                break;
            }
            let here = best.get(cell).copied().unwrap_or(f64::INFINITY);
            let (row, column) = ((cell / self.across) as i64, (cell % self.across) as i64);
            for (dr, dc) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
                let (r, c) = (row + dr, column + dc);
                if r < 0 || c < 0 || r as usize >= self.rows || c as usize >= self.across {
                    continue;
                }
                let near = r as usize * self.across + c as usize;
                let weight = if near == to { Some(1.0) } else { cost(Self::middle(self.origin, self.across, near)) };
                let Some(weight) = weight.filter(|_| near == to || self.open.get(near).copied().unwrap_or(false)) else { continue };
                let step = if dr != 0 && dc != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
                let total = here + step * weight;
                if best.get(near).is_some_and(|&old| total < old) {
                    if let Some(slot) = best.get_mut(near) {
                        *slot = total;
                    }
                    if let Some(slot) = back.get_mut(near) {
                        *slot = cell;
                    }
                    queue.insert(((total * 1000.0) as u64, near));
                }
            }
        }
        if back.get(to).is_none_or(|&b| b == usize::MAX) && from != to {
            return Ok(None);
        }
        let mut cells_back = vec![to];
        let mut at = to;
        while at != from {
            meter.charge(1)?;
            let Some(&up) = back.get(at) else { return Ok(None) };
            if up == usize::MAX {
                return Ok(None);
            }
            cells_back.push(up);
            at = up;
        }
        cells_back.reverse();
        let mut points: Vec<Point> = vec![a];
        points.extend(cells_back.iter().skip(1).take(cells_back.len().saturating_sub(2)).map(|&cell| Self::middle(self.origin, self.across, cell)));
        points.push(b);
        // Pulled straight: from each corner kept, on to the farthest the straight line reaches.
        let mut pulled = vec![a];
        let mut k = 0;
        while k + 1 < points.len() {
            let mut far = k + 1;
            let anchor = points.get(k).copied().unwrap_or(a);
            for j in (k + 2..points.len()).rev() {
                let Some(&p) = points.get(j) else { continue };
                if self.clear(anchor, p, cost, meter)? {
                    far = j;
                    break;
                }
            }
            if let Some(&p) = points.get(far) {
                pulled.push(p);
            }
            k = far;
        }
        Ok(Some(pulled))
    }
}
