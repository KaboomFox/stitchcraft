//! Details sewn before the area round them (`REQ-AUTO-274`, M13.139), so that the area covers the threads that jump from one
//! detail to the next. Design: `docs/src/design/image-to-embroidery.md` › Details sewn first.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]

use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::auto::{DETAILS_FIRST, DETAILS_LAST, digitized};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_engine::{InTurn, PlanOutcome, Two, plan, plan_tidy};
use stitchcraft_plan::{MachineProfile, Rgb, Thread, TrimSupport, profiles};
use stitchcraft_testkit::designs::{BLUE, automatic, fill};

const BLACK: Thread = Thread::new(Rgb::new(20, 20, 20));

/// An automatic area `id` of the box from `(x, y)`, `wide` by `high`.
fn bar(id: &str, (x, y): (f64, f64), (wide, high): (f64, f64), thread: &Thread) -> Element {
    automatic(fill(id, &[&[(x, y), (x + wide, y), (x + wide, y + high), (x, y + high)]], thread, &[]))
}

/// Where a detail lies, and how wide and high it is.
type Spot = ((f64, f64), (f64, f64));

/// A blue ground 60 mm square with black details on it, each a box.
fn ground(details: &[Spot]) -> Vec<Element> {
    let details = details.iter().enumerate().map(|(k, &(at, size))| bar(&format!("d{k}"), at, size, &BLACK));
    std::iter::once(bar("ground", (0.0, 0.0), (60.0, 60.0), &BLUE)).chain(details).collect()
}

/// 2 eyes 5 mm square, 35 mm apart.
fn eyes() -> Vec<Element> {
    ground(&[((10.0, 27.0), (5.0, 5.0)), ((45.0, 27.0), (5.0, 5.0))])
}

fn design(elements: Vec<Element>, set: &[(&str, &str)]) -> Design {
    let set: Vec<(String, String)> = set.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
    Design::new(elements, DesignSettings::default()).unwrap().automatic_with(&set)
}

/// Whether every detail of `elements` sews before the ground, with `set` on every shape; it panics where some do and some don't.
fn first(elements: Vec<Element>, set: &[(&str, &str)]) -> bool {
    let design = design(elements, set);
    let (sewn, _) = digitized(&design, &Budget::DEFAULT);
    let ids: Vec<&str> = sewn.iter().map(|element| element.id.as_str()).collect();
    let ground = ids.iter().position(|id| *id == "ground").unwrap();
    let details: Vec<bool> = ids.iter().enumerate().filter(|(_, id)| id.starts_with('d')).map(|(at, _)| at < ground).collect();
    assert!(!details.is_empty() && details.iter().all(|before| *before == details[0]), "{ids:?}");
    details[0]
}

/// 8 spots 5 mm square: the machine stops to have the 3 longest threads between them cut, and 4 stay loose.
fn spots() -> Vec<Element> {
    ground(&(0..8).map(|k| ((4.0 + 15.0 * f64::from(k % 4), 10.0 + 30.0 * f64::from(k / 4)), (5.0, 5.0))).collect::<Vec<_>>())
}

const ON: (&str, &str) = (DETAILS_FIRST, "true");

#[test]
fn req_auto_274_eyes_sew_before_the_ground_round_them() {
    assert!(first(eyes(), &[ON]));
    assert!(!first(eyes(), &[]), "off by default");
    assert!(!first(eyes(), &[ON, (DETAILS_LAST, "true")]), "last goes before first");
}

#[test]
fn req_auto_274_thin_details_and_small_letters_stay_on_top() {
    // Strokes 0.9 mm wide everywhere stay, and those of 1.1 mm go.
    let strokes = |wide: f64| ground(&[((10.0, 20.0), (wide, 12.0)), ((45.0, 20.0), (wide, 12.0))]);
    assert!(!first(strokes(0.9), &[ON]) && first(strokes(1.1), &[ON]));
    // 3 letters in a row are a word, and 2 are none.
    let letters = |count: u32| ground(&(0..count).map(|k| ((20.0 + 5.0 * f64::from(k), 25.0), (2.0, 6.0))).collect::<Vec<_>>());
    assert!(!first(letters(3), &[ON]) && first(letters(2), &[ON]));
}

#[test]
fn req_auto_274_a_frame_round_the_details_is_no_ground() {
    // A ring 60 mm wide fills less than 0.35 of its box: the spots on the picture's paper inside it lie on nothing.
    let ring = |thick: f64| {
        let (o, i) = (60.0, 60.0 - thick);
        let rings: [&[(f64, f64)]; 2] = [&[(0.0, 0.0), (o, 0.0), (o, o), (0.0, o)], &[(thick, thick), (thick, i), (i, i), (i, thick)]];
        let mut elements = eyes();
        elements[0] = automatic(fill("ground", &rings, &BLUE, &[]));
        elements
    };
    assert!(!first(ring(5.0), &[ON]));
}

#[test]
fn req_auto_274_no_dark_base_layer_shows_through_a_light_ground() {
    let pale = Thread::new(Rgb::new(240, 235, 200));
    let grounded = |thread: &Thread, set: &[(&str, &str)]| {
        let mut elements = spots();
        elements[0] = bar("ground", (0.0, 0.0), (60.0, 60.0), thread);
        let design = design(elements, set);
        let (sewn, _) = digitized(&design, &Budget::DEFAULT);
        sewn.iter().any(|element| element.id.as_str().starts_with("stitchcraft:base"))
    };
    assert!(grounded(&pale, &[]) && !grounded(&pale, &[ON]));
    // Under a ground nearly as dark as the details it stays.
    assert!(grounded(&Thread::new(Rgb::new(60, 40, 40)), &[ON]));
}

#[test]
fn req_auto_274_without_the_base_layer_each_shape_keeps_its_own_settings() {
    // One spot has a length of its own, and every shape sews as it would with no base layer asked for.
    let sewn = |base: &str| {
        let mut elements = spots();
        elements[0] = bar("ground", (0.0, 0.0), (60.0, 60.0), &Thread::new(Rgb::new(240, 235, 200)));
        elements[3].params.set("max_stitch_length_mm", "2.5");
        digitized(&design(elements, &[ON, ("auto_base_layer", base)]), &Budget::DEFAULT).0.into_owned()
    };
    let told = |base: &str| {
        let own = |mut element: Element| {
            element.params.set("auto_base_layer", "");
            (element.id, element.params)
        };
        sewn(base).into_iter().map(own).collect::<Vec<_>>()
    };
    assert_eq!(told("true"), told("false"));
}

#[test]
fn req_auto_274_a_detail_sewn_first_shows_as_wide_as_one_sewn_last() {
    let shows = |set: &[(&str, &str)]| {
        let plan = plan(&design(spots(), set), profiles::REFERENCE, &Budget::DEFAULT).plan.unwrap();
        // Each thread painted 0.4 mm wide on cells of 0.1 mm, the later over the earlier.
        let mut cells = std::collections::BTreeMap::new();
        let cell = |at: f64, k: i32| (at * 10.0).floor() as i32 + k;
        for stitch in plan.sewn_stitches() {
            let steps = (stitch.from.distance(stitch.to) * 10.0).ceil() as u32 + 1;
            for k in 0..=steps {
                let at = stitch.from.lerp(stitch.to, f64::from(k) / f64::from(steps));
                for place in 0..16 {
                    cells.insert((cell(at.x(), place % 4 - 2), cell(at.y(), place / 4 - 2)), plan.blocks[stitch.block].thread.color);
                }
            }
        }
        cells.values().filter(|colour| **colour == BLACK.color).count() as f64
    };
    let (last, first) = (shows(&[]), shows(&[ON]));
    assert!((first / last - 1.0).abs() < 0.12, "{first} {last}");
}

#[test]
fn req_auto_274_one_detail_alone_stays_on_top() {
    // No thread jumps from it to another.
    assert!(!first(ground(&[((25.0, 25.0), (6.0, 6.0))]), &[ON]));
}

/// The PE800, which cuts no jump thread, and a machine that does.
fn planned(elements: Vec<Element>, set: &[(&str, &str)]) -> PlanOutcome {
    plan_tidy(&design(elements, set), profiles::REFERENCE, &Budget::DEFAULT, &InTurn)
}

fn said(outcome: &PlanOutcome) -> Option<String> {
    outcome.diagnostics.iter().find(|said| said.code == Code::AutoDetailsFirst).map(|said| said.message.clone())
}

#[test]
fn diag_sc_i0934_a_picture_with_loose_thread_between_its_spots_sews_them_first() {
    let tidy = planned(spots(), &[]);
    let message = said(&tidy).unwrap();
    assert!(message.contains("0 mm of loose thread shows, and 48 mm with the details sewn last"), "{message}");
    // It is the plan that the setting gives.
    let set = plan(&design(spots(), &[ON]), profiles::REFERENCE, &Budget::DEFAULT);
    assert_eq!(tidy.plan, set.plan);
}

#[test]
fn req_auto_274_the_second_plan_isnt_made_where_the_order_is_told_or_the_machine_cuts_its_jumps() {
    let once = |elements: Vec<Element>, set: &[(&str, &str)], profile: &MachineProfile| {
        let tidy = plan_tidy(&design(elements.clone(), set), profile, &Budget::DEFAULT, &InTurn);
        assert_eq!(said(&tidy), None);
        assert_eq!(tidy, plan(&design(elements, set), profile, &Budget::DEFAULT));
    };
    once(spots(), &[(DETAILS_FIRST, "false")], profiles::REFERENCE);
    once(spots(), &[ON], profiles::REFERENCE);
    once(spots(), &[(DETAILS_LAST, "false")], profiles::REFERENCE);
    let cuts = MachineProfile { trims: TrimSupport::Command, ..profiles::REFERENCE.clone() };
    once(spots(), &[], &cuts);
    // The one thread between 2 eyes is cut at a stop, so none is loose.
    once(eyes(), &[], profiles::REFERENCE);
}

#[test]
fn req_auto_274_a_second_plan_that_saves_no_thread_isnt_kept() {
    // 3 letters in a row are a word, which stays on top, and the thread lies loose between the 2 rows of them.
    let rows: Vec<Spot> = (0..8).map(|k| ((4.0 + 7.0 * f64::from(k % 4), 5.0 + 45.0 * f64::from(k / 4)), (2.0, 6.0))).collect();
    // Between 9 words 98 mm lie loose. A fifth less would save enough, so the second plan is made to its end.
    let word = |k: i32| (3.0 + 20.0 * f64::from(k % 3), 5.0 + 22.0 * f64::from(k / 3));
    let words: Vec<Spot> = (0..27).map(|k| ((word(k / 3).0 + 5.0 * f64::from(k % 3), word(k / 3).1), (2.0, 6.0))).collect();
    for letters in [rows, words] {
        let tidy = planned(ground(&letters), &[]);
        assert_eq!((said(&tidy), tidy), (None, plan(&design(ground(&letters), &[]), profiles::REFERENCE, &Budget::DEFAULT)));
    }
}

/// The second piece of work on a thread of its own, begun before the first.
struct Ahead;

impl Two for Ahead {
    #[allow(clippy::disallowed_methods)] // a test may start a thread
    fn both<A, B: Send>(&self, here: impl FnOnce() -> A, aside: impl FnOnce() -> B + Send) -> (A, Option<B>) {
        let begun = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            let other = scope.spawn(|| {
                begun.wait();
                aside()
            });
            begun.wait();
            std::thread::sleep(std::time::Duration::from_millis(5));
            (here(), other.join().ok())
        })
    }
}

/// The first piece of work alone.
struct Alone;

impl Two for Alone {
    fn both<A, B: Send>(&self, here: impl FnOnce() -> A, _: impl FnOnce() -> B + Send) -> (A, Option<B>) {
        (here(), None)
    }
}

#[test]
fn req_cli_076_2_plans_made_at_once_give_what_they_give_in_turn() {
    // One that keeps its second plan, one that drops it, and one whose thread doesn't show enough for a second.
    for elements in [spots(), ground(&[((10.0, 27.0), (5.0, 5.0)), ((45.0, 27.0), (2.0, 9.0))]), eyes()] {
        let design = design(elements, &[]);
        let by = |two| plan_tidy(&design, profiles::REFERENCE, &Budget::DEFAULT, &two);
        assert_eq!(by(InTurn), plan_tidy(&design, profiles::REFERENCE, &Budget::DEFAULT, &Ahead));
    }
    // A second plan that wasn't made is none: the first sews.
    let design = design(spots(), &[]);
    let alone = plan_tidy(&design, profiles::REFERENCE, &Budget::DEFAULT, &Alone);
    assert_eq!(alone, plan(&design, profiles::REFERENCE, &Budget::DEFAULT));
}
