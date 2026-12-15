//! The machine files of the picture of a stroke cut on a slant (M15.6, `docs/src/design/fonts.md` › Ends and
//! serifs): an open ring built in code, capitals 16 mm tall, its ends cut 40° from square, planned for the
//! reference machine and written as PES. `docs/fixtures/slanted-end.pes` sews it as a glyph, one satin column
//! ending flat along its cuts (`REQ-FONT-065`), and `docs/fixtures/slanted-end-shape.pes` sews the same
//! outline as a picture's shape, its column ending at a point at each cut's far corner, as a picture's
//! slanted ends do. Both sew with `auto_narrow_rows` off, the columns of the rule. The docs' shots read both as
//! `stitch inspect` does. A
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

/// The ring's outline in its frame, y down from the baseline: 1.6 mm wide, its outer edge 7.5 mm from its
/// centre, open on the right between 45° above and below, each end cut 40° from square to the radius at its
/// inner corner. It is the ring of the case of `REQ-FONT-065`.
fn rings() -> [Vec<(f64, f64)>; 1] {
    use stitchcraft_core::math::{atan2, cos, sin, to_degrees, to_radians};
    let (outer, inner, slant) = (7.5, 5.9, 40.0);
    let corner = |angle: f64, turn: f64| {
        let (a, t) = (to_radians(angle), to_radians(angle + turn));
        let (inner_x, inner_y) = (inner * cos(a), inner * sin(a));
        let (dx, dy) = (cos(t), sin(t));
        let b = inner_x * dx + inner_y * dy;
        let s = -b + (b * b + outer * outer - inner * inner).sqrt();
        (inner_x + s * dx, inner_y + s * dy)
    };
    let (start, end) = (45.0, 315.0);
    let (ox, oy) = corner(start, -slant);
    let first = to_degrees(atan2(oy, ox));
    let (ex, ey) = corner(end, slant);
    let last = to_degrees(atan2(ey, ex)).rem_euclid(360.0);
    let (cx, cy) = (outer + 0.5, -outer - 0.5);
    let mut ring = Vec::new();
    for k in 0..=90_u32 {
        let a = to_radians(first + (last - first) * f64::from(k) / 90.0);
        ring.push((cx + outer * cos(a), cy - outer * sin(a)));
    }
    for k in 0..=90_u32 {
        let a = to_radians(end + (start - end) * f64::from(k) / 90.0);
        ring.push((cx + inner * cos(a), cy - inner * sin(a)));
    }
    [ring]
}

/// The PES file of the ring, sewn as a glyph of a text 16 mm tall, or as a picture's shape when `shape`.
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
        id: ElementId::new("C").unwrap(),
        name: Some("C".into()),
        shape: Shape::Fill { path, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(30, 40, 110)),
        // A column's end, as a text sews it with its narrow parts not as rows (`REQ-AUTO-226`).
        params: [(stitchcraft_engine::auto::NARROW_ROWS, "false")].into_iter().collect(),
        automatic: true,
        lettered: if shape { None } else { Some(Lettered::Glyph(frame)) },
        hints: Hints::default(),
        clips: Vec::new(),
    };
    let design = Design::new(vec![element], DesignSettings::default()).unwrap();
    let plan = plan(&design, REFERENCE, &Budget::DEFAULT).plan.unwrap();
    encode(&plan, FormatId::PesV1, "slanted").unwrap().bytes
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
fn req_font_065_the_slanted_end_files_are_what_the_crates_sew() {
    let (glyph, shape) = (sewn(false), sewn(true));
    // Ended flat along its cuts, the glyph sews otherwise than the shape, whose ends close to points.
    assert_ne!(glyph, shape);
    fixture("slanted-end.pes", &glyph);
    fixture("slanted-end-shape.pes", &shape);
}
