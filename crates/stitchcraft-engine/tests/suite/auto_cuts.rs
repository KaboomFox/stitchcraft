//! The threads between letters that the machine cuts (`REQ-AUTO-286`, `SC-I0939`): on one that cuts jumps longer than 5 mm the
//! letters of a word end and start farther apart than that. The rule's own steps are in `src/auto/openings/cuts/tests.rs`.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, Mm, Point};
use stitchcraft_engine::auto::expand;
use stitchcraft_engine::design::{Design, DesignSettings, Element, Segment, Shape};
use stitchcraft_engine::{PlanOutcome, plan};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{MachineProfile, StitchKind, Thread, TrimSupport};
use stitchcraft_testkit::designs::{BLUE, RED, fill, in_rows, letter, on_the_edge};

/// `elements` planned for the reference machine if it trimmed as `trims` says.
fn on(elements: &[Element], trims: TrimSupport) -> PlanOutcome {
    let design = Design::new(elements.to_vec(), DesignSettings::default()).unwrap();
    plan(&design, &MachineProfile { trims, ..REFERENCE.clone() }, &Budget::DEFAULT)
}

/// The machine that cuts jumps longer than 5 mm.
const CUTS: TrimSupport = TrimSupport::LongJumps(Mm::from_tenths(50));

/// A word of `letters`, `high` mm tall with strokes `wide` mm wide, `gap` mm apart, with `params` in `thread`.
fn word(letters: &str, (high, wide, gap): (f64, f64, f64), params: &[(&str, &str)], thread: &Thread) -> Vec<Element> {
    let place = |(at, name): (usize, char)| {
        let points: Vec<_> = letter(name, high, wide).into_iter().map(|(x, y)| (x + at as f64 * (0.6 * high + gap), y)).collect();
        on_the_edge(in_rows(fill(&format!("{name}{at}"), &[&points], thread, params)))
    };
    letters.chars().enumerate().map(place).collect()
}

/// `element`, a letter, moved `by` mm to the right.
fn moved(element: &Element, by: f64) -> Element {
    let Shape::Fill { path, .. } = &element.shape else { panic!("a letter is a fill") };
    let ring = &path.subpaths[0];
    let corners =
        std::iter::once(ring.start).chain(ring.segments.iter().filter_map(|side| if let Segment::Line(to) = side { Some(*to) } else { None }));
    let points: Vec<_> = corners.map(|p| (p.x() + by, p.y())).collect();
    on_the_edge(in_rows(fill(element.id.as_str(), &[&points], &element.thread, &[])))
}

/// How long each jump of `outcome`'s plan is, from the needle point it leaves to the one it reaches, but for the first.
fn jumps(outcome: &PlanOutcome) -> Vec<f64> {
    let mut found = Vec::new();
    let mut from: Option<Point> = None;
    let stitches: Vec<_> = outcome.plan.as_ref().unwrap().blocks.iter().flat_map(|block| &block.stitches).collect();
    for pair in stitches.windows(2) {
        match (pair[0].kind == StitchKind::Jump, pair[1].kind == StitchKind::Jump) {
            (false, true) => from = Some(pair[0].at),
            (true, false) => found.extend(from.take().map(|from| from.distance(pair[0].at))),
            _ => {}
        }
    }
    found
}

/// What `outcome` says of the threads that the machine cuts.
fn said(outcome: &PlanOutcome) -> Option<String> {
    outcome.diagnostics.iter().find(|said| said.code == Code::AutoLettersCut).map(|said| said.message.clone())
}

#[test]
fn req_auto_286_the_machine_cuts_the_thread_between_letters() {
    let letters = word("HTHEH", (6.0, 1.0, 1.6), &[], &BLUE);
    // Sewn on at the foot, on a machine that cuts nothing. Cut, each is a jump that the machine takes for one to cut.
    assert_eq!(jumps(&on(&letters, TrimSupport::None)), Vec::<f64>::new());
    let cut = jumps(&on(&letters, CUTS));
    assert!(cut.len() == 4 && cut.iter().all(|long| *long > 5.0 && *long < 9.0), "{cut:?}");
    // One that obeys a trim command sews as before.
    assert_eq!(jumps(&on(&letters, TrimSupport::Command)), Vec::<f64>::new());
}

#[test]
fn req_auto_286_large_letters_end_with_their_edge_and_so_does_the_layer_under_them() {
    // Strokes 5 mm wide sew as a fill with its edge line after it, over a layer of its own.
    let letters = word("HTHEH", (24.0, 5.0, 3.0), &[], &BLUE);
    let before = jumps(&on(&letters, TrimSupport::None));
    assert!(before.iter().filter(|long| **long < 5.0).count() >= 3, "{before:?}");
    let cut = jumps(&on(&letters, CUTS));
    assert!(cut.len() >= 6 && cut.iter().all(|long| *long > 5.0), "{cut:?}");
}

#[test]
fn req_auto_286_low_letters_stay_joined_where_a_thread_can_be_sewn() {
    let cut = |high: f64, gap: f64| {
        let found = jumps(&on(&word("HHH", (high, 0.7, gap), &[], &BLUE), CUTS));
        found.iter().filter(|long| **long > 5.0).count()
    };
    // They sew 0.2 mm higher than drawn.
    assert_eq!((cut(3.7, 1.6), cut(3.9, 1.6)), (0, 2));
    // Too far apart to sew on they are 2 jumps already, and cut.
    assert_eq!(cut(3.7, 2.8), 2);
}

#[test]
fn req_auto_286_only_the_letters_of_a_word_are_parted() {
    let changed = |letters: Vec<Element>| on(&letters, CUTS).plan != on(&letters, TrimSupport::Command).plan;
    let size = (6.0, 1.0, 1.6);
    assert!(changed(word("HHH", size, &[], &BLUE)));
    // 2 letters alone, letters that all but touch, and a word with `auto_join_letters` off.
    assert!(!changed(word("HH", size, &[], &BLUE)));
    assert!(!changed(word("HHH", (6.0, 1.0, 0.4), &[], &BLUE)));
    assert!(!changed(word("HHH", size, &[("auto_join_letters", "false")], &BLUE)));
    // The thread changes between the 2 words of 2 threads, and only within each is there one to cut.
    let mut threads = word("HHHHHH", size, &[], &BLUE);
    threads.iter_mut().skip(3).for_each(|letter| letter.thread = RED);
    assert!(said(&on(&threads, CUTS)).unwrap().starts_with("4 threads"));
}

#[test]
fn req_auto_286_an_expanded_word_keeps_its_places() {
    let design = Design::new(word("HTHEH", (6.0, 1.0, 1.6), &[], &BLUE), DesignSettings::default()).unwrap();
    let machine = MachineProfile { trims: CUTS, ..REFERENCE.clone() };
    let (expanded, _) = expand(&design, &machine, &Budget::DEFAULT).unwrap();
    assert_eq!(
        plan(&expanded, &machine, &Budget::DEFAULT).plan.map(|plan| plan.blocks),
        plan(&design, &machine, &Budget::DEFAULT).plan.map(|plan| plan.blocks)
    );
}

#[test]
fn diag_sc_i0939_says_what_to_set_the_machine_to() {
    let letters = word("HHH", (6.0, 1.0, 1.6), &[], &BLUE);
    let message = "2 threads between letters are left for the machine to cut. Turn its trimming of jump stitches on, and set the length it trims \
                   from to 5 mm.";
    assert_eq!(said(&on(&letters, CUTS)).as_deref(), Some(message));
    assert_eq!(said(&on(&letters, TrimSupport::None)), None);
    // Nothing is said of a machine that cuts and has no thread between letters to cut.
    assert_eq!(said(&on(&letters[..2], CUTS)), None);
    // The third letter all but touches the second.
    let near = word("HHH", (6.0, 1.0, 0.4), &[], &BLUE);
    let one = [letters[0].clone(), letters[1].clone(), moved(&near[2], 1.2)];
    assert!(said(&on(&one, CUTS)).unwrap().starts_with("1 thread between letters is left"));
}
