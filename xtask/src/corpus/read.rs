//! Every font file of the corpus read with `stitchcraft-outlines` (`REQ-FONT-037`).
//!
//! The steps after M15.2 digitize the corpus's glyphs, so each file must open, shape and outline first.
//! `cargo xtask corpus --font-files` reads them once they are in place: each face of a file, at its Regular
//! and at each of its named instances, with [`LINE`] set in it. A refusal, a budget run out or a glyph not
//! drawn fails the run. A character a font lacks doesn't: it is counted, as some fonts have no digits.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use stitchcraft_core::{Budget, Code};
use stitchcraft_outlines::{Failed, Font, Instance, faces};

/// The line set in every font: capitals, small letters, a kerned pair, digits and punctuation, and no name
/// of a person or a place but invented ones.
pub const LINE: &str = "Lakeside AVA Camp, 0123456789. Fox jumps over Rosa's garden";

/// The budget of each face and instance: generous, as a variable font's outlines cost more.
const BUDGET: Budget = Budget { max_stitches: 1, max_work: 50_000_000 };

/// What reading the files came to.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Files read.
    pub files: usize,
    /// Faces read, a collection's each.
    pub faces: usize,
    /// Instances read: each face's Regular and its named instances.
    pub instances: usize,
    /// Glyphs placed, with or without an outline.
    pub glyphs: usize,
    /// What the lines said, by code.
    pub warnings: BTreeMap<String, usize>,
    /// What failed: a file, a face or an instance, and why.
    pub failures: Vec<String>,
}

impl Tally {
    /// One line of numbers.
    pub fn summary(&self) -> String {
        let warnings: Vec<String> = self.warnings.iter().map(|(code, n)| format!("{code} {n}")).collect();
        let warnings = if warnings.is_empty() { "none".to_string() } else { warnings.join(", ") };
        format!(
            "{} files, {} faces, {} instances, {} glyphs, warnings: {warnings}, failures: {}",
            self.files,
            self.faces,
            self.instances,
            self.glyphs,
            self.failures.len()
        )
    }
}

/// Reads one face at one instance into `tally`.
fn instance(tally: &mut Tally, bytes: &[u8], face: u32, at: &Instance, name: &str) {
    tally.instances += 1;
    let mut meter = BUDGET.meter();
    let result = Font::open(bytes.to_vec(), face, at, &mut meter).and_then(|font| font.line(LINE, &mut meter));
    match result {
        Ok(line) => {
            tally.glyphs += line.glyphs.len();
            for said in &line.said {
                *tally.warnings.entry(said.code.to_string()).or_default() += 1;
                if said.code == Code::GlyphNotDrawn {
                    tally.failures.push(format!("{name}: {said}"));
                }
            }
        }
        Err(Failed::Refused(d)) => tally.failures.push(format!("{name}: {d}")),
        Err(Failed::Exhausted(e)) => tally.failures.push(format!("{name}: {e}")),
    }
}

/// Reads each of `paths`, named by its path below `base`.
pub fn read(base: &Path, paths: &[PathBuf]) -> Result<Tally, String> {
    let mut tally = Tally::default();
    for path in paths {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let shown = path.strip_prefix(base).unwrap_or(path).display().to_string();
        tally.files += 1;
        let count = faces(&bytes);
        if count == 0 {
            tally.failures.push(format!("{shown}: not a font"));
        }
        for face in 0..count {
            tally.faces += 1;
            let name = format!("{shown} #{face}");
            instance(&mut tally, &bytes, face, &Instance::Regular, &format!("{name} Regular"));
            let named = Font::open(bytes.clone(), face, &Instance::Default, &mut BUDGET.meter())
                .and_then(|f| f.instances(&mut BUDGET.meter()).map_err(Failed::Exhausted));
            for instance_name in named.unwrap_or_default() {
                instance(&mut tally, &bytes, face, &Instance::Named(instance_name.clone()), &format!("{name} {instance_name}"));
            }
        }
    }
    Ok(tally)
}

/// The font files of both pins in the cache: the Google files and craft-fonts' manifest's, those in place.
pub fn corpus_files(cache: &Path) -> Result<(Vec<PathBuf>, usize), String> {
    let root = crate::util::root();
    let (google, families) = super::files::google(&crate::util::read(&root.join(super::files::GOOGLE))?)?;
    let craft = super::files::craft(&crate::util::read(&root.join(super::files::CRAFT))?)?;
    let mut pinned: Vec<PathBuf> = families.iter().flat_map(|f| &f.files).map(|f| cache.join(google.folder()).join(&f.path)).collect();
    let manifest = cache.join(craft.pin.folder()).join(&craft.manifest);
    if let Ok(text) = std::fs::read_to_string(&manifest) {
        pinned.extend(super::files::manifest(&text)?.iter().map(|l| cache.join(craft.pin.folder()).join(&l.file.path)));
    }
    pinned.retain(|p| p.extension().is_some_and(|e| ["ttf", "otf", "ttc", "otc"].contains(&e.to_string_lossy().to_lowercase().as_str())));
    let all = pinned.len();
    pinned.retain(|p| p.is_file());
    Ok((pinned, all))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_font_037_every_font_file_of_the_corpus_reads() {
        let cache = crate::corpus::cache().unwrap();
        let (files, all) = corpus_files(&cache).unwrap();
        if files.is_empty() {
            println!("skipped: no font file of the corpus is in {}; `cargo xtask corpus --font-files` fetches them", cache.display());
            return;
        }
        let tally = read(&cache, &files).unwrap();
        println!("{} of {all} pinned font files: {}", files.len(), tally.summary());
        assert_eq!(tally.failures, Vec::<String>::new());
        assert_eq!((tally.files, tally.faces), (files.len(), files.len()));
    }

    #[test]
    fn a_file_that_isnt_a_font_and_a_font_with_instances_are_tallied() {
        let dir = crate::util::root().join("target/xtask-tests/font-read");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let files = [("variable.ttf", stitchcraft_testkit::fonts::variable()), ("text.ttf", b"not a font".to_vec())];
        for (name, bytes) in &files {
            std::fs::write(dir.join(name), bytes).unwrap();
        }
        let tally = read(&dir, &files.iter().map(|(n, _)| dir.join(n)).collect::<Vec<_>>()).unwrap();
        assert_eq!((tally.files, tally.faces, tally.instances), (2, 1, 4));
        assert_eq!(tally.failures, ["text.ttf: not a font"]);
        // The built font lacks most of the line's letters: each instance says so once.
        assert_eq!(tally.warnings, BTreeMap::from([("SC-W1107".to_string(), 4)]));
        assert_eq!(tally.summary(), format!("2 files, 1 faces, 4 instances, {} glyphs, warnings: SC-W1107 4, failures: 1", tally.glyphs));
    }
}
