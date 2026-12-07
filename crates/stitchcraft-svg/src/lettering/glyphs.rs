//! Text set in a font file (M15.3, `REQ-FONT-039`): `stitch lettering --font Font.ttf`.
//!
//! Design: `docs/src/design/fonts.md` › Glyphs digitized. An embroidery font's letters were digitized one by
//! one, and lettering places them. A font file's letters are outlines, and nothing has digitized them: each
//! becomes one automatic element, marked `Lettered::Glyph`, that the rules of automatic digitizing sew at the
//! height it is set at, with the rules for glyphs (`stitchcraft_engine::auto`, `REQ-FONT-040`,
//! `REQ-FONT-041`). The layout is lettering's own:
//!
//! - **Shaping.** `stitchcraft-outlines` shapes each line with the font's advances, kerning, ligatures and
//!   marks, and gives each glyph's place and outline in font units. A line loses the spaces at its ends, as
//!   an embroidery font's does.
//! - **Height.** The text is scaled so that the font's capitals' height is the height asked for: the one its
//!   `OS/2` table states, unless it lies more than [`STATED_WITHIN`] outside the range of the tops of its
//!   flat-topped capitals, or it states none, when their median is used and `SC-W1132` says so. A font with neither is
//!   refused with `SC-E1126`.
//! - **Spacing.** Each glyph of a word after its first moves right by the letter spacing more than the one
//!   before, and each word by the word spacing, as M14.2 spaces an embroidery font's glyphs. Both are in
//!   millimetres at the height asked for.
//! - **Lines.** Each line's baseline lies the font's line spacing plus the line height below the line before.
//! - **Alignment and trims** are M14.2's own functions (`layout::aligned`, `order::trim`).
//! - **Order.** The glyphs sew in reading order, each line from its first glyph as shaping gives them.
//!
//! The module and its dependency on `stitchcraft-outlines` are behind the feature `font-files`, which `stitch`
//! turns on, so that the plug-ins don't link the font crates.

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::sync::Arc;

use stitchcraft_core::units::Point;
use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Meter};
use stitchcraft_engine::design::{Design, DesignSettings, Element, FillRule, Frame, Hints, Lettered, Path, Segment, Shape, Subpath};
use stitchcraft_outlines::{Failed, Font, Instance, Segment as Drawn};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::{Rgb, Thread};
use unicode_normalization::UnicodeNormalization;

use super::layout::{Row, aligned, span};
use super::order::{self, Sewn};
use super::{Lettering, Placed, Set, Setting, exhausted, unset};

/// `face`: which font of a collection file the text is set in.
pub const FACE: Setting = Setting {
    name: "face",
    takes: "N",
    default: "0",
    does: "Which font of a collection file (.ttc or .otc) the text is set in, from 0. A font file of one font has only 0",
};

/// `instance`: which instance of a variable font the text is set in.
pub const INSTANCE: Setting = Setting {
    name: "instance",
    takes: "NAME",
    default: "regular",
    does: "Which instance of a variable font the text is set in: regular, the instance named Regular or else the font's default, \
           default, the font's default, or the name of an instance the font lists, such as Bold. A font that isn't variable has only its own",
};

/// `axes`: values of a variable font's axes, in place of an instance.
pub const AXES: Setting = Setting {
    name: "axes",
    takes: "TAG=VALUE,…",
    default: "",
    does: "Values of a variable font's axes by their tags, in place of an instance, such as wght=650,wdth=90. An axis left out keeps its \
           default",
};

/// The instance of a font file that `instance` and `axes` name ([`INSTANCE`], [`AXES`]): the axes' values when
/// they are given, which are refused with `SC-E1122` when one doesn't read as a tag and a number.
pub fn instance_of(instance: &str, axes: Option<&str>) -> Result<Instance, Diagnostic> {
    if let Some(axes) = axes {
        let mut values = Vec::new();
        for pair in axes.split(',').map(str::trim).filter(|pair| !pair.is_empty()) {
            let read = pair.split_once('=').and_then(|(tag, value)| Some((tag.trim().to_string(), value.trim().parse::<f32>().ok()?)));
            match read {
                Some((tag, value)) if tag.len() == 4 && value.is_finite() => values.push((tag, value)),
                _ => {
                    let message =
                        format!("The axis value `{pair}` doesn't read as a tag of 4 letters, an equals sign and a number, such as wght=650.");
                    return Err(Diagnostic::new(Code::FontInstanceNotFound, message));
                }
            }
        }
        return Ok(Instance::Axes(values));
    }
    Ok(match instance.trim().to_lowercase().as_str() {
        "regular" => Instance::Regular,
        "default" => Instance::Default,
        _ => Instance::Named(instance.trim().to_string()),
    })
}

/// The thread a font file's text sews in: black, as an SVG file's fill is by default.
pub const THREAD: Thread = Thread::new(Rgb::new(0, 0, 0));

/// A glyph of the text, shaped and placed, before its element is made.
struct Spot {
    /// The glyph as shaping placed it, in font units.
    shaped: stitchcraft_outlines::Placed,
    /// The characters it sets.
    text: String,
    /// Its line and its word in the line, from 0.
    line: usize,
    word: usize,
    /// How far right its spacing moves it, in millimetres.
    spaced: f64,
    /// Its box's left edge and width in millimetres, and its baseline, down from the first line's.
    left: f64,
    width: f64,
    baseline: f64,
}

/// `text` set in `font`, named `name` in what is said, with its capitals `height` millimetres tall, as `how`
/// says, within `budget`. Refused with `SC-E1126` when the font has no capitals' height (`capitals`), with `SC-E1108`
/// when no glyph is set or the height is no length, with the font's refusal of a line (`SC-E1121`,
/// `SC-E1125`), and with `SC-E0004` when setting it needs more work than `budget` allows.
pub fn set(font: &Font, name: &str, text: &str, height: f64, how: &Lettering, budget: &Budget) -> Result<Set, Diagnostic> {
    let mut meter = budget.meter();
    let measured = font.measured_capitals(&mut meter).map_err(|_| exhausted(budget))?;
    let (capitals, said) = capitals(name, font.cap_height(), measured, height)?;
    if !(height > 0.0 && height.is_finite()) {
        return Err(unset(format!("The text can't be set {height} mm tall.")));
    }
    let scale = height / capitals;
    let mut warnings: Vec<Diagnostic> = said.into_iter().collect();
    let failed = |failed: Failed| match failed {
        Failed::Exhausted(_) => exhausted(budget),
        Failed::Refused(said) => said,
    };
    let text: String = text.nfc().collect();
    let mut spots = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.trim_matches(' ');
        let baseline = number as f64 * (font.line_spacing() * scale + how.line_height);
        if line.is_empty() {
            continue;
        }
        let shaped = font.line(line, &mut meter).map_err(failed)?;
        warnings.extend(shaped.said);
        spots.extend(spaced(line, shaped.glyphs, (number, baseline), scale, how, &mut meter).map_err(|_| exhausted(budget))?);
    }
    align(&mut spots, how);
    let mut elements = Vec::new();
    let mut glyphs = Vec::new();
    // Each glyph's outline in its frame, made once and shared by every instance of it (`REQ-FONT-047`).
    let mut outlines: BTreeMap<u32, Option<Arc<Path>>> = BTreeMap::new();
    // Each word is numbered through the text, so that digitizing sews its strokes alike (`REQ-FONT-060`).
    let (mut word, mut last) = (0_usize, None);
    for spot in &spots {
        if last.is_some_and(|last| last != (spot.line, spot.word)) {
            word += 1;
        }
        last = Some((spot.line, spot.word));
        meter.charge(1).map_err(|_| exhausted(budget))?;
        let outline = match outlines.get(&spot.shaped.glyph) {
            Some(outline) => outline.clone(),
            None => {
                let made = outline(spot, scale, &mut meter).map_err(|e| e.unwrap_or_else(|| exhausted(budget)))?.map(Arc::new);
                outlines.insert(spot.shaped.glyph, made.clone());
                made
            }
        };
        let Some(outline) = outline else { continue };
        let at = elements.len();
        let origin = pen(spot, scale)?;
        let id = ElementId::new(format!("glyph-{at}")).map_err(|_| unset(format!("The glyph `{}` can't be numbered.", spot.text)))?;
        // The glyph's frame at its pen point, which carries its outline and its advance before kerning; the
        // outline in the design is placed from it.
        let frame = Frame::at(origin, outline).with_advance(font.advance(spot.shaped.glyph) * scale).with_word(word, height);
        let Ok(path) = frame.outline().map(|p| Ok::<_, Infallible>(frame.place(p)));
        let element = Element {
            id,
            name: Some(spot.text.clone()),
            shape: Shape::Fill { path, rule: FillRule::NonZero, gradient: None },
            thread: THREAD,
            params: ParamSet::default(),
            automatic: true,
            lettered: Some(Lettered::Glyph(frame)),
            hints: Hints::default(),
            clips: Vec::new(),
        };
        elements.push(Sewn { glyph: at, line: spot.line, word: spot.word, element });
        glyphs.push(Placed {
            name: spot.text.clone(),
            line: spot.line,
            word: spot.word,
            left: spot.left,
            width: spot.width,
            baseline: spot.baseline,
            angle: 0.0,
        });
    }
    if elements.is_empty() {
        return Err(unset(format!("None of the text's characters sews in the font `{name}`: the text is empty, or only spaces.")));
    }
    order::trim(&mut elements, how.trim, false, &mut meter).map_err(|_| exhausted(budget))?;
    let design = Design::new(elements.into_iter().map(|sewn| sewn.element).collect(), DesignSettings::default()).map_err(|e| unset(e.message))?;
    Ok(Set { design, glyphs, scale: 100.0, warnings })
}

/// How far a font's stated capitals' height may lie outside the range of the tops of its flat-topped capitals,
/// as a share of the lowest below it and of the highest above it, and still set its text: 5 %. A font that
/// draws those capitals unevenly measures its own capitals' height no closer than their range, so the bound
/// starts from the range rather than from one height.
pub const STATED_WITHIN: f64 = 0.05;

/// The capitals' height text in the font `name` is set by, in font units, from the height it `stated` and the
/// tops `measured` on its capitals, their median within their range (`REQ-FONT-057`), with `SC-W1132`
/// when the median was used, which gives the text's `height` in millimetres. Refused with `SC-E1126` when the
/// font has neither.
pub(crate) fn capitals(
    name: &str,
    stated: Option<f64>,
    measured: Option<(f64, f64, f64)>,
    height: f64,
) -> Result<(f64, Option<Diagnostic>), Diagnostic> {
    let said = |why: String, (lowest, median, highest): (f64, f64, f64), after: String| {
        let tops = if lowest < highest { format!("{lowest} to {highest}") } else { format!("{median}") };
        let message = format!(
            "The font `{name}` {why}, and its flat-topped capitals stand {tops} units tall: the text is set by their median, {median} units, \
             its capitals {height} mm tall{after}."
        );
        (median, Some(Diagnostic::new(Code::CapitalsHeightMeasured, message)))
    };
    Ok(match (stated, measured) {
        (Some(stated), Some((lowest, median, highest))) if !(lowest * (1.0 - STATED_WITHIN)..=highest * (1.0 + STATED_WITHIN)).contains(&stated) => {
            let would = format!(", where the stated height would have made them {:.1} mm tall", height * median / stated);
            said(format!("states its capitals {stated} units tall"), (lowest, median, highest), would)
        }
        (Some(stated), _) => (stated, None),
        (None, Some(measured)) => said("states no capitals' height".to_string(), measured, String::new()),
        (None, None) => {
            let message = format!(
                "The font `{name}` states no capitals' height in its OS/2 table and has none of the capitals H, I, E and X to measure one on, \
                 so no height can be set from one."
            );
            return Err(Diagnostic::new(Code::FontWithoutCapitalsHeight, message));
        }
    })
}

/// The glyphs of `line`, shaped as `shaped`, the `number`th line with its `baseline`, spaced as `how` says at
/// `scale` millimetres a font unit: each glyph's word, its place in the line, how far its spacing moves it
/// and its box. A unit of work for each glyph and each point of its outline.
fn spaced(
    line: &str,
    shaped: Vec<stitchcraft_outlines::Placed>,
    (number, baseline): (usize, f64),
    scale: f64,
    how: &Lettering,
    meter: &mut Meter,
) -> Result<Vec<Spot>, Exhausted> {
    // Where each glyph's characters begin, for the characters it sets: up to the next glyph's.
    let mut starts: Vec<usize> = shaped.iter().map(|glyph| glyph.cluster).collect();
    starts.sort_unstable();
    starts.dedup();
    let mut spots = Vec::with_capacity(shaped.len());
    let (mut letters, mut cluster) = (0usize, None);
    for glyph in shaped {
        meter.charge(1)?;
        let word = line.get(..glyph.cluster).map_or(0, |before| before.matches(' ').count());
        let end = starts.iter().find(|start| **start > glyph.cluster).copied().unwrap_or(line.len());
        let text = line.get(glyph.cluster..end).unwrap_or_default().to_string();
        // A glyph of a new cluster that isn't a space is a letter after the one before; a mark keeps its base's place.
        if cluster != Some(glyph.cluster)
            && !text.starts_with(' ')
            && line.get(..glyph.cluster).is_some_and(|before| !before.is_empty() && !before.ends_with(' '))
        {
            letters += 1;
        }
        cluster = Some(glyph.cluster);
        let spaced = how.letter_spacing * letters as f64 + how.word_spacing * word as f64;
        let points = glyph.outline.iter().flat_map(|outline| &outline.contours).flat_map(|contour| {
            std::iter::once(contour.start).chain(contour.segments.iter().flat_map(|segment| match *segment {
                Drawn::Line(a) => vec![a],
                Drawn::Quad(a, b) => vec![a, b],
                Drawn::Cubic(a, b, c) => vec![a, b, c],
            }))
        });
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for point in points {
            meter.charge(1)?;
            (low, high) = (low.min(f64::from(point.x)), high.max(f64::from(point.x)));
        }
        // Where an x of the glyph's outline lies in the line, as `outline` places it.
        let placed = |x: f64| (f64::from(glyph.x) + x) * scale + spaced;
        let (left, width) = if high >= low { (placed(low), placed(high) - placed(low)) } else { (0.0, 0.0) };
        spots.push(Spot { shaped: glyph, text, line: number, word, spaced, left, width, baseline });
    }
    Ok(spots)
}

/// Each line of `spots` moved as `how.align` asks, by M14.2's alignment: its width spans the boxes of its
/// glyphs that have outlines.
fn align(spots: &mut [Spot], how: &Lettering) {
    let lines: Vec<usize> = spots.iter().map(|spot| spot.line).collect();
    let mut rows: Vec<(usize, Row)> = Vec::new();
    for line in lines.iter().copied() {
        if rows.iter().any(|(number, _)| *number == line) {
            continue;
        }
        let of = || spots.iter().filter(move |spot| spot.line == line);
        let boxed = || of().filter(|spot| spot.width > 0.0);
        let words = of().map(|spot| spot.word).max().map_or(0, |last| last + 1);
        rows.push((line, Row { glyphs: boxed().count(), words, width: span(boxed().map(|spot| (spot.left, spot.width))) }));
    }
    let widest = rows.iter().map(|(_, row)| row.width).fold(0.0, f64::max);
    for (line, row) in &rows {
        let mut index = 0;
        for spot in spots.iter_mut().filter(|spot| spot.line == *line) {
            let moved = aligned(how.align, row, widest, index, spot.word);
            spot.left += moved;
            spot.spaced += moved;
            if spot.width > 0.0 {
                index += 1;
            }
        }
    }
}

/// The pen point `spot` is placed from, on its baseline, at `scale` millimetres a font unit: `SC-E1108` when it
/// lies too far away to be placed.
fn pen(spot: &Spot, scale: f64) -> Result<Point, Diagnostic> {
    let (x, y) = (f64::from(spot.shaped.x) * scale + spot.spaced, spot.baseline - f64::from(spot.shaped.y) * scale);
    Point::new(x, y).map_err(|_| unset(format!("The glyph `{}` lies too far away to be placed.", spot.text)))
}

/// The outline of `spot` in its frame, the design's millimetres at `scale` millimetres a font unit from its
/// pen point, y down from its baseline, its curves kept: `None` for a glyph without one, as a space. A unit
/// of work for each segment. The error is `SC-E1108` for a point that can't be placed, and `None` when the
/// budget runs out.
fn outline(spot: &Spot, scale: f64, meter: &mut Meter) -> Result<Option<Path>, Option<Diagnostic>> {
    let Some(outline) = &spot.shaped.outline else { return Ok(None) };
    // Adding a zero and taking from one make a zero's sign plus, as a glyph alone at the origin has it.
    let place = |p: stitchcraft_outlines::FontPoint| {
        Point::new(f64::from(p.x) * scale + 0.0, 0.0 - f64::from(p.y) * scale)
            .map_err(|_| Some(unset(format!("The glyph `{}` lies too far away to be placed.", spot.text))))
    };
    let mut subpaths = Vec::with_capacity(outline.contours.len());
    for contour in &outline.contours {
        let mut segments = Vec::with_capacity(contour.segments.len());
        for segment in &contour.segments {
            meter.charge(1).map_err(|_| None)?;
            segments.push(match *segment {
                Drawn::Line(a) => Segment::Line(place(a)?),
                Drawn::Quad(a, b) => Segment::Quad(place(a)?, place(b)?),
                Drawn::Cubic(a, b, c) => Segment::Cubic(place(a)?, place(b)?, place(c)?),
            });
        }
        subpaths.push(Subpath { start: place(contour.start)?, segments, closed: true });
    }
    Ok(if subpaths.is_empty() { None } else { Some(Path { subpaths }) })
}

#[cfg(test)]
mod tests;
