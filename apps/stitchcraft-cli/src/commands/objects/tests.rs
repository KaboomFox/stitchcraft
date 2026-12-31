//! The objects of small designs written here: every stitch counted once, a problem found where it sews, and an object
//! drawn alone.

use std::path::PathBuf;

use clap::Parser as _;
use stitchcraft_testkit::temp::TempDir;

use super::*;
use crate::cli::{Cli, Command};

/// A red square with a yellow disc over its corner, and a column set by hand, 14 mm wide: wider than the machine sews a
/// stitch, which is said of it with a place. The thread is cut after the disc.
const DESIGN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape"
  xmlns:inkstitch="http://inkstitch.org/namespace" width="80mm" height="60mm" viewBox="0 0 80 60">
  <rect id="a" inkscape:label="Back" x="5" y="5" width="20" height="20" fill="#c00000"/>
  <circle id="b" inkscape:label="Sun" cx="25" cy="25" r="6" fill="#f0c000" inkstitch:trim_after="true"/>
  <path id="c" inkscape:label="Wide" d="M45 10 V40 M59 10 V40" fill="none" stroke="#204080" stroke-width="0.3" inkstitch:satin_column="true" inkstitch:zigzag_spacing_mm="0.5" inkstitch:e_stitch="false" inkstitch:center_walk_underlay_position="50.0"/>
</svg>"##;

/// Runs `stitch objects` on [`DESIGN`] with `options`: how it ended, and its report.
fn objects(dir: &TempDir, options: &[&str]) -> (Outcome, Value) {
    let (design, report) = (dir.join("design.svg"), dir.join("report.json"));
    std::fs::write(&design, DESIGN).unwrap();
    let words = ["stitch", "objects", design.to_str().unwrap(), "--auto", "--report", report.to_str().unwrap()];
    let Command::Objects(args) = Cli::try_parse_from(words.iter().chain(options)).unwrap().command else { panic!("another command") };
    let outcome = run(&args);
    let said = std::fs::read(&report).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    (outcome, said)
}

/// The object called `name` in `report`.
fn object<'r>(report: &'r Value, name: &str) -> &'r Value {
    report["objects"].as_array().unwrap().iter().find(|object| object["name"] == name).unwrap()
}

/// Whether `at` lies in `inside`, a report's box, or within a millimetre of it.
fn within(at: &Value, inside: &Value) -> bool {
    let side = |corner: &str, axis: usize| inside[corner][axis].as_f64().unwrap();
    (0..2).all(|axis| (side("min", axis) - 1.0..=side("max", axis) + 1.0).contains(&at[axis].as_f64().unwrap()))
}

#[test]
fn req_cli_064_every_stitch_of_the_plan_is_of_one_object() {
    let dir = TempDir::new("objects-all");
    let (outcome, report) = objects(&dir, &[]);
    assert_eq!(outcome.status, Status::Done, "{}", outcome.stderr);
    let design = std::fs::read(dir.join("design.svg")).unwrap();
    let reading = stitchcraft_engine::design::Reading { auto: true, ..Default::default() };
    let profile = stitchcraft_plan::profiles::REFERENCE;
    let sewn = super::super::plan::sew(Source::Svg, &design, (reading, &[]), profile, profile.format, "design");
    let stats = sewn.plan.unwrap().stats();
    let sum = |key: &str| report["objects"].as_array().unwrap().iter().map(|object| object[key].as_u64().unwrap()).sum::<u64>();
    assert_eq!((sum("stitches"), sum("jumps"), sum("trims")), (stats.stitches as u64, stats.jumps as u64, stats.trims as u64));
    assert!(object(&report, "Sun")["trims"] == 1 && stats.trims == 1, "{report}");
    let (back, wide) = (object(&report, "Back"), object(&report, "Wide"));
    assert_eq!((&back["element"], &back["kind"], &back["threads"][0]["color"]), (&json!("svg:a"), &json!("fill"), &json!("#c00000")));
    // Its place is that among what a person sees sewn, first to last.
    assert_eq!([&back["place"], &object(&report, "Sun")["place"], &wide["place"]], [&json!(1), &json!(2), &json!(3)]);
    assert!(back["parts"][0]["automatic"] == true && back["parts"][0]["settings"] == json!({ "auto_fill_uneven": "false" }));
    assert!(wide["parts"][0]["automatic"] == false && wide["parts"][0]["settings"]["zigzag_spacing_mm"] == "0.5", "{wide}");
    // Those set to what they are without being set aren't listed.
    assert!(wide["parts"][0]["settings"].get("center_walk_underlay_position").is_none(), "{wide}");
    // The base layer is under them all, and of none.
    assert!(report["objects"].as_array().unwrap().iter().any(|object| object["kind"] == BASE && object["name"].is_null()));
}

#[test]
fn req_cli_064_problems_are_counted_apart_from_notes_and_the_designs_own_are_told_once() {
    let dir = TempDir::new("objects-problems");
    let (outcome, report) = objects(&dir, &[]);
    // The square has a note and no problem, so the column alone counts any.
    let (wide, back) = (object(&report, "Wide"), object(&report, "Back"));
    let count = wide["problems"].as_array().unwrap().len();
    assert!(count > 1 && !back["notes"].as_array().unwrap().is_empty() && back["problems"] == json!([]), "{report}");
    let counted: Vec<&str> = outcome.stdout.lines().filter(|line| line.ends_with(" problem") || line.ends_with(" problems")).collect();
    assert_eq!(counted, [format!("      {count} problems")]);
    // One of a thing is told as one.
    assert!(outcome.stdout.contains(" stitches, 1 jump, 1 trim, ") && !outcome.stdout.contains(" 1 jumps"), "{}", outcome.stdout);
    let of_the_design = |report: &Value| report["problems"].as_array().unwrap().iter().map(|said| said["code"].clone()).collect::<Vec<_>>();
    assert_eq!(of_the_design(&report), ["SC-W0802"]);
    // How the whole design was read is said of the whole alone. What is wrong with it concerns every object.
    assert!(outcome.stderr.contains("SC-I0901"), "{}", outcome.stderr);
    for part in [["--object", "Sun"], ["--region", "-13,-4,4,4"]] {
        let part = [part.join("=")];
        let (outcome, report) = objects(&dir, &[&part[0]]);
        assert!(outcome.stderr.contains("SC-W0802") && !outcome.stderr.contains("SC-I0901"), "{part:?}: {}", outcome.stderr);
        assert_eq!(of_the_design(&report), ["SC-W0802"], "{part:?}");
    }
}

#[test]
fn req_cli_064_a_problem_is_placed_where_its_object_sews_however_the_design_is_turned() {
    let dir = TempDir::new("objects-place");
    for turn in ["0", "90", "180"] {
        let (_, report) = objects(&dir, &[&format!("--turn={turn}")]);
        let wide = object(&report, "Wide");
        let placed: Vec<&Value> = wide["problems"].as_array().unwrap().iter().filter(|said| !said["at_mm"].is_null()).collect();
        assert!(!placed.is_empty(), "{wide}");
        assert!(placed.iter().all(|said| within(&said["at_mm"], &wide["box_mm"]) && !within(&said["at_mm"], &object(&report, "Back")["box_mm"])));
        assert_eq!(report["hoop"]["turned_degrees"].as_f64().unwrap(), turn.parse::<f64>().unwrap());
    }
}

#[test]
fn req_cli_064_the_thickest_spot_names_whose_thread_lies_there() {
    let dir = TempDir::new("objects-thick");
    let (outcome, report) = objects(&dir, &[]);
    let thickest = &report["thickest"];
    // Where the disc lies over the square.
    let there: Vec<&str> = thickest["objects"].as_array().unwrap().iter().filter_map(|object| object["name"].as_str()).collect();
    assert!(there.contains(&"Back") && there.contains(&"Sun") && !there.contains(&"Wide"), "{thickest}");
    assert!(within(&thickest["at_mm"], &object(&report, "Sun")["box_mm"]) && outcome.stdout.contains("  thickest  "));
    // Their thread is all there is, each rounded to a tenth.
    let of_all: f64 = thickest["objects"].as_array().unwrap().iter().map(|object| object["fills"].as_f64().unwrap()).sum();
    assert!((of_all - thickest["fills"].as_f64().unwrap()).abs() < 0.25, "{thickest}");
}

#[test]
fn req_cli_065_an_object_is_shown_by_its_name_or_its_element_and_an_unknown_one_is_said() {
    let dir = TempDir::new("objects-named");
    for asked in ["Sun", "svg:b", "svg:b:fill"] {
        let (outcome, report) = objects(&dir, &["--object", asked]);
        assert_eq!(report["objects"].as_array().unwrap().len(), 1, "{asked}");
        assert!(object(&report, "Sun")["stitches"].as_u64().unwrap() > 0 && !outcome.stderr.contains("Wide"), "{}", outcome.stderr);
    }
    let (outcome, _) = objects(&dir, &["--object", "Moon"]);
    assert!(
        outcome.status == Status::Usage
            && outcome.stderr.contains("no object `Moon`")
            && outcome.stderr.contains("\"Sun\" (svg:b)")
            && !outcome.stderr.contains(" more"),
        "{}",
        outcome.stderr
    );
}

#[test]
fn req_cli_065_a_picture_of_an_object_has_its_stitches_alone_and_a_whole_design_fits() {
    let dir = TempDir::new("objects-picture");
    let picture = dir.join("picture.png");
    let size = |options: &[&str]| {
        let (outcome, report) = objects(&dir, &[&["--output", picture.to_str().unwrap()], options].concat());
        let line = outcome.stdout.lines().find(|line| line.starts_with("  picture")).unwrap();
        let size: Vec<f64> = line.rsplit('(').next().unwrap().split(' ').filter_map(|word| word.parse().ok()).collect();
        (size, report)
    };
    // The disc and the base layer, which is of no shape, are each as large as what they sew, with 2 mm round it.
    for asked in ["Sun", "stitchcraft:base"] {
        let (size, report) = size(&["--scale", "10", "--object", asked]);
        let sewn = &report["objects"][0]["box_mm"];
        for (axis, pixels) in size.iter().enumerate() {
            let side = sewn["max"][axis].as_f64().unwrap() - sewn["min"][axis].as_f64().unwrap();
            assert!((pixels / 10.0 - side - 4.0).abs() < 1.0, "{asked}: {pixels} pixels for {side} mm");
        }
    }
    // Without a scale, the longer side is drawn at about 1,000 pixels.
    assert!((900.0..1150.0).contains(&size(&[]).0[0]), "{:?}", size(&[]).0);
}

#[test]
fn req_cli_065_an_area_shows_what_sews_in_it_and_is_drawn_close_up() {
    let dir = TempDir::new("objects-area");
    let (_, all) = objects(&dir, &[]);
    let corner = &object(&all, "Sun")["box_mm"]["max"];
    let area = format!("--region={},{},8,4", corner[0].as_f64().unwrap() - 1.0, corner[1].as_f64().unwrap() - 7.0);
    let picture = dir.join("area.png");
    let (outcome, report) = objects(&dir, &[&area, "--output", picture.to_str().unwrap()]);
    let names: Vec<&Value> = report["objects"].as_array().unwrap().iter().map(|object| &object["name"]).collect();
    // The base layer reaches under the disc, and has no name.
    assert!(names.contains(&&json!("Sun")) && names.iter().all(|name| **name == json!("Sun") || name.is_null()), "{names:?}");
    // 8 × 4 mm and the margin of 2 mm round them, at the closest scale there is.
    assert!(outcome.stdout.contains("(600 × 400 pixels)"), "{}", outcome.stdout);
    assert!(std::fs::read(&picture).unwrap().starts_with(b"\x89PNG"));
}

#[test]
fn req_cli_065_an_object_alone_has_no_thread_to_the_others() {
    use stitchcraft_core::ElementId;
    use stitchcraft_plan::{ElementRef, Provenance, Rgb, Role, Stitch};
    let ids = ["a:1:fill", "a:2:fill"].map(|id| ElementId::new(id).unwrap());
    let stitch = |x: f64, of: usize| Stitch {
        at: Point::new(x, 0.0).unwrap(),
        kind: StitchKind::Normal,
        origin: Provenance::new(ElementRef::from_index(of).unwrap(), Role::Top),
    };
    // One thread sews the first, the second and the first again.
    let stitches = vec![stitch(0.0, 0), stitch(1.0, 0), stitch(2.0, 1), stitch(3.0, 1), stitch(4.0, 0), stitch(5.0, 0)];
    let plan = StitchPlan { blocks: vec![ColorBlock { thread: Thread::new(Rgb::new(1, 2, 3)), stitches }], elements: ids.to_vec() };
    let first = alone(&plan, |id| id == "a:1:fill");
    let sewn: Vec<(f64, f64)> = first.sewn_stitches().iter().map(|sewn| (sewn.from.x(), sewn.to.x())).collect();
    assert_eq!(sewn, [(0.0, 1.0), (4.0, 5.0)]);
}

#[test]
fn req_cli_064_what_it_cannot_show_is_said_and_nothing_is_written() {
    let dir = TempDir::new("objects-refused");
    // A design larger than the hoop has no plan. Its objects are listed all the same, with no picture.
    let picture = dir.join("big.png");
    let (outcome, report) = objects(&dir, &["--size", "400", "--output", picture.to_str().unwrap()]);
    assert_eq!(outcome.status, Status::DesignErrors);
    assert!(outcome.stdout.contains("\"Sun\" (svg:b), fill"), "{}", outcome.stdout);
    assert!(report["objects"].as_array().unwrap().len() >= 3, "{report}");
    assert!(report["problems"].as_array().unwrap().iter().any(|said| said["code"] == "SC-E0701" && said["severity"] == "error"), "{report}");
    assert!(!picture.exists() && object(&report, "Sun")["box_mm"].is_null() && report["thickest"].is_null());
    let args = |design: PathBuf, scale: Option<&str>| {
        let scale = scale.map(|scale| format!("--scale={scale}"));
        let words = ["stitch".to_string(), "objects".to_string(), design.display().to_string()];
        let Command::Objects(args) = Cli::try_parse_from(words.into_iter().chain(scale)).unwrap().command else { panic!("another command") };
        run(&args)
    };
    let traced = args(dir.join("photo.png"), None);
    assert!(traced.status == Status::Usage && traced.stderr.contains("trace the picture first"), "{}", traced.stderr);
    assert_eq!(args(dir.join("design.svg"), Some("900")).status, Status::Usage);
    assert_eq!(args(dir.join("none.svg"), None).status, Status::Io);
}

#[test]
fn req_cli_065_an_area_is_read_in_millimetres_from_the_hoops_centre() {
    let read = region("-10, -5,20,10").unwrap();
    assert_eq!((pair(read.0.min()), pair(read.0.max())), ([-10.0, -5.0], [10.0, 5.0]));
    // What rounds to nothing is written without a sign.
    assert_eq!(json!(pair(Point::new(-0.01, -0.01).unwrap())).to_string(), "[0.0,0.0]");
    assert!(read.holds(Point::new(10.0, -5.0).unwrap()) && !read.holds(Point::new(10.1, 0.0).unwrap()));
    for wrong in ["", "1,2,3", "1,2,3,4,5", "1,2,0,4", "1,2,3,0", "1,2,3,-4", "1,2,3,inf", "a,b,c,d"] {
        assert!(region(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn req_cli_064_a_setting_is_a_default_by_the_stitches_it_is_for() {
    // A fill's longest stitch is 4 mm by default, and a column's is left out, which a length of 0 is too.
    let default = |value: &str, kind: Kind| is_default("max_stitch_length_mm", value, family(kind.label()));
    assert!(default("4", Kind::Fill) && default("4.0", Kind::Fill) && !default("4", Kind::Column));
    assert!(default("0", Kind::Column) && default("", Kind::Column) && !default("0", Kind::Fill));
    assert!(is_default("fill_method", " Auto_Fill", Family::Fill) || is_default("fill_method", "tatami_fill", Family::Fill));
    assert!(!is_default("no_such_setting", "", Family::Fill));
    // A 0 is what is left out for a length alone, not for a word.
    assert!(!is_default("fill_method", "0", Family::Fill));
}
