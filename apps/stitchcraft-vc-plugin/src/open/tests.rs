//! Embroidery Files (`REQ-VC-043`): a machine file opened, and exported again, sews what the file does.

use serde_json::{Value, json};
use stitchcraft_formats::{decode, encode};
use stitchcraft_plan::{FormatId, PlanBuilder, Provenance, Rgb, Role, StitchPlan};

use super::*;
use crate::Module;
use crate::manifest::{open, validate};
use crate::testing::{document, kept, unbase64};

/// The conformance file `path`.
macro_rules! file {
    ($path:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/", $path)).as_slice()
    };
}

/// What the importer returns for `file`.
fn opened(file: &[u8]) -> Value {
    serde_json::from_slice(&run(file).unwrap()).unwrap()
}

/// The document VectorCraft makes of what the importer returned.
fn made(out: &Value) -> Vec<u8> {
    let objects = out["objects"].as_array().unwrap_or_else(|| panic!("nothing opened: {out}"));
    document(&objects.iter().enumerate().map(|(k, object)| kept(object, 10 + k as u64)).collect::<Vec<_>>())
}

/// The file the exporter of `format` writes of `document`.
fn exported(document: &[u8], format: FormatId) -> StitchPlan {
    let out: Value = serde_json::from_slice(&Module::Exporter(format).run(document, b"{}").unwrap()).unwrap();
    let data = out["dataBase64"].as_str().unwrap_or_else(|| panic!("not exported: {out}"));
    decode(&unbase64(data)).unwrap().plan
}

/// What `plan` sews: for each thread it puts on, its runs, each the stitches between 2 jumps or cuts in 0.1 mm.
fn sews(plan: &StitchPlan) -> Vec<Vec<Vec<(i32, i32)>>> {
    let runs = |block: &ColorBlock| {
        let mut alone = 0;
        let stretches = stretches(block, &mut alone);
        assert_eq!(alone, 0);
        let moves = |run: &Vec<Point>| {
            let at: Vec<(i32, i32)> = run.iter().map(|p| p.to_tenths().unwrap()).collect();
            at.windows(2).map(|w| (w[1].0 - w[0].0, w[1].1 - w[0].1)).collect()
        };
        stretches.iter().flat_map(|stretch| &stretch.runs).map(moves).collect::<Vec<_>>()
    };
    plan.blocks.iter().map(runs).filter(|runs| !runs.is_empty()).collect()
}

#[test]
fn req_vc_043_a_machine_file_opened_and_exported_sews_every_stitch_it_had() {
    let files = [
        ("patch.pes", file!("golden/plans/patch.pes"), FormatId::PesV1),
        ("patch.dst", file!("golden/plans/patch.dst"), FormatId::Dst),
        ("plain-jumps.pes", file!("fixtures/pes/plain-jumps.pes"), FormatId::PesV1),
        ("TS-02.pes", file!("golden/testsheets/TS-02.pes"), FormatId::PesV1),
        ("TS-01.dst", file!("golden/testsheets/TS-01.dst"), FormatId::Dst),
        ("TS-05.pes", file!("golden/testsheets/TS-05.pes"), FormatId::PesV1),
    ];
    let mut short = 0;
    for (name, bytes, format) in files {
        let before = decode(bytes).unwrap().plan;
        let out = opened(bytes);
        let after = exported(&made(&out), format);
        assert_eq!(sews(&after), sews(&before), "{name}");
        assert!(after.stats().trims >= before.stats().trims, "{name}: a cut is lost");
        let colours = |plan: &StitchPlan| plan.blocks.iter().map(|b| b.thread.color).collect::<Vec<_>>();
        assert_eq!(colours(&after), colours(&before), "{name}");
        short += sews(&before).concat().concat().iter().filter(|(x, y)| x * x + y * y < 9).count();
    }
    // Many are under the machine's shortest stitch, 0.3 mm: their knots.
    assert!(short > 5, "only {short} short ones");
    // The same stitches in each format StitchCraft writes.
    let before = decode(file!("golden/plans/patch.pes")).unwrap().plan;
    let document = made(&opened(file!("golden/plans/patch.pes")));
    for format in FormatId::ALL {
        let written = encode(&before, *format, "patch").unwrap().bytes;
        assert_eq!(sews(&exported(&document, *format)).concat(), sews(&before).concat(), "{format:?}");
        assert_eq!(sews(&exported(&made(&opened(&written)), FormatId::PesV1)).concat(), sews(&before).concat(), "{format:?}");
    }
}

#[test]
fn req_vc_043_each_stretch_between_2_cuts_is_an_object_named_for_its_thread() {
    let p = |x: i32, y: i32| Point::from_tenths(x, y);
    let top = Provenance::plan(Role::Top);
    let mut plan = PlanBuilder::new(Thread::named(Rgb::new(237, 23, 31), "Red"));
    let line = |plan: &mut PlanBuilder, from: i32, y: i32| {
        plan.jump(p(from, y), top);
        (0..4).for_each(|i| plan.stitch(p(from + 20 * i, y), top));
    };
    // 2 runs, a cut, a run and a stop, then the same thread again as a change, and another thread.
    line(&mut plan, 0, 0);
    line(&mut plan, 100, 0);
    plan.trim(None);
    line(&mut plan, 0, 50);
    plan.stop(None);
    line(&mut plan, 0, 100);
    plan.change_thread(Thread::named(Rgb::new(14, 31, 124), "Prussian Blue"));
    line(&mut plan, 0, 150);
    let out = opened(&encode(&plan.finish(), FormatId::PesV1, "lines").unwrap().bytes);
    let objects = out["objects"].as_array().unwrap();
    let drawn: Vec<_> = objects
        .iter()
        .map(|object| {
            let record = &object["effects"][0];
            assert_eq!(record["id"], "plugin.dev.stitchcraft.stroke");
            assert_eq!((&record["params"]["stroke_method"], &record["params"]["keep_stitches"]), (&json!("manual_stitch"), &json!(true)));
            let set = |key: &str| record["params"].get(key) == Some(&json!(true));
            (
                object["name"].as_str().unwrap(),
                object["type"].as_str().unwrap(),
                object["path"]["subpaths"].as_array().unwrap().len(),
                set(STOP_AFTER),
            )
        })
        .collect();
    // PES marks each jump as a cut, so each run is an object. The stop is one too, in the same thread.
    assert_eq!(
        drawn,
        [
            ("Red, part 1", "path", 1, false),
            ("Red, part 2", "path", 1, false),
            ("Red, part 3", "path", 1, true),
            ("Red, part 4", "path", 1, false),
            ("Prussian Blue", "path", 1, false)
        ]
    );
    let blue = &objects[4]["strokes"][0];
    assert!((blue["width"].as_f64().unwrap() * 25.4 / 72.0 - 0.4).abs() < 1e-9 && blue["cap"] == "round", "{blue}");
    // Runs that a file only jumps between are one object, a compound path.
    let plain = opened(file!("fixtures/pes/plain-jumps.pes"));
    assert!(plain["objects"].as_array().unwrap().iter().any(|object| object["type"] == "compound"), "{plain}");
}

#[test]
fn req_vc_043_the_machine_stops_once_between_2_threads_that_look_the_same() {
    let top = Provenance::plan(Role::Top);
    let red = |name: &str| Thread::named(Rgb::new(237, 23, 31), name);
    let mut plan = PlanBuilder::new(red("One red"));
    let line = |plan: &mut PlanBuilder, y: i32| {
        plan.jump(Point::from_tenths(0, y), top);
        (0..4).for_each(|i| plan.stitch(Point::from_tenths(20 * i, y), top));
    };
    line(&mut plan, 0);
    plan.trim(None);
    line(&mut plan, 50);
    plan.change_thread(red("Another red"));
    line(&mut plan, 100);
    let out = opened(&encode(&plan.finish(), FormatId::Vp3, "reds").unwrap().bytes);
    let stops: Vec<bool> = out["objects"].as_array().unwrap().iter().map(|object| object["effects"][0]["params"].get(STOP_AFTER).is_some()).collect();
    assert_eq!(stops, [false, true, false], "after the last part in the first of them");
}

#[test]
fn req_vc_043_what_a_file_can_t_say_and_what_can_t_be_read_is_said() {
    let said = |out: &Value| out["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert!(said(&opened(file!("golden/plans/patch.pes"))).is_empty());
    let dst = said(&opened(file!("golden/plans/patch.dst")));
    assert_eq!(dst, ["warning SC-W0604: DST stores no thread colours, so the colours shown are made up."]);
    let declined = |bytes: &[u8]| opened(bytes)["error"].as_str().unwrap().to_string();
    assert!(declined(b"not a machine file").starts_with("error SC-E0603"), "{}", declined(b"not a machine file"));
    let cut = file!("golden/plans/patch.pes");
    assert!(declined(&cut[..600]).starts_with("error SC-E0603"));
}

#[test]
fn diag_sc_i0826_a_needle_hole_alone_between_2_jumps_is_counted() {
    let hole = |holes: i32| {
        let top = Provenance::plan(Role::Top);
        let mut plan = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
        for i in 0..holes {
            plan.jump(Point::from_tenths(100 * i, 0), top);
            plan.stitch(Point::from_tenths(100 * i, 0), top);
        }
        plan.jump(Point::from_tenths(0, 50), top);
        (0..3).for_each(|i| plan.stitch(Point::from_tenths(20 * i, 50), top));
        let decoded = Decoded { format: "PES".into(), palette: None, colors: false, name: String::new(), plan: plan.finish(), warnings: Vec::new() };
        objects(&decoded)
    };
    let (drawn, alone) = hole(2);
    assert_eq!((drawn.len(), alone), (1, 2));
    assert_eq!(holes_alone(2).unwrap().message, "2 needle holes lie alone between 2 jumps, where no thread is laid, and are left out.");
    assert_eq!(holes_alone(1).unwrap().message, "1 needle hole lies alone between 2 jumps, where no thread is laid, and is left out.");
    assert_eq!(holes_alone(0), None);
}

#[test]
fn req_vc_043_the_importer_s_manifest_is_one_vectorcraft_accepts() {
    let manifest = open();
    assert_eq!(validate(&serde_json::to_vec(&manifest).unwrap()), Ok(()));
    assert_eq!((manifest.id.as_str(), manifest.kind, manifest.place), ("dev.stitchcraft.open", "importer", true));
    assert_eq!(manifest.extensions, ["pes", "pec", "dst", "jef", "exp", "vp3"]);
    let mut other = serde_json::to_value(crate::manifest::hello()).unwrap();
    other["place"] = json!(true);
    assert!(validate(&serde_json::to_vec(&other).unwrap()).is_err_and(|why| why.contains("only an importer")));
}
