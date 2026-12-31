//! A font packed for a program that holds it as bytes and can spend little on reading it (`REQ-FONT-075`): its glyphs as they were read when the
//! program was built, and its kerning by the first glyph.
//!
//! **Why.** A plug-in reads its fonts on every run, within the instructions VectorCraft gives it. Most of a font is of no use to a name of 5
//! letters. Finding those letters in a glyph file means reading all of its XML, and a `font.json` can hold 100,000 kerning pairs. Read once when the plug-in
//! is built, a glyph is found by its label and is then nothing but numbers.
//!
//! **What it is.** [`read`] gives the font that [`super::read`] gives of its folder, and a test compares the 2 for each font built into the plug-ins.
//!
//! - A **glyph file** is packed when all that reading it gives can be written so ([`glyphs`]): nothing was said of it, and its glyphs are
//!   strokes and fills without gradients, clips or guide lines. Any other is kept whole, and read as XML.
//! - The **kerning** is taken out of `font.json` ([`settings`]): the glyphs' labels, and for each first glyph its pairs, by the numbers of the labels.
//!   So a pair that a text doesn't need is passed over without its labels being looked at.
//!
//! **The form of a glyph** is this module's own and no file format: the program that writes it is built with the one that reads it. Numbers
//! are little-endian. A text is its length in bytes and its bytes, and a list its length and its items.

use std::collections::BTreeMap;

use serde_json::{Map, Value};
use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Fix, Mm, Point};
use stitchcraft_engine::design::{Cap, Design, DesignSettings, Element, FillRule, Hints, Join, Path, Segment, Shape, Subpath};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::{Rgb, Thread};
use unicode_normalization::UnicodeNormalization;

use super::{Direction, Font, Glyph, Variant, read_glyph_file, read_with};

/// The key of the kerning in `font.json`.
const KERNING: &str = "kerning_pairs";
/// The number of a first glyph that stands for none: what follows are the pairs whose key joins its 2 labels, each whole in the place of the second. An
/// empty label is one, and Venezia has pairs of it.
const JOINED: u16 = u16::MAX;

/// A `font.json` with its kerning apart, as [`settings`] makes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Apart {
    /// The settings as JSON, without the kerning.
    pub json: String,
    /// The labels of the pairs, each once.
    pub labels: Vec<String>,
    /// For each first glyph the number of its label, how many pairs it has, and each one's second label's number and value. A pair whose key has no
    /// space, as older fonts write them, is a label as a whole.
    pub pairs: Vec<u8>,
}

/// The `font.json` `bytes` with its kerning apart. `None` for settings that don't read as an object, or whose kerning isn't numbers by the pair.
pub fn settings(bytes: &[u8]) -> Option<Apart> {
    let mut settings: Map<String, Value> = serde_json::from_slice(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)).ok()?;
    let mut labels: BTreeMap<String, u16> = BTreeMap::new();
    let mut number = |label: &str| {
        let next = u16::try_from(labels.len()).ok().filter(|next| *next != JOINED)?;
        Some(*labels.entry(label.to_string()).or_insert(next))
    };
    let mut firsts: BTreeMap<u16, Vec<(u16, f64)>> = BTreeMap::new();
    if let Some(pairs) = settings.remove(KERNING) {
        for (pair, value) in pairs.as_object()? {
            let (first, second) = match pair.split_once(' ') {
                Some((first, second)) => (number(first)?, second),
                None => (JOINED, pair.as_str()),
            };
            firsts.entry(first).or_default().push((number(second)?, value.as_f64()?));
        }
    }
    let mut out = Out(Vec::new());
    for (first, pairs) in firsts {
        out.0.extend(first.to_le_bytes());
        out.count(pairs.len())?;
        for (second, value) in pairs {
            out.0.extend(second.to_le_bytes());
            out.numbers(&[value]);
        }
    }
    let mut numbered: Vec<(u16, String)> = labels.into_iter().map(|(label, number)| (number, label)).collect();
    numbered.sort_unstable();
    Some(Apart { json: serde_json::to_string(&settings).ok()?, labels: numbered.into_iter().map(|(_, label)| label).collect(), pairs: out.0 })
}

/// The name of the glyph labelled `label`, by which a text finds it: a program packs it with the label.
pub fn name_of(label: &str) -> String {
    label.nfc().collect()
}

/// A glyph's label in its file, and its name ([`name_of`]).
pub type Label = (&'static str, &'static str);

/// A packed glyph file, held as bytes for as long as the program runs.
#[derive(Clone, Copy, Debug)]
pub struct GlyphFile {
    /// Its path in the font's folder.
    pub path: &'static str,
    /// The glyphs, one after another.
    pub glyphs: &'static [u8],
    /// Each glyph's label and name, and where it starts and ends in [`GlyphFile::glyphs`].
    pub labels: &'static [(Label, usize, usize)],
}

/// A font packed, held as bytes for as long as the program runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Packed {
    /// The files kept whole, each by its path in the folder with `/` between its parts: `font.json` without its kerning, the licence, and the glyph
    /// files that don't pack.
    pub files: &'static [(&'static str, &'static [u8])],
    /// The glyph files that do.
    pub glyph_files: &'static [GlyphFile],
    /// The labels of the kerning's pairs, as [`Apart::labels`] has them.
    pub labels: &'static [Label],
    /// The pairs, as [`Apart::pairs`] has them.
    pub pairs: &'static [u8],
}

impl Packed {
    /// The kerning of the pairs whose glyphs are both `wanted`, by the pair, as `font.json` writes it: `None` when the pairs don't read.
    pub(super) fn kerning(&self, wanted: &dyn Fn(&str) -> bool) -> Option<BTreeMap<String, f64>> {
        let used: Vec<Option<&str>> = self.labels.iter().map(|(label, name)| wanted(name).then_some(*label)).collect();
        let label = |number: u16| used.get(usize::from(number)).copied().flatten();
        let mut kerning = BTreeMap::new();
        let mut left = Bytes(self.pairs);
        while !left.0.is_empty() {
            let first = u16::from_le_bytes(left.take()?);
            let length = left.count()?.checked_mul(PAIR)?;
            let (mut pairs, rest) = left.0.split_at_checked(length)?;
            left.0 = rest;
            if first != JOINED && label(first).is_none() {
                continue;
            }
            while let Some((pair, others)) = pairs.split_first_chunk::<PAIR>() {
                pairs = others;
                let [a, b, value @ ..] = *pair;
                let Some(second) = label(u16::from_le_bytes([a, b])) else { continue };
                let key = label(first).map_or_else(|| second.to_string(), |first| format!("{first} {second}"));
                kerning.insert(key, f64::from_le_bytes(value));
            }
        }
        Some(kerning)
    }
}

/// The bytes of a pair: its second label's number and its value.
const PAIR: usize = 10;

/// The font `font`, of the folder named `folder`, as far as setting `text` needs it, as [`super::read_for`] reads a folder, or the whole font for `None`.
/// Kerning pairs of other glyphs are left out. Refused as [`super::read`] refuses.
pub fn read(folder: &str, font: &Packed, text: Option<&str>, budget: &Budget) -> Result<Font, Diagnostic> {
    read_with(folder, font.files, text, budget, Some(font))
}

impl GlyphFile {
    /// Puts the glyphs whose names are `wanted` into `variant`: whether each of them reads.
    pub(super) fn read_into(&self, wanted: &dyn Fn(&str) -> bool, variant: &mut Variant) -> bool {
        let mut sets = Sets::new();
        self.labels.iter().all(|((label, name), from, to)| {
            if !wanted(name) {
                return true;
            }
            let bytes = self.glyphs.get(*from..*to).unwrap_or_default();
            let glyph = Bytes(bytes).glyph((*name).to_string(), label, self.path, &mut sets);
            glyph.is_some_and(|glyph| variant.glyphs.insert((*name).to_string(), glyph).is_none())
        })
    }
}

/// The glyphs of the glyph file `bytes`, at `path` of the font in `folder`, each by its label in this module's form. `None` for a file that doesn't pack: reading it
/// says something, or a glyph has what the form can't hold.
pub fn glyphs(folder: &str, path: &str, bytes: &[u8], budget: &Budget) -> Option<Vec<(String, Vec<u8>)>> {
    let mut variant = Variant { direction: Direction::LeftToRight, files: Vec::new(), glyphs: BTreeMap::new() };
    let mut said = Vec::new();
    read_glyph_file(folder, path, bytes, &|_| true, (budget, &mut budget.meter()), &mut variant, &mut said).ok()?;
    if !said.is_empty() {
        return None;
    }
    let glyphs = variant.glyphs.into_values().map(|glyph| {
        let bytes = written(&glyph)?;
        // What can't be written as it is, such as a design with settings of its own, shows as another glyph.
        let again = Bytes(&bytes).glyph(glyph.name.clone(), &glyph.label, path, &mut Vec::new())?;
        (again == glyph).then_some((glyph.label, bytes))
    });
    glyphs.collect()
}

/// What stands for a length that isn't set.
const NONE: f64 = -1.0;

/// `glyph` in this module's form, `None` for a text or a list too long for it.
fn written(glyph: &Glyph) -> Option<Vec<u8>> {
    let mut out = Out(Vec::new());
    out.numbers(&[glyph.left, glyph.width, glyph.baseline]);
    out.count(glyph.unlike)?;
    let settings = &glyph.design.settings;
    out.numbers(&[settings.collapse_len.get(), settings.min_satin_stroke_width.get()]);
    out.numbers(&[settings.min_stitch_len.map_or(NONE, Mm::get)]);
    out.count(glyph.warnings.len())?;
    for said in &glyph.warnings {
        out.text(said.code.id())?;
        out.text(&said.message)?;
        out.optional(said.element.as_ref().map(ElementId::as_str))?;
        out.optional(match &said.fix {
            Some(Fix::Hint(hint)) => Some(hint),
            _ => None,
        })?;
    }
    out.count(glyph.design.elements().len())?;
    for element in glyph.design.elements() {
        out.text(element.id.as_str())?;
        out.optional(element.name.as_deref())?;
        out.path(element.shape.path())?;
        match &element.shape {
            Shape::Stroke { width, join, cap, .. } => {
                let (corner, limit) = match join {
                    Join::Miter { limit } => (0, *limit),
                    Join::Round => (1, 0.0),
                    Join::Bevel => (2, 0.0),
                };
                let end = match cap {
                    Cap::Butt => 0,
                    Cap::Round => 1,
                    Cap::Square => 2,
                };
                out.0.extend([0, corner, end]);
                out.numbers(&[width.get(), limit]);
            }
            Shape::Fill { rule, .. } => out.0.extend([1, u8::from(*rule == FillRule::EvenOdd)]),
        }
        let color = element.thread.color;
        out.0.extend([color.r, color.g, color.b]);
        out.optional(element.thread.name.as_deref())?;
        out.0.push(u8::from(element.automatic));
        let mut params = Out(Vec::new());
        for (key, value) in element.params.iter() {
            params.text(key)?;
            params.text(value)?;
        }
        out.count(params.0.len())?;
        out.0.extend(params.0);
        for point in [element.hints.start, element.hints.end, element.hints.target] {
            out.0.push(u8::from(point.is_some()));
            out.points(point.as_slice());
        }
    }
    Some(out.0)
}

/// A glyph being written.
struct Out(Vec<u8>);

impl Out {
    fn count(&mut self, count: usize) -> Option<()> {
        self.0.extend(u32::try_from(count).ok()?.to_le_bytes());
        Some(())
    }

    fn text(&mut self, text: &str) -> Option<()> {
        self.count(text.len())?;
        self.0.extend(text.bytes());
        Some(())
    }

    fn optional(&mut self, text: Option<&str>) -> Option<()> {
        self.0.push(u8::from(text.is_some()));
        text.map_or(Some(()), |text| self.text(text))
    }

    fn numbers(&mut self, numbers: &[f64]) {
        self.0.extend(numbers.iter().flat_map(|number| number.to_le_bytes()));
    }

    fn points(&mut self, points: &[Point]) {
        points.iter().for_each(|point| self.numbers(&[point.x(), point.y()]));
    }

    fn path(&mut self, path: &Path) -> Option<()> {
        self.count(path.subpaths.len())?;
        for subpath in &path.subpaths {
            self.points(&[subpath.start]);
            self.0.push(u8::from(subpath.closed));
            self.count(subpath.segments.len())?;
            for segment in &subpath.segments {
                match *segment {
                    Segment::Line(end) => {
                        self.0.push(1);
                        self.points(&[end]);
                    }
                    Segment::Quad(control, end) => {
                        self.0.push(2);
                        self.points(&[control, end]);
                    }
                    Segment::Cubic(first, second, end) => {
                        self.0.push(3);
                        self.points(&[first, second, end]);
                    }
                }
            }
        }
        Some(())
    }
}

/// The settings read so far, each with the bytes it was read from.
type Sets<'a> = Vec<(&'a [u8], ParamSet)>;

/// What is left to read of a glyph. Each method takes what it reads off the start, and is `None` past the end or for what isn't in the form.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (taken, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*taken)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take::<1>().map(|[byte]| byte)
    }

    fn count(&mut self) -> Option<usize> {
        self.take().map(u32::from_le_bytes).and_then(|count| usize::try_from(count).ok())
    }

    fn text(&mut self) -> Option<&'a str> {
        let length = self.count()?;
        let (text, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        std::str::from_utf8(text).ok()
    }

    fn optional(&mut self) -> Option<Option<String>> {
        if self.byte()? == 0 { Some(None) } else { self.text().map(|text| Some(text.to_string())) }
    }

    fn number(&mut self) -> Option<f64> {
        self.take().map(f64::from_le_bytes)
    }

    fn point(&mut self) -> Option<Point> {
        Point::new(self.number()?, self.number()?).ok()
    }

    /// As many items as the count that comes first says, each read by `item`.
    fn list<T>(&mut self, mut item: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        (0..self.count()?).map(|_| item(self)).collect()
    }

    fn path(&mut self) -> Option<Path> {
        let segment = |bytes: &mut Self| match bytes.byte()? {
            1 => Some(Segment::Line(bytes.point()?)),
            2 => Some(Segment::Quad(bytes.point()?, bytes.point()?)),
            3 => Some(Segment::Cubic(bytes.point()?, bytes.point()?, bytes.point()?)),
            _ => None,
        };
        let subpaths = self.list(|bytes| Some(Subpath { start: bytes.point()?, closed: bytes.byte()? != 0, segments: bytes.list(segment)? }))?;
        Some(Path { subpaths })
    }

    fn shape(&mut self) -> Option<Shape> {
        let path = self.path()?;
        if self.byte()? == 1 {
            let rule = if self.byte()? == 1 { FillRule::EvenOdd } else { FillRule::NonZero };
            return Some(Shape::Fill { path, rule, gradient: None });
        }
        let ([corner, end], width, limit) = (self.take()?, Mm::new(self.number()?).ok()?, self.number()?);
        let join = match corner {
            0 => Join::Miter { limit },
            1 => Join::Round,
            _ => Join::Bevel,
        };
        let cap = match end {
            0 => Cap::Butt,
            1 => Cap::Round,
            _ => Cap::Square,
        };
        Some(Shape::Stroke { path, width, join, cap })
    }

    /// The settings of an element: a copy of those in `sets` that are written alike, which most of a font's are, or else read and put there.
    fn params(&mut self, sets: &mut Sets<'a>) -> Option<ParamSet> {
        let length = self.count()?;
        let (written, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        if let Some((_, params)) = sets.iter().find(|(each, _)| *each == written) {
            return Some(params.clone());
        }
        let (mut params, mut left) = (ParamSet::new(), Bytes(written));
        while !left.0.is_empty() {
            params.set(left.text()?, left.text()?);
        }
        sets.push((written, params.clone()));
        Some(params)
    }

    fn element(&mut self, sets: &mut Sets<'a>) -> Option<Element> {
        let id = ElementId::new(self.text()?).ok()?;
        let (name, shape) = (self.optional()?, self.shape()?);
        let [r, g, b] = self.take()?;
        let thread = Thread { color: Rgb::new(r, g, b), name: self.optional()? };
        let automatic = self.byte()? != 0;
        let params = self.params(sets)?;
        let mut place = || if self.byte()? == 0 { Some(None) } else { self.point().map(Some) };
        let hints = Hints { start: place()?, end: place()?, target: place()?, ..Hints::default() };
        Some(Element { id, name, shape, thread, params, automatic, lettered: None, hints, clips: Vec::new() })
    }

    /// What the reader said of a glyph.
    fn said(&mut self) -> Option<Diagnostic> {
        let code = self.text()?;
        let code = Code::ALL.iter().copied().find(|each| each.id() == code)?;
        let (message, element, hint) = (self.text()?.to_string(), self.optional()?, self.optional()?);
        let element = element.map(ElementId::new).transpose().ok()?;
        Some(Diagnostic { element, fix: hint.map(Fix::Hint), ..Diagnostic::new(code, message) })
    }

    /// The glyph called `name`, labelled `label` in the file at `path`.
    fn glyph(&mut self, name: String, label: &str, path: &str, sets: &mut Sets<'a>) -> Option<Glyph> {
        let (left, width, baseline, unlike) = (self.number()?, self.number()?, self.number()?, self.count()?);
        let mut length = || Mm::new(self.number()?).ok();
        let (collapse_len, min_satin_stroke_width) = (length()?, length()?);
        let min_stitch_len = Some(self.number()?).filter(|length| *length != NONE).map(Mm::new).transpose().ok()?;
        let settings = DesignSettings { collapse_len, min_satin_stroke_width, min_stitch_len, ..DesignSettings::default() };
        let warnings = self.list(Self::said)?;
        let design = Design::new(self.list(|bytes| bytes.element(sets))?, settings).ok()?;
        Some(Glyph { name, label: label.to_string(), file: path.to_string(), design, warnings, unlike, left, width, baseline })
    }
}

#[cfg(test)]
mod tests;
