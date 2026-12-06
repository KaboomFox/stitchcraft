//! A program a test starts, named as run for that test, so that what it reaches counts for the test
//! (`docs/src/design/conformance.md#codes-and-rules-every-run-must-exercise`).
//!
//! In a conformance run the test-only feature `reach` records each diagnostic built and each planning rule
//! applied with the test whose thread reached it. A program a test starts, `stitch` for one, runs on a main
//! thread no test is named after, so its record would say the case is unknown. The variable [`CASE`] names
//! the test for it. It is `stitchcraft_core::reach::CASE`, which exists only with the feature: this crate
//! doesn't turn the feature on, so that it never reaches a build through the tests.

use std::process::Command;

/// The variable that names the case a program runs for (`stitchcraft_core::reach::CASE`).
pub const CASE: &str = "STITCHCRAFT_REACH_CASE";

/// `command`, with [`CASE`] set to the test the calling thread runs, when it runs one.
pub fn case(mut command: Command) -> Command {
    if let Some(test) = std::thread::current().name().filter(|name| *name != "main") {
        command.env(CASE, test);
    }
    command
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, reason = "the tests make the commands they look at, and start none")]
mod tests {
    use super::*;

    #[test]
    fn a_command_is_named_after_the_test_that_starts_it() {
        let command = case(Command::new("stitch"));
        let set: Vec<_> = command.get_envs().filter(|(name, _)| *name == CASE).map(|(_, value)| value).collect();
        assert_eq!(set, [Some(std::ffi::OsStr::new("reach::tests::a_command_is_named_after_the_test_that_starts_it"))]);
    }

    #[test]
    fn a_command_started_off_a_test_is_left_as_it_is() {
        let command = std::thread::Builder::new().name("main".into()).spawn(|| case(Command::new("stitch"))).unwrap().join().unwrap();
        assert_eq!(command.get_envs().count(), 0);
    }
}
