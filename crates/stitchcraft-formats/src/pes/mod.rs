//! Brother PES, version 1: a small PES header followed by the PEC block the machine sews from.
//!
//! | Offset | Bytes | Content |
//! |---|---|---|
//! | 0 | 8 | `#PES0001` |
//! | 8 | 4 | offset of the PEC block (little-endian): 22 |
//! | 12 | 2 | hoop indicator: 0 = 100 × 100 mm, 1 = 130 × 180 mm |
//! | 14 | 8 | zero: no design-editor objects |
//! | 22 | … | the PEC block (the `pec` module) |
//!
//! Machines sew from the PEC block and find it through the offset at byte 8. The PES section between is
//! for design software (PE-Design); StitchCraft writes it without design-editor objects, a form other
//! writers use too. Version 1 can only say "100 × 100" or "130 × 180" about the hoop, the fields of the
//! reference PE800's 4 × 4 in and 5 × 7 in hoops. StitchCraft writes 1 for any design larger than
//! 100 × 100 mm. Test sheet TS-10 checks at machine checkpoint MC-1 that the machine takes a design filling
//! each hoop from such a file (`docs/src/design/formats.md`). A PES v6 writer with explicit hoop dimensions
//! follows only if it does not.

mod pec;
mod read;
mod thumbnail;

pub use read::decode;
pub(crate) use read::decode_up_to;

use stitchcraft_core::{Code, Diagnostic};
use stitchcraft_plan::Thread;
use stitchcraft_plan::palette::{Assigned, FAR, Palette};
use stitchcraft_plan::{FormatId, StitchPlan};

use crate::Encoded;
use crate::error::EncodeError;
use crate::lower::lower;

/// The offset of the PEC block.
const PEC_OFFSET: u32 = 22;
/// The largest design, in 0.1 mm, that the small-hoop indicator covers.
const SMALL_HOOP: i32 = 1000;

/// `plan` as a PES v1 file whose design name is `name`, with `SC-W0606` when different threads are written
/// as one Brother colour, and `SC-W0607` for each thread far from the Brother colour it is written as.
pub fn encode(plan: &StitchPlan, name: &str) -> Result<Encoded, EncodeError> {
    let format = FormatId::PesV1;
    let lowered = lower(plan, format.name())?;
    if lowered.changes() > format.max_color_changes() {
        return Err(EncodeError::TooManyColorChanges { format: format.name(), changes: lowered.changes(), max: format.max_color_changes() });
    }
    let palette = format.palette().map(|id| id.palette()).ok_or(EncodeError::NoPaletteMatch { palette: "PES" })?;
    let assigned = palette.assign(&lowered.entries).ok_or(EncodeError::NoPaletteMatch { palette: palette.name })?;
    let indices: Vec<u8> = assigned.entries.iter().map(|entry| entry.index).collect();
    let (min, max) = lowered.bounds;
    let large = i64::from(max.x) - i64::from(min.x) > i64::from(SMALL_HOOP) || i64::from(max.y) - i64::from(min.y) > i64::from(SMALL_HOOP);
    let pec = pec::block(&lowered, &indices, name)?;

    let mut out = Vec::with_capacity(22 + pec.len());
    out.extend_from_slice(b"#PES0001");
    out.extend_from_slice(&PEC_OFFSET.to_le_bytes());
    out.extend_from_slice(&u16::from(large).to_le_bytes());
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(&pec);
    let mut notes = shared(&assigned, palette);
    notes.extend(far(&lowered.entries, &assigned));
    Ok(Encoded { bytes: out, notes })
}

/// `SC-W0607` for each different thread of `threads` that `assigned` writes as an entry more than [`FAR`]
/// from it, in the order the threads first come.
fn far(threads: &[Thread], assigned: &Assigned) -> Vec<Diagnostic> {
    let mut said: Vec<&Thread> = Vec::new();
    let mut notes = Vec::new();
    for ((thread, entry), &difference) in threads.iter().zip(&assigned.entries).zip(&assigned.differences) {
        if difference <= FAR || said.contains(&thread) {
            continue;
        }
        said.push(thread);
        let named = thread.name.as_deref().map(|name| format!(" \"{name}\"")).unwrap_or_default();
        let message = format!(
            "The thread {}{named} is written as Brother colour {} \"{}\", {difference:.1} from it by CIEDE2000, more than {FAR:.0}: the machine's screen shows another colour than the thread's. Thread it by the thread's own colour, which StitchCraft's lists and previews show.",
            thread.color, entry.index, entry.name
        );
        notes.push(Diagnostic::new(Code::ThreadFarFromColor, message));
    }
    notes
}

/// `SC-W0606` when `assigned` writes different threads as one entry of `palette`.
fn shared(assigned: &Assigned, palette: &Palette) -> Vec<Diagnostic> {
    let have = match assigned.shared {
        0 => return Vec::new(),
        1 => "has",
        _ => "have",
    };
    let colors = palette.entries.iter().filter(|entry| entry.matchable).count();
    let message = format!(
        "{} of the design's {} different threads {have} the Brother colour of another thread: a PES file names each thread by one of the {colors} Brother thread colours, so the machine shows one colour for different threads.",
        assigned.shared, assigned.threads
    );
    vec![Diagnostic::new(Code::ThreadsShareColor, message)]
}
