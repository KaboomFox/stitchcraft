//! EXPERIMENT (branch x/photo-colours, never merged): how a design's threads are named on the machine's screen.
//! The wanted colour stays the thread's, in the plan, its preview and its list. `SC_X_PHOTO` is one of
//!
//! - `names`: today's rule, every thread a name of its own, but an entry much more colourful than the thread
//!   costs more: CIEDE2000 forgives a grey thread a vivid entry of its lightness, and a person doesn't.
//! - `hyab`: HyAB, a distance made for large differences, and 2 threads share a name when one of its own would
//!   be more than [`SHARE`] worse, but never 2 sewn one after the other.

use std::collections::BTreeSet;

use super::color::Lab;
use crate::thread::Rgb;

/// How much worse than its nearest entry a thread's own may be before it shares.
const SHARE: f64 = 8.0;

/// Whether the word is among `SC_X_PHOTO`'s.
fn word(w: &str) -> bool {
    std::env::var("SC_X_PHOTO").is_ok_and(|v| v.split(',').any(|x| x == w))
}

/// Whether the experiment names the threads.
pub fn names() -> bool {
    word("names") || word("hyab")
}

/// Whether threads may share a name.
pub fn shares() -> bool {
    word("hyab")
}

/// How much more colourful than the thread an entry may be at no charge, and what each step past that costs.
const FREE: f64 = 10.0;
const CHARGE: f64 = 0.5;

/// The distance the experiment names threads by: `x` the thread's colour, `y` the entry's.
pub fn apart(x: Lab, y: Lab) -> f64 {
    if shares() {
        return hyab(x, y);
    }
    let vivid = stitchcraft_core::math::hypot(y.a, y.b) - stitchcraft_core::math::hypot(x.a, x.b) - FREE;
    super::color::ciede2000(x, y) + CHARGE * vivid.max(0.0)
}

/// The difference in lightness plus the distance in the plane of hues (Abasi, Amani Tehran and Fairchild, 2020).
pub fn hyab(x: Lab, y: Lab) -> f64 {
    (x.l - y.l).abs() + stitchcraft_core::math::hypot(x.a - y.a, x.b - y.b)
}

/// Lets a thread share its nearest entry when its own is more than [`SHARE`] worse, but never the entry of the
/// thread sewn right before or after it: a machine shows that change as a stop, which says to keep the thread.
pub(super) fn share(columns: &mut [usize], differences: &[Vec<f64>], open: &[usize], order: &[usize]) {
    for (column, row) in columns.iter_mut().zip(differences) {
        let near = row.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1)).map(|(k, &d)| (k, d));
        if let (Some((k, d)), Some(&own)) = (near, row.get(*column))
            && own - d > SHARE
        {
            *column = k;
        }
    }
    let place = |thread: usize| open.iter().position(|&i| i == thread);
    for _ in 0..4 {
        for pair in order.windows(2) {
            let [a, b] = pair else { continue };
            let (Some(a), Some(b)) = (place(*a), place(*b)) else { continue };
            if a == b || columns.get(a) != columns.get(b) {
                continue;
            }
            // The one of the 2 that gives up less takes its next best entry that no neighbour has.
            let other = |i: usize| -> Option<(f64, usize, usize)> {
                let row = differences.get(i)?;
                let beside: BTreeSet<usize> = order
                    .windows(2)
                    .filter_map(|w| match (place(*w.first()?), place(*w.get(1)?)) {
                        (Some(x), Some(y)) if x == i && y != i => columns.get(y).copied(),
                        (Some(x), Some(y)) if y == i && x != i => columns.get(x).copied(),
                        _ => None,
                    })
                    .collect();
                let now = *row.get(*columns.get(i)?)?;
                row.iter().enumerate().filter(|(k, _)| !beside.contains(k)).min_by(|x, y| x.1.total_cmp(y.1)).map(|(k, &d)| (d - now, i, k))
            };
            let best = [other(a), other(b)].into_iter().flatten().min_by(|x, y| x.0.total_cmp(&y.0));
            if let Some((_, i, k)) = best
                && let Some(column) = columns.get_mut(i)
            {
                *column = k;
            }
        }
    }
}

/// What a person calls a colour: a few plain words, from its lightness, colourfulness and hue.
pub fn words(color: Rgb) -> String {
    let lab = Lab::from_rgb(color);
    let chroma = stitchcraft_core::math::hypot(lab.a, lab.b);
    let turn = stitchcraft_core::math::to_degrees(stitchcraft_core::math::atan2(lab.b, lab.a));
    let hue = if turn < 0.0 { turn + 360.0 } else { turn };
    if lab.l < 14.0 && chroma < 14.0 {
        return "black".to_string();
    }
    if lab.l > 93.0 && chroma < 8.0 {
        return "white".to_string();
    }
    let shade = match lab.l {
        l if l < 33.0 => "dark ",
        l if l > 72.0 => "light ",
        _ => "",
    };
    if chroma < 5.0 {
        return format!("{shade}grey");
    }
    let warm = (25.0..105.0).contains(&hue);
    let name = match hue {
        _ if warm && lab.l > 72.0 && chroma < 32.0 => return if chroma < 14.0 { "cream".to_string() } else { "beige".to_string() },
        h if (25.0..80.0).contains(&h) && lab.l < 72.0 && chroma < 58.0 && !(h < 40.0 && chroma > 42.0) => {
            return format!("{shade}{}", if chroma < 12.0 { "grey brown" } else { "brown" });
        }
        h if !(20.0..345.0).contains(&h) => if lab.l > 60.0 { "pink" } else { "red" },
        h if h < 45.0 => "red",
        h if h < 75.0 => "orange",
        h if h < 105.0 => if lab.l < 60.0 { "olive" } else { "yellow" },
        h if h < 125.0 => if lab.l < 55.0 { "olive green" } else { "yellow green" },
        h if h < 170.0 => "green",
        h if h < 215.0 => "blue green",
        h if h < 300.0 => "blue",
        _ => "purple",
    };
    if chroma < 14.0 { format!("{shade}{name} grey") } else { format!("{shade}{name}") }
}
