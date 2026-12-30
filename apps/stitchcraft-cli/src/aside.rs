//! 2 plans of one picture made at once, on 2 of the computer's cores (`REQ-AUTO-274`).
//!
//! The engine starts no thread of its own, since it also runs where there are none, so it says which work doesn't need the
//! other's and this does both ([`Two`]). What they give is the same as in turn.

use std::sync::{Mutex, PoisonError};

use stitchcraft_engine::Two;

/// The stack of the second thread, in bytes: as much as a program's first thread has.
const STACK: usize = 8 * 1024 * 1024;

/// At once, on this thread and another. Where the system starts no other thread, one after the other.
#[derive(Clone, Copy, Debug)]
pub struct AtOnce;

impl Two for AtOnce {
    // The rule is for library crates, and this is the program.
    #[allow(clippy::disallowed_methods)]
    fn both<A, B: Send>(&self, here: impl FnOnce() -> A, aside: impl FnOnce() -> B + Send) -> (A, Option<B>) {
        let work = Mutex::new(Some(aside));
        let take = || work.lock().unwrap_or_else(PoisonError::into_inner).take();
        std::thread::scope(|scope| {
            let named = std::thread::current().name().unwrap_or("aside").to_string();
            let other = std::thread::Builder::new().name(named).stack_size(STACK).spawn_scoped(scope, || take().map(|aside| aside()));
            let first = here();
            let second = other.ok().and_then(|other| other.join().unwrap_or_else(|broken| std::panic::resume_unwind(broken)));
            (first, second.or_else(|| take().map(|aside| aside())))
        })
    }
}
