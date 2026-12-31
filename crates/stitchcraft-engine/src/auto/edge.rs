//! Where the sewn edge of an automatic shape lies (M13.137): the one place that says it.
//!
//! **Why.** A row, a satin stitch and a run round a fill all lay their thread half its width past the needle point. With the
//! needle on the drawn edge, or past it as each kind of stitch had it by a margin of its own, everything sewed up to 0.45 mm
//! wider on each side than it was drawn: letters lumped, and a gap under a millimetre shut.
//!
//! **The rule.** The thread ends at the drawn edge and `auto_extra_width_mm` past it, for what the cloth pulls in. So the needle
//! lies half a thread less that inside the edge ([`inset`]), for every kind of stitch: a fill's region is moved here ([`moved`]),
//! and a column is made as much narrower. What a shape is, and which shapes meet, is told by the drawn edges before that.
//!
//! - **An edge under a shape sewn later stays.** The area reaches under that shape already (`super::neighbours`).
//! - **A thin stroke keeps the width that thread can sew.** Where a stroke is so narrow that the needle would have less than
//!   [`LEAST`] to go, each of its sides moves by its own share of what is left, or outward. So no neck of a letter is ever cut,
//!   and a letter drawn in one piece stays one piece.
//! - **A dot stays as it is drawn** ([`DOT`]).
//! - **Small letters** (to [`SMALL`]) get [`SMALLER`] more: their joints are what is read, and they hold by a row or 2.
//! - **A bold letter gets a run round its edge** ([`bold`]): at the edge as drawn it draws the ends of the rows as one line, and
//!   there it widens nothing.

use std::collections::BTreeMap;

use stitchcraft_core::math::hypot;
use stitchcraft_core::{Code, Diagnostic, Exhausted, Meter, Mm, Point};

use super::openings::mean_width;
use super::{AutoParams, EXTRA_WIDTH};
use crate::design::Element;
use crate::generators::mm;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops::Parts;
use crate::normalize::region::{self, Polygon};
use crate::normalize::simplify::simplify;

/// Half the width of a thread, in millimetres.
pub(super) const HALF_THREAD: f64 = 0.2;

/// The tallest letter, in millimetres, that counts as small, a little over 4 for how a letter's rounds are drawn.
const SMALL: f64 = 4.2;

/// Whether a letter `height` millimetres tall is small, to a micrometre: an outline read back from the region's grid is a hair off.
pub(super) fn is_small(height: f64) -> bool {
    height <= SMALL + 0.001
}

/// How many times as wide as the tallest letter of a small word another of its letters is at the most, as a `W` is.
pub(super) const WIDER: f64 = 1.5;

/// How far a shape reaches under one sewn after it across its rows, in millimetres, from where that one's thread ends, and how
/// much longer a column is that ends under another of its shape.
pub(super) const JOINED: f64 = 0.4;

/// How much wider than the setting says the letters of a small word sew on each side, in millimetres.
pub(super) const SMALLER: f64 = 0.1;

/// The least width between the needle points on both sides of a stroke, in millimetres: a stitch a machine sews, and more
/// than the way from one row to the next.
const LEAST: f64 = 0.4;

/// The same under a run along the edge, which holds the stroke by itself.
const LEAST_OUTLINED: f64 = 0.2;

/// The farthest that a side moves outward for a stroke to have [`LEAST`], in millimetres.
const WIDENED: f64 = 0.2;

/// A stroke narrower than this, in millimetres, is a side drawn there and back on itself: it has no area for thread, and none is made
/// for it.
const NO_WIDTH: f64 = 0.01;

/// A part whose strokes are narrower than this on average, in millimetres, is no part: a sliver that the overlap of 2 shapes left.
const HAIR: f64 = 0.15;

/// A part smaller than this both ways, in millimetres, is a dot.
const DOT: f64 = 1.0;

/// The mean width of the strokes, in millimetres, from which a piece of rows gets a run along its edge.
const BOLD: f64 = 1.15;

/// The longest piece of an edge that moves by one distance, in millimetres.
const STEP: f64 = 0.4;

/// The widest place of a stroke looked for, in millimetres: the sides of a wider one move by the whole distance however far that is.
const LOOKED: f64 = LEAST + 2.0 * HALF_THREAD;

/// Over how much of its width, in millimetres, a stroke up to [`LOOKED`] wide counts little by little less as a thin one.
const FADES: f64 = 0.25;

/// How much farther than its sides a corner between 2 that move by different ways goes at the most, in times.
const EVEN: f64 = 1.05;

/// How far a moved edge may be drawn from where it lies, in millimetres.
const TOLERANCE: f64 = 0.01;

/// The cosine of the angle between the outward sides of 2 edges from which they are the sides of a stroke, and from which that
/// stroke runs on as wide: a point's sides aren't moved apart.
const FACING: f64 = -0.5;
const PARALLEL: f64 = -0.95;

/// `rules`, those of `element`, with the extra width that an `auto_pull_compensation_mm` of before comes to, and `SC-W0107` in
/// `said`, when it sets that alone. Its default, 0.4 mm, sewed what the extra width's default does now.
pub(super) fn renamed(rules: AutoParams, element: &Element, said: &mut Vec<Diagnostic>) -> AutoParams {
    let Some(old) = rules.auto_pull_compensation_mm.filter(|_| element.params.get(EXTRA_WIDTH).is_none()) else { return rules };
    let extra = rules.auto_extra_width_mm.get() + old.get() - 0.4;
    let extra = Mm::new((extra.max(0.0) * 1000.0).round() / 1000.0).unwrap_or(rules.auto_extra_width_mm);
    let message =
        format!("`auto_pull_compensation_mm` is now `{EXTRA_WIDTH}`: its {} mm sew as an extra width of {} mm.", mm(old.get()), mm(extra.get()));
    said.push(Diagnostic::new(Code::ParamRenamed, message).with_element(element.id.clone()));
    AutoParams { auto_extra_width_mm: extra, ..rules }
}

/// How far inside the drawn edge the needle lies, in millimetres, by `rules`: past it when negative.
pub(super) fn inset(rules: &AutoParams) -> f64 {
    HALF_THREAD - rules.auto_extra_width_mm.get()
}

/// How far past a rail on the drawn edge a column's needle goes down, in millimetres and to the micrometre, by `rules`: inside it
/// when negative.
pub(super) fn past(rules: &AutoParams) -> f64 {
    ((rules.auto_extra_width_mm.get() - HALF_THREAD) * 1000.0).round() / 1000.0
}

/// The least width of a line's or a frame's column in a design whose satin strokes are wider than `narrowest`: a narrower one runs.
pub(super) fn least_column(narrowest: Mm) -> f64 {
    ((narrowest.get() * 1000.0).round() + 1.0) / 1000.0
}

/// The width between the needle points of a line's or a frame's column drawn `width` wide, by `rules`: no narrower than `least`
/// ([`least_column`]), and to the micrometre.
pub(super) fn narrower(width: Mm, least: f64, rules: &AutoParams) -> Mm {
    let sewn = (width.get() - 2.0 * inset(rules)).max(least.min(width.get()));
    Mm::new((sewn * 1000.0).round() / 1000.0).unwrap_or(width)
}

/// Whether the piece of rows `parts` gets a run along its edge.
pub(super) fn bold(parts: &[Polygon]) -> bool {
    parts.iter().any(|part| mean_width(part) >= BOLD)
}

/// A piece of an edge: where it starts and ends, the way square to it into the area, and how far that way it moves.
struct Piece {
    ends: [Point; 2],
    inward: (f64, f64),
    by: f64,
}

impl Piece {
    fn middle(&self) -> Point {
        self.ends[0].lerp(self.ends[1], 0.5)
    }
}

/// `parts`, an area, with each piece of its edges moved inside by what `far` says of its place: 0 where it lies under another
/// shape. `outlined` says that a run is sewn along the edge, and `beside` that the edge keeps back from shapes sewn before it.
pub(super) fn moved(
    parts: &[Polygon],
    (outlined, beside): (bool, bool),
    mut far: impl FnMut(Point, &mut Meter) -> Result<f64, Exhausted>,
    meter: &mut Meter,
) -> Result<Parts, Exhausted> {
    let mut rings: Vec<Vec<Point>> = Vec::new();
    for part in parts {
        if is_dot(part) {
            rings.extend(part.rings().map(<[Point]>::to_vec));
            continue;
        }
        let mut pieces: Vec<Vec<Piece>> = part.rings().map(pieces).collect();
        meter.charge(pieces.iter().map(|ring| ring.len() as u64).sum())?;
        for piece in pieces.iter_mut().flatten() {
            piece.by = far(piece.middle(), meter)?;
        }
        // Most of an area's edge may lie under later shapes, where it stays.
        let widths = widths_where(&pieces, |piece| piece.by != 0.0, meter)?;
        for (piece, width) in pieces.iter_mut().flatten().zip(widths) {
            piece.by = if piece.by == 0.0 { 0.0 } else { share(piece.by, width, outlined) };
        }
        for ring in &pieces {
            rings.push(simplify(&joined(ring, beside), TOLERANCE, meter)?);
        }
    }
    let mut made = region::area(&rings, |winding| winding < 0, meter)?.parts;
    if let Ok(parts) = &mut made
        && parts.iter().any(|part| mean_width(part) >= HAIR)
    {
        parts.retain(|part| mean_width(part) >= HAIR);
    }
    Ok(made)
}

/// Whether `part` is no wider and no taller than a dot ([`DOT`]).
fn is_dot(part: &Polygon) -> bool {
    let bounds = Envelope::of(&part.outline);
    (bounds.max_x - bounds.min_x).max(bounds.max_y - bounds.min_y) < DOT
}

/// The middle of each piece of the edges of `parts`, with how far inside the drawn edge its needle would lie on top, for
/// all to lie `by` inside, where no run is sewn along the edge.
pub(super) fn laid(parts: &[Polygon], by: f64, meter: &mut Meter) -> Result<Vec<(Point, f64)>, Exhausted> {
    let laid = |piece: &Piece, width, dot| Some((piece.middle(), if dot { 0.0 } else { share(by, width, false) }));
    each(parts, laid, meter)
}

/// The same of the thin strokes of `parts` alone, narrower than [`LOOKED`] and no sliver. A hairline shows as its thread lies on its
/// edge, not as wide as its stitches have to be. A stroke nearly as wide as the widest counts little by little less, up to
/// where the area beside it moves as it would without the stroke.
pub(super) fn laid_thin(parts: &[Polygon], by: f64, meter: &mut Meter) -> Result<Vec<(Point, f64)>, Exhausted> {
    let laid = |piece: &Piece, width: Option<(f64, bool)>, dot| {
        let (wide, _) = width.filter(|(wide, _)| *wide >= HAIR)?;
        let own = if dot { 0.0 } else { share(by, width, false).max(0.0) };
        let whole = ((LOOKED - wide) / FADES).min(1.0);
        Some((piece.middle(), own * whole + (2.0 * HALF_THREAD - by) * (1.0 - whole)))
    };
    each(parts, laid, meter)
}

/// What `laid` says of each piece of the edges of `parts`, of the width there ([`widths`]) and of whether its part is a dot.
fn each(
    parts: &[Polygon],
    laid: impl Fn(&Piece, Option<(f64, bool)>, bool) -> Option<(Point, f64)>,
    meter: &mut Meter,
) -> Result<Vec<(Point, f64)>, Exhausted> {
    let mut found = Vec::new();
    for part in parts {
        let pieces: Vec<Vec<Piece>> = part.rings().map(pieces).collect();
        let dot = is_dot(part);
        let widths = widths(&pieces, meter)?;
        found.extend(pieces.iter().flatten().zip(widths).filter_map(|(piece, width)| laid(piece, width, dot)));
    }
    Ok(found)
}

/// How far a side moves for all to move by `by`, on a stroke as wide as `width` says and `outlined` or not.
fn share(by: f64, width: Option<(f64, bool)>, outlined: bool) -> f64 {
    let Some((width, parallel)) = width.filter(|(width, _)| *width >= NO_WIDTH) else { return by };
    if outlined {
        return by.min((width - width.min(LEAST_OUTLINED)) / 2.0);
    }
    let left = (width - LEAST) / 2.0;
    by.min(if parallel { left.max(-WIDENED) } else { left.max(0.0) })
}

/// The pieces of the closed `ring`, each no longer than [`STEP`].
fn pieces(ring: &[Point]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for side in ring.windows(2) {
        let [a, b] = side else { continue };
        let long = a.distance(*b);
        if long <= region::SAME {
            continue;
        }
        // An area lies on the right of its rings.
        let inward = ((b.y() - a.y()) / long, (a.x() - b.x()) / long);
        let count = (long / STEP).ceil();
        let (mut from, mut k) = (*a, 1.0);
        while k <= count {
            let to = if k == count { *b } else { a.lerp(*b, k / count) };
            pieces.push(Piece { ends: [from, to], inward, by: 0.0 });
            (from, k) = (to, k + 1.0);
        }
    }
    pieces
}

/// For each of `pieces`, how wide the area is there, and whether the edge across runs along it, where that is under
/// [`LOOKED`]. A unit of `meter` for each piece looked at.
fn widths(pieces: &[Vec<Piece>], meter: &mut Meter) -> Result<Vec<Option<(f64, bool)>>, Exhausted> {
    widths_where(pieces, |_| true, meter)
}

/// The same, looked for at the pieces that are `asked` for alone, and `None` at the others.
fn widths_where(pieces: &[Vec<Piece>], asked: impl Fn(&Piece) -> bool, meter: &mut Meter) -> Result<Vec<Option<(f64, bool)>>, Exhausted> {
    /// The side of a cell that pieces are looked up by: from a cell, those within reach lie in it and the 8 round it.
    const CELL: f64 = LOOKED + STEP;
    #[allow(clippy::cast_possible_truncation)] // A design lies within 10 m of the origin.
    let cell = |p: Point| ((p.x() / CELL).floor() as i64, (p.y() / CELL).floor() as i64);
    // Each piece's middle and its way into the area.
    let all: Vec<(Point, (f64, f64))> = pieces.iter().flatten().map(|piece| (piece.middle(), piece.inward)).collect();
    let mut cells: Vec<((i64, i64), usize)> = all.iter().enumerate().map(|(at, (middle, _))| (cell(*middle), at)).collect();
    cells.sort_unstable();
    let mut starts: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for (at, (cell, _)) in cells.iter().enumerate().rev() {
        starts.insert(*cell, at);
    }
    let mut widths = Vec::with_capacity(all.len());
    // The pieces in the 9 cells round the one looked from. Pieces follow each other along the edge, so most look from the cell
    // of the one before.
    let (mut from, mut round) = (None, Vec::new());
    for (piece, &(at, (nx, ny))) in pieces.iter().flatten().zip(&all) {
        if !asked(piece) {
            widths.push(None);
            continue;
        }
        let (x, y) = cell(at);
        if from != Some((x, y)) {
            (from, round) = (Some((x, y)), Vec::new());
            for column in x - 1..=x + 1 {
                // The 3 cells of a column follow each other.
                let Some((_, &start)) = starts.range((column, y - 1)..=(column, y + 1)).next() else { continue };
                let near = cells.iter().skip(start).take_while(|(cell, _)| *cell <= (column, y + 1));
                round.extend(near.filter_map(|(_, other)| all.get(*other)));
            }
        }
        meter.charge(round.len() as u64)?;
        let mut least: Option<(f64, bool)> = None;
        for (to, inward) in &round {
            let (dx, dy) = (to.x() - at.x(), to.y() - at.y());
            let deep = dx * nx + dy * ny;
            // Most lie behind the edge, along it or too deep, which costs least to see.
            if deep <= 0.0 || deep >= LOOKED || (dx * ny - dy * nx).abs() > STEP / 2.0 + 0.3 * deep {
                continue;
            }
            let facing = nx * inward.0 + ny * inward.1;
            if facing <= FACING && least.is_none_or(|(least, _)| deep < least) {
                least = Some((deep, facing <= PARALLEL));
            }
        }
        widths.push(least);
    }
    Ok(widths)
}

/// The closed ring of `pieces` moved: 2 pieces that go on almost straight meet halfway between where each puts their point, and
/// 2 that turn meet where their moved lines cross.
fn joined(pieces: &[Piece], beside: bool) -> Vec<Point> {
    /// The farthest a corner moves, in times the farther of its 2 sides' way: a point of the area draws back as its sides do,
    /// and a notch, which points into the area, goes on hardly farther than they do, or it would cut the area through.
    const MITRE: [f64; 2] = [6.0, 1.2];
    let mut ring = Vec::with_capacity(pieces.len() + 1);
    let last = pieces.last();
    for (before, piece) in last.into_iter().chain(pieces).zip(pieces) {
        let at = piece.ends[0];
        let ([(ax, ay), (bx, by)], [a, b]) = ([before.inward, piece.inward], [before.by, piece.by]);
        let (cos, sin) = (ax * bx + ay * by, ax * by - ay * bx);
        let (x, y) = if cos > 0.97 || sin.abs() < 1e-6 {
            ((ax * a + bx * b) / 2.0, (ay * a + by * b) / 2.0)
        } else {
            // The place whose way into the area is `a` from the one side and `b` from the other.
            let (x, y) = ((a * by - b * ay) / sin, (b * ax - a * bx) / sin);
            let (long, most) = (hypot(x, y), MITRE[usize::from(sin > 0.0)] * a.abs().max(b.abs()));
            // Where an edge keeps back from what is sewn before it, the 2 sides move by different ways at slight turns, and their moved lines cross far along the edge. The corner moves
            // no farther than it would if both moved by the farther way.
            let even = a.abs().max(b.abs()) / ((1.0 + cos) / 2.0).max(1e-6).sqrt();
            let most = if !beside { most } else { most.min(EVEN * even) };
            if long > most { (x * most / long, y * most / long) } else { (x, y) }
        };
        ring.push(Point::new(at.x() + x, at.y() + y).unwrap_or(at));
    }
    if let Some(&first) = ring.first() {
        ring.push(first);
    }
    ring
}

#[cfg(test)]
mod tests {
    // Test code may unwrap (clippy.toml allows it in tests).
    #![allow(clippy::unwrap_used)]

    use stitchcraft_core::{Budget, Point};

    use super::{HAIR, Piece, joined, laid, laid_thin, moved, pieces, widths};
    use crate::normalize::region::geom::Envelope;
    use crate::normalize::region::{Polygon, area};

    fn part(rings: &[&[(f64, f64)]]) -> Vec<Polygon> {
        let rings: Vec<Vec<Point>> = rings.iter().map(|ring| ring.iter().map(|&(x, y)| Point::new(x, y).unwrap()).collect()).collect();
        area(&rings, |w| w != 0, &mut Budget::default().meter()).unwrap().parts.unwrap()
    }

    fn inside(parts: &[Polygon], by: f64) -> Vec<Polygon> {
        moved(parts, (false, false), |_, _| Ok(by), &mut Budget::default().meter()).unwrap().unwrap()
    }

    fn size(parts: &[Polygon]) -> (f64, f64) {
        let Envelope { min_x, min_y, max_x, max_y } = Envelope::of(&parts[0].outline);
        (max_x - min_x, max_y - min_y)
    }

    #[test]
    fn an_edge_moves_inside_and_a_hole_grows() {
        let ring = part(&[&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], &[(3.0, 3.0), (3.0, 7.0), (7.0, 7.0), (7.0, 3.0)]]);
        let made = inside(&ring, 0.1);
        assert_eq!(made.len(), 1);
        // The hole's corners may come out a little blunt.
        assert!((size(&made).0 - 9.8).abs() < 1e-6 && (made[0].area() - (9.8 * 9.8 - 4.2 * 4.2)).abs() < 0.1, "{made:?}");
    }

    #[test]
    fn a_sharp_notch_does_not_cut_a_neck_through() {
        // A band 4 mm wide with a notch 1 mm wide that ends 0.6 mm from its other side.
        let made = inside(&part(&[&[(0.0, 0.0), (10.0, 0.0), (10.0, 4.0), (5.5, 4.0), (5.0, 0.6), (4.5, 4.0), (0.0, 4.0)]]), 0.1);
        assert_eq!(made.len(), 1);
    }

    #[test]
    fn a_thin_stroke_keeps_its_least_width_and_stays_one_piece() {
        for (drawn, sewn) in [(1.0, 0.8), (0.5, 0.4), (0.4, 0.4), (0.2, 0.4)] {
            let made = inside(&part(&[&[(0.0, 0.0), (drawn, 0.0), (drawn, 12.0), (0.0, 12.0)]]), 0.1);
            assert_eq!(made.len(), 1);
            assert!((size(&made).0 - sewn).abs() < 0.03, "{drawn}: {:?}", size(&made));
        }
    }

    /// 2 strokes `width` wide and 6 mm long, joined at one end, with a slot 0.5 mm wide between them, turned by `turn` degrees about
    /// (`x`, `y`).
    fn stroke(width: f64, turn: f64, (x, y): (f64, f64)) -> Vec<Polygon> {
        let (sin, cos) = stitchcraft_core::math::sin_cos(turn.to_radians());
        let at = |(a, b): (f64, f64)| (x + a * cos - b * sin, y + a * sin + b * cos);
        let (slot, all) = (width + 0.5, 2.0 * width + 0.5);
        let ring = [(0.0, 0.0), (6.0, 0.0), (6.0, width), (1.0, width), (1.0, slot), (6.0, slot), (6.0, all), (0.0, all)];
        part(&[&ring.map(at)])
    }

    /// `REQ-AUTO-270`: the width found by the cells round each piece is the one that looking at every piece finds, wherever the
    /// strokes lie among the cells and however they are turned.
    #[test]
    fn req_auto_270_the_width_is_the_same_as_when_every_piece_is_looked_at() {
        let mut narrow = 0;
        for k in 0..24 {
            let k = f64::from(k);
            let stroke = stroke(0.3 + 0.03 * k, 15.0 * k, (-1.3 + 0.11 * k, 0.9 - 0.13 * k));
            let pieces: Vec<Vec<Piece>> = stroke[0].rings().map(pieces).collect();
            let all: Vec<&Piece> = pieces.iter().flatten().collect();
            let plain = all.iter().map(|piece| {
                let (at, (nx, ny)) = (piece.middle(), piece.inward);
                let across = all.iter().filter_map(|other| {
                    let (dx, dy) = (other.middle().x() - at.x(), other.middle().y() - at.y());
                    let (deep, aside) = (dx * nx + dy * ny, (dx * ny - dy * nx).abs());
                    let facing = nx * other.inward.0 + ny * other.inward.1;
                    (deep > 0.0 && deep < 0.8 && aside <= 0.2 + 0.3 * deep && facing <= -0.5).then_some((deep, facing <= -0.95))
                });
                across.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(deep, _)| deep)
            });
            let found = widths(&pieces, &mut Budget::default().meter()).unwrap();
            assert_eq!(found.iter().map(|width| width.map(|(deep, _)| deep)).collect::<Vec<_>>(), plain.collect::<Vec<_>>(), "stroke {k}");
            narrow += found.iter().flatten().count();
        }
        assert!(narrow > 500, "{narrow}");
    }

    /// `REQ-AUTO-270`: the edge across runs along a piece up to a turn of about 18 degrees. Past that the 2 are the sides of a
    /// point, which narrows on, up to 60 degrees.
    #[test]
    fn req_auto_270_the_sides_of_a_point_do_not_run_along_each_other() {
        for (turn, found) in [(0.0, Some(true)), (15.0, Some(true)), (21.0, Some(false)), (55.0, Some(false)), (65.0, None)] {
            let (sin, cos) = stitchcraft_core::math::sin_cos(f64::to_radians(turn));
            let piece = |y: f64, inward: (f64, f64)| {
                let at = Point::new(0.0, y).unwrap();
                Piece { ends: [at, at], inward, by: 0.0 }
            };
            let widths = widths(&[vec![piece(0.0, (0.0, 1.0)), piece(0.5, (sin, -cos))]], &mut Budget::default().meter()).unwrap();
            assert_eq!(widths[0].map(|(_, along)| along), found, "{turn}");
        }
    }

    /// `REQ-AUTO-270`: only the pieces in the cells round each one are looked at, so the work grows with the edge, not with its square.
    #[test]
    fn req_auto_270_the_width_is_looked_for_near_each_piece_alone() {
        let work = |long: f64| {
            let line = part(&[&[(0.0, 0.0), (long, 0.0), (long, 0.6), (0.0, 0.6)]]);
            let mut meter = Budget::default().meter();
            widths(&line[0].rings().map(pieces).collect::<Vec<_>>(), &mut meter).unwrap();
            Budget::default().max_work - meter.work_left()
        };
        // A cell of 1.2 mm holds 3 pieces of each of the 2 sides, and each piece looks at the 18 of 3 cells: 108 units for each
        // cell, and a few for the ends.
        assert_eq!([work(12.0), work(24.0)], [1112, 2192]);
        // As much for a line that runs down.
        let down = part(&[&[(0.0, 0.0), (0.6, 0.0), (0.6, 24.0), (0.0, 24.0)]]);
        let mut meter = Budget::default().meter();
        widths(&down[0].rings().map(pieces).collect::<Vec<_>>(), &mut meter).unwrap();
        assert_eq!(Budget::default().max_work - meter.work_left(), 2192);
    }

    /// `REQ-AUTO-270`: the edge across is found in each of the 4 cells that touch a piece's own at a corner alone.
    #[test]
    fn req_auto_270_the_edge_across_is_found_over_a_cell_s_corner() {
        let slant = 0.5_f64.sqrt();
        for (right, down) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            // The cells are 1.2 mm wide: the middles lie 0.1 mm to either side of the corner at (1.2, 1.2), both ways.
            let piece = |way: f64| {
                let at = Point::new(1.2 - 0.1 * way * right, 1.2 - 0.1 * way * down).unwrap();
                Piece { ends: [at, at], inward: (way * right * slant, way * down * slant), by: 0.0 }
            };
            let found = widths(&[vec![piece(1.0), piece(-1.0)]], &mut Budget::default().meter()).unwrap();
            assert!(found.iter().all(|width| width.is_some_and(|(deep, along)| along && (deep - 0.08_f64.sqrt()).abs() < 1e-9)), "{found:?}");
        }
    }

    /// `REQ-AUTO-270`: where an edge turns back on itself, a slit cut into the area, its point stays between its 2 sides.
    #[test]
    fn req_auto_270_the_point_of_a_slit_moves_half_as_far_as_its_sides_differ() {
        let at = |x: f64| Point::new(x, 0.0).unwrap();
        let ring =
            [Piece { ends: [at(0.0), at(4.0)], inward: (0.0, 1.0), by: 0.1 }, Piece { ends: [at(4.0), at(0.0)], inward: (0.0, -1.0), by: 0.0 }];
        assert_eq!(joined(&ring, false).iter().map(|p| (p.x(), p.y())).collect::<Vec<_>>(), [(0.0, 0.05), (4.0, 0.05), (0.0, 0.05)]);
    }

    /// `REQ-AUTO-270`: a hair that is the whole area is kept, and one beside a wider part is left out.
    #[test]
    fn req_auto_270_a_hair_is_left_out_only_beside_a_wider_part() {
        let hair: &[(f64, f64)] = &[(0.0, 0.0), (HAIR / 2.0, 0.0), (HAIR / 2.0, 12.0), (0.0, 12.0)];
        let wide: &[(f64, f64)] = &[(5.0, 0.0), (9.0, 0.0), (9.0, 12.0), (5.0, 12.0)];
        let kept =
            |rings: &[&[(f64, f64)]]| moved(&part(rings), (false, false), |_, _| Ok(0.0), &mut Budget::default().meter()).unwrap().unwrap().len();
        assert_eq!([kept(&[hair]), kept(&[wide]), kept(&[hair, wide])], [1, 1, 1]);
    }

    /// `REQ-AUTO-270`: a dot, smaller than a millimetre both ways, keeps its drawn edge wherever it lies.
    #[test]
    fn req_auto_270_a_dot_keeps_its_drawn_edge() {
        let square = |side: f64, x: f64, y: f64| part(&[&[(x, y), (x + side, y), (x + side, y + side), (x, y + side)]]);
        for (x, y) in [(0.0, 0.0), (20.0, 0.0), (0.0, 30.0), (-20.0, -30.0), (0.5, 0.5)] {
            let (dot, more) = (size(&inside(&square(0.9, x, y), 0.1)), size(&inside(&square(1.1, x, y), 0.1)));
            assert!((dot.0 - 0.9).abs() < 1e-6 && (dot.1 - 0.9).abs() < 1e-6, "({x}, {y}): {dot:?}");
            assert!((more.0 - 0.9).abs() < 1e-6 && (more.1 - 0.9).abs() < 1e-6, "({x}, {y}): {more:?}");
        }
        // One of a millimetre is no dot.
        assert!((size(&inside(&square(1.0, 0.0, 0.0), 0.1)).0 - 0.8).abs() < 1e-6);
    }

    /// `REQ-AUTO-274`: beside a shape sewn before, the corner between 2 sides that move by different ways moves hardly farther
    /// than if both moved by the farther way.
    #[test]
    fn req_auto_274_a_slight_corner_beside_a_shape_sewn_first_stays_near() {
        let (sin, cos) = stitchcraft_core::math::sin_cos(20.0_f64.to_radians());
        let at = Point::new(3.0, 4.0).unwrap();
        let sides = [Piece { ends: [at, at], inward: (0.0, 1.0), by: 0.1 }, Piece { ends: [at, at], inward: (sin, cos), by: 0.3 }];
        let far = |beside: bool| joined(&sides, beside).iter().map(|corner| corner.distance(at)).fold(0.0, f64::max);
        let half = stitchcraft_core::math::sin_cos(10.0_f64.to_radians()).1;
        assert!((far(true) - 1.05 * 0.3 / half).abs() < 1e-9, "{}", far(true));
        assert!(far(false) > 0.4, "{}", far(false));
    }

    /// `REQ-AUTO-274`: the edge of a shape sewn first lies as it would on top, a dot's where it is drawn.
    #[test]
    fn req_auto_274_a_dot_sewn_first_lies_where_it_is_drawn() {
        let lies = |wide: f64, high: f64| {
            let (x, y) = (64.0, 32.0);
            let shape = part(&[&[(x, y), (x + wide, y), (x + wide, y + high), (x, y + high)]]);
            let laid = laid(&shape, 0.1, &mut Budget::default().meter()).unwrap();
            laid.iter().map(|(_, by)| *by).fold(0.0, f64::max)
        };
        assert_eq!([lies(0.75, 0.75), lies(1.0, 0.75), lies(0.75, 3.0), lies(3.0, 3.0)].map(|by| by > 0.0), [false, true, true, true]);
        assert!((lies(3.0, 3.0) - 0.1).abs() < 1e-9);
    }

    /// `REQ-AUTO-283`: how far inside its edge a thin stroke's needle counts, by its width.
    #[test]
    fn req_auto_283_a_thin_stroke_counts_as_its_thread_lies_and_a_wide_one_and_a_sliver_dont() {
        let counts = |wide: f64| {
            let shape = part(&[&[(0.0, 0.0), (20.0, 0.0), (20.0, wide), (0.0, wide)]]);
            let laid = laid_thin(&shape, 0.1, &mut Budget::default().meter()).unwrap();
            // Along its sides, away from its ends.
            let sides: Vec<f64> = laid.iter().filter(|(at, _)| (2.0..18.0).contains(&at.x())).map(|(_, by)| (by * 1000.0).round() / 1000.0).collect();
            assert!(sides.iter().all(|by| *by == sides[0]), "{wide}: {sides:?}");
            (sides.len(), sides.first().copied())
        };
        for (wide, by) in [
            // A sliver under 0.15 mm is none, and a hairline lies on its edge.
            (0.14, None),
            (0.16, Some(0.0)),
            (0.4, Some(0.0)),
            // Its needles 0.4 mm apart.
            (0.5, Some(0.05)),
            // From 0.55 mm on it counts less: 0.1 as on top, and 0.3 where the area moves by 0.1 as if alone.
            (0.55, Some(0.075)),
            (0.6, Some(0.14)),
            (0.7, Some(0.22)),
            (0.78, Some(0.284)),
            (0.81, None),
        ] {
            assert_eq!(counts(wide), (if by.is_some() { 80 } else { 0 }, by), "{wide}");
        }
        // A dot lies where it is drawn, whatever its width says.
        let dot = part(&[&[(0.0, 0.0), (0.75, 0.0), (0.75, 0.5), (0.0, 0.5)]]);
        let laid = laid_thin(&dot, 0.1, &mut Budget::default().meter()).unwrap();
        assert!(laid.iter().any(|(_, by)| *by == 0.0), "{laid:?}");
    }
}
