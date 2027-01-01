//! StitchCraft Letters, a generator: Object › Plug-ins › StitchCraft Letters draws a name or a few words in an embroidery font, as they sew
//! (`REQ-VC-049`, roadmap step M17.10).
//!
//! **Why a generator.** A person wants to see the letters that will sew while they choose them. StitchCraft Lettering ([`crate::lettering`]) can't
//! show them, since VectorCraft gives a live effect no text. A generator is given nothing but its own dialog, and the words are in it. VectorCraft
//! draws its art while the dialog is open. It keeps what the dialog said with the art, so that Edit Generated Art opens the
//! words again to change them.
//!
//! **What it draws.** The elements that lettering sets ([`stitchcraft_svg::lettering`]), each an object with its StitchCraft effect, as Test Sheet
//! draws a sheet's ([`crate::testsheet`]). They show their stitches as any object with the effects does, and export as `stitch lettering` sews the same text.
//! VectorCraft tells a generator nothing of the artboard, so the letters stand near the document's corner (`stand`), and a person moves the art where they
//! want it. VectorCraft keeps it there when it is drawn again.
//!
//! **What it refuses.** A generator can't say anything beside its art, and letters left out in silence would be found on the
//! cloth. So a character that the font hasn't, or a size typed that it doesn't sew at, draws nothing, and the dialog says which. The size the
//! dialog opens at is nobody's choice: a small font is drawn at the nearest size it sews at, as the row's help says.
//!
//! **How long a text.** VectorCraft stops a generator after 50 million instructions, which pay for some 12 to 44 letters by the font (measured in
//! VectorCraft 0.27, `docs/src/design/vectorcraft-integration.md`), and says so in the dialog. A person can raise that in VectorCraft's preferences, which a plug-in isn't told. So
//! the generator takes no guess at what it may spend, and works until it is done or stopped.
//!
//! **What it needs.** VectorCraft 0.25, the first with generators, and the effects of the 3 stitch families installed.

use serde_json::Value;
use stitchcraft_core::{Budget, Code, Diagnostic, Mm, Point, Rect};
use stitchcraft_engine::design::{DesignSettings, Element, Shape};
use stitchcraft_engine::generate::stitch_type_of;
use stitchcraft_engine::generators::satin::SATIN_COLUMN;
use stitchcraft_engine::registry::PARAMETERS;
use stitchcraft_params::{ParamSet, StitchType, find_for};
use stitchcraft_plan::Thread;
use stitchcraft_svg::lettering::{self, BEND, Lettering, MOST_BENT, SCALE};
use stitchcraft_vectorcraft::filter::{self, Out};
use stitchcraft_vectorcraft::lettering::{FONT, Fonts, LISTED_FONT, asked, fonts_here, one_thread};
use stitchcraft_vectorcraft::{effect_error, param_text};

use crate::dialog::own;
use crate::effect::RunError;
use crate::lettering::{listed_fonts, other_font, settings_names, settings_rows};
use crate::manifest::{Param, Schema};
use crate::testsheet::{Made, object};

/// The generator's name: its module's, and its plug-in id's last part.
pub const LETTERS: &str = "letters";

/// The page that says how to draw letters, which the dialog's help links to.
const PAGE: &str = "user/how-to/draw-a-name-in-vectorcraft.html";

/// The dialog's rows of text, one for each line, since a row holds no line break.
const LINES: [(&str, &str, &str); 3] = [("text", "Words", "Hello"), ("line_2", "Second line", ""), ("line_3", "Third line", "")];
/// The most characters of a line.
const LONGEST: usize = 80;
/// The row of the thread's colour.
const COLOR: &str = "color";

/// How far the letters keep from the document's edges, in millimetres.
const MARGIN: f64 = 10.0;
/// Where the first line's baseline is, in millimetres from the document's top, for letters that have room above it.
const BASELINE: f64 = 40.0;

/// The generator's dialog: the words, the font, the thread, the bend, and then lettering's settings as StitchCraft Lettering has them.
pub(crate) fn options() -> Vec<(&'static str, Param)> {
    let lines = LINES.map(|(key, label, default)| {
        let help = "The letters show as they sew, a name or a few words at a time: make a longer text of several pieces. To change them later, \
                    select them and choose Object › Plug-ins › Edit Generated Art.";
        (key, own(Schema::Text { default, max_length: LONGEST }, label, help, PAGE))
    });
    let color = "The thread's colour. A font of several colours keeps its own.";
    let mut bend = own(Schema::Number { min: -MOST_BENT, max: MOST_BENT, default: 0.0 }, "Bend", &format!("{}.", BEND.does), PAGE);
    bend.ui.unit = Some("°");
    let mut rows = lines.to_vec();
    rows.push((LISTED_FONT, listed_fonts("The embroidery font. The help page shows each one sewn, and the sizes it sews at.")));
    rows.push((COLOR, own(Schema::Color { default: "#000000" }, "Thread", color, PAGE)));
    rows.push((BEND.name, bend));
    rows.extend(settings_rows());
    rows.push((FONT, other_font()));
    rows
}

/// The generator's run with `params`, its dialog's: the letters as objects, or why they aren't drawn. Parameters that aren't JSON are
/// [`RunError::BadInput`]; a row left out is at its default. A generator's input names no object.
pub fn run(_input: &[u8], params: &[u8]) -> Result<Vec<u8>, RunError> {
    let given: Value = serde_json::from_slice(params).map_err(|_| RunError::BadInput)?;
    match drawn(&given, &mut crate::fonts::built_in()) {
        Ok(objects) => filter::output(&objects).map_err(|_| RunError::Encode),
        Err(why) => Ok(effect_error(&why)),
    }
}

/// The settings of `element` that say how it sews, each as the effect's row takes it. A font's glyphs carry empty settings too, and those of stitches that
/// they no longer have. A number past its range is the one that the planner takes it for. [`LOST`] are the settings of the fonts listed that no row holds.
fn of_its_stitch(element: &Element, settings: &DesignSettings) -> ParamSet {
    let Some(family) = stitch_type_of(element, settings).map(StitchType::family) else { return element.params.clone() };
    let mut kept = ParamSet::new();
    for (key, text) in element.params.iter() {
        if key == SATIN_COLUMN {
            kept.set(key, text);
        }
        let Some(spec) = find_for(PARAMETERS, key, family).filter(|_| !text.trim().is_empty() && !LOST.contains(&(key, text))) else { continue };
        let in_range = spec.in_family(family).kind.parse(text).and_then(|(value, clamped)| clamped.then(|| value.to_raw()));
        kept.set(key, in_range.as_deref().unwrap_or(text));
    }
    kept
}

/// What the effects' dialogs can't hold of the fonts listed: Venezia's own lock stitches, which sew as the usual ones, and one column of Allegria 55 that is
/// widened on one side alone. A test finds each such setting of these fonts.
const LOST: [(&str, &str); 2] = [("lock_start", "custom"), ("pull_compensation_mm", "1 0")];

/// The text that `given` holds, a line for each row up to the last that says something.
fn text_of(given: &Value) -> String {
    let lines = LINES.map(|(key, _, default)| given.get(key).map_or(default, |line| line.as_str().unwrap_or_default()));
    lines.join("\n").trim_end().to_string()
}

/// The letters that `given` asks for, in a font of `fonts`.
fn drawn(given: &Value, fonts: &mut dyn Fonts) -> Result<Vec<Out>, Diagnostic> {
    let budget = Budget::DEFAULT;
    let text = text_of(given);
    let name = asked(given);
    let font = match fonts.font_for(&name, &text, &budget) {
        Some(font) => font?,
        None => {
            return Err(Diagnostic::new(
                Code::LetteringUnset,
                format!("The font \u{201c}{}\u{201d} is not here. {}", name.trim(), fonts_here(&fonts.names())),
            ));
        }
    };
    let mut how = Lettering::default();
    for key in settings_names() {
        if let Some(value) = given.get(key).and_then(param_text) {
            how.take(key, &value);
        }
    }
    let bend = given.get(BEND.name).and_then(Value::as_f64).unwrap_or_default();
    let set = lettering::set_bent(&font, &text, &how, bend, &budget)?;
    let unasked = SCALE.default.parse() == Ok(how.scale);
    let refused = |said: &&Diagnostic| said.code == Code::CharacterNotInFont || said.code == Code::LetteringScaleOutOfRange && !unasked;
    if let Some(short) = set.warnings.iter().find(refused) {
        return Err(short.clone());
    }
    let thread = given.get(COLOR).and_then(filter::color_of).filter(|_| one_thread(&set)).map(Thread::new);
    let mut made = Made::default();
    let far = |_| Diagnostic::new(Code::LetteringUnset, "The letters lie farther out than StitchCraft stitches.");
    let [dx, dy] = stand(set.design.bounds());
    // Most columns are set alike, and what the last one's settings came to is the next one's. A stroke's width tells its stitch too.
    let mut last: Option<(Option<Mm>, ParamSet, ParamSet)> = None;
    let objects = set.design.elements().iter().map(|element| {
        let mut element = lettering::moved(element, |point| Point::new(point.x() + dx, point.y() + dy)).map_err(far)?;
        if let Some(thread) = &thread {
            element.thread = thread.clone();
        }
        let wide = if let Shape::Stroke { width, .. } = &element.shape { Some(*width) } else { None };
        let params = match &last {
            Some((each, own, its)) if *each == wide && *own == element.params => its.clone(),
            _ => of_its_stitch(&element, &set.design.settings),
        };
        last = Some((wide, std::mem::replace(&mut element.params, params.clone()), params));
        object(&element, &set.design.settings, &mut made)
            .map_err(|why| Diagnostic::new(Code::InternalCheckFailed, format!("The letters can't be drawn: {why}.")))
    });
    objects.collect()
}

/// How far letters within `bounds`, whose first line starts at the origin, are moved to stand on the page: their left edge [`MARGIN`] in, wherever their
/// lines are aligned, and their first line at [`BASELINE`], or lower when they are too tall for that. The line stays where it is while a word is typed.
fn stand(bounds: Option<Rect>) -> [f64; 2] {
    let (left, top) = bounds.map_or((0.0, 0.0), |bounds| (bounds.min().x(), bounds.min().y()));
    [MARGIN - left, BASELINE.max(MARGIN - top)]
}

#[cfg(test)]
mod tests;
