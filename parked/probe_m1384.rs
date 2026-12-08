//! MEASURING ONLY (M13.84), never committed: does a change to one shape move the needle points the cap keeps of
//! the others, through the whole pipeline (centring included)? Run with M1384 = "" | origin | design.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing, missing_docs)]

use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_plan::{StitchKind, StitchPlan};
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_testkit::designs::{RED, automatic, fill, planned_with};

fn rect(id: &str, (x, y): (f64, f64), (w, h): (f64, f64), angle: &str) -> Element {
    let cap = std::env::var("PROBE_CAP").unwrap_or_else(|_| "3.25".into());
    automatic(fill(id, &[&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]], &RED, &[("angle", angle), ("auto_thick_cap_fills", cap.as_str())]))
}

/// The shapes: a mark at `mark`, 3 squares laid over each other, each turned.
fn shapes(mark: (f64, f64)) -> Vec<Element> {
    vec![
        rect("mark", mark, (3.1, 2.7), "10"),
        rect("a", (10.13, 4.37), (9.3, 8.1), "0"),
        rect("b", (12.71, 6.02), (8.4, 9.2), "60"),
        rect("c", (11.4, 5.5), (7.7, 7.9), "120"),
    ]
}

/// Each shape's kept needle points, relative to the first of them, by id.
fn kept(plan: &StitchPlan) -> Vec<(String, Vec<(i64, i64)>)> {
    plan.elements
        .iter()
        .enumerate()
        .map(|(at, id)| {
            let pts: Vec<_> = plan
                .stitches()
                .filter(|s| s.kind == StitchKind::Normal && s.origin.element.map(|e| e.index()) == Some(at))
                .map(|s| s.at)
                .collect();
            let first = pts.first().copied();
            let rel = pts.iter().map(|p| (((p.x() - first.unwrap().x()) * 1e6).round() as i64, ((p.y() - first.unwrap().y()) * 1e6).round() as i64)).collect();
            (id.as_str().to_string(), rel)
        })
        .collect()
}

fn run(name: &str, elements: Vec<Element>) -> (Vec<(String, Vec<(i64, i64)>)>, f64, String) {
    let outcome = planned_with(elements, DesignSettings::default());
    let plan = outcome.plan.unwrap();
    let most = Thickness::of(&plan, &mut Budget::DEFAULT.meter()).unwrap().unwrap().most(Measure::Fills).value;
    let note = outcome.diagnostics.iter().filter(|d| d.code == Code::AutoThinned).map(|d| d.message.clone()).collect::<Vec<_>>().join("");
    let _ = name;
    (kept(&plan), most, note)
}

#[test]
fn probe() {
    let base = run("base", shapes((1.0, 1.0)));
    eprintln!("base: thickest {:.3}; kept {:?}", base.1, base.0.iter().map(|(id, p)| format!("{id}:{}", p.len())).collect::<Vec<_>>());
    eprintln!("  note: {}", base.2);
    let cases: Vec<(&str, Vec<Element>)> = vec![
        ("mark moved 0.013 inside the box", shapes((1.013, 1.0 + 0.007)).into_iter().map(|e| e).collect()),
        ("mark moved 0.05 inside the box", shapes((1.05, 1.03))),
        ("mark moved 0.05 out, the box grows", shapes((0.95, 0.97))),
        ("mark moved 0.37 out", shapes((0.63, 0.81))),
    ];
    for (name, elements) in cases {
        let other = run(name, elements);
        let same: Vec<String> = ["a", "b", "c"]
            .iter()
            .map(|id| {
                let x = base.0.iter().find(|(i, _)| i == id).unwrap();
                let y = other.0.iter().find(|(i, _)| i == id).unwrap();
                format!("{id}:{}{}", y.1.len(), if x.1 == y.1 { "" } else { "*" })
            })
            .collect();
        eprintln!("{name}: thickest {:.3}; {}", other.1, same.join(" "));
    }
    let _ = Design::new(Vec::new(), DesignSettings::default());
}
