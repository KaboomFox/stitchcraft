//! Stitch plans, machine profiles and thread palettes (layer L1).
//!
//! A stitch plan is the ordered list of stitches, jumps, trims and stops for a design, in colour blocks.
//! The engine produces plans; machine formats encode and decode them; the invariant checker in this
//! crate validates every plan before it is written.
//!
//! - [`plan`]: the plan types; [`builder`]: building one with the needle tracked.
//! - [`invariants`]: the L0 rules every plan must satisfy (`REQ-PLAN-…`).
//! - [`needs`]: about how long a plan sews, and how much of each thread it takes.
//! - [`profile`] and [`profiles`]: machine facts, and the built-in profiles.
//! - [`palette`] and [`thread`]: thread colours and nearest-colour matching.
//! - [`thread_state`]: the machine's state as it reads a plan, the one model the checks share.
//!
//! Design: `docs/src/design/data-model.md`.
#![forbid(unsafe_code)]

/// Records that the planning rule `$id` was applied, for the list of what the conformance suite has to run
/// (`stitchcraft_core::reach`, with the test-only feature `reach`). It is nothing in any other build.
macro_rules! reach {
    ($id:literal) => {
        #[cfg(all(feature = "reach", not(target_arch = "wasm32")))]
        stitchcraft_core::reach::rule($id);
    };
}

pub mod builder;
pub mod invariants;
pub mod needs;
pub mod palette;
pub mod plan;
pub mod profile;
pub mod profiles;
pub mod thickness;
pub mod thread;
pub mod thread_state;

pub use builder::{PlanBuilder, PlanError};
pub use invariants::Violation;
pub use plan::{ColorBlock, ColorEntry, ElementRef, PlanStats, Provenance, Role, SewnStitch, Stitch, StitchKind, StitchPlan};
pub use profile::{FormatId, MachineProfile, PaletteId, TrimSupport};
pub use thread::{Rgb, Thread};
pub use thread_state::{Entered, ThreadState};
