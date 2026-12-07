//! A line of text shaped in a font: each glyph placed, with its outline.
//!
//! harfrust shapes the line as HarfBuzz would, with the font's default features: its advances, kerning from
//! `kern` or `GPOS`, ligatures, marks placed on their bases, and the forms a script needs. It takes the
//! direction and script from the text, as HarfBuzz guesses them. A line of one direction is placed left to
//! right in the order it reads. A line that mixes directions isn't reordered by the Unicode bidirectional
//! algorithm, which lettering doesn't do yet: it is shaped in its first letters' direction and `SC-W1124`
//! says so, rather than sewing the other words backwards unsaid.
//!
//! Each glyph's outline is drawn once for the line, however often it appears. A character the font lacks
//! is shaped as glyph 0, which is left out with its advance kept, and `SC-W1107` names it. A glyph that
//! can't be drawn is left out the same way, and `SC-W1123` names it.

use std::collections::BTreeMap;

use harfrust::{Buffer, Direction, ShapeOptions, ShaperFont};
use skrifa::GlyphId;
use skrifa::font::glyph::outline::{DrawMemory, DrawOptions};
use stitchcraft_core::{Code, Diagnostic, Exhausted, Meter};

use crate::font::{Failed, Font};
use crate::outline::{MAX_GLYPH_COMMANDS, Outline, Pen};

/// The most characters a line may have.
pub const MAX_LINE_CHARS: usize = 1_000;

/// A glyph of a line, placed.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// The glyph's id in the font.
    pub glyph: u32,
    /// Where in the text, in bytes, the characters it sets begin.
    pub cluster: usize,
    /// Where its origin is: the pen's position and the glyph's offset, in font units.
    pub x: i32,
    /// How far above the baseline its origin is, in font units: a mark's offset, or 0.
    pub y: i32,
    /// How far it moves the pen, in font units, kerning included.
    pub advance: i32,
    /// Its outline, or `None` when it is left out: a character the font lacks (`SC-W1107`), or a glyph that
    /// can't be drawn (`SC-W1123`).
    pub outline: Option<Outline>,
}

/// A line of text set in a font.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// The glyphs, left to right.
    pub glyphs: Vec<Placed>,
    /// The line's width: the sum of its advances, in font units.
    pub advance: i64,
    /// What the line says: the warnings `SC-W1107`, `SC-W1123` and `SC-W1124`.
    pub said: Vec<Diagnostic>,
}

/// Scripts written right to left, by their ISO 15924 tags.
const RIGHT_TO_LEFT: [&[u8; 4]; 12] = [b"Arab", b"Hebr", b"Syrc", b"Thaa", b"Nkoo", b"Samr", b"Mand", b"Adlm", b"Rohg", b"Yezi", b"Mend", b"Hung"];
/// Scripts of no direction of their own: punctuation, digits, combining marks and the unknown.
const NEUTRAL: [&[u8; 4]; 3] = [b"Zyyy", b"Zinh", b"Zzzz"];

/// A character and its code point, as the messages name it.
fn named(c: char) -> String {
    format!("`{c}` (U+{:04X})", u32::from(c))
}

/// The warning for a line whose letters take 2 directions, when it was shaped in `direction`.
fn mixed(text: &str, direction: Direction) -> Option<Diagnostic> {
    let rtl = direction == Direction::RightToLeft;
    let other = text.chars().find(|&c| {
        let tag = harfrust::unicode::script(u32::from(c)).tag().to_be_bytes();
        !NEUTRAL.contains(&&tag) && RIGHT_TO_LEFT.contains(&&tag) != rtl
    })?;
    let (shaped, of) = if rtl { ("right to left", "left") } else { ("left to right", "right") };
    Some(Diagnostic::new(
        Code::TextDirectionsMixed,
        format!(
            "The line was shaped {shaped}, and {} begins words written {of} to {}: they stand in the wrong order.",
            named(other),
            if rtl { "right" } else { "left" }
        ),
    ))
}

impl Font {
    /// Shapes `text` into a line of placed glyphs with their outlines. Charges a unit for each character,
    /// each glyph and each outline command.
    pub fn line(&self, text: &str, meter: &mut Meter) -> Result<Line, Failed> {
        let count = text.chars().count();
        if count > MAX_LINE_CHARS {
            let message = format!("The line has {count} characters, more than the {MAX_LINE_CHARS} a line may have, so nothing was set.");
            return Err(Failed::Refused(Diagnostic::new(Code::LineTooLong, message)));
        }
        meter.charge(count as u64)?;
        let shaper = ShaperFont::new(&self.font);
        let mut buffer = Buffer::new();
        buffer.push_str(text);
        buffer.guess_segment_properties();
        let mut said: Vec<Diagnostic> = mixed(text, buffer.direction()).into_iter().collect();
        let unshaped = |why: &str| Failed::Refused(Diagnostic::new(Code::FontNotRead, format!("The font file isn't read: its tables {why}.")));
        harfrust::shape(&shaper, &mut buffer, ShapeOptions::new()).map_err(|_| unshaped("can't shape the line"))?;
        if !buffer.allocation_successful() {
            return Err(unshaped("need more room than a line may take to shape it"));
        }
        let glyphs = self.font.outline_glyphs();
        let mut drawn: BTreeMap<u32, Option<Outline>> = BTreeMap::new();
        let mut missing: Vec<char> = Vec::new();
        let mut unmapped: Vec<usize> = Vec::new();
        // Where each cluster's characters end: at the next cluster's start, or the text's end. harfrust
        // merges a mark into its base's cluster, so a cluster may hold several characters.
        let mut starts: Vec<usize> = buffer.glyph_infos().iter().map(|info| info.cluster as usize).collect();
        starts.sort_unstable();
        starts.dedup();
        let charmap = self.font.charmap();
        let mut placed = Vec::with_capacity(buffer.len());
        let mut pen: i64 = 0;
        for (info, position) in buffer.glyph_infos().iter().zip(buffer.glyph_positions()) {
            meter.charge(1)?;
            let cluster = info.cluster as usize;
            let end = starts.iter().copied().find(|&start| start > cluster).unwrap_or(text.len());
            let characters = text.get(cluster..end).unwrap_or_default();
            let outline = if info.glyph_id == 0 {
                let mut lacked = false;
                for c in characters.chars() {
                    meter.charge(1)?;
                    if charmap.map_unicode(c).is_none_or(|g| g.to_u32() == 0) {
                        lacked = true;
                        if !missing.contains(&c) {
                            missing.push(c);
                        }
                    }
                }
                if !lacked && !unmapped.contains(&cluster) {
                    unmapped.push(cluster);
                }
                None
            } else if let Some(outline) = drawn.get(&info.glyph_id) {
                outline.clone()
            } else {
                let outline = match draw(&glyphs, info.glyph_id, meter)? {
                    Ok(outline) => Some(outline),
                    Err(why) => {
                        let message = format!(
                            "Glyph {} of the font, for {}, isn't drawn: {why}. It is left out, and its advance kept.",
                            info.glyph_id,
                            characters.chars().map(named).collect::<Vec<_>>().join(", ")
                        );
                        said.push(Diagnostic::new(Code::GlyphNotDrawn, message));
                        None
                    }
                };
                drawn.insert(info.glyph_id, outline.clone());
                outline
            };
            // A line of 1,000 glyphs of 65,535 units each stays far inside an i32.
            let x = i32::try_from(pen.saturating_add(i64::from(position.x_offset))).unwrap_or(i32::MAX);
            placed.push(Placed { glyph: info.glyph_id, cluster, x, y: position.y_offset, advance: position.x_advance, outline });
            pen = pen.saturating_add(i64::from(position.x_advance));
        }
        if !unmapped.is_empty() {
            let at: Vec<String> = unmapped.iter().map(|&c| format!("byte {c}")).collect();
            let message = format!(
                "The font gives no glyph for the characters at {}, though it has a glyph for each of them: they are left out, and their place kept.",
                at.join(", ")
            );
            said.insert(0, Diagnostic::new(Code::CharacterNotInFont, message));
        }
        if !missing.is_empty() {
            let names: Vec<String> = missing.iter().copied().map(named).collect();
            let message = format!("The font has no glyph for {}. Each is left out, and its place kept.", names.join(", "));
            said.insert(0, Diagnostic::new(Code::CharacterNotInFont, message));
        }
        Ok(Line { glyphs: placed, advance: pen, said })
    }
}

/// Glyph `glyph`'s outline, or why it can't be drawn. Charges a unit for each command drawn.
pub(crate) fn draw(
    glyphs: &skrifa::font::glyph::outline::OutlineGlyphs<'_>,
    glyph: u32,
    meter: &mut Meter,
) -> Result<Result<Outline, String>, Exhausted> {
    let Some(outline) = glyphs.get(GlyphId::new(glyph)) else {
        return Ok(Err("the font has no outline for it".to_string()));
    };
    let mut pen = Pen::default();
    let result = outline.draw(&DrawOptions::new(), DrawMemory::Scratch, &mut pen);
    let over = pen.over;
    let (commands, outline) = pen.finish();
    meter.charge(commands as u64)?;
    Ok(match result {
        Err(error) => Err(format!("its outline doesn't read ({error})")),
        Ok(_) if over => Err(format!("it has more than {MAX_GLYPH_COMMANDS} outline commands")),
        Ok(_) => Ok(outline),
    })
}
