//! Text in pictures (roadmap step M14.5, `docs/src/design/image-to-embroidery.md` › Text in pictures,
//! `REQ-AUTO-063` to `REQ-AUTO-066`): the shapes inside an area marked `stitch:text` are taken out of a
//! design, and lettering of the marker's text is put where they were, as tall as they were.
//!
//! **Why.** Letters traced from a picture are shapes, and automatic digitizing sews them by the rules for
//! shapes: small ones come out ragged, and neighbours run together. An embroidery font is drawn for the
//! needle. Nothing here reads a picture, so a person says where the text is and what it says, with a marker.
//!
//! **Why here, on a design.** Both readers give a named shape as an element with its name, so one pass over
//! the design they read serves an SVG file, a VectorCraft document and a marker given on the command line.
//! It runs before anything is digitized: what is left of the traced shapes is then digitized as if the
//! letters had never been traced, with its overlaps and its base layer, and the lettering's elements keep
//! the settings the font's author gave them.
//!
//! **How** ([`replace`]), for each marker:
//!
//! 1. Every subpath of every element that lies wholly inside the marker is taken out. A traced picture
//!    keeps all the areas of one colour in one compound path, so the letters are subpaths, and so are the
//!    holes they leave in the colour round them: taking both out makes the background whole again. A letter that
//!    crosses the marker's edge goes too: a shape in the letters' thread, in their row, with its middle inside.
//! 2. What was taken out is measured along and across the line the text follows (the engine's
//!    `design::mark::frame`, which marks that keep parts read their areas with too), and
//!    the text is set once at the font's own size to measure it too.
//! 3. The text is set again ([`super::set_along`]) at the scale that makes it as tall, on a line beside the
//!    marker's line that puts its box on the box of what was taken out, its letters spread or closed up to
//!    its width within limits. A text that is still too wide is set smaller until it fits, so that it stays
//!    on what it is sewn on.
//! 4. The lettering sews after the last element a subpath was taken from, in the thread that painted the
//!    most of what was taken out when the font has one thread.
//!
//! A marker that can't be used leaves the traced shapes as they are and says why (`SC-W1113`). Nothing is
//! taken out before the lettering is set, so a design is never left with a hole and no text.
//!
//! **Never crashes, bounded.** One meter of the budget counts a unit for each element, and for each
//! flattened point of the design a unit per segment of the marker it is tested against. Setting the text
//! has the budget again, as [`super::set`] says.

pub mod weight;

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use stitchcraft_core::units::Point;
use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Fix, Meter, Severity};
use stitchcraft_engine::design::mark::frame::{self, At};
use stitchcraft_engine::design::mark::{Area, bounds, flat};
use stitchcraft_engine::design::{Design, Element, Lettered, Path, Segment, Shape, Subpath};
use stitchcraft_plan::Thread;

use super::{Along, Lettering, Set, TextPosition, VerticalPosition, exhausted, scaled, set, set_along};
use crate::font::Font;

/// The name that marks text in a picture: an element named `stitch:text` and a note, in any mix of upper and
/// lower case, is a marker.
pub const MARKER: &str = "stitch:text";

/// How much closer than the font sets them the letters may be pushed to fit the traced letters' width, in
/// heights of the letters: a tenth, about what a font leaves between 2 letters, so strokes don't sew over
/// each other.
pub const CLOSER: f64 = 0.1;

/// How much further apart than the font sets them the letters may be spread to fit, in heights of the
/// letters: a half, past which a word reads as separate letters.
pub const APART: f64 = 0.5;

/// How far the lettering's width may be from the traced letters' before it is said, in heights of the
/// letters: a tenth, which is less than a stroke of a letter is wide.
pub const FIT: f64 = 0.1;

/// How many times the scale that fits a text into its place is found again at the most. On an arc each time
/// changes it by a fraction of the last change, so a few are enough, and on a straight line the second is the first.
const FITTINGS: usize = 8;

/// What a host has of a font a marker asks for.
#[derive(Clone, Debug)]
pub enum Found {
    /// The font.
    Font(Rc<Font>),
    /// The font is there and doesn't read: what its reader said.
    Unread(Diagnostic),
    /// No font of that name is there: the fonts that are, each as a person names it.
    Missing(Vec<String>),
}

/// A font that a marker which names none may be set in: one of the fonts a host holds for that, with what
/// the choice goes by (`REQ-AUTO-080`).
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    /// The name the host finds the font by: its folder's.
    pub font: String,
    /// How bold it is: the width of its strokes in heights of its capital letters ([`weight::of_font`]).
    pub weight: f64,
    /// The least and the greatest height it sews at, in millimetres.
    pub heights: (f64, f64),
}

impl Choice {
    /// How far `height` lies outside the heights the font sews at, in millimetres: 0 within them.
    fn outside(&self, height: f64) -> f64 {
        (self.heights.0 - height).max(height - self.heights.1).max(0.0)
    }
}

/// The places in `choices` of the fonts that letters `height` mm tall, their strokes `weight` heights wide, may be
/// set in, the best first: of the fonts that sew nearest that height, which is at it when one sews at it, the
/// nearest in weight, and the earlier of 2 as near. Letters without a weight take the earliest first.
pub fn ranked(choices: &[Choice], weight: Option<f64>, height: f64) -> Vec<usize> {
    let least = choices.iter().map(|choice| choice.outside(height)).fold(f64::INFINITY, f64::min);
    let unlike = |choice: &Choice| weight.map_or(0.0, |weight| (choice.weight - weight).abs());
    let mut found: Vec<(usize, f64)> =
        choices.iter().enumerate().filter(|(_, choice)| choice.outside(height) <= least).map(|(index, choice)| (index, unlike(choice))).collect();
    // The sort is stable, so the earlier of 2 as near stays first.
    found.sort_by(|(_, a), (_, b)| a.total_cmp(b));
    found.into_iter().map(|(index, _)| index).collect()
}

/// An area or a line that marks text in a picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    /// What messages call it, and what the ids of its letters start with: the id of its element.
    pub label: String,
    /// Its geometry. A fill, or a stroke whose first subpath is closed, is an area: what its outline
    /// encloses. A stroke whose first subpath is open is a line through the letters, as wide as the stroke.
    pub shape: Shape,
    /// What follows `stitch:text` in its name: the text, or the text between double quotes and settings
    /// after it, each `name=value`.
    pub note: String,
}

impl Marker {
    /// The marker `element` is, if its name says it is one.
    pub fn of(element: &Element) -> Option<Marker> {
        let note = note(element.name.as_deref()?)?;
        Some(Marker { label: element.id.to_string(), shape: element.shape.clone(), note: note.to_string() })
    }
}

/// The note of the marker `name` names: what follows [`MARKER`] and white space, without the white space at
/// its ends. `None` for a name that isn't a marker's.
pub fn note(name: &str) -> Option<&str> {
    stitchcraft_engine::design::mark::note(name, MARKER)
}

/// What a marker's note asks for.
#[derive(Clone, Debug, PartialEq)]
struct Asked {
    /// The text.
    text: String,
    /// The font's name: empty for the host's default font.
    font: String,
    /// How the text is set, as far as a marker says: its trims and its sorted colours.
    how: Lettering,
    /// The settings that don't read, as written.
    unread: Vec<String>,
}

impl Asked {
    /// What `note` asks for. A note that starts with a double quote and has a second holds the text between
    /// its first and its last, and settings after it: `font`, `trim` and `color_sort`.
    fn read(note: &str) -> Asked {
        let mut asked = Asked { text: note.to_string(), font: String::new(), how: Lettering::default(), unread: Vec::new() };
        let quoted = note.strip_prefix('"').and_then(|rest| Some((rest, rest.rfind('"')?)));
        let Some((rest, end)) = quoted else { return asked };
        asked.text = rest.get(..end).unwrap_or_default().to_string();
        for word in rest.get(end + 1..).unwrap_or_default().split_whitespace() {
            match word.split_once('=') {
                Some(("font", name)) => asked.font = name.to_string(),
                Some((name @ ("trim" | "color_sort"), value)) if asked.how.take(name, value) => {}
                _ => asked.unread.push(word.to_string()),
            }
        }
        asked
    }
}

/// Why a marker's text isn't set: a reason the user reads, or an error that ends the reading.
enum Stop {
    /// The marker isn't used, and its traced shapes stay: what follows "is not used: ".
    Unused(String),
    /// The budget ran out.
    Failed(Diagnostic),
}

/// `design` with the text of each of its markers, and of each of `more`, in the place of the shapes inside
/// the marker, and what was said. A marker of the design is an element whose name is [`MARKER`] and a note
/// ([`Marker::of`]), and is never sewn. `fonts` gives the font of a name, the empty name being the host's
/// default font. `said` holds the folders of the fonts whose own warnings were said already, and gains
/// those said here. A design without markers is returned as it is. Fails with `SC-E0004` when the work needs
/// more than `budget` allows.
pub fn replace(
    design: Design,
    more: &[Marker],
    fonts: &mut dyn FnMut(&str, &Budget) -> Found,
    said: &mut BTreeSet<String>,
    budget: &Budget,
) -> Result<(Design, Vec<Diagnostic>), Diagnostic> {
    replace_among(design, more, &mut |name, _, budget| fonts(name, budget), &[], said, budget)
}

/// As [`replace`], a marker that names no font set in the one of `choices` that is nearest in weight to
/// the letters it replaces, among those that sew at their height ([`ranked`], `REQ-AUTO-080`), with
/// `SC-I1118` saying which and why. Of fewer than 2 choices there is nothing to choose: such a marker is set
/// in the host's default font, and nothing is said of a choice. `fonts` is given the font's name and the marker's text, so that a host can
/// read a font only as far as the text needs it (`REQ-FONT-023`).
pub fn replace_among(
    design: Design,
    more: &[Marker],
    fonts: &mut dyn FnMut(&str, &str, &Budget) -> Found,
    choices: &[Choice],
    said: &mut BTreeSet<String>,
    budget: &Budget,
) -> Result<(Design, Vec<Diagnostic>), Diagnostic> {
    let mut meter = budget.meter();
    let mut markers: Vec<Marker> = Vec::new();
    let mut elements = Vec::with_capacity(design.elements().len());
    for element in design.elements() {
        meter.charge(1).map_err(|_| exhausted(budget))?;
        match Marker::of(element) {
            // An object with a fill and a stroke is 2 elements of one name and one path: one marker.
            Some(marker) if markers.iter().any(|known| known.note == marker.note && known.shape.path() == marker.shape.path()) => {}
            Some(marker) => markers.push(marker),
            None => elements.push(element.clone()),
        }
    }
    markers.extend(more.iter().cloned());
    if markers.is_empty() {
        return Ok((design, Vec::new()));
    }
    let mut warnings = Vec::new();
    for marker in &markers {
        let mut work = Work { fonts: &mut *fonts, choices, said: &mut *said, budget, meter: &mut meter, warnings: &mut warnings };
        match work.text(marker, &mut elements) {
            Ok(()) => {}
            Err(Stop::Unused(why)) => warnings.push(unused(marker, &why)),
            Err(Stop::Failed(failed)) => return Err(failed),
        }
    }
    Ok((design.with_elements(elements)?, warnings))
}

/// `SC-W1113`: the marker isn't used, for the reason `why`.
fn unused(marker: &Marker, why: &str) -> Diagnostic {
    let message = format!("The text marker `{}` is not used: {why} What lies inside it sews as it was traced.", marker.label);
    let fix = format!("Name a shape drawn round the letters, or a line drawn through them, `{MARKER}` and the text.");
    Diagnostic::new(Code::TextMarkerNotUsed, message).with_fix(Fix::Hint(fix))
}

/// `SC-I1118`: the text of `marker` is set in `choice`, chosen among `choices` for letters `height` mm tall
/// whose strokes are `bold` heights wide, and why. `wide` is the font nearer in weight that is too wide for them.
fn chose(marker: &Marker, choices: &[Choice], choice: &Choice, wide: Option<&Choice>, bold: Option<f64>, height: f64) -> Diagnostic {
    let letters = match bold {
        Some(bold) => format!("its letters are {height:.1} mm tall, with strokes {bold:.2} of their height wide"),
        None => format!("its letters are {height:.1} mm tall, and their strokes have no width to measure"),
    };
    let sews = |font: &Choice| format!("from {:.1} to {:.1} mm", font.heights.0, font.heights.1);
    // The font nearest in weight whatever it sews at: the one a choice by weight alone would take.
    let nearest = bold.and_then(|bold| {
        choices.iter().fold(None, |best: Option<&Choice>, font| match best {
            Some(best) if (best.weight - bold).abs() <= (font.weight - bold).abs() => Some(best),
            _ => Some(font),
        })
    });
    let named = "Name another font with font=NAME after the quoted text.".to_string();
    let (why, fix) = match (wide, nearest.filter(|nearest| nearest.font != choice.font)) {
        (Some(wide), _) => (
            format!(
                "The text is set in `{}`, with strokes {:.2} wide. `{}` is too wide for the place of the letters, even at its smallest.",
                choice.font, choice.weight, wide.font
            ),
            named,
        ),
        (None, _) if choice.outside(height) > 0.0 => (
            format!(
                "No font here sews at that height. `{}` sews nearest to it, {}, with strokes {:.2} wide.",
                choice.font,
                sews(choice),
                choice.weight
            ),
            "Draw the picture so that its letters are as tall as a font sews, or name a font with font=NAME after the quoted text.".to_string(),
        ),
        (None, Some(bolder)) => (
            format!(
                "`{}` is the nearest in weight, with strokes {:.2} wide, and sews {}. So the text is set in `{}`, with strokes {:.2} wide, \
                 which sews at that height, {}.",
                bolder.font,
                bolder.weight,
                sews(bolder),
                choice.font,
                choice.weight,
                sews(choice)
            ),
            format!(
                "Leave the text unmarked to sew the letters as they were traced, which sews well from about 10 mm, or make the picture larger: \
                 `{}` sews from {:.1} mm.",
                bolder.font, bolder.heights.0
            ),
        ),
        (None, None) => (
            format!(
                "The text is set in `{}`, with strokes {:.2} wide: the nearest in weight of the fonts that sew at that height.",
                choice.font, choice.weight
            ),
            named,
        ),
    };
    let message = format!("The text marker `{}` names no font: {letters}. {why}", marker.label);
    Diagnostic::new(Code::FontChosenByWeight, message).with_fix(Fix::Hint(fix))
}

/// A subpath taken out of a design.
struct Taken {
    /// Its element, as an index into the design's elements.
    element: usize,
    /// Its place among its element's subpaths.
    subpath: usize,
    /// Its polyline.
    points: Vec<At>,
}

/// A text in a font, measured and put in the place of what was taken out.
struct Fitted {
    font: Rc<Font>,
    /// The text as set once, to measure it.
    trial: Set,
    /// The box round what it sews at the font's own size, from its start on its baseline: its left, top, right and
    /// bottom.
    ink: [f64; 4],
    /// The scale that makes it as tall as what was taken out, in percent.
    wanted: f64,
    /// What is said of a scale the font doesn't sew at.
    ranged: Vec<Diagnostic>,
    /// The scale it is set at.
    scale: f64,
    /// How far its baseline lies across the line.
    base: f64,
    /// The length its baseline has beside what was taken out, in millimetres.
    room: f64,
    /// How much wider than that it is with its gaps closed, past what is let be: over 0 when it doesn't fit.
    over: f64,
}

/// How far past the letters' row a shape that crosses the marker's edge may stand and still be one of them, in heights.
const EDGE: f64 = 0.1;
/// How far apart the sides of 2 outlines may lie for one to be the hole the other leaves, in millimetres.
const SAME: f64 = 0.1;

/// What setting markers' texts works with.
struct Work<'a> {
    fonts: &'a mut dyn FnMut(&str, &str, &Budget) -> Found,
    choices: &'a [Choice],
    said: &'a mut BTreeSet<String>,
    budget: &'a Budget,
    meter: &'a mut Meter,
    warnings: &'a mut Vec<Diagnostic>,
}

impl<'a> Work<'a> {
    /// The error of a meter that ran out.
    fn spent(&self) -> Stop {
        Stop::Failed(exhausted(self.budget))
    }

    /// Why `unset`, which setting the text returned, stops the marker.
    fn stopped(unset: Diagnostic) -> Stop {
        if unset.code == Code::BudgetExhausted { Stop::Failed(unset) } else { Stop::Unused(unset.message) }
    }

    /// Sets the text of `marker` in the place of what lies inside it in `elements`.
    fn text(&mut self, marker: &Marker, elements: &mut Vec<Element>) -> Result<(), Stop> {
        let asked = Asked::read(&marker.note);
        if asked.text.trim().is_empty() {
            return Err(Stop::Unused("it has no text.".to_string()));
        }
        let area = Area::of(&marker.shape, self.meter).map_err(|_| self.spent())?.map_err(|why| Stop::Unused(why.to_string()))?;
        let (mut taken, flats, across) = self.taken(&area, elements)?;
        if taken.is_empty() {
            return Err(Stop::Unused("no shape lies wholly inside it.".to_string()));
        }
        // What was taken out, along and across the line: from its start to its end, and from its bottom to
        // its top.
        let cost = u64::try_from(area.line().segments()).unwrap_or(u64::MAX);
        let mut held: Option<[f64; 4]> = None;
        for part in &taken {
            self.meter.charge(cost.saturating_mul(u64::try_from(part.points.len()).unwrap_or(u64::MAX))).map_err(|_| self.spent())?;
            held = bounds(held.iter().flat_map(|&[a0, c0, a1, c1]| [(a0, c0), (a1, c1)]).chain(part.points.iter().map(|&p| area.line().locate(p))));
        }
        let [_, bottom, _, top] = held.unwrap_or_default();
        let thread = self.thread(&taken, &flats, elements)?;
        // A letter that crosses the marker's edge: a shape in the letters' thread that stands in their row, its middle
        // inside. The hole it leaves in the colour round it is as large, whatever its thread.
        let spare = EDGE * (top - bottom);
        let mut letters: Vec<[f64; 4]> = Vec::new();
        for part in &across {
            let Some(own) = bounds(part.points.iter().copied()) else { continue };
            let middle = (f64::midpoint(own[0], own[2]), f64::midpoint(own[1], own[3]));
            if elements.get(part.element).map(|element| &element.thread) != thread.as_ref() || !area.holds(middle) {
                continue;
            }
            self.meter.charge(cost.saturating_mul(u64::try_from(part.points.len()).unwrap_or(u64::MAX))).map_err(|_| self.spent())?;
            let row = bounds(part.points.iter().map(|&p| area.line().locate(p)));
            if row.is_some_and(|[_, low, _, high]| low >= bottom - spare && high <= top + spare) {
                letters.push(own);
                held = bounds(held.iter().chain(&row).flat_map(|&[a0, c0, a1, c1]| [(a0, c0), (a1, c1)]));
            }
        }
        let mut crossing = 0;
        for part in across {
            self.meter.charge(u64::try_from(letters.len()).unwrap_or(u64::MAX)).map_err(|_| self.spent())?;
            let own = bounds(part.points.iter().copied());
            let same = |letter: &[f64; 4]| own.is_some_and(|own| own.iter().zip(letter).all(|(a, b)| (a - b).abs() <= SAME));
            if letters.iter().any(same) {
                taken.push(part);
            } else if 2 * part.points.iter().filter(|&&p| area.holds(p)).count() > part.points.len() {
                crossing += 1;
            }
        }
        taken.sort_by_key(|part| (part.element, part.subpath));
        let [start, bottom, end, top] = held.unwrap_or_default();
        let height = top - bottom;
        let held = [start, bottom, end, top];
        let (ranked, bold) = self.ranked(&asked, &taken, thread.as_ref(), elements, height)?;
        let (Fitted { font, trial, wanted, ranged, scale, base, room, ink: [left, up, right, down], .. }, choice) = match ranked.split_first() {
            None => (self.fitted(&asked.font, &asked, &area, held)?, None),
            Some((first, others)) => {
                let mut best = (self.fitted(&first.font, &asked, &area, held)?, *first);
                // The next in weight is read only when the first is too wide at its smallest, since reading a font is most
                // of what a marker costs.
                for next in others {
                    if best.0.over <= 0.0 {
                        break;
                    }
                    match self.fitted(&next.font, &asked, &area, held) {
                        Ok(fitted) if fitted.over < best.0.over => best = (fitted, *next),
                        // Too wide as well, or a font that can't set the text.
                        Ok(_) | Err(Stop::Unused(_)) => {}
                        Err(failed) => return Err(failed),
                    }
                }
                let wide = (best.1.font != first.font).then_some(*first);
                (best.0, Some(chose(marker, self.choices, best.1, wide, bold, height)))
            }
        };
        let per = 100.0 / trial.scale;
        let own = down - up;
        let gaps = trial.glyphs.len().saturating_sub(1) as f64;
        let factor = scale / 100.0;
        let tall = own * factor;
        let natural = (right - left) * factor;
        let spread = if gaps > 0.0 { ((room - natural) / gaps).clamp(-CLOSER * tall, APART * tall) } else { 0.0 };
        let wide = natural + spread * gaps;
        // A millimetre along the baseline, in millimetres along the marker's line: 1 on a straight line.
        let step = if room > 0.0 { (end - start) / room } else { 1.0 };
        // Lettering along a path puts the leftmost glyph's box at the path's start. A box holds every path
        // of its glyph, sewn or not, so what the text sews may start further in.
        let boxes = trial.glyphs.iter().map(|glyph| glyph.left).fold(f64::INFINITY, f64::min) * per;
        let from = start + ((room - wide) / 2.0 - (left - boxes) * factor) * step;
        // The baseline goes on a letter's height past the text, so that it has a length whatever the text.
        let to = from + (wide + height) * step;
        // Every number here is finite, so every point is one, and the line has its 2 ends at least.
        let mut track = area.line().beside(base, from, to).into_iter().filter_map(|(x, y)| Point::new(x, y).ok());
        let first = track.next().unwrap_or(Point::from_tenths(0, 0));
        let path = Path { subpaths: vec![Subpath { start: first, segments: track.map(Segment::Line).collect(), closed: false }] };
        let how = Lettering { scale, letter_spacing: spread / factor, word_spacing: spread / factor, ..asked.how };
        let along = Along { path, position: TextPosition::Left, vertical: VerticalPosition::Baseline };
        let lettered = set_along(&font, &asked.text, &how, &along, self.budget).map_err(Self::stopped)?;
        let one = lettered.design.elements().first().map(|first| first.thread.color);
        let one_thread = lettered.design.elements().iter().all(|element| Some(element.thread.color) == one);
        let mut letters = Vec::with_capacity(lettered.design.elements().len());
        for element in lettered.design.elements() {
            let id = ElementId::new(format!("{}:{}", marker.label, element.id))
                .map_err(|_| Stop::Unused("its name is too long to number its letters by.".to_string()))?;
            let thread = thread.clone().filter(|_| one_thread).unwrap_or_else(|| element.thread.clone());
            // Digitizing placed it, so the cap may take its thread (`REQ-AUTO-119`).
            letters.push(Element { id, name: None, thread, lettered: Some(Lettered::Digitized), ..element.clone() });
        }
        // Everything is set: now the shapes go, and the lettering comes after the last element that lost
        // one.
        let mut gone: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        for part in &taken {
            gone.entry(part.element).or_default().insert(part.subpath);
        }
        let mut kept = Vec::with_capacity(elements.len() + letters.len());
        let mut after = 0;
        for (index, element) in std::mem::take(elements).into_iter().enumerate() {
            let Some(subpaths) = gone.get(&index) else {
                kept.push(element);
                continue;
            };
            let path = element.shape.path();
            let left: Vec<Subpath> = path.subpaths.iter().enumerate().filter(|(at, _)| !subpaths.contains(at)).map(|(_, s)| s.clone()).collect();
            if !left.is_empty() {
                kept.push(Element { shape: with_path(&element.shape, Path { subpaths: left }), ..element });
            }
            after = kept.len();
        }
        kept.splice(after..after, letters);
        *elements = kept;
        if self.said.insert(font.folder.clone()) {
            self.warnings.extend(font.warnings.iter().filter(|said| said.severity() != Severity::Info).cloned());
        }
        self.warnings.extend(ranged);
        self.warnings.extend(lettered.warnings.iter().filter(|said| said.severity() != Severity::Info).cloned());
        let message = format!(
            "The text marker `{}`: {} traced outlines, {height:.1} mm tall, are replaced by the text \"{}\" in the font `{}`, {tall:.1} mm tall.",
            marker.label,
            taken.len(),
            asked.text,
            font.folder
        );
        self.warnings.push(Diagnostic::new(Code::TextInPictureLettered, message));
        self.warnings.extend(choice);
        if scale != wanted || (gaps > 0.0 && (room - wide).abs() > FIT * height) {
            let message = format!(
                "The lettering of the text marker `{}` is {tall:.1} mm tall and {wide:.1} mm wide, where the traced letters are {height:.1} mm \
                 tall and {room:.1} mm wide. It is centred on them.",
                marker.label
            );
            let fix = "Choose a font that sews at the letters' height and is about as wide, with font=NAME after the quoted text.";
            self.warnings.push(Diagnostic::new(Code::LetteringUnlikeTracedLetters, message).with_fix(Fix::Hint(fix.to_string())));
        }
        if crossing > 0 {
            let message = format!(
                "{crossing} shapes lie more than half inside the text marker `{}` and cross its edge. They sew as they were traced, beside \
                 the lettering.",
                marker.label
            );
            let fix = "Draw the marker round every letter of the text, and round nothing else.";
            self.warnings.push(Diagnostic::new(Code::ShapeCrossesTextMarker, message).with_fix(Fix::Hint(fix.to_string())));
        }
        for setting in &asked.unread {
            let message = format!(
                "The text marker `{}` is not used in full: its setting `{setting}` does not read, and is left out. A marker reads font, trim \
                 and color_sort, each as name=value after the quoted text.",
                marker.label
            );
            self.warnings.push(Diagnostic::new(Code::TextMarkerNotUsed, message));
        }
        Ok(())
    }

    /// The subpaths of `elements` wholly inside `area`, the polylines of every subpath of each element that
    /// has one of them, and the subpaths that lie partly inside.
    #[allow(clippy::type_complexity)]
    fn taken(&mut self, area: &Area, elements: &[Element]) -> Result<(Vec<Taken>, BTreeMap<usize, Vec<Vec<At>>>, Vec<Taken>), Stop> {
        let (mut taken, mut flats, mut crossing) = (Vec::new(), BTreeMap::new(), Vec::new());
        let cost = area.cost();
        for (element, shaped) in elements.iter().enumerate() {
            self.meter.charge(1).map_err(|_| self.spent())?;
            let pieces = flat(shaped.shape.path(), self.meter).map_err(|_| self.spent())?;
            let before = taken.len();
            for (subpath, points) in pieces.iter().enumerate() {
                self.meter.charge(cost.saturating_mul(u64::try_from(points.len()).unwrap_or(u64::MAX))).map_err(|_| self.spent())?;
                let held = points.iter().filter(|&&p| area.holds(p)).count();
                if held == points.len() {
                    taken.push(Taken { element, subpath, points: points.clone() });
                } else if held > 0 {
                    crossing.push(Taken { element, subpath, points: points.clone() });
                }
            }
            if taken.len() > before {
                flats.insert(element, pieces);
            }
        }
        Ok((taken, flats, crossing))
    }

    /// The text of `asked` in the font `named`, at the scale and on the baseline that put it in the place of what was
    /// taken out: `held` is that along and across the line of `area`, from its start to its end and from its bottom to
    /// its top.
    fn fitted(&mut self, named: &str, asked: &Asked, area: &Area, held: [f64; 4]) -> Result<Fitted, Stop> {
        let [start, bottom, end, top] = held;
        let height = top - bottom;
        let font = self.font(named, &asked.text)?;
        let trial = set(&font, &asked.text, &asked.how, self.budget).map_err(Self::stopped)?;
        let ink = self.ink(&trial)?.map(|mm| mm * 100.0 / trial.scale);
        let [left, up, right, down] = ink;
        let own = down - up;
        if !(height > 0.0 && own > 0.0) {
            return Err(Stop::Unused("the shapes inside it, or its text in the font, have no height to measure.".to_string()));
        }
        // The scale that makes the text as tall, to a tenth of a percent, within what the font sews at.
        let wanted = (1000.0 * height / own).round() / 10.0;
        let mut ranged = Vec::new();
        let mut scale = scaled(&font, wanted, &mut ranged);
        let gaps = trial.glyphs.len().saturating_sub(1) as f64;
        // The baseline at `scale`, and the length it has beside the traced letters. The text's box is centred
        // on theirs across the line, and the baseline is as far above the box's bottom as the text reaches
        // below it.
        let placed = |scale: f64| {
            let factor = scale / 100.0;
            let base = f64::midpoint(top, bottom) - own * factor / 2.0 + down * factor;
            (base, frame::length(&area.line().beside(base, start, end)))
        };
        let (mut base, mut room) = placed(scale);
        // How much too wide the text is at `scale` with its gaps closed.
        let closed = right - left - CLOSER * own * gaps;
        let over = |scale: f64, room: f64| if gaps > 0.0 { closed * scale / 100.0 - room - FIT * height } else { 0.0 };
        // A text too wide is set at the scale that fits, cut to a tenth of a percent past what rounding in the last
        // places takes off it, and no smaller than the font sews. On an arc its baseline moves with its height, and so
        // does the room it has, so the scale is found again until it stays.
        if over(scale, room) > 0.0 {
            let (full, least) = (scale, font.settings.min_scale * 100.0);
            for _ in 0..FITTINGS {
                let fitted = ((1000.0 * room / closed + 1e-6).floor() / 10.0).min(full).max(least);
                if fitted == scale {
                    break;
                }
                scale = fitted;
                (base, room) = placed(scale);
            }
        }
        Ok(Fitted { over: over(scale, room), font, trial, ink, wanted, ranged, scale, base, room })
    }

    /// The fonts the text of a marker may be set in, the best first ([`ranked`]), and how bold the letters are: none
    /// when `asked` names a font or the host offers no choice. The letters are the subpaths of `taken` in `thread`,
    /// the thread that painted the most of what was taken out, so the holes they leave in the colour round them are
    /// not measured.
    fn ranked(
        &mut self,
        asked: &Asked,
        taken: &[Taken],
        thread: Option<&Thread>,
        elements: &[Element],
        height: f64,
    ) -> Result<(Vec<&'a Choice>, Option<f64>), Stop> {
        if !asked.font.is_empty() || self.choices.len() < 2 || height.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return Ok((Vec::new(), None));
        }
        let (mut rings, mut widths) = (Vec::new(), Vec::new());
        for part in taken {
            let Some(element) = elements.get(part.element).filter(|element| Some(&element.thread) == thread) else { continue };
            match &element.shape {
                Shape::Stroke { width, .. } => widths.push((width.get(), frame::length(&part.points))),
                Shape::Fill { .. } => rings.push(part.points.clone()),
            }
        }
        weight::samples(&rings, self.meter, &mut widths).map_err(|_| self.spent())?;
        let bold = weight::median(widths).map(|stroke| stroke / height);
        let choices = self.choices;
        Ok((ranked(choices, bold, height).into_iter().filter_map(|index| choices.get(index)).collect(), bold))
    }

    /// The font `asked` names, as far as setting `text` needs it, or why the marker isn't used.
    fn font(&mut self, asked: &str, text: &str) -> Result<Rc<Font>, Stop> {
        let named = if asked.is_empty() { "The default embroidery font".to_string() } else { format!("The embroidery font `{asked}`") };
        match (self.fonts)(asked, text, self.budget) {
            Found::Font(font) => Ok(font),
            Found::Unread(unread) if unread.code == Code::BudgetExhausted => Err(Stop::Failed(unread)),
            Found::Unread(unread) => Err(Stop::Unused(format!("{named} does not read. {}", unread.message))),
            Found::Missing(names) if names.is_empty() => Err(Stop::Unused(format!("{named} is not here, and no other is."))),
            Found::Missing(names) => Err(Stop::Unused(format!("{named} is not here. The fonts here are {}.", names.join(", ")))),
        }
    }

    /// The box round what `trial` sews, from its first line's start on its baseline: its left, top, right
    /// and bottom.
    fn ink(&mut self, trial: &Set) -> Result<[f64; 4], Stop> {
        let mut ink: Option<[f64; 4]> = None;
        for element in trial.design.elements() {
            let pieces = flat(element.shape.path(), self.meter).map_err(|_| self.spent())?;
            ink = bounds(ink.iter().flat_map(|&[left, top, right, bottom]| [(left, top), (right, bottom)]).chain(pieces.into_iter().flatten()));
        }
        Ok(ink.unwrap_or_default())
    }

    /// The thread that painted the most of `taken`: of each thread, the areas its taken subpaths fill, less
    /// the areas of those that are holes, and the areas its taken lines cover. `flats` holds the polylines of
    /// every subpath of each element of `elements` that has one taken.
    fn thread(&mut self, taken: &[Taken], flats: &BTreeMap<usize, Vec<Vec<At>>>, elements: &[Element]) -> Result<Option<Thread>, Stop> {
        let mut painted: Vec<(Thread, f64)> = Vec::new();
        for part in taken {
            let (Some(element), Some(rings)) = (elements.get(part.element), flats.get(&part.element)) else { continue };
            let points: usize = rings.iter().map(Vec::len).sum();
            self.meter.charge(u64::try_from(points).unwrap_or(u64::MAX)).map_err(|_| self.spent())?;
            let size = match &element.shape {
                Shape::Stroke { width, .. } => frame::length(&part.points) * width.get(),
                Shape::Fill { .. } => {
                    // A subpath inside an odd number of its element's other subpaths is a hole.
                    let first = part.points.first().copied().unwrap_or_default();
                    let around =
                        rings.iter().enumerate().filter(|(at, ring)| *at != part.subpath && frame::inside(std::slice::from_ref(ring), first));
                    if around.count() % 2 == 1 { -frame::area(&part.points) } else { frame::area(&part.points) }
                }
            };
            match painted.iter_mut().find(|(thread, _)| *thread == element.thread) {
                Some((_, sum)) => *sum += size,
                None => painted.push((element.thread.clone(), size)),
            }
        }
        let mut most: Option<(Thread, f64)> = None;
        for (thread, sum) in painted {
            if most.as_ref().is_none_or(|(_, best)| sum > *best) {
                most = Some((thread, sum));
            }
        }
        Ok(most.map(|(thread, _)| thread))
    }
}

/// `shape` with `path` for its path.
fn with_path(shape: &Shape, path: Path) -> Shape {
    match shape {
        Shape::Stroke { width, join, cap, .. } => Shape::Stroke { path, width: *width, join: *join, cap: *cap },
        Shape::Fill { rule, gradient, .. } => Shape::Fill { path, rule: *rule, gradient: gradient.clone() },
    }
}
