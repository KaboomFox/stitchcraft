//! The built-in machine profiles. The reference machine's are in `brother.rs`, and those of the machines that
//! haven't sewn for the project in `makers.rs`, a line for each. `BUILTIN` lists them all, and the
//! profile reference page and `stitch profiles` are generated from that list.

mod brother;
mod makers;

pub use brother::{BROTHER_PE800_4X4, BROTHER_PE800_5X7, BROTHER_PE800_SMALL};

use stitchcraft_core::{Mm, Size};

use crate::profile::MachineProfile;

/// The reference machine's profile: the machine the checkpoints run on, which test sheets fit and the
/// command line plans for unless told otherwise.
pub static REFERENCE: &MachineProfile = &BROTHER_PE800_5X7;

/// Every built-in profile, in documentation order: the reference first.
pub static BUILTIN: &[&MachineProfile] = &ALL;

/// How many profiles the reference machine has, one for each of its hoops.
const REFERENCE_HOOPS: usize = 3;

/// [`BUILTIN`]: the reference machine's, and then the other makers' machines.
static ALL: [&MachineProfile; REFERENCE_HOOPS + makers::MAKERS.len()] = {
    let mut all = [&BROTHER_PE800_5X7; REFERENCE_HOOPS + makers::MAKERS.len()];
    all[1] = &BROTHER_PE800_4X4;
    all[2] = &BROTHER_PE800_SMALL;
    let mut at = 0;
    while at < makers::MAKERS.len() {
        all[REFERENCE_HOOPS + at] = &makers::MAKERS[at];
        at += 1;
    }
    all
};

/// The profile that `id` names: a built-in one, or one with a hoop of a person's own, whose id has `@` and the hoop's width and
/// height in millimetres after it, as `brother-pe800-5x7@120x200` (`REQ-PRF-006`). Lengths are to the tenth of a millimetre.
pub fn find(id: &str) -> Option<MachineProfile> {
    let listed = |id: &str| BUILTIN.iter().copied().copied().find(|profile| profile.listed_id == id);
    let Some((id, size)) = id.split_once('@') else { return listed(id) };
    let (width, height) = size.split_once('x')?;
    let side = |text: &str| Mm::new((text.parse::<f64>().ok()? * 10.0).round() / 10.0).ok();
    listed(id)?.with_hoop(Size::new(side(width)?, side(height)?))
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::{Point, Rect};

    use super::*;
    use crate::profile::FormatId;
    use stitchcraft_core::{Code, Edit, Fix};

    fn bounds(width: f64, height: f64) -> Rect {
        Rect::around([Point::new(-width / 2.0, -height / 2.0).unwrap(), Point::new(width / 2.0, height / 2.0).unwrap()]).unwrap()
    }

    #[test]
    fn req_prf_001_builtin_profiles_are_valid_and_unique() {
        let mut ids = std::collections::BTreeSet::new();
        for profile in BUILTIN {
            assert_eq!(profile.problems(), Vec::<String>::new());
            assert!(ids.insert(profile.id()), "duplicate profile id {}", profile.id());
            assert_eq!(find(&profile.id()).map(|p| p.id()), Some(profile.id()));
        }
        assert!(find("nope").is_none());
    }

    #[test]
    fn the_pe800_profiles_record_its_hoops() {
        let field = |id: &str| find(id).map(|p| (p.hoop.width.get(), p.hoop.height.get(), p.comfort, p.format));
        assert_eq!(field("brother-pe800-5x7"), Some((130.0, 180.0, None, FormatId::PesV1)));
        assert_eq!(field("brother-pe800-4x4"), Some((100.0, 100.0, None, FormatId::PesV1)));
        assert_eq!(field("brother-pe800-small"), Some((20.0, 60.0, None, FormatId::PesV1)));
        assert_eq!(REFERENCE.id(), "brother-pe800-5x7");
        // Each names its hoop, and its evidence gives the hoop's field.
        for (p, (hoop, field)) in BUILTIN.iter().zip([("5 × 7 in", "130 × 180 mm"), ("4 × 4 in", "100 × 100 mm"), ("small", "2 × 6 cm")]) {
            assert_eq!(p.name(), format!("Brother PE800 with its {hoop} hoop"));
            assert!(p.evidence.contains(&format!("Field: the {hoop} hoop Brother makes")) && p.evidence.contains(field), "{}", p.evidence);
        }
        // The hoops differ, and nothing else.
        for p in [&BROTHER_PE800_4X4, &BROTHER_PE800_SMALL] {
            assert_eq!(
                MachineProfile {
                    listed_id: REFERENCE.listed_id,
                    listed_name: REFERENCE.listed_name,
                    hoop: REFERENCE.hoop,
                    evidence: REFERENCE.evidence,
                    ..(*p)
                },
                *REFERENCE
            );
        }
    }

    #[test]
    fn req_prf_005_other_machines_name_their_source_and_differ_in_the_hoop_alone() {
        let machine = |profile: &MachineProfile| profile.name().split_once(" with its ").map(|(machine, _)| machine.to_string()).unwrap();
        for profile in makers::MAKERS {
            let evidence = profile.evidence;
            assert!(
                evidence.starts_with("Not sewn yet. Hoop: https://") && evidence.contains(" (2026-") && profile.name().ends_with(" hoop"),
                "{evidence}"
            );
            let cuts = matches!(profile.trims, crate::profile::TrimSupport::LongJumps(_));
            assert!(
                cuts != (evidence.contains("doesn't say that it cuts") || evidence.contains("so it is taken not to"))
                    && (cuts || profile.trims == REFERENCE.trims),
                "{}",
                profile.id()
            );
            assert!(profile.name().starts_with(&format!("{} ", profile.maker)), "{} isn't made by {}", profile.name(), profile.maker);
            // One whose own file StitchCraft can't write says who says that it reads the one it is given.
            let own = ["Brother", "Baby Lock"].contains(&profile.maker);
            assert!(profile.format.palette().is_none_or(|palette| palette == profile.palette), "{}", profile.id());
            assert!(own != evidence.contains(&format!(" Reads {}: ", profile.format.extension().to_uppercase())), "{evidence}");
            let slug = machine(profile).to_lowercase().replace(' ', "-");
            assert!(profile.id().starts_with(&format!("{slug}-")), "{} isn't {slug}", profile.id());
            for other in makers::MAKERS.iter().filter(|other| machine(other) == machine(profile)) {
                assert_eq!(MachineProfile { listed_id: other.listed_id, listed_name: other.listed_name, hoop: other.hoop, ..*profile }, *other);
                assert!(other.id() == profile.id() || other.hoop != profile.hoop, "{} is there twice", profile.id());
            }
        }
        // What the makers' pages say, by the machines people have most.
        let field = |id: &str| find(id).map(|p| (p.hoop.width.get(), p.hoop.height.get(), p.trims == REFERENCE.trims));
        assert_eq!(field("brother-se700-4x4"), Some((100.0, 100.0, true)));
        assert_eq!(field("brother-pe900-5x7"), Some((130.0, 180.0, false)));
        assert_eq!(field("brother-luminaire-xp3-10x16"), Some((272.0, 408.0, false)));
        assert_eq!(field("baby-lock-flare-6x10"), Some((160.0, 260.0, true)));
        assert_eq!(field("janome-memory-craft-550e-re20b"), Some((140.0, 200.0, true)));
        assert_eq!((field("bernina-b-590-midi-158"), field("bernina-b-790-midi")), (Some((158.0, 265.0, true)), Some((165.0, 265.0, true))));
        assert_eq!(find("janome-memory-craft-550e-re20b").map(|p| p.format), Some(FormatId::Dst));
        assert_eq!(find("janome-memory-craft-500e-sq20b").map(|p| (p.format, p.palette)), Some((FormatId::Jef, crate::PaletteId::Janome)));
        assert_eq!(find("bernina-b-790-midi").map(|p| p.name()).as_deref(), Some("BERNINA B 790 with its Midi hoop"));
    }

    #[test]
    fn req_prf_006_a_machine_takes_a_hoop_of_a_person_s_own() {
        let own = find("brother-pe800-5x7@120.5x200").unwrap();
        assert_eq!((own.hoop.width.get(), own.hoop.height.get()), (120.5, 200.0));
        assert_eq!((own.id().as_ref(), own.name().as_ref()), ("brother-pe800-5x7@120.5x200", "Brother PE800 with its 120.5 × 200 mm hoop"));
        assert_eq!(own.problems(), Vec::<String>::new());
        // All but the hoop is the listed machine's, and the design's size is held against the person's.
        assert_eq!(MachineProfile { hoop: REFERENCE.hoop, own_hoop: false, ..own }, *REFERENCE);
        assert!(own.check_fit(bounds(118.0, 195.0)).is_none() && REFERENCE.check_fit(bounds(118.0, 195.0)).is_some());
        let refused = own.check_fit(bounds(122.0, 100.0)).map(|said| said.message).unwrap_or_default();
        assert!(refused.contains("the Brother PE800 with its 120.5 × 200 mm hoop sews at most 120.5 × 200 mm"), "{refused}");
        // The id is the one it is found by, whatever way the numbers were written.
        assert_eq!(find("brother-pe800-5x7@0120.52x200.0"), Some(own));
        // A second size takes the first one's place.
        let [least, most] = MachineProfile::OWN_HOOP_MM.map(|side| Mm::new(side).unwrap());
        assert_eq!(own.with_hoop(Size::new(least, most)).and_then(|own| find(&own.id())), REFERENCE.with_hoop(Size::new(least, most)));
    }

    #[test]
    fn req_prf_006_a_hoop_that_no_machine_has_is_none() {
        for size in ["", "120", "120x", "x200", "120x200x2", "9.9x200", "120x1000.1", "-120x200", "NaNx200", "infx200", "120 x 200", "120,5x200"] {
            assert!(find(&format!("brother-pe800-5x7@{size}")).is_none(), "{size}");
        }
        assert!(find("nope@120x200").is_none() && find("@120x200").is_none());
        // A comfort zone stays while the hoop holds it.
        let square = |side: i32| Size::new(Mm::from_tenths(side * 10), Mm::from_tenths(side * 10));
        let zoned = MachineProfile { comfort: Some(square(100)), ..*REFERENCE };
        let comfort = |side| zoned.with_hoop(square(side)).map(|own| own.comfort.is_some());
        assert_eq!((comfort(100), comfort(99)), (Some(true), Some(false)));
    }

    #[test]
    fn req_prf_001_invalid_profiles_are_reported() {
        let mut p = BROTHER_PE800_5X7;
        p.min_stitch = p.max_stitch;
        p.listed_id = "Brother PE800";
        p.comfort = Some(stitchcraft_core::Size::new(stitchcraft_core::Mm::from_tenths(2500), p.hoop.height));
        assert_eq!(p.problems().len(), 3);
        // Each of these is a problem by itself.
        let alone = |change: fn(&mut MachineProfile)| {
            let mut p = BROTHER_PE800_5X7;
            change(&mut p);
            p.problems().len()
        };
        assert_eq!((alone(|p| p.min_stitch = Mm::ZERO), alone(|p| p.evidence = ""), alone(|p| p.listed_name = "")), (1, 1, 1));
    }

    #[test]
    fn req_prf_002_designs_are_checked_against_hoop_and_comfort_zone() {
        // A comfort zone of 100 × 100 mm inside the 5 × 7 in hoop: no built-in profile has one.
        let mut p = BROTHER_PE800_5X7;
        p.comfort = Some(stitchcraft_core::Size::new(stitchcraft_core::Mm::from_tenths(1000), stitchcraft_core::Mm::from_tenths(1000)));
        assert_eq!(p.check_fit(bounds(100.0, 100.0)), None, "the comfort zone itself is fine");
        let warning = p.check_fit(bounds(120.0, 100.0)).unwrap();
        assert_eq!(warning.code, Code::OutsideComfortZone);
        assert_eq!(
            warning.message,
            "The design is 120.0 × 100.0 mm, larger than the 100 × 100 mm comfort zone of the Brother PE800 with its 5 × 7 in hoop."
        );
        assert!(matches!(warning.fix, Some(Fix::Hint(_))), "turning does not help a square comfort zone");
        let error = p.check_fit(bounds(131.0, 181.0)).unwrap();
        assert_eq!(error.code, Code::OutsideHoop);
        assert_eq!(error.message, "The design is 131.0 × 181.0 mm, but the Brother PE800 with its 5 × 7 in hoop sews at most 130 × 180 mm.");
        assert!(matches!(error.fix, Some(Fix::Hint(_))));
    }

    #[test]
    fn req_prf_002_rotation_is_offered_when_it_fits() {
        let p = &BROTHER_PE800_5X7;
        let error = p.check_fit(bounds(170.0, 120.0)).unwrap();
        assert_eq!(error.code, Code::OutsideHoop);
        assert_eq!(error.fix, Some(Fix::Apply(Edit::RotateDesign90)));
        assert_eq!(p.check_fit(bounds(120.0, 170.0)), None);
        assert_eq!(p.check_fit(bounds(130.0, 180.0)), None, "the field itself is fine");
    }

    #[test]
    fn req_prf_002_a_design_too_large_never_reads_as_one_that_fits() {
        // 130.04 mm wide, in a hoop 130 mm wide: shown to the tenth above, not rounded down to the limit.
        let p = &BROTHER_PE800_5X7;
        let error = p.check_fit(bounds(130.04, 100.0)).unwrap();
        assert_eq!(error.message, "The design is 130.1 × 100.0 mm, but the Brother PE800 with its 5 × 7 in hoop sews at most 130 × 180 mm.");
        let mut zoned = *p;
        zoned.comfort = Some(stitchcraft_core::Size::new(stitchcraft_core::Mm::from_tenths(1000), stitchcraft_core::Mm::from_tenths(1000)));
        let warning = zoned.check_fit(bounds(100.01, 99.96)).unwrap();
        assert!(warning.message.starts_with("The design is 100.1 × 100.0 mm, larger than"), "{}", warning.message);
        // A rounding error above a tenth is that tenth, and a design of no height is 0 high.
        let error = p.check_fit(bounds(130.5, 100.0 + 1e-12)).unwrap();
        assert!(error.message.starts_with("The design is 130.5 × 100.0 mm"), "{}", error.message);
        let error = p.check_fit(bounds(200.0, 0.0)).unwrap();
        assert!(error.message.starts_with("The design is 200.0 × 0.0 mm"), "{}", error.message);
    }
}
