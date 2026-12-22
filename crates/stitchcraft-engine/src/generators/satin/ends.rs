//! Where a satin column starts and ends (`docs/src/design/algorithms/satin.md` › Start and end): near
//! where the elements before it left the needle (`start_at_nearest_point`), and near where the next
//! element starts (`end_at_nearest_point`), as Ink/Stitch does by default.
//!
//! - **The line** between the rails at `running_stitch_position`, a running stitch of the travel length
//!   within `running_stitch_tolerance_mm`, is the needle's way to the start and between the passes.
//! - **Cuts.** A place is found by its cut: of the pairs at the zigzag spacing, with no compensation and
//!   nothing random, the one with the point nearest it. The line is entered where it comes nearest the
//!   cut, and a part is cut in 2 at its own point nearest it, or at its own needle point within the
//!   shortest stitch of there: finalize would leave out a needle point that near another, with a note.
//! - **The start** is the line's point nearest the needle, or the compensated outline's when only that is
//!   within the jump length. The needle follows the line from the start's cut to the first stitch's.
//! - **The end** is the compensated outline's point nearest the next stitch, found on the rails as
//!   Ink/Stitch finds it (the `generators::next` module): before a fill, the first rail start that lies in
//!   it. It changes nothing within 5 CSS pixels of the line's end. Every part is cut in 2 at the end's cut:
//!   the first halves are sewn, the line is followed to its end (or, after an odd centre walk, to where the
//!   second pass starts), the second halves are sewn, and the end is stitched last.
//!
//! The pieces are joined as the underlays are, in straight stitches no longer than the travel, which the
//! column raises to twice the shortest stitch, as it does for the line. A point of the line's way within
//! the shortest stitch of the needle, of the way's point before it or of the next piece's first point,
//! only routes the needle, and is left out: finalize would leave it out too, with a note about a point the
//! design never drew. An underlay's last point, or the start, within the shortest stitch of the next
//! piece's first moves there, as finalize would leave out the next piece's first point instead, a top
//! stitch's end among them. A top stitch's point stays, and the next piece's points that near it are left
//! out. An end within the shortest stitch of the needle moves the needle's last point there instead of
//! adding a stitch too short to sew, so the column's last stitch, often a top stitch, is never split. So
//! the column hands finalize nothing to thin where its pieces meet.

use stitchcraft_core::units::MM_PER_SVG_PX;
use stitchcraft_core::{Exhausted, Meter, Point};

use crate::generators::satin::column::Section;
use crate::generators::satin::pairs::Pair;
use crate::generators::satin::split::evenly;
use crate::generators::satin::underlay::{Layer, split_long, walk_line};
use crate::generators::satin::{SatinLengths, SatinParams};
use crate::generators::{Approach, Own, passes};
use crate::normalize::along::Along;
use crate::normalize::near::{GRID, Look, along_to_segment, length, nearest_to_point};

// Ink/Stitch measures these limits in CSS pixels.

/// An end nearer than this to the line's end changes nothing: 5 CSS pixels.
const END_NEAR: f64 = 5.0 * MM_PER_SVG_PX;
/// Where a cut's 2 points coincide, a part whose start is nearer than this to the place is all second half:
/// 0.1 CSS pixels.
const START_NEAR: f64 = 0.1 * MM_PER_SVG_PX;

/// A piece of a column's run, in the order it is sewn.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Piece {
    /// Needle points of the column's underlays, or its start.
    Sewn(Vec<Point>),
    /// Needle points of the column's top stitches, or of a part of them that the end cut off: the stitches
    /// `SC-W0209` measures.
    Top(Vec<Point>),
    /// The way along the line, which only routes the needle.
    Way(Vec<Point>),
    /// The end, the column's last stitch.
    End(Point),
}

impl Piece {
    /// The needle points of a part of the top stitches, as the column sews them.
    pub(crate) fn top(&self) -> Option<&[Point]> {
        match self {
            Piece::Top(points) => Some(points),
            _ => None,
        }
    }
}

/// `pieces` sewn one after the other, the needle going straight from each to the next in equal stitches no
/// longer than `travel`. A way's point within `min_stitch` of the needle, or of the way's point before it,
/// is left out, and so is every way point and travel point after the last piece that sews when the next
/// piece starts within `min_stitch` of it. An underlay's last point, or the start, within `min_stitch` of
/// the next piece's first moves there: the stitch into it ends at the next piece's first point, which is
/// then not sewn twice. A top stitch's point never gives way to a piece: the piece's first points within
/// `min_stitch` of it are left out instead. The end takes the place of a needle point within `min_stitch`
/// of it: the stitch to that point goes to the end instead, one stitch as before. Ink/Stitch adds the end
/// as a stitch of its own, too short to sew here.
#[cfg(test)]
pub(crate) fn join(pieces: Vec<Piece>, travel: f64, min_stitch: f64, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    Ok(joined(pieces, travel, min_stitch, meter)?.0)
}

/// [`join`]'s run, and how many of its first needle points come before the top stitches' first: the
/// underlays, the start and the needle's way to them, which a column sewn whole tags underlay
/// (`REQ-AUTO-120`). With no top stitch sewn, every point counts.
pub(crate) fn joined(pieces: Vec<Piece>, travel: f64, min_stitch: f64, meter: &mut Meter) -> Result<(Vec<Point>, usize), Exhausted> {
    let mut run: Vec<Point> = Vec::new();
    let mut under: Option<usize> = None;
    // How many of the needle's last points only route it, and whether the last point that sews is an
    // underlay's or the start: those give way to a piece that starts too near them.
    let (mut routing, mut gives_way) = (0_usize, false);
    for piece in pieces {
        let needle = run.last().copied();
        let top = matches!(piece, Piece::Top(_));
        let (points, way, sewn) = match piece {
            Piece::Sewn(points) => (points, false, true),
            Piece::Top(points) => (points, false, false),
            Piece::Way(points) => (spaced(needle, points, min_stitch), true, false),
            Piece::End(point) => {
                if let Some(needle) = run.last_mut().filter(|needle| needle.distance(point) < min_stitch) {
                    *needle = point;
                    continue;
                }
                (vec![point], false, false)
            }
        };
        let Some(&first) = points.first() else { continue };
        // How many of the piece's first points the needle already stands for.
        let (mut skip, mut moved) = (0, false);
        if !way {
            while routing > 0 && run.last().is_some_and(|needle| needle.distance(first) < min_stitch) {
                run.pop();
                routing -= 1;
            }
            if let Some(needle) = run.last_mut().filter(|needle| routing == 0 && needle.distance(first) < min_stitch) {
                if gives_way {
                    *needle = first;
                    (skip, moved) = (1, true);
                } else {
                    let stays = *needle;
                    skip = points.iter().take_while(|point| point.distance(stays) < min_stitch).count();
                }
            }
        }
        let from = run.len();
        if let Some(&needle) = run.last().filter(|_| skip == 0) {
            run.extend(evenly(needle, first, travel, meter)?);
        }
        // The top stitches' first point: the needle where it moved there.
        if top {
            under.get_or_insert(if moved { run.len().saturating_sub(1) } else { run.len() });
        }
        run.extend(points.into_iter().skip(skip));
        if way {
            routing += run.len() - from;
        } else if run.len() > from || gives_way {
            (routing, gives_way) = (0, sewn);
        }
    }
    let under = under.unwrap_or(run.len());
    Ok((run, under))
}

/// The points of `way` at least `min_stitch` from the needle at `needle` and from the point kept before
/// them.
fn spaced(needle: Option<Point>, way: Vec<Point>, min_stitch: f64) -> Vec<Point> {
    let mut kept: Vec<Point> = Vec::with_capacity(way.len());
    for point in way {
        if kept.last().copied().or(needle).is_none_or(|last| last.distance(point) >= min_stitch) {
            kept.push(point);
        }
    }
    kept
}

/// The line a column's needle follows to its start and between its passes, and the cuts that say where.
pub(crate) struct Guides {
    /// The running stitch along the line at `running_stitch_position`.
    line: Vec<Point>,
    /// The pairs at the zigzag spacing, with no compensation and nothing random.
    cuts: Vec<Pair>,
    /// The element's shortest stitch: a part is never cut within it of a needle point of its own.
    min_stitch: f64,
}

impl Guides {
    /// The guides of the column cut into `sections`, sewn as `params` and `lengths` say, the line in
    /// stitches no longer than `travel`: the column's travel, raised to keep to the shortest stitch. The
    /// `cuts` are the column's pairs at the zigzag spacing with no compensation and nothing random.
    pub(crate) fn new(
        sections: &[Section],
        params: &SatinParams,
        lengths: SatinLengths,
        travel: f64,
        cuts: Vec<Pair>,
        meter: &mut Meter,
    ) -> Result<Guides, Exhausted> {
        let min_stitch = lengths.min_stitch.get();
        let position = params.running_stitch_position / 100.0;
        let line = walk_line(sections, position, lengths.tolerance.get(), travel, min_stitch, params.underlay_skips_spurs, meter)?;
        Ok(Guides { line, cuts, min_stitch })
    }

    /// Where a column starts with the needle at `needle`: the line's point nearest it, or the point of the
    /// compensated `outline` nearest it when the line's point is farther than `jump` and the outline is not.
    pub(crate) fn start(&self, needle: Point, outline: [&[Point]; 2], jump: f64, meter: &mut Meter) -> Result<Option<Point>, Exhausted> {
        let Some((on_line, _)) = nearest_to_point(&[&self.line], needle, meter)? else { return Ok(None) };
        if length(needle, on_line) > jump
            && let Some((on_outline, near)) = nearest_to_point(&outline, needle, meter)?
            && near < jump
        {
            return Ok(Some(on_outline));
        }
        Ok(Some(on_line))
    }

    /// Where a column whose rails, swapped and turned as they are sewn, are `rails` ends before what `next`
    /// offers: the point of the compensated `outline` nearest the next stitch, found on the rails as
    /// Ink/Stitch finds it ([`Approach::next_stitch`]), as [`Guides::end_at`] takes it.
    pub(crate) fn end(&self, next: &Approach, rails: [&[Point]; 2], outline: [&[Point]; 2], meter: &mut Meter) -> Result<Option<Point>, Exhausted> {
        let Some(next_stitch) = next.next_stitch(Own::Lines(&rails), meter)? else { return Ok(None) };
        let Some((end, _)) = nearest_to_point(&outline, next_stitch, meter)? else { return Ok(None) };
        Ok(self.end_at(end))
    }

    /// The column's end at `end`, or `None` when that is within 5 CSS pixels of the line's end, where the
    /// column ends anyway: an end position as the design gives it (`REQ-GEN-001`), or where
    /// [`Guides::end`] finds it.
    pub(crate) fn end_at(&self, end: Point) -> Option<Point> {
        let usual = self.line.last().is_some_and(|&last| length(last, end) < END_NEAR);
        (!usual).then_some(end)
    }

    /// The pieces of a column with the underlays `layers` and the `top` stitches, started from `start` and
    /// ended at `end` when they are given. `odd` says the centre walk ends at the far end of its way, and
    /// `from_end` that the column is sewn from its end, its layers and top stitches turned round.
    pub(crate) fn pieces(
        &self,
        layers: Vec<Layer>,
        top: Vec<Point>,
        [start, end]: [Option<Point>; 2],
        [odd, from_end]: [bool; 2],
        meter: &mut Meter,
    ) -> Result<Vec<Piece>, Exhausted> {
        let mut pieces = match end {
            Some(end) => self.passes(layers, &top, end, [odd, from_end], meter)?,
            None => sewn(layers, top, meter)?,
        };
        // The column's first stitch: the pieces start with what it sews, whichever pass comes first.
        let first = pieces.iter().find_map(|piece| if let Piece::Sewn(points) | Piece::Top(points) = piece { points.first().copied() } else { None });
        if let (Some(start), Some(first)) = (start, first) {
            let way = self.way(self.entry(start, meter)?, self.entry(first, meter)?, meter)?;
            pieces.splice(0..0, [Piece::Sewn(vec![start]), Piece::Way(way)]);
        }
        Ok(pieces)
    }

    /// The column in 2 passes: every part's first half, the way along the line, every part's second half,
    /// and the `end`. Between the passes the needle goes to the line's end, or to its start when the column is
    /// sewn `from_end`, or after an `odd` centre walk to where the second pass starts.
    fn passes(&self, layers: Vec<Layer>, top: &[Point], end: Point, [odd, from_end]: [bool; 2], meter: &mut Meter) -> Result<Vec<Piece>, Exhausted> {
        let (mut first, mut second) = (Vec::new(), Vec::new());
        for layer in layers {
            match layer {
                Layer::Walk { way, repeats } => {
                    let (to_cut, from_cut) = self.halves(&way, end, meter)?;
                    let (one, mut two) = if odd { (from_cut, to_cut) } else { (to_cut, from_cut) };
                    two.reverse();
                    first.push(passes::sew(&one, repeats, &[], passes::Turn::Listed, meter)?);
                    second.push(passes::sew(&two, repeats, &[], passes::Turn::Listed, meter)?);
                }
                Layer::Contour([side_a, side_b]) => {
                    let (a_first, a_second) = self.halves(&side_a, end, meter)?;
                    let (b_first, b_second) = self.halves(&side_b, end, meter)?;
                    first.extend([a_first, b_second]);
                    second.extend([b_first, a_second]);
                }
                Layer::Zigzag { ways: [there, back], longest } => {
                    let (there_first, there_second) = self.halves(&there, end, meter)?;
                    let (back_first, back_second) = self.halves(&back, end, meter)?;
                    first.extend([split_long(there_first, longest, meter)?, split_long(back_second, longest, meter)?]);
                    second.extend([split_long(back_first, longest, meter)?, split_long(there_second, longest, meter)?]);
                }
            }
        }
        let (top_first, mut top_second) = self.halves(top, end, meter)?;
        top_second.reverse();
        let to = match second.first().unwrap_or(&top_second).first() {
            Some(&resume) if odd => self.entry(resume, meter)?,
            _ if from_end => 0.0,
            _ => Along::new(&self.line, meter)?.length(),
        };
        let way = self.way(self.entry(end, meter)?, to, meter)?;
        let mut pieces: Vec<Piece> = first.into_iter().map(Piece::Sewn).collect();
        pieces.extend([Piece::Top(top_first), Piece::Way(way)]);
        pieces.extend(second.into_iter().map(Piece::Sewn));
        pieces.extend([Piece::Top(top_second), Piece::End(end)]);
        Ok(pieces)
    }

    /// The cut through `place`: the pair with the point nearest it, the first of equally near ones.
    fn cut(&self, place: Point) -> Option<Pair> {
        let mut best: Option<(Pair, f64)> = None;
        for pair in &self.cuts {
            for &point in pair {
                let distance = length(point, place);
                if best.is_none_or(|(_, d)| distance < d) {
                    best = Some((*pair, distance));
                }
            }
        }
        best.map(|(pair, _)| pair)
    }

    /// How far along the line it comes nearest the cut through `place`.
    fn entry(&self, place: Point, meter: &mut Meter) -> Result<f64, Exhausted> {
        match self.cut(place) {
            Some([a, b]) => along_to_segment(&self.line, (a, b), Look::FromSegment, meter),
            None => Ok(0.0),
        }
    }

    /// The line from `from` to `to` along it.
    fn way(&self, from: f64, to: f64, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
        Ok(stretch(&Along::new(&self.line, meter)?, from, to))
    }

    /// `part` cut in 2 at its point nearest the cut through `place`: the part up to there, and the part from
    /// there. A point within the shortest stitch of a needle point of the part moves to that needle point,
    /// so that neither half ends in a stitch too short to sew. Where the cut's 2 points coincide, the part
    /// is all second half when its start is within 0.1 CSS pixels of `place`, and all first half otherwise,
    /// the other half its start or end.
    fn halves(&self, part: &[Point], place: Point, meter: &mut Meter) -> Result<(Vec<Point>, Vec<Point>), Exhausted> {
        let (Some(&start), Some(&last), Some([a, b])) = (part.first(), part.last(), self.cut(place)) else {
            return Ok((part.to_vec(), part.last().map(|&last| vec![last]).unwrap_or_default()));
        };
        if length(a, b) < GRID {
            return Ok(if length(start, place) < START_NEAR { (vec![start], part.to_vec()) } else { (part.to_vec(), vec![last]) });
        }
        let along = Along::new(part, meter)?;
        let at = along.snapped(along_to_segment(part, (a, b), Look::FromPolyline, meter)?, self.min_stitch);
        Ok((stretch(&along, 0.0, at), stretch(&along, at, along.length())))
    }
}

/// The parts of a column that nothing cuts: its underlays' and its `top` stitches, in the order they are
/// sewn.
pub(crate) fn sewn(layers: Vec<Layer>, top: Vec<Point>, meter: &mut Meter) -> Result<Vec<Piece>, Exhausted> {
    let mut pieces = Vec::new();
    for layer in layers {
        pieces.extend(layer.parts(meter)?.into_iter().map(Piece::Sewn));
    }
    pieces.push(Piece::Top(top));
    Ok(pieces)
}

/// The stretch of the polyline `along` from `from` to `to` along it: backwards when `to` comes first, and
/// one point when they are the same.
fn stretch(along: &Along<'_>, from: f64, to: f64) -> Vec<Point> {
    if from < to {
        along.part(from, to)
    } else if to < from {
        let mut part = along.part(to, from);
        part.reverse();
        part
    } else {
        vec![along.point(from)]
    }
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// Guides along a straight line from (0, 3) to (10, 3), with cuts across it every 1 mm from (x, 0)
    /// to (x, 6), for an element whose shortest stitch is 0.25 mm.
    fn guides() -> Guides {
        let line = (0..=4).map(|i| p(2.5 * f64::from(i), 3.0)).collect();
        let cuts = (0..=10).map(|x| [p(f64::from(x), 0.0), p(f64::from(x), 6.0)]).collect();
        Guides { line, cuts, min_stitch: 0.25 }
    }

    #[test]
    fn ways_and_halves_follow_their_line() {
        let (g, meter) = (guides(), &mut Budget::DEFAULT.meter());
        assert_eq!(g.way(1.0, 6.0, meter).unwrap(), [p(1.0, 3.0), p(2.5, 3.0), p(5.0, 3.0), p(6.0, 3.0)]);
        assert_eq!(g.way(6.0, 1.0, meter).unwrap(), [p(6.0, 3.0), p(5.0, 3.0), p(2.5, 3.0), p(1.0, 3.0)], "backwards");
        assert_eq!(g.way(4.0, 4.0, meter).unwrap(), [p(4.0, 3.0)], "a point");
        // A place is found by its cut: 3.4 mm along is the cut at 3.
        assert_eq!(g.entry(p(3.4, 5.0), meter).unwrap(), 3.0);
        let part = [p(0.0, 1.0), p(10.0, 1.0)];
        assert_eq!(g.halves(&part, p(6.2, 0.5), meter).unwrap(), (vec![p(0.0, 1.0), p(6.0, 1.0)], vec![p(6.0, 1.0), p(10.0, 1.0)]));
        assert_eq!(g.halves(&part, p(-3.0, 0.0), meter).unwrap(), (vec![p(0.0, 1.0)], part.to_vec()), "cut at its start");
        assert_eq!(g.halves(&[], p(1.0, 0.0), meter).unwrap(), (Vec::new(), Vec::new()));
        assert_eq!(g.halves(&[p(4.0, 1.0)], p(1.0, 0.0), meter).unwrap(), (vec![p(4.0, 1.0)], vec![p(4.0, 1.0)]), "a point is both halves");
        // A part with a needle point 0.2 mm from where it crosses the cut at 6 is cut at that point: neither
        // half ends in a stitch shorter than the shortest stitch. 0.25 mm away is not within it.
        let near = [p(0.0, 1.0), p(5.8, 1.0), p(10.0, 1.0)];
        assert_eq!(g.halves(&near, p(6.2, 0.5), meter).unwrap(), (near[..2].to_vec(), near[1..].to_vec()));
        let apart = [p(0.0, 1.0), p(5.75, 1.0), p(10.0, 1.0)];
        assert_eq!(g.halves(&apart, p(6.2, 0.5), meter).unwrap(), (vec![apart[0], apart[1], p(6.0, 1.0)], vec![p(6.0, 1.0), apart[2]]));
    }

    #[test]
    fn where_a_cut_is_a_point_a_part_is_not_cut() {
        // The rails meet at x = 10: the last cut's points coincide.
        let mut g = guides();
        g.cuts.push([p(11.0, 3.0), p(11.0, 3.0)]);
        let (part, meter) = ([p(11.0, 3.0), p(4.0, 3.0)], &mut Budget::DEFAULT.meter());
        assert_eq!(g.halves(&part, p(11.0, 3.01), meter).unwrap(), (vec![p(11.0, 3.0)], part.to_vec()), "its start is at the place");
        assert_eq!(g.halves(&part, p(11.0, 3.2), meter).unwrap(), (part.to_vec(), vec![p(4.0, 3.0)]), "its start is not");
    }

    #[test]
    fn with_no_cuts_nothing_is_cut() {
        let g = Guides { line: vec![p(0.0, 3.0), p(10.0, 3.0)], cuts: Vec::new(), min_stitch: 0.25 };
        let meter = &mut Budget::DEFAULT.meter();
        assert_eq!(g.entry(p(5.0, 3.0), meter).unwrap(), 0.0);
        let part = [p(0.0, 1.0), p(10.0, 1.0)];
        assert_eq!(g.halves(&part, p(5.0, 1.0), meter).unwrap(), (part.to_vec(), vec![p(10.0, 1.0)]));
    }

    #[test]
    fn a_way_s_points_near_the_needle_are_left_out() {
        let meter = &mut Budget::DEFAULT.meter();
        let way = vec![p(5.1, 3.0), p(2.5, 3.0), p(0.1, 3.0)];
        let pieces = vec![Piece::Sewn(vec![p(5.0, 3.0)]), Piece::Way(way), Piece::Sewn(vec![p(0.0, 3.0), p(0.0, 0.0)])];
        // The way's first point is 0.1 mm from the start, and its last 0.1 mm from the first stitch.
        assert_eq!(join(pieces, 10.0, 0.3, meter).unwrap(), [p(5.0, 3.0), p(2.5, 3.0), p(0.0, 3.0), p(0.0, 0.0)]);
        // A way all within the shortest stitch of the needle is left out whole, and a start that near the
        // first stitch gives way to it.
        let pieces = vec![Piece::Sewn(vec![p(0.0, 0.0)]), Piece::Way(vec![p(0.1, 0.0)]), Piece::Sewn(vec![p(0.15, 0.0)])];
        assert_eq!(join(pieces, 10.0, 0.3, meter).unwrap(), [p(0.15, 0.0)]);
        // The end takes the place of a needle point near it, so the stitch to that point now ends at the
        // end: one stitch, however much longer than the travel. It is joined in straight stitches otherwise.
        let pieces = vec![Piece::Sewn(vec![p(0.0, 0.0), p(4.0, 0.0)]), Piece::End(p(4.2, 0.0))];
        assert_eq!(join(pieces, 2.5, 0.3, meter).unwrap(), [p(0.0, 0.0), p(4.2, 0.0)]);
        let pieces = vec![Piece::Sewn(vec![p(1.0, 1.0)]), Piece::End(p(1.1, 1.0))];
        assert_eq!(join(pieces, 2.5, 0.3, meter).unwrap(), [p(1.1, 1.0)], "a needle point alone too");
        let pieces = vec![Piece::Sewn(vec![p(0.0, 0.0)]), Piece::End(p(6.0, 0.0))];
        assert_eq!(join(pieces, 2.5, 0.3, meter).unwrap(), [p(0.0, 0.0), p(2.0, 0.0), p(4.0, 0.0), p(6.0, 0.0)]);
        assert_eq!(join(vec![Piece::End(p(1.0, 1.0))], 2.5, 0.3, meter).unwrap(), [p(1.0, 1.0)], "an end alone stays");
        // Exactly the shortest stitch away is not within it: the end is a stitch of its own, and a way's last
        // point is kept.
        let pieces = vec![Piece::Sewn(vec![p(0.0, 0.0), p(4.0, 0.0)]), Piece::End(p(4.25, 0.0))];
        assert_eq!(join(pieces, 10.0, 0.25, meter).unwrap(), [p(0.0, 0.0), p(4.0, 0.0), p(4.25, 0.0)]);
        let pieces = vec![Piece::Sewn(vec![p(0.0, 0.0)]), Piece::Way(vec![p(2.0, 0.0)]), Piece::Sewn(vec![p(2.25, 0.0)])];
        assert_eq!(join(pieces, 10.0, 0.25, meter).unwrap(), [p(0.0, 0.0), p(2.0, 0.0), p(2.25, 0.0)]);
    }

    #[test]
    fn what_only_routes_the_needle_or_underlays_it_gives_way_to_a_piece_starting_near_it() {
        let meter = &mut Budget::DEFAULT.meter();
        // An underlay's last point 0.2 mm from the top stitches' first: the underlay's last stitch goes to
        // the top's first point instead, and the top's stitches stay as they are, in one stitch each.
        let pieces = vec![Piece::Sewn(vec![p(0.0, 0.0), p(4.0, 0.2)]), Piece::Top(vec![p(4.0, 0.0), p(4.0, 6.0)])];
        assert_eq!(join(pieces, 2.5, 0.3, meter).unwrap(), [p(0.0, 0.0), p(4.0, 0.0), p(4.0, 6.0)]);
        // So does one underlay's last point to the next underlay's first.
        let pieces = vec![Piece::Sewn(vec![p(0.0, 0.0), p(1.0, 0.0)]), Piece::Sewn(vec![p(1.1, 0.0), p(2.0, 0.0)])];
        assert_eq!(join(pieces, 2.5, 0.3, meter).unwrap(), [p(0.0, 0.0), p(1.1, 0.0), p(2.0, 0.0)]);
        // Every point of a way within the shortest stitch of the next piece's first goes, not just its last.
        let pieces = vec![Piece::Top(vec![p(0.0, 0.0)]), Piece::Way(vec![p(0.8, 0.0), p(1.1, 0.0)]), Piece::Sewn(vec![p(0.95, 0.0)])];
        assert_eq!(join(pieces, 2.5, 0.3, meter).unwrap(), [p(0.0, 0.0), p(0.95, 0.0)]);
        // A top stitch's point never gives way: the next piece's points within the shortest stitch of it are
        // left out, and the needle goes on to the first one farther, in one stitch.
        let pieces = vec![Piece::Top(vec![p(0.0, 0.0), p(1.0, 0.0)]), Piece::Sewn(vec![p(1.1, 0.0), p(1.2, 0.2), p(4.0, 0.0)])];
        assert_eq!(join(pieces, 2.5, 0.3, meter).unwrap(), [p(0.0, 0.0), p(1.0, 0.0), p(4.0, 0.0)]);
        // So it is after a way that the needle leaves there, all of whose points go: the top stitch's point
        // stays, where the needle would otherwise travel from the point before it.
        let pieces = vec![Piece::Top(vec![p(0.0, 0.0), p(4.0, 0.0)]), Piece::Way(vec![p(4.25, 0.0)]), Piece::Sewn(vec![p(4.1, 0.0), p(6.0, 0.0)])];
        assert_eq!(join(pieces, 2.5, 0.25, meter).unwrap(), [p(0.0, 0.0), p(4.0, 0.0), p(6.0, 0.0)]);
        // A piece left out whole beside a top stitch's point leaves it a top stitch's: the next piece gives
        // way to it too. A point exactly the shortest stitch from it stays.
        let pieces = vec![
            Piece::Top(vec![p(0.0, 0.0), p(1.0, 0.0)]),
            Piece::Sewn(vec![p(1.125, 0.0)]),
            Piece::Sewn(vec![p(1.125, 0.125), p(1.25, 0.0), p(4.0, 0.0)]),
        ];
        assert_eq!(join(pieces, 2.5, 0.25, meter).unwrap(), [p(0.0, 0.0), p(1.0, 0.0), p(1.25, 0.0), p(4.0, 0.0)]);
        // Every point of a way that the needle leaves beside the next piece goes, however many points came
        // before the way.
        let top = Piece::Top(vec![p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0), p(3.0, 0.0)]);
        let pieces = vec![top, Piece::Way(vec![p(3.5, 0.0), p(3.75, 0.0)]), Piece::Sewn(vec![p(3.625, 0.0), p(6.0, 0.0)])];
        assert_eq!(join(pieces, 2.5, 0.25, meter).unwrap(), [p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0), p(3.0, 0.0), p(3.625, 0.0), p(6.0, 0.0)]);
        // An underlay's point gives way after a way too: the needle does not travel from the point before it.
        let pieces = vec![Piece::Sewn(vec![p(0.0, 0.0), p(4.0, 0.0)]), Piece::Way(vec![p(4.25, 0.0)]), Piece::Sewn(vec![p(4.1, 0.0), p(6.0, 0.0)])];
        assert_eq!(join(pieces, 2.5, 0.25, meter).unwrap(), [p(0.0, 0.0), p(4.1, 0.0), p(6.0, 0.0)]);
        // And exactly the shortest stitch away is not within it.
        let pieces = vec![Piece::Sewn(vec![p(0.0, 0.0), p(1.0, 0.0)]), Piece::Top(vec![p(1.25, 0.0)])];
        assert_eq!(join(pieces, 2.5, 0.25, meter).unwrap(), [p(0.0, 0.0), p(1.0, 0.0), p(1.25, 0.0)]);
    }

    #[test]
    fn a_cut_is_a_point_only_when_shorter_than_the_precision_grid() {
        let meter = &mut Budget::DEFAULT.meter();
        // A cut 1e-5 mm long, about 4 grid steps: a part crossing it is cut where it touches it.
        let mut g = guides();
        g.cuts.push([p(11.0, 3.0), p(11.0, 3.00001)]);
        let part = [p(10.0, 3.0), p(12.0, 3.0)];
        assert_eq!(g.halves(&part, p(11.0, 3.0), meter).unwrap(), (vec![p(10.0, 3.0), p(11.0, 3.0)], vec![p(11.0, 3.0), p(12.0, 3.0)]));
        // Exactly 1 grid step long is not shorter than it.
        let (a, b) = (p(11.0, 0.0), p(11.0, GRID));
        assert_eq!(length(a, b), GRID);
        let g = Guides { cuts: vec![[a, b]], ..guides() };
        let part = [p(10.0, 0.0), p(12.0, 0.0)];
        assert_eq!(g.halves(&part, a, meter).unwrap(), (vec![p(10.0, 0.0), p(11.0, 0.0)], vec![p(11.0, 0.0), p(12.0, 0.0)]));
        // At a point cut, a part starting exactly 0.1 CSS pixels from the place does not start there.
        let g = Guides { cuts: vec![[p(0.0, 0.0), p(0.0, 0.0)]], ..guides() };
        let part = [p(START_NEAR, 0.0), p(5.0, 0.0)];
        assert_eq!(length(part[0], p(0.0, 0.0)), START_NEAR);
        assert_eq!(g.halves(&part, p(0.0, 0.0), meter).unwrap(), (part.to_vec(), vec![p(5.0, 0.0)]));
    }
}
