//! The order the elements are sewn in (`REQ-AUTO-010`, `REQ-AUTO-011`), said with `SC-I0907`.
//!
//! Sewn in paint order, a traced picture changes thread far more often than it needs to. VectorCraft's Auto
//! Grouping draws each shape together with the shapes inside it, so a row of badges goes red, blue, gold,
//! red, blue, gold, and on a home machine each change of thread is a stop to rethread it. So the elements
//! are put in an order of their own, by 6 rules:
//!
//! 1. **What overlaps keeps its paint order.** Of 2 shapes whose paint overlaps, the lower sews first:
//!    sewn the other way, it would cover the upper one. An area paints its region, a satin column the area
//!    between its rails as they are sewn, and a line the area its stroke paints as drawn. Shapes that only
//!    meet, as abutting paths do, may sew in either order. Rounding leaves a sliver no wider than
//!    [`TOUCHING`] between edges drawn as one, and shapes overlap only where their overlap is wider.
//! 2. **A line after the fill it borders, where that costs no thread change** (`REQ-AUTO-184`). A line that
//!    touches a fill without overlapping it covers the fill's edge when it sews after it. A running stitch
//!    is as wide as its thread and can't reach under the fill, and a fill sewn after it lays the ends of its
//!    rows on it. On a machine with one needle each change of thread is a rethread by hand, and a design of 6
//!    threads should be threaded 6 times, so the line goes as a column does by rule 4: of the rows with the
//!    fewest changes, the one that sews more lines after their fills is taken. With `auto_thread_once` off
//!    (`REQ-AUTO-186`) the line always sews after the fill, as before M13.63, unless shapes that overlap hold
//!    it before: rule 1 comes first.
//! 3. **The fewest thread changes** (`REQ-AUTO-037`). Within rules 1 and 2 the elements sew in batches of
//!    one thread, in the row of batches that changes thread least of any ([`fewest`]). Threads are the same
//!    when their colours are, as plan assembly counts thread changes. An element sewn in several threads
//!    moves as one, its colours together and in their order: it has the thread it starts in, and leaves the
//!    one it ends in sewing (`REQ-AUTO-024`). The base layer sews before the first automatic element, in the
//!    thread the order starts with: the largest area's thread when an order as good starts with it, and
//!    otherwise the first thread of the best order found with no thread sewing (`REQ-AUTO-185`, [`once`]).
//!    Where the shapes as drawn hold a thread both before and after another, as a shade drawn under and
//!    over another does, no order threads each thread once, and `SC-W0925` names the shapes (`REQ-AUTO-187`).
//! 4. **A satin column after the fill it borders, where that costs no thread change.** A column that
//!    automatic digitizing made covers the fill's edge when it sews after the fill, and reaches under the
//!    fill when it sews first (`REQ-AUTO-029`), so the fabric is covered either way. Of the rows with the
//!    fewest changes, the one that sews more such columns after their fills is taken, and a column waits
//!    for a later batch of its thread where there is one. Any other satin column goes by rule 2.
//! 5. **Details last, where that costs no thread change** (`REQ-AUTO-096`, `REQ-AUTO-097`). An automatic
//!    area that the shapes round it close in on ([`Order::closed_in`]) is a detail of each larger shape it
//!    meets, as an eye is of the fur round it. It sews after them, as a column does after its fill: of the
//!    rows with the fewest changes, the one that sews fewer details early is taken, and a detail waits for a
//!    later batch of its thread. A line or a column round a detail still goes by rules 2 and 4: it covers
//!    the detail's edge, as an outline does, and the detail reaches under a column. Which shape is a detail
//!    goes by geometry alone, never by what the picture shows. A detail moves only together with what sews
//!    on top of it, its own details and columns (`REQ-AUTO-108`, [`fewest`]'s nests). `SC-I0907` says how
//!    many details still sew before a larger shape round them. The rule runs when the design's lowest
//!    automatic shape has `auto_details_last` on, which is off by default (`REQ-AUTO-098`): a fill that
//!    moves for a detail can wait for a later batch of its thread, which adds jump threads. A fill that
//!    moves also starts, ends and travels elsewhere, and can make a spot away from any detail thicker:
//!    the cap on thickness at the end of planning holds that spot. Off, no area is looked at for details.
//! 6. **The nearest next.** Of the free elements of a batch, the next is the one whose box lies nearest
//!    the box of the one sewn last, then the one whose box's centre does, then the one drawn first. Each
//!    element then starts and ends at its points nearest its neighbours (`REQ-GEN-003`). With `auto_tour`, which
//!    the photo style turns on, each batch is then ordered whole ([`tour`], `REQ-AUTO-240`).
//!
//! The elements with settings keep their order among themselves, and the automatic ones move round them,
//! unless the design asks for every element ordered (`--sort-colours`, `Design::sort_colours`). The parts
//! of one line of a shape sewn as several elements keep their order too ([`Moving::shape`]), and the lines
//! of a stroke of several subpaths tour as shapes do ([`Moving::line`]). Nothing
//! moves across an element with a stop after it, so a stop comes where it was drawn: the elements drawn
//! before it sew before it, and those drawn after it after it.
//!
//! Shapes are near when their boxes come within [`TOUCHING`] of each other: an automatic area's box is round
//! its region, and any other shape's round its path's points, grown for a stroke as far as its corners and
//! caps reach ([`drawn`]). What a shape paints is found only when it is near an element that moves, and an
//! element whose paint can't be found keeps its place in paint order beside the shapes near it.
//!
//! **Work.** Each element has the budget's work to itself to find how it lies beside the shapes drawn after
//! it, and costs a unit for each of them and the work of those near it. One that needs more keeps its place
//! in paint order as a stop does: nothing moves across it. Finding the row of batches has the budget's work
//! once. When it needs more, the elements from that run on sew as they did before M13.22: each thread while
//! an element of it is free, then the thread of the first free element in paint order, every satin column
//! after the fills it borders. Placing the elements has the budget's work once more. An order that needs more
//! sews the elements not placed by then in paint order, after the others. Each is said.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::SQRT_2;

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Meter, Point};
use stitchcraft_plan::Rgb;

use super::super::frames;
use super::super::letter_marks::{self, Pair};
use super::{Failed, Kind, Shapes, TOUCHING, envelope, joined, near, no_area};
use crate::design::{Element, Join, Shape};
use crate::generate::{colours, layered, stops_after};
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::region::ops::{area_of, buffered, difference, intersection, union};

/// What becomes of an element whose neighbours need more work to find than the budget allows: it keeps its
/// place, as an element with a stop after it does.
const PLACE: &str = "it keeps its place in paint order: the elements drawn before it sew before it, and those drawn after it after it";

mod fewest;
mod moves;
mod once;
mod tour;

use moves::Moves;
use tour::Toured;

/// The share of the strip round an automatic area that the other shapes must cover for them to close in
/// on it, so that it is a detail of the larger ones it meets ([`Order::closed_in`]): an eye or a mark on a
/// patch is closed in whole, and a patch at the picture's edge is open along it.
const CLOSED_IN: f64 = 0.75;

/// How an element may move round the others.
#[derive(Clone, Copy, Debug)]
pub(super) struct Moving {
    /// Whether it may: an automatic element, or any element of a design that asks for every element ordered.
    pub(super) free: bool,
    /// Whether automatic digitizing made it: the base layer sews before the first such element.
    pub(super) made: bool,
    /// The place in the design of the shape it is a part of: the parts of one line of a shape keep their
    /// order, as a line's legs at a mitre do, and a part with a trim or a stop after it sews after every
    /// other part of its shape, so that the trim or the stop still comes after the shape.
    pub(super) shape: usize,
    /// The line of the shape it sews, a stroke's subpath. The lines of one shape are free to sew in the
    /// order of the tour, the nearest next, as shapes are (`REQ-AUTO-218`).
    pub(super) line: usize,
}

/// The rules that a design turns on or off.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rules {
    /// Whether the details sew last where that costs no thread change (rule 5, `auto_details_last`).
    pub(super) last: bool,
    /// Whether a line sews after the fill it borders only where that costs no thread change (rule 2,
    /// `auto_thread_once`).
    pub(super) once: bool,
    /// Whether each turn of a thread is ordered whole (rule 6, `auto_tour`).
    pub(super) whole: bool,
}

/// What ordering the elements gives besides their order.
pub(super) struct Ordered {
    /// What is said of the order.
    pub(super) said: Vec<Diagnostic>,
    /// The thread the base layer sews in when the order chose another than the one it was given.
    pub(super) under: Option<Rgb>,
    /// Whether the order is one the strict rules allow too, those of `auto_thread_once` off: no line sews
    /// before a fill it borders, the base layer keeps the thread it was given, and no column is held after a
    /// part's running line (`REQ-AUTO-189`). Without `auto_thread_once` it always is.
    pub(super) strict: bool,
    /// The fills that the order told where to start or end.
    pub(super) told: BTreeSet<ElementId>,
    /// Each pair of elements whose paint overlaps, the lower and the upper, by their places in the order.
    pub(super) overlaps: Vec<(usize, usize)>,
}

/// `shapes` put in the order they sew in, each element moving round the others as `moving` says, and what
/// is said of it: `SC-I0907` when the order isn't paint order, and for each element left in paint order.
/// `under` is the thread of the base layer, if there is one: it sews before the first element that automatic
/// digitizing made, and is sewing when that element's run starts, unless the order starts better in another
/// thread, which it gives back. With `rules.last`, the details sew last where that costs no thread change
/// (rule 5); without it, no area is looked at for details. With `rules.once`, a line sews after the fill it
/// borders only where that costs no thread change (rule 2). With `rules.whole`, each turn of a thread is ordered whole
/// (rule 6), and a fill is told where to start or end where a run leads to it or from it.
/// The marks of letters, `marked`, are ordered by none of the rules: each sews beside its letter (`REQ-AUTO-256`).
/// A design planned again finds among what is known from `before` how its shapes lie beside each other, and its turns.
pub(super) fn ordered(
    shapes: &mut Shapes,
    moving: &[Moving],
    budget: &Budget,
    (under, mut before): (Option<Rgb>, Option<&mut Before>),
    rules: Rules,
    marked: &[Pair<usize>],
) -> Ordered {
    let Rules { last, once, whole } = rules;
    let marks: BTreeSet<usize> = marked.iter().map(|pair| pair.mark).collect();
    let live: Vec<usize> = (0..shapes.len()).filter(|index| !shapes.left_out(*index) && !marks.contains(index)).collect();
    if !live.iter().any(|&index| moving.get(index).is_some_and(|moving| moving.free)) {
        return Ordered { said: Vec::new(), under: None, strict: true, told: BTreeSet::new(), overlaps: Vec::new() };
    }
    let reaches: Vec<Option<Envelope>> = (0..shapes.len()).map(|index| reach(shapes, index)).collect();
    let jump = |index: usize| shapes.jumps.get(index).copied().unwrap_or_default();
    let facts: Vec<Facts> =
        shapes.elements.iter().zip(reaches).enumerate().map(|(index, (element, reach))| Facts::of(element, reach, jump(index))).collect();
    let (graph, kept) = (Graph::new(shapes.len()), BTreeSet::new());
    let mut order = Order {
        facts: &facts,
        moving,
        graph,
        borders: Vec::new(),
        wished: Vec::new(),
        last,
        details: Vec::new(),
        closed: BTreeMap::new(),
        kept,
        unsought: None,
        under,
        once,
        overlaps: Vec::new(),
        lined: Vec::new(),
        held: Vec::new(),
        found: Vec::new(),
        chosen: None,
        lines: Vec::new(),
        under_it: Vec::new(),
    };
    let stop = |index: usize| facts.get(index).is_some_and(|facts| facts.stop);
    let mut said = Vec::new();
    for run in runs(&live, stop) {
        order.relate(shapes, &run, (budget, before.as_deref_mut()), &mut said);
    }
    if let Some(least) = crate::xnumber("split") {
        order.parted(least);
    }
    // Nothing moves across an element whose neighbours needed more work than the budget allows either.
    let runs = runs(&live, |index| stop(index) || order.kept.contains(&index));
    let mut sewing = Sewing::default();
    if std::env::var("SC_X_SAY").is_ok() {
        let t = |i: &usize| order.facts.get(*i).and_then(Facts::first).map(|c| format!("{i}:{:02x}{:02x}{:02x}{:?}", c.r, c.g, c.b, shapes.kind(*i))).unwrap_or_default();
        let list = |v: &[(usize, usize)]| v.iter().map(|(a, b)| format!("{}<{}", t(a), t(b))).collect::<Vec<_>>().join(" ");
        #[allow(clippy::print_stderr)]
        {
            eprintln!("UNDER {}\nWISHED {}\nOVERLAPS {}\nHELD {}", list(&order.under_it), list(&order.wished), list(&order.overlaps), list(&order.held));
        }
    }
    let spent = order.sew(&runs, &mut sewing, budget).is_err();
    said.extend(order.unsought.and_then(|index| shapes.id(index)).map(|id| unsought(budget.max_work, id)));
    // What wasn't placed sews in paint order after the rest: what the work left, and so no element is lost.
    let rest: Vec<usize> = live.iter().copied().filter(|index| !sewing.placed.contains(index)).collect();
    if spent {
        said.extend(rest.first().and_then(|&index| shapes.id(index)).map(|id| unplaced(budget.max_work, id)));
    }
    sewing.order.extend(rest);
    let mut told = BTreeSet::new();
    if whole && !spent {
        let mut find = || tour::toured(&order, &sewing.turns, shapes, &mut budget.meter());
        let toured = match before {
            Some(before) => before.tour(&sewing.turns, find),
            None => find(),
        };
        match toured {
            Ok(toured) => {
                sewing.order = toured.order;
                told = toured.told.into_iter().filter_map(|(index, ends)| shapes.tell(index, ends)).collect();
            }
            Err(_) => said.push(untoured(budget.max_work)),
        }
    }
    if sewing.order != live {
        said.push(summary(changes(&live, &facts), changes(&sewing.order, &facts)));
    }
    said.extend(early(&order.details, &sewing.order));
    // Whether the order is one that the strict rules, those of `auto_thread_once` off, allow too
    // (`REQ-AUTO-189`).
    let strict = !once || once::allowed(&order, &sewing.order, budget);
    if once {
        said.extend(once::told(&order, &sewing.order, shapes, budget));
    }
    letter_marks::placed(&mut sewing.order, marked);
    // The elements left out go last, where they are left out.
    sewing.order.extend((0..shapes.len()).filter(|&index| shapes.left_out(index)));
    shapes.reorder(&sewing.order);
    let places: BTreeMap<usize, usize> = sewing.order.iter().enumerate().map(|(place, &index)| (index, place)).collect();
    let place = |index: usize| places.get(&index).copied();
    let overlaps = order.overlaps.iter().filter_map(|&(lower, upper)| place(lower).zip(place(upper))).collect();
    Ordered { said, under: order.chosen, strict, told, overlaps }
}

/// What the order needs to know of an element.
struct Facts {
    /// The colours of its threads, in the order it sews them ([`colours`]).
    colours: Vec<Rgb>,
    /// Whether it has a stop after it, which nothing moves across.
    stop: bool,
    /// Whether it has a trim or a stop after it, which comes after the last part of its shape.
    ends: bool,
    /// The box round it ([`reach`]); `None` for a path of no points.
    reach: Option<Envelope>,
    /// Its jump length, in mm: a move longer than this from it leaves a jump thread ([`Moves`]).
    jump: f64,
}

impl Facts {
    /// What the order needs to know of `element`, whose box is `reach` and whose jump length is `jump`.
    fn of(element: &Element, reach: Option<Envelope>, jump: f64) -> Facts {
        Facts { colours: colours(element), stop: stops_after(element), ends: layered::ends(element), reach, jump }
    }

    /// The colour of the thread it starts in, which must be sewing for it to sew next without a change.
    fn first(&self) -> Option<Rgb> {
        self.colours.first().copied()
    }

    /// The colour of the thread it ends in, which is sewing once it is sewn.
    fn last(&self) -> Option<Rgb> {
        self.colours.last().copied()
    }

    /// How many times its thread changes as it is sewn, between colours one after the other that differ.
    fn changes(&self) -> usize {
        self.colours.windows(2).filter(|pair| matches!(pair, [a, b] if a != b)).count()
    }
}

/// The box round element `index` of `shapes`, found without work: round an automatic area's region as it now
/// is, its specks merged, round the part a part's line or column sews along, and round any other shape's path
/// ([`drawn`]), whose paint is found only for the shapes near an element that moves.
fn reach(shapes: &Shapes, index: usize) -> Option<Envelope> {
    let path = shapes.elements.get(index).and_then(drawn);
    shapes.known(index).and_then(envelope).or(path)
}

/// The box round the points of `element`'s path, which hold its curves, grown for a stroke by half its
/// width times as much as its corners and caps reach: round what it paints. `None` for no points. A miter
/// limited to `L` reaches `L` times half the width from its corner, and clipped there, as a satin column's
/// rails clip it, its corners up to √(L² + 1) times. Any other corner or cap reaches no further than a square
/// cap's corner, √2 times, which a miter limited to 1 reaches too.
pub(super) fn drawn(element: &Element) -> Option<Envelope> {
    let points: Vec<Point> = element.shape.path().points().collect();
    let grown = match element.shape {
        Shape::Stroke { width, join: Join::Miter { limit }, .. } => width.get() / 2.0 * (limit * limit + 1.0).sqrt(),
        Shape::Stroke { width, .. } => width.get() / 2.0 * SQRT_2,
        Shape::Fill { .. } => 0.0,
    };
    (!points.is_empty()).then(|| {
        let around = Envelope::of(&points);
        Envelope { min_x: around.min_x - grown, min_y: around.min_y - grown, max_x: around.max_x + grown, max_y: around.max_y + grown }
    })
}

/// `live`, the elements not left out, in paint order, cut into runs that each sew in an order of their own:
/// an element that `cut` says nothing moves across, as nothing moves across a stop, is a run of its own.
fn runs(live: &[usize], cut: impl Fn(usize) -> bool) -> Vec<Vec<usize>> {
    let mut runs = vec![Vec::new()];
    for &index in live {
        if cut(index) {
            runs.extend([vec![index], Vec::new()]);
        } else if let Some(run) = runs.last_mut() {
            run.push(index);
        }
    }
    runs.retain(|run| !run.is_empty());
    runs
}

/// The order as it is found.
struct Order<'o> {
    /// What it needs to know of each element.
    facts: &'o [Facts],
    /// How each element may move round the others.
    moving: &'o [Moving],
    /// What must sew before what.
    graph: Graph,
    /// Each line that borders a fill and sews after it, as the fill and the line, in the order they were
    /// found.
    borders: Vec<(usize, usize)>,
    /// Each satin column that automatic digitizing made and that borders a fill, as the fill and the column,
    /// in the order they were found: it sews after the fill where that costs no thread change.
    wished: Vec<(usize, usize)>,
    /// Whether the details sew last where that costs no thread change (rule 5, `auto_details_last`).
    last: bool,
    /// Each detail, an automatic area that the shapes round it close in on ([`Self::closed_in`]), with each
    /// shape it meets that is larger than it is, as that shape and the detail, in the order they were found:
    /// it sews after that shape where that costs no thread change.
    details: Vec<(usize, usize)>,
    /// Whether each automatic area looked at is closed in, once found.
    closed: BTreeMap<usize, bool>,
    /// The elements whose neighbours need more work to find than the budget allows, which keep their place.
    kept: BTreeSet<usize>,
    /// The first element of the run that finding the fewest thread changes needed more work for than the
    /// budget allows, if any.
    unsought: Option<usize>,
    /// The thread of the base layer, until the run of the first element that automatic digitizing made
    /// starts.
    under: Option<Rgb>,
    /// Whether a line sews after the fill it borders only where that costs no thread change (rule 2).
    once: bool,
    /// Each pair of elements whose paint overlaps, the lower and the upper, in the order they were found.
    overlaps: Vec<(usize, usize)>,
    /// Each line that borders a fill, as the fill and the line, in the order they were found.
    lined: Vec<(usize, usize)>,
    /// Each part's running line that a satin column of another shape borders, and the column, in the order
    /// they were found: rule 4 widened, with `auto_thread_once` on.
    held: Vec<(usize, usize)>,
    /// Each run whose batches were found, and its batches, each the elements it sews.
    found: Vec<(Vec<usize>, Vec<Vec<usize>>)>,
    /// The thread the base layer sews in when the order chose another than the one it was given.
    chosen: Option<Rgb>,
    /// Each 2 lines of a shape one after the other as drawn, the last part of the first and the first of the
    /// second: a batch keeps the drawn order of its lines unless the tour moves less ([`Self::run`]).
    lines: Vec<(usize, usize)>,
    /// Experiment: each detail that would sew before the larger area round it, and that area.
    under_it: Vec<(usize, usize)>,
}

/// What ordering a design found, kept while it is planned again: neither the shapes nor their places change before they
/// are ordered.
#[derive(Default)]
pub(super) struct Before {
    /// How the shapes drawn after each shape lie beside it, by its place and by whether each thread is threaded once
    /// (`Rules::once`).
    sides: BTreeMap<(usize, bool), Vec<Beside>>,
    /// Turns, as the rules before made them, and each of them ordered whole.
    tours: Vec<(Vec<Vec<usize>>, Toured)>,
}

impl Before {
    /// `turns` ordered whole, as they were before when these are known, or as `find` does it now.
    fn tour<E>(&mut self, turns: &[Vec<usize>], find: impl FnOnce() -> Result<Toured, E>) -> Result<Toured, E> {
        if let Some((_, known)) = self.tours.iter().find(|(of, _)| of == turns) {
            return Ok(known.clone());
        }
        let found = find()?;
        self.tours.push((turns.to_vec(), found.clone()));
        Ok(found)
    }
}

/// How a shape lies beside one drawn before it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Beside {
    /// It overlaps that shape, or what one of them paints can't be found: it sews after it.
    After(usize),
    /// A line borders a fill: the fill, then the line. The fill sews first unless what overlaps holds the
    /// line before it.
    Border(usize, usize),
    /// 2 automatic areas meet without overlapping: the one drawn first, then the other. Either may be a
    /// detail of the other.
    Meet(usize, usize),
}

impl Order<'_> {
    /// Whether element `index` may move.
    fn movable(&self, index: usize) -> bool {
        self.moving.get(index).is_some_and(|moving| moving.free)
    }

    /// Whether elements `a` and `b` are parts of one line of a shape, which keep their order.
    fn parts(&self, a: usize, b: usize) -> bool {
        let line = |index: usize| self.moving.get(index).map(|moving| (moving.shape, moving.line));
        line(a) == line(b)
    }

    /// Whether elements `a` and `b` are parts of 2 lines of one shape.
    fn lines(&self, a: usize, b: usize) -> bool {
        let of = |index: usize| self.moving.get(index).map(|moving| (moving.shape, moving.line));
        matches!((of(a), of(b)), (Some((a, one)), Some((b, other))) if a == b && one != other)
    }

    /// The elements of `run` that must sew before a part of their shape with a trim or a stop after it, each
    /// with that part: every other part of the shape drawn before it.
    fn ended(&self, run: &[usize]) -> Vec<(usize, usize)> {
        let shape = |index: usize| self.moving.get(index).map(|moving| moving.shape);
        let ends = |index: usize| self.facts.get(index).is_some_and(|facts| facts.ends);
        let mut found = Vec::new();
        for (at, &last) in run.iter().enumerate().filter(|&(_, &index)| ends(index)) {
            let before = run.get(..at).unwrap_or_default().iter().rev().take_while(|&&other| shape(other) == shape(last));
            found.extend(before.map(|&other| (other, last)));
        }
        found
    }

    /// Whether elements `a` and `b` may sew out of paint order, one of them moving, and their boxes come
    /// within [`TOUCHING`] of each other, so that what they paint may meet.
    fn near(&self, a: usize, b: usize) -> bool {
        let reach = |index: usize| self.facts.get(index).and_then(|facts| facts.reach);
        (self.movable(a) || self.movable(b)) && reach(a).zip(reach(b)).is_some_and(|(a, b)| near(&a, TOUCHING, &b))
    }

    /// Finds how the elements of `run` lie beside each other, each with `budget`'s work to itself, and what
    /// must sew before what: the elements with settings in their order, the parts of a line of a shape in
    /// theirs, a part with a trim or a stop after it after the shape's other parts ([`Self::ended`]), and
    /// of 2 that overlap the one drawn first. An element whose neighbours need more work is [`Order::kept`]
    /// in its place, which is said in `said`.
    fn relate(&mut self, shapes: &mut Shapes, run: &[usize], (budget, mut before): (&Budget, Option<&mut Before>), said: &mut Vec<Diagnostic>) {
        let pairs = |items: &[usize]| items.iter().copied().zip(items.iter().copied().skip(1)).collect::<Vec<_>>();
        let fixed: Vec<usize> = run.iter().copied().filter(|&index| !self.movable(index)).collect();
        let parts: Vec<(usize, usize)> = pairs(run).into_iter().filter(|&(a, b)| self.parts(a, b)).collect();
        let lines: Vec<(usize, usize)> = pairs(run).into_iter().filter(|&(a, b)| self.lines(a, b)).collect();
        self.lines.extend(lines);
        for (from, to) in pairs(&fixed).into_iter().chain(parts).chain(self.ended(run)) {
            self.graph.add(from, to);
        }
        for (at, &index) in run.iter().enumerate() {
            let later = run.get(at + 1..).unwrap_or_default();
            let mut meter = budget.meter();
            let known = before.as_ref().and_then(|before| before.sides.get(&(index, self.once)).cloned());
            let found = known.map_or_else(|| self.beside(shapes, index, later, &mut meter), Ok);
            if let (Some(before), Ok(found)) = (before.as_mut(), &found) {
                before.sides.entry((index, self.once)).or_insert_with(|| found.clone());
            }
            match found.and_then(|found| self.settle(shapes, index, found, &mut meter)) {
                Ok(()) => {}
                Err(failed) => {
                    self.kept.insert(index);
                    let finding = "where this element meets the shapes drawn after it";
                    said.extend(shapes.id(index).map(|id| failed.said(Code::AutoOrder, finding, PLACE, budget.max_work, id)));
                }
            }
        }
    }

    /// What `found`, how the shapes drawn after `index` lie beside it, makes them sew before what, with `meter`'s work: a
    /// shape sews after one it overlaps, a line after the fill it borders, a satin column after the fill it
    /// borders where that costs no thread change, and a detail after a larger area it meets where that costs
    /// none ([`Self::detail`]).
    fn settle(&mut self, shapes: &mut Shapes, index: usize, found: Vec<Beside>, meter: &mut Meter) -> Result<(), Failed> {
        for beside in found {
            match beside {
                Beside::After(other) => {
                    self.graph.add(index, other);
                    self.overlaps.push((index, other));
                }
                Beside::Border(fill, line) if crate::xover("under") && shapes.column(line).is_some() && self.lies_in(shapes, line, fill, meter)? => {
                    self.under_it.push((line, fill));
                }
                Beside::Border(fill, line) => {
                    if shapes.column(line).is_none() {
                        self.lined.push((fill, line));
                    } else if shapes.kind(fill) != Some(Kind::Area) {
                        // A column beside a part's running line: rule 4 widened, with `auto_thread_once` on.
                        self.held.push((fill, line));
                    }
                    if self.once || shapes.column(line).is_some() {
                        self.wished.push((fill, line));
                    } else {
                        self.borders.push((fill, line));
                    }
                }
                Beside::Meet(first, second) if crate::xover("under") => {
                    if self.lies_in(shapes, second, first, meter)? {
                        self.under_it.push((second, first));
                    } else if self.lies_in(shapes, first, second, meter)? {
                        self.under_it.push((first, second));
                    }
                }
                Beside::Meet(first, second) => {
                    if self.detail(shapes, second, first, meter)? {
                        self.details.push((first, second));
                    } else if self.detail(shapes, first, second, meter)? {
                        self.details.push((second, first));
                    }
                }
            }
        }
        Ok(())
    }

    /// Experiment: a thread with at least `least` details that would sew before the area round them, and others that must sew after it,
    /// sews twice: those details are held before the area, which costs a thread change.
    fn parted(&mut self, least: f64) {
        let mut groups: BTreeMap<(Rgb, usize), Vec<usize>> = BTreeMap::new();
        for &(detail, area) in &self.under_it {
            if let Some(thread) = self.facts.get(detail).and_then(Facts::first) {
                groups.entry((thread, area)).or_default().push(detail);
            }
        }
        for ((thread, area), details) in groups {
            let on_it = self.overlaps.iter().any(|&(lower, upper)| lower == area && self.facts.get(upper).and_then(Facts::first) == Some(thread));
            #[allow(clippy::cast_precision_loss)]
            if !on_it || (details.len() as f64) < least {
                continue;
            }
            for detail in details {
                if !self.graph.leads(area, detail) {
                    self.graph.add(detail, area);
                }
            }
        }
    }

    /// Experiment: whether the wish that a line sews after the fill it borders is contrary to a detail of the line's thread
    /// that would sew before an area of the fill's.
    fn contrary(&self, &(fill, line): &(usize, usize)) -> bool {
        let thread = |index: usize| self.facts.get(index).and_then(Facts::first);
        if self.lined.contains(&(fill, line)) {
            return false;
        }
        self.under_it.iter().any(|&(detail, area)| thread(detail) == thread(line) && thread(area) == thread(fill))
    }

    /// Experiment: whether `detail` lies in a hole of the area `other`: its box in the other's, and closed in.
    fn lies_in(&mut self, shapes: &mut Shapes, detail: usize, other: usize, meter: &mut Meter) -> Result<bool, Failed> {
        let reach = |index: usize| self.facts.get(index).and_then(|facts| facts.reach);
        let (Some(own), Some(theirs)) = (reach(detail), reach(other)) else { return Ok(false) };
        let inside = own.min_x > theirs.min_x && own.min_y > theirs.min_y && own.max_x < theirs.max_x && own.max_y < theirs.max_y;
        let size = |index: usize| shapes.paint(index).map_or(0.0, |(_, parts)| area_of(parts));
        let smaller = size(detail) < size(other);
        if let Some(least) = crate::xnumber("thin") {
            let parts = shapes.paint(detail).map(|(_, parts)| parts.to_vec()).unwrap_or_default();
            for part in &parts {
                if no_area(area_of(&joined(buffered(std::slice::from_ref(part), -least / 2.0, meter))?)) {
                    return Ok(false);
                }
            }
        }
        // An outline round other shapes is no ground that a thread between its details crosses.
        let broad = size(other) > 0.35 * (theirs.max_x - theirs.min_x) * (theirs.max_y - theirs.min_y);
        Ok(inside && smaller && broad && shapes.kind(other) == Some(Kind::Area) && self.closed_in(shapes, detail, meter)?)
    }

    /// Whether the automatic area `detail` is a detail of `other`, a shape it meets, with `meter`'s work:
    /// the shapes round it close in on it ([`Self::closed_in`]), and it is smaller than `other` paints.
    fn detail(&mut self, shapes: &mut Shapes, detail: usize, other: usize, meter: &mut Meter) -> Result<bool, Failed> {
        let size = |index: usize| shapes.paint(index).map(|(_, parts)| area_of(parts));
        let (true, Some(own), Some(theirs)) = (shapes.is_area(detail), size(detail), size(other)) else { return Ok(false) };
        Ok(own < theirs && self.closed_in(shapes, detail, meter)?)
    }

    /// Whether the shapes round the automatic area `index` close in on it, with `meter`'s work, found once:
    /// a strip [`TOUCHING`] wide round its region lies under what the other shapes paint, grown by
    /// [`TOUCHING`], for [`CLOSED_IN`] of its area or more. It costs a unit for each shape looked at, and the
    /// work of those near it.
    fn closed_in(&mut self, shapes: &mut Shapes, index: usize, meter: &mut Meter) -> Result<bool, Failed> {
        if let Some(&known) = self.closed.get(&index) {
            return Ok(known);
        }
        let found = enclosed(shapes, self.facts, index, meter)?;
        self.closed.insert(index, found);
        Ok(found)
    }

    /// How each of `later`, the elements drawn after `index` in its run, lies beside it, with `meter`'s work:
    /// a unit for each, and the work of those near it.
    fn beside(&self, shapes: &mut Shapes, index: usize, later: &[usize], meter: &mut Meter) -> Result<Vec<Beside>, Failed> {
        let mut found = Vec::new();
        for &other in later {
            meter.charge(1)?;
            if self.near(index, other) {
                found.extend(lie(shapes, index, other, (self.last || crate::xover("under"), self.once), meter)?);
            }
        }
        Ok(found)
    }

    /// Puts the elements of `runs` in the order they sew, after those `sewing` holds. First each line sews
    /// after the fills it borders, where what overlaps allows it and no element kept in its place lies between
    /// them. Then each run in turn sews in the batches that change thread least ([`fewest`]), found with
    /// `budget`'s work once for all the runs, and the columns that those batches let sew after the fills they
    /// border do. From a run that needs more work on, the columns sew after their fills as the lines do, and
    /// each thread sews while it lasts ([`Self::run`]). Placing the elements has `budget`'s work once more.
    fn sew(&mut self, runs: &[Vec<usize>], sewing: &mut Sewing, budget: &Budget) -> Result<(), Exhausted> {
        let mut placing = budget.meter();
        for (fill, line) in std::mem::take(&mut self.borders) {
            self.border(fill, line, &mut placing)?;
        }
        let mut seeking = Some(budget.meter());
        for run in runs {
            // The base layer sews before the first element that automatic digitizing made, so its thread is
            // sewing when that element's run starts. Where elements with settings of the same run sew before
            // that element, the base layer sews between them and it, and may change thread once more than
            // the batches found count.
            let base = if run.iter().any(|&index| self.moving.get(index).is_some_and(|moving| moving.made)) { self.under.take() } else { None };
            sewing.thread = base.or(sewing.thread);
            let at = |place: usize| run.get(place).copied();
            let searched = seeking.as_mut().map(|meter| match base {
                // The base layer sews in the thread the best order starts with (`REQ-AUTO-185`), with
                // `auto_thread_once` on; off, in the largest area's, as before M13.63 (`REQ-AUTO-186`).
                Some(base) if self.once => once::based(self, run, base, meter),
                _ => fewest::fewest(&self.sought(run, sewing.thread), meter).map(|found| (found, sewing.thread)),
            });
            match searched {
                Some(Ok((found, starts))) => {
                    if starts != sewing.thread {
                        (sewing.thread, self.chosen) = (starts, starts);
                    }
                    let batches = found.batches.iter().map(|batch| batch.iter().filter_map(|&place| at(place)).collect()).collect();
                    self.found.push((run.clone(), batches));
                    for (fill, column) in found.granted.iter().filter_map(|&(fill, column)| at(fill).zip(at(column))) {
                        self.graph.add(fill, column);
                    }
                    for batch in &found.batches {
                        let batch: Vec<usize> = batch.iter().filter_map(|&place| at(place)).collect();
                        self.run(&batch, sewing, &mut placing)?;
                    }
                }
                Some(Err(_)) => {
                    (seeking, self.unsought) = (None, run.first().copied());
                    // The columns of the runs before are placed, after their fills or not as their batches
                    // were found.
                    for (fill, column) in std::mem::take(&mut self.wished) {
                        if !sewing.placed.contains(&column) {
                            self.border(fill, column, &mut placing)?;
                        }
                    }
                }
                None => {}
            }
            // The elements that no batch placed: all of them when none were found.
            let rest: Vec<usize> = run.iter().copied().filter(|index| !sewing.placed.contains(index)).collect();
            self.run(&rest, sewing, &mut placing)?;
        }
        Ok(())
    }

    /// The line `line` sews after the fill `fill` it borders, unless an element kept in its place lies
    /// between them or what must sew before what already holds the line before the fill; with `meter`'s work.
    fn border(&mut self, fill: usize, line: usize, meter: &mut Meter) -> Result<(), Exhausted> {
        if self.kept.range(fill.min(line)..=fill.max(line)).next().is_none() && !self.graph.reaches(line, fill, meter)? {
            self.graph.add(fill, line);
        }
        Ok(())
    }

    /// `run` as the search for the fewest thread changes takes it ([`fewest::Run`]), `sewing` the thread
    /// sewing when it starts: each element by its place in the run, with the elements of the run that must
    /// sew before it, and the wishes whose fill and column are both of the run.
    fn sought(&self, run: &[usize], sewing: Option<Rgb>) -> fewest::Run {
        let places: BTreeMap<usize, usize> = run.iter().enumerate().map(|(place, &index)| (index, place)).collect();
        let threads = |index: &usize| self.facts.get(*index).map_or([None; 2], |facts| [facts.first(), facts.last()]);
        let mut before = vec![Vec::new(); run.len()];
        for (place, index) in run.iter().enumerate() {
            for later in self.graph.after.get(*index).into_iter().flatten().filter_map(|later| places.get(later)) {
                if let Some(waiting) = before.get_mut(*later) {
                    waiting.push(place);
                }
            }
        }
        let place = |index: &usize| places.get(index).copied();
        let wished = self.under_it.iter().chain(self.wished.iter().filter(|&wish| !self.contrary(wish))).chain(&self.details).filter_map(|(first, then)| place(first).zip(place(then))).collect();
        fewest::Run { threads: run.iter().map(threads).collect(), before, wished, sewing }
    }

    /// Puts the elements of `run`, a batch or a run, after those `sewing` holds, with `meter`'s work, in the
    /// order of the tour ([`Self::place`]). Where 2 lines of a shape are of `run`, it is placed again with the
    /// lines of each shape in their drawn order, and that order is kept unless the tour moves less
    /// (`REQ-AUTO-218`, [`Moves`]): a tour is a guess, and the drawn order is sometimes the better one.
    fn run(&mut self, run: &[usize], sewing: &mut Sewing, meter: &mut Meter) -> Result<(), Exhausted> {
        let members: BTreeSet<usize> = run.iter().copied().collect();
        let lines: Vec<(usize, usize)> = self.lines.iter().copied().filter(|(a, b)| members.contains(a) && members.contains(b)).collect();
        let drawn = (!lines.is_empty()).then(|| self.graph.clone());
        let mut graph = std::mem::take(&mut self.graph);
        let mut order = Vec::new();
        let mut placed = self.place(&members, &mut graph, sewing, &mut order, meter);
        if placed.is_ok()
            && let Some(mut drawn) = drawn
        {
            for (from, to) in lines {
                drawn.add(from, to);
            }
            match self.kept(&members, &mut drawn, sewing, &order, meter) {
                Ok(Some(kept)) => (graph, order) = (drawn, kept),
                Ok(None) => {}
                Err(spent) => placed = Err(spent),
            }
        }
        self.graph = graph;
        sewing.turns.push(order.clone());
        for index in order {
            sewing.sew(index, self.facts);
        }
        placed
    }

    /// The elements of `members` placed with the lines of each shape in their drawn order, as `drawn` holds
    /// them, after those `sewing` holds, with `meter`'s work: `None` when `toured`, the order of the tour,
    /// moves less.
    fn kept(
        &self,
        members: &BTreeSet<usize>,
        drawn: &mut Graph,
        sewing: &Sewing,
        toured: &[usize],
        meter: &mut Meter,
    ) -> Result<Option<Vec<usize>>, Exhausted> {
        let mut kept = Vec::new();
        self.place(members, drawn, sewing, &mut kept, meter)?;
        let toured = self.moves(sewing.last, toured, meter)?;
        Ok((!toured.fewer(&self.moves(sewing.last, &kept, meter)?)).then_some(kept))
    }

    /// Adds to `order` the elements of `members` in the order of the tour, after those `sewing` holds, as
    /// `graph` lets them sew, with `meter`'s work: of the elements free to sew, those that start in the
    /// thread sewing, or else those that start in the first one's thread, and of those the one nearest the
    /// last sewn, whose last thread is then sewing. An element that isn't of `members` and that one placed
    /// here frees waits for its own batch or run, so that none moves across what ends a run, a stop or an
    /// element kept in its place, and none is placed twice.
    fn place(
        &self,
        members: &BTreeSet<usize>,
        graph: &mut Graph,
        sewing: &Sewing,
        order: &mut Vec<usize>,
        meter: &mut Meter,
    ) -> Result<(), Exhausted> {
        let (mut last, mut thread) = (sewing.last, sewing.thread);
        let mut free: BTreeSet<usize> = members.iter().copied().filter(|&index| graph.waiting(index) == 0).collect();
        while let Some(&first) = free.first() {
            let starts = |index: usize| self.facts.get(index).and_then(Facts::first);
            let (mut same, mut changed) = (Vec::new(), Vec::new());
            for &index in &free {
                meter.charge(1)?;
                if starts(index) == thread {
                    same.push(index);
                }
                if starts(index) == starts(first) {
                    changed.push(index);
                }
            }
            if same.is_empty() {
                same = changed;
            }
            let Some(next) = self.nearest(&same, last) else { break };
            free.remove(&next);
            free.extend(graph.release(next).into_iter().filter(|index| members.contains(index)));
            order.push(next);
            last = Some(next);
            thread = self.facts.get(next).and_then(Facts::last);
        }
        Ok(())
    }

    /// The moves of sewing `order` after `last` ([`Moves`]), with `meter`'s work.
    fn moves(&self, last: Option<usize>, order: &[usize], meter: &mut Meter) -> Result<Moves, Exhausted> {
        let leg = |index: usize| self.facts.get(index).map_or((None, 0.0), |facts| (facts.reach, facts.jump));
        Moves::of(last.into_iter().chain(order.iter().copied()).map(leg), meter)
    }

    /// Of `pool`, the element whose box lies nearest the box of `last`, then whose box's centre does, then
    /// the one drawn first; the one drawn first when nothing was sewn before, or a box is missing.
    fn nearest(&self, pool: &[usize], last: Option<usize>) -> Option<usize> {
        let reach = |index: usize| self.facts.get(index).and_then(|facts| facts.reach);
        let from = last.and_then(reach);
        let key = |index: usize| from.zip(reach(index)).map_or([f64::INFINITY; 2], |(from, to)| [gap(&from, &to), apart(&from, &to)]);
        pool.iter().copied().min_by(|&a, &b| {
            let ([gap_a, apart_a], [gap_b, apart_b]) = (key(a), key(b));
            gap_a.total_cmp(&gap_b).then(apart_a.total_cmp(&apart_b)).then(a.cmp(&b))
        })
    }
}

/// How `second`, drawn after `first`, lies beside it, with `meter`'s work: after it when they overlap, or
/// when what one of them paints can't be found, each with the budget's work to itself; a line bordering a
/// fill, or, with `auto_thread_once` on (`once`), a satin column bordering a part's running line of another shape; 2 automatic areas that meet without overlapping, when the details sew `last`; or `None`, either
/// way round.
fn lie(shapes: &mut Shapes, first: usize, second: usize, (last, once): (bool, bool), meter: &mut Meter) -> Result<Option<Beside>, Failed> {
    shapes.find(first);
    shapes.find(second);
    let (Some((a, painted_first)), Some((b, painted_second))) = (shapes.paint(first), shapes.paint(second)) else {
        return Ok(Some(Beside::After(second)));
    };
    if overlap(painted_first, painted_second, meter)? {
        return Ok(Some(Beside::After(second)));
    }
    // A part's running line and a satin column of another shape: the column sews after the line where that
    // costs no thread change (rule 4), as after a fill, since sewn first it would reach its overlap under
    // the line's part.
    let running = |index: usize| shapes.kind(index) == Some(Kind::Part) && !shapes.satin(index);
    let column = |index: usize| matches!(shapes.kind(index), Some(Kind::Column | Kind::Part)) && shapes.satin(index);
    // Only with `auto_thread_once` on: off, the order is as before M13.63 (`REQ-AUTO-186`).
    let apart = once && shapes.of_shape.get(first) != shapes.of_shape.get(second);
    let (beside, under) = (apart && running(first) && column(second), apart && running(second) && column(first));
    let (fill, line) = match (a, b) {
        // A line sews after the frame beside it: sewn before, it lay hidden under the frame's edge (`REQ-AUTO-251`).
        (Kind::Part, Kind::Area) if shapes.framed(first) && frames::line(painted_second).is_some() => (first, second),
        (Kind::Area, Kind::Part) if shapes.framed(second) && frames::line(painted_first).is_some() => (second, first),
        (Kind::Area, Kind::Column | Kind::Line | Kind::Part) => (first, second),
        (Kind::Column | Kind::Line | Kind::Part, Kind::Area) => (second, first),
        _ if beside => (first, second),
        _ if under => (second, first),
        (Kind::Area, Kind::Area) if last && shapes.is_area(first) && shapes.is_area(second) => {
            return Ok(touch(shapes, first, second, meter)?.then_some(Beside::Meet(first, second)));
        }
        _ => return Ok(None),
    };
    Ok(touch(shapes, fill, line, meter)?.then_some(Beside::Border(fill, line)))
}

/// Whether `first` and `second`, what 2 shapes paint, overlap by more than rounding leaves where edges
/// drawn as one meet, with `meter`'s work: whether where they overlap is wider than [`TOUCHING`] somewhere,
/// as a sliver of rounding is nowhere, so that something of it is left shrunk by half that on every side.
/// Where they overlap is measured, not either shape, so that a part of a shape thinner than [`TOUCHING`]
/// that lies across the other overlaps it too.
pub(super) fn overlap(first: &[Polygon], second: &[Polygon], meter: &mut Meter) -> Result<bool, Failed> {
    let both = joined(intersection(first, second, meter))?;
    if no_area(area_of(&both)) {
        return Ok(false);
    }
    Ok(!no_area(area_of(&joined(buffered(&both, -TOUCHING / 2.0, meter))?)))
}

/// Whether what the line `line` paints comes within [`TOUCHING`] of what the fill `fill` paints.
fn touch(shapes: &mut Shapes, fill: usize, line: usize, meter: &mut Meter) -> Result<bool, Failed> {
    let grown = shapes.grown(fill, meter)?.unwrap_or_default();
    let line = shapes.paint(line).map(|(_, parts)| parts).unwrap_or_default();
    Ok(!no_area(area_of(&joined(intersection(&grown, line, meter))?)))
}

/// Whether the shapes round the automatic area `index` of `shapes` close in on it ([`Order::closed_in`]),
/// each shape's box in `facts`, with `meter`'s work.
fn enclosed(shapes: &mut Shapes, facts: &[Facts], index: usize, meter: &mut Meter) -> Result<bool, Failed> {
    let reach = |other: usize| facts.get(other).and_then(|facts| facts.reach);
    let (Some(region), Some(bounds)) = (shapes.paint(index).map(|(_, parts)| parts.to_vec()), reach(index)) else { return Ok(false) };
    let mut around = Vec::new();
    for other in 0..shapes.len() {
        meter.charge(1)?;
        if other == index || shapes.left_out(other) || !reach(other).is_some_and(|other| near(&bounds, 2.0 * TOUCHING, &other)) {
            continue;
        }
        around.extend(shapes.grown(other, meter)?.unwrap_or_default());
    }
    let rim = joined(difference(&joined(buffered(&region, TOUCHING, meter))?, &region, meter))?;
    let all = area_of(&rim);
    let covered = joined(intersection(&rim, &joined(union([around.as_slice()], meter))?, meter))?;
    // A region with no strip round it, too small to measure, is closed in by nothing.
    Ok(!no_area(all) && area_of(&covered) >= CLOSED_IN * all)
}

/// `SC-I0907` saying how many of the `details`, each the area it meets and the detail, sew before that area
/// in `order`, and how many details there are; `None` when none does.
fn early(details: &[(usize, usize)], order: &[usize]) -> Option<Diagnostic> {
    let at = |index: usize| order.iter().position(|&sewn| sewn == index);
    let all: BTreeSet<usize> = details.iter().map(|&(_, detail)| detail).collect();
    let early: BTreeSet<usize> = details.iter().filter(|&&(area, detail)| at(detail) < at(area)).map(|&(_, detail)| detail).collect();
    let (count, of) = (early.len(), all.len());
    let message = match count {
        0 => return None,
        1 => format!(
            "1 of {of} details sews before a larger area round it: sewn after it, it would change thread more often, or break what \
             must sew before what."
        ),
        n => format!(
            "{n} of {of} details sew before a larger area round them: sewn after it, they would change thread more often, or break \
             what must sew before what."
        ),
    };
    Some(Diagnostic::new(Code::AutoOrder, message))
}

/// The square of the distance between boxes `a` and `b`: 0 when they overlap.
fn gap(a: &Envelope, b: &Envelope) -> f64 {
    let x = (b.min_x - a.max_x).max(a.min_x - b.max_x).max(0.0);
    let y = (b.min_y - a.max_y).max(a.min_y - b.max_y).max(0.0);
    x * x + y * y
}

/// The square of the distance between the centres of boxes `a` and `b`.
fn apart(a: &Envelope, b: &Envelope) -> f64 {
    let x = (a.min_x + a.max_x - b.min_x - b.max_x) / 2.0;
    let y = (a.min_y + a.max_y - b.min_y - b.max_y) / 2.0;
    x * x + y * y
}

/// The order as far as it is placed.
#[derive(Default)]
struct Sewing {
    /// The elements placed, in the order they sew.
    order: Vec<usize>,
    /// The elements placed.
    placed: BTreeSet<usize>,
    /// The thread sewing: the one the last placed element ends in; `None` before the first.
    thread: Option<Rgb>,
    /// The last placed.
    last: Option<usize>,
    /// The elements placed, in the same order, a turn of a thread each: a batch, or what is left of a run.
    turns: Vec<Vec<usize>>,
}

impl Sewing {
    /// Places element `index`, which `facts` says the last thread of.
    fn sew(&mut self, index: usize, facts: &[Facts]) {
        self.order.push(index);
        self.placed.insert(index);
        self.last = Some(index);
        self.thread = facts.get(index).and_then(Facts::last);
    }
}

/// What must sew before what.
#[derive(Clone, Default)]
struct Graph {
    /// The elements each element must sew before.
    after: Vec<BTreeSet<usize>>,
    /// How many elements not placed yet each element must sew after.
    waiting: Vec<usize>,
}

impl Graph {
    /// A graph of `count` elements, any of which may sew before any other.
    fn new(count: usize) -> Graph {
        Graph { after: vec![BTreeSet::new(); count], waiting: vec![0; count] }
    }

    /// `from` sews before `to`.
    fn add(&mut self, from: usize, to: usize) {
        if self.after.get_mut(from).is_some_and(|after| after.insert(to))
            && let Some(waiting) = self.waiting.get_mut(to)
        {
            *waiting += 1;
        }
    }

    /// Experiment: whether `from` must sew before `to`, over others too.
    fn leads(&self, from: usize, to: usize) -> bool {
        let (mut seen, mut next) = (BTreeSet::from([from]), vec![from]);
        while let Some(at) = next.pop() {
            for &then in self.after.get(at).into_iter().flatten() {
                if then == to {
                    return true;
                }
                if seen.insert(then) {
                    next.push(then);
                }
            }
        }
        false
    }

    /// How many elements not placed yet `index` must sew after.
    fn waiting(&self, index: usize) -> usize {
        self.waiting.get(index).copied().unwrap_or(0)
    }

    /// Places `from`, and gives the elements it held back that now wait for none.
    fn release(&mut self, from: usize) -> Vec<usize> {
        let Graph { after, waiting } = self;
        let mut freed = Vec::new();
        for &to in after.get(from).into_iter().flatten() {
            let Some(count) = waiting.get_mut(to) else { continue };
            *count = count.saturating_sub(1);
            if *count == 0 {
                freed.push(to);
            }
        }
        freed
    }

    /// Whether `to` must sew after `from`, through the elements between them, with `meter`'s work: a unit for
    /// each edge followed.
    fn reaches(&self, from: usize, to: usize, meter: &mut Meter) -> Result<bool, Exhausted> {
        let (mut seen, mut stack) = (BTreeSet::from([from]), vec![from]);
        while let Some(at) = stack.pop() {
            for &next in self.after.get(at).into_iter().flatten() {
                meter.charge(1)?;
                if next == to {
                    return Ok(true);
                }
                if seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        Ok(false)
    }
}

/// How many times the thread changes as the elements of `order` are sewn: from one element to the next, and
/// inside the elements sewn in several threads, as the plan changes it.
fn changes(order: &[usize], facts: &[Facts]) -> usize {
    let of = |index: usize| facts.get(index);
    let between = order.windows(2).filter(|pair| matches!(pair, [a, b] if of(*a).and_then(Facts::last) != of(*b).and_then(Facts::first)));
    between.count() + order.iter().filter_map(|&index| of(index)).map(Facts::changes).sum::<usize>()
}

/// `SC-I0907` saying the elements sew in an order of their own, with `after` thread changes where paint
/// order has `before`, and so how many times the machine is threaded each way: once more than it changes
/// thread, as a person with a machine of one needle counts.
fn summary(before: usize, after: usize) -> Diagnostic {
    let changes = |count: usize| if count == 1 { "1 thread change".to_string() } else { format!("{count} thread changes") };
    let threaded = |count: usize| if count == 0 { "once".to_string() } else { format!("{} times", count + 1) };
    let message = format!(
        "The elements are sewn in an order of their own: threaded {}, with {}, where paint order is threaded {}.",
        threaded(after),
        changes(after),
        threaded(before)
    );
    Diagnostic::new(Code::AutoOrder, message)
}

/// `SC-I0907` when ordering each turn whole needed more than the `work` the budget allows.
fn untoured(work: u64) -> Diagnostic {
    let message = format!("Ordering each thread's shapes together needed more than the work budget of {work} units, so the nearest shape sews next.");
    Diagnostic::new(Code::AutoOrder, message)
}

/// `SC-I0907` for the element `id`, the first in paint order of those not placed when choosing the order
/// needed more than the `work` the budget allows.
fn unplaced(work: u64, id: ElementId) -> Diagnostic {
    let message = format!(
        "Choosing the order the elements sew in needed more than the work budget of {work} units, so this element and the others not \
         placed by then sew in paint order, after those placed."
    );
    Diagnostic::new(Code::AutoOrder, message).with_element(id)
}

/// `SC-I0907` for the element `id`, the first of the run that finding the fewest thread changes needed more
/// than the `work` the budget allows for.
fn unsought(work: u64, id: ElementId) -> Diagnostic {
    let message = format!(
        "Finding the order with the fewest thread changes needed more than the work budget of {work} units, so from this element on each \
         thread sews while an element of it is free to sew, then the thread of the first free element in paint order, and every satin \
         column sews after the fills it borders."
    );
    Diagnostic::new(Code::AutoOrder, message).with_element(id)
}

#[cfg(test)]
mod tests;
