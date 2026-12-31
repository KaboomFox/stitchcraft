//! Reading machine files back into stitch plans.
//!
//! Every reader feeds the same `Recorder`, which turns machine events — a sewn move, a jump, a trim, a
//! stop, a thread change — into a [`StitchPlan`]. The recorder owns the limits every reader needs: at
//! most [`MAX_RECORDS`] records from a file of anyone's (the stitch budget's limit, so a hostile file
//! cannot exhaust memory) and positions within ±10 m. A file StitchCraft wrote is read back whole: its
//! records number no more than its bytes, and a plan within the stitch budget can have more records than
//! needle points (`crate::read_back`). Readers are literal: each record becomes one plan entry, so
//! `stitch inspect` shows what is in the file, not a cleaned-up version of it.

use stitchcraft_core::units::MACHINE_LIMIT;
use stitchcraft_core::{Budget, Code, Diagnostic, Point};
use stitchcraft_plan::{PaletteId, PlanBuilder, Provenance, Rgb, Role, StitchPlan, Thread};

use crate::error::DecodeError;
use crate::quantize::{Delta, Units};

/// The most records a reader accepts from a file of anyone's: the stitch budget of one design.
pub const MAX_RECORDS: usize = Budget::DEFAULT.max_stitches as usize;

/// A machine file, read.
#[derive(Clone, Debug, PartialEq)]
pub struct Decoded {
    /// The format and version, as people say it: `PES (#PES0001)`, `PEC`, `DST`, `EXP`.
    pub format: String,
    /// The palette the file's thread colours are indices into; `None` when the format has none.
    pub palette: Option<PaletteId>,
    /// Whether the file says its threads' colours. DST and EXP don't, and the plan's threads are placeholders.
    pub colors: bool,
    /// The design name stored in the file.
    pub name: String,
    /// The stitches, one plan entry per record.
    pub plan: StitchPlan,
    /// Things in the file that are unusual but readable (an unknown thread index, a bad thumbnail
    /// offset), in the order they were found.
    pub warnings: Vec<String>,
}

impl Decoded {
    /// `SC-W0604` when the format stores no thread colours, so that the plan's are made up.
    pub fn unknown_colors(&self) -> Option<Diagnostic> {
        (!self.colors).then(|| {
            Diagnostic::new(Code::ThreadColorsUnknown, format!("{} stores no thread colours, so the colours shown are made up.", self.format))
        })
    }
}

/// Builds a plan from machine events, enforcing the limits every reader needs.
pub(crate) struct Recorder {
    builder: PlanBuilder,
    at: Units,
    records: usize,
    /// The most records it takes.
    max: usize,
}

impl Recorder {
    /// A recorder whose first block is sewn with `thread`, the needle at the origin, that takes at most
    /// `max` records.
    pub fn new(thread: Thread, max: usize) -> Self {
        Recorder { builder: PlanBuilder::new(thread), at: Units::default(), records: 0, max }
    }

    /// The most records it takes.
    pub fn max(&self) -> usize {
        self.max
    }

    /// A sewn move.
    pub fn stitch(&mut self, delta: Delta) -> Result<(), DecodeError> {
        let at = self.advance(delta)?;
        self.builder.stitch(at, Provenance::plan(Role::Top));
        Ok(())
    }

    /// A move without sewing.
    pub fn jump(&mut self, delta: Delta) -> Result<(), DecodeError> {
        let at = self.advance(delta)?;
        self.builder.jump(at, Provenance::plan(Role::Travel));
        Ok(())
    }

    /// A trim where the needle is.
    pub fn trim(&mut self) -> Result<(), DecodeError> {
        self.count()?;
        self.builder.trim(None);
        Ok(())
    }

    /// A stop where the needle is.
    pub fn stop(&mut self) -> Result<(), DecodeError> {
        self.count()?;
        self.builder.stop(None);
        Ok(())
    }

    /// A change to `thread`.
    pub fn change_thread(&mut self, thread: Thread) -> Result<(), DecodeError> {
        self.count()?;
        self.builder.change_thread(thread);
        Ok(())
    }

    /// The plan read so far.
    pub fn finish(self) -> StitchPlan {
        self.builder.finish()
    }

    fn count(&mut self) -> Result<(), DecodeError> {
        self.records += 1;
        if self.records > self.max { Err(DecodeError::TooLong { max: self.max }) } else { Ok(()) }
    }

    fn advance(&mut self, delta: Delta) -> Result<Point, DecodeError> {
        self.count()?;
        let x = i64::from(self.at.x) + i64::from(delta.dx);
        let y = i64::from(self.at.y) + i64::from(delta.dy);
        let within = |v: i64| v.abs() <= i64::from(MACHINE_LIMIT);
        if !(within(x) && within(y)) {
            return Err(DecodeError::OutOfRange);
        }
        // Within ±MACHINE_LIMIT, so both fit an i32.
        self.at = Units { x: i32::try_from(x).map_err(|_| DecodeError::OutOfRange)?, y: i32::try_from(y).map_err(|_| DecodeError::OutOfRange)? };
        Ok(Point::from_tenths(self.at.x, self.at.y))
    }
}

/// The design name in a 16-byte label field: printable ASCII, trailing spaces removed.
pub(crate) fn label_text(field: &[u8]) -> String {
    field.iter().map(|&b| if (0x20..0x7F).contains(&b) { char::from(b) } else { '?' }).collect::<String>().trim_end().to_string()
}

/// The colours the blocks are shown in, one after the other: plain ones that are easy to tell apart on a light and on a dark page.
const SHOWN: [Rgb; 8] = [
    Rgb::new(200, 40, 40),
    Rgb::new(30, 80, 160),
    Rgb::new(235, 180, 40),
    Rgb::new(40, 130, 70),
    Rgb::new(130, 70, 150),
    Rgb::new(230, 120, 40),
    Rgb::new(60, 170, 180),
    Rgb::new(120, 80, 50),
];

/// The placeholder thread of block `n`, counted from 1 (DST and EXP store no colours).
pub(crate) fn placeholder(n: usize) -> Thread {
    let shown = SHOWN.get(n.saturating_sub(1) % SHOWN.len()).copied().unwrap_or(Rgb::new(0, 0, 0));
    Thread::named(shown, format!("thread {n}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_without_thread_colours_says_that_they_are_made_up() {
        let read = |colors: bool| Decoded {
            format: "EXP".to_string(),
            palette: None,
            colors,
            name: String::new(),
            plan: StitchPlan::default(),
            warnings: Vec::new(),
        };
        assert_eq!(read(false).unknown_colors().map(|said| said.code), Some(Code::ThreadColorsUnknown));
        assert_eq!(read(true).unknown_colors(), None);
    }

    #[test]
    fn req_fmt_018_neighbouring_threads_are_shown_in_colours_that_differ() {
        let shown: Vec<Thread> = (1..=20).map(placeholder).collect();
        assert!(shown.windows(8).all(|next| (1..8).all(|i| next[i..].iter().all(|thread| thread.color != next[i - 1].color))), "{shown:?}");
        assert!(shown.iter().all(|thread| thread.color != Rgb::new(0, 0, 0) && thread.color != Rgb::new(255, 255, 255)));
        assert_eq!((shown[8].color, shown[8].name.as_deref()), (shown[0].color, Some("thread 9")));
    }
}
