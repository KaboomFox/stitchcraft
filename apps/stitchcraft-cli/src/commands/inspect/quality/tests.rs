use stitchcraft_core::{Budget, Point};
use stitchcraft_plan::profiles::{BROTHER_PE800_4X4, BROTHER_PE800_5X7};
use stitchcraft_plan::{ColorBlock, Provenance, Rgb, Role, Stitch, Thread};

use super::*;

fn at(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// A plan of one thread, each entry a kind at a point.
fn plan(entries: &[(StitchKind, f64, f64)]) -> StitchPlan {
    let stitches = entries.iter().map(|&(kind, x, y)| Stitch { at: at(x, y), kind, origin: Provenance::plan(Role::Top) }).collect();
    StitchPlan { blocks: vec![ColorBlock { thread: Thread::new(Rgb::new(0, 0, 0)), stitches }], elements: Vec::new() }
}

/// Normal stitches along x at each of `xs`.
fn along(xs: &[f64]) -> StitchPlan {
    plan(&xs.iter().map(|x| (StitchKind::Normal, *x, 0.0)).collect::<Vec<_>>())
}

fn judged(plan: &StitchPlan, profile: Option<&MachineProfile>, judge: &Judge) -> Quality {
    Quality::of(plan, profile, judge, &mut Budget::DEFAULT.meter()).unwrap()
}

fn judge() -> Judge {
    Judge::defaults().unwrap()
}

/// The lengths 0.5, 0 (in place), 2, 3, 12 (the profile's longest), 12.5, 0.1, 0.3 (its shortest) and 0.25.
/// The work [`lengths_plan`] is judged in.
const NEEDED: u64 = 1188;

fn lengths_plan() -> StitchPlan {
    along(&[0.0, 0.5, 0.5, 2.5, 5.5, 17.5, 30.0, 30.1, 30.4, 30.65])
}

#[test]
fn req_fmt_013_the_judge_is_the_registry_s_defaults() {
    let judge = judge();
    assert_eq!(judge, Judge { limit: 4.0, cap: 3.25, collapse: 3.0 });
    assert_eq!(judge.collapse, DesignSettings::COLLAPSE_LEN.get());
    let rules = stitchcraft_engine::auto::AutoParams::SPECS;
    assert!(rules.iter().any(|spec| spec.key == THICK_WARN_FILLS && spec.default == "4"));
}

#[test]
fn req_fmt_013_lengths_are_counted_from_the_stitches_that_lay_thread() {
    let quality = judged(&lengths_plan(), Some(&BROTHER_PE800_5X7), &judge());
    // 10 entries: the first lays no thread.
    let lengths = quality.lengths.as_ref().unwrap();
    assert_eq!((lengths.count, lengths.in_place, lengths.under_1mm), (9, 1, 4));
    // Sorted: 0.1, 0.25, 0.3, 0.5, 2, 3, 12, 12.5. The median is the 4th by nearest rank, the 95th
    // percentile the 8th.
    assert!((lengths.shortest - 0.1).abs() < 1e-9, "{lengths:?}");
    assert!((lengths.median - 0.5).abs() < 1e-9, "{lengths:?}");
    assert!((lengths.p95 - 12.5).abs() < 1e-9, "{lengths:?}");
    assert!((lengths.longest - 12.5).abs() < 1e-9, "{lengths:?}");
    // 12 mm and 0.3 mm are within the limits; 0.25 mm is lock-sized, 0.1 mm isn't.
    let outside = quality.outside.as_ref().unwrap();
    assert_eq!(*outside, Outside { profile: "brother-pe800-5x7".into(), min: 0.3, max: 12.0, shorter: 2, lock_sized: 1, longer: 1 });
    let holds = |id: &str| quality.hoops.contains(&id);
    assert!(holds("brother-pe800-5x7") && holds("brother-pe800-4x4") && !holds("brother-pe800-small"), "{:?}", quality.hoops);
    assert_eq!(quality.stats.stitches, 10);
}

#[test]
fn req_fmt_013_a_length_at_a_limit_less_its_rounding_is_within_it() {
    // A single stitch of `length`, from 0: its length is exactly `length`.
    let one = |length: f64| judged(&along(&[0.0, length]), Some(&BROTHER_PE800_5X7), &judge());
    assert_eq!(one(0.3 - SAME).outside.unwrap().shorter, 0);
    assert_eq!(one(0.3 - 2.0 * SAME).outside.unwrap().shorter, 1);
    assert_eq!(one(12.0 + SAME).outside.unwrap().longer, 0);
    assert_eq!(one(12.0 + 2.0 * SAME).outside.unwrap().longer, 1);
    assert_eq!(one(SHORT_MM - SAME).lengths.unwrap().under_1mm, 0);
    assert_eq!(one(SHORT_MM - 2.0 * SAME).lengths.unwrap().under_1mm, 1);
}

#[test]
fn req_fmt_013_percentiles_go_by_nearest_rank() {
    // 20 lengths 1 to 20 mm: the median is the 10th, the 95th percentile the 19th.
    let xs: Vec<f64> = (0..=20).map(|n| f64::from(n * (n + 1) / 2)).collect();
    let lengths = judged(&along(&xs), None, &judge()).lengths.unwrap();
    assert_eq!((lengths.count, lengths.median, lengths.p95, lengths.longest, lengths.shortest), (20, 10.0, 19.0, 20.0, 1.0));
    assert_eq!(lengths.under_1mm, 0);
    // Exactly 1 mm is not shorter than 1 mm.
    assert_eq!(judged(&along(&[0.0, 0.999, 1.999]), None, &judge()).lengths.unwrap().under_1mm, 1);
}

#[test]
fn req_fmt_013_a_file_of_stitches_in_place_has_lengths_of_none_and_no_thickness() {
    let quality = judged(&along(&[2.0, 2.0, 2.0]), Some(&BROTHER_PE800_5X7), &judge());
    assert_eq!(quality.lengths, Some(Lengths { count: 2, in_place: 2, shortest: 0.0, median: 0.0, p95: 0.0, longest: 0.0, under_1mm: 0 }));
    assert_eq!(quality.outside.as_ref().map(|o| (o.shorter, o.longer)), Some((0, 0)));
    assert!(
        quality.describe(&judge()).starts_with("  lengths   2 stitches in place, none that moves\n            0 longer than 12 mm"),
        "{}",
        quality.describe(&judge())
    );
    let nothing = judged(&along(&[2.0]), Some(&BROTHER_PE800_5X7), &judge());
    assert_eq!((nothing.lengths, nothing.outside, nothing.thick), (None, None, None));
    assert_eq!(nothing.hoops.len(), profiles::BUILTIN.len());
    let empty = judged(&StitchPlan::default(), None, &judge());
    assert_eq!((empty.extent, empty.hoops.len(), empty.travel.moves), (None, 0, 0));
}

#[test]
fn req_fmt_013_travel_is_each_run_of_jumps_measured_straight() {
    use StitchKind::{Jump, Normal, Trim};
    let entries = [
        (Normal, 0.0, 0.0),
        (Normal, 1.0, 0.0),
        (Jump, 1.0, 3.0),
        (Jump, 1.0, 10.0),
        (Normal, 1.0, 10.0),
        (Trim, 1.0, 10.0),
        (Jump, 3.0, 10.0),
        (Normal, 3.0, 10.0),
        (Jump, 3.0, 13.0),
    ];
    let travel = judged(&plan(&entries), None, &judge()).travel;
    // 10 mm, then 2 mm and 3 mm, both within the collapse length of 3 mm.
    assert_eq!(travel, Travel { moves: 3, total: 15.0, longest: 10.0, within_collapse: 2, nowhere: 0 });
    // A run at the start begins where the machine starts, and a trim among its jumps doesn't end it.
    let first = judged(&plan(&[(Jump, 3.0, 0.0), (Trim, 3.0, 0.0), (Jump, 3.0, 4.0), (Normal, 3.0, 4.0)]), None, &judge()).travel;
    assert_eq!(first, Travel { moves: 1, total: 5.0, longest: 5.0, within_collapse: 0, nowhere: 0 });
    let tighter = Judge { collapse: 2.0, ..judge() };
    assert_eq!(judged(&plan(&entries), None, &tighter).travel.within_collapse, 1);
}

#[test]
fn req_fmt_013_thickness_is_the_engine_s_measure_of_the_stitches() {
    // A fill of rows 0.25 mm apart, sewn twice: about 2 fills.
    let mut entries = Vec::new();
    for pass in 0..2 {
        for row in 0..24 {
            let y = f64::from(row) * 0.25;
            let (from, to) = if (row + pass) % 2 == 0 { (0.0, 6.0) } else { (6.0, 0.0) };
            entries.extend([(StitchKind::Normal, from, y), (StitchKind::Normal, f64::midpoint(from, to), y), (StitchKind::Normal, to, y)]);
        }
    }
    let plan = plan(&entries);
    let measured = Thickness::of(&plan, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let most = measured.most(Measure::Fills);
    let judge = Judge { limit: most.value, cap: most.value, ..judge() };
    let thick = judged(&plan, None, &judge).thick.unwrap();
    assert_eq!((thick.thickest, thick.at), (most.value, most.at));
    let over = measured.over(Measure::Fills, most.value, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!((thick.area, thick.pieces), (over.area, over.pieces));
    let values = measured.values(Measure::Fills);
    let covered = values.iter().filter(|v| **v > 0.0).count();
    let at_most = values.iter().filter(|v| **v >= most.value).count();
    assert!(at_most > 0);
    assert_eq!(thick.share_at_cap, at_most as f64 / covered as f64);
    // Above the thickest spot nothing is at the cap.
    let higher = Judge { cap: most.value + 0.01, ..judge };
    assert_eq!(judged(&plan, None, &higher).thick.unwrap().share_at_cap, 0.0);
}

#[test]
fn req_fmt_013_every_step_charges_the_meter() {
    let plan = lengths_plan();
    let fits = |work: u64| Quality::of(&plan, None, &judge(), &mut Budget { max_work: work, ..Budget::DEFAULT }.meter()).is_ok();
    // Each charge in turn is the one that runs out, as the work given grows to what is needed.
    let needed = (0..100_000).find(|work| fits(*work)).unwrap();
    // A unit for each of the 9 stitches and the 10 entries, the thickness measure's own, and a unit for each
    // of its spots.
    assert_eq!(needed, NEEDED, "{needed}");
}

#[test]
fn req_fmt_014_the_section_and_its_json_name_what_they_judge_by() {
    let judge = judge();
    let quality = judged(&lengths_plan(), Some(&BROTHER_PE800_4X4), &judge);
    let text = quality.describe(&judge);
    let all = profiles::BUILTIN.len().to_string();
    assert_eq!(
        text,
        "  lengths   9 stitches from 0.10 to 12.50 mm, and 1 in place\n\
         \x20           median 0.50 mm, 95 % at most 12.50 mm, 4 shorter than 1 mm\n\
         \x20           1 longer than 12 mm, 2 shorter than 0.3 mm, 1 of them 0.2 mm or longer, as a lock stitch may be (brother-pe800-4x4)\n\
         \x20 travel    0 moves without sewing, 0.0 mm in all, the longest 0.0 mm; 0 no longer than 3 mm (collapse_len_mm), which StitchCraft sews on\n\
         \x20 thickness thickest 0.25 fills, at x 29.5, y 0.0 mm\n\
         \x20           0.0 mm² in 0 pieces at 4 fills or more (auto_thick_warn_fills)\n\
         \x20           0.0 % of the spots with thread at 3.25 fills or more (auto_thick_cap_fills)\n\
         \x20 hoops     40 × 60 mm or larger, FITS of ALL profiles\n"
            .replace("FITS", &quality.hoops.len().to_string())
            .replace("ALL", &all)
    );
    let json = quality.json(&judge);
    assert_eq!(json["thickness"]["limit"], serde_json::json!({ "param": "auto_thick_warn_fills", "fills": 4.0 }));
    assert_eq!(json["thickness"]["cap"], serde_json::json!({ "param": "auto_thick_cap_fills", "fills": 3.25 }));
    assert_eq!(json["travel"]["collapse"], serde_json::json!({ "param": "collapse_len_mm", "mm": 3.0 }));
    assert_eq!(json["outside"]["profile"], "brother-pe800-4x4");
    assert_eq!(json["size_mm"], serde_json::json!([30.7, 0.0]));
    assert_eq!(json["lengths"]["median_mm"], 0.5);
    let nothing = judged(&along(&[2.0]), None, &judge);
    assert_eq!(
        nothing.describe(&judge),
        "  lengths   no stitch lays thread\n\
         \x20 travel    0 moves without sewing, 0.0 mm in all, the longest 0.0 mm; 0 no longer than 3 mm (collapse_len_mm), which StitchCraft sews on\n\
         \x20 thickness no thread to measure\n\
         \x20 hoops     20 × 60 mm or larger, ALL of ALL profiles\n"
            .replace("ALL", &all)
    );
    assert_eq!(
        (nothing.json(&judge)["lengths"].clone(), nothing.json(&judge)["thickness"].clone()),
        (serde_json::Value::Null, serde_json::Value::Null)
    );
    let none = judged(&StitchPlan::default(), None, &judge);
    assert!(none.describe(&judge).ends_with("  hoops     no built-in profile's hoop holds it\n"));
    let one = judged(&plan(&[(StitchKind::Normal, 0.0, 0.0), (StitchKind::Jump, 0.0, 5.0)]), None, &judge);
    assert!(one.describe(&judge).contains("1 move without sewing, 5.0 mm in all"));
}

#[test]
fn req_fmt_014_a_file_is_compared_with_its_plan_on_what_both_state() {
    use StitchKind::{Jump, Normal, Trim};
    let judge = judge();
    let base = [(Normal, 0.0, 0.0), (Normal, 2.0, 0.0), (Jump, 2.0, 0.0), (Jump, 9.0, 0.0), (Normal, 9.0, 0.0), (Normal, 11.0, 0.0)];
    let planned = judged(&plan(&base), None, &judge);
    assert_eq!(planned.travel.nowhere, 0);
    assert_eq!(compare(&planned, &planned), Compared::default());
    // A move that goes nowhere, and a trim, are what a format records otherwise: listed, not failed.
    let mut recorded = base.to_vec();
    recorded.extend([(Jump, 11.0, 0.0), (Trim, 11.0, 0.0)]);
    let file = judged(&plan(&recorded), None, &judge);
    assert_eq!(file.travel.nowhere, 1);
    assert_eq!(
        compare(&planned, &file),
        Compared {
            differ: Vec::new(),
            recorded: vec!["jumps: the plan has 2, the file 3".to_string(), "trims: the plan has 0, the file 1".to_string()]
        }
    );
    // A stitch more, a move that goes elsewhere, a size beyond 0.1 mm: each differs.
    let mut longer = base.to_vec();
    longer.push((Normal, 11.15, 0.0));
    let compared = compare(&planned, &judged(&plan(&longer), None, &judge));
    assert_eq!(compared.differ, ["stitches: the plan has 4, the file 5", "size: the plan is Some([11.0, 0.0]) mm, the file Some([11.15, 0.0]) mm"]);
    let mut within = base.to_vec();
    within.push((Normal, 11.1, 0.0));
    assert_eq!(compare(&planned, &judged(&plan(&within), None, &judge)).differ, ["stitches: the plan has 4, the file 5"]);
    let mut split = base.to_vec();
    split.insert(4, (Normal, 9.0, 0.0));
    split.insert(5, (Jump, 9.0, 5.0));
    let compared = compare(&planned, &judged(&plan(&split), None, &judge));
    assert!(compared.differ.contains(&"moves that go somewhere: the plan has 1, the file 2".to_string()), "{compared:?}");
    let mut stopped = base.to_vec();
    stopped.push((StitchKind::Stop, 11.0, 0.0));
    assert_eq!(compare(&planned, &judged(&plan(&stopped), None, &judge)).differ, ["stops: the plan has 0, the file 1"]);
    let mut changed = plan(&base);
    changed.blocks.push(changed.blocks[0].clone());
    let compared = compare(&planned, &judged(&changed, None, &judge));
    assert!(compared.differ.contains(&"colour changes: the plan has 0, the file 1".to_string()), "{compared:?}");
    // Nothing and something differ in size and thickness.
    let nothing = judged(&StitchPlan::default(), None, &judge);
    assert_eq!(compare(&nothing, &nothing), Compared::default());
    assert_eq!(compare(&nothing, &planned).differ.len(), 4);
}

#[test]
fn req_fmt_014_thickest_spots_agree_within_half_a_fill() {
    let judge = judge();
    let one = judged(&along(&[0.0, 2.0, 4.0]), None, &judge);
    let thick = |thickest: f64| Quality { thick: one.thick.clone().map(|t| Thick { thickest, ..t }), ..one.clone() };
    let at = one.thick.as_ref().unwrap().thickest;
    assert!(compare(&one, &thick(at + READ_BACK_FILLS)).differ.is_empty());
    assert!(compare(&one, &thick(at - READ_BACK_FILLS)).differ.is_empty());
    assert_eq!(compare(&one, &thick(at + READ_BACK_FILLS + 0.01)).differ.len(), 1);
    assert_eq!(compare(&one, &thick(at - READ_BACK_FILLS - 0.01)).differ.len(), 1);
}

#[test]
fn req_fmt_014_a_plan_is_judged_on_the_file_s_grid() {
    use StitchKind::{Jump, Normal};
    let raw = plan(&[(Normal, 0.0, 0.0), (Normal, 2.04, 0.0), (Jump, 2.07, 0.0), (Normal, 2.07, 0.0), (Normal, 15_000.0, 0.0)]);
    let placed = on_grid(&raw);
    let xs: Vec<f64> = placed.stitches().map(|s| s.at.x()).collect();
    assert_eq!(xs, [0.0, 2.0, 2.1, 2.1, 15_000.0]);
    let ys: Vec<f64> = on_grid(&plan(&[(Normal, 1.26, 3.16), (Normal, -1.0, -2.36)])).stitches().map(|s| s.at.y()).collect();
    assert_eq!(ys, [3.2, -2.4]);
    // 0.03 mm in the plan, 0.1 mm on the grid.
    assert_eq!(judged(&raw, None, &judge()).travel.nowhere, 0);
    assert!((judged(&placed, None, &judge()).travel.total - 0.1).abs() < 1e-9);
    let still = plan(&[(Normal, 0.0, 0.0), (Normal, 2.0, 0.0), (Jump, 2.03, 0.0), (Normal, 2.03, 0.0)]);
    assert_eq!(judged(&on_grid(&still), None, &judge()).travel.nowhere, 1);
}
