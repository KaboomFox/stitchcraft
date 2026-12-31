//! The colour a see-through paint shows (`REQ-SVG-019`): thread covers what is under it, so an automatic element
//! that a viewer sees through sews in the colour the drawing has there, its own laid over what lies beneath.
//!
//! **What a viewer draws.** A paint covers what is beneath it as far as its colour's alpha, its `fill-opacity` or
//! `stroke-opacity`, and a gradient's stops say. An element's `opacity` then fades the element with all that is
//! in it, as one picture: a [`Veil`]. Inside a veil an opaque shape still hides the shapes of the same veil
//! under it.
//!
//! **How the colour is found.** The reader has the whole design by then. It looks at 61 points or a few more
//! ([`BENEATH`]) spread evenly over the element's area, or along its line in 4 lanes across its width, and draws at each what a
//! viewer draws: the shapes that cover the point, from the lowest that still shows up to the element, over
//! white, the colour of an empty page. The colour that shows at the most points is the thread's, and of 2 at as many, the lighter. A
//! gradient counts in the colour it shows on average ([`super::gradient::Ramp`]). A pattern, a picture and text
//! beneath the element don't count: the reader has no colour of theirs.
//!
//! **One thread for colours nearly alike** (`REQ-SVG-026`). A drawing names its colours on purpose. Those worked out
//! here, and the averages of its gradients, come out a shade apart where the drawing means one: 4 walls shaded
//! alike by gradients of their own. Each would be a thread to change, and automatic digitizing, which threads
//! each thread once, would sew the windows' threads before most of the walls, which then reach over them. So a
//! colour worked out within [`ALIKE`] of the thread of another element takes that thread, the nearest of them,
//! unless the thread sews something whose box meets the element's: 2 shades side by side stay 2.
//!
//! **A sheen is left out** (`REQ-SVG-028`). A gloss or a shade over a whole logo is faint, and sewn in one thread it hides
//! all the shapes it only tints. So the reader weighs 2 mistakes at the points it looked at: how far the one thread is
//! from what the drawing shows, and how far what lies beneath is without the element. When the second is the smaller the
//! element isn't sewn, and `SC-W0802` says so. Over one colour the thread is exact, so there it always sews.
//!
//! **What costs.** A unit for each pair of an element looked through and one under it, for each point and shape
//! tested there, and for each segment of the shape. The search has half of the budget to itself, and when that is
//! spent the elements left are laid over white, which `SC-W0802` says.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::budget::{Budget, Exhausted, Meter};
use stitchcraft_core::{Point, Rect};
use stitchcraft_engine::design::{ClipShape, Element, FillRule, Path, Shape, mark};
use stitchcraft_engine::normalize::stroke::{distance_to_segment, flatten};
use stitchcraft_plan::palette::color::{Lab, ciede2000};
use stitchcraft_plan::{Rgb, Thread};

use super::Reader;

/// How many points of an element say what lies beneath it, and how many level lines those of an area lie on. A
/// prime number of points: along lines of one length, as a rectangle's, they then don't stand in columns.
const BENEATH: Spread = Spread { points: 61, rows: 16 };

/// The points of an element that say what a gradient shows on it: more, as each costs less.
pub(super) const GRADED: Spread = Spread { points: 997, rows: 32 };

/// How far apart, by CIEDE2000, 2 colours are that one thread sews: about 1 is the least an eye sees, and the threads
/// of a palette are 5 to 20 apart ([`ciede2000`]), so no 2 threads are as near.
const ALIKE: f64 = 3.0;

/// The most of an element, as a share, that may lie on bare fabric for it to be left out as a sheen over the shapes beneath.
const BARE: f64 = 0.1;

/// How little of what is beneath may still show, as a share: less than half a step of a colour's channel.
const HIDDEN: f64 = 1.0 / 512.0;

/// How many points an element is looked at in.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spread {
    points: u32,
    rows: u32,
}

/// The lanes along a line that its points lie in, as shares of its width from its middle.
const LANES: [f64; 4] = [-0.375, 0.375, -0.125, 0.125];

/// An `opacity` below 1 of an element, over it and all that is in it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Veil {
    pub opacity: f64,
    /// The veil it lies in, by its place in the reader's list.
    pub up: Option<usize>,
    /// How many veils it lies in.
    pub depth: u32,
}

/// How many veils may lie in one another. A veil in more fades with the one round it, as one, which only shows
/// where shapes of both overlap.
const DEEPEST: u32 = 16;

/// How a design element shows in the drawing, beside its colour.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shown {
    /// How far its paint covers what is beneath it, from 0 to 1, veils aside.
    pub alpha: f64,
    /// The innermost veil over it.
    pub veil: Option<usize>,
    /// The warning that says the colour its gradient shows on average, by its place in the reader's list.
    pub graded: Option<usize>,
}

/// What looking through an element found.
struct Looked {
    /// Its place in the reader's list.
    at: usize,
    /// The colour it shows.
    colour: Rgb,
    /// Whether it is left out, as the module's docs say.
    faint: bool,
}

/// The box round something: its left, top, right and bottom, in millimetres.
type Around = [f64; 4];

/// An area: its outline as polylines, each back at its start, and its rule.
type Ruled = (Vec<Vec<Point>>, FillRule);

/// An element's shape as polylines, to look for points in.
struct Flat<'e> {
    lines: Vec<Vec<Point>>,
    clips: Vec<Vec<Ruled>>,
    around: Around,
    element: &'e Element,
}

impl<'e> Flat<'e> {
    /// `element` flattened, whose box is `around`.
    fn new(element: &'e Element, around: Around, meter: &mut Meter) -> Result<Flat<'e>, Exhausted> {
        let area = |shape: &ClipShape, meter: &mut Meter| Ok((polylines(&shape.path, true, meter)?, shape.rule));
        let mut clips = Vec::new();
        for clip in &element.clips {
            clips.push(clip.shapes.iter().map(|shape| area(shape, meter)).collect::<Result<Vec<Ruled>, Exhausted>>()?);
        }
        let filled = matches!(element.shape, Shape::Fill { .. });
        Ok(Flat { lines: polylines(element.shape.path(), filled, meter)?, clips, around, element })
    }

    /// Whether the shape covers `at`, its clips applied.
    fn covers(&self, at: Point, meter: &mut Meter) -> Result<bool, Exhausted> {
        meter.charge(1)?;
        if !meet(&self.around, &[at.x(), at.y(), at.x(), at.y()]) {
            return Ok(false);
        }
        let on = match &self.element.shape {
            Shape::Fill { rule, .. } => inside(&self.lines, *rule, at, meter)?,
            Shape::Stroke { width, .. } => near(&self.lines, width.get() / 2.0, at, meter)?,
        };
        if !on {
            return Ok(false);
        }
        for clip in &self.clips {
            let mut within = false;
            for (lines, rule) in clip {
                within = within || inside(lines, *rule, at, meter)?;
            }
            if !within {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// Whether 2 boxes meet.
fn meet([l, t, r, b]: &Around, [left, top, right, bottom]: &Around) -> bool {
    l <= right && left <= r && t <= bottom && top <= b
}

/// The box round `shape`, a stroke's width counted; `None` of a shape without points.
fn around(shape: &Shape) -> Option<Around> {
    let reach = if let Shape::Stroke { width, .. } = shape { width.get() / 2.0 } else { 0.0 };
    let round = Rect::around(shape.path().points())?;
    Some([round.min().x() - reach, round.min().y() - reach, round.max().x() + reach, round.max().y() + reach])
}

/// Whether one thread sews 2 colours `apart` from each other, nearer than [`ALIKE`].
fn alike(apart: f64) -> bool {
    apart < ALIKE
}

/// The subpaths of `path` as polylines, those of an area, `filled`, back at their start.
fn polylines(path: &Path, filled: bool, meter: &mut Meter) -> Result<Vec<Vec<Point>>, Exhausted> {
    let mut lines: Vec<Vec<Point>> = flatten(path, mark::FLAT, meter)?.pieces.into_iter().map(|piece| piece.points).collect();
    if filled {
        for line in &mut lines {
            line.extend(line.first().copied());
        }
    }
    Ok(lines)
}

/// The segments of `lines`.
fn segments(lines: &[Vec<Point>]) -> impl Iterator<Item = (Point, Point)> {
    lines.iter().flat_map(|line| line.iter().copied().zip(line.iter().copied().skip(1)))
}

/// Where the level line at `y` crosses `lines`, from the left, and which way each crossing segment runs: 1 down
/// the page and -1 up. A unit of work for each segment.
fn crossings(lines: &[Vec<Point>], y: f64, meter: &mut Meter) -> Result<Vec<(f64, i32)>, Exhausted> {
    let mut found = Vec::new();
    for (a, b) in segments(lines) {
        meter.charge(1)?;
        let (from, to) = (a.y() <= y, b.y() <= y);
        if from != to {
            found.push((a.lerp(b, (y - a.y()) / (b.y() - a.y())).x(), i32::from(from) - i32::from(to)));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(found)
}

/// Whether what `lines` wind round `turns` times is inside under `rule`.
const fn holds(rule: FillRule, turns: i32) -> bool {
    match rule {
        FillRule::NonZero => turns != 0,
        FillRule::EvenOdd => turns % 2 != 0,
    }
}

/// Whether `at` lies in the area of `lines` under `rule`.
fn inside(lines: &[Vec<Point>], rule: FillRule, at: Point, meter: &mut Meter) -> Result<bool, Exhausted> {
    let turns = crossings(lines, at.y(), meter)?.into_iter().take_while(|(x, _)| *x <= at.x()).map(|(_, way)| way).sum();
    Ok(holds(rule, turns))
}

/// Whether `at` lies within `half` of `lines`. A unit of work for each segment.
fn near(lines: &[Vec<Point>], half: f64, at: Point, meter: &mut Meter) -> Result<bool, Exhausted> {
    for (a, b) in segments(lines) {
        meter.charge(1)?;
        if distance_to_segment(at, a, b) <= half {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The points of `spread` over `shape`, evenly, as the module's docs say, with a unit of work for each segment
/// looked at and each point. None of a shape without an area, or of a line without a length.
pub(super) fn points(shape: &Shape, spread: Spread, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    // Stretches the points lie along, one after another, and how far aside of each.
    let mut stretches: Vec<(Point, Point)> = Vec::new();
    let lanes = match shape {
        Shape::Fill { path, rule, .. } => {
            let lines = polylines(path, true, meter)?;
            let Some(round) = Rect::around(lines.iter().flatten().copied()) else { return Ok(Vec::new()) };
            for row in 0..spread.rows {
                let y = round.min().y() + round.height() * (f64::from(row) + 0.5) / f64::from(spread.rows);
                let mut turns = 0;
                let crossed = crossings(&lines, y, meter)?;
                for ((x, way), (next, _)) in crossed.iter().zip(crossed.iter().skip(1)) {
                    turns += way;
                    if holds(*rule, turns) {
                        stretches.extend(Point::new(*x, y).ok().zip(Point::new(*next, y).ok()));
                    }
                }
            }
            vec![0.0]
        }
        Shape::Stroke { path, width, .. } => {
            stretches.extend(segments(&polylines(path, false, meter)?));
            LANES.map(|lane| lane * width.get()).to_vec()
        }
    };
    let total: f64 = stretches.iter().map(|(a, b)| a.distance(*b)).sum();
    if total == 0.0 {
        return Ok(Vec::new());
    }
    let step = total / f64::from(spread.points.div_ceil(u32::try_from(lanes.len()).unwrap_or(1)));
    let mut found = Vec::new();
    // How far along its stretch the next point lies.
    let mut along = step / 2.0;
    for (a, b) in stretches {
        meter.charge(1)?;
        let length = a.distance(b);
        while along < length {
            meter.charge(1)?;
            let (on, dx, dy) = (a.lerp(b, along / length), (b.x() - a.x()) / length, (b.y() - a.y()) / length);
            found.extend(lanes.iter().filter_map(|aside| Point::new(on.x() - dy * aside, on.y() + dx * aside).ok()));
            along += step;
        }
        along -= length;
    }
    Ok(found)
}

/// A picture as far as it is drawn at a point: its colour, each channel times how far it covers, and how far.
#[derive(Clone, Copy, Debug, Default)]
struct Drawn {
    channels: [f64; 3],
    alpha: f64,
}

impl Drawn {
    /// `colour`, covering `alpha`.
    fn of(colour: Rgb, alpha: f64) -> Drawn {
        Drawn { channels: [colour.r, colour.g, colour.b].map(|channel| f64::from(channel) * alpha), alpha }
    }

    /// `over`, faded to `opacity`, laid over this.
    fn under(self, over: Drawn, opacity: f64) -> Drawn {
        let left = 1.0 - over.alpha * opacity;
        let [r, g, b] = self.channels;
        let [over_r, over_g, over_b] = over.channels;
        Drawn {
            channels: [r * left + over_r * opacity, g * left + over_g * opacity, b * left + over_b * opacity],
            alpha: self.alpha * left + over.alpha * opacity,
        }
    }

    /// The colour of an opaque picture.
    fn colour(self) -> Rgb {
        let [r, g, b] = self.channels.map(channel);
        Rgb::new(r, g, b)
    }
}

/// `value` as a colour's channel, rounded and kept from 0 to 255.
pub(super) fn channel(value: f64) -> u8 {
    let whole = value.round().clamp(0.0, 255.0);
    (0..=u8::MAX).find(|byte| f64::from(*byte) >= whole).unwrap_or(u8::MAX)
}

/// What a viewer shows on an empty page.
const WHITE: Rgb = Rgb::new(255, 255, 255);

impl Reader<'_, '_, '_> {
    /// The veil of an element whose own `opacity` is `opacity`, in the veil `up`: `up` itself at 1, and else a new
    /// one, by its place in the reader's list.
    pub(super) fn veiled(&mut self, opacity: f64, up: Option<usize>) -> Option<usize> {
        if opacity >= 1.0 {
            return up;
        }
        let veil = match up.and_then(|up| self.veils.get(up)) {
            Some(round) if round.depth >= DEEPEST => Veil { opacity: opacity * round.opacity, ..*round },
            Some(round) => Veil { opacity, up, depth: round.depth + 1 },
            None => Veil { opacity, up, depth: 1 },
        };
        self.veils.push(veil);
        Some(self.veils.len() - 1)
    }

    /// Gives every automatic element that a viewer sees through the thread of the colour it shows, as the module's
    /// docs say, and says so of each.
    pub(super) fn show(&mut self) {
        let through = |element: &Element, shown: &Shown| {
            element.automatic && (shown.alpha < 1.0 || shown.veil.is_some()) && !element.name.as_deref().is_some_and(marks)
        };
        let all = self.elements.iter().zip(&self.shown).enumerate();
        let looked: Vec<usize> = all.filter(|(_, (element, shown))| through(element, shown)).map(|(at, _)| at).collect();
        // The elements whose colours the reader works out, which the drawing doesn't name.
        let worked_out: BTreeSet<usize> =
            looked.iter().copied().chain(self.shown.iter().enumerate().filter(|(_, shown)| shown.graded.is_some()).map(|(at, _)| at)).collect();
        if worked_out.is_empty() {
            return;
        }
        let mut meter = Budget { max_work: self.budget.max_work / 2, ..*self.budget }.meter();
        let mut found: Vec<Looked> = Vec::new();
        let spent = self.look(&looked, &mut meter, &mut found).is_err();
        if spent {
            let message = format!(
                "The colours of {} see-through shapes are laid over white, where what lies beneath them takes more work to find than the budget \
                 allows.",
                looked.len() - found.len()
            );
            self.note(None, message, None);
            for &at in looked.iter().skip(found.len()) {
                let alone = [at].into_iter().filter_map(|at| self.elements.get(at).zip(self.shown.get(at)));
                found.push(Looked { at, colour: self.composed(alone), faint: false });
            }
        }
        for looked in &found {
            if let Some(element) = self.elements.get_mut(looked.at) {
                element.thread = Thread::new(looked.colour);
            }
        }
        let faint: BTreeSet<usize> = found.iter().filter(|looked| looked.faint).map(|looked| looked.at).collect();
        self.leave_out(&faint);
        let worked_out: BTreeSet<usize> = worked_out.difference(&faint).copied().collect();
        // Without the work left to look for them, each element keeps the thread of its own colour.
        let shared = self.shared(&worked_out, &faint, &mut meter).unwrap_or_default();
        for at in worked_out {
            let Some((element, shown)) = self.elements.get_mut(at).zip(self.shown.get(at).copied()) else { continue };
            let own = element.thread.color;
            let thread = shared.get(&at).copied();
            if let Some(thread) = thread {
                element.thread = Thread::new(thread);
            }
            // Its id is `svg:<label>:<part>`.
            let id = element.id.as_str().to_string();
            let (label, part) = id.strip_prefix("svg:").and_then(|id| id.rsplit_once(':')).unwrap_or_default();
            let instead = thread.map_or(String::new(), |thread| format!(" Another shape's thread, {thread}, is nearly that colour and sews it."));
            if found.iter().any(|looked| looked.at == at) {
                let message =
                    format!("The {part} of `{label}` is see-through; it is stitched in the colour it shows over what is beneath it, {own}.{instead}");
                self.note(Some(label), message, None);
            } else if let Some(note) = shown.graded.and_then(|graded| self.warnings.get_mut(graded)) {
                note.message.push_str(&instead);
            }
        }
        self.without(&faint);
    }

    /// Says of each element of `faint` that it is left out.
    fn leave_out(&mut self, faint: &BTreeSet<usize>) {
        for at in faint {
            let Some(element) = self.elements.get(*at) else { continue };
            let id = element.id.as_str().to_string();
            let (label, part) = id.strip_prefix("svg:").and_then(|id| id.rsplit_once(':')).unwrap_or_default();
            let message = format!(
                "The {part} of `{label}` is so faint that the shapes beneath it look more like the drawing without it than under one thread; it \
                 is left out."
            );
            self.note(Some(label), message, None);
        }
    }

    /// Takes the elements of `faint`, by their places, out of the design, and moves each text to its place among those left.
    /// How each element shows isn't read after this.
    fn without(&mut self, faint: &BTreeSet<usize>) {
        if faint.is_empty() {
            return;
        }
        for text in &mut self.texts {
            text.after -= faint.range(..text.after).count();
        }
        let mut at = 0..;
        self.elements.retain(|_| at.next().is_none_or(|at| !faint.contains(&at)));
    }

    /// The thread of another element for each element of `worked_out` that one is nearly alike for, as the module's
    /// docs say, in paint order: each may take the thread of any element the drawing colours itself, or of one
    /// before it, but none of `faint`, which aren't sewn. A unit of `meter`'s work for each pair looked at.
    fn shared(&self, worked_out: &BTreeSet<usize>, faint: &BTreeSet<usize>, meter: &mut Meter) -> Result<BTreeMap<usize, Rgb>, Exhausted> {
        // The boxes of the elements each thread sews.
        let mut threads: BTreeMap<Rgb, Vec<Around>> = BTreeMap::new();
        for (_, element) in self.elements.iter().enumerate().filter(|(at, _)| !worked_out.contains(at) && !faint.contains(at)) {
            meter.charge(1)?;
            threads.entry(element.thread.color).or_default().extend(around(&element.shape));
        }
        let mut shared = BTreeMap::new();
        for &at in worked_out {
            let Some((element, own)) = self.elements.get(at).and_then(|element| Some((element, around(&element.shape)?))) else { continue };
            let colour = element.thread.color;
            meter.charge(threads.values().map(|boxes| boxes.len() as u64).sum())?;
            let near = threads.iter().filter(|(_, boxes)| !boxes.iter().any(|other| meet(&own, other)));
            let near = near.map(|(thread, _)| (ciede2000(Lab::from_rgb(colour), Lab::from_rgb(*thread)), *thread));
            let nearest =
                if threads.contains_key(&colour) { None } else { near.filter(|(apart, _)| alike(*apart)).min_by(|a, b| a.0.total_cmp(&b.0)) };
            let thread = nearest.map_or(colour, |(_, thread)| thread);
            if nearest.is_some() {
                shared.insert(at, thread);
            }
            threads.entry(thread).or_default().push(own);
        }
        Ok(shared)
    }

    /// The colour each element of `looked` shows, in their order, as far as `meter` lasts, into `found`.
    fn look(&self, looked: &[usize], meter: &mut Meter, found: &mut Vec<Looked>) -> Result<(), Exhausted> {
        let mut flat = Vec::new();
        for (element, shown) in self.elements.iter().zip(&self.shown) {
            // An element without points covers nothing.
            flat.push((Flat::new(element, around(&element.shape).unwrap_or_default(), meter)?, shown));
        }
        // The thread that `element` at `place` sews in, as far as it is `found`, which is in paint order; `None` of one left out.
        let sews = |place: usize, element: &Element, found: &[Looked]| match found.binary_search_by_key(&place, |looked| looked.at) {
            Ok(looked) => found.get(looked).filter(|looked| !looked.faint).map(|looked| looked.colour),
            Err(_) => Some(element.thread.color),
        };
        for &at in looked {
            let Some(((own, shown), below)) = flat.get(..=at).and_then(<[_]>::split_last) else { continue };
            // The element, and what may lie beneath it, from the top down. A mark is no part of the drawing.
            let mut stack = vec![(at, own, *shown)];
            for (place, (other, shown)) in below.iter().enumerate().rev() {
                meter.charge(1)?;
                if meet(&own.around, &other.around) && !other.element.name.as_deref().is_some_and(marks) {
                    stack.push((place, other, *shown));
                }
            }
            let mut colours: BTreeMap<Rgb, u32> = BTreeMap::new();
            // At each point, what the drawing shows, and the thread that sews beneath the element there, if any does.
            let mut seen: Vec<(Rgb, Option<Rgb>)> = Vec::new();
            for point in points(&own.element.shape, BENEATH, meter)? {
                // How much of what is beneath still shows, at most. The shapes in one veil count once, as together
                // they cover at least as much as one of them.
                let (mut left, mut veils, mut here, mut beneath) = (1.0, Vec::new(), Vec::new(), None);
                for (place, other, shown) in &stack {
                    if left < HIDDEN {
                        break;
                    }
                    if other.covers(point, meter)? {
                        let (covers, outermost) = self.covers(shown);
                        if outermost.is_none() || !veils.contains(&outermost) {
                            left *= 1.0 - covers;
                            veils.push(outermost);
                        }
                        if *place != at {
                            beneath = beneath.or_else(|| sews(*place, other.element, found));
                        }
                        here.push((other.element, *shown));
                    } else if here.is_empty() {
                        // A part of the element that a clip cuts off doesn't show.
                        break;
                    }
                }
                if !here.is_empty() {
                    let shows = self.composed(here.into_iter().rev());
                    *colours.entry(shows).or_default() += 1;
                    seen.push((shows, beneath));
                }
            }
            let light = |colour: Rgb| [colour.r, colour.g, colour.b].into_iter().map(u32::from).sum::<u32>();
            let most = colours.into_iter().max_by_key(|(colour, count)| (*count, light(*colour), Reverse(*colour)));
            // None of its points shows when its clips leave nothing of it: it isn't sewn then.
            let colour = most.map_or_else(|| self.composed([(own.element, *shown)].into_iter()), |(colour, _)| colour);
            // A command tied to it, such as a trim, needs it.
            let faint = own.element.params.iter().next().is_none() && fainter(colour, &seen, meter)?;
            found.push(Looked { at, colour, faint });
        }
        Ok(())
    }

    /// How far an element shown as `shown` covers what is beneath all of its veils, and the outermost of them.
    fn covers(&self, shown: &Shown) -> (f64, Option<usize>) {
        let (mut covers, mut outermost, mut veil) = (shown.alpha, None, shown.veil);
        while let Some(at) = veil {
            outermost = Some(at);
            let round = self.veils.get(at);
            covers *= round.map_or(1.0, |veil| veil.opacity);
            veil = round.and_then(|veil| veil.up);
        }
        (covers, outermost)
    }

    /// The colour of `drawn`, from the lowest up, over white: each laid over what is under it in its innermost
    /// veil, and each veil, once all of it is drawn, over what is under the veil.
    fn composed<'e>(&self, drawn: impl Iterator<Item = (&'e Element, &'e Shown)>) -> Rgb {
        // The pictures being drawn: the page, and each open veil's.
        let mut open: Vec<(Option<usize>, Drawn)> = vec![(None, Drawn::of(WHITE, 1.0))];
        for (element, shown) in drawn {
            let mut chain = Vec::new();
            let mut veil = shown.veil;
            while let Some(at) = veil {
                chain.push(at);
                veil = self.veils.get(at).and_then(|veil| veil.up);
            }
            // The veils that don't hold it are drawn whole.
            while open.last().is_some_and(|(veil, _)| veil.is_some_and(|veil| !chain.contains(&veil))) {
                self.close(&mut open);
            }
            for veil in chain.into_iter().rev().filter(|veil| !open.iter().any(|(open, _)| *open == Some(*veil))).collect::<Vec<_>>() {
                open.push((Some(veil), Drawn::default()));
            }
            if let Some((_, picture)) = open.last_mut() {
                *picture = picture.under(Drawn::of(element.thread.color, shown.alpha), 1.0);
            }
        }
        while open.len() > 1 {
            self.close(&mut open);
        }
        open.first().map_or(WHITE, |(_, page)| page.colour())
    }

    /// Lays the innermost open veil's picture over the one it lies in.
    fn close(&self, open: &mut Vec<(Option<usize>, Drawn)>) {
        let Some((veil, picture)) = open.pop() else { return };
        let opacity = veil.and_then(|at| self.veils.get(at)).map_or(1.0, |veil| veil.opacity);
        if let Some((_, under)) = open.last_mut() {
            *under = under.under(picture, opacity);
        }
    }
}

/// Whether what sews beneath an element looks more like the drawing without it than sewn over in `colour`: at the points
/// `seen`, each with what the drawing shows and the thread beneath, the threads beneath are nearer by CIEDE2000 in all. Never
/// where more than [`BARE`] of the points have no thread beneath and show it: it is a part of its own there. A unit of `meter`'s
/// work for each point.
fn fainter(colour: Rgb, seen: &[(Rgb, Option<Rgb>)], meter: &mut Meter) -> Result<bool, Exhausted> {
    meter.charge(seen.len() as u64)?;
    let apart = |a: Rgb, b: Rgb| ciede2000(Lab::from_rgb(a), Lab::from_rgb(b));
    // White over the empty page shows nothing there.
    let bare = seen.iter().filter(|(shows, beneath)| beneath.is_none() && !alike(apart(*shows, WHITE))).count();
    if bare as f64 > BARE * seen.len() as f64 {
        return Ok(false);
    }
    let sewn: f64 = seen.iter().map(|(shows, _)| apart(*shows, colour)).sum();
    let left_out: f64 = seen.iter().map(|(shows, beneath)| apart(*shows, beneath.unwrap_or(WHITE))).sum();
    Ok(left_out < sewn)
}

/// Whether an element named `name` is a mark or a guide, which the design leaves out.
fn marks(name: &str) -> bool {
    [mark::KEEP, mark::GUIDE].into_iter().any(|marker| mark::note(name, marker).is_some())
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Mm;
    use stitchcraft_engine::design::{Cap, Join, Reading, Segment, Subpath};

    use super::*;

    fn at(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// The line through `points`, open.
    fn path(points: &[(f64, f64)]) -> Path {
        let mut points = points.iter().map(|(x, y)| at(*x, *y));
        Path { subpaths: vec![Subpath { start: points.next().unwrap(), segments: points.map(Segment::Line).collect(), closed: false }] }
    }

    fn stroke(points: &[(f64, f64)], width: f64) -> Shape {
        Shape::Stroke { path: path(points), width: Mm::new(width).unwrap(), join: Join::Round, cap: Cap::Butt }
    }

    /// `found` are the points `expected`, to a billionth.
    #[track_caller]
    fn same(found: &[Point], expected: &[(f64, f64)]) {
        assert_eq!(found.len(), expected.len(), "{found:?}");
        for (a, (x, y)) in found.iter().zip(expected) {
            assert!((a.x() - x).abs() < 1e-9 && (a.y() - y).abs() < 1e-9, "{a:?} is not ({x}, {y})");
        }
    }

    #[test]
    fn req_svg_028_a_tenth_on_bare_fabric_is_an_edge_and_more_is_a_part() {
        let grey = Rgb::new(200, 200, 200);
        // Of 10 or 9 points one lies on bare fabric. Beneath the others is what the drawing shows.
        let faint = |points: usize| {
            let mut seen = vec![(grey, Some(grey)); points - 1];
            seen.push((grey, None));
            fainter(Rgb::new(0, 0, 0), &seen, &mut Budget::DEFAULT.meter()).unwrap()
        };
        assert!(faint(10) && !faint(9));
    }

    #[test]
    fn req_svg_019_the_points_of_a_line_lie_evenly_along_it_in_4_lanes() {
        // 3 long to the right, then 5 long at 3 across and 4 down: every 2 from 1 on, the second on the corner,
        // which is the second stretch's. The lanes lie 3 and 1 to either side, square to the stretch.
        let line = stroke(&[(2.0, 1.0), (5.0, 1.0), (8.0, 5.0)], 8.0);
        let found = points(&line, Spread { points: 15, rows: 1 }, &mut Budget::DEFAULT.meter()).unwrap();
        let slanted = |x: f64, y: f64| [-3.0, 3.0, -1.0, 1.0].map(|aside| (x - 0.8 * aside, y + 0.6 * aside));
        let expected = [[(3.0, -2.0), (3.0, 4.0), (3.0, 0.0), (3.0, 2.0)], slanted(5.0, 1.0), slanted(6.2, 2.6), slanted(7.4, 4.2)];
        same(&found, expected.as_flattened());
        // None on a line of no length.
        assert!(points(&stroke(&[(2.0, 1.0), (2.0, 1.0)], 8.0), BENEATH, &mut Budget::DEFAULT.meter()).unwrap().is_empty());
    }

    #[test]
    fn req_svg_019_the_points_of_an_area_lie_evenly_along_its_rows() {
        // A shape 4 high that isn't drawn back to its start: 7 wide a quarter of the way down, and 5 at 3 quarters.
        let shape = Shape::Fill { path: path(&[(1.0, 2.0), (9.0, 2.0), (9.0, 6.0), (5.0, 6.0)]), rule: FillRule::NonZero, gradient: None };
        let found = points(&shape, Spread { points: 3, rows: 2 }, &mut Budget::DEFAULT.meter()).unwrap();
        same(&found, &[(4.0, 3.0), (8.0, 3.0), (7.0, 5.0)]);
    }

    #[test]
    fn req_svg_019_an_area_is_what_its_rule_says_its_outline_winds_round() {
        let inside = |points: &[(f64, f64)], rule: FillRule, x: f64, y: f64| {
            let meter = &mut Budget::DEFAULT.meter();
            inside(&polylines(&path(points), true, meter).unwrap(), rule, at(x, y), meter).unwrap()
        };
        // A kite with 2 corners on the level looked at, which count once each, whichever way it is drawn.
        let mut kite = vec![(5.0, 1.0), (9.0, 4.0), (6.0, 8.0), (2.0, 4.0)];
        for _ in 0..2 {
            for rule in [FillRule::NonZero, FillRule::EvenOdd] {
                assert_eq!([1.0, 5.0, 10.0].map(|x| inside(&kite, rule, x, 4.0)), [false, true, false], "{rule:?}");
                assert_eq!([3.4, 3.6, 6.9, 7.1].map(|x| inside(&kite, rule, x, 2.5)), [false, true, true, false]);
            }
            kite.reverse();
        }
        // Wound round twice, one way or the other, or 3 times.
        for (turns, even) in [(0, false), (1, true), (-1, true), (2, false), (-2, false), (3, true)] {
            assert_eq!((holds(FillRule::EvenOdd, turns), holds(FillRule::NonZero, turns)), (even, turns != 0), "{turns}");
        }
    }

    #[test]
    fn req_svg_019_a_line_covers_what_lies_within_half_its_width() {
        assert_eq!(around(&stroke(&[(2.0, 11.0), (5.0, 7.0)], 3.0)), Some([0.5, 5.5, 6.5, 12.5]));
        let near = |half: f64, x: f64, y: f64| near(&[vec![at(1.0, 2.0), at(7.0, 10.0)]], half, at(x, y), &mut Budget::DEFAULT.meter()).unwrap();
        // 5 square off its middle, (4, 6), and 5 past its end.
        assert!(near(5.0, 8.0, 3.0) && !near(4.9, 8.0, 3.0));
        assert!(near(5.0, 10.0, 14.0) && !near(4.9, 10.0, 14.0));
        // An element's own width: 10 wide, it covers 4 square off its middle, and not 6, though its box holds both.
        let doc = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path d="M 20 20 L 60 50" fill="none" stroke="red" stroke-width="10"/></svg>"#;
        let design = Reader::new(&Budget::DEFAULT, Reading::default()).read(&roxmltree::Document::parse(doc).unwrap()).unwrap().design;
        let [element] = design.elements() else { panic!("{:?}", design.elements()) };
        let (ends, meter): (Vec<Point>, _) = (element.shape.path().points().collect(), &mut Budget::DEFAULT.meter());
        let flat = Flat::new(element, around(&element.shape).unwrap(), meter).unwrap();
        let mut off = |share: f64| {
            let (middle, along) = (ends[0].lerp(ends[1], 0.5), share * 10.0 / 50.0);
            flat.covers(at(middle.x() - along * (ends[1].y() - ends[0].y()), middle.y() + along * (ends[1].x() - ends[0].x())), meter).unwrap()
        };
        assert_eq!([0.4, 0.6, -0.4, -0.6].map(&mut off), [true, false, true, false]);
        // Boxes that touch meet, on any side, and those a hair apart don't.
        let own = [2.0, 3.0, 5.0, 7.0];
        for (x, y) in [(3.0, 0.0), (-3.0, 0.0), (0.0, 4.0), (0.0, -4.0)] {
            let beside = |by: f64| [2.0 + x * by, 3.0 + y * by, 5.0 + x * by, 7.0 + y * by];
            assert!(meet(&own, &beside(1.0)) && !meet(&own, &beside(1.001)), "({x}, {y})");
        }
    }

    #[test]
    fn req_svg_026_colours_nearer_than_3_are_alike() {
        assert_eq!([2.999, ALIKE, 3.001].map(alike), [true, false, false]);
    }

    #[test]
    fn req_svg_019_veils_lie_in_one_another_so_deep_and_fade_as_much_deeper() {
        let mut reader = Reader::new(&Budget::DEFAULT, Reading::default());
        let innermost = (0..20).fold(None, |up, _| reader.veiled(0.9, up));
        assert_eq!(reader.veils.iter().map(|veil| veil.depth).max(), Some(DEEPEST));
        let (covers, outermost) = reader.covers(&Shown { alpha: 0.5, veil: innermost, graded: None });
        assert!((covers - 0.5 * (0..20).fold(1.0, |faded, _| faded * 0.9)).abs() < 1e-12 && outermost == Some(0), "{covers}");
    }

    #[test]
    fn req_svg_019_the_search_has_half_of_the_budget() {
        let shapes = r#"<rect width="20" height="20" fill="red" opacity="0.6"/>"#.repeat(9);
        let doc = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">{shapes}</svg>"#);
        let doc = roxmltree::Document::parse(&doc).unwrap();
        // The warnings of the search alone, within a budget of `max_work` for all of the reading.
        let says = |max_work: u64| {
            let budget = Budget { max_work, ..Budget::DEFAULT };
            let mut reader = Reader::new(&Budget::DEFAULT, Reading { auto: true, ..Reading::default() });
            reader.elements = reader.read(&doc).unwrap().design.elements().to_vec();
            reader.budget = &budget;
            let looked: Vec<usize> = (0..reader.elements.len()).collect();
            let within = reader.look(&looked, &mut budget.meter(), &mut Vec::new()).is_ok();
            reader.show();
            (within, reader.warnings.iter().any(|said| said.message.contains("laid over white")))
        };
        // The least work the search does it in, a unit too little of which isn't enough.
        let (mut short, mut least) = (0, 10_000_000);
        while least - short > 1 {
            let half = u64::midpoint(short, least);
            if says(half).0 { least = half } else { short = half }
        }
        assert!(least > 1000, "{least}");
        // Half as much again is too little for all of the reading, and twice as much enough.
        assert_eq!([says(least * 3 / 2).1, says(least * 2 + 2).1], [true, false]);
    }
}
