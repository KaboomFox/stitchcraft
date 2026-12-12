//! EXPERIMENT probe (branch x/small-letters, never merged): how a text too small for satin columns sews.
//!
//! `FONTS=name=PATH,...` the faces, `HEIGHTS=4,5,6` the capitals' heights in mm, `LABEL` added to each row.
//! For each face and height, the sample text (three lines) planned at 4 placements gives a `ROW`: stitches,
//! jump threads, jump travel, thickest median and max (fills), the longest stitch, how far a run's stitch
//! strays from the centre line it follows (the share over 0.1 mm), the farthest any run's stitch strays, the run's
//! stitches that join 2 centre lines off both (count, farthest), the stitches of 0.5 mm or more sewn from one glyph to another (count,
//! longest), the runs' and satin columns' counts. `PES=DIR` writes one line of the
//! sample (`Camp Elk fjord`) as `DIR/LABEL-face-height.pes`. `DUMP=letter` prints, for the first line, each
//! run element whose glyph is that letter: its centre line's points and its stitches. The engine's
//! run-time switches `SC_X_*` are read as for any plan.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing, missing_docs, clippy::disallowed_methods)]

use std::collections::BTreeMap;

use stitchcraft_core::{Budget, Point};
use stitchcraft_engine::design::{Design, Element, Segment, Shape};
use stitchcraft_formats::encode;
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_plan::thickness::{CELL, Measure, Thickness};
use stitchcraft_plan::{FormatId, StitchKind, StitchPlan};
use stitchcraft_svg::lettering::{Lettering, glyphs};
use stitchcraft_testkit::designs::in_place;

thread_local! {
    /// The runs digitizing tripled (bean) in the last design [`runs_of`] read.
    static TRIPLED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

const SAMPLE: &str = "Camp Elk fjord\nLakeside 1984\ncafé";
const LINE: &str = "Camp Elk fjord";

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

/// The polylines of a run element's path (its centre lines are straight pieces).
fn polylines(element: &Element) -> Vec<Vec<Point>> {
    let Shape::Stroke { path, .. } = &element.shape else { return Vec::new() };
    path.subpaths
        .iter()
        .map(|sub| {
            let mut points = vec![sub.start];
            for segment in &sub.segments {
                match segment {
                    Segment::Line(p) | Segment::Quad(_, p) | Segment::Cubic(_, _, p) => points.push(*p),
                }
            }
            if sub.closed {
                points.push(sub.start);
            }
            points
        })
        .collect()
}

fn to_segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (a.x() + t * dx, a.y() + t * dy);
    ((p.x() - x).powi(2) + (p.y() - y).powi(2)).sqrt()
}

fn to_lines(p: Point, lines: &[Vec<Point>]) -> f64 {
    lines.iter().flat_map(|l| l.windows(2)).map(|w| to_segment(p, w[0], w[1])).fold(f64::MAX, f64::min)
}

/// What digitizing makes of `design`: the runs' centre lines by glyph (routing inside a glyph renames its
/// pieces, which still sew along these lines), and the counts of runs and satin columns.
fn runs_of(design: &Design) -> (BTreeMap<String, Vec<Vec<Point>>>, usize, usize) {
    TRIPLED.with(|t| t.set(0));
    let (made, _) = stitchcraft_engine::auto::digitized(design, &Budget::DEFAULT);
    let (mut runs, mut satin) = (BTreeMap::new(), 0);
    for element in made.iter() {
        match &element.shape {
            Shape::Stroke { .. } if element.params.get("satin_column") == Some("true") => satin += 1,
            Shape::Stroke { .. } => {
                if element.params.get("bean_stitch_repeats") == Some("1") {
                    TRIPLED.with(|t| t.set(t.get() + 1));
                }
                let id = element.id.to_string();
                runs.entry(glyph_of(&id).to_string()).or_insert_with(Vec::new).extend(polylines(element));
            }
            Shape::Fill { .. } => {}
        }
    }
    let count = made.iter().filter(|e| matches!(e.shape, Shape::Stroke { .. }) && e.params.get("satin_column") != Some("true")).count();
    (runs, count, satin)
}

/// Where `p` lies along `line`, as its distance from the line's start, when it lies on the line (within
/// 0.1 mm): needle points of a run lie on its centre line, a lock's within a tenth of a millimetre.
fn arc(p: Point, line: &[Point]) -> Option<f64> {
    let mut walked = 0.0;
    for w in line.windows(2) {
        if to_segment(p, w[0], w[1]) < 0.1 {
            return Some(walked + w[0].distance(p));
        }
        walked += w[0].distance(w[1]);
    }
    None
}

/// How far the centre line strays from the stitch from `a` to `b` between them (the stitch's sagitta), when one
/// of `lines` holds both ends close enough along it; `None` when none does: the stitch joins 2 lines, or cuts
/// across a bend of one.
fn sag(a: Point, b: Point, lines: &[Vec<Point>]) -> Option<f64> {
    let mut best: Option<f64> = None;
    for line in lines {
        let (Some(s0), Some(s1)) = (arc(a, line), arc(b, line)) else { continue };
        let (lo, hi) = (s0.min(s1), s0.max(s1));
        // A stitch much shorter than the line between its ends cuts across a bend of the line: not along it.
        let length: f64 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
        let closed = line.first().zip(line.last()).is_some_and(|(f, l)| f.distance(*l) < 1e-6);
        let between = if closed { (hi - lo).min(length - (hi - lo)) } else { hi - lo };
        if between > 1.3 * a.distance(b) + 0.2 {
            continue;
        }
        let (mut walked, mut inside, mut outside) = (0.0, 0.0_f64, 0.0_f64);
        for w in line.windows(2) {
            walked += w[0].distance(w[1]);
            let d = to_segment(w[1], a, b);
            if walked > lo && walked < hi { inside = inside.max(d) } else { outside = outside.max(d) }
        }
        let off = if closed { inside.min(outside) } else { inside };
        best = Some(best.map_or(off, |b: f64| b.min(off)));
    }
    best
}

/// How far the stitch from `a` to `b` strays from the nearest of `lines` at its worst point, sampled every
/// 0.05 mm: for a stitch that joins 2 centre lines.
fn stray(a: Point, b: Point, lines: &[Vec<Point>]) -> f64 {
    let steps = (a.distance(b) / 0.05).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|k| {
            let t = k as f64 / steps as f64;
            to_lines(Point::new(a.x() + t * (b.x() - a.x()), a.y() + t * (b.y() - a.y())).unwrap(), lines)
        })
        .fold(0.0, f64::max)
}

/// The glyph an element of a text comes from: its id up to the glyph's number (`glyph-12`, `glyph-12-3`).
fn glyph_of(id: &str) -> &str {
    let end = id.char_indices().skip(6).find(|(_, c)| !c.is_ascii_digit()).map_or(id.len(), |(k, _)| k);
    id.get(..end).unwrap_or(id)
}

/// The longest stitch of `plan`; the farthest a run's stitch that follows one of its centre lines strays from
/// it (the sagitta, stitches of 0.5 mm or more), as the share (%) of them straying over 0.1 mm, and the farthest any run's stitch strays;
/// and the run's stitches that join 2 centre lines straying more
/// than 0.1 mm from both: how many, and the farthest they stray.
fn lengths(plan: &StitchPlan, runs: &BTreeMap<String, Vec<Vec<Point>>>) -> (f64, f64, f64, usize, f64, usize, f64) {
    let (mut longest, mut sags, mut across, mut widest) = (0.0_f64, Vec::new(), 0, 0.0_f64);
    let (mut between, mut longest_between) = (0, 0.0_f64);
    let mut last: Option<(Point, String)> = None;
    for stitch in plan.stitches() {
        let id = stitch.origin.element.and_then(|e| plan.element(e)).map_or("-".to_string(), ToString::to_string);
        match stitch.kind {
            StitchKind::Normal => {
                if let Some((from, from_id)) = &last {
                    longest = longest.max(from.distance(stitch.at));
                    // A stitch sewn from one glyph to another, 0.5 mm or longer: a join between glyphs that the
                    // needle sews straight rather than jumps.
                    if glyph_of(from_id) != glyph_of(&id) && from.distance(stitch.at) >= 0.5 {
                        between += 1;
                        longest_between = longest_between.max(from.distance(stitch.at));
                    }
                    if glyph_of(from_id) == glyph_of(&id)
                        && let Some(lines) = runs.get(glyph_of(&id))
                    {
                        // A lock's stitches are shorter than half a millimetre: only longer ones are judged.
                        if from.distance(stitch.at) >= 0.5 {
                            match sag(*from, stitch.at, lines) {
                                Some(off) => {
                                    if std::env::var("SHOWX").is_ok() && off > 0.25 {
                                        println!("S\t{id}\t{:.3},{:.3}\t{:.3},{:.3}\t{off:.3}", from.x(), from.y(), stitch.at.x(), stitch.at.y());
                                    }
                                    sags.push(off);
                                }
                                None => {
                                    let off = stray(*from, stitch.at, lines);
                                    if std::env::var("SHOWX").is_ok() {
                                        println!("X\t{id}\t{:.3},{:.3}\t{:.3},{:.3}\t{off:.3}", from.x(), from.y(), stitch.at.x(), stitch.at.y());
                                    }
                                    if off > 0.1 {
                                        across += 1;
                                        widest = widest.max(off);
                                    }
                                }
                            }
                        }
                    }
                }
                last = Some((stitch.at, id));
            }
            _ => last = None,
        }
    }
    sags.sort_by(f64::total_cmp);
    let p95 = 100.0 * sags.iter().filter(|&&s| s > 0.1).count() as f64 / sags.len().max(1) as f64;
    (longest, p95, sags.last().copied().unwrap_or(0.0).max(widest), across, widest, between, longest_between)
}

fn row(name: &str, design: &Design) {
    let label = std::env::var("LABEL").unwrap_or_default();
    let (runs, run_count, satin) = runs_of(design);
    let mut thick = Vec::new();
    let (mut stitches, mut jumps, mut travel, mut longest, mut p95, mut farthest, mut across, mut widest, mut between, mut longest_between) = (0, 0, 0.0, 0.0, 0.0, 0.0, 0, 0.0, 0, 0.0);
    for (k, shift) in [0.0, 0.03, 0.05, 0.08].into_iter().enumerate() {
        let plan = in_place(&design.moved([shift, shift]).unwrap()).plan.unwrap();
        thick.push(thickest(&plan));
        if k == 0 {
            stitches = plan.stats().stitches;
            let threads = stitchcraft_testkit::stitches::jump_threads(&plan);
            jumps = threads.len();
            travel = threads.iter().map(|t| t.ends[0].distance(t.ends[1])).sum::<f64>();
            (longest, p95, farthest, across, widest, between, longest_between) = lengths(&plan, &runs);
        }
    }
    thick.sort_by(f64::total_cmp);
    let median = (thick[1] + thick[2]) / 2.0;
    println!(
        "ROW\t{name}\t{label}\t{stitches}\t{jumps}\t{travel:.1}\t{median:.2}\t{:.2}\t{longest:.2}\t{p95:.1}%\t{farthest:.3}\t{across}\t{widest:.2}\t{between}\t{longest_between:.2}\t{run_count}\t{satin}\ttripled {}",
        thick[3],
        TRIPLED.with(std::cell::Cell::get)
    );
}

fn dump(design: &Design, letter: &str) {
    let (runs, ..) = runs_of(design);
    let plan = in_place(design).plan.unwrap();
    for (id, lines) in runs.iter().filter(|(id, _)| id.contains(letter)) {
        let id = &id.clone();
        for line in lines {
            let pieces: Vec<String> = line.windows(2).map(|w| format!("{:.2}", w[0].distance(w[1]))).collect();
            println!("LINE\t{id}\t{} points\t{}", line.len(), pieces.join(" "));
        }
        let points: Vec<String> = plan
            .stitches()
            .filter(|s| s.kind == StitchKind::Normal && s.origin.element.and_then(|e| plan.element(e)).is_some_and(|e| glyph_of(&e.to_string()) == id.as_str()))
            .map(|s| format!("{:.2},{:.2}", s.at.x(), s.at.y()))
            .collect();
        println!("STITCHES\t{id}\t{}\t{}", points.len(), points.join(" "));
    }
}

#[test]
#[ignore = "probe"]
fn small() {
    let heights: Vec<f64> = std::env::var("HEIGHTS").unwrap_or_else(|_| "4,5,6".into()).split(',').map(|h| h.parse().unwrap()).collect();
    let label = std::env::var("LABEL").unwrap_or_default();
    for (face, font) in fonts() {
        for &height in &heights {
            let name = format!("{face}-{height}");
            if std::env::var("NOROWS").is_err() {
                let set = glyphs::set(&font, &face, SAMPLE, height, &Lettering::default(), &Budget::DEFAULT).unwrap();
                row(&name, &set.design);
            }
            let line = glyphs::set(&font, &face, LINE, height, &Lettering::default(), &Budget::DEFAULT).unwrap().design;
            if let Ok(letter) = std::env::var("DUMP") {
                dump(&line, &letter);
            }
            if let Ok(dir) = std::env::var("STITCHES") {
                let plan = in_place(&line).plan.unwrap();
                let rows: Vec<String> = plan
                    .stitches()
                    .map(|st| format!("{}\t{:.3}\t{:.3}", match st.kind { StitchKind::Normal => "S", StitchKind::Jump => "J", _ => "O" }, st.at.x(), st.at.y()))
                    .collect();
                std::fs::write(format!("{dir}/{label}-{name}.tsv"), rows.join("\n")).unwrap();
            }
            if let Ok(dir) = std::env::var("PES") {
                let plan = in_place(&line).plan.unwrap();
                std::fs::write(format!("{dir}/{label}-{name}.pes"), encode(&plan, FormatId::PesV1, "probe").unwrap().bytes).unwrap();
            }
        }
    }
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
                                Point::new(
                                    w0 * from.x() + w1 * c1.x() + w2 * c2.x() + w3 * p.x(),
                                    w0 * from.y() + w1 * c1.y() + w2 * c2.y() + w3 * p.y(),
                                )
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

/// Whether `p` lies inside `rings` by the non-zero rule.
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

/// For a glyph's outline `rings` and the stitches sewn for it `sewn` (segments): the half-width of its
/// thickest stroke (the deepest point's distance to the outline), the farthest any point inside it lies from
/// a stitch, and the share of its area lying farther than that half-width plus 0.5 mm from every stitch.
fn bare(rings: &[Vec<Point>], sewn: &[(Point, Point)]) -> (f64, f64, f64, Option<Point>) {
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
    let (mut far, mut at, mut lost) = (0.0_f64, None, 0);
    for &p in &samples {
        let d = near(p);
        if d > far {
            far = d;
            at = Some(p);
        }
        if d > half + 0.5 {
            lost += 1;
        }
    }
    (half, far, 100.0 * f64::from(lost) / samples.len().max(1) as f64, at)
}

/// `TEXTS=fj|f|fi` (by `|`), for each face and height: each glyph of the text, its outline's thickest
/// half-width, the farthest a point inside it lies from its stitches, the share of it farther than that
/// half-width plus 0.5 mm (`LOST` when over 0), its centre lines and stitches. `DUMPJSON=DIR` writes each
/// text's outlines, centre lines and stitches as `DIR/LABEL-face-height-text.json`.
#[test]
#[ignore = "probe"]
fn pieces() {
    let heights: Vec<f64> = std::env::var("HEIGHTS").unwrap_or_else(|_| "5".into()).split(',').map(|h| h.parse().unwrap()).collect();
    let label = std::env::var("LABEL").unwrap_or_default();
    let texts = std::env::var("TEXTS").unwrap_or_else(|_| "fj".into());
    for (face, font) in fonts() {
        for &height in &heights {
            for text in texts.split('|') {
                let design = glyphs::set(&font, &face, text, height, &Lettering::default(), &Budget::DEFAULT).unwrap().design;
                let (runs, ..) = runs_of(&design);
                let outcome = in_place(&design);
                let said: Vec<String> = outcome.diagnostics.iter().map(|d| format!("{:?}", d.code)).collect();
                println!("SAID\t{face}-{height}\t{label}\t{text:?}\t{said:?}");
                let plan = outcome.plan.unwrap();
                let mut last: Option<(Point, String)> = None;
                let mut sewn: BTreeMap<String, Vec<(Point, Point)>> = BTreeMap::new();
                let mut points: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
                for stitch in plan.stitches() {
                    let id = stitch.origin.element.and_then(|e| plan.element(e)).map_or("-".to_string(), |e| glyph_of(&e.to_string()).to_string());
                    if stitch.kind == StitchKind::Normal {
                        points.entry(id.clone()).or_default().push((stitch.at.x(), stitch.at.y()));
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
                let glyphs: Vec<&Element> = design.elements().iter().filter(|e| matches!(e.shape, Shape::Fill { .. })).collect();
                let mut lost_count = 0;
                let mut json = Vec::new();
                for glyph in &glyphs {
                    let id = glyph.id.to_string();
                    let outline = rings(glyph);
                    let mine = sewn.get(&id).cloned().unwrap_or_default();
                    let (half, far, lost, at) = bare(&outline, &mine);
                    let lines = runs.get(&id).cloned().unwrap_or_default();
                    let length: f64 = lines.iter().flat_map(|l| l.windows(2)).map(|w| w[0].distance(w[1])).sum();
                    if lost > 0.0 {
                        lost_count += 1;
                        let index: usize = id.trim_start_matches("glyph-").parse().unwrap_or(usize::MAX);
                        let letter = text.chars().filter(|c| !c.is_whitespace()).nth(index).unwrap_or('?');
                        println!("LOSTGLYPH\t{face}-{height}\t{label}\t{letter}\t{id}\tfar {far:.2}\tlost {lost:.1}%");
                    }
                    if std::env::var("QUIET").is_ok() {
                        continue;
                    }
                    println!(
                        "GLYPH\t{face}-{height}\t{label}\t{text:?}\t{id}\t{} glyphs\thalf {half:.2}\tfar {far:.2} at {}\tlost {lost:.1}%{}\tlines {} ({length:.1} mm)\tstitches {}",
                        glyphs.len(),
                        at.map_or("-".into(), |p| format!("{:.2},{:.2}", p.x(), p.y())),
                        if lost > 0.0 { "\tLOST" } else { "" },
                        lines.len(),
                        points.get(&id).map_or(0, Vec::len)
                    );
                    let ring_text: Vec<String> = outline.iter().map(|r| format!("[{}]", r.iter().map(|p| format!("[{:.3},{:.3}]", p.x(), p.y())).collect::<Vec<_>>().join(","))).collect();
                    let line_text: Vec<String> = lines.iter().map(|r| format!("[{}]", r.iter().map(|p| format!("[{:.3},{:.3}]", p.x(), p.y())).collect::<Vec<_>>().join(","))).collect();
                    let stitch_text: Vec<String> = points.get(&id).map(|v| v.iter().map(|(x, y)| format!("[{x:.3},{y:.3}]")).collect()).unwrap_or_default();
                    json.push(format!("{{\"id\":\"{id}\",\"rings\":[{}],\"lines\":[{}],\"stitches\":[{}]}}", ring_text.join(","), line_text.join(","), stitch_text.join(",")));
                }
                println!("COUNT\t{face}-{height}\t{label}\t{} glyphs ({} letters)\t{lost_count} lost a piece", glyphs.len(), text.chars().filter(|c| !c.is_whitespace()).count());
                if let Ok(dir) = std::env::var("DUMPJSON") {
                    let safe: String = text.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
                    std::fs::write(format!("{dir}/{label}-{face}-{height}-{safe}.json"), format!("[{}]", json.join(","))).unwrap();
                }
                if let Ok(dir) = std::env::var("PES") {
                    let safe: String = text.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
                    std::fs::write(format!("{dir}/{label}-{face}-{height}-{safe}.pes"), encode(&plan, FormatId::PesV1, "probe").unwrap().bytes).unwrap();
                }
            }
        }
    }
}
