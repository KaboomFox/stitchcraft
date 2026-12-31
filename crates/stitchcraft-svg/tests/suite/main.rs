//! The integration tests of `stitchcraft-svg`, as one test program.
//!
//! Each file of `tests/` used to be a test program of its own, and Cargo linked every one of them for each
//! build of the tests. The changed-line mutants build the tests again for every mutant, and coverage and the
//! `test` gate pay the same links. So the files are modules of this one program, `suite`, and a test's path
//! starts with its file's name: `cargo test -p stitchcraft-svg --test suite FILE::` runs one file's tests
//! (`docs/src/design/guardrails.md`, under The gates in CI).

mod auto;
mod auto_guides;
mod bold_small;
mod clips;
mod clones;
mod common;
mod dashes;
mod diagnostics;
mod font;
mod font_by_weight;
mod glyphs_picture;
mod gradients;
mod guides;
mod inkstitch;
mod keep_marks;
mod lettering;
mod lettering_along;
mod lettering_cap;
mod markers;
mod masks;
mod path_data;
mod read;
mod relative_path_data;
mod see_through;
mod settings;
mod shape_settings;
mod stroke;
mod style_sheets;
mod text_in_pictures;
mod text_objects;
mod versions;
mod viewports;
mod written;
mod written_differential;
