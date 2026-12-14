//! EXPERIMENT (x/letter-joins, never merged): run-time switches for the 2 rules tried on satin letters that pile
//! thread where their columns meet. Unset, each sews as `main`.
//!
//! - `SC_X_PULL=share`: an area's satin column takes its pull compensation by its width, as a glyph's and a
//!   line's do ([`super::letters::own_pull`]): a tenth of its width, 0.1 mm at the least and
//!   `auto_pull_compensation_mm` at the most, on its sides and at an end that reaches under another column.
//! - `SC_X_JOIN=butt`: a column that ends under another ends at the chord where they meet, with no push past it.

/// Whether `SC_X_PULL` is `share`.
pub(crate) fn pull_share() -> bool {
    std::env::var("SC_X_PULL").is_ok_and(|value| value == "share")
}

/// Whether `SC_X_JOIN` is `butt`.
pub(crate) fn butt() -> bool {
    std::env::var("SC_X_JOIN").is_ok_and(|value| value == "butt")
}
