//! The StitchCraft engine (layer L2): from a host-independent design to a checked stitch plan.
//!
//! Pipeline: automatic digitizing → normalize → validate → generate (per element) → assemble → finalize →
//! check. Generators are pure, deterministic and budgeted; the engine never sees a host document or a file.
//!
//! [`plan`] is the entry point every host calls. It holds the engine's input model ([`design`]); the
//! pipeline stages: [`auto`], which chooses the stitches of the shapes without settings, [`normalize`],
//! [`generate`], which sends each element to its generator in
//! [`generators`], [`assemble`], with the [`locks`] it sews, and [`finalize`], which fits the plan to the
//! machine and checks it, and `check`, which checks the plan that is returned once nothing takes stitches out
//! of it; the machine-checkpoint [`testsheets`], drawn in code; and the parameter
//! [`registry`] with the settings every stitch type shares ([`common`]). [`route`] joins satin columns into one
//! route, as a host's routing tools and lettering ask. `underlays_first` finds the runs of elements that sew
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

pub mod assemble;
pub mod auto;
mod check;
pub mod common;
pub mod design;
pub mod finalize;
pub mod generate;
pub mod generators;
pub mod locks;
mod moves;
pub mod names;
pub mod normalize;
mod pipeline;
pub mod registry;
pub mod route;
mod stops;
/// Experiment M13.132: the number after `word` in `SC_X_OVER`, in tenths of a millimetre, as millimetres.
pub(crate) fn xnumber(word: &str) -> Option<f64> {
    let on = std::env::var("SC_X_OVER").ok()?;
    on.split(',').find_map(|other| other.strip_prefix(word)?.parse::<f64>().ok()).map(|tenths| tenths / 10.0)
}

/// Experiment M13.132: whether `SC_X_OVER` holds `word`.
pub(crate) fn xover(word: &str) -> bool {
    static ON: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let on = ON.get_or_init(|| std::env::var("SC_X_OVER").unwrap_or_default().split(',').map(str::to_owned).collect());
    on.iter().any(|other| other == word)
}
pub mod testsheets;
mod thin;
mod underlays_first;

pub use auto::{Stopped, StoppedArea};
pub use pipeline::{MOST_CHANGES, PlanOutcome, plan, plan_within};
