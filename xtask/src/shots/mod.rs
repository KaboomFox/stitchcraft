//! `cargo xtask shots [--check] [--vectorcraft]`: every documentation image is declared, reproducible and
//! current (`docs/src/design/docs-pipeline.md`).
//!
//! Each `[[shot]]` in `docs/shots.toml` says how its image is made. Without `--check` the images are
//! regenerated into `docs/src/images/generated/`; with `--check` they are regenerated in memory and
//! compared with the committed files, so a pull request that changes how something looks must also update
//! its pictures. A stale image's new version is written to `target/shots/` (CI keeps it), and a generated
//! file no shot declares is an error. `stitch` renders with `stitchcraft-render` either a test sheet, or a
//! design, an SVG file or a VectorCraft document, that the engine plans as `stitch plan` plans it, once per
//! panel with the panel's parameters set on every element, or a machine file read back as `stitch inspect`
//! reads it, once per panel in the panel's style, and must come out byte for byte the same.
//! `photo` shots are never regenerated; they must exist and link their sew-out report.
//!
//! `picture` shots are the pictures automatic digitizing starts from, which xtask draws itself
//! (`picture.rs`): a design's areas filled flat in their colours, or a photo drawn in code. They are
//! compared byte for byte too.
//!
//! `likeness` shots are the likeness gate's pictures of its drawings, `drawing`: as drawn, as sewn and with the
//! faults marked (`crate::likeness`). They are compared byte for byte.
//!
//! `differential` shots show how the Ink/Stitch differential lays out a case's picture, drawn from 2 of
//! StitchCraft's plans of one design, its `sides`, each labelled with what it is
//! (`crate::conformance::differential::example`). No file Ink/Stitch wrote is in the repository
//! (ADR-0012), so the docs' picture compares StitchCraft with itself. They are compared byte for byte.
//!
//! `vectorcraft-render` and `vectorcraft-ui` shots are VectorCraft's own pictures, which only
//! `--vectorcraft` makes, on Linux with the pinned release (`vectorcraft.rs`): the `shots-ui` job's work.
//! Without it they must only be declared well and committed.
//!
//! A shot of a design with panels makes one image per panel, `<id>-1.png` and so on, and pages show them
//! in a figure that `cargo xtask docs` writes ([`crate::figures`]): side by side, or one under another
//! for pictures too wide to share the page's width.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use stitchcraft_cli::commands::plan::Source;
use stitchcraft_cli::{patch, rethread};
use stitchcraft_core::{Budget, Point, Rect};
use stitchcraft_engine::auto::rules::PRESETS;
use stitchcraft_engine::design::{Design, Element, Path as Outline, Shape};
use stitchcraft_engine::normalize::stroke;
use stitchcraft_engine::testsheets;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, StitchPlan};
use stitchcraft_render::playback::sewn_until;
use stitchcraft_render::{Arrival, GridPoint, Scene, Settings, Style};

use crate::compat::scenario::Step;
use crate::util::{self, Findings};

mod picture;
mod vectorcraft;

const SHOTS: &str = "docs/shots.toml";
/// Where generated images live; pages link `images/generated/<id>.png`.
pub const GENERATED: &str = "docs/src/images/generated";
const PHOTOS: &str = "docs/src/images/photos";
/// The kinds of file a photo may be.
const PHOTO_EXTENSIONS: [&str; 3] = ["jpg", "jpeg", "png"];
/// Where `--check` puts the new version of a stale image.
const STALE: &str = "target/shots";
/// The words the alt text of a shot with `cut_jumps` says, so that no picture lets a reader think the machine
/// cuts its jump threads. Read in any case.
pub const CUT_WORDS: &str = "jump threads cut";
/// How near a guide's drawn line keeps to its curves, in millimetres: under a pixel at the largest scale.
const GUIDE_TOLERANCE_MM: f64 = 0.02;

#[derive(Deserialize, Default)]
struct ShotsFile {
    #[serde(default)]
    shot: Vec<Shot>,
}

/// One declared image.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    /// The image's name: `images/generated/<id>.png`, or `images/photos/<id>.<ext>`.
    pub id: String,
    /// How it is made: `stitch`, `picture`, `likeness`, `differential`, `vectorcraft-render`, `vectorcraft-ui` or `photo`.
    pub kind: String,
    /// The alternative text; pages that show the image use it.
    #[serde(default)]
    pub alt: String,
    /// `stitch` shots: the test sheet to draw.
    #[serde(default)]
    pub sheet: Option<String>,
    /// `stitch` shots of a test sheet: only its elements whose ids start with one of these, planned alone, for
    /// a picture of part of the sheet. Without any, the whole sheet.
    #[serde(default)]
    pub elements: Vec<String>,
    /// `stitch` shots: or else a design of the repository, an SVG file or a VectorCraft document, planned
    /// by the engine for the reference machine. `picture` shots: a design whose areas are drawn flat.
    #[serde(default)]
    pub fixture: Option<String>,
    /// `stitch` shots: or else a machine file of the repository (PES, PEC or DST), read as `stitch inspect`
    /// reads it and drawn as the reference machine sews it. Its panels may each set a style.
    #[serde(default)]
    pub file: Option<String>,
    /// `picture` shots: or else a picture drawn in code, by its name, such as `pear`.
    #[serde(default)]
    pub picture: Option<String>,
    /// `likeness` shots: the drawing of the likeness gate, by its name, such as `badge`.
    #[serde(default)]
    pub drawing: Option<String>,
    /// `stitch` shots of a design: one image per panel. Without panels, the design is drawn once, as it is.
    #[serde(default)]
    pub panels: Vec<Panel>,
    /// `stitch` shots of a design: whether it is read as `--auto` reads it, its shapes without settings
    /// digitized automatically.
    #[serde(default)]
    pub auto: bool,
    /// `stitch` shots of a design: the diagnostic codes the plan may report. Any other is an error, so a
    /// picture never shows a design the engine changed without saying so on the page. `picture` shots of a
    /// design: the codes its reader may report.
    #[serde(default)]
    pub allow: Vec<String>,
    /// `stitch` shots: `realistic` (the default), `simple` or `thickness`.
    #[serde(default)]
    pub style: Option<String>,
    /// `stitch` shots of a design: whether the lines of the design that aren't sewn are drawn too, thin and
    /// grey under the stitches: each element's outline, its guide line and its anchor line, and the design's
    /// automatic guides (`REQ-RND-005`).
    #[serde(default)]
    pub guides: bool,
    /// `stitch` shots: whether the design is drawn as it looks once the person has cut its jump threads,
    /// which the reference machine doesn't cut. The alt text must say so ([`CUT_WORDS`]).
    #[serde(default)]
    pub cut_jumps: bool,
    /// `stitch` shots: the part of the design drawn, LEFT, TOP, WIDTH and HEIGHT in millimetres from the hoop's centre, as
    /// `stitch objects --region` takes it (`REQ-RND-007`). All of it when absent.
    #[serde(default)]
    pub region: Option<[f64; 4]>,
    /// `stitch` shots in the thickness style: whether a key is drawn under the picture (`REQ-RND-006`).
    #[serde(default)]
    pub key: bool,
    /// `stitch` shots: the colour of the fabric the design is drawn on, as `#rrggbb`: the style's own when
    /// absent, unbleached cotton or white (`REQ-RND-003`).
    #[serde(default)]
    pub fabric: Option<String>,
    /// `stitch` shots, and `picture` shots of a design: pixels per millimetre (the renderer's default when
    /// absent). `vectorcraft-render` shots: pixels per point, VectorCraft's `--scale` (1 when absent).
    #[serde(default)]
    pub scale: Option<f32>,
    /// `differential` shots: the 2 sides of the picture, each StitchCraft's plan of `fixture` with its
    /// parameters set on every element, labelled with its caption, which says what it is.
    #[serde(default)]
    pub sides: Vec<Panel>,
    /// `photo` shots: the sew-out report.
    #[serde(default)]
    pub report: String,
    /// Shots with panels: how a page lays them out.
    #[serde(default)]
    pub layout: Layout,
    /// VectorCraft shots: the plug-in's modules installed first, as `compat/scenarios/` names them.
    #[serde(default)]
    pub plugins: Vec<String>,
    /// VectorCraft shots: how `vectorcraft-cli` draws the document, in a Level B scenario's steps, without
    /// exports.
    #[serde(default)]
    pub steps: Vec<Step>,
    /// `vectorcraft-ui` shots: the menu bar's title and the rows pressed after it. The picture shows the
    /// menus open.
    #[serde(default)]
    pub menu: Vec<String>,
    /// `vectorcraft-ui` shots: the stitch family whose effect's row is pressed last. The picture shows its
    /// dialog, whose labels are checked against the module's parameters.
    #[serde(default)]
    pub dialog: Option<String>,
    /// `vectorcraft-ui` shots: the panel whose row of the Window menu `menu` presses. The picture shows the
    /// panel at its default width, and the window probe checks that its rows carry the names of the
    /// document's shapes.
    #[serde(default)]
    pub panel: Option<String>,
    /// `vectorcraft-ui` shots: commands VectorCraft's window runs over its control channel before `menu`,
    /// for what a person does with a click the accessibility tree doesn't reach, such as the Layers panel's
    /// triangles (`ui.layersExpand`).
    #[serde(default)]
    pub commands: Vec<Step>,
    /// VectorCraft shots: `stitch plan`'s arguments, which trace a picture of the repository with the pinned
    /// `vectorcraft-cli` and name its shapes, as a person traces one (`--traced FILE`). The shot's document
    /// is then the traced one, opened, with `steps` after it.
    #[serde(default)]
    pub stitch: Vec<String>,
    /// `vectorcraft-render` shots: a file of the repository the document is kept as, for pages that sew
    /// it. `cargo xtask shots --vectorcraft` writes it while it sews otherwise than the document drawn.
    #[serde(default)]
    pub document: Option<String>,
}

/// How a page lays out a shot's panels.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    /// Side by side, a column each: for pictures narrow enough to share the page's width.
    #[default]
    Columns,
    /// One under another, each with its caption above it and as wide as the page.
    Rows,
}

/// One panel of a shot: what changes from the design as drawn, and the caption that says so.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Panel {
    /// Shown above the panel and added to its alternative text: "1.5 mm", say.
    pub caption: String,
    /// Parameters set on every element, by their Ink/Stitch keys.
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    /// `stitch` shots of a machine file: the panel's style, the shot's own when absent.
    #[serde(default)]
    pub style: Option<String>,
    /// `stitch` shots of a machine file: only its first stitches, as many as this, as `stitch preview --until` draws them.
    #[serde(default)]
    pub until: Option<usize>,
    /// `stitch` shots of a design read with `auto`: the style of automatic digitizing, `logo` or `photo`,
    /// whose values are set on every automatic element that doesn't set them, after `params`, as
    /// `stitch plan --style` sets them.
    #[serde(default)]
    pub auto_style: Option<String>,
    /// `stitch` shots of a design: threads sewn in the place of others, each as `stitch plan --thread` takes it.
    #[serde(default)]
    pub threads: Vec<String>,
    /// `stitch` shots of a design: the border that makes it a patch, as `stitch plan --patch` takes it.
    #[serde(default)]
    pub patch: Option<String>,
}

impl Shot {
    /// The names of the images this shot makes, without `.png`: its id, or one per panel.
    pub fn images(&self) -> Vec<String> {
        if self.panels.is_empty() { vec![self.id.clone()] } else { (1..=self.panels.len()).map(|n| format!("{}-{n}", self.id)).collect() }
    }

    /// Whether `path` (absolute, under `root`) is one of this shot's images: a generated one in
    /// [`GENERATED`], or the photo in `images/photos/`.
    pub fn declares(&self, root: &Path, path: &Path) -> bool {
        match self.kind.as_str() {
            "photo" => PHOTO_EXTENSIONS.iter().any(|ext| root.join(PHOTOS).join(format!("{}.{ext}", self.id)) == path),
            _ => self.images().iter().any(|name| root.join(GENERATED).join(format!("{name}.png")) == path),
        }
    }
}

/// The declared shots, in file order.
pub fn load(root: &Path) -> Result<Vec<Shot>, String> {
    let file: ShotsFile = toml::from_str(&util::read(&root.join(SHOTS))?).map_err(|e| format!("{SHOTS}: {e}"))?;
    Ok(file.shot)
}

/// `cargo xtask shots`: the `stitch` and `photo` shots, or with `vectorcraft` VectorCraft's.
pub fn run(check_only: bool, vectorcraft: bool) -> Result<(), String> {
    let root = util::root();
    let shots = load(&root)?;
    let mut findings = Findings::default();
    let mut ids = std::collections::BTreeSet::new();
    for shot in &shots {
        if !ids.insert(shot.id.as_str()) {
            findings.error(format!("{SHOTS}: duplicate shot id `{}`", shot.id));
        }
        if shot.alt.trim().is_empty() {
            findings.error(format!("{SHOTS}: shot `{}` needs alt text", shot.id));
        }
        if let Some(problem) = unsaid(shot) {
            findings.error(format!("{SHOTS}: shot `{}`: {problem}", shot.id));
        }
        if vectorcraft {
            continue;
        }
        if matches!(shot.kind.as_str(), "photo" | "stitch" | picture::KIND) {
            for problem in foreign(shot) {
                findings.error(format!("shot `{}`: {problem}", shot.id));
            }
        }
        match shot.kind.as_str() {
            "photo" => {
                let found = PHOTO_EXTENSIONS.iter().any(|ext| root.join(PHOTOS).join(format!("{}.{ext}", shot.id)).is_file());
                if !found {
                    findings.error(format!("photo `{}` is missing from {PHOTOS}/", shot.id));
                }
                if !shot.report.starts_with("https://") {
                    findings.error(format!("photo `{}` must link its sew-out report (`report = \"https://…\"`)", shot.id));
                }
            }
            "stitch" => match stitch(&root, shot) {
                Ok(images) => {
                    for (name, png) in shot.images().iter().zip(&images) {
                        keep(&root, name, png, check_only, &mut findings, Same::Bytes);
                    }
                }
                Err(e) => findings.error(format!("shot `{}`: {e}", shot.id)),
            },
            picture::KIND => match picture::make(&root, shot) {
                Ok(png) => keep(&root, &shot.id, &png, check_only, &mut findings, Same::Bytes),
                Err(e) => findings.error(format!("shot `{}`: {e}", shot.id)),
            },
            crate::likeness::SHOT => match crate::likeness::shot(shot.drawing.as_deref().unwrap_or_default()) {
                Ok(png) => keep(&root, &shot.id, &png, check_only, &mut findings, Same::Bytes),
                Err(e) => findings.error(format!("shot `{}`: {e}", shot.id)),
            },
            crate::conformance::differential::SHOT => {
                let made = differential(&root, shot);
                match made {
                    Ok(png) => keep(&root, &shot.id, &png, check_only, &mut findings, Same::Bytes),
                    Err(e) => findings.error(format!("shot `{}`: {e}", shot.id)),
                }
            }
            vectorcraft::RENDER | vectorcraft::UI => vectorcraft::committed(&root, shot, &mut findings),
            other => findings.error(format!("shot `{}`: unknown kind `{other}`", shot.id)),
        }
    }
    if vectorcraft {
        vectorcraft::run(&root, &shots, check_only, &mut findings);
    }
    let images: std::collections::BTreeSet<String> = shots.iter().flat_map(Shot::images).collect();
    for path in util::files(&root.join(GENERATED), &["png"]) {
        let declared = path.file_stem().and_then(|s| s.to_str()).is_some_and(|stem| images.contains(stem));
        if declared {
            continue;
        }
        if check_only {
            findings.error(format!("{} is not declared in {SHOTS}: declare it or delete it", util::rel(&path)));
        } else if let Err(e) = std::fs::remove_file(&path) {
            findings.error(format!("{}: {e}", util::rel(&path)));
        }
    }
    let verb = if check_only { "current" } else { "regenerated" };
    findings.finish("shots", &format!("{} shots declared, all {verb}", shots.len()))
}

/// What `shot`, a `stitch`, `picture` or `photo` shot, sets that only a VectorCraft shot reads, or only a
/// picture shot.
fn foreign(shot: &Shot) -> Vec<String> {
    let mut found = Vec::new();
    let vectorcraft = !shot.plugins.is_empty() || !shot.steps.is_empty() || !shot.menu.is_empty() || shot.dialog.is_some() || shot.document.is_some();
    if vectorcraft {
        found.push("`plugins`, `steps`, `menu`, `dialog` and `document` are a VectorCraft shot's".to_string());
    }
    if shot.picture.is_some() && shot.kind != picture::KIND {
        found.push("`picture` is a picture shot's".to_string());
    }
    if shot.drawing.is_some() {
        found.push("`drawing` is a likeness shot's".to_string());
    }
    if shot.fabric.is_some() && shot.kind != "stitch" {
        found.push("`fabric` is a stitch shot's".to_string());
    }
    if !shot.sides.is_empty() {
        found.push("`sides` are a differential shot's".to_string());
    }
    if (shot.guides || shot.cut_jumps || shot.key || shot.region.is_some()) && shot.kind != "stitch" {
        found.push("`guides`, `cut_jumps`, `region` and `key` are a stitch shot's".to_string());
    }
    found
}

/// What the alt text of `shot` leaves unsaid that it must say: that its jump threads are cut by hand, when
/// `cut_jumps` draws them so. `cargo xtask shots` and `cargo xtask docs --check` both ask.
pub fn unsaid(shot: &Shot) -> Option<String> {
    let said = shot.alt.to_lowercase().contains(CUT_WORDS);
    (shot.cut_jumps && !said).then(|| {
        format!("`cut_jumps` draws the design with its jump threads cut by hand, which the machine doesn't do: the alt text must say so, with the words \"{CUT_WORDS}\"")
    })
}

/// The fabric colour `colour` names, written `#rrggbb`.
fn fabric(colour: &str) -> Result<Rgb, String> {
    let hex = colour.strip_prefix('#').filter(|hex| hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()));
    let rgb = hex.and_then(|hex| u32::from_str_radix(hex, 16).ok());
    rgb.map(Rgb::from_hex).ok_or_else(|| format!("the fabric colour `{colour}` is not written `#rrggbb`"))
}

/// The PNG files of a `stitch` shot, one per image it makes ([`Shot::images`]).
pub fn stitch(root: &Path, shot: &Shot) -> Result<Vec<Vec<u8>>, String> {
    let scenes = scenes(root, shot)?;
    let styles: Vec<Option<&str>> = if shot.panels.is_empty() {
        vec![shot.style.as_deref()]
    } else {
        shot.panels.iter().map(|panel| panel.style.as_deref().or(shot.style.as_deref())).collect()
    };
    scenes
        .iter()
        .zip(styles)
        .map(|(scene, style)| {
            let settings = settings(shot, style)?;
            scene.render(settings, &mut Budget::DEFAULT.meter()).map(|image| image.png).map_err(|e| e.to_string())
        })
        .collect()
}

/// How a `stitch` shot draws a picture in `style`, or the realistic style when it names none.
fn settings(shot: &Shot, style: Option<&str>) -> Result<Settings, String> {
    let name = style.unwrap_or(Style::Realistic.name());
    let style = Style::from_name(name).ok_or_else(|| format!("unknown style `{name}` (known: realistic, simple, thickness)"))?;
    let scale = shot.scale.unwrap_or(Settings::DEFAULT_SCALE);
    let settings = Settings::new(style, scale)
        .ok_or_else(|| format!("scale {scale} is outside {} to {} pixels per millimetre", Settings::MIN_SCALE, Settings::MAX_SCALE))?;
    let settings = match shot.fabric.as_deref() {
        Some(colour) => settings.on(fabric(colour)?),
        None => settings,
    };
    if shot.key { settings.keyed().ok_or_else(|| "only a thickness picture has a key (`style = \"thickness\"`)".to_string()) } else { Ok(settings) }
}

/// The scenes of a `stitch` shot, one per image it makes: its plans as the machine they are for sews them,
/// with the jump threads cut by hand when it says `cut_jumps`, and its design's guides when it says `guides`.
fn scenes(root: &Path, shot: &Shot) -> Result<Vec<Scene>, String> {
    // Each picture shows what the machine its plan is for sews: the sheet's hoop, or the reference machine.
    let (plans, machine) = match (shot.sheet.as_deref(), shot.fixture.as_deref()) {
        // A sheet is drawn as it is: panels would name images that are never drawn.
        (Some(_), None) if !shot.panels.is_empty() => return Err("a test sheet is drawn as it is: panels are for designs (`fixture`)".to_string()),
        // TS-15 is a font's sample, which xtask draws (`crate::ts15`), and has no elements to pick.
        (Some(crate::ts15::ID), None) if shot.elements.is_empty() => (crate::ts15::plans()?, REFERENCE),
        (Some(id), None) => {
            let sheet = testsheets::find(id).ok_or_else(|| format!("there is no test sheet `{id}`"))?;
            (vec![part(sheet, shot)?], sheet.profile)
        }
        (None, Some(_)) if !shot.elements.is_empty() => return Err("`elements` picks a test sheet's elements: a design is drawn whole".to_string()),
        (None, Some(_)) if shot.panels.iter().any(|panel| panel.until.is_some()) => {
            return Err("`until` is for a machine file (`file`), whose stitches have a number".to_string());
        }
        (None, Some(fixture)) => (designs(root, fixture, shot)?, REFERENCE),
        (None, None) if shot.file.is_some() => (read_file(root, shot)?, REFERENCE),
        _ => return Err("a stitch shot names a test sheet (`sheet = \"TS-01\"`) or a design (`fixture = \"…\"`)".to_string()),
    };
    let guides = if shot.guides { guides(&drawn(root, shot)?)? } else { Vec::new() };
    plans
        .iter()
        .map(|plan| {
            let mut scene = Scene::of(plan, machine.trims, &mut Budget::DEFAULT.meter()).map_err(|e| e.to_string())?;
            if shot.cut_jumps {
                for hole in scene.holes.iter_mut().filter(|hole| hole.arrival == Arrival::Loose) {
                    hole.arrival = Arrival::Cut;
                }
            }
            scene.guides.clone_from(&guides);
            framed(scene, shot.region)
        })
        .collect()
}

/// `scene` with only the part `region` names drawn, all of it without one.
fn framed(scene: Scene, region: Option<[f64; 4]>) -> Result<Scene, String> {
    let Some([left, top, width, height]) = region else { return Ok(scene) };
    let corner = |x: f64, y: f64| Point::new(x, y).map_err(|e| format!("`region`: {e}"));
    let area = Rect::around([corner(left, top)?, corner(left + width, top + height)?]).ok_or("`region` is no area")?;
    scene.framed(area).map_err(|e| e.to_string())
}

/// The plan of a `stitch` shot's machine file, read as `stitch inspect` reads it, once for each image the
/// shot makes. Its panels may set a style and `until`, and nothing else: a file has no elements to set parameters on.
fn read_file(root: &Path, shot: &Shot) -> Result<Vec<StitchPlan>, String> {
    let file = shot.file.as_deref().ok_or("a stitch shot of a machine file names it (`file = \"…\"`)")?;
    if shot.panels.iter().any(|panel| !panel.params.is_empty()) || shot.guides || !shot.elements.is_empty() || shot.auto {
        return Err(format!(
            "{file}: a machine file has no elements: its panels set only a style and `until`, and it takes no `guides`, `elements` or `auto`"
        ));
    }
    let decoded = stitchcraft_formats::decode(&util::read_bytes(&root.join(file))?).map_err(|e| format!("{file}: {e}"))?;
    if shot.panels.is_empty() {
        return Ok(vec![decoded.plan]);
    }
    let until = |panel: &Panel| panel.until.map_or_else(|| decoded.plan.clone(), |last| sewn_until(&decoded.plan, last));
    Ok(shot.panels.iter().map(until).collect())
}

/// The design a `stitch` shot draws, as read, before planning: the test sheet's, or the part of it the shot
/// picks, or the fixture's.
fn drawn(root: &Path, shot: &Shot) -> Result<Design, String> {
    match (shot.sheet.as_deref(), shot.fixture.as_deref()) {
        (Some(crate::ts15::ID), _) => {
            crate::ts15::drawn()?.sheets.into_iter().next().map(|sheet| sheet.design).ok_or_else(|| "TS-15 has no sheet".to_string())
        }
        (Some(id), _) => picked(testsheets::find(id).ok_or_else(|| format!("there is no test sheet `{id}`"))?, shot),
        (None, Some(fixture)) => {
            let bytes = util::read_bytes(&root.join(fixture))?;
            let reading = stitchcraft_engine::design::Reading { auto: shot.auto, ..Default::default() };
            Ok(Source::of(Path::new(fixture)).read(&bytes, reading).map_err(|d| format!("{fixture}: {d}"))?.0)
        }
        (None, None) => Err("a stitch shot names a test sheet (`sheet = \"TS-01\"`) or a design (`fixture = \"…\"`)".to_string()),
    }
}

/// The lines of `design` that aren't sewn, on the machine's grid (`REQ-RND-005`): each element's outline,
/// then its guide line and its anchor line, and after the elements the design's automatic guides.
fn guides(design: &Design) -> Result<Vec<Vec<GridPoint>>, String> {
    let outline = |shape: &Shape| match shape {
        Shape::Stroke { path, .. } | Shape::Fill { path, .. } => path.clone(),
    };
    let mut paths: Vec<Outline> = Vec::new();
    for element in design.elements() {
        paths.push(outline(&element.shape));
        paths.extend(element.hints.guide.iter().map(|guide| guide.path.clone()));
        paths.extend(element.hints.anchor.iter().cloned());
    }
    paths.extend(design.guides.iter().map(|mark| outline(&mark.shape)));
    let mut meter = Budget::DEFAULT.meter();
    let mut lines = Vec::new();
    for path in &paths {
        for piece in stroke::flatten(path, GUIDE_TOLERANCE_MM, &mut meter).map_err(|e| e.to_string())?.pieces {
            let line = piece.points.iter().map(|point| point.to_tenths().map(|(x, y)| GridPoint { x, y }));
            lines.push(line.collect::<Option<Vec<_>>>().ok_or("a guide lies off the machine's grid")?);
        }
    }
    Ok(lines)
}

/// The plan of `sheet`, or of the part of it the elements of `shot` pick, planned as the sheet is planned, and
/// saying only the diagnostic codes `shot` allows.
fn part(sheet: &testsheets::TestSheet, shot: &Shot) -> Result<StitchPlan, String> {
    let id = sheet.id;
    if shot.elements.is_empty() {
        return sheet.plan().map_err(|e| format!("{id} could not be drawn: {e}"));
    }
    let part = picked(sheet, shot)?;
    let outcome = stitchcraft_engine::plan(&part, sheet.profile, &Budget::DEFAULT);
    let said: Vec<String> =
        outcome.diagnostics.iter().filter(|d| !shot.allow.iter().any(|code| code == d.code.id())).map(ToString::to_string).collect();
    if !said.is_empty() {
        return Err(format!("{id}: {}", said.join("; ")));
    }
    outcome.plan.ok_or_else(|| format!("{id}'s elements {} have no plan", shot.elements.join(", ")))
}

/// The design of `sheet`, or the part of it whose elements' ids start as one of `shot`'s `elements` say.
fn picked(sheet: &testsheets::TestSheet, shot: &Shot) -> Result<Design, String> {
    let id = sheet.id;
    let what = if shot.elements.is_empty() { "no design to take guides from" } else { "no elements to pick" };
    let design = sheet.design().ok_or_else(|| format!("{id} is drawn stitch by stitch, and has {what}"))?;
    let design = design.map_err(|e| format!("{id} could not be drawn: {e}"))?;
    if shot.elements.is_empty() {
        return Ok(design);
    }
    let picked: Vec<Element> = design
        .elements()
        .iter()
        .filter(|element| shot.elements.iter().any(|start| element.id.as_str().starts_with(start.as_str())))
        .cloned()
        .collect();
    if picked.is_empty() {
        return Err(format!("{id} has no element whose id starts with {}", shot.elements.join(" or ")));
    }
    Design::new(picked, design.settings).map_err(|d| format!("{id}: {d}"))
}

/// The picture of a `differential` shot: its 2 `sides`, StitchCraft's plans of its `fixture`, laid out as
/// the differential lays out a case ([`crate::conformance::differential::example`]).
fn differential(root: &Path, shot: &Shot) -> Result<Vec<u8>, String> {
    let fixture = shot.fixture.as_deref().ok_or("a differential shot names its design, `fixture`")?;
    let [first, second] = shot.sides.as_slice() else {
        return Err("a differential shot has 2 `sides`, each a caption and parameters".to_string());
    };
    let plans = planned(root, fixture, shot, &shot.sides)?;
    let [first_plan, second_plan] = plans.as_slice() else { return Err(format!("{fixture}: not 2 plans")) };
    let title = Path::new(fixture).file_name().and_then(|name| name.to_str()).unwrap_or(fixture);
    crate::conformance::differential::example(title, (&first.caption, first_plan), (&second.caption, second_plan))
}

/// The plans of the design in `fixture`, read as `stitch plan` reads it: one per panel of `shot`, each with
/// its panel's parameters set on every element, or the design as it is without panels.
fn designs(root: &Path, fixture: &str, shot: &Shot) -> Result<Vec<StitchPlan>, String> {
    let unchanged = [Panel::default()];
    planned(root, fixture, shot, if shot.panels.is_empty() { &unchanged[..] } else { &shot.panels[..] })
}

/// The plans of the design in `fixture` for `shot`, one per panel of `panels`, each with its parameters set
/// on every element.
fn planned(root: &Path, fixture: &str, shot: &Shot, panels: &[Panel]) -> Result<Vec<StitchPlan>, String> {
    let bytes = util::read_bytes(&root.join(fixture))?;
    let reading = stitchcraft_engine::design::Reading { auto: shot.auto, ..Default::default() };
    let (read, warnings) = Source::of(Path::new(fixture)).read(&bytes, reading).map_err(|d| format!("{fixture}: {d}"))?;
    panels
        .iter()
        .map(|panel| {
            let elements: Vec<Element> = read
                .elements()
                .iter()
                .cloned()
                .map(|mut element| {
                    for (key, value) in &panel.params {
                        element.params.set(key.as_str(), value.as_str());
                    }
                    element
                })
                .collect();
            let mut design = Design::new(elements, read.settings).map_err(|d| format!("{fixture}: {d}"))?.automatic_with(&styled(panel)?);
            design.marks.clone_from(&read.marks);
            design.guides.clone_from(&read.guides);
            design.patch = panel.patch.as_deref().map(|patch| patch::asked(patch)?.on(REFERENCE.palette.palette())).transpose()?;
            let outcome = stitchcraft_engine::plan(&design, REFERENCE, &Budget::DEFAULT);
            let said: Vec<String> = warnings
                .iter()
                .chain(&outcome.diagnostics)
                .filter(|d| !shot.allow.iter().any(|code| code == d.code.id()))
                .map(ToString::to_string)
                .collect();
            if !said.is_empty() {
                return Err(format!("{fixture} {}: {}", panel.caption, said.join("; ")));
            }
            let plan = outcome.plan.ok_or_else(|| format!("{fixture} {} has no plan", panel.caption))?;
            let asked = panel.threads.iter().map(|thread| rethread::asked(thread)).collect::<Result<Vec<_>, _>>()?;
            match rethread::rethreaded(plan, &rethread::on(&asked, REFERENCE.palette.palette())?, REFERENCE.trims) {
                (plan, said) if said.is_empty() => Ok(plan),
                (_, said) => Err(format!("{fixture} {}: {}", panel.caption, said.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))),
            }
        })
        .collect()
}

/// The settings that `panel`'s style of automatic digitizing sets, as `stitch plan --style` names it: none
/// without one, and an error for a name that is no style.
fn styled(panel: &Panel) -> Result<Vec<(String, String)>, String> {
    let Some(name) = panel.auto_style.as_deref() else { return Ok(Vec::new()) };
    let preset = PRESETS.iter().find(|preset| preset.name == name).ok_or_else(|| format!("{}: `{name}` isn't a style", panel.caption))?;
    Ok(preset.values.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect())
}

/// How a new picture is the same as the committed one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Same {
    /// Byte for byte: our renderer's pictures.
    Bytes,
    /// Within VectorCraft's tolerance ([`vectorcraft::close`]): VectorCraft's pictures.
    Close,
}

/// Writes `png` as shot `id`, or with `check_only` compares it with the committed file, unless the committed
/// file is the `same`.
fn keep(root: &Path, id: &str, png: &[u8], check_only: bool, findings: &mut Findings, same: Same) {
    let path = root.join(GENERATED).join(format!("{id}.png"));
    let file = util::rel(&path);
    let current = std::fs::read(&path).ok();
    let kept = current.as_deref().is_some_and(|current| match same {
        Same::Bytes => current == png,
        Same::Close => vectorcraft::close(current, png),
    });
    if kept {
        return;
    }
    if !check_only {
        let written = std::fs::create_dir_all(root.join(GENERATED)).and_then(|()| std::fs::write(&path, png));
        match written {
            Ok(()) => println!("updated {file}"),
            Err(e) => findings.error(format!("{file}: {e}")),
        }
        return;
    }
    let fresh = root.join(STALE).join(format!("{id}.png"));
    let kept = std::fs::create_dir_all(root.join(STALE)).and_then(|()| std::fs::write(&fresh, png)).is_ok();
    let new = if kept { format!(" (the new one is {})", util::rel(&fresh)) } else { String::new() };
    let what = if current.is_some() { "is stale" } else { "is missing" };
    let command = if same == Same::Close { "cargo xtask shots --vectorcraft" } else { "cargo xtask shots" };
    findings.error(format!("{file} {what}{new}: run `{command}`, or add the `docs:refresh-shots` label to the pull request"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `stitch` shot `probe` of `sheet` or `fixture`, with `panels` that each set one length.
    fn probe(sheet: Option<&str>, fixture: Option<&str>, lengths: &[&str]) -> Shot {
        let panels = lengths
            .iter()
            .map(|length| Panel {
                caption: format!("{length} mm"),
                params: BTreeMap::from([("running_stitch_length_mm".to_string(), (*length).to_string())]),
                ..Panel::default()
            })
            .collect();
        Shot {
            id: "probe".to_string(),
            kind: "stitch".to_string(),
            alt: "A probe".to_string(),
            sheet: sheet.map(str::to_string),
            elements: Vec::new(),
            fixture: fixture.map(str::to_string),
            file: None,
            picture: None,
            drawing: None,
            panels,
            auto: false,
            allow: Vec::new(),
            style: Some("simple".to_string()),
            guides: false,
            cut_jumps: false,
            region: None,
            key: false,
            fabric: None,
            scale: Some(2.0),
            sides: Vec::new(),
            report: String::new(),
            layout: Layout::Columns,
            plugins: Vec::new(),
            steps: Vec::new(),
            menu: Vec::new(),
            dialog: None,
            panel: None,
            commands: Vec::new(),
            stitch: Vec::new(),
            document: None,
        }
    }

    #[test]
    fn a_stitch_or_photo_shot_sets_no_vectorcraft_field() {
        let shot = |toml: &str| -> Shot { toml::from_str(&format!("id = \"probe\"\nalt = \"A probe\"\n{toml}")).unwrap() };
        let refused = "`plugins`, `steps`, `menu`, `dialog` and `document` are a VectorCraft shot's";
        assert_eq!(foreign(&shot("kind = \"stitch\"\nmenu = [\"Effect\"]")), [refused]);
        assert_eq!(foreign(&shot("kind = \"photo\"\nsteps = [{ cmd = \"select.all\" }]")), [refused]);
        assert_eq!(foreign(&shot("kind = \"picture\"\nplugins = [\"fill\"]")), [refused]);
        assert!(foreign(&shot("kind = \"stitch\"\nfixture = \"docs/fixtures/wave.svg\"")).is_empty());
        assert_eq!(foreign(&shot("kind = \"stitch\"\npicture = \"pear\"")), ["`picture` is a picture shot's"]);
        assert_eq!(foreign(&shot("kind = \"stitch\"\ndrawing = \"badge\"")), ["`drawing` is a likeness shot's"]);
        assert!(foreign(&shot("kind = \"picture\"\npicture = \"pear\"")).is_empty());
        assert_eq!(foreign(&shot("kind = \"picture\"\npicture = \"pear\"\nfabric = \"#000000\"")), ["`fabric` is a stitch shot's"]);
        assert!(foreign(&shot("kind = \"stitch\"\nsheet = \"TS-01\"\nfabric = \"#000000\"")).is_empty());
    }

    #[test]
    fn a_stitch_shot_is_drawn_on_the_fabric_it_names() {
        // The corner of a picture, which no thread reaches, has the fabric's colour: the style's own, white
        // for the simple style, unless the shot names one (`REQ-RND-003`).
        let root = util::root();
        let corner = |colour: Option<&str>| {
            let shot = Shot { fabric: colour.map(str::to_string), ..probe(Some("TS-01"), None, &[]) };
            let image = stitch(&root, &shot)?.remove(0);
            let pixel = tiny_skia::Pixmap::decode_png(&image).map_err(|e| e.to_string())?.pixel(0, 0).ok_or("no pixel")?;
            Ok::<_, String>((pixel.red(), pixel.green(), pixel.blue()))
        };
        assert_eq!(corner(None), Ok((255, 255, 255)));
        assert_eq!(corner(Some("#000000")), Ok((0, 0, 0)));
        assert_eq!(corner(Some("#1a2B3c")), Ok((0x1a, 0x2b, 0x3c)));
        for bad in ["black", "000000", "#00000", "#0000000", "#00000g", "#+00000"] {
            assert_eq!(corner(Some(bad)), Err(format!("the fabric colour `{bad}` is not written `#rrggbb`")));
        }
    }

    #[test]
    fn a_panel_digitizes_in_the_style_it_names_as_stitch_plan_style_does() {
        let panel = |style: Option<&str>| Panel { caption: "probe".to_string(), auto_style: style.map(str::to_string), ..Panel::default() };
        assert_eq!(styled(&panel(None)), Ok(Vec::new()));
        let photo = PRESETS.iter().find(|preset| preset.name == "photo").unwrap();
        let set: Vec<(String, String)> = photo.values.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
        assert_eq!(styled(&panel(Some("photo"))), Ok(set));
        assert_eq!(styled(&panel(Some("fur"))), Err("probe: `fur` isn't a style".to_string()));
        // Both styles sew the sky of a layered picture, a ground of its own colour (`REQ-AUTO-269`), and lay the rows of its areas otherwise.
        let shot = Shot {
            auto: true,
            allow: [
                "SC-I0901", "SC-I0912", "SC-W0906", "SC-I0908", "SC-I0904", "SC-I0909", "SC-I0504", "SC-W0913", "SC-I1119", "SC-I0923", "SC-I0915",
                "SC-I0907", "SC-I0902", "SC-I0931", "SC-I0933",
            ]
            .map(str::to_string)
            .to_vec(),
            ..probe(None, Some("docs/fixtures/layered-landscape.svg"), &[])
        };
        let plans = planned(&util::root(), "docs/fixtures/layered-landscape.svg", &shot, &[panel(Some("logo")), panel(Some("photo"))]).unwrap();
        let [logo, photo] = plans.as_slice() else { panic!("2 plans") };
        let points = |plan: &StitchPlan| plan.stitches().map(|stitch| stitch.at).collect::<Vec<_>>();
        assert_ne!(points(photo), points(logo));
    }

    #[test]
    fn a_shot_draws_every_image_it_names_and_a_test_sheet_takes_no_panels() {
        let root = util::root();
        let design = probe(None, Some("docs/fixtures/wave.svg"), &["1.5", "4"]);
        assert_eq!(stitch(&root, &design).unwrap().len(), design.images().len());
        // A test sheet is drawn as it is: panels would name images that are never drawn.
        let sheet = stitch(&root, &probe(Some("TS-01"), None, &["1.5", "4"]));
        assert!(sheet.as_ref().is_err_and(|e| e.contains("panels")), "{sheet:?}");
    }

    #[test]
    fn a_shot_of_a_sheet_s_elements_plans_those_alone() {
        let root = util::root();
        // Each part leaves out needle points too near the one before, as docs/shots.toml allows its shots to.
        let allow = vec!["SC-I0504".to_string()];
        let part = |starts: &[&str]| Shot {
            elements: starts.iter().map(ToString::to_string).collect(),
            allow: allow.clone(),
            ..probe(Some("TS-17C"), None, &[])
        };
        // TS-17C's letters alone, as drawn and routed, and its lines alone: each a picture of its own.
        let (letters, lines) = (stitch(&root, &part(&["ts17c:drawn:", "ts17c:routed:"])).unwrap(), stitch(&root, &part(&["ts17c:lines-"])).unwrap());
        assert!(letters.len() == 1 && lines.len() == 1 && letters != lines);
        let picked = |starts: &[&str]| part_of("TS-17C", &part(starts)).unwrap().stitches().count();
        assert!(picked(&["ts17c:drawn:"]) < picked(&["ts17c:drawn:", "ts17c:routed:"]));
        for (bad, why) in [
            (part(&["ts17c:nothing"]), "no element whose id starts with ts17c:nothing"),
            (Shot { elements: vec!["a".into()], ..probe(Some("TS-01"), None, &[]) }, "stitch by stitch"),
        ] {
            let refused = stitch(&root, &bad);
            assert!(refused.as_ref().is_err_and(|e| e.contains(why)), "{refused:?}");
        }
        let fixture = Shot { elements: vec!["e".into()], ..probe(None, Some("docs/fixtures/wave.svg"), &[]) };
        assert!(stitch(&root, &fixture).is_err_and(|e| e.contains("`elements` picks a test sheet's elements")));
    }

    /// A probe of `fixture`, drawn as it is with the shot's options in `toml`.
    fn option(fixture: &str, toml: &str) -> Shot {
        let shot: Shot = toml::from_str(&format!("id = \"probe\"\nkind = \"stitch\"\nalt = \"A probe\"\n{toml}")).unwrap();
        Shot { fixture: Some(fixture.to_string()), ..shot }
    }

    #[test]
    fn a_shot_plans_its_design_with_the_marks_and_guides_drawn_in_it() {
        let shot = |allow: &str| -> Shot {
            toml::from_str(&format!("id = \"probe\"\nkind = \"stitch\"\nalt = \"A probe\"\nauto = true\nallow = [{allow}]")).unwrap()
        };
        let refused = |fixture: &str| designs(&util::root(), fixture, &shot("")).unwrap_err();
        assert!(refused("docs/fixtures/keep-marks.svg").contains("SC-I0916"), "the mark keeps an eye");
        assert!(refused("docs/fixtures/guide-leaves.svg").contains("SC-I0918"), "the guide steers a leaf");
    }

    #[test]
    fn req_rnd_005_a_shot_with_guides_draws_its_design_s_unsewn_lines() {
        let root = util::root();
        let ripple = "params = { stroke_method = \"ripple_stitch\", line_count = \"4\" }";
        let panel = format!("panels = [{{ caption = \"Ripple\", {ripple} }}]");
        let plain = scenes(&root, &option("docs/fixtures/ripple-guide.svg", &panel)).unwrap();
        let guided = scenes(&root, &option("docs/fixtures/ripple-guide.svg", &format!("guides = true\n{panel}"))).unwrap();
        // Off by default; on, the wave's own line and its guide line, which isn't sewn.
        assert!(plain[0].guides.is_empty());
        assert_eq!(guided[0].guides.len(), 2);
        assert_eq!(guided[0].holes, plain[0].holes);
        // The guide is the arch from (8, 29) to (40, 29) mm, whose top lies at 9.5 mm.
        let arch = &guided[0].guides[1];
        assert_eq!((arch.first(), arch.last()), (Some(&GridPoint { x: 80, y: 290 }), Some(&GridPoint { x: 400, y: 290 })));
        let top = arch.iter().map(|p| p.y).min().unwrap();
        assert!((94..=96).contains(&top), "{top}");
        // A satin's rails and rungs, each a line of its own, and a fill's outline, closed.
        let satin = scenes(&root, &option("docs/fixtures/ripple-satin-guide.svg", &format!("guides = true\n{panel}"))).unwrap();
        assert!(satin[0].guides.len() >= 4, "{}", satin[0].guides.len());
        let fill = scenes(&root, &option("docs/fixtures/fill.svg", "guides = true")).unwrap();
        assert!(fill[0].guides.iter().all(|line| line.len() > 2 && line.first() == line.last()));
        // A test sheet drawn stitch by stitch has no design to take guides from.
        let sheet = Shot { guides: true, ..probe(Some("TS-01"), None, &[]) };
        assert!(scenes(&root, &sheet).is_err_and(|e| e.contains("no design")));
    }

    #[test]
    fn req_rnd_006_a_thickness_shot_can_have_a_key_and_no_other_can() {
        let root = util::root();
        let thickness = |key: &str| stitch(&root, &option("docs/fixtures/wave.svg", &format!("style = \"thickness\"\nscale = 4.0\n{key}")));
        let size = |png: &[u8]| tiny_skia::Pixmap::decode_png(png).map(|p| (p.width(), p.height())).unwrap();
        let (plain, keyed) = (thickness("").unwrap(), thickness("key = true").unwrap());
        let ((w, h), (kw, kh)) = (size(&plain[0]), size(&keyed[0]));
        assert!(w == kw && kh > h, "{w}×{h} and {kw}×{kh}");
        for style in ["realistic", "simple"] {
            let refused = stitch(&root, &option("docs/fixtures/wave.svg", &format!("style = \"{style}\"\nkey = true")));
            assert!(refused.is_err_and(|e| e.contains("only a thickness picture has a key")), "{style}");
        }
    }

    #[test]
    fn a_shot_with_its_jump_threads_cut_says_so() {
        let root = util::root();
        let allow = "auto = true\nallow = [\"SC-I0901\", \"SC-I0912\", \"SC-I0923\", \"SC-I0907\", \"SC-I0904\", \"SC-I0908\", \"SC-I0909\", \"SC-I0504\", \"SC-W0913\", \"SC-I1119\", \"SC-I0931\"]";
        let loose = |scene: &Scene| scene.holes.iter().filter(|hole| hole.arrival == Arrival::Loose).count();
        let carried = scenes(&root, &option("docs/fixtures/rules.svg", allow)).unwrap();
        let cut = scenes(&root, &option("docs/fixtures/rules.svg", &format!("cut_jumps = true\n{allow}"))).unwrap();
        // The reference machine carries the thread loose between the shapes; cut by hand, none is.
        assert!(loose(&carried[0]) > 0);
        assert_eq!(loose(&cut[0]), 0);
        let joined = |scene: &Scene| scene.holes.iter().map(|hole| (hole.at, hole.arrival == Arrival::Sewn)).collect::<Vec<_>>();
        assert_eq!(joined(&carried[0]), joined(&cut[0]));
        // Its alternative text must say so.
        let quiet = Shot { cut_jumps: true, ..probe(None, Some("docs/fixtures/wave.svg"), &[]) };
        assert!(unsaid(&quiet).is_some_and(|e| e.contains("\"jump threads cut\"")));
        assert_eq!(unsaid(&Shot { alt: "A wave, its Jump threads cut by hand".to_string(), ..quiet.clone() }), None);
        assert_eq!(unsaid(&Shot { cut_jumps: false, ..quiet }), None);
    }

    #[test]
    fn the_drawing_options_are_a_stitch_shot_s() {
        let shot = |toml: &str| -> Shot { toml::from_str(&format!("id = \"probe\"\nalt = \"A probe\"\n{toml}")).unwrap() };
        let refused = "`guides`, `cut_jumps`, `region` and `key` are a stitch shot's";
        for option in ["guides = true", "cut_jumps = true", "key = true"] {
            assert_eq!(foreign(&shot(&format!("kind = \"picture\"\npicture = \"pear\"\n{option}"))), [refused], "{option}");
            assert_eq!(foreign(&shot(&format!("kind = \"photo\"\n{option}"))), [refused], "{option}");
            assert!(foreign(&shot(&format!("kind = \"stitch\"\n{option}"))).is_empty(), "{option}");
        }
    }

    #[test]
    fn a_differential_shot_s_sides_are_its_own_and_are_2() {
        let shot = |toml: &str| -> Shot { toml::from_str(&format!("id = \"probe\"\nalt = \"A probe\"\n{toml}")).unwrap() };
        let sides = "sides = [{ caption = \"angle 0\", params = { angle = \"0\" } }, { caption = \"angle 90\", params = { angle = \"90\" } }]";
        assert_eq!(foreign(&shot(&format!("kind = \"stitch\"\n{sides}"))), ["`sides` are a differential shot's"]);
        assert!(foreign(&shot("kind = \"stitch\"")).is_empty());
        let root = util::root();
        let drawn = differential(&root, &shot(&format!("kind = \"differential\"\nfixture = \"docs/fixtures/fill.svg\"\n{sides}"))).unwrap();
        assert!(tiny_skia::Pixmap::decode_png(&drawn).is_ok());
        let one = "sides = [{ caption = \"angle 0\" }]";
        assert!(
            differential(&root, &shot(&format!("kind = \"differential\"\nfixture = \"docs/fixtures/fill.svg\"\n{one}")))
                .unwrap_err()
                .contains("2 `sides`")
        );
        assert!(differential(&root, &shot(&format!("kind = \"differential\"\n{sides}"))).unwrap_err().contains("`fixture`"));
    }

    /// The plan [`part`] gives of the sheet `id` for `shot`.
    fn part_of(id: &str, shot: &Shot) -> Result<StitchPlan, String> {
        part(testsheets::find(id).unwrap(), shot)
    }
}
