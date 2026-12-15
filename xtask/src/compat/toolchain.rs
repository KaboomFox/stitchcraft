//! Which Rust toolchain builds VectorCraft's code in the gate (`docs/src/design/compatibility-gate.md`).
//!
//! VectorCraft's `main` pins the toolchain it builds with in `rust-toolchain.toml` from 2026-12-07
//! (`64249d1ce7`), and some of its crates need Rust 1.100 from then, newer than the 1.99.0 StitchCraft
//! pins. Its releases up to 0.25.3 pin none and need 1.95. So VectorCraft's code is built with the
//! toolchain VectorCraft pins where it pins one, and with ours where it doesn't. That covers the contract
//! tests, whose crate builds VectorCraft's plug-in host at the version under test, and the joined workspace
//! of `cargo xtask compat join` (`join.rs`). Our plug-ins are built with ours either way: they are what
//! people install.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use super::geometry::HOST;
use crate::util;

/// The files rustup reads a folder's toolchain pin from, the one it prefers first.
pub const FILES: [&str; 2] = ["rust-toolchain.toml", "rust-toolchain"];

/// A folder's toolchain pin: the file it is in, and the channel it names.
#[derive(Debug, PartialEq, Eq)]
pub struct Pin {
    /// One of [`FILES`].
    pub file: &'static str,
    /// The channel, such as `1.100.0`.
    pub channel: String,
}

/// The pin of the folder `dir`, from the first of [`FILES`] it has; none when it has neither.
pub fn pinned(dir: &Path) -> Result<Option<Pin>, String> {
    for file in FILES {
        let path = dir.join(file);
        if path.is_file() {
            let channel = channel(&util::read(&path)?).ok_or(format!("{} names no toolchain channel", path.display()))?;
            return Ok(Some(Pin { file, channel }));
        }
    }
    Ok(None)
}

/// The channel a toolchain file names: its `[toolchain] channel` in TOML, or the one word of a file in
/// the older form.
fn channel(text: &str) -> Option<String> {
    if let Ok(table) = toml::from_str::<toml::Table>(text) {
        return table.get("toolchain").and_then(|t| t.get("channel")).and_then(toml::Value::as_str).map(str::to_string);
    }
    let word = text.trim();
    (!word.is_empty() && !word.contains(char::is_whitespace)).then(|| word.to_string())
}

/// The root of VectorCraft's workspace in Cargo's checkout of the version under test, from `cargo
/// metadata`'s output for the contract crate: the nearest folder above the plug-in host's manifest whose
/// own manifest has a `[workspace]` table.
pub fn host_workspace(metadata: &Value) -> Result<PathBuf, String> {
    let manifest = metadata
        .get("packages")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|package| package.get("name").and_then(Value::as_str) == Some(HOST))
        .and_then(|package| package.get("manifest_path"))
        .and_then(Value::as_str)
        .ok_or(format!("cargo metadata gives no manifest of {HOST}"))?;
    let mut dir = Path::new(manifest).parent();
    while let Some(folder) = dir {
        let candidate = folder.join("Cargo.toml");
        if candidate.is_file() {
            let table: toml::Table = toml::from_str(&util::read(&candidate)?).map_err(|e| format!("{}: {e}", candidate.display()))?;
            if table.contains_key("workspace") {
                return Ok(folder.to_path_buf());
            }
        }
        dir = folder.parent();
    }
    Err(format!("no workspace holds {manifest}"))
}

/// `cargo` with the toolchain `pin` names, which rustup installs first if it hasn't, or the `cargo` this
/// command runs with when there is no pin.
pub fn cargo(pin: Option<&Pin>) -> Result<Command, String> {
    let Some(pin) = pin else { return Ok(util::cargo()) };
    let mut install = Command::new("rustup");
    // Only the toolchain: rustup itself is the machine's to update.
    install.args(["toolchain", "install", &pin.channel, "--profile", "minimal", "--no-self-update"]);
    util::run(install, &format!("rustup toolchain install {}", pin.channel))?;
    Ok(pinned_cargo(pin))
}

/// rustup's `cargo`, told the channel of `pin`, and without the compiler of the toolchain this command
/// runs with.
fn pinned_cargo(pin: &Pin) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.env("RUSTUP_TOOLCHAIN", &pin.channel).env_remove("RUSTC").env_remove("RUSTDOC");
    cmd
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use serde_json::json;

    use super::*;

    /// A new, empty folder of the tests' own.
    fn folder(name: &str) -> PathBuf {
        let dir = util::root().join("target/xtask-tests/toolchain").join(name);
        if dir.exists() {
            std::fs::remove_dir_all(&dir).unwrap();
        }
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_folder_s_pin_is_read_from_the_file_rustup_prefers() {
        let dir = folder("pins");
        assert_eq!(pinned(&dir).unwrap(), None);
        std::fs::write(dir.join("rust-toolchain"), "1.98.0\n").unwrap();
        assert_eq!(pinned(&dir).unwrap(), Some(Pin { file: "rust-toolchain", channel: "1.98.0".to_string() }));
        // VectorCraft's `main` from 2026-12-07.
        std::fs::write(dir.join("rust-toolchain.toml"), "[toolchain]\nchannel = \"1.100.0\"\ncomponents = [\"clippy\"]\n").unwrap();
        assert_eq!(pinned(&dir).unwrap(), Some(Pin { file: "rust-toolchain.toml", channel: "1.100.0".to_string() }));
        std::fs::write(dir.join("rust-toolchain.toml"), "[toolchain]\nprofile = \"minimal\"\n").unwrap();
        assert!(pinned(&dir).unwrap_err().ends_with("rust-toolchain.toml names no toolchain channel"));
    }

    #[test]
    fn a_channel_is_the_toml_s_or_the_one_word_of_the_older_file() {
        assert_eq!(channel("[toolchain]\nchannel = \"1.100.0\"\n").as_deref(), Some("1.100.0"));
        assert_eq!(channel("  stable\n").as_deref(), Some("stable"));
        assert_eq!(channel("[other]\nchannel = \"1\"\n"), None);
        assert_eq!(channel(""), None);
        assert_eq!(channel("1.99.0 nightly"), None);
    }

    #[test]
    fn the_host_s_workspace_is_the_nearest_folder_above_it_with_a_workspace() {
        let dir = folder("checkout");
        let host = dir.join("crates/plugins");
        std::fs::create_dir_all(&host).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[workspace]\nmembers = [\"crates/*\"]\n").unwrap();
        std::fs::write(host.join("Cargo.toml"), "[package]\nname = \"vectorcraft-plugins\"\n").unwrap();
        let metadata = |path: &Path| {
            json!({ "packages": [
                { "name": "vectorcraft-doc", "manifest_path": "/elsewhere/Cargo.toml" },
                { "name": HOST, "manifest_path": path.join("Cargo.toml").to_str().unwrap() },
            ] })
        };
        assert_eq!(host_workspace(&metadata(&host)).unwrap(), dir);
        // A manifest between them that is no workspace is passed over, for the nearest above it that is.
        std::fs::write(dir.join("crates/Cargo.toml"), "[package]\nname = \"other\"\n").unwrap();
        assert_eq!(host_workspace(&metadata(&host)).unwrap(), dir);
        // No folder above a manifest outside every workspace has one. (This folder is inside StitchCraft's.)
        let outside = Path::new("/stitchcraft-xtask-tests-nowhere/crates/plugins");
        assert_eq!(host_workspace(&metadata(outside)).unwrap_err(), format!("no workspace holds {}", outside.join("Cargo.toml").display()));
        std::fs::write(dir.join("Cargo.toml"), "[").unwrap();
        assert!(host_workspace(&metadata(&host)).is_err());
        assert_eq!(host_workspace(&json!({ "packages": [] })).unwrap_err(), "cargo metadata gives no manifest of vectorcraft-plugins");
    }

    #[test]
    fn a_pinned_cargo_is_rustup_s_told_the_channel() {
        let pin = Pin { file: "rust-toolchain.toml", channel: "1.100.0".to_string() };
        let cmd = pinned_cargo(&pin);
        assert_eq!(cmd.get_program(), "cargo");
        let mut envs: Vec<(&OsStr, Option<&OsStr>)> = cmd.get_envs().collect();
        envs.sort();
        assert_eq!(envs, [(OsStr::new("RUSTC"), None), (OsStr::new("RUSTDOC"), None), (OsStr::new("RUSTUP_TOOLCHAIN"), Some(OsStr::new("1.100.0")))]);
        // Without a pin, the cargo this command runs with, as before.
        assert_eq!(cargo(None).unwrap().get_program(), util::cargo().get_program());
    }
}
