//! EXPERIMENT (x/jump-threads, `SC_X_JUMPS`), never merged: switches read at run time.
//!
//! A machine that cuts the thread only at a thread change or a stop leaves every jump within a colour on the
//! cloth. `SC_X_JUMPS` is a comma list of the steps tried against that, each on its own or together (`all`):
//! `order` (the order of the elements within a thread, and where the first after a thread change starts),
//! `hide` (a run under what is sewn later, searched farther round a long jump), `stop` (a stop in the same
//! thread at the longest jumps left uncovered, on a machine that trims only at thread changes). Unset, the
//! plan is main's, byte for byte.

/// Whether step `step` of `SC_X_JUMPS` is on.
pub(crate) fn on(step: &str) -> bool {
    !MAIN.with(std::cell::Cell::get)
        && std::env::var("SC_X_JUMPS").is_ok_and(|value| value.split(',').any(|item| item.trim() == step || item.trim() == "all"))
}

/// The number in the environment variable `name`, or `default` when it is unset or not a number.
pub(crate) fn number(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|value| value.trim().parse::<f64>().ok()).filter(|value| value.is_finite()).unwrap_or(default)
}

std::thread_local! {
    /// Whether the switch is held off for this thread: the plan is being made as main makes it.
    static MAIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `make` run with the switch held off, as main runs it.
pub(crate) fn as_main<T>(make: impl FnOnce() -> T) -> T {
    let was = MAIN.with(|main| main.replace(true));
    let made = make();
    MAIN.with(|main| main.set(was));
    made
}
