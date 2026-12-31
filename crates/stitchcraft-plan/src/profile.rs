//! Machine profiles: the facts about one machine and hoop that decide what a plan may contain.
//!
//! A profile says how big the hoop is, where the machine sews best, which file format it reads, and the
//! stitch lengths it handles. These are *machine facts*: a value changes only with a sew-out report that
//! justifies it (`docs/src/plan/machine-testing.md`), and each profile names its evidence. The built-in
//! profiles are data in [`crate::profiles`].
//!
//! **A hoop of a person's own.** Many hoops are sold that no list has. [`MachineProfile::with_hoop`] is a machine with one, and its id says the
//! size after the listed one's, as `brother-pe800-5x7@120x200` does (`REQ-PRF-006`). A profile is named by its id wherever one is kept or passed on:
//! in a document, a report, a bug report and an agent's call. So a size of its own needs no other place in any of them.

use std::borrow::Cow;

use stitchcraft_core::units::up_to_tenth;
use stitchcraft_core::{Code, Diagnostic, Edit, Fix, Mm, Rect, Size};

use crate::palette::{BROTHER_PEC, JANOME, Palette};

/// The machine-file formats StitchCraft writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FormatId {
    /// Brother PES, version 1 (`#PES0001`) with its PEC block.
    PesV1,
    /// Tajima DST.
    Dst,
    /// Janome JEF.
    Jef,
    /// Melco EXP, which BERNINA's home machines read too.
    Exp,
    /// Husqvarna Viking and PFAFF VP3.
    Vp3,
}

impl FormatId {
    /// Every format, in documentation order.
    pub const ALL: &'static [FormatId] = &[FormatId::PesV1, FormatId::Dst, FormatId::Jef, FormatId::Exp, FormatId::Vp3];

    /// The name people know it by.
    pub const fn name(self) -> &'static str {
        match self {
            FormatId::PesV1 => "PES v1",
            FormatId::Dst => "DST",
            FormatId::Jef => "JEF",
            FormatId::Exp => "EXP",
            FormatId::Vp3 => "VP3",
        }
    }

    /// The file extension, lower case and without a dot.
    pub const fn extension(self) -> &'static str {
        match self {
            FormatId::PesV1 => "pes",
            FormatId::Dst => "dst",
            FormatId::Jef => "jef",
            FormatId::Exp => "exp",
            FormatId::Vp3 => "vp3",
        }
    }

    /// The format a file extension stands for (any case, without a dot).
    pub fn from_extension(extension: &str) -> Option<FormatId> {
        FormatId::ALL.iter().copied().find(|f| f.extension().eq_ignore_ascii_case(extension))
    }

    /// The palette whose indices the format stores instead of colours, if any.
    pub const fn palette(self) -> Option<PaletteId> {
        match self {
            FormatId::PesV1 => Some(PaletteId::BrotherPec),
            FormatId::Dst | FormatId::Exp | FormatId::Vp3 => None,
            FormatId::Jef => Some(PaletteId::Janome),
        }
    }

    /// Whether a file says the colours of its threads: as places in a palette ([`FormatId::palette`]), or as they are.
    pub const fn stores_colors(self) -> bool {
        !matches!(self, FormatId::Dst | FormatId::Exp)
    }

    /// The most colour changes (stops included) the format can record. PES stores the number of colour
    /// entries minus one in a single byte (255); DST's header has a three-digit `CO:` field (999). JEF's count is 4
    /// bytes long, and no source says how many its machines take, so 99 it is, more than a person threads.
    pub const fn max_color_changes(self) -> usize {
        match self {
            FormatId::PesV1 => 255,
            // An EXP file counts nothing, so DST's number does for it.
            FormatId::Dst | FormatId::Exp => 999,
            // The number of threads is one byte.
            FormatId::Vp3 => 254,
            FormatId::Jef => 99,
        }
    }
}

/// How a machine trims thread between parts of a design.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrimSupport {
    /// The machine obeys the format's trim command (for PES, trim-flagged jumps).
    Command,
    /// The machine has no trim command but cuts jumps longer than this by itself.
    LongJumps(Mm),
    /// The machine cannot trim; the operator cuts jump threads.
    None,
}

/// The thread palettes formats map colours to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaletteId {
    /// The 64 Brother PEC colours.
    BrotherPec,
    /// The 78 Janome colours.
    Janome,
}

impl PaletteId {
    /// The palette's table.
    pub const fn palette(self) -> &'static Palette {
        match self {
            PaletteId::BrotherPec => &BROTHER_PEC,
            PaletteId::Janome => &JANOME,
        }
    }
}

/// The facts about one machine and hoop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MachineProfile {
    /// The id of the listed profile, such as `brother-pe800-5x7`. [`MachineProfile::id`] is what names this one.
    pub listed_id: &'static str,
    /// The listed profile's name, such as "Brother PE800 with its 5 × 7 in hoop". [`MachineProfile::name`] is this one's.
    pub listed_name: &'static str,
    /// Whether the hoop is a person's own ([`MachineProfile::with_hoop`]) and not the listed one.
    pub own_hoop: bool,
    /// Who makes the machine, such as "Brother": the words its name starts with.
    pub maker: &'static str,
    /// The sewing field of the hoop.
    pub hoop: Size,
    /// The area where the machine sews most accurately; larger designs get a warning.
    pub comfort: Option<Size>,
    /// The file format the machine reads, and a plan is written in unless another is asked for
    /// ([`MachineProfile::writing`]).
    pub format: FormatId,
    /// The longest stitch the machine sews cleanly.
    pub max_stitch: Mm,
    /// The shortest stitch the machine sews without thread breaks or nests (locks excepted).
    pub min_stitch: Mm,
    /// The most stitches a minute it embroiders at, as its maker says, for how long a design takes. `None` where the maker's pages don't say.
    pub speed: Option<u16>,
    /// How the machine trims.
    pub trims: TrimSupport,
    /// The palette the format maps thread colours to.
    pub palette: PaletteId,
    /// Where these values come from: sew-out reports, the owner's manual, or what still needs testing.
    pub evidence: &'static str,
}

impl MachineProfile {
    /// This machine, with its plans written in `format`: the colour changes and stops that format records
    /// are what a plan may have (REQ-PLAN-006). The machine's own limits stay its own.
    pub fn writing(&self, format: FormatId) -> MachineProfile {
        MachineProfile { format, ..*self }
    }

    /// The shortest and the longest side of a hoop of a person's own, in millimetres: shorter than the smallest hoop sold, and longer than a
    /// large sash frame.
    pub const OWN_HOOP_MM: [f64; 2] = [10.0, 1000.0];

    /// This machine with a hoop whose field is `hoop`, a person's own. `None` for a side outside [`MachineProfile::OWN_HOOP_MM`] (REQ-PRF-006).
    /// A comfort zone that the hoop doesn't hold is dropped.
    pub fn with_hoop(&self, hoop: Size) -> Option<MachineProfile> {
        let [least, most] = Self::OWN_HOOP_MM;
        let fits = [hoop.width, hoop.height].iter().all(|side| (least..=most).contains(&side.get()));
        let comfort = self.comfort.filter(|zone| hoop.holds(zone.width.get(), zone.height.get()));
        fits.then_some(MachineProfile { hoop, comfort, own_hoop: true, ..*self })
    }

    /// The stable id that names it on the command line, in a document and in a report, such as `brother-pe800-5x7`, or
    /// `brother-pe800-5x7@120x200` with a hoop of 120 × 200 mm. [`crate::profiles::find`] finds it by it.
    pub fn id(&self) -> Cow<'static, str> {
        if self.own_hoop {
            Cow::Owned(format!("{}@{}x{}", self.listed_id, self.hoop.width.get(), self.hoop.height.get()))
        } else {
            Cow::Borrowed(self.listed_id)
        }
    }

    /// Its name for people, such as "Brother PE800 with its 5 × 7 in hoop", which messages put after "the".
    pub fn name(&self) -> Cow<'static, str> {
        if self.own_hoop {
            let (machine, hoop) = self.machine_and_hoop();
            Cow::Owned(format!("{machine} with its {hoop} hoop"))
        } else {
            Cow::Borrowed(self.listed_name)
        }
    }

    /// The machine's name and its hoop's, as people say them: "Brother PE800" and "5 × 7 in" (REQ-PRF-005), or "120 × 200 mm" for a
    /// hoop of a person's own.
    pub fn machine_and_hoop(&self) -> (&'static str, Cow<'static, str>) {
        let (machine, hoop) = self.listed_name.split_once(" with its ").unwrap_or((self.listed_name, ""));
        (machine, if self.own_hoop { Cow::Owned(describe(self.hoop)) } else { Cow::Borrowed(hoop.trim_end_matches(" hoop")) })
    }

    /// The problems with this profile's values, empty when it is valid (REQ-PRF-001).
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let positive = |size: Size| size.width.get() > 0.0 && size.height.get() > 0.0;
        if !positive(self.hoop) {
            problems.push(format!("{}: the hoop must have a positive width and height", self.listed_id));
        }
        if let Some(comfort) = self.comfort
            && (!positive(comfort) || !self.hoop.holds(comfort.width.get(), comfort.height.get()))
        {
            problems.push(format!("{}: the comfort zone must be positive and inside the hoop", self.listed_id));
        }
        if !(self.min_stitch.get() > 0.0 && self.min_stitch.get() < self.max_stitch.get()) {
            problems.push(format!("{}: need 0 < min_stitch < max_stitch", self.listed_id));
        }
        if let TrimSupport::LongJumps(length) = self.trims
            && length.get() <= 0.0
        {
            problems.push(format!("{}: the trim jump length must be positive", self.listed_id));
        }
        let id_ok = !self.listed_id.is_empty()
            && self.listed_id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !self.listed_id.starts_with('-')
            && !self.listed_id.ends_with('-');
        if !id_ok {
            problems.push(format!("`{}`: ids are lower-case words and digits joined by hyphens", self.listed_id));
        }
        if self.listed_name.is_empty() || self.evidence.is_empty() {
            problems.push(format!("{}: name and evidence are required", self.listed_id));
        }
        problems
    }

    /// Whether a design with these bounds fits: `SC-E0701` when it does not fit the hoop, `SC-W0702`
    /// when it is larger than the comfort zone, `None` when it is fine. When turning the design 90
    /// degrees would fit, the diagnostic offers that as a fix (REQ-PRF-002). The design's size is given to
    /// the tenth of a millimetre above, so a design too large never reads as one that fits.
    pub fn check_fit(&self, bounds: Rect) -> Option<Diagnostic> {
        let (width, height) = (bounds.width(), bounds.height());
        let design = format!("The design is {:.1} × {:.1} mm", up_to_tenth(width), up_to_tenth(height));
        if !self.hoop.holds(width, height) {
            let message = format!("{design}, but the {} sews at most {}.", self.name(), describe(self.hoop));
            let fix = if self.hoop.rotated().holds(width, height) {
                Fix::Apply(Edit::RotateDesign90)
            } else {
                Fix::Hint("Scale the design down, or split it into parts sewn in separate hoopings.".to_string())
            };
            return Some(Diagnostic::new(Code::OutsideHoop, message).with_fix(fix));
        }
        let comfort = self.comfort?;
        if comfort.holds(width, height) {
            return None;
        }
        let message = format!("{design}, larger than the {} comfort zone of the {}.", describe(comfort), self.name());
        let fix = if comfort.rotated().holds(width, height) {
            Fix::Apply(Edit::RotateDesign90)
        } else {
            Fix::Hint("Use a firm stabilizer and hoop the fabric drum-tight, or scale the design down.".to_string())
        };
        Some(Diagnostic::new(Code::OutsideComfortZone, message).with_fix(fix))
    }
}

/// `130 × 180 mm`.
fn describe(size: Size) -> String {
    format!("{} × {} mm", size.width.get(), size.height.get())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_format_is_found_by_its_extension_and_named_as_people_know_it() {
        for format in FormatId::ALL.iter().copied() {
            let extension = format.extension();
            assert_eq!([extension, &extension.to_uppercase()].map(FormatId::from_extension), [Some(format); 2]);
            // "PES v1" is what a `.pes` file holds.
            assert!(format.name().to_lowercase().starts_with(extension), "{} for .{extension}", format.name());
        }
        assert_eq!(FormatId::from_extension("png"), None);
    }

    /// A file that names its threads by their place in a maker's list has that list, and one without colours has none.
    #[test]
    fn a_format_names_its_threads_in_its_maker_s_list() {
        let maker = |format: FormatId| format.palette().map(|palette| palette.palette().name);
        assert!(
            maker(FormatId::PesV1).is_some_and(|name| name.contains("Brother")) && maker(FormatId::Jef).is_some_and(|name| name.contains("Janome"))
        );
        assert_eq!([FormatId::Dst, FormatId::Exp, FormatId::Vp3].map(maker), [None; 3]);
        // VP3 has no list and says each colour itself.
        let says = FormatId::ALL.iter().filter(|format| format.stores_colors()).map(|format| format.extension()).collect::<Vec<_>>();
        assert_eq!(says, ["pes", "jef", "vp3"]);
    }
}
