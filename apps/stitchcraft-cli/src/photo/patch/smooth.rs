//! The texture of thread taken out of a photo of a patch, its edges kept.
//!
//! **Why.** Each stitch is lighter on one side than on the other, a pixel or 2 wide, and an average over both would blur the edge
//! of every letter too. So first each pixel takes the middle value round it, which drops single bright and dark ones, and then
//! the mean of those round it that look like it, twice.

use stitchcraft_core::{Exhausted, Meter, math};
use stitchcraft_plan::Rgb;

use crate::photo::sheet::{Sheet, code, whole};
use crate::photo::{number, units};

/// How many pixels out the middle value is taken over.
const MIDDLE: usize = 2;
/// How far out the mean is taken, in pixels, and the standard deviation of its bell curve there.
const REACH: usize = 4;
const WIDE: f64 = 3.0;
/// The standard deviations of the bell curves of how unlike 2 colours are, one for each time: the differences of red, green and
/// blue added.
const UNLIKE: [f64; 2] = [28.0, 20.0];

/// `sheet` without the texture of its thread.
pub fn evened(sheet: &Sheet, meter: &mut Meter) -> Result<Sheet, Exhausted> {
    let mut rgb: Vec<Option<Rgb>> = (0..sheet.width * sheet.height).map(|at| sheet.rgb(at)).collect();
    meter.charge(units(rgb.len()).saturating_mul(75))?;
    rgb = middles(&rgb, sheet.width);
    for unlike in UNLIKE {
        meter.charge(units(rgb.len()).saturating_mul(61))?;
        rgb = means(&rgb, sheet.width, unlike);
    }
    Ok(Sheet::new(sheet.width, sheet.per_mm, rgb))
}

/// The opaque pixels of `rgb`, in rows of `width`, up to `reach` across and down from `at`, each with how far across and down.
fn round(rgb: &[Option<Rgb>], width: usize, at: usize, reach: usize) -> impl Iterator<Item = (usize, usize, Rgb)> {
    let (x, y) = (at % width.max(1), at / width.max(1));
    let left = x.saturating_sub(reach);
    let across = (x + reach + 1).min(width) - left;
    (y.saturating_sub(reach)..=y + reach).flat_map(move |row| {
        let line = rgb.iter().skip(row * width + left).take(across).enumerate();
        line.filter_map(move |(column, rgb)| Some(((left + column).abs_diff(x), row.abs_diff(y), (*rgb)?)))
    })
}

/// Each pixel with the middle value of those round it, in red, green and blue.
fn middles(rgb: &[Option<Rgb>], width: usize) -> Vec<Option<Rgb>> {
    let mut near: [Vec<u8>; 3] = Default::default();
    let mut middle = |at: usize| {
        near.iter_mut().for_each(Vec::clear);
        for (.., one) in round(rgb, width, at, MIDDLE) {
            for (values, value) in near.iter_mut().zip([one.r, one.g, one.b]) {
                values.push(value);
            }
        }
        let [r, g, b] = near.each_mut().map(|values| {
            let half = values.len() / 2;
            if values.is_empty() { 0 } else { *values.select_nth_unstable(half).1 }
        });
        Rgb::new(r, g, b)
    };
    rgb.iter().enumerate().map(|(at, own)| own.map(|_| middle(at))).collect()
}

/// Each pixel with the mean of those round it, weighed by how near they are and how like it.
fn means(rgb: &[Option<Rgb>], width: usize, unlike: f64) -> Vec<Option<Rgb>> {
    let bell = |x: f64| math::exp(-0.5 * x * x);
    let likeness: Vec<f64> = (0..=3 * 255).map(|apart| bell(number(apart) / unlike)).collect();
    // By the square of how far away a pixel is.
    let nearness: Vec<f64> = (0..=REACH * REACH).map(|square| bell(number(square).sqrt() / WIDE)).collect();
    let mean = |at: usize, own: Rgb| {
        let mut sums = [0.0; 4];
        for (x, y, one) in round(rgb, width, at, REACH) {
            let Some(near) = nearness.get(x * x + y * y) else { continue };
            let apart = usize::from(one.r.abs_diff(own.r)) + usize::from(one.g.abs_diff(own.g)) + usize::from(one.b.abs_diff(own.b));
            let weight = near * likeness.get(apart).copied().unwrap_or_default();
            for (sum, part) in sums.iter_mut().zip([f64::from(one.r), f64::from(one.g), f64::from(one.b), 1.0]) {
                *sum += weight * part;
            }
        }
        let [r, g, b, all] = sums;
        Rgb::new(code(r / all), code(g / all), code(b / all))
    };
    rgb.iter().enumerate().map(|(at, own)| own.map(|own| mean(at, own))).collect()
}

/// How steep the colour of `sheet` is at each pixel: how much it changes from one pixel to the next, over 3 by 3.
pub fn steepness(sheet: &Sheet, meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
    meter.charge(units(sheet.width * sheet.height).saturating_mul(18))?;
    let (width, height) = (sheet.width, sheet.height);
    let steep = |at: usize| {
        let Some(own) = sheet.at(at) else { return 0.0 };
        let (x, y) = (at % width, at / width);
        // The pixel a step across and down, or this one past the edge.
        let near = |across: usize, down: usize| {
            let (x, y) = ((x + across).saturating_sub(1).min(width - 1), (y + down).saturating_sub(1).min(height - 1));
            sheet.at(y * width + x).unwrap_or(own)
        };
        let mut square = 0.0;
        for turned in [false, true] {
            let mut slope = [0.0; 3];
            for (along, weight) in [(0, 1.0), (1, 2.0), (2, 1.0)] {
                let (from, to) = if turned { (near(along, 0), near(along, 2)) } else { (near(0, along), near(2, along)) };
                for ((slope, from), to) in slope.iter_mut().zip(from).zip(to) {
                    *slope += weight * (to - from) / 8.0;
                }
            }
            square += slope.iter().map(|slope| slope * slope).sum::<f64>();
        }
        square.sqrt()
    };
    Ok((0..width * height).map(steep).collect())
}

/// The mean of `values`, in rows of `width`, over the square `reach` pixels out from each, counting those that `weights` weighs.
pub fn boxed(values: &[f64], weights: &[f64], width: usize, reach: usize) -> Vec<f64> {
    let sums = |of: &dyn Fn(usize) -> f64| {
        let along = |line: Vec<f64>| -> Vec<f64> {
            let mut sums = Vec::with_capacity(line.len() + 1);
            sums.push(0.0);
            let mut sum = 0.0;
            for value in &line {
                sum += value;
                sums.push(sum);
            }
            let until = |at: usize| sums.get(at.min(line.len())).copied().unwrap_or_default();
            (0..line.len()).map(|at| until(at + reach + 1) - until(at.saturating_sub(reach))).collect()
        };
        let height = values.len().checked_div(width).unwrap_or_default();
        let rows: Vec<f64> = (0..height).flat_map(|row| along((0..width).map(|x| of(row * width + x)).collect())).collect();
        let columns: Vec<f64> = (0..width).flat_map(|x| along(rows.iter().skip(x).step_by(width.max(1)).copied().collect())).collect();
        (0..height).flat_map(|row| columns.iter().skip(row).step_by(height.max(1)).copied().collect::<Vec<_>>()).collect::<Vec<f64>>()
    };
    let part = |of: &[f64], at: usize| of.get(at).copied().unwrap_or_default();
    let (all, count) = (sums(&|at| part(values, at) * part(weights, at)), sums(&|at| part(weights, at)));
    all.iter().zip(&count).map(|(sum, count)| if *count > 0.0 { sum / count } else { 0.0 }).collect()
}

/// `mm` in whole pixels of `sheet`, 1 at the least.
pub fn steps(sheet: &Sheet, mm: f64) -> usize {
    whole((mm * sheet.per_mm).round()).max(1)
}

#[cfg(test)]
mod tests;
