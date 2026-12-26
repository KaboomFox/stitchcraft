//! Dashes (`REQ-SVG-018`): a line with a `stroke-dasharray` shows as its dashes, and an automatic element sews
//! them, each a line of its own with the line's caps.
//!
//! **What a viewer draws.** The dashes and the gaps between them alternate along each subpath, from its start,
//! `stroke-dashoffset` into the list. A list of an odd number of lengths is taken twice. A list of zeros is no
//! dashes. A `pathLength` says how long the author takes the path to be, and scales the lengths. Where a closed
//! subpath ends inside the dash it started in, both are one dash round its start, joined there as any corner
//! is. A dash of no length draws its caps, a dot with round or square ones and nothing with butt ones.
//!
//! **What is sewn.** The reader cuts the outline in its user units, before the element's transforms, as a
//! viewer does, and keeps the curves: a cut part of a Bézier curve is one too. A gap the thread would close is
//! none, one narrower than a thread is wide ([`THREAD`]) once the caps have reached into it: the dashes beside
//! it sew as one, and a line with only such gaps sews solid, which `SC-W0802` says. So the dashes are at least a
//! thread apart, which also bounds how many a line can have. A dash too small to sew is the engine's to leave
//! out, as it does every speck (`SC-I0905`).
//!
//! A shape with settings, and any shape without `--auto`, sews its line whole, as Ink/Stitch sews it, and
//! `SC-W0802` says that too (`REQ-SVG-025`).
//!
//! **What costs.** A unit for each share a curve is measured in, for each dash and gap, and for each segment a dash
//! has a part of.

use stitchcraft_core::budget::{Exhausted, Meter};
use stitchcraft_core::math;

use crate::path::{Seg, Sub, V, cubic_at, quad_at};

pub(super) use stitchcraft_plan::thickness::THREAD;

/// How many equal shares a curve is measured in, to find the place on it a length along it reaches. A quarter circle's
/// length is within 3 parts in 100,000 of its 32 chords'.
const SHARES: u32 = 32;

/// Farther than any line reaches, and far enough from the largest number to add up: how long a length of the
/// pattern can get.
const FAR: f64 = 1e300;

/// How long the line drawn for a dash of no length is, as a share of the stroke's width: long enough to have a
/// direction for its caps, and too short to see.
const DOT: f64 = 1e-3;

/// The dashes of a line, in its user units.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Pattern {
    /// The dashes and gaps, alternating, from a dash on: an even number of them, their sum above 0.
    pub lengths: Vec<f64>,
    /// How far into the pattern the line starts.
    pub offset: f64,
    /// The longest gap that isn't left open.
    pub closes: f64,
    /// How long a dash of no length is drawn, for its caps; `None` when its caps don't show.
    pub dot: Option<f64>,
}

/// What a line's dashes come to.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Cut {
    /// Every gap closes: the line is as good as solid.
    Solid,
    /// The dashes, none when the line shows none.
    Dashes(Vec<Sub>),
}

impl Pattern {
    /// The pattern of `lengths` as a `stroke-dasharray` lists them, for a line `width` wide whose caps reach past a
    /// dash's ends when `capped`, where a user unit is `scale` mm. `None` when they are all 0, which is no dashes.
    pub fn new(mut lengths: Vec<f64>, offset: f64, (width, capped): (f64, bool), scale: f64) -> Option<Pattern> {
        if lengths.len() % 2 == 1 {
            lengths.extend_from_within(..);
        }
        let sum: f64 = lengths.iter().sum();
        let closes = THREAD / scale + if capped { width } else { 0.0 };
        (sum > 0.0 && sum.is_finite() && closes.is_finite()).then(|| Pattern {
            lengths,
            offset: if offset.is_finite() { offset } else { 0.0 },
            closes,
            dot: capped.then_some(width * DOT),
        })
    }

    /// The pattern on a path that its author says is `stated` long, where it is `long`: every length scaled alike.
    /// A path said to be of no length stretches every length but 0 past any line.
    pub fn stated(mut self, stated: f64, long: f64) -> Pattern {
        for length in self.lengths.iter_mut().chain([&mut self.offset]) {
            if *length != 0.0 {
                *length = (*length * (long / stated)).clamp(-FAR, FAR);
            }
        }
        self
    }

    /// The lengths with each gap that closes joined to the dashes beside it, from a dash that starts one, and the
    /// place in them that the line starts at; `None` when no gap is left.
    fn open(&self) -> Option<(Vec<f64>, f64)> {
        let pairs: Vec<(f64, f64)> = self.lengths.as_chunks::<2>().0.iter().map(|&[dash, gap]| (dash, gap)).collect();
        // What comes after the last gap that stays open runs on into the first dash.
        let last = pairs.iter().rposition(|(_, gap)| *gap > self.closes)?;
        let (before, after) = pairs.split_at_checked(last + 1)?;
        let (mut open, mut dash) = (Vec::new(), 0.0);
        for (on, off) in after.iter().chain(before) {
            dash += on;
            if *off > self.closes {
                open.extend([dash, *off]);
                dash = 0.0;
            } else {
                dash += off;
            }
        }
        let shift: f64 = after.iter().map(|(on, off)| on + off).sum();
        let sum: f64 = open.iter().sum();
        Some((open, (self.offset + shift).rem_euclid(sum)))
    }

    /// The dashes of `subs`, each a subpath of its own.
    pub fn cut(&self, subs: &[Sub], meter: &mut Meter) -> Result<Cut, Exhausted> {
        let Some((lengths, start)) = self.open() else { return Ok(Cut::Solid) };
        meter.charge(u64::try_from(lengths.len()).unwrap_or(u64::MAX))?;
        // Which length the line starts in, and how much of it is left.
        let mut left = start;
        let mut first = 0_usize;
        for length in &lengths {
            if left < *length || (*length == 0.0 && left == 0.0) {
                break;
            }
            left -= length;
            first += 1;
        }
        // Rounding can put the start at the pattern's very end, which is its start again.
        if first == lengths.len() {
            (first, left) = (0, 0.0);
        }
        let left = lengths.get(first).copied().unwrap_or_default() - left;
        let mut dashes = Vec::new();
        for sub in subs {
            let line = Measured::new(sub, meter)?;
            // The dashes, from one length along the line to another.
            let mut own: Vec<(f64, f64)> = Vec::new();
            let mut from = 0.0;
            for (at, length) in [left].into_iter().chain(lengths.iter().copied().cycle().skip(first + 1)).enumerate() {
                meter.charge(1)?;
                let to = from + length;
                if (first + at).is_multiple_of(2) {
                    own.push((from, to.min(line.length)));
                }
                if to >= line.length {
                    break;
                }
                from = to;
            }
            // On a closed subpath a dash that reaches the end runs on into one that starts at the start.
            let (starts, ends) = (own.first().copied(), own.last().copied());
            if let (true, Some((0.0, first)), Some((last, end))) = (sub.closed, starts, ends)
                && end >= line.length
            {
                if own.len() == 1 {
                    // One dash all the way round has no ends.
                    dashes.push(sub.clone());
                    continue;
                }
                own.pop();
                if let Some(round) = own.first_mut() {
                    *round = (last, line.length + first);
                }
            }
            for (from, to) in own {
                dashes.extend(line.part(from, to, self.dot, meter)?);
            }
        }
        Ok(Cut::Dashes(dashes))
    }
}

/// How long the outline `subs` is, in its user units, its closing lines included.
pub(super) fn length(subs: &[Sub], meter: &mut Meter) -> Result<f64, Exhausted> {
    subs.iter().try_fold(0.0, |length, sub| Ok(length + Measured::new(sub, meter)?.length))
}

/// A segment of a subpath, measured.
struct Piece {
    /// Where it starts, and the segment.
    start: V,
    seg: Seg,
    /// How far along the subpath it starts.
    begin: f64,
    /// How far along the subpath each of the equal shares it is measured in ends.
    ends: Vec<f64>,
}

impl Piece {
    fn end(&self) -> f64 {
        self.ends.last().copied().unwrap_or(self.begin)
    }

    /// The share of the segment, from 0 to 1, that ends the length `at` along the subpath.
    fn share(&self, at: f64) -> f64 {
        let next = self.ends.partition_point(|end| *end <= at);
        let Some(end) = self.ends.get(next) else { return 1.0 };
        let begin = next.checked_sub(1).and_then(|before| self.ends.get(before)).copied().unwrap_or(self.begin);
        (count(next) + (at - begin) / (end - begin)) / count(self.ends.len())
    }
}

/// A subpath measured along: its segments, the closing line one of them, and its length.
struct Measured {
    pieces: Vec<Piece>,
    length: f64,
}

impl Measured {
    fn new(sub: &Sub, meter: &mut Meter) -> Result<Measured, Exhausted> {
        let (mut pieces, mut length, mut start) = (Vec::with_capacity(sub.segs.len() + 1), 0.0, sub.start);
        for seg in sub.segs.iter().copied().chain(sub.closed.then_some(Seg::Line(sub.start))) {
            let shares = if matches!(seg, Seg::Line(_)) { 1 } else { SHARES };
            meter.charge(u64::from(shares))?;
            let (begin, mut ends, mut last) = (length, Vec::new(), start);
            for share in 1..=shares {
                let to = on(start, seg, f64::from(share) / f64::from(shares));
                length += math::hypot(to.0 - last.0, to.1 - last.1);
                ends.push(length);
                last = to;
            }
            pieces.push(Piece { start, seg, begin, ends });
            start = last;
        }
        Ok(Measured { pieces, length })
    }

    /// The part of the subpath from the length `from` along it to `to`, which on a closed one may lie past its
    /// end. A part of no length is a line `dot` long the way the subpath runs there, or nothing without one.
    fn part(&self, from: f64, to: f64, dot: Option<f64>, meter: &mut Meter) -> Result<Option<Sub>, Exhausted> {
        // Shorter than this is rounding, not a part.
        let least = self.length * 1e-9;
        let mut part: Option<Sub> = None;
        for before in [0.0, self.length] {
            let (from, to) = (from - before, to - before);
            let first = self.pieces.partition_point(|piece| piece.end() <= from);
            for piece in self.pieces.iter().skip(first).take_while(|piece| piece.begin < to) {
                meter.charge(1)?;
                let (a, b) = (from.max(piece.begin), to.min(piece.end()));
                if b - a > least {
                    let (at, seg) = between(piece.start, piece.seg, piece.share(a), piece.share(b));
                    part.get_or_insert_with(|| Sub { start: at, segs: Vec::new(), closed: false }).segs.push(seg);
                }
            }
        }
        let (None, Some(dot)) = (&part, dot) else { return Ok(part) };
        let Some(piece) = self.pieces.iter().find(|piece| piece.end() > from) else { return Ok(None) };
        // The way it runs there, over a share of it to either side.
        let share = piece.share(from);
        let aside = 1.0 / f64::from(SHARES);
        let (a, b) = (on(piece.start, piece.seg, (share - aside).max(0.0)), on(piece.start, piece.seg, (share + aside).min(1.0)));
        let (at, long) = (on(piece.start, piece.seg, share), math::hypot(b.0 - a.0, b.1 - a.1));
        let half = dot / long / 2.0;
        let (dx, dy) = ((b.0 - a.0) * half, (b.1 - a.1) * half);
        Ok(half.is_finite().then(|| Sub { start: (at.0 - dx, at.1 - dy), segs: vec![Seg::Line((at.0 + dx, at.1 + dy))], closed: false }))
    }
}

/// `n` as a number to divide by.
fn count(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::INFINITY, f64::from)
}

/// The point of the segment `seg` from `start` at the share `t` of it.
fn on(start: V, seg: Seg, t: f64) -> V {
    match seg {
        Seg::Line(end) => (start.0 + (end.0 - start.0) * t, start.1 + (end.1 - start.1) * t),
        Seg::Quad(control, end) => quad_at(start, control, end, t),
        Seg::Cubic(first, second, end) => cubic_at(start, first, second, end, t),
    }
}

/// The part of the segment `seg` from `start` between the shares `from` and `to` of it: where it starts, and the
/// segment, a curve of the same kind (de Casteljau's cut, both ends of it at once).
fn between(start: V, seg: Seg, from: f64, to: f64) -> (V, Seg) {
    let mix = |a: V, b: V, t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    let (at, end) = (on(start, seg, from), on(start, seg, to));
    let part = match seg {
        Seg::Line(_) => Seg::Line(end),
        Seg::Quad(control, last) => Seg::Quad(mix(mix(start, control, from), mix(control, last, from), to), end),
        Seg::Cubic(first, second, last) => {
            // The curve's blossom: the control points of the part are the curve's polar form at its ends.
            let polar = |a: f64, b: f64, c: f64| {
                let (p, q, r) = (mix(start, first, a), mix(first, second, a), mix(second, last, a));
                mix(mix(p, q, b), mix(q, r, b), c)
            };
            Seg::Cubic(polar(from, from, to), polar(from, to, to), end)
        }
    };
    (at, part)
}
