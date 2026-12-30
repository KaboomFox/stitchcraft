//! A patch laid in its threads.
//!
//! **Why not the nearest thread for each pixel.** What is left of the thread's texture, and the soft edges between 2 colours, would
//! sew as specks and as thin lines of a third. So how badly each thread explains a place is averaged over half a millimetre, along
//! the picture's edges and not across them: a guided filter, which fits what it smooths to the lightness of the patch as a
//! straight line round each place. A patch of thread smaller than 0.8 mm² then takes the thread of what it touches.

use stitchcraft_core::{Exhausted, Meter};
use stitchcraft_plan::Rgb;

use super::smooth::{boxed, steps};
use super::threads::{Tone, is_lit, richness};
use crate::photo::lay::Patches;
use crate::photo::paper::Grid;
use crate::photo::sheet::Sheet;
use crate::photo::{Laid, colour, number, units};

/// How far out from a place what explains it is averaged, in millimetres.
const ROUND_MM: f64 = 0.5;
/// How strong a step in lightness is that isn't averaged across: its square, for a lightness from 0 to 1.
const EDGE: f64 = 2e-3;
/// The most a thread explains a place badly by: past it, one is as wrong as another.
const WORST: f64 = 40.0;
/// The smallest patch laid, in mm².
const SMALLEST_MM2: f64 = 0.8;
/// How much what a small patch touches counts against how badly its thread explains it.
const TOUCH: f64 = 6.0;
/// How far out from its middle a part of a thread's patches has to reach to be wide, in millimetres.
const WIDE_MM: f64 = 0.75;
/// The least share of what a thread covers that a richer one of the same has to, for both to be laid in its colour.
const SEEN: f64 = 0.33;
/// How often small patches are looked for: 2 that join can make one that is still small.
const ROUNDS: usize = 6;

/// `sheet`, whose texture is smoothed away, laid in `colours`.
pub fn laid(sheet: &Sheet, colours: &[Rgb], [meter, to_join]: &mut [Meter; 2]) -> Result<Laid, Exhausted> {
    let count = sheet.width * sheet.height;
    let reach = steps(sheet, ROUND_MM);
    let opaque: Vec<f64> = sheet.opaque().map(|opaque| f64::from(u8::from(opaque))).collect();
    let lightness: Vec<f64> = (0..count).map(|at| sheet.at(at).map_or(0.0, |[l, ..]| l / 100.0)).collect();
    let mean = |values: &[f64]| boxed(values, &opaque, sheet.width, reach);
    let times = |x: &[f64], y: &[f64]| -> Vec<f64> { x.iter().zip(y).map(|(x, y)| x * y).collect() };
    let middle = mean(&lightness);
    let spread: Vec<f64> = mean(&times(&lightness, &lightness)).iter().zip(&middle).map(|(square, middle)| square - middle * middle).collect();
    let mut offs: Vec<Vec<f64>> = Vec::with_capacity(colours.len());
    for rgb in colours {
        meter.charge(units(count).saturating_mul(40))?;
        let tone = Tone::of(colour(*rgb));
        let off: Vec<f64> = (0..count).map(|at| sheet.at(at).map_or(0.0, |own| tone.off(own).min(WORST))).collect();
        let own = mean(&off);
        let slope: Vec<f64> = mean(&times(&lightness, &off))
            .iter()
            .zip(middle.iter().zip(&own))
            .zip(&spread)
            .map(|((both, (middle, own)), spread)| (both - middle * own) / (spread + EDGE))
            .collect();
        let start: Vec<f64> = own.iter().zip(times(&slope, &middle)).map(|(own, part)| own - part).collect();
        let (slope, start) = (mean(&slope), mean(&start));
        offs.push(slope.iter().zip(&lightness).zip(&start).map(|((slope, light), start)| slope * light + start).collect());
    }
    let off = |thread: usize, at: usize| offs.get(thread).and_then(|off| off.get(at)).copied().unwrap_or(WORST);
    let best = |at: usize| (0..offs.len()).min_by(|x, y| off(*x, at).total_cmp(&off(*y, at))).and_then(|thread| u16::try_from(thread).ok());
    let mut laid: Vec<Option<u16>> = sheet.opaque().enumerate().map(|(at, opaque)| if opaque { best(at) } else { None }).collect();
    let mut colours = colours.to_vec();
    relit(&mut laid, sheet, &mut colours, to_join)?;
    let smallest = SMALLEST_MM2 * sheet.per_mm * sheet.per_mm;
    settle(&mut laid, sheet.width, (smallest, colours.len()), off, to_join)?;
    Ok(Laid::of(&laid, sheet.width, sheet.per_mm, &colours))
}

/// Lays each thread that is another in other light, by how the 2 lie ([`is_lit`]), in the other, which covers more: the one that
/// touches its other most first, until none is. It takes the richer colour of the 2, unless little has that.
fn relit(laid: &mut [Option<u16>], sheet: &Sheet, colours: &mut [Rgb], meter: &mut Meter) -> Result<(), Exhausted> {
    let grid = Grid { width: sheet.width, height: sheet.height };
    let reach = steps(sheet, WIDE_MM);
    // The share of each thread that is wide, once it is asked for, until another joins it.
    let mut wides: Vec<Option<f64>> = vec![None; colours.len()];
    for _ in 0..colours.len() {
        let mut areas = vec![0usize; colours.len()];
        // How much of the edge of each thread is each other's.
        let mut touches = vec![vec![0usize; colours.len()]; colours.len()];
        meter.charge(units(laid.len()).saturating_mul(5))?;
        for (at, own) in laid.iter().enumerate().filter_map(|(at, own)| Some((at, (*own)?))) {
            if let Some(area) = areas.get_mut(usize::from(own)) {
                *area += 1;
            }
            for other in grid.beside(at).filter_map(|other| laid.get(other).copied().flatten()).filter(|other| *other != own) {
                if let Some(touch) = touches.get_mut(usize::from(own)).and_then(|touches| touches.get_mut(usize::from(other))) {
                    *touch += 1;
                }
            }
        }
        let mut best: Option<(f64, u16, u16)> = None;
        for (((own, rgb), touches), area) in (0u16..).zip(&*colours).zip(&touches).zip(&areas) {
            let all = number(touches.iter().sum()).max(1.0);
            for (((other, lit), touch), theirs) in (0u16..).zip(&*colours).zip(touches).zip(&areas) {
                let touch = number(*touch) / all;
                let is_other = |wide: f64| is_lit(colour(*rgb), colour(*lit), touch, wide);
                let is_less = (*area, other) < (*theirs, own);
                if !is_less || best.is_some_and(|(most, ..)| touch <= most) || !is_other(0.0) {
                    continue;
                }
                let Some(known) = wides.get_mut(usize::from(own)) else { continue };
                let wide = match *known {
                    Some(wide) => wide,
                    None => {
                        meter.charge(units(laid.len()).saturating_mul(units(4 * reach + 6)))?;
                        let these: Vec<bool> = laid.iter().map(|thread| *thread == Some(own)).collect();
                        *known.insert(number(grid.opened(&these, reach).iter().filter(|wide| **wide).count()) / number(*area))
                    }
                };
                if is_other(wide) {
                    best = Some((touch, own, other));
                }
            }
        }
        let Some((_, own, other)) = best else { break };
        for thread in laid.iter_mut().filter(|thread| **thread == Some(own)) {
            *thread = Some(other);
        }
        if let Some(wide) = wides.get_mut(usize::from(other)) {
            *wide = None;
        }
        let area = |of: u16| number(areas.get(usize::from(of)).copied().unwrap_or_default());
        if let (Some(lit), Some(stays)) = (colours.get(usize::from(own)).copied(), colours.get_mut(usize::from(other)))
            && area(own) >= SEEN * area(other)
            && richness(colour(lit)) > richness(colour(*stays))
        {
            *stays = lit;
        }
    }
    Ok(())
}

/// [`join`]s small patches until none is left that touches another thread, [`ROUNDS`] times at the most.
fn settle(laid: &mut [Option<u16>], width: usize, of: (f64, usize), off: impl Fn(usize, usize) -> f64, meter: &mut Meter) -> Result<(), Exhausted> {
    for _ in 0..ROUNDS {
        if !join(laid, width, of, &off, meter)? {
            break;
        }
    }
    Ok(())
}

/// Lays each patch of `laid`, in rows of `width`, of fewer than `smallest` pixels in the one of `threads` threads it touches that
/// is `off` least and that it touches most, the smallest first. Whether any was.
fn join(
    laid: &mut [Option<u16>],
    width: usize,
    (smallest, threads): (f64, usize),
    off: impl Fn(usize, usize) -> f64,
    meter: &mut Meter,
) -> Result<bool, Exhausted> {
    let patches = Patches::of(laid, width, meter)?;
    let mut small: Vec<usize> = (0..patches.count()).filter(|at| number(patches.patch(*at).len()) < smallest).collect();
    small.sort_by_key(|at| patches.patch(*at).len());
    let grid = Grid { width, height: laid.len().checked_div(width).unwrap_or_default() };
    let mut any = false;
    for at in small {
        let patch = patches.patch(at);
        meter.charge(units(patch.len() * (threads + 4)))?;
        let mut touches = vec![0usize; threads];
        for other in patch.iter().flat_map(|pixel| grid.beside(*pixel)) {
            let of = laid.get(other).copied().flatten().filter(|_| patches.of.get(other).copied().flatten() != Some(at));
            if let Some(touches) = of.and_then(|thread| touches.get_mut(usize::from(thread))) {
                *touches += 1;
            }
        }
        let all: usize = touches.iter().sum();
        let cost = |thread: usize, touch: usize| {
            patch.iter().map(|pixel| off(thread, *pixel)).sum::<f64>() / number(patch.len()) - TOUCH * number(touch) / number(all)
        };
        let costs = touches.iter().enumerate().filter(|(_, touch)| **touch > 0).map(|(thread, touch)| (cost(thread, *touch), thread));
        let Some(thread) = costs.min_by(|x, y| x.0.total_cmp(&y.0)).and_then(|(_, thread)| u16::try_from(thread).ok()) else { continue };
        for pixel in patch {
            if let Some(laid) = laid.get_mut(*pixel) {
                any |= *laid != Some(thread);
                *laid = Some(thread);
            }
        }
    }
    Ok(any)
}

#[cfg(test)]
mod tests;
