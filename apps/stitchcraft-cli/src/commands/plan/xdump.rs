//! EXPERIMENT (x/letter-joins, never merged): `SC_X_DUMP_PLAN=FILE` writes a planned design's stitches to FILE
//! as JSON, so that the thread at the thickest spots can be split by its cause outside the engine: each sewn
//! stitch with its element and role, each digitized element's stitch type and whether it is a glyph, and the
//! engine's own thickest spot and the layers there, to check the split against.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use stitchcraft_core::Budget;
use stitchcraft_engine::design::Design;
use stitchcraft_engine::generate::stitch_type_of;
use stitchcraft_plan::StitchPlan;
use stitchcraft_plan::thickness::{Limits, Thickness};

/// Writes the dump of `plan`, planned from `design`, when `SC_X_DUMP_PLAN` names a file; a fault is printed.
pub(super) fn dump(design: &Design, plan: &StitchPlan) {
    let Some(file) = std::env::var_os("SC_X_DUMP_PLAN") else { return };
    let (elements, _) = stitchcraft_engine::auto::digitized(design, &Budget::DEFAULT);
    let mut kinds: BTreeMap<String, Value> = BTreeMap::new();
    for element in elements.iter() {
        let stitch = stitch_type_of(element, &design.settings).map(|kind| format!("{kind:?}"));
        // x/small-text: a piece sewn as rows (`x_small::rows_piece`'s settings) and its thread.
        let p = |key: &str| element.params.get(key);
        let rows = p("fill_method") == Some("tatami_fill")
            && p("fill_underlay") == Some("false")
            && p("pull_compensation_mm") == Some("0.2")
            && p("expand_mm") == Some("0");
        kinds.insert(
            element.id.to_string(),
            json!({ "stitch": stitch, "glyph": element.lettered.is_some(), "rows": rows, "thread": element.thread.color.to_string() }),
        );
    }
    let ids: Vec<String> = plan.elements.iter().map(|id| id.to_string()).collect();
    let sewn: Vec<Value> = plan
        .sewn_stitches()
        .iter()
        .map(|s| {
            let element = plan.blocks.get(s.block).and_then(|b| b.stitches.get(s.index)).and_then(|st| st.origin.element).map(|e| e.index());
            json!([s.block, element, format!("{:?}", s.role), format!("{:?}", s.from_role), s.from.x(), s.from.y(), s.to.x(), s.to.y()])
        })
        .collect();
    let mut meter = Budget::DEFAULT.meter();
    let engine = match Thickness::of(plan, &mut meter) {
        Ok(Some(measured)) => match measured.report(plan, &Limits::DEFAULT, &mut meter) {
            Ok(report) => json!({
                "fills": report.fills.value,
                "at": [report.fills.at.x(), report.fills.at.y()],
                "points": report.points.value,
                "stack": report.stack.iter().map(|l| json!([l.block, l.element.map(|e| e.index()), l.top, l.under])).collect::<Vec<_>>(),
            }),
            Err(_) => Value::Null,
        },
        _ => Value::Null,
    };
    let origin = plan.stitches().next().map(|stitch| [stitch.at.x(), stitch.at.y()]);
    let out = json!({ "elements": ids, "kinds": kinds, "sewn": sewn, "engine": engine, "origin": origin });
    if let Err(fault) = std::fs::write(&file, out.to_string()) {
        eprintln!("SC_X_DUMP_PLAN: {fault}");
    }
}
