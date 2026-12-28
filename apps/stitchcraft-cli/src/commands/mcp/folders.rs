//! `folders`, the one tool of `stitch mcp` that is no command: the folders an agent may use, with the files in
//! them that `stitch` reads (`REQ-CLI-055`).
//!
//! **Why.** A person says "sew my logo". An agent without a file browser has no other way to learn that the logo is
//! `in/logo.png`, or which folder it may write in. It sees names and no contents.
//!
//! **What is left out.** Files `stitch` has no use for, hidden files, and links, which may lead out of the folder. A folder
//! can hold a person's whole life, so the walk ends after `MOST_SEEN` entries and lists `MOST_LISTED` files at most, and says so.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use stitchcraft_plan::FormatId;

use super::Reach;
use crate::trace;

/// The tool's name.
pub const NAME: &str = "folders";
/// The extensions of the files it lists besides pictures, machine files and VectorCraft documents.
const OTHERS: [&str; 3] = ["svg", "ttf", "otf"];
/// The most files listed.
const MOST_LISTED: usize = 500;
/// The most entries of folders looked at.
const MOST_SEEN: usize = 20_000;

/// The tool as `tools/list` gives it.
pub fn json() -> Value {
    json!({
        "name": NAME,
        "description": "The folders you may read designs in and write to, with the drawings, pictures, machine files and fonts in \
            those you may read. Call it first when a person names a design without its path.",
        "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
        "annotations": { "readOnlyHint": true, "openWorldHint": false },
    })
}

/// What the tool answers: the folders and files of `reach`, and whether some were left out.
pub fn listed(reach: &Reach) -> Value {
    let (files, whole) = files(&reach.read, MOST_LISTED, MOST_SEEN);
    json!({ "read": reach.read, "write": reach.write, "files": files, "every_file_listed": whole })
}

/// The files `stitch` reads in `folders` and the folders inside them, each folder's by name before those of the folders in it, and
/// whether these are all: at most `most`, of the first `seen` entries.
fn files(folders: &[PathBuf], most: usize, seen: usize) -> (Vec<PathBuf>, bool) {
    let mut waiting: VecDeque<PathBuf> = folders.iter().cloned().collect();
    let (mut found, mut left) = (Vec::new(), seen);
    while let Some(folder) = waiting.pop_front() {
        // A folder that can't be read has nothing to offer.
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        let mut entries: Vec<_> = entries.flatten().take(left.saturating_add(1)).collect();
        let Some(rest) = left.checked_sub(entries.len()) else { return (found, false) };
        left = rest;
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            // The type of a link is a link's, wherever it leads.
            let Ok(kind) = entry.file_type() else { continue };
            let path = entry.path();
            if entry.file_name().to_string_lossy().starts_with('.') || found.contains(&path) {
                continue;
            }
            if kind.is_dir() {
                waiting.push_back(path);
            } else if kind.is_file() && is_read(&path) {
                if found.len() == most {
                    return (found, false);
                }
                found.push(path);
            }
        }
    }
    (found, true)
}

/// Whether `stitch` reads files such as `path`, by its extension.
fn is_read(path: &Path) -> bool {
    let extension = path.extension().and_then(|extension| extension.to_str()).unwrap_or_default();
    let known = OTHERS.iter().chain(stitchcraft_vectorcraft::EXTENSIONS).any(|known| extension.eq_ignore_ascii_case(known));
    known || trace::is_picture(path) || FormatId::from_extension(extension).is_some()
}

#[cfg(test)]
mod tests {
    use stitchcraft_testkit::temp::TempDir;

    use super::*;

    #[test]
    fn req_cli_055_files_stitch_reads_are_listed_and_a_cut_list_says_so() {
        let dir = TempDir::new("mcp-folders");
        std::fs::create_dir_all(dir.join("b").join("deep")).unwrap();
        std::fs::create_dir(dir.join(".git")).unwrap();
        for file in ["z.svg", "a.PNG", "taxes.pdf", ".hidden.svg", ".git/x.svg", "b/font.ttf", "b/deep/sewn.pes", "c.vectorcraft"] {
            std::fs::write(dir.join(file), "").unwrap();
        }
        let names = |folders: &[PathBuf], most: usize, seen: usize| {
            let (found, whole) = files(folders, most, seen);
            let names: Vec<String> = found.iter().map(|path| path.file_name().unwrap().to_string_lossy().into_owned()).collect();
            (names.join(" "), whole)
        };
        let top = [dir.path().to_path_buf()];
        let all = "a.PNG c.vectorcraft z.svg font.ttf sewn.pes".to_string();
        assert_eq!(names(&top, 5, 10), (all, true), "5 files, of the 10 entries outside the hidden folder");
        assert_eq!(names(&top, 4, 10), ("a.PNG c.vectorcraft z.svg font.ttf".to_string(), false));
        assert_eq!(names(&top, 5, 9), ("a.PNG c.vectorcraft z.svg font.ttf".to_string(), false));
        // A folder named inside another is listed once.
        assert_eq!(names(&[top[0].clone(), dir.join("b")], 50, 100).0.matches("font.ttf").count(), 1);
        assert_eq!(names(&[dir.join("none")], 5, 5), (String::new(), true));
    }

    #[cfg(unix)]
    #[test]
    fn req_cli_055_a_link_is_not_followed() {
        let dir = TempDir::new("mcp-folder-links");
        std::fs::create_dir(dir.join("in")).unwrap();
        std::fs::write(dir.join("private.svg"), "").unwrap();
        std::os::unix::fs::symlink(dir.path(), dir.join("in").join("up")).unwrap();
        std::os::unix::fs::symlink(dir.join("private.svg"), dir.join("in").join("own.svg")).unwrap();
        assert_eq!(files(&[dir.join("in")], 5, 50), (Vec::new(), true));
    }
}
