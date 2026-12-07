//! `cargo xtask corpus --font-files --sample`: each font file of the corpus's sample, as `stitch font sample`
//! makes it, with the report's totals per font and for all, the "before" that M15.5 to M15.8 are measured
//! against (M15.4, `REQ-FONT-045`, `docs/src/plan/roadmap.md` › findings).
//!
//! **What.** Each font file of both pins, at its Regular, is sampled at the default heights
//! (`sample::LEAST_HEIGHT`, `sample::GREATEST_HEIGHT`) for the reference machine: each glyph it maps planned
//! alone at each height, and its sheets laid out. A line per font and height gives the report's totals, and
//! the last lines the totals of all the fonts.
//!
//! **Why apart from the tests.** It plans each glyph of 97 fonts twice, which takes most of an hour
//! optimized. The `font-files` workflow runs it every night after M15.3's baseline, and a case runs it on one
//! font where the files are fetched.

use std::path::{Path, PathBuf};

use stitchcraft_core::Budget;
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_svg::lettering::sample::{self, FontFile, GREATEST_HEIGHT, LEAST_HEIGHT, OnSheets, Totals};

/// The default heights of a font file's sample, in millimetres.
fn heights() -> Result<[f64; 2], String> {
    let height = |setting: &stitchcraft_svg::lettering::Setting| setting.default.parse::<f64>().map_err(|e| format!("{}: {e}", setting.name));
    Ok([height(&LEAST_HEIGHT)?, height(&GREATEST_HEIGHT)?])
}

/// What a font's sample is counted as: its totals at each height, its sheets and its kerned pairs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Counted {
    /// The totals at each height.
    pub totals: Vec<Totals>,
    /// Its sheets, and the kerned pairs found.
    pub sheets: usize,
    pub pairs: usize,
    /// The fonts counted.
    pub fonts: usize,
}

impl Counted {
    /// `other` added to these.
    pub fn add(&mut self, other: &Counted) {
        if self.totals.is_empty() {
            self.totals = other.totals.iter().map(|t| Totals { height: t.height, ..Totals::default() }).collect();
        }
        for (into, from) in self.totals.iter_mut().zip(&other.totals) {
            into.glyphs += from.glyphs;
            into.refused += from.refused;
            into.mixed += from.mixed;
            into.stitches += from.stitches;
            into.jumps += from.jumps;
            into.trims += from.trims;
            into.jumps_inside += from.jumps_inside;
            into.jumped += from.jumped;
            from.stitch_types.iter().for_each(|(k, v)| *into.stitch_types.entry(k.clone()).or_default() += v);
            from.said.iter().for_each(|(k, v)| *into.said.entry(k.clone()).or_default() += v);
        }
        self.sheets += other.sheets;
        self.pairs += other.pairs;
        self.fonts += other.fonts;
    }

    /// A line of the report for each height.
    pub fn lines(&self) -> Vec<String> {
        let map = |m: &std::collections::BTreeMap<String, usize>| m.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ");
        self.totals
            .iter()
            .map(|t| {
                format!(
                    "at {} mm: glyphs {}, refused {}, of mixed stitch types {}, jumps inside glyphs {} in {} glyphs, trims {}, stitches {}; \
                     stitch types: {}; said: {}; sheets {}, kerned pairs {}",
                    t.height,
                    t.glyphs,
                    t.refused,
                    t.mixed,
                    t.jumps_inside,
                    t.jumped,
                    t.trims,
                    t.stitches,
                    map(&t.stitch_types),
                    map(&t.said),
                    self.sheets,
                    self.pairs
                )
            })
            .collect()
    }
}

/// The counts of the font file `bytes`, called `name`: `Err` with why when it can't be opened or sampled.
pub fn font(bytes: Vec<u8>, name: &str) -> Result<Counted, String> {
    let font = Font::open(bytes, 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).map_err(|_| format!("{name}: not opened"))?;
    let made = sample::sample(&FontFile { font: &font, name, heights: heights()? }, &OnSheets::All, REFERENCE, &Budget::DEFAULT)
        .map_err(|said| format!("{name}: {said}"))?;
    Ok(Counted { totals: sample::totals(&made.glyphs, &made.heights), sheets: made.sheets.len(), pairs: made.pairs_found, fonts: 1 })
}

/// The report of the font files `files`, shown from `base`, each line given to `say` as it is made. The fonts
/// are sampled as many at a time as there are processors, and their lines said in the files' order.
pub fn report(base: &Path, files: &[PathBuf], say: &mut dyn FnMut(String)) -> Result<(), String> {
    let shown = |file: &PathBuf| file.strip_prefix(base).unwrap_or(file).display().to_string();
    let (mut all, mut unread) = (Counted::default(), None);
    crate::util::each_in_order(
        files,
        |file| std::fs::read(file).map_err(|e| format!("{}: {e}", shown(file))).map(|bytes| font(bytes, &shown(file))),
        |file, sampled| match sampled {
            _ if unread.is_some() => {}
            Err(why) => unread = Some(why),
            Ok(Ok(counted)) => {
                counted.lines().into_iter().for_each(|line| say(format!("{} {line}", shown(file))));
                all.add(&counted);
            }
            Ok(Err(why)) => say(format!("{}: no sample: {why}", shown(file))),
        },
    );
    if let Some(why) = unread {
        return Err(why);
    }
    all.lines().into_iter().for_each(|line| say(format!("all {} of {} files {line}", all.fonts, files.len())));
    Ok(())
}

/// `cargo xtask corpus --font-files --sample`: the report of every font file of the corpus in the cache.
pub fn run() -> Result<(), String> {
    let cache = super::cache()?;
    let (files, all) = super::read::corpus_files(&cache)?;
    if files.is_empty() {
        println!("skipped: no font file of the corpus is in {}; `cargo xtask corpus --font-files` fetches them", cache.display());
        return Ok(());
    }
    println!("samples: {} of {all} pinned font files, at {:?} mm", files.len(), heights()?);
    report(&cache, &files, &mut |line| println!("{line}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_font_045_the_samples_totals_count_a_font_built_in_code() {
        let counted = font(stitchcraft_testkit::fonts::word(), "word").unwrap();
        assert_eq!(counted.totals.iter().map(|t| (t.height, t.glyphs)).collect::<Vec<_>>(), [(6.0, 8), (25.0, 8)]);
        assert_eq!((counted.sheets, counted.pairs, counted.fonts), (1, 3, 1));
        let mut all = Counted::default();
        all.add(&counted);
        all.add(&counted);
        assert_eq!((all.totals[1].glyphs, all.fonts, all.pairs), (16, 2, 6));
        assert!(all.lines()[0].starts_with("at 6 mm: glyphs 16, refused "), "{:?}", all.lines());
        assert!(font(b"not a font".to_vec(), "noise").is_err());
        let mut said = Vec::new();
        report(Path::new("/"), &[PathBuf::from("/nothing/here.ttf")], &mut |line| said.push(line)).unwrap_err();
    }

    #[test]
    fn req_font_045_the_samples_run_on_a_font_of_the_corpus_where_it_is_fetched() {
        let cache = crate::corpus::cache().unwrap();
        let (files, _) = crate::corpus::read::corpus_files(&cache).unwrap();
        let Some(file) = files.first() else {
            println!("skipped: no font file of the corpus is in {}; `cargo xtask corpus --font-files` fetches them", cache.display());
            return;
        };
        let mut said = Vec::new();
        report(&cache, std::slice::from_ref(file), &mut |line| said.push(line)).unwrap();
        assert!(said.last().unwrap().starts_with("all 1 of 1 files at 25 mm: glyphs "), "{said:?}");
    }
}
