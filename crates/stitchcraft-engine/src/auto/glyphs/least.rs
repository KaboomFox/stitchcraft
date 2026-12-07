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

use stitchcraft_core::{Code, Diagnostic, Fix};

use super::guard;
use crate::auto::letters::{self, Strokes};
use crate::design::Element;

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

#[cfg(test)]
mod tests;
