//! Threads changed in a plan written here, one entry at a time.

use stitchcraft_core::{ElementId, Point};
use stitchcraft_plan::palette::BROTHER_PEC;
use stitchcraft_plan::{ElementRef, invariants, profiles};

use super::*;

const RED: Rgb = Rgb::new(0xc0, 0, 0);
const BLUE: Rgb = Rgb::new(0, 0, 0xc0);
const GREEN: Rgb = Rgb::new(0, 0xc0, 0);

/// A plan that sews 2 stitches of 2 mm in each of `threads`, 10 mm further each time, and cuts the thread after those of `cut`.
fn plan(threads: &[Rgb], cut: &[usize]) -> StitchPlan {
    let element = ElementRef::from_index(0).unwrap();
    let block = |(at, rgb): (usize, &Rgb)| {
        let entry =
            |x: usize, kind, role| Stitch { at: Point::new((at * 10 + x) as f64, 0.0).unwrap(), kind, origin: Provenance::new(element, role) };
        let mut stitches = vec![entry(0, StitchKind::Jump, Role::Travel)];
        stitches.extend([0, 2, 4].map(|x| entry(x, StitchKind::Normal, Role::Top)));
        stitches.extend(cut.contains(&at).then(|| entry(4, StitchKind::Trim, Role::Command)));
        ColorBlock { thread: Thread::new(*rgb), stitches }
    };
    StitchPlan { blocks: threads.iter().enumerate().map(block).collect(), elements: vec![ElementId::new("svg:a").unwrap()] }
}

fn change(from: Rgb, to: Rgb) -> Change {
    Change { from: From::Color(from), to: Thread::new(to) }
}

fn colours(plan: &StitchPlan) -> Vec<Rgb> {
    plan.blocks.iter().map(|block| block.thread.color).collect()
}

#[test]
fn req_cli_068_every_thread_of_the_colour_is_changed_and_no_stitch_is() {
    let before = plan(&[RED, BLUE, RED], &[]);
    let (after, said) = rethreaded(before.clone(), &[change(RED, GREEN)], TrimSupport::None);
    assert_eq!((colours(&after), said), (vec![GREEN, BLUE, GREEN], Vec::new()));
    assert!(before.blocks.iter().zip(&after.blocks).all(|(before, after)| before.stitches == after.stitches));
    // Without a change a plan is what it was, a thread twice in a row and all.
    let twice = plan(&[RED, RED], &[]);
    assert_eq!(rethreaded(twice.clone(), &[], TrimSupport::None), (twice, Vec::new()));
}

#[test]
fn req_cli_068_threads_that_become_one_stay_on_the_machine_and_are_cut_between() {
    let sewn = [StitchKind::Jump, StitchKind::Normal, StitchKind::Normal, StitchKind::Normal];
    // The first ends uncut, or cut already. A machine that makes no trim cuts at a stop.
    for (cut, trims, between) in [
        (&[][..], TrimSupport::Command, &[StitchKind::Trim][..]),
        (&[0], TrimSupport::Command, &[StitchKind::Trim]),
        (&[], TrimSupport::None, &[StitchKind::Stop]),
        (&[0], TrimSupport::None, &[StitchKind::Trim, StitchKind::Stop]),
    ] {
        let (after, _) = rethreaded(plan(&[RED, BLUE, GREEN], cut), &[change(BLUE, RED)], trims);
        assert_eq!(colours(&after), [RED, GREEN]);
        let kinds: Vec<StitchKind> = after.blocks[0].stitches.iter().map(|entry| entry.kind).collect();
        assert_eq!(kinds, [&sewn[..], between, &sewn[..]].concat(), "{cut:?}, {trims:?}");
        assert_eq!(invariants::check(&after, profiles::REFERENCE), []);
        // No thread runs from one to the other.
        assert!(after.sewn_stitches().iter().all(|sewn| sewn.length() == 2.0));
    }
}

#[test]
fn req_cli_068_each_change_is_made_to_what_the_one_before_left() {
    let (after, said) = rethreaded(plan(&[RED, BLUE], &[]), &[change(RED, GREEN), change(GREEN, BLUE), change(BLUE, RED)], TrimSupport::None);
    assert_eq!((colours(&after), said.len()), (vec![RED], 0));
}

#[test]
fn diag_sc_w0507_a_colour_that_nothing_sews_is_said_with_those_that_do() {
    let before = plan(&[RED, BLUE, RED], &[]);
    let (after, said) = rethreaded(before.clone(), &[change(GREEN, RED)], TrimSupport::None);
    assert_eq!(after, before);
    let [said] = &said[..] else { panic!("{said:?}") };
    assert_eq!(said.to_string(), "warning SC-W0507: No thread is #00c000, so none was changed to #c00000. The design sews in #c00000, #0000c0.");
}

#[test]
fn req_cli_068_a_thread_is_named_or_given_by_its_colour() {
    let read = |text: &str| asked(text).unwrap().on(&BROTHER_PEC).map_err(|Unchosen::Usage(why)| why);
    assert_eq!(read("#C00000 = #00c000").unwrap(), change(RED, GREEN));
    let named = read("#c00000=prussian blue").unwrap();
    let entry = colours::threads(&BROTHER_PEC).find(|entry| entry.name == "Prussian Blue").unwrap();
    assert_eq!(named.to, Thread::named(entry.color, "Prussian Blue"));
    let unknown = on(&[asked("#c00000=prussian red").unwrap()], &BROTHER_PEC).unwrap_err();
    assert!(unknown.starts_with("--thread prussian red: ") && unknown.contains("Prussian Blue"), "{unknown}");
    for wrong in ["", "#c00000", "red=#00c000", "1,2=#00c000", "#c00000=1,2", "#c00000=", "#c0=#00c000", "0=#00c000", "-1=#00c000"] {
        assert!(asked(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn req_cli_068_a_setting_carries_a_change_with_the_thread_s_name() {
    let changes = [change(RED, GREEN), Change { from: From::Place(12), to: Thread::named(RED, "Deep Red 5") }];
    let mut rules: Vec<(String, String)> = changes.iter().map(Change::rule).collect();
    assert_eq!(rules[1].1, "12=#c00000 Deep Red 5");
    rules.insert(0, ("--turn".to_string(), "90".to_string()));
    assert_eq!(among(&rules), changes);
}

#[test]
fn req_cli_068_a_thread_is_changed_by_its_place_in_the_list_and_its_stops_go_with_it() {
    let mut before = plan(&[RED, BLUE, RED], &[]);
    // The red one stops once, so the list has red, red, blue and red.
    let at = before.blocks[0].stitches.last().unwrap().at;
    let origin = Provenance { element: None, role: Role::Command };
    before.blocks[0].stitches.insert(4, Stitch { at, kind: StitchKind::Stop, origin });
    let place = |place: usize| Change { from: From::Place(place), to: Thread::new(GREEN) };
    for (at, sews) in [(1, [GREEN, BLUE, RED]), (2, [GREEN, BLUE, RED]), (3, [RED, GREEN, RED]), (4, [RED, BLUE, GREEN])] {
        let (after, said) = rethreaded(before.clone(), &[place(at)], TrimSupport::None);
        assert_eq!((colours(&after), said.len()), (sews.to_vec(), 0), "{at}");
    }
    let (after, said) = rethreaded(before.clone(), &[place(5)], TrimSupport::None);
    assert_eq!(after, before);
    assert!(said[0].to_string().starts_with("warning SC-W0507: No thread is number 5, so none was changed to #00c000."), "{said:?}");
    // The places are the design's, whatever a change before them left.
    let (after, _) = rethreaded(before, &[place(1), Change { from: From::Place(3), to: Thread::new(RED) }], TrimSupport::None);
    assert_eq!(colours(&after), [GREEN, RED]);
}
