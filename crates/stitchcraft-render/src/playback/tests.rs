use stitchcraft_core::{Budget, Point};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{PlanBuilder, Provenance, Role, Thread};

use super::*;

const TOP: Provenance = Provenance::plan(Role::Top);

fn at(x: i32, y: i32) -> Point {
    Point::from_tenths(x, y)
}

/// 2 stitches in red, a trim, a jump and a stitch, a stop and a stitch, and then a stitch in a blue without a name.
fn small() -> StitchPlan {
    let mut plan = PlanBuilder::new(Thread::named(Rgb::new(200, 0, 0), "Red"));
    plan.jump(at(-10, 5), TOP);
    plan.stitch(at(-10, 5), TOP);
    plan.stitch(at(20, 5), TOP);
    plan.trim(None);
    plan.jump(at(60, 5), TOP);
    plan.stitch(at(60, 5), TOP);
    plan.stop(None);
    plan.stitch(at(60, 15), TOP);
    plan.change_thread(Thread::new(Rgb::new(0, 0, 160)));
    plan.stitch(at(0, 0), TOP);
    plan.finish()
}

fn played(plan: &StitchPlan, trims: TrimSupport) -> Playback {
    Playback::of(plan, trims, &mut Budget::DEFAULT.meter()).unwrap()
}

#[test]
fn req_rnd_008_a_playback_is_every_needle_hole_in_the_order_it_sews() {
    let playback = played(&small(), TrimSupport::Command);
    let steps: Vec<_> = playback.steps.iter().map(|step| ((step.at.x, step.at.y), step.arrival)).collect();
    let [cut, sewn] = [Arrival::Cut, Arrival::Sewn];
    assert_eq!(steps, [((-10, 5), cut), ((20, 5), sewn), ((60, 5), cut), ((60, 15), cut), ((0, 0), cut)]);
    // A machine that doesn't cut at a trim carries the thread, as the picture shows it.
    assert_eq!(played(&small(), TrimSupport::None).steps[2].arrival, Arrival::Loose);
    let scene = Scene::of(&small(), TrimSupport::None, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(scene.holes.len(), playback.steps.len());
    let threads: Vec<_> = playback.threads.iter().map(|thread| (thread.name.as_str(), thread.stop, thread.from)).collect();
    assert_eq!(threads, [("Red", false, 0), ("Red", true, 3), ("dark blue", false, 4)]);
}

#[test]
fn req_rnd_008_threads_that_sew_nothing_are_left_out() {
    let mut plan = PlanBuilder::new(Thread::named(Rgb::new(1, 2, 3), "First"));
    plan.stop(None);
    plan.stitch(at(0, 0), TOP);
    plan.change_thread(Thread::named(Rgb::new(9, 9, 9), "Unused"));
    plan.jump(at(5, 5), TOP);
    plan.change_thread(Thread::named(Rgb::new(4, 5, 6), "Last"));
    plan.stitch(at(5, 5), TOP);
    plan.stop(None);
    let playback = played(&plan.finish(), TrimSupport::Command);
    let threads: Vec<_> = playback.threads.iter().map(|thread| (thread.name.as_str(), thread.stop, thread.from)).collect();
    assert_eq!(threads, [("First", false, 0), ("Last", false, 1)]);
    assert_eq!(played(&PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0))).finish(), TrimSupport::Command), Playback::default());
}

#[test]
fn req_rnd_008_the_json_gives_each_step_from_the_one_before() {
    assert_eq!(
        played(&small(), TrimSupport::Command).json(REFERENCE),
        "{\"minutes\":1,\"threads\":[{\"color\":\"#c80000\",\"name\":\"Red\",\"stop\":false,\"from\":0,\"metres\":0.07},{\"color\":\"#c80000\",\"name\":\"Red\",\"stop\":true,\"from\":3,\"metres\":0.00},\
         {\"color\":\"#0000a0\",\"name\":\"dark blue\",\"stop\":false,\"from\":4,\"metres\":0.03}],\
         \"steps\":[-10,5,2,30,0,0,40,0,2,0,10,2,-60,-15,2]}"
    );
}

#[test]
fn req_rnd_008_the_page_holds_everything_it_needs_and_no_name_breaks_out_of_it() {
    let mut playback = played(&small(), TrimSupport::Command);
    playback.threads[0].name = "</script><b>\"\\ {{script}} \u{1F9F5}\u{2028}".to_string();
    let page = playback.page("</title><script>alert(1)</script> {{data}} & \"mine\"", REFERENCE);
    // Its own places are filled, and a design's text that reads like one stays the design's text.
    assert_eq!((page.matches(TITLE).count(), page.matches(PLAYER).count()), (0, 1));
    assert_eq!((page.matches(SCRIPT).count(), page.matches(DATA).count()), (1, page.matches("{{data}} &amp;").count()));
    assert!(page.contains(&playback.json(REFERENCE)));
    // The page's own 2 scripts, and no other.
    assert_eq!((page.matches("<script").count(), page.matches("</script>").count(), page.matches("<b>").count()), (2, 2, 0));
    assert!(page.contains("&lt;/title&gt;&lt;script&gt;alert(1)&lt;/script&gt;") && page.contains("&amp; &quot;mine&quot;"));
    assert!(page.contains("\\u003c/script\\u003e\\u003cb\\u003e\\u0022\\u005c ") && page.contains("\u{1F9F5}\\u2028"));
    // It asks for nothing from anywhere, and its policy refuses it.
    assert!(page.contains("default-src 'none'"));
    for reaching in ["http:", "https:", "//cdn", "fetch(", "XMLHttp", "WebSocket", "@import", "url(", "src="] {
        assert!(!page.contains(reaching), "the page holds {reaching}");
    }
}

#[test]
fn req_rnd_010_the_time_a_design_takes_is_counted_in_whole_minutes() {
    let sews = |stitches: i32| {
        let mut plan = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
        for place in 0..stitches {
            plan.stitch(at(place % 40, 0), TOP);
        }
        played(&plan.finish(), TrimSupport::Command).minutes(REFERENCE)
    };
    assert_eq!([0, 1, 650, 651, 6500].map(sews), [0, 1, 1, 2, 10]);
}

#[test]
fn req_rnd_008_a_playback_is_charged_for() {
    let mut few = Budget { max_work: 9, ..Budget::DEFAULT }.meter();
    assert!(Playback::of(&small(), TrimSupport::Command, &mut few).is_err(), "9 entries, each looked at twice");
}

#[test]
fn req_rnd_009_a_design_until_a_stitch_is_what_lies_on_the_fabric_by_then() {
    let whole = played(&small(), TrimSupport::Command);
    for last in 0..=7 {
        let until = played(&sewn_until(&small(), last), TrimSupport::Command);
        let there = last.min(5);
        assert_eq!(until.steps, whole.steps[..there], "until {last}");
        // The last of them is sewn only so far, so less of it is taken.
        let on = |playback: &Playback| playback.threads.iter().map(|thread| Threading { metres: 0.0, ..thread.clone() }).collect::<Vec<_>>();
        assert_eq!(on(&until), on(&whole).into_iter().filter(|thread| thread.from < there).collect::<Vec<_>>(), "until {last}");
    }
    // A trim after the last stitch is still to come.
    assert_eq!(sewn_until(&small(), 5), small());
}
