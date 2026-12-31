//! How large a design sews and which way round, from the command line (roadmap step M16.4): `--size` (`REQ-CLI-056`) and `--turn`
//! (`REQ-CLI-057`), and a text's `--fit` and `--turn` (`REQ-FONT-072`).
//!
//! **Why.** A drawing made on a screen has the size its program gave it, which is rarely that of a hoop. The simple app's people have
//! no other program to change it in, and a machine such as the PE800 can't turn a design to fit.
//!
//! **How.** A picture is traced at its size, by [`crate::trace`]. A drawing is read, then scaled as if it had been drawn so
//! ([`Design::scaled`]), and planned. The turn is Ink/Stitch's design setting `rotate_on_export`, given for this run.
//!
//! Both travel with the settings of the rules under keys of their own, as the marks of `--keep` do ([`crate::keep`]), so that a
//! bug-report bundle records them and its replay sews the same.

use stitchcraft_core::{Budget, Code, Diagnostic, Mm};
use stitchcraft_engine::design::{Design, Turn};
use stitchcraft_engine::patch;
use stitchcraft_plan::MachineProfile;

use crate::trace::HOOP_MARGIN;

/// The key a drawing's size has among the rules' settings, which is no rule's.
pub const SIZE: &str = "--size";
/// The key a turn has there.
pub const TURN: &str = "--turn";
/// The key a basting line has there (`REQ-CLI-083`).
pub const BASTE: &str = "--baste";
/// What `--size` takes for as large as the hoop holds.
const HOOP: &str = "hoop";

/// What `--size` asks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Size {
    /// The longer side, in millimetres.
    Longer(Mm),
    /// As large as the machine's hoop holds.
    Hoop,
}

impl Size {
    /// The size as `--size` takes it: a length of more than 0 millimetres, or `hoop`.
    pub fn read(text: &str) -> Result<Size, String> {
        if text.trim().eq_ignore_ascii_case(HOOP) {
            return Ok(Size::Hoop);
        }
        let mm = text.trim().parse::<f64>().ok().and_then(|value| Mm::new(value).ok()).filter(|mm| mm.get() > 0.0);
        mm.map(Size::Longer).ok_or_else(|| format!("`{text}` isn't a positive number of millimetres or `{HOOP}`"))
    }

    /// The longer side of a picture, which without a size is fitted into the hoop.
    pub fn of_a_picture(self) -> Option<Mm> {
        match self {
            Size::Longer(mm) => Some(mm),
            Size::Hoop => None,
        }
    }

    /// The setting that carries a drawing's size: the room it has to fit, across and down in millimetres, on `profile`'s machine.
    pub fn rule(self, profile: &MachineProfile) -> (String, String) {
        let [across, down] = match self {
            Size::Longer(mm) => [mm.get(); 2],
            Size::Hoop => room(profile),
        };
        (SIZE.to_string(), format!("{across}x{down}"))
    }
}

/// A turn as `--turn` takes it, in quarter turns: read into the setting that carries it.
pub fn turn(text: &str) -> Result<Turn, String> {
    let quarters = |degrees: &f64| [-90.0, 0.0, 90.0, 180.0, 270.0].contains(degrees);
    let turn = text.trim().parse::<f64>().ok().filter(quarters).and_then(Turn::new);
    turn.ok_or_else(|| format!("`{text}` isn't a turn: give 90 to the right, -90 to the left, 180, or 0 for none"))
}

/// The least and the greatest percent a finished machine file is sewn at. Its stitches are those it has, so a smaller design has them
/// nearer together and a larger one farther apart. Fills are planned about 0.4 mm apart, and at 10 % more or less they still cover
/// and don't pile up. It is what the makers of machine files advise too.
pub const FINISHED: [f64; 2] = [90.0, 110.0];

/// How large a finished file is sewn, as `stitch convert --scale` takes it, in percent.
pub fn percent(text: &str) -> Result<f64, String> {
    let [least, greatest] = FINISHED;
    let percent = text.trim().trim_end_matches('%').trim_end().parse::<f64>().ok().filter(|percent| (least..=greatest).contains(percent));
    percent.ok_or_else(|| format!("`{text}` isn't a size for a finished file: give {least} to {greatest} percent"))
}

/// The setting that carries `turn`.
pub fn turn_rule(turn: Turn) -> (String, String) {
    (TURN.to_string(), turn.degrees().to_string())
}

/// Whether `turn` lays a design on its side.
fn is_on_its_side(turn: Turn) -> bool {
    turn.degrees().rem_euclid(180.0) == 90.0
}

/// `profile` with its hoop turned back, in which a design that `turn` turns has to fit.
pub fn turned_back(profile: &MachineProfile, turn: Turn) -> MachineProfile {
    let mut profile = profile.clone();
    if is_on_its_side(turn) {
        (profile.hoop.width, profile.hoop.height) = (profile.hoop.height, profile.hoop.width);
    }
    profile
}

/// `design` as large and turned as the settings `sizes` and `turns`, the last of each, ask, with the border of a patch in that size. A design with nothing drawn in it has no
/// size, and stays as it is.
pub fn resized(design: Design, sizes: &[&str], turns: &[&str]) -> Result<Design, Diagnostic> {
    let unread = |text: &str| Diagnostic::new(Code::InternalCheckFailed, format!("`{text}` isn't a size or a turn."));
    let mut design = design;
    if let Some(text) = turns.last() {
        design.settings.rotate_on_export = turn(text).map_err(|_| unread(text))?;
    }
    if let Some(text) = sizes.last() {
        let side = |side: &str| side.parse::<f64>().ok().filter(|side| *side > 0.0 && side.is_finite());
        let (across, down) = text.split_once('x').and_then(|(across, down)| side(across).zip(side(down))).ok_or_else(|| unread(text))?;
        // The room is the hoop's, in which the design lies turned.
        let (across, down) = if is_on_its_side(design.settings.rotate_on_export) { (down, across) } else { (across, down) };
        // A side of no length fits at any size, and a design of one point has only such sides.
        let factor = match &design.patch {
            Some(patch) => {
                patch::factor(&design, patch, [across, down], &Budget::DEFAULT).map_err(|exhausted| exhausted.diagnostic(&Budget::DEFAULT, None))?
            }
            None => factor(&design, [across, down]),
        };
        if let Some(factor) = factor {
            design = design.scaled(factor)?;
        }
    }
    Ok(design)
}

/// How many times as large `design` fills a room `across` and `down`, in millimetres. None for a design of no size.
fn factor(design: &Design, [across, down]: [f64; 2]) -> Option<f64> {
    let factor = design.drawn().map(|drawn| (across / drawn.width()).min(down / drawn.height()));
    factor.filter(|factor| factor.is_finite())
}

/// How much smaller `design` has to be, less than 1, for the hoop of `profile` to hold it as `turn` turns it. None when it fits.
pub fn shrunk(design: &Design, profile: &MachineProfile, turn: Turn) -> Option<f64> {
    factor(design, room(&turned_back(profile, turn))).filter(|factor| *factor < 1.0)
}

/// The room in the hoop of `profile`, across and down in millimetres.
fn room(profile: &MachineProfile) -> [f64; 2] {
    [profile.hoop.width, profile.hoop.height].map(|side| side.get() - 2.0 * HOOP_MARGIN.get())
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;
    use stitchcraft_engine::design::Reading;
    use stitchcraft_plan::profiles::REFERENCE;

    use super::*;

    /// A bar 40 mm across and 10 mm down.
    fn bar() -> Design {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="60mm" height="60mm" viewBox="0 0 60 60"><rect x="5" y="5" width="40" height="10" fill="#c02020"/></svg>"##;
        stitchcraft_svg::read_with(svg.as_bytes(), &Budget::DEFAULT, Reading::default()).unwrap().design
    }

    fn sides(design: &Design) -> [f64; 2] {
        let drawn = design.drawn().unwrap();
        [drawn.width(), drawn.height()].map(|side| (side * 1e6).round() / 1e6)
    }

    #[test]
    fn req_cli_056_a_drawing_s_longer_side_is_the_size_asked_or_what_the_hoop_holds() {
        let as_asked = |size: &str| Size::read(size).unwrap().rule(REFERENCE).1;
        assert_eq!(sides(&resized(bar(), &[&as_asked("80")], &[]).unwrap()), [80.0, 20.0]);
        // The reference machine's hoop is 130 by 180 mm.
        assert_eq!(sides(&resized(bar(), &[&as_asked("hoop")], &[]).unwrap()), [129.0, 32.25]);
        assert_eq!(sides(&resized(bar(), &[&as_asked("Hoop")], &["90"]).unwrap()), [179.0, 44.75], "on its side");
        assert_eq!(sides(&resized(bar(), &[&as_asked("hoop")], &["180"]).unwrap()), [129.0, 32.25], "upside down");
        assert_eq!(sides(&resized(bar(), &["129x5"], &[]).unwrap()), [20.0, 5.0], "as large as the room is tall");
        assert_eq!(sides(&resized(bar(), &[], &[]).unwrap()), [40.0, 10.0]);
        for refused in ["0", "-5", "big", "inf", "NaN", ""] {
            assert!(Size::read(refused).is_err(), "{refused}");
        }
        // A bundle that was changed by hand may say anything.
        for unread in ["80", "0x80", "80x0", "infx80", "80xinf", "-1x80", "axb"] {
            let refused = resized(bar(), &[unread], &[]).unwrap_err();
            assert_eq!((refused.code, refused.message), (Code::InternalCheckFailed, format!("`{unread}` isn't a size or a turn.")));
        }
        let empty = Design::new(Vec::new(), bar().settings).unwrap();
        assert_eq!(resized(empty.clone(), &["80x80"], &[]).unwrap(), empty, "nothing to scale");
    }

    #[test]
    fn req_cli_072_a_finished_file_changes_its_size_by_a_tenth_and_no_more() {
        assert_eq!([percent("90"), percent(" 110 % "), percent("97.5%")].map(Result::ok), [Some(90.0), Some(110.0), Some(97.5)]);
        for refused in ["89.9", "110.1", "0", "-100", "NaN", "inf", "", "large"] {
            assert!(percent(refused).is_err(), "{refused}");
        }
    }

    #[test]
    fn req_font_072_a_design_is_shrunk_only_when_the_hoop_doesn_t_hold_it() {
        // Half a millimetre is left on each side, and the bar is 40 by 10 mm.
        let hoop = |across: i32, down: i32| {
            let mut profile = REFERENCE.clone();
            (profile.hoop.width, profile.hoop.height) = (Mm::from_tenths(across * 10), Mm::from_tenths(down * 10));
            profile
        };
        assert_eq!(shrunk(&bar(), &hoop(41, 11), Turn::NONE), None, "it fills the hoop");
        assert_eq!(shrunk(&bar(), &hoop(21, 11), Turn::NONE), Some(0.5));
        assert_eq!(shrunk(&bar(), &hoop(21, 41), Turn::RIGHT), None, "on its side");
    }

    #[test]
    fn req_cli_057_a_turn_is_the_design_s_setting_for_this_run() {
        for (asked, degrees) in [("90", 90.0), ("-90", -90.0), ("180", 180.0), ("270", 270.0)] {
            let (key, value) = turn_rule(turn(asked).unwrap());
            assert_eq!((key.as_str(), resized(bar(), &[], &[&value]).unwrap().settings.rotate_on_export.degrees()), (TURN, degrees));
        }
        let mut turned = bar();
        turned.settings.rotate_on_export = Turn::RIGHT;
        assert_eq!(resized(turned.clone(), &[], &[]).unwrap(), turned, "its own setting stays");
        assert_eq!(resized(turned, &[], &["0"]).unwrap(), bar(), "none");
        for refused in ["45", "right", "", "NaN", "360"] {
            assert!(turn(refused).is_err(), "{refused}");
        }
    }

    #[test]
    fn req_cli_057_a_picture_on_its_side_fits_the_hoop_turned_back() {
        let hoop = |degrees| {
            let hoop = turned_back(REFERENCE, Turn::new(degrees).unwrap()).hoop;
            [hoop.width.get(), hoop.height.get()]
        };
        assert_eq!([0.0, 90.0, 180.0, -90.0].map(hoop), [[130.0, 180.0], [180.0, 130.0], [130.0, 180.0], [180.0, 130.0]]);
    }
}
