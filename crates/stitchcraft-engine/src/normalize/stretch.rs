//! Stretches of a subpath, from one distance along it to another, whose curves stay curves.
//!
//! A line cut to what shows of it (`crate::auto::neighbours::strokes`) is cut by distance along the polyline it is
//! flattened to. Kept as that polyline, a ring of 4 curves would be a hundred short sides, each with a join of its own. The
//! satin column along it, and every region made of what it covers, would then take far more work. So a stretch keeps the
//! segments that the subpath is drawn with, and only the 2 it starts and ends in are parted.

use stitchcraft_core::{Exhausted, Meter, Point};

use super::along::Along;
use super::stroke::{SHAPE_TOLERANCE, Seg, flat_segments, moving};
use crate::design::{Segment, Subpath};

/// How many pieces of a curve are measured to find the place a distance along it, each taken as straight.
const PIECES: u32 = 32;

/// A stretch or a part of one this short, in millimetres, is no more than rounding leaves.
const LEAST: f64 = 1e-6;

/// A subpath's segments, each with where it starts and ends along the polyline that the subpath is flattened to as a shape.
pub(crate) struct Stretches {
    segments: Vec<(Seg, f64, f64)>,
}

impl Stretches {
    /// Those of `subpath`, with `meter`'s work: that of flattening it.
    pub(crate) fn of(subpath: &Subpath, meter: &mut Meter) -> Result<Stretches, Exhausted> {
        let flat = flat_segments(subpath, SHAPE_TOLERANCE, None, meter)?;
        let (mut from, mut at) = (subpath.start, 0.0);
        let mut segments = Vec::with_capacity(flat.len());
        for (segment, flat) in moving(subpath, meter)?.into_iter().zip(flat) {
            let start = at;
            for point in flat.points {
                at += from.distance(point);
                from = point;
            }
            segments.push((segment, start, at));
        }
        Ok(Stretches { segments })
    }

    /// The stretches `between`, each from one distance to another along the subpath, sewn one after the other as one open
    /// subpath: `None` when they hold nothing. A straight line leads over from the end of one to a start that lies elsewhere.
    pub(crate) fn joined(&self, between: &[(f64, f64)], meter: &mut Meter) -> Result<Option<Subpath>, Exhausted> {
        let mut made: Option<Subpath> = None;
        for &(from, to) in between {
            for &(segment, start, end) in &self.segments {
                meter.charge(1)?;
                let (low, high) = (from.max(start), to.min(end));
                if high - low < LEAST {
                    continue;
                }
                let place = |at: f64, meter: &mut Meter| segment.place((at - start) / (end - start), meter);
                let (first, part) = segment.part(place(low, meter)?, place(high, meter)?);
                let subpath = made.get_or_insert_with(|| Subpath { start: first, segments: Vec::new(), closed: false });
                let last = subpath.segments.last().map_or(subpath.start, |segment| segment.end());
                if last.distance(first) >= LEAST {
                    subpath.segments.push(Segment::Line(first));
                }
                subpath.segments.push(part);
            }
        }
        Ok(made)
    }
}

impl Seg {
    /// Where on it, from 0 at its start to 1 at its end, the `share` of its length lies, with `meter`'s work.
    fn place(self, share: f64, meter: &mut Meter) -> Result<f64, Exhausted> {
        let Seg::Cubic(..) = self else { return Ok(share) };
        let points: Vec<Point> = (0..=PIECES).map(|k| self.parted(f64::from(k) / f64::from(PIECES)).0.end()).collect();
        let along = Along::new(&points, meter)?;
        let at = share * along.length();
        // The piece it lies on, from the last point before it.
        let after = along.at.partition_point(|here| *here < at).max(1);
        let (Some(from), Some(to)) = (along.at.get(after - 1), along.at.get(after)) else { return Ok(1.0) };
        Ok(((after - 1) as f64 + (at - from) / (to - from)) / f64::from(PIECES))
    }

    /// The part of it from its place `from` to its place `to`: where that starts, and the segment from there.
    fn part(self, from: f64, to: f64) -> (Point, Segment) {
        let first = self.parted(to).0;
        let rest = first.parted(from / to).1;
        (rest.start(), rest.segment())
    }

    /// The parts of it before and after its place `at`.
    fn parted(self, at: f64) -> (Seg, Seg) {
        match self {
            Seg::Line(a, b) => {
                let middle = a.lerp(b, at);
                (Seg::Line(a, middle), Seg::Line(middle, b))
            }
            Seg::Cubic(a, b, c, d) => {
                let (ab, bc, cd) = (a.lerp(b, at), b.lerp(c, at), c.lerp(d, at));
                let (abc, bcd) = (ab.lerp(bc, at), bc.lerp(cd, at));
                let middle = abc.lerp(bcd, at);
                (Seg::Cubic(a, ab, abc, middle), Seg::Cubic(middle, bcd, cd, d))
            }
        }
    }

    fn start(self) -> Point {
        match self {
            Seg::Line(a, _) | Seg::Cubic(a, ..) => a,
        }
    }

    fn end(self) -> Point {
        self.segment().end()
    }

    /// It as a subpath holds it, from where the segment before it ends.
    fn segment(self) -> Segment {
        match self {
            Seg::Line(_, b) => Segment::Line(b),
            Seg::Cubic(_, b, c, d) => Segment::Cubic(b, c, d),
        }
    }
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;
    use crate::normalize::stroke::{SHAPE_TOLERANCE, distance_to_segment, flattened, segments};

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// 10 mm to the right, an uneven bend down and back, and 10 mm on.
    fn bent() -> Subpath {
        let segments = vec![Segment::Line(p(10.0, 0.0)), Segment::Cubic(p(12.0, 0.0), p(30.0, 5.0), p(20.0, 20.0)), Segment::Line(p(10.0, 20.0))];
        Subpath { start: p(0.0, 0.0), segments, closed: false }
    }

    fn length(points: &[Point]) -> f64 {
        segments(points).map(|(a, b)| a.distance(b)).sum()
    }

    /// The stretches `between` of `subpath`, and the polyline they flatten to.
    fn taken(subpath: &Subpath, between: &[(f64, f64)]) -> (Subpath, Vec<Point>) {
        let meter = &mut Budget::DEFAULT.meter();
        let taken = Stretches::of(subpath, meter).unwrap().joined(between, meter).unwrap().unwrap();
        let points = flattened(&taken, meter).unwrap();
        (taken, points)
    }

    #[test]
    fn a_stretch_lies_on_its_subpath_and_is_as_long_as_was_asked() {
        let whole = flattened(&bent(), &mut Budget::DEFAULT.meter()).unwrap();
        let long = length(&whole);
        for (from, to) in [(0.0, long), (3.0, 7.0), (4.0, 15.0), (12.0, 25.0), (18.0, long - 2.0), (long - 6.0, long)] {
            let (stretch, points) = taken(&bent(), &[(from, to)]);
            assert!((length(&points) - (to - from)).abs() < 0.1, "{from} to {to}: {}", length(&points));
            let off = |q: &Point| segments(&whole).map(|(a, b)| distance_to_segment(*q, a, b)).fold(f64::MAX, f64::min);
            assert!(points.iter().map(off).fold(0.0, f64::max) < 2.0 * SHAPE_TOLERANCE, "{from} to {to}: {stretch:?}");
            // Where it starts lies as far along the subpath as was asked.
            let along = Along::new(&whole, &mut Budget::DEFAULT.meter()).unwrap();
            assert!(along.point(from).distance(points[0]) < 0.1 && along.point(to).distance(points[points.len() - 1]) < 0.1, "{from} to {to}");
        }
    }

    #[test]
    fn a_stretch_keeps_the_segments_it_holds_whole() {
        // Its curves stay curves, exactly as drawn, and one that it ends in stays one curve.
        let (whole, points) = taken(&bent(), &[(0.0, length(&flattened(&bent(), &mut Budget::DEFAULT.meter()).unwrap()))]);
        assert_eq!(whole, bent());
        let (some, _) = taken(&bent(), &[(5.0, 20.0)]);
        assert!(matches!(some.segments.as_slice(), [Segment::Line(_), Segment::Cubic(..)]) && points.len() > 6, "{some:?}");
        // What rounding leaves of the next segment is none.
        let (line, _) = taken(&bent(), &[(5.0, 10.0 + 1e-9)]);
        assert_eq!((line.start, line.segments.as_slice()), (p(5.0, 0.0), [Segment::Line(p(10.0, 0.0))].as_slice()));
        let nothing = Stretches::of(&bent(), &mut Budget::DEFAULT.meter()).unwrap().joined(&[(3.0, 3.0)], &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(nothing, None);
        // The shortest stretch that is one.
        assert_eq!(taken(&bent(), &[(0.0, LEAST)]).0.segments.len(), 1);
    }

    #[test]
    fn a_place_on_a_long_curve_is_found_between_the_places_measured() {
        // About 250 mm, so the places measured lie 8 mm apart.
        let long = Subpath { start: p(0.0, 0.0), segments: vec![Segment::Cubic(p(40.0, 0.0), p(200.0, 60.0), p(150.0, 180.0))], closed: false };
        let meter = &mut Budget::DEFAULT.meter();
        let whole = flattened(&long, meter).unwrap();
        let along = Along::new(&whole, meter).unwrap();
        for k in 1..60 {
            let from = f64::from(k) * 3.3;
            let (_, points) = taken(&long, &[(from, along.length())]);
            assert!(along.point(from).distance(points[0]) < 0.3, "{from}: {:?}", points[0]);
        }
    }

    #[test]
    fn stretches_are_joined_where_they_meet_and_by_a_line_where_they_dont() {
        let line = Subpath { start: p(0.0, 0.0), segments: vec![Segment::Line(p(10.0, 0.0))], closed: false };
        let (apart, _) = taken(&line, &[(1.0, 3.0), (5.0, 8.0)]);
        assert_eq!(apart.segments, [Segment::Line(p(3.0, 0.0)), Segment::Line(p(5.0, 0.0)), Segment::Line(p(8.0, 0.0))]);
        let (met, _) = taken(&line, &[(1.0, 3.0), (3.0, 8.0)]);
        assert_eq!(met.segments, [Segment::Line(p(3.0, 0.0)), Segment::Line(p(8.0, 0.0))]);
    }
}
