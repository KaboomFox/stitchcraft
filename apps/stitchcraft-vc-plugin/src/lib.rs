//! StitchCraft plug-ins for VectorCraft's WebAssembly plug-in ABI v1.
//!
//! One `.wasm` module for each stitch family, so that each dialog holds only its family's parameters and
//! stays within VectorCraft's 64 (`docs/src/design/vectorcraft-integration.md`), one for the Auto effect,
//! which chooses the stitches by width (M13.7), one for each machine format, an exporter (VectorCraft
//! 0.14), and one for each filter: Design Settings (VectorCraft 0.16), Stroke to Satin, a heavy filter
//! (VectorCraft 0.17), Test Sheet, Auto-Route Satin Columns and Auto-Route Running Stitch, heavy filters, and
//! Tartan (VectorCraft 0.15).
//! Which plug-in a module is is chosen when it is built, by a feature: `stroke`, `satin`, `fill` or `auto`
//! for a live effect, `pes`, `dst`, `jef`, `exp` or `vp3` for an exporter, and `settings`, `stroke-to-satin`, `testsheet`,
//! `route-satins`, `route-runs`, `patch-border`, `satin-tools` or `tartan` for a filter, and `lettering` for the effect that keeps a text
//! object's embroidery font, `open` for the importer of machine files, and `playback` for the page that plays a design ([`MODULE`]). Without one it is the M0.6 *hello* effect,
//! which the contract tests measure the host's costs with. Everything a module does is ordinary code,
//! built into every module and tested natively, whichever it is.
//!
//! Layout:
//! - [`manifest`]: plug-in ids and manifests, made from the parameter registry and checked with
//!   VectorCraft's rules;
//! - [`dialog`]: how VectorCraft's dialogs show each parameter, labelled, in sections and only when it
//!   applies, from the registry;
//! - [`effect`]: what each live effect does with VectorCraft's JSON: safe Rust, tested natively;
//! - [`export`]: what each exporter does: the document sewn into a machine file as `stitch export` sews it;
//! - [`settings`]: what the Design Settings filter does: the document's settings and machine kept with it;
//! - [`stroke_to_satin`]: what the Stroke to Satin filter does: each selected line made into a satin column
//!   drawn with its rails and rungs;
//! - [`testsheet`]: what the Test Sheet filter does: a test sheet drawn into the document;
//! - [`route_satins`]: what the Auto-Route Satin Columns filter does: the selected columns, and the strokes
//!   among them, replaced with one route;
//! - [`route_runs`]: what the Auto-Route Running Stitch filter does: the selected running stitches replaced
//!   with one route;
//! - [`satin_tools`]: what the Satin Tools filter does: satin columns cut, made of filled shapes and made into lines;
//! - [`tartan`]: what the Tartan filter does: the selected paths' tartan fills given the sett of a code;
//! - [`lettering`]: the Lettering effect, whose record on a text object names the embroidery font it sews in;
//! - [`open`]: what the Embroidery Files importer does: a machine file's stitches as lines that sew as they are;
//! - [`fonts`]: the embroidery fonts built into the exporters, which sew those texts;
//! - `abi`: the exported functions VectorCraft calls. It is the single place in StitchCraft allowed to use
//!   `unsafe`, because the ABI passes raw pointers into linear memory. This crate therefore does not carry
//!   `#![forbid(unsafe_code)]`; the workspace denies `unsafe` and only `abi.rs` opts out, which
//!   `cargo xtask unsafe-audit` verifies. The shim compiles on every target so clippy and the compiler check
//!   it everywhere, but it is only meaningful inside VectorCraft's wasm32 sandbox.

pub mod dialog;
pub mod effect;
pub mod export;
pub mod fonts;
pub mod lettering;
pub mod letters;
pub mod machine;
pub mod manifest;
#[cfg(any(test, all(target_arch = "wasm32", feature = "letters")))]
mod memory;
pub mod open;
pub mod patch_border;
pub mod preview;
pub mod route_runs;
pub mod route_satins;
pub mod satin_tools;
pub mod settings;
pub mod stroke_to_satin;
pub mod tartan;
pub mod testsheet;

#[cfg(test)]
mod testing;

mod abi;

use stitchcraft_params::Family;
use stitchcraft_plan::FormatId;
use stitchcraft_vectorcraft::AUTO;
use stitchcraft_vectorcraft::settings::SETTINGS_FILTER;

/// What a module is: a stitch family's live effect, a machine format's exporter, a filter, or *hello*.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Module {
    /// The M0.6 *hello* effect, which returns the object's geometry unchanged.
    Hello,
    /// The live effect that sews an object as the family.
    Family(Family),
    /// The Auto effect, which makes the object, or each path inside the group, automatic, and previews the
    /// stitches automatic digitizing chooses (`REQ-VC-016`).
    Auto,
    /// The exporter that writes the document in the format, as `stitch export` writes it.
    Exporter(FormatId),
    /// The Design Settings filter, which keeps a document's design settings and machine with it.
    Settings,
    /// The Stroke to Satin filter, a heavy one, which makes each selected line into a satin column drawn with
    /// its rails and rungs.
    StrokeToSatin,
    /// The Test Sheet filter, which draws a test sheet into the document.
    TestSheet,
    /// The Auto-Route Satin Columns filter, a heavy one, which replaces the selected satin columns, and the
    /// strokes among them, with one route.
    RouteSatins,
    /// The Auto-Route Running Stitch filter, a heavy one, which replaces the selected running stitches with one
    /// route.
    RouteRuns,
    /// The Patch Border filter ([`patch_border`]).
    PatchBorder,
    /// The Satin Tools filter ([`satin_tools`]).
    SatinTools,
    /// The Tartan filter, which sets the sett of the selected paths' tartan fills from a code of its stripes.
    Tartan,
    /// The Embroidery Files importer, which opens a machine file as lines that sew as the file has them (`REQ-VC-043`).
    Open,
    /// The exporter that writes the page which plays the design stitch by stitch (`REQ-VC-045`).
    Playback,
    /// The Lettering effect, which keeps the embroidery font a text object sews in, and how its text is set
    /// (`REQ-VC-027`).
    Lettering,
    /// The Letters generator, which draws words in an embroidery font as they sew ([`letters`]).
    Letters,
}

/// What this build of the module is, by its features: the first of `fill`, `satin`, `stroke`, `auto`, `pes`,
/// `dst`, `jef`, `exp`, `vp3`, `settings`, `stroke-to-satin`, `testsheet`, `route-satins`, `route-runs`, `patch-border`, `satin-tools`, `tartan`, `lettering`,
/// `letters`, `open` and `playback`, or *hello* without any.
pub const MODULE: Module = if cfg!(feature = "fill") {
    Module::Family(Family::Fill)
} else if cfg!(feature = "satin") {
    Module::Family(Family::Satin)
} else if cfg!(feature = "stroke") {
    Module::Family(Family::Stroke)
} else if cfg!(feature = "auto") {
    Module::Auto
} else if cfg!(feature = "pes") {
    Module::Exporter(FormatId::PesV1)
} else if cfg!(feature = "dst") {
    Module::Exporter(FormatId::Dst)
} else if cfg!(feature = "jef") {
    Module::Exporter(FormatId::Jef)
} else if cfg!(feature = "exp") {
    Module::Exporter(FormatId::Exp)
} else if cfg!(feature = "vp3") {
    Module::Exporter(FormatId::Vp3)
} else if cfg!(feature = "settings") {
    Module::Settings
} else if cfg!(feature = "stroke-to-satin") {
    Module::StrokeToSatin
} else if cfg!(feature = "testsheet") {
    Module::TestSheet
} else if cfg!(feature = "route-satins") {
    Module::RouteSatins
} else if cfg!(feature = "route-runs") {
    Module::RouteRuns
} else if cfg!(feature = "patch-border") {
    Module::PatchBorder
} else if cfg!(feature = "satin-tools") {
    Module::SatinTools
} else if cfg!(feature = "tartan") {
    Module::Tartan
} else if cfg!(feature = "lettering") {
    Module::Lettering
} else if cfg!(feature = "letters") {
    Module::Letters
} else if cfg!(feature = "open") {
    Module::Open
} else if cfg!(feature = "playback") {
    Module::Playback
} else {
    Module::Hello
};

impl Module {
    /// Every module: *hello*, the live effect of each stitch family, the Auto effect, the exporter of each
    /// machine format, and the filters.
    pub fn all() -> Vec<Module> {
        let families = Family::ALL.iter().map(|family| Module::Family(*family));
        let exporters = FormatId::ALL.iter().map(|format| Module::Exporter(*format));
        let filters = [
            Module::Settings,
            Module::StrokeToSatin,
            Module::TestSheet,
            Module::RouteSatins,
            Module::RouteRuns,
            Module::PatchBorder,
            Module::SatinTools,
            Module::Tartan,
        ];
        std::iter::once(Module::Hello)
            .chain(families)
            .chain([Module::Auto])
            .chain(exporters)
            .chain(filters)
            .chain([Module::Lettering, Module::Letters, Module::Open, Module::Playback])
            .collect()
    }

    /// The module's name, which is also the feature that builds it ([`MODULE`]): `hello`, the family's id,
    /// `auto`, the format's extension or the filter's.
    pub fn name(self) -> &'static str {
        match self {
            Module::Hello => "hello",
            Module::Family(family) => family.id(),
            Module::Auto => AUTO,
            Module::Exporter(format) => format.extension(),
            Module::Settings => SETTINGS_FILTER,
            Module::StrokeToSatin => stroke_to_satin::STROKE_TO_SATIN,
            Module::TestSheet => testsheet::TESTSHEET,
            Module::RouteSatins => route_satins::ROUTE_SATINS,
            Module::RouteRuns => route_runs::ROUTE_RUNS,
            Module::PatchBorder => patch_border::PATCH_BORDER,
            Module::SatinTools => satin_tools::SATIN_TOOLS,
            Module::Tartan => tartan::TARTAN,
            Module::Lettering => stitchcraft_vectorcraft::lettering::LETTERING,
            Module::Letters => letters::LETTERS,
            Module::Open => open::OPEN,
            Module::Playback => export::PLAYBACK,
        }
    }

    /// The module's manifest.
    pub fn manifest(self) -> manifest::Manifest {
        match self {
            Module::Hello => manifest::hello(),
            Module::Family(family) => manifest::family(family),
            Module::Auto => manifest::auto(),
            Module::Exporter(format) => manifest::exporter(format),
            Module::Settings => manifest::settings(),
            Module::StrokeToSatin => manifest::stroke_to_satin(),
            Module::TestSheet => manifest::testsheet(),
            Module::RouteSatins => manifest::route_satins(),
            Module::RouteRuns => manifest::route_runs(),
            Module::PatchBorder => manifest::patch_border(),
            Module::SatinTools => manifest::satin_tools(),
            Module::Tartan => manifest::tartan(),
            Module::Lettering => manifest::lettering(),
            Module::Letters => manifest::letters(),
            Module::Open => manifest::open(),
            Module::Playback => manifest::playback(),
        }
    }

    /// The module's run on `input` with `params` (the parameters JSON), as `vc_run` gives them: the JSON
    /// it returns. A live effect's input is its object, a filter's the selected objects, an exporter's
    /// the whole document, and an importer's the file's bytes.
    pub fn run(self, input: &[u8], params: &[u8]) -> Result<Vec<u8>, effect::RunError> {
        match self {
            Module::Hello => effect::hello(input, params),
            Module::Family(family) => effect::sew(family, input, params),
            Module::Auto => effect::auto(input, params),
            Module::Exporter(format) => export::export(format, input, params),
            Module::Settings => settings::run(input, params),
            Module::StrokeToSatin => stroke_to_satin::run(input, params),
            Module::TestSheet => testsheet::run(input, params),
            Module::RouteSatins => route_satins::run(input, params),
            Module::RouteRuns => route_runs::run(input, params),
            Module::PatchBorder => patch_border::run(input, params),
            Module::SatinTools => satin_tools::run(input, params),
            Module::Tartan => tartan::run(input, params),
            Module::Lettering => lettering::run(input, params),
            Module::Letters => letters::run(input, params),
            Module::Open => open::run(input),
            Module::Playback => export::play(input, params),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    #[cfg(not(any(
        feature = "stroke",
        feature = "satin",
        feature = "fill",
        feature = "auto",
        feature = "pes",
        feature = "dst",
        feature = "jef",
        feature = "exp",
        feature = "vp3",
        feature = "settings",
        feature = "stroke-to-satin",
        feature = "testsheet",
        feature = "route-satins",
        feature = "route-runs",
        feature = "patch-border",
        feature = "satin-tools",
        feature = "tartan",
        feature = "lettering",
        feature = "letters",
        feature = "open",
        feature = "playback"
    )))]
    fn without_a_feature_the_module_is_hello() {
        assert_eq!(MODULE, Module::Hello);
    }

    /// The install page's table names each module's file but *hello*'s, and the name VectorCraft shows (a docs review found
    /// Lettering missing from it). `cargo xtask download` builds them all by the registry, and the page says how many.
    #[test]
    fn the_install_page_names_every_module() {
        let page = include_str!("../../../docs/src/user/install.md");
        let modules = || Module::all().into_iter().filter(|module| *module != Module::Hello);
        let said = format!("builds the {} modules", modules().count());
        assert!(page.contains(&said), "the page doesn't say that one command {said}");
        for module in modules() {
            let file = format!("`stitchcraft-{}.wasm`", module.name());
            let row = page.lines().find(|line| line.starts_with('|') && line.contains(&file));
            assert!(row.is_some(), "no table row names {file}");
            let name = module.manifest().name;
            let short = name.strip_prefix("StitchCraft ").unwrap_or(name);
            let short = short.split(" (").next().unwrap_or(short);
            assert!(row.is_some_and(|row| row.contains(short)), "the row of {file} doesn't name {name}");
        }
    }

    #[test]
    fn each_module_serves_its_manifest_and_its_effect() {
        assert_eq!(Module::Hello.manifest(), manifest::hello());
        assert_eq!(Module::Family(Family::Satin).manifest(), manifest::family(Family::Satin));
        let square = json!({"subpaths": [{"closed": true, "anchors": [{"p": [0, 0]}, {"p": [20, 0]}, {"p": [20, 20]}, {"p": [0, 20]}]}]});
        let input =
            serde_json::to_vec(&json!({"objects": [{"type": "path", "path": square, "fillRule": "nonzero", "bounds": [0, 0, 20, 20]}]})).unwrap();
        let read = |out: Result<Vec<u8>, effect::RunError>| serde_json::from_slice::<Value>(&out.unwrap()).unwrap();
        assert_eq!(read(Module::Hello.run(&input, b"{}")), json!({"objects": [{"path": square}]}));
        let stitches = read(Module::Family(Family::Stroke).run(&input, b"{}"));
        assert!(stitches["objects"][0]["path"]["subpaths"][0]["anchors"].as_array().is_some_and(|anchors| anchors.len() > 4), "{stitches}");
        // The Auto effect previews a painted object's stitches.
        assert_eq!(Module::Auto.manifest(), manifest::auto());
        let rows = read(Module::Auto.run(&testing::painted(&square, true, None), b"{}"));
        assert!(rows["objects"][0]["path"]["subpaths"].as_array().is_some_and(|ribbons| ribbons.len() > 4), "{rows}");
        assert_eq!(
            Module::all().into_iter().map(Module::name).collect::<Vec<_>>(),
            [
                "hello",
                "stroke",
                "satin",
                "fill",
                "auto",
                "pes",
                "dst",
                "jef",
                "exp",
                "vp3",
                "settings",
                "stroke-to-satin",
                "testsheet",
                "route-satins",
                "route-runs",
                "patch-border",
                "satin-tools",
                "tartan",
                "lettering",
                "letters",
                "open",
                "playback"
            ]
        );
        // A filter is given the selection: Auto-Route Satin Columns refuses an empty one.
        assert_eq!(Module::RouteSatins.manifest(), manifest::route_satins());
        let refused = read(Module::RouteSatins.run(br#"{"objects": []}"#, br#"{"_context": {}}"#));
        assert!(refused["error"].as_str().is_some_and(|error| error.starts_with("error SC-E0820")), "{refused}");
        assert_eq!(Module::RouteRuns.manifest(), manifest::route_runs());
        let refused = read(Module::RouteRuns.run(br#"{"objects": []}"#, br#"{"_context": {}}"#));
        assert!(refused["error"].as_str().is_some_and(|error| error.starts_with("error SC-E0820")), "{refused}");
        assert_eq!(Module::Tartan.manifest(), manifest::tartan());
        let refused = read(Module::Tartan.run(br#"{"objects": []}"#, br#"{"_context": {}}"#));
        assert!(refused["error"].as_str().is_some_and(|error| error.starts_with("error SC-E0821")), "{refused}");
        // An exporter is given a whole document, and returns a machine file.
        for format in FormatId::ALL {
            assert_eq!(Module::Exporter(*format).manifest(), manifest::exporter(*format));
            let exported = read(Module::Exporter(*format).run(testing::PATCH, b"{}"));
            assert!(exported["dataBase64"].as_str().is_some_and(|data| data.len() > 1_000), "{format:?}: {exported}");
        }
    }
}
