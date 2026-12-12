//! Routing inside a glyph (M15.8, `REQ-FONT-050` to `REQ-FONT-054`; `docs/src/design/fonts.md` › Routing
//! inside a glyph).
//!
//! **Why.** Digitized one part at a time, a glyph of a font file sews its columns and lines in the order the
//! rules made them, and the needle jumps from the end of one to the start of the next: 2.8 jumps a glyph at
//! 25 mm in the corpus, each a thread cut by hand after sewing. Most of them join pieces of one connected part
//! of the glyph, where a run inside the glyph can carry the needle instead.
//!
//! **How.** Routing is one function of the engine (ADR-0017), so this module routes nothing itself. A glyph is
//! routed once, alone in its frame, from the elements digitizing made of it (`super::framed`). It finds the
//! glyph's connected parts, the areas of its outline that touch, and gives each part's columns and lines to
//! [`crate::route::route`], with the strokes that join them inside the part, which show the route where the
//! needle may travel:
//!
//! 1. A stroke of several subpaths is given as one stroke for each, and a fill, or a stroke whose subpath
//!    closes, stays as it is in its part.
//! 2. The pieces that meet end to end are groups. In each part, the groups are joined by the shortest set of
//!    runs inside the part that joins them all, a minimum spanning tree: each run from a place where the route
//!    can go on one group to one on the other, the nearest 2, along the shortest way inside the part.
//! 3. Each part is routed with Auto-Route Satin Columns when it has a column, and else with Auto-Route Running
//!    Stitch, without trims, from where the needle comes in to where it leaves for the next part. A piece the
//!    route passes twice sews first under what sews after it, and a line passed twice sews twice.
//! 4. The parts are put in the order whose jumps are the shortest in all, from the glyph's lower left in its
//!    frame to its lower right: text set left to right goes on from there. Nothing outside the glyph moves
//!    its route. The jumps between parts are locked at both ends by plan assembly, as every jump is.
//!
//! Whether the route is kept is decided from plans of the glyph alone (`crate::pipeline`).
//!
//! **Bounded.** Every loop charges the budget's meter, and a glyph whose routing runs out of work is left as
//! digitizing made it.

use std::collections::BTreeMap;

use stitchcraft_core::{Budget, ElementId, Exhausted, Labels, Meter, Mm, Point};
use stitchcraft_params::{Family, ParamSet};

use super::grid::Grid;
use crate::design::{self, Cap, DesignSettings, Element, FillRule, Hints, Path, Segment, Shape, Subpath};
use crate::generate::stitch_type_of;
use crate::normalize::region::{self, Polygon};
use crate::normalize::stroke::distance_to_segment;
use crate::route::{self, Options, Route, Tool};

/// The most parts of a glyph whose orders are all tried; past it, each next part is the nearest.
const ORDERED: usize = 6;

/// A piece of a glyph's route that the glyph's own stitches don't sew: a run joining 2 groups, each time it
/// passes, a run under a column passed twice, and a line's second pass.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Join {
    /// Its element.
    pub(crate) id: ElementId,
    /// Whether it sews a run joining 2 groups.
    pub(crate) run: bool,
}

/// `own`, the elements digitizing made of `glyph` alone in its frame, routed inside it as the module's docs
/// say, in a design with `settings`, within `budget`'s work: the elements, and the pieces the route adds.
/// `None` when there is nothing to route, or the work runs out.
pub(crate) fn routed(own: &[Element], glyph: &Element, settings: &DesignSettings, budget: &Budget) -> Option<Routed> {
    let mut meter = budget.meter();
    let mut taken = Labels::default();
    for element in own.iter().chain([glyph]) {
        taken.claim(element.id.as_str().to_string(), &mut meter).ok()?;
    }
    glyph_routed(own, glyph, settings, &mut taken, (budget, &mut meter)).ok().flatten()
}

/// A glyph's elements routed inside it, and the pieces the route adds.
pub(crate) type Routed = (Vec<Element>, Vec<Join>);

/// `own`, the elements of `glyph`, routed inside it from its lower left to the end nearest its lower right.
/// `None` when there is nothing to route.
fn glyph_routed(
    own: &[Element],
    glyph: &Element,
    settings: &DesignSettings,
    taken: &mut Labels,
    (budget, meter): (&Budget, &mut Meter),
) -> Result<Option<Routed>, Exhausted> {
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
        let (pieces, kept) = part_routed(&routables, polygon, (entry, exit), settings, (budget, meter))?;
        for (element, run, extra) in pieces {
            count += 1;
            let element = renamed(element, glyph, count, taken, meter)?;
            if extra {
                joins.push(Join { id: element.id.clone(), run });
            }
            made.push(element);
        }
        made.extend(kept);
        made.extend(rest.iter().map(|item| item.element.clone()));
    }
    Ok(Some((made, joins)))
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

/// `element` with an id of its own, the glyph's numbered `count`, as `taken` allows.
fn renamed(mut element: Element, glyph: &Element, count: usize, taken: &mut Labels, meter: &mut Meter) -> Result<Element, Exhausted> {
    if let Some(id) = crate::auto::numbered(&glyph.id, count)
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
            // Only a stroke is ever a satin column.
            let routable = column;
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
        let near = part
            .rings()
            .flat_map(|ring| ring.iter().zip(ring.iter().skip(1)))
            .fold(f64::INFINITY, |near, (a, b)| near.min(distance_to_segment(at, *a, *b)));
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

/// The routable items `routables` of a part `part`, routed from `entry` to `exit` in a design with
/// `settings`: the pieces, each with whether it sews a run joining 2 groups and whether it is a piece the
/// glyph's own stitches don't sew (a [`Join`]), and the elements the route left as they were. A route that
/// fails leaves them all as they were.
#[allow(clippy::type_complexity)]
fn part_routed(
    routables: &[&Item],
    part: &Polygon,
    (entry, exit): (Point, Point),
    settings: &DesignSettings,
    (budget, meter): (&Budget, &mut Meter),
) -> Result<(Vec<(Element, bool, bool)>, Vec<Element>), Exhausted> {
    let elements: Vec<Element> = routables.iter().map(|item| item.element.clone()).collect();
    if elements.is_empty() {
        return Ok((Vec::new(), elements));
    }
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
        return Ok((Vec::new(), elements));
    }
    let kept = elements.iter().enumerate().filter(|(k, _)| !routed.replaced.contains(k)).map(|(_, element)| element.clone()).collect();
    // A piece is the glyph's own stitches the first time its element sews, and a run it adds after that, and
    // whenever it runs under a column or along a run joining 2 groups.
    let mut sewn = std::collections::BTreeSet::new();
    let mut out = Vec::with_capacity(routed.pieces.len());
    for piece in routed.pieces {
        meter.charge(1)?;
        let run = piece.from >= count;
        let again = !sewn.insert(piece.from) && stitch_type_of(&piece.element, settings).is_some_and(|stitch| stitch.family() != Family::Satin);
        // EXPERIMENT (x/small-letters, `SC_X_RUNS_OWN`): a glyph's run sewn twice by the route is sewn under,
        // then on top, and the piece on top is the stretch's own stitches whatever the element sewed before:
        // counted per element, a stretch whose under and top pieces both count as added can be left out whole.
        #[allow(clippy::disallowed_methods)]
        let again = again && std::env::var("SC_X_RUNS_OWN").is_err();
        out.push((piece.element, run, piece.under || run || again));
    }
    Ok((out, kept))
}

/// A stroke along `run`, a run that joins 2 groups, sewn as a running stitch with the first of `elements`'
/// thread, its id numbered past theirs.
fn stroke(run: &[Point], elements: &[Element], k: usize) -> Option<Element> {
    let first = elements.first()?;
    let (&start, rest) = run.split_first()?;
    let path = Path { subpaths: vec![Subpath { start, segments: rest.iter().map(|&p| Segment::Line(p)).collect(), closed: false }] };
    let width = Mm::new(stitchcraft_plan::thickness::THREAD).ok()?;
    Some(Element {
        id: crate::auto::numbered(&first.id, 10_000 + k)?,
        name: None,
        shape: Shape::Stroke { path, width, join: design::Join::Round, cap: Cap::Round },
        params: ParamSet::new(),
        automatic: false,
        lettered: first.lettered.clone(),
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

#[cfg(test)]
mod tests {
    use stitchcraft_plan::{Rgb, Thread};

    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    fn line(points: &[(f64, f64)], closed: bool) -> Subpath {
        let (first, rest) = points.split_first().unwrap();
        Subpath { start: p(first.0, first.1), segments: rest.iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(), closed }
    }

    fn element(id: &str, shape: Shape) -> Element {
        Element {
            id: ElementId::new(id).unwrap(),
            name: None,
            shape,
            thread: Thread::new(Rgb::new(0, 0, 0)),
            params: ParamSet::default(),
            automatic: false,
            lettered: None,
            hints: Hints::default(),
            clips: Vec::new(),
        }
    }

    /// A running stitch through `points`.
    fn run(id: &str, points: &[(f64, f64)]) -> Element {
        element(id, Shape::stroke(Path { subpaths: vec![line(points, false)] }))
    }

    /// A fill of the rings `rings`.
    fn fill(id: &str, rings: &[&[(f64, f64)]]) -> Element {
        let path = Path { subpaths: rings.iter().map(|ring| line(ring, true)).collect() };
        element(id, Shape::Fill { path, rule: FillRule::NonZero, gradient: None })
    }

    fn routed_in(own: &[Element], glyph: &Element) -> Option<Routed> {
        routed(own, glyph, &DesignSettings::default(), &Budget::DEFAULT)
    }

    /// A square glyph 10 mm wide on its baseline.
    const SQUARE: &[(f64, f64)] = &[(0.0, 0.0), (10.0, 0.0), (10.0, -10.0), (0.0, -10.0)];

    #[test]
    fn req_font_050_a_glyph_of_no_area_or_with_no_open_line_is_left_as_digitized() {
        let across = run("a", &[(1.0, -5.0), (9.0, -5.0)]);
        assert!(routed_in(std::slice::from_ref(&across), &fill("g", &[SQUARE])).is_some());
        assert_eq!(routed_in(&[across], &fill("g", &[&[(0.0, 0.0), (5.0, 0.0), (10.0, 0.0)]])), None);
        let ring = element("r", Shape::stroke(Path { subpaths: vec![line(&[(2.0, -2.0), (8.0, -2.0), (8.0, -8.0)], true)] }));
        assert_eq!(routed_in(&[fill("f", &[SQUARE]), ring], &fill("g", &[SQUARE])), None);
    }

    #[test]
    fn req_font_050_an_element_the_route_leaves_out_stays_as_it_was() {
        let glyph = fill("g", &[SQUARE]);
        // A line of no length is routable as drawn, and the route leaves it out.
        let dot = run("dot", &[(5.0, -2.0), (5.0, -2.0)]);
        assert_eq!(routed_in(std::slice::from_ref(&dot), &glyph), Some((vec![dot.clone()], Vec::new())));
        let small = fill("f", &[&[(2.0, -8.0), (4.0, -8.0), (4.0, -6.0), (2.0, -6.0)]]);
        let (made, _) = routed_in(&[run("a", &[(1.0, -5.0), (9.0, -5.0)]), dot.clone(), small.clone()], &glyph).unwrap();
        let ids: Vec<&str> = made.iter().map(|element| element.id.as_str()).collect();
        assert!(ids.first().is_some_and(|id| id.starts_with("g")), "{ids:?}");
        assert_eq!(made.iter().filter(|element| **element == dot).count(), 1, "{ids:?}");
        assert_eq!(made.last(), Some(&small), "{ids:?}");
    }

    #[test]
    fn req_font_050_past_6_parts_each_next_part_is_the_nearest() {
        let lefts = [12.0, 0.0, 18.0, 6.0, 3.0, 15.0, 9.0];
        let stems: Vec<Vec<(f64, f64)>> = lefts.iter().map(|&x| vec![(x, 0.0), (x + 1.0, 0.0), (x + 1.0, -10.0), (x, -10.0)]).collect();
        let rings: Vec<&[(f64, f64)]> = stems.iter().map(Vec::as_slice).collect();
        let own: Vec<Element> = lefts.iter().enumerate().map(|(k, &x)| run(&format!("s{k}"), &[(x + 0.5, -1.0), (x + 0.5, -9.0)])).collect();
        let (made, _) = routed_in(&own, &fill("g", &rings)).unwrap();
        let mut xs: Vec<f64> = made.iter().filter_map(|element| element.shape.path().points().next()).map(|at| at.x()).collect();
        xs.dedup();
        assert_eq!(xs, [0.5, 3.5, 6.5, 9.5, 12.5, 15.5, 18.5]);
        // Each piece is the glyph's, numbered in the order it sews.
        let ids: Vec<&str> = made.iter().map(|element| element.id.as_str()).collect();
        let numbered: Vec<ElementId> = (1..=made.len()).map(|k| crate::auto::numbered(&ElementId::new("g").unwrap(), k).unwrap()).collect();
        assert_eq!(ids, numbered.iter().map(ElementId::as_str).collect::<Vec<_>>());
    }

    #[test]
    fn req_font_050_the_parts_sew_in_the_order_whose_jumps_are_shortest() {
        let item = |part: usize, x: f64| Item { element: run("a", &[(x, 0.0), (x, -10.0)]), part, order: part, routable: true, column: false };
        let items = [item(0, 0.0), item(1, 10.0), item(2, 5.0)];
        let order = ordered(&items, Some(p(0.0, 0.0)), None, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(order.iter().map(|&(part, ..)| part).collect::<Vec<_>>(), [0, 2, 1]);
    }

    /// The parts of the glyph of the rings `rings`.
    fn parts(rings: &[&[(f64, f64)]]) -> Vec<Polygon> {
        let path = fill("g", rings).shape.path().clone();
        region::build(&path, FillRule::NonZero, &mut Budget::DEFAULT.meter()).unwrap().region.parts
    }

    #[test]
    fn req_font_054_a_line_outside_every_part_belongs_to_the_nearest() {
        let parts = parts(&[&[(0.0, 0.0), (2.0, 0.0), (2.0, -2.0), (0.0, -2.0)], &[(10.0, 0.0), (12.0, 0.0), (12.0, -2.0), (10.0, -2.0)]]);
        let right = parts.iter().position(|part| part.outline.iter().any(|at| at.x() > 9.0)).unwrap();
        let mut meter = Budget::DEFAULT.meter();
        assert_eq!(part_of(&parts, p(8.0, -1.0), &mut meter).unwrap(), right);
        assert_eq!(part_of(&parts, p(4.0, -1.0), &mut meter).unwrap(), 1 - right);
        assert_eq!(part_of(&parts, p(11.0, -1.0), &mut meter).unwrap(), right);
    }

    #[test]
    fn req_font_050_runs_join_the_groups_by_the_shortest_set() {
        let parts = parts(&[SQUARE]);
        let line = |a: (f64, f64), b: (f64, f64)| Some(vec![p(a.0, a.1), p(b.0, b.1)]);
        // A and D share a place, so they are one group: 3 groups in a row, joined by 2 runs.
        let places =
            [line((1.0, -5.0), (3.0, -5.0)), line((5.0, -5.0), (7.0, -5.0)), None, line((9.0, -5.0), (9.5, -5.0)), line((3.0, -5.0), (3.0, -8.0))];
        let runs = joining(&places, &parts[0], &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(runs, [vec![p(3.0, -5.0), p(5.0, -5.0)], vec![p(7.0, -5.0), p(9.0, -5.0)]]);
    }

    /// A satin column between x = `left` and `left` + 0.8, from y = -9 to y = -2, with a rung across it.
    fn column(id: &str, left: f64) -> Element {
        let right = left + 0.8;
        let rails = [
            line(&[(left, -9.0), (left, -2.0)], false),
            line(&[(right, -9.0), (right, -2.0)], false),
            line(&[(left - 0.5, -5.0), (right + 0.5, -5.0)], false),
        ];
        let mut column = element(id, Shape::stroke(Path { subpaths: rails.to_vec() }));
        column.params.set("satin_column", "true");
        column
    }

    #[test]
    fn req_font_050_columns_apart_in_one_part_are_joined_by_a_run_inside_it() {
        let u: &[(f64, f64)] = &[(0.0, 0.0), (12.0, 0.0), (12.0, -10.0), (11.0, -10.0), (11.0, -1.0), (1.0, -1.0), (1.0, -10.0), (0.0, -10.0)];
        let (made, joins) = routed_in(&[column("a", 0.1), column("b", 11.1)], &fill("g", &[u])).unwrap();
        let runs: Vec<&Join> = joins.iter().filter(|join| join.run).collect();
        assert!(!runs.is_empty(), "{joins:?}");
        for join in runs {
            let run = made.iter().find(|element| element.id == join.id).unwrap();
            assert!(run.shape.path().points().any(|at| at.y() > -2.0), "the run goes along the U's foot: {run:?}");
        }
    }

    #[test]
    fn req_font_050_parts_with_no_start_begin_at_the_first_end_of_the_first_part() {
        let item = |part: usize, points: &[(f64, f64)]| Item { element: run("a", points), part, order: part, routable: true, column: false };
        let items = [item(0, &[(0.0, 0.0), (0.0, -10.0)]), item(1, &[(5.0, -2.0), (5.0, -10.0)])];
        let order = ordered(&items, None, None, &mut Budget::DEFAULT.meter()).unwrap();
        // The first part leaves toward the second, and the last leaves at its rightmost end, the first of a tie.
        assert_eq!(order, [(0, p(0.0, 0.0), p(0.0, -10.0)), (1, p(5.0, -10.0), p(5.0, -2.0))]);
    }

    /// An item of the part `part`, `order`th among the glyph's elements, a running stitch through `points`.
    fn at_part(part: usize, points: &[(f64, f64)]) -> Item {
        Item { element: run("a", points), part, order: part, routable: true, column: false }
    }

    #[test]
    fn req_font_050_a_glyph_starts_at_its_lower_left_and_ends_toward_its_lower_right() {
        let glyph = fill("g", &[&[(1.5, -0.5), (9.5, -2.5), (8.25, -12.5), (3.75, -11.0)]]);
        assert_eq!(lower_left(&glyph), Some(p(1.5, -0.5)));
        assert_eq!(lower_right(&glyph), Some(p(9.5, -0.5)));
    }

    #[test]
    fn req_font_054_a_line_as_near_2_parts_belongs_to_the_first() {
        let parts = parts(&[&[(1.5, -1.5), (3.5, -1.5), (3.5, -3.5), (1.5, -3.5)], &[(7.5, -1.5), (9.5, -1.5), (9.5, -3.5), (7.5, -3.5)]]);
        assert_eq!(part_of(&parts, p(5.5, -2.5), &mut Budget::DEFAULT.meter()).unwrap(), 0);
    }

    #[test]
    fn req_font_050_the_needle_comes_in_at_the_first_of_2_ends_as_near_and_leaves_at_the_rightmost() {
        // Both ends lie 5 mm from the start.
        let order = ordered(&[at_part(0, &[(4.5, -6.5), (5.5, 0.5)])], Some(p(1.5, -2.5)), None, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(order, [(0, p(4.5, -6.5), p(5.5, 0.5))]);
    }

    #[test]
    fn req_font_050_the_jump_to_the_next_glyph_counts_in_the_order_of_the_parts() {
        let items = [at_part(0, &[(1.0, -4.5), (1.0, -4.5)]), at_part(1, &[(2.5, -2.25), (2.5, -2.25)])];
        let order = ordered(&items, Some(p(1.5, -2.5)), Some(p(11.25, -0.5)), &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(order.iter().map(|&(part, ..)| part).collect::<Vec<_>>(), [0, 1]);
    }

    #[test]
    fn req_font_050_up_to_6_parts_every_order_is_tried_not_only_the_nearest_next() {
        // The nearest next part first, then the next nearest, jumps 9 mm in all; the other way round, 7 mm.
        let items = [at_part(0, &[(6.5, -3.5), (6.5, -3.5)]), at_part(1, &[(4.0, -3.5), (4.0, -3.5)]), at_part(2, &[(9.5, -3.5), (9.5, -3.5)])];
        let order = ordered(&items, Some(p(5.5, -3.5)), None, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(order.iter().map(|&(part, ..)| part).collect::<Vec<_>>(), [1, 0, 2]);
    }

    #[test]
    fn req_font_050_past_6_parts_the_first_of_2_parts_as_near_comes_next() {
        let xs = [13.5, 7.5, 20.5, 22.5, 24.5, 26.5, 28.5];
        let items: Vec<Item> = xs.iter().enumerate().map(|(k, &x)| at_part(k, &[(x, -3.5), (x, -3.5)])).collect();
        let order = ordered(&items, Some(p(10.5, -3.5)), None, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(order.iter().map(|&(part, ..)| part).collect::<Vec<_>>(), [0, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn req_font_050_a_part_leaves_at_the_first_of_2_ends_as_near_the_next() {
        let items = [at_part(0, &[(4.5, -3.0), (4.5, -9.0)]), at_part(1, &[(7.5, -6.0), (7.5, -6.0)])];
        let order = ordered(&items, Some(p(3.5, -2.0)), None, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(order, [(0, p(4.5, -3.0), p(4.5, -3.0)), (1, p(7.5, -6.0), p(7.5, -6.0))]);
    }

    #[test]
    fn req_font_050_the_orders_tried_are_every_permutation_in_turn() {
        let turns = |mut order: Vec<usize>| {
            let mut seen = vec![order.clone()];
            while next_permutation(&mut order) {
                seen.push(order.clone());
            }
            seen
        };
        assert_eq!(turns(vec![4, 6, 5]), [vec![4, 6, 5], vec![5, 4, 6], vec![5, 6, 4], vec![6, 4, 5], vec![6, 5, 4]]);
        // Equal values are not swapped with each other.
        assert_eq!(turns(vec![3, 5, 3]), [vec![3, 5, 3], vec![5, 3, 3]]);
        assert_eq!(turns(vec![3, 5, 5]), [vec![3, 5, 5], vec![5, 3, 5], vec![5, 5, 3]]);
    }

    #[test]
    fn req_font_050_only_the_run_joining_2_groups_is_a_piece_the_route_adds() {
        let bar = fill("g", &[&[(1.5, -1.5), (9.5, -1.5), (9.5, -3.5), (1.5, -3.5)]]);
        let (made, joins) = routed_in(&[run("a", &[(2.5, -2.5), (4.5, -2.5)]), run("b", &[(6.5, -2.5), (8.5, -2.5)])], &bar).unwrap();
        assert_eq!(made.len(), 3, "{made:?}");
        assert_eq!(joins, [Join { id: made[1].id.clone(), run: true }]);
        let points: Vec<Point> = made[1].shape.path().points().collect();
        assert_eq!((points.first(), points.last()), (Some(&p(4.5, -2.5)), Some(&p(6.5, -2.5))));
    }

    #[test]
    fn req_font_050_a_run_is_a_running_stitch_in_the_first_elements_thread_numbered_past_them() {
        let mut first = run("a", &[(2.5, -2.5), (4.5, -2.5)]);
        first.thread = Thread::new(Rgb::new(30, 60, 90));
        let made = stroke(&[p(4.5, -2.5), p(5.25, -3.0), p(6.5, -2.5)], &[first.clone(), run("b", &[(6.5, -2.5), (8.5, -2.5)])], 3).unwrap();
        assert_eq!(made.id, crate::auto::numbered(&first.id, 10_003).unwrap());
        assert_eq!(made.shape.path().points().collect::<Vec<_>>(), [p(4.5, -2.5), p(5.25, -3.0), p(6.5, -2.5)]);
        assert_eq!(made.thread, first.thread);
        assert_eq!(stroke(&[], &[first], 3), None);
    }

    #[test]
    fn req_font_050_a_run_joins_the_nearest_places_of_2_groups_the_first_of_a_tie() {
        let parts = parts(&[SQUARE]);
        let places = [Some(vec![p(3.5, -5.5)]), Some(vec![p(6.5, -4.0), p(6.5, -7.0)])];
        let runs = joining(&places, &parts[0], &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(runs.len(), 1, "{runs:?}");
        assert_eq!((runs[0].first(), runs[0].last()), (Some(&p(3.5, -5.5)), Some(&p(6.5, -4.0))));
    }

    #[test]
    fn req_font_050_the_groups_are_paired_each_once() {
        // The work of joining 3 groups, the grid's and its ways' included: each pair of groups is weighed once,
        // and none with itself, which would add 4 units of work for each group.
        let parts = parts(&[SQUARE]);
        let line = |a: (f64, f64), b: (f64, f64)| Some(vec![p(a.0, a.1), p(b.0, b.1)]);
        let places = [line((1.5, -5.5), (3.5, -5.5)), line((5.5, -6.5), (7.5, -6.5)), line((8.5, -3.5), (8.5, -2.5))];
        let mut meter = Budget::DEFAULT.meter();
        let before = meter.work_left();
        joining(&places, &parts[0], &mut meter).unwrap();
        assert_eq!(before - meter.work_left(), 4775);
    }

    #[test]
    fn req_font_050_a_closed_subpath_of_a_routed_stroke_sews_after_the_route() {
        let glyph = fill("g", &[SQUARE]);
        let small = fill("f", &[&[(2.5, -8.5), (4.5, -8.5), (4.5, -6.5), (2.5, -6.5)]]);
        let (ring, open) = (line(&[(6.5, -8.5), (8.5, -8.5), (8.5, -6.5)], true), line(&[(1.5, -3.5), (8.5, -3.5)], false));
        let both = element("s", Shape::stroke(Path { subpaths: vec![ring.clone(), open] }));
        let (made, _) = routed_in(&[small.clone(), both], &glyph).unwrap();
        assert_eq!(made.first(), Some(&small));
        assert_eq!(made.last(), Some(&element("s", Shape::stroke(Path { subpaths: vec![ring] }))));
        assert_eq!(made.len(), 3);
    }
}
