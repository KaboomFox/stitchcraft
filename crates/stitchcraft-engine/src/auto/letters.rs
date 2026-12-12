//! Thin strokes and small letters: the rules a glyph of a font file sews its columns by, beside the rules every
//! automatic shape goes by (M15.7, `REQ-FONT-058` to `REQ-FONT-061`).
//!
//! Design: `docs/src/design/fonts.md` › Thin strokes and small letters. A picture's satin columns take 0.4 mm of
//! pull compensation on each side, a centre walk under every column narrower than 2 mm, and the spacing of the
//! shape, and a part narrower than 1 mm everywhere runs. Letters are narrower than a picture's shapes: a stem
//! 1.5 mm wide sewed 2.3 mm wide, a small letter's columns lay as much thread under their stitches as on top,
//! and a line whose strokes lie near 1 mm sewed some letters as satin and others as runs. So a glyph's column:
//!
//! - **Pull compensation follows its width** ([`own_pull`], `REQ-FONT-058`): each side gets the smaller of
//!   `auto_pull_compensation_mm` and [`PULL_SHARE`] of the column's width, and never less than [`LEAST_PULL`].
//! - **Spacing and underlay follow its width** ([`spacing`], [`bare`], `REQ-FONT-059`): narrower than
//!   [`BARE_BELOW`] it sews [`NARROW_SPACING`] times its spacing apart with no underlay, and up to [`OPENED_TO`]
//!   [`MEDIUM_SPACING`] times. A wider column sews as a picture's does.
//! - **A text sews its strokes alike** ([`texts`], `REQ-FONT-060`): its median stroke, measured along the centre
//!   lines of its glyphs ([`samples`], [`median`]), decides. At [`COLUMNS_FROM`] of the narrowest lettering
//!   column (`auto_min_lettering_column_mm`) or wider, every stroke sews as a column, a stretch narrower than
//!   that column widened to it by its pull compensation ([`sides`]), but a [`hairline`]: a stroke under
//!   [`HAIRLINE`] of the median runs where any shape's would, and is not widened. Narrower, the text runs
//!   whole, and `SC-W1133` gives the height from which it would sew columns. A part too wide for a column stays
//!   a fill either way. The text decides, not each word: decided word by word, 4 of 13 fonts' lines 6 mm tall
//!   sewed some words as satin and the others as runs.
//! - **A glyph keeps its letters open** ([`rooms`], `REQ-FONT-061`): where 2 of its columns, a column and a
//!   filled part, or the 2 sides of a counter lie nearer than the narrowest lettering column plus what their pull
//!   compensation adds, each side's compensation is cut back so that the narrowest column's width of fabric stays
//!   between them. Where they are drawn nearer than that, nothing keeps it, and `SC-W1134` names the letters, once
//!   for a text ([`crowded_text`]).

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Fix, Meter, Mm, Point};
use stitchcraft_params::ParamSet;

use super::narrow::{self, Along, Edges, Parts};
use super::{AutoParams, at_most, micrometres, parts_of};
use crate::design::{Element, Lettered, Path, Shape};
use crate::generators::mm;
use crate::generators::satin::SatinParams;
use crate::normalize::region::Polygon;
use crate::normalize::strips;
use crate::normalize::stroke::distance_to_segment;

/// The widest a glyph's column is, to the micrometre, below which it has no underlay and sews
/// [`NARROW_SPACING`] times its spacing apart: 1.5 mm.
pub(crate) const BARE_BELOW: Mm = Mm::from_tenths(15);

/// The widest a glyph's column is, to the micrometre, that sews [`MEDIUM_SPACING`] times its spacing apart:
/// 2.5 mm.
pub(crate) const OPENED_TO: Mm = Mm::from_tenths(25);

/// How much farther apart than its spacing a glyph's column narrower than [`BARE_BELOW`] sews its stitches.
pub(crate) const NARROW_SPACING: f64 = 1.25;

/// How much farther apart than its spacing a glyph's column from [`BARE_BELOW`] to [`OPENED_TO`] wide sews its
/// stitches.
pub(crate) const MEDIUM_SPACING: f64 = 1.1;

/// The share of a glyph's column's width that each side's pull compensation is held to.
pub(crate) const PULL_SHARE: f64 = 0.1;

/// The least pull compensation on each side of a glyph's column, in millimetres, but where its letter would close.
pub(crate) const LEAST_PULL: f64 = 0.1;

/// The share of the narrowest lettering column that a text's median stroke reaches for the text to sew its
/// strokes as columns.
pub(crate) const COLUMNS_FROM: f64 = 0.75;

/// How near 2 strokes of a glyph lie, in millimetres, for them to meet: they touch.
const MEETING: f64 = 1e-3;

/// How near 2 columns of one part of a glyph lie, as a share of the narrowest lettering column, for them to meet:
/// a column whose end is squared or pushed under the next leaves a sliver between them.
const SAME_PART: f64 = 0.25;

/// The share of its text's median stroke under which a stroke of a text sewn as columns is a hairline, and is
/// held to the bounds of any shape: it runs where the narrowest satin stroke says, and is not widened. The
/// hairlines and serifs of a font of thick and thin strokes, and the slivers left where 2 outlines of a glyph
/// overlap, are a small share of their text's usual stroke: widened to the narrowest lettering column, each laid
/// several times its own width of thread on the strokes it meets. The plain strokes that a text sews as columns
/// lie near its median, and narrower ones than that are the strokes it was drawn thin on purpose.
pub(crate) const HAIRLINE: f64 = 1.0 / 3.0;

/// How a text of a font file sews its strokes (`REQ-FONT-060`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Strokes {
    /// Every stroke as a satin column, but a [`hairline`] of the text, whose median stroke is `median`
    /// millimetres wide.
    Columns {
        /// The text's median stroke, in millimetres.
        median: f64,
    },
    /// Every stroke as a run along its middle, the text's median stroke `median` millimetres wide (kept for the
    /// EXPERIMENT of one weight per text, branch x/small-letters).
    Run {
        /// The text's median stroke, in millimetres.
        median: f64,
    },
    /// As any shape is digitized, with none of this module's rules: the second way a glyph of a text is
    /// digitized when the first lays too much thread (`REQ-FONT-062`).
    Shape,
}

/// What a glyph of a font file is held to beside a shape's bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lettering {
    /// The narrowest lettering column.
    pub(crate) narrowest: Mm,
    /// How its text's strokes sew, once measured: `None` for a glyph digitized alone, outside a design's text.
    pub(crate) strokes: Option<Strokes>,
}

/// The settings of a glyph's satin column that its own rules give it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Column {
    /// Its pull compensation on each side, in millimetres.
    pub(crate) pull: [f64; 2],
    /// Its spacing, when it differs from its shape's.
    pub(crate) spacing: Option<f64>,
    /// Whether it has no underlay.
    pub(crate) bare: bool,
}

/// What `element` is held to as a glyph of a font file by `rules`, its settings of the rules: `None` when it is
/// no glyph, or a glyph digitized as any shape is ([`Strokes::Shape`]).
pub(super) fn of(element: &Element, rules: &AutoParams) -> Option<Lettering> {
    let Some(Lettered::Glyph(frame)) = &element.lettered else { return None };
    match frame.strokes() {
        Some(Strokes::Shape) => None,
        strokes => Some(Lettering { narrowest: rules.auto_min_lettering_column_mm, strokes }),
    }
}

/// Whether a glyph's column `width` wide is narrower than [`BARE_BELOW`], to the micrometre, and has no underlay.
pub(crate) fn bare(width: Mm) -> bool {
    !at_most(BARE_BELOW, width)
}

/// How many times its spacing a glyph's column `width` wide sews its stitches apart: [`NARROW_SPACING`] narrower
/// than [`BARE_BELOW`], [`MEDIUM_SPACING`] up to [`OPENED_TO`], and 1 wider, each width to the micrometre.
pub(crate) fn spacing(width: Mm) -> f64 {
    if bare(width) {
        NARROW_SPACING
    } else if at_most(width, OPENED_TO) {
        MEDIUM_SPACING
    } else {
        1.0
    }
}

/// The pull compensation on each side of a glyph's column `width` millimetres wide by `rules`: the smaller of
/// theirs and [`PULL_SHARE`] of the width, and [`LEAST_PULL`] at the least, to the micrometre (`REQ-FONT-058`). A
/// column that ends under another reaches under it by as much.
pub(crate) fn own_pull(width: f64, rules: &AutoParams) -> f64 {
    micrometres(rules.auto_pull_compensation_mm.get().min(PULL_SHARE * width).max(LEAST_PULL)) / 1000.0
}

/// The pull compensation on each side of a glyph's column `width` millimetres wide, `own` on each by its width,
/// none on a side along a hole kept `open`: where it `widens`, the column is widened to `narrowest` by what it
/// lacks, shared between its sides with no hole kept open (`REQ-FONT-060`). Then a side with only `room` millimetres of fabric beside it
/// keeps `narrowest` of it: its compensation is cut back to half of the rest, or to none (`REQ-FONT-061`). Each
/// to the micrometre.
pub(crate) fn sides(width: f64, own: f64, (narrowest, widens): (f64, bool), open: [bool; 2], room: [Option<f64>; 2]) -> [f64; 2] {
    let mut pull = open.map(|open| if open { 0.0 } else { own });
    let free = open.iter().filter(|open| !**open).count() as f64;
    let short = narrowest - (width + pull[0] + pull[1]);
    if widens && short > 0.0 && free > 0.0 {
        for (side, open) in pull.iter_mut().zip(open) {
            if !open {
                *side += short / free;
            }
        }
    }
    for (side, room) in pull.iter_mut().zip(room) {
        *side = roomy(*side, narrowest, room);
    }
    pull.map(|side| micrometres(side) / 1000.0)
}

/// A side's compensation `side` cut back so that, with `room` millimetres of fabric beside it, `narrowest` of it
/// stays bare: to half of the rest, or to none (`REQ-FONT-061`).
fn roomy(side: f64, narrowest: f64, room: Option<f64>) -> f64 {
    room.map_or(side, |room| side.min(((room - narrowest) / 2.0).max(0.0)))
}

/// The settings `shape`'s glyph column `width` wide gives by `rules` and `lettering`, along a hole kept `open` on
/// each side where it says, with `room` of fabric beside each side: its pull compensation ([`sides`], not widened
/// for a [`hairline`] of a text sewn as columns), its spacing
/// when it differs, its shape's or the satin column's default times [`spacing`], and whether it is [`bare`]. A
/// shape whose satin settings don't read keeps its spacing, which planning then refuses with `SC-E0101`.
pub(super) fn column(shape: &ParamSet, width: Mm, rules: &AutoParams, lettering: &Lettering, (open, room): ([bool; 2], [Option<f64>; 2])) -> Column {
    let own = own_pull(width.get(), rules);
    let widens = match lettering.strokes {
        Some(Strokes::Columns { median }) => !hairline(width.get(), median),
        _ => true,
    };
    // EXPERIMENT (x/narrow, `SC_X_STEM_WIDER`): every glyph column sews wider in all, half on each side that
    // is not along a hole kept open, on top of its own pull compensation. x/point: the widening comes before
    // the room kept beside each side (`REQ-FONT-061`), so a side beside another stroke widens only as far as
    // the room allows; with the switch off nothing changes.
    let wider = super::x_corners::stem_wider();
    let mut pull = sides(width.get(), own, (lettering.narrowest.get(), widens), open, if wider > 0.0 { [None; 2] } else { room });
    if wider > 0.0 {
        for ((side, open), room) in pull.iter_mut().zip(open).zip(room) {
            if !open {
                *side += wider / 2.0;
            }
            *side = micrometres(roomy(*side, lettering.narrowest.get(), room)) / 1000.0;
        }
    }
    let factor = spacing(width);
    let spacing =
        SatinParams::from_set(shape).ok().filter(|_| factor != 1.0).map(|read| micrometres(read.params.zigzag_spacing_mm.get() * factor) / 1000.0);
    Column { pull, spacing, bare: bare(width) && !x_underlaid(width, rules, lettering) }
}

/// EXPERIMENT (x/narrow, `SC_X_STEM_UNDERLAY`): whether a glyph's column `width` wide that has no underlay today
/// ([`bare`]) walks its middle under its stitches: when the switch is on and the column sews at least
/// [`WALK_HELD_FROM`] wide, its width with its own pull compensation on each side, widened to the narrowest
/// lettering column but for a hairline, and `SC_X_STEM_WIDER` added. The room beside a side is not counted.
pub(crate) fn x_underlaid(width: Mm, rules: &AutoParams, lettering: &Lettering) -> bool {
    if !super::x_corners::stem_underlay() || !bare(width) {
        return false;
    }
    let w = width.get();
    let widens = match lettering.strokes {
        Some(Strokes::Columns { median }) => !hairline(w, median),
        _ => true,
    };
    let own = w + 2.0 * own_pull(w, rules);
    let sewn = if widens { own.max(lettering.narrowest.get()) } else { own } + super::x_corners::stem_wider();
    micrometres(sewn) >= micrometres(WALK_HELD_FROM)
}

/// EXPERIMENT (x/narrow): the narrowest a column sews, in millimetres, that holds a centre walk: twice the
/// thread's width (0.4 mm), so that its top stitches reach a thread's width past the walk's on each side and
/// the walk cannot show at its edges or lift them.
pub(crate) const WALK_HELD_FROM: f64 = 0.8;

/// The fabric beside each side of each satin column of a glyph whose parts are `sorted`, in the order they are
/// sewn, and the places where 2 of its strokes lie nearer than `narrowest`, with `meter`'s work.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Rooms {
    /// For each satin column, for each rail, how far the nearest stroke lies beyond it that the column doesn't
    /// meet, or how wide the counter it runs along is, when either is less than [`Rooms::FAR`] times the narrowest.
    pub(super) beside: Vec<[Option<f64>; 2]>,
    /// The places where 2 strokes lie nearer than the narrowest lettering column, each with that distance.
    pub(super) near: Vec<(f64, Point)>,
}

impl Rooms {
    /// How many narrowest columns of fabric beside a column's side it takes for no pull compensation there to
    /// be cut back: a side's compensation is never more than the narrowest column, so 3 leave it whole.
    const FAR: f64 = 3.0;
}

/// A stroke of a glyph that a column's side may come near: a satin column's rails, its own pull compensation
/// on each side, or a filled part's rings.
struct Stroke {
    /// Its pieces, each a straight segment.
    pieces: Vec<(Point, Point)>,
    /// The pieces of each of its rails, for a satin column.
    rails: Option<[Vec<(Point, Point)>; 2]>,
    /// The box round it: least and greatest x and y.
    bounds: [f64; 4],
}

/// A counter of a part: how wide it is across, and its sides.
type Counter = (f64, Vec<(Point, Point)>);

/// The [`Rooms`] of a glyph whose parts are `sorted`, held to the narrowest lettering column `narrowest`, with
/// `meter`'s work: a unit for each pair of pieces measured, and the work of measuring each counter ([`across`]).
/// Two columns of different parts meet where they touch, and 2 of one part where they come within
/// [`SAME_PART`] of the narrowest column, as the columns of one stroke do where its ends were squared.
pub(super) fn rooms(sorted: &Parts, narrowest: f64, meter: &mut Meter) -> Result<Rooms, Exhausted> {
    let far = Rooms::FAR * narrowest;
    let mut rooms = Rooms::default();
    // Each column with the part it is of, and that part's counters that are narrower than `far`, each with its
    // width and its sides.
    let mut strokes: Vec<(Stroke, Option<usize>)> = Vec::new();
    let mut counters: Vec<Vec<Counter>> = Vec::new();
    for along in &sorted.along {
        let Along::Columns(found) = along else { continue };
        let mut narrow = Vec::new();
        for hole in &found.part.holes {
            let width = across(hole, meter)?;
            if width < narrowest {
                rooms.near.push((width, hole.first().copied().unwrap_or_default()));
            }
            if width < far {
                narrow.push((width, ring(hole).collect()));
            }
        }
        for sewn in &found.sewn {
            if let super::columns::Sewn::Satin { path, .. } = sewn {
                strokes.push((stroked(path), Some(counters.len())));
            }
        }
        counters.push(narrow);
    }
    let columns = strokes.len();
    rooms.beside = vec![[None; 2]; columns];
    for part in &sorted.filled {
        let pieces: Vec<(Point, Point)> = part.rings().flat_map(ring).collect();
        strokes.push((Stroke { bounds: boxed(&pieces), pieces, rails: None }, None));
    }
    for (one, (column, part)) in strokes.iter().enumerate().take(columns) {
        let Some(rails) = &column.rails else { continue };
        let mut beside = [None; 2];
        for (other, (stroke, of)) in strokes.iter().enumerate() {
            if other == one || apart(&column.bounds, &stroke.bounds) >= far {
                continue;
            }
            let (gap, at) = nearest(&column.pieces, &stroke.pieces, meter)?;
            let meeting = if of.is_some() && of == part { SAME_PART * narrowest } else { MEETING };
            if gap <= meeting || gap >= far {
                continue;
            }
            for (side, rail) in beside.iter_mut().zip(rails) {
                let (room, _) = nearest(rail, &stroke.pieces, meter)?;
                *side = Some(side.map_or(room, |side: f64| side.min(room)));
            }
            // Each pair of columns is told once, and a column and a filled part once.
            if gap < narrowest && other > one {
                rooms.near.push((gap, at));
            }
        }
        // A rail along a counter has the counter's width beside it.
        for (width, sides) in part.and_then(|part| counters.get(part)).into_iter().flatten() {
            for (side, rail) in beside.iter_mut().zip(rails) {
                let (on, _) = nearest(rail, sides, meter)?;
                if on <= MEETING {
                    *side = Some(side.map_or(*width, |side: f64| side.min(*width)));
                }
            }
        }
        if let Some(room) = rooms.beside.get_mut(one) {
            *room = beside;
        }
    }
    Ok(rooms)
}

/// The pieces of `path`, a satin column's rails and rungs, with its rails apart.
fn stroked(path: &Path) -> Stroke {
    let lines: Vec<Vec<(Point, Point)>> = path
        .subpaths
        .iter()
        .map(|subpath| {
            let mut points = vec![subpath.start];
            points.extend(subpath.segments.iter().map(|segment| segment.end()));
            points.windows(2).filter_map(|pair| if let [a, b] = pair { Some((*a, *b)) } else { None }).collect()
        })
        .collect();
    let pieces: Vec<(Point, Point)> = lines.iter().flatten().copied().collect();
    let rails = match lines.as_slice() {
        [first, second, ..] => Some([first.clone(), second.clone()]),
        _ => None,
    };
    Stroke { bounds: boxed(&pieces), pieces, rails }
}

/// The sides of the closed `ring`.
fn ring(ring: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    let closing = ring.last().copied().zip(ring.first().copied());
    ring.windows(2).filter_map(|pair| if let [a, b] = pair { Some((*a, *b)) } else { None }).chain(closing)
}

/// The box round `pieces`: least and greatest x, then y.
fn boxed(pieces: &[(Point, Point)]) -> [f64; 4] {
    let mut bounds = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for p in pieces.iter().flat_map(|(a, b)| [a, b]) {
        bounds = [bounds[0].min(p.x()), bounds[1].max(p.x()), bounds[2].min(p.y()), bounds[3].max(p.y())];
    }
    bounds
}

/// How far apart 2 boxes lie: 0 when they meet.
fn apart(one: &[f64; 4], other: &[f64; 4]) -> f64 {
    let dx = (other[0] - one[1]).max(one[0] - other[1]).max(0.0);
    let dy = (other[2] - one[3]).max(one[2] - other[3]).max(0.0);
    stitchcraft_core::math::hypot(dx, dy)
}

/// How near the pieces of `one` come to those of `other`, and the point of `one` nearest, with `meter`'s work: 0
/// where 2 cross.
fn nearest(one: &[(Point, Point)], other: &[(Point, Point)], meter: &mut Meter) -> Result<(f64, Point), Exhausted> {
    meter.charge(u64::try_from(one.len().saturating_mul(other.len())).unwrap_or(u64::MAX))?;
    let mut best = (f64::INFINITY, Point::default());
    for &(a, b) in one {
        for &(c, d) in other {
            let found = if crossing((a, b), (c, d)) {
                (0.0, a)
            } else {
                [
                    (distance_to_segment(a, c, d), a),
                    (distance_to_segment(b, c, d), b),
                    (distance_to_segment(c, a, b), c),
                    (distance_to_segment(d, a, b), d),
                ]
                .into_iter()
                .fold((f64::INFINITY, a), |near, found| if found.0 < near.0 { found } else { near })
            };
            if found.0 < best.0 {
                best = found;
            }
        }
    }
    Ok(best)
}

/// Whether the segments `one` and `other` cross, each strictly between its ends.
fn crossing((a, b): (Point, Point), (c, d): (Point, Point)) -> bool {
    let turn = |p: Point, q: Point, r: Point| (q.x() - p.x()) * (r.y() - p.y()) - (q.y() - p.y()) * (r.x() - p.x());
    let (ab_c, ab_d, cd_a, cd_b) = (turn(a, b, c), turn(a, b, d), turn(c, d, a), turn(c, d, b));
    ab_c * ab_d < 0.0 && cd_a * cd_b < 0.0
}

/// How wide the counter `hole` is: the diameter of the widest circle centred on a point of its centre lines, or on
/// the middle of a piece of them, that fits inside it, with `meter`'s work; 0 for one whose centre lines can't be
/// found, which then keeps no fabric beside it. A counter is so narrow that its centre lines are short, and its own
/// work is small.
fn across(hole: &[Point], meter: &mut Meter) -> Result<f64, Exhausted> {
    // A hole runs the other way round from an outline.
    let inside = Polygon { outline: hole.iter().rev().copied().collect(), holes: Vec::new() };
    let piece = narrow::piece(&inside);
    let Ok(lines) = strips::centre_lines(&inside, piece, meter)? else { return Ok(0.0) };
    let edges = Edges::of(&inside, piece, meter)?;
    let mut widest = 0.0_f64;
    for line in &lines {
        let middles: Vec<Point> = line.points.windows(2).filter_map(|w| if let [a, b] = w { Some(a.lerp(*b, 0.5)) } else { None }).collect();
        for &p in line.points.iter().chain(&middles) {
            widest = widest.max(2.0 * edges.nearest(p, meter)?);
        }
    }
    Ok(widest)
}

/// `SC-W1134` for the glyph `id` whose strokes lie nearer than `narrowest` at `near`, each with how near: `None`
/// when none does.
pub(super) fn crowded(id: &ElementId, near: &[(f64, Point)], narrowest: f64) -> Option<Diagnostic> {
    let &(gap, at) = near.iter().min_by(|one, other| one.0.total_cmp(&other.0))?;
    let places = match near.len() {
        1 => "in 1 place".to_string(),
        n => format!("in {n} places, the nearest"),
    };
    let message = format!(
        "Strokes of the glyph `{}` are drawn nearer than the narrowest lettering column, {} mm, {places} {} mm apart: no pull compensation is sewn between them, and they may sew into each other.",
        id.as_str(),
        mm(narrowest),
        mm(gap)
    );
    let fix = "Set the text taller, or choose a font whose strokes and counters are more open.";
    Some(Diagnostic::new(Code::LetterStrokesNear, message).with_element(id.clone()).located(at).with_fix(Fix::Hint(fix.to_string())))
}

/// The median of `samples`, each a width and the length it is measured along: the width at which half of their
/// length is narrower, the narrower of 2 when that falls between them. `None` without any length.
pub(crate) fn median(mut samples: Vec<(f64, f64)>) -> Option<f64> {
    samples.retain(|(width, length)| width.is_finite() && length.is_finite() && *length > 0.0);
    samples.sort_by(|one, other| one.0.total_cmp(&other.0));
    let total: f64 = samples.iter().map(|(_, length)| length).sum();
    let mut along = 0.0;
    for (width, length) in samples {
        along += length;
        if 2.0 * along >= total {
            return Some(width);
        }
    }
    None
}

/// How a text whose median stroke is `median` millimetres wide sews its strokes, held to the narrowest lettering
/// column `narrowest`: as columns from [`COLUMNS_FROM`] of it, to the micrometre, and as runs narrower.
// EXPERIMENT (branch x/small-letters): `SC_X_COLUMNS_FROM` stands in for [`COLUMNS_FROM`] at run time, so that a
// text can be made to sew both ways: 0 sews every text as columns, 100 every text as runs.
#[allow(clippy::disallowed_methods)]
pub(crate) fn strokes_of(median: f64, narrowest: f64) -> Strokes {
    let from = std::env::var("SC_X_COLUMNS_FROM").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(COLUMNS_FROM);
    if micrometres(median) >= micrometres(from * narrowest) { Strokes::Columns { median } } else { Strokes::Run { median } }
}

/// Whether a stroke `width` millimetres wide on average is a hairline of a text whose median stroke is `median`
/// wide: narrower than [`HAIRLINE`] of it, to the micrometre.
pub(crate) fn hairline(width: f64, median: f64) -> bool {
    micrometres(width) < micrometres(HAIRLINE * median)
}

/// How tall a text set `height` millimetres tall with its median stroke `median` wide is to be set for it to sew
/// as columns, and for its median stroke to be the narrowest lettering column `narrowest` wide, each to the tenth
/// of a millimetre above.
pub(crate) fn heights(height: f64, median: f64, narrowest: f64) -> [f64; 2] {
    [COLUMNS_FROM * narrowest, narrowest].map(|wide| tenths_above(height * wide / median))
}

/// `length` to the tenth above, a rounding error below a tenth taken as the tenth.
fn tenths_above(length: f64) -> f64 {
    (micrometres(length) / 100.0).ceil() / 10.0
}

/// The width and the length of each piece of the centre lines of `element`'s parts, a glyph's, in its frame, with
/// `meter`'s work ([`narrow::pieces`]): none for a part whose centre lines can't be found, nor for a glyph that
/// isn't a fill.
pub(super) fn samples(element: &Element, meter: &mut Meter) -> Result<Vec<(f64, f64)>, Exhausted> {
    let Shape::Fill { path, rule, .. } = &element.shape else { return Ok(Vec::new()) };
    let Ok(parts) = parts_of(path, *rule, meter)? else { return Ok(Vec::new()) };
    let mut samples = Vec::new();
    for part in &parts {
        let piece = narrow::piece(part);
        let Ok(lines) = strips::centre_lines(part, piece, meter)? else { continue };
        let edges = Edges::of(part, piece, meter)?;
        samples.extend(narrow::pieces(&edges, &lines, meter)?);
    }
    Ok(samples)
}

/// A glyph of a design's text, as [`texts`] measures it.
pub(crate) struct Glyph<'g> {
    /// The glyph in the design.
    pub(crate) element: &'g Element,
    /// It in its frame, as it is digitized.
    pub(crate) local: &'g Element,
    /// What tells it from a glyph unlike it.
    pub(crate) key: &'g str,
}

/// The place in its text of `element`, a glyph of a font file, and the text's height, when lettering gave them.
fn placed_in(element: &Element) -> Option<(usize, f64)> {
    match &element.lettered {
        Some(Lettered::Glyph(frame)) => frame.text(),
        _ => None,
    }
}

/// The first of each text of `glyphs`, a design's in the order they were set, by their index, and where the
/// text ends: a text starts at a glyph its frame places first in a text, and where glyphs with a place in a
/// text give way to glyphs without one or back. A row of glyphs without a place is one text.
pub(crate) fn texts_of(glyphs: &[&Element]) -> Vec<std::ops::Range<usize>> {
    let mut texts: Vec<std::ops::Range<usize>> = Vec::new();
    let mut before: Option<Option<(usize, f64)>> = None;
    for (n, glyph) in glyphs.iter().enumerate() {
        let place = placed_in(glyph);
        let starts = match before {
            None => true,
            Some(before) => before.is_some() != place.is_some() || place.is_some_and(|(at, _)| at == 0),
        };
        match texts.last_mut() {
            Some(text) if !starts => text.end = n + 1,
            _ => texts.push(n..n + 1),
        }
        before = Some(place);
    }
    texts
}

/// How the strokes of each of `glyphs`, a design's in the order they were set, sew, with what is said of them
/// (`REQ-FONT-060`), within `budget`: the glyphs of a text ([`texts_of`]) sew alike by their median stroke
/// ([`median`], [`strokes_of`]), held to the narrowest lettering column their first glyph sets. A text that runs
/// is named once by `SC-W1133`. A glyph's strokes are measured once for each glyph like it. A text that can't be
/// measured, for want of work or of centre lines, is left to the rules as they are.
pub(crate) fn texts(glyphs: &[Glyph<'_>], budget: &Budget) -> (Vec<Option<Strokes>>, Vec<Diagnostic>) {
    let mut measured: std::collections::BTreeMap<&str, Vec<(f64, f64)>> = std::collections::BTreeMap::new();
    let (mut strokes, mut said) = (vec![None; glyphs.len()], Vec::new());
    let elements: Vec<&Element> = glyphs.iter().map(|glyph| glyph.element).collect();
    for text in texts_of(&elements) {
        let these = glyphs.get(text.clone()).unwrap_or_default();
        let height = these.first().and_then(|first| placed_in(first.element)).map(|(_, height)| height);
        let (decided, told) = text_strokes(these, height, &mut measured, budget);
        for one in strokes.get_mut(text).unwrap_or_default() {
            *one = decided;
        }
        said.extend(told);
    }
    (strokes, said)
}

/// How the strokes of `text`, glyphs set `height` millimetres tall, sew, with `SC-W1133` when it runs, its glyphs'
/// strokes measured once into `measured`, within `budget`.
fn text_strokes<'g>(
    text: &[Glyph<'g>],
    height: Option<f64>,
    measured: &mut std::collections::BTreeMap<&'g str, Vec<(f64, f64)>>,
    budget: &Budget,
) -> (Option<Strokes>, Option<Diagnostic>) {
    let Some(first) = text.first() else { return (None, None) };
    let Some(rules) = super::rules(&first.element.params) else { return (None, None) };
    let narrowest = rules.auto_min_lettering_column_mm.get();
    let mut meter = budget.meter();
    let mut samples = Vec::new();
    for glyph in text {
        if !measured.contains_key(glyph.key) {
            let Ok(found) = self::samples(glyph.local, &mut meter) else {
                return (None, Some(Exhausted::Work.diagnostic(budget, Some(first.element.id.clone()))));
            };
            measured.insert(glyph.key, found);
        }
        samples.extend(measured.get(glyph.key).into_iter().flatten().copied());
    }
    let Some(median) = median(samples) else { return (None, None) };
    let strokes = strokes_of(median, narrowest);
    if matches!(strokes, Strokes::Columns { .. }) {
        return (Some(strokes), None);
    }
    let names: Vec<&str> = text.iter().filter_map(|glyph| glyph.element.name.as_deref()).collect();
    (Some(strokes), Some(thin(&first.element.id, &shown(&names), (median, narrowest), height)))
}

/// How many glyphs of a text a diagnostic shows of it.
const SHOWN: usize = 12;

/// The text of the glyphs `names`, its first [`SHOWN`] and an ellipsis after them when there are more.
pub(crate) fn shown(names: &[&str]) -> String {
    let mut text: String = names.iter().take(SHOWN).copied().collect();
    if names.len() > SHOWN {
        text.push('…');
    }
    text
}

/// `SC-W1133` for the text `text`, its first glyph `id`, whose median stroke is `median` millimetres wide,
/// narrower than [`COLUMNS_FROM`] of the narrowest lettering column `narrowest`, set `height` millimetres tall
/// when that is known.
fn thin(id: &ElementId, text: &str, (median, narrowest): (f64, f64), height: Option<f64>) -> Diagnostic {
    let from = match height {
        Some(height) => {
            let [columns, reached] = heights(height, median, narrowest);
            format!(
                "Set {} mm tall or taller, it sews satin columns, and at {} mm its median stroke is {} mm wide.",
                mm(columns),
                mm(reached),
                mm(narrowest)
            )
        }
        None => format!("Set {} times as large, it sews satin columns.", mm(tenths_above(COLUMNS_FROM * narrowest / median))),
    };
    let message = format!(
        "The text `{text}` runs along its strokes: its median stroke is {} mm wide, narrower than {} mm, three quarters of the narrowest lettering column. {from}",
        mm(median),
        mm(COLUMNS_FROM * narrowest)
    );
    let fix = "Set the text taller, or choose a bolder font, for satin letters.";
    Diagnostic::new(Code::TextRuns, message).with_element(id.clone()).with_fix(Fix::Hint(fix.to_string()))
}

/// `SC-W1134` once for a text whose first glyph is `first`, for its glyphs `crowded`, each named, whose strokes are
/// drawn nearer than the narrowest lettering column `first` sets, at `at`, the first glyph's nearest place, in
/// the design. `None` when no glyph is crowded, or when `first`'s settings don't read.
pub(crate) fn crowded_text(first: &Element, crowded: &[&str], at: Option<Point>) -> Option<Diagnostic> {
    let mut letters: Vec<&str> = Vec::new();
    for name in crowded {
        if !letters.contains(name) {
            letters.push(name);
        }
    }
    let narrowest = super::rules(&first.params)?.auto_min_lettering_column_mm.get();
    let named = named(&letters)?;
    let message = format!(
        "Strokes of {named} of this text are drawn nearer than the narrowest lettering column, {} mm: no pull compensation is sewn between them, and they may sew into each other.",
        mm(narrowest)
    );
    let fix = "Set the text taller, or choose a font whose strokes and counters are more open.";
    let said = Diagnostic::new(Code::LetterStrokesNear, message).with_element(first.id.clone()).with_fix(Fix::Hint(fix.to_string()));
    Some(Diagnostic { at, ..said })
}

/// The letters `letters`, each in backticks, in a sentence: `None` for none.
pub(crate) fn named(letters: &[&str]) -> Option<String> {
    match letters {
        [] => None,
        [one] => Some(format!("the letter `{one}`")),
        [before @ .., last] => {
            Some(format!("the letters {} and `{last}`", before.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")))
        }
    }
}

#[cfg(test)]
mod glyph_tests;
#[cfg(test)]
mod tests;
