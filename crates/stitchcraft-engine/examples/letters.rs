//! Plans small text whose letters sew as rows, for `cargo xtask perf`, which builds this in release: each piece of
//! a letter chooses its way from the letter before to the next (`REQ-FONT-070`), which costs planning time. Glyphs built in code,
//! 3 letters 3 mm tall in strokes 0.4 mm wide, as a font file's glyphs are set.
//!
//! `letters RUNS [off]` plans once to warm up, then `RUNS` times each of 2 loads, and prints each median time in
//! milliseconds: a text of 406 letters in 14 lines, and 60 words of 4 letters each planned alone, as a corpus of
//! short texts is. `letters 0` plans each once, for valgrind's callgrind to count the instructions in `plan`
//! below. `off` turns `auto_rows_onward` off, as every piece sewed before M13.104.

// A binary prints what it measured, which library code never may (clippy.toml).
#![allow(clippy::print_stdout, clippy::print_stderr)]

mod timing;

use std::process::ExitCode;
use std::sync::Arc;

use stitchcraft_core::{Budget, ElementId, Point};
use stitchcraft_engine::auto::{NARROW_ROWS, ROWS_ONWARD};
use stitchcraft_engine::design::{Design, DesignSettings, Element, FillRule, Frame, Hints, Lettered, Path, Segment, Shape, Subpath};
use stitchcraft_engine::{PlanOutcome, plan};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Thread};

/// The letters, each a ring in its frame, on its baseline, y down: an `n`, a `u` and a zigzag like an `s`.
const LETTERS: [&[(f64, f64)]; 3] = [
    &[(0.0, 0.0), (0.4, 0.0), (0.4, -2.6), (1.6, -2.6), (1.6, 0.0), (2.0, 0.0), (2.0, -3.0), (0.0, -3.0)],
    &[(0.0, -3.0), (0.4, -3.0), (0.4, -0.4), (1.6, -0.4), (1.6, -3.0), (2.0, -3.0), (2.0, 0.0), (0.0, 0.0)],
    &[
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, -1.7),
        (0.4, -1.7),
        (0.4, -2.6),
        (2.0, -2.6),
        (2.0, -3.0),
        (0.0, -3.0),
        (0.0, -1.3),
        (1.6, -1.3),
        (1.6, -0.4),
        (0.0, -0.4),
    ],
];

/// How far the pen moves for a letter, in millimetres: 0.9 mm between letters.
const ADVANCE: f64 = 2.9;
/// How far apart the lines are, in millimetres.
const LINE: f64 = 6.0;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap_or(Point::ORIGIN)
}

/// The glyph `id`, letter `kind` of [`LETTERS`], its pen point at (`x`, `y`), with `auto_rows_onward` `onward`.
fn glyph(id: &str, kind: usize, (x, y): (f64, f64), onward: &str) -> Option<Element> {
    let ring = LETTERS.get(kind % LETTERS.len())?;
    let (first, rest) = ring.split_first()?;
    let outline = Path {
        subpaths: vec![Subpath { start: p(first.0, first.1), segments: rest.iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(), closed: true }],
    };
    let frame = Frame::new(p(x, y), [1.0, 0.0], Arc::new(outline.clone()))?;
    let path = Path {
        subpaths: outline
            .subpaths
            .iter()
            .map(|sub| Subpath {
                start: frame.place(sub.start),
                segments: sub
                    .segments
                    .iter()
                    .map(|s| match *s {
                        Segment::Line(q) => Segment::Line(frame.place(q)),
                        other => other,
                    })
                    .collect(),
                closed: true,
            })
            .collect(),
    };
    Some(Element {
        id: ElementId::new(id).ok()?,
        name: Some(id.to_string()),
        shape: Shape::Fill { path, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        params: [(NARROW_ROWS, "true"), (ROWS_ONWARD, onward)].into_iter().collect(),
        automatic: true,
        lettered: Some(Lettered::Glyph(frame)),
        hints: Hints::default(),
        clips: Vec::new(),
    })
}

/// A text of `lines` lines of `per` letters, the letters in turn, starting at the letter `from`.
fn text(lines: usize, per: usize, from: usize, onward: &str) -> Option<Design> {
    let mut glyphs = Vec::new();
    for line in 0..lines {
        for n in 0..per {
            #[allow(clippy::cast_precision_loss)]
            let at = (ADVANCE * n as f64, LINE * line as f64);
            glyphs.push(glyph(&format!("g{line}-{n}"), from + n * 7 / 3 + line, at, onward)?);
        }
    }
    Design::new(glyphs, DesignSettings::default()).ok()
}

/// The loads: the text of 406 letters, and the 60 words of 4.
fn loads(onward: &str) -> Option<(Design, Vec<Design>)> {
    let words = (0..60).map(|k| text(1, 4, k, onward)).collect::<Option<Vec<_>>>()?;
    Some((text(14, 29, 0, onward)?, words))
}

/// One plan of the text, and one of each word. Callgrind counts its instructions by its name, `letters::plan`,
/// which a rename would lose (`xtask/src/perf.rs`), so it is never inlined into its callers.
#[inline(never)]
fn plan_all((text, words): &(Design, Vec<Design>)) -> (PlanOutcome, usize) {
    let sewn = words.iter().filter(|word| plan(word, REFERENCE, &Budget::DEFAULT).plan.is_some()).count();
    (plan(text, REFERENCE, &Budget::DEFAULT), sewn)
}

// An example program reads its arguments.
#[allow(clippy::disallowed_methods)]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let Some(runs) = args.get(1).and_then(|runs| runs.parse::<usize>().ok()) else {
        eprintln!("usage: letters RUNS [off], a whole number of plans to time");
        return ExitCode::FAILURE;
    };
    let onward = if args.get(2).is_some_and(|word| word == "off") { "false" } else { "true" };
    let Some(loads) = loads(onward) else {
        eprintln!("the letters can't be set");
        return ExitCode::FAILURE;
    };
    let (outcome, words) = plan_all(&loads);
    let Some(sewn) = outcome.plan else {
        eprintln!("the text does not plan");
        return ExitCode::FAILURE;
    };
    let stitches = sewn.stats().stitches;
    if runs == 0 {
        println!("{stitches} stitches, {words} words");
        return ExitCode::SUCCESS;
    }
    let text = timing::median_ms(runs, || plan(&loads.0, REFERENCE, &Budget::DEFAULT));
    let each = timing::median_ms(runs, || loads.1.iter().filter(|word| plan(word, REFERENCE, &Budget::DEFAULT).plan.is_some()).count());
    println!("median {text:.1} ms, {stitches} stitches");
    println!("median {each:.1} ms, {words} words");
    ExitCode::SUCCESS
}
