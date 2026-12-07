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
use crate::normalize::region::geom::Envelope;
use crate::normalize::stroke::distance_to_segment;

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
        let Envelope { min_x, min_y, max_x, max_y } = Envelope::of(&part.outline);
        let origin = Point::new(min_x - REACH - CELL, min_y - REACH - CELL).unwrap_or(Point::ORIGIN);
        let count = |span: f64| if span.is_finite() { whole((span / CELL).ceil()).saturating_add(1) } else { 1 };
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
                sides.iter().any(|&[a, b]| distance_to_segment(at, a, b) <= REACH)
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
        if back.get(to).is_none_or(|&b| b == usize::MAX) {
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

    /// A place in cells from a grid's origin, across and up.
    type At = (f64, f64);

    /// A grid of `rows`, the first lowest, `#` for an open cell, with its origin at (3.5, 5.25).
    fn maze(rows: &[&str]) -> Grid {
        let across = rows.first().map_or(0, |row| row.len());
        let open = rows.iter().flat_map(|row| row.chars().map(|c| c == '#')).collect();
        Grid { origin: p(3.5, 5.25), across, rows: rows.len(), open }
    }

    /// The point `column` and `row` cells from the grid's origin.
    fn on(grid: &Grid, column: f64, row: f64) -> Point {
        p(grid.origin.x() + column * CELL, grid.origin.y() + row * CELL)
    }

    fn picture(grid: &Grid) -> Vec<String> {
        grid.open.chunks(grid.across).map(|row| row.iter().map(|&open| if open { '#' } else { '.' }).collect()).collect()
    }

    fn cells_of(grid: &Grid, way: &[Point]) -> Vec<(f64, f64)> {
        way.iter().map(|q| ((q.x() - grid.origin.x()) / CELL, (q.y() - grid.origin.y()) / CELL)).collect()
    }

    #[test]
    fn req_font_050_a_grid_lies_round_its_part_with_room_and_opens_the_cells_inside_or_near_it() {
        let mut meter = Budget::DEFAULT.meter();
        // A triangle from (3.25, 5.5) to (4.5, 5.5) and (3.25, 6.25): its bounds, out by 0.75 on each side.
        let ring = vec![p(3.25, 5.5), p(4.5, 5.5), p(3.25, 6.25), p(3.25, 5.5)];
        let grid = Grid::of(&region::Polygon { outline: ring, holes: vec![] }, &mut meter).unwrap();
        assert_eq!((grid.origin, grid.across, grid.rows), (p(2.5, 4.75), 12, 10));
        let want = [
            "............",
            "..#######...",
            ".#########..",
            ".#########..",
            ".########...",
            ".#######....",
            ".#####......",
            "..##........",
            "............",
            "............",
        ];
        assert_eq!(picture(&grid), want);
        assert_eq!(Grid::middle(grid.origin, grid.across, 27), p(3.375, 5.375));
        // Bounds too wide for a number: one column, the rows as usual.
        let ring = vec![p(-1e308, 5.5), p(1e308, 5.5), p(1e308, 6.75), p(-1e308, 6.75), p(-1e308, 5.5)];
        let grid = Grid::of(&region::Polygon { outline: ring, holes: vec![] }, &mut meter).unwrap();
        assert_eq!((grid.across, grid.rows), (1, 12));
    }

    #[test]
    fn req_font_050_a_place_is_in_the_cell_under_it_and_in_none_past_the_grid() {
        let grid = maze(&["#.....#", ".#...#.", "..#.#..", "...#..."]);
        assert_eq!(grid.cell(on(&grid, 0.0, 0.0)), Some(0));
        assert_eq!(grid.cell(on(&grid, 6.75, 3.75)), Some(27));
        assert_eq!(grid.cell(on(&grid, 3.5, 2.25)), Some(17));
        assert_eq!(grid.cell(on(&grid, -0.25, 1.5)), None, "left of it");
        assert_eq!(grid.cell(on(&grid, 1.5, -0.25)), None, "below it");
        assert_eq!(grid.cell(on(&grid, 7.0, 1.5)), None, "right of it");
        assert_eq!(grid.cell(on(&grid, 1.5, 4.0)), None, "above it");
    }

    #[test]
    fn req_font_050_a_straight_line_is_sampled_a_fifth_of_a_cell_apart_and_keeps_to_open_cells() {
        let open = maze(&["############"; 8]);
        let walled = maze(&["#####.######"; 8]);
        let (a, b) = (on(&open, 0.5, 0.5), on(&open, 9.5, 5.5));
        // 2.574 mm long: 52 steps of 0.05 mm, a unit of work each.
        let mut meter = Budget::DEFAULT.meter();
        let before = meter.work_left();
        assert!(open.clear(a, b, &mut meter).unwrap());
        assert_eq!(before - meter.work_left(), 52);
        assert!(!walled.clear(a, b, &mut meter).unwrap(), "across the closed column");
        assert!(!walled.clear(on(&open, 0.5, 7.5), on(&open, 9.5, 7.25), &mut meter).unwrap());
        // Within a cell of either end, a closed cell doesn't matter.
        assert!(walled.clear(on(&open, 5.75, 3.5), on(&open, 11.5, 6.5), &mut meter).unwrap());
        assert!(walled.clear(on(&open, 0.5, 2.5), on(&open, 5.25, 4.5), &mut meter).unwrap());
        // The cells the line from (0.5, 0.5) to (11.5, 5.5) cells passes through, and no more.
        let corridor = maze(&["##..........", ".###........", "...####.....", ".....####...", "........###.", "..........##"]);
        assert!(corridor.clear(on(&corridor, 0.5, 0.5), on(&corridor, 11.5, 5.5), &mut meter).unwrap());
    }

    #[test]
    fn req_font_050_a_way_turns_in_each_of_the_8_directions_through_the_open_cells() {
        let mut meter = Budget::DEFAULT.meter();
        let v = maze(&["#.....#", ".#...#.", "..#.#..", "...#..."]);
        let l = maze(&["#####", "....#", "....#", "....#"]);
        let cases: [(&Grid, At, At, &[At]); 4] = [
            (&v, (0.375, 0.625), (6.75, 0.25), &[(0.375, 0.625), (2.5, 2.5), (4.5, 2.5), (6.75, 0.25)]),
            (&v, (6.75, 0.25), (0.375, 0.625), &[(6.75, 0.25), (3.5, 3.5), (1.5, 1.5), (0.375, 0.625)]),
            (&l, (0.375, 0.625), (4.75, 3.25), &[(0.375, 0.625), (3.5, 0.5), (4.5, 2.5), (4.75, 3.25)]),
            (&l, (4.75, 3.25), (0.375, 0.625), &[(4.75, 3.25), (4.5, 1.5), (3.5, 0.5), (0.375, 0.625)]),
        ];
        for (grid, a, b, want) in cases {
            let way = grid.way(on(grid, a.0, a.1), on(grid, b.0, b.1), &mut meter).unwrap().unwrap();
            assert_eq!(cells_of(grid, &way), want);
        }
        // The right end of a row does not lead on to the left end of the next.
        let rows = maze(&["....#", "#...."]);
        assert_eq!(rows.way(on(&rows, 4.5, 0.5), on(&rows, 0.5, 1.5), &mut meter).unwrap(), None);
    }

    #[test]
    fn req_font_050_a_way_round_a_u_keeps_its_corners_exactly() {
        let mut meter = Budget::DEFAULT.meter();
        let grid = u();
        let cases: [(At, At, &[At]); 4] = [
            ((0.375, -9.25), (11.625, -8.5), &[(0.375, -9.25), (1.375, -1.625), (1.875, -1.375), (10.375, -1.375), (10.625, -1.875), (11.625, -8.5)]),
            ((11.625, -8.5), (0.375, -9.25), &[(11.625, -8.5), (10.625, -1.625), (10.125, -1.375), (1.625, -1.375), (1.375, -1.625), (0.375, -9.25)]),
            ((0.25, -6.0), (11.25, -0.25), &[(0.25, -6.0), (1.375, -1.625), (1.875, -1.375), (11.25, -0.25)]),
            ((11.75, -3.0), (0.875, -7.5), &[(11.75, -3.0), (10.375, -1.375), (1.625, -1.375), (1.375, -1.625), (0.875, -7.5)]),
        ];
        for (a, b, want) in cases {
            let way = grid.way(p(a.0, a.1), p(b.0, b.1), &mut meter).unwrap().unwrap();
            assert_eq!(way.iter().map(|q| (q.x(), q.y())).collect::<Vec<_>>(), want);
        }
    }
}
