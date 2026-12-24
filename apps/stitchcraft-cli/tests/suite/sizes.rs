//! A drawing plans at every size, as small as a label and as large as the hoop holds (`REQ-CLI-035`).
//!
//! **Why.** Every size has a step that only it reaches: details under the least stitch when small, the budgets of work
//! when large. The pictures of the other cases have one size each. A photo's sizes are in `tests/picture.rs`, whose
//! harness stands in for VectorCraft. `cargo xtask prepush` runs both.
#![allow(clippy::unwrap_used, clippy::panic)]

use stitchcraft_cli::commands::plan::{Source, sew};
use stitchcraft_core::Severity;
use stitchcraft_engine::design::Reading;
use stitchcraft_plan::FormatId;
use stitchcraft_plan::profiles::REFERENCE;

/// `svg`, a square or a wider drawing whose width is `wide` mm, with its longer side `longer`.
fn sized(svg: &str, (wide, high): (f64, f64), longer: f64) -> String {
    let times = longer / wide.max(high);
    let own = format!("width=\"{wide}mm\" height=\"{high}mm\"");
    assert!(svg.contains(&own), "{own}");
    svg.replacen(&own, &format!("width=\"{}mm\" height=\"{}mm\"", wide * times, high * times), 1)
}

#[test]
fn req_cli_035_a_logo_a_patch_and_a_text_plan_at_every_size() {
    let logo = include_str!("../../../../docs/fixtures/emblem.svg");
    let patch = include_str!("../../../../docs/fixtures/traced-badge.svg");
    let text = include_str!("../../../../docs/fixtures/rows-letters.svg");
    for (name, svg, sides) in [("logo", logo, (60.0, 60.0)), ("patch", patch, (60.0, 60.0)), ("text", text, (38.0, 17.0))] {
        // The hoop is 130 mm wide.
        for longer in [25.0, 60.0, 129.0] {
            let reading = Reading { auto: true, marked_as_drawn: false, sort_colours: false };
            let sewn = sew(Source::Svg, sized(svg, sides, longer).as_bytes(), (reading, &[]), REFERENCE, FormatId::PesV1, name);
            let errors: Vec<_> = sewn.diagnostics.iter().filter(|said| said.severity() == Severity::Error).collect();
            assert!(sewn.plan.is_some() && errors.is_empty(), "{name} at {longer} mm: {errors:?}");
        }
    }
}
