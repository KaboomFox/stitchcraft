use stitchcraft_params::ParamSet;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{PlanBuilder, Rgb, Thread};

use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// What the Auto effect's defaults hold a design to, with at most `stops` stops.
fn held(stops: u32) -> Held {
    Held { stops, ..Held::of(&ParamSet::new()).unwrap() }
}

/// A plan being laid by hand, in one thread, of the elements `made` and `drawn`.
struct Laid {
    plan: PlanBuilder,
    made: ElementRef,
    drawn: ElementRef,
}

impl Laid {
    fn new() -> Self {
        let mut plan = PlanBuilder::new(Thread::new(Rgb::new(200, 0, 0)));
        let [made, drawn] = ["made", "drawn"].map(|id| plan.element(ElementId::new(id).unwrap()).unwrap());
        Laid { plan, made, drawn }
    }

    /// Jumps to `from` and sews one stitch from there to `to`.
    fn run(&mut self, from: (f64, f64), to: (f64, f64)) -> &mut Self {
        self.run_of(self.made, from, to)
    }

    fn run_of(&mut self, element: ElementRef, from: (f64, f64), to: (f64, f64)) -> &mut Self {
        self.plan.jump(p(from.0, from.1), Provenance::new(element, Role::Travel));
        self.plan.stitch(p(from.0, from.1), Provenance::new(element, Role::Top));
        self.plan.stitch(p(to.0, to.1), Provenance::new(element, Role::Top));
        self
    }

    /// The plan with the stops before its jumps of 10 mm uncovered or more, `most` at the most, and what is said.
    fn stopped(&self, most: u32, budget: &Budget) -> (StitchPlan, Option<Diagnostic>) {
        let mut plan = self.plan.clone().finish();
        let reach = [ElementId::new("made").unwrap()].into_iter().collect();
        let said = added(&mut plan, &held(most), &reach, &Names::default(), REFERENCE, budget);
        (plan, said)
    }

    /// Where the needle is at each stop put in.
    fn stops(&self, most: u32) -> Vec<(f64, f64)> {
        let (plan, said) = self.stopped(most, &Budget::DEFAULT);
        let before = self.plan.clone().finish().stats().stops;
        let stops: Vec<(f64, f64)> =
            plan.stitches().filter(|stitch| stitch.kind == StitchKind::Stop).map(|stitch| (stitch.at.x(), stitch.at.y())).collect();
        assert_eq!(said.is_some(), stops.len() > before);
        stops
    }
}

#[test]
fn req_auto_231_a_jump_of_exactly_the_shortest_length_gets_a_stop() {
    // The stitch sewn on from the jump's end covers its last 0.2 mm.
    let mut exactly = Laid::new();
    exactly.run((0.0, 0.0), (2.0, 0.0)).run((12.2, 0.0), (14.0, 0.0));
    assert_eq!(exactly.stops(3), [(2.0, 0.0)]);
    let mut shorter = Laid::new();
    shorter.run((0.0, 0.0), (2.0, 0.0)).run((12.1, 0.0), (14.0, 0.0));
    assert_eq!(shorter.stops(3), []);
}

#[test]
fn req_auto_231_the_longest_uncovered_jumps_come_first_and_of_equal_ones_the_first_sewn() {
    let mut laid = Laid::new();
    laid.run((0.0, 0.0), (2.0, 0.0)).run((2.0, 12.0), (4.0, 12.0)).run((4.0, 24.0), (6.0, 24.0)).run((6.0, 44.0), (8.0, 44.0));
    assert_eq!(laid.stops(1), [(6.0, 24.0)]);
    assert_eq!(laid.stops(2), [(2.0, 0.0), (6.0, 24.0)]);
    assert_eq!(laid.stops(3), [(2.0, 0.0), (4.0, 12.0), (6.0, 24.0)]);
}

#[test]
fn req_auto_231_a_later_stitch_covers_a_thread_s_width_of_the_way_and_an_earlier_one_none() {
    // The way of 12 mm from (0, 2) to (0, 14). A stitch along it covers its length and half a thread at each end.
    let way = |before: bool, along: (f64, f64), x: f64| {
        let mut laid = Laid::new();
        if before {
            laid.run((x, along.0), (x, along.1));
        }
        laid.run((0.0, 0.0), (0.0, 2.0)).run((0.0, 14.0), (2.0, 14.0));
        if !before {
            laid.run((x, along.0), (x, along.1));
        }
        let (plan, reach) = (laid.plan.finish(), [ElementId::new("made").unwrap()].into_iter().collect());
        let found = uncovered(&plan, &reach, &mut Budget::DEFAULT.meter()).unwrap();
        found.iter().find(|(_, jump)| jump.ends == [p(0.0, 2.0), p(0.0, 14.0)]).unwrap().0
    };
    let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} is not {b}");
    // The stitch from (0, 14) to (2, 14) covers the last 0.2 mm.
    close(way(false, (30.0, 32.0), 0.0), 11.8);
    close(way(false, (5.0, 8.0), 0.0), 11.8 - 3.4);
    // Beside the way it covers as far as half a thread, 0.2 mm.
    assert!(way(false, (5.0, 8.0), 0.19) < 9.0);
    close(way(false, (5.0, 8.0), 0.2), 11.8 - 3.0);
    close(way(false, (5.0, 8.0), 0.21), 11.8);
    // Sewn before the jump it lies under the thread, and covers nothing.
    close(way(true, (5.0, 8.0), 0.0), 11.8);
    // One that only nears the way's far end counts too.
    close(way(false, (0.0, 2.1), 0.0), 11.8 - 0.3);
}

#[test]
fn req_auto_231_a_stop_or_a_thread_change_on_the_way_counts_as_cut_and_a_trim_does_not() {
    let after = |command: fn(&mut PlanBuilder)| {
        let mut laid = Laid::new();
        laid.run((0.0, 0.0), (2.0, 0.0));
        command(&mut laid.plan);
        laid.run((30.0, 0.0), (32.0, 0.0));
        laid
    };
    assert_eq!(after(|_| ()).stops(3), [(2.0, 0.0)]);
    assert_eq!(after(|plan| plan.change_thread(Thread::new(Rgb::new(0, 0, 200)))).stops(3), []);
    // The machine cuts no jump and obeys no trim: the stop goes after the trim, where the needle still is.
    let trimmed = after(|plan| plan.trim(None));
    assert_eq!(trimmed.stops(3), [(2.0, 0.0)]);
    let (plan, _) = trimmed.stopped(3, &Budget::DEFAULT);
    assert_eq!(stitchcraft_plan::invariants::check(&plan, REFERENCE), Vec::new());
    // The design's own stop is the only one, after the last stitch or after a first move of the frame.
    assert_eq!(after(|plan| plan.stop(None)).stops(3), [(2.0, 0.0)]);
    let moved = after(|plan| {
        plan.jump(p(0.0, 40.0), Provenance::new(ElementRef::from_index(0).unwrap(), Role::Travel));
        plan.stop(None);
    });
    assert_eq!(moved.stops(3), [(0.0, 40.0)]);
}

#[test]
fn req_auto_231_a_jump_in_several_moves_gets_one_stop_before_the_first() {
    let mut laid = Laid::new();
    laid.run((0.0, 0.0), (2.0, 0.0));
    laid.plan.jump(p(15.0, 5.0), Provenance::new(laid.made, Role::Travel));
    laid.run((30.0, 0.0), (32.0, 0.0));
    let (plan, _) = laid.stopped(3, &Budget::DEFAULT);
    let kinds: Vec<StitchKind> = plan.stitches().map(|stitch| stitch.kind).collect();
    use StitchKind::{Jump, Normal, Stop};
    assert_eq!(kinds, [Jump, Normal, Normal, Stop, Jump, Jump, Normal, Normal]);
}

#[test]
fn req_auto_231_both_ends_of_the_jump_are_digitizing_s() {
    let mut laid = Laid::new();
    let drawn = laid.drawn;
    laid.run((0.0, 0.0), (2.0, 0.0)).run_of(drawn, (30.0, 0.0), (32.0, 0.0)).run((60.0, 0.0), (62.0, 0.0));
    assert_eq!(laid.stops(3), []);
}

#[test]
fn req_auto_231_no_more_stops_than_the_file_s_colour_changes() {
    // 253 thread changes in a PES file that records 255 leave room for 2 stops of 3.
    let mut laid = Laid::new();
    laid.run((0.0, 0.0), (2.0, 0.0)).run((22.0, 0.0), (24.0, 0.0)).run((54.0, 0.0), (56.0, 0.0)).run((56.0, 40.0), (58.0, 40.0));
    for _ in 0..253 {
        laid.plan.change_thread(Thread::new(Rgb::new(0, 0, 200)));
        laid.run((0.0, 0.0), (2.0, 0.0));
    }
    assert_eq!(laid.stops(3), [(24.0, 0.0), (56.0, 0.0)]);
}

#[test]
fn diag_sc_i0931_a_design_whose_jumps_need_more_work_than_the_budget_gets_no_stop() {
    let mut laid = Laid::new();
    laid.run((0.0, 0.0), (2.0, 0.0)).run((22.0, 0.0), (24.0, 0.0));
    let told = |max_work: u64| laid.stopped(3, &Budget { max_work, ..Budget::DEFAULT });
    let message = "info SC-I0931: No stop was put before a long jump thread: finding them needs more work than the budget allows.";
    // 6 entries, one stitch sewn after the jump, and the 200 points of the way it comes near.
    for short in [5, 6, 7, 206] {
        let (plan, said) = told(short);
        assert_eq!((said.map(|said| said.to_string()).as_deref(), plan.stats().stops), (Some(message), 0), "{short}");
    }
    assert_eq!(told(207).0.stats().stops, 1);
}

#[test]
fn req_auto_231_a_stitch_too_far_from_the_way_to_cover_it_costs_one_unit_of_work() {
    // The way of 20 mm costs 207 units, as above. A stitch in another thread 20 mm beside its middle can't cover it:
    // its 3 entries and one look at it cost 4 more, and none of the way's 200 points is measured against it.
    let mut laid = Laid::new();
    laid.run((0.0, 0.0), (2.0, 0.0)).run((22.0, 0.0), (24.0, 0.0));
    laid.plan.change_thread(Thread::new(Rgb::new(0, 0, 200)));
    laid.run((12.0, 20.0), (14.0, 20.0));
    let stops = |max_work: u64| laid.stopped(3, &Budget { max_work, ..Budget::DEFAULT }).0.stats().stops;
    assert_eq!((stops(210), stops(211)), (0, 1));
}

/// `REQ-AUTO-231`: the boxes that spare a stitch its distance change neither how much of a way shows nor what the work
/// costs: both are as when each stitch's distance is measured, for stitches all round the way and at its very reach.
#[test]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)] // Counts of points on a way of 6 mm.
fn req_auto_231_the_boxes_leave_out_no_stitch_that_covers() {
    let measured = |[from, to]: [Point; 2], later: &[[Point; 2]]| {
        let (length, half, middle) = (from.distance(to), THREAD / 2.0, from.lerp(to, 0.5));
        let steps = (length / STEP).ceil().max(1.0);
        let mut open: Vec<Point> = (0..steps as u32).map(|k| from.lerp(to, (f64::from(k) + 0.5) / steps)).collect();
        let mut spent = 0;
        for &stitch in later {
            spent += 1;
            if apart((middle.x(), middle.y()), stitch) <= (length / 2.0 + half) * (length / 2.0 + half) {
                spent += open.len() as u64;
                open.retain(|at| apart((at.x(), at.y()), stitch) > half * half);
            }
        }
        (open.len() as f64 * length / steps, spent)
    };
    let mut covered = 0;
    for way in [[p(0.0, 0.0), p(6.0, 0.0)], [p(1.0, -2.0), p(-1.5, 3.0)], [p(0.0, 4.0), p(0.0, -1.0)], [p(2.0, 2.0), p(2.0, 2.0)]] {
        for (dx, dy) in [(1.0, 0.0), (0.0, 1.0), (2.0, 1.5), (0.0, 0.0)] {
            let at = |k: i32| f64::from(k) * THREAD / 2.0;
            let later: Vec<[Point; 2]> =
                (-50..=50).flat_map(|i| (-30..=30).map(move |j| (i, j))).map(|(i, j)| [p(at(i), at(j)), p(at(i) + dx, at(j) + dy)]).collect();
            // Each stitch alone, and all of them one after another.
            for some in later.chunks(1).chain([later.as_slice()]) {
                let mut meter = Budget::DEFAULT.meter();
                let (length, spent) = measured(way, some);
                assert_eq!(shows(way, some, &mut meter).unwrap().to_bits(), length.to_bits(), "{way:?} under {:?}", some[0]);
                assert_eq!(Budget::DEFAULT.max_work - meter.work_left(), spent, "{way:?} under {:?}", some[0]);
                covered += usize::from(length < way[0].distance(way[1]) - 0.05);
            }
        }
    }
    assert!(covered > 1000, "{covered}");
}
