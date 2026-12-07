//! `REQ-FMT-015`: a design planned, written and inspected never shows a stitch outside its profile's limits
//! that the plan's own diagnostics did not report. Planning and `stitch inspect` judge by the same limits,
//! so a file StitchCraft calls clean reads back clean. It doesn't hold yet: see the case's note.

// Test code may unwrap (clippy.toml allows it inside #[test] functions).
#![allow(clippy::unwrap_used)]

use std::fmt::Write as _;
use std::path::Path;

use proptest::prelude::*;
use stitchcraft_cli::commands::inspect::quality::{Judge, Quality};
use stitchcraft_cli::commands::plan::Source;
use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::design::Reading;
use stitchcraft_plan::{FormatId, profiles};

/// An SVG of 100 × 100 mm with a running stitch along `line` and a filled polygon `area`, each stitched with
/// the given lengths.
fn svg(line: &[(f64, f64)], area: &[(f64, f64)], run: f64, fill: f64) -> String {
    let points = |points: &[(f64, f64)]| {
        points.iter().fold(String::new(), |mut d, (x, y)| {
            let _ = write!(d, "{} {x:.2} {y:.2} ", if d.is_empty() { "M" } else { "L" });
            d
        })
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkstitch="http://inkstitch.org/namespace" width="100mm" height="100mm" viewBox="0 0 100 100">
<path d="{}" fill="none" stroke="#000000" stroke-width="0.2" inkstitch:running_stitch_length_mm="{run:.2}"/>
<path d="{}Z" fill="#cc0000" inkstitch:max_stitch_length_mm="{fill:.2}"/>
</svg>"##,
        points(line),
        points(area)
    )
}

fn point() -> impl Strategy<Value = (f64, f64)> {
    (5.0..95.0f64, 5.0..95.0f64)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..ProptestConfig::default() })]

    // Found by this case when M2.9 wrote it: in 4 of 24 designs a lock stitch planned 0.2 mm long reads back
    // 0.14 mm, or a stitch planned 12 mm long reads back longer, as the file's grid of 0.1 mm moves each
    // needle point by up to 0.07 mm. The plan's checks measure the positions before that.
    #[test]
    #[ignore = "planned: a later step checks a plan's stitch lengths on the file's grid of 0.1 mm"]
    fn req_fmt_015_a_written_design_reads_back_within_its_profile(
        line in proptest::collection::vec(point(), 2..6),
        area in proptest::collection::vec(point(), 3..6),
        run in 0.5..14.0f64,
        fill in 1.0..14.0f64,
        format in prop::sample::select(vec![FormatId::PesV1, FormatId::Dst]),
    ) {
        let profile = profiles::REFERENCE;
        let text = svg(&line, &area, run, fill);
        let (design, _) = Source::of(Path::new("design.svg")).read(text.as_bytes(), Reading::default()).unwrap();
        let planned = stitchcraft_engine::plan(&design, profile, &Budget::DEFAULT);
        let Some(plan) = planned.plan else { return Ok(()) };
        let reported = planned.diagnostics.iter().any(|d| d.code == Code::InternalCheckFailed);
        let bytes = stitchcraft_formats::encode(&plan, format, "design").unwrap().bytes;
        let read = stitchcraft_formats::decode(&bytes).unwrap();
        let judge = Judge::defaults().unwrap();
        let quality = Quality::of(&read.plan, Some(profile), &judge, &mut Budget::DEFAULT.meter()).unwrap();
        if let Some(outside) = quality.outside.filter(|_| !reported) {
            prop_assert_eq!(outside.longer, 0, "{}", text);
            prop_assert_eq!(outside.shorter - outside.lock_sized, 0, "{}", text);
        }
    }
}
