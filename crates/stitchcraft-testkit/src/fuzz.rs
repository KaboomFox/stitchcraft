//! What must hold for *any* bytes given to a reader (REQ-FMT-006, REQ-SVG-002, REQ-VC-001): the bodies of
//! the fuzz targets in `fuzz/`.
//!
//! They live here rather than in the fuzz crate so that every pull request runs them on stable Rust and
//! all three operating systems (on the golden files, every shortening of them and random bytes), while
//! the nightly job feeds them inputs found by coverage-guided fuzzing (`cargo +nightly fuzz`, which
//! needs nightly Rust and libFuzzer). A body panics when a property breaks: that is how libFuzzer learns
//! about it. Memory and time limits are libFuzzer's (`-rss_limit_mb`, `-timeout`), set by the job.
//!
//! The properties:
//!
//! - **Readers never panic** and what they return respects their caps: at most
//!   [`MAX_RECORDS`] entries, every position within ±10 m.
//! - **StitchCraft reads back what it writes from anything it read.** A plan read from any file is
//!   written in every format without a panic, and reads back to a plan that makes the machine do the same
//!   thing: what the plan tells a machine in that format ([`format_events`]: PES asks for a cut before
//!   every jump, and DST machines cut the thread before long runs of jumps).
//! - **Previews never panic** on anything read, in either style; refusals such as a spent budget are
//!   fine.
//! - **The SVG reader never panics** and refuses only with its own codes: `SC-E0801` for a file that is
//!   not SVG, `SC-E0004` for a spent budget. What it reads is a valid design (`SC-E0009` would be a bug in
//!   the reader), and everything it says about the file is a warning or a note, but for `SC-E0819`: 2
//!   origins, or 2 stop positions in a design that stops, read and end planning (REQ-SVG-003, and
//!   REQ-VC-009 for the VectorCraft reader's `stitch:origin` names).
//! - **So does the VectorCraft reader**, with `SC-E0806` for a file that is not a VectorCraft document. The
//!   same bytes compressed read the same.
//! - **So do the glyph outlines** (`REQ-FONT-032`, with the feature `fonts`): a font is opened at its
//!   Regular, at a named instance and at axis values, and a line is set in it. A refusal is `SC-E1121` or
//!   `SC-E1122`, a spent budget is fine, and what a line says is `SC-W1107`, `SC-W1123` or `SC-W1124`.
//!   Every contour has a segment and every point is a finite number.

use std::io::Write;

use flate2::Compression;
use flate2::write::GzEncoder;
use stitchcraft_core::{Budget, Code, Diagnostic, Severity, units::MACHINE_LIMIT};
use stitchcraft_formats::decode::MAX_RECORDS;
use stitchcraft_formats::{decode, dst, encode, exp, jef, pes, vp3};
use stitchcraft_plan::{FormatId, StitchPlan, TrimSupport};
use stitchcraft_render::raster::MARGIN_MM;
use stitchcraft_render::{Scene, Settings, Style};

use crate::equivalence::{events, format_events};

/// The PES/PEC reader on `data`.
pub fn read_pes(data: &[u8]) {
    if let Ok(decoded) = pes::decode(data) {
        within_caps(&decoded.plan);
    }
}

/// The DST reader on `data`.
pub fn read_dst(data: &[u8]) {
    if let Ok(decoded) = dst::decode(data) {
        within_caps(&decoded.plan);
    }
}

/// The JEF reader on `data`.
pub fn read_jef(data: &[u8]) {
    if let Ok(decoded) = jef::decode(data) {
        within_caps(&decoded.plan);
    }
}

/// The EXP reader on `data`.
pub fn read_exp(data: &[u8]) {
    if let Ok(decoded) = exp::decode(data) {
        within_caps(&decoded.plan);
    }
}

/// The VP3 reader on `data`.
pub fn read_vp3(data: &[u8]) {
    if let Ok(decoded) = vp3::decode(data) {
        within_caps(&decoded.plan);
    }
}

/// Any file, end to end: read it, write it in every format, read the PES file back, preview it.
pub fn read_write_preview(data: &[u8]) {
    let Ok(decoded) = decode(data) else { return };
    within_caps(&decoded.plan);
    for format in FormatId::ALL {
        let Ok(encoded) = encode(&decoded.plan, *format, &decoded.name) else { continue };
        let back = decode(&encoded.bytes).unwrap_or_else(|e| panic!("StitchCraft cannot read the {} file it wrote: {e}", format.name()));
        assert_eq!(events(&back.plan), format_events(&decoded.plan, *format), "the {} file makes the machine do something else", format.name());
    }
    // Both styles, at a scale that keeps the image near 96 pixels so each input stays fast: filling and
    // encoding cost one step per pixel, whatever the stitches. Refusing (budget spent) is fine.
    let mut meter = Budget { max_stitches: 100_000, max_work: 2_000_000 }.meter();
    // A machine that obeys the trim command marks every trim the file holds.
    let Ok(scene) = Scene::of(&decoded.plan, TrimSupport::Command, &mut meter) else { return };
    let Some((lo, hi)) = scene.bounds() else { return };
    let extent_mm = f64::from(hi.x.abs_diff(lo.x).max(hi.y.abs_diff(lo.y))) / 10.0 + 2.0 * f64::from(MARGIN_MM);
    #[allow(clippy::cast_possible_truncation)] // A ratio clamped to the scale range.
    let scale = (96.0 / extent_mm).clamp(f64::from(Settings::MIN_SCALE), 4.0) as f32;
    for style in Style::ALL {
        if let Some(settings) = Settings::new(*style, scale) {
            let _ = scene.render(settings, &mut meter);
        }
    }
}

/// The SVG reader on `data`, with a budget small enough to keep each input fast.
pub fn read_svg(data: &[u8]) {
    let budget = Budget { max_stitches: 100_000, max_work: 2_000_000 };
    match stitchcraft_svg::read(data, &budget) {
        Ok(svg) => {
            // What the reader says about a file it reads is a warning or a note, or the error that ends planning.
            for said in &svg.warnings {
                assert!(said_of_a_file_read(said), "{said}");
            }
            let limit = f64::from(MACHINE_LIMIT) / 10.0;
            for point in svg.design.elements().iter().flat_map(|e| e.shape.path().points()) {
                assert!(point.x().abs() <= limit && point.y().abs() <= limit, "a point beyond ±10 m: {point:?}");
            }
        }
        Err(refusal) => assert!(matches!(refusal.code, Code::SvgUnreadable | Code::BudgetExhausted), "{refusal}"),
    }
}

/// The VectorCraft reader on `data`, as it is and compressed.
pub fn read_vectorcraft(data: &[u8]) {
    let budget = Budget { max_stitches: 100_000, max_work: 2_000_000 };
    let plain = stitchcraft_vectorcraft::read(data, &budget);
    match &plain {
        Ok(read) => {
            for said in &read.warnings {
                assert!(said_of_a_file_read(said), "{said}");
            }
            let limit = f64::from(MACHINE_LIMIT) / 10.0;
            for point in read.design.elements().iter().flat_map(|e| e.shape.path().points()) {
                assert!(point.x().abs() <= limit && point.y().abs() <= limit, "a point beyond ±10 m: {point:?}");
            }
        }
        Err(refusal) => assert!(matches!(refusal.code, Code::VcUnreadable | Code::BudgetExhausted), "{refusal}"),
    }
    // The part of the file a bug-report bundle keeps reads as the file does.
    assert_eq!(stitchcraft_vectorcraft::read(stitchcraft_vectorcraft::read_part(data), &budget), plain, "its part reads otherwise");
    // Compressed, the same bytes say the same, unless the budget runs out unpacking them. Bytes that are
    // compressed already would be compressed twice, which no file is.
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    if !data.starts_with(&[0x1f, 0x8b])
        && encoder.write_all(data).is_ok()
        && let Ok(packed) = encoder.finish()
    {
        match (stitchcraft_vectorcraft::read(&packed, &budget), plain) {
            (Err(e), _) if e.code == Code::BudgetExhausted => {}
            (packed, plain) => assert_eq!(packed, plain, "compressed, the file reads otherwise"),
        }
    }
}

/// The line [`read_font`] sets: the built fonts' letters, a ligature, marks, a composite, digits the fonts
/// lack, and a word.
#[cfg(feature = "fonts")]
pub const FONT_LINE: &str = "LEVEL VALLEY, \u{c1}O\u{301} 0123 Fox";

/// The glyph outlines on `data`: each of its first 4 faces at 3 instances, and [`FONT_LINE`] set in each.
#[cfg(feature = "fonts")]
pub fn read_font(data: &[u8]) {
    use stitchcraft_outlines::{Failed, Font, Instance, Segment, faces};
    let budget = Budget { max_stitches: 1, max_work: 2_000_000 };
    let instances = [Instance::Regular, Instance::Named("Bold".to_string()), Instance::Axes(vec![("wght".to_string(), 700.0)])];
    for face in 0..faces(data).clamp(1, 4) {
        for instance in &instances {
            let mut meter = budget.meter();
            let font = match Font::open(data.to_vec(), face, instance, &mut meter) {
                Ok(font) => font,
                Err(Failed::Refused(d)) => {
                    assert!(matches!(d.code, Code::FontNotRead | Code::FontInstanceNotFound), "{d}");
                    continue;
                }
                Err(Failed::Exhausted(_)) => continue,
            };
            assert!(font.cap_height().is_none_or(f64::is_finite) && font.x_height().is_none_or(f64::is_finite));
            match font.line(FONT_LINE, &mut meter) {
                Ok(line) => {
                    for said in &line.said {
                        assert!(matches!(said.code, Code::CharacterNotInFont | Code::GlyphNotDrawn | Code::TextDirectionsMixed), "{said}");
                    }
                    for contour in line.glyphs.iter().filter_map(|g| g.outline.as_ref()).flat_map(|o| &o.contours) {
                        assert!(!contour.segments.is_empty());
                        let points = contour.segments.iter().flat_map(|s| match *s {
                            Segment::Line(a) => vec![a],
                            Segment::Quad(a, b) => vec![a, b],
                            Segment::Cubic(a, b, c) => vec![a, b, c],
                        });
                        for p in points.chain(std::iter::once(contour.start)) {
                            assert!(p.x.is_finite() && p.y.is_finite(), "{p:?}");
                        }
                    }
                }
                Err(Failed::Refused(d)) => assert_eq!(d.code, Code::FontNotRead, "{d}"),
                Err(Failed::Exhausted(_)) => {}
            }
        }
    }
}

/// The seeds of the font fuzz target: the fonts built in code, sound and damaged, by name.
#[cfg(feature = "fonts")]
pub fn font_seeds() -> Vec<(String, Vec<u8>)> {
    use crate::fonts;
    let sound = [("word", fonts::word()), ("variable", fonts::variable()), ("cff", fonts::cff()), ("collection", fonts::collection())];
    let sound = sound.into_iter().map(|(name, bytes)| (name.to_string(), bytes));
    sound.chain(fonts::hostile().into_iter().map(|(name, bytes)| (name.replace([' ', ','], "-"), bytes))).collect()
}

/// Whether a reader may say `said` of a file it reads: a warning or a note, or `SC-E0819`, the one error a
/// file that reads may have, which ends planning (2 origins, or 2 stop positions in a design that stops).
fn said_of_a_file_read(said: &Diagnostic) -> bool {
    said.severity() != Severity::Error || said.code == Code::OriginOrStopPositionTwice
}

/// A plan a reader returned respects the readers' caps.
fn within_caps(plan: &StitchPlan) {
    let entries = plan.stitches().count();
    assert!(entries <= MAX_RECORDS, "{entries} entries, more than the cap of {MAX_RECORDS}");
    let limit = f64::from(MACHINE_LIMIT) / 10.0;
    for s in plan.stitches() {
        assert!(s.at.x().abs() <= limit && s.at.y().abs() <= limit, "a position beyond ±10 m: {:?}", s.at);
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use stitchcraft_plan::{PlanBuilder, Provenance, Rgb, Role, Thread};

    use super::*;
    use crate::strategies;

    // The seed corpora are every file of their folders.
    #[allow(clippy::disallowed_methods)]
    fn golden_files() -> Vec<Vec<u8>> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/golden");
        let mut files = Vec::new();
        for dir in ["formats", "testsheets"] {
            let mut paths: Vec<_> = std::fs::read_dir(root.join(dir)).unwrap().map(|e| e.unwrap().path()).collect();
            paths.sort();
            files.extend(paths.iter().map(|p| std::fs::read(p).unwrap()));
        }
        assert!(files.len() >= 10, "the golden machine files are the seed corpus");
        files
    }

    /// The start of a JEF file of 1 colour: where its stitches start, and at byte 24 how many colours it has.
    const JEF_START: [u8; 28] = {
        let mut start = [0; 28];
        start[0] = 124;
        start[24] = 1;
        start
    };

    /// The seed corpus of the nightly fuzzing, and every shortening of it, pass every body.
    #[test]
    fn req_fmt_006_the_seed_corpus_and_its_shortenings_pass_every_fuzz_body() {
        for bytes in golden_files() {
            let step = (bytes.len() / 300).max(1);
            for len in (0..=bytes.len()).step_by(step) {
                let part = &bytes[..len];
                read_pes(part);
                read_dst(part);
                read_jef(part);
                read_exp(part);
                read_vp3(part);
                read_write_preview(part);
            }
            read_write_preview(&bytes);
        }
    }

    /// Designs farther from their start than a PES file's origin field reaches (REQ-FMT-011) pass every
    /// body: the PES writer refuses them. A DST file of a design 411 mm left of its start, as large frames
    /// sew them, and a golden PES file whose origin field's first byte is changed, so that it reads as a
    /// jump of −184.8 mm and the design reaches −204.8 mm.
    #[test]
    fn req_fmt_011_designs_far_from_their_start_pass_every_fuzz_body() {
        let p = |x: f64| stitchcraft_core::Point::new(x, 0.0).unwrap();
        let mut far = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
        far.jump(p(-411.4), Provenance::plan(Role::Travel));
        for x in [-411.4, -409.4, -407.4] {
            far.stitch(p(x), Provenance::plan(Role::Top));
        }
        let dst = encode(&far.finish(), FormatId::Dst, "far").unwrap().bytes;
        let mut changed = include_bytes!("../../../conformance/golden/formats/every-command.pes").to_vec();
        changed[22 + 528] = 0x98;
        for bytes in [dst, changed] {
            read_write_preview(&bytes);
        }
    }

    #[allow(clippy::disallowed_methods)]
    fn svg_fixtures() -> Vec<Vec<u8>> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/svg");
        let mut paths: Vec<_> = std::fs::read_dir(root).unwrap().map(|e| e.unwrap().path()).collect();
        paths.sort();
        let files: Vec<_> = paths.iter().map(|p| std::fs::read(p).unwrap()).collect();
        assert!(files.len() >= 4, "the SVG fixtures are the seed corpus of `read_svg`");
        files
    }

    /// The SVG seed corpus, and every shortening of it, pass the SVG fuzz body.
    #[test]
    fn req_svg_002_the_svg_seed_corpus_and_its_shortenings_pass_the_fuzz_body() {
        for bytes in svg_fixtures() {
            let step = (bytes.len() / 300).max(1);
            for len in (0..=bytes.len()).step_by(step) {
                read_svg(&bytes[..len]);
            }
            read_svg(&bytes);
        }
    }

    /// 2 origins, or 2 stop positions in a design that stops, end planning (`SC-E0819`). That is what the
    /// readers are meant to say, and no fault of theirs. The nightly fuzzer found it in the SVG reader on
    /// 2026-11-29 and 11-30, by copying a part of `inkstitch-objects.svg`: a second `origin` command.
    /// `inkstitch-two-origins.svg` keeps the case in the seed corpus. The VectorCraft reader says the same
    /// of 2 objects named `stitch:origin`.
    #[test]
    fn req_svg_002_two_origins_pass_the_svg_and_vectorcraft_fuzz_bodies() {
        let twice = |read: &[Diagnostic]| read.iter().any(|said| said.code == Code::OriginOrStopPositionTwice);
        let fixture = include_str!("../../../conformance/fixtures/svg/inkstitch-objects.svg");
        let origin = r##"<use id="use5" xlink:href="#inkstitch_origin" x="50" y="50"/>"##;
        let svg = fixture.replacen(origin, &format!("{origin}{}", origin.replace("use5", "use6")), 1);
        assert!(twice(&stitchcraft_svg::read(svg.as_bytes(), &Budget::DEFAULT).unwrap().warnings));
        read_svg(svg.as_bytes());
        let square = |id: u32| {
            format!(
                r#"{{"name": "stitch:origin", "id": {id}, "appearance": {{"items": [{{"kind": "fill", "paint": {{"type": "solid", "color": {{"model": "rgb", "r": 1, "g": 0, "b": 0}}}}}}]}},
                "kind": {{"type": "path", "path": {{"subpaths": [{{"closed": true, "anchors": [{{"p": [0, 0]}}, {{"p": [9, 0]}}, {{"p": [9, 9]}}]}}]}}}}}}"#
            )
        };
        let vectorcraft = format!(
            r#"{{"format": "vectorcraft", "version": 4, "document": {{"version": 1, "artboards": [], "next_id": 99,
            "layers": [{{"id": 1, "kind": {{"type": "layer", "color": {{"Preset": 0}}, "children": [{}, {}]}}}}]}}}}"#,
            square(2),
            square(3)
        );
        assert!(twice(&stitchcraft_vectorcraft::read(vectorcraft.as_bytes(), &Budget::DEFAULT).unwrap().warnings));
        read_vectorcraft(vectorcraft.as_bytes());
    }

    #[allow(clippy::disallowed_methods)]
    fn vectorcraft_fixtures() -> Vec<Vec<u8>> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/vectorcraft");
        let mut paths: Vec<_> = std::fs::read_dir(root).unwrap().map(|e| e.unwrap().path()).collect();
        paths.sort();
        let files: Vec<_> = paths.iter().map(|p| std::fs::read(p).unwrap()).collect();
        assert!(files.len() >= 4, "the VectorCraft fixtures are the seed corpus of `read_vectorcraft`");
        files
    }

    /// The VectorCraft seed corpus, and every shortening of it, pass the VectorCraft fuzz body.
    #[test]
    fn req_vc_001_the_vectorcraft_seed_corpus_and_its_shortenings_pass_the_fuzz_body() {
        for bytes in vectorcraft_fixtures() {
            let step = (bytes.len() / 200).max(1);
            for len in (0..=bytes.len()).step_by(step) {
                read_vectorcraft(&bytes[..len]);
            }
            read_vectorcraft(&bytes);
        }
    }

    /// Writes the font fuzz target's seeds into the folder `STITCHCRAFT_FONT_SEEDS` names, for the nightly
    /// fuzz job: no font file is committed, so its seeds are made here.
    #[cfg(feature = "fonts")]
    #[test]
    #[ignore = "the nightly fuzz job runs it to seed the read_font target"]
    #[allow(clippy::disallowed_methods)]
    fn write_font_seeds() {
        let dir = std::path::PathBuf::from(std::env::var("STITCHCRAFT_FONT_SEEDS").unwrap());
        std::fs::create_dir_all(&dir).unwrap();
        for (name, bytes) in font_seeds() {
            std::fs::write(dir.join(name), bytes).unwrap();
        }
    }

    proptest! {
        #![proptest_config(strategies::config(256))]

        /// The VectorCraft fixtures with random bytes overwritten, so the reader gets deep into real files.
        #[test]
        fn req_vc_001_damaged_vectorcraft_files_pass_the_fuzz_body(
            which in any::<prop::sample::Index>(),
            edits in proptest::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..16),
        ) {
            let fixtures = vectorcraft_fixtures();
            let mut data = which.get(&fixtures).clone();
            for (at, byte) in edits {
                let i = at.index(data.len());
                data[i] = byte;
            }
            read_vectorcraft(&data);
        }

        /// The SVG fixtures with random bytes overwritten, so the reader gets deep into real files.
        #[test]
        fn req_svg_002_damaged_svg_files_pass_the_fuzz_body(
            which in any::<prop::sample::Index>(),
            edits in proptest::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..16),
        ) {
            let fixtures = svg_fixtures();
            let mut data = which.get(&fixtures).clone();
            for (at, byte) in edits {
                let i = at.index(data.len());
                data[i] = byte;
            }
            read_svg(&data);
        }

        /// Random bytes behind each format's magic, or a JEF file's numbers of 1 colour, so the readers get past their first check.
        #[test]
        fn req_fmt_006_random_bytes_pass_every_fuzz_body(
            magic in prop_oneof![Just(&b"#PES0001"[..]), Just(&b"#PEC0001"[..]), Just(&b"LA:"[..]), Just(&JEF_START[..]), Just(&b"%vsm%\0"[..])],
            body in proptest::collection::vec(any::<u8>(), 0..2048),
        ) {
            let mut data = magic.to_vec();
            data.extend_from_slice(&body);
            read_pes(&data);
            read_dst(&data);
            read_jef(&data);
            read_exp(&data);
            read_vp3(&data);
            read_write_preview(&data);
        }
    }
}
