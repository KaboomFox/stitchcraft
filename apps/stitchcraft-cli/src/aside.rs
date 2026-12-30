//! 2 plans of one picture made at once, on 2 of the computer's cores (`REQ-CLI-076`).
//!
//! The engine starts no thread of its own, since it also runs where there are none, so it says which work doesn't need the
//! other's and this does both ([`Two`]). What they give is the same as in turn.

use std::sync::{Mutex, PoisonError};

use stitchcraft_engine::Two;

/// The stack of the second thread, in bytes: 8 MiB, as much as a program's first thread has.
const STACK: usize = 8_388_608;

/// At once, on this thread and another. Where the system starts no other thread, one after the other.
#[derive(Clone, Copy, Debug)]
pub struct AtOnce;

impl Two for AtOnce {
    fn both<A, B: Send>(&self, here: impl FnOnce() -> A, aside: impl FnOnce() -> B + Send) -> (A, Option<B>) {
        at_once(STACK, here, aside)
    }
}

/// What `here` gives on this thread, and `aside` on another with `stack` bytes of stack, or on this one when none starts.
// The rule is for library crates, and this is the program.
#[allow(clippy::disallowed_methods)]
fn at_once<A, B: Send>(stack: usize, here: impl FnOnce() -> A, aside: impl FnOnce() -> B + Send) -> (A, Option<B>) {
    let work = Mutex::new(Some(aside));
    let done = || work.lock().unwrap_or_else(PoisonError::into_inner).take().map(|aside| aside());
    std::thread::scope(|scope| {
        // Named as this one, so that a crash and the record of what a test runs name the same.
        let named = std::thread::current().name().unwrap_or("aside").to_string();
        let other = std::thread::Builder::new().name(named).stack_size(stack).spawn_scoped(scope, done);
        let first = here();
        let second = other.ok().and_then(|other| other.join().unwrap_or_else(|broken| std::panic::resume_unwind(broken)));
        (first, second.or_else(done))
    })
}

#[cfg(test)]
mod tests {
    use std::thread::{ThreadId, current};

    use super::*;

    fn id() -> ThreadId {
        current().id()
    }

    #[test]
    fn req_cli_076_2_pieces_of_work_are_done_at_once() {
        // Each waits for the other to begin, which in turn would never end.
        let (one, two) = (std::sync::Barrier::new(2), current().name().map(str::to_string));
        let begun = || {
            one.wait();
            (id(), current().name().map(str::to_string))
        };
        let ((here, _), aside) = AtOnce.both(begun, begun);
        let (other, name) = aside.unwrap();
        assert!(here == id() && other != id());
        assert_eq!(name, two);
    }

    #[test]
    fn req_cli_076_without_a_second_thread_the_work_is_done_in_turn() {
        // No system has a stack so large.
        let order = Mutex::new(Vec::new());
        let step = |name| {
            order.lock().unwrap().push(name);
            id()
        };
        assert_eq!(at_once(1 << 60, || step("here"), || step("aside")), (id(), Some(id())));
        assert_eq!(*order.lock().unwrap(), ["here", "aside"]);
    }

    #[test]
    fn req_cli_076_a_crash_aside_is_a_crash() {
        let broken = std::panic::catch_unwind(|| AtOnce.both(|| (), || panic!("broken aside"))).map(|_: ((), Option<()>)| ());
        assert_eq!(broken.unwrap_err().downcast_ref::<&str>(), Some(&"broken aside"));
    }
}
