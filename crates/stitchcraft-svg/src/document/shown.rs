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
//! **What costs.** A unit for each pair of an element looked through and one under it, for each point and shape
//! tested there, and for each segment of the shape. The search has half of the budget to itself, and when that is
//! spent the elements left are laid over white, which `SC-W0802` says.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::budget::{Budget, Exhausted, Meter};
use stitchcraft_engine::design::{Clip, Element, FillRule, Shape, mark};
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

/// A place in the design, in millimetres.
type At = (f64, f64);

/// An area's outline, as polylines, and its rule.
type Ruled = (Vec<Vec<At>>, FillRule);

/// An element's shape as polylines, to look for points in.
struct Flat<'e> {
    lines: Vec<Vec<At>>,
    /// The rule of an area, or half the width of a line.
    how: Result<FillRule, f64>,
    clips: Vec<Vec<Ruled>>,
    /// The box round it: its left, top, right and bottom.
    around: [f64; 4],
    element: &'e Element,
}

impl<'e> Flat<'e> {
    fn new(element: &'e Element, meter: &mut Meter) -> Result<Flat<'e>, Exhausted> {
        let lines = polylines(&element.shape, meter)?;
        let how = match &element.shape {
            Shape::Fill { rule, .. } => Ok(*rule),
            Shape::Stroke { width, .. } => Err(width.get() / 2.0),
        };
        let reach = how.err().unwrap_or(0.0);
        let [left, top, right, bottom] = mark::bounds(lines.iter().flatten().copied()).unwrap_or_default();
        let mut clips = Vec::new();
        for clip in &element.clips {
            clips.push(clipped(clip, meter)?);
        }
        Ok(Flat { lines, how, clips, around: [left - reach, top - reach, right + reach, bottom + reach], element })
    }

    /// Whether the boxes round the 2 shapes meet.
    fn meets(&self, other: &Flat<'_>) -> bool {
        meet(&self.around, &other.around)
    }

    /// Whether the shape covers `at`, its clips applied.
    fn covers(&self, at: At, meter: &mut Meter) -> Result<bool, Exhausted> {
        meter.charge(1)?;
        let [left, top, right, bottom] = self.around;
        if at.0 < left || at.0 > right || at.1 < top || at.1 > bottom {
            return Ok(false);
        }
        let on = match self.how {
            Ok(rule) => inside(&self.lines, rule, at, meter)?,
            Err(half) => near(&self.lines, half, at, meter)?,
        };
        Ok(on && self.unclipped(at, meter)?)
    }

    /// Whether `at` lies inside every clip of the shape.
    fn unclipped(&self, at: At, meter: &mut Meter) -> Result<bool, Exhausted> {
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

/// Whether 2 boxes meet, each its left, top, right and bottom.
fn meet([l, t, r, b]: &[f64; 4], [left, top, right, bottom]: &[f64; 4]) -> bool {
    l <= right && left <= r && t <= bottom && top <= b
}

/// The shapes of `clip`, each as polylines with its rule.
fn clipped(clip: &Clip, meter: &mut Meter) -> Result<Vec<Ruled>, Exhausted> {
    clip.shapes.iter().map(|shape| Ok((mark::flat(&shape.path, meter)?, shape.rule))).collect()
}

/// The outline of `shape` as polylines, those of an area and of a closed line back at their start.
fn polylines(shape: &Shape, meter: &mut Meter) -> Result<Vec<Vec<At>>, Exhausted> {
    let fill = matches!(shape, Shape::Fill { .. });
    let mut lines = mark::flat(shape.path(), meter)?;
    for (line, sub) in lines.iter_mut().zip(&shape.path().subpaths) {
        if fill || sub.closed {
            line.extend(line.first().copied());
        }
    }
    Ok(lines)
}

/// The segments of `lines`.
fn segments(lines: &[Vec<At>]) -> impl Iterator<Item = (At, At)> {
    lines.iter().flat_map(|line| line.iter().copied().zip(line.iter().copied().skip(1)))
}

/// Where the level line at `y` crosses `lines`, from the left, and which way each crossing segment runs: 1 down
/// the page and -1 up. A unit of work for each segment.
fn crossings(lines: &[Vec<At>], y: f64, meter: &mut Meter) -> Result<Vec<(f64, i32)>, Exhausted> {
    let mut found = Vec::new();
    for (a, b) in segments(lines) {
        meter.charge(1)?;
        if (a.1 <= y) != (b.1 <= y) {
            found.push((a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0), if a.1 <= y { 1 } else { -1 }));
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
fn inside(lines: &[Vec<At>], rule: FillRule, at: At, meter: &mut Meter) -> Result<bool, Exhausted> {
    let turns = crossings(lines, at.1, meter)?.into_iter().take_while(|(x, _)| *x <= at.0).map(|(_, way)| way).sum();
    Ok(holds(rule, turns))
}

/// Whether `at` lies within `half` of `lines`. A unit of work for each segment.
fn near(lines: &[Vec<At>], half: f64, at: At, meter: &mut Meter) -> Result<bool, Exhausted> {
    for (a, b) in segments(lines) {
        meter.charge(1)?;
        let (dx, dy, px, py) = (b.0 - a.0, b.1 - a.1, at.0 - a.0, at.1 - a.1);
        let long = dx * dx + dy * dy;
        let along = if long > 0.0 { ((px * dx + py * dy) / long).clamp(0.0, 1.0) } else { 0.0 };
        let (x, y) = (px - along * dx, py - along * dy);
        if x * x + y * y <= half * half {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The points of `spread` over `shape`, evenly, as the module's docs say, with a unit of work for each segment
/// looked at and each point. None of a shape without an area, or of a line without a length.
pub(super) fn points(shape: &Shape, spread: Spread, meter: &mut Meter) -> Result<Vec<At>, Exhausted> {
    let lines = polylines(shape, meter)?;
    // Stretches the points lie along, one after another, and how far aside of each.
    let mut stretches: Vec<(At, At)> = Vec::new();
    let mut lanes = &LANES[..];
    let mut width = 0.0;
    match shape {
        Shape::Fill { rule, .. } => {
            lanes = &[0.0];
            let Some([_, top, _, bottom]) = mark::bounds(lines.iter().flatten().copied()) else { return Ok(Vec::new()) };
            for row in 0..spread.rows {
                let y = top + (bottom - top) * (f64::from(row) + 0.5) / f64::from(spread.rows);
                let mut turns = 0;
                let crossed = crossings(&lines, y, meter)?;
                for ((x, way), (next, _)) in crossed.iter().zip(crossed.iter().skip(1)) {
                    turns += way;
                    if holds(*rule, turns) {
                        stretches.push(((*x, y), (*next, y)));
                    }
                }
            }
        }
        Shape::Stroke { width: across, .. } => {
            width = across.get();
            stretches.extend(segments(&lines));
        }
    }
    let long = |(a, b): &(At, At)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        (dx * dx + dy * dy).sqrt()
    };
    let total: f64 = stretches.iter().map(long).sum();
    let mut found = Vec::new();
    let each = spread.points.div_ceil(u32::try_from(lanes.len()).unwrap_or(1));
    let step = total / f64::from(each);
    let (mut passed, mut next) = (0.0, 0);
    for stretch in &stretches {
        meter.charge(1)?;
        let ((a, b), length) = (*stretch, long(stretch));
        while next < each && step > 0.0 {
            let along = (f64::from(next) + 0.5) * step - passed;
            if along > length {
                break;
            }
            meter.charge(1)?;
            let (dx, dy) = ((b.0 - a.0) / length, (b.1 - a.1) / length);
            found.extend(lanes.iter().map(|lane| (a.0 + dx * along - dy * lane * width, a.1 + dy * along + dx * lane * width)));
            next += 1;
        }
        passed += length;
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
        let mut found: Vec<(usize, Rgb)> = Vec::new();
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
                found.push((at, self.composed(alone)));
            }
        }
        for &(at, colour) in &found {
            if let Some(element) = self.elements.get_mut(at) {
                element.thread = Thread::new(colour);
            }
        }
        // Without the work left to look for them, each element keeps the thread of its own colour.
        let shared = self.shared(&worked_out, &mut meter).unwrap_or_default();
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
            if found.iter().any(|(seen, _)| *seen == at) {
                let message =
                    format!("The {part} of `{label}` is see-through; it is stitched in the colour it shows over what is beneath it, {own}.{instead}");
                self.note(Some(label), message, None);
            } else if let Some(note) = shown.graded.and_then(|graded| self.warnings.get_mut(graded)) {
                note.message.push_str(&instead);
            }
        }
    }

    /// The thread of another element for each element of `worked_out` that one is nearly alike for, as the module's
    /// docs say, in paint order: each may take the thread of any element the drawing colours itself, or of one
    /// before it. A unit of `meter`'s work for each pair looked at.
    fn shared(&self, worked_out: &BTreeSet<usize>, meter: &mut Meter) -> Result<BTreeMap<usize, Rgb>, Exhausted> {
        // The boxes of the elements each thread sews.
        let mut threads: BTreeMap<Rgb, Vec<[f64; 4]>> = BTreeMap::new();
        let around = |element: &Element| {
            let reach = if let Shape::Stroke { width, .. } = &element.shape { width.get() / 2.0 } else { 0.0 };
            let points = element.shape.path().points().map(|p| (p.x(), p.y()));
            mark::bounds(points).map(|[l, t, r, b]| [l - reach, t - reach, r + reach, b + reach])
        };
        for (_, element) in self.elements.iter().enumerate().filter(|(at, _)| !worked_out.contains(at)) {
            meter.charge(1)?;
            threads.entry(element.thread.color).or_default().extend(around(element));
        }
        let mut shared = BTreeMap::new();
        for &at in worked_out {
            let Some((element, own)) = self.elements.get(at).and_then(|element| Some((element, around(element)?))) else { continue };
            let colour = element.thread.color;
            let mut nearest: Option<(f64, Rgb)> = None;
            if !threads.contains_key(&colour) {
                for (thread, boxes) in &threads {
                    meter.charge(1 + boxes.len() as u64)?;
                    let apart = ciede2000(Lab::from_rgb(colour), Lab::from_rgb(*thread));
                    if apart < ALIKE && nearest.is_none_or(|(least, _)| apart < least) && !boxes.iter().any(|other| meet(&own, other)) {
                        nearest = Some((apart, *thread));
                    }
                }
            }
            let thread = nearest.map_or(colour, |(_, thread)| thread);
            if nearest.is_some() {
                shared.insert(at, thread);
            }
            threads.entry(thread).or_default().push(own);
        }
        Ok(shared)
    }

    /// The colour each element of `looked` shows, in their order, as far as `meter` lasts, into `found`.
    fn look(&self, looked: &[usize], meter: &mut Meter, found: &mut Vec<(usize, Rgb)>) -> Result<(), Exhausted> {
        let mut flat = Vec::new();
        for element in &self.elements {
            flat.push(Flat::new(element, meter)?);
        }
        for &at in looked {
            let Some((own, below)) = flat.get(..=at).and_then(<[Flat<'_>]>::split_last) else { continue };
            // What may lie beneath it, from the top down. A mark is no part of the drawing.
            let mut under = Vec::new();
            for (other, shown) in below.iter().zip(&self.shown).rev() {
                meter.charge(1)?;
                if own.meets(other) && !other.element.name.as_deref().is_some_and(marks) {
                    under.push((other, shown));
                }
            }
            let Some(shown) = self.shown.get(at) else { continue };
            let mut colours: BTreeMap<Rgb, u32> = BTreeMap::new();
            for point in points(&own.element.shape, BENEATH, meter)? {
                // A part of the element that a clip cuts off doesn't show.
                if !own.unclipped(point, meter)? {
                    continue;
                }
                let mut here = vec![(own.element, shown)];
                // How much of what is beneath still shows, at most. The shapes in one veil count once, as together
                // they cover at least as much as one of them.
                let (covers, outermost) = self.covers(shown);
                let (mut left, mut veils) = (1.0 - covers, vec![outermost]);
                for (other, shown) in &under {
                    if left < HIDDEN {
                        break;
                    }
                    if other.covers(point, meter)? {
                        here.push((other.element, *shown));
                        let (covers, outermost) = self.covers(shown);
                        if outermost.is_none() || !veils.contains(&outermost) {
                            left *= 1.0 - covers;
                            veils.push(outermost);
                        }
                    }
                }
                *colours.entry(self.composed(here.into_iter().rev())).or_default() += 1;
            }
            let light = |colour: Rgb| u32::from(colour.r) + u32::from(colour.g) + u32::from(colour.b);
            let most = colours.into_iter().max_by_key(|(colour, count)| (*count, light(*colour), Reverse(*colour)));
            // None of its points shows when its clips leave nothing of it: it isn't sewn then.
            found.push((at, most.map_or_else(|| self.composed([(own.element, shown)].into_iter()), |(colour, _)| colour)));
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

/// Whether an element named `name` is a mark or a guide, which the design leaves out.
fn marks(name: &str) -> bool {
    [mark::KEEP, mark::GUIDE].into_iter().any(|marker| mark::note(name, marker).is_some())
}
