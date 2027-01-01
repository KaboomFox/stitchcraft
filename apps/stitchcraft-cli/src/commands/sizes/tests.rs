//! `stitch plan --sizes` (`REQ-CLI-081`), on a square drawn 40 mm large.

use clap::Parser as _;
use stitchcraft_testkit::temp::TempDir;

use super::*;
use crate::cli::Cli;

/// A square in `dir`, and what `stitch plan` makes of it with `more`, in a folder `out`.
fn planned(dir: &TempDir, more: &[&str]) -> Outcome {
    let square = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40mm" height="40mm" viewBox="0 0 40 40"><rect width="40" height="40" fill="#ed171f"/></svg>"##;
    std::fs::write(dir.join("square.svg"), square).unwrap();
    let [design, output] = [dir.join("square.svg"), dir.join("out").join("square.pes")].map(|path| path.display().to_string());
    let cli = Cli::try_parse_from([&["stitch", "plan", &design, "--auto", "-o", &output][..], more].concat()).unwrap();
    crate::commands::run(&cli.command)
}

fn files(dir: &TempDir) -> Vec<String> {
    let folder = std::fs::read_dir(dir.join("out")).into_iter().flatten();
    let mut files: Vec<String> = folder.map(|file| file.unwrap().file_name().into_string().unwrap()).collect();
    files.sort();
    files
}

#[test]
fn req_cli_081_each_size_is_the_file_that_the_size_alone_makes() {
    let dir = TempDir::new("sizes-each");
    let [report, preview] = ["r.json", "all.png"].map(|file| dir.join(file).display().to_string());
    let done = planned(&dir, &["--sizes", "30,50.5,30", "--patch", "circle", "--report", &report, "--preview", &preview]);
    assert_eq!(done.status, Status::Done, "{}", done.stderr);
    assert_eq!(files(&dir), ["square 30 mm.pes", "square 50.5 mm.pes"]);
    assert!(done.stdout.starts_with("2 sizes in ") && done.stdout.contains("  preview   "), "{}", done.stdout);
    assert!(std::fs::read(&preview).unwrap().starts_with(b"\x89PNG"));
    let said: Value = serde_json::from_slice(&std::fs::read(&report).unwrap()).unwrap();
    assert_eq!((&said["profile"], &said["sizes"][1]["text"]), (&Value::from(REFERENCE.id()), &Value::from("50.5 mm")));
    // Each file has a line with its size and its counts, as the report has them.
    let first = &said["sizes"][0];
    let [wide, tall] = [0, 1].map(|side| first["size_mm"][side].as_f64().unwrap());
    let line = format!("  square 30 mm.pes ({wide:.1} × {tall:.1} mm, {} stitches, ", first["stitches"]);
    assert!(done.stdout.contains(&line), "{line}\n{}", done.stdout);
    let many = std::fs::read(dir.join("out/square 30 mm.pes")).unwrap();
    // The file's name is the design's name, so the one made alone is called the same.
    std::fs::remove_dir_all(dir.join("out")).unwrap();
    std::fs::create_dir(dir.join("out")).unwrap();
    let [design, alone] = [dir.join("square.svg"), dir.join("out/square 30 mm.pes")].map(|path| path.display().to_string());
    let cli = Cli::try_parse_from(["stitch", "plan", &design, "--auto", "-o", &alone, "--size", "30", "--patch", "circle"]).unwrap();
    assert_eq!(crate::commands::run(&cli.command).status, Status::Done);
    assert_eq!(std::fs::read(&alone).unwrap(), many);
}

#[test]
fn req_cli_081_nothing_is_written_when_the_hoop_does_not_hold_a_size() {
    let dir = TempDir::new("sizes-unfit");
    let refused = planned(&dir, &["--sizes", "30,300,400"]);
    assert_eq!((refused.status, files(&dir).len()), (Status::DesignErrors, 0));
    let told = ["“300 mm”: ", "“400 mm”: "].map(|size| refused.stderr.contains(size));
    assert!(told == [true; 2] && !refused.stderr.contains("“30 mm”"), "{}", refused.stderr);
}

#[test]
fn req_cli_081_what_is_wrong_for_every_size_ends_the_command() {
    let dir = TempDir::new("sizes-wrong");
    let many: Vec<String> = (10..=10 + MOST).map(|size| size.to_string()).collect();
    let same = dir.join("out/square 30 mm.pes").display().to_string();
    for (more, why) in [
        (&["--sizes", &many.join(",")][..], "21 sizes are too many"),
        // 20 are not: what is wrong then is something else.
        (&["--sizes", &many[1..].join(","), "--profile", "none"], "there is no profile"),
        (&["--sizes", "30", "--profile", "none"], "there is no profile"),
        (&["--sizes", "30", "--preview", &same], "are the same file"),
    ] {
        std::fs::create_dir_all(dir.join("out")).unwrap();
        let ended = planned(&dir, more);
        assert!(ended.status == Status::Usage && ended.stderr.contains(why), "{more:?}: {:?} {}", ended.status, ended.stderr);
        assert!(files(&dir).is_empty());
    }
    assert_eq!([Status::Bug, Status::Usage, Status::Io].map(leaves_a_bundle), [true, false, false]);
}

#[test]
fn req_cli_081_a_file_is_called_what_its_size_is() {
    let of = |size: &str, output: &str| of_size(Path::new(output), Size::read(size).unwrap());
    assert_eq!(of("60", "a/cat.pes"), Path::new("a/cat 60 mm.pes"));
    assert_eq!(of("hoop", "cat"), Path::new("cat hoop"));
}
