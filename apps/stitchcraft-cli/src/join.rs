//! 2 finished designs made one: a picture and a name, or a design a person bought and a date (roadmap step M16.6, `REQ-CLI-069`).
//!
//! **Why finished ones.** A design that a person bought is a machine file, whose stitches are to stay as they are. A photo takes up to
//! a minute to plan, and a person who moves a name about under it waits for none. So what is joined is 2 plans, whatever they were
//! made of, and nothing in either is planned again.
//!
//! **Where.** A design's box is that of its sewn stitches. A frame that goes home at the end of a file, as some programs write it, is
//! no part of it. Places are kept to 0.1 mm, the grid of every machine file, so no stitch is rounded a second time.
//!
//! **The order.** The added design sews last, so that it lies on top. Where the 2 don't touch, the order can't be seen. Then a part of
//! the added one sews straight after the first design's part in the same thread, and the thread goes on the machine once.
//!
//! **The moves between.** A part that follows another than it did in its own file gets a jump to where its own file had the needle,
//! so that every move after that is the one it had.

use stitchcraft_core::{Point, Rect};
use stitchcraft_engine::design::Turn;
use stitchcraft_plan::{ColorBlock, Provenance, Rgb, Role, Stitch, StitchKind, StitchPlan, Thread, TrimSupport};

use crate::cli::Side;
use crate::rethread;

/// The farthest one design lies from the other, in millimetres: more than any hoop holds.
const FAR: f64 = 1000.0;

/// A distance as `--gap` takes it.
pub fn distance(text: &str) -> Result<f64, String> {
    let distance = text.trim().parse::<f64>().ok().filter(|mm| mm.abs() <= FAR);
    distance.ok_or_else(|| format!("`{text}` isn't a distance in millimetres"))
}

/// A place as `--at` takes it: `X,Y`.
pub fn at(text: &str) -> Result<[f64; 2], String> {
    let place = text.split_once(',').and_then(|(x, y)| Some([distance(x).ok()?, distance(y).ok()?]));
    place.ok_or_else(|| format!("`{text}` isn't a place: give 2 distances in millimetres, X,Y"))
}

/// Where the added design lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// On a side of the first, so many millimetres from it.
    Beside(Side, f64),
    /// Its middle, so far to the right of the first's middle and below it.
    At([f64; 2]),
}

impl Place {
    /// How far the middle of a design in the box `added` lies from the middle of one in the box `first`.
    fn between(self, first: Rect, added: Rect) -> [f64; 2] {
        let (side, gap) = match self {
            Place::At(at) => return at,
            Place::Beside(side, gap) => (side, gap),
        };
        let across = (first.width() + added.width()) / 2.0 + gap;
        let down = (first.height() + added.height()) / 2.0 + gap;
        match side {
            Side::Below => [0.0, down],
            Side::Above => [0.0, -down],
            Side::Left => [-across, 0.0],
            Side::Right => [across, 0.0],
            Side::On => [0.0, 0.0],
        }
    }
}

/// The box of what `plan` sews. None when it sews nothing.
pub fn sewn_box(plan: &StitchPlan) -> Option<Rect> {
    Rect::around(plan.stitches().filter(|entry| entry.kind == StitchKind::Normal).map(|entry| entry.at))
}

/// Whether 2 boxes have a point in common.
pub fn touch(a: Rect, b: Rect) -> bool {
    a.min().x() <= b.max().x() && b.min().x() <= a.max().x() && a.min().y() <= b.max().y() && b.min().y() <= a.max().y()
}

/// `mm` on the grid of a machine file.
fn on_grid(mm: f64) -> f64 {
    (mm * 10.0).round() / 10.0
}

/// `plan` with every place put where `to` puts it. A place that would be no number stays where it is.
fn put(mut plan: StitchPlan, to: impl Fn(Point) -> Option<Point>) -> StitchPlan {
    for entry in plan.blocks.iter_mut().flat_map(|block| &mut block.stitches) {
        entry.at = to(entry.at).unwrap_or(entry.at);
    }
    plan
}

/// `plan` moved `x` to the right and `y` down, to the grid.
fn moved(plan: StitchPlan, [x, y]: [f64; 2]) -> StitchPlan {
    let (x, y) = (on_grid(x), on_grid(y));
    put(plan, |at| Point::new(on_grid(at.x() + x), on_grid(at.y() + y)).ok())
}

/// `plan` turned.
pub fn turned(plan: StitchPlan, turn: Turn) -> StitchPlan {
    put(plan, |at| turn.apply(at))
}

/// `plan` made `percent` of its size round the middle of what it sews, each place on the grid of a machine file.
pub fn scaled(plan: StitchPlan, percent: f64) -> StitchPlan {
    let Some(middle) = sewn_box(&plan).map(Rect::center) else { return plan };
    let along = |at: f64, middle: f64| on_grid(middle + (at - middle) * percent / 100.0);
    put(plan, |at| Point::new(along(at.x(), middle.x()), along(at.y(), middle.y())).ok())
}

/// `plan` with the middle of what it sews on the middle of the hoop.
pub fn centred(plan: StitchPlan) -> StitchPlan {
    match sewn_box(&plan) {
        Some(sewn) => moved(plan, [-sewn.center().x(), -sewn.center().y()]),
        None => plan,
    }
}

/// `added` where `place` says beside `first`. A design that sews nothing stays where it is.
pub fn placed(first: &StitchPlan, added: StitchPlan, place: Place) -> StitchPlan {
    let Some((there, here)) = sewn_box(first).zip(sewn_box(&added)) else { return added };
    let [x, y] = place.between(there, here);
    moved(added, [there.center().x() + x - here.center().x(), there.center().y() + y - here.center().y()])
}

/// How far designs lie from each other in [`beside_each_other`], in millimetres.
const APART: f64 = 8.0;

/// `plans` in rows, to look at them together: as many in a row as makes the whole about as wide as it is tall, and never one that is sewn.
pub fn beside_each_other(plans: Vec<StitchPlan>) -> StitchPlan {
    let boxes: Vec<Rect> = plans.iter().filter_map(sewn_box).collect();
    let across = boxes.iter().map(|sewn| sewn.width() + APART).fold(APART, f64::max);
    let area: f64 = boxes.iter().map(|sewn| (sewn.width() + APART) * (sewn.height() + APART)).sum();
    let widest = area.sqrt().max(across);
    let (mut x, mut y, mut tall) = (0.0, 0.0, 0.0_f64);
    let mut blocks = Vec::new();
    for plan in plans {
        let Some(sewn) = sewn_box(&plan) else { continue };
        // The first of a row always fits: a row is as wide as the widest of them, and what lies between 2.
        if x + sewn.width() > widest {
            (x, y, tall) = (0.0, y + tall + APART, 0.0);
        }
        blocks.extend(moved(plan, [x - sewn.min().x(), y - sewn.min().y()]).blocks);
        (x, tall) = (x + sewn.width() + APART, tall.max(sewn.height()));
    }
    StitchPlan { blocks, elements: Vec::new() }
}

/// The threads of `plan`, whose file names none, numbered on after `count` others, as a reader numbers them from 1. Without that the
/// first thread of one such file would pass for the first of the other.
pub fn numbered_on(mut plan: StitchPlan, count: usize) -> StitchPlan {
    let mut place = count;
    for block in &mut plan.blocks {
        place += 1;
        block.thread = Thread::named(Rgb::new(0, 0, 0), format!("thread {place}"));
        place += block.stitches.iter().filter(|entry| entry.kind == StitchKind::Stop).count();
    }
    plan
}

/// A part of a design in one thread, with where its own file has the needle as it starts, and whose it is.
struct Part {
    block: ColorBlock,
    from: Point,
    own: (bool, usize),
}

/// The parts of `plan`.
fn parts(plan: StitchPlan, added: bool) -> Vec<Part> {
    let mut needle = Point::ORIGIN;
    let part = |(place, block): (usize, ColorBlock)| {
        let from = needle;
        needle = block.stitches.last().map_or(needle, |entry| entry.at);
        Part { block, from, own: (added, place) }
    };
    plan.blocks.into_iter().enumerate().map(part).collect()
}

/// `first` and, after it, `added`, on a machine that cuts as `trims` says. With `apart` the 2 don't touch, and a part of `added` sews
/// after the part of `first` in its thread.
pub fn joined(first: StitchPlan, added: StitchPlan, apart: bool, trims: TrimSupport) -> StitchPlan {
    let (mut order, mut left, mut waiting) = (Vec::new(), parts(first, false), Vec::new());
    // Each design keeps its own order. An added part that finds no thread among those left goes before the next that does, or last.
    for part in parts(added, true) {
        let same = left.iter().position(|there| apart && there.block.thread == part.block.thread);
        if let Some(place) = same {
            order.extend(left.drain(..place));
            order.append(&mut waiting);
            order.extend(left.drain(..1));
            order.push(part);
        } else {
            waiting.push(part);
        }
    }
    order.append(&mut left);
    order.append(&mut waiting);
    let mut blocks: Vec<ColorBlock> = Vec::with_capacity(order.len());
    let mut before: Option<(bool, usize)> = None;
    for part in order {
        let follows = before.is_some_and(|(added, place)| (added, place + 1) == part.own);
        before = Some(part.own);
        let block = if follows { part.block } else { arrived(part.block, part.from, blocks.last_mut()) };
        blocks.push(block);
    }
    StitchPlan { blocks: rethread::joined(blocks, trims), elements: Vec::new() }
}

/// `block` after another than in its own file, where the needle was at `from`: one jump leads to it, in place of the moves that ended
/// the block before it and of those that began this one.
fn arrived(mut block: ColorBlock, from: Point, before: Option<&mut ColorBlock>) -> ColorBlock {
    if let Some(before) = before {
        while before.stitches.last().is_some_and(|entry| entry.kind == StitchKind::Jump) {
            before.stitches.pop();
        }
    }
    let jumps = block.stitches.iter().take_while(|entry| entry.kind == StitchKind::Jump).count();
    let to = block.stitches.drain(..jumps).next_back().map_or(from, |last| last.at);
    block.stitches.insert(0, Stitch { at: to, kind: StitchKind::Jump, origin: Provenance::plan(Role::Travel) });
    block
}

#[cfg(test)]
mod tests;
