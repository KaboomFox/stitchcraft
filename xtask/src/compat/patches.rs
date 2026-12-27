//! The patches of the VectorCraft under test, for the contract tests
//! (`docs/src/design/compatibility-gate.md`, Level A).
//!
//! VectorCraft's workspace can replace crates of its dependencies with fixed copies, in the `[patch]` table of
//! its root manifest. Cargo reads that table only from the workspace it builds, and passes over a
//! dependency's. The contract crate takes VectorCraft's crates as dependencies, so without the table it
//! builds them with other crates than VectorCraft does, or can't build them: from 2026-12-26 `main`'s
//! `craft-pathops` calls a method that only the patched `linesweeper` has. So the gate copies the table into
//! its copy of the contract's manifest.

use std::path::Path;

use toml_edit::{DocumentMut, Item, TableLike};

/// `manifest` with the `[patch]` table of `workspace`, the root manifest of the VectorCraft in `dir`; none
/// when it patches nothing. A patch from a folder of VectorCraft's names that folder in full.
pub fn add(manifest: &str, workspace: &str, dir: &Path) -> Result<Option<String>, String> {
    let theirs: DocumentMut = workspace.parse().map_err(|e| format!("VectorCraft's manifest: {e}"))?;
    let Some(patches) = theirs.get("patch") else { return Ok(None) };
    let mut patches = patches.clone();
    let sources = patches.as_table_like_mut().ok_or("VectorCraft's [patch] is no table")?;
    for (source, crates) in sources.iter_mut() {
        let crates = crates.as_table_like_mut().ok_or(format!("VectorCraft's [patch.{source}] is no table"))?;
        crates.iter_mut().filter_map(|(_, patch)| patch.as_table_like_mut()).for_each(|patch| in_full(patch, dir));
    }
    let mut ours: DocumentMut = manifest.parse().map_err(|e| format!("the contract's manifest: {e}"))?;
    if ours.contains_key("patch") {
        return Err("the contract's manifest has patches of its own: the gate adds VectorCraft's".to_string());
    }
    ours.insert("patch", patches);
    Ok(Some(ours.to_string()))
}

/// Makes the folder a patch names, if it names one, a path from the root.
fn in_full(patch: &mut dyn TableLike, dir: &Path) {
    if let Some(path) = patch.get("path").and_then(Item::as_str).map(|path| dir.join(path)) {
        patch.insert("path", toml_edit::value(path.to_string_lossy().into_owned()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OURS: &str = "[package]\nname = \"c\"\n\n[dependencies]\nserde_json = \"1\"\n";

    /// The `[patch]` tables of `workspace` as the contract's manifest gets them.
    fn patched(workspace: &str) -> toml::Table {
        let added = add(OURS, workspace, Path::new("/vc")).unwrap().unwrap();
        let mut added: toml::Table = toml::from_str(&added).unwrap();
        let patches = added.remove("patch").unwrap().as_table().unwrap().clone();
        assert_eq!(added, toml::from_str(OURS).unwrap(), "the rest stays as it was");
        patches
    }

    #[test]
    fn the_contract_gets_vectorcraft_s_patches() {
        let theirs = "[workspace]\n\n[patch.crates-io]\n# why\nlinesweeper = { git = \"https://h/libs\", rev = \"26dc\" }\n\n\
                      [patch.\"https://h/other\"]\na = { git = \"https://h/a\" }\n";
        let want: toml::Table = toml::from_str(theirs).unwrap();
        assert_eq!(Some(&patched(theirs)), want["patch"].as_table());
        assert_eq!(add(OURS, "[workspace]\n", Path::new("/vc")), Ok(None));
    }

    #[test]
    fn a_patch_from_a_folder_names_it_in_full() {
        let patches = patched("[patch.crates-io]\na = { path = \"vendor/a\" }\n\n[patch.crates-io.b]\npath = \"vendor/b\"\n");
        for name in ["a", "b"] {
            let path = patches["crates-io"][name]["path"].as_str().unwrap();
            assert_eq!(Path::new(path), Path::new("/vc/vendor").join(name));
        }
    }

    #[test]
    fn what_is_no_manifest_or_no_table_is_an_error() {
        let error = |ours: &str, theirs: &str| add(ours, theirs, Path::new("/vc")).unwrap_err();
        assert!(error(OURS, "[").starts_with("VectorCraft's manifest: "));
        assert_eq!(error(OURS, "patch = 1\n"), "VectorCraft's [patch] is no table");
        assert_eq!(error(OURS, "[patch]\ncrates-io = 1\n"), "VectorCraft's [patch.crates-io] is no table");
        let theirs = "[patch.crates-io]\na = { path = \"a\" }\n";
        assert!(error("[", theirs).starts_with("the contract's manifest: "));
        assert_eq!(error(theirs, theirs), "the contract's manifest has patches of its own: the gate adds VectorCraft's");
    }
}
