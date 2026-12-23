//! What each turn of a design covers, before any stitch is made (`REQ-AUTO-241`): whether a thread would show, and
//! where a run would lie hidden.
//!
//! Where shapes sewn later cover the way from one shape to the next, planning sews a run there in place of a jump
//! (`crate::moves`). It reads what covers from the stitches, which there are none of yet when the order is
//! chosen. So here the shapes themselves are painted, on a grid of [`CELL`]: for each cell the last turn whose
//! fills or satin columns hold its centre. A thread sewn in one turn shows where no later turn covers it
//! ([`Cover::showing`]). A run lies hidden in the cells that a later turn covers with the 8 round them
//! ([`Cover::hides`]), a cell inside the edge, about as far as `crate::moves` keeps from it.
//!
//! The ways of runs from one shape to every other of a turn are found together, by one search over the hidden
//! cells from all round its edge ([`Cover::ways`]). It counts in whole tenths of a cell, so it finds the same way
//! on every machine.

use std::collections::BTreeMap;

use stitchcraft_core::{Exhausted, Meter, Point};

use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;

/// The side of a cell, in mm: as far as a run keeps from the edge of what covers it.
pub(super) const CELL: f64 = 0.4;
/// How far from a shape's edge a run may start in a hidden cell, in mm: as far as a run may leave the hidden cells
/// at its ends (`crate::moves`).
const STUB: f64 = 0.8;
/// The work a cell costs to make: the default budget then allows a grid of 50 million cells.
const CELL_WORK: u64 = 10;
/// The steps from a cell to the 8 round it, by column and row, each with its length in tenths of a cell.
const STEPS: [(isize, isize, u32); 8] = [(1, 0, 10), (-1, 0, 10), (0, 1, 10), (0, -1, 10), (1, 1, 14), (-1, 1, 14), (1, -1, 14), (-1, -1, 14)];

/// Which turn covers each cell last.
pub(super) struct Cover {
    /// The corner of the grid with the least coordinates.
    min: (f64, f64),
    columns: usize,
    rows: usize,
    /// For each cell, by row then column, the last turn that covers its centre, counted from 0; 0 also where none
    /// does: nothing sews before the first turn, so what it covers hides nothing.
    last: Vec<u32>,
    /// The least of `last` over each cell and the 8 round it: 0 at the grid's border, which nothing covers.
    hidden: Vec<u32>,
}

/// A cell beside a shape that a run may start or end in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Beside {
    /// Its place in the grid.
    cell: usize,
    /// How far its centre lies from the shape's nearest point, in tenths of a cell.
    far: u32,
    /// That point.
    from: Point,
}

/// The runs from one shape: for each cell reached, how long the way is, in tenths of a cell, and the point of the
/// shape it leaves from.
pub(super) struct Ways(Vec<Option<(u32, Point)>>);

impl Cover {
    /// The grid over the boxes `reaches`, that nothing covers yet. [`CELL_WORK`] of `meter`'s work for each cell.
    pub(super) fn new(reaches: &[Envelope], meter: &mut Meter) -> Result<Cover, Exhausted> {
        // 2 cells wider on every side, so that no shape reaches the border.
        let low = |of: fn(&Envelope) -> f64| reaches.iter().map(of).fold(f64::INFINITY, f64::min) - 2.0 * CELL;
        let high = |of: fn(&Envelope) -> f64| reaches.iter().map(of).fold(f64::NEG_INFINITY, f64::max) + 2.0 * CELL;
        let min = (low(|reach| reach.min_x), low(|reach| reach.min_y));
        let (columns, rows) = (whole((high(|reach| reach.max_x) - min.0) / CELL), whole((high(|reach| reach.max_y) - min.1) / CELL));
        let size = columns.saturating_mul(rows);
        meter.charge((size as u64).saturating_mul(CELL_WORK))?;
        Ok(Cover { min, columns, rows, last: vec![0; size], hidden: vec![0; size] })
    }

    /// Marks the cells whose centres lie in `parts` as covered by `turn`, counted from 0. A unit of `meter`'s work
    /// for each row an edge crosses.
    pub(super) fn paint(&mut self, parts: &[Polygon], turn: u32, meter: &mut Meter) -> Result<(), Exhausted> {
        for part in parts {
            let mut crossed: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
            for ring in part.rings() {
                for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                    let (low, high) = if a.y() <= b.y() { (a, b) } else { (b, a) };
                    let rows = self.from(low.y(), self.min.1, self.rows)..self.from(high.y(), self.min.1, self.rows);
                    meter.charge(rows.len() as u64)?;
                    for row in rows {
                        let along = (centre(row, self.min.1) - low.y()) / (high.y() - low.y());
                        crossed.entry(row).or_default().push(low.x() + along * (high.x() - low.x()));
                    }
                }
            }
            for (row, mut crossed) in crossed {
                crossed.sort_by(f64::total_cmp);
                for [from, to] in crossed.as_chunks::<2>().0 {
                    let columns = self.from(*from, self.min.0, self.columns)..self.from(*to, self.min.0, self.columns);
                    if let Some(cells) = self.last.get_mut(row * self.columns + columns.start..row * self.columns + columns.end) {
                        cells.fill(turn);
                    }
                }
            }
        }
        Ok(())
    }

    /// Finds the cells that a run may lie hidden in, once every turn is painted.
    pub(super) fn painted(mut self) -> Cover {
        let last = |cell: usize| self.last.get(cell).copied().unwrap_or(0);
        self.hidden = (0..self.last.len()).map(|cell| self.round(cell).map(|(next, _)| last(next)).fold(last(cell), u32::min)).collect();
        self
    }

    /// The 8 cells round `cell`, each with how far it is, in tenths of a cell. Those of a cell at the border are not all
    /// beside it: nothing covers such a cell, so no run comes from it.
    fn round(&self, cell: usize) -> impl Iterator<Item = (usize, u32)> {
        let columns = self.columns.cast_signed();
        STEPS.into_iter().filter_map(move |(x, y, far)| Some((cell.checked_add_signed(y * columns + x)?, far)))
    }

    /// The first of `count` columns, or rows, whose centre lies at `at` or past it, the grid starting at `min`.
    fn from(&self, at: f64, min: f64, count: usize) -> usize {
        whole((at - min) / CELL - 0.5).min(count)
    }

    /// Whether a run sewn in `turn` lies hidden in `cell`.
    fn hides(&self, cell: usize, turn: u32) -> bool {
        self.hidden.get(cell).is_some_and(|&last| last > turn)
    }

    /// The last turn that covers the point `at`, counted from 0; 0 also where none does.
    fn covering(&self, at: Point) -> u32 {
        let cell = |at: f64, min: f64, count: usize| (at >= min).then(|| whole(((at - min) / CELL).floor())).filter(|&cell| cell < count);
        let (column, row) = (cell(at.x(), self.min.0, self.columns), cell(at.y(), self.min.1, self.rows));
        column.zip(row).and_then(|(column, row)| self.last.get(row * self.columns + column)).copied().unwrap_or(0)
    }

    /// How much of the straight thread from `a` to `b`, sewn in `turn`, no later turn covers, in mm, looked at every
    /// half cell.
    pub(super) fn showing(&self, a: Point, b: Point, turn: u32) -> f64 {
        let length = a.distance(b);
        let steps = whole(length / (CELL / 2.0));
        let share = |k: usize| (k as f64 + 0.5) / steps as f64;
        let showing = (0..steps).filter(|&k| self.covering(a.lerp(b, share(k))) <= turn).count();
        if steps == 0 { 0.0 } else { length * showing as f64 / steps as f64 }
    }

    /// The cells within [`STUB`] of `points` that a run sewn in `turn` lies hidden in, each once with its nearest
    /// point, the first of those as near. A unit of `meter`'s work for each cell and point.
    pub(super) fn beside(&self, points: &[Point], turn: u32, meter: &mut Meter) -> Result<Vec<Beside>, Exhausted> {
        let mut found: BTreeMap<usize, (u32, Point)> = BTreeMap::new();
        for &from in points {
            let rows = self.from(from.y() - STUB, self.min.1, self.rows)..self.from(from.y() + STUB, self.min.1, self.rows);
            for row in rows {
                for column in self.from(from.x() - STUB, self.min.0, self.columns)..self.from(from.x() + STUB, self.min.0, self.columns) {
                    meter.charge(1)?;
                    let cell = row * self.columns + column;
                    let (x, y) = (centre(column, self.min.0) - from.x(), centre(row, self.min.1) - from.y());
                    let far = (x * x + y * y).sqrt();
                    if far > STUB || !self.hides(cell, turn) {
                        continue;
                    }
                    let far = tenths(far);
                    let nearest = found.entry(cell).or_insert((far, from));
                    if far < nearest.0 {
                        *nearest = (far, from);
                    }
                }
            }
        }
        Ok(found.into_iter().map(|(cell, (far, from))| Beside { cell, far, from }).collect())
    }

    /// The shortest ways over the cells that a run sewn in `turn` lies hidden in, from the cells `starts`. A unit of
    /// `meter`'s work for each cell reached.
    pub(super) fn ways(&self, starts: &[Beside], turn: u32, meter: &mut Meter) -> Result<Ways, Exhausted> {
        let mut ways = vec![None; self.last.len()];
        // The cells to go on from, by how far they are, each with the point its way leaves the shape at.
        let mut open: BTreeMap<u32, Vec<(usize, Point)>> = BTreeMap::new();
        for start in starts {
            open.entry(start.far).or_default().push((start.cell, start.from));
        }
        while let Some((far, cells)) = open.pop_first() {
            for (cell, from) in cells {
                let Some(way) = ways.get_mut(cell).filter(|way| way.is_none()) else { continue };
                meter.charge(1)?;
                *way = Some((far, from));
                for (next, step) in self.round(cell).filter(|&(next, _)| self.hides(next, turn)) {
                    open.entry(far + step).or_default().push((next, from));
                }
            }
        }
        Ok(Ways(ways))
    }
}

impl Ways {
    /// The shortest run to a shape with the cells `ends` beside it: its length in mm, and the points it leaves the one
    /// shape and reaches the other at; `None` when no way leads there.
    pub(super) fn shortest(&self, ends: &[Beside]) -> Option<(f64, [Point; 2])> {
        let ways = ends.iter().filter_map(|end| self.0.get(end.cell).copied().flatten().map(|(far, from)| (far + end.far, [from, end.from])));
        ways.min_by_key(|&(far, _)| far).map(|(far, ends)| (f64::from(far) * CELL / 10.0, ends))
    }
}

/// The centre of the column, or row, `at` of a grid that starts at `min`.
fn centre(at: usize, min: f64) -> f64 {
    min + (at as f64 + 0.5) * CELL
}

/// `value` as a whole number, rounded up; 0 for one below 0, or none for a design without a shape.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A cast from a float holds to the type's range.
fn whole(value: f64) -> usize {
    value.ceil() as usize
}

/// `length` in tenths of a cell.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // At most [`STUB`].
fn tenths(length: f64) -> u32 {
    (length / CELL * 10.0).round() as u32
}

#[cfg(test)]
mod tests;
