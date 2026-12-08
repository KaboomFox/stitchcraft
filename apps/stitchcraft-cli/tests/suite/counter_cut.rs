//! The machine files of the picture of a letter opened at its counter (M15.6, `docs/src/design/fonts.md` ›
//! Ends and serifs): an A built in code, capitals 16 mm tall, planned for the reference machine and written as
//! PES. `docs/fixtures/counter-cut.pes` sews it as a glyph, its part with a hole opened by cuts to the counter
//! into satin columns (`REQ-FONT-066`), and `docs/fixtures/counter-cut-shape.pes` sews the same outline as a
//! picture's shape, filled, as the glyph sewed before. The docs' shots read both as `stitch inspect` does. A
//! case fails when its file isn't what the crates sew: run it with `STITCHCRAFT_WRITE_FIXTURE=1` to write the
//! file, then `cargo xtask shots` for the pictures.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use stitchcraft_core::{Budget, ElementId, Point};
use stitchcraft_engine::design::{Design, DesignSettings, Element, FillRule, Frame, Hints, Lettered, Path, Segment, Shape, Subpath};
use stitchcraft_engine::plan;
use stitchcraft_formats::encode;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{FormatId, Rgb, Thread};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// The A's rings in its frame, y down from the baseline: its outline, legs 2 mm wide along the baseline, a flat
/// top 3 mm wide and a bar 1.4 mm thick whose foot lies 5.6 mm up, and its counter, whose apex lies 2 mm under
/// the top. It is the A of the case of `REQ-FONT-066`.
fn rings() -> [Vec<(f64, f64)>; 2] {
    let (h, w, s, top, apex) = (16.0, 14.0, 2.0, 3.0, 2.0);
    let c = w / 2.0;
    let left = |y: f64| s + (c - s) * (-y) / (h - apex);
    let right = |y: f64| w - left(y);
    let (foot, head) = (-5.6, -7.0);
    let outer = vec![(0.0, 0.0), (s, 0.0), (left(foot), foot), (right(foot), foot), (w - s, 0.0), (w, 0.0), (c + top / 2.0, -h), (c - top / 2.0, -h)];
    let hole = vec![(c, -h + apex), (right(head), head), (left(head), head)];
    [outer, hole]
}

/// The PES file of the A, sewn as a glyph of a text 16 mm tall, or as a picture's shape when `shape`.
fn sewn(shape: bool) -> Vec<u8> {
    let subpaths = rings()
        .iter()
        .map(|ring| Subpath {
            start: p(ring[0].0, ring[0].1),
            segments: ring[1..].iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(),
            closed: true,
        })
        .collect();
    let frame = Frame::new(p(5.0, 25.0), [1.0, 0.0], Arc::new(Path { subpaths })).unwrap().with_text(0, 16.0);
    let placed = |s: &Subpath| Subpath {
        start: frame.place(s.start),
        segments: s.segments.iter().map(|g| Segment::Line(frame.place(g.end()))).collect(),
        closed: true,
    };
    let path = Path { subpaths: frame.outline().subpaths.iter().map(placed).collect() };
    let element = Element {
        id: ElementId::new("A").unwrap(),
        name: Some("A".into()),
        shape: Shape::Fill { path, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(30, 40, 110)),
        params: Default::default(),
        automatic: true,
        lettered: if shape { None } else { Some(Lettered::Glyph(frame)) },
        hints: Hints::default(),
        clips: Vec::new(),
    };
    let design = Design::new(vec![element], DesignSettings::default()).unwrap();
    let plan = plan(&design, REFERENCE, &Budget::DEFAULT).plan.unwrap();
    encode(&plan, FormatId::PesV1, "counter").unwrap().bytes
}

/// Checks `sewn` against the fixture `name`, or writes it there with `STITCHCRAFT_WRITE_FIXTURE`.
// The case reads and writes the docs' fixtures, which only a test does.
#[allow(clippy::disallowed_methods)]
fn fixture(name: &str, sewn: &[u8]) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/fixtures").join(name);
    if std::env::var_os("STITCHCRAFT_WRITE_FIXTURE").is_some() {
        std::fs::write(&path, sewn).unwrap();
    }
    assert!(std::fs::read(&path).unwrap_or_default() == sewn, "{name}: run with STITCHCRAFT_WRITE_FIXTURE=1");
}

#[test]
fn req_font_066_the_counter_cut_files_are_what_the_crates_sew() {
    let (glyph, shape) = (sewn(false), sewn(true));
    // Opened at its counter, the glyph sews otherwise than the shape, which is filled.
    assert_ne!(glyph, shape);
    fixture("counter-cut.pes", &glyph);
    fixture("counter-cut-shape.pes", &shape);
}
