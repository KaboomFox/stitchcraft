//! `stitch font sample` on fonts built in code (`REQ-FONT-043`, `REQ-FONT-044`): no font file of anyone's is
//! used.

use stitchcraft_testkit::temp::TempDir;

use super::*;

/// `stitch font sample FONT -o OUT` with `more` options.
fn args(font: &Path, output: PathBuf, more: impl FnOnce(&mut SampleArgs)) -> SampleArgs {
    let mut args = SampleArgs {
        font: font.to_path_buf(),
        output,
        profile: None,
        format: None,
        preview: None,
        report: None,
        face: 0,
        instance: glyphs::INSTANCE.default.to_string(),
        axes: None,
        least_height: None,
        greatest_height: None,
        all_glyphs: false,
        characters: None,
    };
    more(&mut args);
    args
}

/// The word font built in code, written to `dir`.
fn word_file(dir: &TempDir) -> PathBuf {
    let path = dir.join("word.ttf");
    std::fs::write(&path, stitchcraft_testkit::fonts::word()).unwrap();
    path
}

/// An embroidery font folder in `dir`, 10 mm tall and sewn from 5 to 20 mm: `a` and `b` satin columns and
/// `r` a running stitch, each advancing 5 mm, with `a b` kerned.
fn embroidery_in(dir: &TempDir) -> PathBuf {
    let folder = dir.join("columns");
    std::fs::create_dir_all(&folder).unwrap();
    let px = |mm: f64| mm * 96.0 / 25.4;
    let json = format!(
        r#"{{"name": "Columns", "size": 10, "min_scale": 0.5, "max_scale": 2, "auto_satin": false, "horiz_adv_x_default": {}, "kerning_pairs": {{"a b": 2}}}}"#,
        px(5.0)
    );
    let glyph = |label: &str, d: &str, more: &str| {
        format!(
            r#"<g inkscape:groupmode="layer" inkscape:label="GlyphLayer-{label}"><path id="p{label}" d="{d}" style="fill:none;stroke:#000000" {more}/></g>"#
        )
    };
    let file = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" xmlns:inkstitch="http://inkstitch.org/namespace" width="100mm" height="100mm" viewBox="0 0 100 100"><metadata><inkstitch:inkstitch_svg_version>3</inkstitch:inkstitch_svg_version></metadata><sodipodi:namedview id="base"><sodipodi:guide position="0,30" orientation="0,1" inkscape:label="baseline"/></sodipodi:namedview>{}{}{}</svg>"#,
        glyph("a", "M 1,60 L 1,70 M 2,60 L 2,70", r#"inkstitch:satin_column="true""#),
        glyph("b", "M 1,60 L 1,70 M 2,60 L 2,70", r#"inkstitch:satin_column="true""#),
        glyph("r", "M 1,60 L 1,70", "")
    );
    std::fs::write(folder.join("font.json"), json).unwrap();
    std::fs::write(folder.join("ltr.svg"), file).unwrap();
    folder
}

/// The keys of a JSON object, sorted, and of each object in it by its key, as `key.inner`; an array's are its
/// first item's, as `key[].inner`.
fn keys(value: &Value, prefix: &str, into: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                let path = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
                into.push(path.clone());
                // A map by id, such as the stitch types', has the font's own keys: they aren't fields.
                if !["stitch_types", "said"].contains(&key.as_str()) {
                    keys(inner, &path, into);
                }
            }
        }
        Value::Array(items) => {
            if let Some(first) = items.first() {
                keys(first, &format!("{prefix}[]"), into);
            }
        }
        _ => {}
    }
}

#[test]
fn req_font_043_a_font_files_sample_is_written_with_its_previews_and_report() {
    let dir = TempDir::new("font-sample");
    let font = word_file(&dir);
    let out = run_sample(&args(&font, dir.join("sample.pes"), |a| {
        a.report = Some(dir.join("sample.json"));
        a.preview = Some(dir.join("sample.png"));
    }));
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
    assert!(dir.join("sample.pes").exists() && dir.join("sample.png").exists() && dir.join("sample.json").exists());
    assert!(!dir.join("sample-2.pes").exists());
    assert!(out.stdout.starts_with("sample of word.ttf\n  profile   "), "{}", out.stdout);
    assert!(out.stdout.contains("  heights   6.0 and 25.0 mm\n  kerning   3 pairs sewn of 3 found\n"), "{}", out.stdout);
    assert!(out.stdout.contains("  rows      glyphs at 6.0 mm, glyphs at 25.0 mm"), "{}", out.stdout);
    assert!(out.stdout.contains("  at 6.0 mm  8 glyphs, "), "{}", out.stdout);
    assert!(out.stdout.contains("  preview   "), "{}", out.stdout);
    // The pangrams' words without the font's letters are left out, and said so.
    assert!(out.stderr.contains("SC-W1130"), "{}", out.stderr);
}

#[test]
fn req_font_043_sheets_after_the_first_are_numbered_beside_it() {
    let dir = TempDir::new("font-sample");
    let font = word_file(&dir);
    let out = run_sample(&args(&font, dir.join("tall.pes"), |a| {
        a.greatest_height = Some(60.0);
        a.preview = Some(dir.join("tall.png"));
    }));
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
    assert!(dir.join("tall-2.pes").exists() && dir.join("tall-2.png").exists());
    assert!(out.stdout.contains("tall-2.pes"), "{}", out.stdout);
    assert_eq!(numbered(Path::new("a/s.pes"), 0), PathBuf::from("a/s.pes"));
    assert_eq!(numbered(Path::new("a/s.pes"), 2), PathBuf::from("a/s-3.pes"));
    assert_eq!(numbered(Path::new("a/s"), 1), PathBuf::from("a/s-2"));
}

#[test]
fn req_font_043_an_embroidery_fonts_sample_takes_its_own_heights() {
    let dir = TempDir::new("font-sample");
    let font = embroidery_in(&dir);
    let out = run_sample(&args(&font, dir.join("columns.pes"), |_| {}));
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
    assert!(out.stdout.contains("  heights   5.0 and 20.0 mm\n  kerning   1 pairs sewn of 1 found\n"), "{}", out.stdout);
    for (option, given) in [
        ("--least-height", (|a: &mut SampleArgs| a.least_height = Some(4.0)) as fn(&mut SampleArgs)),
        ("--greatest-height", |a| a.greatest_height = Some(30.0)),
        ("--face", |a| a.face = 1),
        ("--instance", |a| a.instance = "Bold".to_string()),
        ("--axes", |a| a.axes = Some("wght=700".to_string())),
    ] {
        let out = run_sample(&args(&font, dir.join("refused.pes"), given));
        assert_eq!(out.status, Status::Usage, "{option}");
        assert!(out.stderr.contains(&format!("{option} sets a font file's sample")), "{}", out.stderr);
    }
    assert!(!dir.join("refused.pes").exists());
}

#[test]
fn req_font_043_a_font_that_cant_be_read_or_set_writes_nothing() {
    let dir = TempDir::new("font-sample");
    let font = word_file(&dir);
    let heights = run_sample(&args(&font, dir.join("s.pes"), |a| a.least_height = Some(30.0)));
    assert_eq!(heights.status, Status::DesignErrors, "{}", heights.stderr);
    assert!(heights.stderr.contains("SC-E1108"), "{}", heights.stderr);
    let missing = run_sample(&args(&dir.join("none.ttf"), dir.join("s.pes"), |_| {}));
    assert_eq!(missing.status, Status::Io, "{}", missing.stderr);
    std::fs::write(dir.join("noise.ttf"), b"not a font").unwrap();
    let noise = run_sample(&args(&dir.join("noise.ttf"), dir.join("s.pes"), |_| {}));
    assert!(noise.stderr.contains("SC-E1121"), "{}", noise.stderr);
    let instance = run_sample(&args(&font, dir.join("s.pes"), |a| a.axes = Some("wght".to_string())));
    assert!(instance.stderr.contains("SC-E1122"), "{}", instance.stderr);
    std::fs::create_dir_all(dir.join("empty")).unwrap();
    let folder = run_sample(&args(&dir.join("empty"), dir.join("s.pes"), |_| {}));
    assert_eq!(folder.status, Status::DesignErrors, "{}", folder.stderr);
    let same = run_sample(&args(&font, dir.join("s.pes"), |a| a.report = Some(dir.join("s.pes"))));
    assert_eq!(same.status, Status::Usage);
    let format = run_sample(&args(&font, dir.join("s.xyz"), |_| {}));
    assert_eq!(format.status, Status::Usage);
    assert!(!dir.join("s.pes").exists());
}

#[test]
fn req_font_044_the_reports_fields_are_pinned() {
    let dir = TempDir::new("font-sample");
    let font = word_file(&dir);
    let out = run_sample(&args(&font, dir.join("s.pes"), |a| a.report = Some(dir.join("s.json"))));
    assert_eq!(out.status, Status::Done, "{}", out.stderr);
    let report: Value = serde_json::from_slice(&std::fs::read(dir.join("s.json")).unwrap()).unwrap();
    let mut fields = Vec::new();
    keys(&report, "", &mut fields);
    // M15.5 to M15.8 are measured by these fields: a change here is a change of what they read.
    let pinned = [
        "diagnostics",
        "diagnostics[].code",
        "diagnostics[].element",
        "diagnostics[].message",
        "diagnostics[].severity",
        "font",
        "glyphs",
        "glyphs[].diagnostics",
        "glyphs[].diagnostics[].code",
        "glyphs[].diagnostics[].element",
        "glyphs[].diagnostics[].message",
        "glyphs[].diagnostics[].severity",
        "glyphs[].glyph",
        "glyphs[].height_mm",
        "glyphs[].jumps",
        "glyphs[].jumps_inside",
        "glyphs[].refused",
        "glyphs[].stitch_types",
        "glyphs[].stitches",
        "glyphs[].trims",
        "heights_mm",
        "kerning_pairs",
        "kerning_pairs.found",
        "kerning_pairs.sewn",
        "kerning_pairs.sewn[].kern_mm",
        "kerning_pairs.sewn[].pair",
        "on_sheets",
        "profile",
        "sheets",
        "sheets[].color_changes",
        "sheets[].file",
        "sheets[].file.bytes",
        "sheets[].file.format",
        "sheets[].file.path",
        "sheets[].file.sha256",
        "sheets[].jumps",
        "sheets[].rows",
        "sheets[].rows[].height_mm",
        "sheets[].rows[].part",
        "sheets[].rows[].text",
        "sheets[].size_mm",
        "sheets[].stitches",
        "sheets[].trims",
        "totals",
        "totals[].glyphs",
        "totals[].glyphs_with_jumps",
        "totals[].height_mm",
        "totals[].jumps",
        "totals[].jumps_inside",
        "totals[].mixed",
        "totals[].refused",
        "totals[].said",
        "totals[].stitch_types",
        "totals[].stitches",
        "totals[].trims",
    ];
    assert_eq!(fields, pinned);
    // The values a glyph and a total give, for the word font's O at 25 mm.
    let o = report["glyphs"].as_array().unwrap().iter().find(|g| g["glyph"] == "O" && g["height_mm"] == 25.0).unwrap();
    assert_eq!(o["refused"], false);
    assert!(o["stitches"].as_u64().unwrap() > 0);
    assert_eq!(report["totals"][1]["glyphs"], 8);
    assert_eq!(report["kerning_pairs"]["sewn"][0], json!({ "pair": "LY", "kern_mm": -3.93 }));
    assert_eq!(report["heights_mm"], json!([6.0, 25.0]));
}

#[test]
fn req_font_046_the_sheets_sew_basic_latin_unless_asked_for_every_glyph_or_named_ones() {
    let dir = TempDir::new("font-sample");
    let font = word_file(&dir);
    let latin = run_sample(&args(&font, dir.join("latin.pes"), |a| a.report = Some(dir.join("latin.json"))));
    assert_eq!(latin.status, Status::Done, "{}", latin.stderr);
    let rest = "; --all-glyphs sews every one, --characters TEXT the ones you name\n";
    assert!(latin.stdout.contains(&format!("  glyphs    6 of the 8 measured on the sheets{rest}")), "{}", latin.stdout);
    assert!(latin.stderr.contains("SC-W1130") && latin.stderr.contains("The sheets sew 6 of the font's 8 glyphs"), "{}", latin.stderr);
    // The report measures every glyph, and names those on the sheets.
    let report: Value = serde_json::from_slice(&std::fs::read(dir.join("latin.json")).unwrap()).unwrap();
    assert_eq!(report["glyphs"].as_array().unwrap().len(), 16);
    assert_eq!(report["on_sheets"], json!(["A", "E", "L", "O", "V", "Y"]));
    let all = run_sample(&args(&font, dir.join("all.pes"), |a| a.all_glyphs = true));
    assert!(all.stdout.contains("  glyphs    8 of the 8 measured on the sheets\n"), "{}", all.stdout);
    let named = run_sample(&args(&font, dir.join("named.pes"), |a| a.characters = Some("VA".to_string())));
    assert!(named.stdout.contains(&format!("  glyphs    2 of the 8 measured on the sheets{rest}")), "{}", named.stdout);
    assert_eq!(
        on_sheets(&args(&font, dir.join("x.pes"), |a| {
            a.all_glyphs = true;
            a.characters = Some("V".to_string());
        })),
        OnSheets::Named("V".to_string())
    );
}
