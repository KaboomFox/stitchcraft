//! TS-15 as the docs and its cases draw it (M15.4, `REQ-FONT-043`): the sample of the word font built in code
//! (`stitchcraft_testkit::fonts::word`), as `stitch font sample` sews a font, on the reference machine.
//!
//! **Why here.** The test sheets are drawn by the engine, which sets no lettering, and no font ships in a
//! library for a test sheet: a font file never enters the repository (ADR-0020). At the machine, TS-15 is the
//! sample of each font MC-10 names, which `stitch font sample` writes from the font's own file
//! (`docs/src/plan/machine-testing.md`), and `stitch testsheet TS-15` says so. The docs show this sheet
//! instead: the shot `font-sample` draws it, and the case below writes it to PES and reads it back, as every
//! test sheet is.

use stitchcraft_core::{Budget, Severity};
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_plan::StitchPlan;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_svg::lettering::sample::{self, FontFile, GREATEST_HEIGHT, LEAST_HEIGHT, OnSheets, Sample};

/// The sheet's id.
pub const ID: &str = "TS-15";

/// The word font's sample at the default heights, for the reference machine.
pub fn drawn() -> Result<Sample, String> {
    let font = Font::open(stitchcraft_testkit::fonts::word(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter())
        .map_err(|_| "the word font built in code doesn't open".to_string())?;
    let height = |setting: &stitchcraft_svg::lettering::Setting| setting.default.parse::<f64>().map_err(|e| format!("{}: {e}", setting.name));
    let heights = [height(&LEAST_HEIGHT)?, height(&GREATEST_HEIGHT)?];
    sample::sample(&FontFile { font: &font, name: "word", heights }, &OnSheets::default(), REFERENCE, &Budget::DEFAULT)
        .map_err(|said| said.to_string())
}

/// Each sheet of [`drawn`] planned for the reference machine, as `stitch font sample` plans it: `Err` when
/// planning one says an error.
pub fn plans() -> Result<Vec<StitchPlan>, String> {
    drawn()?
        .sheets
        .iter()
        .map(|sheet| {
            let outcome = stitchcraft_engine::plan(&sheet.design, REFERENCE, &Budget::DEFAULT);
            if let Some(error) = outcome.diagnostics.iter().find(|said| said.severity() == Severity::Error) {
                return Err(format!("{ID}: {error}"));
            }
            outcome.plan.ok_or_else(|| format!("{ID} wasn't planned"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use stitchcraft_formats::{encode, read_back};
    use stitchcraft_plan::{FormatId, invariants};

    #[test]
    fn req_font_043_ts15_is_written_to_pes_and_read_back() {
        let plans = plans().unwrap();
        assert_eq!(plans.len(), 1);
        for plan in &plans {
            assert!(invariants::check(plan, REFERENCE).is_empty());
            let bounds = plan.bounds().unwrap();
            assert!(REFERENCE.hoop.holds(bounds.width(), bounds.height()));
            let encoded = encode(plan, FormatId::PesV1, ID).unwrap();
            let back = read_back(&encoded.bytes, plan).unwrap();
            assert_eq!(back.stats().stitches, plan.stats().stitches);
        }
        // The sheet shows the glyphs at both heights, the pangrams' words the font has, and its 3 pairs.
        let sample = drawn().unwrap();
        let parts: Vec<&str> = sample.sheets[0].rows.iter().map(|row| row.part.id()).collect();
        assert_eq!(parts.first(), Some(&"glyphs"));
        assert_eq!(parts.last(), Some(&"kerning"));
        assert_eq!(sample.pairs.len(), 3);
    }
}
