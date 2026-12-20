//! EXPERIMENT (x/fill-stitch, never merged): our fills sew a longest stitch of 4 mm, C's about 3 mm.
//!
//! `SC_X_FILL` names the switches, comma-separated. With none set, nothing here changes a stitch.
//!
//! - a number, such as `3`: each fill automatic digitizing makes (`auto::turning`) sews with that longest stitch,
//!   unless the shape sets `max_stitch_length_mm` itself. Its underlay follows, as it takes the fill's longest
//!   stitch unless set. A hand-set element and an Ink/Stitch file are not automatic, and don't change.
//! - `ends`: every fill automatic digitizing makes keeps its rows' grid points a quarter of a stitch, and at most
//!   0.5 mm, from both ends of a row, as C does (`SC_X_SMALL=rows` does so on pieces sewn as rows only). The
//!   marker is `turn_stitches` on, which automatic digitizing sets on every fill it makes.
//! - `split`: a row's first and last stitch, when longer than the longest stitch, split into equal parts, as C
//!   splits them. Only `clear` (from `rows` or `ends`) makes such a stitch.

use stitchcraft_params::ParamSet;

/// Whether `SC_X_FILL` names `word`.
pub(crate) fn on(word: &str) -> bool {
    std::env::var("SC_X_FILL").is_ok_and(|value| value.split(',').any(|w| w.trim() == word))
}

/// The longest stitch `SC_X_FILL` gives automatic fills, as it is written there.
pub(crate) fn longest() -> Option<String> {
    let value = std::env::var("SC_X_FILL").ok()?;
    value.split(',').map(str::trim).find(|w| w.parse::<f64>().is_ok_and(|v| v > 0.0)).map(str::to_string)
}

/// Whether `set` is a fill automatic digitizing made: `turn_stitches` on.
pub(crate) fn automatic(set: &ParamSet) -> bool {
    set.get(crate::generators::tatami::TURN_STITCHES) == Some("true")
}
