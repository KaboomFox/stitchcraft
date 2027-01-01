//! The JSON report that each command writes with `--report` (`REQ-CLI-051`).
//!
//! **Why one place.** A program or an agent reads the reports of several commands, so what 2 of them say is
//! named alike in both: a file, a plan's counts, its threads, and each diagnostic. The functions here write
//! those, and a command adds what only it knows.
//!
//! A report is written all or none with the command's other files (`REQ-CLI-006`). When the design or the
//! file has errors, the report is the one file written, and its diagnostics say why. A wrong command line, or a file that
//! can't be read or written, gives no report: the exit status and standard error say so.

use std::path::Path;

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use stitchcraft_core::Diagnostic;
use stitchcraft_formats::Decoded;
use stitchcraft_plan::{FormatId, MachineProfile, StitchPlan, needs};

use super::{Outcome, hex, read_machine_file, write_files};

/// What a command found, for the file `--report` names when it is given.
pub struct Report<'p> {
    path: Option<&'p Path>,
    facts: Map<String, Value>,
}

impl<'p> Report<'p> {
    /// A report to write to `path`, or none.
    pub fn new(path: Option<&'p Path>) -> Self {
        Report { path, facts: Map::new() }
    }

    /// `writes`, the other files the command writes, and the report's.
    pub fn among<'a>(&'a self, writes: &[&'a Path]) -> Vec<&'a Path> {
        writes.iter().copied().chain(self.path).collect()
    }

    /// Says `value` under `key`.
    pub fn say(&mut self, key: &str, value: Value) {
        self.facts.insert(key.to_string(), value);
    }

    /// Says the machine file written: under `file` where it is and what it holds, and the counts, the size and the threads of the
    /// `plan`, as they read `back`.
    pub fn sews(
        &mut self,
        (path, format, bytes): (&Path, FormatId, &[u8]),
        (plan, back): (&StitchPlan, &StitchPlan),
        machine: Option<&MachineProfile>,
    ) {
        self.say("file", file(path, format.name(), bytes));
        self.facts.extend(counts(back, machine));
        self.say("threads", threads(plan));
    }

    /// The report's text: its facts, and `diagnostics`.
    fn text(&self, diagnostics: &[Diagnostic]) -> String {
        let mut facts = self.facts.clone();
        facts.insert("diagnostics".to_string(), diagnostics.iter().map(diagnostic).collect());
        format!("{:#}\n", Value::Object(facts))
    }

    /// Writes `files` and the report, all or none, `said` being what was said about the design as people read it.
    pub fn write(&self, files: &[(&Path, &[u8])], diagnostics: &[Diagnostic], said: &str) -> Result<(), Outcome> {
        let text = self.path.map(|path| (path, self.text(diagnostics)));
        let report = text.as_ref().map(|(path, text)| (*path, text.as_bytes()));
        write_files(&files.iter().copied().chain(report).collect::<Vec<_>>(), said)
    }

    /// The end of a command whose design or file has errors: only the report is written, and it says `diagnostics`.
    pub fn refuse(&self, said: String, diagnostics: &[Diagnostic]) -> Outcome {
        match self.write(&[], diagnostics, &said) {
            Ok(()) => Outcome::refuse(said, diagnostics),
            Err(unwritten) => unwritten,
        }
    }

    /// The bytes of the machine file at `path` and what they say, or the outcome that says why they can't be read.
    pub fn reads(&self, path: &Path) -> Result<(Vec<u8>, Decoded), Outcome> {
        read_machine_file(path)?.map_err(|unread| self.refuse(String::new(), &[unread]))
    }
}

/// A diagnostic: its code, severity, element and message, and its shape's name when it has one.
pub fn diagnostic(d: &Diagnostic) -> Value {
    let mut said = json!({
        "code": d.code.to_string(),
        "severity": d.severity().label(),
        "element": d.element.as_ref().map(ToString::to_string),
        "message": d.message,
    });
    if let Some(name) = &d.name {
        said["name"] = json!(name);
    }
    said
}

/// The file at `path` in `format`, by its size and SHA-256.
pub fn file(path: &Path, format: &str, bytes: &[u8]) -> Value {
    json!({ "path": text(path), "format": format, "bytes": bytes.len(), "sha256": hex(&Sha256::digest(bytes)) })
}

/// `mm` to a tenth of a millimetre.
pub fn tenth(mm: f64) -> f64 {
    (mm * 10.0).round() / 10.0
}

/// A plan's counts, about how many minutes it sews on `machine`, and its size to a tenth of a millimetre, as machine files keep it.
pub fn counts(plan: &StitchPlan, machine: Option<&MachineProfile>) -> Map<String, Value> {
    let stats = plan.stats();
    let mut facts = Map::new();
    for (key, count) in
        [("stitches", stats.stitches), ("jumps", stats.jumps), ("trims", stats.trims), ("stops", stats.stops), ("color_changes", stats.color_changes)]
    {
        facts.insert(key.to_string(), json!(count));
    }
    facts.insert("minutes".to_string(), json!(needs::minutes(stats.stitches, machine)));
    if let Some(bounds) = plan.bounds() {
        facts.insert("size_mm".to_string(), json!([tenth(bounds.width()), tenth(bounds.height())]));
    }
    facts
}

/// The threads the machine asks for, in order, with about how many metres each takes.
pub fn threads(plan: &StitchPlan) -> Value {
    plan.color_entries()
        .iter()
        .zip(needs::metres(plan))
        .map(|(e, metres)| json!({ "color": e.thread.color.to_string(), "name": e.thread.name, "words": super::thread_name(e.thread), "stop": e.stop, "metres": tenth(metres) }))
        .collect()
}

/// A path as a report shows it.
pub fn text(path: &Path) -> String {
    path.display().to_string()
}
