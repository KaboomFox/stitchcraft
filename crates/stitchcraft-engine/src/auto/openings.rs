//! The openings of small letters (`REQ-AUTO-249`, `docs/src/design/image-to-embroidery.md` › The openings of small letters):
//! the letters of a word sewn as rows turn their rows upright where that keeps more of their openings.
//!
//! **Why.** A row's thread lies half its width past the needle point at its end, and so 2 rows that end across an opening from
//! each other cover most of it when it is under about a millimetre: the hole of an `e`, the slots of an `E`, the gap to the
//! next letter. The strokes of small letters stand upright more often than they lie, so level rows end on most of the gaps,
//! inside the letters and between them, and a small word sewed as a blob.
//!
//! **The rule** ([`opened`]). For each word the ends of level rows and of upright ones that lie on a narrow opening are
//! counted ([`narrow_ends`]). Where level rows have more of them, the letters of the word turn together: a word whose
//! letters sew some one way and some the other looks uneven. A turned letter
//!
//! - sews its rows upright, in sections (`generators::tatami::sew::sections`): the route over upright rows crosses rows
//!   already sewn, which made a turned letter thicker than a level one;
//! - goes on to the next letter at the foot of both, or at their head (`super::feet`), sewn on as [`led`] says: a thread that
//!   crosses at half their height looks like a line struck through the word.
//!
//! The letters of a word that keeps its level rows are joined so too (`REQ-AUTO-253`, `auto_join_letters`), and otherwise sew as before. What lies round a letter is known only once the shapes are in their order and cut to
//! what they sew, so this comes last. A font file's glyphs are left alone: each is digitized by itself, and the letters
//! of one word would turn one by one.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, ElementId, Exhausted, Meter, Point};
use stitchcraft_params::{Family, StitchType};
use stitchcraft_plan::Rgb;

use super::feet::{self, OVER, Reach, SEWN, TOUCHING, near, places};
use super::{AutoParams, JOIN_LETTERS, rows};
use crate::design::{Element, Shape};
use crate::generators::tatami::rows::{Grid, rows as laid};
use crate::generators::tatami::{ANGLE, CLEAR_ROW_ENDS, FILL_UNDERLAY, IN_SECTIONS, ROWS_ORDER};
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::{self, Polygon, SAME};

/// An opening narrower than this along the rows, in millimetres, is narrow: the ends of the
/// rows on both sides of it take half of it.
const NARROW: f64 = 1.0;

/// How many more of a word's level rows' ends than of its upright ones', as a share of all the level ones, lie on narrow
/// openings before it turns. Below it both ways read alike, and the word keeps the rows it has.
const MORE: f64 = 0.05;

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

/// How the letters of a turned word are joined with `auto_join_letters` off. The longest thread sewn from one to the next is
/// 1.5 mm: letters set wide stand a millimetre and a bit apart, and jumps that short are cut by nobody.
const TURNED: Reach = Reach { longest: 1.5, touching: 0.0 };

/// How they are joined with it on (`REQ-AUTO-253`): however near they are, since their rows leave cloth in the gaps.
const TURNED_FARTHER: Reach = Reach { longest: SEWN, touching: 0.0 };

/// How the letters of a word that keeps its level rows are joined with it on.
const LEVEL_ROWS: Reach = Reach { longest: SEWN, touching: TOUCHING };

/// A fill's part, with its element's place in the order they sew, its thread's colour and its bounds.
pub(super) struct Part {
    pub(super) at: usize,
    pub(super) colour: Rgb,
    pub(super) bounds: Envelope,
    pub(super) area: Polygon,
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
    for word in &words {
        let meter = &mut budget.meter();
        let farther = word.iter().all(|part| elements.get(part.at).is_some_and(feet::on));
        let closes = closes(word, meter).unwrap_or(false);
        let reach = match (closes, farther) {
            (true, false) => TURNED,
            (true, true) => TURNED_FARTHER,
            (false, true) if word.len() >= LETTERS => LEVEL_ROWS,
            (false, _) => continue,
        };
        let joins = joins(word, reach, budget);
        // What lies round a word is looked at last, and only where that decides something: it is the most work here, and most
        // words of a photo are scraps that neither turn nor stand as 2 letters do that are joined.
        if !(closes || !joins.is_empty()) || !alone(word, &parts, meter).unwrap_or(false) {
            continue;
        }
        for part in word.iter().filter(|_| closes) {
            if let Some(element) = elements.get_mut(part.at) {
                element.params.set(ANGLE, UPRIGHT);
                element.params.set(ROWS_ORDER, IN_SECTIONS);
            }
        }
        if let Some(x) = std::env::var("X_SPACE").ok().and_then(|x| x.parse::<f64>().ok()) {
            for part in word {
                let Some(element) = elements.get_mut(part.at) else { continue };
                let grid = Grid { angle: if closes { 90.0 } else { 0.0 }, spacing: LOOKED, end_spacing: None };
                let (mut long, mut count) = (0.0, 0.0);
                for segment in laid(&part.area, &grid, meter).unwrap_or_default().iter().flat_map(|row| &row.segments) {
                    long += segment.start.distance(segment.end);
                    count += 1.0;
                }
                let spacing = (x * count / long).clamp(LOOKED, 0.4);
                if spacing > LOOKED {
                    element.params.set("row_spacing_mm", format!("{spacing:.3}").as_str());
                }
            }
        }
        for (at, [from, to]) in joins {
            if let Some([before, after]) = elements.get_mut(at..at + 2)
                && before.hints.end.is_none()
                && after.hints.start.is_none()
            {
                (before.hints.end, after.hints.start) = (Some(from), Some(to));
            }
        }
    }
}

/// The places by which each letter of `word` that another of it follows is joined to that one, as `reach` allows, by the place
/// of its element in the order they sew. Each pair has `budget`'s work, and one that needs more isn't joined.
fn joins(word: &[&Part], reach: Reach, budget: &Budget) -> BTreeMap<usize, [Point; 2]> {
    let mut letters: BTreeMap<usize, Vec<&Polygon>> = BTreeMap::new();
    for part in word {
        letters.entry(part.at).or_default().push(&part.area);
    }
    let pairs = letters.iter().filter_map(|(&at, letter)| Some((at, letter, letters.get(&(at + 1))?)));
    let join = |(at, a, b): (usize, &Vec<&Polygon>, &Vec<&Polygon>)| Some((at, feet::join(a, b, reach, &|p| p.y(), &mut budget.meter()).ok()??));
    pairs.filter_map(join).collect()
}

/// Whether `element` may be a letter that turns: one sewn as rows ([`rowed`]) whose shape has `auto_open_letters` on.
fn asks(element: &Element) -> bool {
    rowed(element).is_some_and(|rules| rules.auto_open_letters)
}

/// The settings of the rules of `element`'s shape, when it is a tatami fill whose shape sews its narrow parts as rows, at the
/// angle every fill has by default. A person who sets another angle wants that one.
fn rowed(element: &Element) -> Option<AutoParams> {
    let level = matches!(element.shape, Shape::Fill { .. })
        && element.params.get(ANGLE).is_none()
        && element.params.get(Family::Fill.method_param()).is_none_or(|method| method == StitchType::TatamiFill.id());
    AutoParams::from_set(&element.params).ok().filter(|read| level && rows::on(&read.params)).map(|read| read.params)
}

/// Whether `element` with the parts `own` is a letter: a piece sewn as rows, or one whose every part is no wider on
/// average than [`WIDEST`], and no rule ([`LEVEL`]).
fn letter(element: &Element, own: &[Part]) -> bool {
    let long = |Envelope { min_x, min_y, max_x, max_y }: &Envelope| max_x - min_x > LEVEL * (max_y - min_y);
    (piece(element) || own.iter().all(|part| mean_width(&part.area) <= WIDEST)) && !own.iter().all(|part| long(&part.bounds))
}

/// Whether `element` with the parts `own` sews as a letter of a small word does: as a piece of rows, or filled with strokes no
/// wider than [`WIDEST`].
pub(super) fn sews_small(element: &Element, own: &[Polygon]) -> bool {
    rowed(element).is_some() && !own.is_empty() && (piece(element) || own.iter().all(|part| mean_width(part) <= WIDEST))
}

/// The mean width of the strokes of `part`, in millimetres: twice its area over the length of its edges.
pub(super) fn mean_width(part: &Polygon) -> f64 {
    let edges: f64 = part.rings().flat_map(|ring| ring.windows(2)).map(|side| if let [a, b] = side { a.distance(*b) } else { 0.0 }).sum();
    2.0 * part.area() / edges.max(SAME)
}

/// `letters` in words: those of one thread near each other, a line or several lines of them. A unit of `meter` for each
/// pair compared.
pub(super) fn words<'p>(letters: &[&'p Part], meter: &mut Meter) -> Result<Vec<Vec<&'p Part>>, Exhausted> {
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

/// The longer side of the bounds `of`.
pub(super) fn size(of: &Envelope) -> f64 {
    (of.max_x - of.min_x).max(of.max_y - of.min_y)
}

/// Whether 2 pieces stand together as the letters of a word or the lines of a text do: at most [`ALIKE`] times as large
/// as each other, and no farther apart than the larger is large.
pub(super) fn together(a: &Envelope, b: &Envelope) -> bool {
    let (small, large) = (size(a).min(size(b)), size(a).max(size(b)));
    large <= ALIKE * small && near(a, b, large)
}

/// Whether level rows of `word`, of [`LETTERS`] or more, close more of its openings than upright ones: they end on narrow
/// openings more often, by [`MORE`]. Such a word turns where it is [`alone`].
fn closes(word: &[&Part], meter: &mut Meter) -> Result<bool, Exhausted> {
    if word.len() < LETTERS {
        return Ok(false);
    }
    let ([level, all], [upright, _]) = (narrow_ends(word, false, meter)?, narrow_ends(word, true, meter)?);
    Ok(level - upright > MORE * all)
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
        // What lies near it, but for itself, which covers no place outside it.
        let round = parts.iter().filter(|part| near(&part.bounds, &letter.bounds, out));
        let round: Vec<&Part> = round.filter(|part| !std::ptr::eq(*part, *letter)).collect();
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

/// The needle points between `ends`, where the thread leaves one of `elements` and enters the next, when both are letters
/// that were told where: on over the rows just sewn to the one's place, across to the other's, and on to its
/// first row. Rows end up to a few millimetres from the place told, and a straight move from there
/// would cross at any height, mostly as a jump. `None` for any other move, and where a place lies farther than [`OVER`]
/// from its end. Letters that turned are joined up to [`TURNED`]'s length with `auto_join_letters` off, and any letters up to
/// [`SEWN`] with it on, its default: an expanded design, which keeps none of the Auto effect's settings, sews as with it on,
/// and has no places farther apart than the rule gave it.
pub(crate) fn led([before, after]: [&Element; 2], ends: [Point; 2]) -> Option<[Point; 2]> {
    let turned = |element: &Element| element.params.get(ROWS_ORDER) == Some(IN_SECTIONS);
    let joined = |element: &Element| element.params.get(JOIN_LETTERS) != Some("false") && (turned(element) || piece(element));
    let places = [before.hints.end?, after.hints.start?];
    let longest = if joined(before) && joined(after) {
        SEWN
    } else if turned(before) && turned(after) {
        TURNED.longest
    } else {
        return None;
    };
    let near = ends.iter().zip(&places).all(|(end, place)| end.distance(*place) <= OVER) && places[0].distance(places[1]) <= longest;
    near.then_some(places)
}

/// Whether `element` is a piece sewn as rows (`REQ-AUTO-226`).
fn piece(element: &Element) -> bool {
    element.params.get(CLEAR_ROW_ENDS) == Some("true") && element.params.get(FILL_UNDERLAY) == Some("false")
}

#[cfg(test)]
mod tests;
