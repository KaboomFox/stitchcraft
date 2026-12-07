//! The least thick way to digitize a glyph of a text (M15.7, `REQ-FONT-062`; `docs/src/design/fonts.md` › Thin
//! strokes and small letters).
//!
//! **Why.** The rules of thin strokes and small letters (`crate::auto::letters`) sew most glyphs of a text with
//! less thread than a picture's rules do, but not every glyph. Measured on 13 unlike fonts at 4 heights, each
//! glyph read on 25 grids at 4 placements, 132 glyphs no longer reached 4 fills and 44 newly did. 24 of the 44
//! were a stroke that a picture's rules run and that the text's decision sewed as satin over or beside a fill,
//! and the rest lay where 2 wide columns join or a fill meets a column. No one rule removes them all.
//!
//! **The rule.** A glyph of a text is digitized in the order of [`Way::ORDER`]: with every rule, then with each
//! stroke sewn as a column or a run as any shape's is and not widened, then as any shape is. Each result is
//! planned alone in the glyph's frame and read on the shared grids of `super::kept::on_grids`, as the guard of
//! the runs inside a glyph reads it (`super::guard`). The first result whose thickest spot stays under the cap
//! (`auto_thick_cap_fills`) is kept, and a way is tried only when every way before it reaches the cap, so a
//! glyph the rules keep under the cap is digitized once. When every way reaches it, the one with the lowest
//! thickest spot is kept, the earliest of those as thick. `SC-W1135` names, once for a text, the letters that
//! keep a later way.

use stitchcraft_core::{Code, Diagnostic, Fix};

use super::guard;
use crate::auto::letters::{self, Strokes};
use crate::design::Element;

/// A way to digitize a glyph of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// With every rule of thin strokes and small letters.
    Rules,
    /// With each stroke sewn as a column or a run as any shape's is, and not widened ([`Strokes::Own`]).
    Own,
    /// As any shape is digitized ([`Strokes::Shape`]).
    Shape,
}

impl Way {
    /// The ways, in the order they are tried.
    pub(crate) const ORDER: [Way; 3] = [Way::Rules, Way::Own, Way::Shape];

    /// How a glyph of a text whose strokes sew as `text` says sews its strokes this way.
    pub(crate) const fn strokes(self, text: Strokes) -> Strokes {
        match self {
            Way::Rules => text,
            Way::Own => Strokes::Own,
            Way::Shape => Strokes::Shape,
        }
    }
}

/// What a way to digitize a glyph made, and its thickest spot and the cap, in fills, when it could be read.
pub(crate) type Tried<T> = (T, Option<(f64, f64)>);

/// What a glyph of a text keeps of what `made` makes of it each way, in [`Way::ORDER`], and the way: the first
/// whose thickest spot lies under the cap, or else the one with the lowest thickest spot, the earliest of those
/// as thick. `made` is asked for a way only when each way before it reaches the cap. The first way is kept when
/// it can't be read, and a later way that can't be read is passed over.
pub(crate) fn least<T>(mut made: impl FnMut(Way) -> Tried<T>) -> (T, Way) {
    let (first, read) = made(Way::Rules);
    let Some(thickest) = read.filter(|&(most, cap)| reaches(most, cap)).map(|(most, _)| most) else { return (first, Way::Rules) };
    let mut kept = (first, Way::Rules, thickest);
    for way in Way::ORDER.into_iter().skip(1) {
        let (sewn, read) = made(way);
        let Some((most, cap)) = read else { continue };
        if !reaches(most, cap) {
            return (sewn, way);
        }
        if most < kept.2 {
            kept = (sewn, way, most);
        }
    }
    (kept.0, kept.1)
}

/// Whether a glyph whose thickest spot holds `most` fills reaches `cap`: a spot the guard of the runs inside a
/// glyph would call raised, were all its thread one piece's.
fn reaches(most: f64, cap: f64) -> bool {
    guard::raised(most, 0.0, 0.0, cap)
}

/// `SC-W1135` once for a text whose first glyph is `first`, for its glyphs `kept`, each named with the way it
/// keeps: `None` when each keeps the rules.
pub(crate) fn told(first: &Element, kept: &[(&str, Way)]) -> Option<Diagnostic> {
    let of = |way: Way| {
        let mut names: Vec<&str> = Vec::new();
        for &(name, _) in kept.iter().filter(|(_, kept)| *kept == way) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let verb = if names.len() == 1 { "sews" } else { "sew" };
        letters::named(&names).map(|named| format!("{named} {verb}"))
    };
    let ways = [(Way::Own, "each stroke as a column or a run as a picture's shape would"), (Way::Shape, "as a picture's shape")];
    let said: Vec<String> = ways.iter().filter_map(|&(way, how)| of(way).map(|named| format!("{named} {how}"))).collect();
    if said.is_empty() {
        return None;
    }
    let message = format!(
        "In this text, {}: by the rules of small lettering, each laid more thread on a spot than the cap, auto_thick_cap_fills, allows.",
        said.join(", and ")
    );
    let fix = "Set the text taller, or choose a font with more open strokes, for every letter to sew by the lettering's rules.";
    Some(Diagnostic::new(Code::LettersSewnOtherWay, message).with_element(first.id.clone()).with_fix(Fix::Hint(fix.to_string())))
}

#[cfg(test)]
mod tests;
