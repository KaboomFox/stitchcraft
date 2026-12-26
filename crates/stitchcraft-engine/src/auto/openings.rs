//! The openings of small letters (`REQ-AUTO-249`, `docs/src/design/image-to-embroidery.md` › The openings of small letters):
//! the letters of a word sewn as rows turn their rows upright where that keeps more of their openings.
//!
//! **Why.** A row's thread lies half its width past the needle point at its end, and the pull compensation takes the
//! end 0.2 mm past the edge. So 2 rows that end across an opening from each other close it when it is under about a
//! millimetre: the hole of an `e`, the slots of an `E`, the gap to the next letter. Beside an opening that runs along
//! the rows the thread lies as drawn. The strokes of small letters stand upright more often than they lie, so level
//! rows end on most of the gaps, inside the letters and between them, and a small word sewed as a blob.
//!
//! **The rule** ([`opened`]). For each word the ends of level rows and of upright ones that lie on a narrow opening are
//! counted ([`narrow_ends`]). Where level rows have more of them, the letters of the word turn together: a word whose
//! letters sew some one way and some the other looks uneven. A turned letter
//!
//! - sews its rows upright, in sections (`generators::tatami::sew::sections`): the route over upright rows crosses rows
//!   already sewn, which made a turned letter thicker than a level one;
//! - leaves [`LEFT`] of cloth in the openings its rows still end on (`open_gaps_mm`, `REQ-FILL-TAT-026`);
//! - goes on to the next letter at the foot of both, or at their head ([`join`]), sewn on as [`led`] says: a thread that
//!   crosses at half their height looks like a line struck through the word.
//!
//! Any other word sews as before. What lies round a letter is known only once the shapes are in their order and cut to
//! what they sew, so this comes last. A font file's glyphs are left alone: each is digitized by itself, and the letters
//! of one word would turn one by one.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, ElementId, Exhausted, Meter, Point};
use stitchcraft_params::{Family, StitchType};
use stitchcraft_plan::Rgb;

use super::{AutoParams, rows};
use crate::design::{Element, Shape};
use crate::generators::tatami::rows::{Grid, rows as laid};
use crate::generators::tatami::{ANGLE, CLEAR_ROW_ENDS, FILL_UNDERLAY, IN_SECTIONS, OPEN_GAPS, ROWS_ORDER};
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::{self, Polygon, SAME};

/// An opening narrower than this along the rows, in millimetres, is narrow: rows that reach 0.2 mm past the edge on each
/// side of it leave less than half a thread of cloth to see.
const NARROW: f64 = 1.0;

/// How many more of a word's level rows' ends than of its upright ones', as a share of all the level ones, lie on narrow
/// openings before it turns. Below it both ways read alike, and the word keeps the rows it has.
const MORE: f64 = 0.05;

/// The cloth a turned letter's rows leave in an opening, in millimetres (`open_gaps_mm`): half a thread, which still shows
/// as a line between 2 threads.
const LEFT: &str = "0.2";

/// The angle of a turned letter's rows, in degrees.
const UPRIGHT: &str = "90";

/// The rows that a word's openings are looked at along, in millimetres apart: a fill's own spacing.
const LOOKED: f64 = 0.25;

/// The widest strokes on average, in millimetres, of a letter that the rules fill whole for its uneven strokes and that
/// turns with its word: about what a satin column would sew. A wider shape is no letter of a small word.
const WIDEST: f64 = 3.0;

/// A piece more than this many times as wide as it is high is a rule under a word or a long dash. It lies along level
/// rows, and upright ones as short as it is thick would sew it half as thick again.
const LEVEL: f64 = 4.0;

/// Pieces of a word are at most this many times as large as each other: a full stop beside an `m` is no smaller.
const ALIKE: f64 = 2.5;

/// A word has at least this many pieces. One or 2 alone are a dot, a mark or a scrap of a photo far more often than
/// a word to read.
const LETTERS: usize = 3;

/// How much of the edges of a word's letters lies on one colour or on bare cloth, at the least. The pieces of a flat
/// photo lie between several shapes, and turned they would change what is no word. Measured on 109 logos, their JPEG
/// files and 48 flat photos: of the words of 4 pieces or more, 71 of 80 on photos lie on one ground along less than
/// half of their edge, and none of 270 on logos does. A JPEG file's soft edges draw scraps of other colours beside the
/// letters, which take a tenth of a word's edge or more on every fifth of them.
const ALONE: f64 = 0.8;

/// How far apart a letter's edge is looked at, and how far beside it, for what it lies on, in millimetres.
const EDGE: (f64, f64) = (0.5, 0.15);

/// The longest thread led from one letter to the next, in millimetres. A longer one is a jump, with a knot at each end.
/// Letters set wide stand a millimetre and a bit apart, and jumps that short are cut by nobody: sewn at the foot they
/// show less than lying at half the letters' height.
const JOINED: f64 = 1.5;

/// The farthest a letter's place to leave or enter by may lie from where its rows end or start, in millimetres: the
/// thread between them lies on the letter's own rows.
const OVER: f64 = 2.0;

/// How far apart the places on 2 letters' outlines that a join may take lie, in millimetres.
const PLACES: f64 = 0.1;

/// How much nearer the letters' head than their foot a join must lie to go there, in millimetres: the foot reads as the
/// line the word stands on.
const HEAD: f64 = 0.5;

/// What a millimetre of a join's length counts against a millimetre from the foot: how near the foot it lies shows more
/// than how long it is.
const LENGTH: f64 = 0.25;

/// A fill's part, with its element's place in the order they sew, its thread's colour and its bounds.
struct Part {
    at: usize,
    colour: Rgb,
    bounds: Envelope,
    area: Polygon,
}

/// Turns the letters among `elements`, in the order they sew, that digitizing `made`, a word at a time, as the module's
/// docs say. The pieces of the base layer, `base`, are no letters and no ground. Finding the words has `budget`'s work,
/// and so has each word. What needs more keeps its rows.
pub(super) fn opened(elements: &mut [Element], made: &BTreeSet<ElementId>, base: &[ElementId], budget: &Budget) {
    let candidate = |element: &Element| made.contains(&element.id) && !base.contains(&element.id) && asks(element);
    // The fills' areas are only made for a design with a letter.
    if !elements.iter().any(candidate) {
        return;
    }
    let mut parts: Vec<Part> = Vec::new();
    for (at, element) in elements.iter().enumerate().filter(|(_, element)| !base.contains(&element.id)) {
        let Shape::Fill { path, rule, .. } = &element.shape else { continue };
        let areas = region::build_clipped(path, *rule, &element.clips, &mut budget.meter()).map_or(Vec::new(), |built| built.region.parts);
        parts.extend(areas.into_iter().map(|area| Part { at, colour: element.thread.color, bounds: Envelope::of(&area.outline), area }));
    }
    let letters: Vec<&Part> = parts
        .chunk_by(|a, b| a.at == b.at)
        .filter(|own| own.first().and_then(|part| elements.get(part.at)).is_some_and(|element| candidate(element) && letter(element, own)))
        .flatten()
        .collect();
    let Ok(words) = words(&letters, &mut budget.meter()) else { return };
    // The word of each letter that turns, by its element's place.
    let mut turned: BTreeMap<usize, usize> = BTreeMap::new();
    for (number, word) in words.iter().enumerate() {
        if turns(word, &parts, &mut budget.meter()).unwrap_or(false) {
            turned.extend(word.iter().map(|part| (part.at, number)));
        }
    }
    for &at in turned.keys() {
        if let Some(element) = elements.get_mut(at) {
            element.params.set(ANGLE, UPRIGHT);
            element.params.set(ROWS_ORDER, IN_SECTIONS);
            element.params.set(OPEN_GAPS, LEFT);
        }
    }
    for (&at, word) in &turned {
        if turned.get(&(at + 1)) != Some(word) {
            continue;
        }
        let of = |at: usize| letters.iter().filter(move |part| part.at == at).copied().collect::<Vec<_>>();
        let Some([from, to]) = join(&of(at), &of(at + 1), &mut budget.meter()).ok().flatten() else { continue };
        if let Some([before, after]) = elements.get_mut(at..at + 2)
            && before.hints.end.is_none()
            && after.hints.start.is_none()
        {
            (before.hints.end, after.hints.start) = (Some(from), Some(to));
        }
    }
}

/// Whether `element` may be a letter that turns: a tatami fill whose shape sews its narrow parts as rows and has
/// `auto_open_letters` on, at the angle every fill has by default. A person who sets another angle wants that one.
fn asks(element: &Element) -> bool {
    matches!(element.shape, Shape::Fill { .. })
        && element.params.get(ANGLE).is_none()
        && element.params.get(Family::Fill.method_param()).is_none_or(|method| method == StitchType::TatamiFill.id())
        && AutoParams::from_set(&element.params).is_ok_and(|read| read.params.auto_open_letters && rows::on(&read.params))
}

/// Whether `element` with the parts `own` is a letter: a piece sewn as rows, or one whose every part is no wider on
/// average than [`WIDEST`], and no rule ([`LEVEL`]).
fn letter(element: &Element, own: &[Part]) -> bool {
    let piece = element.params.get(CLEAR_ROW_ENDS) == Some("true") && element.params.get(FILL_UNDERLAY) == Some("false");
    let long = |Envelope { min_x, min_y, max_x, max_y }: &Envelope| max_x - min_x > LEVEL * (max_y - min_y);
    (piece || own.iter().all(|part| mean_width(&part.area) <= WIDEST)) && !own.iter().all(|part| long(&part.bounds))
}

/// The mean width of the strokes of `part`, in millimetres: twice its area over the length of its edges.
fn mean_width(part: &Polygon) -> f64 {
    let edges: f64 = part.rings().flat_map(|ring| ring.windows(2)).map(|side| if let [a, b] = side { a.distance(*b) } else { 0.0 }).sum();
    2.0 * part.area() / edges.max(SAME)
}

/// `letters` in words: those of one thread near each other, a line or several lines of them. A unit of `meter` for each
/// pair compared.
fn words<'p>(letters: &[&'p Part], meter: &mut Meter) -> Result<Vec<Vec<&'p Part>>, Exhausted> {
    let mut left: Vec<&Part> = letters.to_vec();
    let mut words = Vec::new();
    while let Some(first) = left.pop() {
        let mut word = vec![first];
        let mut looked = 0;
        while let Some(&here) = word.get(looked) {
            looked += 1;
            meter.charge(u64::try_from(left.len()).unwrap_or(u64::MAX))?;
            word.extend(left.extract_if(.., |other| other.at == here.at || (other.colour == here.colour && together(&here.bounds, &other.bounds))));
        }
        words.push(word);
    }
    Ok(words)
}

/// Whether 2 pieces stand together as the letters of a word or the lines of a text do: at most [`ALIKE`] times as large
/// as each other, and no farther apart than the larger is large.
fn together(a: &Envelope, b: &Envelope) -> bool {
    let size = |e: &Envelope| (e.max_x - e.min_x).max(e.max_y - e.min_y);
    let (small, large) = (size(a).min(size(b)), size(a).max(size(b)));
    large <= ALIKE * small && near(a, b, large)
}

/// Whether `a` and `b` lie no farther apart than `by` along x and along y.
fn near(a: &Envelope, b: &Envelope, by: f64) -> bool {
    a.min_x - by <= b.max_x && b.min_x <= a.max_x + by && a.min_y - by <= b.max_y && b.min_y <= a.max_y + by
}

/// Whether the rows of `word`, letters that lie among `parts`, turn upright: level ones end on narrow openings more
/// often, by [`MORE`], and the word, of [`LETTERS`] or more, stands on one colour.
fn turns(word: &[&Part], parts: &[Part], meter: &mut Meter) -> Result<bool, Exhausted> {
    if word.len() < LETTERS {
        return Ok(false);
    }
    let ([level, all], [upright, _]) = (narrow_ends(word, false, meter)?, narrow_ends(word, true, meter)?);
    if level - upright <= MORE * all {
        return Ok(false);
    }
    alone(word, parts, meter)
}

/// How many ends of the level rows, or of the `upright` ones, across the letters of `word` lie on an opening narrower than [`NARROW`], inside a
/// letter or between 2, and how many ends there are.
fn narrow_ends(word: &[&Part], upright: bool, meter: &mut Meter) -> Result<[f64; 2], Exhausted> {
    // Upright rows run up, against y.
    let (angle, along): (f64, fn(Point) -> f64) = if upright { (90.0, |p| -p.y()) } else { (0.0, |p| p.x()) };
    let mut found: Vec<(f64, f64, f64)> = Vec::new();
    for part in word {
        for row in laid(&part.area, &Grid { angle, spacing: LOOKED, end_spacing: None }, meter)? {
            found.extend(row.segments.iter().map(|segment| (row.across, along(segment.start), along(segment.end))));
        }
    }
    // Fills share their rows, so the letters' segments of one row follow each other.
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let narrow = |pair: &[(f64, f64, f64)]| matches!(pair, [a, b] if b.0 - a.0 < SAME && b.1 - a.2 > SAME && b.1 - a.2 < NARROW);
    let count = |n: usize| 2.0 * u32::try_from(n).map_or(f64::INFINITY, f64::from);
    Ok([count(found.windows(2).filter(|pair| narrow(pair)).count()), count(found.len())])
}

/// Whether the letters of `word` lie on one colour, or on bare cloth, along [`ALONE`] of the edges that no shape in
/// their own thread meets: at places [`EDGE`] apart, what lies on top just outside a letter among `parts`. A unit of
/// `meter` for each side that a place is compared with.
fn alone(word: &[&Part], parts: &[Part], meter: &mut Meter) -> Result<bool, Exhausted> {
    let (step, out) = EDGE;
    let mut on: BTreeMap<Option<Rgb>, u32> = BTreeMap::new();
    for letter in word {
        let round: Vec<&Part> = parts.iter().filter(|part| near(&part.bounds, &letter.bounds, out)).collect();
        for side in letter.area.rings().flat_map(|ring| ring.windows(2)) {
            let [a, b] = side else { continue };
            for middle in places(a.distance(*b), step) {
                for beside in beside(*a, *b, middle, out).into_iter().flatten() {
                    if covers(letter, beside, meter)? {
                        continue;
                    }
                    let mut top = None;
                    for part in round.iter().rev() {
                        if covers(part, beside, meter)? {
                            top = Some(part.colour);
                            break;
                        }
                    }
                    if top != Some(letter.colour) {
                        *on.entry(top).or_default() += 1;
                    }
                }
            }
        }
    }
    let (most, all) = (on.values().max().copied().unwrap_or(0), on.values().sum::<u32>());
    Ok(f64::from(most) >= ALONE * f64::from(all))
}

/// The 2 places `out` to each side of the side from `a` to `b`, at the share `middle` of its length.
fn beside(a: Point, b: Point, middle: f64, out: f64) -> [Option<Point>; 2] {
    let (at, by) = (a.lerp(b, middle), out / a.distance(b));
    let (x, y) = ((b.y() - a.y()) * by, (a.x() - b.x()) * by);
    [Point::new(at.x() + x, at.y() + y).ok(), Point::new(at.x() - x, at.y() - y).ok()]
}

/// Whether `part` covers `p`, at a unit of `meter` for each of its sides when `p` lies in its bounds.
fn covers(part: &Part, p: Point, meter: &mut Meter) -> Result<bool, Exhausted> {
    if !part.bounds.holds(p) {
        return Ok(false);
    }
    meter.charge(u64::try_from(part.area.rings().map(<[_]>::len).sum::<usize>()).unwrap_or(u64::MAX))?;
    Ok(part.area.covers(p))
}

/// The middles, as shares of its length, of the fewest equal pieces no longer than `step` that a side `length` long falls
/// into; none for a side of no length.
fn places(length: f64, step: f64) -> impl Iterator<Item = f64> {
    let pieces = (length / step).ceil();
    std::iter::successors(Some(0.5), |k| Some(k + 1.0)).take_while(move |k| *k < pieces).map(move |k| k / pieces)
}

/// Where the thread leaves the letter `a` and where it enters `b`: places no more than [`JOINED`] apart, as near the foot
/// of both as they come so near each other, or their head. `None` where they never do. A unit of `meter` for each place
/// and each pair of them.
fn join(a: &[&Part], b: &[&Part], meter: &mut Meter) -> Result<Option<[Point; 2]>, Exhausted> {
    let ends = |letter: &[&Part]| {
        letter.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(head, foot), part| (head.min(part.bounds.min_y), foot.max(part.bounds.max_y)))
    };
    let ((head_a, foot_a), (head_b, foot_b)) = (ends(a), ends(b));
    let (head, foot) = (head_a.max(head_b), foot_a.min(foot_b));
    let (from, to) = (outside(a, b, meter)?, outside(b, a, meter)?);
    meter.charge(u64::try_from(from.len().saturating_mul(to.len())).unwrap_or(u64::MAX))?;
    let pairs = from.iter().flat_map(|&p| to.iter().map(move |&q| [p, q])).filter(|[p, q]| p.distance(*q) <= JOINED);
    let cost = |[p, q]: [Point; 2]| {
        let off = |level: f64| (p.y() - level).abs() + (q.y() - level).abs();
        LENGTH * p.distance(q) + off(foot).min(off(head) + HEAD)
    };
    Ok(pairs.map(|pair| (cost(pair), pair)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, pair)| pair))
}

/// The needle points between `ends`, where the thread leaves one of `elements` and enters the next, when both are letters
/// that turned and were told where: on over the rows just sewn to the one's place, across to the other's, and on to its
/// first row. Sections end at a row's end, up to a few millimetres from the place told, and a straight move from there
/// would cross at any height, mostly as a jump. `None` for any other move, and where a place lies farther than [`OVER`]
/// from its end.
pub(crate) fn led([before, after]: [&Element; 2], ends: [Point; 2]) -> Option<[Point; 2]> {
    let turned = |element: &Element| element.params.get(ROWS_ORDER) == Some(IN_SECTIONS) && element.params.get(OPEN_GAPS).is_some();
    let places = [before.hints.end?, after.hints.start?];
    let near = ends.iter().zip(&places).all(|(end, place)| end.distance(*place) <= OVER) && places[0].distance(places[1]) <= JOINED;
    (turned(before) && turned(after) && near).then_some(places)
}

/// Places [`PLACES`] apart on the outlines of `letter` that lie within [`JOINED`] of the bounds of `other`.
fn outside(letter: &[&Part], other: &[&Part], meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    let mut found = Vec::new();
    for side in letter.iter().flat_map(|part| part.area.outline.windows(2)) {
        let [a, b] = side else { continue };
        for middle in places(a.distance(*b), PLACES) {
            meter.charge(1)?;
            let p = a.lerp(*b, middle);
            if other.iter().any(|part| near(&Envelope::of(&[p]), &part.bounds, JOINED)) {
                found.push(p);
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests;
