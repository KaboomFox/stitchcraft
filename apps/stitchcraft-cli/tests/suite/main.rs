//! The integration tests of `stitchcraft-cli`, as one test program.
//!
//! Each file of `tests/` used to be a test program of its own, and Cargo linked every one of them for each
//! build of the tests. The changed-line mutants build the tests again for every mutant, and coverage and the
//! `test` gate pay the same links. So the files are modules of this one program, `suite`, and a test's path
//! starts with its file's name: `cargo test -p stitchcraft-cli --test suite FILE::` runs one file's tests
//! (`docs/src/design/guardrails.md`, under The gates in CI).
//!
//! `tests/picture.rs` stays a program of its own: it has a harness of its own, and the models' workflow runs
//! it by name with `--ignored`.

mod auto_default;
mod basting;
mod binary;
mod expand;
mod fabric;
mod inspect_limits;
mod mcp;
mod names;
mod patch;
mod pictures;
mod reports;
mod resize;
mod sizes;
mod slanted_end;
mod small_letters;
mod threads;
