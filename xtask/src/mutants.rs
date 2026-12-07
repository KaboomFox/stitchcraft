//! `cargo xtask mutants [--record] DIR…` and `cargo xtask mutants --changed DIR…`: mutation testing
//! (`docs/src/design/guardrails.md`).
//!
//! cargo-mutants changes the code in small ways — `<` for `<=`, a function that returns its default —
//! and runs the crate's tests on each change. A mutant no test notices is *missed*: a behaviour nobody
//! checks. Mutation testing runs at two scales:
//!
//! - **Every pull request** runs only the mutants in the lines it changes (`cargo mutants --in-diff`), in
//!   parts of about 10 dealt round-robin, 32 at most, so that a large change still fits the jobs' time and a
//!   small one takes few runners. `--changed DIR…` adds the parts up, or judges one part when it ends, and
//!   fails for any mutant no test notices, unless it is a listed *equivalent*: a mutant
//!   that changes nothing a test could observe, recorded in `conformance/mutation.toml` with the source
//!   line it changes and why. New code answers for itself.
//! - **Every week** `mutants.yml` runs a sixteenth of all the mutants, so that each is tried once in 16
//!   weeks: the whole list takes hundreds of runner-hours, too many for one run. This command adds up the
//!   parts' results (each DIR holds a `mutants.out/`) and judges each missed mutant by its name, as the
//!   pull request gate judges equivalents: it must be a listed equivalent or a listed known missed mutant
//!   (`[[missed]]`), or the run fails. A count per crate could not fail on a sixteenth of the crate's
//!   mutants, so the record names them. `--record` takes off the list the mutants this run's tests now
//!   notice and never adds one: a mutant joins the list only by hand, in a pull request that says why.
//!   A run that measured less than it should fails too, whether it records or not. cargo-mutants writes
//!   its 4 lists, empty, before it checks that the unmutated tree passes its tests, so a part whose tree
//!   failed them, or timed out, looks like a part where every mutant was caught: its `outcomes.json` says
//!   which. A part that tried no mutant at all fails too.
//!
//! Mutants that time out are counted apart: an endless loop is noticed, just slowly.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

use crate::util::{self, Findings};

const BASELINE: &str = "conformance/mutation.toml";
/// cargo-mutants' outcome files, by what they hold.
const OUTCOMES: [(&str, Kind); 4] =
    [("caught.txt", Kind::Caught), ("missed.txt", Kind::Missed), ("timeout.txt", Kind::Timeout), ("unviable.txt", Kind::Unviable)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Caught,
    Missed,
    Timeout,
    Unviable,
}

/// Outcomes of one crate's mutants.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Tally {
    caught: u32,
    missed: u32,
    timeout: u32,
    unviable: u32,
    /// The missed mutants, as cargo-mutants names them.
    missed_names: Vec<String>,
}

#[derive(Deserialize, Default)]
struct BaselineFile {
    #[serde(default)]
    missed: Vec<Known>,
    #[serde(default)]
    equivalent: Vec<Equivalent>,
}

/// What names a listed mutant while the code around it moves: its file, cargo-mutants' description, and
/// the text of the line. The pull request gate's equivalents and the weekly run's known missed mutants
/// are both named so.
trait Named {
    /// The file, the description and the line.
    fn name(&self) -> (&str, &str, &str);
}

/// A mutant no test can notice because it changes nothing observable.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Equivalent {
    /// The file, from the repository root.
    file: String,
    /// The mutant as cargo-mutants describes it, without the place: `replace < with <= in arc`.
    mutant: String,
    /// The source line it changes, without its indentation.
    line: String,
    /// Why no test can tell the mutant from the original.
    why: String,
}

impl Named for Equivalent {
    fn name(&self) -> (&str, &str, &str) {
        (&self.file, &self.mutant, &self.line)
    }
}

/// A mutant no test notices yet, which a test could: the to-do list of better tests. A weekly run fails
/// for any other missed mutant.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Known {
    /// The file, from the repository root.
    file: String,
    /// The mutant as cargo-mutants describes it, without the place.
    mutant: String,
    /// The source line it changes, without its indentation.
    line: String,
}

impl Named for Known {
    fn name(&self) -> (&str, &str, &str) {
        (&self.file, &self.mutant, &self.line)
    }
}

/// A mutant from cargo-mutants' lists: `path:line:column: description`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Missed<'a> {
    file: &'a str,
    line: usize,
    mutant: &'a str,
}

impl<'a> Missed<'a> {
    fn parse(name: &'a str) -> Option<Missed<'a>> {
        let mut parts = name.splitn(4, ':');
        let (file, line, _column, mutant) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        Some(Missed { file, line: line.trim().parse().ok()?, mutant: mutant.trim() })
    }

    /// The entry of `listed` this is, given the text of the line it changes.
    fn find<'e, T: Named>(&self, source_line: &str, listed: &'e [T]) -> Option<&'e T> {
        listed.iter().find(|entry| {
            let (file, mutant, line) = entry.name();
            file == self.file && mutant == self.mutant && line.trim() == source_line.trim()
        })
    }

    /// The text of the line it changes, in the tree under `root`; empty when the file has no such line.
    fn source_line(&self, root: &Path) -> String {
        let source = util::read(&root.join(self.file)).unwrap_or_default();
        source.lines().nth(self.line.saturating_sub(1)).unwrap_or_default().to_string()
    }
}

/// How the weekly run judges one missed mutant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Judged {
    Equivalent,
    Known,
    /// Neither: the run fails.
    Unlisted,
}

/// Judges the missed mutant `name` against the record, given the text of the line it changes.
fn judge(name: &str, source_line: &str, baseline: &BaselineFile) -> Option<Judged> {
    let missed = Missed::parse(name)?;
    Some(if missed.find(source_line, &baseline.equivalent).is_some() {
        Judged::Equivalent
    } else if missed.find(source_line, &baseline.missed).is_some() {
        Judged::Known
    } else {
        Judged::Unlisted
    })
}

/// `cargo xtask mutants`.
pub fn run(record: bool, changed_lines: bool, dirs: &[PathBuf]) -> Result<(), String> {
    if changed_lines {
        return changed(&dirs.iter().map(PathBuf::as_path).collect::<Vec<_>>());
    }
    let root = util::root();
    let mut findings = Findings::default();
    let mut tallies: BTreeMap<String, Tally> = BTreeMap::new();
    let mut caught = String::new();
    for dir in dirs {
        let out = Path::new(dir).join("mutants.out");
        for (file, kind) in OUTCOMES {
            let text = std::fs::read_to_string(out.join(file)).map_err(|e| format!("{}: {e}", out.join(file).display()))?;
            add(&mut tallies, &text, kind);
            if kind == Kind::Caught {
                caught.push_str(&text);
                caught.push('\n');
            }
        }
        findings.errors.extend(unmeasured(&out));
    }
    let path = root.join(BASELINE);
    let mut baseline: BaselineFile = toml::from_str(&util::read(&path)?).map_err(|e| format!("{BASELINE}: {e}"))?;

    let mut table = String::from(
        "| Crate | Caught | Missed | Listed equivalents | Listed missed | Not listed | Timeouts | Unviable |\n|---|---:|---:|---:|---:|---:|---:|---:|\n",
    );
    let (mut numbers, mut missed_list, mut total_unlisted) = (Vec::new(), String::new(), 0);
    for (crate_name, t) in &tallies {
        let (mut known, mut equivalents, mut unlisted) = (0, 0, 0);
        for name in &t.missed_names {
            let source_line = Missed::parse(name).map(|m| m.source_line(&root)).unwrap_or_default();
            match judge(name, &source_line, &baseline) {
                Some(Judged::Equivalent) => {
                    equivalents += 1;
                    let _ = writeln!(missed_list, "- `{name}`: equivalent");
                }
                Some(Judged::Known) => {
                    known += 1;
                    let _ = writeln!(missed_list, "- `{name}`: listed");
                }
                Some(Judged::Unlisted) => {
                    unlisted += 1;
                    let _ = writeln!(missed_list, "- `{name}`: **not listed**");
                    findings.error(format!(
                        "`{name}`: no test notices this change, and {BASELINE} does not list it. Test the behaviour it changes; if nothing observable changes, list it under [[equivalent]]"
                    ));
                }
                None => {
                    unlisted += 1;
                    findings.error(format!("cargo-mutants listed `{name}`, which is not `path:line:column: description`"));
                }
            }
        }
        let _ = writeln!(
            table,
            "| `{crate_name}` | {} | {} | {equivalents} | {known} | {unlisted} | {} | {} |",
            t.caught, t.missed, t.timeout, t.unviable
        );
        numbers.push(missed_split(crate_name, t.missed, equivalents, known, unlisted));
        total_unlisted += unlisted;
    }
    println!("{table}");
    if std::env::var_os("GITHUB_ACTIONS").is_some() {
        println!("{}", util::annotation("notice", "mutation testing", &numbers.join("; ")));
        if let Some(summary) = std::env::var_os("GITHUB_STEP_SUMMARY") {
            let mut text = std::fs::read_to_string(&summary).unwrap_or_default();
            let split: String = numbers.iter().map(|line| format!("- {line}\n")).collect();
            let _ = write!(text, "## Mutation testing\n\n{split}\n{table}\n### Missed mutants\n\n{missed_list}");
            let _ = std::fs::write(&summary, text);
        }
    }
    if record {
        let noticed = now_noticed(&caught, &baseline.missed, |m| m.source_line(&root));
        baseline.missed.retain(|known| !noticed.contains(known));
        std::fs::write(&path, render(&baseline)).map_err(|e| format!("{BASELINE}: {e}"))?;
        println!("took {} mutants the tests now notice off the list in {BASELINE}", noticed.len());
    }
    let tried: u32 = tallies.values().map(|t| t.caught + t.missed + t.timeout + t.unviable).sum();
    let missed: u32 = tallies.values().map(|t| t.missed).sum();
    println!("{tried} mutants tried, {missed} missed, {total_unlisted} of them not listed: {}", numbers.join("; "));
    findings.finish("mutants", &format!("{tried} mutants tried, every missed one listed"))
}

/// What the missed mutants of `crate_name` were, said so that no count needs the log to be read right:
/// `stitchcraft-engine 17 missed: 13 listed equivalents, 0 listed missed, 4 not listed`.
fn missed_split(crate_name: &str, missed: u32, equivalents: u32, known: u32, unlisted: u32) -> String {
    format!("{crate_name} {missed} missed: {equivalents} listed equivalents, {known} listed missed, {unlisted} not listed")
}

/// The listed known missed mutants that a test notices now, by the `caught` list of a run, each line
/// read by `line_of`.
fn now_noticed(caught: &str, known: &[Known], line_of: impl Fn(&Missed<'_>) -> String) -> Vec<Known> {
    let found = caught.lines().filter_map(Missed::parse).filter_map(|m| m.find(&line_of(&m), known));
    let mut noticed: Vec<Known> = found.cloned().collect();
    noticed.dedup();
    noticed
}

/// `--changed DIR…`: every mutant in the changed lines is noticed by a test, or is a listed equivalent.
/// Each DIR has one part's `mutants.out/`.
fn changed(dirs: &[&Path]) -> Result<(), String> {
    let Some(outcomes) = parts(dirs) else {
        println!("mutants: the changed lines hold no code to mutate");
        return Ok(());
    };
    let read = |file: &str| outcomes.get(file).cloned().unwrap_or_default();
    let count = |file: &str| read(file).lines().filter(|l| !l.trim().is_empty()).count();
    let root = util::root();
    let baseline: BaselineFile = toml::from_str(&util::read(&root.join(BASELINE))?).map_err(|e| format!("{BASELINE}: {e}"))?;
    let mut findings = Findings::default();
    let (mut equivalents, mut summary, mut unnoticed) = (0, String::new(), Vec::new());
    let missed_list = read("missed.txt");
    for name in missed_list.lines().filter(|l| !l.trim().is_empty()) {
        let Some(missed) = Missed::parse(name) else {
            findings.error(format!("cargo-mutants listed `{name}`, which is not `path:line:column: description`"));
            continue;
        };
        if let Some(equivalent) = missed.find(&missed.source_line(&root), &baseline.equivalent) {
            equivalents += 1;
            let _ = writeln!(summary, "- `{name}`: equivalent, {}", equivalent.why);
        } else {
            let _ = writeln!(summary, "- `{name}`: **no test notices it**");
            unnoticed.push(name);
            findings.error(format!(
                "`{name}`: no test notices this change. Test the behaviour it changes; if nothing observable changes, list it under [[equivalent]] in {BASELINE}"
            ));
        }
    }
    if let Some(all) = every_unnoticed(&unnoticed).filter(|_| util::in_ci()) {
        println!("{}", util::annotation("notice", "mutants no test notices", &all));
    }
    let line = format!(
        "{} mutants in the changed lines: {} caught, {} missed ({equivalents} listed equivalents), {} timed out, {} unviable",
        count("caught.txt") + count("missed.txt") + count("timeout.txt") + count("unviable.txt"),
        count("caught.txt"),
        count("missed.txt"),
        count("timeout.txt"),
        count("unviable.txt"),
    );
    println!("{line}");
    if let Some(path) = std::env::var_os("GITHUB_STEP_SUMMARY") {
        let mut text = std::fs::read_to_string(&path).unwrap_or_default();
        let _ = write!(text, "## Mutants in the changed lines\n\n{line}\n\n{summary}");
        let _ = std::fs::write(&path, text);
    }
    findings.finish("mutants", &line)
}

/// The most of an annotation's text that names mutants: GitHub keeps 64 KiB of a message.
const NAMES_IN_A_NOTICE: usize = 60 << 10;

/// One text that names every mutant of `unnoticed`, for one annotation, or `None` when there is none.
/// GitHub keeps 10 annotations of a kind for each step, so of the errors, one for each mutant, only 10
/// reach the checks API, which is all that a session without the logs can read. The routing step (M15.8)
/// missed 205, learned of 10 in each round of 2 hours, and so took 4 rounds to learn of 40. Names past
/// [`NAMES_IN_A_NOTICE`] are counted and left out.
fn every_unnoticed(unnoticed: &[&str]) -> Option<String> {
    if unnoticed.is_empty() {
        return None;
    }
    let mut text = format!("{} mutants in the changed lines that no test notices, every one of them", unnoticed.len());
    let mut named = 0;
    for name in unnoticed {
        if text.len() + name.len() >= NAMES_IN_A_NOTICE {
            break;
        }
        text.push('\n');
        text.push_str(name);
        named += 1;
    }
    if named < unnoticed.len() {
        let _ = write!(text, "\nand {} more, in the job's summary", unnoticed.len() - named);
    }
    Some(text)
}

/// The outcome files of the parts of a run in `dirs`, each file's lists joined. `None` when no part found
/// a mutant to try, since cargo-mutants then leaves out `mutants.out/`.
fn parts(dirs: &[&Path]) -> Option<BTreeMap<&'static str, String>> {
    let outs: Vec<_> = dirs.iter().map(|dir| dir.join("mutants.out")).filter(|out| out.exists()).collect();
    if outs.is_empty() {
        return None;
    }
    let joined = |file: &str| outs.iter().map(|out| std::fs::read_to_string(out.join(file)).unwrap_or_default()).collect::<Vec<_>>().join("\n");
    Some(OUTCOMES.iter().map(|&(file, _)| (file, joined(file))).collect())
}

/// Why the part of a run in `out` measured nothing, if it did not: cargo-mutants never finished it, its
/// unmutated tree did not pass its tests, or it found no mutant to try. Its `outcomes.json` says which.
fn unmeasured(out: &Path) -> Option<String> {
    let path = out.join("outcomes.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => return Some(format!("{}: {e}; cargo-mutants did not finish this part", path.display())),
    };
    let Ok(json) = serde_json::from_str::<Value>(&text) else {
        return Some(format!("{}: not the outcomes cargo-mutants writes", path.display()));
    };
    let outcomes: Vec<&Value> = json.get("outcomes").and_then(Value::as_array).into_iter().flatten().collect();
    let baseline = outcomes.iter().filter(|o| o.get("scenario").and_then(Value::as_str) == Some("Baseline"));
    let failed = baseline.map(|o| o.get("summary").and_then(Value::as_str).unwrap_or("no summary")).find(|summary| *summary != "Success");
    if let Some(summary) = failed {
        return Some(format!("{}: the unmutated tree's tests ended in `{summary}`, so this part tried no mutant", path.display()));
    }
    let tried = outcomes.iter().any(|o| o.get("scenario").and_then(Value::as_str) != Some("Baseline"));
    (!tried).then(|| format!("{}: this part tried no mutant", path.display()))
}

/// Adds the outcomes listed in `text` (one mutant per line, `path:line:col: description`).
fn add(tallies: &mut BTreeMap<String, Tally>, text: &str, kind: Kind) {
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let path = line.split(':').next().unwrap_or_default();
        let crate_name = path.split('/').skip_while(|p| *p != "crates" && *p != "apps").nth(1).unwrap_or("other").to_string();
        let tally = tallies.entry(crate_name).or_default();
        match kind {
            Kind::Caught => tally.caught += 1,
            Kind::Missed => {
                tally.missed += 1;
                tally.missed_names.push(line.to_string());
            }
            Kind::Timeout => tally.timeout += 1,
            Kind::Unviable => tally.unviable += 1,
        }
    }
}

fn render(baseline: &BaselineFile) -> String {
    let quoted = |text: &str| toml::Value::String(text.to_string()).to_string();
    let mut out = String::from(
        "# The mutants no test notices, by name (`cargo xtask mutants`, docs/src/design/guardrails.md): a mutant\n\
         # is named by its file, cargo-mutants' description and the text of the line it changes, so an entry\n\
         # stops counting as soon as its line changes.\n\
         \n\
         # Mutants no test notices yet, which a test could: the to-do list of better tests. The weekly\n\
         # mutants.yml run fails for any other missed mutant. `cargo xtask mutants --record …` takes off the\n\
         # ones a test now notices and never adds one: add one only by hand, in a pull request that says why.\n",
    );
    for k in &baseline.missed {
        let _ = write!(out, "\n[[missed]]\nfile = {}\nmutant = {}\nline = {}\n", quoted(&k.file), quoted(&k.mutant), quoted(&k.line));
    }
    if !baseline.equivalent.is_empty() {
        out.push_str(
            "\n# Mutants that change nothing a test could observe. A pull request may leave these in the lines it\n\
             # changes (`cargo xtask mutants --changed`); any other mutant there that no test notices fails it.\n",
        );
    }
    for e in &baseline.equivalent {
        let _ = write!(
            out,
            "\n[[equivalent]]\nfile = {}\nmutant = {}\nline = {}\nwhy = {}\n",
            quoted(&e.file),
            quoted(&e.mutant),
            quoted(&e.line),
            quoted(&e.why)
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_unnoticed_mutant_is_named_in_one_text() {
        assert_eq!(every_unnoticed(&[]), None);
        let names = ["crates/a/src/x.rs:1:2: replace + with -", "crates/a/src/x.rs:3:4: delete !"];
        let text = every_unnoticed(&names).unwrap();
        assert_eq!(
            text,
            "2 mutants in the changed lines that no test notices, every one of them\ncrates/a/src/x.rs:1:2: replace + with -\ncrates/a/src/x.rs:3:4: delete !"
        );
        // The annotation is one notice, not placed on a file, with a line of the text for each name.
        let notice = util::annotation("notice", "mutants no test notices", &text);
        assert!(notice.starts_with("::notice title=mutants no test notices::2 mutants"), "{notice}");
        assert_eq!(notice.matches("%0A").count(), 2);
        // More names than a message holds are counted, and the text stays within GitHub's size.
        let long = "crates/a/src/x.rs:1:2: ".to_string() + &"x".repeat(1000);
        let many: Vec<&str> = std::iter::repeat_n(long.as_str(), 100).collect();
        let text = every_unnoticed(&many).unwrap();
        assert!(text.len() < 64 << 10 && text.ends_with(" more, in the job's summary"), "{}", text.len());
        let named = text.matches("crates/a/src/x.rs").count();
        assert!(text.ends_with(&format!("and {} more, in the job's summary", 100 - named)) && (55..=60).contains(&named), "{named}");
    }

    #[test]
    fn outcomes_add_up_per_crate() {
        let mut tallies = BTreeMap::new();
        add(&mut tallies, "crates/stitchcraft-core/src/budget.rs:98:9: replace Meter::stitches_left -> u32 with 0\n", Kind::Missed);
        add(&mut tallies, "crates/stitchcraft-core/src/a.rs:1:1: x\napps/stitchcraft-cli/src/main.rs:2:2: y\n\n", Kind::Caught);
        add(&mut tallies, "crates/stitchcraft-plan/src/plan.rs:3:3: z\n", Kind::Timeout);
        assert_eq!(tallies["stitchcraft-core"].missed, 1);
        assert_eq!(tallies["stitchcraft-core"].caught, 1);
        assert_eq!(tallies["stitchcraft-cli"].caught, 1);
        assert_eq!(tallies["stitchcraft-plan"].timeout, 1);
        assert_eq!(
            tallies["stitchcraft-core"].missed_names,
            ["crates/stitchcraft-core/src/budget.rs:98:9: replace Meter::stitches_left -> u32 with 0"]
        );
    }

    fn equivalent() -> Equivalent {
        Equivalent {
            file: "crates/stitchcraft-svg/src/path.rs".to_string(),
            mutant: "replace < with <= in arc".to_string(),
            line: "if large_arc && turn < FRAC_PI_2 {".to_string(),
            why: "a \"quoted\" reason".to_string(),
        }
    }

    #[test]
    fn the_parts_of_a_run_add_up() {
        let base = std::env::temp_dir().join(format!("stitchcraft-mutants-{}", std::process::id()));
        let (one, two, none) = (base.join("one"), base.join("two"), base.join("none"));
        for (dir, caught) in [(&one, "a.rs:1:1: x\n"), (&two, "b.rs:2:2: y\n")] {
            std::fs::create_dir_all(dir.join("mutants.out")).unwrap();
            std::fs::write(dir.join("mutants.out").join("caught.txt"), caught).unwrap();
        }
        std::fs::write(two.join("mutants.out").join("missed.txt"), "c.rs:3:3: z\n").unwrap();
        let found = parts(&[one.as_path(), two.as_path(), none.as_path()]).unwrap();
        assert_eq!(found["caught.txt"].lines().filter(|l| !l.is_empty()).collect::<Vec<_>>(), ["a.rs:1:1: x", "b.rs:2:2: y"]);
        assert_eq!(found["missed.txt"].trim(), "c.rs:3:3: z");
        assert_eq!(found["timeout.txt"].trim(), "", "a list no part wrote is empty");
        assert!(parts(&[none.as_path()]).is_none(), "no part found a mutant");
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// A part of a run as cargo-mutants leaves it when its unmutated tree fails its tests: the 4 lists,
    /// created empty with the output folder, and the baseline's outcome.
    fn part_with_failed_baseline(dir: &Path) {
        std::fs::create_dir_all(dir.join("mutants.out")).unwrap();
        for (file, _) in OUTCOMES {
            std::fs::write(dir.join("mutants.out").join(file), "").unwrap();
        }
        std::fs::write(dir.join("mutants.out").join("outcomes.json"), r#"{"outcomes": [{"scenario": "Baseline", "summary": "Failure"}]}"#).unwrap();
    }

    #[test]
    fn a_week_in_which_no_mutant_was_tested_fails() {
        let base = std::env::temp_dir().join(format!("stitchcraft-mutants-none-{}", std::process::id()));
        let dirs: Vec<PathBuf> = (1..=4).map(|n| base.join(format!("part-{n}"))).collect();
        for dir in &dirs {
            part_with_failed_baseline(dir);
        }
        assert!(run(false, false, &dirs).is_err(), "no mutant was tried, yet the run matched conformance/mutation.toml");
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn a_part_whose_unmutated_tree_did_not_pass_or_that_never_finished_measured_nothing() {
        let base = std::env::temp_dir().join(format!("stitchcraft-mutants-baseline-{}", std::process::id()));
        part_with_failed_baseline(&base);
        let out = base.join("mutants.out");
        assert!(unmeasured(&out).is_some_and(|why| why.ends_with("ended in `Failure`, so this part tried no mutant")));
        let write = |text: &str| std::fs::write(out.join("outcomes.json"), text).unwrap();
        write(r#"{"outcomes": [{"scenario": "Baseline", "summary": "Timeout"}]}"#);
        assert!(unmeasured(&out).is_some_and(|why| why.contains("`Timeout`")));
        write(r#"{"outcomes": [{"scenario": "Baseline"}]}"#);
        assert!(unmeasured(&out).is_some_and(|why| why.contains("`no summary`")));
        write(r#"{"outcomes": [{"scenario": "Baseline", "summary": "Success"}, {"scenario": {"Mutant": {}}, "summary": "MissedMutant"}]}"#);
        assert_eq!(unmeasured(&out), None, "a passing baseline, and missed mutants are counted elsewhere");
        write(r#"{"outcomes": [{"scenario": "Baseline", "summary": "Success"}]}"#);
        assert!(unmeasured(&out).is_some_and(|why| why.ends_with("this part tried no mutant")), "a part that found no mutant measured nothing");
        write("[");
        assert!(unmeasured(&out).is_some_and(|why| why.ends_with("not the outcomes cargo-mutants writes")));
        std::fs::remove_file(out.join("outcomes.json")).unwrap();
        assert!(unmeasured(&out).is_some_and(|why| why.ends_with("cargo-mutants did not finish this part")));
        std::fs::remove_dir_all(&base).unwrap();
    }

    fn known() -> Known {
        Known {
            file: "crates/stitchcraft-core/src/exact.rs".to_string(),
            mutant: "replace > with >= in incircle".to_string(),
            line: "if det > 0.0 {".to_string(),
        }
    }

    #[test]
    fn the_baseline_renders_and_parses_back() {
        let text = render(&BaselineFile { missed: vec![known()], equivalent: Vec::new() });
        assert!(text.ends_with(
            "[[missed]]\nfile = \"crates/stitchcraft-core/src/exact.rs\"\nmutant = \"replace > with >= in incircle\"\nline = \"if det > 0.0 {\"\n"
        ));
        assert_eq!(toml::from_str::<BaselineFile>(&text).unwrap().missed, [known()]);
        // Equivalents survive a `--record`.
        let text = render(&BaselineFile { missed: vec![known()], equivalent: vec![equivalent()] });
        let back = toml::from_str::<BaselineFile>(&text).unwrap();
        assert_eq!((back.missed, back.equivalent), (vec![known()], vec![equivalent()]));
    }

    #[test]
    fn a_missed_mutant_passes_the_weekly_run_only_when_listed_by_name() {
        let baseline = BaselineFile { missed: vec![known()], equivalent: vec![equivalent()] };
        let judged = |name: &str, line: &str| judge(name, line, &baseline);
        assert_eq!(judged("crates/stitchcraft-core/src/exact.rs:120:29: replace > with >= in incircle", "    if det > 0.0 {"), Some(Judged::Known));
        assert_eq!(
            judged("crates/stitchcraft-svg/src/path.rs:208:26: replace < with <= in arc", "if large_arc && turn < FRAC_PI_2 {"),
            Some(Judged::Equivalent)
        );
        assert_eq!(
            judged("crates/stitchcraft-core/src/exact.rs:120:29: replace > with >= in incircle", "if det >= 0.0 {"),
            Some(Judged::Unlisted),
            "a changed line is a new mutant"
        );
        assert_eq!(judged("crates/stitchcraft-core/src/exact.rs:120:29: replace > with == in incircle", "if det > 0.0 {"), Some(Judged::Unlisted));
        assert_eq!(judged("crates/stitchcraft-core/src/other.rs:120:29: replace > with >= in incircle", "if det > 0.0 {"), Some(Judged::Unlisted));
        assert_eq!(judged("not a mutant", ""), None);
    }

    #[test]
    fn the_notice_splits_each_crates_missed_mutants_by_how_they_were_judged() {
        assert_eq!(
            missed_split("stitchcraft-engine", 17, 13, 0, 4),
            "stitchcraft-engine 17 missed: 13 listed equivalents, 0 listed missed, 4 not listed"
        );
    }

    #[test]
    fn record_takes_off_only_the_known_mutants_a_test_now_notices() {
        let other = Known { mutant: "replace * with + in side".to_string(), ..known() };
        let caught = "crates/stitchcraft-core/src/exact.rs:120:29: replace > with >= in incircle\n\
                      crates/stitchcraft-core/src/exact.rs:120:29: replace > with >= in incircle\n\
                      crates/stitchcraft-core/src/exact.rs:49:29: replace * with + in side\n";
        let line_of = |m: &Missed<'_>| if m.line == 120 { "if det > 0.0 {".to_string() } else { "a changed line".to_string() };
        assert_eq!(now_noticed(caught, &[known(), other.clone()], line_of), [known()], "once, and not where the line changed");
        assert_eq!(now_noticed("", &[known(), other], line_of), Vec::<Known>::new());
    }

    #[test]
    fn the_recorded_file_is_in_the_form_record_writes() {
        // Git on Windows checks text files out with CRLF line endings; `--record` writes LF.
        let text = util::read(&util::root().join(BASELINE)).unwrap().replace("\r\n", "\n");
        let baseline: BaselineFile = toml::from_str(&text).unwrap();
        assert_eq!(render(&baseline), text, "{BASELINE} is written by `cargo xtask mutants --record`: keep its form");
    }

    #[test]
    fn a_missed_mutant_is_an_equivalent_only_where_its_line_still_says_the_same() {
        let missed = Missed::parse("crates/stitchcraft-svg/src/path.rs:208:26: replace < with <= in arc").unwrap();
        assert_eq!((missed.file, missed.line, missed.mutant), ("crates/stitchcraft-svg/src/path.rs", 208, "replace < with <= in arc"));
        let listed = [equivalent()];
        assert!(missed.find("    if large_arc && turn < FRAC_PI_2 {", &listed).is_some(), "indentation does not matter");
        assert!(missed.find("    if large_arc && turn < PI {", &listed).is_none(), "a changed line is a new mutant");
        let elsewhere = Missed::parse("crates/stitchcraft-svg/src/path.rs:9:1: replace < with <= in rect").unwrap();
        assert!(elsewhere.find("if large_arc && turn < FRAC_PI_2 {", &listed).is_none());
        // Descriptions may hold colons of their own.
        let method = Missed::parse("crates/a/src/b.rs:3:9: replace Reader<'b>::charge -> Result<(), D> with Ok(())").unwrap();
        assert_eq!((method.line, method.mutant), (3, "replace Reader<'b>::charge -> Result<(), D> with Ok(())"));
        assert_eq!(Missed::parse("not a mutant"), None);
    }
}
