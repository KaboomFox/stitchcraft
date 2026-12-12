//! An open satin column sewn from either end, and with either rail first (M13.83,
//! `docs/src/design/algorithms/satin.md` › Sewn from either end).
//!
//! **Why.** A column is sewn from its rails' starts to their ends, its first rail first in each pair, so the
//! way it is drawn says where it starts and ends. Its underlay runs from that start, and its ties lie at
//! those ends. A column drawn the other way is the same column, and sewing order can choose which end is
//! nearer the pieces before and after it, as long as everything the column sews turns with it.
//!
//! **A turn.** A column is turned by its settings, never by its drawing: `swap_satin_rails` makes the other
//! rail the first, and `reverse_rails` turns both rails round, so that it sews from its other end. The
//! settings given once for each side (`SIDES`) are swapped with the rails, those given for each end (`ENDS`)
//! with the ends, and the 2 lines set by their place from the first rail to the second (`ACROSS`) are set
//! from the other rail. The column then sews its top stitches, its underlay and its ties as the column drawn
//! that way sews them.
//!
//! **Its ends.** Where a turned column starts and ends is read from its rails, without sewing it ([`ends`]),
//! so that sewing order can weigh every turn for a fraction of the work of generating it.

use stitchcraft_core::{Exhausted, Meter, Point};
use stitchcraft_params::{ParamSet, StitchType};

use crate::generators::satin::SatinParams;
use crate::generators::satin::column::oriented;
use crate::generators::satin::underlay::ends_at_end;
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

/// The settings given once for each end of a column, its start's and then its end's: swapped with the ends.
pub(crate) const ENDS: &[&str] = &["push_compensation_mm", "point_taper_mm"];

/// The settings that place a line by its share of the way from the first rail to the second, in percent:
/// measured from the other rail when the rails are swapped.
pub(crate) const ACROSS: &[&str] = &["running_stitch_position", "center_walk_underlay_position"];

/// A way to sew an open column: from its drawn start or its drawn end, and with its first or its second rail
/// first in each pair.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Turn {
    /// Sewn from its drawn end.
    pub(crate) reversed: bool,
    /// Its second rail sewn first.
    pub(crate) swapped: bool,
}

impl Turn {
    /// Every turn, as drawn first.
    pub(crate) const ALL: [Turn; 4] = [
        Turn { reversed: false, swapped: false },
        Turn { reversed: true, swapped: false },
        Turn { reversed: false, swapped: true },
        Turn { reversed: true, swapped: true },
    ];
}

/// The settings that sew `satin`, read with `params` from `set`, as `turn` says: each a key and its value,
/// to be set on the column's settings. As drawn, none. Measuring the rails' way costs `meter` as
/// [`oriented`] does.
pub(crate) fn turned(set: &ParamSet, satin: &Satin, params: &SatinParams, turn: Turn, meter: &mut Meter) -> Result<Vec<(&'static str, String)>, Exhausted> {
    let mut changes = Vec::new();
    if turn == Turn::default() {
        return Ok(changes);
    }
    // Which rails the drawn settings turn, by their places: a swapped column's first place takes the rail of
    // the drawn second, turned as it was, and reversed both turn once more.
    let (_, [first, second]) = oriented(satin, params, meter)?;
    let [first, second] = if turn.swapped { [second, first] } else { [first, second] };
    let reverse = match [first != turn.reversed, second != turn.reversed] {
        [true, true] => "both",
        [true, false] => "first",
        [false, true] => "second",
        [false, false] => "none",
    };
    changes.push(("reverse_rails", reverse.to_string()));
    if turn.swapped {
        changes.push(("swap_satin_rails", (!params.swap_satin_rails).to_string()));
        changes.extend(SIDES.iter().filter_map(|key| Some((*key, swapped(set.get(key)?)?))));
        for key in ACROSS {
            if let Some(share) = set.get(key).and_then(|value| value.trim().parse::<f64>().ok()) {
                changes.push((*key, (100.0 - share).to_string()));
            }
        }
    }
    if turn.reversed {
        changes.extend(ENDS.iter().filter_map(|key| Some((*key, swapped(set.get(key)?)?))));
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
/// It starts at its centre walk's place between the rails' starts, or at its first rail's start without a walk;
/// it ends on its last top stitch, at the second rail's end, the first rail's for an even zigzag, or the first
/// rail's start after an odd centre walk, which sews the top stitches back. Read on the rails, turned as each
/// way turns them: the pull and push compensation move the stitches a little off them. `None` for another
/// method, or rails without points. Turning the rails costs `meter` as [`oriented`] does, once.
#[allow(clippy::type_complexity)]
pub(crate) fn ends(satin: &Satin, params: &SatinParams, meter: &mut Meter) -> Result<Option<([Vec<Point>; 2], [[Point; 2]; 4])>, Exhausted> {
    if params.satin_method != StitchType::SatinColumn.id() {
        return Ok(None);
    }
    let (rails, _) = oriented(satin, params, meter)?;
    let [first, second] = &rails;
    let (Some(&a0), Some(&a1), Some(&b0), Some(&b1)) = (first.first(), first.last(), second.first(), second.last()) else { return Ok(None) };
    let share = params.center_walk_underlay_position / 100.0;
    let way = |turn: Turn| {
        // Each rail's start and end as the way sews it, the first sewn rail's first.
        let (a, b) = if turn.reversed { ((a1, a0), (b1, b0)) } else { ((a0, a1), (b0, b1)) };
        let ((f0, f1), (_, s1)) = if turn.swapped { (b, a) } else { (a, b) };
        // The walk's line lies at its share from the drawn first rail, whichever rail sews first.
        let start = if params.center_walk_underlay { between(a.0, b.0, share) } else { f0 };
        let end = if ends_at_end(params) {
            f0
        } else if params.even_zigzag {
            f1
        } else {
            s1
        };
        [start, end]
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
