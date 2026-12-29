//! A document's fonts, asked for all of its lettered texts at once (`REQ-FONT-023`).
//!
//! **Why.** A font is read only as far as a text needs it, and reading more of it means reading its glyph file
//! again. A page of 20 names, each a text object of its own, would have the file read almost 20 times, and
//! VectorCraft stops an export that works too long. So the texts with a Lettering effect are gathered before
//! the document is read, and the first that names a font has it read for all that name it.

use std::collections::BTreeMap;
use std::rc::Rc;

use stitchcraft_core::budget::Meter;
use stitchcraft_core::{Budget, Diagnostic};
use stitchcraft_svg::font::Font;
use stitchcraft_svg::lettering::pictures::Choice;

use super::exhausted;
use crate::effect_name;
use crate::lettering::{FONT, Fonts, LETTERING};
use crate::values::text;
use crate::wire::Node;

/// The fonts of a host, with what the document writes in each.
pub(super) struct Written<'f> {
    fonts: &'f mut dyn Fonts,
    /// The lettered texts by the font they name, as they name it, one after another, until the font is asked for.
    /// The texts are kept whole and not as a set of characters, since a letter and the accent after it can name
    /// one glyph.
    texts: BTreeMap<String, String>,
}

impl<'f> Written<'f> {
    /// `fonts` for the lettered texts of `layers`. Each object costs a unit of `meter`, and so does each byte of
    /// a lettered text.
    pub(super) fn of(fonts: &'f mut dyn Fonts, layers: &[Node], meter: &mut Meter) -> Result<Self, Diagnostic> {
        let mut texts: BTreeMap<String, String> = BTreeMap::new();
        let mut nodes: Vec<&Node> = layers.iter().collect();
        while let Some(node) = nodes.pop() {
            meter.charge(1).map_err(|_| exhausted())?;
            let Some(kind) = &node.kind else { continue };
            nodes.extend(&kind.children);
            let mut effects = node.appearance.effects.iter().filter(|effect| effect.visible);
            let Some(effect) = effects.find(|effect| effect_name(&effect.id) == Some(LETTERING)) else { continue };
            let named = effect.params.get(FONT).and_then(text).unwrap_or_default();
            let written = texts.entry(named).or_default();
            for run in kind.runs.get().into_iter().flatten() {
                meter.charge(run.text.len() as u64).map_err(|_| exhausted())?;
                written.push_str(&run.text);
            }
            // The next text's first character belongs to no letter of this one.
            written.push('\n');
        }
        Ok(Written { fonts, texts })
    }
}

impl Fonts for Written<'_> {
    fn choices(&self) -> Vec<Choice> {
        self.fonts.choices()
    }

    fn names(&self) -> Vec<String> {
        self.fonts.names()
    }

    fn font(&mut self, name: &str, budget: &Budget) -> Option<Result<Rc<Font>, Diagnostic>> {
        self.fonts.font(name, budget)
    }

    fn font_for(&mut self, name: &str, text: &str, budget: &Budget) -> Option<Result<Rc<Font>, Diagnostic>> {
        // The first text that names the font asks for them all, and what the host then keeps serves the others.
        // The text itself is asked for too: a text marker's isn't among those gathered.
        match self.texts.remove(name) {
            Some(gathered) => self.fonts.font_for(name, &(gathered + text), budget),
            None => self.fonts.font_for(name, text, budget),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lettering::{BuiltIn, Folder};

    #[test]
    fn a_font_asked_for_whole_is_the_host_s_own_answer() {
        // The folder holds no font, which the host's reader says. A name it doesn't have is none.
        const FOLDERS: [Folder; 1] = [Folder { name: "bare", files: &[] }];
        let mut host = BuiltIn::new(&FOLDERS);
        let mut written = Written::of(&mut host, &[], &mut Budget::DEFAULT.meter()).unwrap();
        let unread = written.font("bare", &Budget::DEFAULT).unwrap().unwrap_err();
        assert_eq!(unread.code, stitchcraft_core::Code::FontUnreadable);
        assert!(written.font("other", &Budget::DEFAULT).is_none());
    }
}
