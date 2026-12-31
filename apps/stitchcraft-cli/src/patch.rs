//! A border that makes a design a patch, from the command line: `--patch` of `stitch plan` and `stitch export` (roadmap step M17.9,
//! `REQ-CLI-074`, `REQ-CLI-075`).
//!
//! **Why one option.** The border is one thing with a few measures, and most people give none of them. So they follow the shape in one
//! text, `circle,width=5,thread=Black`, and an agent or the simple app has one word to add.
//!
//! **How large.** The size a person asks for is the patch's, so the design inside is drawn smaller by what the border takes
//! ([`crate::resize`]). A design fitted to the hoop fits it with its border.
//!
//! It travels with the settings of the rules under a key of its own, as `--turn` does ([`crate::resize`]), so that a bug-report bundle
//! records it and its replay sews the same.

use stitchcraft_core::{Budget, Code, Diagnostic, Mm, Point};
use stitchcraft_engine::design::{Design, DesignSettings, WORKING_LIMIT_MM};
use stitchcraft_engine::patch::{self, Patch, PatchShape};
use stitchcraft_plan::palette::Palette;
use stitchcraft_plan::{ColorBlock, MachineProfile, StitchKind, StitchPlan, Thread};

use crate::colours::{self, Colour};
use crate::join::joined;
use crate::rethread;

/// The key a patch's border has among the rules' settings, which is no rule's.
pub const PATCH: &str = "--patch";

/// `--patch` as a person gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    shape: PatchShape,
    width: Mm,
    gap: Mm,
    fabric: bool,
    thread: Option<Colour>,
    least: Option<[Mm; 2]>,
}

/// `--patch` read: a shape, then any of `width=MM`, `gap=MM`, `least=MM` or `least=MMxMM`, `thread=THREAD` and `fabric`, with commas between.
pub fn asked(text: &str) -> Result<Asked, String> {
    let mut words = text.split(',').map(str::trim);
    let named = words.next().unwrap_or_default();
    let shape = PatchShape::NAMED.iter().find(|(name, _)| name.eq_ignore_ascii_case(named)).map(|(_, shape)| *shape);
    let shape = shape.ok_or_else(|| format!("`{named}` isn't a patch's shape: give outline, circle or rectangle"))?;
    let (mut width, mut gap, mut fabric, mut thread) = (patch::WIDTH, patch::GAP, false, None);
    let mut least = None;
    let length = |key: &str, value: &str, [least, most]: [f64; 2]| {
        let mm = value.trim().parse::<f64>().ok().filter(|mm| (least..=most).contains(mm));
        mm.ok_or_else(|| format!("`{value}` isn't a {key} for a patch's border: give {least} to {most} mm"))
    };
    for word in words {
        match word.split_once('=').map_or((word, None), |(key, value)| (key.trim(), Some(value))) {
            ("fabric", None) => fabric = true,
            ("width", Some(value)) => width = length("width", value, patch::WIDTHS)?,
            ("gap", Some(value)) => gap = length("gap", value, patch::GAPS)?,
            ("least", Some(_)) if shape == PatchShape::Outline => {
                return Err("least is for a circle or a rectangle: an outline is as large as its design".to_string());
            }
            ("least", Some(value)) => {
                let (across, down) = value.split_once('x').unwrap_or((value, value));
                let side = |side: &str| length("least size", side, [0.0, WORKING_LIMIT_MM]).and_then(|mm| Mm::new(mm).map_err(|why| why.to_string()));
                least = Some([side(across)?, side(down)?]);
            }
            ("thread", Some(value)) => thread = Some(colours::colour(value)?),
            _ => return Err(format!("`{word}` isn't part of a patch: give width=MM, gap=MM, least=MM, thread=THREAD or fabric")),
        }
    }
    let mm = |value: f64| Mm::new(value).map_err(|why| why.to_string());
    Ok(Asked { shape, width: mm(width)?, gap: mm(gap)?, fabric, thread, least })
}

/// [`asked`] for the options of a command, which hold it apart: few plans have one.
pub fn option(text: &str) -> Result<Box<Asked>, String> {
    asked(text).map(Box::new)
}

/// `text` as it is, when [`asked`] reads it: for a command that gives it to another.
pub fn checked(text: &str) -> Result<String, String> {
    asked(text).map(|_| text.to_string())
}

impl Asked {
    /// Whether the patch can be larger than its design needs: an outline can't.
    pub fn takes_a_least(&self) -> bool {
        self.shape != PatchShape::Outline
    }

    /// The patch, on a machine with the threads of `palette`; or why its thread is none.
    pub fn on(&self, palette: &Palette) -> Result<Patch, String> {
        let thread = self.thread.as_ref().map(|thread| rethread::named(thread, PATCH, palette)).transpose()?;
        Ok(Patch { shape: self.shape, width: self.width, gap: self.gap, thread, fabric: self.fabric, least: self.least })
    }

    /// The setting that carries it, on a machine with the threads of `palette`; or why its thread is none.
    pub fn rule(&self, palette: &Palette) -> Result<(String, String), String> {
        let Patch { shape, width, gap, thread, fabric, least } = self.on(palette)?;
        let shape = PatchShape::NAMED.iter().find(|(_, each)| *each == shape).map_or("outline", |(name, _)| name);
        let fabric = if fabric { ",fabric" } else { "" };
        let least = least.map(|[across, down]| format!(",least={}x{}", across.get(), down.get())).unwrap_or_default();
        let thread = thread.map(|Thread { color, name }| format!(";{color}{}", name.map(|name| format!(" {name}")).unwrap_or_default()));
        Ok((PATCH.to_string(), format!("{shape},width={},gap={}{least}{fabric}{}", width.get(), gap.get(), thread.unwrap_or_default())))
    }
}

/// The patch that the settings `values`, the last of them, carry.
pub fn read(values: &[&str]) -> Result<Option<Patch>, Diagnostic> {
    let Some(value) = values.last() else { return Ok(None) };
    let unread = || Diagnostic::new(Code::InternalCheckFailed, format!("`{value}` isn't a patch."));
    let (border, thread) = value.split_once(';').map_or((*value, None), |(border, thread)| (border, Some(thread)));
    let Asked { shape, width, gap, fabric, least, .. } = asked(border).map_err(|_| unread())?;
    let thread = thread.map(|thread| rethread::carried(thread).ok_or_else(unread)).transpose()?;
    Ok(Some(Patch { shape, width, gap, thread, fabric, least }))
}

/// `plan`, a finished design, with the border of `patch` round it, on a machine that cuts as `profile` says: what `stitch convert` and `stitch join` make a
/// patch of. No stitch of the design changes.
pub fn round(plan: StitchPlan, patch: &Patch, profile: &MachineProfile) -> Result<StitchPlan, Diagnostic> {
    let made = patch::round_stitches(&plan, patch, &Budget::DEFAULT).map_err(|exhausted| exhausted.diagnostic(&Budget::DEFAULT, None))?;
    if made.is_empty() {
        return Ok(plan);
    }
    // The hoop is as wide as a machine file's coordinates go. The border is planned where the design lies, which needn't be the middle of the hoop: the whole is measured by whoever asked.
    let anywhere = Mm::new(WORKING_LIMIT_MM).unwrap_or(profile.hoop.width);
    let mut room = profile.clone();
    (room.hoop.width, room.hoop.height) = (anywhere, anywhere);
    let design = Design::new(made, DesignSettings { origin: Some(Point::ORIGIN), ..DesignSettings::default() })?;
    let outcome = stitchcraft_engine::plan(&design, &room, &Budget::DEFAULT);
    let refused = || Diagnostic::new(Code::InternalCheckFailed, "The border of the patch couldn't be planned.");
    let Some(border) = outcome.plan else {
        // An error is the least severity, and there is one where there is no plan.
        return Err(outcome.diagnostics.into_iter().min_by_key(Diagnostic::severity).unwrap_or_else(refused));
    };
    let (lines, border) = parted(border);
    let bordered = if lines.blocks.is_empty() { plan } else { joined(lines, plan, false, profile.trims) };
    Ok(joined(bordered, border, false, profile.trims))
}

/// `border` in 2: the lines for a fabric, up to the second stop, and the border. Without a stop it is all border.
fn parted(border: StitchPlan) -> (StitchPlan, StitchPlan) {
    let of = |blocks: Vec<ColorBlock>| StitchPlan { blocks, elements: Vec::new() };
    let mut lines = Vec::new();
    let mut rest = Vec::new();
    for block in border.blocks {
        let last = block.stitches.iter().rposition(|stitch| stitch.kind == StitchKind::Stop).map_or(0, |at| at + 1);
        let mut stitches = block.stitches;
        let after = stitches.split_off(last);
        for (part, stitches) in [(&mut lines, stitches), (&mut rest, after)] {
            if !stitches.is_empty() {
                part.push(ColorBlock { thread: block.thread.clone(), stitches });
            }
        }
    }
    (of(lines), of(rest))
}
