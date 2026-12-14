//! `cargo xtask corpus --font-files --glyphs`: the corpus's glyphs digitized at 3 heights, the baseline that
//! M15.4 to M15.10 are measured against (M15.3, `REQ-FONT-042`, `docs/src/design/fonts.md` › The corpus
//! digitized).
//!
//! **What.** Each font file of both pins, at its Regular, sets a line of capitals, one of small letters, one of
//! digits and one of punctuation with `stitchcraft_svg::lettering::glyphs::set`, as `stitch lettering --font`
//! does, at capitals [`HEIGHTS`] millimetres tall. Each glyph is then planned alone for the reference machine,
//! as the command plans a text, so that the jumps counted are those inside a glyph.
//!
//! **Before and after.** The rules of a glyph are M13's with 2 changes, and the corner rule is one of them.
//! Each glyph is also digitized as an ordinary automatic area with specks and the background off, M13's rules
//! alone, and its refused parts are counted by cause on both sides: at a stroke's own end, along a bend, at a
//! corner, rails that can't be drawn, and with a hole.
//!
//! **Why apart from the tests.** It digitizes about 22,000 glyphs, which takes minutes. The `font-files`
//! workflow runs it every night after the fetch, and a case runs it on one font where the files are fetched.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use stitchcraft_core::{Budget, Code, Severity};
use stitchcraft_engine::auto::{self, Cause};
use stitchcraft_engine::design::{Design, DesignSettings, Element, Shape};
use stitchcraft_engine::generators::satin::SATIN_COLUMN;
use stitchcraft_engine::plan;
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{StitchKind, StitchPlan};
use stitchcraft_svg::lettering::{Lettering, glyphs};

/// The capitals' heights the glyphs are digitized at, in millimetres: small lettering, inside the heights of
/// Ink/Stitch's small fonts, middle, inside the hand-made Кирилиця's, and large, past the median least height
/// of Ink/Stitch's fonts.
pub const HEIGHTS: [f64; 3] = [6.0, 12.0, 25.0];

/// The lines set in each font.
pub const LINES: [&str; 4] = ["ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz", "0123456789", ".,:;!?'\"-()&/"];

/// The limit of thickness a spot is counted against, in fills.
const LIMIT: f64 = 4.0;

/// What the glyphs of a font, or of several, at one height, are counted as.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Counts {
    /// Glyphs with an outline.
    pub glyphs: usize,
    /// Glyphs with a part filled.
    pub filled: usize,
    /// Parts by the rule they sewed by, as `SC-I0912` names it.
    pub rules: BTreeMap<String, usize>,
    /// Satin columns, and those shorter than 1 mm.
    pub columns: usize,
    pub short: usize,
    /// Jumps inside glyphs, and the glyphs with one.
    pub jumps: usize,
    pub jumped: usize,
    /// Parts refused by M13's rules alone, by cause, and after the corner rule: the parts not cut, which stay
    /// filled, and the pieces still not clean satin columns, which sew as satin or a run, each by cause.
    pub before: BTreeMap<String, usize>,
    pub after: BTreeMap<String, usize>,
    pub pieces: BTreeMap<String, usize>,
    /// Parts cut at their corners, and parts left uncut because a piece of theirs can't be measured.
    pub cut: usize,
    pub uncut: usize,
    /// Warnings and errors by code.
    pub said: BTreeMap<String, usize>,
    /// Glyphs that say an error, which `stitch lettering --font` writes nothing for, and lines with one.
    pub erring: usize,
    pub lines: usize,
    pub unwritten: usize,
    /// Each glyph's thickest spot, in fills.
    pub thickest: Vec<f64>,
    /// The planning's time, in seconds.
    pub seconds: f64,
}

impl Counts {
    /// `other` added to these.
    pub fn add(&mut self, other: &Counts) {
        let maps = |into: &mut BTreeMap<String, usize>, from: &BTreeMap<String, usize>| {
            from.iter().for_each(|(k, v)| *into.entry(k.clone()).or_default() += v);
        };
        self.glyphs += other.glyphs;
        self.filled += other.filled;
        maps(&mut self.rules, &other.rules);
        self.columns += other.columns;
        self.short += other.short;
        self.jumps += other.jumps;
        self.jumped += other.jumped;
        maps(&mut self.before, &other.before);
        maps(&mut self.after, &other.after);
        maps(&mut self.pieces, &other.pieces);
        self.cut += other.cut;
        self.uncut += other.uncut;
        maps(&mut self.said, &other.said);
        self.erring += other.erring;
        self.lines += other.lines;
        self.unwritten += other.unwritten;
        self.thickest.extend(&other.thickest);
        self.seconds += other.seconds;
    }

    /// The thickest spot at the median and at most.
    pub fn thickness(&self) -> (f64, f64) {
        let mut sorted = self.thickest.clone();
        sorted.sort_by(f64::total_cmp);
        let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
        (median, sorted.last().copied().unwrap_or(0.0))
    }

    /// One line of the report.
    pub fn line(&self) -> String {
        let (median, most) = self.thickness();
        let map = |m: &BTreeMap<String, usize>| m.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ");
        format!(
            "glyphs {}, saying an error {} (lines {} of {} written nothing), with a part filled {}, columns {} ({} under 1 mm), jumps inside glyphs {} in {} glyphs, cut at corners {}, left uncut {}; \
             refused by M13 alone: {}; still filled after the corner rule: {}; pieces not clean columns: {}; thickest {median:.2} at the median, {most:.2} at most, \
             {} glyphs at {LIMIT}; rules: {}; said: {}; {:.0} s",
            self.glyphs,
            self.erring,
            self.unwritten,
            self.lines,
            self.filled,
            self.columns,
            self.short,
            self.jumps,
            self.jumped,
            self.cut,
            self.uncut,
            map(&self.before),
            map(&self.after),
            map(&self.pieces),
            self.thickest.iter().filter(|t| **t >= LIMIT).count(),
            map(&self.rules),
            map(&self.said),
            self.seconds
        )
    }
}

/// The key a refusal is counted under: its cause, or `hole` for a part with a hole.
fn cause(refused: &auto::Refused) -> String {
    if refused.hole {
        return "hole".to_string();
    }
    match refused.cause {
        Cause::End => "end",
        Cause::Bend => "bend",
        Cause::Corner => "corner",
        Cause::Rails => "rails",
    }
    .to_string()
}

/// How many jumps `plan` makes between stitches, the first jump to the design left out.
fn jumps(plan: &StitchPlan) -> usize {
    let (mut started, mut pending, mut jumps) = (false, false, 0);
    for stitch in plan.blocks.iter().flat_map(|block| &block.stitches) {
        match stitch.kind {
            StitchKind::Normal => {
                jumps += usize::from(pending);
                (started, pending) = (true, false);
            }
            StitchKind::Jump if started => pending = true,
            _ => {}
        }
    }
    jumps
}

/// The parts of `message`, an `SC-I0912`, by rule: "the rule X" for one part, "part N: X" for each listed,
/// and "N X" for each counted after "more:".
fn rules(message: &str, into: &mut BTreeMap<String, usize>) {
    let keys = auto::rules::RULES.map(|rule| rule.id.key());
    let (head, more) = message.split_once("more: ").map_or((message, None), |(head, more)| (head, Some(more)));
    for piece in head.split("rule ").skip(1).chain(head.split(": ").skip(1)) {
        if let Some(key) = keys.iter().find(|key| piece.starts_with(**key)) {
            *into.entry((*key).to_string()).or_default() += 1;
        }
    }
    for item in more.unwrap_or_default().trim_end_matches('.').split(", ") {
        if let Some((n, key)) = item.split_once(' ')
            && let Ok(n) = n.parse::<usize>()
        {
            *into.entry(key.to_string()).or_default() += n;
        }
    }
}

/// What the glyph `element`, set by lettering, is counted as.
pub fn glyph(element: &Element) -> Counts {
    let mut counts = Counts { glyphs: 1, ..Counts::default() };
    let settings = DesignSettings::default();
    // M13's rules alone: an ordinary automatic area, with specks and the background off as a glyph has them.
    let mut alone = Element { lettered: None, ..element.clone() };
    alone.params.set("auto_min_area_mm2", "0");
    alone.params.set("auto_ignore_background", "false");
    if let Ok(made) = auto::digitize(&alone, &settings, &mut Budget::DEFAULT.meter()) {
        made.refused.iter().for_each(|refused| *counts.before.entry(cause(refused)).or_default() += 1);
    }
    // The planning's time, as the report gives it: a tool's measure, not the engine's.
    #[allow(clippy::disallowed_types)]
    let start = std::time::Instant::now();
    let Ok(design) = Design::new(vec![element.clone()], settings) else { return counts };
    let outcome = plan(&design, REFERENCE, &Budget::DEFAULT);
    counts.seconds = start.elapsed().as_secs_f64();
    for said in &outcome.diagnostics {
        match said.code {
            Code::AutoRule => rules(&said.message, &mut counts.rules),
            Code::GlyphPartCut => counts.cut += 1,
            Code::GlyphPartLeftUncut => counts.uncut += 1,
            _ => {}
        }
        if said.severity() != Severity::Info {
            *counts.said.entry(said.code.id().to_string()).or_default() += 1;
        }
    }
    counts.erring = usize::from(outcome.diagnostics.iter().any(|said| said.severity() == Severity::Error));
    if let Some(plan) = &outcome.plan {
        counts.jumps = jumps(plan);
        counts.jumped = usize::from(counts.jumps > 0);
        let thickest = Thickness::of(plan, &mut Budget::DEFAULT.meter()).ok().flatten().map_or(0.0, |t| t.most(Measure::Fills).value);
        counts.thickest.push(thickest);
    }
    if let Ok(made) = auto::digitize(element, &settings, &mut Budget::DEFAULT.meter()) {
        for refused in made.refused.iter().filter(|refused| !refused.cut) {
            let into = if refused.piece { &mut counts.pieces } else { &mut counts.after };
            *into.entry(cause(refused)).or_default() += 1;
        }
        counts.filled = usize::from(made.elements.iter().any(|made| matches!(made.shape, Shape::Fill { .. })));
        for column in made.elements.iter().filter(|made| made.params.get(SATIN_COLUMN) == Some("true")) {
            counts.columns += 1;
            // A column's rails are its path's first 2 subpaths: it is as long as they are on average.
            let rails: Vec<f64> = column
                .shape
                .path()
                .subpaths
                .iter()
                .take(2)
                .map(|rail| {
                    let mut at = rail.start;
                    rail.segments
                        .iter()
                        .map(|segment| {
                            let end = segment.end();
                            let length = at.distance(end);
                            at = end;
                            length
                        })
                        .sum::<f64>()
                })
                .collect();
            let length = rails.iter().sum::<f64>() / rails.len().max(1) as f64;
            counts.short += usize::from(length < 1.0);
        }
    }
    counts
}

/// The counts of the font file `bytes`, called `name`, at each of `heights`: `Err` with why when the font
/// can't be opened or states no capitals' height.
pub fn font(bytes: Vec<u8>, name: &str, heights: &[f64]) -> Result<Vec<Counts>, String> {
    let font = Font::open(bytes, 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).map_err(|_| format!("{name}: not opened"))?;
    let mut all = Vec::with_capacity(heights.len());
    for &height in heights {
        let mut counts = Counts::default();
        for line in LINES {
            // A line none of whose characters the font has sets nothing, as a font of digits alone has no letters.
            let set = match glyphs::set(&font, name, line, height, &Lettering::default(), &Budget::DEFAULT) {
                Ok(set) => set,
                Err(said) if said.code == Code::LetteringUnset => continue,
                Err(said) => return Err(format!("{name}: {said}")),
            };
            let mut line = Counts { lines: 1, ..Counts::default() };
            for element in set.design.elements() {
                line.add(&glyph(element));
            }
            line.unwritten = usize::from(line.erring > 0);
            counts.add(&line);
        }
        all.push(counts);
    }
    Ok(all)
}

/// The report of the font files `files`, shown from `base`, at [`HEIGHTS`], each line given to `say` as it is
/// made: a line for each font and height, and the totals for each height. The fonts are digitized as many at a
/// time as there are processors, and their lines said in the files' order.
pub fn report(base: &Path, files: &[PathBuf], say: &mut dyn FnMut(String)) -> Result<(), String> {
    let shown = |file: &PathBuf| file.strip_prefix(base).unwrap_or(file).display().to_string();
    let mut totals = vec![Counts::default(); HEIGHTS.len()];
    let mut failed = None;
    crate::util::each_in_order(
        files,
        |file| std::fs::read(file).map_err(|e| format!("{}: {e}", shown(file))).and_then(|bytes| font(bytes, &shown(file), &HEIGHTS)),
        |file, counted| match counted {
            _ if failed.is_some() => {}
            Err(why) => failed = Some(why),
            Ok(counted) => {
                for ((height, counts), total) in HEIGHTS.iter().zip(counted).zip(totals.iter_mut()) {
                    say(format!("{} at {height} mm: {}", shown(file), counts.line()));
                    total.add(&counts);
                }
            }
        },
    );
    if let Some(why) = failed {
        return Err(why);
    }
    for (height, total) in HEIGHTS.iter().zip(&totals) {
        say(format!("all {} files at {height} mm: {}", files.len(), total.line()));
    }
    Ok(())
}

/// `cargo xtask corpus --font-files --glyphs`: the report of every font file of the corpus in the cache.
pub fn run() -> Result<(), String> {
    let cache = super::cache()?;
    let (files, all) = super::read::corpus_files(&cache)?;
    if files.is_empty() {
        println!("skipped: no font file of the corpus is in {}; `cargo xtask corpus --font-files` fetches them", cache.display());
        return Ok(());
    }
    println!("glyphs: {} of {all} pinned font files, at {HEIGHTS:?} mm", files.len());
    report(&cache, &files, &mut |line| println!("{line}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_font_042_the_baseline_counts_a_font_built_in_code() {
        // At 40 mm (main: 25 mm, where the s's cut would leave a piece that crowds and it now sews whole, M15.29).
        let counts = font(stitchcraft_testkit::fonts::letters(), "letters", &[40.0]).unwrap();
        let [at] = counts.as_slice() else { panic!("{counts:?}") };
        // v, s, 7, i and H have outlines; the s is refused by M13 alone and cut at its corners.
        assert!(at.glyphs >= 5, "{}", at.line());
        assert!(at.before.values().sum::<usize>() >= 1 && at.cut >= 1, "{}", at.line());
        assert!(at.line().contains("cut at corners"), "{}", at.line());
    }

    #[test]
    fn req_font_042_the_baseline_runs_on_a_font_of_the_corpus_where_it_is_fetched() {
        let cache = crate::corpus::cache().unwrap();
        let (files, _) = crate::corpus::read::corpus_files(&cache).unwrap();
        let Some(file) = files.first() else {
            println!("skipped: no font file of the corpus is in {}; `cargo xtask corpus --font-files` fetches them", cache.display());
            return;
        };
        let counts = font(std::fs::read(file).unwrap(), "first", &[12.0]).unwrap();
        assert!(counts[0].glyphs > 0, "{}", counts[0].line());
    }

    #[test]
    fn req_font_042_rules_are_read_from_what_sc_i0912_says() {
        let mut into = BTreeMap::new();
        rules("This shape sews by the rule column (2.96 mm wide).", &mut into);
        rules("This shape's 5 parts sew by these rules, part 1: line, part 2: compact, part 3: column, and 2 more: 1 line, 1 refused.", &mut into);
        assert_eq!(
            into,
            BTreeMap::from([("column".to_string(), 2), ("compact".to_string(), 1), ("line".to_string(), 2), ("refused".to_string(), 1)])
        );
    }
}
