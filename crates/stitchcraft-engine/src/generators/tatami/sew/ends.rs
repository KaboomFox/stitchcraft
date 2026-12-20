//! A fill's top rows with their ends clear (`clear_row_ends`, `REQ-FILL-TAT-024`), once the turns between
//! them are kept (`super::turned`, `REQ-FILL-TAT-014`).
//!
//! The rows are sewn as without the setting first, and the turns kept: the turn rule moves a row's first or
//! last point out where a needle point lies just inside it, so the row reaches as far as it does without the
//! setting, and the fill's edge and box don't move. Then each row's points nearer its first or last point than
//! the clearance are left out, and its first and last stitch split where longer than the longest stitch
//! (`super::super::stitches::clear_row`). Leaving them out before the turns are kept left no short stitch for
//! the turn rule to move, and rows ended up to 0.12 mm short of where they end without the setting.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Exhausted, Meter, Point};

use crate::generators::tatami::stitches::clear_row;

/// Where a row lies in the runs as sewn: the run's number, and the places of its first and last needle points
/// in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Row {
    pub run: usize,
    pub first: usize,
    pub last: usize,
}

/// `runs`, after the turns left out the points at the places `left` gives for each run, with each of `rows`
/// cleared of its ends for stitches of `stitch` ([`clear_row`]). The rows' places are the runs' as sewn. A row
/// whose first or last point the turns left out reaches from its first to its last point that stays. A unit of
/// `meter`'s work for each point of a row, and a stitch for each point a split adds.
pub(crate) fn cleared(
    runs: Vec<Vec<Point>>,
    left: &[BTreeSet<usize>],
    rows: &[Row],
    stitch: f64,
    meter: &mut Meter,
) -> Result<Vec<Vec<Point>>, Exhausted> {
    if rows.is_empty() {
        return Ok(runs);
    }
    let mut out = Vec::with_capacity(runs.len());
    for (number, run) in runs.into_iter().enumerate() {
        let gone = left.get(number).cloned().unwrap_or_default();
        // A place as sewn, in the run as the turns left it.
        let place = |at: usize| (!gone.contains(&at)).then(|| at - gone.range(..at).count());
        // For each row's first place in the run as left: the places it spans, and its points cleared.
        let mut cleared: BTreeMap<usize, (usize, Vec<Point>)> = BTreeMap::new();
        for row in rows.iter().filter(|row| row.run == number) {
            let first = (row.first..=row.last).find_map(place);
            let last = (row.first..=row.last).rev().find_map(place);
            let (Some(first), Some(last)) = (first, last) else { continue };
            let points = run.get(first..=last).unwrap_or_default();
            cleared.insert(first, (last, clear_row(points, stitch, meter)?));
        }
        let mut sewn = Vec::with_capacity(run.len());
        let mut at = 0;
        while let Some(&point) = run.get(at) {
            match cleared.remove(&at) {
                // A row's last point is the next row's first where they meet.
                Some((last, points)) => {
                    sewn.truncate(sewn.len().saturating_sub(usize::from(sewn.last() == points.first())));
                    sewn.extend(points);
                    at = last + usize::from(!cleared.contains_key(&last));
                }
                None => {
                    sewn.push(point);
                    at += 1;
                }
            }
        }
        out.push(sewn);
    }
    Ok(out)
}
