//! The machine and its hoop, as 2 menus of a dialog: the Design Settings filter's and the exporters' (`REQ-VC-041`).
//!
//! **Why 2 menus.** A profile is a machine with one hoop. VectorCraft lets a choice have 64 options, and the profiles are more. A person
//! looks for their machine by its name besides, and each machine has a few hoops of its own. VectorCraft can't make one menu's options
//! depend on another's, so the second lists the hoops of every machine. One the machine named hasn't is refused with
//! `SC-E0824`, which names those it has: a design planned for another hoop than the one asked for could hit the frame.
//!
//! **A hoop that isn't listed.** The Design Settings filter's second menu ends with [`OWN`], which shows 2 rows for the hoop's size. An exporter's
//! doesn't: a person tells the document once, and each export takes it from there.
//!
//! What a document keeps is the profile's id, which says a size of a person's own too (`REQ-PRF-006`).

use std::borrow::Cow;

use stitchcraft_core::{Code, Diagnostic, Fix, Mm, Size};
use stitchcraft_params::{Empty, Kind};
use stitchcraft_plan::MachineProfile;
use stitchcraft_plan::profiles::{BUILTIN, REFERENCE};

use crate::dialog::{self, own};
use crate::effect::RunError;
use crate::manifest::{Param, Schema};

/// The parameter that names the machine.
pub const MACHINE: &str = "machine";
/// The parameter that names its hoop.
pub const HOOP: &str = "hoop";
/// The [`HOOP`] when none is named: the document's own for the machine it keeps, and else the machine's largest.
pub const USUAL: &str = "usual";
/// The [`HOOP`] that is of a person's own size, in [`OWN_SIDES`].
pub const OWN: &str = "my own size";
/// The parameters that say the size of a hoop that is [`OWN`]: its width and its height, in millimetres.
pub const OWN_SIDES: [&str; 2] = ["hoop_width_mm", "hoop_height_mm"];
/// The [`MACHINE`] of an exporter that is the one the document keeps, which the Design Settings filter sets, or the reference
/// machine when it keeps none (`REQ-VC-013`).
pub const DOCUMENT: &str = "document";

/// What the machine is for, for the help of a dialog that names one.
const HELP: &str = "The machine the design is planned for: the design must fit its hoop, and its stitches its longest and shortest stitch.";
/// The page of the built-in machine profiles.
const PAGE: &str = "user/reference/profiles.html";

/// The rows of both menus: the machines, with [`DOCUMENT`] first and by default when an `exporter` asks, then the hoops. `besides`
/// ends the machine's help.
pub(crate) fn options(exporter: bool, besides: &str) -> [(&'static str, Param); 2] {
    let each = |part: fn(&MachineProfile) -> &'static str| {
        let mut names: Vec<&'static str> = Vec::new();
        for name in BUILTIN.iter().copied().map(part) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    };
    let machines = exporter.then_some(DOCUMENT).into_iter().chain(each(|profile| profile.machine_and_hoop().0)).collect();
    let default = if exporter { DOCUMENT } else { REFERENCE.machine_and_hoop().0 };
    let hoops = std::iter::once(USUAL).chain(each(listed_hoop)).chain((!exporter).then_some(OWN)).collect();
    let hoop = format!(
        "One of the machine's hoops, by its name. `{USUAL}` is {}the machine's largest. The menu lists the hoops of every machine.{}",
        if exporter { "the hoop the document keeps, or for a machine named here " } else { "" },
        if exporter { String::new() } else { format!(" For one that isn't listed, choose `{OWN}` and give its width and height.") }
    );
    [
        (MACHINE, own(Schema::Choice { options: machines, default }, "Machine", &format!("{HELP} {besides}"), PAGE)),
        (HOOP, own(Schema::Choice { options: hoops, default: USUAL }, "Hoop", &hoop, PAGE)),
    ]
}

/// The rows of a hoop that is [`OWN`], which a dialog shows only then. They start at the reference machine's.
pub(crate) fn own_sides() -> [(&'static str, Param); 2] {
    let [min, max] = MachineProfile::OWN_HOOP_MM;
    let [width, height] = OWN_SIDES;
    let row = |label: &'static str, side: Mm, across: &str| {
        let help = format!(
            "How far the machine can sew in your hoop {across}, as its manual says or its screen shows. That is less than the frame measures."
        );
        let mut param = own(Schema::Number { min, max, default: side.get() }, label, &help, PAGE);
        param.ui.unit = dialog::unit(Kind::Length { min, max, empty: Empty::Never });
        param.ui.visible_when = vec![(HOOP, vec![OWN.into()])];
        param
    };
    [(width, row("Hoop width", REFERENCE.hoop.width, "from side to side")), (height, row("Hoop height", REFERENCE.hoop.height, "from front to back"))]
}

/// The name of the hoop that the list gives `profile`.
fn listed_hoop(profile: &MachineProfile) -> &'static str {
    match profile.machine_and_hoop().1 {
        Cow::Borrowed(name) => name,
        // No listed profile has a hoop of a person's own.
        Cow::Owned(_) => USUAL,
    }
}

/// What a dialog's 2 menus say: a machine's name, or nothing for the document's, and a hoop's, or nothing for the usual one.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Asked<'a> {
    machine: Option<&'a str>,
    hoop: Option<&'a str>,
    /// The size of a hoop that is [`OWN`].
    own: Option<Size>,
}

impl<'a> Asked<'a> {
    /// What the menus say, [`RunError::BadInput`] for a name none of them offers, which VectorCraft refuses before.
    pub(crate) fn read(machine: Option<&'a str>, hoop: Option<&'a str>) -> Result<Asked<'a>, RunError> {
        let (machine, hoop) = (machine.filter(|name| *name != DOCUMENT), hoop.filter(|name| *name != USUAL));
        let known = |name: Option<&str>, part: fn(&MachineProfile) -> &'static str| {
            name.is_none_or(|name| BUILTIN.iter().any(|profile| part(profile) == name))
        };
        let offered = known(machine, |profile| profile.machine_and_hoop().0) && known(hoop, listed_hoop);
        if offered { Ok(Asked { machine, hoop, own: None }) } else { Err(RunError::BadInput) }
    }

    /// The machine named, with a hoop of a person's own `size`.
    pub(crate) fn with_own(self, size: Size) -> Asked<'a> {
        Asked { hoop: None, own: Some(size), ..self }
    }

    /// The profile asked for, of a document that keeps `kept`: `SC-E0824` for a hoop the machine hasn't.
    pub(crate) fn profile(self, kept: Option<MachineProfile>) -> Result<MachineProfile, Diagnostic> {
        let listed = self.listed(kept)?;
        Ok(self.own.and_then(|size| listed.with_hoop(size)).unwrap_or(listed))
    }

    /// The profile asked for but for a hoop of a person's own.
    fn listed(self, kept: Option<MachineProfile>) -> Result<MachineProfile, Diagnostic> {
        let kept = kept.unwrap_or(*REFERENCE);
        let machine = self.machine.unwrap_or(kept.machine_and_hoop().0);
        let its = || BUILTIN.iter().copied().copied().filter(|profile| profile.machine_and_hoop().0 == machine);
        let found = match (self.machine, self.hoop) {
            (None, None) => Some(kept),
            (_, Some(hoop)) => its().find(|profile| profile.machine_and_hoop().1 == hoop),
            (Some(_), None) => its().max_by(|a, b| area(a).total_cmp(&area(b))),
        };
        found.ok_or_else(|| {
            let hoops = its().map(|profile| listed_hoop(&profile)).collect::<Vec<_>>().join(", ");
            let message = format!("The {machine} has no {} hoop in StitchCraft's list.", self.hoop.unwrap_or(USUAL));
            Diagnostic::new(Code::VcHoopOfAnotherMachine, message).with_fix(Fix::Hint(format!("Choose one of its own: {hoops}.")))
        })
    }
}

/// How large the hoop of `profile` is.
fn area(profile: &MachineProfile) -> f64 {
    profile.hoop.width.get() * profile.hoop.height.get()
}

#[cfg(test)]
mod tests {
    use stitchcraft_plan::profiles::{BROTHER_PE800_4X4, BROTHER_PE800_SMALL};

    use super::*;

    fn picked(machine: &str, hoop: &str, kept: Option<MachineProfile>) -> Result<String, String> {
        let asked = Asked::read(Some(machine), Some(hoop)).unwrap();
        asked.profile(kept).map(|profile| profile.id().into_owned()).map_err(|refused| refused.to_string())
    }

    #[test]
    fn req_vc_041_every_profile_is_named_by_its_machine_and_hoop() {
        for profile in BUILTIN {
            let (machine, hoop) = profile.machine_and_hoop();
            assert_eq!(picked(machine, &hoop, None), Ok(profile.id().into_owned()));
            let largest = picked(machine, USUAL, Some(BROTHER_PE800_SMALL)).unwrap();
            let largest = stitchcraft_plan::profiles::find(&largest).unwrap();
            assert!(largest.machine_and_hoop().0 == machine && area(&largest) >= area(profile), "{} isn't the largest", largest.id());
        }
    }

    /// The largest is by area: a long, narrow hoop isn't larger than a squarer one for its length.
    #[test]
    fn req_vc_041_a_hoop_is_as_large_as_its_area() {
        assert!((area(REFERENCE) - 130.0 * 180.0).abs() < 1e-9);
    }

    #[test]
    fn req_vc_041_the_document_s_machine_keeps_its_hoop_unless_another_is_named() {
        assert_eq!(picked(DOCUMENT, USUAL, None), Ok(REFERENCE.id().into_owned()));
        assert_eq!(picked(DOCUMENT, USUAL, Some(BROTHER_PE800_SMALL)), Ok(BROTHER_PE800_SMALL.id().into_owned()));
        assert_eq!(picked(DOCUMENT, "4 × 4 in", Some(BROTHER_PE800_SMALL)), Ok(BROTHER_PE800_4X4.id().into_owned()));
        assert_eq!(Asked::default().profile(None), Ok(*REFERENCE));
    }

    #[test]
    fn req_vc_048_a_hoop_of_a_person_s_own_goes_with_the_machine_named() {
        let size = Size::new(Mm::from_tenths(1500), Mm::from_tenths(2400));
        let own = |machine: &str| Asked::read(Some(machine), Some(USUAL)).unwrap().with_own(size).profile(None).map(|profile| profile.id());
        assert_eq!(own("BERNINA B 590").as_deref(), Ok("bernina-b-590-midi-158@150x240"));
        assert_eq!(own("Brother PE800").as_deref(), Ok("brother-pe800-5x7@150x240"));
        // It takes the place of a listed hoop, which another machine might not have.
        let small = Asked::read(Some("BERNINA B 590"), Some("small")).unwrap().with_own(size).profile(None);
        assert_eq!(small.map(|profile| profile.id()).as_deref(), Ok("bernina-b-590-midi-158@150x240"));
        // An exporter takes it from the document, and its own menu has no such hoop.
        let kept = REFERENCE.with_hoop(size);
        assert_eq!(picked(DOCUMENT, USUAL, kept).as_deref(), Ok("brother-pe800-5x7@150x240"));
        assert_eq!(picked(DOCUMENT, "4 × 4 in", kept).as_deref(), Ok("brother-pe800-4x4"));
        assert_eq!(Asked::read(None, Some(OWN)).err(), Some(RunError::BadInput));
        let hoops = |exporter| match &options(exporter, "")[1].1.schema {
            Schema::Choice { options, .. } => options.last().copied(),
            _ => None,
        };
        assert_eq!((hoops(false), hoops(true) == Some(OWN)), (Some(OWN), false));
    }

    #[test]
    fn req_vc_041_vectorcraft_takes_both_menus() {
        for exporter in [false, true] {
            for (key, param) in options(exporter, "") {
                let Schema::Choice { options, default } = &param.schema else { panic!("{key} is no choice") };
                assert!(options.len() <= crate::manifest::limits::MAX_OPTIONS && options.contains(default), "{key}: {}", options.len());
            }
        }
    }

    #[test]
    fn diag_sc_e0824_a_hoop_of_another_machine_is_refused_with_the_machine_s_own() {
        let refused = picked("Brother SE700", "Midi", None).unwrap_err();
        assert!(refused.contains("SC-E0824") && refused.contains("The Brother SE700 has no Midi hoop"), "{refused}");
        let hint = Asked::read(Some("BERNINA B 590"), Some("5 × 7 in")).unwrap().profile(None).unwrap_err();
        assert!(hint.one_line().ends_with("Choose one of its own: Midi, Medium."), "{}", hint.one_line());
        for (machine, hoop) in [("Brother", USUAL), (DOCUMENT, "9 × 9 cm"), ("brother-pe800-5x7", USUAL)] {
            assert_eq!(Asked::read(Some(machine), Some(hoop)).err(), Some(RunError::BadInput), "{machine}, {hoop}");
        }
    }
}
