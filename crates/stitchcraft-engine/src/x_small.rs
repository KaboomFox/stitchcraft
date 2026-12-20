//! EXPERIMENT (x/small-text, never merged): small plain text sews more stitches and thicker than C's.
//!
//! `SC_X_SMALL` names the switches, comma-separated. With none set, nothing here changes a stitch.
//!
//! - `ends`: a glyph's piece sewn as rows starts at its point nearest the needle (the last needle point of the
//!   letter before) and ends at its point nearest the next element (the next letter), as any fill does in a
//!   design. On main a glyph is sewn alone in its frame (`REQ-FONT-047`), with no needle before it and nothing
//!   after it, so it starts at its first row's start and ends there too: the move to the next letter runs from
//!   one letter's start to the next's, about an advance long, and is cut. Measured on 30 plain texts at 4 and
//!   5 mm, 85 of 100 such moves are cut where the two letters come within 0.16 mm of each other (median).
//!   Assembly ties only where the thread is cut, so a letter reached and left by a sewn move ties neither in
//!   nor off; every run after a jump or trim is still tied in and off.
//! - `rows`: on the rows of a piece sewn as rows (`auto::rows::settings`: a tatami fill with no underlay of its
//!   own, 0.2 mm of pull compensation and no expansion), a grid point keeps a quarter of a stitch from both
//!   ends of its row, and at most 0.5 mm, as C keeps its points. Main takes every grid point past the start
//!   and sews the end unless it lies within 0.1 mm, so a short row gets a stitch of a few tenths at its ends.
//!   The marker is the settings: a fill drawn with those same three settings by hand would change too.
//! - `sections`: the rows of a piece sewn as rows in sections, as C sews them (`generators::tatami::sew::x_sections`).
//! - `best`: each piece of a glyph sewn as rows is sewn every candidate way and one is kept
//!   (`pipeline::x_best`): main's way and `sections`, and with `ends` also `ends` alone and `ends,sections`.
//! - `all` (with `best`): pieces sewn as rows that are no glyph's choose too. `near` (with `best,all`): those
//!   pieces' sections start near the needle and end near the next element, and their choice counts the moves in
//!   and out (`pipeline::x_best`).

use stitchcraft_core::Point;
use stitchcraft_params::{Family, ParamSet, StitchType};

use crate::generators::Approach;

/// Whether `SC_X_SMALL` names `word`.
pub(crate) fn on(word: &str) -> bool {
    std::env::var("SC_X_SMALL").is_ok_and(|value| value.split(',').any(|w| w.trim() == word))
}

std::thread_local! {
    /// With `best`, whether the piece being generated is sewn in sections, in place of what `SC_X_SMALL` says.
    static SECTIONS: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Whether a piece sewn as rows is sewn in sections: as [`with_sections`] says while it runs, else `sections`.
pub(crate) fn sections() -> bool {
    SECTIONS.with(std::cell::Cell::get).unwrap_or_else(|| on("sections"))
}

/// `run` with pieces sewn as rows sewn in sections or not, as `sewn` says.
pub(crate) fn with_sections<R>(sewn: bool, run: impl FnOnce() -> R) -> R {
    let before = SECTIONS.with(|cell| cell.replace(Some(sewn)));
    let result = run();
    SECTIONS.with(|cell| cell.set(before));
    result
}

std::thread_local! {
    /// With `best,all,near`, whether the piece being generated is no glyph's and its sections are held to start
    /// near the needle and end near the next element (`generators::tatami::sew::x_sections`).
    static NEAR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the piece being generated is sewn in sections held to start and end near ([`with_near`]).
pub(crate) fn near() -> bool {
    NEAR.with(std::cell::Cell::get)
}

/// `run` with the sections of a piece held to start and end near, or not, as `near` says.
pub(crate) fn with_near<R>(near: bool, run: impl FnOnce() -> R) -> R {
    let before = NEAR.with(|cell| cell.replace(near));
    let result = run();
    NEAR.with(|cell| cell.set(before));
    result
}

/// Whether `set` is the settings of a piece sewn as rows (`auto::rows::settings`).
pub(crate) fn rows_piece(set: &ParamSet) -> bool {
    set.get(Family::Fill.method_param()) == Some(StitchType::TatamiFill.id())
        && set.get(crate::generators::tatami::FILL_UNDERLAY) == Some("false")
        && set.get(crate::generators::pull::PULL_COMPENSATION) == Some("0.2")
        && set.get(crate::generators::tatami::EXPAND) == Some("0")
}

/// How far from both ends of a row its grid points keep with `rows` on, for stitches `longest` long: C's.
pub(crate) fn clear(longest: f64) -> f64 {
    (longest / 4.0).min(0.5)
}

/// `approach` with each of its points taken through `to`.
pub(crate) fn mapped(approach: Approach, to: impl Fn(Point) -> Point) -> Approach {
    match approach {
        Approach::Point(point) => Approach::Point(to(point)),
        Approach::Shape(lines) => Approach::Shape(lines.into_iter().map(|line| line.into_iter().map(&to).collect()).collect()),
        Approach::Area(parts) => Approach::Area(
            parts
                .into_iter()
                .map(|mut part| {
                    part.outline = part.outline.into_iter().map(&to).collect();
                    part.holes = part.holes.into_iter().map(|hole| hole.into_iter().map(&to).collect()).collect();
                    part
                })
                .collect(),
        ),
    }
}
