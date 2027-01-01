//! The VectorCraft shots, `vectorcraft-render` and `vectorcraft-ui`: pictures that VectorCraft makes itself,
//! of its canvas with StitchCraft's previews, and of its menus and dialogs with StitchCraft's plug-ins in
//! them (`docs/src/design/docs-pipeline.md` › Images).
//!
//! **Why VectorCraft makes them.** A picture of VectorCraft that a person took goes stale with its next
//! release, and nobody notices. These are made by the stable release that `compat/vectorcraft.toml` pins,
//! from its Linux archive (`compat/release.rs`), on each run of the `shots-ui` job:
//!
//! - A shot's document is drawn by `vectorcraft-cli`, with the plug-in's modules installed and the shot's
//!   steps, as Level B's scenarios draw theirs (`compat/scenario.rs`). So VectorCraft only ever opens what
//!   it wrote. The run ends with a drawing, which runs the live effects, and each module is asked for its
//!   last error after it. VectorCraft keeps a module's last error only until its next success, so a shot
//!   applies each family once.
//! - A `vectorcraft-render` shot is that drawing, a PNG export: the canvas, live effects and all, without
//!   the window around it.
//! - A `vectorcraft-ui` shot opens the document in VectorCraft's window, in a desktop of its own
//!   (`window.rs`), where the window probe's `tests/shots.rs` presses the shot's menu path through the
//!   accessibility tree and crops the picture to the menus, or to the dialog of the family's effect. A
//!   dialog is taken in a taller window (`window::DIALOG_WINDOW`), since it doesn't scroll, and must show a
//!   row for each parameter of the module's manifest that shows at the defaults, which the plug-in crate
//!   makes from the parameter registry and gives here (`dialog::shown_at_defaults`): the parameter's
//!   label, and the control VectorCraft gives its type. The window installs the shot's modules itself,
//!   over its control channel, all but one that asks for a heavy budget. From 0.23 VectorCraft's app
//!   installs such a module from a request only once a person has approved it in its window. So
//!   `vectorcraft-cli` installs it into a profile first, started with the option that lets it, and the
//!   window starts with that profile, where VectorCraft keeps the module and installs it again
//!   ([`profile`]).
//!
//! **Why a tolerance.** Mesa draws VectorCraft's window in software, and a newer Mesa from Ubuntu's updates
//! may move an anti-aliased edge. A picture stays while no more than [`PER_THOUSAND`] in a thousand of its
//! pixels differ from the committed one by more than [`TOLERANCE`] in a channel, 0.2 %, and no more than
//! [`PER_TILE`] in any square of [`TILE`] pixels a side. A moved edge is a few pixels in many places, and a
//! change of content, such as a default value in a dialog's field, a few dozen in one: the pictures change
//! when VectorCraft or a dialog's contents do.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use stitchcraft_cli::commands::plan::{Source, sew};
use stitchcraft_engine::design::Reading;
use stitchcraft_plan::FormatId;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_vc_plugin::manifest::Schema;
use stitchcraft_vc_plugin::{Module, dialog};

use super::{GENERATED, Same, Shot, keep};
use crate::compat::scenario::{self, Run, Step};
use crate::compat::{self, release};
use crate::util::{self, Findings};
use crate::window;

/// The kind of a picture of VectorCraft's canvas, by `vectorcraft-cli`.
pub(super) const RENDER: &str = "vectorcraft-render";
/// The kind of a picture of VectorCraft's menus or a dialog, from its window.
pub(super) const UI: &str = "vectorcraft-ui";
/// How many pixels in a thousand may differ from the committed picture's by more than [`TOLERANCE`].
const PER_THOUSAND: u64 = 2;
/// How far a channel of a pixel may differ, of 255, before the pixel counts as different.
const TOLERANCE: u8 = 8;
/// The side, in pixels, of the squares a picture is cut into to find a change in one place.
const TILE: usize = 16;
/// How many of a [`TILE`]'s pixels may differ by more than [`TOLERANCE`].
const PER_TILE: u32 = 8;
/// The panels a `vectorcraft-ui` shot can show: those in the dock column, whose picture is the column.
const PANELS: [&str; 1] = ["Layers"];
/// Where the shots' documents and pictures, and the window's records, are made.
const OUT: &str = "target/shots-vectorcraft";
/// The drawing that ends a `vectorcraft-ui` shot's run, in its folder: a render shot's is its picture.
const CANVAS: &str = "canvas.png";

/// Whether the pictures `a` and `b`, two PNG files, are the same within the tolerance: of one size, with no
/// more than [`PER_THOUSAND`] in a thousand of their pixels further apart than [`TOLERANCE`] in a channel,
/// and no more than [`PER_TILE`] of them in any [`TILE`] square.
pub(super) fn close(a: &[u8], b: &[u8]) -> bool {
    let (Ok(a), Ok(b)) = (tiny_skia::Pixmap::decode_png(a), tiny_skia::Pixmap::decode_png(b)) else { return false };
    if (a.width(), a.height()) != (b.width(), b.height()) {
        return false;
    }
    let width = a.width() as usize;
    let across = width.div_ceil(TILE);
    let mut in_tile = vec![0_u32; across * (a.height() as usize).div_ceil(TILE)];
    let mut apart: u64 = 0;
    let pixels = a.data().as_chunks::<4>().0.iter().zip(b.data().as_chunks::<4>().0.iter());
    for (i, _) in pixels.enumerate().filter(|(_, (p, q))| p.iter().zip(q.iter()).any(|(x, y)| x.abs_diff(*y) > TOLERANCE)) {
        apart += 1;
        if let Some(count) = in_tile.get_mut(i / width / TILE * across + i % width / TILE) {
            *count += 1;
        }
    }
    let pixels = u64::from(a.width()) * u64::from(a.height());
    apart.saturating_mul(1000) <= PER_THOUSAND.saturating_mul(pixels) && in_tile.iter().all(|count| *count <= PER_TILE)
}

/// Without `--vectorcraft`: `shot` is declared as a VectorCraft shot can be, and its picture, and its
/// document when it keeps one, are committed.
pub(super) fn committed(root: &Path, shot: &Shot, findings: &mut Findings) {
    for problem in problems(shot) {
        findings.error(format!("shot `{}`: {problem}", shot.id));
    }
    let picture = root.join(GENERATED).join(format!("{}.png", shot.id));
    for path in std::iter::once(picture).chain(shot.document.iter().map(|document| root.join(document))) {
        if !path.is_file() {
            findings.error(format!(
                "{} is missing: `cargo xtask shots --vectorcraft` makes it on Linux, or add the `docs:refresh-shots` label to the pull request",
                util::rel(&path)
            ));
        }
    }
}

/// What is wrong with the VectorCraft shot `shot` before VectorCraft runs: modules and families that don't
/// exist, steps that don't read or export, a family applied twice or without its module, and fields of
/// another kind.
fn problems(shot: &Shot) -> Vec<String> {
    let mut found = Vec::new();
    let modules = compat::modules();
    for module in shot.plugins.iter().filter(|module| !modules.contains(&module.as_str())) {
        found.push(format!("there is no module `{module}`"));
    }
    let mut applied = BTreeSet::new();
    for step in &shot.steps {
        if step.export.is_some() {
            found.push("its steps export nothing: the shot exports what it shows".to_string());
        } else if let Err(e) = step.check() {
            found.push(e);
        } else if let Some(family) = &step.apply {
            if !shot.plugins.contains(family) {
                found.push(format!("it applies `{family}` without installing that module"));
            }
            if !applied.insert(family) {
                found.push(format!(
                    "it applies `{family}` twice: VectorCraft keeps a module's last error only until its next success, so the second could hide the first's"
                ));
            }
        }
    }
    let stitch_fields = shot.sheet.is_some()
        || !shot.elements.is_empty()
        || shot.fixture.is_some()
        || !shot.panels.is_empty()
        || !shot.allow.is_empty()
        || shot.style.is_some();
    if stitch_fields {
        found.push("`sheet`, `elements`, `fixture`, `panels`, `allow` and `style` are a stitch shot's".to_string());
    }
    if shot.picture.is_some() {
        found.push("`picture` is a picture shot's".to_string());
    }
    if shot.kind == RENDER && (!shot.menu.is_empty() || shot.dialog.is_some() || shot.panel.is_some() || !shot.commands.is_empty()) {
        found.push("`menu`, `dialog`, `panel` and `commands` are a vectorcraft-ui shot's".to_string());
    }
    if !shot.stitch.is_empty() {
        match scenario::traces(&shot.stitch) {
            Ok((picture, _)) if !util::root().join(&picture).is_file() => {
                found.push(format!("it traces `{}`, which is no file of the repository", picture.display()));
            }
            Ok(_) => {}
            Err(e) => found.push(e),
        }
    }
    match shot.document.as_deref() {
        Some(_) if shot.kind == UI => found.push("`document` is a vectorcraft-render shot's".to_string()),
        Some(document) if !document.ends_with(".vectorcraft") => found.push(format!("its document `{document}` is not a `.vectorcraft` file")),
        _ => {}
    }
    if shot.kind == UI {
        if shot.menu.is_empty() {
            found.push("a vectorcraft-ui shot presses a `menu` path".to_string());
        }
        if shot.scale.is_some() {
            found.push("`scale` is a vectorcraft-render shot's: the window's pictures are its pixels".to_string());
        }
        match shot.dialog.as_deref() {
            Some(name) if live_effect(name).is_none() => found.push(format!("`dialog = \"{name}\"` names no live effect")),
            Some(name) if !shot.plugins.iter().any(|m| m == name) => found.push(format!("its dialog is `{name}`'s, which it doesn't install")),
            _ => {}
        }
        match shot.panel.as_deref() {
            Some(_) if shot.dialog.is_some() => found.push("a shot shows a `dialog` or a `panel`, not both".to_string()),
            Some(name) if !PANELS.contains(&name) => found.push(format!("`panel = \"{name}\"` is none of the panels it can show: {PANELS:?}")),
            Some(name) if shot.menu.first().map(String::as_str) != Some("Window") || shot.menu.last().map(String::as_str) != Some(name) => {
                found.push(format!("its menu presses Window and then the row `{name}`, which shows the panel"));
            }
            _ => {}
        }
        for step in &shot.commands {
            if let Err(e) = step.command() {
                found.push(e);
            }
        }
    }
    found
}

/// With `--vectorcraft`: makes the VectorCraft shots, and writes their pictures or, with `check_only`,
/// compares them.
pub(super) fn run(root: &Path, shots: &[Shot], check_only: bool, findings: &mut Findings) {
    let shots: Vec<&Shot> = shots.iter().filter(|shot| matches!(shot.kind.as_str(), RENDER | UI)).collect();
    let mut sound = true;
    for shot in &shots {
        for problem in problems(shot) {
            findings.error(format!("shot `{}`: {problem}", shot.id));
            sound = false;
        }
    }
    if !sound || shots.is_empty() {
        return;
    }
    if let Err(e) = make(root, &shots, check_only, findings) {
        findings.error(format!("VectorCraft's shots: {e}"));
    }
}

/// Makes `shots` with the pinned stable release: the documents and the canvases with `vectorcraft-cli`,
/// then the menus and dialogs in its window.
fn make(root: &Path, shots: &[&Shot], check_only: bool, findings: &mut Findings) -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Err("they are made on Linux, by the pinned release's Linux archive".to_string());
    }
    if shots.iter().any(|shot| shot.kind == UI) {
        window::ready()?;
    }
    let pins = compat::load_pins()?;
    let fetched = release::fetch(compat::pinned_tag(&pins, "stable"), release::Kind::Linux)?;
    let modules = compat::build_modules(None)?;
    let out = root.join(OUT);
    if out.exists() {
        std::fs::remove_dir_all(&out).map_err(|e| format!("{OUT}: {e}"))?;
    }
    let mut ui = Vec::new();
    let cli = fetched.root.join("bin/vectorcraft-cli");
    for shot in shots {
        let dir = out.join(&shot.id);
        let (document, picture) = (format!("{}.vectorcraft", shot.id), format!("{}.png", shot.id));
        // A traced picture is the document VectorCraft opens, its shapes named by `stitch plan`.
        let open = if shot.stitch.is_empty() {
            None
        } else {
            match scenario::trace_picture(root, &shot.stitch, &cli, &dir) {
                Ok(traced) => Some(traced),
                Err(e) => {
                    findings.error(format!("shot `{}`: {e}", shot.id));
                    continue;
                }
            }
        };
        let mut steps = shot.steps.clone();
        steps.push(Step::exporting(&document));
        steps.push(Step::exporting(if shot.kind == RENDER { &picture } else { CANVAS }));
        // A machine file a step reads is the repository's, and a run's files are in its folder.
        let brought = shot.steps.iter().filter_map(Step::machine_file).try_for_each(|file| {
            let to = dir.join(file);
            to.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::copy(root.join(file), &to))
                .map(drop)
                .map_err(|e| format!("{file}: {e}"))
        });
        if let Err(e) = brought {
            findings.error(format!("shot `{}`: {e}", shot.id));
            continue;
        }
        let run = Run { open, plugins: shot.plugins.clone(), steps, scale: shot.scale.map(f64::from), ..Run::default() };
        if let Err(e) = scenario::draw(&run, &cli, &modules, &dir) {
            findings.error(format!("shot `{}`: {e}", shot.id));
        } else if shot.kind == RENDER {
            keep(root, &shot.id, &util::read_bytes(&dir.join(&picture))?, check_only, findings, Same::Close);
            if let Some(kept) = &shot.document {
                keep_document(root, kept, &util::read_bytes(&dir.join(&document))?, check_only, findings);
            }
        } else {
            match profile(shot, &cli, &modules, &dir) {
                Ok(profile) => ui.push((*shot, job(shot, &dir.join(&document), &modules, &dir.join(&picture), profile.as_deref())?)),
                Err(e) => findings.error(format!("shot `{}`: {e}", shot.id)),
            }
        }
    }
    if ui.is_empty() {
        return Ok(());
    }
    let job_file = out.join("ui.json");
    let entries: Vec<&Value> = ui.iter().map(|(_, entry)| entry).collect();
    std::fs::write(&job_file, json!({ "shots": entries }).to_string()).map_err(|e| format!("{}: {e}", util::rel(&job_file)))?;
    for error in window::shots(&fetched.root.join("bin/vectorcraft"), &job_file, &out.join("window"))? {
        findings.error(format!("VectorCraft's window: {error}"));
    }
    kept(root, &ui, check_only, findings)
}

/// Writes `drawn`, the document VectorCraft drew, as the file `kept`, or with `check_only` says it is stale,
/// unless the committed file sews the same: VectorCraft may write the same drawing otherwise, as another
/// release does.
fn keep_document(root: &Path, kept: &str, drawn: &[u8], check_only: bool, findings: &mut Findings) {
    let sewn = match scenario::sewn(drawn) {
        Ok(sewn) => sewn,
        Err(e) => return findings.error(format!("{kept}: the document VectorCraft drew: {e}")),
    };
    let path = root.join(kept);
    let committed = std::fs::read(&path).ok();
    if committed.as_deref().is_some_and(|committed| scenario::sewn(committed).is_ok_and(|pes| pes == sewn)) {
        return;
    }
    if check_only {
        let what = if committed.is_some() { "sews otherwise than the document VectorCraft draws" } else { "is missing" };
        findings.error(format!("{kept} {what}: run `cargo xtask shots --vectorcraft`, or add the `docs:refresh-shots` label to the pull request"));
    } else {
        match drawing_alone(drawn).and_then(|drawing| std::fs::write(&path, drawing).map_err(|e| e.to_string())) {
            Ok(()) => println!("updated {kept}"),
            Err(e) => findings.error(format!("{kept}: {e}")),
        }
    }
}

/// What VectorCraft keeps in a document beside its drawing: a picture of it, and a PDF file of it behind the JSON, which has whether there is one.
const COPIES: [&str; 3] = ["pdf", "pdfCompatible", "preview"];

/// The document `drawn` without the copies of its drawing that VectorCraft 0.27 keeps in it ([`COPIES`]). They are several times as large as the drawing,
/// and binary data in a file that people and checks read as text.
fn drawing_alone(drawn: &[u8]) -> Result<Vec<u8>, String> {
    let part = stitchcraft_vectorcraft::read_part(drawn);
    let mut document: Value = serde_json::from_slice(part).map_err(|e| e.to_string())?;
    let copies = document.as_object_mut().map_or(0, |fields| COPIES.iter().filter(|copy| fields.remove(**copy).is_some()).count());
    if copies == 0 && part.len() == drawn.len() {
        return Ok(drawn.to_vec());
    }
    let mut alone = serde_json::to_vec_pretty(&document).map_err(|e| e.to_string())?;
    alone.push(b'\n');
    Ok(alone)
}

/// Keeps the pictures VectorCraft's window took for the UI shots `ui`, each with its job entry.
fn kept(root: &Path, ui: &[(&Shot, Value)], check_only: bool, findings: &mut Findings) -> Result<(), String> {
    for (shot, entry) in ui {
        let taken = entry.get("picture").and_then(Value::as_str).map(Path::new).filter(|picture| picture.is_file());
        match taken {
            Some(picture) => keep(root, &shot.id, &util::read_bytes(picture)?, check_only, findings, Same::Close),
            None => findings.error(format!("shot `{}`: VectorCraft's window took no picture", shot.id)),
        }
    }
    Ok(())
}

/// The profile VectorCraft's window starts with for `shot`, in `dir`, when a module of the shot's asks for a
/// heavy budget: the `vectorcraft-cli` at `cli` installs those modules into it first, from `modules`
/// ([`scenario::install_into`]). The app of VectorCraft 0.23 installs one from a request only once a person
/// has approved it in its window, and installs again what its profile keeps. A shot without such a module
/// has no profile, and its window starts without preferences.
fn profile(shot: &Shot, cli: &Path, modules: &Path, dir: &Path) -> Result<Option<PathBuf>, String> {
    let heavy: Vec<String> = shot.plugins.iter().filter(|module| compat::heavy(module)).cloned().collect();
    if heavy.is_empty() {
        return Ok(None);
    }
    let profile = dir.join("profile");
    scenario::install_into(&profile, &heavy, cli, modules, &dir.join("install"))?;
    Ok(Some(profile))
}

/// The window probe's job for the `vectorcraft-ui` shot `shot` (`compat/vc-window/tests/shots.rs`): the
/// document, how to install the modules the window installs itself (`plugin.install`'s parameters,
/// [`compat::install`]), the profile it starts with, which holds the others ([`profile`]), the menu path,
/// and for a dialog the window's size, the family's row, and the label and control of each row it shows at
/// the defaults, which its manifest gives; and where the picture goes.
fn job(shot: &Shot, document: &Path, modules: &Path, picture: &Path, profile: Option<&Path>) -> Result<Value, String> {
    let plugins: Vec<Value> = shot
        .plugins
        .iter()
        .filter(|module| !compat::heavy(module))
        .map(|module| compat::install(module, &modules.join(format!("{module}.wasm")).to_string_lossy()))
        .collect();
    let (window, dialog) = match shot.dialog.as_deref() {
        None => (Value::Null, Value::Null),
        Some(name) => {
            let manifest = live_effect(name).ok_or(format!("no live effect `{name}`"))?.manifest();
            let shown = dialog::shown_at_defaults(&manifest.params);
            let params: Vec<Value> = manifest
                .params
                .iter()
                .filter(|(key, _)| shown.contains(key))
                .map(|(key, param)| json!([param.ui.label.unwrap_or(key), control(&param.schema)]))
                .collect();
            (json!(window::DIALOG_WINDOW), json!({ "row": manifest.name, "params": params }))
        }
    };
    let panel = match shot.panel.as_deref() {
        None => Value::Null,
        Some(name) => json!({ "name": name, "rows": shape_names(document)? }),
    };
    let commands: Vec<Value> =
        shot.commands.iter().map(|step| step.command().map(|(id, params)| json!({ "command": id, "params": params }))).collect::<Result<_, _>>()?;
    Ok(json!({
        "id": shot.id,
        "document": document.to_string_lossy(),
        "plugins": plugins,
        "profile": profile.map(Path::to_string_lossy),
        "commands": commands,
        "menu": shot.menu,
        "window": window,
        "dialog": dialog,
        "panel": panel,
        "picture": picture.to_string_lossy(),
    }))
}

/// The names of the shapes of the VectorCraft document at `document`, as planning names them, in the
/// sewing order: the shapes' own names, which `stitch plan --traced` wrote, and for an automatic shape
/// without one the name the engine's `names` gives it (docs/src/design/image-to-embroidery.md › Names of
/// shapes). The Layers panel's rows show them, and the window probe checks that they carry them whole.
fn shape_names(document: &Path) -> Result<Vec<String>, String> {
    let bytes = util::read_bytes(document)?;
    let reading = Reading { auto: true, ..Reading::default() };
    let sewn = sew(Source::VectorCraft, &bytes, (reading, &[]), REFERENCE, FormatId::PesV1, "panel");
    Ok(sewn.names.sewing_order().into_iter().filter_map(|shape| shape.name.clone()).collect())
}

/// The module of the live effect `name` names, whose dialog a shot can show: a stitch family's, the Auto
/// effect's or the Lettering effect's.
fn live_effect(name: &str) -> Option<Module> {
    Module::all().into_iter().find(|module| module.name() == name && matches!(module, Module::Family(_) | Module::Auto | Module::Lettering))
}

/// The role in the accessibility tree of the control VectorCraft's dialog gives a parameter of the type
/// `schema` (its `form::schema_fields`): a text field for a number or a text, a checkbox for a toggle, and a
/// drop-down list for a choice.
fn control(schema: &Schema) -> &'static str {
    match schema {
        Schema::Number { .. } | Schema::Int { .. } | Schema::Text { .. } => "text_field",
        Schema::Bool { .. } => "check_box",
        // A colour is a button that opens a picker.
        Schema::Color { .. } => "button",
        Schema::Choice { .. } => "combo_box",
    }
}

#[cfg(test)]
mod tests;
