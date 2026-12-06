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
//! 4. The parts are put in the order whose jumps are the shortest in all, from the glyph's lower left to the
//!    next glyph's lower left: a glyph sews from its lower left and ends nearest the next. The jumps between
//!    parts are locked at both ends by plan assembly, as every jump is.
//!
//! A run joining 2 groups can be refused by the thickness it adds (`crate::pipeline`, `REQ-FONT-050`); the
//! groups it joined then jump, and `SC-W1131` says so.
//!
//! **Bounded.** Every loop charges the budget's meter, and a glyph whose routing runs out of work is left as
//! digitizing made it.

use std::collections::BTreeMap;

use stitchcraft_core::{Budget, Exhausted, Labels, Meter, Mm, Point};
use stitchcraft_params::{Family, ParamSet};

use crate::design::{self, Cap, DesignSettings, Element, FillRule, Hints, Path, Segment, Shape, Subpath};
use crate::generate::stitch_type_of;
use crate::normalize::region::{self, Polygon};
use crate::route::{self, Options, Route, Tool};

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
}

/// A run that joins 2 groups of a glyph's part.
#[derive(Clone, Debug)]
pub(crate) struct Join {
    /// The run's element.
    pub(crate) id: stitchcraft_core::ElementId,
    /// The glyph's element.
    pub(crate) glyph: stitchcraft_core::ElementId,
}

/// `elements`, as digitizing and the order left them, with each of `glyphs`' elements routed inside it as the
/// module's docs say, in a design with `settings`; the ids given out are claimed from `taken`. Each glyph
/// has `budget`'s work, and one that needs more is left as it was.
pub(crate) fn joined(elements: Vec<Element>, glyphs: &[&Element], settings: &DesignSettings, taken: &mut Labels, budget: &Budget) -> Joined {
    let mut out = Joined { elements, joins: Vec::new() };
    for (k, glyph) in glyphs.iter().enumerate() {
        let next = glyphs.get(k + 1).and_then(|next| lower_left(next));
        let Some((from, to)) = span(&out.elements, glyph) else { continue };
        let Some(own) = out.elements.get(from..to) else { continue };
        let mut meter = budget.meter();
        let mut claimed = taken.clone();
        let Ok(Some((made, joins))) = glyph_routed(own, glyph, next, settings, &mut claimed, (budget, &mut meter)) else { continue };
        *taken = claimed;
        out.elements.splice(from..to, made);
        out.joins.extend(joins);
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
fn lower_left(element: &Element) -> Option<Point> {
    let points = element.shape.path().points();
    let (mut x, mut y) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in points {
        (x, y) = (x.min(p.x()), y.max(p.y()));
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

/// `own`, the elements of `glyph`, routed inside it; the needle goes on to `next`. `None` when there is
/// nothing to route.
fn glyph_routed(
    own: &[Element],
    glyph: &Element,
    next: Option<Point>,
    settings: &DesignSettings,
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
    let order = ordered(&items, &parts, lower_left(glyph), next, meter)?;
    let mut made = Vec::new();
    let mut joins = Vec::new();
    let mut count = 0;
    for &(part, entry, exit) in &order {
        let mine: Vec<&Item> = items.iter().filter(|item| item.part == part).collect();
        let first = mine.iter().filter(|item| item.routable).map(|item| item.order).min().unwrap_or(usize::MAX);
        let (before, rest): (Vec<&Item>, Vec<&Item>) = mine.iter().copied().filter(|item| !item.routable).partition(|item| item.order < first);
        made.extend(before.iter().map(|item| item.element.clone()));
        let routables: Vec<&Item> = mine.iter().copied().filter(|item| item.routable).collect();
        let (pieces, kept) = part_routed(&routables, parts.get(part), (entry, exit), settings, (budget, meter))?;
        for (element, join) in pieces {
            count += 1;
            let element = renamed(element, glyph, count, taken, meter)?;
            if join {
                joins.push(Join { id: element.id.clone(), glyph: glyph.id.clone() });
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

/// How far `p` lies from the segment from `a` to `b`.
fn to_segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 { (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (a.x() + t * dx - p.x(), a.y() + t * dy - p.y());
    (x * x + y * y).sqrt()
}

/// The order the parts of a glyph sew in, each with where the needle comes in and where it leaves: of the
/// parts that hold items, the order whose jumps are the shortest in all from `start`, the glyph's lower left,
/// to `next`, the next glyph's, all orders tried for up to [`ORDERED`] parts and the nearest next past it.
fn ordered(items: &[Item], parts: &[Polygon], start: Option<Point>, next: Option<Point>, meter: &mut Meter) -> Result<Vec<(usize, Point, Point)>, Exhausted> {
    // The points of each part where the needle can come in or leave: its items' ends.
    let mut ends: BTreeMap<usize, Vec<Point>> = BTreeMap::new();
    for item in items {
        meter.charge(1)?;
        for subpath in &item.element.shape.path().subpaths {
            let last = subpath.segments.last().and_then(|segment| segment.points().last()).unwrap_or(subpath.start);
            ends.entry(item.part).or_default().extend([subpath.start, last]);
        }
    }
    let _ = parts;
    let held: Vec<usize> = ends.keys().copied().collect();
    let nearest = |from: Point, to: &[Point]| to.iter().copied().fold((f64::INFINITY, from), |best, p| if p.distance(from) < best.0 { (p.distance(from), p) } else { best });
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
        let exit = toward.or_else(|| next.map(|next| nearest(next, points).1)).or(points.last().copied());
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

/// The routable items `routables` of a part `part`, routed from `entry` to `exit`: the pieces, each with
/// whether it is a run that joins 2 groups, and the elements the route left as they were. A route that fails
/// leaves them all as they were.
fn part_routed(
    routables: &[&Item],
    part: Option<&Polygon>,
    (entry, exit): (Point, Point),
    settings: &DesignSettings,
    (budget, meter): (&Budget, &mut Meter),
) -> Result<(Vec<(Element, bool)>, Vec<Element>), Exhausted> {
    let elements: Vec<Element> = routables.iter().map(|item| item.element.clone()).collect();
    let as_they_were = || (Vec::new(), elements.clone());
    let (Some(part), false) = (part, elements.is_empty()) else { return Ok(as_they_were()) };
    let tool = if routables.iter().any(|item| item.column) { Tool::Satins } else { Tool::Runs };
    let places = route::places(&elements, tool, settings, meter)?;
    let runs = joining(&places, part, meter)?;
    let count = elements.len();
    let mut given = elements.clone();
    given.extend(runs.iter().enumerate().filter_map(|(k, run)| stroke(run, &elements, k)));
    let options = Options { trim: false, preserve_order: false, keep_originals: false, break_up: false };
    let how = Route { tool, options, start: Some(entry), end: Some(exit) };
    let routed = route::route(&given, &how, settings, budget);
    if routed.pieces.is_empty() {
        return Ok(as_they_were());
    }
    let kept = elements.iter().enumerate().filter(|(k, _)| !routed.replaced.contains(k)).map(|(_, element)| element.clone()).collect();
    Ok((routed.pieces.into_iter().map(|piece| (piece.element, piece.from >= count)).collect(), kept))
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
    let roots: Vec<usize> = (0..places.len()).filter(|&k| places.get(k).is_some_and(Option::is_some)).map(|k| find(&mut group, k)).collect();
    let mut members: BTreeMap<usize, Vec<Point>> = BTreeMap::new();
    for (k, own) in places.iter().enumerate() {
        let Some(own) = own else { continue };
        let root = find(&mut group, k);
        members.entry(root).or_default().extend(own.iter().copied());
    }
    let _ = roots;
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

/// The cells of a part, [`CELL`] wide, that a run may pass through: those whose middle lies inside the part
/// or within [`REACH`] of its outline.
pub(crate) struct Grid {
    origin: Point,
    across: usize,
    rows: usize,
    open: Vec<bool>,
}

impl Grid {
    /// The grid of `part`, a unit of work for each cell and each side of its rings for each cell near them.
    pub(crate) fn of(part: &Polygon, meter: &mut Meter) -> Result<Grid, Exhausted> {
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &part.outline {
            (min_x, min_y, max_x, max_y) = (min_x.min(p.x()), min_y.min(p.y()), max_x.max(p.x()), max_y.max(p.y()));
        }
        let origin = Point::new(min_x - REACH - CELL, min_y - REACH - CELL).unwrap_or(Point::ORIGIN);
        let count = |span: f64| if span.is_finite() && span > 0.0 { (span / CELL).ceil() as usize + 1 } else { 1 };
        let (across, rows) = (count(max_x - min_x + 2.0 * (REACH + CELL)), count(max_y - min_y + 2.0 * (REACH + CELL)));
        let cells = across.saturating_mul(rows);
        meter.charge(u64::try_from(cells).unwrap_or(u64::MAX))?;
        let sides: Vec<[Point; 2]> = part.rings().flat_map(|ring| ring.windows(2)).filter_map(|side| side.try_into().ok()).collect();
        let mut open = Vec::with_capacity(cells);
        for cell in 0..cells {
            let at = Self::middle(origin, across, cell);
            let inside = part.covers(at);
            let near = !inside && {
                meter.charge(u64::try_from(sides.len()).unwrap_or(u64::MAX))?;
                sides.iter().any(|&[a, b]| to_segment(at, a, b) <= REACH)
            };
            open.push(inside || near);
        }
        Ok(Grid { origin, across, rows, open })
    }

    fn middle(origin: Point, across: usize, cell: usize) -> Point {
        let (row, column) = (cell / across.max(1), cell % across.max(1));
        Point::new(origin.x() + (column as f64 + 0.5) * CELL, origin.y() + (row as f64 + 0.5) * CELL).unwrap_or(origin)
    }

    fn cell(&self, p: Point) -> Option<usize> {
        let (column, row) = ((p.x() - self.origin.x()) / CELL, (p.y() - self.origin.y()) / CELL);
        if !(column >= 0.0 && row >= 0.0) {
            return None;
        }
        let (column, row) = (column as usize, row as usize);
        (column < self.across && row < self.rows).then_some(row * self.across + column)
    }

    fn is_open(&self, p: Point) -> bool {
        self.cell(p).is_some_and(|cell| self.open.get(cell).copied().unwrap_or(false))
    }

    /// Whether the straight line from `a` to `b` keeps to open cells, sampled a fifth of a cell apart.
    fn clear(&self, a: Point, b: Point, meter: &mut Meter) -> Result<bool, Exhausted> {
        let steps = (a.distance(b) / (CELL / 5.0)).ceil().max(1.0) as usize;
        meter.charge(u64::try_from(steps).unwrap_or(u64::MAX))?;
        Ok((0..=steps).all(|k| {
            let t = k as f64 / steps as f64;
            Point::new(a.x() + (b.x() - a.x()) * t, a.y() + (b.y() - a.y()) * t).is_ok_and(|p| self.is_open(p))
        }))
    }

    /// The shortest way from `a` to `b` through the open cells, pulled straight: its corners, from `a` to
    /// `b`. `None` when the cells don't join them.
    pub(crate) fn way(&self, a: Point, b: Point, meter: &mut Meter) -> Result<Option<Vec<Point>>, Exhausted> {
        if self.clear(a, b, meter)? {
            return Ok(Some(vec![a, b]));
        }
        let (Some(from), Some(to)) = (self.cell(a), self.cell(b)) else { return Ok(None) };
        let cells = self.open.len();
        let mut best = vec![f64::INFINITY; cells];
        let mut back = vec![usize::MAX; cells];
        let mut queue: std::collections::BTreeSet<(u64, usize)> = std::collections::BTreeSet::new();
        if let Some(slot) = best.get_mut(from) {
            *slot = 0.0;
        }
        queue.insert((0, from));
        while let Some((_, cell)) = queue.pop_first() {
            meter.charge(8)?;
            if cell == to {
                break;
            }
            let here = best.get(cell).copied().unwrap_or(f64::INFINITY);
            let (row, column) = ((cell / self.across) as i64, (cell % self.across) as i64);
            for (dr, dc) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
                let (r, c) = (row + dr, column + dc);
                if r < 0 || c < 0 || r as usize >= self.rows || c as usize >= self.across {
                    continue;
                }
                let near = r as usize * self.across + c as usize;
                if !self.open.get(near).copied().unwrap_or(false) && near != to {
                    continue;
                }
                let step = if dr != 0 && dc != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
                let cost = here + step;
                if best.get(near).is_some_and(|&old| cost < old) {
                    if let Some(slot) = best.get_mut(near) {
                        *slot = cost;
                    }
                    if let Some(slot) = back.get_mut(near) {
                        *slot = cell;
                    }
                    queue.insert(((cost * 1000.0) as u64, near));
                }
            }
        }
        if back.get(to).is_none_or(|&b| b == usize::MAX) && from != to {
            return Ok(None);
        }
        let mut cells_back = vec![to];
        let mut at = to;
        while at != from {
            meter.charge(1)?;
            let Some(&up) = back.get(at) else { return Ok(None) };
            if up == usize::MAX {
                return Ok(None);
            }
            cells_back.push(up);
            at = up;
        }
        cells_back.reverse();
        let mut points: Vec<Point> = vec![a];
        points.extend(cells_back.iter().skip(1).take(cells_back.len().saturating_sub(2)).map(|&cell| Self::middle(self.origin, self.across, cell)));
        points.push(b);
        // Pulled straight: from each corner kept, on to the farthest the straight line reaches.
        let mut pulled = vec![a];
        let mut k = 0;
        while k + 1 < points.len() {
            let mut far = k + 1;
            let anchor = points.get(k).copied().unwrap_or(a);
            for j in (k + 2..points.len()).rev() {
                let Some(&p) = points.get(j) else { continue };
                if self.clear(anchor, p, meter)? {
                    far = j;
                    break;
                }
            }
            if let Some(&p) = points.get(far) {
                pulled.push(p);
            }
            k = far;
        }
        Ok(Some(pulled))
    }
}
