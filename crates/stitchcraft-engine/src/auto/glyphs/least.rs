//! A glyph of a text that the rules sew too thick keeps a picture's digitizing (M15.7, `REQ-FONT-062`;
//! `docs/src/design/fonts.md` › Thin strokes and small letters).
//!
//! **Why.** The rules of thin strokes and small letters (`crate::auto::letters`) sew most glyphs of a text with
//! less thread than a picture's rules do, but not every glyph: where 2 columns of a glyph cross, both sew there.
//! A glyph's thickest spot also moves by 0.16 fills at the median, 0.30 at the 90th percentile, with where it lies
//! against the grids, so a choice between ways by smaller differences is noise. An earlier guard that switched at
//! the cap and kept the lowest of 3 ways sent 25 of 62 glyphs of a serif text at 8 mm back to a picture's
//! digitizing, and its words then mixed hollow outlines with solid satin letters.
//!
//! **The rule.** A glyph of a text is digitized with every rule, planned alone in its frame and read on the
//! shared grids of `super::kept::on_grids`, as the guard of the runs inside a glyph reads it (`super::guard`).
//! Only where its thickest spot reaches the warning's limit of thread (`auto_thick_warn_fills`), a fault and
//! not a choice, is it digitized again as any shape is, and it keeps that when it reads lower. A glyph under the
//! limit is digitized once. `SC-W1135` names, once for a text, the letters that keep a picture's digitizing.
//!
//! **A text of heavy strokes (`REQ-FONT-064`).** A stroke much wider than the bowl it runs round sews as a
//! satin column whose stitches crowd on the inside of the turn and open on the outside: the rail inside is far
//! shorter than the one outside. The column rule measures that crowding ([`crate::auto::rules::MOST_CROWDING`])
//! and refuses such a column in a picture, which fills it. A glyph's rules sew it all the same, as a column
//! of a glyph's part cut at its corners or of a part no longer filled for its uneven width. Measured on 13
//! unlike fonts at 8, 16 and 25 mm, the share of a text's satin thread that lies in such columns, of glyphs
//! that a picture's digitizing sews without one, parts the fonts: 71 to 95 % in the 3 heaviest display fonts,
//! whose letters the rules sewed spiky and sparse where a picture's rules fill them cleanly, and at most 37 %
//! in the text fonts, whose letters the rules sew better. So a text whose share reaches half
//! ([`CROWDED_SHARE`]) keeps a picture's digitizing for every glyph, one look for the text as the strokes'
//! decision is, and `SC-W1135` says so once for it.

use stitchcraft_core::{Code, Diagnostic, Fix};

use crate::generators::mm;

use super::guard;
use crate::auto::letters::{self, Strokes};
use crate::design::Element;

/// The share of a text's satin thread in crowded columns from which the text keeps a picture's digitizing: half.
pub(crate) const CROWDED_SHARE: f64 = 0.5;

/// The thread that satin columns sew, as each one's length along its rails times its width, in square
/// millimetres, and of it what sews in columns whose stitches crowd (`crate::auto::rules::crowds`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Crowding {
    /// The thread of the columns that crowd.
    pub(crate) crowded: f64,
    /// The thread of all of them.
    pub(crate) all: f64,
    /// Of the crowded thread, what a glyph's part kept whole sews (`REQ-FONT-041`): a part whose cut at its
    /// corners would leave a piece that crowds as well.
    pub(crate) whole: f64,
}

impl Crowding {
    /// A column whose 2 rails are `rails` millimetres long and which is `width` millimetres wide, crowding when
    /// `crowds`: its thread is the rails' mean length times its width.
    pub(crate) fn column([one, other]: [f64; 2], width: f64, crowds: bool) -> Crowding {
        let thread = (one + other) / 2.0 * width;
        Crowding { crowded: if crowds { thread } else { 0.0 }, all: thread, whole: 0.0 }
    }

    /// This and `other` together.
    pub(crate) fn and(self, other: Crowding) -> Crowding {
        Crowding { crowded: self.crowded + other.crowded, all: self.all + other.all, whole: self.whole + other.whole }
    }

    /// This, but with none of it crowded where a picture's digitizing of the same glyph, `picture`, crowds too,
    /// or where all of it lies in parts kept whole and the picture's digitizing sews no satin column at all:
    /// there is then no column of a picture's to set it beside, and its thread in crowded columns is the glyph's
    /// own, not the rules'. A glyph a picture's digitizing couldn't digitize keeps its own.
    pub(crate) fn beside(self, picture: Option<Crowding>) -> Crowding {
        // With nothing crowded there is nothing to excuse, so it may count as all whole.
        let only_whole = self.whole >= self.crowded;
        match picture {
            Some(picture) if picture.crowded > 0.0 || (only_whole && picture.all <= 0.0) => Crowding { crowded: 0.0, whole: 0.0, ..self },
            _ => self,
        }
    }

    /// The share of the thread in crowded columns: `None` for no thread.
    pub(crate) fn share(self) -> Option<f64> {
        (self.all > 0.0).then_some(self.crowded / self.all)
    }
}

/// The share of thread in crowded columns, `crowding` of a text's glyphs by the rules, each where a picture's
/// digitizing crowds none, when it reaches [`CROWDED_SHARE`] and the text keeps a picture's digitizing.
pub(crate) fn heavy(crowding: Crowding) -> Option<f64> {
    crowding.share().filter(|&share| share >= CROWDED_SHARE)
}

/// A way to digitize a glyph of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// With every rule of thin strokes and small letters.
    Rules,
    /// As any shape is digitized ([`Strokes::Shape`]).
    Shape,
}

impl Way {
    /// How a glyph of a text whose strokes sew as `text` says sews its strokes this way.
    pub(crate) const fn strokes(self, text: Strokes) -> Strokes {
        match self {
            Way::Rules => text,
            Way::Shape => Strokes::Shape,
        }
    }
}

/// What a way to digitize a glyph made, and its thickest spot and the warning's limit of thread, in fills, when
/// it could be read.
pub(crate) type Tried<T> = (T, Option<(f64, f64)>);

/// What a glyph of a text keeps of what `made` makes of it, and the way: the rules' result, but where its
/// thickest spot reaches the warning's limit and the result as any shape reads lower, that one. `made` is asked
/// for the second way only when the first reaches the limit. The first way is kept when it can't be read, and
/// the second when it can't be read is passed over.
pub(crate) fn least<T>(mut made: impl FnMut(Way) -> Tried<T>) -> (T, Way) {
    let (first, read) = made(Way::Rules);
    let Some(thickest) = read.filter(|&(most, limit)| reaches(most, limit)).map(|(most, _)| most) else { return (first, Way::Rules) };
    match made(Way::Shape) {
        (sewn, Some((most, _))) if most < thickest => (sewn, Way::Shape),
        _ => (first, Way::Rules),
    }
}

/// Whether a glyph whose thickest spot holds `most` fills reaches `limit`: a spot the guard of the runs inside a
/// glyph would call raised, were all its thread one piece's.
fn reaches(most: f64, limit: f64) -> bool {
    guard::raised(most, 0.0, 0.0, limit)
}

/// `SC-W1135` once for a text whose first glyph is `first`, for its glyphs `kept`, each with the way it keeps:
/// `None` when each keeps the rules.
pub(crate) fn told(first: &Element, kept: &[(&str, Way)]) -> Option<Diagnostic> {
    let mut names: Vec<&str> = Vec::new();
    for &(name, _) in kept.iter().filter(|(_, kept)| *kept == Way::Shape) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let verb = if names.len() == 1 { "sews" } else { "sew" };
    let named = letters::named(&names)?;
    let message = format!(
        "In this text, {named} {verb} as a picture's shape: by the rules of small lettering, each laid thread on a spot up to the warning's limit, auto_thick_warn_fills, and more than as a picture's shape."
    );
    let fix = "Set the text taller, or choose a font with more open strokes, for every letter to sew by the lettering's rules.";
    Some(Diagnostic::new(Code::LettersSewnOtherWay, message).with_element(first.id.clone()).with_fix(Fix::Hint(fix.to_string())))
}

/// `SC-W1135` for a text whose first glyph is `first` and whose glyphs are `text`, which keeps a picture's
/// digitizing because `share` of its satin thread, by the rules, would sew in columns that crowd.
pub(crate) fn heavy_told(first: &Element, text: &str, share: f64) -> Diagnostic {
    let message = format!(
        "The text `{text}` sews as a picture's shapes: by the rules of small lettering, {:.0} % of the thread of its satin columns would sew in \
         columns that crowd more than {} mm of one edge to 1 mm of the other, where a picture's shapes sew none, and their stitches would fan.",
        share * 100.0,
        mm(crate::auto::rules::MOST_CROWDING)
    );
    let fix = "Set the text taller, or choose a font with lighter strokes, for its letters to sew by the lettering's rules.";
    Diagnostic::new(Code::LettersSewnOtherWay, message).with_element(first.id.clone()).with_fix(Fix::Hint(fix.to_string()))
}

#[cfg(test)]
mod tests;
