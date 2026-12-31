//! `cargo xtask extension PLATFORM --stitch FILE OUT`: the folder that is packed into StitchCraft's desktop
//! extension, one file that a person opens to add `stitch mcp` to Claude's desktop app.
//!
//! **Why.** Adding an MCP server by hand means installing 2 programs and writing a JSON entry with their paths. An
//! extension is an MCP Bundle (`.mcpb`), a zip of the programs with a `manifest.json`. The app asks for the 2 folders and does the rest
//! (`docs/src/user/how-to/use-stitch-from-a-program.md`).
//!
//! **What is in it.** `server/` has `stitch`, built for the platform. `vectorcraft/` has VectorCraft's `vectorcraft-cli`, which traces
//! pictures, with its licences, from the archive of the stable release that `compat/vectorcraft.toml` pins, so the versions of the 2
//! programs are ones the compatibility gate has passed together. `licences/` has those of the crates and models inside `stitch`.
//!
//! **What isn't written twice.** The manifest's tools are the server's own list, its version is the workspace's, and the icon is
//! `icon.svg` as `stitch` sews it.
//!
//! **Why a folder and not the file.** The `mcpb` tool packs it, checks the manifest against the format's schema and keeps the programs'
//! permission to run. `.github/workflows/extension.yml` does so, and then starts the packed server on macOS and on Windows.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use clap::{Parser as _, ValueEnum};
use serde_json::{Value, json};
use stitchcraft_cli::cli::Cli;
use stitchcraft_cli::commands::mcp::{folders, tools};

use crate::compat::{self, release};
use crate::util;

/// The drawing the icon sews.
const ICON: &str = "apps/stitchcraft-cli/extension/icon.svg";
/// The manifest's version of the format, which `mcpb` checks it against.
const FORMAT: &str = "0.3";
/// How far the icon's round patch reaches from its middle, as a part of the picture's width: past it, the cloth is left out.
const PATCH: f32 = 0.475;

/// The systems the extension and the simple app (`installer.rs`) are packed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Platform {
    /// Apple's processors and Intel's.
    Macos,
    /// x64.
    Windows,
}

impl Platform {
    /// The platform's name in a manifest.
    const fn id(self) -> &'static str {
        match self {
            Platform::Macos => "darwin",
            Platform::Windows => "win32",
        }
    }

    /// What a program's file name ends with.
    pub const fn suffix(self) -> &'static str {
        match self {
            Platform::Macos => "",
            Platform::Windows => ".exe",
        }
    }

    const fn archive(self) -> release::Kind {
        match self {
            Platform::Macos => release::Kind::MacCli,
            Platform::Windows => release::Kind::Windows,
        }
    }
}

/// Writes the extension's folder for `platform` to `out`, which must not exist, around the program `stitch`.
pub fn run(platform: Platform, stitch: &Path, out: &Path) -> Result<(), String> {
    if out.exists() {
        return Err(format!("{} is there already", util::rel(out)));
    }
    copy(stitch, &out.join("server").join(format!("stitch{}", platform.suffix())))?;
    vectorcraft(platform, &out.join("vectorcraft"))?;
    licences(&out.join("licences"), &[CLI])?;
    write(&out.join("icon.png"), &icon()?)?;
    let manifest = serde_json::to_string_pretty(&manifest(platform)).map_err(|e| format!("the manifest: {e}"))?;
    write(&out.join("manifest.json"), format!("{manifest}\n").as_bytes())?;
    println!("extension: {} is ready to pack", util::rel(out));
    Ok(())
}

/// Writes to `out` VectorCraft's command line for `platform`, with its licences, and gives the program's path there.
pub fn vectorcraft(platform: Platform, out: &Path) -> Result<PathBuf, String> {
    let pins = compat::load_pins()?;
    let release = release::fetch(compat::pinned_tag(&pins, "stable"), platform.archive())?;
    for file in util::every_file(&release.root) {
        let inside = file.strip_prefix(&release.root).map_err(|e| format!("{}: {e}", util::rel(&file)))?;
        if is_wanted(inside) {
            copy(&file, &out.join(inside))?;
        }
    }
    let program = out.join(format!("vectorcraft-cli{}", platform.suffix()));
    if program.is_file() { Ok(program) } else { Err(format!("{} holds no {}", util::rel(&release.root), util::rel(&program))) }
}

/// Whether a file of VectorCraft's archive goes into the extension: the command line and every licence and notice, and neither the app,
/// which is twice as large, nor what is about the app.
fn is_wanted(inside: &Path) -> bool {
    !["vectorcraft.exe", "portable.txt", "README.md"].iter().any(|name| inside == Path::new(name))
}

/// The extension's `manifest.json`.
fn manifest(platform: Platform) -> Value {
    let suffix = platform.suffix();
    let server = format!("server/stitch{suffix}");
    let folder = |title: &str, description: &str| json!({ "type": "directory", "title": title, "description": description, "required": true });
    let tools: Vec<Value> = std::iter::once(folders::json())
        .chain(tools::all().iter().map(tools::Tool::json))
        .map(|tool| json!({ "name": tool["name"], "description": tool["description"] }))
        .collect();
    json!({
        "manifest_version": FORMAT,
        "name": "stitchcraft",
        "display_name": "StitchCraft",
        "version": env!("CARGO_PKG_VERSION"),
        "description": "Turn drawings, pictures and words into machine embroidery files.",
        "long_description": "Ask for a logo as a patch, a photo in thread or a name in stitches. StitchCraft plans the stitches on your \
            computer, shows you how they will look, and saves a file for your embroidery machine (PES, DST, JEF, EXP or VP3). It reads only in the 2 \
            folders you choose and writes only in the second. It comes with VectorCraft's command line, which traces pictures.",
        "author": { "name": "The StitchCraft contributors", "url": "https://github.com/KaboomFox/stitchcraft" },
        "repository": { "type": "git", "url": "https://github.com/KaboomFox/stitchcraft" },
        "documentation": "https://kaboomfox.github.io/stitchcraft/",
        "icon": "icon.png",
        "license": env!("CARGO_PKG_LICENSE"),
        "keywords": ["embroidery", "sewing", "patch", "PES", "DST"],
        "server": {
            "type": "binary",
            "entry_point": server,
            "mcp_config": {
                "command": format!("${{__dirname}}/{server}"),
                "args": [
                    "mcp",
                    "--read-root", "${user_config.designs}",
                    // What the agent has made, it may look at.
                    "--read-root", "${user_config.sewn}",
                    "--write-root", "${user_config.sewn}",
                    "--vectorcraft-cli", format!("${{__dirname}}/vectorcraft/vectorcraft-cli{suffix}"),
                ],
            },
        },
        "user_config": {
            "designs": folder("Your designs", "The folder with your drawings, pictures and fonts. Nothing in it is changed."),
            "sewn": folder("Finished files", "The folder for the embroidery files. Use an empty one: a file in it can be replaced."),
        },
        "tools": tools,
        "compatibility": { "platforms": [platform.id()] },
    })
}

/// The icon: the drawing [`ICON`] digitized and drawn by `stitch`, without the cloth round it.
pub fn icon() -> Result<Vec<u8>, String> {
    let dir = util::root().join("target/extension-icon");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", util::rel(&dir)))?;
    let (drawing, sewn, picture) = (util::root().join(ICON), dir.join("icon.pes"), dir.join("icon.png"));
    stitch(&[OsStr::new("plan"), drawing.as_os_str(), OsStr::new("--auto"), OsStr::new("-o"), sewn.as_os_str()])?;
    let look = ["--scale", "8", "--style", "realistic", "-o"].map(OsStr::new);
    stitch(&[&[OsStr::new("preview"), sewn.as_os_str()][..], &look, &[picture.as_os_str()]].concat())?;
    let mut image = tiny_skia::Pixmap::decode_png(&util::read_bytes(&picture)?).map_err(|e| format!("{}: {e}", util::rel(&picture)))?;
    let (width, height) = (image.width(), image.height());
    let mut mask = tiny_skia::Mask::new(width, height).ok_or("the icon has no size")?;
    let (x, y) = (width as f32 / 2.0, height as f32 / 2.0);
    let patch = tiny_skia::PathBuilder::from_circle(x, y, width as f32 * PATCH).ok_or("the icon's patch has no size")?;
    mask.fill_path(&patch, tiny_skia::FillRule::Winding, true, tiny_skia::Transform::identity());
    image.apply_mask(&mask);
    image.encode_png().map_err(|e| format!("the icon: {e}"))
}

/// Runs `stitch` with `words`, in this process.
fn stitch(words: &[&OsStr]) -> Result<(), String> {
    let cli = Cli::try_parse_from(std::iter::once(OsStr::new("stitch")).chain(words.iter().copied())).map_err(|e| e.to_string())?;
    let outcome = stitchcraft_cli::commands::run(&cli.command);
    if outcome.status == stitchcraft_cli::commands::Status::Done { Ok(()) } else { Err(outcome.stderr) }
}

/// A program's folder with its `Cargo.lock`, from the repository's root, and its package.
pub type Program = (&'static str, &'static str);
/// `stitch`.
pub const CLI: Program = ("", "stitchcraft-cli");

/// Writes to `out` StitchCraft's licences and those of each crate `programs` are built from, and with `stitch` those of the cut-out's
/// models it holds. A crate that packs no licence text is listed with the licence it names.
pub fn licences(out: &Path, programs: &[Program]) -> Result<(), String> {
    let root = util::root();
    let mut own: Vec<PathBuf> = ["LICENSE-APACHE", "LICENSE-MIT", "NOTICE"].iter().map(|name| root.join(name)).collect();
    own.retain(|file| file.is_file());
    for file in own {
        copy_into(&file, out)?;
    }
    if programs.contains(&CLI) {
        for file in util::every_file(&root.join("apps/stitchcraft-cutout-models/models")).iter().filter(|file| is_licence(file)) {
            copy_into(file, &out.join("models"))?;
        }
    }
    let mut unwritten = String::new();
    let mut all = BTreeSet::new();
    for program in programs {
        all.extend(crates(*program)?);
    }
    for crate_ in all {
        let folder = crate_.manifest.parent().ok_or(format!("{}: no folder", crate_.name))?;
        let texts: Vec<PathBuf> = util::every_file(folder).into_iter().filter(|file| is_licence(file)).collect();
        if texts.is_empty() {
            unwritten.push_str(&format!("{}: {}\n", crate_.name, crate_.licence));
        }
        for text in texts {
            let inside = text.strip_prefix(folder).map_err(|e| format!("{}: {e}", crate_.name))?;
            copy(&text, &out.join("crates").join(&crate_.name).join(inside))?;
        }
    }
    write(&out.join("crates").join("without-a-text.txt"), unwritten.as_bytes())
}

/// Whether `file` is a licence or a notice, by its name.
fn is_licence(file: &Path) -> bool {
    let name = file.file_name().and_then(OsStr::to_str).unwrap_or_default().to_ascii_uppercase();
    let source = file.extension().is_some_and(|extension| extension == "rs");
    !source && ["LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE"].iter().any(|word| name.starts_with(word))
}

/// A crate from a registry that a program is built from.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Crate {
    /// Its name and version.
    name: String,
    licence: String,
    manifest: PathBuf,
}

/// The crates from a registry that a program is built from, on any platform, by name.
fn crates((folder, package): Program) -> Result<BTreeSet<Crate>, String> {
    let output = |args: &[&str]| -> Result<Vec<u8>, String> {
        let output = util::cargo().args(args).current_dir(util::root().join(folder)).output().map_err(|e| format!("cargo: {e}"))?;
        let said = || format!("cargo {}: {}", args.join(" "), String::from_utf8_lossy(&output.stderr).trim());
        output.status.success().then(|| output.stdout.clone()).ok_or_else(said)
    };
    let tree = output(&["tree", "--locked", "-p", package, "--edges", "normal", "--target", "all", "--prefix", "none", "--format", "{p}"])?;
    let used: BTreeSet<String> =
        String::from_utf8_lossy(&tree).lines().map(|line| line.split(' ').take(2).collect::<Vec<_>>().join(" ").replace(" v", "-")).collect();
    let metadata: Value =
        serde_json::from_slice(&output(&["metadata", "--locked", "--format-version", "1"])?).map_err(|e| format!("cargo metadata: {e}"))?;
    let text = |package: &Value, key: &str| package[key].as_str().unwrap_or_default().to_string();
    let packages = metadata["packages"].as_array().cloned().unwrap_or_default();
    Ok(packages
        .iter()
        .filter(|package| !package["source"].is_null())
        .map(|package| Crate {
            name: format!("{}-{}", text(package, "name"), text(package, "version")),
            licence: text(package, "license"),
            manifest: PathBuf::from(text(package, "manifest_path")),
        })
        .filter(|found| used.contains(&found.name))
        .collect())
}

/// Copies `from` to `to`, with its permission to run, and makes the folder around it.
pub fn copy(from: &Path, to: &Path) -> Result<(), String> {
    make_folder(to)?;
    std::fs::copy(from, to).map(|_| ()).map_err(|e| format!("{} to {}: {e}", util::rel(from), util::rel(to)))
}

fn copy_into(file: &Path, folder: &Path) -> Result<(), String> {
    copy(file, &folder.join(file.file_name().unwrap_or_default()))
}

pub fn write(to: &Path, bytes: &[u8]) -> Result<(), String> {
    make_folder(to)?;
    std::fs::write(to, bytes).map_err(|e| format!("{}: {e}", util::rel(to)))
}

fn make_folder(file: &Path) -> Result<(), String> {
    let folder = file.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", util::rel(folder)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The manifest's command line, with the values Claude's desktop app puts in.
    fn command_line(platform: Platform) -> Vec<String> {
        let manifest = manifest(platform);
        let config = &manifest["server"]["mcp_config"];
        assert!(config["command"].as_str().unwrap().ends_with(manifest["server"]["entry_point"].as_str().unwrap()));
        let args = config["args"].as_array().unwrap().iter().map(|arg| {
            let arg = arg.as_str().unwrap().replace("${__dirname}", "/extension");
            let asked = manifest["user_config"].as_object().unwrap();
            asked.keys().fold(arg, |arg, key| arg.replace(&format!("${{user_config.{key}}}"), &format!("/chosen/{key}")))
        });
        std::iter::once("stitch".to_string()).chain(args).collect()
    }

    #[test]
    fn the_manifest_starts_the_server_with_the_folders_a_person_chose() {
        for platform in [Platform::Macos, Platform::Windows] {
            let stitchcraft_cli::cli::Command::Mcp(args) = Cli::try_parse_from(command_line(platform)).unwrap().command else { panic!("no server") };
            assert_eq!(
                (args.read_root, args.write_root),
                (vec!["/chosen/designs".into(), "/chosen/sewn".into()], vec![PathBuf::from("/chosen/sewn")])
            );
            assert_eq!(args.vectorcraft_cli, Some(PathBuf::from(format!("/extension/vectorcraft/vectorcraft-cli{}", platform.suffix()))));
        }
    }

    #[test]
    fn the_app_and_its_notes_stay_out_and_every_licence_goes_in() {
        let wanted = |name: &str| is_wanted(Path::new(name));
        assert!(!wanted("vectorcraft.exe") && !wanted("portable.txt"));
        assert!(wanted("vectorcraft-cli.exe") && wanted("NOTICE") && wanted("licenses/pdf-backend/README.md"));
        let licence = |name: &str| is_licence(Path::new(name));
        assert!(licence("a/LICENSE-MIT") && licence("license.md") && licence("COPYING") && !licence("src/license.rs") && !licence("README.md"));
    }

    #[test]
    fn the_crates_of_stitch_are_found_with_their_licences() {
        let crates = crates(CLI).unwrap();
        let clap = crates.iter().find(|found| found.name.starts_with("clap-")).unwrap();
        assert!(clap.licence.contains("MIT") && clap.manifest.is_file());
        assert!(!crates.iter().any(|found| found.name.starts_with("stitchcraft-") || found.name.starts_with("proptest-")));
    }

    #[test]
    fn the_icon_is_a_round_patch_large_enough_for_the_format() {
        let icon = tiny_skia::Pixmap::decode_png(&icon().unwrap()).unwrap();
        let alpha = |x: u32, y: u32| icon.pixel(x, y).unwrap().alpha();
        assert!(icon.width() >= 256 && icon.width() == icon.height());
        assert_eq!((alpha(3, 3), alpha(icon.width() / 2, icon.height() / 2)), (0, 255));
    }
}
