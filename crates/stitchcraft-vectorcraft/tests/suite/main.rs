//! The integration tests of `stitchcraft-vectorcraft`, as one test program.
//!
//! Each file of `tests/` used to be a test program of its own, and Cargo linked every one of them for each
//! build of the tests. The changed-line mutants build the tests again for every mutant, and coverage and the
//! `test` gate pay the same links. So the files are modules of this one program, `suite`, and a test's path
//! starts with its file's name: `cargo test -p stitchcraft-vectorcraft --test suite FILE::` runs one file's tests
//! (`docs/src/design/guardrails.md`, under The gates in CI).

mod auto;
mod auto_guides;
mod clips;
mod common;
mod effect;
mod gradients;
mod groups;
mod keep_marks;
mod lettering;
mod markers;
mod read;
mod seam_fills;
mod settings;
mod text_in_pictures;
mod text_objects;
