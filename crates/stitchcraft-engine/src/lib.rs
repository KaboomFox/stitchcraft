//! The StitchCraft engine (layer L2): from a host-independent design to a checked stitch plan.
//!
//! Pipeline: automatic digitizing → normalize → validate → generate (per element) → assemble → finalize →
//! check. Generators are pure, deterministic and budgeted; the engine never sees a host document or a file.
//!
//! [`plan`] is the entry point every host calls. It holds the engine's input model ([`design`]); the
//! pipeline stages: `applique`, which makes a border that holds a piece of fabric into the lines that place it and the border, [`auto`], which chooses the stitches of the shapes without settings, [`normalize`],
//! [`generate`], which sends each element to its generator in
//! [`generators`], [`assemble`], with the [`locks`] it sews, and [`finalize`], which fits the plan to the
//! machine and checks it, and `check`, which checks the plan that is returned once nothing takes stitches out
//! of it; the machine-checkpoint [`testsheets`], drawn in code; and the parameter
//! [`registry`] with the settings every stitch type shares ([`common`]). [`route`] joins satin columns into one
//! route, as a host's routing tools and lettering ask, and [`satin_tools`] cut a column in pieces or make the line along its middle. `underlays_first` finds the runs of elements that sew
//! their underlays before their top stitches, which `plan` sews as 2 layers each. Finalize and the generators that
//! join pieces of their own leave out stitches shorter than the shortest by one rule, `thin`. `stops` puts a stop
//! before the longest jump threads for a machine that cuts no jump. Design:
//! `docs/src/design/engine-pipeline.md`.
#![forbid(unsafe_code)]

/// Records that the planning rule `$id` was applied, for the list of what the conformance suite has to run
/// (`stitchcraft_core::reach`, with the test-only feature `reach`). It is nothing in any other build.
macro_rules! reach {
    ($id:literal) => {
        #[cfg(all(feature = "reach", not(target_arch = "wasm32")))]
        stitchcraft_core::reach::rule($id);
    };
}

mod applique;
pub mod assemble;
pub mod auto;
pub mod baste;
mod check;
pub mod common;
pub mod design;
pub mod finalize;
pub mod generate;
pub mod generators;
mod laid;
pub mod locks;
mod loose;
mod moves;
pub mod names;
pub mod normalize;
pub mod patch;
mod pipeline;
pub mod registry;
pub mod route;
pub mod satin_tools;
mod stops;
pub mod testsheets;
mod thin;
mod underlays_first;

pub use auto::{Stopped, StoppedArea};
pub use laid::Laid;
pub use pipeline::{InTurn, MOST_CHANGES, PlanOutcome, Two, plan, plan_tidy, plan_within};
