//! Letters joined at their foot (`REQ-AUTO-253`, `REQ-FONT-071`, `docs/src/design/fonts.md` › Letters joined at their
//! foot): where the thread leaves one letter of a word and enters the next.
//!
//! **Why.** A machine that cuts no jump leaves the thread between 2 letters on the cloth. Where the letters come nearest
//! each other is often at half their height, and a thread there reads as a line struck through the word, or as a dash
//! across a word space. At the foot it lies on the line that the word stands on. The dot of an `i`, sewn between 2
//! letters, took a thread to it at the head and a second one down to its stem.
//!
//! **The rule.** [`join`] finds the places by which 2 letters are joined: as near the foot of both as they come within
//! [`SEWN`] of each other, or their head where that is nearer by [`HEAD`]. Letters nearer each other than [`TOUCHING`]
//! sew on where they come nearest, as before: their own thread hides it. 2 callers use it.
//!
//! - The words of a picture (`super::openings`) are told the places as the start and the end of each letter.
//! - The letters of a font file ([`ways`]) are each digitized alone in a frame, so the pipeline takes the places into the
//!   frames. It knows the marks of a letter too: a mark above its letter ([`above`]), the dot of an `i`, sews before it and
//!   is reached from the letter's foot, straight up under the rows still to come. And across a word space, too far to sew,
//!   the jump goes from foot to foot ([`across`]).
//!
//! The dot of a letter in a picture is reached the same way (`super::letter_marks`, `REQ-AUTO-256`). Its letter may be entered
//! at a serif, so its way up may turn once ([`climb`]).
//!
//! **A letter that can't end at its place** keeps the way it sews without one, and the join is dropped ([`Ways::missed`]):
//! a letter keeps no way that sews thick, so one may end at its head whatever it is told, and a thread down to the foot
//! would lie across it. [`reaches`] says whether a letter's end lies on it.

use std::collections::BTreeMap;

use stitchcraft_core::{Budget, ElementId, Exhausted, Meter, Point};

use super::AutoParams;
use super::glyphs::Framed;
use crate::common::{STOP_AFTER, TRIM_AFTER};
use crate::design::{Element, Frame};
use crate::generators::tatami::{ONWARD, ROWS_ORDER};
use crate::moves::{ON, STITCH};
use crate::normalize::near::nearest_to_point;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::{Polygon, SAME};

/// The longest thread sewn from one letter to the next, in millimetres. A longer one is a jump, which can be cut by hand. At
/// 2.5 mm a word was judged better than with threads up to 1.5 mm: a jump that short has a knot at each end and nobody cuts
/// it, so sewn it shows less.
pub(super) const SEWN: f64 = 2.5;

/// Letters nearer each other than this, in millimetres, sew on where they come nearest: rows that reach 0.2 mm past each
/// edge leave less than half a thread of cloth to see between them.
pub(super) const TOUCHING: f64 = 0.6;

/// How far apart 2 letters may be that a jump joins from foot to foot, in millimetres. Farther, the jump lies where they
/// come nearest: from 10 mm of bare thread on, a machine that cuts no jump gets a stop before it
/// (`REQ-AUTO-231`), and a foot join is often a millimetre or 2 longer.
const JUMPED: f64 = 9.9;

/// The farthest a letter's place to leave or enter by may lie from where its rows end or start, in millimetres: the
/// thread between them lies on the letter's own rows.
pub(super) const OVER: f64 = 2.0;

/// How far apart the places on 2 letters' outlines that a join may take lie, in millimetres, and those that a jump may take:
/// there are up to 20 times as many of them, and where a jump lies shows less.
const PLACES: [f64; 2] = [0.1, 0.3];

/// How much nearer the letters' head than their foot a join must lie to go there, in millimetres: the foot reads as the
/// line the word stands on.
const HEAD: f64 = 0.5;

/// What a millimetre of a join's length counts against a millimetre from the foot: how near the foot it lies shows more
/// than how long it is. Counted whole, joins went to the head of 2 letters that lie nearer there.
const LENGTH: f64 = 0.25;

/// A mark above a letter is less than this share of its height: the dot of an `i` is a fifth of it, an accent a third.
const MARK: f64 = 0.5;

/// How far beside its letter a mark may start, in millimetres, as the 2 dots over a narrow letter do.
const BESIDE: f64 = 0.5;

/// How far below its head the thread leaves a letter for its mark, in millimetres: a thread's width, so that the rows sewn
/// over the way up cover its last hole.
const UNDER: f64 = 0.4;

/// How far apart the points are at which a way over a letter is looked at, in millimetres: half a thread.
const LOOKED: f64 = 0.2;

/// How 2 letters may be joined.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Reach {
    /// The longest thread between their places, in millimetres.
    pub(super) longest: f64,
    /// Letters nearer each other than this get no places.
    pub(super) touching: f64,
}

/// Whether `element`'s shape has `auto_join_letters` on.
pub(super) fn on(element: &Element) -> bool {
    AutoParams::from_set(&element.params).is_ok_and(|read| read.params.auto_join_letters)
}

/// The least and the greatest `level` of the outlines of `parts`: the head and the foot of a letter.
fn ends(parts: &[&Polygon], level: &dyn Fn(Point) -> f64) -> (f64, f64) {
    let levels = parts.iter().flat_map(|part| part.outline.iter().map(|&p| level(p)));
    levels.fold((f64::INFINITY, f64::NEG_INFINITY), |(head, foot), at| (head.min(at), foot.max(at)))
}

/// What a search for the places of a join found.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Met {
    /// No 2 places of the letters lie near enough to each other.
    Apart,
    /// 2 places lie nearer each other than a join between them asks.
    Touching,
    /// The places that cost least.
    At([Point; 2]),
}

/// Where the thread leaves the letter `a` and where it enters `b`: places no farther apart than `reach` allows, as near the
/// foot of both as they come so near each other, or their head. `None` where they never do. `level` is how low a point
/// lies. A unit of `meter` for each place and each pair
/// that is looked at.
pub(super) fn join(
    a: &[&Polygon],
    b: &[&Polygon],
    reach: Reach,
    level: &dyn Fn(Point) -> f64,
    meter: &mut Meter,
) -> Result<Option<[Point; 2]>, Exhausted> {
    Ok(if let Met::At(places) = met(a, b, reach, level, meter)? { Some(places) } else { None })
}

/// [`join`], or where the letters lie too far apart for that the places of a jump ([`across`]).
pub(super) fn join_or_jump(
    a: &[&Polygon],
    b: &[&Polygon],
    reach: Reach,
    level: &dyn Fn(Point) -> f64,
    meter: &mut Meter,
) -> Result<Option<[Point; 2]>, Exhausted> {
    match met(a, b, reach, level, meter)? {
        Met::At(places) => Ok(Some(places)),
        Met::Touching => Ok(None),
        Met::Apart => across(a, b, level, meter),
    }
}

/// [`join`], which also says why there are no places.
fn met(a: &[&Polygon], b: &[&Polygon], reach: Reach, level: &dyn Fn(Point) -> f64, meter: &mut Meter) -> Result<Met, Exhausted> {
    let ((head_a, foot_a), (head_b, foot_b)) = (ends(a, level), ends(b, level));
    let (head, foot) = (head_a.max(head_b), foot_a.min(foot_b));
    let off = |p: Point| [(level(p) - foot).abs(), (level(p) - head).abs()];
    nearest_pair((a, b), reach, PLACES[0], &off, meter)
}

/// Where a jump leaves the letter `a` and where it reaches `b`, too far apart to be sewn on: from foot to foot, less than
/// [`JUMPED`] apart. `None` where they lie farther apart. `level` and `meter` as for [`join`].
fn across(a: &[&Polygon], b: &[&Polygon], level: &dyn Fn(Point) -> f64, meter: &mut Meter) -> Result<Option<[Point; 2]>, Exhausted> {
    let foot = ends(a, level).1.min(ends(b, level).1);
    // Never at the head.
    let off = |p: Point| [(level(p) - foot).abs(), f64::INFINITY];
    let found = nearest_pair((a, b), Reach { longest: JUMPED, touching: 0.0 }, PLACES[1], &off, meter)?;
    Ok(if let Met::At(places) = found { Some(places) } else { None })
}

/// A place on a letter's outline, and how far it lies from the 2 letters' foot and from their head.
type Place = (Point, [f64; 2]);

/// The places on one side of a letter's outline, with their bounds and the least of their distances from the foot and from the
/// head.
struct Side {
    places: Vec<Place>,
    bounds: Envelope,
    off: [f64; 2],
}

/// What 2 places that lie `a` and `b` from the letters' foot and head cost, but for the length between them: at the foot, or
/// at the head where that is nearer by [`HEAD`].
fn away([foot_a, head_a]: [f64; 2], [foot_b, head_b]: [f64; 2]) -> f64 {
    (foot_a + foot_b).min(head_a + head_b + HEAD)
}

/// The pair of places on the outlines of the 2 letters, `step` apart, that costs least: a [`LENGTH`]th of their distance and how
/// far they lie from the foot or the head ([`away`]), by what `off` says of each. None lies farther apart than `reach`
/// allows. Of pairs that cost the same it is the first, by the sides in the order of the outlines.
///
/// Whole sides are compared first, a unit of `meter` for each 2, since 2 letters have tens of thousands of pairs of places: sides
/// that lie too far apart, or whose nearest places would cost more than the best pair so far, have no better one.
fn nearest_pair(
    (a, b): (&[&Polygon], &[&Polygon]),
    Reach { longest, touching }: Reach,
    step: f64,
    off: &dyn Fn(Point) -> [f64; 2],
    meter: &mut Meter,
) -> Result<Met, Exhausted> {
    let (from, to) = (outside(a, b, longest, step, off, meter)?, outside(b, a, longest, step, off, meter)?);
    let mut best = Met::Apart;
    let mut least = f64::INFINITY;
    // Whether places no nearer than the root of `square` that lie `away` from the foot or the head can be left out.
    let worse = |square: f64, away: f64, least: f64| square > longest * longest || (square >= touching * touching && away >= least);
    for one in &from {
        meter.charge(u64::try_from(to.len()).unwrap_or(u64::MAX))?;
        for other in &to {
            if worse(apart(&one.bounds, &other.bounds), away(one.off, other.off), least) {
                continue;
            }
            meter.charge(u64::try_from(one.places.len().saturating_mul(other.places.len())).unwrap_or(u64::MAX))?;
            for (p, off_p) in &one.places {
                for (q, off_q) in &other.places {
                    let off = away(*off_p, *off_q);
                    if worse(square(q.x() - p.x(), q.y() - p.y()), off, least) {
                        continue;
                    }
                    let length = p.distance(*q);
                    if length < touching {
                        return Ok(Met::Touching);
                    }
                    let costs = LENGTH * length + off;
                    if costs < least {
                        (least, best) = (costs, Met::At([*p, *q]));
                    }
                }
            }
        }
    }
    Ok(best)
}

/// The square of the distance between 2 bounds.
fn apart(a: &Envelope, b: &Envelope) -> f64 {
    let x = (b.min_x - a.max_x).max(a.min_x - b.max_x).max(0.0);
    let y = (b.min_y - a.max_y).max(a.min_y - b.max_y).max(0.0);
    square(x, y)
}

/// The square of how far `x` along one axis and `y` along the other lead.
fn square(x: f64, y: f64) -> f64 {
    x * x + y * y
}

/// Places `step` apart on the outlines of `letter` that lie within `longest` of the bounds of `other`, by the sides they lie on;
/// `off` says how far each lies from the foot and from the head.
fn outside(
    letter: &[&Polygon],
    other: &[&Polygon],
    longest: f64,
    step: f64,
    off: &dyn Fn(Point) -> [f64; 2],
    meter: &mut Meter,
) -> Result<Vec<Side>, Exhausted> {
    let bounds: Vec<Envelope> = other.iter().map(|part| Envelope::of(&part.outline)).collect();
    let mut found = Vec::new();
    for side in letter.iter().flat_map(|part| part.outline.windows(2)) {
        let [a, b] = side else { continue };
        let mut on_side: Vec<Place> = Vec::new();
        for middle in places(a.distance(*b), step) {
            meter.charge(1)?;
            let p = a.lerp(*b, middle);
            if bounds.iter().any(|bounds| near(&Envelope::of(&[p]), bounds, longest)) {
                on_side.push((p, off(p)));
            }
        }
        if !on_side.is_empty() {
            let least = on_side.iter().fold([f64::INFINITY; 2], |[foot, head], (_, off)| [foot.min(off[0]), head.min(off[1])]);
            let points: Vec<Point> = on_side.iter().map(|(p, _)| *p).collect();
            found.push(Side { bounds: Envelope::of(&points), off: least, places: on_side });
        }
    }
    Ok(found)
}

/// Whether `a` and `b` lie no farther apart than `by` along x and along y.
pub(super) fn near(a: &Envelope, b: &Envelope, by: f64) -> bool {
    a.min_x - by <= b.max_x && b.min_x <= a.max_x + by && a.min_y - by <= b.max_y && b.min_y <= a.max_y + by
}

/// The middles, as shares of its length, of the fewest equal pieces no longer than `step` that a side `length` long falls
/// into; none for a side of no length.
pub(super) fn places(length: f64, step: f64) -> impl Iterator<Item = f64> {
    let pieces = (length / step).ceil();
    std::iter::successors(Some(0.5), |k| Some(k + 1.0)).take_while(move |k| *k < pieces).map(move |k| k / pieces)
}

/// Whether the straight way between `ends` lies on a letter of the parts `area`: every point of it, [`LOOKED`] apart, in it
/// or within [`ON`] of its outline. A unit of `meter` for each side of the outline at each point.
fn on_it(area: &[Polygon], [from, to]: [Point; 2], meter: &mut Meter) -> Result<bool, Exhausted> {
    let rings: Vec<&[Point]> = area.iter().flat_map(Polygon::rings).collect();
    let sides = rings.iter().map(|ring| ring.len()).sum::<usize>();
    for share in places(from.distance(to), LOOKED) {
        meter.charge(u64::try_from(sides).unwrap_or(u64::MAX))?;
        let at = from.lerp(to, share);
        if !area.iter().any(|part| part.covers(at)) && nearest_to_point(&rings, at, meter)?.is_none_or(|(_, away)| away > ON) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether a letter of the parts `area`, whose stitches end or start at `end`, is joined by its place `place`: no farther
/// than [`OVER`] away, and the way between them on the letter. With `meter`'s work, and not when that runs out.
pub(crate) fn reaches(area: &[Polygon], end: Point, place: Point, meter: &mut Meter) -> bool {
    end.distance(place) <= OVER && on_it(area, [end, place], meter).unwrap_or(false)
}

/// How the thread comes from one letter of a text into the next.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lead {
    /// The piece it comes from.
    before: ElementId,
    /// Where it leaves the letter before and where it enters this one.
    places: [Point; 2],
    /// For a letter entered to reach its mark: the places on the letter that the way up turns at, the last at its head.
    up: Vec<Point>,
    /// Whether the places lie too far apart to sew: the thread jumps.
    jumped: bool,
}

impl Lead {
    /// The needle points from the place it enters by up to its mark's side of the letter, both among them: stitches of a
    /// run's length at most.
    fn climb(&self) -> Vec<Point> {
        let mut way = vec![self.places[1]];
        for &up in &self.up {
            let from = way.last().copied().unwrap_or(up);
            let stitches = (from.distance(up) / STITCH.get()).ceil().max(1.0);
            way.extend(std::iter::successors(Some(1.0), |k| Some(k + 1.0)).take_while(|k| *k <= stitches).map(|k| from.lerp(up, k / stitches)));
        }
        way
    }
}

/// How the letters of a design's texts are joined ([`ways`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Ways {
    /// The places of the design's elements in the order they sew, where a mark moves before its letter; empty where none does.
    pub(crate) order: Vec<usize>,
    /// How the thread comes into a piece, by its id.
    leads: BTreeMap<ElementId, Lead>,
    /// The piece that the thread goes on into, by the id of the one it leaves.
    after: BTreeMap<ElementId, ElementId>,
}

impl Ways {
    /// Where the piece `id` is told to start and to end.
    pub(crate) fn told(&self, id: &ElementId) -> [Option<Point>; 2] {
        let start = self.leads.get(id).filter(|lead| lead.up.is_empty()).map(|lead| lead.places[1]);
        [start, self.after.get(id).and_then(|next| self.leads.get(next)).map(|lead| lead.places[0])]
    }

    /// Leads the thread from the piece `from` to the mark `mark` of `letter`, onto that letter as `reach` allows and up it, where
    /// the way lies on it. Both searches have `budget`'s work.
    pub(super) fn lead(&mut self, from: &Piece<'_>, mark: &Piece<'_>, letter: &Piece<'_>, reach: Reach, budget: &Budget) {
        if let Some((places, jumped)) = joined(from, letter, reach, budget)
            && let Some(up) = climb(letter, mark, places[1], true, budget)
        {
            self.leads.insert(mark.element.id.clone(), Lead { before: from.element.id.clone(), places, up, jumped });
            self.after.insert(from.element.id.clone(), mark.element.id.clone());
        }
    }

    /// These ways with those of `other`, of other pieces.
    pub(crate) fn with(mut self, other: Ways) -> Ways {
        self.leads.extend(other.leads);
        self.after.extend(other.after);
        self
    }

    /// Drops the join out of the piece `id`, which doesn't end at its place.
    pub(crate) fn missed(&mut self, id: &ElementId) {
        if let Some(next) = self.after.remove(id) {
            self.leads.remove(&next);
        }
    }

    /// Drops the join into the piece `id`, which doesn't start at its place.
    pub(crate) fn unmet(&mut self, id: &ElementId) {
        self.leads.remove(id);
    }

    /// The needle points of the thread sewn from the piece `before` on into `id`, where they are joined so.
    pub(crate) fn sewn(&self, [before, id]: [&ElementId; 2]) -> Option<Vec<Point>> {
        let lead = self.leads.get(id).filter(|lead| !lead.jumped && lead.before == *before)?;
        Some(std::iter::once(lead.places[0]).chain(lead.climb()).collect())
    }

    /// The needle points from where a jump from the piece `before` lands on the letter of the mark `id` up to the mark; none
    /// where the jump goes to the piece itself.
    pub(crate) fn climbed(&self, [before, id]: [&ElementId; 2]) -> Vec<Point> {
        let lead = self.leads.get(id).filter(|lead| lead.jumped && !lead.up.is_empty() && lead.before == *before);
        lead.map_or(Vec::new(), |lead| lead.climb())
    }
}

/// A piece of a letter sewn as rows: its element's place, its letter's frame, the parts of its area in the design, and its
/// bounds in the frame.
pub(super) struct Piece<'a> {
    pub(super) at: usize,
    pub(super) element: &'a Element,
    pub(super) frame: &'a Frame,
    pub(super) area: Vec<Polygon>,
    pub(super) bounds: Envelope,
}

/// Whether the piece with the bounds `mark` is a mark above the one with the bounds `letter`, in their frame.
pub(super) fn above(mark: &Envelope, letter: &Envelope) -> bool {
    mark.max_y <= letter.min_y + SAME
        && mark.max_y - mark.min_y < MARK * (letter.max_y - letter.min_y)
        && mark.max_x > letter.min_x - BESIDE
        && mark.min_x < letter.max_x + BESIDE
}

/// How the letters of the texts among `elements`, in the order they sew and placed by `framed`, are joined: those whose
/// shapes have `auto_join_letters` on, of pieces sewn as rows onward (`REQ-FONT-070`) alone. `area` gives the parts of a
/// piece in the design. Each pair of letters has `budget`'s work, and one that needs more isn't joined.
pub(crate) fn ways(elements: &[Element], framed: &Framed, area: &dyn Fn(&Element) -> Vec<Polygon>, budget: &Budget) -> Ways {
    let mut found = Ways::default();
    let mut order: Vec<usize> = (0..elements.len()).collect();
    // The last piece of the letter before, unless something else sews between.
    let mut before: Option<Piece<'_>> = None;
    let frame_of = |element: &Element| framed.placings.get(&element.id).map(|placing| &placing.frame);
    let mut at = 0;
    while let Some(first) = elements.get(at) {
        let frame = frame_of(first);
        let count = elements.get(at..).unwrap_or_default().iter().take_while(|element| frame.is_some() && frame_of(element) == frame).count();
        let letter = elements.get(at..at + count).unwrap_or_default();
        let pieces: Option<Vec<Piece<'_>>> = letter.iter().enumerate().map(|(k, element)| piece(at + k, element, framed, area)).collect();
        let Some(mut pieces) = pieces.filter(|pieces| !pieces.is_empty()) else {
            before = None;
            at += count.max(1);
            continue;
        };
        let marked = marks_first(&mut pieces);
        for (slot, piece) in order.iter_mut().skip(at).zip(&pieces) {
            *slot = piece.at;
        }
        if let (Some(from), Some(first)) = (&before, pieces.first()) {
            let into = if marked { pieces.last().unwrap_or(first) } else { first };
            if let Some((places, jumped)) = joined(from, into, Reach { longest: SEWN, touching: TOUCHING }, budget)
                && let Some(up) = if marked { climb(into, first, places[1], false, budget) } else { Some(Vec::new()) }
            {
                found.leads.insert(first.element.id.clone(), Lead { before: from.element.id.clone(), places, up, jumped });
                found.after.insert(from.element.id.clone(), first.element.id.clone());
            }
        }
        before = pieces.pop().filter(|piece| !cut_after(piece.element));
        at += count;
    }
    if order.iter().enumerate().any(|(slot, at)| slot != *at) {
        found.order = order;
    }
    found
}

/// The piece that `element` at the place `at` is, when it is one of a letter that [`ways`] joins.
fn piece<'a>(at: usize, element: &'a Element, framed: &'a Framed, area: &dyn Fn(&Element) -> Vec<Polygon>) -> Option<Piece<'a>> {
    let placing = framed.placings.get(&element.id)?;
    if placing.local.params.get(ROWS_ORDER) != Some(ONWARD) || !on(&placing.local) {
        return None;
    }
    let area = Some(area(element)).filter(|parts| !parts.is_empty())?;
    let outline: Vec<Point> = area.iter().flat_map(|part| part.outline.iter().map(|&p| placing.frame.local(p))).collect();
    Some(Piece { at, element, frame: &placing.frame, area, bounds: Envelope::of(&outline) })
}

/// Whether a trim or a stop follows `element`.
pub(super) fn cut_after(element: &Element) -> bool {
    [TRIM_AFTER, STOP_AFTER].iter().any(|key| element.params.get(key) == Some("true"))
}

/// Puts the marks above a letter of `pieces` before it, where all but its largest are marks above that: whether they are. A letter
/// with a trim or a stop after a piece of it keeps its order, since that comes after its last.
fn marks_first(pieces: &mut Vec<Piece<'_>>) -> bool {
    let size = |piece: &Piece<'_>| (piece.bounds.max_x - piece.bounds.min_x) * (piece.bounds.max_y - piece.bounds.min_y);
    let Some(largest) = pieces.iter().enumerate().max_by(|a, b| size(a.1).total_cmp(&size(b.1))).map(|(k, _)| k) else { return false };
    let Some(bounds) = pieces.get(largest).map(|piece| piece.bounds) else { return false };
    let marks =
        pieces.len() > 1 && pieces.iter().enumerate().all(|(k, piece)| (k == largest || above(&piece.bounds, &bounds)) && !cut_after(piece.element));
    if marks {
        let letter = pieces.remove(largest);
        pieces.push(letter);
    }
    marks
}

/// The places by which the letters of the pieces `from` and `into` are joined, and whether by a jump. `None` for pieces in 2
/// threads, too near or too far apart, or that need more work than `budget` gives.
fn joined(from: &Piece<'_>, into: &Piece<'_>, reach: Reach, budget: &Budget) -> Option<([Point; 2], bool)> {
    if from.element.thread.color != into.element.thread.color {
        return None;
    }
    let (a, b): (Vec<&Polygon>, Vec<&Polygon>) = (from.area.iter().collect(), into.area.iter().collect());
    let level = |p: Point| from.frame.local(p).y();
    let meter = &mut budget.meter();
    match met(&a, &b, reach, &level, meter).ok()? {
        Met::At(places) => Some((places, false)),
        // Nearer than `TOUCHING` they stay as they are.
        Met::Touching => None,
        Met::Apart => across(&a, &b, &level, meter).ok()?.map(|places| (places, true)),
    }
}

/// The places on `letter` that the way from `enters` up to its mark `mark` turns at, the last at the letter's head, [`UNDER`]
/// below the outline, from where the thread goes over to the mark. The way is straight, or, with `turning`, turns once where
/// that alone keeps it on the letter. `None` where no such way lies on it.
fn climb(letter: &Piece<'_>, mark: &Piece<'_>, enters: Point, turning: bool, budget: &Budget) -> Option<Vec<Point>> {
    let middle = (mark.bounds.min_x + mark.bounds.max_x) / 2.0;
    // Nearest the mark's foot, and under its middle rather than at a corner.
    let away = |p: Point| {
        let p = letter.frame.local(p);
        (p.x() - middle).abs() / 2.0 + (p.y() - mark.bounds.max_y).abs()
    };
    let sides = letter.area.iter().flat_map(|part| part.outline.windows(2));
    let outline = sides.filter_map(|side| if let [a, b] = side { Some((*a, *b)) } else { None });
    let points = outline.flat_map(|(a, b)| places(a.distance(b), PLACES[1]).map(move |share| a.lerp(b, share)));
    let tip = points.min_by(|p, q| away(*p).total_cmp(&away(*q)))?;
    let length = tip.distance(enters);
    if length <= UNDER {
        return None;
    }
    let up = tip.lerp(enters, UNDER / length);
    let meter = &mut budget.meter();
    if on_it(&letter.area, [enters, up], meter).ok()? {
        return Some(vec![up]);
    }
    if !turning {
        return None;
    }
    // In at a serif or the corner of a slanted stroke: along the foot first, to the nearest place from where the way up lies on the
    // letter.
    let [foot, head] = [enters, up].map(|p| letter.frame.local(p).y());
    let level = foot + UNDER.copysign(head - foot);
    let wide = letter.bounds.max_x - letter.bounds.min_x;
    let mut knees = Vec::new();
    for share in places(wide, LOOKED) {
        let Ok(knee) = Point::new(letter.bounds.min_x + share * wide, level).map(|p| letter.frame.place(p)) else { continue };
        if on_it(&letter.area, [enters, knee], meter).ok()? && on_it(&letter.area, [knee, up], meter).ok()? {
            knees.push(knee);
        }
    }
    let nearest = |a: &Point, b: &Point| enters.distance(*a).total_cmp(&enters.distance(*b));
    knees.into_iter().min_by(nearest).map(|knee| vec![knee, up])
}

#[cfg(test)]
impl Ways {
    /// The ways in which the thread goes from the piece `before` on into `id` by `places`, sewn.
    pub(crate) fn between([before, id]: [&ElementId; 2], places: [Point; 2]) -> Ways {
        let lead = Lead { before: before.clone(), places, up: Vec::new(), jumped: false };
        Ways { order: Vec::new(), leads: [(id.clone(), lead)].into(), after: [(before.clone(), id.clone())].into() }
    }
}

#[cfg(test)]
mod tests;
