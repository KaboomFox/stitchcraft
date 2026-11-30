//! The design page's picture of a line's outlines, `docs/fixtures/outlined-word.svg`, drawn from what the
//! crate gives for the word font built in code. The case fails when the file isn't what the crate draws:
//! run it with `STITCHCRAFT_WRITE_FIXTURE=1` to write the file, then `cargo xtask shots` for the picture.
#![allow(clippy::unwrap_used)]

use std::fmt::Write;

use stitchcraft_core::Budget;
use stitchcraft_outlines::{Font, FontPoint, Instance, Segment};
use stitchcraft_testkit::fonts;

/// The line drawn: a ligature (LE), kerned pairs (VA, AV and LY), a mark placed on V, a composite (Á) and
/// quadratic curves (O).
const TEXT: &str = "LEVEL V\u{301}ALLEY ÁO";
/// Millimetres per font unit: capitals 12 mm tall.
const SCALE: f64 = 12.0 / 700.0;

fn n(v: f64) -> String {
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".to_string() } else { s.to_string() }
}

fn pt(p: FontPoint) -> String {
    format!("{} {}", n(f64::from(p.x)), n(f64::from(p.y)))
}

fn svg() -> String {
    let mut meter = Budget::DEFAULT.meter();
    let font = Font::open(fonts::word(), 0, &Instance::Regular, &mut meter).unwrap();
    let line = font.line(TEXT, &mut meter).unwrap();
    assert!(line.said.is_empty());
    let cap = font.cap_height().unwrap();
    let (left, baseline) = (5.0, 18.0);
    let width = left * 2.0 + line.advance as f64 * SCALE;
    let mut out = String::new();
    writeln!(out, r#"<svg xmlns="http://www.w3.org/2000/svg" width="{0}mm" height="24mm" viewBox="0 0 {0} 24">"#, n(width)).unwrap();
    writeln!(out, "  <!-- Written by crates/stitchcraft-outlines/tests/picture.rs: the line {TEXT:?} set by stitchcraft-outlines in the word font built in code (stitchcraft_testkit::fonts), each glyph's outline in font units. -->").unwrap();
    // White paper under it all, so that the picture keeps a margin round the accents and the lines.
    writeln!(out, r##"  <rect x="0" y="0" width="{}" height="24" fill="#ffffff"/>"##, n(width)).unwrap();
    for (y, colour) in [(baseline, "#8a8a8a"), (baseline - cap * SCALE, "#c4c4c4")] {
        writeln!(
            out,
            r#"  <rect x="{}" y="{}" width="{}" height="0.15" fill="{colour}"/>"#,
            n(left - 2.0),
            n(y - 0.075),
            n(width - 2.0 * left + 4.0)
        )
        .unwrap();
    }
    for glyph in &line.glyphs {
        let Some(outline) = &glyph.outline else { continue };
        if outline.contours.is_empty() {
            continue;
        }
        let mut d = String::new();
        for contour in &outline.contours {
            write!(d, "M{}", pt(contour.start)).unwrap();
            for segment in &contour.segments {
                match *segment {
                    Segment::Line(a) => write!(d, " L{}", pt(a)),
                    Segment::Quad(a, b) => write!(d, " Q{} {}", pt(a), pt(b)),
                    Segment::Cubic(a, b, c) => write!(d, " C{} {} {}", pt(a), pt(b), pt(c)),
                }
                .unwrap();
            }
            d.push_str(" Z ");
        }
        let (x, y) = (left + f64::from(glyph.x) * SCALE, baseline - f64::from(glyph.y) * SCALE);
        let colour = if glyph.advance == 0 { "#c0392b" } else { "#2f5f9e" };
        writeln!(out, r#"  <path transform="translate({} {}) scale({SCALE:.6} -{SCALE:.6})" fill="{colour}" d="{}"/>"#, n(x), n(y), d.trim_end())
            .unwrap();
    }
    out.push_str("</svg>\n");
    out
}

#[test]
// The case reads and writes the docs' fixture, which only a test of the library does.
#[allow(clippy::disallowed_methods)]
fn the_design_pages_picture_is_what_the_crate_draws() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/fixtures/outlined-word.svg");
    let drawn = svg();
    if std::env::var_os("STITCHCRAFT_WRITE_FIXTURE").is_some() {
        std::fs::write(&path, &drawn).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n"), drawn, "run with STITCHCRAFT_WRITE_FIXTURE=1");
}
