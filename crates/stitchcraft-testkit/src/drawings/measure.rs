//! How sewn thread differs from the drawing it was made from ([`measure`]).
//!
//! The thread is laid on the drawing's grid, [`THREAD`] wide, each stitch over the ones before it, and each
//! pixel's thread is compared with the colour drawn there. A thread is **right** for a colour when it is
//! the nearest to it of all the thread's drawn colours and nearer than [`WRONG`] by CIEDE2000, or is as good as the
//! same, or is near it and the 2 colours don't lie side by side, where they would run into one.
//!
//! **What counts as an edge.** A thread is wide, so sewing may end [`EDGE`] off the line drawn. Thread
//! up to [`REACH`] past its own colour is a thick edge, and farther out it is thread where it doesn't belong.
//!
//! **Parts first.** A part is a piece of one colour, [`PART`] mm² or larger. A hole is a small piece of paper
//! inside a shape, or of a ground inside a shape that is no ground itself, as the inside of a P. A hole is shut
//! when less than half of it is right. Any other part is there when half of it or more lies within [`EDGE`] of
//! thread that is right for it, so that a line 1 mm wide sewn as one thread is thin and not lost. A part that isn't
//! there is one of 3 faults: a ground whose fabric is bare, a part sewn in another colour, where that
//! colour still stands out from the thread round it, or a part lost. Its pixels count for no area, so each
//! fault is in one number and a report says one thing once.
//!
//! **Then areas**, of what the parts leave: thread on paper, fabric that is bare, thread in a wrong colour, gaps
//! closed and thick edges. Patches of the first 3 narrower than [`SPOT`] hardly show and are left out, but
//! for the bare ones, which are a number of their own, the slivers: a line sewn too thin leaves them. A gap is
//! where a ground is less than 3 mm wide, between two shapes or two letters.
//!
//! **Toothed edges** are how far each colour's sewn edge strays from its own mean within 0.75 mm. A
//! border that is evenly too wide isn't toothed.
//!
//! **Loose thread**, which a machine that cuts no jump leaves on top, is reported and never judged.
//!
//! The limits are those of the experiment the gate comes from, whose numbers were checked against pictures
//! judged by eye (`docs/src/design/likeness-gate.md`).

use std::collections::BTreeMap;

use stitchcraft_core::{Budget, math};
use stitchcraft_engine::design::Design;
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::{Lab, ciede2000};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_render::{Arrival, Hole, Scene};

use super::map::{PX, Piece, Size, area, squared};
use super::{At, MARGIN, PAPER, Truth, stroke};
use crate::designs::in_place;

/// How wide a thread is, in millimetres.
pub const THREAD: f64 = 0.4;
/// How far off its line an edge may lie, in millimetres.
pub const EDGE: f64 = 0.2;
/// How far past its own colour thread still counts as an edge, in millimetres.
pub const REACH: f64 = 0.5;
/// The width of the narrowest patch that counts, in millimetres.
pub const SPOT: f64 = 0.3;
/// The smallest part that counts, in square millimetres.
pub const PART: f64 = 0.3;
/// The CIEDE2000 distance from which a thread is another colour than the one drawn.
pub const WRONG: f64 = 15.0;
/// The CIEDE2000 distance below which 2 colours are as good as one.
pub const SAME: f64 = 6.0;
/// How wide the widest place of a ground is at least, in millimetres.
const GROUND: f64 = 5.0;
/// The area from which a piece is a ground of its own and no hole, in square millimetres.
const LARGE: f64 = 25.0;
/// The width below which a ground is a gap, in millimetres.
const GAP: f64 = 3.0;
/// The box an edge's mean is taken in, in millimetres.
const NEAR: f64 = 1.5;
/// No thread on a pixel.
const CLOTH: u8 = u8::MAX;

/// A stitch, or a thread left loose between two.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thread {
    /// Where it starts, on the drawing.
    pub from: At,
    /// Where it ends.
    pub to: At,
    /// Its colour.
    pub colour: Rgb,
    /// Whether it lies loose on top, a jump the machine doesn't cut.
    pub loose: bool,
}

/// What a number counts, which says how much of a change is noise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Parts: one more is one too many.
    Count,
    /// An area in square millimetres.
    Area,
    /// A length in millimetres.
    Length,
}

/// The numbers of a drawing, in the order of [`Measured::numbers`]: the name, what it is, and its kind. Lower is
/// better for each.
pub const NUMBERS: [(&str, &str, Kind); 11] = [
    ("lost", "parts lost", Kind::Count),
    ("shut", "holes shut", Kind::Count),
    ("grounds", "grounds left bare", Kind::Count),
    ("recoloured", "parts sewn in another colour", Kind::Count),
    ("paper", "mm² of thread where nothing is drawn", Kind::Area),
    ("bare", "mm² of a drawn colour without thread", Kind::Area),
    ("slivers", "mm² of a drawn colour bare in slivers under 0.3 mm wide", Kind::Area),
    ("colour", "mm² of thread in a wrong colour", Kind::Area),
    ("gaps", "mm² of narrow gaps sewn over", Kind::Area),
    ("thick", "mm² of thread past the edges", Kind::Area),
    ("toothed", "mm that the edges stray from their mean", Kind::Length),
];

/// What is wrong with a pixel, for a picture of the faults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Of a part that is lost.
    Lost,
    /// Of a hole that is shut.
    Shut,
    /// Of a ground left bare.
    Ground,
    /// Of a part sewn in another colour.
    Recoloured,
    /// Thread on paper.
    Paper,
    /// Bare fabric.
    Bare,
    /// Bare fabric in a sliver.
    Sliver,
    /// Thread in a wrong colour.
    Colour,
    /// A gap sewn over.
    Gap,
    /// A thick edge.
    Thick,
}

/// How a sewn design differs from its drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Measured {
    /// The numbers, in the order of [`NUMBERS`], rounded up to a hundredth, the last to a thousandth.
    pub numbers: [f64; NUMBERS.len()],
    /// The parts at fault: what each is, and where its box starts and its size, in millimetres on the drawing.
    pub parts: Vec<(Fault, At, At)>,
    /// How many threads lie loose, and how long they are in all, in millimetres.
    pub loose: (usize, f64),
    /// The colour of the thread on top of each pixel.
    pub sewn: Vec<Option<Rgb>>,
    /// The fault of each pixel.
    pub faults: Vec<Option<Fault>>,
}

/// The thread of `design` planned for the reference machine, where the design draws its shapes, on a grid of
/// 0.1 mm as a machine file has. The error says why it doesn't plan.
pub fn threads(design: &Design) -> Result<Vec<Thread>, String> {
    let outcome = in_place(design);
    let said = || outcome.diagnostics.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ");
    let plan = outcome.plan.as_ref().ok_or_else(|| format!("it has no plan: {}", said()))?;
    let scene = Scene::of(plan, REFERENCE.trims, &mut Budget::DEFAULT.meter()).map_err(|e| e.to_string())?;
    let at = |hole: &Hole| (f64::from(hole.at.x) / 10.0, f64::from(hole.at.y) / 10.0);
    let pairs = scene.holes.windows(2).filter(|pair| pair[1].arrival != Arrival::Cut);
    Ok(pairs.map(|pair| Thread { from: at(&pair[0]), to: at(&pair[1]), colour: pair[1].color, loose: pair[1].arrival == Arrival::Loose }).collect())
}

/// The CIEDE2000 distance of 2 colours.
fn apart(a: Rgb, b: Rgb) -> f64 {
    ciede2000(Lab::from_rgb(a), Lab::from_rgb(b))
}

/// `value` rounded up to `places` decimals, past what a fraction loses in the last bits.
fn up(value: f64, places: f64) -> f64 {
    (value * places - 1e-6).ceil().max(0.0) / places
}

/// Which pixels of the grid each colour of the drawing and each thread has, and which thread is right where.
struct Laid<'a> {
    truth: &'a Truth,
    size: Size,
    /// The threads' colours.
    colours: Vec<Rgb>,
    /// The thread on top of each pixel, by its place in `colours`, or [`CLOTH`].
    top: Vec<u8>,
    /// For each drawn colour, whether each thread is right for it.
    right: Vec<Vec<bool>>,
}

impl<'a> Laid<'a> {
    fn new(truth: &'a Truth, threads: &[Thread]) -> Laid<'a> {
        let size = truth.size;
        let (mut top, mut colours) = (vec![CLOTH; size.len()], Vec::new());
        for thread in threads.iter().filter(|thread| !thread.loose) {
            let known = colours.iter().position(|colour| *colour == thread.colour);
            let label = known.unwrap_or_else(|| {
                colours.push(thread.colour);
                colours.len() - 1
            });
            let label = u8::try_from(label).unwrap();
            stroke(size, (thread.from, thread.to), THREAD, true, |pixel| top[pixel] = label);
        }
        let beside = touching(truth);
        // The drawn colour nearest to a thread.
        let nearest = |thread: Rgb| {
            let distance = |i: &usize| apart(truth.colours[*i], thread);
            (0..truth.colours.len()).min_by(|a, b| distance(a).total_cmp(&distance(b))).unwrap()
        };
        let nearest: Vec<usize> = colours.iter().map(|thread| nearest(*thread)).collect();
        let is_right = |drawn: usize, thread: usize| {
            let off = apart(truth.colours[drawn], colours[thread]);
            let own = nearest[thread];
            off < SAME || off < WRONG && (own == drawn || !beside.contains(&(drawn, own)) || apart(truth.colours[drawn], truth.colours[own]) < SAME)
        };
        let right = (0..truth.colours.len()).map(|drawn| (0..colours.len()).map(|thread| is_right(drawn, thread)).collect()).collect();
        Laid { truth, size, colours, top, right }
    }

    fn thread(&self, pixel: usize) -> Option<usize> {
        (self.top[pixel] != CLOTH).then(|| usize::from(self.top[pixel]))
    }

    fn drawn(&self, pixel: usize) -> Option<usize> {
        (self.truth.labels[pixel] != PAPER).then(|| usize::from(self.truth.labels[pixel]))
    }

    /// Whether what lies on a pixel is what is drawn there.
    fn right(&self, pixel: usize) -> bool {
        match (self.drawn(pixel), self.thread(pixel)) {
            (Some(drawn), Some(thread)) => self.right[drawn][thread],
            (None, None) => true,
            _ => false,
        }
    }

    /// The pixels for which `holds` says so.
    fn mask(&self, holds: impl Fn(usize) -> bool) -> Vec<bool> {
        (0..self.size.len()).map(holds).collect()
    }

    /// Each pixel's squared distance to where its thread belongs, 0 without a thread.
    fn astray(&self) -> Vec<i64> {
        let mut astray = vec![0; self.size.len()];
        for thread in 0..self.colours.len() {
            let belongs = self.size.distances(&self.mask(|i| self.drawn(i).is_some_and(|drawn| self.right[drawn][thread])));
            for (i, astray) in astray.iter_mut().enumerate() {
                if self.thread(i) == Some(thread) {
                    *astray = belongs[i];
                }
            }
        }
        astray
    }
}

/// The colours that lie beside each other for a millimetre or more, each pair both ways.
fn touching(truth: &Truth) -> std::collections::BTreeSet<(usize, usize)> {
    let mut sides = BTreeMap::new();
    let mut meet = |a: u8, b: u8| {
        if a != b && a != PAPER && b != PAPER {
            *sides.entry((usize::from(a.min(b)), usize::from(a.max(b)))).or_insert(0u32) += 1;
        }
    };
    for (i, label) in truth.labels.iter().enumerate() {
        if (i + 1) % truth.size.width != 0 {
            meet(*label, truth.labels[i + 1]);
        }
        if let Some(below) = truth.labels.get(i + truth.size.width) {
            meet(*label, *below);
        }
    }
    sides.iter().filter(|(_, n)| f64::from(**n) >= PX).flat_map(|((a, b), _)| [(*a, *b), (*b, *a)]).collect()
}

/// The pixels of another label that touch `piece` at a side or a corner.
fn round_it(size: Size, piece: &Piece, labels: &[u8]) -> std::collections::BTreeSet<usize> {
    let own = labels[piece.pixels[0]];
    let mut beside = std::collections::BTreeSet::new();
    for pixel in &piece.pixels {
        let (x, y) = (pixel % size.width, pixel / size.width);
        for row in y.saturating_sub(1)..=(y + 1).min(size.height - 1) {
            for column in x.saturating_sub(1)..=(x + 1).min(size.width - 1) {
                let pixel = size.at(column, row);
                if labels[pixel] != own {
                    beside.insert(pixel);
                }
            }
        }
    }
    beside
}

/// Compares `threads`, sewn in this order, with the drawing.
pub fn measure(truth: &Truth, threads: &[Thread]) -> Measured {
    let laid = Laid::new(truth, threads);
    let size = truth.size;
    let mut faults: Vec<Option<Fault>> = vec![None; size.len()];
    let mut gap = vec![false; size.len()];
    let mut parts = Vec::new();
    // Each colour's pieces, and which pixels are of a ground's piece. A colour with one is a ground, and so is the
    // paper, however little of it the grid shows.
    let labels = (0..=u8::MAX).filter(|label| usize::from(*label) < truth.colours.len() || *label == PAPER);
    let mut grounds = vec![false; size.len()];
    let mut owned = Vec::new();
    for label in labels {
        let own = laid.mask(|i| truth.labels[i] == label);
        let (wide, pieces) = (size.wide(&own, GROUND), size.pieces(&own));
        let mut ground = label == PAPER;
        for piece in pieces.iter().filter(|piece| area(piece.pixels.len()) >= LARGE && piece.pixels.iter().any(|i| wide[*i])) {
            ground = true;
            piece.pixels.iter().for_each(|i| grounds[*i] = true);
        }
        owned.push((label, own, pieces, ground));
    }
    for (label, own, pieces, ground) in &owned {
        let (label, ground) = (*label, *ground);
        let near = size.distances(&laid.mask(|i| label != PAPER && laid.thread(i).is_some_and(|thread| laid.right[usize::from(label)][thread])));
        if ground {
            let wide = size.wide(own, GAP);
            gap.iter_mut().zip(own.iter().zip(wide)).for_each(|(gap, (own, wide))| *gap |= *own && !wide);
        }
        for piece in pieces.iter().filter(|piece| area(piece.pixels.len()) >= PART) {
            let hole = ground && area(piece.pixels.len()) < LARGE && {
                let beside = round_it(size, piece, &truth.labels);
                let one = |first: &usize| beside.iter().all(|i| truth.labels[*i] == truth.labels[*first]);
                beside.first().is_some_and(one) && (label == PAPER || !beside.iter().any(|i| grounds[*i]))
            };
            if label == PAPER && !hole {
                continue;
            }
            let Some(fault) = judged(&laid, piece, (hole, ground), &near) else { continue };
            piece.pixels.iter().for_each(|i| faults[*i] = Some(fault));
            #[allow(clippy::cast_precision_loss)] // A grid's side is short.
            let mm = |pixels: usize| pixels as f64 / PX;
            let from = (mm(piece.columns.0) - MARGIN, mm(piece.rows.0) - MARGIN);
            parts.push((fault, from, (mm(piece.columns.1 + 1 - piece.columns.0), mm(piece.rows.1 + 1 - piece.rows.0))));
        }
    }
    areas(&laid, &gap, &mut faults);

    let count = |of: Fault| f64::from(u32::try_from(parts.iter().filter(|(fault, _, _)| *fault == of).count()).unwrap());
    let sum = |of: Fault| up(area(faults.iter().filter(|fault| **fault == Some(of)).count()), 100.0);
    let numbers = [
        count(Fault::Lost),
        count(Fault::Shut),
        count(Fault::Ground),
        count(Fault::Recoloured),
        up(area(faults.iter().filter(|fault| **fault == Some(Fault::Paper)).count()) + beyond(truth, threads), 100.0),
        sum(Fault::Bare),
        sum(Fault::Sliver),
        sum(Fault::Colour),
        sum(Fault::Gap),
        sum(Fault::Thick),
        up(toothed(&laid), 1000.0),
    ];
    let loose: Vec<f64> = threads.iter().filter(|t| t.loose).map(|t| math::hypot(t.to.0 - t.from.0, t.to.1 - t.from.1)).collect();
    let sewn = (0..size.len()).map(|i| laid.thread(i).map(|thread| laid.colours[thread])).collect();
    Measured { numbers, parts, loose: (loose.len(), loose.iter().fold(0.0, |sum, mm| sum + mm)), sewn, faults }
}

/// The area of thread sewn off the grid, in square millimetres: each stitch that ends out there, whole.
fn beyond(truth: &Truth, threads: &[Thread]) -> f64 {
    #[allow(clippy::cast_precision_loss)] // A grid's side is short.
    let (right, below) = (truth.size.width as f64 / PX - MARGIN, truth.size.height as f64 / PX - MARGIN);
    let off = |(x, y): At| x < -MARGIN || y < -MARGIN || x > right || y > below;
    let out = threads.iter().filter(|t| !t.loose && (off(t.from) || off(t.to)));
    out.map(|t| THREAD * math::hypot(t.to.0 - t.from.0, t.to.1 - t.from.1)).sum()
}

/// The fault of a part, a `hole` or not and of a `ground` or not, `near` the squared distance of each pixel to
/// thread that is right for it: `None` when half of the part or more is there.
#[allow(clippy::cast_precision_loss)] // Squared distances on a grid are far below 2^52.
fn judged(laid: &Laid, piece: &Piece, (hole, ground): (bool, bool), near: &[i64]) -> Option<Fault> {
    let there = |i: usize| if hole { laid.right(i) } else { near[i] as f64 <= squared(EDGE) };
    if 2 * piece.pixels.iter().filter(|i| there(**i)).count() >= piece.pixels.len() {
        return None;
    }
    if hole {
        return Some(Fault::Shut);
    }
    // What lies there in its place, most of all.
    let mut instead: BTreeMap<Option<usize>, usize> = BTreeMap::new();
    piece.pixels.iter().filter(|i| !laid.right(**i)).for_each(|i| *instead.entry(laid.thread(*i)).or_default() += 1);
    let instead = instead.iter().max_by_key(|(_, n)| **n).and_then(|(thread, _)| *thread);
    let Some(instead) = instead else {
        return Some(if ground && area(piece.pixels.len()) >= LARGE { Fault::Ground } else { Fault::Lost });
    };
    // In a thread that doesn't lie round it the part still shows.
    let threads = around(laid, piece);
    let hidden = threads.iter().any(|thread| thread.is_some_and(|t| t == instead || apart(laid.colours[t], laid.colours[instead]) < SAME));
    Some(if hidden { Fault::Lost } else { Fault::Recoloured })
}

/// The threads that lie round a part, from [`REACH`] to 1.5 mm off its colour, each with a quarter of that ring
/// or more; `None` is bare fabric.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)] // A few pixels.
fn around(laid: &Laid, piece: &Piece) -> Vec<Option<usize>> {
    const RING: f64 = 1.5;
    let (size, reach) = (laid.size, (RING * PX) as usize);
    let columns = piece.columns.0.saturating_sub(reach)..=(piece.columns.1 + reach).min(size.width - 1);
    let rows = piece.rows.0.saturating_sub(reach)..=(piece.rows.1 + reach).min(size.height - 1);
    let window = Size { width: columns.clone().count(), height: rows.clone().count() };
    let pixels: Vec<usize> = rows.flat_map(|row| columns.clone().map(move |column| size.at(column, row))).collect();
    let label = laid.truth.labels[piece.pixels[0]];
    let own: Vec<bool> = pixels.iter().map(|i| laid.truth.labels[*i] == label).collect();
    let mut ring: BTreeMap<Option<usize>, usize> = BTreeMap::new();
    for (far, pixel) in window.distances(&own).iter().zip(&pixels) {
        if (*far as f64) > squared(REACH) && (*far as f64) <= squared(RING) {
            *ring.entry(laid.thread(*pixel)).or_default() += 1;
        }
    }
    let all: usize = ring.values().sum();
    ring.iter().filter(|(_, n)| 4 * **n >= all).map(|(thread, _)| *thread).collect()
}

/// Marks each pixel's fault that no part has: each pixel has one at most.
#[allow(clippy::cast_precision_loss)] // Squared distances on a grid are far below 2^52.
fn areas(laid: &Laid, gap: &[bool], faults: &mut [Option<Fault>]) {
    let (size, labels) = (laid.size, &laid.truth.labels);
    let differs = |i: usize, j: usize| labels.get(j).is_some_and(|other| *other != labels[i]);
    let edge = laid.mask(|i| i % size.width > 0 && differs(i, i - 1) || i >= size.width && differs(i, i - size.width));
    let (edge, astray) = (size.distances(&edge), laid.astray());
    let past = |far: i64, mm: f64| far as f64 > squared(mm);
    let free: Vec<bool> = faults.iter().map(Option::is_none).collect();
    let inside = |i: usize| free[i] && laid.drawn(i).is_some() && past(edge[i], EDGE);
    let paper = laid.mask(|i| free[i] && !gap[i] && laid.drawn(i).is_none() && laid.thread(i).is_some() && past(edge[i], REACH));
    let bare = laid.mask(|i| inside(i) && laid.thread(i).is_none());
    let colour = laid.mask(|i| inside(i) && !gap[i] && laid.thread(i).is_some() && !laid.right(i) && past(astray[i], REACH));
    for (mask, fault) in [(&paper, Fault::Paper), (&bare, Fault::Bare), (&colour, Fault::Colour)] {
        size.wide(mask, SPOT).iter().zip(faults.iter_mut()).filter(|(marked, _)| **marked).for_each(|(_, is)| *is = Some(fault));
    }
    for i in 0..size.len() {
        if faults[i].is_none() && bare[i] {
            faults[i] = Some(Fault::Sliver);
        } else if faults[i].is_none() && laid.thread(i).is_some() && !laid.right(i) {
            if gap[i] {
                faults[i] = Some(Fault::Gap);
            } else if past(astray[i], EDGE) && !past(astray[i], REACH) {
                faults[i] = Some(Fault::Thick);
            }
        }
    }
}

/// How far the sewn edges stray from their own mean near by, in millimetres: the root of the mean square over
/// every colour's edge.
#[allow(clippy::cast_precision_loss)] // Pixel counts are far below 2^52.
fn toothed(laid: &Laid) -> f64 {
    // Closes the dents between the ends of a fill's rows, a third of a thread deep.
    const CLOSE: f64 = 9.0;
    let size = laid.size;
    let (mut squares, mut edges) = (0.0, 0usize);
    for drawn in 0..laid.truth.colours.len() {
        let sewn = laid.mask(|i| laid.thread(i).is_some_and(|thread| laid.right[drawn][thread]));
        let grown: Vec<bool> = size.distances(&sewn).iter().map(|far| *far as f64 > CLOSE).collect();
        let sewn: Vec<bool> = size.distances(&grown).iter().map(|far| *far as f64 > CLOSE).collect();
        let alike: Vec<bool> = laid.truth.colours.iter().map(|other| apart(*other, laid.truth.colours[drawn]) < SAME).collect();
        let is = laid.mask(|i| laid.drawn(i).is_some_and(|other| alike[other]));
        let isnt: Vec<bool> = is.iter().map(|is| !is).collect();
        let (out, within) = (size.distances(&is), size.distances(&isnt));
        // How far past the drawn edge each pixel of the sewn one lies.
        let mut strays: Vec<Option<f64>> = vec![None; size.len()];
        for (i, stray) in strays.iter_mut().enumerate() {
            let (x, y) = (i % size.width, i / size.width);
            let rim = x == 0 || y == 0 || x + 1 == size.width || y + 1 == size.height;
            if sewn[i] && (rim || [i - 1, i + 1, i - size.width, i + size.width].iter().any(|beside| !sewn[*beside])) {
                let past = if is[i] { -(within[i] as f64).sqrt() } else { (out[i] as f64).sqrt() } / PX;
                *stray = (past.abs() < 1.0).then_some(past);
            }
        }
        for (stray, mean) in strays.iter().zip(means(size, &strays)).filter_map(|(stray, mean)| Some(((*stray)?, mean?))) {
            squares += (stray - mean) * (stray - mean);
            edges += 1;
        }
    }
    (squares / edges.max(1) as f64).sqrt()
}

/// The mean of the values in the box [`NEAR`] wide round each pixel that has one.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A few pixels.
fn means(size: Size, values: &[Option<f64>]) -> Vec<Option<f64>> {
    let (reach, wide) = ((NEAR / 2.0 * PX) as usize, size.width + 1);
    // The sum and the count of the values above and left of each corner.
    let mut sums = vec![(0.0, 0.0); wide * (size.height + 1)];
    for y in 0..size.height {
        let mut row = (0.0, 0.0);
        for x in 0..size.width {
            if let Some(value) = values[size.at(x, y)] {
                row = (row.0 + value, row.1 + 1.0);
            }
            let above = sums[y * wide + x + 1];
            sums[(y + 1) * wide + x + 1] = (above.0 + row.0, above.1 + row.1);
        }
    }
    let mean = |i: usize| {
        let (x, y) = (i % size.width, i / size.width);
        let (left, right) = (x.saturating_sub(reach), (x + reach + 1).min(size.width));
        let (top, below) = (y.saturating_sub(reach), (y + reach + 1).min(size.height));
        let corner = |x: usize, y: usize| sums[y * wide + x];
        let (a, b, c, d) = (corner(left, top), corner(right, top), corner(left, below), corner(right, below));
        (d.0 - b.0 - c.0 + a.0) / (d.1 - b.1 - c.1 + a.1)
    };
    values.iter().enumerate().map(|(i, value)| value.map(|_| mean(i))).collect()
}

#[cfg(test)]
mod tests;
