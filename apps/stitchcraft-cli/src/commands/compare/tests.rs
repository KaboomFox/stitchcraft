//! A design and changes of it, some better and some worse, each told as what it is.

use clap::Parser as _;
use serde_json::Value;
use stitchcraft_testkit::temp::TempDir;

use super::*;
use crate::cli::{Cli, Command};

/// Two squares in one thread, 20 mm across, the second sewn `apart` from the first; their rows `spacing` mm apart.
fn squares(apart: f64, spacing: f64, more: &str) -> String {
    let square = |id: &str, x: f64| {
        format!(
            r##"<rect id="{id}" x="{x}" y="5" width="20" height="20" fill="#c00000" inkstitch:row_spacing_mm="{spacing}" inkstitch:fill_underlay="false"/>"##
        )
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkstitch="http://inkstitch.org/namespace" width="90mm" height="30mm" viewBox="0 0 90 30">
        <metadata><inkstitch:inkstitch_svg_version>3</inkstitch:inkstitch_svg_version></metadata>{}{}{more}</svg>"#,
        square("a", 5.0),
        square("b", 25.0 + apart)
    )
}

/// `stitch compare` of `before` with `after`: how it ended, and its report.
fn compared(dir: &TempDir, before: &str, after: &str, options: &[&str]) -> (Outcome, Value) {
    let paths = ["before.svg", "after.svg", "report.json"].map(|name| dir.join(name).display().to_string());
    std::fs::write(&paths[0], before).unwrap();
    std::fs::write(&paths[1], after).unwrap();
    let words = ["stitch", "compare", &paths[0], &paths[1], "--report", &paths[2]];
    let Command::Compare(args) = Cli::try_parse_from(words.iter().chain(options)).unwrap().command else { panic!("another command") };
    let outcome = run(&args);
    let report = std::fs::read(&paths[2]).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    (outcome, report)
}

/// How the measure `key` changed.
fn change<'r>(report: &'r Value, key: &str) -> &'r str {
    report["measures"].as_array().unwrap().iter().find(|m| m["measure"] == key).unwrap()["change"].as_str().unwrap()
}

#[test]
fn req_cli_066_a_change_for_the_worse_is_told_as_worse_and_taken_back_as_better() {
    let dir = TempDir::new("compare-worse");
    // Moved apart, a thread runs from one to the other. Laid over each other with 2 more, they sew too thick.
    let square = |id: &str| {
        format!(
            r##"<rect id="{id}" x="5" y="5" width="20" height="20" fill="#c00000" inkstitch:row_spacing_mm="0.25" inkstitch:fill_underlay="false"/>"##
        )
    };
    let more = square("c") + &square("d");
    let (near, far, thick) = (squares(0.0, 0.25, ""), squares(20.0, 0.25, ""), squares(-20.0, 0.25, &more));
    let (outcome, report) = compared(&dir, &near, &far, &[]);
    assert_eq!((outcome.status, &report["verdict"]), (Status::Done, &json!("worse")), "{}", outcome.stdout);
    assert_eq!((change(&report, "moves"), change(&report, "changes"), change(&report, "width_mm")), ("worse", "same", "different"));
    let (_, report) = compared(&dir, &far, &near, &[]);
    assert_eq!((&report["verdict"], change(&report, "moves")), (&json!("better"), "better"));
    let (_, report) = compared(&dir, &near, &thick, &[]);
    assert_eq!(
        (&report["verdict"], change(&report, "thick_mm2"), change(&report, "thickest_fills")),
        (&json!("worse"), "worse", "worse"),
        "{report}"
    );
    // More stitches alone are neither.
    assert_eq!(change(&report, "stitches"), "different");
    let (outcome, report) = compared(&dir, &far, &thick, &[]);
    assert_eq!(report["verdict"], "mixed");
    assert!(
        outcome.stdout.contains("  verdict   mixed\n") && outcome.stdout.contains("  better    ") && outcome.stdout.contains("  worse     "),
        "{}",
        outcome.stdout
    );
}

#[test]
fn req_cli_066_a_design_is_the_same_as_itself_and_as_its_own_machine_file() {
    let dir = TempDir::new("compare-same");
    let design = squares(20.0, 0.25, "");
    let (_, report) = compared(&dir, &design, &design, &[]);
    assert!(report["verdict"] == "same" && report["measures"].as_array().unwrap().iter().all(|m| m["change"] == "same"), "{report}");
    let file = dir.join("design.pes");
    let run_words = |words: &[&str]| crate::commands::run(&Cli::try_parse_from(words).unwrap().command);
    let design = dir.join("before.svg");
    assert_eq!(run_words(&["stitch", "plan", design.to_str().unwrap(), "-o", file.to_str().unwrap()]).status, Status::Done);
    let both = run_words(&["stitch", "compare", design.to_str().unwrap(), file.to_str().unwrap()]);
    assert!(both.stdout.contains("  verdict   same\n"), "{}{}", both.stdout, both.stderr);
}

#[test]
fn req_cli_066_a_problem_that_is_new_or_gone_is_told_and_one_that_stayed_is_not() {
    let dir = TempDir::new("compare-problems");
    // A fill in 2 parts is warned of. Longer, it is warned of all the same, in other words.
    let parts = |far: u32| format!(r##"<path id="p" d="M50 5 h4 v4 h-4 z M{far} 5 h4 v4 h-4 z" fill="#1f4e9c" inkstitch:fill_underlay="false"/>"##);
    let (plain, one, other) = (squares(0.0, 0.25, ""), squares(0.0, 0.25, &parts(60)), squares(0.0, 0.25, &parts(70)));
    let codes = |said: &Value| said.as_array().unwrap().iter().map(|d| d["code"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let (outcome, report) = compared(&dir, &plain, &one, &[]);
    assert!(codes(&report["new_problems"]).contains(&"SC-W0307".to_string()) && outcome.stdout.contains("  new       warning SC-W0307"), "{report}");
    let (_, report) = compared(&dir, &one, &plain, &[]);
    assert!(codes(&report["gone_problems"]).contains(&"SC-W0307".to_string()) && report["new_problems"] == json!([]), "{report}");
    let (_, report) = compared(&dir, &one, &other, &[]);
    assert!(!codes(&report["new_problems"]).contains(&"SC-W0307".to_string()) && report["gone_problems"] == json!([]), "{report}");
}

#[test]
fn req_cli_066_a_design_that_no_longer_sews_is_worse_and_not_better_for_having_nothing_to_cut() {
    let dir = TempDir::new("compare-too-large");
    let large = squares(20.0, 0.25, "").replace(r#"width="90mm" height="30mm""#, r#"width="900mm" height="300mm""#);
    let (_, report) = compared(&dir, &squares(20.0, 0.25, ""), &large, &[]);
    assert_eq!(
        (&report["verdict"], &report["measures"], &report["new_problems"][0]["code"]),
        (&json!("worse"), &json!([]), &json!("SC-E0701")),
        "{report}"
    );
    let (_, report) = compared(&dir, &large, &squares(20.0, 0.25, ""), &[]);
    assert_eq!(report["verdict"], "better");
}

#[test]
fn req_cli_066_both_are_drawn_side_by_side() {
    let dir = TempDir::new("compare-picture");
    let picture = dir.join("both.png");
    let size = |before: f64, after: f64| -> Vec<u32> {
        let (outcome, _) = compared(&dir, &squares(before, 0.25, ""), &squares(after, 0.25, ""), &["--output", picture.to_str().unwrap()]);
        let line = outcome.stdout.lines().find(|line| line.starts_with("  picture")).unwrap();
        line.split(['(', ')', '×', ' ']).filter_map(|word| word.parse().ok()).collect()
    };
    // 40 mm, 10 between them, 60 mm and the margins of 2 mm, at 12 pixels a millimetre and a needle's breadth.
    let small = size(0.0, 20.0);
    assert!((1330..=1370).contains(&small[0]) && (270..=300).contains(&small[1]), "{small:?}");
    assert!(std::fs::read(&picture).unwrap().starts_with(b"\x89PNG"));
    // 210 mm of designs are drawn at 7 pixels a millimetre, the most whole ones with which they stay within 1,600.
    let large = size(60.0, 60.0);
    assert!((1490..=1530).contains(&large[0]) && (160..=180).contains(&large[1]), "{large:?}");
}

#[test]
fn req_cli_066_a_file_sewn_off_its_middle_is_drawn_level_with_the_other() {
    let (profile, reading) = (profiles::REFERENCE, (stitchcraft_engine::design::Reading::default(), &[][..]));
    let sewn = super::super::plan::sew(Source::Svg, squares(0.0, 0.25, "").as_bytes(), reading, profile, profile.format, "design").plan.unwrap();
    let mut lower = sewn.clone();
    for stitch in lower.blocks.iter_mut().flat_map(|block| block.stitches.iter_mut()) {
        stitch.at = Point::new(stitch.at.x(), stitch.at.y() + 30.0).unwrap();
    }
    let size = |after: &StitchPlan| side_by_side(&sewn, after, profile).map(|image| (image.width, image.height)).unwrap();
    assert_eq!(size(&lower), size(&sewn));
}

#[test]
fn req_cli_066_a_spot_at_the_limit_is_judged_and_one_below_it_is_not() {
    let sewn = |more: &str| {
        let profile = profiles::REFERENCE;
        let reading = (stitchcraft_engine::design::Reading::default(), &[][..]);
        let plan = super::super::plan::sew(Source::Svg, squares(-20.0, 0.25, more).as_bytes(), reading, profile, profile.format, "design").plan;
        Quality::of(&plan.unwrap(), Some(profile), &Judge::defaults().unwrap(), &mut Budget::DEFAULT.meter()).unwrap()
    };
    let more =
        r##"<rect id="c" x="5" y="5" width="20" height="20" fill="#c00000" inkstitch:row_spacing_mm="0.25" inkstitch:fill_underlay="false"/>"##;
    let (thin, thick) = (sewn(""), sewn(more));
    let limit = thick.thick.as_ref().unwrap().thickest;
    let change = |before: &Quality, after: &Quality, limit: f64| {
        let judge = Judge { limit, ..Judge::defaults().unwrap() };
        measured(before, after, &judge).into_iter().find(|m| m.key == "thickest_fills").unwrap().change
    };
    assert_eq!([change(&thin, &thick, limit), change(&thick, &thin, limit)], [Change::Worse, Change::Better]);
    assert_eq!([change(&thin, &thick, limit + 0.1), change(&thick, &thin, limit + 0.1)], [Change::Different; 2]);
}

#[test]
fn req_cli_066_what_cant_be_compared_is_said() {
    let run_words = |words: &[&str]| crate::commands::run(&Cli::try_parse_from(words).unwrap().command);
    let traced = run_words(&["stitch", "compare", "a.png", "b.png"]);
    assert!(traced.status == Status::Io || traced.stderr.contains("trace a picture first"), "{}", traced.stderr);
    assert_eq!(run_words(&["stitch", "compare", "none.pes", "neither.pes"]).status, Status::Io);
    assert_eq!(run_words(&["stitch", "compare", "none.svg", "none.svg", "--profile", "none"]).status, Status::Usage);
}

#[test]
fn req_cli_066_less_is_better_past_the_tolerance_alone() {
    let changes = [(3.0, 2.0), (2.0, 3.0), (2.0, 2.4), (2.4, 2.0)].map(|(before, after)| Change::fewer(before, after, 0.5));
    assert_eq!(changes, [Change::Better, Change::Worse, Change::Same, Change::Same]);
}

#[test]
fn req_cli_066_a_problem_said_more_often_than_before_is_new_as_often() {
    let said = |of: &str| Diagnostic::new(Code::SatinStitchLong, "Long.").with_element(stitchcraft_core::ElementId::new(of).unwrap());
    let (once, thrice) = ([said("svg:a:fill")], [said("svg:a:fill"), said("svg:a:fill"), said("svg:a:fill")]);
    assert_eq!([told_apart(&thrice, &once).len(), told_apart(&once, &thrice).len(), told_apart(&thrice, &thrice).len()], [2, 0, 0]);
    assert_eq!(told_apart(&thrice, &[said("svg:b:fill")]).len(), 3);
}
