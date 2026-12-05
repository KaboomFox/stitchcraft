//! The fonts of craft-fonts that `stitch lettering --font` finds by family and style (M15.3, `REQ-FONT-038`,
//! ADR-0021 › craft-fonts for users).
//!
//! **Where.** `CRAFT_FONTS_DIR` names a checkout of storytold/craft-fonts, as VectorCraft's build finds it.
//! Its `fonts/manifest.txt` lists the fonts every app has, and `fonts/latin-manifest.txt` the Latin fonts
//! an app takes by choice. `stitch` reads both. A line gives a font's family, its style, its file, and the
//! file's SHA-256, among others, between `|`.
//!
//! **Why the sum.** A font file is untrusted input, and the manifest is what the checkout promises. A file
//! whose sum differs isn't read, and `SC-E1120` says so.
//!
//! **Which.** `--font "Open Sans Bold"` names a family and a style, and `--font Lato` a family alone, which
//! takes its Regular, or else its variable file, whose Regular instance is the default.

use std::fmt::Write as _;
use std::path::Path;

use sha2::{Digest, Sha256};
use stitchcraft_core::{Code, Diagnostic};

/// The variable that names the checkout.
pub const DIR: &str = "CRAFT_FONTS_DIR";

/// The manifests read, from the checkout's root.
pub const MANIFESTS: [&str; 2] = ["fonts/manifest.txt", "fonts/latin-manifest.txt"];

/// A font a manifest lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Its family, such as `Open Sans`.
    pub family: String,
    /// Its style, such as `Bold` or `Variable`.
    pub style: String,
    /// Its file, from the checkout's root.
    pub file: String,
    /// The file's SHA-256, in hexadecimal.
    pub sha256: String,
}

/// The fonts that the manifest `text` lists: each line of 7 fields or more that isn't a comment.
pub fn entries(text: &str) -> Vec<Entry> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('|').map(str::trim).collect();
            let field = |i: usize| fields.get(i).map(|field| (*field).to_string());
            Some(Entry { family: field(0)?, style: field(1)?, file: field(2)?, sha256: field(6)?.to_lowercase() })
        })
        .collect()
}

/// The font of `entries` that `name` names: its family and style, any case, or its family alone, which takes
/// the family's Regular or else its Variable.
pub fn find<'e>(entries: &'e [Entry], name: &str) -> Option<&'e Entry> {
    let wanted = name.trim().to_lowercase();
    let wanted = wanted.as_str();
    let full = |entry: &&Entry| format!("{} {}", entry.family, entry.style).to_lowercase() == wanted;
    let family = |style: &'static str| move |entry: &&Entry| entry.family.to_lowercase() == wanted && entry.style.eq_ignore_ascii_case(style);
    entries.iter().find(full).or_else(|| entries.iter().find(family("Regular"))).or_else(|| entries.iter().find(family("Variable")))
}

/// Why a font of the checkout wasn't read.
#[derive(Clone, Debug, PartialEq)]
pub enum Unread {
    /// Its file isn't the one the manifest lists: `SC-E1120`.
    Differs(Diagnostic),
    /// Its file can't be read, as this says.
    File(String),
}

/// A font found: what it is called, and its file's bytes.
pub type Found = (String, Vec<u8>);

/// The font that `name` names in the checkout `dir`, checked against its manifest's sum: `Ok(None)` when no
/// manifest lists it.
pub fn read(dir: &Path, name: &str) -> Result<Option<Found>, Unread> {
    let mut listed = Vec::new();
    for manifest in MANIFESTS {
        // A checkout may lack the Latin manifest, which is a later addition.
        if let Ok(text) = std::fs::read_to_string(dir.join(manifest)) {
            listed.extend(entries(&text));
        }
    }
    let Some(entry) = find(&listed, name) else { return Ok(None) };
    let path = dir.join(&entry.file);
    let bytes = crate::files::read_capped(&path).map_err(|error| Unread::File(format!("{}: {error}", path.display())))?;
    let sum = Sha256::digest(&bytes).iter().fold(String::with_capacity(64), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    });
    if sum != entry.sha256 {
        let message = format!(
            "{} has the SHA-256 {sum}, and the manifest of {DIR} gives {}; it isn't read. Update the checkout, or check it out again.",
            path.display(),
            entry.sha256
        );
        return Err(Unread::Differs(Diagnostic::new(Code::FontFileNotPinned, message)));
    }
    Ok(Some((format!("{} {}", entry.family, entry.style), bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use stitchcraft_testkit::temp::TempDir;

    const MANIFEST: &str = "# family | style | file | scripts | licence | licence file | sha256 | source\n\
        Camp Sans | Regular | fonts/camp/CampSans-Regular.ttf | Latn | OFL-1.1 | fonts/camp/OFL.txt | ABC | https://example.org\n\
        Camp Sans | Bold | fonts/camp/CampSans-Bold.ttf | Latn | OFL-1.1 | fonts/camp/OFL.txt | def | https://example.org\n\
        Elk Serif | Variable | fonts/elk/ElkSerif.ttf | Latn | OFL-1.1 | fonts/elk/OFL.txt | 012 | https://example.org\n\
        too | few | fields\n";

    #[test]
    fn req_font_038_a_font_is_found_by_family_and_style() {
        let listed = entries(MANIFEST);
        assert_eq!(listed.len(), 3);
        assert_eq!(listed[0].sha256, "abc");
        assert_eq!(find(&listed, "camp sans bold").map(|e| e.style.as_str()), Some("Bold"));
        assert_eq!(find(&listed, "Camp Sans").map(|e| e.style.as_str()), Some("Regular"));
        assert_eq!(find(&listed, "Elk Serif").map(|e| e.style.as_str()), Some("Variable"));
        assert_eq!(find(&listed, "Elk Serif Bold"), None);
    }

    #[test]
    fn req_font_038_a_font_file_is_read_only_when_its_sum_is_the_manifest_s() {
        let dir = TempDir::new("craft-fonts");
        // Not a font: the sum is all that is checked here.
        let bytes = b"not a font".to_vec();
        let sum = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect::<String>();
        std::fs::create_dir_all(dir.join("fonts/camp")).unwrap();
        std::fs::write(dir.join("fonts/camp/CampSans-Regular.ttf"), &bytes).unwrap();
        let line = |sum: &str| format!("Camp Sans | Regular | fonts/camp/CampSans-Regular.ttf | Latn | OFL-1.1 | x | {sum} | y\n");
        std::fs::write(dir.join("fonts/latin-manifest.txt"), line(&sum)).unwrap();
        assert_eq!(read(&dir.join(""), "Camp Sans").unwrap(), Some(("Camp Sans Regular".to_string(), bytes)));
        assert_eq!(read(&dir.join(""), "Elk").unwrap(), None);
        std::fs::write(dir.join("fonts/latin-manifest.txt"), line(&"0".repeat(64))).unwrap();
        let Unread::Differs(differs) = read(&dir.join(""), "Camp Sans").unwrap_err() else { panic!("the sum differs") };
        assert_eq!(differs.code, Code::FontFileNotPinned);
        std::fs::remove_file(dir.join("fonts/camp/CampSans-Regular.ttf")).unwrap();
        assert!(matches!(read(&dir.join(""), "Camp Sans").unwrap_err(), Unread::File(_)));
    }
}
