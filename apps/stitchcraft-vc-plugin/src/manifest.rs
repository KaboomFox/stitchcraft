//! Plug-in identities and manifests.
//!
//! VectorCraft reads a JSON manifest from every module (`docs/plugins.md` in VectorCraft) and builds the
//! plug-in's dialog from its parameters. A family's manifest is made from the parameter registry
//! (`stitchcraft_engine::registry::PARAMETERS`), and every dialog follows it. A key declared for several
//! families is in each family's manifest as that family declares it. The manifests are checked with
//! VectorCraft's rules, so one VectorCraft would refuse fails these tests instead of a user's install
//! (`REQ-VC-002`).
//!
//! **What a manifest can hold.** VectorCraft's parameters are numbers, whole numbers, toggles and choices,
//! and from 0.14 texts.
//! Each always has a value: a record VectorCraft stores holds every declared parameter, at its default
//! when the user left it, and keys the manifest doesn't declare are dropped. So a parameter is declared
//! when one such value means what the parameter means:
//!
//! - a length, angle, percentage or number as a number in its range, and a count as a whole number;
//! - a list or a pair whose default is one value as that value, which stands for the whole list or for
//!   both sides, as one value does in Ink/Stitch;
//! - an optional length that 0 leaves unset as a number from 0, 0 being unset, as in Ink/Stitch;
//! - a tartan's sett as text ([`TEXTS`]), which StitchCraft Tartan writes (M10.7), and the inset of a satin column's zigzag underlay, which StitchCraft
//!   Letters writes (M17.10). VectorCraft 0.12 and 0.13 refuse a manifest with a text, so the fill and satin effects install from 0.14.
//!
//! The rest keep their defaults in VectorCraft: the other texts, seeds, and settings left empty to take
//! another's value. A choice leaves out the options whose stitches a text spells out, such as the custom
//! locks, since the dialog doesn't hold that text, and the methods StitchCraft sews as another: Ink/Stitch's
//! legacy fill, sewn as a tatami fill (`REQ-FILL-005`). `satin_column` is set by the effect itself, by which
//! family it is ([`SATIN_COLUMN`]). `turn_stitches`, StitchCraft's own switch that automatic digitizing sets on
//! its fills, and `digitized_as`, which Expand sets on each part, are declared like the rest
//! (`REQ-VC-035`): VectorCraft admits a filter's new effect record only with the parameters its manifest
//! takes, and an expanded part carries both.
//!
//! **What starts on.** A parameter starts at the registry's default, but for the toggles of [`STARTS_ON`]: a new satin column has the
//! underlay of its width (`REQ-VC-044`). A design file that doesn't set them sews without them, as Ink/Stitch sews it.
//!
//! **How many.** VectorCraft 0.12 and 0.13 take 64 parameters. From 0.14 a manifest holds up to 256, at most
//! 64 of them outside groups, and every setting here is in its registry group. So a manifest of more than 64
//! is one that installs from 0.14 anyway, as the fill's does for its text: from M10.10 its dialog holds 65,
//! the guided fill's strategy among them ([`limits::MAX_PARAMS_BEFORE_0_14`]).
//!
//! **Order.** The dialog lists parameters in the manifest's order, which is the registry's within each
//! group. The group with the family's method comes first, then the groups only the family uses, then
//! those it shares with other families, and last the settings every element shares (`CommonParams`),
//! where Ink/Stitch's dialogs list them too. A fill's dialog opens with `fill` and `fill_method`, as
//! Ink/Stitch's does.
//!
//! **The preview.** Last comes `preview_level` ([`PREVIEW_LEVEL`]), which is the plug-in's and no
//! stitch's: how much of the stitches the live effect shows ([`crate::preview::Level`]).
//!
//! **The Auto effect** (`REQ-VC-016`). Its manifest declares the settings of automatic digitizing's rules,
//! the registry's automatic groups, which no stitch type has, in their order, and then `preview_level`
//! ([`auto`]). Their rows show always: the dialog has no method. The advanced settings, the rules' bounds,
//! the outline's switch and the 2 limits of the cover's check, are left out: with them the dialog was 903 px tall in a window of
//! 900, and a bound is set for a whole design, on the command line.
//!
//! **How the dialog shows them.** Each parameter comes with its label, unit, section, help and help page,
//! and the values of the parameters before it that show it, which VectorCraft reads from 0.14 and earlier
//! releases ignore ([`crate::dialog`], `REQ-VC-012`).
//!
//! **Exporters.** An exporter's manifest ([`exporter`]) lists its format's extension, and its dialog holds
//! the options of `stitch export` it takes ([`crate::export`]): `auto`, which digitizes the shapes without
//! settings, and the machine and its hoop ([`crate::machine`]).
//! VectorCraft refuses an exporter before 0.14, which is when its kind came.
//!
//! **The importer** ([`open`]) lists the extensions of the machine files it reads, has no dialog, and sets `place`, so that File › Place
//! reads them too. VectorCraft refuses it before 0.25, which is when its kind came.
//!
//! **Filters.** The Design Settings filter's dialog holds the design settings and the machine
//! ([`settings`]), the Test Sheet filter's the sheet to draw ([`testsheet`]), and the Tartan filter's a
//! sett's code and how the sett is laid ([`tartan`]). Stroke to Satin has no
//! dialog, and asks for a heavy budget, which only a filter may, from VectorCraft 0.17 ([`BudgetClass`],
//! [`stroke_to_satin`]). Releases before 0.17 ignore the key, and give it a light filter's budget.

use serde::de::{Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use stitchcraft_core::Mm;
use stitchcraft_engine::auto::ADVANCED;
use stitchcraft_engine::common::CommonParams;
use stitchcraft_engine::generate::sewn_as;
use stitchcraft_engine::generators::satin::SATIN_COLUMN;
use stitchcraft_engine::generators::tartan::SETT;
use stitchcraft_engine::registry::PARAMETERS;
use stitchcraft_params::{Empty, Family, Kind, ParamGroup, ParamSpec, StitchType, Value as Parsed, find_for};
use stitchcraft_plan::FormatId;
use stitchcraft_vectorcraft::AUTO;
use stitchcraft_vectorcraft::STARTS_ON;
use stitchcraft_vectorcraft::settings::SETTINGS_FILTER;
pub use stitchcraft_vectorcraft::{PREVIEW_LEVEL, plugin_id};

use crate::dialog::{self, Ui, visible_when};
use crate::export::PLAYBACK;
use crate::open::OPEN;
use crate::patch_border::PATCH_BORDER;
use crate::route_runs::ROUTE_RUNS;
use crate::route_satins::ROUTE_SATINS;
use crate::satin_tools::SATIN_TOOLS;
use crate::stroke_to_satin::STROKE_TO_SATIN;
use crate::tartan::TARTAN;
use crate::testsheet::TESTSHEET;
use crate::{Module, export, preview};

/// VectorCraft ABI v1 limits on manifests (VectorCraft `crates/plugins/src/manifest.rs`).
pub mod limits {
    /// Largest manifest, in bytes.
    pub const MAX_MANIFEST_BYTES: usize = 64 * 1024;
    /// Most parameters one plug-in may declare, from VectorCraft 0.14.
    pub const MAX_PARAMS: usize = 256;
    /// Most parameters one plug-in may declare in VectorCraft 0.12 and 0.13. A manifest of more must be one
    /// those releases refuse anyway: an exporter's, or one with a text.
    pub const MAX_PARAMS_BEFORE_0_14: usize = 64;
    /// Most parameters outside groups (from VectorCraft 0.14): a dialog of more is sorted into sections.
    pub const MAX_UNGROUPED: usize = 64;
    /// Longest id and name, in characters.
    pub const MAX_ID_CHARS: usize = 64;
    /// Longest version string, in bytes.
    pub const MAX_VERSION_BYTES: usize = 32;
    /// Longest description, in bytes.
    pub const MAX_DESCRIPTION_BYTES: usize = 1024;
    /// Longest author string, in bytes.
    pub const MAX_AUTHOR_BYTES: usize = 128;
    /// Most options of a choice, and the longest option, in bytes.
    pub const MAX_OPTIONS: usize = 64;
    /// Most file extensions an exporter lists (from VectorCraft 0.14).
    pub const MAX_EXTENSIONS: usize = 8;
    /// Longest file extension, in characters.
    pub const MAX_EXTENSION_CHARS: usize = 16;
    /// Most characters a text holds (from VectorCraft 0.14).
    pub const MAX_TEXT: usize = 4_096;
}

/// The settings the dialogs hold as text fields: a tartan's sett, which StitchCraft Tartan writes, and how far in a satin column's zigzag underlay
/// lies, which embroidery fonts set and which means another length when it is empty. The other texts keep their defaults in VectorCraft.
pub const TEXTS: [&str; 2] = [SETT, "zigzag_underlay_inset_mm"];
/// The most characters of a length, or of 2 for the sides of a satin column.
const MAX_PAIR_CHARS: usize = 32;

/// Who the plug-ins are by.
const AUTHOR: &str = "StitchCraft contributors";

/// A plug-in's manifest, as `vc_manifest` returns it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Manifest {
    /// `dev.stitchcraft.<name>`.
    pub id: String,
    /// The menu label.
    pub name: &'static str,
    /// The plug-in crate's version.
    pub version: &'static str,
    /// `effect`, `filter`, from VectorCraft 0.14 `exporter`, or from 0.25 `importer`.
    pub kind: &'static str,
    /// Who the plug-in is by.
    pub author: &'static str,
    /// What it does, for VectorCraft's plug-in list.
    pub description: &'static str,
    /// The parameters, in the dialog's order.
    #[serde(serialize_with = "in_order")]
    pub params: Vec<(&'static str, Param)>,
    /// An exporter's or an importer's file extensions, lower case and without the dot, the one an exporter's files get first. Only
    /// they list them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<&'static str>,
    /// Whether File › Place reads an importer's files too, as one group in the open document. Only an importer sets it.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    pub place: bool,
    /// How much one run may compute; a light run's, the default, is left out.
    #[serde(skip_serializing_if = "BudgetClass::is_light")]
    pub budget: BudgetClass,
}

/// How much one run of a plug-in may compute (`budget`, from VectorCraft 0.17): a light run's budget, or a
/// heavy one, 1 G instructions and 5 minutes, which only a filter may ask for, and VectorCraft gives once
/// the user allows it when installing the plug-in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BudgetClass {
    /// The usual budget.
    #[default]
    Light,
    /// A filter's larger budget, for heavy but legitimate work.
    Heavy,
}

impl BudgetClass {
    /// Whether it is the usual budget, which a manifest leaves out.
    fn is_light(&self) -> bool {
        *self == BudgetClass::Light
    }
}

/// One parameter as VectorCraft declares it: its kind of value, which every release reads, and how
/// dialogs show it, which releases before 0.14 ignore (`Param` in VectorCraft's `crates/plugins`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Param {
    /// Its kind of value, range and default.
    #[serde(flatten)]
    pub schema: Schema,
    /// How dialogs show it.
    #[serde(flatten)]
    pub ui: Ui,
}

/// A parameter's kind of value, range and default (`ParamSpec` in VectorCraft's `crates/plugins`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Schema {
    /// A number within `min..=max`.
    Number {
        /// Smallest accepted value.
        min: f64,
        /// Largest accepted value.
        max: f64,
        /// Its value when the user leaves it.
        default: f64,
    },
    /// A whole number within `min..=max`.
    Int {
        /// Smallest accepted value.
        min: i64,
        /// Largest accepted value.
        max: i64,
        /// Its value when the user leaves it.
        default: i64,
    },
    /// A checkbox.
    Bool {
        /// Its value when the user leaves it.
        default: bool,
    },
    /// One of `options`.
    Choice {
        /// The options' ids, as designs store them.
        options: Vec<&'static str>,
        /// Its value when the user leaves it.
        default: &'static str,
    },
    /// A text field, from VectorCraft 0.14.
    #[serde(rename = "string")]
    Text {
        /// Its value when the user leaves it.
        default: &'static str,
        /// The most characters it holds: VectorCraft cuts a longer text to as many.
        #[serde(rename = "maxLength")]
        max_length: usize,
    },
    /// A colour picked from a button, from VectorCraft 0.25. The plug-in is given a colour as paints hold one.
    Color {
        /// Its value when the user leaves it, as `#rrggbb`.
        default: &'static str,
    },
}

impl Schema {
    /// Its value when the user leaves it, as VectorCraft passes it: a number within its range, as
    /// VectorCraft clamps a default into it.
    pub fn default_value(&self) -> Value {
        match self {
            Schema::Number { min, max, default } => Value::from(default.clamp(*min, *max)),
            Schema::Int { min, max, default } => Value::from(*default.clamp(min, max)),
            Schema::Bool { default } => Value::Bool(*default),
            Schema::Choice { default, .. } => Value::from(*default),
            Schema::Text { default, .. } | Schema::Color { default } => Value::from(*default),
        }
    }
}

/// The manifest of the M0.6 *hello* live effect: returns the object's geometry unchanged.
pub fn hello() -> Manifest {
    Manifest {
        id: plugin_id("hello"),
        name: "StitchCraft Hello",
        version: env!("CARGO_PKG_VERSION"),
        kind: "effect",
        author: AUTHOR,
        description: "Returns the object's geometry unchanged. Proves the StitchCraft plug-in toolchain and VectorCraft's ABI v1 contract (roadmap step M0.6).",
        params: Vec::new(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Light,
    }
}

/// The manifest of the live effect that sews an object as `family`, with the parameters of the registry
/// that apply to it.
pub fn family(family: Family) -> Manifest {
    let (name, description) = match family {
        Family::Stroke => ("StitchCraft Stroke", "Sews the object along its path: running, bean, zigzag or manual stitch."),
        Family::Satin => (
            "StitchCraft Satin",
            "Sews the object as a satin column, an E-stitch, an S-stitch or a zigzag satin, as wide as its stroke or between its two rails.",
        ),
        Family::Fill => ("StitchCraft Fill", "Fills the object with rows of stitches, tatami fill."),
    };
    Manifest {
        id: plugin_id(family.id()),
        name,
        version: env!("CARGO_PKG_VERSION"),
        kind: "effect",
        author: AUTHOR,
        description,
        params: params(family).into_iter().chain([(PREVIEW_LEVEL, preview::param(family))]).collect(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Light,
    }
}

/// The manifest of StitchCraft's Auto effect (`REQ-VC-016`), which chooses the stitches of the object, or
/// of each path inside the group, by their width, with the settings of automatic digitizing's rules.
pub fn auto() -> Manifest {
    Manifest {
        id: plugin_id(AUTO),
        name: "StitchCraft Auto",
        version: env!("CARGO_PKG_VERSION"),
        kind: "effect",
        author: AUTHOR,
        description: "Chooses the stitches of the object by its width, as `stitch export --auto` does, with the settings of its rules: \
                      a fill is filled, or sewn as satin columns and running stitches where it is narrow, and a stroke is a running \
                      stitch, a satin column or a fill. On a group, it digitizes each path inside, and previews each on its own.",
        params: automatic(PARAMETERS).into_iter().chain([(PREVIEW_LEVEL, preview::auto_param())]).collect(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Light,
    }
}

/// The parameters of `registry` that the Auto effect's manifest declares: the settings of automatic
/// digitizing but for the advanced ones ([`ADVANCED`]), in the registry's order, each as the dialog shows it.
fn automatic(registry: &[&ParamGroup]) -> Vec<(&'static str, Param)> {
    shown(automatic_rows(registry))
}

/// The rows of [`automatic`], before how the dialog shows them.
fn automatic_rows<'r>(registry: &[&'r ParamGroup]) -> Vec<Row<'r>> {
    let mut rows: Vec<Row<'r>> = Vec::new();
    for group in registry.iter().copied().filter(|group| group.automatic()) {
        // The advanced settings are the rules' bounds, which a document or `stitch plan --set` sets.
        for spec in group.specs.iter().filter(|spec| spec.group != ADVANCED) {
            let Some(schema) = schema(spec, group.specs) else { continue };
            if let Some(visible_when) = visible_when(spec, None, |key| declared(&rows, key)) {
                rows.push(Row { spec: *spec, group, schema, visible_when });
            }
        }
    }
    rows
}

/// A setting a dialog declares, before the help that shows it is made: its registry entry, the declaration
/// it is in, its schema, and the values of the settings before it that show its row.
struct Row<'r> {
    spec: ParamSpec,
    group: &'r ParamGroup,
    schema: Schema,
    visible_when: Vec<(&'static str, Vec<Value>)>,
}

/// The schema of the row of `rows` with `key`.
fn declared<'s>(rows: &'s [Row<'_>], key: &str) -> Option<&'s Schema> {
    rows.iter().find(|row| row.spec.key == key).map(|row| &row.schema)
}

/// `rows` as a manifest declares them, each with how the dialog shows it.
fn shown(rows: Vec<Row<'_>>) -> Vec<(&'static str, Param)> {
    rows.into_iter()
        .map(|row| (row.spec.key, Param { ui: dialog::ui(&row.spec, &row.schema, row.group, row.visible_when), schema: row.schema }))
        .collect()
}

/// The settings the record of `effect`, a stitch family's StitchCraft effect or the Auto effect, holds, by
/// their keys, as its manifest declares them, without the help its dialog shows, which takes far more work
/// to make: the Test Sheet filter makes a record for each set of settings of a sheet. Another module has
/// no record, and none.
pub fn record_schemas(effect: Module) -> Vec<(&'static str, Schema)> {
    let schemas =
        |rows: Vec<Row<'_>>, level: Param| rows.into_iter().map(|row| (row.spec.key, row.schema)).chain([(PREVIEW_LEVEL, level.schema)]).collect();
    match effect {
        Module::Family(family) => schemas(params_rows(PARAMETERS, family), preview::param(family)),
        Module::Auto => schemas(automatic_rows(PARAMETERS), preview::auto_param()),
        _ => Vec::new(),
    }
}

/// The manifest of the Design Settings filter, which keeps a document's design settings and machine with it
/// (VectorCraft 0.16, [`crate::settings`]).
pub fn settings() -> Manifest {
    Manifest {
        id: plugin_id(SETTINGS_FILTER),
        name: "StitchCraft Design Settings",
        version: env!("CARGO_PKG_VERSION"),
        kind: "filter",
        author: AUTHOR,
        description: "Keeps the design's settings and machine with the document, which File › Export and `stitch export` plan it with: \
                      the shortest jump and stitch, the narrowest satin stroke, and the machine and hoop. It changes no object.",
        params: crate::settings::options(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Light,
    }
}

/// The manifest of the Stroke to Satin filter, which makes each selected line into a satin column drawn
/// with its rails and rungs ([`crate::stroke_to_satin`]): a heavy filter, from VectorCraft 0.17, without
/// parameters.
pub fn stroke_to_satin() -> Manifest {
    Manifest {
        id: plugin_id(STROKE_TO_SATIN),
        name: "StitchCraft Stroke to Satin",
        version: env!("CARGO_PKG_VERSION"),
        kind: "filter",
        author: AUTHOR,
        description: "Makes each selected line into a satin column drawn with its 2 rails and rungs, with the satin effect, which sews as the \
                      line does with the satin effect: as wide as its stroke. Each line needs a stroke, and StitchCraft Satin must be installed.",
        params: Vec::new(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Heavy,
    }
}

/// The manifest of the Auto-Route Satin Columns filter, which replaces the selected satin columns, and the
/// strokes among them, with one route ([`crate::route_satins`]): a heavy filter, from VectorCraft 0.17, whose
/// dialog offers Ink/Stitch's options.
pub fn route_satins() -> Manifest {
    Manifest {
        id: plugin_id(ROUTE_SATINS),
        name: "StitchCraft Auto-Route Satin Columns",
        version: env!("CARGO_PKG_VERSION"),
        kind: "filter",
        author: AUTHOR,
        description: "Replaces the selected satin columns, and the strokes among them, with one route through them, as Ink/Stitch's \
                      Auto-Route Satin Columns does: each column cut where the route needs, runs under the satin and long jumps trimmed. \
                      StitchCraft Satin and Stroke must be installed.",
        params: crate::route_satins::options(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Heavy,
    }
}

/// The manifest of the Auto-Route Running Stitch filter, which replaces the selected running stitches with one
/// route ([`crate::route_runs`]): a heavy filter, from VectorCraft 0.17, whose dialog offers Ink/Stitch's
/// options.
pub fn route_runs() -> Manifest {
    Manifest {
        id: plugin_id(ROUTE_RUNS),
        name: "StitchCraft Auto-Route Running Stitch",
        version: env!("CARGO_PKG_VERSION"),
        kind: "filter",
        author: AUTHOR,
        description: "Replaces the selected running stitches with one route through them, as Ink/Stitch's Auto-Route Running Stitch \
                      does: the lines cut where they cross, runs under the others where the route passes twice, and long jumps trimmed. \
                      StitchCraft Stroke must be installed.",
        params: crate::route_runs::options(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Heavy,
    }
}

/// The manifest of the Patch Border filter, which draws a satin border round the selection ([`crate::patch_border`]): a heavy filter, from VectorCraft
/// 0.17, whose dialog has the border's shape and its measures.
pub fn patch_border() -> Manifest {
    Manifest {
        id: plugin_id(PATCH_BORDER),
        name: "StitchCraft Patch Border",
        version: env!("CARGO_PKG_VERSION"),
        kind: "filter",
        author: AUTHOR,
        description: "Draws a satin border round the selected shapes, which makes a patch of them. It follows their outline, or is a circle or a \
                      rectangle. StitchCraft Satin must be installed.",
        params: crate::patch_border::options(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Heavy,
    }
}

/// The manifest of the Satin Tools filter, which cuts satin columns, makes them of filled shapes and makes lines of them ([`crate::satin_tools`]): a
/// heavy filter, from VectorCraft 0.17, whose dialog has the tool.
pub fn satin_tools() -> Manifest {
    Manifest {
        id: plugin_id(SATIN_TOOLS),
        name: "StitchCraft Satin Tools",
        version: env!("CARGO_PKG_VERSION"),
        kind: "filter",
        author: AUTHOR,
        description: "Cuts the selected satin columns where a line crosses them, makes narrow filled shapes into satin columns, or makes satin columns \
                      into lines along their middles. StitchCraft Satin must be installed.",
        params: crate::satin_tools::options(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Heavy,
    }
}

/// The manifest of the Tartan filter, which sets the sett of the selected paths' tartan fills from a code of
/// its stripes ([`crate::tartan`]): a light filter, from VectorCraft 0.15, whose dialog takes the code and
/// how the sett is laid.
pub fn tartan() -> Manifest {
    Manifest {
        id: plugin_id(TARTAN),
        name: "StitchCraft Tartan",
        version: env!("CARGO_PKG_VERSION"),
        kind: "filter",
        author: AUTHOR,
        description: "Sets the sett of the selected paths' tartan fills from a code of its stripes, as Ink/Stitch's tartan editor does: a \
                      palette code, or a threadcount in the Scottish Register of Tartans' colour letters. A path without a StitchCraft \
                      effect gets the fill effect. StitchCraft Fill must be installed.",
        params: crate::tartan::options(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Light,
    }
}

/// The manifest of the Lettering effect ([`crate::lettering`]): a live effect for text objects, from
/// VectorCraft 0.14 for its font's text field, whose dialog takes the embroidery font and lettering's settings.
pub fn lettering() -> Manifest {
    Manifest {
        id: plugin_id(stitchcraft_vectorcraft::lettering::LETTERING),
        name: "StitchCraft Lettering",
        version: env!("CARGO_PKG_VERSION"),
        kind: "effect",
        author: AUTHOR,
        description: "Sews a text object in an embroidery font, set as Ink/Stitch's lettering sets it. The text keeps its look in \
                      VectorCraft, and StitchCraft's exporters sew its characters in the font named here. Apply it to point type.",
        params: crate::lettering::options(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Light,
    }
}

/// The manifest of the Letters generator ([`crate::letters`]): art drawn from its dialog alone, from VectorCraft 0.25, which can be opened and changed
/// again.
pub fn letters() -> Manifest {
    Manifest {
        id: plugin_id(crate::letters::LETTERS),
        name: "StitchCraft Letters",
        version: env!("CARGO_PKG_VERSION"),
        kind: "generator",
        author: AUTHOR,
        description: "Draws a name or a few words in an embroidery font, as they sew. Object › Plug-ins › Edit Generated Art changes them later. \
                      StitchCraft Satin, Stroke and Fill must be installed.",
        params: crate::letters::options(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Light,
    }
}

/// The manifest of the Test Sheet filter, which draws a test sheet into the document ([`crate::testsheet`]).
pub fn testsheet() -> Manifest {
    Manifest {
        id: plugin_id(TESTSHEET),
        name: "StitchCraft Test Sheet",
        version: env!("CARGO_PKG_VERSION"),
        kind: "filter",
        author: AUTHOR,
        description: "Draws a test sheet of StitchCraft's machine tests into the document, each object with its StitchCraft effect: the \
                      sheet `stitch testsheet` writes. StitchCraft Stroke, Satin and Fill must be installed.",
        params: crate::testsheet::options(),
        extensions: Vec::new(),
        place: false,
        budget: BudgetClass::Light,
    }
}

/// The manifest of the exporter that writes the document as a file of `format`, as `stitch export` writes
/// it: its extension, and the options it takes, `auto`, the `machine` and its `hoop`.
pub fn exporter(format: FormatId) -> Manifest {
    let (name, description) = match format {
        FormatId::PesV1 => (
            "PES embroidery (StitchCraft)",
            "Writes the document as a Brother PES file, sewn as its StitchCraft effects say, as `stitch export` writes it.",
        ),
        FormatId::Dst => (
            "DST embroidery (StitchCraft)",
            "Writes the document as a Tajima DST file, sewn as its StitchCraft effects say, as `stitch export` writes it.",
        ),
        FormatId::Jef => (
            "JEF embroidery (StitchCraft)",
            "Writes the document as a Janome JEF file, sewn as its StitchCraft effects say, as `stitch export` writes it.",
        ),
        FormatId::Exp => (
            "EXP embroidery (StitchCraft)",
            "Writes the document as a Melco EXP file, sewn as its StitchCraft effects say, as `stitch export` writes it.",
        ),
        FormatId::Vp3 => (
            "VP3 embroidery (StitchCraft)",
            "Writes the document as a Husqvarna Viking and PFAFF VP3 file, sewn as its StitchCraft effects say, as `stitch export` writes it.",
        ),
    };
    Manifest {
        id: plugin_id(format.extension()),
        name,
        version: env!("CARGO_PKG_VERSION"),
        kind: "exporter",
        author: AUTHOR,
        description,
        params: export::options(),
        extensions: vec![format.extension()],
        place: false,
        budget: BudgetClass::Light,
    }
}

/// The manifest of the exporter that writes the page which plays the design (`REQ-VC-045`), with the options of the others.
pub fn playback() -> Manifest {
    Manifest {
        id: plugin_id(PLAYBACK),
        name: "Playback and page to print (StitchCraft)",
        version: env!("CARGO_PKG_VERSION"),
        kind: "exporter",
        author: AUTHOR,
        description: "Writes a page that plays the design stitch by stitch, in the order the machine sews it, and prints it at its real size with its threads. Open it in a browser.",
        params: export::options(),
        extensions: vec!["html"],
        place: false,
        budget: BudgetClass::Light,
    }
}

/// The manifest of the importer that opens a machine file, whatever its format, as lines that sew as the file has them
/// (`REQ-VC-043`), and that File › Place reads with too. PEC is the stitches of a PES file on their own.
pub fn open() -> Manifest {
    Manifest {
        id: plugin_id(OPEN),
        name: "StitchCraft Embroidery Files",
        version: env!("CARGO_PKG_VERSION"),
        kind: "importer",
        author: AUTHOR,
        description: "Opens a PES, PEC, DST or JEF file, such as a design you bought, with each of its stitches as it is. \
                      Needs StitchCraft Stroke, whose effect sews them.",
        params: Vec::new(),
        extensions: [FormatId::PesV1.extension(), "pec"]
            .into_iter()
            .chain([FormatId::Dst, FormatId::Jef, FormatId::Exp, FormatId::Vp3].map(FormatId::extension))
            .collect(),
        place: true,
        budget: BudgetClass::Light,
    }
}

/// The parameters `family`'s manifest declares, in the dialog's order.
fn params(family: Family) -> Vec<(&'static str, Param)> {
    params_of(PARAMETERS, family)
}

/// The parameters of `registry` that `family`'s manifest declares, in the dialog's order, each as the
/// dialog shows it. A key that several families declare is there as `family` declares it (REQ-PRM-005).
/// One no method the dialog offers shows is left out.
fn params_of(registry: &[&ParamGroup], family: Family) -> Vec<(&'static str, Param)> {
    shown(params_rows(registry, family))
}

/// The rows of [`params_of`], before how the dialog shows them.
fn params_rows<'r>(registry: &[&'r ParamGroup], family: Family) -> Vec<Row<'r>> {
    let default = find_for(registry, family.method_param(), family).and_then(|method| StitchType::from_id(family, method.default));
    let mut groups = registry.to_vec();
    groups.sort_by_key(|group| place(group, family, default));
    let mut rows: Vec<Row<'r>> = Vec::new();
    for group in groups {
        let applies = |spec: &&ParamSpec| spec.key != SATIN_COLUMN && spec.applies_to.iter().any(|t| t.family() == family);
        for spec in group.specs.iter().filter(applies) {
            let spec = spec.in_family(family);
            let Some(schema) = schema(&spec, group.specs) else { continue };
            let schema = if STARTS_ON.contains(&spec.key) { Schema::Bool { default: true } } else { schema };
            // The method comes first, so the rows of some methods only can say which.
            if let Some(visible_when) = visible_when(&spec, Some(family), |key| declared(&rows, key)) {
                rows.push(Row { spec, group, schema, visible_when });
            }
        }
    }
    rows
}

/// Where `group` comes in `family`'s dialog, from 0. First is the group with the family's method, then
/// those the family alone uses for its `default` method, those it shares with other families, those of its
/// other methods, and the settings every element shares last. A default method's settings so come before
/// the other methods', as in Ink/Stitch's dialogs.
fn place(group: &ParamGroup, family: Family, default: Option<StitchType>) -> u8 {
    if group.name == CommonParams::GROUP.name {
        4
    } else if group.specs.iter().any(|spec| spec.key == family.method_param()) {
        0
    } else if !group.specs.iter().all(|spec| spec.applies_to.iter().all(|t| t.family() == family)) {
        2
    } else if default.is_some_and(|method| group.applies_to.contains(&method)) {
        1
    } else {
        3
    }
}

/// How a manifest declares `spec`, one of the parameters `siblings` declared together, or `None` when no
/// one value of VectorCraft's kinds means what it means. A text is declared when the dialogs hold it
/// ([`TEXTS`]). A choice leaves out each option that a text among `siblings` is shown for alone: the text
/// spells out that option's stitches. A method parameter leaves out the methods StitchCraft sews as another
/// ([`sewn_as`]). A choice left with fewer than 2 options is not declared.
pub fn schema(spec: &ParamSpec, siblings: &[ParamSpec]) -> Option<Schema> {
    let number = |min: f64, max: f64, default: f64| Some(Schema::Number { min, max, default });
    let default = spec.kind.parse(spec.default).map(|(value, _)| value)?;
    match (spec.kind, default) {
        (Kind::Length { min, max, empty: Empty::Never | Empty::Blank }, Parsed::Length(Some(mm))) => number(min, max, mm.get()),
        (Kind::Length { max, empty: Empty::AtMostZero, .. }, Parsed::Length(mm)) => number(0.0, max, mm.map_or(0.0, Mm::get)),
        (Kind::Angle, Parsed::Angle(angle)) => number(-180.0, 180.0, angle),
        (Kind::BoundedAngle { min, max }, Parsed::Angle(angle)) => number(min, max, angle),
        (Kind::Percent { min, max }, Parsed::Percent(value))
        | (Kind::Number { min, max }, Parsed::Number(value))
        | (Kind::Area { min, max }, Parsed::Area(value)) => number(min, max, value),
        (Kind::Count { min, max }, Parsed::Count(count)) => Some(Schema::Int { min: min.into(), max: max.into(), default: count.into() }),
        (Kind::CountList { min, max }, Parsed::Counts(counts)) => match counts.as_slice() {
            [count] => Some(Schema::Int { min: min.into(), max: max.into(), default: (*count).into() }),
            _ => None,
        },
        (Kind::Toggle, Parsed::Toggle(on)) => Some(Schema::Bool { default: on }),
        // A value reads at most `max_bytes` bytes, 4,096, VectorCraft's longest text too, as the checks pin.
        (Kind::Text { max_bytes }, Parsed::Text(_)) if TEXTS.contains(&spec.key) => {
            Some(Schema::Text { default: spec.default, max_length: max_bytes })
        }
        (Kind::Choice { options }, Parsed::Choice(id)) => {
            let spelled = |option: &str| {
                siblings.iter().any(|other| {
                    matches!(other.kind, Kind::Text { .. }) && other.visible_when.is_some_and(|when| when.key == spec.key && when.any_of == [option])
                })
            };
            let family = Family::ALL.iter().copied().find(|family| family.method_param() == spec.key);
            let other = |option: &str| family.and_then(|family| StitchType::from_id(family, option)).is_some_and(|t| sewn_as(t) != t);
            // Only the options offered: a design that names one kept for it still reads, but a dialog
            // doesn't offer it. With 1 option left there is nothing to choose, and the setting keeps its
            // default: a guided fill's strategy offers copying alone until M10.10.
            let options: Vec<&'static str> = options.iter().filter(|o| o.offered).map(|o| o.id).filter(|o| !spelled(o) && !other(o)).collect();
            (options.len() > 1 && options.contains(&id)).then_some(Schema::Choice { options, default: id })
        }
        (Kind::LengthList { min, max }, Parsed::Lengths(lengths)) => match lengths.as_slice() {
            [length] => number(min, max, length.get()),
            _ => None,
        },
        (Kind::PercentList { min, max }, Parsed::Percents(percents)) => match percents.as_slice() {
            [percent] => number(min, max, *percent),
            _ => None,
        },
        // Empty means another length than 0, which no number says.
        (Kind::LengthPair { .. }, Parsed::LengthPair(None)) if TEXTS.contains(&spec.key) => {
            Some(Schema::Text { default: "", max_length: MAX_PAIR_CHARS })
        }
        (Kind::LengthPair { min, max, .. }, Parsed::LengthPair(Some([a, b]))) if a == b => number(min, max, a.get()),
        (Kind::PercentPair { min, max, .. }, Parsed::PercentPair(Some([a, b]))) if a == b => number(min, max, a),
        _ => None,
    }
}

/// Serializes `params` as a JSON object in their order, which VectorCraft's dialog keeps.
fn in_order<S: Serializer>(params: &[(&'static str, Param)], serializer: S) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(params.len()))?;
    for (key, schema) in params {
        map.serialize_entry(key, schema)?;
    }
    map.end()
}

/// Checks the manifest `json`, as `vc_manifest` serves it, against VectorCraft's rules; the error names
/// the first broken rule. VectorCraft reads the parameters in the order the text gives them, which a
/// parameter's `visibleWhen` depends on, so the text is checked, not a value of it.
pub fn validate(json: &[u8]) -> Result<(), String> {
    if json.len() > limits::MAX_MANIFEST_BYTES {
        return Err(format!("manifest is {} bytes (limit {})", json.len(), limits::MAX_MANIFEST_BYTES));
    }
    let manifest: Value = serde_json::from_slice(json).map_err(|e| format!("the manifest doesn't read: {e}"))?;
    let text = |key: &str| manifest.get(key).and_then(Value::as_str).ok_or_else(|| format!("`{key}` must be a string"));
    let id = text("id")?;
    let id_ok =
        (1..=limits::MAX_ID_CHARS).contains(&id.chars().count()) && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !id_ok {
        return Err(format!("id `{id}` must be 1–64 characters from A-Z a-z 0-9 . _ -"));
    }
    let name = text("name")?;
    if !(1..=limits::MAX_ID_CHARS).contains(&name.chars().count()) || name.chars().any(char::is_control) {
        return Err(format!("name `{name}` must be 1–64 printable characters"));
    }
    let checks = [("version", limits::MAX_VERSION_BYTES), ("description", limits::MAX_DESCRIPTION_BYTES), ("author", limits::MAX_AUTHOR_BYTES)];
    for (key, max) in checks {
        if text(key)?.len() > max {
            return Err(format!("`{key}` is longer than {max} bytes"));
        }
    }
    let kind = text("kind")?;
    if !matches!(kind, "filter" | "effect" | "exporter" | "importer" | "generator") {
        return Err("`kind` must be \"filter\", \"effect\", \"exporter\", \"importer\" or \"generator\"".into());
    }
    valid_extensions(kind, manifest.get("extensions"))?;
    valid_budget(kind, manifest.get("budget"))?;
    if manifest.get("place").is_some_and(|place| kind != "importer" || !place.is_boolean()) {
        return Err("only an importer declares `place`, true or false".into());
    }
    let Ordered(params) = serde_json::from_slice::<Declared>(json).map_err(|e| format!("`params` must be an object: {e}"))?.params;
    if params.len() > limits::MAX_PARAMS {
        return Err(format!("{} parameters (limit {})", params.len(), limits::MAX_PARAMS));
    }
    let from_0_14 = kind == "exporter" || params.iter().any(|(_, spec)| spec.get("type").and_then(Value::as_str) == Some("string"));
    if params.len() > limits::MAX_PARAMS_BEFORE_0_14 && !from_0_14 {
        return Err(format!(
            "{} parameters (limit {} before VectorCraft 0.14, which takes this manifest)",
            params.len(),
            limits::MAX_PARAMS_BEFORE_0_14
        ));
    }
    let ungrouped = params.iter().filter(|(_, spec)| spec.get("group").is_none()).count();
    if ungrouped > limits::MAX_UNGROUPED {
        return Err(format!("{ungrouped} parameters outside groups (limit {}): give the others a `group`", limits::MAX_UNGROUPED));
    }
    let declared: Vec<(&String, &Value)> = params.iter().map(|(key, spec)| (key, spec)).collect();
    for (i, (key, spec)) in declared.iter().enumerate() {
        let ok = !key.is_empty()
            && !key.starts_with('_')
            && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !matches!(key.as_str(), "id" | "ids" | "params" | "preview");
        if !ok {
            return Err(format!("parameter name `{key}` is not allowed"));
        }
        valid_spec(spec).map_err(|why| format!("parameter `{key}`: {why}"))?;
        dialog::validate(spec, declared.get(..i).unwrap_or_default()).map_err(|why| format!("parameter `{key}`: {why}"))?;
    }
    Ok(())
}

/// A manifest's parameters, in the order its text gives them: none when it has no `params`, as VectorCraft
/// reads it.
#[derive(Deserialize)]
struct Declared {
    #[serde(default)]
    params: Ordered,
}

/// A JSON object's entries in the order of its text, which `serde_json`'s own map doesn't keep.
#[derive(Default)]
struct Ordered(Vec<(String, Value)>);

impl<'de> Deserialize<'de> for Ordered {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        /// Reads an object's entries one by one.
        struct Entries;
        impl<'de> Visitor<'de> for Entries {
            type Value = Ordered;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Ordered, A::Error> {
                let mut entries = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    entries.push(entry);
                }
                Ok(Ordered(entries))
            }
        }
        deserializer.deserialize_map(Entries)
    }
}

/// Checks the file extensions a manifest of `kind` lists, as VectorCraft does from 0.14: an exporter lists 1
/// to 8 distinct ones, each 1 to 16 lower-case letters and digits, and a filter or an effect lists none.
fn valid_extensions(kind: &str, extensions: Option<&Value>) -> Result<(), String> {
    let listed = match extensions {
        None => Vec::new(),
        Some(Value::Array(listed)) => listed.iter().map(|e| e.as_str().ok_or("an extension must be a string")).collect::<Result<_, _>>()?,
        Some(_) => return Err("`extensions` must be a list".into()),
    };
    if !matches!(kind, "exporter" | "importer") {
        return if listed.is_empty() { Ok(()) } else { Err("only an exporter or an importer lists `extensions`".into()) };
    }
    if listed.is_empty() || listed.len() > limits::MAX_EXTENSIONS {
        return Err(format!("an {kind} lists 1 to {} `extensions`", limits::MAX_EXTENSIONS));
    }
    for (i, extension) in listed.iter().enumerate() {
        let well_formed =
            (1..=limits::MAX_EXTENSION_CHARS).contains(&extension.len()) && extension.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
        if !well_formed {
            return Err(format!("extension `{extension}` must be 1–16 lower-case letters and digits, without the dot"));
        }
        if listed.get(..i).is_some_and(|before| before.contains(extension)) {
            return Err(format!("extension `{extension}` is listed twice"));
        }
    }
    Ok(())
}

/// Checks the budget a manifest of `kind` asks for, as VectorCraft does from 0.17: light, as when it asks for
/// none, or heavy, which only a filter may ask for.
fn valid_budget(kind: &str, budget: Option<&Value>) -> Result<(), String> {
    match budget.map(Value::as_str) {
        None | Some(Some("light")) => Ok(()),
        Some(Some("heavy")) if kind == "filter" => Ok(()),
        Some(Some("heavy")) => Err(format!("only a filter may ask for a heavy `budget`, not an {kind}")),
        Some(_) => Err("`budget` must be \"light\" or \"heavy\"".into()),
    }
}

/// Checks one parameter's declaration as VectorCraft does.
fn valid_spec(spec: &Value) -> Result<(), String> {
    let number = |key: &str| spec.get(key).and_then(Value::as_f64).filter(|v| v.is_finite()).ok_or_else(|| format!("`{key}` must be a number"));
    match spec.get("type").and_then(Value::as_str) {
        Some("number") => {
            let (min, max, _) = (number("min")?, number("max")?, number("default")?);
            if min > max { Err("bad range".into()) } else { Ok(()) }
        }
        Some("int") => {
            let whole = |key: &str| spec.get(key).map_or(Ok(None), |v| v.as_i64().map(Some).ok_or_else(|| format!("`{key}` must be a whole number")));
            match (whole("min")?, whole("max")?, whole("default")?) {
                (Some(min), Some(max), _) if min > max => Err("bad range".into()),
                _ => Ok(()),
            }
        }
        Some("bool") => match spec.get("default") {
            None | Some(Value::Bool(_)) => Ok(()),
            Some(_) => Err("`default` must be true or false".into()),
        },
        Some("choice") => {
            let options: Vec<&str> = spec.get("options").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
            let count = spec.get("options").and_then(Value::as_array).map_or(0, Vec::len);
            let printable = |o: &&str| !o.is_empty() && o.len() <= limits::MAX_OPTIONS && !o.chars().any(char::is_control);
            if options.is_empty() || options.len() != count || count > limits::MAX_OPTIONS || !options.iter().all(printable) {
                return Err("choices must be 1–64 non-empty, printable strings".into());
            }
            match spec.get("default") {
                None => Ok(()),
                Some(Value::String(d)) if options.contains(&d.as_str()) => Ok(()),
                Some(_) => Err("default is not one of the options".into()),
            }
        }
        Some("string") => {
            let most = spec.get("maxLength").map_or(Some(limits::MAX_TEXT), |most| most.as_u64().and_then(|most| usize::try_from(most).ok()));
            let default = spec.get("default").map_or(Some(""), Value::as_str);
            match (most, default) {
                (Some(most), Some(default)) if (1..=limits::MAX_TEXT).contains(&most) && default.chars().count() <= most => Ok(()),
                _ => Err(format!("`maxLength` must be 1–{}, and the default a text no longer", limits::MAX_TEXT)),
            }
        }
        Some("color") => match spec.get("default").map(Value::as_str) {
            None => Ok(()),
            Some(Some(hex)) if hex.starts_with('#') && stitchcraft_plan::palette::named(hex).is_some() => Ok(()),
            Some(_) => Err("`default` must be a colour as #rrggbb".into()),
        },
        _ => Err("`type` must be number, int, bool, choice, string or color".into()),
    }
}

#[cfg(test)]
mod tests;
