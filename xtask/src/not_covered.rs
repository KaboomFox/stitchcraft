//! The page of what no case checks, and of what each requirement area assumes
//! (`docs/src/design/not-covered.md`), written from `conformance/not-covered.toml` and the registries.
//!
//! A green run says only that every case passed. The owner reads this page before trusting one, so it
//! must not drift: the counts come from the requirements, the coverage floors, the shots and
//! `conformance/reach.toml` when the page is written, and `cargo xtask docs --check` fails when a
//! requirement area has no entry, when an entry is in no requirement, when an area has no assumption,
//! and when a requirement or a page cites an assumption that doesn't exist. Assumptions are numbered per
//! area (`A-PLAN-1`) so that a requirement can cite them with `assumes`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::conformance::{Requirement, load_requirements};
use crate::util::{self, Findings};

/// The hand-written source.
pub const DATA: &str = "conformance/not-covered.toml";
/// The page it becomes.
pub const PAGE: &str = "docs/src/design/not-covered.md";
const COVERAGE: &str = "conformance/coverage.toml";
const REACH: &str = "conformance/reach.toml";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Data {
    intro: String,
    #[serde(default)]
    gap: Vec<Gap>,
    #[serde(default)]
    area: Vec<Area>,
    picture: Picture,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Gap {
    title: String,
    text: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Area {
    id: String,
    assumptions: Vec<Assumption>,
    #[serde(default)]
    not_covered: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Assumption {
    id: String,
    text: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Picture {
    shot: String,
    caption: String,
}

/// What the page counts besides the requirements: each crate's coverage floor, the excuses of
/// `conformance/reach.toml`, and the photos of sew-outs among the shots.
#[derive(Debug, Default)]
pub struct Counts {
    floors: BTreeMap<String, u64>,
    unreachable: usize,
    excused_cases: usize,
    photos: usize,
    /// The picture's alt text, when its shot is declared.
    alt: Option<String>,
}

pub fn parse(text: &str) -> Result<Data, String> {
    toml::from_str(text).map_err(|e| format!("{DATA}: {e}"))
}

/// A requirement's area as the page groups it: the part before any `/`.
fn top(area: &str) -> &str {
    area.split('/').next().unwrap_or(area)
}

/// The id an area's assumptions start with: `A-PLAN-`.
fn prefix(area: &str) -> String {
    format!("A-{}-", area.to_ascii_uppercase())
}

/// Every `A-<AREA>-<n>` id in `text`.
pub fn cited(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes = text.as_bytes();
    let mut start = 0;
    while let Some(at) = text.get(start..).and_then(|rest| rest.find("A-")).map(|i| i + start) {
        start = at + 2;
        let before = at.checked_sub(1).and_then(|i| bytes.get(i)).copied();
        if before.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
            continue;
        }
        let rest = text.get(at + 2..).unwrap_or("");
        let area: String = rest.chars().take_while(char::is_ascii_uppercase).collect();
        let tail = rest.get(area.len()..).unwrap_or("");
        let Some(number) = tail.strip_prefix('-') else { continue };
        let digits: String = number.chars().take_while(char::is_ascii_digit).collect();
        if area.is_empty()
            || digits.is_empty()
            || number.get(digits.len()..).is_some_and(|after| after.starts_with(|c: char| c.is_ascii_alphanumeric()))
        {
            continue;
        }
        found.push(format!("A-{area}-{digits}"));
    }
    found
}

/// The ids of every assumption `data` lists.
fn ids(data: &Data) -> BTreeSet<&str> {
    data.area.iter().flat_map(|a| a.assumptions.iter().map(|x| x.id.as_str())).collect()
}

/// The `A-…` ids the docs' `pages` cite that `data` doesn't list.
pub fn unlisted(data: &Data, pages: &[(PathBuf, String)]) -> Vec<String> {
    let ids = ids(data);
    let mut problems = Vec::new();
    for (path, text) in pages {
        for id in cited(text).into_iter().filter(|id| !ids.contains(id.as_str())) {
            problems.push(format!("{} cites `{id}`, which {DATA} doesn't list", util::rel(path)));
        }
    }
    problems
}

/// What is wrong with `data` against `requirements`.
pub fn check(data: &Data, requirements: &[Requirement]) -> Vec<String> {
    let mut problems = Vec::new();
    let used: BTreeSet<&str> = requirements.iter().map(|r| top(&r.area)).collect();
    let listed: BTreeSet<&str> = data.area.iter().map(|a| a.id.as_str()).collect();
    for area in used.difference(&listed) {
        problems.push(format!("requirement area `{area}` has no [[area]] entry"));
    }
    for area in listed.difference(&used) {
        problems.push(format!("[[area]] `{area}` is the area of no requirement"));
    }
    let mut ids = BTreeSet::new();
    for area in &data.area {
        if area.assumptions.is_empty() {
            problems.push(format!("[[area]] `{}` lists no assumption", area.id));
        }
        for assumption in &area.assumptions {
            let number = assumption.id.strip_prefix(&prefix(&area.id));
            if !number.is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) {
                problems.push(format!("assumption `{}` of area `{}` is not {}<n>", assumption.id, area.id, prefix(&area.id)));
            }
            if !ids.insert(assumption.id.as_str()) {
                problems.push(format!("assumption `{}` is listed twice", assumption.id));
            }
        }
    }
    for requirement in requirements {
        for id in requirement.assumes.iter().filter(|id| !ids.contains(id.as_str())) {
            problems.push(format!("{} assumes `{id}`, which {DATA} doesn't list", requirement.id));
        }
    }
    problems
}

/// The page.
pub fn render(data: &Data, requirements: &[Requirement], counts: &Counts) -> String {
    let mut out = format!(
        "<!-- Generated by `cargo xtask docs` from `{DATA}`, the requirements and the registries. Edit the sources, not this page. -->\n\n# What is not covered\n\n{}\n\n## What no case checks\n\n",
        data.intro.trim()
    );
    for (n, gap) in data.gap.iter().enumerate() {
        let _ = writeln!(out, "{}. **{}.** {}", n + 1, gap.title, gap.text.trim());
    }
    let physical = requirements.iter().filter(|r| r.level == "L4" && r.status != "retired").count();
    let physical_active = requirements.iter().filter(|r| r.level == "L4" && r.status == "active").count();
    let below: Vec<String> = counts.floors.iter().filter(|(_, floor)| **floor < 100).map(|(name, floor)| format!("`{name}` {floor} %")).collect();
    let _ = write!(
        out,
        "\nCounted when this page was written: {physical} requirement(s) of level L4, checked by a sew-out, of which {physical_active} active. \
         The docs show {} photo(s) of a sew-out. Line coverage may stay below 100 % in {} crate(s): {}. \
         `{REACH}` excuses {} code(s) or rule(s) that no input can run and {} case(s) that don't run their own.\n",
        counts.photos,
        below.len(),
        if below.is_empty() { "none".to_string() } else { below.join(", ") },
        counts.unreachable,
        counts.excused_cases,
    );
    if let Some(alt) = &counts.alt {
        let _ = write!(out, "\n![{alt}](../images/generated/{}.png)\n\n*{}*\n", data.picture.shot, data.picture.caption.trim());
    }
    out.push_str("\n## Assumptions by area\n");
    for area in &data.area {
        let of: Vec<&Requirement> = requirements.iter().filter(|r| top(&r.area) == area.id && r.status != "retired").collect();
        let active = of.iter().filter(|r| r.status == "active").count();
        let nightly = of.iter().filter(|r| r.status == "active" && r.level == "L3").count();
        let planned = of.len() - active;
        let _ = write!(
            out,
            "\n### {}\n\n{active} active requirement(s), {nightly} of them checked only by the nightly comparison with Ink/Stitch (L3), and {planned} planned, without a case.\n\n",
            area.id
        );
        for assumption in &area.assumptions {
            let citing: Vec<&str> = of.iter().filter(|r| r.assumes.contains(&assumption.id)).map(|r| r.id.as_str()).collect();
            let _ = write!(out, "- **{}** {}", assumption.id, assumption.text.trim());
            if !citing.is_empty() {
                let _ = write!(out, " Cited by {}.", citing.join(", "));
            }
            out.push('\n');
        }
        for line in &area.not_covered {
            let _ = writeln!(out, "- Not covered: {}", line.trim());
        }
    }
    out
}

/// Reads the counts from the repository.
pub fn counts(root: &Path, shot: &str) -> Result<Counts, String> {
    let coverage: toml::Value = toml::from_str(&util::read(&root.join(COVERAGE))?).map_err(|e| format!("{COVERAGE}: {e}"))?;
    let floors = coverage
        .get("floor")
        .and_then(toml::Value::as_table)
        .map(|t| t.iter().filter_map(|(k, v)| v.as_integer().and_then(|v| u64::try_from(v).ok()).map(|v| (k.clone(), v))).collect())
        .unwrap_or_default();
    let reach: toml::Value = toml::from_str(&util::read(&root.join(REACH))?).map_err(|e| format!("{REACH}: {e}"))?;
    let len = |key: &str| reach.get(key).and_then(toml::Value::as_array).map_or(0, Vec::len);
    let shots = crate::shots::load(root)?;
    Ok(Counts {
        floors,
        unreachable: len("unreachable"),
        excused_cases: len("case"),
        photos: shots.iter().filter(|s| s.kind == "photo").count(),
        alt: shots.iter().find(|s| s.id == shot).map(|s| s.alt.clone()),
    })
}

/// The page, and what is wrong with its sources, for `cargo xtask docs`.
pub fn page(root: &Path) -> Result<(String, Vec<String>), String> {
    let data = parse(&util::read(&root.join(DATA))?)?;
    let requirements = load_requirements(root)?;
    let counts = counts(root, &data.picture.shot)?;
    let mut problems = check(&data, &requirements);
    if counts.alt.is_none() {
        problems.push(format!("[picture] shot `{}` is not declared in docs/shots.toml", data.picture.shot));
    }
    Ok((render(&data, &requirements, &counts), problems))
}

/// The `A-…` ids the docs' `pages` cite that the source doesn't list, for `cargo xtask docs --check`.
pub fn citations(root: &Path, pages: &[(PathBuf, String)]) -> Result<Vec<String>, String> {
    Ok(unlisted(&parse(&util::read(&root.join(DATA))?)?, pages))
}

/// Adds `page`'s problems to `findings`, each with the source's name.
pub fn report(problems: Vec<String>, findings: &mut Findings) {
    for problem in problems {
        findings.error(format!("{DATA}: {problem}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requirement(id: &str, area: &str, level: &str, status: &str, assumes: &[&str]) -> Requirement {
        Requirement {
            id: id.into(),
            area: area.into(),
            level: level.into(),
            statement: String::new(),
            milestone: String::new(),
            status: status.into(),
            rationale: None,
            assumes: assumes.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    const DATA_TEXT: &str = r#"
intro = "Intro."
[[gap]]
title = "Sewing"
text = "No case sews."
[[area]]
id = "plan"
assumptions = [{ id = "A-PLAN-1", text = "The hoop is right." }, { id = "A-PLAN-2", text = "Points land." }]
not_covered = ["Fabric."]
[picture]
shot = "s"
caption = "A caption."
"#;

    #[test]
    fn every_area_needs_an_entry_and_every_entry_an_area() {
        let data = parse(DATA_TEXT).unwrap();
        let ok = [requirement("REQ-PLAN-001", "plan/locks", "L0", "active", &["A-PLAN-1"])];
        assert_eq!(check(&data, &ok), Vec::<String>::new());
        let more = [requirement("REQ-PLAN-001", "plan", "L0", "active", &[]), requirement("REQ-FILL-001", "fill/tatami", "L2", "active", &[])];
        assert_eq!(check(&data, &more), ["requirement area `fill` has no [[area]] entry"]);
        let none = [requirement("REQ-FILL-001", "fill", "L2", "active", &[])];
        let problems = check(&data, &none);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[1].contains("`plan` is the area of no requirement"), "{problems:?}");
    }

    #[test]
    fn assumptions_are_numbered_by_area_once_and_cited_only_when_listed() {
        let data = parse(&DATA_TEXT.replace("A-PLAN-2", "A-FILL-2")).unwrap();
        let reqs = [requirement("REQ-PLAN-001", "plan", "L0", "active", &["A-PLAN-9"])];
        let pages = [(PathBuf::from("docs/src/x.md"), "See A-PLAN-1 and A-PLAN-7, not DATA-PLAN-3.".to_string())];
        let problems = check(&data, &reqs);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains("`A-FILL-2` of area `plan` is not A-PLAN-<n>"));
        assert!(problems[1].contains("REQ-PLAN-001 assumes `A-PLAN-9`"));
        assert_eq!(unlisted(&data, &pages), ["docs/src/x.md cites `A-PLAN-7`, which conformance/not-covered.toml doesn't list"]);
        let twice = parse(&DATA_TEXT.replace("A-PLAN-2", "A-PLAN-1")).unwrap();
        assert!(check(&twice, &reqs[..0]).iter().any(|p| p.contains("`A-PLAN-1` is listed twice")));
        let empty =
            parse(&DATA_TEXT.replace(r#"[{ id = "A-PLAN-1", text = "The hoop is right." }, { id = "A-PLAN-2", text = "Points land." }]"#, "[]"))
                .unwrap();
        assert!(check(&empty, &[requirement("REQ-PLAN-001", "plan", "L0", "active", &[])]).iter().any(|p| p.contains("lists no assumption")));
    }

    #[test]
    fn cited_ids_are_whole_words() {
        assert_eq!(cited("A-PLAN-1, (A-AUTO-12). A-B A-PLAN- A-PLAN-3x XA-PLAN-4 -A-PLAN-5 A-plan-6 _A-PLAN-8"), ["A-PLAN-1", "A-AUTO-12"]);
    }

    #[test]
    fn the_page_counts_from_the_registries() {
        let data = parse(DATA_TEXT).unwrap();
        let reqs = [
            requirement("REQ-PLAN-001", "plan", "L0", "active", &["A-PLAN-1"]),
            requirement("REQ-PLAN-002", "plan/locks", "L3", "active", &["A-PLAN-1"]),
            requirement("REQ-LCK-003", "plan/locks", "L4", "planned", &[]),
            requirement("REQ-PLAN-004", "plan", "L4", "retired", &["A-PLAN-2"]),
        ];
        let counts = Counts {
            floors: [("a".to_string(), 100), ("b".to_string(), 91)].into_iter().collect(),
            unreachable: 0,
            excused_cases: 2,
            photos: 0,
            alt: Some("Alt.".into()),
        };
        let page = render(&data, &reqs, &counts);
        assert!(page.starts_with("<!-- Generated by `cargo xtask docs`"));
        assert!(page.contains("1. **Sewing.** No case sews."), "{page}");
        assert!(page.contains("1 requirement(s) of level L4, checked by a sew-out, of which 0 active"), "{page}");
        assert!(page.contains("0 photo(s)"));
        assert!(page.contains("below 100 % in 1 crate(s): `b` 91 %."), "{page}");
        assert!(page.contains("excuses 0 code(s) or rule(s) that no input can run and 2 case(s)"));
        assert!(page.contains("![Alt.](../images/generated/s.png)\n\n*A caption.*"));
        assert!(
            page.contains(
                "### plan\n\n2 active requirement(s), 1 of them checked only by the nightly comparison with Ink/Stitch (L3), and 1 planned"
            ),
            "{page}"
        );
        assert!(
            page.contains(
                "- **A-PLAN-1** The hoop is right. Cited by REQ-PLAN-001, REQ-PLAN-002.\n- **A-PLAN-2** Points land.\n- Not covered: Fabric."
            ),
            "{page}"
        );
        let bare = render(&data, &reqs, &Counts { alt: None, ..Counts::default() });
        assert!(bare.contains("crate(s): none.") && !bare.contains("!["));
    }

    #[test]
    fn the_counts_are_read_from_the_repository() {
        let root = util::root();
        let counts = counts(&root, "glyphs-sewn").unwrap();
        assert_eq!(counts.floors.get("stitchcraft-engine"), Some(&100));
        let reach = util::read(&root.join(REACH)).unwrap();
        let tables = |name: &str| reach.lines().filter(|line| line.trim() == name).count();
        assert_eq!((counts.unreachable, counts.excused_cases), (tables("[[unreachable]]"), tables("[[case]]")));
        let shots = util::read(&root.join("docs/shots.toml")).unwrap();
        assert_eq!(counts.photos, shots.lines().filter(|line| line.trim() == "kind = \"photo\"").count());
        assert!(counts.alt.is_some_and(|alt| alt.starts_with("The same letters")));
        assert_eq!(super::counts(&root, "no-such-shot").unwrap().alt, None);
    }

    #[test]
    fn the_repository_page_is_consistent() {
        let root = util::root();
        let (_, problems) = page(&root).unwrap();
        assert_eq!(problems, Vec::<String>::new());
    }
}
