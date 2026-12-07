//! A font's sample sheets (M15.4, `REQ-FONT-043` to `REQ-FONT-045`): `stitch font sample`.
//!
//! Design: `docs/src/design/fonts.md` › Sample sheets. A sample sheet is the tool the later steps of M15 are
//! measured by (M15.5 to M15.8), so it does 2 things. It sews the font: its glyphs at its least and greatest
//! heights, pangrams and its kerning pairs, laid out to fit a hoop, on as many sheets as that takes. And it
//! measures each glyph, set alone at each height and planned for the machine, as `stitch lettering` plans a
//! text: its stitch types, stitches, jumps and trims, and what was said of it.
//!
//! - **One layout.** Each row is set by lettering itself, [`super::set`] for an embroidery font and
//!   `lettering::glyphs::set` for a font file, through [`Setter`]. Nothing here places a glyph in a line: rows
//!   are only stacked and moved.
//! - **Heights.** An embroidery font's come from its `font.json` ([`Font::heights_mm`]). A font file states
//!   none, until M15.10 measures a range, so its sample takes [`LEAST_HEIGHT`] and [`GREATEST_HEIGHT`],
//!   registered settings with defaults.
//! - **Glyphs refused alone** are left out of the sheets, so that one glyph that can't be sewn doesn't stop
//!   the rest from sewing. `SC-W1130` names them, and the report marks them.
//! - **Kerning pairs.** An embroidery font lists its own. A font file's are found by shaping each pair of its
//!   Basic Latin letters and comparing its advance with the 2 letters' own, so that a `kern` table and
//!   `GPOS` pairs count alike. The [`MOST_PAIRS`] kerned the most are sewn.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::units::MM_PER_SVG_PX;
use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Meter, Severity};
use stitchcraft_engine::auto;
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_engine::generate::stitch_type_of;
use stitchcraft_plan::{MachineProfile, StitchKind, StitchPlan};

use super::{Lettering, Set, Setting, exhausted, unset};
use crate::font::Font;

/// `least_height`: the least height a font file's sample sews at.
pub const LEAST_HEIGHT: Setting = Setting {
    name: "least_height",
    takes: "MM",
    default: "6",
    does: "The capitals' height, in millimetres, of the smaller glyphs of a font file's sample. A font file states no heights it sews at, \
           so the sample sews its glyphs at this height and at the greatest. An embroidery font's sample takes its own from its font.json",
};

/// `greatest_height`: the greatest height a font file's sample sews at.
pub const GREATEST_HEIGHT: Setting = Setting {
    name: "greatest_height",
    takes: "MM",
    default: "25",
    does: "The capitals' height, in millimetres, of the larger glyphs of a font file's sample, and of its kerning pairs. An embroidery \
           font's sample takes its own from its font.json",
};

/// `all_glyphs`: whether a sample's sheets sew every glyph of the font.
pub const ALL_GLYPHS: Setting = Setting {
    name: "all_glyphs",
    takes: "",
    default: "false",
    does: "Sew every glyph of the font on the sheets, not only those of Basic Latin. A font of hundreds of glyphs then takes dozens of \
           sheets. The report measures every glyph either way",
};

/// `characters`: the characters whose glyphs a sample's sheets sew, in place of Basic Latin's.
pub const CHARACTERS: Setting = Setting {
    name: "characters",
    takes: "TEXT",
    default: "",
    does: "The characters whose glyphs the sheets sew, in place of Basic Latin's, as text, such as the letters of another script. The \
           report measures every glyph either way",
};

/// The characters a sample's sheets sew by default: Basic Latin's printable ones, U+0020 to U+007E. Every
/// glyph of a font of hundreds takes dozens of sheets of a 5 × 7 in hoop, which nobody sews, and these are
/// the letters, digits and punctuation most text is set in.
pub const BASIC_LATIN: std::ops::RangeInclusive<char> = ' '..='~';

/// Which glyphs a sample's sheets sew. The report measures every glyph whichever it is.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum OnSheets {
    /// Those of [`BASIC_LATIN`] that the font has.
    #[default]
    BasicLatin,
    /// Every glyph of the font ([`ALL_GLYPHS`]).
    All,
    /// Those of the characters of this text that the font has ([`CHARACTERS`]).
    Named(String),
}

/// The pangrams a sample sews at its least height: each sets every letter of the alphabet, one in small letters
/// and one in capitals.
pub const PANGRAMS: [&str; 2] = ["Sphinx of black quartz, judge my vow.", "PACK MY BOX WITH FIVE DOZEN LIQUOR JUGS."];

/// The most kerning pairs a sample sews: those kerned the most.
pub const MOST_PAIRS: usize = 40;

/// The most characters a sample sews and measures: a font of a CJK script maps tens of thousands.
pub const MOST_CHARACTERS: usize = 1024;

/// The space between 2 rows of a sheet, in millimetres, and between a sheet and its hoop's edge.
const GAP: f64 = 3.0;

/// What a row of a sheet shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// The font's glyphs, a space between each.
    Glyphs,
    /// A pangram, or a part of one.
    Pangram,
    /// Kerning pairs, a space between each.
    Kerning,
}

impl Part {
    /// Its id, as the report names it.
    pub const fn id(self) -> &'static str {
        match self {
            Part::Glyphs => "glyphs",
            Part::Pangram => "pangram",
            Part::Kerning => "kerning",
        }
    }
}

/// A row of a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// What it shows.
    pub part: Part,
    /// The height it is set at, in millimetres.
    pub height: f64,
    /// Its text.
    pub text: String,
}

/// A sheet of a sample: a design for one hoop.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    /// The design, centred on the hoop's centre, its rows from the top down.
    pub design: Design,
    /// Its rows, from the top down.
    pub rows: Vec<Row>,
}

/// A glyph set alone at a height and planned, as the report gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Measured {
    /// The glyph's characters.
    pub glyph: String,
    /// The height it is set at, in millimetres.
    pub height: f64,
    /// The stitch types its elements sew as, by their ids, each once, in order.
    pub stitch_types: Vec<&'static str>,
    /// Its plan's stitches, as `stitch plan --report` counts a design's.
    pub stitches: usize,
    /// Its plan's jumps, the jump to it among them, as `stitch plan --report` counts them.
    pub jumps: usize,
    /// Its plan's trims.
    pub trims: usize,
    /// Its jumps between 2 stitches: the jumps inside the glyph, the first jump to it left out.
    pub jumps_inside: usize,
    /// What setting and planning it said.
    pub diagnostics: Vec<Diagnostic>,
    /// Whether it is refused: it said an error, or sews no stitch.
    pub refused: bool,
}

/// A kerning pair of a font.
#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    /// Its 2 glyphs' characters, one after the other.
    pub pair: String,
    /// How far the second glyph moves from where its advance puts it, in millimetres at the greatest height:
    /// less than 0 closer.
    pub kern: f64,
}

/// A font's sample.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    /// The least and the greatest height, in millimetres.
    pub heights: [f64; 2],
    /// Each glyph measured at the least height, then each at the greatest.
    pub glyphs: Vec<Measured>,
    /// The glyphs the sheets sew, as [`OnSheets`] chose them, in order.
    pub on_sheets: Vec<String>,
    /// The pairs sewn, kerned the most first.
    pub pairs: Vec<Pair>,
    /// How many kerned pairs were found.
    pub pairs_found: usize,
    /// The sheets.
    pub sheets: Vec<Sheet>,
    /// What making the sample said: what is left out (`SC-W1130`) and what setting its rows said.
    pub warnings: Vec<Diagnostic>,
}

/// A font, as a sample sets it.
pub trait Setter {
    /// The least and the greatest height it sews at, in millimetres, or why it can't be told.
    fn heights(&self) -> Result<[f64; 2], Diagnostic>;
    /// Its glyphs' characters, each glyph once, in order.
    fn characters(&self, meter: &mut Meter) -> Result<Vec<String>, Exhausted>;
    /// Its kerned pairs among `characters`, in millimetres at `height`.
    fn pairs(&self, characters: &[String], height: f64, meter: &mut Meter) -> Result<Vec<Pair>, Exhausted>;
    /// `text` set in a line `height` millimetres tall, within `budget`.
    fn set(&self, text: &str, height: f64, budget: &Budget) -> Result<Set, Diagnostic>;
}

/// An embroidery font, in Ink/Stitch's format.
pub struct Embroidery<'f>(pub &'f Font);

impl Setter for Embroidery<'_> {
    fn heights(&self) -> Result<[f64; 2], Diagnostic> {
        let (least, greatest) = self.0.heights_mm();
        if least > 0.0 && least <= greatest && greatest.is_finite() {
            return Ok([least, greatest]);
        }
        Err(unset(format!(
            "The font `{}` gives no size and range of scales in its font.json, so the heights of its sample can't be told.",
            self.0.folder
        )))
    }

    fn characters(&self, meter: &mut Meter) -> Result<Vec<String>, Exhausted> {
        let mut names = Vec::new();
        for name in self.0.default_variant().into_iter().flat_map(|variant| variant.glyphs.keys()) {
            meter.charge(1)?;
            if !name.trim().is_empty() {
                names.push(name.clone());
            }
        }
        Ok(names)
    }

    fn pairs(&self, characters: &[String], height: f64, meter: &mut Meter) -> Result<Vec<Pair>, Exhausted> {
        let size = self.0.settings.size;
        let mut pairs = Vec::new();
        for (key, value) in &self.0.settings.kerning_pairs {
            meter.charge(1)?;
            let (first, second) = match key.split_once(' ') {
                Some((first, second)) => (first.to_string(), second.to_string()),
                None => {
                    let mut chars = key.chars();
                    match (chars.next(), chars.next(), chars.next()) {
                        (Some(first), Some(second), None) => (first.to_string(), second.to_string()),
                        _ => continue,
                    }
                }
            };
            if *value != 0.0 && characters.contains(&first) && characters.contains(&second) {
                // A font's kerning is taken off the second glyph's place, at its size.
                pairs.push(Pair { pair: format!("{first}{second}"), kern: -value * MM_PER_SVG_PX * height / size });
            }
        }
        Ok(pairs)
    }

    fn set(&self, text: &str, height: f64, budget: &Budget) -> Result<Set, Diagnostic> {
        let scale = height / self.0.settings.size * 100.0;
        super::set(self.0, text, &Lettering { scale, ..Lettering::default() }, budget)
    }
}

/// A font file, read by `stitchcraft-outlines`.
#[cfg(feature = "font-files")]
pub struct FontFile<'f> {
    /// The font.
    pub font: &'f stitchcraft_outlines::Font,
    /// What it is called in what is said.
    pub name: &'f str,
    /// The least and the greatest capitals' height, as [`LEAST_HEIGHT`] and [`GREATEST_HEIGHT`] give them.
    pub heights: [f64; 2],
}

#[cfg(feature = "font-files")]
impl Setter for FontFile<'_> {
    fn heights(&self) -> Result<[f64; 2], Diagnostic> {
        let [least, greatest] = self.heights;
        if least > 0.0 && least <= greatest && greatest.is_finite() {
            return Ok(self.heights);
        }
        Err(unset(format!("A sample can't be sewn from {least} mm to {greatest} mm: give 2 heights above 0, the least first.")))
    }

    fn characters(&self, meter: &mut Meter) -> Result<Vec<String>, Exhausted> {
        Ok(self.font.characters(meter)?.into_iter().map(String::from).collect())
    }

    fn pairs(&self, characters: &[String], height: f64, meter: &mut Meter) -> Result<Vec<Pair>, Exhausted> {
        use stitchcraft_outlines::Failed;
        let measured = self.font.measured_cap_height(meter)?;
        let Ok((capitals, _)) = super::glyphs::capitals(self.name, self.font.cap_height(), measured, height) else { return Ok(Vec::new()) };
        let advance = |text: &str, meter: &mut Meter| match self.font.line(text, meter) {
            Ok(line) => Ok(Some(line)),
            Err(Failed::Exhausted(exhausted)) => Err(exhausted),
            Err(Failed::Refused(_)) => Ok(None),
        };
        let letters: Vec<&String> = characters.iter().filter(|c| matches!(c.as_bytes(), [byte] if byte.is_ascii_alphabetic())).collect();
        let mut alone = BTreeMap::new();
        for letter in &letters {
            if let Some(line) = advance(letter, meter)? {
                alone.insert(letter.as_str(), line.advance);
            }
        }
        let mut pairs = Vec::new();
        for first in &letters {
            for second in &letters {
                let pair = format!("{first}{second}");
                let (Some(a), Some(b), Some(line)) = (alone.get(first.as_str()), alone.get(second.as_str()), advance(&pair, meter)?) else {
                    continue;
                };
                let kern = line.advance - a - b;
                if line.glyphs.len() == 2 && kern != 0 {
                    pairs.push(Pair { pair, kern: kern as f64 * height / capitals });
                }
            }
        }
        Ok(pairs)
    }

    fn set(&self, text: &str, height: f64, budget: &Budget) -> Result<Set, Diagnostic> {
        super::glyphs::set(self.font, self.name, text, height, &Lettering::default(), budget)
    }
}

/// `glyph` set alone `height` millimetres tall in `font` and planned for `profile`, within `budget` for each.
pub fn measure(font: &dyn Setter, glyph: &str, height: f64, profile: &MachineProfile, budget: &Budget) -> Measured {
    let mut measured = Measured {
        glyph: glyph.to_string(),
        height,
        stitch_types: Vec::new(),
        stitches: 0,
        jumps: 0,
        trims: 0,
        jumps_inside: 0,
        diagnostics: Vec::new(),
        refused: true,
    };
    let set = match font.set(glyph, height, budget) {
        Ok(set) => set,
        Err(unset) => {
            measured.diagnostics.push(unset);
            return measured;
        }
    };
    // What a font's capitals' height said is the sample's to say, once for each height, not each glyph's.
    measured.diagnostics.extend(set.warnings.into_iter().filter(|said| said.code != Code::CapitalsHeightMeasured));
    // On the hoop's centre, where a machine sews it: digitized elsewhere, a fill's rows lie on another grid.
    let design = match set.design.bounds() {
        Some(bounds) => match set.design.moved([-bounds.center().x(), -bounds.center().y()]) {
            Ok(design) => design,
            Err(far) => {
                measured.diagnostics.push(far);
                return measured;
            }
        },
        None => set.design,
    };
    let settings = DesignSettings::default();
    let (made, _) = auto::digitized(&design, budget);
    let types: BTreeSet<&'static str> = made.iter().filter_map(|element| stitch_type_of(element, &settings)).map(|stitch| stitch.id()).collect();
    measured.stitch_types = types.into_iter().collect();
    let outcome = stitchcraft_engine::plan(&design, profile, budget);
    measured.diagnostics.extend(outcome.diagnostics);
    if let Some(plan) = &outcome.plan {
        let stats = plan.stats();
        (measured.stitches, measured.jumps, measured.trims) = (stats.stitches, stats.jumps, stats.trims);
        measured.jumps_inside = jumps_inside(plan);
    }
    // A glyph that says an error isn't written by `stitch lettering`, though it may have a plan.
    measured.refused = measured.stitches == 0 || measured.diagnostics.iter().any(|said| said.severity() == Severity::Error);
    measured
}

/// How many times `plan` jumps between 2 stitches: the first jump to the design left out.
pub fn jumps_inside(plan: &StitchPlan) -> usize {
    let (mut started, mut pending, mut jumps) = (false, false, 0);
    for stitch in plan.stitches() {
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

/// The sample of `font` for the hoop of `profile`: each glyph measured at each height, and the sheets. Each
/// glyph, row and plan has `budget` to itself, and the work of listing the font's glyphs and pairs is
/// charged to one meter of it. Refused when the heights can't be told, when the font has no glyph, and with
/// `SC-E0004` when listing them needs more work than `budget` allows.
pub fn sample(font: &dyn Setter, on: &OnSheets, profile: &MachineProfile, budget: &Budget) -> Result<Sample, Diagnostic> {
    let heights = font.heights()?;
    let [least, greatest] = heights;
    let mut meter = budget.meter();
    let mut warnings = Vec::new();
    let mut characters = font.characters(&mut meter).map_err(|_| exhausted(budget))?;
    if characters.is_empty() {
        return Err(unset("The font has no glyph to sew a sample of.".to_string()));
    }
    capped(&mut characters, &mut warnings);
    // A character whose glyph draws nothing, as a soft hyphen or a joiner, sets no text: it isn't a glyph to sew.
    let (blank, drawn): (Vec<String>, Vec<String>) =
        characters.into_iter().partition(|c| font.set(c, least, budget).is_err_and(|unset| unset.code == Code::LetteringUnset));
    let characters = drawn;
    if !blank.is_empty() {
        let named: Vec<String> = blank.iter().flat_map(|c| c.chars()).map(|c| format!("U+{:04X}", u32::from(c))).collect();
        let message = format!("{} character(s) draw nothing and are left out of the sample: {}.", named.len(), named.join(" "));
        warnings.push(Diagnostic::new(Code::SampleLeftOut, message));
    }
    if characters.is_empty() {
        return Err(unset("None of the font's characters draws a glyph to sew a sample of.".to_string()));
    }
    let mut glyphs = Vec::with_capacity(2 * characters.len());
    let mut refused: [BTreeSet<String>; 2] = [BTreeSet::new(), BTreeSet::new()];
    for (height, refused) in heights.iter().zip(refused.iter_mut()) {
        for character in &characters {
            let measured = measure(font, character, *height, profile, budget);
            if measured.refused {
                refused.insert(character.clone());
            }
            glyphs.push(measured);
        }
        if !refused.is_empty() {
            let named: Vec<&str> = refused.iter().map(String::as_str).collect();
            let message = format!(
                "{} glyph(s) are left out of the sample at {height} mm, because each says an error or sews nothing when it is planned alone: {}.",
                named.len(),
                named.join(" ")
            );
            warnings.push(Diagnostic::new(Code::SampleLeftOut, message));
        }
    }
    let on_sheets = chosen(&characters, on, &mut warnings);
    let [refused_least, refused_greatest] = &refused;
    let mut pairs = font.pairs(&characters, greatest, &mut meter).map_err(|_| exhausted(budget))?;
    let pairs_found = pairs.len();
    pairs.sort_by(|a, b| b.kern.abs().total_cmp(&a.kern.abs()).then_with(|| a.pair.cmp(&b.pair)));
    pairs.retain(|pair| !pair.pair.chars().any(|c| refused_greatest.contains(&c.to_string())));
    pairs.truncate(MOST_PAIRS);
    let usable = profile.comfort.unwrap_or(profile.hoop);
    let room = [usable.width.get() - 2.0 * GAP, usable.height.get() - 2.0 * GAP];
    let mut rows = Vec::new();
    let kept = |refused: &BTreeSet<String>| on_sheets.iter().filter(|c| !refused.contains(*c)).cloned().collect::<Vec<_>>();
    rows.extend(wrap(font, Part::Glyphs, (&kept(refused_least), least), room, budget, &mut warnings));
    rows.extend(wrap(font, Part::Glyphs, (&kept(refused_greatest), greatest), room, budget, &mut warnings));
    for pangram in PANGRAMS {
        let words: Vec<String> =
            pangram.split(' ').filter(|word| !word.chars().any(|c| refused_least.contains(&c.to_string()))).map(String::from).collect();
        rows.extend(wrap(font, Part::Pangram, (&words, least), room, budget, &mut warnings));
    }
    let shown: Vec<String> = pairs.iter().map(|pair| pair.pair.clone()).collect();
    rows.extend(wrap(font, Part::Kerning, (&shown, greatest), room, budget, &mut warnings));
    let sheets = stacked(rows, room, &mut warnings)?;
    Ok(Sample { heights, glyphs, on_sheets, pairs, pairs_found, sheets, warnings })
}

/// The glyphs of `characters`, the font's, that the sheets sew, as `on` chooses them. `warnings` says when they
/// aren't all of them, and names the characters asked for that the font lacks.
fn chosen(characters: &[String], on: &OnSheets, warnings: &mut Vec<Diagnostic>) -> Vec<String> {
    let (picked, which): (Vec<String>, &str) = match on {
        OnSheets::All => return characters.to_vec(),
        OnSheets::BasicLatin => {
            let latin = characters.iter().filter(|c| matches!(c.as_bytes(), [byte] if BASIC_LATIN.contains(&char::from(*byte)))).cloned();
            (latin.collect(), "those of Basic Latin, U+0020 to U+007E")
        }
        OnSheets::Named(text) => {
            let mut named: Vec<String> = Vec::new();
            for c in text.chars().filter(|c| !c.is_whitespace()).map(String::from) {
                if !named.contains(&c) {
                    named.push(c);
                }
            }
            let (has, lacks): (Vec<String>, Vec<String>) = named.into_iter().partition(|c| characters.contains(c));
            if !lacks.is_empty() {
                let message = format!("{} of the characters named aren't glyphs of the font, and aren't sewn: {}.", lacks.len(), lacks.join(" "));
                warnings.push(Diagnostic::new(Code::SampleLeftOut, message));
            }
            (has, "the characters named")
        }
    };
    let message = format!(
        "The sheets sew {} of the font's {} glyphs, {which}. `stitch font sample --all-glyphs` sews every one, and `--characters TEXT` \
         the ones you name. The report measures every glyph.",
        picked.len(),
        characters.len()
    );
    warnings.push(Diagnostic::new(Code::SampleLeftOut, message));
    picked
}

/// `characters` cut to the first [`MOST_CHARACTERS`], and `warnings` told when they are.
fn capped(characters: &mut Vec<String>, warnings: &mut Vec<Diagnostic>) {
    if characters.len() > MOST_CHARACTERS {
        let message = format!(
            "The font has {} characters, and its sample sews and measures the first {MOST_CHARACTERS}, in the order of their code points.",
            characters.len()
        );
        warnings.push(Diagnostic::new(Code::SampleLeftOut, message));
        characters.truncate(MOST_CHARACTERS);
    }
}

/// A row set, with what it shows.
struct RowSet {
    row: Row,
    design: Design,
}

/// `units` set `height` millimetres tall in rows no wider than `room`'s width, a space between each 2, each row
/// as many as fit: each row's design with its row. A unit wider than the room alone, or that can't be set, is
/// left out, and `warnings` says so. What setting a row said goes to `warnings`, each message once.
fn wrap(
    font: &dyn Setter,
    part: Part,
    (units, height): (&[String], f64),
    room: [f64; 2],
    budget: &Budget,
    warnings: &mut Vec<Diagnostic>,
) -> Vec<RowSet> {
    let mut rows = Vec::new();
    let mut row: Vec<&str> = Vec::new();
    let mut last: Option<Set> = None;
    let close = |row: &mut Vec<&str>, last: &mut Option<Set>, rows: &mut Vec<RowSet>, warnings: &mut Vec<Diagnostic>| {
        if let Some(set) = last.take() {
            for warning in set.warnings {
                if !warnings.contains(&warning) {
                    warnings.push(warning);
                }
            }
            rows.push(RowSet { row: Row { part, height, text: row.join(" ") }, design: set.design });
        }
        row.clear();
    };
    for unit in units {
        // A unit that doesn't fit the row closes it and is tried again on a row of its own, where it is left out
        // if it still doesn't.
        loop {
            let mut tried = row.clone();
            tried.push(unit);
            match font.set(&tried.join(" "), height, budget) {
                Ok(set) if fits(&set.design, room[0]) => {
                    row = tried;
                    last = Some(set);
                    break;
                }
                attempt if row.is_empty() => {
                    left_out(unit, part, height, attempt.err(), warnings);
                    break;
                }
                _ => close(&mut row, &mut last, &mut rows, warnings),
            }
        }
    }
    close(&mut row, &mut last, &mut rows, warnings);
    rows
}

/// Whether `design` is no wider than `width` millimetres.
fn fits(design: &Design, width: f64) -> bool {
    design.bounds().is_some_and(|bounds| bounds.width() <= width)
}

/// Says in `warnings` that `unit` of a row of `part` at `height` is left out: it can't be set, as `unset` says,
/// or is wider than the hoop.
fn left_out(unit: &str, part: Part, height: f64, unset: Option<Diagnostic>, warnings: &mut Vec<Diagnostic>) {
    let why = unset.map_or_else(|| "it is wider than the hoop".to_string(), |unset| format!("it can't be set: {}", unset.message));
    let message = format!("`{unit}` is left out of the sample's {} at {height} mm, because {why}.", part.id());
    warnings.push(Diagnostic::new(Code::SampleLeftOut, message));
}

/// `rows` stacked from the top down onto sheets whose rows fit `room`'s height, `GAP` apart, each sheet
/// centred on the hoop's centre and its elements renumbered by their rows. A row taller than the room is left
/// out, and `warnings` says so.
fn stacked(rows: Vec<RowSet>, room: [f64; 2], warnings: &mut Vec<Diagnostic>) -> Result<Vec<Sheet>, Diagnostic> {
    let mut sheets = Vec::new();
    let mut elements: Vec<Element> = Vec::new();
    let mut shown = Vec::new();
    let mut top = 0.0;
    for RowSet { row, design } in rows {
        let Some(bounds) = design.bounds() else { continue };
        if bounds.height() > room[1] {
            let message = format!("The row `{}` is left out of the sample at {} mm, because it is taller than the hoop.", row.text, row.height);
            warnings.push(Diagnostic::new(Code::SampleLeftOut, message));
            continue;
        }
        if !shown.is_empty() && top + bounds.height() > room[1] {
            sheets.push(sheet(std::mem::take(&mut elements), std::mem::take(&mut shown))?);
            top = 0.0;
        }
        let moved = design.moved([-bounds.min().x(), top - bounds.min().y()])?;
        let number = shown.len();
        for element in moved.elements() {
            let id = ElementId::new(format!("r{number}-{}", element.id))
                .map_err(|_| unset(format!("An element of the row `{}` can't be numbered.", row.text)))?;
            elements.push(Element { id, ..element.clone() });
        }
        top += bounds.height() + GAP;
        shown.push(row);
    }
    if !shown.is_empty() {
        sheets.push(sheet(elements, shown)?);
    }
    Ok(sheets)
}

/// A sheet of `elements` and `rows`, centred on the hoop's centre.
fn sheet(elements: Vec<Element>, rows: Vec<Row>) -> Result<Sheet, Diagnostic> {
    let design = Design::new(elements, DesignSettings::default())?;
    let design = match design.bounds() {
        Some(bounds) => design.moved([-bounds.center().x(), -bounds.center().y()])?,
        None => design,
    };
    Ok(Sheet { design, rows })
}

/// A font's totals at a height.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Totals {
    /// The height, in millimetres.
    pub height: f64,
    /// The glyphs measured.
    pub glyphs: usize,
    /// The glyphs refused.
    pub refused: usize,
    /// The glyphs that sew more than one stitch type.
    pub mixed: usize,
    /// Their stitches, summed.
    pub stitches: usize,
    /// Their jumps, summed.
    pub jumps: usize,
    /// Their trims, summed.
    pub trims: usize,
    /// Their jumps inside glyphs, summed.
    pub jumps_inside: usize,
    /// The glyphs with a jump inside.
    pub jumped: usize,
    /// How many glyphs sew each stitch type, by its id.
    pub stitch_types: BTreeMap<String, usize>,
    /// The warnings and errors said, by code.
    pub said: BTreeMap<String, usize>,
}

/// The totals of `glyphs` at each of `heights`, in their order.
pub fn totals(glyphs: &[Measured], heights: &[f64]) -> Vec<Totals> {
    heights
        .iter()
        .map(|&height| {
            let mut totals = Totals { height, ..Totals::default() };
            for glyph in glyphs.iter().filter(|glyph| glyph.height.total_cmp(&height).is_eq()) {
                totals.glyphs += 1;
                totals.refused += usize::from(glyph.refused);
                totals.mixed += usize::from(glyph.stitch_types.len() > 1);
                totals.stitches += glyph.stitches;
                totals.jumps += glyph.jumps;
                totals.trims += glyph.trims;
                totals.jumps_inside += glyph.jumps_inside;
                totals.jumped += usize::from(glyph.jumps_inside > 0);
                glyph.stitch_types.iter().for_each(|id| *totals.stitch_types.entry((*id).to_string()).or_default() += 1);
                for said in glyph.diagnostics.iter().filter(|said| said.severity() != Severity::Info) {
                    *totals.said.entry(said.code.id().to_string()).or_default() += 1;
                }
            }
            totals
        })
        .collect()
}

#[cfg(test)]
mod tests;
