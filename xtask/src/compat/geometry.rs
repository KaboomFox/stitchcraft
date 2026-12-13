//! Which geometry crate the VectorCraft under test has, for the contract tests
//! (`docs/src/design/compatibility-gate.md`, Level A).
//!
//! The contract tests build paths and rectangles and hand them to VectorCraft's plug-in host, so they must
//! build them with the crate the host takes them in. VectorCraft had its own, `vectorcraft-geom`, until its
//! `main` removed it on 2026-12-06 (`e9f767728a`) for `craft-geom`, from craft-libs at the revision its
//! workspace pins. Its releases up to 0.25.3 still have the first, and the gate tests both kinds. So the
//! contract's manifest names neither: the gate reads, with `cargo metadata`, which of the two
//! `vectorcraft-plugins` depends on at the version under test, and from where, and adds that crate to its
//! copy of the manifest under the name `geom`, which the tests import. Whichever it is, the tests check the
//! same facts with the very crate the host reads their geometry with.

use std::path::Path;

use serde_json::Value;
use toml_edit::{DocumentMut, InlineTable, Item};

use crate::util;

/// The geometry crates VectorCraft's plug-in host has depended on: its own, then craft-libs'.
pub const CRATES: [&str; 2] = ["vectorcraft-geom", "craft-geom"];

/// The name the contract tests import the geometry crate by, whichever it is.
pub const NAME: &str = "geom";

/// VectorCraft's plug-in host, whose geometry crate the contract tests use.
const HOST: &str = "vectorcraft-plugins";

/// A geometry crate, and the Git repository and version Cargo takes it from.
#[derive(Debug, PartialEq, Eq)]
pub struct Geometry {
    /// One of [`CRATES`].
    pub package: String,
    /// The repository's URL.
    pub git: String,
    /// `rev`, `tag` or `branch`, and its value; none for the repository's default branch.
    pub selector: Option<(String, String)>,
}

impl std::fmt::Display for Geometry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} from {}", self.package, self.git)?;
        match &self.selector {
            Some((kind, value)) => write!(f, " ({kind} {value})"),
            None => Ok(()),
        }
    }
}

/// The geometry crate VectorCraft's plug-in host depends on, in `cargo metadata`'s output for the
/// contract crate.
pub fn from_metadata(metadata: &Value) -> Result<Geometry, String> {
    let packages = metadata.get("packages").and_then(Value::as_array).ok_or("cargo metadata lists no packages")?;
    let host = packages
        .iter()
        .find(|package| package.get("name").and_then(Value::as_str) == Some(HOST))
        .ok_or(format!("cargo metadata lists no {HOST}"))?;
    let found: Vec<&Value> = host
        .get("dependencies")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|dependency| dependency.get("kind").is_none_or(Value::is_null))
        .filter(|dependency| dependency.get("name").and_then(Value::as_str).is_some_and(|name| CRATES.contains(&name)))
        .collect();
    let [dependency] = found.as_slice() else {
        return Err(format!("{HOST} should depend on one of {}, and depends on {}", CRATES.join(" or "), found.len()));
    };
    let package = dependency.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    let source = dependency.get("source").and_then(Value::as_str).ok_or(format!("{HOST}'s {package} has no source"))?;
    let (git, selector) = git_source(source).ok_or(format!("{HOST}'s {package} comes from `{source}`, not from a Git repository"))?;
    Ok(Geometry { package, git, selector })
}

/// The URL and selector of a Cargo source ID such as `git+https://host/repo?rev=abc`; none for a source
/// other than Git.
fn git_source(source: &str) -> Option<(String, Option<(String, String)>)> {
    let source = source.strip_prefix("git+")?;
    let source = source.split_once('#').map_or(source, |(before, _)| before);
    match source.split_once('?') {
        None => Some((source.to_string(), None)),
        Some((url, query)) => {
            let (kind, value) = query.split_once('=')?;
            ["rev", "tag", "branch"].contains(&kind).then(|| (url.to_string(), Some((kind.to_string(), value.to_string()))))
        }
    }
}

/// `manifest` with `geometry` added to its dependencies as [`NAME`].
pub fn add(manifest: &str, geometry: &Geometry) -> Result<String, String> {
    let mut doc: DocumentMut = manifest.parse().map_err(|e| format!("the contract's manifest: {e}"))?;
    let dependencies =
        doc.get_mut("dependencies").and_then(Item::as_table_mut).ok_or("the contract's manifest has no [dependencies] table")?;
    if dependencies.contains_key(NAME) {
        return Err(format!("the contract's manifest names a `{NAME}` of its own: the gate adds the one VectorCraft has"));
    }
    let mut table = InlineTable::new();
    table.insert("package", geometry.package.as_str().into());
    table.insert("git", geometry.git.as_str().into());
    if let Some((kind, value)) = &geometry.selector {
        table.insert(kind, value.as_str().into());
    }
    dependencies.insert(NAME, toml_edit::value(table));
    Ok(doc.to_string())
}

/// The geometry crate VectorCraft's plug-in host depends on, for the contract crate in `dir`, whose
/// manifest names VectorCraft's crates at the version under test.
pub fn resolve(dir: &Path) -> Result<Geometry, String> {
    let output = util::cargo()
        .args(["metadata", "--format-version", "1", "--manifest-path"])
        .arg(dir.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", util::root().join("target/compat-build"))
        .output()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !output.status.success() {
        return Err(format!("cargo metadata for {}: {}", util::rel(dir), String::from_utf8_lossy(&output.stderr).trim()));
    }
    let metadata: Value = serde_json::from_slice(&output.stdout).map_err(|e| format!("cargo metadata's output: {e}"))?;
    from_metadata(&metadata)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::compat::CONTRACT;

    /// What `cargo metadata` says of the plug-in host whose dependencies are `dependencies`, beside
    /// another package with a geometry crate of its own.
    fn metadata(dependencies: Value) -> Value {
        json!({ "packages": [
            { "name": "vectorcraft-doc", "dependencies": [
                { "name": "vectorcraft-geom", "source": "git+https://github.com/storytold/vectorcraft?tag=v0.1.0", "kind": null }
            ] },
            { "name": HOST, "dependencies": dependencies },
        ] })
    }

    /// VectorCraft 0.25.3's host, as `cargo metadata` lists it with the contract at that tag.
    fn release() -> Value {
        metadata(json!([
            { "name": "serde", "source": "registry+https://github.com/rust-lang/crates.io-index", "kind": null },
            { "name": "vectorcraft-geom", "source": "git+https://github.com/storytold/vectorcraft?tag=v0.25.3", "kind": null },
            { "name": "craft-geom", "source": "git+https://github.com/storytold/craft-libs?rev=0123", "kind": "dev" },
        ]))
    }

    /// VectorCraft's `main` from 2026-12-06, at a commit.
    fn main() -> Value {
        metadata(json!([
            { "name": "craft-geom", "source": "git+https://github.com/storytold/craft-libs?rev=abf735f10810141f074e3fe20acd74b06a05a24c", "kind": null },
        ]))
    }

    #[test]
    fn the_geometry_crate_is_the_one_the_plug_in_host_depends_on() {
        let geometry = from_metadata(&release()).unwrap();
        assert_eq!(
            geometry,
            Geometry {
                package: "vectorcraft-geom".to_string(),
                git: "https://github.com/storytold/vectorcraft".to_string(),
                selector: Some(("tag".to_string(), "v0.25.3".to_string())),
            }
        );
        assert_eq!(geometry.to_string(), "vectorcraft-geom from https://github.com/storytold/vectorcraft (tag v0.25.3)");
        let geometry = from_metadata(&main()).unwrap();
        assert_eq!(
            (geometry.package.as_str(), geometry.git.as_str(), geometry.selector),
            (
                "craft-geom",
                "https://github.com/storytold/craft-libs",
                Some(("rev".to_string(), "abf735f10810141f074e3fe20acd74b06a05a24c".to_string()))
            )
        );
    }

    #[test]
    fn a_host_with_no_geometry_crate_or_two_is_refused() {
        let none = metadata(json!([{ "name": "serde", "source": "registry+x", "kind": null }]));
        assert_eq!(from_metadata(&none).unwrap_err(), "vectorcraft-plugins should depend on one of vectorcraft-geom or craft-geom, and depends on 0");
        let both = metadata(json!([
            { "name": "vectorcraft-geom", "source": "git+https://a?tag=v1.0.0" },
            { "name": "craft-geom", "source": "git+https://b?rev=1" },
        ]));
        assert!(from_metadata(&both).unwrap_err().ends_with("and depends on 2"));
        let local = metadata(json!([{ "name": "craft-geom", "source": "registry+https://index", "kind": null }]));
        assert_eq!(from_metadata(&local).unwrap_err(), "vectorcraft-plugins's craft-geom comes from `registry+https://index`, not from a Git repository");
        let sourceless = metadata(json!([{ "name": "craft-geom", "kind": null }]));
        assert_eq!(from_metadata(&sourceless).unwrap_err(), "vectorcraft-plugins's craft-geom has no source");
        assert_eq!(from_metadata(&json!({ "packages": [] })).unwrap_err(), "cargo metadata lists no vectorcraft-plugins");
        assert_eq!(from_metadata(&json!({})).unwrap_err(), "cargo metadata lists no packages");
    }

    #[test]
    fn git_sources_give_their_url_and_selector() {
        let selector = |kind: &str, value: &str| Some((kind.to_string(), value.to_string()));
        assert_eq!(git_source("git+https://h/r?rev=1a2b#1a2b"), Some(("https://h/r".to_string(), selector("rev", "1a2b"))));
        assert_eq!(git_source("git+https://h/r?branch=main"), Some(("https://h/r".to_string(), selector("branch", "main"))));
        assert_eq!(git_source("git+https://h/r#1a2b"), Some(("https://h/r".to_string(), None)));
        assert_eq!(git_source("git+https://h/r?other=1"), None);
        assert_eq!(git_source("git+https://h/r?rev"), None);
        assert_eq!(git_source("path+file:///h/r"), None);
        let geometry = Geometry { selector: None, ..from_metadata(&main()).unwrap() };
        assert_eq!(geometry.to_string(), "craft-geom from https://github.com/storytold/craft-libs");
    }

    #[test]
    fn the_geometry_crate_joins_the_contract_s_dependencies_as_geom() {
        let manifest = "[package]\nname = \"c\"\n\n[dependencies]\n# kept\nserde_json = \"1\"\n";
        let added = add(manifest, &from_metadata(&main()).unwrap()).unwrap();
        assert_eq!(
            added,
            "[package]\nname = \"c\"\n\n[dependencies]\n# kept\nserde_json = \"1\"\ngeom = { package = \"craft-geom\", git = \
             \"https://github.com/storytold/craft-libs\", rev = \"abf735f10810141f074e3fe20acd74b06a05a24c\" }\n"
        );
        let geometry = Geometry { selector: None, ..from_metadata(&release()).unwrap() };
        assert!(add(manifest, &geometry).unwrap().ends_with("geom = { package = \"vectorcraft-geom\", git = \"https://github.com/storytold/vectorcraft\" }\n"));
        assert_eq!(
            add(&added, &geometry).unwrap_err(),
            "the contract's manifest names a `geom` of its own: the gate adds the one VectorCraft has"
        );
        assert_eq!(add("[package]\n", &geometry).unwrap_err(), "the contract's manifest has no [dependencies] table");
        assert!(add("[", &geometry).unwrap_err().starts_with("the contract's manifest: "));
    }

    #[test]
    fn the_contract_names_no_geometry_crate_of_its_own() {
        // The gate adds the one the VectorCraft under test has, and the tests import it by its name.
        let root = util::root().join(CONTRACT);
        let manifest = util::read(&root.join("Cargo.toml")).unwrap();
        let doc: DocumentMut = manifest.parse().unwrap();
        let dependencies = doc["dependencies"].as_table().unwrap();
        for name in CRATES.iter().chain([&NAME]) {
            assert!(!dependencies.contains_key(name), "{CONTRACT}/Cargo.toml names `{name}`");
        }
        assert!(add(&manifest, &from_metadata(&main()).unwrap()).is_ok());
        let tests = util::read(&root.join("tests/contract.rs")).unwrap();
        assert!(tests.contains(&format!("\nuse {NAME}::{{")), "the contract tests import the geometry crate as `{NAME}`");
        for name in CRATES {
            assert!(!tests.contains(&name.replace('-', "_")), "the contract tests name {name}");
        }
    }
}
