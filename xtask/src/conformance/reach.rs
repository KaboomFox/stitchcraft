//! What the suite has to run (`docs/src/design/conformance.md#codes-and-rules-every-run-must-exercise`): every diagnostic
//! code of the registry and every planning rule that has a requirement, and a gate that fails when the
//! conformance run reaches one of them no more.
//!
//! **Why.** A case can pass without running what it names, and a refactor can leave a diagnostic or a rule
//! that no case reaches. Line coverage gives a percentage per crate, and the weekly mutation run a list of
//! mutants, and neither says which rule went dark or fails a pull request for it. So the run records what
//! it reached, with the test-only feature `reach` of `stitchcraft-core` (`stitchcraft_core::reach`), and
//! this module checks the record against the list.
//!
//! **The list** is generated: the registry's codes, but those retired, and the active requirements of the
//! planning areas ([`RULE_AREAS`]) but those of level L3, which only the Ink/Stitch differential runs. Only
//! what can't be generated is written by hand, in [`LIST`]: an entry no case can reach on purpose, and a
//! case that doesn't reach the entry it names on purpose, each with why. A rule is reached where a probe,
//! `reach!("REQ-…")`, marks the code that applies it, and a diagnostic where it is built
//! (`Diagnostic::new`), but not by a test file that builds one itself.
//!
//! **What fails** is only this: an entry that nothing reaches, and a case named after an entry
//! (`diag_sc_…`, `req_…`) that passes without reaching it. A run that recorded nothing at all fails too, so
//! that a recorder that could not write never passes for one that found nothing. The case that last
//! reached each entry, in [`WITNESSES`], is information for the message: `--record` rewrites it, and a
//! test renamed or moved never fails a run for it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use stitchcraft_core::Code;

use super::cases::{Requirement, RustCase};
use crate::util::{self, Findings};

/// The hand-written part of the list.
pub const LIST: &str = "conformance/reach.toml";
/// The case that last reached each entry, as `cargo xtask conformance --record` wrote it.
pub const WITNESSES: &str = "conformance/reach-witnesses.toml";
/// Where the run's record is written, relative to the repository root.
pub const RECORD: &str = "target/conformance/reach";
/// The requirement areas whose rules are on the list: the plan's invariants, assembly, locks, finalizing
/// and routing. The generators' areas follow, area by area (roadmap).
pub const RULE_AREAS: &[&str] = &["plan", "route"];

/// The names `stitchcraft_core::reach` gives, which exists only with its feature, so the tooling can't
/// import them: a test checks that they are the same.
pub const DIR_VARIABLE: &str = "STITCHCRAFT_REACH_DIR";
const FILE: &str = "reach.tsv";
const UNKNOWN: &str = "unknown";
const FAILED: &str = "stitchcraft-core reach: could not record";
/// The feature each package that records turns on.
const FEATURE: &str = "reach";

/// One entry of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// A diagnostic code (`SC-…`) or a requirement (`REQ-…`).
    pub id: String,
    /// What it is, for a message.
    pub what: String,
}

/// Whether `area` is one of the [`RULE_AREAS`] or a part of one.
fn rule_area(area: &str) -> bool {
    RULE_AREAS.iter().any(|rule| area == *rule || area.strip_prefix(rule).is_some_and(|rest| rest.starts_with('/')))
}

/// The list: each code `retired` doesn't take off, then each active planning rule outside L3.
pub fn entries(requirements: &[Requirement], retired: impl Fn(Code) -> bool) -> Vec<Entry> {
    let codes = Code::ALL
        .iter()
        .filter(|code| !retired(**code))
        .map(|code| Entry { id: code.id().to_string(), what: format!("the diagnostic \u{201c}{}\u{201d}", code.title()) });
    let rules = requirements
        .iter()
        .filter(|r| r.status == "active" && r.level != "L3" && rule_area(&r.area))
        .map(|r| Entry { id: r.id.clone(), what: format!("the rule of {}", r.area) });
    codes.chain(rules).collect()
}

/// The hand-written part of the list ([`LIST`]).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct List {
    /// Entries no case can reach on purpose.
    #[serde(default)]
    pub unreachable: Vec<Unreachable>,
    /// Cases that don't reach the entry their name gives, on purpose.
    #[serde(default)]
    pub case: Vec<Elsewhere>,
}

/// An entry no case reaches, and why.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unreachable {
    pub entry: String,
    pub why: String,
}

/// A case that doesn't reach the entry its name gives, and why.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Elsewhere {
    pub name: String,
    pub why: String,
}

/// Reads [`LIST`].
pub fn load(root: &Path) -> Result<List, String> {
    toml::from_str(&util::read(&root.join(LIST))?).map_err(|e| format!("{LIST}: {e}"))
}

/// Reads [`WITNESSES`], an empty table where there is none: it is information only.
pub fn witnesses(root: &Path) -> BTreeMap<String, String> {
    util::read(&root.join(WITNESSES)).ok().and_then(|text| toml::from_str(&text).ok()).unwrap_or_default()
}

/// `--check`'s rules: [`LIST`] names entries and cases that exist, once each, and says why; and every probe
/// in the code names a rule on the list.
pub fn check(root: &Path, list: &List, entries: &[Entry], rust: &[RustCase], findings: &mut Findings) {
    let ids: BTreeSet<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    let names: BTreeSet<&str> = rust.iter().map(|c| c.name.as_str()).collect();
    let mut seen = BTreeSet::new();
    for item in &list.unreachable {
        if !ids.contains(item.entry.as_str()) {
            findings.error(format!("{LIST}: {} is not on the list of what the suite has to run", item.entry));
        }
        if !seen.insert(item.entry.as_str()) {
            findings.error(format!("{LIST}: {} is listed twice", item.entry));
        }
        if item.why.trim().is_empty() {
            findings.error(format!("{LIST}: {} says no why", item.entry));
        }
    }
    for item in &list.case {
        if !names.contains(item.name.as_str()) {
            findings.error(format!("{LIST}: there is no case {}", item.name));
        }
        if !seen.insert(item.name.as_str()) {
            findings.error(format!("{LIST}: {} is listed twice", item.name));
        }
        if item.why.trim().is_empty() {
            findings.error(format!("{LIST}: {} says no why", item.name));
        }
    }
    for (file, id) in probes(root) {
        if !ids.contains(id.as_str()) {
            findings.error(format!("{file}: reach!(\"{id}\") names no planning rule on the list"));
        }
    }
}

/// Each probe in the crates' and apps' code: its file and the rule it names.
fn probes(root: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for dir in ["crates", "apps"] {
        for path in util::files(&root.join(dir), &["rs"]) {
            let Ok(text) = util::read(&path) else { continue };
            for rest in text.split("reach!(\"").skip(1) {
                if let Some((id, _)) = rest.split_once("\")") {
                    found.push((util::rel(&path), id.to_string()));
                }
            }
        }
    }
    found
}

/// The `--features` that turn the recorder on in each package of `metadata` (`cargo metadata`'s) that has
/// it, among `packages`.
pub fn features(metadata: &serde_json::Value, packages: &[String]) -> String {
    let all = metadata.get("packages").and_then(serde_json::Value::as_array).into_iter().flatten();
    all.filter(|p| p.get("features").and_then(|f| f.get(FEATURE)).is_some())
        .filter_map(|p| p.get("name").and_then(serde_json::Value::as_str))
        .filter(|name| packages.iter().any(|p| p == name))
        .map(|name| format!("{name}/{FEATURE}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Empties the record's folder, and gives it.
pub fn prepare(root: &Path) -> Result<PathBuf, String> {
    let dir = root.join(RECORD);
    let _ = std::fs::remove_dir_all(&dir); // nothing to remove the first time
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

/// What a run reached: each entry, with the cases that reached it.
pub type Record = BTreeMap<String, BTreeSet<String>>;

/// The record the run wrote in `dir`, empty when it wrote none.
pub fn read(dir: &Path) -> Record {
    let text = std::fs::read_to_string(dir.join(FILE)).unwrap_or_default();
    parse(&text)
}

/// The record of `text`, one point and one case to a line.
fn parse(text: &str) -> Record {
    let mut record = Record::new();
    for (point, case) in text.lines().filter_map(|line| line.split_once('\t')) {
        record.entry(point.to_string()).or_default().insert(case.to_string());
    }
    record
}

/// Whether the recorder said, in a test program's `stderr`, that it could not write: the first such line.
pub fn failure(stderr: &str) -> Option<String> {
    stderr.lines().find(|line| line.starts_with(FAILED)).map(str::to_string)
}

/// What the gate found.
#[derive(Debug, Default, PartialEq)]
pub struct Judged {
    /// What fails the run.
    pub failures: Vec<String>,
    /// What is worth saying and fails nothing.
    pub notes: Vec<String>,
    /// How many entries were reached, and how many there are.
    pub reached: (usize, usize),
    /// How many points were reached by a case the recorder couldn't name.
    pub unknown: usize,
}

/// A case of the run, as the gate needs it: its name, the entry its name gives, and whether it passed.
#[derive(Debug)]
pub struct Ran<'a> {
    pub name: &'a str,
    pub covers: &'a str,
    pub passed: bool,
}

/// Judges `record` against `entries`: `list` excuses entries and cases, `ran` are the cases named after an
/// entry that ran, `witnesses` says which case last reached each entry, and `failed` is what the recorder
/// said when it could not write.
pub fn judge(entries: &[Entry], record: &Record, ran: &[Ran<'_>], list: &List, witnesses: &BTreeMap<String, String>, failed: Option<&str>) -> Judged {
    let mut judged = Judged::default();
    if let Some(said) = failed {
        judged.failures.push(format!("nothing recorded: the recorder could not write ({said})"));
        return judged;
    }
    if record.is_empty() {
        judged.failures.push(format!("nothing recorded: the run wrote no {RECORD}/{FILE}, so it can't say what it reached"));
        return judged;
    }
    judged.unknown = record.values().filter(|cases| cases.contains(UNKNOWN)).count();
    let excused: BTreeMap<&str, &str> = list.unreachable.iter().map(|u| (u.entry.as_str(), u.why.as_str())).collect();
    for entry in entries {
        match (record.get(&entry.id), excused.get(entry.id.as_str())) {
            (Some(cases), Some(_)) => {
                let by = cases.iter().next().map_or(UNKNOWN, String::as_str);
                judged.notes.push(format!("{} is listed as unreachable in {LIST}, but {by} reaches it: take it off the list", entry.id));
                judged.reached.0 += 1;
            }
            (Some(_), None) => judged.reached.0 += 1,
            (None, Some(_)) => {}
            (None, None) => {
                let last = witnesses.get(&entry.id).map_or_else(|| "no case on record".to_string(), |case| format!("last reached by {case}"));
                judged.failures.push(format!("{} ({}): no case reaches it any more; {last} ({WITNESSES})", entry.id, entry.what));
            }
        }
    }
    judged.reached.1 = entries.len();
    let ids: BTreeSet<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    let elsewhere: BTreeSet<&str> = list.case.iter().map(|c| c.name.as_str()).collect();
    for case in ran.iter().filter(|c| c.passed && ids.contains(c.covers) && !elsewhere.contains(c.name)) {
        if !record.get(case.covers).is_some_and(|cases| cases.contains(case.name)) {
            judged.failures.push(format!("{} passes without reaching {}, which its name gives", case.name, case.covers));
        }
    }
    judged
}

/// The witnesses of `record` as [`WITNESSES`] holds them: for each entry, the case named after it if one
/// reached it, or else the first in name order.
pub fn witnesses_toml(record: &Record) -> String {
    let mut text = String::from(
        "# The case that last reached each entry of the list of what the suite has to run, written by\n\
         # `cargo xtask conformance --record` (docs/src/design/conformance.md#codes-and-rules-every-run-must-exercise).\n\
         # Information for the gate's messages only: a stale name here fails nothing.\n\n",
    );
    for (entry, cases) in record {
        let named = entry.to_ascii_lowercase().replace('-', "_");
        let own = cases.iter().find(|case| case.contains(&named));
        let Some(case) = own.or_else(|| cases.iter().find(|case| *case != UNKNOWN)).or_else(|| cases.iter().next()) else { continue };
        text.push_str(&format!("\"{entry}\" = \"{case}\"\n"));
    }
    text
}

/// Writes [`WITNESSES`] from `record`.
pub fn record_witnesses(root: &Path, record: &Record) -> Result<(), String> {
    std::fs::write(root.join(WITNESSES), witnesses_toml(record)).map_err(|e| format!("{WITNESSES}: {e}"))
}

/// The packages a shipped build makes, and whether a build of each, on its own, turns the recorder on: it
/// must not. `cargo tree -e features` shows each feature of `stitchcraft-core` the build turns on.
pub const SHIPPED: &[(&str, Option<&str>)] =
    &[("stitchcraft-cli", None), ("stitchcraft-vc-plugin", Some("wasm32-unknown-unknown")), ("stitchcraft-xtask", None)];

/// Checks that no build of a [`SHIPPED`] package, nor the tooling's, turns the recorder on.
pub fn check_unshipped(root: &Path, findings: &mut Findings) -> Result<(), String> {
    for (package, target) in SHIPPED {
        let mut tree = util::cargo();
        tree.current_dir(root).args(["tree", "--locked", "-e", "features", "-i", "stitchcraft-core", "-p", package]);
        if let Some(target) = target {
            tree.args(["--target", target]);
        }
        let output = tree.output().map_err(|e| format!("cargo tree: {e}"))?;
        if !output.status.success() {
            return Err(format!("cargo tree -p {package}: {}", String::from_utf8_lossy(&output.stderr).trim()));
        }
        if turns_on(&String::from_utf8_lossy(&output.stdout)) {
            findings.error(format!("a build of {package} turns on stitchcraft-core's test-only feature `{FEATURE}`: it must never ship"));
        }
    }
    Ok(())
}

/// Whether `cargo tree -e features -i stitchcraft-core`'s output turns the recorder on.
fn turns_on(tree: &str) -> bool {
    tree.lines().any(|line| line.contains(&format!("stitchcraft-core feature \"{FEATURE}\"")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requirement(id: &str, area: &str, level: &str, status: &str) -> Requirement {
        Requirement {
            id: id.into(),
            area: area.into(),
            level: level.into(),
            statement: String::new(),
            milestone: "M0".into(),
            status: status.into(),
            rationale: None,
            assumes: Vec::new(),
        }
    }

    fn entry(id: &str) -> Entry {
        Entry { id: id.into(), what: "the rule of plan".into() }
    }

    #[test]
    fn the_list_is_the_codes_and_the_planning_rules_but_l3() {
        let requirements = [
            requirement("REQ-PLAN-001", "plan", "L0", "active"),
            requirement("REQ-LCK-001", "plan/locks", "L2", "active"),
            requirement("REQ-ROUTE-008", "route", "L3", "active"),
            requirement("REQ-ROUTE-099", "route", "L2", "planned"),
            requirement("REQ-FILL-001", "fill", "L2", "active"),
            requirement("REQ-PLANX-001", "planx", "L2", "active"),
        ];
        let list = entries(&requirements, |code| code == Code::BudgetExhausted);
        let ids: Vec<&str> = list.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids.len(), Code::ALL.len() - 1 + 2);
        assert!(!ids.contains(&"SC-E0004"));
        assert_eq!(&ids[ids.len() - 2..], ["REQ-PLAN-001", "REQ-LCK-001"]);
        assert_eq!(list.first().map(|e| e.what.as_str()), Some("the diagnostic \u{201c}Preview too large\u{201d}"));
        assert_eq!(list.last().map(|e| e.what.as_str()), Some("the rule of plan/locks"));
    }

    #[test]
    fn a_record_reads_one_point_and_one_case_to_a_line() {
        let record = parse("SC-E0004\ta\nREQ-PLAN-001\tb\nSC-E0004\tc\nbroken line\n");
        assert_eq!(record.len(), 2);
        assert_eq!(record["SC-E0004"], BTreeSet::from(["a".to_string(), "c".to_string()]));
        assert!(read(Path::new("/nowhere/at/all")).is_empty());
    }

    /// The gate's own proof: the entry that only one case reaches fails, by name and with what last
    /// reached it, once that case is taken out of the run.
    #[test]
    fn removing_the_only_case_that_reaches_an_entry_fails_the_gate() {
        let entries = [entry("REQ-PLAN-001"), entry("REQ-PLAN-002")];
        let full = parse("REQ-PLAN-001\treq_plan_001_inside\nREQ-PLAN-002\treq_plan_002_lengths\n");
        let ran = [Ran { name: "req_plan_001_inside", covers: "REQ-PLAN-001", passed: true }];
        let witnesses = BTreeMap::from([("REQ-PLAN-002".to_string(), "req_plan_002_lengths".to_string())]);
        let passing = judge(&entries, &full, &ran, &List::default(), &witnesses, None);
        assert_eq!(passing, Judged { reached: (2, 2), ..Judged::default() });

        let mut without = full;
        without.remove("REQ-PLAN-002");
        let failing = judge(&entries, &without, &ran, &List::default(), &witnesses, None);
        assert_eq!(
            failing.failures,
            ["REQ-PLAN-002 (the rule of plan): no case reaches it any more; last reached by req_plan_002_lengths (conformance/reach-witnesses.toml)"]
        );
        assert_eq!(failing.reached, (1, 2));
    }

    #[test]
    fn a_case_that_passes_without_reaching_its_own_entry_fails() {
        let entries = [entry("SC-E0801"), entry("REQ-PLAN-001")];
        let record = parse("SC-E0801\tdiag_sc_e0801_a\nREQ-PLAN-001\tother\n");
        let ran = [
            Ran { name: "diag_sc_e0801_a", covers: "SC-E0801", passed: true },
            Ran { name: "req_plan_001_vacuous", covers: "REQ-PLAN-001", passed: true },
            Ran { name: "req_plan_001_failed", covers: "REQ-PLAN-001", passed: false },
            Ran { name: "req_fill_001_off_the_list", covers: "REQ-FILL-001", passed: true },
            Ran { name: "req_plan_001_excused", covers: "REQ-PLAN-001", passed: true },
        ];
        let list = List { case: vec![Elsewhere { name: "req_plan_001_excused".into(), why: "shows the rule kept".into() }], ..List::default() };
        let judged = judge(&entries, &record, &ran, &list, &BTreeMap::new(), None);
        assert_eq!(judged.failures, ["req_plan_001_vacuous passes without reaching REQ-PLAN-001, which its name gives"]);
    }

    #[test]
    fn an_entry_listed_as_unreachable_fails_nothing_and_is_noted_once_reached() {
        let entries = [entry("SC-E0001"), entry("SC-E0002")];
        let record = parse("SC-E0002\tsome_case\nSC-E0003\tunknown\n");
        let list = List {
            unreachable: vec![
                Unreachable { entry: "SC-E0001".into(), why: "no input makes it".into() },
                Unreachable { entry: "SC-E0002".into(), why: "no input makes it".into() },
            ],
            ..List::default()
        };
        let judged = judge(&entries, &record, &[], &list, &BTreeMap::new(), None);
        assert!(judged.failures.is_empty());
        assert_eq!(judged.notes, ["SC-E0002 is listed as unreachable in conformance/reach.toml, but some_case reaches it: take it off the list"]);
        assert_eq!((judged.reached, judged.unknown), ((1, 2), 1));
    }

    #[test]
    fn a_run_that_recorded_nothing_or_could_not_write_fails() {
        let entries = [entry("SC-E0004")];
        let empty = judge(&entries, &Record::new(), &[], &List::default(), &BTreeMap::new(), None);
        assert_eq!(empty.failures, ["nothing recorded: the run wrote no target/conformance/reach/reach.tsv, so it can't say what it reached"]);
        let said = failure("noise\nstitchcraft-core reach: could not record in /x/reach.tsv: denied\n");
        assert_eq!(said.as_deref(), Some("stitchcraft-core reach: could not record in /x/reach.tsv: denied"));
        assert_eq!(failure("all fine\n"), None);
        let full = parse("SC-E0004\ta\n");
        let judged = judge(&entries, &full, &[], &List::default(), &BTreeMap::new(), said.as_deref());
        assert_eq!(
            judged.failures,
            ["nothing recorded: the recorder could not write (stitchcraft-core reach: could not record in /x/reach.tsv: denied)"]
        );
        let missing = judge(&entries, &Record::new(), &[], &List::default(), &BTreeMap::from([("SC-E0004".into(), "x".into())]), None);
        assert_eq!(missing.failures.len(), 1);
    }

    #[test]
    fn a_stale_witness_fails_nothing() {
        let entries = [entry("SC-E0004")];
        let record = parse("SC-E0004\tthe_new_name\n");
        let witnesses = BTreeMap::from([("SC-E0004".to_string(), "the_old_name".to_string()), ("SC-E9999".to_string(), "gone".to_string())]);
        let judged = judge(&entries, &record, &[], &List::default(), &witnesses, None);
        assert!(judged.failures.is_empty());
    }

    #[test]
    fn the_witness_is_the_case_named_after_the_entry_or_the_first() {
        let record = parse("SC-E0004\ta_case\nSC-E0004\tdiag_sc_e0004_runs_out\nREQ-PLAN-001\tunknown\nREQ-PLAN-001\tb_case\nREQ-ASM-001\tunknown\n");
        assert!(
            witnesses_toml(&record)
                .ends_with("\"REQ-ASM-001\" = \"unknown\"\n\"REQ-PLAN-001\" = \"b_case\"\n\"SC-E0004\" = \"diag_sc_e0004_runs_out\"\n")
        );
    }

    #[test]
    fn the_features_are_those_of_the_packages_that_have_one() {
        let metadata = serde_json::json!({"packages": [
            {"name": "stitchcraft-core", "features": {"reach": []}},
            {"name": "stitchcraft-engine", "features": {"reach": ["stitchcraft-core/reach"], "x": []}},
            {"name": "stitchcraft-cli", "features": {}},
            {"name": "other", "features": {"reach": []}},
        ]});
        let packages = ["stitchcraft-core", "stitchcraft-engine", "stitchcraft-cli"].map(String::from);
        assert_eq!(features(&metadata, &packages), "stitchcraft-core/reach,stitchcraft-engine/reach");
    }

    #[test]
    fn the_names_are_those_of_the_recorder_and_the_testkit() {
        let root = util::root();
        let core = util::read(&root.join("crates/stitchcraft-core/src/reach.rs")).unwrap();
        for name in [DIR_VARIABLE, FILE, UNKNOWN, FAILED, "STITCHCRAFT_REACH_CASE"] {
            assert!(core.contains(&format!("\"{name}\"")), "{name}");
        }
        let testkit = util::read(&root.join("crates/stitchcraft-testkit/src/reach.rs")).unwrap();
        assert!(testkit.contains("\"STITCHCRAFT_REACH_CASE\""));
    }

    #[test]
    fn a_tree_that_turns_the_recorder_on_is_told_apart() {
        assert!(turns_on("stitchcraft-core v0.1.0\n├── stitchcraft-core feature \"default\"\n└── stitchcraft-core feature \"reach\"\n"));
        assert!(!turns_on("stitchcraft-core v0.1.0\n└── stitchcraft-core feature \"default\"\n"));
    }

    #[test]
    fn every_probe_in_the_code_names_a_rule_on_the_list() {
        let root = util::root();
        let requirements = super::super::cases::load_requirements(&root).unwrap();
        let ids: BTreeSet<String> = entries(&requirements, |_| false).into_iter().map(|e| e.id).collect();
        let found = probes(&root);
        assert!(found.len() >= 30, "{found:?}");
        for (file, id) in found {
            assert!(ids.contains(&id), "{file}: {id}");
        }
    }
}
