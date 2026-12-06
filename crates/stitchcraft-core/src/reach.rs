//! What a conformance run reached: each diagnostic code built and each planning rule applied, with the case
//! that reached it (`docs/src/design/conformance.md#codes-and-rules-every-run-must-exercise`).
//!
//! A case can pass without running what it names, and a refactor can leave a diagnostic or a rule that no
//! case reaches any more. Neither shows in line coverage or in the weekly mutation run. So the conformance
//! run turns this module on with the test-only feature `reach` and checks its record against the list of
//! what the suite has to run.
//!
//! The module exists only with that feature, and never for wasm32: no shipped build carries it. It records
//! only when `STITCHCRAFT_REACH_DIR` names a folder, as the conformance run sets it. Each point reached is
//! one line of `reach.tsv` in that folder, the point and the case, appended, so that every test process of
//! the run adds to the same file. Nothing here reads a clock or draws a random number, and a failure to
//! write never stops the test: it is said once on standard error, which the run reads and fails on.
#![allow(
    clippy::disallowed_methods,
    reason = "test instrumentation, built only with the feature `reach`: it reads the environment the run sets and writes the record"
)]

use std::collections::BTreeSet;
use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// The variable that names the folder the record goes in. Without it nothing is recorded.
pub const DIR: &str = "STITCHCRAFT_REACH_DIR";
/// The variable a test sets for a program it starts, to name itself as the case that program runs for.
pub const CASE: &str = "STITCHCRAFT_REACH_CASE";
/// The record's file in [`DIR`].
pub const FILE: &str = "reach.tsv";
/// The case of a point reached on a thread no test is named by, with no [`CASE`] given.
pub const UNKNOWN: &str = "unknown";
/// How a line on standard error starts when the record could not be written.
pub const FAILED: &str = "stitchcraft-core reach: could not record";

/// The points and cases this process has written, so that each pair is written once.
static WRITTEN: Mutex<BTreeSet<(&'static str, String)>> = Mutex::new(BTreeSet::new());
/// Whether this process has said that it could not write.
static SAID: AtomicBool = AtomicBool::new(false);

/// Records that the planning rule `requirement` (a `REQ-…` id) was applied.
pub fn rule(requirement: &'static str) {
    record(requirement);
}

/// Records that the diagnostic `code` was built by code in `file`, unless `file` is test code
/// ([`from_test_file`]): a test that builds a diagnostic itself reaches nothing.
pub fn diagnostic(code: &'static str, file: &str) {
    if !from_test_file(file) {
        record(code);
    }
}

/// Whether `file`, as `file!()` gives it, is test code: in a `tests` folder, a `tests.rs` or `…_tests.rs`
/// module, or the testkit crate. A unit test inside a module of its own crate is not told apart.
pub fn from_test_file(file: &str) -> bool {
    let file = file.replace('\\', "/");
    let name = file.rsplit('/').next().unwrap_or(&file);
    file.split('/').any(|part| part == "tests" || part == "stitchcraft-testkit") || name == "tests.rs" || name.ends_with("_tests.rs")
}

/// The case a point is reached for: the test the thread is named after (the last part of its path), or else
/// the case `given` in [`CASE`], or else [`UNKNOWN`]. A test harness that runs a test on the main thread
/// leaves it unknown, and so does a thread a test starts without a name.
pub fn case(thread: Option<&str>, given: Option<&str>) -> String {
    let named = thread.filter(|name| !name.is_empty() && *name != "main").or(given.filter(|name| !name.is_empty()));
    named.map_or(UNKNOWN, |name| name.rsplit("::").next().unwrap_or(name)).to_string()
}

fn record(point: &'static str) {
    let Some(dir) = std::env::var_os(DIR) else { return };
    let given = std::env::var(CASE).ok();
    let case = case(std::thread::current().name(), given.as_deref());
    let fresh = match WRITTEN.lock() {
        Ok(mut written) => written.insert((point, case.clone())),
        Err(poisoned) => poisoned.into_inner().insert((point, case.clone())),
    };
    if !fresh {
        return;
    }
    let path = std::path::Path::new(&dir).join(FILE);
    if let Err(error) = append(&path, &line(point, &case)) {
        say_once(&format!("{FAILED} in {}: {error}\n", path.display()));
    }
}

/// One line of the record.
pub fn line(point: &str, case: &str) -> String {
    format!("{point}\t{case}\n")
}

/// Appends `line` to `path` in one write, so that lines of processes writing at once don't mix.
fn append(path: &std::path::Path, line: &str) -> std::io::Result<()> {
    std::fs::OpenOptions::new().create(true).append(true).open(path)?.write_all(line.as_bytes())
}

/// Writes `message` on standard error the first time only. It bypasses the test harness's capture, which
/// would hide it for a test that passes.
fn say_once(message: &str) {
    if !SAID.swap(true, Ordering::Relaxed) {
        let _ = std::io::stderr().write_all(message.as_bytes()); // nothing more to do if stderr is gone too
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_files_are_told_apart() {
        assert!(from_test_file("crates/stitchcraft-svg/tests/clip.rs"));
        assert!(from_test_file("crates\\stitchcraft-svg\\tests\\clip.rs"));
        assert!(from_test_file("crates/stitchcraft-engine/src/route/tests.rs"));
        assert!(from_test_file("crates/stitchcraft-engine/src/auto/cap_tests.rs"));
        assert!(from_test_file("crates/stitchcraft-testkit/src/designs.rs"));
        assert!(!from_test_file("crates/stitchcraft-svg/src/document/mod.rs"));
        assert!(!from_test_file("crates/stitchcraft-engine/src/contests.rs"));
        assert!(!from_test_file("tests.rs.bak"));
    }

    #[test]
    fn the_case_is_the_test_or_what_was_given_or_unknown() {
        assert_eq!(case(Some("font::glyphs::tests::cuts"), None), "cuts");
        assert_eq!(case(Some("diag_sc_e0801_says_why"), Some("other")), "diag_sc_e0801_says_why");
        assert_eq!(case(Some("main"), Some("req_cli_001_x")), "req_cli_001_x");
        assert_eq!(case(None, Some("req_cli_001_x")), "req_cli_001_x");
        assert_eq!(case(None, None), UNKNOWN);
        assert_eq!(case(Some("main"), Some("")), UNKNOWN);
        assert_eq!(case(Some(""), None), UNKNOWN);
    }

    #[test]
    fn a_line_is_the_point_and_the_case() {
        assert_eq!(line("SC-E0004", "t"), "SC-E0004\tt\n");
    }

    #[test]
    fn appending_adds_lines_and_a_missing_folder_is_an_error() {
        let dir = std::env::temp_dir().join(format!("stitchcraft-reach-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(FILE);
        let _ = std::fs::remove_file(&file);
        append(&file, &line("SC-E0004", "a")).unwrap();
        append(&file, &line("REQ-PLAN-001", "b")).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "SC-E0004\ta\nREQ-PLAN-001\tb\n");
        assert!(append(&dir.join("missing").join(FILE), "x\n").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
