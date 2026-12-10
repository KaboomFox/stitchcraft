//! EXPERIMENT probe (branch x/letters-stack, never merged): the sheet to sew and the letter crops.
//!
//! `sheet`: for each face of `FONTS=name=PATH,...`, the sample text at capitals 6, 8 and 16 mm, each in lines
//! that fit, its baselines 1.5 capitals apart so a face's three texts fit 150 mm, stacked one under the other
//! 4 mm apart, planned as one design (the engine's run-time switches
//! `SC_X_*` read as for any plan), written as `$SHEET_DIR/letters-$LABEL-<face>.pes`, with a `SHEET` row:
//! width and height in mm, stitches, jump threads, jump travel, thickest median and most over 4 placements,
//! `SC-W1128`, and the parts digitizing makes of the whole sheet and of each text alone.
//!
//! `words`: `WORDS=face:word:height;...`, each planned once and written as `$SHEET_DIR/word-<face>-<word>-<height>-$LABEL.pes`.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing, missing_docs, clippy::disallowed_methods)]

use stitchcraft_core::{Budget, Code, ElementId, Point};
use stitchcraft_engine::design::{Design, Element, Shape};
use stitchcraft_formats::encode;
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_plan::thickness::{CELL, Measure, Thickness};
use stitchcraft_plan::{FormatId, StitchPlan};
use stitchcraft_svg::lettering::{Lettering, glyphs};
use stitchcraft_testkit::designs::in_place;

/// The sample text, in lines that fit the reference machine's hoop at each height (as `probe_ends.rs`).
fn text(height: f64) -> &'static str {
    if height > 10.0 { "Camp Elk\nfjord café\nLakeside\n1984" } else { "Camp Elk fjord\ncafé Lakeside 1984" }
}

/// The most thread on a spot over 25 grids laid from the design's origin.
fn thickest(plan: &StitchPlan) -> f64 {
    let shifts = [0.0, 0.2, 0.4, 0.6, 0.8].map(|s| s * CELL);
    let mut most: f64 = 0.0;
    for x in shifts {
        for y in shifts {
            let Some(measure) = Thickness::on_grid(plan, Point::new(x, y).unwrap(), &mut Budget::DEFAULT.meter()).unwrap() else { continue };
            most = measure.values(Measure::Fills).iter().copied().fold(most, f64::max);
        }
    }
    most
}

fn fonts() -> Vec<(String, Font)> {
    std::env::var("FONTS")
        .unwrap_or_default()
        .split(',')
        .filter(|e| !e.is_empty())
        .map(|entry| {
            let (name, path) = entry.split_once('=').unwrap();
            (name.to_string(), Font::open(std::fs::read(path).unwrap(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap())
        })
        .collect()
}

/// The lettering's settings with the baselines 1.5 capitals apart (the font's own line spacing when it gives
/// no capitals' height), so the sheet fits the hoop.
fn tight(font: &Font, height: f64) -> Lettering {
    let line_height = font.cap_height().map_or(0.0, |capitals| 1.5 * height - font.line_spacing() * height / capitals);
    Lettering { line_height, ..Lettering::default() }
}

/// Satin columns, fills and runs digitizing makes of `design`.
fn parts(design: &Design) -> (usize, usize, usize) {
    let (made, _) = stitchcraft_engine::auto::digitized(design, &Budget::DEFAULT);
    let (mut satin, mut fill, mut run) = (0, 0, 0);
    for element in made.iter() {
        match &element.shape {
            Shape::Fill { .. } => fill += 1,
            Shape::Stroke { .. } if element.params.get("satin_column") == Some("true") => satin += 1,
            Shape::Stroke { .. } => run += 1,
        }
    }
    (satin, fill, run)
}

/// `design` with the even zigzag's settings `EVEN=bound:open` on every element, as `probe_stack.rs` sets them.
fn bounded(design: &Design) -> Design {
    let even = std::env::var("EVEN").unwrap_or_else(|_| "0:false".into());
    let (bound, open) = even.split_once(':').unwrap();
    let elements: Vec<Element> = design
        .elements()
        .iter()
        .cloned()
        .map(|mut element| {
            element.params.set("auto_even_zigzag_below_mm", bound);
            element.params.set("auto_even_zigzag_open", open);
            element
        })
        .collect();
    design.with_elements(elements).unwrap()
}

/// Jump threads and their travel.
fn jumps(plan: &StitchPlan) -> (usize, f64) {
    let threads = stitchcraft_testkit::stitches::jump_threads(plan);
    (threads.len(), threads.iter().map(|t| t.ends[0].distance(t.ends[1])).sum::<f64>())
}

#[test]
#[ignore = "probe"]
fn sheet() {
    let label = std::env::var("LABEL").unwrap_or_default();
    let dir = std::env::var("SHEET_DIR").unwrap();
    for (face, font) in fonts() {
        let mut elements: Vec<Element> = Vec::new();
        let mut top = 0.0;
        let mut alone = Vec::new();
        let mut settings = None;
        for height in [6.0, 8.0, 16.0] {
            let set = glyphs::set(&font, &face, text(height), height, &tight(&font, height), &Budget::DEFAULT).unwrap();
            let design = bounded(&set.design);
            alone.push(parts(&design));
            let bounds = design.bounds().unwrap();
            let moved = design.moved([-bounds.min().x(), top - bounds.min().y()]).unwrap();
            top += bounds.height() + 4.0;
            settings.get_or_insert(moved.settings);
            for mut element in moved.elements().iter().cloned() {
                element.id = ElementId::new(format!("h{height}-{}", element.id)).unwrap();
                elements.push(element);
            }
        }
        let design = Design::new(elements, settings.unwrap()).unwrap();
        let bounds = design.bounds().unwrap();
        let whole = parts(&design);
        let mut thick = Vec::new();
        let (mut stitches, mut moves, mut travel, mut w1128, mut size) = (0, 0, 0.0, 0, (0.0, 0.0));
        for (k, shift) in [0.0, 0.03, 0.05, 0.08].into_iter().enumerate() {
            let outcome = in_place(&design.moved([shift, shift]).unwrap());
            let plan = outcome.plan.unwrap();
            thick.push(thickest(&plan));
            if k == 0 {
                stitches = plan.stats().stitches;
                (moves, travel) = jumps(&plan);
                w1128 = outcome.diagnostics.iter().filter(|d| d.code == Code::GlyphPieceNotColumn).count();
                let points: Vec<Point> = plan.stitches().map(|s| s.at).collect();
                let (x0, x1) = points.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.x()), b.max(p.x())));
                let (y0, y1) = points.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.y()), b.max(p.y())));
                size = (x1 - x0, y1 - y0);
                std::fs::write(format!("{dir}/letters-{label}-{face}.pes"), encode(&plan, FormatId::PesV1, "letters").unwrap().bytes).unwrap();
            }
        }
        thick.sort_by(f64::total_cmp);
        let median = (thick[1] + thick[2]) / 2.0;
        println!(
            "SHEET\t{face}\t{label}\t{:.1}x{:.1}\tstitched {:.1}x{:.1}\t{stitches}\t{moves}\t{travel:.1}\t{median:.2}\t{:.2}\t{w1128}\t{whole:?}\talone {alone:?}",
            bounds.width(),
            bounds.height(),
            size.0,
            size.1,
            thick[3]
        );
    }
}

#[test]
#[ignore = "probe"]
fn words() {
    let label = std::env::var("LABEL").unwrap_or_default();
    let dir = std::env::var("SHEET_DIR").unwrap();
    let fonts = fonts();
    for entry in std::env::var("WORDS").unwrap_or_default().split(';').filter(|e| !e.is_empty()) {
        let mut it = entry.splitn(3, ':');
        let (face, word, height) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap().parse::<f64>().unwrap());
        let (_, font) = fonts.iter().find(|(n, _)| n == face).unwrap();
        let set = glyphs::set(font, face, word, height, &Lettering::default(), &Budget::DEFAULT).unwrap();
        let design = bounded(&set.design);
        let plan = in_place(&design).plan.unwrap();
        let file: String = word.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        std::fs::write(format!("{dir}/word-{face}-{file}-{height}-{label}.pes"), encode(&plan, FormatId::PesV1, "probe").unwrap().bytes).unwrap();
        let (moves, travel) = jumps(&plan);
        println!("WORD\t{face}\t{word}\t{height}\t{label}\t{}\t{moves}\t{travel:.1}\t{:.2}\t{:?}", plan.stats().stitches, thickest(&plan), parts(&design));
    }
}

/// A subpath as points: its curves in 16 straight pieces each.
fn flat(subpath: &stitchcraft_engine::design::Subpath) -> Vec<[f64; 2]> {
    use stitchcraft_engine::design::Segment;
    let mut points = vec![[subpath.start.x(), subpath.start.y()]];
    let mut from = subpath.start;
    for segment in &subpath.segments {
        match *segment {
            Segment::Line(end) => points.push([end.x(), end.y()]),
            Segment::Quad(c, end) => {
                for k in 1..=16 {
                    let t = f64::from(k) / 16.0;
                    let u = 1.0 - t;
                    points.push([u * u * from.x() + 2.0 * u * t * c.x() + t * t * end.x(), u * u * from.y() + 2.0 * u * t * c.y() + t * t * end.y()]);
                }
            }
            Segment::Cubic(a, b, end) => {
                for k in 1..=16 {
                    let t = f64::from(k) / 16.0;
                    let u = 1.0 - t;
                    let at = |p0: f64, p1: f64, p2: f64, p3: f64| u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3;
                    points.push([at(from.x(), a.x(), b.x(), end.x()), at(from.y(), a.y(), b.y(), end.y())]);
                }
            }
        }
        from = match *segment {
            Segment::Line(end) | Segment::Quad(_, end) | Segment::Cubic(_, _, end) => end,
        };
    }
    points
}

/// `dump`: each of `WORDS`, its outlines and its stitches in the same millimetres, as
/// `$SHEET_DIR/dump-<face>-<word>-<height>-$LABEL.json`: `{"outlines": [[[x, y], ...], ...], "stitches": [[x, y, jump, "Role"], ...]}`.
#[test]
#[ignore = "probe"]
fn dump() {
    let label = std::env::var("LABEL").unwrap_or_default();
    let dir = std::env::var("SHEET_DIR").unwrap();
    let fonts = fonts();
    for entry in std::env::var("WORDS").unwrap_or_default().split(';').filter(|e| !e.is_empty()) {
        let mut it = entry.splitn(3, ':');
        let (face, word, height) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap().parse::<f64>().unwrap());
        let (_, font) = fonts.iter().find(|(n, _)| n == face).unwrap();
        let set = glyphs::set(font, face, word, height, &Lettering::default(), &Budget::DEFAULT).unwrap();
        let design = bounded(&set.design);
        let plan = in_place(&design).plan.unwrap();
        let mut outlines = Vec::new();
        for element in design.elements() {
            if let Shape::Fill { path, .. } = &element.shape {
                outlines.extend(path.subpaths.iter().map(flat));
            }
        }
        let stitches: Vec<String> = plan
            .stitches()
            .map(|s| format!("[{:.3},{:.3},{},\"{:?}\"]", s.at.x(), s.at.y(), u8::from(s.kind == stitchcraft_plan::StitchKind::Jump), s.origin.role))
            .collect();
        let rings: Vec<String> =
            outlines.iter().map(|ring| format!("[{}]", ring.iter().map(|p| format!("[{:.3},{:.3}]", p[0], p[1])).collect::<Vec<_>>().join(","))).collect();
        let file: String = word.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        std::fs::write(format!("{dir}/dump-{face}-{file}-{height}-{label}.json"), format!("{{\"outlines\":[{}],\"stitches\":[{}]}}", rings.join(","), stitches.join(","))).unwrap();
        println!("WORD\tdump\t{face}\t{word}\t{height}\t{label}\t{}", stitches.len());
    }
}
