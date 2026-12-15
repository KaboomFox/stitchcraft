//! The pictures of text set in a font file, drawn from fonts built in code, set by `lettering::glyphs` and
//! planned, their stitches drawn as the needle goes: `docs/fixtures/glyphs-cut.svg`, the letters font (M15.3,
//! `REQ-FONT-041`), and `docs/fixtures/glyphs-routed.svg`, the word font sewn as digitized above and routed
//! inside each glyph below (M15.8, `REQ-FONT-050`). A case fails when its file isn't what the crates draw: run
//! it with `STITCHCRAFT_WRITE_FIXTURE=1` to write the file, then `cargo xtask shots` for the pictures.
#![allow(clippy::unwrap_used)]

use std::fmt::Write;

use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::plan;
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_plan::StitchKind;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_svg::lettering::{Lettering, glyphs};
use stitchcraft_testkit::fonts;

/// The text: an s, whose cut at its corners would leave a piece that crowds, so it sews whole (M15.29), beside
/// letters that sew as columns.
const TEXT: &str = "sv7 iH";

/// The capitals' height, in millimetres.
const HEIGHT: f64 = 25.0;

fn n(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".to_string() } else { s.to_string() }
}

/// The stitches of `outcome`'s plan, each with its kind, moved down by `down` millimetres.
fn stitches(outcome: stitchcraft_engine::PlanOutcome, down: f64) -> Vec<(f64, f64, StitchKind)> {
    let plan = outcome.plan.unwrap();
    plan.blocks.iter().flat_map(|b| &b.stitches).map(|s| (s.at.x(), s.at.y() + down, s.kind)).collect()
}

/// `rows` of stitches as SVG: each stitch as a band as wide as a thread, in the thread's colour, and each jump
/// as a thin grey one, on a cream ground 2 mm larger than the stitches all round.
fn drawn(rows: &[Vec<(f64, f64, StitchKind)>]) -> String {
    let points = rows.iter().flatten();
    let (x0, y0) = points.clone().fold((f64::MAX, f64::MAX), |a, p| (a.0.min(p.0), a.1.min(p.1)));
    let (x1, y1) = points.fold((f64::MIN, f64::MIN), |a, p| (a.0.max(p.0), a.1.max(p.1)));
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
    for row in rows {
        let mut last: Option<((f64, f64), StitchKind)> = None;
        for &(x, y, kind) in row {
            if let Some((from, before)) = last {
                if kind == StitchKind::Normal && before == StitchKind::Normal {
                    thread.push_str(&band(from, (x, y), 0.12));
                } else {
                    jumps.push_str(&band(from, (x, y), 0.05));
                }
            }
            last = Some(((x, y), kind));
        }
    }
    let _ = writeln!(out, r##"<path d="{jumps}" fill="#9a9a9a"/>"##);
    let _ = writeln!(out, r##"<path d="{thread}" fill="#1a2a6c"/>"##);
    out.push_str("</svg>\n");
    out
}

/// The letters font's [`TEXT`] as SVG, and how many of its parts were cut and kept whole.
fn svg() -> (String, [usize; 2]) {
    let font = Font::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let set = glyphs::set(&font, "letters", TEXT, HEIGHT, &Lettering::default(), &Budget::DEFAULT).unwrap();
    // The glyphs' columns, as the rules of lettering choose them (`auto_narrow_rows` off, `REQ-AUTO-226`).
    let design = set.design.automatic_with(&[("auto_narrow_rows".to_string(), "false".to_string())]);
    let outcome = plan(&design, REFERENCE, &Budget::DEFAULT);
    let cut = outcome.diagnostics.iter().filter(|d| d.code == Code::GlyphPartCut).count();
    let whole =
        outcome.diagnostics.iter().filter(|d| d.code == Code::GlyphPieceNotColumn && d.message.contains("it sews as one satin column")).count();
    (drawn(&[stitches(outcome, 0.0)]), [cut, whole])
}

/// The text of the routing picture: 2 Hs of the letters font, whose columns digitizing joins by jumps at
/// [`ROUTED_HEIGHT`]. The word font's ELL was the text before M13.83: with its columns' ends chosen
/// (`REQ-AUTO-223`), no glyph of the word font jumps inside it.
const ROUTED: &str = "HH";

/// The capitals' height of the routing picture, in millimetres.
const ROUTED_HEIGHT: f64 = 6.0;

/// The letters font's [`ROUTED`] sewn as digitized, `auto_glyph_route` off, above the same routed inside each
/// glyph, as SVG, with the jumps of each row.
fn routed() -> (String, [usize; 2]) {
    let font = Font::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
    let set = glyphs::set(&font, "letters", ROUTED, ROUTED_HEIGHT, &Lettering::default(), &Budget::DEFAULT).unwrap();
    let row = |route: &str, down: f64| {
        let rules = [("auto_glyph_route".to_string(), route.to_string()), ("auto_narrow_rows".to_string(), "false".to_string())];
        let design = set.design.clone().automatic_with(&rules);
        stitches(plan(&design, REFERENCE, &Budget::DEFAULT), down)
    };
    let rows = [row("false", 0.0), row("true", ROUTED_HEIGHT * 1.5)];
    let jumps = rows.each_ref().map(|row| row.iter().filter(|s| s.2 == StitchKind::Jump).count());
    (drawn(&rows), jumps)
}

/// Checks `drawn` against the fixture `name`, or writes it there with `STITCHCRAFT_WRITE_FIXTURE`.
// The case reads and writes the docs' fixtures, which only a test of the library does.
#[allow(clippy::disallowed_methods)]
fn fixture(name: &str, drawn: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/fixtures").join(name);
    if std::env::var_os("STITCHCRAFT_WRITE_FIXTURE").is_some() {
        std::fs::write(&path, drawn).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n"), drawn, "run with STITCHCRAFT_WRITE_FIXTURE=1");
}

#[test]
fn req_font_041_the_pictures_are_what_the_crates_sew() {
    let (drawn, [cut, whole]) = svg();
    // The s's cut would leave a piece that crowds: it sews whole (main: cut at its corners, `cut >= 1`).
    assert_eq!((cut, whole), (0, 1));
    fixture("glyphs-cut.svg", &drawn);
}

#[test]
fn req_font_050_the_routing_picture_is_what_the_crates_sew() {
    let (drawn, [digitized, routed]) = routed();
    // Routed, the glyphs jump fewer times inside them.
    assert!(routed < digitized, "{routed} jumps routed, {digitized} digitized");
    fixture("glyphs-routed.svg", &drawn);
}
