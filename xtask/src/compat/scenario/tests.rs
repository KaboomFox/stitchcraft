//! Level B's scenarios, how a run becomes a command line, and StitchCraft's checks, with the patch fixture
//! in place of what VectorCraft saves and, on Unix, a script in place of `vectorcraft-cli`.

use super::*;
use crate::compat::modules;
use crate::conformance::requirement_ids;

/// The patch fixture: a fill on object 2 at 45° with rows 0.4 mm apart, a satin column, a stroke, and 2
/// squares a group's gold fill effect sews.
fn patch() -> Vec<u8> {
    util::read_bytes(&util::root().join("conformance/fixtures/vectorcraft/patch.vectorcraft")).unwrap()
}

fn scenario(text: &str) -> Scenario {
    toml::from_str(text).unwrap()
}

/// The fill record of the patch's object 2, with `params`.
fn fill_on_2(params: &Value) -> Applied {
    Applied { ids: vec![2], record: json!({ "id": "plugin.dev.stitchcraft.fill", "params": params }) }
}

#[test]
fn every_scenario_checks_only_what_its_runs_export() {
    let scenarios = load(&util::root()).unwrap();
    let names: Vec<&str> = scenarios.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "apply",
            "clipping-mask",
            "compound-satin",
            "export",
            "graphic-style",
            "install-and-list",
            "lettering",
            "letters",
            "missing-plugin",
            "open",
            "patch-border",
            "picture",
            "route-runs",
            "route-satins",
            "satin-tools",
            "settings",
            "stroke-to-satin",
            "tartan",
            "testsheets",
            "text-in-auto",
            "trace",
            "traced-photo"
        ]
    );
    let requirements = requirement_ids().unwrap();
    for (name, scenario) in &scenarios {
        assert_eq!(problems(scenario, &modules(), &requirements), Vec::<String>::new(), "{name}");
        assert!(!scenario.description.is_empty() && !scenario.requirements.is_empty(), "{name}");
    }
}

#[test]
fn a_scenario_that_doesn_t_hold_together_is_refused() {
    let bad = scenario(
        r#"description = "bad"
        requirements = ["REQ-VC-999"]
        [[run]]
        open = "earlier.vectorcraft"
        plugins = ["stroke", "zigzag"]
        steps = [
          { cmd = "shape.line", export = "both.vectorcraft" },
          { apply = "fill" },
          { apply = "lace" },
          { export = "a.png", params = { scale = 2 } },
          { export = "a.vectorcraft" },
          { export = "a.dst" },
        ]
        [expect]
        listed = ["satin", "zigzag"]
        applied = ["a.vectorcraft", "b.vectorcraft"]
        same = [["a.vectorcraft", "c.vectorcraft"]]
        elements = [{ file = "d.vectorcraft", element = "fill", count = 1 }]
        exported = [["a.vectorcraft", "e.pes"], ["a.png", "a.vectorcraft"]]
        sheets = [{ file = "f.vectorcraft", sheet = "TS-03" }, { file = "a.vectorcraft", sheet = "TS-01" }]
        within = [{ file = "g.vectorcraft", box = [0, 0, 1, 1] }]
        "#,
    );
    let found = problems(&bad, &modules(), &requirement_ids().unwrap());
    let one = "a step has one of `cmd`, `apply` and `export`, an export no `params`, and only an export `fails`";
    assert_eq!(
        found,
        [
            "run 1: it opens `earlier.vectorcraft`, which no earlier run exports".to_string(),
            "run 1: there is no module `zigzag`".to_string(),
            format!("run 1: {one}"),
            "run 1: it applies `fill` without installing that module".to_string(),
            "run 1: `apply = \"lace\"` names no stitch family".to_string(),
            format!("run 1: {one}"),
            "run 1: it exports `a.dst` without installing the `dst` module".to_string(),
            "run 1: it applies `fill`, and no drawing shows it after".to_string(),
            "it checks `b.vectorcraft`, which no run exports".to_string(),
            "it checks `c.vectorcraft`, which no run exports".to_string(),
            "it checks `d.vectorcraft`, which no run exports".to_string(),
            "it checks `f.vectorcraft`, which no run exports".to_string(),
            "it checks `g.vectorcraft`, which no run exports".to_string(),
            "it checks `e.pes`, which no run exports".to_string(),
            // The step that would export it is refused, for its `params`.
            "it checks `a.png`, which no run exports".to_string(),
            "it checks `a.vectorcraft` as a machine file, and StitchCraft writes no format with its extension".to_string(),
            "it checks `a.vectorcraft` against `a.png`, which isn't a VectorCraft document".to_string(),
            "it expects a module `zigzag` listed, and there is none".to_string(),
            // TS-01 is drawn stitch by stitch, which no object holds.
            "it checks `a.vectorcraft` for the test sheet TS-01, which the Test Sheet filter doesn't draw".to_string(),
            "there is no requirement REQ-VC-999".to_string(),
        ]
    );
}

#[test]
fn req_cli_012_a_run_of_stitch_plans_with_its_files_and_writes_what_later_runs_and_checks_read() {
    let good = scenario(
        r##"description = "d"
        requirements = ["REQ-CLI-012"]
        [[run]]
        files = ["badge.png"]
        stitch = ["plan", "badge.png", "-o", "badge.pes", "--traced", "traced.vectorcraft", "--report", "badge.json"]
        [[run]]
        open = "traced.vectorcraft"
        steps = [{ export = "again.vectorcraft" }]
        [expect]
        traced = [{ file = "traced.vectorcraft", threads = ["#ed171f"] }]
        same = [["traced.vectorcraft", "again.vectorcraft"]]
        "##,
    );
    assert_eq!(problems(&good, &modules(), &requirement_ids().unwrap()), Vec::<String>::new());
    let bad = scenario(
        r#"description = "d"
        [[run]]
        files = ["logo.png"]
        stitch = ["palette"]
        [[run]]
        plugins = ["fill"]
        stitch = ["plan", "nothing.png", "-o", "x.pes", "--vectorcraft-cli", "elsewhere"]
        [[run]]
        stitch = ["plan", "badge.png", "--sew-it"]
        [expect]
        traced = [{ file = "x.vectorcraft", threads = [] }]
        "#,
    );
    let found = problems(&bad, &modules(), &requirement_ids().unwrap());
    let starts = [
        "run 1: StitchCraft makes no data called `logo.png`",
        "run 1: `stitch palette` isn't `stitch plan`",
        "run 2: a run of `stitch` has no `open`, `plugins`, `steps` or `scale`",
        "run 2: a run of `stitch` traces with the `vectorcraft-cli` under test, and names none",
        "run 2: `stitch` reads `nothing.png`, which no file before it is",
        "run 3: `stitch plan badge.png --sew-it`: error: ",
        "it checks `x.vectorcraft`, which no run exports",
    ];
    assert_eq!(found.len(), starts.len(), "{found:#?}");
    for (problem, start) in found.iter().zip(starts) {
        assert!(problem.starts_with(start), "{problem}");
    }
}

#[test]
fn an_export_that_fails_is_its_run_s_last_step_and_writes_no_file_to_check() {
    let bad = scenario(
        r#"description = "d"
        [[run]]
        plugins = ["pes"]
        steps = [
          { export = "a.pes", fails = "SC-E0701" },
          { cmd = "shape.line", fails = "SC-E0701" },
          { export = "b.pes", fails = "SC-W0812" },
          { export = "c.pes", fails = "SC-E0701" },
        ]
        [[run]]
        open = "c.pes"
        steps = [{ export = "d.vectorcraft" }]
        [expect]
        differ = [["a.pes", "c.pes"]]
        "#,
    );
    let not_last = "run 1: an export that fails is not its last step, and VectorCraft runs no step after it";
    assert_eq!(
        problems(&bad, &modules(), &std::collections::BTreeSet::new()),
        [
            not_last,
            "run 1: a step has one of `cmd`, `apply` and `export`, an export no `params`, and only an export `fails`",
            not_last,
            "run 1: `fails = \"SC-W0812\"` names no error StitchCraft says",
            "run 2: it opens `c.pes`, which no earlier run exports",
            "it checks `a.pes`, which no run exports",
            "it checks `c.pes`, which no run exports",
        ]
    );
    // An export that fails is on the command line as any other.
    let failing = scenario(
        r#"description = "d"
        [[run]]
        plugins = ["pes"]
        steps = [{ export = "a.vectorcraft" }, { export = "a.pes", fails = "SC-E0701" }]
        "#,
    );
    assert_eq!(problems(&failing, &modules(), &std::collections::BTreeSet::new()), Vec::<String>::new());
    // An export VectorCraft must stop names what VectorCraft says, and any other text names nothing.
    let stopped = |fails: &str| {
        scenario(&format!("description = \"d\"\n[[run]]\nplugins = [\"pes\"]\nsteps = [{{ export = \"a.pes\", fails = \"{fails}\" }}]\n"))
    };
    assert_eq!(problems(&stopped(OVER_BUDGET), &modules(), &std::collections::BTreeSet::new()), Vec::<String>::new());
    assert_eq!(
        problems(&stopped("its instruction budget"), &modules(), &std::collections::BTreeSet::new()),
        ["run 1: `fails = \"its instruction budget\"` names no error StitchCraft says"]
    );
    let args = arguments(&failing.run[0], Path::new("/plugins"), Path::new("/out"), false).unwrap();
    let pes = Path::new("/out").join("a.pes").to_string_lossy().into_owned();
    assert_eq!(args[args.len() - 2..], ["--export".to_string(), pes]);
}

#[test]
fn an_export_vectorcraft_stops_is_known_by_the_limit_in_either_wording() {
    // VectorCraft 0.25.3, whose `Error::Limit` reads "plug-in exceeded its {limit}".
    let released = "vectorcraft-cli: step 5: export /out/dog.pes: plug-in exceeded its instruction budget";
    // VectorCraft's `main` from 2026-12-09 (`a44087b097`), as the gate's run of 2026-12-12 printed it.
    let main = "vectorcraft-cli: step 5: export /out/dog.pes: the exporter “PES embroidery (StitchCraft)” stopped at its instruction \
                budget (up to 11456936000 instructions for this export): no file was written";
    for said in [released, main] {
        assert!(failed_as(said, "dog.pes", OVER_BUDGET), "{said}");
        // Another file's export, or another limit, is another failure.
        assert!(!failed_as(said, "cat.pes", OVER_BUDGET), "{said}");
        assert!(!failed_as(&said.replace("instruction budget", "time budget"), "dog.pes", OVER_BUDGET), "{said}");
    }
    // An error of StitchCraft's is known by its code.
    assert!(failed_as("step 2: export /out/a.pes: SC-E0701: the design is larger than the hoop", "a.pes", "SC-E0701"));
    assert!(!failed_as("step 2: export /out/a.pes: SC-E0702: other", "a.pes", "SC-E0701"));
}

#[test]
fn a_run_is_one_command_line_that_asks_each_module_for_its_last_error_after_each_drawing() {
    let s = scenario(
        r##"description = "d"
        [[run]]
        open = "in.vectorcraft"
        plugins = ["fill"]
        steps = [
          { cmd = "paint.setFill", params = { color = "#c00000" } },
          { apply = "fill", params = { angle = 45, row_spacing_mm = 0.4, underlay = true } },
          { export = "out.png" },
          { export = "out.vectorcraft" },
        ]
        "##,
    );
    let args = arguments(&s.run[0], Path::new("/plugins"), Path::new("/out"), false).unwrap();
    // A file's path is the platform's, with `\` before the file's name on Windows.
    let at = |dir: &str, file: &str| Path::new(dir).join(file).to_string_lossy().into_owned();
    let (opened, exported, saved) = (at("/out", "in.vectorcraft"), at("/out", "out.png"), at("/out", "out.vectorcraft"));
    let install = json!({ "path": at("/plugins", "fill.wasm") }).to_string();
    let expected = [
        "run",
        "--in",
        opened.as_str(),
        "--cmd",
        "plugin.install",
        "--params",
        install.as_str(),
        "--cmd",
        "paint.setFill",
        "--params",
        r##"{"color":"#c00000"}"##,
        "--cmd",
        "effect.apply",
        "--params",
        r#"{"effect":"plugin.dev.stitchcraft.fill","item":null,"params":{"angle":45,"row_spacing_mm":0.4,"underlay":true}}"#,
        "--export",
        exported.as_str(),
        "--cmd",
        "plugin.info",
        "--params",
        r#"{"id":"dev.stitchcraft.fill"}"#,
        // Saving draws nothing, so nothing new is asked.
        "--export",
        saved.as_str(),
    ];
    assert_eq!(args, expected);
}

#[test]
fn req_vc_014_a_heavy_filter_is_installed_as_the_user_allows_it() {
    let s = scenario(
        r#"description = "d"
        [[run]]
        plugins = ["satin", "stroke-to-satin"]
        steps = [{ cmd = "plugin.run", params = { id = "dev.stitchcraft.stroke-to-satin" } }]
        "#,
    );
    let args = arguments(&s.run[0], Path::new("/plugins"), Path::new("/out"), false).unwrap();
    let at = |file: &str| Path::new("/plugins").join(file).to_string_lossy().into_owned();
    let installs: Vec<&String> = args.iter().filter(|arg| arg.contains("\"path\":")).collect();
    let (satin, heavy) =
        (json!({ "path": at("satin.wasm") }).to_string(), json!({ "allowHeavy": true, "path": at("stroke-to-satin.wasm") }).to_string());
    assert_eq!(installs, [&satin, &heavy]);
    // VectorCraft 0.23 takes `allowHeavy` only in a run started with its option, which comes before the
    // steps. The other arguments stay as they are.
    let with_grants = arguments(&s.run[0], Path::new("/plugins"), Path::new("/out"), true).unwrap();
    assert_eq!(with_grants.get(..2), Some(&["run".to_string(), "--allow-plugin-grants".to_string()][..]));
    assert_eq!((args.first(), args.get(1..)), (with_grants.first(), with_grants.get(2..)));
}

#[test]
fn an_exporter_is_installed_and_asked_nothing_after_a_drawing_and_a_machine_file_draws_nothing() {
    let s = scenario(
        r#"description = "d"
        [[run]]
        plugins = ["fill", "pes"]
        steps = [{ apply = "fill" }, { export = "a.pes" }, { export = "a.png" }]
        "#,
    );
    let args = arguments(&s.run[0], Path::new("/plugins"), Path::new("/out"), false).unwrap();
    let asked: Vec<&String> = args.iter().filter(|arg| arg.contains("\"id\":")).collect();
    assert_eq!(asked, [r#"{"id":"dev.stitchcraft.fill"}"#]);
    // A machine file is written from the document's JSON, so the fill is drawn by the PNG alone.
    assert!(!draws("a.pes") && !draws("a.DST") && !draws("a.vectorcraft") && draws("a.png") && draws("a"));
    let undrawn = scenario(
        r#"description = "d"
        [[run]]
        plugins = ["fill", "pes"]
        steps = [{ apply = "fill" }, { export = "a.pes" }]
        "#,
    );
    assert_eq!(problems(&undrawn, &modules(), &std::collections::BTreeSet::new()), ["run 1: it applies `fill`, and no drawing shows it after"]);
}

#[test]
fn req_vc_011_a_machine_file_exported_is_checked_against_what_stitch_export_writes() {
    let patch = patch();
    let (file, said) = stitch_export(&patch, FormatId::Dst, "patch").unwrap();
    let mut warnings = stitchcraft_vc_plugin::export::warnings(&said);
    // The placement line left out by its name, and the paint of the group of dots: the start marker is used.
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    // A DST file's export names the threads besides (`REQ-VC-042`), and one that doesn't is told.
    assert!(written_as_exported(&patch, "patch.dst", &file, &warnings).unwrap_err().contains("names the threads"));
    warnings.insert(0, "info SC-I0825: A DST file doesn't store colours. Put the threads on in this order: 1 red (#c8102e).".to_string());
    assert_eq!(written_as_exported(&patch, "patch.dst", &file, &warnings), Ok(()));
    // Another name, another file: the design name is the file's.
    let renamed = written_as_exported(&patch, "poster.dst", &file, &warnings).unwrap_err();
    assert!(renamed.starts_with("it isn't the file `stitch export` writes of its document"), "{renamed}");
    let unsaid = written_as_exported(&patch, "patch.dst", &file, &warnings[..2]).unwrap_err();
    assert!(unsaid.starts_with("the export warned [") && unsaid.contains("`stitch export` says ["), "{unsaid}");
    assert!(written_as_exported(b"{}", "patch.dst", &file, &warnings).unwrap_err().starts_with("StitchCraft doesn't sew it: "));
}

#[test]
fn req_vc_013_a_document_is_checked_for_the_settings_it_keeps_and_two_files_for_differing() {
    // The patch, kept with the small hoop and a shortest stitch of 1.5 mm.
    let mut file: Value = serde_json::from_slice(&patch()).unwrap();
    let settings = stitchcraft_engine::design::DesignSettings {
        min_stitch_len: Some(stitchcraft_core::Mm::new(1.5).unwrap()),
        rotate_on_export: stitchcraft_engine::design::Turn::RIGHT,
        ..Default::default()
    };
    let small = stitchcraft_plan::profiles::find("brother-pe800-small").unwrap();
    file["document"]["unknown"] =
        json!({"pluginData": {"dev.stitchcraft.settings": stitchcraft_vectorcraft::settings::kept_data(&settings, &small)}});
    let kept = serde_json::to_vec(&file).unwrap();
    let table = |text: &str| toml::from_str::<toml::Table>(text).unwrap();
    assert_eq!(
        keeps(
            &kept,
            &table(
                r#"profile = "brother-pe800-small"
        min_stitch_len_mm = 1.5
        collapse_len_mm = 3
        rotate_on_export = 90"#
            )
        ),
        Ok(())
    );
    assert_eq!(
        keeps(
            &patch(),
            &table(
                r#"profile = "brother-pe800-small"
            min_stitch_len_mm = 1.5"#
            )
        ),
        Err("it keeps min_stitch_len_mm 0.0, not 1.5, profile none, not \"brother-pe800-small\"".to_string())
    );
    assert_eq!(keeps(&patch(), &table("rotate_on_export = -90")), Err("it keeps rotate_on_export 0.0, not -90".to_string()));
    assert!(keeps(&kept, &table("shortest = 1")).unwrap_err().contains("no design setting `shortest`"));
    // `stitch export`, which the gate checks the exporters against, plans the document for its machine,
    // which the patch doesn't fit.
    assert!(stitch_export(&kept, FormatId::PesV1, "patch").unwrap_err().contains("SC-E0701"));
    // Machine files that differ, and two that are the same.
    let out = util::root().join("target/xtask-tests/scenario-differ");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    for (name, bytes) in [("a.pes", &b"one"[..]), ("b.pes", b"two"), ("c.pes", b"one")] {
        std::fs::write(out.join(name), bytes).unwrap();
    }
    let differ = |pairs: &[[&str; 2]]| {
        let expect = Expect { differ: pairs.iter().map(|[a, b]| [(*a).to_string(), (*b).to_string()]).collect(), ..Expect::default() };
        check(&expect, &out, &Ran::default())
    };
    assert_eq!(differ(&[["a.pes", "b.pes"]]), Vec::<String>::new());
    assert_eq!(differ(&[["a.pes", "c.pes"]]), ["a.pes and c.pes are the same 3 bytes"]);
}

#[test]
fn each_effect_is_drawn_before_its_module_is_asked_for_its_last_error() {
    let s = scenario(
        r#"description = "d"
        [[run]]
        plugins = ["fill", "stroke"]
        steps = [
          { apply = "fill" },
          { apply = "fill" },
          { export = "a.png" },
          { apply = "stroke" },
          { export = "b.vectorcraft" },
        ]
        [[run]]
        steps = [{ cmd = "shape.line" }, { export = "c.vectorcraft" }]
        [expect]
        applied = ["b.vectorcraft", "c.vectorcraft"]
        "#,
    );
    let found = problems(&s, &modules(), &std::collections::BTreeSet::new());
    assert_eq!(
        found,
        [
            "run 1: it applies `fill` again before a drawing shows the first",
            "run 1: it applies `stroke`, and no drawing shows it after",
            "it checks `c.vectorcraft` as applied, and no `apply` step comes before it is exported",
        ]
    );
}

#[test]
fn a_file_sews_as_its_effects_were_sent_only_when_vectorcraft_stored_them_so() {
    let bytes = patch();
    // The patch's fill on object 2 is what the step sent: the same stitches.
    assert_eq!(sews_as_applied(&bytes, &[fill_on_2(&json!({ "angle": 45, "row_spacing_mm": 0.4 }))]), Ok(()));
    // Had the step sent 90°, VectorCraft would have stored something else, and the message says what.
    let failure = sews_as_applied(&bytes, &[fill_on_2(&json!({ "angle": 90, "row_spacing_mm": 0.4 }))]).unwrap_err();
    assert!(failure.contains(r#"VectorCraft stored [{"id":"plugin.dev.stitchcraft.fill","params":{"angle":45,"#), "{failure}");
    assert!(failure.contains(r#"the steps sent [{"id":"plugin.dev.stitchcraft.fill","params":{"angle":90,"#), "{failure}");
    // A record VectorCraft put on a fill of the object, and not on the object, is taken away.
    let mut doc: Value = serde_json::from_slice(&bytes).unwrap();
    let node = |doc: &mut Value| doc.pointer_mut("/document/layers/0/kind/children/1/kind/children/0").unwrap().clone();
    let moved = doc.pointer_mut("/document/layers/0/kind/children/1/kind/children/0/appearance").unwrap();
    let record = moved["effects"].as_array_mut().unwrap().remove(0);
    moved["items"][0]["effects"] = json!([record]);
    let stored = restore(&mut doc, &[fill_on_2(&json!({ "angle": 45 }))]).unwrap();
    assert_eq!(stored.len(), 1);
    let restored = node(&mut doc);
    assert_eq!(restored["appearance"]["items"][0]["effects"], json!([]));
    assert_eq!(restored["appearance"]["effects"], json!([{ "id": "plugin.dev.stitchcraft.fill", "params": { "angle": 45 } }]));
}

#[test]
fn an_object_vectorcraft_didn_t_save_fails_the_check() {
    // `effect.apply` said it applied the fill to object 999, which the file doesn't hold: nothing would be
    // put back, and the file sewing as it does would prove nothing.
    let failure = sews_as_applied(&patch(), &[Applied { ids: vec![999], ..fill_on_2(&json!({ "angle": 90 })) }]).unwrap_err();
    assert!(failure.contains("999"), "{failure}");
}

#[test]
fn elements_are_counted_by_kind_thread_and_settings() {
    let bytes = patch();
    let elements = |element: &str, count, thread: Option<&str>, params: &str| Elements {
        file: "patch".into(),
        element: element.into(),
        count,
        thread: thread.map(str::to_string),
        params: (!params.is_empty()).then(|| toml::from_str(params).unwrap()),
    };
    assert_eq!(holds(&bytes, &elements("fill", 3, None, "")), Ok(()));
    assert_eq!(holds(&bytes, &elements("fill", 2, Some("#E6B31A"), "")), Ok(()));
    assert_eq!(holds(&bytes, &elements("satin", 1, None, "")), Ok(()));
    let failure = holds(&bytes, &elements("stroke", 2, Some("#008033"), "")).unwrap_err();
    assert!(failure.starts_with("2 `stroke` elements in #008033 are expected, and it holds 1: vc:2:fill #bf0000, vc:5:satin #0033b3"), "{failure}");
    // The group's fill effect sets 90°, which tells its 2 squares from a fill a paint alone would sew.
    assert_eq!(holds(&bytes, &elements("fill", 2, Some("#E6B31A"), "angle = 90")), Ok(()));
    assert_eq!(holds(&bytes, &elements("fill", 1, None, "angle = 45\nrow_spacing_mm = 0.4")), Ok(()));
    let failure = holds(&bytes, &elements("fill", 3, None, "angle = 90")).unwrap_err();
    assert!(failure.starts_with("3 `fill` elements with angle = 90 are expected, and it holds 2: vc:2:fill #bf0000 (angle = 45), "), "{failure}");
    // A setting no parameter could hold matches nothing.
    assert!(holds(&bytes, &elements("fill", 2, None, "angle = { a = 1 }")).is_err());
}

#[test]
fn req_vc_017_a_document_is_checked_for_each_element_sewing_within_a_box() {
    // A clip group's 2 red squares, at `first` and `second` along x, cut to the square from 18 to 54 points.
    let document = |first: f64, second: f64| {
        let square = |id: u32, x: f64| {
            let r = x + 36.0;
            format!(
                r#"{{"id": {id}, "appearance": {{"items": [{{"kind": "fill", "paint": {{"type": "solid", "color": {{"model": "rgb", "r": 1, "g": 0, "b": 0}}}}}}]}},
                    "kind": {{"type": "path", "path": {{"subpaths": [{{"closed": true, "anchors": [{{"p": [{x}, 0]}}, {{"p": [{r}, 0]}}, {{"p": [{r}, 36]}}, {{"p": [{x}, 36]}}]}}]}}}}}}"#
            )
        };
        let clip = r#"{"id": 3, "kind": {"type": "path", "path": {"subpaths": [{"closed": true, "anchors": [{"p": [18, 18]}, {"p": [54, 18]}, {"p": [54, 54]}, {"p": [18, 54]}]}]}}}"#;
        format!(
            r#"{{"format": "vectorcraft", "version": 4, "document": {{"layers": [{{"id": 1, "kind": {{"type": "layer", "children": [
                {{"id": 2, "kind": {{"type": "group", "clip": true, "children": [{clip}, {}, {}]}}}}]}}}}]}}}}"#,
            square(4, first),
            square(5, second)
        )
        .into_bytes()
    };
    let clip = [18.0, 18.0, 54.0, 54.0];
    assert_eq!(sews_within(&document(0.0, 20.0), clip), Ok(()));
    let outside = sews_within(&document(0.0, 20.0), [18.0, 18.0, 40.0, 54.0]).unwrap_err();
    assert!(outside.starts_with("it sews at (") && outside.ends_with("pt, outside the box [18.0, 18.0, 40.0, 54.0]"), "{outside}");
    // A square beside the clip sews nothing, and with both there, nothing is left to sew.
    let silent = sews_within(&document(0.0, 100.0), clip).unwrap_err();
    assert!(silent.starts_with("vc:5:fill sews nothing: warning SC-W0013: "), "{silent}");
    let nothing = sews_within(&document(100.0, 200.0), clip).unwrap_err();
    assert!(nothing.starts_with("StitchCraft doesn't sew it: warning SC-W0013: "), "{nothing}");
    assert!(sews_within(b"{}", clip).unwrap_err().starts_with("error SC-E0806"));
}

#[test]
fn toml_parameters_become_json() {
    let table: toml::Table = toml::from_str("a = 1\nb = 0.5\nc = \"x\"\nd = [true, { e = 2 }]\nf = 1979-05-27").unwrap();
    assert_eq!(toml_to_json(toml::Value::Table(table)), json!({ "a": 1, "b": 0.5, "c": "x", "d": [true, { "e": 2 }], "f": "1979-05-27" }));
}

/// A stand-in for `vectorcraft-cli run`: it prints a result for each step as VectorCraft does, applies every
/// effect to object 2, has each module's last error be what the file `error` beside it says, and exports
/// the file `doc` beside it names for a `.vectorcraft` file and an empty file for any other, but for a file
/// named `fail` and an extension, whose export fails as VectorCraft says an exporter's error.
///
/// Its help is the file `help` beside it. When that names `--allow-plugin-grants`, it takes the option, and
/// takes `allowHeavy` only in a run started with it, as VectorCraft does from 0.23. Otherwise it refuses the
/// option as unknown. It runs only without preferences or with a profile, and writes which to the file
/// `prefs` beside it, its arguments to `args`, and each module it installs into a profile to the profile's
/// `installed`.
#[cfg(unix)]
const STUB: &str = r#"#!/bin/sh
here=$(dirname "$0")
if [ "$1" = --help ]; then cat "$here/help"; exit 0; fi
printf '%s\n' "$*" > "$here/args"
printf '%s\n' "${VECTORCRAFT_NO_PREFS:-}|${VECTORCRAFT_CONFIG_DIR:-}" > "$here/prefs"
if [ "${VECTORCRAFT_NO_PREFS:-}" != 1 ] && [ -z "${VECTORCRAFT_CONFIG_DIR:-}" ]; then
  echo "vectorcraft-cli: started with the user's preferences" >&2; exit 3
fi
named=no; grants=no
if grep -q -- --allow-plugin-grants "$here/help"; then named=yes; fi
shift
while [ $# -gt 0 ]; do
  case "$1" in
    --allow-plugin-grants)
      if [ $named = no ]; then echo "vectorcraft-cli: unknown run option $1" >&2; exit 2; fi
      grants=yes; shift ;;
    --in) echo '{"step":"open","result":{}}'; shift 2 ;;
    --commands) cat > /dev/null; echo '{"step":"cmd","result":{}}'; shift 2 ;;
    --export)
      case "$2" in
        */fail.*) echo "vectorcraft-cli: step 3: export $2: plug-in failed: error SC-E0701: The design is 50 mm wide." >&2; exit 1 ;;
        *.vectorcraft) cp "$(cat "$here/doc")" "$2" ;;
        *) : > "$2" ;;
      esac
      echo '{"step":"export","result":{"warnings":["said"]}}'; shift 2 ;;
    --cmd)
      case "$2" in
        plugin.install)
          case "$4" in
            *allowHeavy*)
              if [ $named = yes ] && [ $grants = no ]; then
                echo "vectorcraft-cli: step 0 (plugin.install): allowHeavy takes effect only in a session started with --allow-plugin-grants" >&2; exit 1
              fi
              kind=filter ;;
            *pes.wasm*|*dst.wasm*) kind=exporter ;;
            *) kind=effect ;;
          esac
          if [ -n "${VECTORCRAFT_CONFIG_DIR:-}" ]; then printf '%s\n' "$4" >> "$VECTORCRAFT_CONFIG_DIR/installed"; fi
          echo "{\"step\":\"cmd\",\"result\":{\"kind\":\"$kind\"}}" ;;
        plugin.list) echo '{"step":"cmd","result":{"plugins":[{"id":"dev.stitchcraft.fill","kind":"effect"}]}}' ;;
        plugin.info) echo "{\"step\":\"cmd\",\"result\":{\"lastError\":$(cat "$here/error")}}" ;;
        effect.apply) echo '{"step":"cmd","result":{"ids":[2],"index":0,"item":null}}' ;;
        fail) echo "vectorcraft-cli: no such command" >&2; exit 1 ;;
        *) echo '{"step":"cmd","result":{}}' ;;
      esac
      shift 4 ;;
    *) echo "unknown $1" >&2; exit 2 ;;
  esac
done
"#;

/// The stand-in, written into `dir` with the patch fixture as what it exports and `error` as each
/// module's last error.
#[cfg(unix)]
fn stub(dir: &Path, error: &str) -> PathBuf {
    stub_saying(dir, error, "")
}

/// What VectorCraft 0.23's command line says of `run` in its help, which names the option.
#[cfg(unix)]
const HELP_0_23: &str = "  vectorcraft-cli run [--in FILE] [--cmd ID [--params JSON]]... [--export FILE]... [--allow-plugin-grants]\n";

/// [`stub`], with `help` as what the stand-in says of itself.
#[cfg(unix)]
fn stub_saying(dir: &Path, error: &str, help: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("help"), help).unwrap();
    let doc = util::root().join("conformance/fixtures/vectorcraft/patch.vectorcraft");
    std::fs::write(dir.join("doc"), doc.to_string_lossy().as_bytes()).unwrap();
    std::fs::write(dir.join("error"), error).unwrap();
    let path = dir.join("vectorcraft-cli");
    std::fs::write(&path, STUB).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[cfg(unix)]
#[test]
fn a_scenario_runs_and_its_checks_say_what_fails() {
    let dir = util::root().join("target/xtask-tests/scenario");
    let run_with = |text: &str, error: &str, case: &str| {
        let cli = stub(&dir.join(case), error);
        run(&scenario(text), &cli, Path::new("/plugins"), &dir.join(case).join("out"))
    };
    let good = r##"description = "d"
        [[run]]
        plugins = ["fill"]
        steps = [
          { cmd = "plugin.list" },
          { apply = "fill", params = { angle = 45, row_spacing_mm = 0.4 } },
          { export = "a.vectorcraft" },
          { export = "a.png" },
        ]
        [[run]]
        open = "a.vectorcraft"
        steps = [{ export = "b.vectorcraft" }, { export = "b.png" }]
        [expect]
        listed = ["fill"]
        applied = ["a.vectorcraft", "b.vectorcraft"]
        same = [["a.vectorcraft", "b.vectorcraft"]]
        elements = [{ file = "b.vectorcraft", element = "fill", count = 2, thread = "#e6b31a" }]
        "##;
    assert_eq!(run_with(good, "null", "good"), Vec::<String>::new());
    // What was sent differs from what was stored, and a module isn't listed.
    let changed = good.replace("angle = 45", "angle = 90").replace("listed = [\"fill\"]", "listed = [\"fill\", \"satin\"]");
    let failures = run_with(&changed, "null", "changed");
    assert_eq!(failures.len(), 3, "{failures:?}");
    assert!(failures[0].starts_with("plugin.list doesn't list dev.stitchcraft.satin as a live effect"), "{failures:?}");
    assert!(failures[1].starts_with("a.vectorcraft: it sews otherwise than its effects as they were sent"), "{failures:?}");
    assert!(failures[2].starts_with("b.vectorcraft: it sews otherwise"), "{failures:?}");
    // A module's last error, and a command VectorCraft refuses, stop the scenario.
    let failures = run_with(good, r#""the budget ran out""#, "error");
    assert_eq!(failures, [r#"run 1: after a.png, fill's last error is "the budget ran out""#]);
    let refused = good.replace("{ cmd = \"plugin.list\" }", "{ cmd = \"fail\" }");
    let failures = run_with(&refused, "null", "refused");
    assert_eq!(failures, ["run 1: vectorcraft-cli exit status: 1 after 1 results: vectorcraft-cli: no such command"]);
    // An export that must fail passes when it fails with its code, and fails the scenario when it fails with
    // another or writes its file.
    let failing = r#"description = "d"
        [[run]]
        plugins = ["pes"]
        steps = [{ export = "a.vectorcraft" }, { export = "fail.pes", fails = "SC-E0701" }]
        "#;
    assert_eq!(run_with(failing, "null", "failing"), Vec::<String>::new());
    let otherwise = run_with(&failing.replace("SC-E0701", "SC-E0010"), "null", "otherwise");
    assert_eq!(otherwise.len(), 1, "{otherwise:?}");
    assert!(otherwise[0].starts_with("run 1: exporting fail.pes doesn't fail with SC-E0010: vectorcraft-cli exit status: 1"), "{otherwise:?}");
    let written = run_with(&failing.replace("fail.pes", "a.pes"), "null", "written");
    assert_eq!(written, ["run 1: exporting a.pes doesn't fail with SC-E0701"]);
    // An exporter installs as one, and a machine file it didn't write, with a warning `stitch export` doesn't
    // say, fails the check.
    let exporting = r#"description = "d"
        [[run]]
        plugins = ["pes"]
        steps = [{ export = "a.vectorcraft" }, { export = "a.pes" }]
        [expect]
        exported = [["a.vectorcraft", "a.pes"]]
        "#;
    let failures = run_with(exporting, "null", "exporting");
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("a.pes: it isn't the file `stitch export` writes of its document: 0 bytes"), "{failures:?}");
    // A document that holds no test sheet, the patch, fails the check of one.
    let sheet = r#"description = "d"
        [[run]]
        steps = [{ export = "a.vectorcraft" }]
        [expect]
        sheets = [{ file = "a.vectorcraft", sheet = "TS-03" }]
        "#;
    let failures = run_with(sheet, "null", "sheet");
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("a.vectorcraft: it sews otherwise than TS-03's design moved: "), "{failures:?}");
    assert_eq!(holds_sheet(&patch(), "TS-01"), Err("the Test Sheet filter doesn't draw TS-01".to_string()));
    // The patch sews beyond a box an inch square at the origin.
    let boxed =
        sheet.replace(r#"sheets = [{ file = "a.vectorcraft", sheet = "TS-03" }]"#, r#"within = [{ file = "a.vectorcraft", box = [0, 0, 72, 72] }]"#);
    let failures = run_with(&boxed, "null", "boxed");
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(
        failures[0].starts_with("a.vectorcraft: it sews at (") && failures[0].ends_with("pt, outside the box [0.0, 0.0, 72.0, 72.0]"),
        "{failures:?}"
    );
    // A run of `stitch` traces the picture made for it with the stand-in, which saves the patch: the run ends
    // well, and the document it traced, whose shapes have settings, is no traced picture.
    let picture = r##"description = "d"
        [[run]]
        files = ["badge.png"]
        stitch = ["plan", "badge.png", "-o", "badge.pes", "--traced", "traced.vectorcraft"]
        [expect]
        traced = [{ file = "traced.vectorcraft", threads = ["#ed171f"] }]
        "##;
    let failures = run_with(picture, "null", "picture");
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].starts_with("traced.vectorcraft: ") && failures[0].contains(", and these are not automatic: ["), "{failures:?}");
    assert!(dir.join("picture/out/badge.png").is_file() && dir.join("picture/out/badge.pes").is_file());
    // A run of `stitch` that doesn't end well stops the scenario, with what it said.
    let failures = run_with(&picture.replace("\"badge.pes\"", "\"missing/badge.pes\""), "null", "unwritten");
    assert_eq!(failures.len(), 1, "{failures:?}");
    let start = "run 1: `stitch plan badge.png -o missing/badge.pes --traced traced.vectorcraft` ended with Io: stitch: cannot write ";
    assert!(failures[0].starts_with(start) && failures[0].ends_with("nothing was written"), "{failures:?}");
}

#[cfg(unix)]
#[test]
fn req_vc_014_a_run_asks_for_a_heavy_module_as_its_command_line_takes_the_request() {
    let dir = util::root().join("target/xtask-tests/scenario-grants");
    let started = |case: &str, help: &str, modules: &[&str]| {
        let cli = stub_saying(&dir.join(case), "null", help);
        let run = Run { plugins: modules.iter().map(|module| (*module).to_string()).collect(), ..Run::default() };
        draw(&run, &cli, Path::new("/plugins"), &dir.join(case).join("out")).unwrap();
        let read = |file: &str| std::fs::read_to_string(dir.join(case).join(file)).unwrap();
        (read("args"), read("prefs"))
    };
    // VectorCraft 0.23 takes `allowHeavy` only in a run started with the option, which its help names. The
    // stand-in refuses the heavy module otherwise.
    let (args, prefs) = started("heavy-0.23", HELP_0_23, &["satin", "stroke-to-satin"]);
    assert!(args.starts_with("run --allow-plugin-grants --cmd plugin.install "), "{args}");
    // A run has no preferences, so no folder of plug-ins that the next run would start with.
    assert_eq!(prefs, "1|\n");
    // A run that installs no heavy module starts as it always did.
    assert!(!started("light-0.23", HELP_0_23, &["satin"]).0.contains(GRANTS));
    // VectorCraft 0.22 has no such option: the stand-in refuses it as unknown, and takes `allowHeavy`.
    assert!(!started("heavy-0.22", "", &["satin", "stroke-to-satin"]).0.contains(GRANTS));
    let takes = |case: &str| takes_grants(&dir.join(case).join("vectorcraft-cli"));
    assert_eq!((takes("heavy-0.23"), takes("heavy-0.22")), (Ok(true), Ok(false)));
    let missing = takes("none").unwrap_err();
    assert!(missing.contains("vectorcraft-cli"), "{missing}");
}

#[cfg(unix)]
#[test]
fn req_vc_014_a_heavy_module_is_installed_into_a_profile_the_app_starts_with() {
    let dir = util::root().join("target/xtask-tests/scenario-profile");
    let _ = std::fs::remove_dir_all(&dir);
    let cli = stub_saying(&dir, "null", HELP_0_23);
    let profile = dir.join("profile");
    install_into(&profile, &["stroke-to-satin".to_string()], &cli, Path::new("/plugins"), &dir.join("install")).unwrap();
    // The stand-in keeps what it installs in the folder its profile is, as VectorCraft does.
    let heavy = json!({ "allowHeavy": true, "path": Path::new("/plugins").join("stroke-to-satin.wasm").to_string_lossy() }).to_string();
    assert_eq!(std::fs::read_to_string(profile.join("installed")).unwrap(), format!("{heavy}\n"));
    let read = |file: &str| std::fs::read_to_string(dir.join(file)).unwrap();
    assert_eq!(read("prefs"), format!("|{}\n", profile.display()));
    assert!(read("args").starts_with("run --allow-plugin-grants --cmd plugin.install "), "{}", read("args"));
    // What the command line said is kept beside the profile, for whoever reads a shot's failure.
    assert!(dir.join("install/run-1.out").is_file());
}

/// A document of one text object, `text` at (72, 144) points, with the Lettering effect and its `params`.
// A case writes the parameters in place.
#[allow(clippy::needless_pass_by_value)]
fn text_document(text: &str, params: Value) -> Vec<u8> {
    let effect = json!({"id": effect_id("lettering"), "params": params, "visible": true});
    let kind = json!({"type": "text", "kind": {"kind": "point"}, "xf": [1, 0, 0, 1, 72, 144], "runs": [{"text": text}]});
    let layer = json!({"id": 1, "kind": {"type": "layer", "children": [{"id": 2, "appearance": {"effects": [effect]}, "kind": kind}]}});
    serde_json::to_vec(&json!({"format": "vectorcraft", "version": 4, "document": {"layers": [layer]}})).unwrap()
}

#[test]
fn req_vc_026_a_lettered_document_is_checked_against_lettering_with_the_fonts_stitch_finds() {
    let glyphs = r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" width="100mm" height="100mm" viewBox="0 0 100 100"><g inkscape:groupmode="layer" inkscape:label="GlyphLayer-a"><path id="pa" d="M 1,60 L 5,70" style="fill:none;stroke:#000000;stroke-width:0.4"/></g><g inkscape:groupmode="layer" inkscape:label="GlyphLayer-b"><path id="pb" d="M 2,60 L 8,70" style="fill:none;stroke:#000000;stroke-width:0.4"/></g></svg>"#;
    let dir = stitchcraft_testkit::temp::TempDir::new("compat-lettered");
    std::fs::create_dir_all(dir.join("test")).unwrap();
    std::fs::write(dir.join("test/font.json"), r#"{"name": "Test Font", "min_scale": 0.5, "max_scale": 2}"#).unwrap();
    std::fs::write(dir.join("test/ltr.svg"), glyphs).unwrap();
    let fonts = || FolderFonts::of(Some(dir.join(".")));
    let expected = |text: &str, font: &str, scale: f64, at: [f64; 2]| Lettered {
        file: "text.vectorcraft".to_string(),
        text: text.to_string(),
        font: font.to_string(),
        scale,
        at,
    };
    let document = text_document("ab", json!({"font": "Test Font", "scale": 150}));
    assert_eq!(sews_lettered(&document, &expected("ab", "test", 150.0, [72.0, 144.0]), &mut fonts(), true), Ok(()));
    // Another text, another scale and another place are each found.
    for other in
        [expected("ba", "test", 150.0, [72.0, 144.0]), expected("ab", "test", 100.0, [72.0, 144.0]), expected("ab", "test", 150.0, [72.0, 72.0])]
    {
        let found = sews_lettered(&document, &other, &mut fonts(), true).unwrap_err();
        assert!(found.starts_with("it sews 2 elements, otherwise than the 2 that lettering sets of "), "{found}");
    }
    // A document whose text names a font that isn't there sews nothing, and the failure says why.
    let unlettered = text_document("ab", json!({"font": "other"}));
    let found = sews_lettered(&unlettered, &expected("ab", "test", 100.0, [72.0, 144.0]), &mut fonts(), true).unwrap_err();
    assert!(found.starts_with("it sews 0 elements") && found.contains("SC-W1111"), "{found}");
    // Without the font the check fails where it is required, in CI, and is skipped elsewhere.
    let missing = expected("ab", "missing", 100.0, [72.0, 144.0]);
    assert_eq!(sews_lettered(&document, &missing, &mut fonts(), true), Err("the folder STITCHCRAFT_FONTS names has no font `missing`".to_string()));
    assert_eq!(sews_lettered(&document, &missing, &mut fonts(), false), Ok(()));
    assert!(sews_lettered(b"no document", &expected("ab", "test", 150.0, [72.0, 144.0]), &mut fonts(), true).is_err());
}
