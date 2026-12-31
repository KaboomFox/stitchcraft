//! VectorCraft's shots before VectorCraft runs: the tolerance, the declarations, and the window's job.

use stitchcraft_params::Family;

use super::*;
use crate::shots::load;

/// A PNG of `width` × 10 grey pixels, `changed` of which in the first row are 9 lighter.
fn picture(width: u32, changed: usize) -> Vec<u8> {
    let mut pixmap = tiny_skia::Pixmap::new(width, 10).unwrap();
    pixmap.fill(tiny_skia::Color::from_rgba8(100, 100, 100, 255));
    for pixel in pixmap.data_mut().as_chunks_mut::<4>().0.iter_mut().take(changed) {
        pixel[0] = 109;
    }
    pixmap.encode_png().unwrap()
}

/// A PNG of `width` × `height` grey pixels, with the `block` (x, y, width, height) 9 lighter in red.
fn picture_with(width: u32, height: u32, block: (u32, u32, u32, u32)) -> Vec<u8> {
    let mut pixmap = tiny_skia::Pixmap::new(width, height).unwrap();
    pixmap.fill(tiny_skia::Color::from_rgba8(100, 100, 100, 255));
    let (bx, by, bw, bh) = block;
    for (i, pixel) in pixmap.data_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let i = u32::try_from(i).unwrap();
        let (x, y) = (i % width, i / width);
        if (bx..bx + bw).contains(&x) && (by..by + bh).contains(&y) {
            pixel[0] = 109;
        }
    }
    pixmap.encode_png().unwrap()
}

#[test]
fn a_change_in_one_place_is_never_close() {
    // A setting's value changed in a dialog: 600 pixels of a 400 × 1,400 picture, 0.11 % of it.
    let committed = picture_with(400, 1400, (0, 0, 0, 0));
    assert!(!close(&committed, &picture_with(400, 1400, (200, 700, 30, 20))));
    // A few pixels apart in each of several places stay close, as an anti-aliased edge moved.
    let mut scattered = tiny_skia::Pixmap::decode_png(&committed).unwrap();
    for (i, pixel) in scattered.data_mut().as_chunks_mut::<4>().0.iter_mut().enumerate().filter(|(i, _)| i % 997 == 0) {
        pixel[0] = 109 + u8::try_from(i % 2).unwrap();
    }
    assert!(close(&committed, &scattered.encode_png().unwrap()));
}

#[test]
fn a_ui_shot_the_window_took_no_picture_of_is_an_error() {
    let ui = shot(UI, "plugins = [\"fill\"]\nmenu = [\"Effect\"]");
    let entry = json!({ "id": "probe", "picture": "/no/such/picture.png" });
    let mut findings = Findings::default();
    kept(&util::root(), &[(&ui, entry)], true, &mut findings).unwrap();
    assert!(findings.errors.iter().any(|e| e.contains("shot `probe`: VectorCraft's window took no picture")), "{:?}", findings.errors);
}

#[test]
fn pictures_within_two_pixels_in_a_thousand_are_the_same() {
    let committed = picture(100, 0);
    assert!(close(&committed, &picture(100, 2)), "2 of 1,000 pixels apart");
    assert!(!close(&committed, &picture(100, 3)), "3 of 1,000 pixels apart");
    assert!(!close(&committed, &picture(99, 0)), "another size");
    assert!(!close(&committed, b"not a picture"));
    // 8 apart in a channel is within the tolerance.
    let mut pixmap = tiny_skia::Pixmap::decode_png(&committed).unwrap();
    pixmap.data_mut().iter_mut().step_by(4).for_each(|red| *red += TOLERANCE);
    assert!(close(&committed, &pixmap.encode_png().unwrap()));
}

/// A `kind` shot `probe`, as `docs/shots.toml` would declare it with `toml`.
fn shot(kind: &str, toml: &str) -> Shot {
    toml::from_str(&format!("id = \"probe\"\nkind = \"{kind}\"\nalt = \"A probe\"\n{toml}")).unwrap()
}

#[test]
fn a_vectorcraft_shot_is_declared_with_its_kind_s_fields() {
    let declared = load(&util::root()).unwrap();
    for shot in declared.iter().filter(|shot| matches!(shot.kind.as_str(), RENDER | UI)) {
        assert_eq!(problems(shot), Vec::<String>::new(), "{}", shot.id);
    }
    let render =
        shot(RENDER, "plugins = [\"zigzag\"]\nsteps = [{ export = \"x.png\" }, { apply = \"lace\" }]\nmenu = [\"Effect\"]\nstyle = \"simple\"");
    assert_eq!(
        problems(&render),
        [
            "there is no module `zigzag`",
            "its steps export nothing: the shot exports what it shows",
            "`apply = \"lace\"` names no stitch family",
            "`sheet`, `elements`, `fixture`, `panels`, `allow` and `style` are a stitch shot's",
            "`menu`, `dialog`, `panel` and `commands` are a vectorcraft-ui shot's",
        ]
    );
    // VectorCraft keeps a module's last error only until its next success: one apply a family.
    let twice = shot(RENDER, "plugins = [\"fill\"]\nsteps = [{ apply = \"fill\" }, { apply = \"satin\" }, { apply = \"fill\" }]");
    assert_eq!(
        problems(&twice),
        [
            "it applies `satin` without installing that module",
            "it applies `fill` twice: VectorCraft keeps a module's last error only until its next success, so the second could hide the first's",
        ]
    );
    assert_eq!(
        problems(&shot(UI, "plugins = [\"fill\"]\nscale = 2.0\ndialog = \"satin\"")),
        [
            "a vectorcraft-ui shot presses a `menu` path",
            "`scale` is a vectorcraft-render shot's: the window's pictures are its pixels",
            "its dialog is `satin`'s, which it doesn't install",
        ]
    );
    assert_eq!(problems(&shot(UI, "menu = [\"Effect\"]\ndialog = \"lace\"")), ["`dialog = \"lace\"` names no live effect"]);
    assert_eq!(problems(&shot(UI, "menu = [\"Effect\"]\ndocument = \"a.vectorcraft\"")), ["`document` is a vectorcraft-render shot's"]);
    assert_eq!(problems(&shot(RENDER, "document = \"a.svg\"")), ["its document `a.svg` is not a `.vectorcraft` file"]);
}

#[test]
fn the_window_s_job_names_the_dialog_s_row_and_its_parameters_from_the_manifest() {
    let ui = shot(UI, "plugins = [\"fill\"]\nmenu = [\"Effect\", \"Plug-ins\"]\ndialog = \"fill\"");
    let entry = job(&ui, Path::new("/out/probe.vectorcraft"), Path::new("/modules"), Path::new("/out/probe.png"), None).unwrap();
    let manifest = stitchcraft_vc_plugin::manifest::family(Family::Fill);
    assert_eq!(entry["dialog"]["row"], json!(manifest.name));
    let params = entry["dialog"]["params"].as_array().unwrap();
    // The rows it shows at the defaults, by label: the tatami fill's, and not the other methods'.
    let shown = stitchcraft_vc_plugin::dialog::shown_at_defaults(&manifest.params);
    assert!(shown.len() < manifest.params.len());
    assert_eq!(params.len(), shown.len());
    // Each with the control VectorCraft gives its type.
    for row in [json!(["Angle", "text_field"]), json!(["Fill method", "combo_box"]), json!(["Sew the fill", "check_box"])] {
        assert!(params.contains(&row), "{row} in {params:?}");
    }
    assert_eq!(control(&Schema::Int { min: 0, max: 1, default: 0 }), "text_field");
    assert_eq!(entry["window"], json!([1440, 3400]), "a dialog's picture is taken in a taller window");
    assert_eq!(entry["menu"], json!(["Effect", "Plug-ins"]));
    assert_eq!(entry["plugins"], json!([{ "path": Path::new("/modules").join("fill.wasm").to_string_lossy() }]));
    // The Lettering effect's dialog is no stitch family's, and shows every row.
    let lettering = shot(UI, "plugins = [\"lettering\"]\nmenu = [\"Effect\", \"Plug-ins\"]\ndialog = \"lettering\"");
    assert_eq!(problems(&lettering), Vec::<String>::new());
    let entry = job(&lettering, Path::new("/d"), Path::new("/m"), Path::new("/p"), None).unwrap();
    let rows = entry["dialog"]["params"].as_array().unwrap();
    assert_eq!(
        (entry["dialog"]["row"].as_str(), rows.len()),
        (Some("StitchCraft Lettering"), stitchcraft_vc_plugin::manifest::lettering().params.len())
    );
    assert_eq!((&rows[0], &rows[rows.len() - 1]), (&json!(["Font", "combo_box"]), &json!(["Another font", "text_field"])));
    // A menu's picture has no dialog, and the window keeps its size.
    let menu = shot(UI, "plugins = [\"fill\"]\nmenu = [\"Effect\", \"Plug-ins\"]");
    let entry = job(&menu, Path::new("/d"), Path::new("/m"), Path::new("/p"), None).unwrap();
    assert_eq!((&entry["dialog"], &entry["window"], &entry["profile"]), (&Value::Null, &Value::Null, &Value::Null));
}

#[test]
fn a_panel_shot_traces_a_picture_and_presses_the_panel_s_row_of_the_window_menu() {
    let traced = "stitch = [\"plan\", \"docs/fixtures/dog-on-turf-cutout.png\", \"-o\", \"a.pes\", \"--traced\", \"a.vectorcraft\"]";
    let layers = format!("{traced}\ncommands = [{{ cmd = \"ui.layersExpand\" }}]\nmenu = [\"Window\", \"Layers\"]\npanel = \"Layers\"");
    assert_eq!(problems(&shot(UI, &layers)), Vec::<String>::new());
    assert_eq!(problems(&shot(RENDER, traced)), Vec::<String>::new(), "a render shot can draw a traced picture too");
    assert_eq!(
        problems(&shot(RENDER, "panel = \"Layers\"\ncommands = [{ cmd = \"ui.layersExpand\" }]")),
        ["`menu`, `dialog`, `panel` and `commands` are a vectorcraft-ui shot's"]
    );
    assert_eq!(
        problems(&shot(UI, "menu = [\"Window\", \"Layers\"]\npanel = \"Layers\"\ndialog = \"fill\"\nplugins = [\"fill\"]")),
        ["a shot shows a `dialog` or a `panel`, not both"]
    );
    assert_eq!(
        problems(&shot(UI, "menu = [\"Window\", \"Swatches\"]\npanel = \"Swatches\"")),
        ["`panel = \"Swatches\"` is none of the panels it can show: [\"Layers\"]"]
    );
    for menu in ["[\"Window\", \"Swatches\"]", "[\"Object\", \"Layers\"]"] {
        assert_eq!(
            problems(&shot(UI, &format!("menu = {menu}\npanel = \"Layers\""))),
            ["its menu presses Window and then the row `Layers`, which shows the panel"],
            "{menu}"
        );
    }
    assert_eq!(
        problems(&shot(UI, "menu = [\"Window\", \"Layers\"]\ncommands = [{ export = \"a.png\" }, { apply = \"fill\" }]")),
        ["a step VectorCraft's window runs is a command, `cmd`", "a step VectorCraft's window runs is a command, `cmd`"]
    );
    // What it traces: a picture of the repository, into a `.vectorcraft` file of the shot's folder, with the
    // pinned command line.
    let tracing = |args: &str| problems(&shot(RENDER, &format!("stitch = [\"plan\", {args}]")));
    assert_eq!(
        tracing("\"docs/no-such.png\", \"-o\", \"a.pes\", \"--traced\", \"a.vectorcraft\""),
        ["it traces `docs/no-such.png`, which is no file of the repository"]
    );
    assert_eq!(
        tracing("\"docs/fixtures/dog-on-turf-cutout.png\", \"-o\", \"a.pes\""),
        ["`stitch plan` writes the traced document it opens: give it `--traced FILE`"]
    );
    for traced in ["d/a.vectorcraft", "a.svg"] {
        let args = format!("\"docs/fixtures/dog-on-turf-cutout.png\", \"-o\", \"a.pes\", \"--traced\", \"{traced}\"");
        assert_eq!(tracing(&args), [format!("`--traced {traced}` is not the name of a `.vectorcraft` file")]);
    }
    let named = "\"docs/fixtures/dog-on-turf-cutout.png\", \"-o\", \"a.pes\", \"--traced\", \"a.vectorcraft\", \"--vectorcraft-cli\", \"v\"";
    assert_eq!(tracing(named), ["`stitch` traces with the pinned `vectorcraft-cli`, and names none"]);
    assert_eq!(tracing("\"--no-such-option\"").len(), 1);
}

#[test]
fn a_panel_shot_s_job_gives_the_names_of_the_document_s_shapes_and_the_window_s_commands() {
    // The traced pear, with the names `stitch plan --traced` writes: the engine names them as it plans.
    let pear = util::root().join("docs/fixtures/traced-pear.vectorcraft");
    let ui = shot(UI, "commands = [{ cmd = \"ui.layersExpand\", params = { open = true } }]\nmenu = [\"Window\", \"Layers\"]\npanel = \"Layers\"");
    let entry = job(&ui, &pear, Path::new("/m"), Path::new("/p"), None).unwrap();
    assert_eq!(entry["commands"], json!([{ "command": "ui.layersExpand", "params": { "open": true } }]));
    assert_eq!(entry["panel"]["name"], "Layers");
    let rows: Vec<&str> = entry["panel"]["rows"].as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect();
    let bytes = std::fs::read(&pear).unwrap();
    let sewn = sew(Source::VectorCraft, &bytes, (Reading { auto: true, ..Reading::default() }, &[]), REFERENCE, FormatId::PesV1, "pear");
    let named: Vec<String> = sewn.names.sewing_order().into_iter().filter_map(|shape| shape.name.clone()).collect();
    assert_eq!(rows, named);
    assert!(rows.len() >= 4 && rows.iter().any(|row| row.starts_with("Fill 1, ")), "{rows:?}");
    println!("the pear's names: {rows:?}");
    // A shot without a panel names no rows, and one whose document doesn't read says why.
    let menu = shot(UI, "menu = [\"Effect\", \"Plug-ins\"]");
    let entry = job(&menu, Path::new("/d"), Path::new("/m"), Path::new("/p"), None).unwrap();
    assert_eq!((&entry["panel"], &entry["commands"]), (&Value::Null, &json!([])));
    assert!(job(&ui, Path::new("/no/such.vectorcraft"), Path::new("/m"), Path::new("/p"), None).is_err());
}

#[test]
fn the_window_starts_with_a_profile_that_holds_a_shot_s_heavy_module() {
    // The app of VectorCraft 0.23 refuses Stroke to Satin, which asks for a heavy budget, from a request,
    // with `allowHeavy` too, and the window took no picture of its menu. The module is in the profile the
    // window starts with, and the window installs the others itself.
    let menu = shot(UI, "plugins = [\"satin\", \"stroke-to-satin\"]\nmenu = [\"Object\", \"Plug-ins\"]");
    let held = Path::new("/d").join("profile");
    let entry = job(&menu, Path::new("/d"), Path::new("/m"), Path::new("/p"), Some(&held)).unwrap();
    let at = |module: &str| Path::new("/m").join(format!("{module}.wasm")).to_string_lossy().into_owned();
    assert_eq!(entry["plugins"], json!([{ "path": at("satin") }]));
    assert_eq!(entry["profile"], json!(held.to_string_lossy()));
}

#[test]
fn only_a_shot_with_a_heavy_module_gets_a_profile() {
    let dir = util::root().join("target/xtask-tests/shots-profile");
    let _ = std::fs::remove_dir_all(&dir);
    let cli = Path::new("/no/such/vectorcraft-cli");
    let light = shot(UI, "plugins = [\"fill\"]\nmenu = [\"Effect\", \"Plug-ins\"]");
    assert_eq!(profile(&light, cli, Path::new("/m"), &dir), Ok(None));
    assert!(!dir.exists(), "a shot without a heavy module leaves no folder");
    // A heavy module's profile is made by VectorCraft's command line: without one, the shot says so.
    let heavy = shot(UI, "plugins = [\"satin\", \"stroke-to-satin\"]\nmenu = [\"Object\", \"Plug-ins\"]");
    let said = profile(&heavy, cli, Path::new("/m"), &dir).unwrap_err();
    assert!(said.contains("/no/such/vectorcraft-cli"), "{said}");
}

#[test]
fn a_kept_document_is_written_only_when_it_sews_otherwise() {
    let root = util::root();
    let dir = "target/xtask-tests/vectorcraft-document";
    let _ = std::fs::remove_dir_all(root.join(dir));
    std::fs::create_dir_all(root.join(dir)).unwrap();
    let kept = format!("{dir}/patch.vectorcraft");
    let drawn = std::fs::read(root.join("docs/fixtures/round-patch.vectorcraft")).unwrap();
    let errors = |drawn: &[u8], check_only: bool| {
        let mut findings = Findings::default();
        keep_document(&root, &kept, drawn, check_only, &mut findings);
        findings.errors
    };
    assert!(errors(&drawn, true).iter().any(|e| e.contains("patch.vectorcraft is missing")));
    assert!(errors(&drawn, false).is_empty());
    assert_eq!(std::fs::read(root.join(&kept)).unwrap(), drawn, "written");
    // The same drawing written otherwise, here without its indentation, sews the same and is kept.
    let compact = serde_json::to_vec(&serde_json::from_slice::<Value>(&drawn).unwrap()).unwrap();
    assert!(errors(&compact, true).is_empty());
    // With the fill's rows at 90 degrees it sews otherwise.
    let turned = String::from_utf8(drawn).unwrap().replace("\"angle\": 45", "\"angle\": 90");
    let said = errors(turned.as_bytes(), true);
    assert!(said.iter().any(|e| e.contains("patch.vectorcraft sews otherwise than the document VectorCraft draws")), "{said:?}");
    assert!(errors(b"{}", true).iter().any(|e| e.contains("the document VectorCraft drew:")));
}

#[test]
fn a_document_is_kept_without_the_copies_of_its_drawing() {
    let plain = b"{ \"version\": 5 }";
    assert_eq!(drawing_alone(plain).unwrap(), plain, "a document without a copy stays as it is written");
    let drawn = b"{\"pdf\":{\"blob\":[0,4]},\"pdfCompatible\":true,\"preview\":{},\"version\":5}\n\0VCBLOBS\0%PDF";
    assert_eq!(drawing_alone(drawn).unwrap(), b"{\n  \"version\": 5\n}\n");
    assert!(drawing_alone(b"%PDF").is_err());
}

#[test]
fn a_missing_picture_says_how_to_make_it() {
    let dir = util::root().join("target/xtask-tests/vectorcraft-shots");
    let _ = std::fs::remove_dir_all(&dir);
    let mut findings = Findings::default();
    committed(&dir, &shot(UI, "plugins = [\"fill\"]\nmenu = [\"Effect\"]"), &mut findings);
    assert!(
        findings.errors.iter().any(|e| e.contains("probe.png is missing: `cargo xtask shots --vectorcraft` makes it on Linux")),
        "{:?}",
        findings.errors
    );
}
