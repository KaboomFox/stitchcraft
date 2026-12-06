//! Routing inside a glyph (M15.8, `REQ-FONT-047` to `REQ-FONT-049`; `docs/src/design/fonts.md` › Routing inside a
//! glyph).
//!
//! **Why.** Digitized one part at a time, a glyph of a font file sews its columns and lines in the order the
//! rules made them, and the needle jumps from the end of one to the start of the next: 2.8 jumps a glyph at
//! 25 mm in the corpus, each a thread the owner of a one-needle machine cuts by hand. Most of them join pieces
//! of one connected part of the glyph, where a run inside the glyph can carry the needle instead.
//!
//! **How.** Routing is one function of the engine (ADR-0017), so this module routes nothing itself. For each
//! glyph it finds the glyph's connected parts, the areas of its outline that touch, and gives each part's
//! columns and lines to [`crate::route::route`], with the strokes that join them inside the part, which show
//! the route where the needle may travel:
//!
//! 1. A glyph's elements are those digitizing made of it, in a row. A stroke of several subpaths is given as
//!    one stroke for each, and a fill, or a stroke whose subpath closes, stays as it is in its part.
//! 2. The pieces that meet end to end are groups. In each part, the groups are joined by the shortest set of
//!    runs inside the part that joins them all, a minimum spanning tree: each run from a place where the route
//!    can go on one group to one on the other, the nearest 2, along the shortest way inside the part.
//! 3. Each part is routed with Auto-Route Satin Columns when it has a column, and else with Auto-Route Running
//!    Stitch, without trims, from where the needle comes in to where it leaves for the next part. A piece the
//!    route passes twice sews first under what sews after it, and a line passed twice sews twice.
//! 4. The parts are put in the order whose jumps are the shortest in all, from the glyph's lower left to its
//!    lower right, where the next glyph of a line starts: a glyph sews from its lower left and ends nearest
//!    the next. Its route is decided alone ([`decided`]), so it doesn't depend on which glyph comes next. The
//!    jumps between parts are locked at both ends by plan assembly, as every jump is.
//!
//! A run joining 2 groups can be refused by the thickness it adds (`crate::pipeline`, `REQ-FONT-050`); the
//! groups it joined then jump, and `SC-W1131` says so.
//!
//! **Bounded.** Every loop charges the budget's meter, and a glyph whose routing runs out of work is left as
//! digitizing made it.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, Diagnostic, ElementId, Exhausted, Labels, Meter, Mm, Point};
use stitchcraft_params::{Family, ParamSet};

use crate::design::{self, Cap, DesignSettings, Element, FillRule, Hints, Path, Segment, Shape, Subpath};
use crate::generate::stitch_type_of;
use crate::normalize::region::{self, Polygon};
use crate::route::{self, Options, Route, Tool};

pub(crate) mod decided;
mod grid;
pub(crate) mod guard;
pub(crate) mod kept;

pub(crate) use decided::{Decided, Decision};
use grid::{Grid, to_segment};

/// The side of a cell of the grid a run inside a part is found on, in millimetres.
pub(crate) const CELL: f64 = 0.25;

/// How far outside a part's outline a run may pass, in millimetres: a column's end reaches past the outline
/// by its pull compensation.
pub(crate) const REACH: f64 = 0.5;

/// The most parts of a glyph whose orders are all tried; past it, each next part is the nearest.
const ORDERED: usize = 6;

/// What routing inside the glyphs made.
#[derive(Debug, Default)]
pub(crate) struct Joined {
    /// The elements, the glyphs' routed.
    pub(crate) elements: Vec<Element>,
    /// The runs that join groups inside a part: their ids, the glyph's id, and the part they lie in.
    pub(crate) joins: Vec<Join>,
    /// The glyphs routed in a try, by their ids.
    pub(crate) tried: BTreeMap<ElementId, Tried>,
    /// `SC-W1131` for the glyphs that keep jumps they would have lost.
    pub(crate) said: Vec<Diagnostic>,
}

/// A run the route of a glyph's part sews that the glyph's own stitches don't: a run joining 2 groups, each
/// time it passes, a run under a column passed twice, and a line's second pass.
#[derive(Clone, Debug)]
pub(crate) struct Join {
    /// Which piece of the route it is.
    pub(crate) key: Key,
    /// The run joining 2 groups it sews, by its place among the part's runs, when it sews one.
    pub(crate) run: Option<usize>,
    /// Its element.
    pub(crate) id: ElementId,
    /// Where the run joining 2 groups it sews starts and ends: places of the route's graph, which another way
    /// must keep.
    pub(crate) ends: Option<[Point; 2]>,
    /// The part it lies in.
    pub(crate) part: Polygon,
}

/// A piece of a glyph's route, or a run joining 2 groups of a part, named by its glyph's id, its part and its
/// place among the part's pieces or runs: the same in each planning of a design, as the route's pieces come
/// in the same order while the runs keep their ends.
pub(crate) type Key = (ElementId, usize, usize);

/// What the thickness of a glyph's plan chose for the runs it refused (`guard`): another way for a run joining
/// 2 groups, and the pieces left out, across which the needle jumps.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Ways {
    /// Another way for a run joining 2 groups, by the run's key.
    pub(crate) paths: BTreeMap<Key, Vec<Point>>,
    /// The pieces left out, by their keys.
    pub(crate) dropped: BTreeSet<Key>,
    /// The glyphs routed, by their ids.
    pub(crate) routed: BTreeSet<ElementId>,
}

impl Ways {
    /// No glyph routed.
    pub(crate) fn new() -> Ways {
        Ways::default()
    }

    /// Whether it changes nothing.
    pub(crate) fn is_empty(&self) -> bool {
        self.paths.is_empty() && self.dropped.is_empty()
    }

    /// These with `more`'s ways and pieces left out.
    pub(crate) fn extend(&mut self, more: Ways) {
        self.paths.extend(more.paths);
        self.dropped.extend(more.dropped);
    }
}

/// How the glyphs of a planning are routed inside them.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Inside<'i> {
    /// Those `Ways::routed` names are routed, as the ways say: a glyph tried alone.
    Tried(&'i Ways),
    /// Each as decided alone.
    Decided(&'i Decided),
}

/// A glyph routed in a try: what digitizing made of it, and its elements routed.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Tried {
    /// What digitizing made of it.
    pub(crate) digitized: Vec<Element>,
    /// Its elements routed.
    pub(crate) made: Vec<Element>,
}

/// `elements`, as digitizing and the order left them, with each of `glyphs`' elements routed inside it as
/// `inside` says, in a design with `settings`; the ids given out are claimed from `taken`. Each glyph has
/// `budget`'s work, and one that needs more is left as it was.
pub(crate) fn joined(
    elements: Vec<Element>,
    glyphs: &[&Element],
    (settings, inside): (&DesignSettings, Inside<'_>),
    taken: &mut Labels,
    budget: &Budget,
) -> Joined {
    let mut out = Joined { elements, ..Joined::default() };
    for glyph in glyphs {
        let mut meter = budget.meter();
        let span = span(&out.elements, glyph);
        let own = span.and_then(|(from, to)| out.elements.get(from..to));
        match inside {
            Inside::Tried(ways) => {
                let (Some(own), Some((from, to)), true) = (own, span, ways.routed.contains(&glyph.id)) else { continue };
                let mut claimed = taken.clone();
                let Ok(Some((made, joins))) = glyph_routed(own, glyph, (settings, ways), &mut claimed, (budget, &mut meter)) else { continue };
                *taken = claimed;
                out.tried.insert(glyph.id.clone(), Tried { digitized: own.to_vec(), made: made.clone() });
                out.elements.splice(from..to, made);
                out.joins.extend(joins);
            }
            Inside::Decided(decided) => {
                let Some(decision) = decided.of(&glyph.id) else { continue };
                let mut applied = false;
                if let (Decision::Routed(routed), Some(own), Some((from, to)), Some(at)) = (decision, own, span, lower_left(glyph)) {
                    let mut claimed = taken.clone();
                    if let Ok(Some(made)) = decided::applied(routed, own, (&glyph.id, at), &mut claimed, &mut meter) {
                        *taken = claimed;
                        out.elements.splice(from..to, made);
                        applied = true;
                    }
                }
                out.said.extend(decided::said(&glyph.id, decision, applied));
            }
        }
    }
    out
}

/// Where `glyph`'s elements lie among `elements`: from the first to past the last, when every one between
/// is the glyph's.
fn span(elements: &[Element], glyph: &Element) -> Option<(usize, usize)> {
    let owned = |element: &Element| of(element.id.as_str(), glyph.id.as_str());
    let from = elements.iter().position(owned)?;
    let to = elements.iter().rposition(owned)? + 1;
    elements.get(from..to)?.iter().all(owned).then_some((from, to))
}

/// Whether the id `id` is one digitizing gave a part of the glyph whose id is `glyph`: the glyph's own, or
/// it with `#` or `~` and more after it.
pub(crate) fn of(id: &str, glyph: &str) -> bool {
    id.strip_prefix(glyph).is_some_and(|rest| rest.is_empty() || rest.starts_with('#') || rest.starts_with('~'))
}

/// The lower left of `element`'s path: its least x and greatest y, y running down.
pub(crate) fn lower_left(element: &Element) -> Option<Point> {
    let (mut x, mut y) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in element.shape.path().points() {
        (x, y) = (x.min(p.x()), y.max(p.y()));
    }
    Point::new(x, y).ok()
}

/// The lower right of `element`'s path, where the next glyph of a line starts: its greatest x and y.
fn lower_right(element: &Element) -> Option<Point> {
    let (mut x, mut y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in element.shape.path().points() {
        (x, y) = (x.max(p.x()), y.max(p.y()));
    }
    Point::new(x, y).ok()
}

/// An element of a glyph, read for routing.
struct Item {
    /// The element, a stroke cut to one subpath where it had several.
    element: Element,
    /// The part it lies in.
    part: usize,
    /// Where it came among the glyph's elements.
    order: usize,
    /// Whether the route takes it: an open stroke.
    routable: bool,
    /// Whether it is a satin column.
    column: bool,
}

/// `own`, the elements of `glyph`, routed inside it from its lower left to the end nearest its lower right,
/// where the next glyph of a line starts. `None` when there is nothing to route.
fn glyph_routed(
    own: &[Element],
    glyph: &Element,
    (settings, ways): (&DesignSettings, &Ways),
    taken: &mut Labels,
    (budget, meter): (&Budget, &mut Meter),
) -> Result<Option<(Vec<Element>, Vec<Join>)>, Exhausted> {
    let Shape::Fill { path, .. } = &glyph.shape else { return Ok(None) };
    let parts = region::build(path, FillRule::NonZero, meter)?.region.parts;
    if parts.is_empty() {
        return Ok(None);
    }
    let items = items(own, &parts, settings, meter)?;
    if !items.iter().any(|item| item.routable) {
        return Ok(None);
    }
    let order = ordered(&items, lower_left(glyph), lower_right(glyph), meter)?;
    let mut made = Vec::new();
    let mut joins = Vec::new();
    let mut count = 0;
    for &(part, entry, exit) in &order {
        let mine: Vec<&Item> = items.iter().filter(|item| item.part == part).collect();
        let first = mine.iter().filter(|item| item.routable).map(|item| item.order).min().unwrap_or(usize::MAX);
        let (before, rest): (Vec<&Item>, Vec<&Item>) = mine.iter().copied().filter(|item| !item.routable).partition(|item| item.order < first);
        made.extend(before.iter().map(|item| item.element.clone()));
        let routables: Vec<&Item> = mine.iter().copied().filter(|item| item.routable).collect();
        let Some(polygon) = parts.get(part) else { continue };
        let key = |k: usize| (glyph.id.clone(), part, k);
        let (pieces, kept, runs) = part_routed(&routables, polygon, (entry, exit), (settings, ways, &key), (budget, meter))?;
        let ends: BTreeMap<usize, [Point; 2]> = runs.into_iter().collect();
        for (at, (element, run, extra)) in pieces.into_iter().enumerate() {
            if ways.dropped.contains(&key(at)) {
                continue;
            }
            count += 1;
            let element = renamed(element, glyph, count, taken, meter)?;
            if extra {
                let ends = run.and_then(|k| ends.get(&k).copied());
                joins.push(Join { key: key(at), run, id: element.id.clone(), ends, part: polygon.clone() });
            }
            made.push(element);
        }
        made.extend(kept);
        made.extend(rest.iter().map(|item| item.element.clone()));
    }
    Ok(Some((made, joins)))
}

/// `element` with an id of its own, the glyph's numbered `count`, as `taken` allows.
fn renamed(mut element: Element, glyph: &Element, count: usize, taken: &mut Labels, meter: &mut Meter) -> Result<Element, Exhausted> {
    if let Some(id) = super::numbered(&glyph.id, count)
        && let Ok(id) = stitchcraft_core::ElementId::new(taken.claim(id.as_str().to_string(), meter)?)
    {
        element.id = id;
    }
    Ok(element)
}

/// The elements `own` of a glyph whose parts are `parts`, read for routing: each stroke cut to one element
/// for each of its subpaths, and each placed in the part that holds its first point, or the nearest.
fn items(own: &[Element], parts: &[Polygon], settings: &DesignSettings, meter: &mut Meter) -> Result<Vec<Item>, Exhausted> {
    let mut items = Vec::new();
    for (order, element) in own.iter().enumerate() {
        meter.charge(1)?;
        let column = stitch_type_of(element, settings).is_some_and(|stitch| stitch.family() == Family::Satin);
        let (Shape::Stroke { path, .. }, false) = (&element.shape, column) else {
            let at = element.shape.path().points().next();
            let part = at.map_or(Ok(0), |at| part_of(parts, at, meter))?;
            let routable = column && matches!(element.shape, Shape::Stroke { .. });
            items.push(Item { element: element.clone(), part, order, routable, column });
            continue;
        };
        for subpath in &path.subpaths {
            meter.charge(1)?;
            let part = part_of(parts, subpath.start, meter)?;
            let routable = !subpath.closed && !subpath.segments.is_empty();
            let mut cut = element.clone();
            if let Shape::Stroke { path, .. } = &mut cut.shape {
                *path = Path { subpaths: vec![subpath.clone()] };
            }
            items.push(Item { element: cut, part, order, routable, column: false });
        }
    }
    Ok(items)
}

/// The part of `parts` that holds `at`, or the one whose outline passes nearest.
fn part_of(parts: &[Polygon], at: Point, meter: &mut Meter) -> Result<usize, Exhausted> {
    let mut best = (f64::INFINITY, 0);
    for (k, part) in parts.iter().enumerate() {
        meter.charge(u64::try_from(part.outline.len()).unwrap_or(u64::MAX))?;
        if part.covers(at) {
            return Ok(k);
        }
        let near = part.rings().flat_map(|ring| ring.windows(2)).fold(f64::INFINITY, |near, side| match side {
            [a, b] => near.min(to_segment(at, *a, *b)),
            _ => near,
        });
        if near < best.0 {
            best = (near, k);
        }
    }
    Ok(best.1)
}

/// The order the parts of a glyph sew in, each with where the needle comes in and where it leaves: of the
/// parts that hold items, the order whose jumps are the shortest in all from `start`, the glyph's lower left,
/// to `next`, its lower right, all orders tried for up to [`ORDERED`] parts and the nearest next past it.
fn ordered(items: &[Item], start: Option<Point>, next: Option<Point>, meter: &mut Meter) -> Result<Vec<(usize, Point, Point)>, Exhausted> {
    // The points of each part where the needle can come in or leave: its items' ends.
    let mut ends: BTreeMap<usize, Vec<Point>> = BTreeMap::new();
    for item in items {
        meter.charge(1)?;
        for subpath in &item.element.shape.path().subpaths {
            let last = subpath.segments.last().and_then(|segment| segment.points().last()).unwrap_or(subpath.start);
            ends.entry(item.part).or_default().extend([subpath.start, last]);
        }
    }
    let held: Vec<usize> = ends.keys().copied().collect();
    let nearest = |from: Point, to: &[Point]| {
        to.iter().copied().fold((f64::INFINITY, from), |best, p| if p.distance(from) < best.0 { (p.distance(from), p) } else { best })
    };
    let cost = |order: &[usize], meter: &mut Meter| -> Result<f64, Exhausted> {
        let mut at = start;
        let mut total = 0.0;
        for part in order {
            meter.charge(1)?;
            let Some(points) = ends.get(part) else { continue };
            if let Some(from) = at {
                let (d, p) = nearest(from, points);
                total += d;
                at = Some(p);
            } else {
                at = points.first().copied();
            }
        }
        if let (Some(from), Some(to)) = (at, next) {
            total += from.distance(to);
        }
        Ok(total)
    };
    let order = if held.len() <= ORDERED {
        let mut best: Option<(f64, Vec<usize>)> = None;
        let mut order = held.clone();
        let mut more = true;
        while more {
            let c = cost(&order, meter)?;
            if best.as_ref().is_none_or(|(b, _)| c < *b) {
                best = Some((c, order.clone()));
            }
            more = next_permutation(&mut order);
        }
        best.map(|(_, order)| order).unwrap_or(held)
    } else {
        let mut left = held;
        let mut order = Vec::new();
        let mut at = start;
        while !left.is_empty() {
            meter.charge(1)?;
            let pick = left
                .iter()
                .enumerate()
                .map(|(k, part)| (k, at.map_or(0.0, |at| ends.get(part).map_or(f64::INFINITY, |points| nearest(at, points).0))))
                .fold((0, f64::INFINITY), |best, (k, d)| if d < best.1 { (k, d) } else { best })
                .0;
            let part = left.remove(pick);
            at = ends.get(&part).and_then(|points| at.map(|at| nearest(at, points).1).or(points.first().copied()));
            order.push(part);
        }
        order
    };
    // Where the needle comes into each part and leaves it.
    let mut out = Vec::new();
    let mut at = start;
    for (k, &part) in order.iter().enumerate() {
        let Some(points) = ends.get(&part) else { continue };
        let entry = at.map_or(points.first().copied(), |at| Some(nearest(at, points).1));
        let toward = order.get(k + 1).and_then(|after| ends.get(after)).and_then(|after| {
            let (_, p) = points.iter().copied().fold((f64::INFINITY, None), |best, p| {
                let d = nearest(p, after).0;
                if d < best.0 { (d, Some(p)) } else { best }
            });
            p
        });
        let rightmost = points.iter().copied().reduce(|best, p| if p.x() > best.x() { p } else { best });
        let exit = toward.or_else(|| next.map(|next| nearest(next, points).1)).or(rightmost);
        let (Some(entry), Some(exit)) = (entry, exit) else { continue };
        out.push((part, entry, exit));
        at = Some(exit);
    }
    Ok(out)
}

/// Rearranges `order` into the next permutation in lexicographic order; false when it was the last.
fn next_permutation(order: &mut [usize]) -> bool {
    let n = order.len();
    let Some(i) = (1..n).rev().find(|&i| order.get(i - 1) < order.get(i)) else { return false };
    let Some(&pivot) = order.get(i - 1) else { return false };
    let Some(j) = (i..n).rev().find(|&j| order.get(j).is_some_and(|&v| v > pivot)) else { return false };
    order.swap(i - 1, j);
    if let Some(tail) = order.get_mut(i..) {
        tail.reverse();
    }
    true
}

/// The routable items `routables` of a part `part`, routed from `entry` to `exit`: the pieces, each with the
/// place among the part's runs of the run it sews when it sews one and whether it is a run the glyph's own
/// stitches don't sew (a [`Join`]), the elements the route left as they were, and the runs given, each by its
/// place with its ends. A run's way is the one `ways` gives for its key, when it gives one. A route that fails
/// leaves them all as they were.
#[allow(clippy::type_complexity)]
fn part_routed(
    routables: &[&Item],
    part: &Polygon,
    (entry, exit): (Point, Point),
    (settings, ways, key): (&DesignSettings, &Ways, &dyn Fn(usize) -> Key),
    (budget, meter): (&Budget, &mut Meter),
) -> Result<(Vec<(Element, Option<usize>, bool)>, Vec<Element>, Vec<(usize, [Point; 2])>), Exhausted> {
    let elements: Vec<Element> = routables.iter().map(|item| item.element.clone()).collect();
    let as_they_were = || (Vec::new(), elements.clone(), Vec::new());
    if elements.is_empty() {
        return Ok(as_they_were());
    }
    let tool = if routables.iter().any(|item| item.column) { Tool::Satins } else { Tool::Runs };
    let places = route::places(&elements, tool, settings, meter)?;
    let mut runs: Vec<(usize, Vec<Point>)> = Vec::new();
    for (k, way) in joining(&places, part, meter)?.into_iter().enumerate() {
        runs.push((k, ways.paths.get(&key(k)).cloned().unwrap_or(way)));
    }
    let count = elements.len();
    let mut given = elements.clone();
    given.extend(runs.iter().filter_map(|(k, run)| stroke(run, &elements, *k)));
    let options = Options { trim: false, preserve_order: false, keep_originals: false, break_up: false };
    let how = Route { tool, options, start: Some(entry), end: Some(exit) };
    let routed = route::route(&given, &how, settings, budget);
    if routed.pieces.is_empty() {
        return Ok(as_they_were());
    }
    let kept = elements.iter().enumerate().filter(|(k, _)| !routed.replaced.contains(k)).map(|(_, element)| element.clone()).collect();
    let run_of = |from: usize| from.checked_sub(count).and_then(|at| runs.get(at)).map(|(k, _)| *k);
    let ends = runs.iter().filter_map(|(k, run)| Some((*k, [*run.first()?, *run.last()?]))).collect();
    // A piece is the glyph's own stitches the first time its element sews, and a run it adds after that, and
    // whenever it runs under a column or along a run joining 2 groups.
    let mut sewn = std::collections::BTreeSet::new();
    let mut out = Vec::with_capacity(routed.pieces.len());
    for piece in routed.pieces {
        meter.charge(1)?;
        let run = run_of(piece.from);
        let again = !sewn.insert(piece.from) && stitch_type_of(&piece.element, settings).is_some_and(|stitch| stitch.family() != Family::Satin);
        out.push((piece.element, run, piece.under || run.is_some() || again));
    }
    Ok((out, kept, ends))
}

/// A stroke along `run`, a run that joins 2 groups, sewn as a running stitch with the first of `elements`'
/// thread, its id numbered past theirs.
fn stroke(run: &[Point], elements: &[Element], k: usize) -> Option<Element> {
    let first = elements.first()?;
    let (&start, rest) = run.split_first()?;
    let path = Path { subpaths: vec![Subpath { start, segments: rest.iter().map(|&p| Segment::Line(p)).collect(), closed: false }] };
    let width = Mm::new(stitchcraft_plan::thickness::THREAD).ok()?;
    Some(Element {
        id: super::numbered(&first.id, 10_000 + k)?,
        name: None,
        shape: Shape::Stroke { path, width, join: design::Join::Round, cap: Cap::Round },
        params: ParamSet::new(),
        automatic: false,
        lettered: first.lettered,
        hints: Hints::default(),
        clips: Vec::new(),
        thread: first.thread.clone(),
    })
}

/// The runs inside `part` that join the groups of `places`, each element's places: a minimum spanning tree
/// of the groups, places that are the same to the last bit joining their elements, each edge between the
/// nearest places of 2 groups and drawn along the shortest way inside the part.
fn joining(places: &[Option<Vec<Point>>], part: &Polygon, meter: &mut Meter) -> Result<Vec<Vec<Point>>, Exhausted> {
    // The groups: elements that share a place.
    let mut group: Vec<usize> = (0..places.len()).collect();
    let mut seen: BTreeMap<(u64, u64), usize> = BTreeMap::new();
    for (k, own) in places.iter().enumerate() {
        for p in own.iter().flatten() {
            meter.charge(1)?;
            match seen.get(&(p.x().to_bits(), p.y().to_bits())) {
                Some(&other) => union(&mut group, k, other),
                None => {
                    seen.insert((p.x().to_bits(), p.y().to_bits()), k);
                }
            }
        }
    }
    let mut members: BTreeMap<usize, Vec<Point>> = BTreeMap::new();
    for (k, own) in places.iter().enumerate() {
        let Some(own) = own else { continue };
        let root = find(&mut group, k);
        members.entry(root).or_default().extend(own.iter().copied());
    }
    let keys: Vec<usize> = members.keys().copied().collect();
    if keys.len() < 2 {
        return Ok(Vec::new());
    }
    // Every pair of groups, by the distance between their nearest places.
    let mut edges: Vec<(f64, usize, usize, Point, Point)> = Vec::new();
    for (i, a) in keys.iter().enumerate() {
        for b in keys.iter().skip(i + 1) {
            let (Some(pa), Some(pb)) = (members.get(a), members.get(b)) else { continue };
            let mut best = (f64::INFINITY, Point::ORIGIN, Point::ORIGIN);
            for &p in pa {
                meter.charge(u64::try_from(pb.len()).unwrap_or(u64::MAX))?;
                for &q in pb {
                    let d = p.distance(q);
                    if d < best.0 {
                        best = (d, p, q);
                    }
                }
            }
            edges.push((best.0, *a, *b, best.1, best.2));
        }
    }
    edges.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)).then(x.2.cmp(&y.2)));
    let grid = Grid::of(part, meter)?;
    let mut tree: Vec<usize> = (0..=keys.iter().copied().max().unwrap_or(0)).collect();
    let mut runs = Vec::new();
    for (_, a, b, p, q) in edges {
        meter.charge(1)?;
        if find(&mut tree, a) == find(&mut tree, b) {
            continue;
        }
        let Some(way) = grid.way(p, q, meter)? else { continue };
        union(&mut tree, a, b);
        runs.push(way);
    }
    Ok(runs)
}

/// The root of `k` among the groups `group`.
fn find(group: &mut [usize], mut k: usize) -> usize {
    while let Some(&up) = group.get(k) {
        if up == k {
            break;
        }
        if let Some(&upper) = group.get(up)
            && let Some(slot) = group.get_mut(k)
        {
            *slot = upper;
        }
        k = up;
    }
    k
}

/// `a`'s group and `b`'s joined.
fn union(group: &mut [usize], a: usize, b: usize) {
    let (ra, rb) = (find(group, a), find(group, b));
    if let Some(slot) = group.get_mut(ra.max(rb)) {
        *slot = ra.min(rb);
    }
}
