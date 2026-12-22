//! EXPERIMENT (x/letters-onward, `SC_X_LETTERS`), never merged as it is: switches read at run time.
//!
//! `SC_X_LETTERS` is a comma list: `onward` (a letter ends toward the next one and starts near the last one's end),
//! `pick` (of a piece's ways as thin to the eye, the one that leaves the least thread showing). Unset, the plan is
//! the branch's below it, byte for byte. `SC_X_TIE` is how near the lowest reading counts as thin, in fills.

/// Whether `word` is in `SC_X_LETTERS`.
pub(crate) fn on(word: &str) -> bool {
    std::env::var("SC_X_LETTERS").is_ok_and(|value| value.split(',').any(|item| item.trim() == word))
}

/// The number in the environment variable `name`, or `default`.
pub(crate) fn number(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|value| value.trim().parse::<f64>().ok()).filter(|value| value.is_finite()).unwrap_or(default)
}
