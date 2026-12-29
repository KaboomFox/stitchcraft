//! Where the letters of a word in a picture are joined (`REQ-AUTO-253`, `REQ-AUTO-279`,
//! `docs/src/design/image-to-embroidery.md` › Letters joined at their foot).
//!
//! **Why.** `super::feet` joins 2 letters at their foot, by how low a place lies. On the page that is right for a level word alone. On
//! a badge most words run round an edge or aslant, and the lowest places of 2 letters that stand on their side are the side
//! of one and the middle of the other: the thread crossed between them at half their height. And across a word space, too far to
//! sew, the thread jumped from where the letters come nearest, as high as that is.
//!
//! **The rule** ([`joins`]). The letters that sew one after the other in a line are a run. Where one runs aslant
//! anywhere, how low a place of 2 letters lies is measured across the way the run takes there, from the letters round them
//! ([`downs`]). Which side is down is told for the whole run: a word up the side of a badge has none by itself, and one side
//! for all of it reads as the line it stands on. Letters beside each other in a line of 3 or more that lie too far
//! apart to be sewn on are told places for a jump from foot to foot, as those of a font file are. Pieces that are no letters keep
//! the shortest jump: a longer one from foot to foot crossed bare cloth between the highlights of a drawing.

use std::collections::BTreeMap;

use stitchcraft_core::{Budget, Point};

use super::Part;
use super::feet::{self, Reach};
use crate::normalize::region::{Polygon, SAME};

/// 2 steps from letter to letter go on in line up to an angle with this cosine, 37 degrees: letters of several heights stand up
/// and down in their line, and the next line of a text starts back at its left.
const IN_LINE: f64 = 0.8;

/// From how many letters on each side of 2 the way their word runs there is taken.
const ROUND: usize = 2;

/// The fewest steps of a run that jumps go from foot to foot in: the highlights and drips of a drawing often lie 2 beside each
/// other, and 3 pieces alike in height and in line are nearly always letters.
const LINE: usize = 2;

/// The fewest steps of a run that says which way it goes: of fewer letters, a tall one beside a low one looks like a slant.
const STEPS: usize = 3;

/// A run is level up to a slant with this sine, 15 degrees.
const SLANTED: f64 = 0.26;

/// How far 2 letters beside each other in a line may stand up or down from it, as a share of the higher one's height.
const ASIDE: f64 = 0.5;

/// 2 pieces that a jump goes between from foot to foot are less than this many times as high as each other: a capital is twice as
/// high as the lowest small letter, and the ring round some stars is no letter.
const ALIKE: f64 = 2.5;

/// Along x and along y.
type Way = [f64; 2];

/// A letter of a word: its parts, the middle of their bounds and how high those are.
struct Letter<'a> {
    parts: Vec<&'a Polygon>,
    middle: Way,
    high: f64,
}

/// The places by which each letter of `word` that another of it follows is joined to that one, as `reach` allows, by the place
/// of its element in the order they sew. With `lines`, the module's rule: at the foot of the line they stand in, and places for a
/// jump where they lie farther apart. Without, by how low they lie on the page. Each pair of letters has `budget`'s work.
pub(super) fn joins(word: &[&Part], reach: Reach, lines: bool, budget: &Budget) -> BTreeMap<usize, [Point; 2]> {
    let mut found = BTreeMap::new();
    let mut parts: BTreeMap<usize, Vec<&Part>> = BTreeMap::new();
    for part in word {
        parts.entry(part.at).or_default().push(part);
    }
    let letters: Vec<(usize, Letter<'_>)> = parts.iter().map(|(at, parts)| (*at, letter(parts))).collect();
    for sewn in letters.chunk_by(|(a, _), (b, _)| a + 1 == *b) {
        let middles: Vec<Way> = sewn.iter().map(|(_, letter)| letter.middle).collect();
        for (pair, (down, line)) in sewn.windows(2).zip(downs(&middles)) {
            let [(at, a), (_, b)] = pair else { continue };
            let (down, line) = if lines { (down, line) } else { ([0.0, 1.0], false) };
            let level = |p: Point| dot([p.x(), p.y()], down);
            let meter = &mut budget.meter();
            let (low, high) = (a.high.min(b.high), a.high.max(b.high));
            let beside = line && high < ALIKE * low && dot(less(b.middle, a.middle), down).abs() < ASIDE * high;
            let places = if beside {
                feet::join_or_jump(&a.parts, &b.parts, reach, &level, meter)
            } else {
                feet::join(&a.parts, &b.parts, reach, &level, meter)
            };
            if let Ok(Some(places)) = places {
                found.insert(*at, places);
            }
        }
    }
    found
}

/// The letter of the parts `parts`.
fn letter<'a>(parts: &[&'a Part]) -> Letter<'a> {
    let least = |of: fn(&Part) -> f64| parts.iter().map(|part| of(part)).fold(f64::INFINITY, f64::min);
    let most = |of: fn(&Part) -> f64| parts.iter().map(|part| of(part)).fold(f64::NEG_INFINITY, f64::max);
    let (left, right) = (least(|part| part.bounds.min_x), most(|part| part.bounds.max_x));
    let (top, foot) = (least(|part| part.bounds.min_y), most(|part| part.bounds.max_y));
    Letter { parts: parts.iter().map(|part| &part.area).collect(), middle: [(left + right) / 2.0, (top + foot) / 2.0], high: foot - top }
}

/// Which way is down between each 2 letters whose middles are `middles`, a step long: straight down the page but where a run of
/// them is [`SLANTED`]. And whether that run is a line of letters, [`LINE`] steps long at the least.
fn downs(middles: &[Way]) -> Vec<(Way, bool)> {
    let steps: Vec<Way> = middles.windows(2).filter_map(|pair| if let [a, b] = pair { Some(unit(less(*b, *a))) } else { None }).collect();
    let mut downs = Vec::with_capacity(steps.len());
    for run in steps.chunk_by(|a, b| dot(*a, *b) > IN_LINE) {
        let from = downs.len();
        let way = |step: usize| {
            let ends = [middles.get(from + step.saturating_sub(ROUND)), middles.get(from + (step + 1 + ROUND).min(run.len()))];
            if let [Some(a), Some(b)] = ends { unit(less(*b, *a)) } else { [1.0, 0.0] }
        };
        let ways: Vec<Way> = (0..run.len()).map(way).collect();
        let slanted = run.len() >= STEPS && ways.iter().any(|[_, y]| y.abs() > SLANTED);
        // On the right of a word that runs to the right is down.
        let back = ways.iter().map(|[x, _]| x).sum::<f64>() < 0.0;
        let down = |&[x, y]: &Way| {
            if !slanted {
                [0.0, 1.0]
            } else if back {
                [y, -x]
            } else {
                [-y, x]
            }
        };
        downs.extend(ways.iter().map(|way| (down(way), run.len() >= LINE)));
    }
    downs
}

/// `a` from `b`.
fn less(a: Way, b: Way) -> Way {
    [a[0] - b[0], a[1] - b[1]]
}

/// How far `a` goes along `b`, a step long.
fn dot(a: Way, b: Way) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// `way` a step long; none for one that goes nowhere.
fn unit(way: Way) -> Way {
    let long = dot(way, way).sqrt().max(SAME);
    way.map(|part| part / long)
}

#[cfg(test)]
mod tests;
