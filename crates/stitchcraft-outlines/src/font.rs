//! A font opened from its file's bytes, at one instance, with the measures lettering sets text by.
//!
//! A variable font's default instance is often not the one a user means: Montserrat's default is its Thin
//! and Nunito Sans' its ExtraLight. So [`Instance::Regular`] takes the named instance called Regular when
//! the font has one, and the default otherwise. A named instance or axis values the font doesn't have are
//! refused with `SC-E1122`, rather than read at the nearest the font allows, so that text never sews in a
//! weight nobody asked for.
//!
//! skrifa opens a font by reading its table directory, and reads each table only when it is used. So
//! [`Font::open`] checks what every line needs at once: the file's size, the face asked for, the units
//! per em and the glyph count. Anything else damaged shows when a line is shaped or a glyph drawn
//! ([`line`](mod@crate::line)).

use stitchcraft_core::{Code, Diagnostic, Exhausted, Meter};

use skrifa::Tag;
use skrifa::font::{Font as Skrifa, Variation};
use skrifa::raw::FileRef;

use crate::line::draw;
use crate::outline::{Outline, Segment};

/// The largest font file read: 64 MiB. The largest file of the corpus is under 2 MiB, and a font of the
/// CJK scripts with all its weights under 40 MiB.
pub const MAX_FONT_BYTES: usize = 64 << 20;

/// The capitals whose tops measure a font's capitals' height ([`Font::measured_capitals`]): flat-topped ones,
/// which end at it, where a round or pointed capital overshoots it.
pub const MEASURED_CAPITALS: [char; 4] = ['H', 'I', 'E', 'X'];

/// The units per em a font may have, as OpenType's `head` table allows them.
const UNITS_PER_EM: std::ops::RangeInclusive<u16> = 16..=16384;

/// Why a font gave nothing: refused with a coded diagnostic, or the budget ran out (`SC-E0004`, which the
/// caller reports with its own budget and element).
#[derive(Clone, Debug, PartialEq)]
pub enum Failed {
    /// The font or the text was refused, as the diagnostic says.
    Refused(Diagnostic),
    /// The work budget ran out.
    Exhausted(Exhausted),
}

impl From<Exhausted> for Failed {
    fn from(exhausted: Exhausted) -> Self {
        Failed::Exhausted(exhausted)
    }
}

/// Where in a variable font's design space the font is read. A font with no axes reads the same at each.
#[derive(Clone, Debug, PartialEq)]
pub enum Instance {
    /// The named instance whose name is Regular, or else the default.
    Regular,
    /// The default instance, where every axis is at its default.
    Default,
    /// The named instance of this name, such as `Bold`, its letters' case aside.
    Named(String),
    /// Values of axes by their tags, such as `("wght", 650.0)`; an axis not given is at its default.
    Axes(Vec<(String, f32)>),
}

/// A font, read at one instance.
pub struct Font {
    pub(crate) font: Skrifa,
}

/// How many fonts `bytes` holds: 1 for a font file, the count of a collection, and 0 for anything else.
pub fn faces(bytes: &[u8]) -> u32 {
    match FileRef::new(bytes) {
        Ok(FileRef::Font(_)) => 1,
        Ok(FileRef::Collection(collection)) => collection.len(),
        Err(_) => 0,
    }
}

fn refused(code: Code, message: String) -> Failed {
    Failed::Refused(Diagnostic::new(code, message))
}

/// A name of the font's `name` table, in English or else its first language.
fn name_of(font: &Skrifa, id: skrifa::raw::types::NameId, meter: &mut Meter) -> Result<String, Exhausted> {
    let text: String = font.names().get(id).and_then(|n| n.english_or_first()).map(|l| l.name().chars().take(256).collect()).unwrap_or_default();
    meter.charge(text.len() as u64 + 1)?;
    Ok(text)
}

impl Font {
    /// Opens face `face` of a font file or collection, at `instance`. Charges a unit for each named
    /// instance and axis it looks at, and for each character of their names.
    pub fn open(bytes: Vec<u8>, face: u32, instance: &Instance, meter: &mut Meter) -> Result<Font, Failed> {
        let not_read = |why: String| refused(Code::FontNotRead, format!("The font file isn't read: {why}."));
        if bytes.len() > MAX_FONT_BYTES {
            return Err(not_read(format!("it has {} bytes, more than the {MAX_FONT_BYTES} a font may have", bytes.len())));
        }
        let count = faces(&bytes);
        if count == 0 {
            return Err(not_read("it isn't a TrueType or OpenType font or a collection of them".to_string()));
        }
        if face >= count {
            return Err(not_read(format!("it holds {count} font(s), and font {face} was asked for, counting from 0")));
        }
        let font = Skrifa::new(bytes, face).ok_or_else(|| not_read("its table directory can't be read".to_string()))?;
        let units = font.metrics().raw_units_per_em;
        if !UNITS_PER_EM.contains(&units) {
            return Err(not_read(format!("it has {units} units per em, outside 16 to 16,384")));
        }
        if font.num_glyphs() == 0 {
            return Err(not_read("it has no glyphs".to_string()));
        }
        let font = match instance {
            Instance::Default => font,
            Instance::Regular => match find(&font, |name| name.eq_ignore_ascii_case("Regular"), meter)? {
                Some(index) => font.instance_builder().named_instance(index).build(),
                None => font,
            },
            Instance::Named(wanted) => match find(&font, |name| name.eq_ignore_ascii_case(wanted), meter)? {
                Some(index) => font.instance_builder().named_instance(index).build(),
                None => {
                    let names = Font { font }.instances(meter)?;
                    let has = if names.is_empty() { "none".to_string() } else { names.join(", ") };
                    return Err(refused(Code::FontInstanceNotFound, format!("The font has no named instance {wanted}. Its named instances: {has}.")));
                }
            },
            Instance::Axes(values) => {
                let variations = axes(&font, values, meter)?;
                font.instance_builder().variations(variations).build()
            }
        };
        Ok(Font { font })
    }

    /// The names of the font's named instances, in the font's order.
    pub fn instances(&self, meter: &mut Meter) -> Result<Vec<String>, Exhausted> {
        self.font.named_instances().iter().map(|i| name_of(&self.font, i.subfamily_name(), meter)).collect()
    }

    /// The characters the font maps to a glyph of its own, in the order of their code points, without
    /// control characters and spaces: what a sample sheet sews (M15.4). A character mapped to glyph 0, the
    /// font's mark for a missing glyph, isn't one. Charges a unit for each mapping of the font's `cmap`.
    pub fn characters(&self, meter: &mut Meter) -> Result<Vec<char>, Exhausted> {
        let mut characters = Vec::new();
        for (code, glyph) in self.font.charmap().unicodes() {
            meter.charge(1)?;
            if let Some(c) = char::from_u32(code).filter(|c| glyph.to_u32() != 0 && !c.is_control() && !c.is_whitespace()) {
                characters.push(c);
            }
        }
        characters.sort_unstable();
        characters.dedup();
        Ok(characters)
    }

    /// How far glyph `glyph` moves the pen at this instance, in font units, before kerning: its advance in
    /// the font's metrics, 0 for a glyph the font lacks. A glyph's outline can reach past it, as script
    /// letters do into the next one.
    pub fn advance(&self, glyph: u32) -> f64 {
        f64::from(self.font.glyph_metrics().h_advance(skrifa::GlyphId::new(glyph)))
    }

    /// The font's units per em, which its outlines and positions are measured in.
    pub fn units_per_em(&self) -> u16 {
        self.font.metrics().units_per_em
    }

    /// The capitals' height from the font's `OS/2` table at this instance, in font units, when the font
    /// gives one above 0.
    pub fn cap_height(&self) -> Option<f64> {
        self.font.metrics().cap_height.map(|h| h.to_f64()).filter(|h| *h > 0.0)
    }

    /// The capitals' height measured on the font's outlines at this instance, in font units, from the tops of its
    /// flat-topped capitals [`MEASURED_CAPITALS`] (`REQ-FONT-056`): the lowest top and the highest, and their
    /// median between them. The median is the measure, and the range tells how unevenly the font draws them. A
    /// capital the font doesn't map to a glyph of its own, or whose outline is missing or tops out on the
    /// baseline or below, doesn't count, and a font with none of them has no measure. Charges a unit for each
    /// capital and each outline command.
    pub fn measured_capitals(&self, meter: &mut Meter) -> Result<Option<(f64, f64, f64)>, Exhausted> {
        let charmap = self.font.charmap();
        let glyphs = self.font.outline_glyphs();
        let mut tops = Vec::with_capacity(MEASURED_CAPITALS.len());
        for capital in MEASURED_CAPITALS {
            meter.charge(1)?;
            let Some(glyph) = charmap.map_unicode(capital).map(|g| g.to_u32()).filter(|g| *g != 0) else { continue };
            let Ok(outline) = draw(&glyphs, glyph, meter)? else { continue };
            let top = top_of(&outline);
            if top > 0.0 {
                tops.push(top);
            }
        }
        tops.sort_by(f64::total_cmp);
        let middle = |at: usize| tops.get(at).copied();
        Ok(match (middle(tops.len().saturating_sub(1) / 2), middle(tops.len() / 2), tops.first(), tops.last()) {
            (Some(low), Some(high), Some(lowest), Some(highest)) => Some((*lowest, (low + high) / 2.0, *highest)),
            _ => None,
        })
    }

    /// The x-height from the font's `OS/2` table at this instance, in font units, when the font gives one
    /// above 0.
    pub fn x_height(&self) -> Option<f64> {
        self.font.metrics().x_height.map(|h| h.to_f64()).filter(|h| *h > 0.0)
    }

    /// How far apart the font sets its lines at this instance, in font units: its ascender less its
    /// descender, plus its line gap, from `hhea`, or from `OS/2` when the font asks for its typographic
    /// metrics or has no `hhea` line, as a text layout steps from one baseline to the next. A font with
    /// neither sets its lines an em apart. At least 0.
    pub fn line_spacing(&self) -> f64 {
        let metrics = self.font.metrics();
        let line = if metrics.use_typo_metrics { metrics.typo_line.or(metrics.hhea_line) } else { metrics.hhea_line.or(metrics.typo_line) };
        line.map_or(f64::from(metrics.units_per_em), |line| (line.ascender.to_f64() - line.descender.to_f64() + line.line_gap.to_f64()).max(0.0))
    }
}

/// The highest point of `outline`, its control points included, or 0 when it has none above the baseline.
fn top_of(outline: &Outline) -> f64 {
    let ends = |segment: &Segment| match *segment {
        Segment::Line(a) => [a, a, a],
        Segment::Quad(a, b) => [a, b, b],
        Segment::Cubic(a, b, c) => [a, b, c],
    };
    let points = outline.contours.iter().flat_map(|c| std::iter::once(c.start).chain(c.segments.iter().flat_map(ends)));
    points.fold(0.0, |top, p| f64::max(top, f64::from(p.y)))
}

/// The index of the first named instance whose name `matches`.
fn find(font: &Skrifa, matches: impl Fn(&str) -> bool, meter: &mut Meter) -> Result<Option<u32>, Exhausted> {
    for instance in font.named_instances().iter() {
        if matches(&name_of(font, instance.subfamily_name(), meter)?) {
            return Ok(Some(instance.index()));
        }
    }
    Ok(None)
}

/// `values` as variations, each checked against the font's axes.
fn axes(font: &Skrifa, values: &[(String, f32)], meter: &mut Meter) -> Result<Vec<Variation>, Failed> {
    let mut variations = Vec::with_capacity(values.len());
    for (tag, value) in values {
        meter.charge(1)?;
        let axis = <[u8; 4]>::try_from(tag.as_bytes()).ok().and_then(|t| font.axes().get_by_tag(Tag::new(&t)));
        let Some(axis) = axis else {
            let has: Vec<String> = font.axes().iter().map(|a| format!("{} {} to {}", a.tag(), a.min_value(), a.max_value())).collect();
            let has = if has.is_empty() { "none".to_string() } else { has.join(", ") };
            return Err(refused(Code::FontInstanceNotFound, format!("The font has no axis {tag}. Its axes: {has}.")));
        };
        if !(axis.min_value()..=axis.max_value()).contains(value) {
            let message = format!("The value {value} of the axis {tag} lies outside its range, {} to {}.", axis.min_value(), axis.max_value());
            return Err(refused(Code::FontInstanceNotFound, message));
        }
        variations.push(Variation::new(axis.tag(), *value));
    }
    Ok(variations)
}
