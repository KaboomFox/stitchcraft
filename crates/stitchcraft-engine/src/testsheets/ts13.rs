//! TS-13 — pictures digitized automatically (M13), for MC-8: the test pictures (`pictures`), each drawn
//! twice, digitized automatically in the top half and in paint order in the bottom half, as the shapes
//! without settings that `stitch plan` sews without `--auto`. Sewn side by side on one piece of fabric, the
//! halves show what digitizing changes, picture by picture.
//!
//! - **TS-13A**, neighbours and sewing order (M13.2, M13.3): a badge traced abutting and one traced stacked,
//!   specks round a disc, a row of badges drawn badge by badge, and a shape that runs on beside another
//!   without touching it.
//! - **TS-13B**, letters and lines traced as areas (M13.4, M13.5): the word MATCH in block letters 15, 10,
//!   6 and 4 mm tall, and a window of 3 coloured areas between lines 0.3, 0.6 and 0.9 mm wide, each with a
//!   junction.
//! - **TS-13C**, lines and shapes in parts (M13.1, M13.6): a cartoon face drawn with lines 1, 2 and 4 mm
//!   wide, with round caps, small rings and hairpins, and a star and a balloon on its string, broad in places
//!   and narrow in others.
//! - **TS-13D** and **TS-13E**, pictures traced in layers (M13.12): an emblem on TS-13D and a button on
//!   TS-13E, each traced abutting and traced stacked, as VectorCraft's Image Trace traces them by either
//!   method. They were one sheet until M13.31: VectorCraft ends an export after a count of instructions, and
//!   the 4 pictures together took 99.7 % of it (`docs/src/design/compatibility-gate.md`).
//!
//! The half in paint order is drawn first, and its last shape stops the machine: nothing moves across a
//! stop, so the digitized half sews after it in the order automatic digitizing chooses for it alone, and
//! the time, thread changes, jumps and trims of each half can be read on the machine. Drawn as a design
//! (`designed`), the sheet sews as `stitch plan` sews a design, and says exactly what the engine says of
//! its pictures: which shapes it digitized, what it did with the specks and the stacked badge, and so on.

use stitchcraft_core::Code::{
    self, AutoBase, AutoDigitized, AutoLayers, AutoOrder, AutoSatinFilled, AutoSpeck, AutoStops, AutoStyle, AutoThick, AutoThinned, AutoUnder,
    FillPartsApart, LockStitchLengthened, StitchesMerged,
};

use super::designed::Drawing;
use super::pictures::{self, Picture, Trace};
use super::sketch::SheetError;
use crate::generators::tatami::FILL_UNDERLAY;

/// What the engine says of TS-13A, in order: how many shapes it digitized; the stacked badge's blue square,
/// which sews what shows of it, and the badges' red discs, digitized whole under the shapes in their holes;
/// each speck round the disc, 6 merged into it and 1 left out; the order; the areas that reach under others
/// and the red discs cut away under the shapes on them; the base layer; the specks in paint order, sewn in parts; and the
/// needle points left out where rows end close together; the thread a last pass took where a spot sewed above
/// the cap (`SC-I1119`); and where the design sews thick (`SC-W0913`), and last the stops before the digitized half's longest jump threads
/// (`SC-I0931`, `REQ-AUTO-231`), as of each sheet.
pub(super) const NEIGHBOURS_SAY: [Code; 17] = [
    AutoDigitized,
    AutoLayers,
    AutoSpeck,
    AutoSpeck,
    AutoSpeck,
    AutoSpeck,
    AutoSpeck,
    AutoSpeck,
    AutoSpeck,
    AutoOrder,
    AutoUnder,
    AutoBase,
    FillPartsApart,
    StitchesMerged,
    AutoThinned,
    AutoThick,
    AutoStops,
];

/// What the engine says of TS-13B, in order: how many shapes it digitized, the order, the areas that reach
/// under others, the base layer, a lock stitch sewn along the last stitch, the needle points left out, and
/// what the last pass took. Its letters sew as strokes (`REQ-AUTO-087`), and no stitch of the M leans where
/// its strokes meet, as 6 did until M13.37. No place of 1 mm² sews 4 fills, the warning's limit since M13.46
/// (`REQ-AUTO-113`). With each thread threaded once (M13.63) a letter's column sews into its end from the
/// other side, and its end lock, inside the column since M13.62, would sew a stitch of 0.14 mm: it is sewn
/// along the last stitch, and said.
pub(super) const LETTERS_SAY: [Code; 8] =
    [AutoDigitized, AutoOrder, AutoUnder, AutoBase, LockStitchLengthened, StitchesMerged, AutoThinned, AutoStops];

/// What the engine says of TS-13C, in order: how many shapes it digitized, the pupils and hairs that no
/// satin column can follow, filled; the face, digitized whole under the eyes in its holes; the order; the
/// areas that reach under others; the base layer; that the `logo` style would sew the star's points as
/// columns, which stay in its fill (`REQ-AUTO-175`); the eyes, sewn in parts in both halves; the needle points
/// left out; what the last pass took; and that 18 needle points fall on 1 mm², where 2 of the hairs lie beside each other,
/// their rows' ends and their outlines on one line. No place of 1 mm² sews 4 fills, the warning's limit (`REQ-AUTO-113`).
pub(super) const LINES_AND_PARTS_SAY: [Code; 17] = [
    AutoDigitized,
    AutoSatinFilled,
    AutoSatinFilled,
    AutoSatinFilled,
    AutoSatinFilled,
    AutoSatinFilled,
    AutoLayers,
    AutoOrder,
    AutoUnder,
    AutoBase,
    AutoStyle,
    FillPartsApart,
    FillPartsApart,
    StitchesMerged,
    AutoThinned,
    AutoThick,
    AutoStops,
];

/// What the engine says of TS-13D, in order: how many shapes it digitized; the areas that sew only what
/// shows of them and those digitized whole under their details; the order; the areas that reach under
/// others and those cut away under their details; the base layer; and where the design sews thick. The
/// white round each emblem, a square ring along which no satin column could be drawn, was filled until
/// M13.37, and an outline then started at its fill's last stitch, which left needle points out
/// (`REQ-AUTO-051`): drawn in straight strokes, it sews a column along each (`REQ-AUTO-087`). The white disc
/// round the abutting emblem's star, whose width swells and tapers between the star's points, is filled whole
/// under the star since M13.59 (`REQ-AUTO-174`), and its outline starting at its fill's last stitch leaves
/// needle points out again.
pub(super) const LAYERS_SAY: [Code; 9] =
    [AutoDigitized, AutoLayers, AutoOrder, AutoUnder, AutoBase, StitchesMerged, AutoThinned, AutoThick, AutoStops];

/// What the engine says of TS-13E, in order: as of TS-13D, and the needle points left out where an outline
/// starts at its fill's last stitch. A button's rim is a ring a column follows.
pub(super) const BUTTONS_SAY: [Code; 9] =
    [AutoDigitized, AutoLayers, AutoOrder, AutoUnder, AutoBase, StitchesMerged, AutoThinned, AutoThick, AutoStops];

/// The check of every TS-13 sheet that asks where a jump thread is sewn down: the reference machine cuts
/// none (MC-1), and the sheets sew their pictures as the engine plans any design.
pub(super) const JUMP_THREADS: &str = "The machine cuts the thread at thread changes and at stops, the one between the halves and up to 3 before the digitized half's longest jumps, but at no jump, and the pictures sew as any design does: a shape sewn after a jump may sew its thread down. Snip the jump threads at each stop and after sewing. Where is one sewn down, and does it show?";

/// A sheet's pictures, each where it lies in the half whose top is at the y given (mm).
type Pictures = fn(f64) -> Result<Vec<Picture>, SheetError>;

/// Draws TS-13A: neighbours and sewing order.
pub(super) fn neighbours() -> Result<Drawing, SheetError> {
    halves("ts13a", 90.0, |top| {
        Ok(vec![
            pictures::badge((20.0, top + 20.0), 0.8, Trace::Abutting)?,
            pictures::badge((66.0, top + 20.0), 0.8, Trace::Stacked)?,
            pictures::specks((110.0, top + 20.0))?,
            pictures::badges((45.0, top + 63.0), 0.6, Trace::Abutting)?,
            pictures::parted((98.0, top + 51.0))?,
        ])
    })
}

/// Draws TS-13B: letters and lines traced as areas.
pub(super) fn letters() -> Result<Drawing, SheetError> {
    halves("ts13b", 80.0, |top| {
        Ok(vec![
            pictures::word((0.0, top), 15.0)?,
            pictures::word((0.0, top + 21.0), 10.0)?,
            pictures::word((0.0, top + 37.0), 6.0)?,
            pictures::word((0.0, top + 49.0), 4.0)?,
            pictures::window((80.0, top), 0.3)?,
            pictures::window((80.0, top + 24.0), 0.6)?,
            pictures::window((80.0, top + 48.0), 0.9)?,
        ])
    })
}

/// Draws TS-13C: lines, and shapes in parts. The eyes of the half as drawn sew no underlay: on the face and its underlay,
/// under the line round them, they sewed 4.1 fills, more than a spot may (`REQ-AUTO-113`).
pub(super) fn lines_and_parts() -> Result<Drawing, SheetError> {
    let drawn = halves("ts13c", 60.0, |top| {
        Ok(vec![pictures::face((24.0, top + 26.0))?, pictures::star((70.0, top + 24.0), 16.0)?, pictures::balloon((104.0, top + 11.0))?])
    });
    drawn.map(|mut d| {
        d.set(EYES, FILL_UNDERLAY, "false");
        d
    })
}

/// The eyes of TS-13C's half as drawn.
const EYES: &str = "ts13c:drawn:face:eyes";

/// Draws TS-13D: an emblem traced in layers, by either method. The emblems lie 5 mm apart, 1 mm more than
/// while the buttons lay beside them: 88 mm wide, the sheet's file for Ink/Stitch read back with a
/// coordinate one unit in the last place off (`stitchcraft_testkit::inkstitch`), and 89 mm wide it reads
/// back exactly.
pub(super) fn layers() -> Result<Drawing, SheetError> {
    halves("ts13d", 58.0, |top| {
        Ok(vec![pictures::emblem((21.0, top + 21.0), 0.7, Trace::Abutting)?, pictures::emblem((68.0, top + 21.0), 0.7, Trace::Stacked)?])
    })
}

/// Draws TS-13E: a button traced in layers, by either method.
pub(super) fn buttons() -> Result<Drawing, SheetError> {
    halves("ts13e", 58.0, |top| {
        Ok(vec![pictures::button((12.0, top + 11.6), 0.8, Trace::Abutting)?, pictures::button((12.0, top + 38.4), 0.8, Trace::Stacked)?])
    })
}

/// The sheet `sheet` of `pictures`: drawn as they are, in paint order, `below` mm below the top, and stopped
/// after; then digitized automatically at the top.
fn halves(sheet: &'static str, below: f64, pictures: Pictures) -> Result<Drawing, SheetError> {
    let mut d = Drawing::new(sheet);
    for picture in pictures(below)? {
        d.picture("drawn", picture, false)?;
    }
    d.stop();
    for picture in pictures(0.0)? {
        d.picture("auto", picture, true)?;
    }
    Ok(d)
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::units::to_tenths;
    use stitchcraft_plan::{StitchKind, StitchPlan};

    use super::super::find;
    use super::{EYES, FILL_UNDERLAY};
    use crate::common::STOP_AFTER;

    /// The TS-13 sheets.
    const SHEETS: [&str; 5] = ["TS-13A", "TS-13B", "TS-13C", "TS-13D", "TS-13E"];

    #[test]
    fn ts13_sheets_have_the_sizes_and_stitches_their_cases_and_the_changelog_give() {
        // Each sheet's size, its conformance case's to the micrometre, and its stitches: what MC-8 sews, which
        // changes with any change to what a picture sews. With the cap's knots by default (M13.73) TS-13A sews
        // 23,777 stitches where it sewed 23,779. With each automatic column's ends chosen (M13.83, `REQ-AUTO-223`)
        // TS-13B sews 14,353 where main sewed 14,415, TS-13C 9,955 where 9,971 and TS-13D 19,509 where 19,534.
        // With a line's column's pull compensation by its width (M13.92, `REQ-AUTO-018`) TS-13C, whose face is drawn
        // in lines, sews 9,953 where main sews 9,955. With a move sewn only where its thread is hidden (M13.98,
        // `REQ-AUTO-053`) the digitized halves jump where they sewed across fabric or another colour, each jump
        // with its locks: TS-13B sews 14,378, TS-13C 9,973, TS-13D 19,533 and TS-13E 5,918. With the bends and corners of a
        // line's column closed outside (M13.90, `REQ-AUTO-233`, `REQ-AUTO-235`) TS-13C sews 10,052.
        // With its lines sewn clean and widened less (M13.127) it sews 9,796. As wide as drawn (M13.137, `REQ-AUTO-270`) each sheet is
        // up to 0.8 mm smaller and sews a little less: TS-13A 23,634, TS-13B 14,353, TS-13C 9,633, TS-13D 19,518 and TS-13E 5,886.
        // With runs on their own colour (M13.132, `REQ-AUTO-053`) TS-13B sews 14,342.
        // With the areas that touch turned apart (M13.149, `REQ-AUTO-280`) TS-13A sews 23,804, TS-13B 14,520, TS-13C 9,638 and TS-13D 19,527.
        // With its lines' round ends sewn round (M13.81, `REQ-AUTO-282`) TS-13C sews 9,633.
        let recorded = [
            ("TS-13A", [125.992, 167.88], 23_804),
            ("TS-13B", [110.053, 148.053], 14_520),
            ("TS-13C", [110.896, 107.648], 9_633),
            ("TS-13D", [89.0, 100.0], 19_527),
            ("TS-13E", [23.195, 107.895], 5_886),
        ];
        let found: Vec<(&str, [f64; 2], usize)> = recorded
            .iter()
            .map(|&(id, _, _)| {
                let plan = find(id).unwrap().plan().unwrap();
                let bounds = plan.bounds().unwrap();
                (id, [bounds.width(), bounds.height()].map(|v| (v * 1e3).round() / 1e3), plan.stats().stitches)
            })
            .collect();
        assert_eq!(found, recorded);
    }

    #[test]
    fn ts13_draws_each_picture_as_drawn_below_and_digitized_above() {
        for id in SHEETS {
            let design = find(id).unwrap().design().unwrap().unwrap();
            let sheet = id.to_ascii_lowercase().replace('-', "");
            let half =
                |name: &str| -> Vec<_> { design.elements().iter().filter(|e| e.id.as_str().starts_with(&format!("{sheet}:{name}:"))).collect() };
            let (drawn, digitized) = (half("drawn"), half("auto"));
            // The same shapes, the half as drawn first, then the digitized half: every element is in one of them.
            assert_eq!(drawn.len() + digitized.len(), design.elements().len(), "{id}");
            let named = |elements: &[&crate::design::Element], half: &str| -> Vec<String> {
                elements.iter().map(|e| e.id.as_str().replacen(&format!(":{half}:"), ":", 1)).collect()
            };
            assert_eq!(named(&drawn, "drawn"), named(&digitized, "auto"), "{id}");
            assert!(design.elements().iter().take(drawn.len()).all(|e| drawn.contains(&e)), "{id}: the half as drawn comes first");
            // The half as drawn has no settings but the stop after its last shape, which nothing digitized has, and no
            // underlay under TS-13C's eyes.
            let (last, rest) = drawn.split_last().unwrap();
            assert!(!last.automatic && last.params.get(STOP_AFTER) == Some("true"), "{id}");
            let bare = |e: &crate::design::Element| {
                if e.id.as_str() == EYES { e.params.iter().eq([(FILL_UNDERLAY, "false")]) } else { e.params.iter().next().is_none() }
            };
            assert!(rest.iter().all(|e| !e.automatic && bare(e)), "{id}");
            // The digitized half's one setting sews its narrow parts as columns and lines, as the sheet was drawn for.
            let columns = |e: &&crate::design::Element| e.params.iter().eq([(crate::auto::NARROW_ROWS, "false")]);
            assert!(digitized.iter().all(|e| e.automatic && columns(e)), "{id}");
            // The half as drawn lies below the digitized one, which is at the top.
            let top = |elements: &[&crate::design::Element]| {
                elements.iter().flat_map(|e| e.shape.path().points()).map(|p| p.y()).fold(f64::INFINITY, f64::min)
            };
            assert!(top(&digitized) < 1.0 && top(&drawn) > 50.0, "{id}");
        }
    }

    /// Each half of `plan`'s thread changes and jumps, as the machine file has them: the half as drawn, up to
    /// its stop, and then the digitized one. A colour block the stop falls in is sewn by both, its thread
    /// changed by neither. A jump counts when it moves the needle on the machine's 0.1 mm grid: the writers
    /// leave out a jump that goes nowhere, which plan assembly adds where a part starts at the needle.
    fn halves(plan: &StitchPlan) -> [(usize, usize); 2] {
        let (mut blocks, mut jumps, mut half, mut needle) = ([Vec::new(), Vec::new()], [0, 0], 0, None);
        for (k, block) in plan.blocks.iter().enumerate() {
            for s in &block.stitches {
                if !blocks[half].contains(&k) {
                    blocks[half].push(k);
                }
                let at = Some((to_tenths(s.at.x()), to_tenths(s.at.y())));
                match s.kind {
                    StitchKind::Stop => half = 1,
                    StitchKind::Jump if at != needle => jumps[half] += 1,
                    _ => {}
                }
                needle = at;
            }
        }
        [0, 1].map(|h| (blocks[h].len() - 1, jumps[h]))
    }

    #[test]
    fn ts13_stops_between_its_halves_whose_thread_changes_and_jumps_its_checks_count() {
        for id in SHEETS {
            let sheet = find(id).unwrap();
            let plan = sheet.plan().unwrap();
            // One stop at the end of the half as drawn, every stitch of whose shapes comes before every stitch of the
            // digitized ones, and then those before the digitized half's longest jump threads (`REQ-AUTO-231`).
            let drawn: Vec<bool> = plan
                .stitches()
                .filter(|s| s.kind == StitchKind::Stop)
                .map(|s| plan.elements[s.origin.element.unwrap().index()].as_str().contains(":drawn:"))
                .collect();
            assert!(drawn[0] && drawn.len() <= 4 && !drawn[1..].contains(&true), "{id}: {drawn:?}");
            let halves_sewn: Vec<bool> =
                plan.stitches().filter_map(|s| s.origin.element).map(|e| plan.elements[e.index()].as_str().contains(":auto:")).collect();
            assert!(halves_sewn.windows(2).all(|w| w[0] <= w[1]), "{id}: the halves are sewn one after the other");
            let [(a, b), (c, d)] = halves(&plan);
            let said = format!("The bottom half changes thread {a} times and jumps {b} times, the top half {c} and {d} times.");
            assert!(sheet.checks.iter().any(|check| check.contains(&said)), "{id}: {said}");
            // Digitized, no sheet changes thread more often: the shapes start in the base layer's thread,
            // and each thread sews once (REQ-AUTO-184, REQ-AUTO-185). A letter digitized is columns, with jumps between them, where a letter filled
            // sews in one piece: TS-13B jumps more than twice as often digitized. With a move sewn only where its
            // thread is hidden (M13.98, REQ-AUTO-053) TS-13E's buttons jump from dot to dot across their yellow,
            // the rule's expected cost: 18 jumps digitized, where it sews 4 as drawn.
            assert!(c <= a, "{id}: {said}");
            assert_eq!(d > 2 * b, matches!(id, "TS-13B" | "TS-13E"), "{id}: {said}");
        }
    }

    #[test]
    fn ts13a_says_which_of_the_square_and_the_bar_reaches_under_the_other() {
        // Digitized, the bar sews first of the shapes and reaches under the square where they meet: 1 mm along
        // its rows, the overlap, and 0.5 mm across them, which is 0.79 mm straight on for rows at 45° (`REQ-AUTO-280`). The square, sewn after it, keeps its edge (REQ-AUTO-007). As drawn, neither
        // reaches under the other.
        let sheet = find("TS-13A").unwrap();
        let plan = sheet.plan().unwrap();
        // The first stitch of the element `name`, and the least and the greatest x of its stitches.
        let extent = |name: &str| {
            let sewn = plan.stitches().enumerate().filter(|(_, s)| s.kind == StitchKind::Normal);
            let mine: Vec<(usize, f64)> = sewn
                .filter(|(_, s)| s.origin.element.is_some_and(|e| plan.elements[e.index()].as_str() == name))
                .map(|(i, s)| (i, s.at.x()))
                .collect();
            let (first, xs) = (mine.first().unwrap().0, mine.iter().map(|&(_, x)| x));
            (first, xs.clone().fold(f64::INFINITY, f64::min), xs.fold(f64::NEG_INFINITY, f64::max))
        };
        let (bar, square) = (extent("ts13a:auto:parted:bar"), extent("ts13a:auto:parted:square"));
        let (drawn_bar, drawn_square) = (extent("ts13a:drawn:parted:bar"), extent("ts13a:drawn:parted:square"));
        assert!(bar.0 < square.0, "the bar sews first");
        assert!((drawn_bar.1 - bar.1 - 0.79).abs() < 0.01, "the bar reaches 0.79 mm under the square: {bar:?}, drawn {drawn_bar:?}");
        // Its needle goes down 0.1 mm inside its edges (`REQ-AUTO-270`).
        assert!(
            (square.1 - drawn_square.1 - 0.1).abs() < 1e-6 && (drawn_square.2 - square.2 - 0.1).abs() < 1e-6,
            "{square:?}, drawn {drawn_square:?}"
        );
        assert!(sheet.checks.iter().any(|check| check.contains("the bar, sewn first, reaches under the square only where they meet")));
    }
}
