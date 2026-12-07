//! The pictures of automatic digitizing that `cargo xtask perf` counts (`REQ-AUTO-083`,
//! `xtask/src/pictures.rs`): each is a command `stitch` reads, kept with its record in
//! `conformance/perf.toml`, so that a renamed option or a moved fixture fails here, in the tests, and not
//! only in the CI job that counts them.

// Test code may unwrap (clippy.toml allows it inside #[test] functions), and it reads the record and checks
// the files it names.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]

use std::path::Path;

use clap::Parser;
use stitchcraft_cli::cli::{Cli, Command};
use stitchcraft_cli::commands::plan::Source;

#[test]
fn req_auto_083_each_picture_the_budget_counts_is_a_command_stitch_reads() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let record: toml::Table = std::fs::read_to_string(root.join("conformance/perf.toml")).unwrap().parse().unwrap();
    let pictures = record["pictures"].as_table().unwrap();
    // The 4 traced dogs, the pear and the 6 TS-13 sheets.
    assert_eq!(pictures.len(), 11);
    for (name, picture) in pictures {
        let args: Vec<&str> = picture["args"].as_array().unwrap().iter().map(|arg| arg.as_str().unwrap()).collect();
        let cli = Cli::try_parse_from(["stitch"].into_iter().chain(args.iter().copied()).chain(["-o", "out.pes"]))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        match (&cli.command, picture.get("golden").and_then(toml::Value::as_str)) {
            // A traced picture is exported digitized automatically, as a VectorCraft document is by default,
            // and has its golden file among the pictures' (`REQ-AUTO-206`).
            (Command::Plan(plan), Some(golden)) => {
                assert!(plan.reading.reading(Source::of(&plan.design)).auto, "{name} is digitized automatically");
                assert!(root.join(&plan.design).is_file(), "{name}: {}", plan.design.display());
                assert_eq!(golden, format!("conformance/golden/pictures/{name}.pes"));
            }
            // A sheet is written by `stitch testsheet`, and is its golden file.
            (Command::Testsheet(sheet), Some(golden)) => {
                assert_eq!(sheet.sheet.as_deref(), Some(name.as_str()));
                assert_eq!(golden, format!("conformance/golden/testsheets/{name}.pes"));
                assert!(root.join(golden).is_file(), "{name}: {golden}");
            }
            (command, golden) => panic!("{name}: {command:?} against {golden:?}"),
        }
        assert!(picture["instructions"].as_integer().unwrap() > 0, "{name}");
    }
}

/// `REQ-AUTO-206`: every picture the budget counts has a golden file, the traced ones too, so that the
/// perf job checks byte for byte that a step which makes the work cheaper changes nothing that sews. The
/// traced pictures' golden files were written by main f1689168, before the window of `REQ-AUTO-205`.
#[test]
fn req_auto_206_each_picture_the_budget_counts_has_a_golden_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let record: toml::Table = std::fs::read_to_string(root.join("conformance/perf.toml")).unwrap().parse().unwrap();
    for (name, picture) in record["pictures"].as_table().unwrap() {
        let golden = picture.get("golden").and_then(toml::Value::as_str).unwrap_or_else(|| panic!("{name} has no golden file"));
        assert!(root.join(golden).is_file(), "{name}: {golden}");
    }
}

/// `REQ-AUTO-212`: every function the perf job's split names (`xtask/src/pictures.rs`) is defined in the
/// sources under that name, so that a stage reads 0 only when its work is 0, and the thickness measure,
/// which the split counts as a call of its own, is never inlined into its caller.
#[test]
fn req_auto_212_each_function_the_stages_name_is_defined_and_the_thickness_measure_is_a_call() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let table = std::fs::read_to_string(root.join("xtask/src/pictures.rs")).unwrap();
    let table = table.split("#[cfg(test)]").next().unwrap();
    let named: Vec<&str> =
        table.split('"').skip(1).step_by(2).filter(|s| s.trim_start_matches('<').starts_with("stitchcraft_") && s.contains("::")).collect();
    assert!(named.len() >= 16, "{named:?}");
    let mut sources = String::new();
    let mut folders = vec![root.join("crates"), root.join("apps")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                sources.push_str(&std::fs::read_to_string(&path).unwrap());
            }
        }
    }
    for function in named {
        let name = function.rsplit("::").next().unwrap();
        assert!(sources.contains(&format!("fn {name}(")) || sources.contains(&format!("fn {name}<")), "{function} is not defined");
    }
    let thick = std::fs::read_to_string(root.join("crates/stitchcraft-engine/src/auto/thick.rs")).unwrap();
    let before = thick.split("pub(crate) fn finished(").next().unwrap();
    assert!(before.trim_end().ends_with("#[inline(never)]"), "thick::finished may be inlined");
}
