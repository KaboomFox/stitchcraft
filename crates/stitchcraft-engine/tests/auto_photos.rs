//! What automatic digitizing leaves of the owner's dog (`REQ-AUTO-025` to `REQ-AUTO-027`), how often its
//! thread changes (`REQ-AUTO-037`) and how much of its detail it keeps (`REQ-AUTO-093`, `REQ-AUTO-094`): her 2
//! photos, each
//! cut out by a mask checked by hand and traced by VectorCraft in 6 and in 9 threads (`docs/fixtures/README.md`
//! › The traced dogs), digitized, planned with their stitches where they draw their shapes, and measured as
//! `tests/suite/auto_fabric.rs` measures the test pictures. Under the logo style, the warning of how thick one sews
//! names the photo style (`REQ-AUTO-169`).
//!
//! **Release only.** A traced dog is about a hundred shapes. In the tests' debug build each takes some 15 s to
//! digitize and 30 s to measure, so that build leaves these cases out, and CI's `perf` job runs them in the
//! release build, `cargo test --release --locked -p stitchcraft-engine --test auto_photos`
//! (`docs/src/design/conformance.md` › Cases in the release build). Each dog is planned once for all its cases.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::sync::OnceLock;

use stitchcraft_core::{Code, Fix};
use stitchcraft_engine::auto;
use stitchcraft_engine::design::{Design, Element};
use stitchcraft_plan::{Rgb, StitchPlan};
use stitchcraft_testkit::designs::{in_place, rules};
use stitchcraft_testkit::fabric::likeness::{self, LIKENESS};
use stitchcraft_testkit::fabric::{self, GAP};
use stitchcraft_testkit::pictures;

/// Each traced dog by name and planned in place: `design` digitized automatically.
fn planned_each(designs: Vec<(String, Design)>) -> Vec<(String, Design, StitchPlan)> {
    let plan = |(name, design): (String, Design)| {
        let outcome = in_place(&design);
        let plan = outcome.plan.unwrap_or_else(|| panic!("{name}: {:?}", outcome.diagnostics));
        (name, design, plan)
    };
    designs.into_iter().map(plan).collect()
}

/// Each traced dog by name, digitized automatically with every default, its narrow parts sewn as rows
/// (`REQ-AUTO-226`), and planned in place, once for all the cases.
fn planned() -> &'static [(String, Design, StitchPlan)] {
    static PLANNED: OnceLock<Vec<(String, Design, StitchPlan)>> = OnceLock::new();
    PLANNED.get_or_init(|| planned_each(pictures::dogs()))
}

/// [`planned`] with the dogs' narrow parts sewn as satin columns and lines (`auto_narrow_rows` off): for the cases
/// of satin columns, once for all of them.
fn planned_in_columns() -> &'static [(String, Design, StitchPlan)] {
    static PLANNED: OnceLock<Vec<(String, Design, StitchPlan)>> = OnceLock::new();
    PLANNED.get_or_init(|| planned_each(pictures::dogs().into_iter().map(|(name, design)| (name, pictures::in_columns(&design))).collect()))
}

#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_025_digitized_dogs_leave_no_patch_of_fabric_bare() {
    let smallest = rules().auto_min_area_mm2;
    let bare: Vec<String> = planned()
        .iter()
        .filter_map(|(name, design, plan)| {
            let unsewn = fabric::unsewn(design, plan);
            (unsewn.largest >= smallest).then(|| format!("{name}: {:.3} mm² at {:?}, {} patches", unsewn.largest, unsewn.at, unsewn.patches))
        })
        .collect();
    assert!(bare.is_empty(), "{bare:#?}");
}

/// A stitch of a traced dog that shows where it should not, until the roadmap step that removes it, in the
/// deviations ledger's way: what it is, why, and what removes it.
struct Astray {
    /// The dog, by the name `stitchcraft_testkit::pictures::dogs` gives it.
    dog: &'static str,
    /// The element whose stitch it is.
    element: &'static str,
    /// Where the stitch starts and ends, in millimetres, to a hundredth.
    stitch: [(f64, f64); 2],
    /// How long the stitch is, in millimetres, to a hundredth.
    length: f64,
    /// Why it lies there.
    cause: &'static str,
    /// The roadmap step that removes it (`docs/src/plan/roadmap.md`).
    step: &'static str,
}

/// Why a stitch of an outline shows on another colour.
const OUTLINE: &str = "A stitch of a fill's outline (REQ-AUTO-051) shows on another colour for 1 mm or more. The outline is one ring round its fill, and the stitch lies along it, its ends within 0.15 mm of the ring. The fill is a thin, ragged shape of a traced photo beside others of its kind. What lies beside the ring there was not traced.";

/// Why a stitch shows on another colour since each thread is threaded once.
const ONE_PASS: &str = "A row of an automatic fill, or a stitch of a fill's outline, shows on another colour for 1 mm or more since M13.63 threads each thread once (REQ-AUTO-184). The blocks sew in another order, so the fill starts, ends and turns elsewhere, and a line sews before a fill beside it. Not traced further.";

/// Why a row of a fill shows on another colour since the narrow parts sew as rows.
const ROWS: &str = "A row of an automatic fill shows on another colour for 1 mm or more since M13.97 sews narrow parts as rows (REQ-AUTO-226): a shape's narrow parts and its fill sew as fills of rows, with no outline, in another place of the order, and their rows reach 0.2 mm past their edges. Which neighbour hid each row before, or should hide it now, was not traced.";

/// Every stitch of the dogs astray today. The case fails when another stitch is astray, and when one of these
/// no longer is, so the list shrinks as each is fixed. M13.18 merged the ragged thin lines into their
/// neighbours (REQ-AUTO-090): 10 of the 18 are gone, and 3 fills that had a row astray show 4 rows a row or 2
/// from it. M13.38 is to empty it. M13.21 fills the dogs'
/// ragged patches, which sewed as columns: the 2 satin stitches that fanned across a shape biting into their
/// column, 7.89 and 4.72 mm long, are gone, and so are the 3 of columns that sewed past a rail and the one
/// of the base layer in a gap. The rows of those fills that show beside a thin line took their place: 20
/// stitches, the longest 4 mm, a fill's stitch length. M13.22's order, in which some columns sew before the fills
/// beside them, leaves 16 of them: 8 fewer, and 4 others. M13.27 fills 5 blobs of fur that sewed as columns, each
/// with arms that no centre line follows: a row of the largest, the same blob in both running dogs, shows beside
/// a line of fur, and a line's move crosses another, where a row of the running dog in 9 threads no longer shows.
/// M13.28 sews an outline after each fill (REQ-AUTO-051), so that the fills end elsewhere: 8 rows no longer show
/// and one other does, 2 rows are sewn the other way, and 2 stitches of outlines show beside their fills: 14
/// stitches. Which neighbour hid each of the 8 rows was not traced. M13.17 runs the thread under later shapes in
/// place of jumps (REQ-AUTO-053), which moves no stitch of these: the 2 moves between a part's lines have no
/// way that is hidden, and stay. M13.30 lets one area alone sew under a shape (REQ-AUTO-067): 8 of the 14
/// no longer showed, and 13 others did, 12 of them rows of a fill beside a line of fur and one a stitch of an outline: 19
/// stitches. It then fills the parts whose one satin column would crowd its stitches (REQ-AUTO-068), which
/// sew as fills in another place of the order: 7 of the 19 no longer show, and 4 others do, 3 rows on a
/// line's part and a stitch of an outline: 16 stitches. M13.35's last pass moves row ends back under later
/// shapes (REQ-AUTO-074), and a row of `vc:17:fill` on the dog on turf in 9 threads no longer shows: 15. Its
/// outlines sew through no more than 12 mm under a later fill (REQ-AUTO-076), so that some fills end elsewhere:
/// 2 rows and a stitch of an outline more show, and a stitch of an outline is sewn the other way: 18. Which
/// change moved each was not traced. M13.45 keeps more lines and sews details last by default, which changes
/// the order of the blocks: a row of the dog on turf in 6 threads and one of the running dog in 9 no longer
/// show, a row of the dog on turf in 9 threads does, and a stitch of an outline of the running
/// dog in 6 is sewn the other way: 12. With details last off by default again (M13.48), the stitches of the
/// running dogs' outlines are sewn as before M13.45, and the row of the dog on turf in 9 threads the other way.
/// With the cap at 3.25 (M13.46), the row of `vc:68:fill` on the dog on turf in 6 threads, and of `vc:78:fill`
/// on the one in 9, ends 1 mm sooner, where the cap joined its end: each shows for 1.4 and 1.75 mm.
/// With each thread threaded once (M13.63) the blocks sew in another order: 7 of the 12 no longer show, 4
/// others do ([`ONE_PASS`]), and the outline of `vc:26` on the running dog in 6 threads is sewn the other way: 8.
/// With each automatic column's ends chosen (M13.83, `REQ-AUTO-223`) the row of `vc:23:fill` on the dog on turf
/// in 6 threads shows for 2.98 mm from (41.98, 61.72), where on main it showed for 3.96 mm from (42.96, 61.73).
/// With the narrow parts sewn as rows (M13.97, `REQ-AUTO-226`), 11 stitches where there were 8, each shorter, 1.33
/// to 2.34 mm where they were 1.83 to 2.98: by dog, 2 to 3, 2 to 1, 3 to 3 and 1 to 4. The dog on turf in 6 threads
/// and the running dog in 9 show more. 7 are gone, among them every row of [`ONE_PASS`], the rows beside a line of
/// fur and the stitch between 2 lines of one part, and 8 are new, rows of fills ([`ROWS`]). M13.97's next step, moves across bare cloth sewn
/// only up to 1 mm, measures this case again.
/// With the pieces sewn as rows keeping their row ends clear (M13.102, `REQ-AUTO-230`), the rows of `vc:42:fill` on the
/// running dog in 6 threads and one of `vc:43:fill` on the one in 9 no longer
/// show: 9 stitches, the moves and jump threads as before.
const ASTRAY: [Astray; 9] = [
    Astray { dog: "dog-on-turf-6", element: "vc:3:fill#2", stitch: [(49.16, 25.53), (48.85, 27.14)], length: 1.64, cause: ROWS, step: "M13.38" },
    Astray { dog: "dog-on-turf-6", element: "vc:35:fill", stitch: [(69.51, 40.5), (67.77, 40.5)], length: 1.74, cause: ROWS, step: "M13.38" },
    Astray { dog: "dog-on-turf-6", element: "vc:71:fill#2", stitch: [(51.96, 22.56), (51.83, 24.9)], length: 2.34, cause: OUTLINE, step: "M13.38" },
    Astray { dog: "dog-on-turf-9", element: "vc:67:fill#2", stitch: [(49.18, 78.94), (49.45, 80.75)], length: 1.83, cause: ONE_PASS, step: "M13.38" },
    Astray { dog: "dog-running-6", element: "vc:28:fill", stitch: [(35.79, 25.0), (37.14, 25.0)], length: 1.35, cause: ROWS, step: "M13.38" },
    Astray { dog: "dog-running-6", element: "vc:26:fill#2", stitch: [(38.98, 4.59), (41.19, 4.89)], length: 2.24, cause: OUTLINE, step: "M13.38" },
    Astray { dog: "dog-running-9", element: "vc:43:fill", stitch: [(55.38, 61.5), (56.7, 61.5)], length: 1.33, cause: ROWS, step: "M13.38" },
    Astray { dog: "dog-running-9", element: "vc:29:fill", stitch: [(35.79, 25.0), (37.19, 25.0)], length: 1.4, cause: ROWS, step: "M13.38" },
    Astray { dog: "dog-running-9", element: "vc:122:fill", stitch: [(54.13, 63.25), (52.65, 63.25)], length: 1.48, cause: ROWS, step: "M13.38" },
];

/// How each traced dog's shapes sew, as `SC-I0901` counts them: as running stitches, as satin columns and as
/// tatami fills. Before M13.21, width alone chose, and the dogs sewed 64, 73, 59 and 79 shapes as satin
/// columns and 4, 3, 6 and 7 as fills. M13.27 fills 2 shapes with arms of the dog on turf in 6 threads, and one of
/// the running dog in 9. M13.30 fills the parts whose one satin column would crowd its stitches
/// (REQ-AUTO-068): 15, 18, 15 and 17 shapes that sewed as satin columns, when they were 25, 31, 21 and 28.
/// With the ragged thin lines merged into their neighbours (REQ-AUTO-090, M13.18), the dogs sew 3, 4, 1 and 3 shapes
/// as running stitches, where they sewed 25, 34, 15 and 18. With lines merged only while the picture keeps 0.85
/// of its likeness, by default since M13.45 (REQ-AUTO-095), the dogs on turf keep 3 and 4 lines more: 6 and 8.
/// Those are the counts with the narrow parts sewn as the rules choose (`auto_narrow_rows` off), the second of
/// each row. With every default since M13.97 (REQ-AUTO-226) the narrow parts sew as rows, and every shape is a
/// fill: 78, 90, 69 and 92, the first.
const SEWN: [(&str, [usize; 3], [usize; 3]); 4] = [
    ("dog-on-turf-6", [0, 0, 78], [6, 10, 62]),
    ("dog-on-turf-9", [0, 0, 90], [8, 12, 70]),
    ("dog-running-6", [0, 0, 69], [1, 6, 62]),
    ("dog-running-9", [0, 0, 92], [3, 11, 78]),
];

#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_032_a_traced_animal_sews_mostly_as_fills_and_no_satin_stitch_too_long() {
    use stitchcraft_core::{Budget, Code};
    use stitchcraft_engine::auto::{LONGEST_SATIN_STITCH, digitized};
    use stitchcraft_engine::design::Shape;
    use stitchcraft_engine::generators::satin::SATIN_COLUMN;
    use stitchcraft_plan::Role;

    let limit = LONGEST_SATIN_STITCH + 2.0 * rules().auto_pull_compensation_mm.get();
    let (mut found, mut longest) = (Vec::new(), Vec::new());
    // The shapes by the stitches they sew as, read from what is said of them: with every default, and with their
    // narrow parts sewn as columns and lines, as the rules choose them (`auto_narrow_rows` off).
    let counted = |design: &Design| -> (Vec<Element>, [usize; 3]) {
        let (elements, said) = digitized(design, &Budget::DEFAULT);
        let counted = said.iter().find(|said| said.code == Code::AutoDigitized).unwrap().message.clone();
        let count = |stitches: &str| {
            let before = counted.split(stitches).next().filter(|before| before.len() < counted.len()).unwrap_or("0 ");
            before.split_whitespace().rev().find_map(|word| word.parse::<usize>().ok()).unwrap_or(0)
        };
        (elements.into_owned(), [count("running stitch"), count("satin column"), count("tatami fill")])
    };
    for ((name, design, _), (_, columns, plan)) in planned().iter().zip(planned_in_columns()) {
        let (_, by_default) = counted(design);
        let (elements, by_rules) = counted(columns);
        found.push((name.as_str(), by_default, by_rules));
        // The longest top stitch of an element sewn as a satin column, the narrow parts sewn as columns.
        let satin = |id: &str| {
            elements.iter().any(|e| e.id.as_str() == id && matches!(e.shape, Shape::Stroke { .. }) && e.params.get(SATIN_COLUMN) == Some("true"))
        };
        let stitches = plan.sewn_stitches().into_iter().filter(|stitch| stitch.role == Role::Top && stitch.from_role == Role::Top);
        let of_satin = stitches.filter(|stitch| {
            let element = plan.blocks[stitch.block].stitches[stitch.index].origin.element.and_then(|element| plan.element(element));
            element.is_some_and(|id| satin(id.as_str()))
        });
        longest.push((name.as_str(), of_satin.map(|stitch| stitch.from.distance(stitch.to)).fold(0.0, f64::max)));
    }
    assert_eq!(found, SEWN);
    // The columns left are the slender ones: with the parts filled whose column would crowd its stitches
    // (REQ-AUTO-068), each dog's longest satin stitch is 2.8 to 3.8 mm.
    assert!(longest.iter().all(|(_, length)| *length > 2.0 && *length <= limit), "{longest:?}");
}

/// `value` to a hundredth, as a whole number of hundredths.
fn hundredths(value: f64) -> f64 {
    (value * 100.0).round()
}

#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_026_digitized_dogs_lay_no_thread_that_shows_where_it_should_not_but_as_listed() {
    let (mut found, mut apart) = (Vec::new(), Vec::new());
    for (name, design, plan) in planned() {
        let astray = fabric::astray(design, plan);
        for [from, to] in &astray.stitches {
            let sewn = plan.sewn_stitches().into_iter().find(|stitch| stitch.from == *from && stitch.to == *to);
            let element = sewn
                .and_then(|stitch| plan.blocks.get(stitch.block)?.stitches.get(stitch.index)?.origin.element)
                .and_then(|element| plan.element(element))
                .map(ToString::to_string)
                .unwrap_or_default();
            let at = |p: stitchcraft_core::Point| (hundredths(p.x()), hundredths(p.y()));
            found.push((name.clone(), element, [at(*from), at(*to)], hundredths(from.distance(*to))));
        }
        apart.push((name.clone(), astray.moves.len(), astray.jumps.len()));
    }
    let listed: Vec<_> = ASTRAY
        .iter()
        .map(|a| {
            let at = |(x, y): (f64, f64)| (hundredths(x), hundredths(y));
            (a.dog.to_string(), a.element.to_string(), a.stitch.map(at), hundredths(a.length))
        })
        .collect();
    assert!(ASTRAY.iter().all(|a| !a.cause.is_empty() && a.step == "M13.38"));

    // The moves sewn on from one element to the next, and the jump threads the PE800 leaves, are as the design
    // page records them (image-to-embroidery.md › Sewing order).
    // With an outline after each fill (M13.28) the dogs left 76, 84, 73 and 96 jump threads, 5, 6, 3 and 3 more
    // than before. Where shapes sewn later cover a way, the needle now runs under them (REQ-AUTO-053, M13.17): 7,
    // 5, 13 and 13 jumps are runs, and so is one move that showed of each dog but the first.
    // With one overlap under a shape (REQ-AUTO-067, M13.30) a fill ends further from the shape sewn next in a
    // few places, and the dogs leave 4, 1 and 1 more jump threads and the same. The moves that show were 5, 9,
    // 2 and 6.
    // With the parts filled whose one column would crowd its stitches (REQ-AUTO-068), the dogs leave 71, 80,
    // 58 and 74: 2 and 1 more than before M13.30, and 2 and 9 fewer.
    // With narrow columns that end where they start (REQ-AUTO-075, M13.35), jump threads start or end
    // elsewhere: the dogs leave 73, 81, 58 and 72, and the running dog in 9 threads shows 10 moves.
    // With outlines that sew through no more than 12 mm under a later fill (REQ-AUTO-076), 74, 84, 61 and 74,
    // and the 2 dogs in 6 threads show 6 and 3 moves.
    // With narrow columns that start at their start (REQ-AUTO-086, M13.36), the dogs in 9 threads leave one
    // jump thread more each, 85 and 75, and the running one shows 9 moves.
    // With the ragged thin lines merged into their neighbours (REQ-AUTO-090, M13.18), 57, 58, 49 and 64, and
    // the dogs on turf show 4 and 5 moves.
    // With lines kept and details last by default (M13.45), the blocks sew in another order: 61, 66, 56 and 71
    // jump threads, and 2, 4, 4 and 8 moves.
    // With details last off by default again (M13.48), 60, 62, 49 and 64, and 3, 5, 3 and 9 moves.
    // With smooth satin edges (M13.58), the dog on turf in 6 threads leaves 61 and the running dog in 9
    // shows 10 moves.
    // With clean column ends (M13.60), the dog on turf in 6 threads leaves 60 and the one in 9 shows 6 moves.
    // With shapes that swell and taper filled whole and tapering pieces kept in their fill (M13.59), the dog on
    // turf in 6 threads leaves 59.
    // With a column 0.4 mm under a later column (M13.57), the running dog in 9 threads shows 9 moves.
    // With each thread threaded once (M13.63), fewer thread changes leave fewer jump threads: 49, 59, 41 and
    // 56, and 2, 5, 4 and 10 moves. With each automatic column's ends chosen (M13.83, `REQ-AUTO-223`), 47, 58, 41
    // and 55, where main left 49, 59, 41 and 56, and the same moves.
    // With the narrow parts sewn as rows (M13.97, `REQ-AUTO-226`), 35, 45, 26 and 37 jump threads, and 5, 5, 5 and 4
    // moves where there were 2, 5, 4 and 10: the dog on turf in 6 threads and the running dog in 6 show more.
    // With a move sewn only where its thread is hidden (M13.98, `REQ-AUTO-053`), no move shows, where 5, 5, 5 and 4
    // did, and 42, 50, 33 and 43 jump threads are left, where 35, 45, 26 and 37 were: the rule's cost. The stitches
    // astray are as they were.
    // With a stop before the 3 longest jump threads (M13.105, `REQ-AUTO-231`), each dog leaves 3 fewer.
    let recorded = [("dog-on-turf-6", 0, 39), ("dog-on-turf-9", 0, 47), ("dog-running-6", 0, 30), ("dog-running-9", 0, 40)];
    let recorded = recorded.map(|(name, moves, jumps)| (name.to_string(), moves, jumps));
    assert_eq!((found, apart), (listed, recorded.to_vec()), "the stitches astray, as found and as listed in ASTRAY, and the moves and jumps");
}

/// What the top thread of each traced dog leaves to the base layer, as measured: how many slivers, how many
/// of them lie at the rim, where the base layer's offset leaves no base layer along the design's outline, the
/// largest in hundredths of a square millimetre, and the share of the design left bare in thousandths of a
/// percent. The case fails when a number changes, so that a dog whose slivers grow shows here before it
/// reaches a limit, and one that loses a sliver gets its row changed. Most slivers lie beside a line of fur
/// that sews as a running stitch, which is as wide as its thread and can't reach under a neighbour. With the
/// columns' crowded needle points moved in (REQ-AUTO-071) the dog on turf in 9 threads leaves 41 where it left
/// 38, and 45 with the last pass's row ends moved back (REQ-AUTO-074), not traced, and 43 with outlines that
/// sew through no more than 12 mm under a later fill (REQ-AUTO-076). With the ragged thin lines merged into their
/// neighbours (REQ-AUTO-090), its sliver is gone, and the dogs leave 10, 10, 0 and 5 thousandths of a percent bare.
/// With lines kept and details last by default (M13.45), 21, 10, 1 and 2: a line kept is as wide as its thread.
/// With details last off by default again (M13.48), 21, 10, 0 and 5. With the cap at 3.25 (M13.46), which joins
/// more rows under later shapes, 38, 38, 11 and 21, and with its last resort above the warning's limit, 41, 39, 11
/// and 19. With smooth satin edges (M13.58), 36, 37, 11 and 21, and with clean column ends (M13.60), 39, 37, 11
/// and 21, far under the cover's limit of 500. With a column's pull compensation tapered into its points
/// (M13.62), 41, 38, 12 and 20. With each thread threaded once (M13.63), a line sews before a fill beside it and
/// the fill's rows end on it: 68, 44, 31 and 56, and the dog on turf in 6 threads leaves a sliver of 0.18 mm² beside a
/// line, still far under the limits. With the cap's knots by default (M13.73), whose pulled-in column points
/// end a little short, 69, 45, 32 and 56. With each automatic column's ends chosen (M13.83, `REQ-AUTO-223`), 71, 45, 31 and 56.
/// With the narrow parts sewn as rows (M13.97, `REQ-AUTO-226`), the dog on turf in 6 threads leaves no sliver,
/// where it left one of 0.18 mm², and the dogs leave 13, 7, 3 and 9 thousandths of a percent bare.
/// With the pieces sewn as rows keeping their row ends clear (M13.102, `REQ-AUTO-230`), 17, 6, 3 and 9: the dog on
/// turf in 6 threads leaves 0.07 mm² more bare in 2 pieces sewn as rows where the cap takes their points, and none
/// with the cap off, either way (the cap's choices, M13.103).
const SLIVERS: [(&str, usize, usize, f64, f64); 4] =
    [("dog-on-turf-6", 0, 0, 0.0, 17.0), ("dog-on-turf-9", 0, 0, 0.0, 6.0), ("dog-running-6", 0, 0, 0.0, 3.0), ("dog-running-9", 0, 0, 0.0, 9.0)];

#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_027_digitized_dogs_show_no_fabric_and_leave_the_slivers_recorded() {
    let rules = rules();
    let (mut faults, mut found) = (Vec::new(), Vec::new());
    for (name, design, plan) in planned() {
        let cover = fabric::cover(design, plan, GAP);
        // No fabric shows: each gap is a sliver, and all that is bare is within the limit of a design with a
        // base layer.
        assert!(cover.base > 0.0, "{name} has no base layer");
        faults.extend(cover.faults(&rules).into_iter().map(|fault| format!("{name}: {fault}")));
        let slivers = cover.slivers(&rules);
        let largest = slivers.first().copied().unwrap_or(0.0);
        found.push((name.clone(), slivers.len(), cover.at_the_rim(&rules), hundredths(largest), (cover.bare_share() * 100_000.0).round()));
        println!(
            "{name}: slivers {slivers:?}, beyond {:?}, bare {:.2} of {:.0} mm², open {:.2} mm²",
            cover.beyond, cover.bare, cover.design, cover.open
        );
    }
    assert!(faults.is_empty(), "{faults:#?}");
    assert_eq!(found, SLIVERS.map(|(name, slivers, rim, largest, share)| (name.to_string(), slivers, rim, largest, share)));
}

/// How thick each traced dog sews, as measured: the area with 3 fills of thread or more and the area with 6
/// or more, in hundredths of a square millimetre (REQ-AUTO-060). Before M13.30 the 4 had 436.0, 480.2, 511.0 and
/// 629.2 mm² at 3 or more, and 11.8, 11.0, 6.5 and 6.2 mm² at 6 or more, and after it 177.5, 205.75, 183.5 and
/// 280.0 mm² at 3 or more, before M13.35's locks, columns, last pass and narrow columns walked once
/// (REQ-AUTO-071 to REQ-AUTO-075) and outlines no longer sewn through more than 12 mm under a later fill
/// (REQ-AUTO-076), 132.25, 160.0, 146.25 and 209.75 mm² before M13.36's holes, edges and narrow columns
/// started at their start (REQ-AUTO-084 to REQ-AUTO-086), and 130.5, 156.5, 142.0 and 207.75 before the ragged
/// thin lines merged into their neighbours (REQ-AUTO-090), and 141.5, 153.25, 130.5 and 187.5 before the cap at
/// the end of planning (REQ-AUTO-100), and 137.25, 150.75, 129.0 and 176.5 before lines were kept and details
/// sewn last by default (M13.45), and 126.0, 130.0, 106.75 and 173.75 before details last was off by default
/// again (M13.48), and 131.25, 149.0, 129.0 and 176.5 with the cap at 4, before it left satin columns whole below
/// the warning's limit and was 3.25 (M13.46), and 54.25, 63.75, 53.5 and 94.0 before satin columns kept their
/// spacing on the inside of a bend and moved crowded points in only above the warning's limit (M13.58), and
/// 52.5, 63.75, 52.5 and 91.75 before a column's ends were squared and a line's sharp corners mitred (M13.60), and
/// 52.25, 64.0, 52.75 and 93.0 before shapes that swell and taper were filled whole (M13.59). The
/// case fails when a number changes, so that a change that piles thread up again shows here.
/// With a column 0.4 mm under a later column (M13.57), the running dog in 9 threads sews 91 mm² there, where it
/// sewed 93. With a column's pull compensation tapered into its points (M13.62), 49.5, 60.5, 49.0 and 84.75. With
/// each thread threaded once (M13.63), 75.75, 51.75, 55.25 and 96.25: a fill's rows that end over a line sewn
/// before it can't be taken as the rows under a later line were. The cap's step owns the area. With the cap's
/// knots by default (M13.73), 72.25, 48.5, 52.0 and 88.25: the cap pulls in columns' points below the limit too.
/// With each automatic column's ends chosen (M13.83, `REQ-AUTO-223`), 72.5, 50.5, 51.75 and 86.75. With the narrow
/// parts sewn as rows (M13.97, `REQ-AUTO-226`), 28.25, 27.5, 19.0 and 47.25. With a move sewn only where its
/// thread is hidden (M13.98, `REQ-AUTO-053`), 27.5, 28.5, 21.5 and 47.5: more on 3 dogs, less on the dog on turf in
/// 6 threads. a move the rule refused runs under later shapes (REQ-AUTO-053), 0.24 fills of travel thread at
/// the running dog in 6 threads' new spot, and the cap's last pass takes other rows in a plan whose moves changed
/// (inferred, not traced). No lock thread lies at that spot, and the old thickest spot reads 3.61 as before.
/// With the pieces sewn as rows keeping their row ends clear (M13.102, `REQ-AUTO-230`), 26.75, 32.5, 22.75 and 42.75,
/// 124.75 mm² together where they were 125: the dog on turf in 9 threads has 4 mm² more beside pieces sewn as rows,
/// where the cap now takes less of their thread (more on the grid there, up to 0.6 fills), and with the cap off the
/// dogs on turf read 111.75 and 117.75 where they read 109.5 and 117.25 (the cap's choices, M13.103).
/// With the openings of small letters kept open (M13.117, `REQ-AUTO-249`), 27.75, 32.5, 23.75 and 42.75: on the 2 dogs in
/// 6 threads scraps of black pass for a word and sew upright rows, and 1 mm² more on each reads 3 fills. Their thickest
/// spots stay the same.
const THICK: [(&str, f64, f64); 4] =
    [("dog-on-turf-6", 2775.0, 0.0), ("dog-on-turf-9", 3250.0, 0.0), ("dog-running-6", 2375.0, 0.0), ("dog-running-9", 4275.0, 0.0)];

#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_067_digitized_dogs_sew_thick_on_the_area_recorded() {
    let found: Vec<(String, f64, f64)> = planned()
        .iter()
        .map(|(name, _, plan)| {
            // The area at 3 fills, below the warning's limit of 4 since M13.46 (REQ-AUTO-113).
            let report = fabric::thickness(plan, &fabric::Limits { warn_fills: 3.0, ..fabric::Limits::DEFAULT });
            (name.clone(), hundredths(report.thick.area), hundredths(report.failing.area))
        })
        .collect();
    assert_eq!(found, THICK.map(|(name, thick, failing)| (name.to_string(), thick, failing)));
}

/// The thickest spot of each traced dog, in hundredths of a fill (REQ-AUTO-073): M13.30 left 5.54, 5.54, 6.05
/// and 7.01, M13.35 4.53, 4.51, 5.07 and 5.89, and M13.36 4.53, 4.49, 5.07 and 5.63. Every dog is still above
/// the cap of 4 fills then, where 5 to 8 elements meet. With the ragged thin lines merged (REQ-AUTO-090), the running
/// dog in 6 threads sews 0.45 fills less at its thickest spot and the one in 9 as much, and the dogs on turf 0.16
/// and 0.31 more, at new spots where a satin column or a fill lies over 3 or 4 other fills: 4.69, 4.80, 4.62
/// and 5.63. The cap at the end of planning (REQ-AUTO-100) brought each to 4.00. Since it leaves satin columns
/// whole (REQ-AUTO-112) and is 3.25 (M13.46), 2 columns of one shape that meet over a fill hold the dog on turf
/// in 6 threads at 4.77 and the running dog in 6 at 4.64, and 3 columns that cross over a fill the running dog in
/// 9 at 5.25. Above the warning's limit the cap takes columns' points as a last resort (REQ-AUTO-112): 3.87,
/// 3.97, 3.92 and 3.98, the running dogs' at spots of fills alone. With smooth satin edges (M13.58), 3.99, 3.91,
/// 3.97 and 3.98, all under the warning's limit. With clean column ends (M13.60), the running dog in 6 threads
/// sews 3.92 at its thickest, its spot of fills alone that M13.46 measured: the column's spot it had above it is
/// lower.
/// With a column 0.4 mm under a later column (M13.57), the running dog in 9 threads sews 3.99 at a spot of satin
/// columns, where it sewed 3.98 at its spot of fills alone.
/// With a column's pull compensation tapered into its points (M13.62), 3.96, 3.91, 3.99 and 3.98: the running
/// dog in 6 threads sews 3.99 where a column lies over fills, since the cap takes a column's top points only
/// above 4 and a narrower point changes where it stops. The running dog in 9 threads is back at its spot of
/// fills alone.
/// With each thread threaded once (M13.63), 3.99, 3.95, 3.91 and 3.97: the dog on turf in 6 threads at a spot of
/// 4 fills, their lines and the base layer, and the running dog in 9 threads where satin columns sew.
/// With the cap's knots by default (M13.73), the dog on turf in 9 threads sews 3.80 and the running dog in 9
/// threads 3.96, at its spot of fills alone.
/// With each automatic column's ends chosen (M13.83, `REQ-AUTO-223`), the running dog in 6 threads sews 3.92 where main sewed 3.91.
/// With the narrow parts sewn as rows (M13.97, `REQ-AUTO-226`), 3.78, 3.67, 3.60 and 3.75, where they sewed 3.99,
/// 3.80, 3.92 and 3.96.
/// With a move sewn only where its thread is hidden (M13.98, `REQ-AUTO-053`), the running dog in 6 threads sews 3.66
/// where it sewed 3.60, thicker, at another spot, which read 3.39 before: a move the rule refused runs under later shapes (REQ-AUTO-053), 0.24 fills of travel thread at
/// the running dog in 6 threads' new spot, and the cap's last pass takes other rows in a plan whose moves changed
/// (inferred, not traced). No lock thread lies at that spot, and the old thickest spot reads 3.61 as before.
/// With the pieces sewn as rows keeping their row ends clear (M13.102, `REQ-AUTO-230`), 3.78, 3.47, 3.46 and 3.76:
/// the cap's choices on those pieces' needle points (M13.103), not split by spot; the running dog in 9 threads'
/// +0.01 is within the noise of a reading.
const THICKEST: [(&str, f64); 4] = [("dog-on-turf-6", 378.0), ("dog-on-turf-9", 347.0), ("dog-running-6", 346.0), ("dog-running-9", 376.0)];

#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_073_digitized_dogs_sew_their_thickest_spot_as_recorded() {
    let found: Vec<(String, f64)> =
        planned().iter().map(|(name, _, plan)| (name.clone(), hundredths(fabric::thickness(plan, &fabric::Limits::DEFAULT).fills.value))).collect();
    assert_eq!(found, THICKEST.map(|(name, thickest)| (name.to_string(), thickest)));
}

/// The dogs whose thickest spot sews above the cap with no satin column there, with it in hundredths of a fill, as measured
/// on 2026-11-19 (REQ-AUTO-102): 4 fills and the base layer meet, and the top of each shows, which the cap
/// takes only where a shape lays it twice. The list only shrinks, but for the running dog in 6 threads, whose
/// spot of fills alone at 3.92, measured with M13.46, became its thickest when its columns' spot fell below it
/// with clean column ends (M13.60).
/// The running dog in 9 threads left the list with M13.57: its thickest spot, 3.99, lies where satin columns sew.
/// With a column's pull compensation tapered into its points (M13.62), the running dog in 6 threads leaves it,
/// its thickest spot 3.99 where a column sews, and the one in 9 threads is back at 3.98, its spot of fills alone.
/// With each thread threaded once (M13.63), the running dog in 9 threads leaves it, its thickest spot 3.97 where
/// columns sew, and the dog on turf in 6 threads, at 3.99, and the running dog in 6, at 3.91, join it: a line sews
/// before the fills beside it there, whose row ends the cap can't take over the line. The cap's step owns them.
/// With the cap's knots by default (M13.73), the running dog in 9 threads joins it again at 3.96: the cap pulls
/// its columns' spot under its spot of fills alone, which it can't lower.
/// With each automatic column's ends chosen (M13.83, `REQ-AUTO-223`), the dog on turf in 6 threads and the running dog in 6 leave it, where main listed them at 3.99 and
/// 3.91.
const FILLS_ALONE: [(&str, f64); 1] = [("dog-running-9", 396.0)];

/// The dogs sewn with every default, their narrow parts as rows (M13.97, `REQ-AUTO-226`), whose thickest spot sews
/// above the cap on fills alone, with it in hundredths of a fill: no satin column is left, and the cap can't lower
/// a spot where fills alone meet (REQ-AUTO-102). Each dog sews thinner than in columns ([`THICKEST`]), and every
/// one is listed. The list only shrinks: the roadmap's step M13.96 holds it. With a move sewn only where its thread
/// is hidden (M13.98) the running dog in 6 threads reads 3.66 where it read 3.60, as [`THICKEST`] says why. With the
/// pieces sewn as rows keeping their row ends clear (M13.102) every dog is still listed, at the readings [`THICKEST`]
/// gives and says why.
const ROWS_ABOVE: [(&str, f64); 4] = [("dog-on-turf-6", 378.0), ("dog-on-turf-9", 347.0), ("dog-running-6", 346.0), ("dog-running-9", 376.0)];

/// Each of `planned` whose thickest spot sews above the cap where no satin column lies, or above the warning's
/// limit, with it in hundredths of a fill, after checking that none sews above that limit.
fn above_the_cap(planned: &[(String, Design, StitchPlan)]) -> Vec<(String, f64)> {
    let (cap, limit) = (rules().auto_thick_cap_fills, rules().auto_thick_warn_fills);
    let above: Vec<(String, f64, f64)> = planned
        .iter()
        .map(|(name, design, plan)| {
            let (thickest, columns) = fabric::thickest(plan, &fabric::columns(design));
            (name.clone(), thickest, columns)
        })
        .filter(|(_, thickest, columns)| thickest - columns > cap || *thickest > limit + 1e-9)
        .collect();
    assert!(above.iter().all(|(_, thickest, _)| *thickest <= limit + 1e-9), "{above:?}");
    above.iter().map(|(name, thickest, _)| (name.clone(), hundredths(*thickest))).collect()
}

/// The cap at the end of planning (REQ-AUTO-100) takes thread wherever a dog still sews above the cap, so
/// that what is left above it is satin columns' top stitches, which it leaves below the warning's limit
/// (REQ-AUTO-102, REQ-AUTO-112), but on the dogs listed: with their narrow parts sewn as satin columns
/// (`auto_narrow_rows` off) [`FILLS_ALONE`], and with every default, rows, [`ROWS_ABOVE`].
#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_102_digitized_dogs_sew_above_the_cap_only_on_satin_columns() {
    assert_eq!(above_the_cap(planned_in_columns()), FILLS_ALONE.map(|(name, thickest)| (name.to_string(), thickest)));
    assert_eq!(above_the_cap(planned()), ROWS_ABOVE.map(|(name, thickest)| (name.to_string(), thickest)));
}

/// Each of `planned` sewn with its details last, whose thickest spot sews above the cap where no satin column lies,
/// or above the warning's limit, with it in hundredths of a fill and whether `SC-W0928` says it stays threaded once
/// within the tolerance above the limit (REQ-AUTO-215).
fn above_the_cap_with_details_last(planned: &[(String, Design, StitchPlan)]) -> Vec<(String, f64, bool)> {
    let mut above = Vec::new();
    for (name, design, _) in planned {
        let set = |key: &str| design.elements().iter().any(|element| element.params.iter().any(|(k, _)| k == key));
        assert!(!set(auto::MIN_LIKENESS) && !set(auto::DETAILS_LAST), "{name}");
        let mut elements = design.elements().to_vec();
        for element in elements.iter_mut().filter(|element| element.automatic) {
            element.params.set(auto::DETAILS_LAST, "true");
        }
        let outcome = in_place(&Design::new(elements, design.settings).unwrap());
        let kept = outcome.diagnostics.iter().any(|said| said.code == Code::AutoThreadedOnceAbove);
        let (thickest, columns) = fabric::thickest(outcome.plan.as_ref().unwrap(), &fabric::columns(design));
        if thickest - columns > rules().auto_thick_cap_fills || thickest > rules().auto_thick_warn_fills + 1e-9 {
            // Above the limit only threaded once within the tolerance, as `SC-W0928` says (REQ-AUTO-215).
            let limit = rules().auto_thick_warn_fills;
            assert!(thickest <= limit + 1e-9 || (kept && thickest <= limit + rules().auto_thread_once_tolerance_fills), "{name}: {thickest}");
            above.push((name.clone(), hundredths(thickest), kept));
        }
    }
    above
}

/// The dogs keep their thin lines at a likeness of 0.85, as by default, and sew their details last, which each
/// shape here turns on since M13.48 turned it off by default (REQ-AUTO-103), and still sew above the cap only
/// where satin columns' top stitches lie (REQ-AUTO-112). Since M13.74 the dogs in 6 threads stay threaded once at
/// 4.07 and 4.18 fills, within the tolerance of one threading above the limit (REQ-AUTO-215): the fills' rows end
/// on lines sewn before them, where the cap can't take them, and `SC-W0928` says so.
/// With every default, their narrow parts sewn as rows (M13.97), each dog sews above the cap on fills alone, as
/// listed here, and the list only shrinks: the roadmap's step M13.96 holds it.
#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_103_digitized_dogs_with_lines_kept_and_details_last_sew_above_the_cap_only_on_satin_columns() {
    let default = |key: &str| auto::AutoParams::SPECS.iter().find(|spec| spec.key == key).map(|spec| spec.default);
    assert_eq!((default(auto::MIN_LIKENESS), default(auto::DETAILS_LAST)), (Some("0.85"), Some("false")));
    // With each automatic column's ends chosen (M13.83, `REQ-AUTO-223`) the running dog in 6 threads sews 3.94 fills, under the limit, where main sewed 4.18.
    let named = |list: &[(&str, f64, bool)]| list.iter().map(|&(name, thickest, kept)| (name.to_string(), thickest, kept)).collect::<Vec<_>>();
    assert_eq!(above_the_cap_with_details_last(planned_in_columns()), named(&[("dog-on-turf-6", 407.0, true)]));
    assert_eq!(above_the_cap_with_details_last(planned()), named(&ROWS_ABOVE_DETAILS_LAST));
}

/// [`ROWS_ABOVE`] with the details sewn last, and whether `SC-W0928` is said for each, as measured with M13.97: every
/// dog sews above the cap on fills alone, and the dog on turf in 9 threads, threaded once, at 4.20 fills, within the
/// tolerance above the warning's limit (REQ-AUTO-215), as `SC-W0928` says. With a move sewn only where its thread
/// is hidden (M13.98) the running dog in 6 threads reads 3.69 where it read 3.51, thicker; that reading was not split
/// by cause. With the pieces sewn as rows keeping their row ends clear (M13.102) the running dog in 6 threads reads
/// 3.70 where it read 3.69, within the noise of a reading, not split by cause.
const ROWS_ABOVE_DETAILS_LAST: [(&str, f64, bool); 4] =
    [("dog-on-turf-6", 376.0, false), ("dog-on-turf-9", 420.0, true), ("dog-running-6", 370.0, false), ("dog-running-9", 378.0, false)];

/// The dogs with details last, as REQ-AUTO-103 sews them: each one's thickest spot in hundredths of a fill and
/// its thread changes, with `auto_thread_once` on, as by default, and whether `SC-W0927` is said, and with it
/// off. Off, the order is the one before M13.63 (REQ-AUTO-186), and each dog sews as main sews it. On, the 2
/// dogs in 6 threads, threaded once, sewed 4.07 and 4.18 fills: they fall back to the order with each line
/// after its fills, which is under the limit, and are threaded 3 times more (REQ-AUTO-189). With the cap's
/// knots by default (M13.73) every dog sews thinner, the threads as before: 3.95, 3.80, 3.96 and 3.83 fills on,
/// and 3.95, 3.76, 3.96 and 3.97 off. With the tolerance of one threading (M13.74, REQ-AUTO-215) the 2 dogs in 6
/// threads, 4.07 and 4.18 fills threaded once, are within 0.25 fills of the limit: they stay threaded once, 6
/// threads with 5 changes, where the guard threaded them 9 times, and `SC-W0928` is said in place of `SC-W0927`.
/// With each automatic column's ends chosen (M13.83, `REQ-AUTO-223`), the running dogs sew 3.94 fills each threaded once, where main sewed 4.18 and 3.83, the threads as
/// before.
/// With the narrow parts sewn as rows (M13.97, `REQ-AUTO-226`), 3.76, 4.20, 3.51 and 3.78 fills on, where they were
/// 4.07, 3.80, 3.94 and 3.94, and 3.76, 3.98, 3.51 and 3.78 off, changing thread 5, 8, 5 and 8 times, where they
/// changed 8, 12, 8 and 11. The dog on turf in 9 threads sews 4.20 threaded once, above the warning's limit, and the
/// guard doesn't plan it again, though off it sews 3.98: the roadmap's step M13.96 holds it.
/// With a move sewn only where its thread is hidden (M13.98, `REQ-AUTO-053`), the running dog in 6 threads sews 3.69
/// on and off where it sewed 3.51, thicker, not split by cause; the others and the threads as before.
/// With the pieces sewn as rows keeping their row ends clear (M13.102), the running dog in 6 threads sews 3.70 on and
/// off, within the noise of a reading, not split by cause.
const DETAILS_LAST: [(&str, f64, usize, bool, f64, usize); 4] = [
    ("dog-on-turf-6", 376.0, 5, false, 376.0, 5),
    ("dog-on-turf-9", 420.0, 8, false, 398.0, 8),
    ("dog-running-6", 370.0, 5, false, 370.0, 5),
    ("dog-running-9", 378.0, 8, false, 378.0, 8),
];

#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_189_dogs_with_details_last_threaded_once_above_the_limit_sew_each_line_after_its_fills() {
    let sewn = |design: &Design, settings: &[(&str, &str)]| {
        let mut elements = design.elements().to_vec();
        for element in elements.iter_mut().filter(|element| element.automatic) {
            for (key, value) in settings {
                element.params.set(*key, *value);
            }
        }
        let outcome = in_place(&Design::new(elements, design.settings).unwrap());
        let plan = outcome.plan.unwrap();
        let said = outcome.diagnostics.iter().any(|said| said.code == Code::AutoThreadedForThickness);
        (hundredths(fabric::thickness(&plan, &fabric::Limits::DEFAULT).fills.value), plan.stats().color_changes, said)
    };
    let found: Vec<(String, f64, usize, bool, f64, usize)> = planned()
        .iter()
        .map(|(name, design, _)| {
            let (on, changes, said) = sewn(design, &[(auto::DETAILS_LAST, "true")]);
            let (off, changed, _) = sewn(design, &[(auto::DETAILS_LAST, "true"), (auto::THREAD_ONCE, "false")]);
            (name.clone(), on, changes, said, off, changed)
        })
        .collect();
    assert_eq!(found, DETAILS_LAST.map(|(name, on, changes, said, off, changed)| (name.to_string(), on, changes, said, off, changed)));
}

/// How often each traced dog's thread changes: as sewn, the fewest that any order has in which each shape
/// sews after what it lies on and each running line after the fills it borders, and one less than its
/// threads, which no order betters. Each change is a rethread by hand on a machine with one needle. Before
/// M13.22 the dogs changed thread 12, 22, 16 and 28 times. Since M13.30 fills the parts whose one satin
/// column would crowd its stitches (REQ-AUTO-068), the dog on turf in 9 threads changes thread 13 times
/// where it changed 12. Traced on 2026-11-16 by sewing each of its 19 crowded parts as a column again: with
/// the parts of the grey shapes `vc:23` and `vc:24` as columns it changes thread 12 times, with 2 parts of a
/// tan and a pale grey shape too, and with no one part. A line sews after the fill it borders (rule 2 of the
/// sewing order), and nothing holds a line back for a column, so each new fill makes the lines of other
/// threads beside it wait for its thread. The search is exact: within the rules, 13 is the fewest. With the
/// ragged thin lines merged into their neighbours (REQ-AUTO-090), fewer lines wait for a fill, and the dog on turf
/// in 9 threads changes thread 12 times again, the running dog in 9 threads 11 times. With each thread threaded
/// once (M13.63) a line sews after its fill only where that costs no thread change, and each dog changes thread
/// one time less than it has threads, which no order betters: each thread is threaded once.
const CHANGES: [(&str, usize, usize); 4] = [("dog-on-turf-6", 5, 5), ("dog-on-turf-9", 8, 8), ("dog-running-6", 5, 5), ("dog-running-9", 8, 8)];

#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_037_digitized_dogs_change_thread_as_seldom_as_their_lines_allow() {
    let found: Vec<(String, usize, usize)> = planned()
        .iter()
        .map(|(name, _, plan)| {
            let threads: std::collections::BTreeSet<Rgb> = plan.blocks.iter().map(|block| block.thread.color).collect();
            (name.clone(), plan.stats().color_changes, threads.len() - 1)
        })
        .collect();
    assert_eq!(found, CHANGES.map(|(name, changes, floor)| (name.to_string(), changes, floor)));
}

/// What each traced dog keeps of its detail (REQ-AUTO-093), as measured on 2026-11-17: its parts, the parts
/// kept and its likeness in thousandths. What is lost is mostly strands of fur and shading that merge as thin
/// lines (REQ-AUTO-090), and on the dog on turf the pale strip above its nose. The case fails when a number
/// changes, so that a change that takes detail away, or puts it back, shows here. Since lines merge only while
/// the picture keeps 0.85 of its likeness by default (REQ-AUTO-095, M13.45), the dogs on turf keep 78 and 87
/// parts, where they kept 75 and 83.
const LIKE: [(&str, usize, usize, f64); 4] =
    [("dog-on-turf-6", 97, 78, 856.0), ("dog-on-turf-9", 111, 87, 829.0), ("dog-running-6", 77, 66, 898.0), ("dog-running-9", 100, 88, 921.0)];

/// What `likeness` keeps, as [`LIKE`] records it.
fn recorded(name: &str, likeness: &likeness::Likeness) -> (String, usize, usize, f64) {
    (name.to_string(), likeness.parts.len(), likeness.parts.iter().filter(|part| part.kept()).count(), (likeness.likeness() * 1000.0).round())
}

#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_094_digitized_dogs_keep_their_likeness_as_recorded() {
    let found: Vec<(String, usize, usize, f64)> = planned()
        .iter()
        .map(|(name, design, plan)| {
            let kept = likeness::likeness(design, plan);
            assert!(kept.likeness() >= LIKENESS, "{name}: {:.3}", kept.likeness());
            recorded(name, &kept)
        })
        .collect();
    assert_eq!(found, LIKE.map(|(name, parts, kept, likeness)| (name.to_string(), parts, kept, likeness)));
}

/// What each traced dog keeps with its thin lines sewn as lines, as before they merged (`auto_fill_uneven`
/// off, REQ-AUTO-090), as measured on 2026-11-17. With details sewn last by default (M13.45), the blocks of the
/// running dog in 9 threads sewed in another order, and it kept 96 parts, where it kept 97. Not traced further.
/// With details last off by default again (M13.48), it keeps 97. With smooth satin edges (M13.58), whose lines
/// open on the outside of their bends, the dogs in 9 threads keep 103 and 94 parts, and 0.905 and 0.965 of
/// their likeness, where they kept 0.947 and 0.983.
/// With a column 0.4 mm under a later column (M13.57), the dogs in 9 threads keep 105 and 95 parts, and 0.924
/// and 0.971 of their likeness.
/// With a column's pull compensation tapered into its points (M13.62), the dog on turf in 9 threads keeps 106
/// parts and 0.933 of its likeness, and the running dog in 6 threads 75 parts and 0.986.
/// With each thread threaded once (M13.63), the blocks sew in another order: the dogs keep 97, 105, 74 and 95
/// parts, and 1.000, 0.960, 0.977 and 0.958 of their likeness. Not traced further.
/// With the cap's knots by default (M13.73), the dog on turf in 6 threads keeps 96 parts and 0.986 of its
/// likeness, and the running dog in 9 threads 0.945. Not traced further.
/// With the tolerance of one threading (M13.74), the dog on turf in 6 threads stays threaded once, where the
/// guard sewed each line after its fills, and keeps 97 parts and all its likeness again, as with M13.63.
/// With each automatic column's ends chosen (M13.83, `REQ-AUTO-223`), the dog on turf in 9 threads keeps 106 parts and 0.963 of its likeness, and the running dog in 6
/// threads 75 and 0.984, where main kept 105 and 0.960, and 74 and 0.977.
/// With the narrow parts sewn as rows (M13.97, `REQ-AUTO-226`), the dogs keep 384 of their 385 parts where they kept
/// 373: the dog on turf in 6 threads 96 of 97 and 0.986 of its likeness, as it did with M13.73, and the other 3
/// every part and all their likeness, where they kept 106, 75 and 95 parts and 0.963, 0.984 and 0.945.
const LINED: [(&str, usize, usize, f64); 4] =
    [("dog-on-turf-6", 97, 96, 986.0), ("dog-on-turf-9", 111, 111, 1000.0), ("dog-running-6", 77, 77, 1000.0), ("dog-running-9", 100, 100, 1000.0)];

#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_093_a_dog_whose_thin_lines_merge_keeps_less_of_its_detail() {
    let found: Vec<(String, usize, usize, f64)> = pictures::dogs()
        .into_iter()
        .map(|(name, design)| {
            let lined = design.elements().iter().cloned().map(|mut element: Element| {
                element.params.set(auto::FILL_UNEVEN, "false");
                element
            });
            let lined = Design::new(lined.collect(), design.settings).unwrap();
            let outcome = in_place(&lined);
            let kept = likeness::likeness(&design, &outcome.plan.unwrap());
            recorded(&name, &kept)
        })
        .collect();
    assert_eq!(found, LINED.map(|(name, parts, kept, likeness)| (name.to_string(), parts, kept, likeness)));
    for ((_, _, merged, _), (name, _, lined, _)) in LIKE.iter().zip(LINED) {
        assert!(lined > *merged, "{name}");
    }
}

/// `REQ-AUTO-169`: under the logo style, a design that ends above the warning's limit where satin columns of
/// automatic shapes lie is told that the photo style fills more of it. The traced dog on turf in 6 threads
/// ends at 4.20 fills under the logo style, measured by M13.57 with its reach, and at 3.99 under the photo
/// style, which is the default, whose warning keeps its hint as it is.
#[test]
#[cfg_attr(debug_assertions, ignore = "release only: CI's perf job runs tests/auto_photos.rs")]
fn req_auto_169_the_logo_style_names_the_photo_style_when_a_design_ends_above_the_limit() {
    let (_, dog) = pictures::dogs().into_iter().find(|(name, _)| name == "dog-on-turf-6").unwrap();
    let logo = auto::rules::PRESETS.iter().find(|preset| preset.name == "logo").unwrap();
    let styled = dog.elements().iter().cloned().map(|mut element: Element| {
        for &(key, value) in logo.values {
            element.params.set(key, value);
        }
        element
    });
    let styled = Design::new(styled.collect(), dog.settings).unwrap();
    let outcome = in_place(&styled);
    let warned = outcome.diagnostics.iter().find(|said| said.code == Code::AutoThick).unwrap();
    let Some(Fix::Hint(hint)) = &warned.fix else { panic!("{warned:?}") };
    assert!(hint.contains("`--style photo`"), "{hint}");
    // Under the photo style no shape leans to satin columns, and no warning names a style.
    let photo = in_place(&dog);
    let named = |said: &stitchcraft_core::Diagnostic| matches!(&said.fix, Some(Fix::Hint(hint)) if hint.contains("`--style photo`"));
    assert!(photo.diagnostics.iter().filter(|said| said.code == Code::AutoThick).all(|said| !named(said)), "{:?}", photo.diagnostics);
}
