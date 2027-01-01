//! The integration tests of `stitchcraft-engine`, as one test program.
//!
//! Each file of `tests/` used to be a test program of its own, and Cargo linked every one of them for each
//! build of the tests. The changed-line mutants build the tests again for every mutant, and coverage and the
//! `test` gate pay the same links. So the files are modules of this one program, `suite`, and a test's path
//! starts with its file's name: `cargo test -p stitchcraft-engine --test suite FILE::` runs one file's tests
//! (`docs/src/design/guardrails.md`, under The gates in CI).
//!
//! These files of `tests/` stay programs of their own, because a workflow or a tool runs them by name:
//!
//! - `release.rs` and `auto_photos.rs`, whose release-only cases CI's `ci.yml` runs in the release build
//!   (`cargo xtask conformance --check` ties each ignore reason to that step).
//! - `degenerate.rs`, whose random paths the nightly workflow runs.
//! - `auto_sheets.rs`, which `cargo xtask prepush` runs as a recorded test.

mod applique;
mod assembly;
mod auto;
mod auto_angles;
mod auto_bare_base;
mod auto_cap;
mod auto_clean_lines;
mod auto_column_ends;
mod auto_column_reach;
mod auto_columns;
mod auto_cover;
mod auto_cuts;
mod auto_details;
mod auto_details_first;
mod auto_drawing;
mod auto_edge;
mod auto_even_zigzag;
mod auto_expand;
mod auto_fabric;
mod auto_frames;
mod auto_guides;
mod auto_joins;
mod auto_keep_letters;
mod auto_lettering;
mod auto_letters;
mod auto_likeness;
mod auto_lines;
mod auto_marks;
mod auto_mitre;
mod auto_narrow;
mod auto_nearer_end;
mod auto_neighbours;
mod auto_one_pass;
mod auto_one_shape;
mod auto_openings;
mod auto_order;
mod auto_paper;
mod auto_parts;
mod auto_peaks;
mod auto_photo_order;
mod auto_pictures;
mod auto_points;
mod auto_pull_in;
mod auto_reach;
mod auto_round_ends;
mod auto_row_ends;
mod auto_rows;
mod auto_rules;
mod auto_runs;
mod auto_settings;
mod auto_shades;
mod auto_small_details;
mod auto_small_lines;
mod auto_smooth;
mod auto_smooth_edges;
mod auto_stops;
mod auto_thick;
mod auto_tour;
mod auto_wide;
mod baste;
mod clips;
mod element_settings;
mod fill_circular;
mod fill_contour;
mod fill_coverage;
mod fill_cross;
mod fill_gradient;
mod fill_guided;
mod fill_legacy;
mod fill_meander;
mod fill_region;
mod fill_routing;
mod fill_row_ends;
mod fill_rows;
mod fill_sections;
mod fill_stitches;
mod fill_tartan;
mod finalize;
mod locks;
mod manual;
mod names;
mod passes;
mod patch;
mod positions;
mod ripple;
mod ripple_guided;
mod running;
mod satin;
mod satin_centre_line;
mod satin_compensation;
mod satin_e_stitch;
mod satin_ends;
mod satin_even;
mod satin_rings;
mod satin_s_stitch;
mod satin_short_stitches;
mod satin_split_stitches;
mod satin_stitch;
mod satin_underlays;
mod satin_warnings;
mod satin_zigzag;
mod stitch_budget;
mod stroke_to_satin;
mod thread_state;
mod threads;
mod transformed;
mod underlays_first;
mod zigzag;
