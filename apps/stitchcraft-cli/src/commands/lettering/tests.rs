//! `stitch lettering` on fonts drawn in code (`REQ-FONT-014`): no font file of anyone's is used.

use std::path::{Path, PathBuf};

use stitchcraft_testkit::temp::TempDir;

use super::*;
use crate::cli::{ClothArgs, Format};
use stitchcraft_svg::lettering::{Align, ColourSort, TextPosition, Trim, VerticalPosition};

/// A glyph of one satin column, 2 mm wide and 10 mm tall, standing on the baseline with its left rail at
/// `left`.
fn glyph(label: &str, left: f64) -> String {
    format!(
        r#"<g inkscape:groupmode="layer" inkscape:label="GlyphLayer-{label}"><path id="p{label}" d="M {left},60 L {left},70 M {r},60 L {r},70" style="fill:none;stroke:#000000" inkstitch:satin_column="true"/></g>"#,
        r = left + 2.0
    )
}

/// A font folder in `dir` with the glyphs `H` and `i`, each advancing 4 mm, a space 3 and a line 15, with
/// `settings` more in its `font.json`. Its glyph file lies in a folder `ltr`.
pub(in crate::commands) fn font_in(dir: &TempDir, settings: &str) -> PathBuf {
    let folder = dir.join("testfont");
    std::fs::create_dir_all(folder.join("ltr")).unwrap();
    let px = |mm: f64| mm * 96.0 / 25.4;
    let json = format!(
        r#"{{"name": "Test Font", "auto_satin": true, "horiz_adv_x_default": {}, "horiz_adv_x_space": {}, "leading": {}{settings}}}"#,
        px(4.0),
        px(3.0),
        px(15.0)
    );
    std::fs::write(folder.join("font.json"), json).unwrap();
    let file = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" xmlns:inkstitch="http://inkstitch.org/namespace" width="100mm" height="100mm" viewBox="0 0 100 100"><metadata><inkstitch:inkstitch_svg_version>3</inkstitch:inkstitch_svg_version></metadata><sodipodi:namedview id="base"><sodipodi:guide position="0,30" orientation="0,1" inkscape:label="baseline"/></sodipodi:namedview>{}{}</svg>"#,
        glyph("H", 1.0),
        glyph("i", 0.0)
    );
    std::fs::write(folder.join("ltr").join("glyphs.svg"), file).unwrap();
    std::fs::write(folder.join("LICENSE"), "SIL Open Font License").unwrap();
    folder
}

/// The arguments that set `text` in `font` and write `output`, everything else at its default.
fn args(text: &str, font: &Path, output: PathBuf) -> LetteringArgs {
    LetteringArgs {
        baste: false,
        cloth: ClothArgs::default(),
        report: crate::cli::ReportArgs::default(),
        text: text.to_string(),
        font: font.to_path_buf(),
        output,
        profile: None,
        format: None,
        preview: None,
        scale: None,
        height: None,
        fit: false,
        turn: None,
        thread: Vec::new(),
        face: 0,
        instance: "regular".to_string(),
        axes: None,
        align: Align::Left,
        letter_spacing: 0.0,
        word_spacing: 0.0,
        line_height: 0.0,
        trim: Trim::Off,
        color_sort: ColourSort::Off,
        back_and_forth: true,
        widen_percent: 0.0,
        bend: 0.0,
        path: None,
        text_position: TextPosition::Left,
        vertical_text_position: VerticalPosition::Top,
        set: Vec::new(),
    }
}

/// Whether `stderr` has no warning and no error: the planner may note needle points it left out.
fn quiet(stderr: &str) -> bool {
    stderr.lines().all(|line| line.starts_with("info ") || line.starts_with("  "))
}

/// The size of the design in the machine file at `path`, in millimetres, and its stitches.
fn sewn(path: &Path) -> (f64, f64, usize) {
    let decoded = stitchcraft_formats::decode(&std::fs::read(path).unwrap()).unwrap();
    let bounds = decoded.plan.bounds().unwrap();
    (bounds.width(), bounds.height(), decoded.plan.stats().stitches)
}

#[test]
fn req_cli_051_the_report_of_a_text_says_its_font_its_file_and_its_picture() {
    let dir = TempDir::new("lettering-report");
    let font = font_in(&dir, r#", "size": 10"#);
    let (output, preview, path) = (dir.join("hi.pes"), dir.join("hi.png"), dir.join("hi.json"));
    let report = crate::cli::ReportArgs { report: Some(path.clone()) };
    let out = run(&LetteringArgs { preview: Some(preview.clone()), report, ..args("Hi", &font, output.clone()) });
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
    let report: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        (report["text"].as_str(), report["font"].as_str(), report["profile"].as_str()),
        (Some("Hi"), font.to_str(), Some(profiles::REFERENCE.listed_id))
    );
    assert_eq!((report["file"]["path"].as_str(), report["preview"]["path"].as_str()), (output.to_str(), preview.to_str()));
    assert_eq!(report["stitches"].as_u64(), Some(sewn(&output).2 as u64));
    assert!(report["preview"]["width"].as_u64() > Some(0) && report["preview"]["height"].as_u64() > Some(0));
}

#[test]
fn req_font_014_a_word_sews_for_the_pe800_inside_its_hoop() {
    let dir = TempDir::new("lettering");
    let font = font_in(&dir, r#", "size": 10, "min_scale": 0.5, "max_scale": 3"#);
    let (output, preview) = (dir.join("hi.pes"), dir.join("hi.png"));
    let out = run(&LetteringArgs { preview: Some(preview.clone()), ..args("Hi", &font, output.clone()) });
    assert!(out.status == Status::Done && quiet(&out.stderr), "{}", out.stderr);
    let lines: Vec<&str> = out.stdout.lines().collect();
    assert_eq!(lines[0], "Hi · Test Font (testfont)");
    assert!(lines[1].starts_with(&format!("  file      {} (PES", output.display())), "{}", out.stdout);
    assert_eq!(lines[3], format!("  profile   {} ({})", profiles::REFERENCE.id(), profiles::REFERENCE.name()));
    assert_eq!(lines[4], "  scale     100 % (10.0 mm tall)");
    assert!(out.stdout.contains(&format!("  preview   {} (", preview.display())), "{}", out.stdout);
    assert!(std::fs::read(&preview).unwrap().starts_with(b"\x89PNG"));
    // `H` from 0 to 2 mm and `i` from 3 to 5, 10 mm tall: inside the PE800's 130 × 180 mm, with the satin's pull.
    let (width, height, stitches) = sewn(&output);
    assert!((4.5..6.0).contains(&width) && (9.5..11.0).contains(&height) && stitches > 40, "{width} × {height} mm, {stitches} stitches");
    assert!(width <= profiles::REFERENCE.hoop.width.get() && height <= profiles::REFERENCE.hoop.height.get());
    // `\n` ends a line, 15 mm above the next, and --height gives the scale over the font's size: twice as tall.
    let tall = run(&LetteringArgs { height: Some(20.0), back_and_forth: false, ..args("H\\ni", &font, output.clone()) });
    assert!(tall.status == Status::Done && quiet(&tall.stderr), "{}", tall.stderr);
    assert_eq!(tall.stdout.lines().next(), Some("H\\ni · Test Font (testfont)"));
    assert!(tall.stdout.contains("\n  scale     200 % (20.0 mm tall)\n"), "{}", tall.stdout);
    let (width, height, _) = sewn(&output);
    assert!((3.5..5.5).contains(&width) && (49.0..51.5).contains(&height), "{width} × {height} mm");
    // --scale, the spacing and the alignment reach the text, and a DST file is written by its format.
    let dst = dir.join("hi.bin");
    let spaced = LetteringArgs {
        scale: Some(50.0),
        letter_spacing: 2.0,
        word_spacing: 1.0,
        line_height: -5.0,
        align: Align::Right,
        format: Some(Format::Dst),
        back_and_forth: false,
        ..args("Hi i\\ni", &font, dst.clone())
    };
    let spaced = run(&spaced);
    assert!(spaced.status == Status::Done && quiet(&spaced.stderr), "{}", spaced.stderr);
    assert!(spaced.stdout.contains("\n  scale     50 % (5.0 mm tall)\n") && spaced.stdout.contains("(DST, "), "{}", spaced.stdout);
    // `H` 0 to 2, `i` 5 to 7 and, after a 3 + 1 mm space, 13 to 15 mm, at half the size, over 2 lines 10 mm apart.
    let (width, height, _) = sewn(&dst);
    assert!((7.0..8.5).contains(&width) && (9.5..11.0).contains(&height), "{width} × {height} mm");
}

/// How large the report `path` says a text sews, and how tall its capitals are, in millimetres.
fn told(path: &Path) -> ([f64; 2], f64) {
    let report: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    ([number(&report["size_mm"][0]), number(&report["size_mm"][1])], number(&report["height_mm"]))
}

#[test]
fn req_cli_068_a_text_is_sewn_in_the_thread_picked() {
    let dir = TempDir::new("lettering-thread");
    let font = font_in(&dir, r#", "size": 10"#);
    let sewn_in = |thread: &[&str], file: &str| {
        let thread = thread.iter().map(|thread| crate::rethread::asked(thread).unwrap()).collect();
        let out = run(&LetteringArgs { thread, ..args("Hi", &font, dir.join(file)) });
        (out.status, out.stdout, out.stderr)
    };
    let (_, drawn, _) = sewn_in(&[], "drawn.pes");
    let color = drawn.split("(#").nth(1).unwrap().split(')').next().unwrap();
    let (status, picked, _) = sewn_in(&[&format!("#{color}=Prussian Blue")], "picked.pes");
    assert!(status == Status::Done && picked.contains("1. Prussian Blue (") && !picked.contains(color), "{picked}");
    assert_eq!(sewn(&dir.join("drawn.pes")), sewn(&dir.join("picked.pes")));
    let (status, _, why) = sewn_in(&[&format!("#{color}=no such")], "wrong.pes");
    assert!(status == Status::Usage && why.contains("--thread no such: ") && !dir.join("wrong.pes").exists(), "{why}");
}

#[test]
fn req_font_072_a_text_too_large_for_the_hoop_is_set_as_large_as_the_hoop_holds() {
    let dir = TempDir::new("lettering-fit");
    let font = font_in(&dir, r#", "size": 10, "min_scale": 0.5, "max_scale": 6"#);
    let hoop = [profiles::REFERENCE.hoop.width.get(), profiles::REFERENCE.hoop.height.get()];
    let path = dir.join("hi.json");
    let fit = |text: &str, height: f64, turn: f64| {
        let report = crate::cli::ReportArgs { report: Some(path.clone()) };
        let args = LetteringArgs { report, height: Some(height), fit: true, turn: Turn::new(turn), ..args(text, &font, dir.join("hi.pes")) };
        run(&args)
    };
    // At 5 times their size 5 letters are 90 mm wide, and 10 are 190. The lines the letters are drawn with count in what is fitted, and
    // don't sew.
    let kept = fit("iiiii", 50.0, 0.0);
    assert_eq!((kept.status, told(&path).1), (Status::Done, 50.0), "{}", kept.stderr);
    let long = fit("iiiiiiiiii", 50.0, 0.0);
    assert_eq!(long.status, Status::Done, "{}", long.stderr);
    let ([across, down], height) = told(&path);
    assert!(across <= hoop[0] && across > hoop[0] - 6.0 && down < across && height < 50.0, "{across} × {down} mm, {height} mm tall");
    // Turned, the same text lies along the hoop's longer side, and is larger.
    let turned = fit("iiiiiiiiii", 50.0, 90.0);
    assert_eq!(turned.status, Status::Done, "{}", turned.stderr);
    let ([narrow, long], taller) = told(&path);
    assert!(long <= hoop[1] && long > hoop[1] - 6.0 && narrow < long && taller > height, "{narrow} × {long} mm, {taller} mm tall");
    let report: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(report["heights_mm"], json!([5.0, 60.0]));
    // A font that gives no size has no heights to tell.
    let elsewhere = TempDir::new("lettering-sizeless");
    let sizeless = font_in(&elsewhere, "");
    let report = crate::cli::ReportArgs { report: Some(path.clone()) };
    assert_eq!(run(&LetteringArgs { report, fit: true, ..args("i", &sizeless, dir.join("i.pes")) }).status, Status::Done);
    let report: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(report.get("height_mm").is_none() && report.get("heights_mm").is_none());
    // The font sews no smaller than half its size, at which 80 letters are too many for the hoop.
    let endless = fit(&"i".repeat(80), 10.0, 0.0);
    assert!(endless.status != Status::Done && endless.stderr.contains("SC-W1106") && endless.stderr.contains("SC-E0701"), "{}", endless.stderr);
}

#[test]
fn req_font_014_what_is_said_is_printed_and_an_error_writes_nothing() {
    let dir = TempDir::new("lettering");
    let font = font_in(&dir, r#", "size": 10, "min_scale": 0.5, "max_scale": 3"#);
    let output = dir.join("out.pes");
    // A warning of the scale and one of a missing character are printed, and the file is written.
    let warned = run(&LetteringArgs { scale: Some(400.0), ..args("Hx", &font, output.clone()) });
    assert_eq!(warned.status, Status::Done);
    let codes: Vec<&str> = warned.stderr.lines().filter(|line| line.starts_with("warning ")).map(|line| line.split(':').next().unwrap()).collect();
    assert_eq!(codes, ["warning SC-W1106", "warning SC-W1107"]);
    assert!(warned.stdout.contains("\n  scale     300 % (30.0 mm tall)\n") && output.exists(), "{}", warned.stdout);
    std::fs::remove_file(&output).unwrap();
    // A text wider than the hoop is refused as any design is.
    let wide = run(&LetteringArgs { letter_spacing: 150.0, ..args("Hi", &font, output.clone()) });
    assert_eq!(wide.status, Status::DesignErrors);
    assert!(
        wide.stderr.contains("error SC-E0701: The design is 155.0 × 10.0 mm") && wide.stderr.ends_with("nothing was written\n"),
        "{}",
        wide.stderr
    );
    // A text of no glyph, after what reading the font said.
    let empty = run(&args(" ", &font, output.clone()));
    assert_eq!(empty.status, Status::DesignErrors);
    assert!(empty.stderr.starts_with("error SC-E1108: None of the text's characters sews in the font `testfont`"), "{}", empty.stderr);
    assert!(!output.exists());
    // A folder that is no font, and one that isn't there.
    let bare = dir.join("bare");
    std::fs::create_dir_all(&bare).unwrap();
    let unread = run(&args("Hi", &bare, output.clone()));
    assert_eq!(unread.status, Status::DesignErrors);
    assert!(unread.stderr.starts_with("error SC-E1101: The font `bare` has no `font.json`"), "{}", unread.stderr);
    let missing = dir.join("missing");
    let gone = run(&args("Hi", &missing, output.clone()));
    assert_eq!(gone.status, Status::Io);
    assert!(gone.stderr.starts_with(&format!("stitch: cannot read {}: ", missing.display())), "{}", gone.stderr);
    assert!(!output.exists());
}

#[test]
fn req_font_014_the_options_are_checked_before_the_font_is_read() {
    let dir = TempDir::new("lettering");
    // A font without a size: its scale is named in percent alone, its folder's name when it has no other.
    let font = font_in(&dir, "");
    let output = dir.join("out.pes");
    let plain = run(&args("i", &font, output.clone()));
    assert_eq!(plain.status, Status::Done, "{}", plain.stderr);
    assert!(plain.stdout.contains("\n  scale     100 %\n"), "{}", plain.stdout);
    let tall = run(&LetteringArgs { height: Some(12.0), ..args("i", &font, output.clone()) });
    assert_eq!(tall.status, Status::Usage);
    assert_eq!(tall.stderr, "stitch: the font `testfont` gives no size in its font.json, so --height can't be told: use --scale\n");
    let missing = dir.join("missing");
    assert_eq!(run(&args("Hi", &missing, dir.join("out.png"))).status, Status::Usage, "a format no file has");
    assert_eq!(run(&LetteringArgs { profile: Some("no-such-machine".to_string()), ..args("Hi", &missing, output.clone()) }).status, Status::Usage);
    let same = run(&LetteringArgs { preview: Some(output.clone()), ..args("Hi", &missing, output.clone()) });
    assert_eq!(same.status, Status::Usage, "{}", same.stderr);
    // A font named as its folder is named once.
    let folder = dir.join("named");
    std::fs::create_dir_all(&folder).unwrap();
    for file in ["font.json", "ltr/glyphs.svg"] {
        std::fs::create_dir_all(folder.join(file).parent().unwrap()).unwrap();
        let text = std::fs::read_to_string(font.join(file)).unwrap().replace("Test Font", "named");
        std::fs::write(folder.join(file), text).unwrap();
    }
    assert_eq!(run(&args("i", &folder, output)).stdout.lines().next(), Some("i · named"));
}

/// An SVG file `name` in `dir`, 100 mm square, holding `body`.
fn svg_in(dir: &TempDir, name: &str, body: &str) -> PathBuf {
    let file = dir.join(name);
    let root = r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" width="100mm" height="100mm" viewBox="0 0 100 100">"#;
    std::fs::write(&file, format!("{root}{body}</svg>")).unwrap();
    file
}

#[test]
fn req_font_020_a_text_is_set_along_a_path_of_an_svg_file() {
    let dir = TempDir::new("lettering-path");
    let font = font_in(&dir, r#", "size": 10, "min_scale": 0.5, "max_scale": 3"#);
    let output = dir.join("out.pes");
    let line = |id: &str, d: &str, more: &str| format!(r#"<path id="{id}" d="{d}" style="fill:none;stroke:#000000" {more}/>"#);
    // The path labelled `batch lettering` is the one, wherever it lies in the file: it runs down, and so
    // does the text, in the path's place on the page.
    let labelled = [line("across", "M 10,10 L 90,10", ""), line("down", "M 50,20 L 50,90", r#"inkscape:label="batch lettering""#)].concat();
    let file = svg_in(&dir, "labelled.svg", &labelled);
    let down = run(&LetteringArgs { path: Some(file.clone()), ..args("HiH", &font, output.clone()) });
    assert_eq!(down.status, Status::Done, "{}", down.stderr);
    assert!(down.stdout.contains(&format!("\n  path      the path labelled `batch lettering` of {}\n", file.display())), "{}", down.stdout);
    let (width, height, _) = sewn(&output);
    assert!((width - 10.0).abs() < 1.0 && (height - 10.0).abs() < 1.0, "{width} × {height}");
    // Without a label, the file's first path: the text runs across, from the path's start.
    let file = svg_in(&dir, "first.svg", &[line("across", "M 10,10 L 90,10", ""), line("down", "M 50,20 L 50,90", "")].concat());
    let across = run(&LetteringArgs { path: Some(file.clone()), text_position: TextPosition::Stretch, ..args("HiH", &font, output.clone()) });
    assert_eq!(across.status, Status::Done, "{}", across.stderr);
    assert!(across.stdout.contains(&format!("\n  path      the first path, `svg:across:stroke` of {}\n", file.display())), "{}", across.stdout);
    let (width, height, _) = sewn(&output);
    assert!((width - 80.0).abs() < 1.0 && (height - 10.0).abs() < 1.0, "{width} × {height}");
    // Hanging from the path, the text is the same size, and what the path's file and the text said is printed.
    let short = svg_in(&dir, "short.svg", &line("short", "M 10,10 L 12,10", ""));
    let hung = run(&LetteringArgs { path: Some(short), vertical_text_position: VerticalPosition::Bottom, ..args("HiH", &font, output.clone()) });
    assert_eq!(hung.status, Status::Done, "{}", hung.stderr);
    assert!(hung.stderr.contains("warning SC-W1109: A line of the text is 10.0 mm long, and its path is 2.0 mm long."), "{}", hung.stderr);
    std::fs::remove_file(&output).unwrap();
    // A file without a path that paints, one that is no SVG file, one that isn't there, and a path without
    // length: nothing is written.
    let empty = run(&LetteringArgs { path: Some(svg_in(&dir, "empty.svg", "")), ..args("HiH", &font, output.clone()) });
    assert_eq!(empty.status, Status::Usage);
    assert!(empty.stderr.ends_with("empty.svg has no path that paints to set the text along: give one a stroke\n"), "{}", empty.stderr);
    let bad = dir.join("bad.svg");
    std::fs::write(&bad, "<svg><path").unwrap();
    let unread = run(&LetteringArgs { path: Some(bad), ..args("HiH", &font, output.clone()) });
    assert_eq!(unread.status, Status::DesignErrors);
    assert!(unread.stderr.starts_with("error SC-E0801") && unread.stderr.ends_with("nothing was written\n"), "{}", unread.stderr);
    let missing = run(&LetteringArgs { path: Some(dir.join("none.svg")), ..args("HiH", &font, output.clone()) });
    assert_eq!(missing.status, Status::Io);
    let still = svg_in(&dir, "still.svg", &line("still", "M 10,10 L 10,10 M 0,0 L 5,5", ""));
    let unset = run(&LetteringArgs { path: Some(still), ..args("HiH", &font, output.clone()) });
    assert_eq!(unset.status, Status::DesignErrors);
    assert!(unset.stderr.contains("error SC-E1108: The path to set the text along has no length"), "{}", unset.stderr);
    assert!(!output.exists());
}

#[test]
fn req_font_020_the_trims_the_sort_and_back_and_forth_are_passed_on() {
    let dir = TempDir::new("lettering-order");
    let font = font_in(&dir, r#", "size": 10, "min_scale": 0.5, "max_scale": 3"#);
    let output = dir.join("out.pes");
    let trims = |args: &LetteringArgs| {
        let outcome = run(args);
        assert_eq!(outcome.status, Status::Done, "{}", outcome.stderr);
        (stitchcraft_formats::decode(&std::fs::read(&output).unwrap()).unwrap().plan.stats().trims, outcome.stderr)
    };
    // The font's letters are joined by the route: a trim after each cuts the joins.
    let (joined, _) = trims(&args("Hi", &font, output.clone()));
    let (cut, _) = trims(&LetteringArgs { trim: Trim::Glyph, ..args("Hi", &font, output.clone()) });
    assert_eq!((joined, cut), (0, 1));
    // The font sews one way and doesn't sort: asked for both, it says so twice, and not when neither is asked.
    let (_, said) = trims(&LetteringArgs { color_sort: ColourSort::All, ..args("Hi\\nHi", &font, output.clone()) });
    assert_eq!(said.matches("warning SC-W1110").count(), 2, "{said}");
    let (_, said) = trims(&LetteringArgs { back_and_forth: false, ..args("Hi\\nHi", &font, output.clone()) });
    assert_eq!(said.matches("warning SC-W1110").count(), 0, "{said}");
}

/// The letters font, built in code, written as a file in `dir`: a font file is read from a path.
fn letters_in(dir: &TempDir) -> PathBuf {
    let file = dir.join("letters.ttf");
    std::fs::write(&file, stitchcraft_testkit::fonts::letters()).unwrap();
    file
}

#[test]
fn req_font_038_a_font_file_sews_at_its_capitals_height() {
    let dir = TempDir::new("lettering-file");
    let font = letters_in(&dir);
    let output = dir.join("out.pes");
    let out = run(&LetteringArgs { height: Some(12.0), trim: Trim::Word, ..args("vi H", &font, output.clone()) });
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
    let lines: Vec<&str> = out.stdout.lines().collect();
    assert_eq!(lines[0], "vi H · letters.ttf");
    assert_eq!(lines[4], "  height    12.0 mm, the capitals'");
    // H is 12 mm tall, and the text as wide as v, i and H at 12 / 700 mm a unit, less the H's own side bearings.
    let (_, tall, stitches) = sewn(&output);
    assert!((tall - 12.0).abs() < 0.8 && stitches > 100, "{tall} {stitches}");
}

#[test]
fn req_font_072_a_font_file_s_text_is_fitted_too_and_turned() {
    let dir = TempDir::new("lettering-file-fit");
    let (font, path) = (letters_in(&dir), dir.join("out.json"));
    let report = crate::cli::ReportArgs { report: Some(path.clone()) };
    let args = LetteringArgs { report, height: Some(100.0), fit: true, turn: Turn::new(-90.0), ..args("HHHH", &font, dir.join("out.pes")) };
    let out = run(&args);
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
    let ([across, down], height) = told(&path);
    let hoop = profiles::REFERENCE.hoop.height.get();
    assert!(down <= hoop && down > hoop - 3.0 && across < down && height < 100.0, "{across} × {down} mm, {height} mm tall");
}

#[test]
fn req_font_038_a_font_file_takes_its_own_options_and_refuses_an_embroidery_font_s() {
    let dir = TempDir::new("lettering-file-options");
    let font = letters_in(&dir);
    let output = dir.join("out.pes");
    let no_height = run(&args("H", &font, output.clone()));
    assert_eq!(no_height.status, Status::Usage);
    assert!(no_height.stderr.contains("--height"), "{}", no_height.stderr);
    for (given, args) in [
        ("--scale", LetteringArgs { scale: Some(50.0), height: None, ..args("H", &font, output.clone()) }),
        ("--color-sort", LetteringArgs { color_sort: ColourSort::All, height: Some(9.0), ..args("H", &font, output.clone()) }),
        ("--back-and-forth", LetteringArgs { back_and_forth: false, height: Some(9.0), ..args("H", &font, output.clone()) }),
        ("--widen-percent", LetteringArgs { widen_percent: 10.0, height: Some(9.0), ..args("H", &font, output.clone()) }),
        ("--path", LetteringArgs { path: Some(dir.join("line.svg")), height: Some(9.0), ..args("H", &font, output.clone()) }),
    ] {
        let refused = run(&args);
        assert_eq!(refused.status, Status::Usage, "{given}");
        assert!(refused.stderr.contains(given), "{given}: {}", refused.stderr);
    }
    // The font isn't variable: an instance by name is refused, and so are axes that don't read.
    let bold = run(&LetteringArgs { height: Some(9.0), instance: "Bold".to_string(), ..args("H", &font, output.clone()) });
    assert!(bold.stderr.contains("error SC-E1122"), "{}", bold.stderr);
    let axes = run(&LetteringArgs { height: Some(9.0), axes: Some("weight".to_string()), ..args("H", &font, output.clone()) });
    assert!(axes.stderr.contains("error SC-E1122"), "{}", axes.stderr);
    let face = run(&LetteringArgs { height: Some(9.0), face: 3, ..args("H", &font, output.clone()) });
    assert!(face.stderr.contains("error SC-E1121"), "{}", face.stderr);
    assert!(!output.exists());
    // A font file's options are refused with an embroidery font's folder.
    let folder = font_in(&dir, "");
    let on_folder = run(&LetteringArgs { face: 1, ..args("Hi", &folder, output) });
    assert_eq!(on_folder.status, Status::Usage);
    assert!(on_folder.stderr.contains("--face"), "{}", on_folder.stderr);
}

#[test]
fn req_font_038_a_font_is_named_in_the_craft_fonts_folder_only_when_one_is_set() {
    use sha2::{Digest, Sha256};
    let dir = TempDir::new("lettering-craft-fonts");
    let bytes = stitchcraft_testkit::fonts::letters();
    let sum = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect::<String>();
    std::fs::create_dir_all(dir.join("fonts/letters")).unwrap();
    std::fs::write(dir.join("fonts/letters/Letters-Regular.ttf"), &bytes).unwrap();
    let line = format!("Letters | Regular | fonts/letters/Letters-Regular.ttf | Latn | OFL-1.1 | x | {sum} | y\n");
    std::fs::write(dir.join("fonts/latin-manifest.txt"), line).unwrap();
    let checkout = Some(dir.join("").into_os_string());
    let named = Path::new("Letters Regular");
    assert_eq!(font_file(named, checkout.clone(), &Report::new(None)).unwrap(), ("Letters Regular".to_string(), bytes));
    // A name the manifests don't list is a usage error.
    assert_eq!(font_file(Path::new("Elk Serif"), checkout, &Report::new(None)).unwrap_err().status, Status::Usage);
    // Without a folder, or with an empty one, the name is a path that can't be read.
    for unset in [None, Some(std::ffi::OsString::new())] {
        let unread = font_file(named, unset, &Report::new(None)).unwrap_err();
        assert_eq!(unread.status, Status::Io, "{}", unread.stderr);
    }
}

#[test]
fn req_font_038_what_a_glyph_says_several_times_is_said_once_with_its_count() {
    let said = |id: &str, code: Code| Diagnostic::new(code, "A part sews nothing.").with_element(stitchcraft_core::ElementId::new(id).unwrap());
    let folded = per_glyph(vec![
        said("glyph-0#1", Code::StrokeTooSmall),
        said("glyph-0#2", Code::StrokeTooSmall),
        said("glyph-0", Code::StrokeTooSmall),
        said("glyph-1#1", Code::StrokeTooSmall),
        Diagnostic::new(Code::StrokeTooSmall, "No element."),
        Diagnostic::new(Code::StrokeTooSmall, "No element."),
    ]);
    let messages: Vec<&str> = folded.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(messages, ["A part sews nothing. This letter says it 3 times.", "A part sews nothing.", "No element.", "No element."]);
}

#[test]
fn req_auto_219_set_asks_a_font_file_s_glyphs_for_the_even_zigzag_on_open_columns() {
    // The letters of the code-built font at capitals 8 mm sew narrow open columns: with the rules set, their
    // needle points change, and without them they sew as before.
    let dir = TempDir::new("lettering-set");
    let font = letters_in(&dir);
    let file = |name: &str, set: Vec<(String, String)>| {
        let output = dir.join(name);
        let out = run(&LetteringArgs { height: Some(8.0), set, ..args("iH", &font, output.clone()) });
        assert_eq!(out.status, Status::Done, "{}", out.stderr);
        // The needle points; the file's header names the design after the file.
        let decoded = stitchcraft_formats::decode(&std::fs::read(output).unwrap()).unwrap();
        decoded.plan.stitches().map(|stitch| (stitch.at.x(), stitch.at.y())).collect::<Vec<_>>()
    };
    // The columns are asked for: the letters' narrow parts sew rows by default (`REQ-AUTO-226`).
    let rule = |key: &str, value: &str| (key.to_string(), value.to_string());
    let columns = rule("auto_narrow_rows", "false");
    let plain = file("plain.pes", vec![columns.clone()]);
    let even = file("even.pes", vec![columns.clone(), rule("auto_even_zigzag_below_mm", "2.5"), rule("auto_even_zigzag_open", "true")]);
    let unset = file("unset.pes", vec![columns, rule("auto_even_zigzag_below_mm", "2.5")]);
    assert_ne!(plain, even);
    assert_eq!(plain, unset);
}
