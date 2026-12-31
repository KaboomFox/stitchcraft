//! VectorCraft adapter (layer L3): `.vectorcraft` documents to the engine's design model.
//!
//! Hosts translate their documents into a [`Design`](stitchcraft_engine::design::Design), so the engine
//! never sees VectorCraft's (`docs/src/design/architecture.md` › Hosts, ports and adapters). This crate is
//! the translation for VectorCraft: [`read`] turns a `.vectorcraft` file into a design and the warnings
//! about what it left out or simplified, as `stitchcraft-svg` does for SVG files. For the plug-in, it
//! translates what VectorCraft's plug-in ABI passes a live effect and what the effect gives back
//! ([`read_effect`], [`effect_output`], [`effect_error`]; roadmap steps M6.2 and M6.3), the Auto effect's
//! too ([`read_auto_effect`], M13.7), and what it passes a filter and the objects a filter gives back
//! ([`filter`], M6.12).
//!
//! What it reads (roadmap step M6.1, `docs/src/design/vectorcraft-integration.md`): formats 1 to 4,
//! plain or compressed, with or without the data format 4 keeps after its JSON; layers, groups, paths
//! and compound paths in paint order; visibility; fills and strokes with their colours, and a stroke's
//! width and join; and StitchCraft's live effects, whose records say how an object sews, or, the Auto
//! effect's (M13.7), that StitchCraft chooses its stitches. From M6.5 it reads Ink/Stitch's commands in
//! names: `stitch:ignore`, and `stitch:start` and `stitch:end`, which from M8.4 give the shapes grouped
//! with them their start and end positions (`REQ-VC-009`). From M8.7 a clip group's clipping object cuts
//! what the group holds, as VectorCraft clips it (`REQ-VC-017`).
//! [`read_part`] is the part of a file it reads, which a bug-report bundle keeps.
//!
//! Its invariants:
//!
//! - **It reads VectorCraft's format, not its code.** The format as VectorCraft documents it and saves it
//!   is the contract; no VectorCraft crate is linked.
//! - **It never fails on content it can skip.** Kinds of objects, paints and colours it doesn't read,
//!   numbers that aren't numbers and objects far away are left out with a warning (`SC-W0807`,
//!   `SC-W0808`); only a file that is not a VectorCraft document, or is too large, is refused (`SC-E0806`).
//! - **Nothing is dropped silently.** What it leaves out or simplifies is a warning or a note
//!   (`SC-I0809`, and `SC-I0811` for what a name leaves out), unless VectorCraft does not draw it either.
//! - **Positions are exact**, points times 25.4/72, and the same on every platform.
//! - **Work is bounded** by [`MAX_BYTES`] of JSON and the budget.
#![forbid(unsafe_code)]

/// Records that the planning rule `$id` was applied, for the list of what the conformance suite has to run
/// (`stitchcraft_core::reach`, with the test-only feature `reach`). It is nothing in any other build.
macro_rules! reach {
    ($id:literal) => {
        #[cfg(all(feature = "reach", not(target_arch = "wasm32")))]
        stitchcraft_core::reach::rule($id);
    };
}

mod color;
mod container;
mod data;
mod document;
mod effect;
pub mod expanded;
pub mod filter;
mod geometry;
mod gradient;
pub mod lettering;
mod named;
mod recoloured;
pub mod settings;
mod values;
mod wire;
mod writer;

use stitchcraft_engine::generators::satin::UNDERLAY_BY_WIDTH;
use stitchcraft_engine::registry::PARAMETERS;
use stitchcraft_params::{Family, ParamSet, find_for};

pub use container::{MAX_BYTES, read_part};
pub use data::base64;
pub use document::{RouteMarker, VectorCraft, machine, read, read_in, read_with, route_marker};
pub use effect::{
    AutoEffect, Effect, LINE_SIDES, RIBBON_MM, SIDES_PER_UNIT, effect_drawn, effect_error, effect_lines, effect_output, effect_ribbons, effect_solid,
    read_auto_effect, read_effect,
};
pub use named::named;
pub use recoloured::recoloured;
pub use values::text as param_text;

/// The namespace of StitchCraft's VectorCraft plug-ins. A live effect's id is `plugin.`, this, a dot and
/// its stitch family's id (`plugin.dev.stitchcraft.fill`), or [`AUTO`], which is how a document records the
/// effect.
pub const PLUGIN_NAMESPACE: &str = "dev.stitchcraft";

/// The name of StitchCraft's Auto effect (`plugin.dev.stitchcraft.auto`), which makes the object it is
/// applied to, and each path inside the group or the layer, an automatic element, its parameters the
/// settings of the rules (`REQ-VC-016`).
pub const AUTO: &str = "auto";

/// Whether a host digitizes a VectorCraft document automatically when the person doesn't say: the shapes no
/// StitchCraft effect reaches are then read as with `--auto` (`REQ-AUTO-163`). A document is drawn to be
/// embroidered, so they are. `stitch plan --no-auto` and the exporters' Digitize automatically option, off,
/// sew them as drawn. The command line, the exporters, the compatibility gate and the docs pictures read this
/// constant, and `Reading::default()` stays plain.
pub const AUTO_BY_DEFAULT: bool = true;

/// What VectorCraft puts before an installed plug-in's id to name its live effect (`effect.list` in its
/// engine's `cmd/effectcmd.rs`).
const EFFECT: &str = "plugin.";

/// The id of the plug-in `name`, *hello* or a stitch family's module: `dev.stitchcraft.fill`.
pub fn plugin_id(name: &str) -> String {
    format!("{PLUGIN_NAMESPACE}.{name}")
}

/// The id of the plug-in `name`'s live effect, by which a document records it: `plugin.dev.stitchcraft.fill`.
pub fn effect_id(name: &str) -> String {
    format!("{EFFECT}{}", plugin_id(name))
}

/// The plug-in name in the live effect id `id`: a stitch family's id, [`AUTO`], or another from a newer
/// version; `None` when the effect isn't StitchCraft's.
pub fn effect_name(id: &str) -> Option<&str> {
    id.strip_prefix(EFFECT)?.strip_prefix(PLUGIN_NAMESPACE)?.strip_prefix('.')
}

/// The toggles that a new effect in VectorCraft starts with on, and that are off where a design doesn't set them: a satin's
/// [`UNDERLAY_BY_WIDTH`], which a person would have to know of. VectorCraft gives a record the effect's own starting value of each
/// parameter it lacks, so a record that StitchCraft writes for an element that doesn't set one says that it is off.
pub const STARTS_ON: [&str; 1] = [UNDERLAY_BY_WIDTH];

/// The toggles of [`STARTS_ON`] that `family`'s effect has and `params`, an element's settings, don't set.
pub fn left_off(family: Family, params: &ParamSet) -> impl Iterator<Item = &'static str> {
    STARTS_ON.into_iter().filter(move |key| find_for(PARAMETERS, key, family).is_some() && params.get(key).is_none())
}

/// The parameter of StitchCraft's live effects that picks what their previews show. It is the plug-in's,
/// not the stitches': a record keeps it, the reader leaves it out of an element's settings, and a live
/// effect is given it beside its element ([`Effect::preview_level`]).
pub const PREVIEW_LEVEL: &str = "preview_level";

/// The newest `.vectorcraft` format version the adapter reads; a newer file is read best-effort
/// (`SC-W0803`). Format 5, VectorCraft 0.27.0's, has live stars: a star's path is written beside what it was
/// drawn from, as every live shape's is, and the path is what sews.
pub const FORMAT: u64 = 5;

/// The file name extensions of VectorCraft's documents: its own, `drawcraft` from before VectorCraft was
/// renamed, which it still opens (`EXTENSION` and `LEGACY_EXTENSION` in its `crates/format`), and
/// `vctemplate`, a template, which it saves in the same format (its format table, `crates/engine/src/cmd/
/// fileio`).
pub const EXTENSIONS: &[&str] = &["vectorcraft", "drawcraft", "vctemplate"];

#[cfg(test)]
mod tests {
    use stitchcraft_params::Family;

    use super::*;

    #[test]
    fn a_toggle_that_starts_on_is_named_for_a_satin_that_does_not_set_it() {
        let mut set = ParamSet::new();
        let off = |family, set: &ParamSet| left_off(family, set).collect::<Vec<_>>();
        assert_eq!((off(Family::Satin, &set), off(Family::Fill, &set)), (vec![UNDERLAY_BY_WIDTH], vec![]));
        set.set(UNDERLAY_BY_WIDTH, "true");
        assert_eq!(off(Family::Satin, &set), Vec::<&str>::new());
    }

    #[test]
    fn an_effect_s_id_names_its_plug_in() {
        assert_eq!(plugin_id("hello"), "dev.stitchcraft.hello");
        assert_eq!(effect_id("fill"), "plugin.dev.stitchcraft.fill");
        for name in Family::ALL.iter().map(|family| family.id()).chain([AUTO]) {
            assert_eq!(effect_name(&effect_id(name)), Some(name));
        }
        // Another plug-in's effect, one of VectorCraft's own, and a plug-in's id that isn't an effect's.
        for other in ["plugin.dev.stitchcraftx.fill", "plugin.dev.stitchcraft", "stylize.dropShadow", "dev.stitchcraft.fill"] {
            assert_eq!(effect_name(other), None, "{other}");
        }
    }
}
