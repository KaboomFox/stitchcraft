//! EXPERIMENT (x/glyph-hairlines, `SC_X_SMALL_ROWS`): a narrow part of a glyph whose text runs, sewn as
//! straight rows linked end to end.
//!
//! Sewn as a tatami fill, such a part took about 1.6 times the stitches another program takes for the same
//! letters at 5 mm. Most of the difference was the fill's travel under its rows between the short stretches of
//! rows a letter's strokes cut it into, and its rows split where the fill's staggered needle points fall. Here
//! the rows are the fill's own (`generators::tatami::rows`, at the fill's angle and row spacing). Each row
//! that touches the one before it, across one row spacing, sews straight on from the end of that row: the rows
//! go back and forth, and the turn between them is one stitch at the edge. No travel runs under them, and no
//! underlay or pull compensation is added. A chain of rows is a manual stitch, a needle point at each row's
//! ends, its long rows split at the fill's longest stitch. A row shorter than the shortest stitch thins away
//! as any stitch does.

use stitchcraft_core::{Exhausted, Meter, Point};
use stitchcraft_params::ParamSet;

use crate::design::{Cap, Join, Path, Segment, Shape, Subpath};
use crate::generators::tatami::rows::{self, Grid};
use crate::normalize::region::Polygon;

/// The pieces that sew `part`, with the settings `params`: one manual stitch for each chain of rows that touch.
pub(super) fn sewn(params: &ParamSet, part: &Polygon, meter: &mut Meter) -> Result<Vec<(Shape, ParamSet)>, Exhausted> {
    let read = |key: &str, default: f64| params.get(key).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(default);
    // The fill's own settings, with their defaults.
    let grid = Grid { angle: read("angle", 0.0), spacing: read("row_spacing_mm", 0.25).max(0.05), end_spacing: None };
    let (along, _) = rows::axes(grid.angle);
    let at = |p: Point| p.x() * along.0 + p.y() * along.1;
    let found = rows::rows(part, &grid, meter)?;
    // Chains of segments, each segment in the row after the one before it, overlapping it along the rows.
    let mut chains: Vec<(Vec<rows::Segment>, f64)> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for row in &found {
        meter.charge(1)?;
        let mut next = Vec::new();
        let mut taken = vec![false; open.len()];
        for segment in &row.segments {
            let (a, b) = (at(segment.start).min(at(segment.end)), at(segment.start).max(at(segment.end)));
            let joined = open.iter().enumerate().find(|(k, chain)| {
                !taken.get(*k).copied().unwrap_or(true)
                    && chains.get(**chain).is_some_and(|(segments, across)| {
                        (row.across - across - grid.spacing).abs() < grid.spacing * 0.5
                            && segments.last().is_some_and(|last| {
                                let (c, d) = (at(last.start).min(at(last.end)), at(last.start).max(at(last.end)));
                                a <= d && c <= b
                            })
                    })
            });
            match joined {
                Some((k, &chain)) => {
                    if let Some(slot) = taken.get_mut(k) {
                        *slot = true;
                    }
                    if let Some((segments, across)) = chains.get_mut(chain) {
                        segments.push(*segment);
                        *across = row.across;
                    }
                    next.push(chain);
                }
                None => {
                    chains.push((vec![*segment], row.across));
                    next.push(chains.len() - 1);
                }
            }
        }
        open = next;
    }
    let mut params = params.clone();
    params.set("stroke_method", "manual_stitch");
    // The fill's longest stitch: its default for fills is 4 mm (`docs/src/user/reference/params/common.md`).
    if params.get("max_stitch_length_mm").is_none() {
        params.set("max_stitch_length_mm", "4");
    }
    let mut pieces = Vec::with_capacity(chains.len());
    for (segments, _) in chains {
        let mut points = Vec::with_capacity(2 * segments.len());
        for (k, segment) in segments.iter().enumerate() {
            if k % 2 == 0 {
                points.extend([segment.start, segment.end]);
            } else {
                points.extend([segment.end, segment.start]);
            }
        }
        let Some((&start, rest)) = points.split_first() else { continue };
        let path = Path { subpaths: vec![Subpath { start, segments: rest.iter().map(|&p| Segment::Line(p)).collect(), closed: false }] };
        pieces.push((Shape::Stroke { path, width: stitchcraft_core::Mm::ZERO, join: Join::Round, cap: Cap::Round }, params.clone()));
    }
    Ok(pieces)
}
