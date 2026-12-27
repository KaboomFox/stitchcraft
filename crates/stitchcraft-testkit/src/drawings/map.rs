//! The grid the likeness gate measures on: square pixels, [`PX`] to a millimetre, and what is asked of
//! areas of it: how far a pixel is from an area, which of an area is wide, and its pieces.
//!
//! Distances are exact and squared, in whole pixels, so that a measure is the same number on every
//! platform. They come from 2 passes, one down the columns and one along the rows, after Meijster,
//! Roerdink and Hesselink, "A general algorithm for computing distance transforms in linear time" (2000).

/// Pixels to a millimetre: a thread 0.4 mm wide is 8 pixels.
pub const PX: f64 = 20.0;
/// The squared distance to an area that isn't there: larger than any on a grid, and small enough to add to.
pub const NOWHERE: i64 = 1 << 40;

/// `mm` as a squared distance in pixels.
pub fn squared(mm: f64) -> f64 {
    (mm * PX) * (mm * PX)
}

/// The area of `pixels` pixels, in square millimetres.
#[allow(clippy::cast_precision_loss)] // A grid has far fewer than 2^52 pixels.
pub fn area(pixels: usize) -> f64 {
    pixels as f64 / (PX * PX)
}

/// A piece of an area: pixels that touch at a side or a corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// Its pixels, by their place on the grid.
    pub pixels: Vec<usize>,
    /// The columns it lies in, the first and the last.
    pub columns: (usize, usize),
    /// The rows it lies in, the first and the last.
    pub rows: (usize, usize),
}

/// The size of a grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    /// Pixels in a row.
    pub width: usize,
    /// Rows.
    pub height: usize,
}

impl Size {
    /// How many pixels it has.
    pub fn len(self) -> usize {
        self.width * self.height
    }

    /// Whether it has none.
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// The pixel in `column` of `row`.
    pub fn at(self, column: usize, row: usize) -> usize {
        row * self.width + column
    }

    /// Each pixel's squared distance to the nearest pixel of `area`, 0 in it, [`NOWHERE`] without any.
    pub fn distances(self, area: &[bool]) -> Vec<i64> {
        let far = i64::try_from(self.width + self.height).unwrap();
        // How far down or up its column each pixel's nearest one is.
        let mut column = vec![far; self.len()];
        for x in 0..self.width {
            let mut run = far;
            for y in 0..self.height {
                run = if area[self.at(x, y)] { 0 } else { (run + 1).min(far) };
                column[self.at(x, y)] = run;
            }
            for y in (0..self.height).rev() {
                run = if area[self.at(x, y)] { 0 } else { (run + 1).min(far) };
                let here = &mut column[self.at(x, y)];
                *here = run.min(*here);
            }
        }
        let mut out = vec![NOWHERE; self.len()];
        // The parabolas of a row's pixels, each the nearest from its start on.
        let mut lowest: Vec<(i64, i64, i64)> = Vec::with_capacity(self.width);
        for y in 0..self.height {
            lowest.clear();
            for (x, down) in (0i64..).zip(&column[y * self.width..(y + 1) * self.width]) {
                if *down >= far {
                    continue;
                }
                let height = down * down;
                let mut start = 0;
                while let Some(&(from, at, base)) = lowest.last() {
                    // The first column where this pixel is nearer than the one at `at`.
                    let meet = (x * x + height - at * at - base).div_euclid(2 * (x - at)) + 1;
                    if meet > from {
                        start = meet;
                        break;
                    }
                    lowest.pop();
                }
                if lowest.is_empty() {
                    start = 0;
                }
                lowest.push((start, x, height));
            }
            let mut nearest = 0;
            if lowest.is_empty() {
                continue;
            }
            for (x, out) in (0i64..).zip(&mut out[y * self.width..(y + 1) * self.width]) {
                while lowest.get(nearest + 1).is_some_and(|(from, _, _)| *from <= x) {
                    nearest += 1;
                }
                let (_, at, base) = lowest[nearest];
                *out = (x - at) * (x - at) + base;
            }
        }
        out
    }

    /// The parts of `area` at least `mm` wide: every pixel that some disc of that width inside the area holds.
    /// Beyond the grid is outside the area.
    #[allow(clippy::cast_precision_loss)] // Squared distances on a grid are far below 2^52.
    pub fn wide(self, area: &[bool], mm: f64) -> Vec<bool> {
        let radius = mm / 2.0 * PX;
        let outside: Vec<bool> = area.iter().map(|inside| !inside).collect();
        let rim = |i: usize| {
            let (x, y) = (i % self.width, i / self.width);
            (x + 1).min(y + 1).min(self.width - x).min(self.height - y) as f64
        };
        let middle: Vec<bool> =
            self.distances(&outside).iter().enumerate().map(|(i, far)| area[i] && (*far as f64).sqrt().min(rim(i)) >= radius - 0.5).collect();
        self.distances(&middle).iter().zip(area).map(|(far, inside)| *inside && (*far as f64).sqrt() < radius + 0.5).collect()
    }

    /// The pieces of `area`, in the order of their first pixels.
    pub fn pieces(self, area: &[bool]) -> Vec<Piece> {
        let mut seen: Vec<bool> = area.iter().map(|inside| !inside).collect();
        let mut pieces = Vec::new();
        for first in 0..self.len() {
            if seen[first] {
                continue;
            }
            seen[first] = true;
            let mut piece = Piece { pixels: vec![first], columns: (self.width, 0), rows: (self.height, 0) };
            let mut next = 0;
            while let Some(&at) = piece.pixels.get(next) {
                next += 1;
                let (x, y) = (at % self.width, at / self.width);
                piece.columns = (piece.columns.0.min(x), piece.columns.1.max(x));
                piece.rows = (piece.rows.0.min(y), piece.rows.1.max(y));
                for row in y.saturating_sub(1)..=(y + 1).min(self.height - 1) {
                    for column in x.saturating_sub(1)..=(x + 1).min(self.width - 1) {
                        let beside = self.at(column, row);
                        if !seen[beside] {
                            seen[beside] = true;
                            piece.pixels.push(beside);
                        }
                    }
                }
            }
            pieces.push(piece);
        }
        pieces
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid from rows of text, `#` in the area.
    fn grid(rows: &[&str]) -> (Size, Vec<bool>) {
        let size = Size { width: rows[0].len(), height: rows.len() };
        (size, rows.iter().flat_map(|row| row.bytes().map(|b| b == b'#')).collect())
    }

    #[test]
    fn a_distance_is_the_nearest_pixels_by_trying_every_one() {
        let (size, area) = grid(&["#.......", "........", ".....#..", "........", "........", ".#......", "......#."]);
        for (area, any) in [(area, true), (vec![false; size.len()], false)] {
            let expected = |i: usize| {
                let from = |j: usize| (i64::try_from(j % 8).unwrap(), i64::try_from(j / 8).unwrap());
                let ((x, y), all) = (from(i), 0..size.len());
                all.filter(|j| area[*j]).map(|j| (from(j).0 - x).pow(2) + (from(j).1 - y).pow(2)).min().unwrap_or(NOWHERE)
            };
            assert_eq!(size.distances(&area), (0..size.len()).map(expected).collect::<Vec<_>>(), "{any}");
        }
    }

    #[test]
    fn the_wide_parts_of_an_area_leave_its_thin_ones_out() {
        // A block of 20 by 20 pixels, 1 mm, with an arm 4 pixels high, 0.2 mm.
        let size = Size { width: 60, height: 40 };
        let block = |i: usize| (10..30).contains(&(i % 60)) && (10..30).contains(&(i / 60));
        let arm = |i: usize| (30..55).contains(&(i % 60)) && (18..22).contains(&(i / 60));
        let area: Vec<bool> = (0..size.len()).map(|i| block(i) || arm(i)).collect();
        let wide = size.wide(&area, 0.5);
        assert!(wide[size.at(20, 20)] && wide[size.at(11, 20)] && !wide[size.at(45, 20)] && !wide[size.at(5, 5)]);
        assert!(size.wide(&area, 0.15)[size.at(45, 20)], "0.15 mm fits in the arm");
        assert!(!size.wide(&area, 1.2).contains(&true), "nothing of it is 1.2 mm wide");
        // An area that fills the grid ends at its rim.
        assert!(!size.wide(&vec![true; size.len()], 3.0).contains(&true));
    }

    #[test]
    fn pieces_touch_at_a_side_or_a_corner() {
        let (size, area) = grid(&["##...#", "..#...", "......", "#....."]);
        let pieces = size.pieces(&area);
        assert_eq!(pieces.iter().map(|piece| piece.pixels.len()).collect::<Vec<_>>(), [3, 1, 1]);
        assert_eq!((pieces[0].columns, pieces[0].rows), ((0, 2), (0, 1)));
        assert_eq!((pieces[2].columns, pieces[2].rows), ((0, 0), (3, 3)));
        assert!(!size.is_empty() && Size { width: 0, height: 4 }.is_empty());
    }

    #[test]
    fn lengths_and_areas_are_in_millimetres() {
        assert!((area(400) - 1.0).abs() < 1e-12 && (squared(0.5) - 100.0).abs() < 1e-12);
    }
}
