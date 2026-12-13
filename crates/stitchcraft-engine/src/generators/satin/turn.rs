//! An open satin column sewn from either end, and with either rail first (M13.83, `REQ-SAT-034`,
//! `docs/src/design/algorithms/satin.md` › Sewn from its end).
//!
//! **Why.** A column is sewn from its rails' starts to their ends, its first rail first in each pair, so the
//! way it is drawn says where it starts and ends. The order of automatic digitizing chooses which end of a
//! column is nearer the pieces before and after it (`REQ-AUTO-223`), and a column sewn from its other end
//! must be the same column: the same needle points, underlay and ties included.
//!
//! **A turn.** A column is turned by its own settings, never by its drawing. `sewn_from_end` sews every part
//! of it the other way round: each layer lays the needle points it lays from the start, so the column is the
//! same, mirrored. Drawing it the other way, or `reverse_rails`, would place its pairs from the other end,
//! and its zigzag underlay would lay every needle point elsewhere. `swap_satin_rails` makes the other rail
//! the first. The settings given once for each side (`SIDES`) are swapped with it, and the 2 lines set by
//! their place from the first rail to the second (`ACROSS`) are set from the other rail. Its needle points
//! stay, but each stitch that advances the zigzag goes the other way, so the swapped column is its mirror
//! image only where its pairs lie square across its line: the order swaps only a column made from a centre
//! line (`REQ-AUTO-223`).
//!
//! **Its ends.** Where a turned column starts and ends is read from its rails, without sewing it ([`ends`]),
//! so that the order can weigh every turn for a fraction of the work of generating it.

use stitchcraft_core::{Exhausted, Meter, Point};
use stitchcraft_params::{ParamSet, StitchType};

use crate::generators::satin::column::oriented;
use crate::generators::satin::underlay::ends_at_end;
use crate::generators::satin::{SEWN_FROM_END, SatinParams};
use crate::normalize::satin::Satin;

/// The settings given once for each side of a column, the first rail's and then the second's: swapped with
/// the rails.
pub(crate) const SIDES: &[&str] = &[
    "pull_compensation_mm",
    "pull_compensation_percent",
    "contour_underlay_inset_mm",
    "contour_underlay_inset_percent",
    "zigzag_underlay_inset_mm",
    "zigzag_underlay_inset_percent",
    "random_width_decrease_percent",
    "random_width_increase_percent",
];

/// The settings that place a line by its share of the way from the first rail to the second, in percent:
/// measured from the other rail when the rails are swapped.
pub(crate) const ACROSS: &[&str] = &["running_stitch_position", "center_walk_underlay_position"];

/// A way to sew an open column: from its start or from its end, and with its first or its second rail
/// first in each pair, against the way its settings sew it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Turn {
    /// Sewn from the other end.
    pub(crate) reversed: bool,
    /// Its other rail sewn first.
    pub(crate) swapped: bool,
}

impl Turn {
    /// Every turn, as the settings sew it first.
    pub(crate) const ALL: [Turn; 4] = [
        Turn { reversed: false, swapped: false },
        Turn { reversed: true, swapped: false },
        Turn { reversed: false, swapped: true },
        Turn { reversed: true, swapped: true },
    ];
}

/// The settings that sew `satin`, read with `params` from `set`, as `turn` says: each a key and its value,
/// to be set on the column's settings. Not turned, none. Measuring the rails' way costs `meter` as
/// [`oriented`] does.
pub(crate) fn turned(
    set: &ParamSet,
    satin: &Satin,
    params: &SatinParams,
    turn: Turn,
    meter: &mut Meter,
) -> Result<Vec<(&'static str, String)>, Exhausted> {
    let mut changes = Vec::new();
    if turn.reversed {
        changes.push((SEWN_FROM_END, (!params.sewn_from_end).to_string()));
    }
    if turn.swapped {
        // The first place takes the rail of the second, turned as it was, so the rails keep their way.
        let (_, [first, second]) = oriented(satin, params, meter)?;
        let reverse = match [second, first] {
            [true, true] => "both",
            [true, false] => "first",
            [false, true] => "second",
            [false, false] => "none",
        };
        changes.push(("reverse_rails", reverse.to_string()));
        changes.push(("swap_satin_rails", (!params.swap_satin_rails).to_string()));
        changes.extend(SIDES.iter().filter_map(|key| Some((*key, swapped(set.get(key)?)?))));
        for key in ACROSS {
            if let Some(share) = set.get(key).and_then(|value| value.trim().parse::<f64>().ok()) {
                changes.push((*key, (100.0 - share).to_string()));
            }
        }
    }
    Ok(changes)
}

/// A pair's 2 values the other way round, `None` when it isn't 2 values: 1 value is both.
fn swapped(value: &str) -> Option<String> {
    let mut values = value.split_whitespace();
    let (Some(a), Some(b), None) = (values.next(), values.next(), values.next()) else { return None };
    Some(format!("{b} {a}"))
}

/// The rails of `satin` as `params` sew them, and where the column, sewn by the satin column method, starts and
/// ends each way it may be turned, in [`Turn::ALL`]'s order, when nothing before it or after it moves its ends.
/// Read on the rails, turned as each way turns them: the pull and push compensation and the underlays' insets
/// move the stitches a little off them. `None` for another method, or rails without points. Turning the rails
/// costs `meter` as [`oriented`] does, once.
///
/// From its start, the column starts at its centre walk's place between the rails' starts, or at its first
/// rail's start without a walk. It ends on its last top stitch: at the second rail's end, at the first
/// rail's for an even zigzag, or at the first rail's start after an odd centre walk, which sews the top
/// stitches back. From its end, each part is sewn the other way. It starts at its centre walk's place between
/// the rails' ends, at its first rail's end with a contour first, between the rails' ends with a zigzag
/// underlay first, whose last point lies on either rail, and else where its top stitches end from the start.
/// It ends where its top stitches start from the start: at its first rail's start, or after an odd centre
/// walk where they end.
#[allow(clippy::type_complexity)]
pub(crate) fn ends(satin: &Satin, params: &SatinParams, meter: &mut Meter) -> Result<Option<([Vec<Point>; 2], [[Point; 2]; 4])>, Exhausted> {
    if params.satin_method != StitchType::SatinColumn.id() {
        return Ok(None);
    }
    let (rails, _) = oriented(satin, params, meter)?;
    let [first, second] = &rails;
    let (Some(&a0), Some(&a1), Some(&b0), Some(&b1)) = (first.first(), first.last(), second.first(), second.last()) else { return Ok(None) };
    let share = params.center_walk_underlay_position / 100.0;
    let odd = ends_at_end(params);
    let way = |turn: Turn| {
        // The first sewn rail's start and end, and the second's end.
        let ((f0, f1), (_, s1)) = if turn.swapped { ((b0, b1), (a0, a1)) } else { ((a0, a1), (b0, b1)) };
        // Where the top stitches end sewn from the start: on the second rail, or the first for an even zigzag.
        let top_end = if params.even_zigzag { f1 } else { s1 };
        // The walk's line lies at its share from the first rail as drawn, whichever rail sews first.
        if turn.reversed == params.sewn_from_end {
            let start = if params.center_walk_underlay { between(a0, b0, share) } else { f0 };
            [start, if odd { f0 } else { top_end }]
        } else {
            let start = if params.center_walk_underlay {
                between(a1, b1, share)
            } else if params.contour_underlay {
                f1
            } else if params.zigzag_underlay {
                between(f1, s1, 0.5)
            } else {
                top_end
            };
            [start, if odd { top_end } else { f0 }]
        }
    };
    let ends = Turn::ALL.map(way);
    Ok(Some((rails, ends)))
}

/// The point `share` of the way from `a` to `b`.
fn between(a: Point, b: Point, share: f64) -> Point {
    Point::new(a.x() + (b.x() - a.x()) * share, a.y() + (b.y() - a.y()) * share).unwrap_or(a)
}

#[cfg(test)]
mod tests;
