//! A border that makes a design a patch, from the command line: `--patch` of `stitch plan` and `stitch export` (roadmap step M17.9,
//! `REQ-CLI-072`).
//!
//! **Why one option.** The border is one thing with a few measures, and most people give none of them. So they follow the shape in one
//! text, `circle,width=5,thread=Black`, and an agent or the simple app has one word to add.
//!
//! **How large.** The size a person asks for is the patch's, so the design inside is drawn smaller by what the border takes
//! ([`crate::resize`]). A design fitted to the hoop fits it with its border.
//!
//! It travels with the settings of the rules under a key of its own, as `--turn` does ([`crate::resize`]), so that a bug-report bundle
//! records it and its replay sews the same.

use stitchcraft_core::{Code, Diagnostic, Mm};
use stitchcraft_engine::patch::{Patch, PatchShape};
use stitchcraft_plan::Thread;
use stitchcraft_plan::palette::Palette;

use crate::colours::{self, Colour};
use crate::rethread;

/// The key a patch's border has among the rules' settings, which is no rule's.
pub const PATCH: &str = "--patch";
/// The shapes by their names.
const SHAPES: [(&str, PatchShape); 3] = [("outline", PatchShape::Outline), ("circle", PatchShape::Circle), ("rectangle", PatchShape::Rectangle)];
/// How wide a border is without `width`, in millimetres.
const WIDTH: f64 = 4.0;
/// How far outside the design it starts without `gap`, in millimetres.
const GAP: f64 = 1.5;
/// The widths a satin border may have, in millimetres.
const WIDTHS: [f64; 2] = [1.5, 7.0];
/// The most a gap may be, in millimetres.
const WIDEST_GAP: f64 = 50.0;

/// `--patch` as a person gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    patch: Patch,
    thread: Option<Colour>,
}

/// `--patch` read: a shape, then any of `width=MM`, `gap=MM`, `thread=THREAD` and `fabric`, with commas between.
pub fn asked(text: &str) -> Result<Asked, String> {
    let mut words = text.split(',').map(str::trim);
    let named = words.next().unwrap_or_default();
    let shape = SHAPES.iter().find(|(name, _)| name.eq_ignore_ascii_case(named)).map(|(_, shape)| *shape);
    let shape = shape.ok_or_else(|| format!("`{named}` isn't a patch's shape: give outline, circle or rectangle"))?;
    let mut patch = Patch { shape, width: Mm::ZERO, gap: Mm::ZERO, thread: None, fabric: false };
    let (mut width, mut gap, mut thread) = (WIDTH, GAP, None);
    let length = |key: &str, value: &str, [least, most]: [f64; 2]| {
        let mm = value.trim().parse::<f64>().ok().filter(|mm| (least..=most).contains(mm));
        mm.ok_or_else(|| format!("`{value}` isn't a {key} for a patch's border: give {least} to {most} mm"))
    };
    for word in words {
        match word.split_once('=').map_or((word, None), |(key, value)| (key.trim(), Some(value))) {
            ("fabric", None) => patch.fabric = true,
            ("width", Some(value)) => width = length("width", value, WIDTHS)?,
            ("gap", Some(value)) => gap = length("gap", value, [0.0, WIDEST_GAP])?,
            ("thread", Some(value)) => match colours::colour(value)? {
                Colour::Pixel { .. } => return Err(format!("`{value}` isn't a thread's name or a colour as #rrggbb")),
                named => thread = Some(named),
            },
            _ => return Err(format!("`{word}` isn't part of a patch: give width=MM, gap=MM, thread=THREAD or fabric")),
        }
    }
    let mm = |value: f64| Mm::new(value).map_err(|why| why.to_string());
    (patch.width, patch.gap) = (mm(width)?, mm(gap)?);
    Ok(Asked { patch, thread })
}

impl Asked {
    /// The setting that carries it, on a machine with the threads of `palette`; or why its thread is none.
    pub fn rule(&self, palette: &Palette) -> Result<(String, String), String> {
        let Patch { shape, width, gap, fabric, .. } = &self.patch;
        let shape = SHAPES.iter().find(|(_, each)| each == shape).map_or("outline", |(name, _)| name);
        let thread = self.thread.as_ref().map(|thread| rethread::named(thread, PATCH, palette)).transpose()?;
        let fabric = if *fabric { ",fabric" } else { "" };
        let thread = thread.map(|Thread { color, name }| format!(";{color}{}", name.map(|name| format!(" {name}")).unwrap_or_default()));
        Ok((PATCH.to_string(), format!("{shape},width={},gap={}{fabric}{}", width.get(), gap.get(), thread.unwrap_or_default())))
    }
}

/// The patch that the settings `values`, the last of them, carry.
pub fn read(values: &[&str]) -> Result<Option<Patch>, Diagnostic> {
    let Some(value) = values.last() else { return Ok(None) };
    let unread = || Diagnostic::new(Code::InternalCheckFailed, format!("`{value}` isn't a patch."));
    let (border, thread) = value.split_once(';').map_or((*value, None), |(border, thread)| (border, Some(thread)));
    let Asked { patch, .. } = asked(border).map_err(|_| unread())?;
    let thread = thread.map(|thread| rethread::carried(thread).ok_or_else(unread)).transpose()?;
    Ok(Some(Patch { thread, ..patch }))
}
