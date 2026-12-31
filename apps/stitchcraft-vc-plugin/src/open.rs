//! The Embroidery Files importer: File › Open and File › Place read a machine file, such as a design that a person bought, and
//! its stitches come into VectorCraft as lines that sew as the file had them (`REQ-VC-043`).
//!
//! **What it makes.** Each stretch of stitches between 2 cuts of the thread is an object, in sewing order from the bottom. It has a
//! line for each run of stitches between 2 jumps, an anchor where the needle goes down each time, and a stroke in the thread's
//! colour. It carries StitchCraft Stroke's record with Manual stitch and [`KEEP_STITCHES`], so its shortest stitches, which are its knots,
//! sew too. The cut after it is its Trim after, and a stop its Stop after. A person can move it, turn it, give it another thread, or
//! draw beside it, and any exporter then writes both.
//!
//! **Why lines and not fills.** A machine file holds needle points and nothing of the shapes they came from. Making fills and satins
//! of them again would be a guess, and would sew otherwise than the design a person paid for.
//!
//! **Threads.** An object is in the thread the file names, by its colour, and named for it. A DST file names none, so its threads
//! are in made-up colours and `SC-W0604` says so. 2 threads of one colour in a row are one thread to an exporter, so the object
//! before the change stops the machine, as the change did.
//!
//! **What stays behind.** A needle hole alone between 2 jumps lays no thread, and VectorCraft draws no path of one anchor, so it is left
//! out and `SC-I0826` counts them. A file that can't be read is declined with the reader's own error.
//!
//! **What it needs.** VectorCraft has importers from 0.25, and admits the record only while StitchCraft Stroke is installed.

use serde::Serialize;
use serde_json::{Map, Value, json};
use stitchcraft_core::{Code, Diagnostic, Mm, Point};
use stitchcraft_engine::common::{STOP_AFTER, TRIM_AFTER};
use stitchcraft_engine::design::{Cap, Join, Path, Segment, Subpath};
use stitchcraft_engine::generate::KEEP_STITCHES;
use stitchcraft_formats::Decoded;
use stitchcraft_params::{Family, StitchType};
use stitchcraft_plan::{ColorBlock, StitchKind, Thread};
use stitchcraft_vectorcraft::effect_error;
use stitchcraft_vectorcraft::filter::{Out, Record, solid, stroke};

use crate::effect::RunError;
use crate::export::warnings;

/// The importer's name: its module's, and its plug-in id's last part.
pub const OPEN: &str = "open";

/// How wide its lines are drawn, in millimetres: as wide as embroidery thread, which is what they are.
const THREAD: Mm = Mm::from_tenths(4);

/// The importer's run on `input`, the file's bytes: its stitches as objects, or why it can't be read.
pub fn run(input: &[u8]) -> Result<Vec<u8>, RunError> {
    /// An importer's output (VectorCraft's `crates/plugins/src/import.rs`).
    #[derive(Serialize)]
    struct Opened {
        objects: Vec<Out>,
        warnings: Vec<String>,
    }
    let decoded = match stitchcraft_formats::decode(input) {
        Ok(decoded) => decoded,
        Err(why) => return Ok(effect_error(&why.diagnostic())),
    };
    let (objects, alone) = objects(&decoded);
    if objects.is_empty() {
        return Ok(effect_error(&Diagnostic::new(Code::NothingToStitch, format!("This {} file has no stitches.", decoded.format))));
    }
    let mut said: Vec<Diagnostic> = decoded.unknown_colors().into_iter().collect();
    said.extend(holes_alone(alone));
    let warnings = decoded.warnings.iter().cloned().chain(warnings(&said)).collect();
    serde_json::to_vec(&Opened { objects, warnings }).map_err(|_| RunError::Encode)
}

/// `SC-I0826` when `alone` needle holes lie alone between 2 jumps.
fn holes_alone(alone: usize) -> Option<Diagnostic> {
    let (holes, left) = match alone {
        0 => return None,
        1 => ("1 needle hole lies".to_string(), "is"),
        _ => (format!("{alone} needle holes lie"), "are"),
    };
    Some(Diagnostic::new(Code::VcHolesAlone, format!("{holes} alone between 2 jumps, where no thread is laid, and {left} left out.")))
}

/// What ends a stretch of stitches between 2 cuts of the thread.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct End {
    trim: bool,
    stop: bool,
}

/// A stretch of stitches in one thread, up to where the thread is cut, the machine stops or the thread changes.
#[derive(Debug, Default)]
struct Stretch {
    /// Its runs, each the needle points between 2 jumps.
    runs: Vec<Vec<Point>>,
    end: End,
}

impl Stretch {
    /// Its runs as the lines of a path.
    fn path(&self) -> Path {
        let line = |run: &Vec<Point>| {
            let (start, rest) = run.split_first()?;
            Some(Subpath { start: *start, segments: rest.iter().copied().map(Segment::Line).collect(), closed: false })
        };
        Path { subpaths: self.runs.iter().filter_map(line).collect() }
    }
}

/// The objects `decoded`'s stitches are drawn as, bottom first, and how many of its needle holes lie alone between 2 jumps.
fn objects(decoded: &Decoded) -> (Vec<Out>, usize) {
    let mut alone = 0;
    let blocks: Vec<(&Thread, Vec<Stretch>)> =
        decoded.plan.blocks.iter().map(|block| (&block.thread, stretches(block, &mut alone))).filter(|(_, sewn)| !sewn.is_empty()).collect();
    let mut objects = Vec::new();
    for (place, (thread, sewn)) in blocks.iter().enumerate() {
        // The machine stops for the next thread, which an exporter would join with this one if it looks the same.
        let next = blocks.get(place + 1).is_some_and(|(next, _)| next.color == thread.color);
        let paint = solid(thread.color);
        for (part, stretch) in (1..).zip(sewn) {
            let stop = stretch.end.stop || (next && part == sewn.len());
            let mut params = Map::from_iter([
                (Family::Stroke.method_param().to_string(), json!(StitchType::ManualStitch.id())),
                (KEEP_STITCHES.to_string(), json!(true)),
            ]);
            params.extend(
                [(TRIM_AFTER, stretch.end.trim), (STOP_AFTER, stop)]
                    .into_iter()
                    .filter(|(_, set)| *set)
                    .map(|(key, _)| (key.to_string(), Value::Bool(true))),
            );
            let path = stretch.path();
            let several = path.subpaths.len() > 1;
            objects.push(
                Out::default()
                    .with_path(&path, several)
                    .with_strokes(vec![stroke(&paint, THREAD, Join::Round, Cap::Round)])
                    .with_effects(vec![Record::ours(Family::Stroke.id(), &params)])
                    .with_name(name(thread, part, sewn.len())),
            );
        }
    }
    (objects, alone)
}

/// The name of part `part` of `of` in `thread`: the thread's, with a number when there are several.
fn name(thread: &Thread, part: usize, of: usize) -> String {
    let thread = thread.name.as_deref().unwrap_or("Thread");
    if of > 1 { format!("{thread}, part {part}") } else { thread.to_string() }
}

/// The stretches of `block`'s stitches between 2 cuts of the thread, each of a stitch at least. Needle holes alone between 2 jumps are
/// counted in `alone`.
fn stretches(block: &ColorBlock, alone: &mut usize) -> Vec<Stretch> {
    let mut all: Vec<Stretch> = Vec::new();
    let (mut open, mut run) = (Stretch::default(), Vec::new());
    let mut ended = |open: &mut Stretch, run: &mut Vec<Point>| match run.len() {
        0 => {}
        1 => {
            *alone += 1;
            run.clear();
        }
        _ => open.runs.push(std::mem::take(run)),
    };
    for stitch in &block.stitches {
        if stitch.kind == StitchKind::Normal {
            run.push(stitch.at);
            continue;
        }
        ended(&mut open, &mut run);
        let end = match stitch.kind {
            StitchKind::Normal | StitchKind::Jump => continue,
            StitchKind::Trim => End { trim: true, stop: false },
            StitchKind::Stop => End { trim: false, stop: true },
        };
        if !open.runs.is_empty() {
            all.push(std::mem::take(&mut open));
        }
        // A stop after a trim ends the stretch the trim ended.
        if let Some(last) = all.last_mut() {
            last.end = End { trim: last.end.trim || end.trim, stop: last.end.stop || end.stop };
        }
    }
    ended(&mut open, &mut run);
    if !open.runs.is_empty() {
        all.push(open);
    }
    all
}

#[cfg(test)]
mod tests;
