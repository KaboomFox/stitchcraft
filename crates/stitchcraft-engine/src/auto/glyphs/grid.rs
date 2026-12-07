//! The cells a run inside a glyph's part may pass through, and the shortest way through them (M15.8,
//! `docs/src/design/fonts.md` › Routing inside a glyph): a grid of [`CELL`] over the part, searched from the
//! nearest cell first (Dijkstra), and the way pulled straight wherever the straight line keeps to the cells.

use stitchcraft_core::{Exhausted, Meter, Point};

/// The side of a cell of the grid a run inside a part is found on, in millimetres.
pub(crate) const CELL: f64 = 0.25;

/// How far outside a part's outline a run may pass, in millimetres: a column's end reaches past the outline
/// by its pull compensation.
pub(crate) const REACH: f64 = 0.5;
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
        let count = |span: f64| if span.is_finite() && span > 0.0 { whole((span / CELL).ceil()).saturating_add(1) } else { 1 };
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
        Point::new(origin.x() + (cells(column) + 0.5) * CELL, origin.y() + (cells(row) + 0.5) * CELL).unwrap_or(origin)
    }

    fn cell(&self, p: Point) -> Option<usize> {
        let (column, row) = ((p.x() - self.origin.x()) / CELL, (p.y() - self.origin.y()) / CELL);
        if !(column >= 0.0 && row >= 0.0) {
            return None;
        }
        let (column, row) = (whole(column), whole(row));
        (column < self.across && row < self.rows).then_some(row * self.across + column)
    }

    fn is_open(&self, p: Point) -> bool {
        self.cell(p).is_some_and(|cell| self.open.get(cell).copied().unwrap_or(false))
    }

    /// Whether the straight line from `a` to `b` keeps to open cells, sampled a fifth of a cell apart.
    fn clear(&self, a: Point, b: Point, meter: &mut Meter) -> Result<bool, Exhausted> {
        let steps = whole((a.distance(b) / (CELL / 5.0)).ceil().max(1.0)).max(1);
        meter.charge(u64::try_from(steps).unwrap_or(u64::MAX))?;
        Ok((0..=steps).all(|k| {
            let t = cells(k) / cells(steps);
            Point::new(a.x() + (b.x() - a.x()) * t, a.y() + (b.y() - a.y()) * t)
                .is_ok_and(|p| p.distance(a) <= CELL || p.distance(b) <= CELL || self.is_open(p))
        }))
    }

    /// The shortest way from `a` to `b` through the open cells, pulled straight where the straight line keeps
    /// to them: its corners, from `a` to `b`. `a`'s cell and `b`'s are always open. `None` when the cells don't
    /// join them.
    pub(crate) fn way(&self, a: Point, b: Point, meter: &mut Meter) -> Result<Option<Vec<Point>>, Exhausted> {
        if self.clear(a, b, meter)? {
            return Ok(Some(vec![a, b]));
        }
        let (Some(from), Some(to)) = (self.cell(a), self.cell(b)) else { return Ok(None) };
        let count = self.open.len();
        let mut best = vec![f64::INFINITY; count];
        let mut back = vec![usize::MAX; count];
        let mut queue: std::collections::BTreeSet<(usize, usize)> = std::collections::BTreeSet::new();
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
            let across = self.across.max(1);
            let (row, column) = (cell / across, cell % across);
            for (dr, dc) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
                let (Some(r), Some(c)) = (row.checked_add_signed(dr), column.checked_add_signed(dc)) else { continue };
                if r >= self.rows || c >= self.across {
                    continue;
                }
                let near = r * self.across + c;
                if near != to && !self.open.get(near).copied().unwrap_or(false) {
                    continue;
                }
                let step = if dr != 0 && dc != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
                let total = here + step;
                if best.get(near).is_some_and(|&old| total < old) {
                    if let Some(slot) = best.get_mut(near) {
                        *slot = total;
                    }
                    if let Some(slot) = back.get_mut(near) {
                        *slot = cell;
                    }
                    queue.insert((whole(total * 1000.0), near));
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
                if self.clear(anchor, p, meter)? {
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

/// `value`, a whole number of cells, as a count: 0 below 0 and for NaN, saturated far above.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a saturating cast of a whole number
fn whole(value: f64) -> usize {
    value.max(0.0) as usize
}

/// `count` cells as a number: exact for every grid [`Grid::of`] meters.
#[allow(clippy::cast_precision_loss)] // a count of cells, far below 2^52
fn cells(count: usize) -> f64 {
    count as f64
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;
    use crate::design::{FillRule, Path, Segment, Subpath};
    use crate::normalize::region;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// A U 12 mm wide and 10 mm tall: 2 stems 1 mm wide joined along the baseline.
    fn u() -> Grid {
        let ring = [(12.0, 0.0), (12.0, -10.0), (11.0, -10.0), (11.0, -1.0), (1.0, -1.0), (1.0, -10.0), (0.0, -10.0)];
        let segments = ring.iter().map(|&(x, y)| Segment::Line(p(x, y))).collect();
        let path = Path { subpaths: vec![Subpath { start: p(0.0, 0.0), segments, closed: true }] };
        let mut meter = Budget::DEFAULT.meter();
        let parts = region::build(&path, FillRule::NonZero, &mut meter).unwrap().region.parts;
        Grid::of(&parts[0], &mut meter).unwrap()
    }

    #[test]
    fn req_font_050_a_run_goes_round_through_the_part_and_has_no_way_from_outside_its_grid_or_cells() {
        let grid = u();
        let mut meter = Budget::DEFAULT.meter();
        let (a, b) = (p(0.5, -9.0), p(11.5, -9.0));
        let way = grid.way(a, b, &mut meter).unwrap().unwrap();
        assert_eq!((way.first(), way.last()), (Some(&a), Some(&b)));
        assert!(way.len() > 2 && way.iter().any(|at| at.y() > -2.0), "down a stem, along the baseline and up: {way:?}");
        // Inside a stem the run goes straight.
        let up = p(0.5, -2.0);
        assert_eq!(grid.way(a, up, &mut meter).unwrap(), Some(vec![a, up]));
        // Left of and above the grid.
        assert_eq!(grid.way(p(-50.0, -50.0), a, &mut meter).unwrap(), None);
        // In the grid's last cell, which no open cell touches.
        assert_eq!(grid.way(p(12.0 + REACH + CELL + 0.1, REACH + CELL + 0.1), a, &mut meter).unwrap(), None);
    }

    #[test]
    fn req_font_050_a_place_lies_from_a_segment_by_its_nearest_point() {
        let (a, b) = (p(1.0, 2.0), p(3.0, 2.0));
        assert_eq!(to_segment(p(2.0, 3.0), a, b), 1.0);
        assert_eq!(to_segment(p(6.0, 6.0), a, b), 5.0);
        assert_eq!(to_segment(p(-2.0, -2.0), a, b), 5.0);
        assert_eq!(to_segment(p(4.0, 6.0), a, a), 5.0);
    }
}
