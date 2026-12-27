//! Test support for StitchCraft: fixtures, property-test strategies, conformance metrics and invariant
//! assertions. A dev-dependency only (`cargo xtask layers` enforces it).
//!
//! - [`degenerate`]: the degenerate corpus, the paths that every stitch type must survive: points, lines of
//!   no length, rings of no area, hair-thin and self-touching shapes, rings twice over, and a path of 10⁶
//!   points.
//! - [`designs`]: small designs for the engine's cases, and a plan's shape at a glance.
//! - [`fabric`]: what a plan leaves of a picture: the fabric its thread leaves bare where the picture has a
//!   colour, and the thread that shows where the picture has another colour or none.
//! - [`reach`]: a program a test starts named as that test's, for the list of what the suite has to run.
//! - [`satins`]: satin columns sewn as an element is, and their needle points read back in pairs.
//! - [`plans`]: canonical stitch plans behind the format golden files.
//! - [`drawings`]: drawings of our own, written as SVG files and drawn on a grid, and how the thread sewn of one
//!   differs from it, which `cargo xtask likeness` holds to its records.
//! - [`equivalence`]: when two plans make a machine do the same thing (round-trip tests).
//! - [`inkstitch`]: a design's elements as an SVG file Ink/Stitch reads, with their parameters, so the
//!   Ink/Stitch differential sews what automatic digitizing makes of a test sheet in both programs.
//! - [`metrics`]: what conformance cases measure, the same way in every case: how much of a fill's area its
//!   thread covers, and how much of an edge where 2 shapes meet.
//! - [`pictures`]: the test pictures of automatic digitizing, which the TS-13 sheets sew, where the cases
//!   measure them, and the edges where their shapes meet; and the TS-13 sheets with their stitches where
//!   they are drawn.
//! - [`stitches`]: what a plan sews, read back from its stitches: each element's needle points, a satin
//!   column's rungs, and the jump threads a machine that cuts no jump leaves.
//! - [`strategies`]: random plans for property tests, with fixed seeds on every PR.
//! - [`strokes`]: the strokes of the traced word's M and A, and how far a letter's satin stitches lie from
//!   square to them.
//! - [`fonts`]: font files built in code, byte by byte, for the glyph outlines' cases and fuzz seeds: no font
//!   file is committed.
//! - [`fuzz`]: what must hold for any bytes given to a reader — the bodies of the fuzz targets in `fuzz/`,
//!   run on every PR here and with coverage-guided inputs every night.
//! - [`temp`]: folders of a test's own for the files it writes, removed when the test is done.
//! - [`transformed`]: designs mirrored, turned, moved, drawn the other way round, from another point or with
//!   points added, which must sew the same stitches changed the same way.
//!
//! Status: grows with roadmap milestones M1–M5. Design: `docs/src/design/conformance.md`.
#![forbid(unsafe_code)]
// Test support may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod degenerate;
pub mod designs;
pub mod drawings;
pub mod equivalence;
pub mod fabric;
pub mod fonts;
pub mod fuzz;
pub mod inkstitch;
pub mod metrics;
pub mod pictures;
pub mod plans;
pub mod reach;
pub mod satins;
pub mod stitches;
pub mod strategies;
pub mod strokes;
pub mod temp;
pub mod transformed;
