//! The pictures of text set in a font file, `docs/fixtures/glyphs-cut.svg`: the letters font built in code,
//! set by `lettering::glyphs` and planned, its stitches drawn as the needle goes (M15.3, `REQ-FONT-041`). The
//! case fails when the file isn't what the crates draw: run it with `STITCHCRAFT_WRITE_FIXTURE=1` to write
//! the file, then `cargo xtask shots` for the pictures.
#![allow(clippy::unwrap_used)]

use std::fmt::Write;

use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::plan;
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_plan::StitchKind;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_svg::lettering::{Lettering, glyphs};
use stitchcraft_testkit::fonts;

/// The text: an s, which is cut at its corners, beside letters that sew as columns.
const TEXT: &str = "sv7 iH";

/// The capitals' height, in millimetres.
const HEIGHT: f64 = 25.0;

fn n(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".to_string() } else { s.to_string() }
}

/// The stitches as SVG: each run of stitches between jumps as one polyline, in the thread's colour, and the
/// jumps as thin grey lines.
fn svg() -> (String, usize) {
    let font = Font::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let set = glyphs::set(&font, "letters", TEXT, HEIGHT, &Lettering::default(), &Budget::DEFAULT).unwrap();
    let outcome = plan(&set.design, REFERENCE, &Budget::DEFAULT);
    let cut = outcome.diagnostics.iter().filter(|d| d.code == Code::GlyphPartCut).count();
    let plan = outcome.plan.unwrap();
    let points: Vec<(f64, f64, StitchKind)> = plan.blocks.iter().flat_map(|b| &b.stitches).map(|s| (s.at.x(), s.at.y(), s.kind)).collect();
    let (x0, y0) = points.iter().fold((f64::MAX, f64::MAX), |a, p| (a.0.min(p.0), a.1.min(p.1)));
    let (x1, y1) = points.iter().fold((f64::MIN, f64::MIN), |a, p| (a.0.max(p.0), a.1.max(p.1)));
    let mut out = String::new();
    let _ = writeln!(
        out,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}mm" height="{h}mm" viewBox="{x} {y} {w} {h}"><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#f4efe6"/>"##,
        x = n(x0 - 2.0),
        y = n(y0 - 2.0),
        w = n(x1 - x0 + 4.0),
        h = n(y1 - y0 + 4.0)
    );
    // A picture shot draws areas: each stitch is a band as wide as a thread, and each jump a thinner one.
    let band = |(ax, ay): (f64, f64), (bx, by): (f64, f64), width: f64| -> String {
        let (dx, dy) = (bx - ax, by - ay);
        let length = (dx * dx + dy * dy).sqrt();
        if length == 0.0 {
            return String::new();
        }
        let (nx, ny) = (-(by - ay) / length * width / 2.0, (bx - ax) / length * width / 2.0);
        format!("M{} {}L{} {}L{} {}L{} {}Z", n(ax + nx), n(ay + ny), n(bx + nx), n(by + ny), n(bx - nx), n(by - ny), n(ax - nx), n(ay - ny))
    };
    let (mut thread, mut jumps) = (String::new(), String::new());
    let mut last: Option<((f64, f64), StitchKind)> = None;
    for (x, y, kind) in points {
        if let Some((from, before)) = last {
            if kind == StitchKind::Normal && before == StitchKind::Normal {
                thread.push_str(&band(from, (x, y), 0.12));
            } else {
                jumps.push_str(&band(from, (x, y), 0.05));
            }
        }
        last = Some(((x, y), kind));
    }
    let _ = writeln!(out, r##"<path d="{jumps}" fill="#9a9a9a"/>"##);
    let _ = writeln!(out, r##"<path d="{thread}" fill="#1a2a6c"/>"##);
    out.push_str("</svg>\n");
    (out, cut)
}

#[test]
// The case reads and writes the docs' fixture, which only a test of the library does.
#[allow(clippy::disallowed_methods)]
fn req_font_041_the_pictures_are_what_the_crates_sew() {
    let (drawn, cut) = svg();
    // The s is cut at its corners.
    assert!(cut >= 1);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/fixtures/glyphs-cut.svg");
    if std::env::var_os("STITCHCRAFT_WRITE_FIXTURE").is_some() {
        std::fs::write(&path, &drawn).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n"), drawn, "run with STITCHCRAFT_WRITE_FIXTURE=1");
}
