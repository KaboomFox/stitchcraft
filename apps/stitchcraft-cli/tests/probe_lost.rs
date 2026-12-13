//! PROBE for M15.23 (removed before the pull request): which glyphs of the pinned corpus, sewn as lines, lose a
//! piece, and what a sample text costs.
//!
//! `FONTS=name=PATH,...` the faces, `HEIGHTS=4,5,6`, `LABEL` added to each row, `RUNS=1` sets
//! `auto_min_lettering_column_mm` to its largest, 3 mm, so that every text sews as lines.
//! `pieces`: for each face and height, the line set of A-Z, a-z, 0-9 and é; a glyph "loses a piece" when 2 % or
//! more of its outline's area lies farther than its thickest half-width plus 0.5 mm from every stitch sewn for
//! it. `sample`: the sample text's stitches, jump threads and thickest spot (25 grids, 4 placements).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing, missing_docs, clippy::disallowed_methods, clippy::print_stdout)]

use std::collections::BTreeMap;

use stitchcraft_core::{Budget, Point};
use stitchcraft_engine::design::{Design, Element, Segment, Shape};
use stitchcraft_formats::encode;
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_plan::thickness::{CELL, Measure, Thickness};
use stitchcraft_plan::{FormatId, StitchKind, StitchPlan};
use stitchcraft_svg::lettering::{Lettering, glyphs};
use stitchcraft_testkit::designs::in_place;

const LETTERS: &str = "ABCDEFGHIJKLM\nNOPQRSTUVWXYZ\nabcdefghijklm\nnopqrstuvwxyz\n0123456789 é";
const SAMPLE: &str = "Camp Elk fjord\nLakeside 1984\ncafé";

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

fn heights() -> Vec<f64> {
    std::env::var("HEIGHTS").unwrap_or_else(|_| "5".into()).split(',').map(|h| h.parse().unwrap()).collect()
}

/// `text` set in `font` `height` mm tall, every glyph's lines forced when `RUNS` is set.
fn set(font: &Font, face: &str, text: &str, height: f64) -> Design {
    let design = glyphs::set(font, face, text, height, &Lettering::default(), &Budget::DEFAULT).unwrap().design;
    if std::env::var("RUNS").is_err() {
        return design;
    }
    let elements: Vec<Element> = design
        .elements()
        .iter()
        .cloned()
        .map(|mut e| {
            e.params.set("auto_min_lettering_column_mm", "3");
            e
        })
        .collect();
    Design::new(elements, design.settings).unwrap()
}

fn glyph_of(id: &str) -> &str {
    let end = id.char_indices().skip(6).find(|(_, c)| !c.is_ascii_digit()).map_or(id.len(), |(k, _)| k);
    id.get(..end).unwrap_or(id)
}

fn to_segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (a.x() + t * dx, a.y() + t * dy);
    ((p.x() - x).powi(2) + (p.y() - y).powi(2)).sqrt()
}

/// The rings of a fill's outline, curves flattened in 16 steps.
fn rings(element: &Element) -> Vec<Vec<Point>> {
    let Shape::Fill { path, .. } = &element.shape else { return Vec::new() };
    let lerp = |a: Point, b: Point, t: f64| (a.x() + t * (b.x() - a.x()), a.y() + t * (b.y() - a.y()));
    path.subpaths
        .iter()
        .map(|sub| {
            let mut points = vec![sub.start];
            for segment in &sub.segments {
                let from = *points.last().unwrap();
                match *segment {
                    Segment::Line(p) => points.push(p),
                    Segment::Quad(c, p) => {
                        for k in 1..=16 {
                            let t = f64::from(k) / 16.0;
                            let (a, b) = (lerp(from, c, t), lerp(c, p, t));
                            points.push(Point::new(a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)).unwrap());
                        }
                    }
                    Segment::Cubic(c1, c2, p) => {
                        for k in 1..=16 {
                            let t = f64::from(k) / 16.0;
                            let u = 1.0 - t;
                            let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                            points.push(
                                Point::new(w0 * from.x() + w1 * c1.x() + w2 * c2.x() + w3 * p.x(), w0 * from.y() + w1 * c1.y() + w2 * c2.y() + w3 * p.y())
                                    .unwrap(),
                            );
                        }
                    }
                }
            }
            points.push(sub.start);
            points
        })
        .collect()
}

fn inside(p: Point, rings: &[Vec<Point>]) -> bool {
    let mut winding = 0;
    for ring in rings {
        for w in ring.windows(2) {
            let (a, b) = (w[0], w[1]);
            let cross = (b.x() - a.x()) * (p.y() - a.y()) - (p.x() - a.x()) * (b.y() - a.y());
            if a.y() <= p.y() && b.y() > p.y() && cross > 0.0 {
                winding += 1;
            } else if a.y() > p.y() && b.y() <= p.y() && cross < 0.0 {
                winding -= 1;
            }
        }
    }
    winding != 0
}

/// The share (%) of the outline `rings`' area farther than its thickest half-width plus 0.5 mm from every stitch.
fn lost(rings: &[Vec<Point>], sewn: &[(Point, Point)]) -> f64 {
    let all: Vec<Point> = rings.iter().flatten().copied().collect();
    let (x0, x1) = all.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.x()), b.max(p.x())));
    let (y0, y1) = all.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.y()), b.max(p.y())));
    let step = 0.05;
    let mut samples = Vec::new();
    let mut y = y0;
    while y <= y1 {
        let mut x = x0;
        while x <= x1 {
            let p = Point::new(x, y).unwrap();
            if inside(p, rings) {
                samples.push(p);
            }
            x += step;
        }
        y += step;
    }
    let edge = |p: Point| rings.iter().flat_map(|r| r.windows(2)).map(|w| to_segment(p, w[0], w[1])).fold(f64::MAX, f64::min);
    let half = samples.iter().map(|&p| edge(p)).fold(0.0, f64::max);
    let near = |p: Point| sewn.iter().map(|&(a, b)| to_segment(p, a, b)).fold(f64::MAX, f64::min);
    let far = samples.iter().filter(|&&p| near(p) > half + 0.5).count();
    100.0 * far as f64 / samples.len().max(1) as f64
}

/// Each glyph's stitches (as segments between 2 normal stitches of the same glyph) in `plan`.
fn by_glyph(plan: &StitchPlan) -> BTreeMap<String, Vec<(Point, Point)>> {
    let mut last: Option<(Point, String)> = None;
    let mut sewn: BTreeMap<String, Vec<(Point, Point)>> = BTreeMap::new();
    for stitch in plan.stitches() {
        let id = stitch.origin.element.and_then(|e| plan.element(e)).map_or("-".to_string(), |e| glyph_of(&e.to_string()).to_string());
        if stitch.kind == StitchKind::Normal {
            if let Some((from, from_id)) = &last
                && *from_id == id
            {
                sewn.entry(id.clone()).or_default().push((*from, stitch.at));
            }
            last = Some((stitch.at, id));
        } else {
            last = None;
        }
    }
    sewn
}

#[test]
#[ignore = "probe"]
fn pieces() {
    let label = std::env::var("LABEL").unwrap_or_default();
    let text = std::env::var("TEXT").unwrap_or_else(|_| LETTERS.to_string());
    let mut total = 0;
    for (face, font) in fonts() {
        for height in heights() {
            let design = set(&font, &face, &text, height);
            let outcome = in_place(&design);
            let w1131 = outcome.diagnostics.iter().filter(|d| d.code == stitchcraft_core::Code::GlyphJumpKept).count();
            let w0401 = outcome.diagnostics.iter().filter(|d| d.code == stitchcraft_core::Code::StrokeTooSmall).count();
            let plan = outcome.plan.unwrap();
            let sewn = by_glyph(&plan);
            let letters: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
            let mut count = 0;
            for glyph in design.elements().iter().filter(|e| matches!(e.shape, Shape::Fill { .. })) {
                let id = glyph.id.to_string();
                let share = lost(&rings(glyph), sewn.get(&id).map_or(&[][..], Vec::as_slice));
                if share >= 2.0 {
                    count += 1;
                    let index: usize = id.trim_start_matches("glyph-").parse().unwrap_or(usize::MAX);
                    println!("LOST\t{face}-{height}\t{label}\t{}\t{id}\t{share:.1}%", letters.get(index).copied().unwrap_or('?'));
                }
            }
            total += count;
            println!("COUNT\t{face}-{height}\t{label}\t{count} lost\tW1131 {w1131}\tW0401 {w0401}");
            if let Ok(dir) = std::env::var("PES") {
                std::fs::write(format!("{dir}/{label}-{face}-{height}.pes"), encode(&plan, FormatId::PesV1, "probe").unwrap().bytes).unwrap();
            }
        }
    }
    println!("TOTAL\t{label}\t{total}");
}

/// The most thread on a spot over 25 grids laid every 0.1 mm from `from`.
fn thickest(plan: &StitchPlan, from: f64) -> f64 {
    let shifts = [0.0, 0.2, 0.4, 0.6, 0.8].map(|s| s * CELL);
    let mut most: f64 = 0.0;
    for x in shifts {
        for y in shifts {
            let Some(measure) = Thickness::on_grid(plan, Point::new(from + x, from + y).unwrap(), &mut Budget::DEFAULT.meter()).unwrap() else { continue };
            most = measure.values(Measure::Fills).iter().copied().fold(most, f64::max);
        }
    }
    most
}

#[test]
#[ignore = "probe"]
fn sample() {
    let label = std::env::var("LABEL").unwrap_or_default();
    for (face, font) in fonts() {
        for height in heights() {
            let text = std::env::var("TEXT").unwrap_or_else(|_| SAMPLE.to_string());
            let design = set(&font, &face, &text, height);
            let plan = in_place(&design).plan.unwrap();
            let stitches = plan.stitches().filter(|s| s.kind == StitchKind::Normal).count();
            let mut jumps = 0;
            let mut prev = StitchKind::Trim;
            for s in plan.stitches() {
                if s.kind == StitchKind::Jump && prev == StitchKind::Normal {
                    jumps += 1;
                }
                prev = s.kind;
            }
            let mut reads: Vec<f64> = [0.0, 0.03, 0.05, 0.08].iter().map(|&o| thickest(&plan, o)).collect();
            reads.sort_by(f64::total_cmp);
            let median = (reads[1] + reads[2]) / 2.0;
            println!("ROW\t{face}-{height}\t{label}\t{stitches}\t{jumps}\t{median:.2}\t{:.2}", reads[3]);
            if let Ok(dir) = std::env::var("PES") {
                std::fs::write(format!("{dir}/{label}-sample-{face}-{height}.pes"), encode(&plan, FormatId::PesV1, "probe").unwrap().bytes).unwrap();
            }
        }
    }
}
