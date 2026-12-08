//! M15.19 probe, to be deleted before the pull request: main's sewing (`auto_even_zigzag_below_mm` 0, which
//! sets nothing) beside the branch's, on single columns, texts set from font files and the test pictures.
//! `PROBE=columns,texts,pictures,fixtures,sheets`, `FONTS=serif=PATH,sans=PATH`, `PES=DIR` writes each plan's
//! PES there, `BOUND=2.5` sets the branch's bound, `SHIFTS=0,0.03,0.05,0.08` the placements.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing, missing_docs, clippy::disallowed_methods)]

use std::time::Instant;

use stitchcraft_core::{Budget, Point, Severity, math};
use stitchcraft_engine::auto::EVEN_BELOW;
use stitchcraft_engine::design::{Cap, Design, DesignSettings, Element, Reading};
use stitchcraft_engine::testsheets::SHEETS;
use stitchcraft_formats::encode;
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_plan::thickness::{CELL, Measure, Thickness};
use stitchcraft_plan::{FormatId, StitchKind, StitchPlan};
use stitchcraft_svg::lettering::{Lettering, glyphs};
use stitchcraft_testkit::designs::{RED, along, capped, in_place, outlined, polylines, rings, widened};
use stitchcraft_testkit::fabric;
use stitchcraft_testkit::pictures::{self, Trace};

/// The sample text, in lines that fit the reference machine's hoop at each height.
fn text(height: f64) -> &'static str {
    if height > 10.0 { "Camp Elk\nfjord café\nLakeside\n1984" } else { "Camp Elk fjord\ncafé Lakeside 1984" }
}

fn moves(plan: &StitchPlan) -> usize {
    let (mut count, mut jumping, mut seen) = (0, false, false);
    for stitch in plan.stitches() {
        match stitch.kind {
            StitchKind::Normal => {
                if jumping && seen {
                    count += 1;
                }
                jumping = false;
                seen = true;
            }
            StitchKind::Jump => jumping = true,
            _ => {}
        }
    }
    count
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

/// The slants (degrees) of the stitches that cross a straight column along x `width` wide, the gaps between
/// their needle points along x, and the needle points' reach toward the column's ends at `x0` and `x1`.
fn column_lie(plan: &StitchPlan, width: f64, (x0, x1): (f64, f64)) -> String {
    let points: Vec<Point> = plan.stitches().filter(|s| s.kind == StitchKind::Normal).map(|s| s.at).collect();
    let crossing: Vec<(Point, Point)> =
        points.windows(2).map(|w| (w[0], w[1])).filter(|(a, b)| (b.y() - a.y()).abs() > 0.6 * width && (b.x() - a.x()).abs() < width).collect();
    if crossing.is_empty() {
        return "-\t-\t-\t-\t-".into();
    }
    let slants: Vec<f64> = crossing.iter().map(|(a, b)| math::to_degrees(math::atan2((b.x() - a.x()).abs(), (b.y() - a.y()).abs()))).collect();
    let mut sorted = slants.clone();
    sorted.sort_by(f64::total_cmp);
    let median = sorted[sorted.len() / 2];
    let (first, last) = (slants[0], slants[slants.len() - 1]);
    // The two slants of a pair: the mean of odd and of even stitches in the middle.
    let middle = &slants[slants.len() / 4..3 * slants.len() / 4];
    let mean = |k: usize| {
        let v: Vec<f64> = middle.iter().skip(k).step_by(2).copied().collect();
        v.iter().sum::<f64>() / v.len().max(1) as f64
    };
    let mut x: Vec<f64> = crossing.iter().flat_map(|(a, b)| [a.x(), b.x()]).collect();
    x.sort_by(f64::total_cmp);
    x.dedup_by(|a, b| (*a - *b).abs() < 0.005);
    let gaps: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
    let last_gap = gaps.last().copied().unwrap_or(0.0);
    let (lo, hi) = gaps.iter().fold((f64::MAX, 0.0_f64), |(lo, hi), g| (lo.min(*g), hi.max(*g)));
    let reach = (x[0] - x0).abs().max((x1 - x[x.len() - 1]).abs());
    format!("{:.1}/{:.1}\t{median:.1}\t{first:.1},{last:.1}\t{last_gap:.3} [{lo:.3}..{hi:.3}]\t{reach:.3}", mean(0), mean(1))
}

/// `design` with the even zigzag's bound set to `bound` on every element.
fn bounded(design: &Design, bound: &str) -> Design {
    let elements: Vec<Element> = design
        .elements()
        .iter()
        .cloned()
        .map(|mut element| {
            element.params.set(EVEN_BELOW, bound);
            element
        })
        .collect();
    design.with_elements(elements).unwrap()
}

fn measure(name: &str, design: &Design, column: Option<(f64, (f64, f64))>) {
    let shifts: Vec<f64> = std::env::var("SHIFTS").unwrap_or_else(|_| "0,0.03,0.05,0.08".into()).split(',').map(|s| s.parse().unwrap()).collect();
    let bound = std::env::var("BOUND").unwrap_or_else(|_| "2.5".into());
    for (mode, bound) in [("main", "0"), ("branch", bound.as_str())] {
        let mut thick = Vec::new();
        let (mut stitches, mut moved, mut ms, mut lie) = (0, 0, Vec::new(), String::new());
        for (k, &shift) in shifts.iter().enumerate() {
            let placed = bounded(design, bound).moved([shift, shift]).unwrap();
            let started = Instant::now();
            let outcome = in_place(&placed);
            ms.push(started.elapsed().as_secs_f64() * 1000.0);
            let Some(plan) = outcome.plan else {
                let said: Vec<String> = outcome.diagnostics.iter().filter(|d| d.severity() == Severity::Error).map(ToString::to_string).collect();
                return println!("ROW\t{name}\t{mode}\tno plan\t{said:?}");
            };
            thick.push(thickest(&plan));
            if k == 0 {
                stitches = plan.stats().stitches;
                moved = moves(&plan);
                let jumps = fabric::astray(&placed, &plan).jumps.len();
                lie = match column {
                    Some((width, ends)) => format!("{jumps}\t{}", column_lie(&plan, width, ends)),
                    None => format!("{jumps}"),
                };
                if let Ok(dir) = std::env::var("PES") {
                    let bytes = encode(&plan, FormatId::PesV1, "probe").unwrap().bytes;
                    std::fs::write(format!("{dir}/{name}-{mode}.pes"), bytes).unwrap();
                }
            }
        }
        thick.sort_by(f64::total_cmp);
        ms.sort_by(f64::total_cmp);
        let median = (thick[(thick.len() - 1) / 2] + thick[thick.len() / 2]) / 2.0;
        println!("ROW\t{name}\t{mode}\t{stitches}\t{moved}\t{median:.2}\t{:.2}\t{:.0}\t{lie}", thick[thick.len() - 1], ms[ms.len() / 2]);
    }
}

fn design(elements: Vec<Element>) -> Design {
    Design::new(elements, DesignSettings::default()).unwrap()
}

fn line(id: &str, points: &[(f64, f64)], width: f64) -> Element {
    outlined(capped(widened(along(id, polylines(&[points]), &RED, &[]), width), Cap::Butt))
}

fn columns() -> Vec<(String, Design, Option<(f64, (f64, f64))>)> {
    let mut all = Vec::new();
    let widths: Vec<f64> = std::env::var("WIDTHS").unwrap_or_else(|_| "0.7,1,1.5,2,2.5,3,4".into()).split(',').map(|w| w.parse().unwrap()).collect();
    for width in widths {
        all.push((format!("straight-{width}"), design(vec![line("column", &[(10.0, 10.0), (30.0, 10.0)], width)]), Some((width, (10.0, 30.0)))));
        let arc: Vec<(f64, f64)> = (0..=48)
            .map(|k| {
                let (s, c) = math::sin_cos(math::to_radians(f64::from(k) * 180.0 / 48.0));
                (20.0 + 8.0 * c, 20.0 - 8.0 * s)
            })
            .collect();
        all.push((format!("curve-{width}"), design(vec![line("column", &arc, width)]), None));
        let ring: Vec<(f64, f64)> = (0..64)
            .map(|k| {
                let (s, c) = math::sin_cos(math::to_radians(f64::from(k) * 360.0 / 64.0));
                (20.0 + 6.0 * c, 20.0 + 6.0 * s)
            })
            .collect();
        let closed = outlined(widened(along("ring", rings(&[&ring]), &RED, &[]), width));
        all.push((format!("ring-{width}"), design(vec![closed]), None));
    }
    all
}

fn texts() -> Vec<(String, Design, Option<(f64, (f64, f64))>)> {
    let fonts = std::env::var("FONTS").unwrap_or_default();
    let mut all = Vec::new();
    for entry in fonts.split(',').filter(|e| !e.is_empty()) {
        let (name, path) = entry.split_once('=').unwrap();
        let bytes = std::fs::read(path).unwrap();
        let font = Font::open(bytes, 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
        for height in [6.0, 8.0, 16.0] {
            let set = glyphs::set(&font, name, text(height), height, &Lettering::default(), &Budget::DEFAULT).unwrap();
            all.push((format!("text-{name}-{height}"), set.design, None));
        }
    }
    all
}

fn fixtures() -> Vec<(String, Design, Option<(f64, (f64, f64))>)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/fixtures");
    let mut paths: Vec<_> =
        std::fs::read_dir(&dir).unwrap().filter_map(Result::ok).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "svg")).collect();
    paths.sort();
    let mut all = Vec::new();
    for path in paths {
        let text = std::fs::read_to_string(&path).unwrap();
        let reading = Reading { auto: true, marked_as_drawn: false, sort_colours: true };
        if let Ok(svg) = stitchcraft_svg::read_with(text.as_bytes(), &Budget::DEFAULT, reading) {
            all.push((path.file_stem().unwrap().to_string_lossy().into_owned(), svg.design, None));
        }
    }
    all
}

/// A satin column drawn with its rails and rungs, sewn as an even zigzag.
fn satin(id: &str, rails: [&[(f64, f64)]; 2], rungs: &[[(f64, f64); 2]]) -> Element {
    let mut parts: Vec<&[(f64, f64)]> = rails.to_vec();
    parts.extend(rungs.iter().map(|rung| &rung[..]));
    let params = [("satin_column", "true"), ("even_zigzag", "true"), ("zigzag_spacing_mm", "0.44"), ("pull_compensation_mm", "0.1")];
    along(id, polylines(&parts), &RED, &params)
}

/// The divisions' measures: stitches, thickest, and the spread of the gaps between a rail's needle holes.
fn division() {
    let arc = |radius: f64, from: f64, to: f64| -> Vec<(f64, f64)> {
        (0..=32)
            .map(|k| {
                let (s, c) = math::sin_cos(math::to_radians(from + (to - from) * f64::from(k) / 32.0));
                (20.0 + radius * c, 20.0 + radius * s)
            })
            .collect()
    };
    let (outer, inner) = (arc(6.0, 0.0, 180.0), arc(4.5, 0.0, 180.0));
    let taper_a = [(0.0, 0.0), (20.0, 0.0)];
    let taper_b = [(0.0, 2.0), (20.0, 1.0)];
    let uneven: Vec<[(f64, f64); 2]> = [0.3, 1.0, 1.15, 5.0, 5.4, 12.0, 19.9].iter().map(|&x| [(x, -0.5), (x, 2.5)]).collect();
    let bend_rungs: Vec<[(f64, f64); 2]> = [3.0_f64, 7.0, 8.0, 40.0, 150.0, 175.0]
        .iter()
        .map(|&d| {
            let (s, c) = math::sin_cos(math::to_radians(d));
            [(20.0 + 3.5 * c, 20.0 + 3.5 * s), (20.0 + 7.0 * c, 20.0 + 7.0 * s)]
        })
        .collect();
    let cases: Vec<(&str, Element)> = vec![
        ("bend", satin("bend", [&outer, &inner], &[])),
        ("bend-uneven", satin("bend", [&outer, &inner], &bend_rungs)),
        ("taper-uneven", satin("taper", [&taper_a, &taper_b], &uneven)),
        ("taper", satin("taper", [&taper_a, &taper_b], &[])),
    ];
    for (name, element) in cases {
        let plan = in_place(&design(vec![element])).plan.unwrap();
        let all: Vec<Point> = plan.stitches().filter(|s| s.kind == StitchKind::Normal).map(|s| s.at).collect();
        // The top stitches: the points of stitches across the column, at least 0.5 mm long.
        let crossing = |k: usize| {
            let next = all.get(k + 1).is_some_and(|q| q.distance(all[k]) > 0.5);
            let before = k > 0 && all[k - 1].distance(all[k]) > 0.5;
            next && (before || k == 0)
        };
        let points: Vec<Point> = (0..all.len()).filter(|&k| crossing(k) || (k > 0 && crossing(k - 1))).map(|k| all[k]).collect();
        let holes: Vec<f64> = points.windows(3).map(|w| w[0].distance(w[2])).collect();
        let inner = &holes[2..holes.len().saturating_sub(2)];
        let (lo, hi) = inner.iter().fold((f64::MAX, 0.0_f64), |(lo, hi), g| (lo.min(*g), hi.max(*g)));
        let mean = inner.iter().sum::<f64>() / inner.len() as f64;
        let sd = (inner.iter().map(|g| (g - mean) * (g - mean)).sum::<f64>() / inner.len() as f64).sqrt();
        println!("DIV\t{name}\t{}\t{:.2}\t{lo:.3}\t{hi:.3}\t{mean:.3}\t{sd:.3}", plan.stats().stitches, thickest(&plan));
        if let Ok(dir) = std::env::var("PES") {
            std::fs::write(format!("{dir}/div-{name}.pes"), encode(&plan, FormatId::PesV1, "probe").unwrap().bytes).unwrap();
        }
    }
}

/// Each jump of `plan`: the element left and the one arrived at, with the needle's points.
fn jumps(name: &str, mode: &str, plan: &StitchPlan) {
    let mut last: Option<(Point, String)> = None;
    let mut jumping = false;
    for stitch in plan.blocks.iter().flat_map(|block| &block.stitches) {
        let id = stitch.origin.element.and_then(|e| plan.element(e)).map_or("-".to_string(), ToString::to_string);
        match stitch.kind {
            StitchKind::Normal => {
                if let Some((from, from_id)) = &last
                    && (jumping || *from_id != id)
                {
                    let kind = if jumping { "JUMP" } else { "JOIN" };
                    println!(
                        "{kind}\t{name}\t{mode}\t{from_id}\t{id}\t{:.2},{:.2}\t{:.2},{:.2}\t{:.2}",
                        from.x(),
                        from.y(),
                        stitch.at.x(),
                        stitch.at.y(),
                        from.distance(stitch.at)
                    );
                }
                jumping = false;
                last = Some((stitch.at, id));
            }
            StitchKind::Jump => jumping = true,
            _ => {}
        }
    }
}

/// The thickest spot of `plan` on one grid, and the thickest once the stitches within 2 mm of `seam` are left out.
fn seam(plan: &StitchPlan, seam: Option<Point>) -> (Point, f64, f64) {
    let sewn = plan.sewn_stitches();
    let most = Thickness::of_stitches(&sewn, &mut Budget::DEFAULT.meter()).unwrap().unwrap().most(Measure::Fills);
    let seam = seam.unwrap_or(most.at);
    let away: Vec<_> = sewn.iter().copied().filter(|s| s.from.distance(seam) > 2.0 && s.to.distance(seam) > 2.0).collect();
    let rest = Thickness::of_stitches(&away, &mut Budget::DEFAULT.meter()).unwrap().map_or(0.0, |t| t.most(Measure::Fills).value);
    (most.at, most.value, rest)
}

#[test]
#[ignore = "probe"]
fn probe() {
    if std::env::var("PROBE").unwrap_or_default().contains("seam") {
        let bound = std::env::var("BOUND").unwrap_or_else(|_| "2.5".into());
        for (name, design, _) in columns().iter().filter(|(name, ..)| name.starts_with("ring-")) {
            let main = in_place(&bounded(design, "0")).plan.unwrap();
            let (at, most, rest) = seam(&main, None);
            println!("SEAM\t{name}\tmain\t{:.2},{:.2}\t{most:.2}\t{rest:.2}", at.x(), at.y());
            let branch = in_place(&bounded(design, bound.as_str())).plan.unwrap();
            let (b_at, b_most, b_rest) = seam(&branch, Some(at));
            println!("SEAM\t{name}\tbranch\t{:.2},{:.2}\t{b_most:.2}\t{b_rest:.2}", b_at.x(), b_at.y());
        }
        return;
    }
    if std::env::var("PROBE").unwrap_or_default().contains("jumps") {
        let bound = std::env::var("BOUND").unwrap_or_else(|_| "2.5".into());
        for (name, design, _) in texts().iter().filter(|(name, ..)| name.contains(std::env::var("ONLY").unwrap_or_default().as_str())) {
            for (mode, bound) in [("main", "0"), ("branch", bound.as_str())] {
                let plan = in_place(&bounded(design, bound)).plan.unwrap();
                jumps(name, mode, &plan);
                if let Ok(glyph) = std::env::var("GLYPH") {
                    let bounded = bounded(design, bound);
                    let (made, said) = stitchcraft_engine::auto::digitized(&bounded, &Budget::DEFAULT);
                    for element in made.iter().filter(|e| e.id.as_str().split(['#', '~']).next() == Some(glyph.as_str())) {
                        let kind = match &element.shape {
                            stitchcraft_engine::design::Shape::Fill { .. } => "fill",
                            stitchcraft_engine::design::Shape::Stroke { .. } if element.params.get("satin_column") == Some("true") => "satin",
                            _ => "run",
                        };
                        println!("PART\t{mode}\t{}\t{kind}\teven={:?}", element.id, element.params.get("even_zigzag"));
                    }
                    for d in said.iter().filter(|d| d.code.id().starts_with("SC-W113")) {
                        println!("SAID\t{mode}\t{}", d.message);
                    }
                }
            }
        }
        return;
    }
    if std::env::var("PROBE").unwrap_or_default().contains("division") {
        division();
    }
    let which = std::env::var("PROBE").unwrap_or_default();
    let mut all = Vec::new();
    if which.contains("columns") {
        all.extend(columns());
    }
    if which.contains("texts") {
        all.extend(texts());
    }
    if which.contains("pictures") {
        let mut made = vec![pictures::stripes()];
        for trace in [Trace::Abutting, Trace::Stacked] {
            made.extend([pictures::badge(trace), pictures::badges(trace), pictures::emblem(trace), pictures::button(trace), pictures::marked(trace)]);
        }
        for picture in made {
            all.push((picture.name.clone(), design(picture.elements), None));
        }
        all.push(("pear".into(), pictures::pear(), None));
        all.push(("lettered-patch".into(), pictures::lettered_patch(), None));
        all.extend(pictures::dogs().into_iter().map(|(name, design)| (name, design, None)));
    }
    if which.contains("fixtures") {
        all.extend(fixtures());
    }
    if which.contains("sheets") {
        for sheet in SHEETS {
            if let Some(Ok(design)) = sheet.design() {
                all.push((sheet.id.to_string(), design, None));
            }
        }
    }
    let only = std::env::var("ONLY").unwrap_or_default();
    for (name, design, column) in all.iter().filter(|(name, ..)| only.split(',').any(|o| name.contains(o))) {
        measure(name, design, *column);
    }
}
