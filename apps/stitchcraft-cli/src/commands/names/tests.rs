//! `stitch names` (`REQ-CLI-079`, `REQ-CLI-080`), on the font that the tests of `stitch lettering` draw in code: an H and an i, each 2 mm
//! wide, 10 mm tall and 4 mm from the next.

use stitchcraft_testkit::temp::TempDir;

use super::*;
use crate::commands::lettering::tests::font_in;

/// The font's settings with which it sews from 5 to 20 mm tall.
const SIZES: &str = r#", "size": 10, "min_scale": 0.5, "max_scale": 2"#;

/// What `stitch` does with `words`.
fn stitch(words: &[&str]) -> Outcome {
    let cli = Cli::try_parse_from(std::iter::once("stitch").chain(words.iter().copied())).unwrap();
    crate::commands::run(&cli.command)
}

/// A folder with the font in it, and the paths of the font, of the folder `out` and of the report.
fn place(test: &str) -> (TempDir, [String; 3]) {
    let dir = TempDir::new(&format!("one-each-{test}"));
    let font = font_in(&dir, SIZES);
    let paths = [font, dir.join("out"), dir.join("r.json")].map(|path| path.display().to_string());
    (dir, paths)
}

fn read(path: impl AsRef<Path>) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

/// The files in the folder `out`, in order.
fn files_in(out: &str) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(out).unwrap().map(|file| file.unwrap().file_name().into_string().unwrap()).collect();
    files.sort();
    files
}

#[test]
fn req_cli_079_each_name_is_the_file_that_stitch_lettering_makes_of_it() {
    let (dir, [font, out, report]) = place("alone");
    let list = dir.join("team.txt");
    // As a spreadsheet's program on Windows saves it. A name that was given already is made once.
    std::fs::write(&list, "\u{feff}Hi\r\n\r\n  iH \r\nH\r\n").unwrap();
    let list = list.display().to_string();
    let words = ["names", "H", "--list", &list, "--font", &font, "--height", "12", "--folder", &out, "--thread", "1=Red", "--report", &report];
    let done = stitch(&words);
    assert_eq!(done.status, Status::Done, "{}", done.stderr);
    assert_eq!(files_in(&out), ["H.pes", "Hi.pes", "iH.pes"]);
    assert!(done.stdout.starts_with(&format!("3 names in {out}\n")), "{}", done.stdout);
    for name in ["H", "Hi", "iH"] {
        let alone = dir.join(format!("{name}.pes")).display().to_string();
        assert_eq!(stitch(&["lettering", name, "--font", &font, "--height", "12", "--thread", "1=Red", "-o", &alone]).status, Status::Done);
        assert_eq!(read(&alone), read(Path::new(&out).join(format!("{name}.pes"))), "{name}");
    }
    let said: Value = serde_json::from_slice(&read(&report)).unwrap();
    let names: Vec<&str> = said["names"].as_array().unwrap().iter().map(|one| one["text"].as_str().unwrap()).collect();
    assert_eq!(names, ["H", "Hi", "iH"]);
    assert_eq!((said["names"][1]["height_mm"].as_f64(), said["names"][1]["smaller"].as_bool()), (Some(12.0), Some(false)));
    assert!(said["names"][1]["file"]["path"].as_str().unwrap().ends_with("Hi.pes") && said["names"][1]["stitches"].as_u64().unwrap() > 0);
}

#[test]
fn req_cli_079_a_bend_bends_every_name_as_stitch_lettering_does() {
    let (dir, [font, out, _]) = place("bent");
    assert_eq!(stitch(&["names", "HiH", "HH", "--font", &font, "--folder", &out, "--bend", "-90"]).status, Status::Done);
    for name in ["HiH", "HH"] {
        let [bent, straight] = ["-90", "0"].map(|bend| {
            // A design is called what its file is.
            std::fs::create_dir_all(dir.join(bend)).unwrap();
            let alone = dir.join(bend).join(format!("{name}.pes")).display().to_string();
            assert_eq!(stitch(&["lettering", name, "--font", &font, "--bend", bend, "-o", &alone]).status, Status::Done);
            read(&alone)
        });
        let made = read(Path::new(&out).join(format!("{name}.pes")));
        assert!(made == bent && made != straight, "{name}");
    }
}

#[test]
fn req_cli_079_a_design_goes_with_each_as_stitch_join_puts_it() {
    let (dir, [font, out, _]) = place("joined");
    let [design, letters, both] = ["design.pes", "letters.pes", "both.pes"].map(|file| dir.join(file).display().to_string());
    assert_eq!(stitch(&["lettering", "HHH", "--font", &font, "-o", &design]).status, Status::Done);
    // Each: how the name lies, and how `stitch join` is told the same.
    for how in [&["--place", "above", "--gap", "3", "--patch", "circle"][..], &["--at", "2,14"], &["--turn", "90"]] {
        let done = stitch(&[&["names", "Hi", "--font", &font, "--design", &design, "--folder", &out], how].concat());
        assert_eq!(done.status, Status::Done, "{}", done.stderr);
        assert_eq!(stitch(&["lettering", "Hi", "--font", &font, "-o", &letters]).status, Status::Done);
        assert_eq!(stitch(&[&["join", &design, &letters, "-o", &both], how].concat()).status, Status::Done);
        let [one, other] = [Path::new(&out).join("Hi.pes"), PathBuf::from(&both)].map(|file| read_machine_file(&file).unwrap().unwrap().1.plan);
        assert_eq!(one, other, "{how:?}");
    }
}

#[test]
fn req_cli_079_the_design_and_the_letters_sew_in_the_threads_asked_whatever_the_file_keeps_of_them() {
    let (dir, [font, out, report]) = place("threads");
    let design = dir.join("design.pes").display().to_string();
    assert_eq!(stitch(&["lettering", "HHH", "--font", &font, "-o", &design]).status, Status::Done);
    // A colour that no thread of the machine has. A PES file keeps the nearest of the machine's, and a DST file keeps none.
    let colours = |more: &[&str]| -> Vec<String> {
        let words = ["names", "Hi", "--font", &font, "--folder", &out, "--report", &report, "--thread", "1=#123456"];
        let done = stitch(&[&words[..], more].concat());
        assert_eq!(done.status, Status::Done, "{}", done.stderr);
        let said: Value = serde_json::from_slice(&read(&report)).unwrap();
        said["names"][0]["threads"].as_array().unwrap().iter().map(|thread| thread["color"].as_str().unwrap().to_string()).collect()
    };
    for format in ["pes", "dst"] {
        let red = "#ed171f";
        assert_eq!(colours(&["--format", format, "--design", &design, "--design-thread", "1=Red"]), [red, "#123456"], "{format}");
        assert_eq!(colours(&["--format", format, "--patch", "circle,thread=Red"]), ["#123456", red], "{format}");
    }
    // They are drawn in those threads too. A PES file has the machine's nearest thread for both of these, and a person sees which was picked.
    let preview = dir.join("all.png").display().to_string();
    let drawn = |thread: &str| {
        let words = ["names", "Hi", "--font", &font, "--folder", &out, "--preview", &preview, "--thread", thread];
        assert_eq!(stitch(&words).status, Status::Done);
        (read(Path::new(&out).join("Hi.pes")), read(&preview))
    };
    let [(blue, one), (nearly, other)] = ["1=#0a55a3", "1=#1a55a3"].map(drawn);
    assert!(blue == nearly && one != other);
    // Without a thread asked for the letters sew in the font's black, which the design has too.
    let words = ["names", "Hi", "--font", &font, "--folder", &out, "--report", &report, "--design", &design];
    assert_eq!(stitch(&words).status, Status::Done);
    let said: Value = serde_json::from_slice(&read(&report)).unwrap();
    assert_eq!((said["names"][0]["threads"].as_array().unwrap().len(), said["names"][0]["color_changes"].as_u64()), (2, Some(0)));
}

#[test]
fn req_cli_080_nothing_is_written_until_every_name_fits_and_each_that_does_not_is_told() {
    let (_dir, [font, out, report]) = place("unfit");
    let (long, longer) = ("H".repeat(40), "H".repeat(50));
    let refused = stitch(&["names", "Hi", &long, &longer, "--font", &font, "--folder", &out, "--report", &report]);
    assert_eq!(refused.status, Status::DesignErrors);
    assert!(!Path::new(&out).exists());
    assert_eq!(refused.stderr.matches("error SC-E0701").count(), 2, "{}", refused.stderr);
    assert!([&long, &longer].iter().all(|name| refused.stderr.contains(&format!("“{name}”: "))) && !refused.stderr.contains("“Hi”"));
    let said: Value = serde_json::from_slice(&read(&report)).unwrap();
    assert_eq!(said["diagnostics"].as_array().unwrap().len(), 2);
}

#[test]
fn req_cli_080_with_fit_a_name_too_long_is_smaller_and_the_others_keep_their_size() {
    let (_dir, [font, out, report]) = place("fit");
    let long = "H".repeat(40);
    let sewn = |more: &[&str]| {
        let done = stitch(&[&["names", "Hi", &long, "--font", &font, "--folder", &out, "--fit", "--report", &report], more].concat());
        assert_eq!(done.status, Status::Done, "{more:?}: {}", done.stderr);
        let said: Value = serde_json::from_slice(&read(&report)).unwrap();
        let of = |place: usize| (said["names"][place]["height_mm"].as_f64().unwrap(), said["names"][place]["smaller"].as_bool().unwrap());
        assert_eq!(done.stdout.matches("smaller to fit").count(), 1, "{}", done.stdout);
        assert_eq!((of(0), of(1).1), ((10.0, false), true));
        of(1).0
    };
    // 40 letters are 158 mm long and the hoop is 130 mm wide. The border of a patch leaves less of it.
    let (alone, patch) = (sewn(&[]), sewn(&["--patch", "rectangle"]));
    assert!((7.9..8.4).contains(&alone), "{alone}");
    assert!((6.8..alone - 0.5).contains(&patch), "{patch}");
}

#[test]
fn req_cli_080_a_name_that_fits_alone_and_not_with_its_border_is_made_smaller_only_when_asked() {
    let (_dir, [font, out, _]) = place("border");
    // 126 mm of letters in a hoop 130 mm wide, and then a border round them.
    let name = "H".repeat(32);
    let words = ["names", &name, "--font", &font, "--folder", &out];
    let border = ["--patch", "rectangle"];
    let refused = stitch(&[&words[..], &border].concat());
    assert!(refused.status == Status::DesignErrors && !Path::new(&out).exists(), "{}", refused.stdout);
    for more in [&[][..], &["--patch", "rectangle", "--fit"]] {
        assert_eq!(stitch(&[&words[..], more].concat()).status, Status::Done, "{more:?}");
    }
}

#[test]
fn req_cli_080_a_name_whose_letters_get_no_smaller_is_told_what_to_do() {
    let (_dir, [font, out, _]) = place("smallest");
    let long = "H".repeat(80);
    let words = ["names", &long, "--font", &font, "--folder", &out];
    let [plain, fit] = [&[][..], &["--fit"]].map(|more| stitch(&[&words[..], more].concat()));
    assert_eq!([plain.status, fit.status], [Status::DesignErrors; 2]);
    assert_eq!([&plain, &fit].map(|said| said.stderr.contains("put it on 2 lines")), [false, true], "{}", fit.stderr);
}

#[test]
fn req_cli_082_the_circles_and_the_rectangles_of_a_list_are_as_large_as_the_largest() {
    let (dir, [font, out, report]) = place("alike");
    let design = dir.join("design.pes").display().to_string();
    assert_eq!(stitch(&["lettering", "HHHHHHHH", "--font", &font, "-o", &design]).status, Status::Done);
    let sizes = |more: &[&str]| -> Vec<[f64; 2]> {
        let done = stitch(&[&["names", "H", "HiHiHiHiHiHi", "HH", "--font", &font, "--folder", &out, "--report", &report], more].concat());
        assert_eq!(done.status, Status::Done, "{more:?}: {}", done.stderr);
        let said: Value = serde_json::from_slice(&read(&report)).unwrap();
        let one = |one: &Value| {
            // The file is the one the report tells of, and not the one from before it was made as large.
            let file = read_machine_file(Path::new(one["file"]["path"].as_str().unwrap())).unwrap().unwrap().1.plan.bounds().unwrap();
            let told = [0, 1].map(|side| one["size_mm"][side].as_f64().unwrap());
            assert!((file.width() - told[0]).abs() < 0.11 && (file.height() - told[1]).abs() < 0.11, "{more:?}: {file:?} {told:?}");
            told
        };
        said["names"].as_array().unwrap().iter().map(one).collect()
    };
    for more in [
        &["--patch", "circle"][..],
        &["--patch", "rectangle"],
        &["--patch", "rectangle", "--turn", "90"],
        &["--patch", "rectangle", "--design", &design],
        &["--patch", "rectangle", "--design", &design, "--turn", "90"],
    ] {
        let sizes = sizes(more);
        let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < 0.35 && (a[1] - b[1]).abs() < 0.35;
        assert!(near(sizes[0], sizes[1]) && near(sizes[2], sizes[1]), "{more:?}: {sizes:?}");
    }
    // An outline follows its own name.
    let outlines = sizes(&["--patch", "outline"]);
    assert!(outlines[0][0] + 20.0 < outlines[1][0], "{outlines:?}");
}

#[test]
fn req_cli_083_the_line_goes_round_each_design_and_its_border_is_as_large_as_without_it() {
    let (dir, [font, out, report]) = place("basted");
    let design = dir.join("design.pes").display().to_string();
    assert_eq!(stitch(&["lettering", "HHHHHHHH", "--font", &font, "-o", &design]).status, Status::Done);
    let sewn = |more: &[&str]| -> Vec<[f64; 3]> {
        let done = stitch(&[&["names", "H", "HiHiHiHi", "--font", &font, "--folder", &out, "--report", &report], more].concat());
        assert_eq!(done.status, Status::Done, "{more:?}: {}", done.stderr);
        let said: Value = serde_json::from_slice(&read(&report)).unwrap();
        let of = |one: &Value| [&one["size_mm"][0], &one["size_mm"][1], &one["stops"]].map(|value| value.as_f64().unwrap());
        said["names"].as_array().unwrap().iter().map(of).collect()
    };
    for more in [&[][..], &["--patch", "circle"], &["--design", &design]] {
        let (bare, basted) = (sewn(more), sewn(&[more, &["--baste"]].concat()));
        for ([wide, tall, stops], [across, down, more_stops]) in bare.into_iter().zip(basted) {
            assert!((across - wide - 10.0).abs() < 0.15 && (down - tall - 10.0).abs() < 0.15, "{more:?}: {wide} x {tall}, {across} x {down}");
            assert!(more_stops > stops, "{more:?}");
        }
    }
}

#[test]
fn req_cli_079_what_every_name_has_is_said_once_and_the_report_has_it_for_each() {
    let (dir, [font, out, report]) = place("said");
    // The font has no x, and sews nothing for it.
    let preview = dir.join("all.png").display().to_string();
    let done = stitch(&["names", "Hx", "xHx", "H", "--font", &font, "--folder", &out, "--report", &report, "--preview", &preview]);
    assert_eq!(done.status, Status::Done, "{}", done.stderr);
    assert_eq!(done.stderr.matches("SC-W1107: “Hx”: ").count(), 1, "{}", done.stderr);
    assert!(done.stderr.contains(" It is said of xHx too.") && !done.stderr.contains("“xHx”"), "{}", done.stderr);
    let said: Value = serde_json::from_slice(&read(&report)).unwrap();
    let lacks = |place: usize| said["names"][place]["diagnostics"].as_array().unwrap().iter().any(|said| said["code"] == "SC-W1107");
    assert_eq!([0, 1, 2].map(lacks), [true, true, false]);
    assert!(read(&preview).starts_with(b"\x89PNG") && done.stdout.contains("  preview   "));
}

#[test]
fn req_cli_079_what_is_wrong_for_every_name_ends_the_command_as_its_own_command_ends() {
    let (dir, [font, out, _]) = place("wrong");
    let [empty, unread, missing] = ["empty.txt", "unread.txt", "missing"].map(|file| dir.join(file).display().to_string());
    std::fs::write(&empty, " \n\n").unwrap();
    std::fs::write(&unread, [0xff, 0xfe, 0x48]).unwrap();
    let many = dir.join("many.txt").display().to_string();
    std::fs::write(&many, (0..=MOST).map(|name| format!("{name}\n")).collect::<String>()).unwrap();
    for (words, status, why) in [
        (&["names", "--list", &empty, "--font", &font][..], Status::Usage, "give a name"),
        (&["names", "--list", &unread, "--font", &font], Status::Usage, "UTF-8"),
        (&["names", "--list", &many, "--font", &font], Status::Usage, "1001 names are too many"),
        (&["names", "--list", &missing, "--font", &font], Status::Io, "missing"),
        (&["names", "H", "--font", &missing], Status::Io, "missing"),
        (&["names", "H", "--font", &font, "--design", &missing], Status::Io, "missing"),
        (&["names", "H", "--font", &font, "--profile", "none"], Status::Usage, "there is no profile"),
        (&["names", "H", "--font", &font, "--thread", "1=Rad"], Status::Usage, "Rad"),
    ] {
        let ended = stitch(&[words, &["--folder", &out]].concat());
        assert!(ended.status == status && ended.stderr.contains(why), "{words:?}: {:?} {}", ended.status, ended.stderr);
    }
    // A folder is made in one that there is.
    let ended = stitch(&["names", "H", "--font", &font, "--folder", &format!("{missing}/deeper")]);
    assert!(ended.status == Status::Io && ended.stderr.contains("cannot make a folder"), "{}", ended.stderr);
    // The design isn't written over by the name it is called like.
    std::fs::create_dir(&out).unwrap();
    let design = Path::new(&out).join("H.pes").display().to_string();
    assert_eq!(stitch(&["lettering", "H", "--font", &font, "-o", &design]).status, Status::Done);
    let ended = stitch(&["names", "H", "--font", &font, "--folder", &out, "--design", &design]);
    assert!(ended.status == Status::Usage && ended.stderr.contains("would replace"), "{}", ended.stderr);
}

#[test]
fn req_cli_079_a_file_is_called_what_its_name_is_as_far_as_every_system_allows() {
    let names = ["Zoë", "Mary\\nAnn", "A/B: C?", "anna", "Anna", "ANNA", "..", "", "Con", "aux.x", "Connie", " a \t b "].map(str::to_string);
    let files = file_names(&names);
    assert_eq!(files, ["Zoë", "Mary Ann", "A B C", "anna", "Anna 2", "ANNA 3", "Name", "Name 2", "Con_", "aux.x_", "Connie", "a b"]);
    assert_eq!(file_name(&"é".repeat(LONGEST + 1)).chars().count(), LONGEST);
}

#[test]
fn a_turn_is_undone() {
    assert_eq!([0.0, 90.0, -90.0, 180.0, 270.0].map(back), [0.0, 270.0, 90.0, 180.0, 90.0]);
}

#[test]
fn req_cli_080_letters_are_smaller_from_more_than_half_a_tenth_under_the_usual() {
    let one = |height: f64| One {
        name: "a".to_string(),
        path: PathBuf::new(),
        bytes: Vec::new(),
        plan: StitchPlan { blocks: Vec::new(), elements: Vec::new() },
        reports: vec![json!({ "height_mm": height })],
    };
    assert_eq!([10.0 - 0.05, 9.94].map(|height| smaller(&one(height), 10.0)), [None, Some(9.94)]);
}
