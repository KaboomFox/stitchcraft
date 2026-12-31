//! Melco EXP: the format of Melco's machines, which BERNINA's home machines call their own.
//!
//! **Sources.** The layout is as pyembroidery (MIT) reads and writes it. The code here is our own. A file has records and nothing else: no
//! header, no name, no colours, no hoop and no end.
//!
//! | Bytes | Record |
//! |---|---|
//! | `x y` | a stitch, 2 signed bytes, right and **up** in 0.1 mm, of at most 127 |
//! | `80 04 x y` | a jump |
//! | `80 01 x y` | the next thread, and a move, of 0 in the files we write. A stop is the same, as in DST |
//! | `80 80 07 00` | a trim |
//!
//! A first byte of 0x80 would be a move of -128, which no writer makes, so it starts a command.
//!
//! **How it is told apart.** Nothing at its start says what the file is. So `is_exp` takes a file for EXP when every record of it is one of
//! these and one of them is a command. Text has no such bytes, and in any other file a byte of 0x80 is soon followed by something else.
//! [`encode`] puts a jump to nowhere at the start of a design that has no command, so that it is told apart too.
//!
//! **Threads** are made up when a file is read, as for DST (`decode.rs`).

use stitchcraft_plan::{FormatId, StitchPlan};

use crate::Encoded;
use crate::decode::{Decoded, MAX_RECORDS, Recorder, placeholder};
use crate::error::{DecodeError, EncodeError};
use crate::lower::{Op, lower, split};
use crate::quantize::Delta;

/// The largest move one record makes along an axis.
pub const RECORD_LIMIT: i32 = 127;
/// What a command's first byte is, which no move is.
const COMMAND: u8 = 0x80;
const COLOR_CHANGE: u8 = 0x01;
const JUMP: u8 = 0x04;
const TRIM: u8 = 0x80;
/// What follows a trim, in every file the sources know.
const AFTER_TRIM: [u8; 2] = [0x07, 0x00];

const FORMAT: &str = "EXP";

/// `plan` as an EXP file.
pub fn encode(plan: &StitchPlan) -> Result<Encoded, EncodeError> {
    let format = FormatId::Exp;
    let lowered = lower(plan, format.name())?;
    if lowered.changes() > format.max_color_changes() {
        return Err(EncodeError::TooManyColorChanges { format: format.name(), changes: lowered.changes(), max: format.max_color_changes() });
    }
    let mut bytes = Vec::new();
    let mut commands = 0_usize;
    let mut record = |command: Option<u8>, after: [u8; 2]| {
        if let Some(command) = command {
            bytes.extend([COMMAND, command]);
            commands += 1;
        }
        bytes.extend(after);
    };
    let moved = |delta: Delta| [delta.dx, -delta.dy].map(|d| i8::try_from(d).unwrap_or_default().to_le_bytes()[0]);
    for op in &lowered.ops {
        match *op {
            Op::Stitch(delta) => {
                let pieces = split(delta, RECORD_LIMIT);
                let last = pieces.len().saturating_sub(1);
                for (i, piece) in pieces.enumerate() {
                    record((i < last).then_some(JUMP), moved(piece));
                }
            }
            // A jump that goes nowhere is a no-op.
            Op::Jump(delta) if delta == Delta::ZERO => {}
            Op::Jump(delta) => split(delta, RECORD_LIMIT).for_each(|piece| record(Some(JUMP), moved(piece))),
            Op::Trim => record(Some(TRIM), AFTER_TRIM),
            Op::Stop | Op::ColorChange => record(Some(COLOR_CHANGE), [0, 0]),
            Op::End => {}
        }
    }
    if commands == 0 {
        bytes.splice(0..0, [COMMAND, JUMP, 0, 0]);
    }
    Ok(Encoded { bytes, notes: Vec::new() })
}

/// A record as it is in a file: a command, if it is one, and the 2 bytes of its move.
struct Record {
    command: Option<u8>,
    after: [u8; 2],
}

/// The next record of `rest`, which goes on after it; nothing at the end.
fn next(rest: &mut &[u8]) -> Option<Result<Record, DecodeError>> {
    if rest.is_empty() {
        return None;
    }
    let mut two = || {
        let (two, after) = rest.split_first_chunk::<2>()?;
        *rest = after;
        Some(*two)
    };
    let read = match two() {
        Some([COMMAND, command]) => two().map(|after| Record { command: Some(command), after }),
        moved => moved.map(|after| Record { command: None, after }),
    };
    Some(read.ok_or(DecodeError::Truncated { part: "EXP records" }))
}

/// Whether `bytes` are an EXP file's (module docs).
pub(crate) fn is_exp(bytes: &[u8]) -> bool {
    let (mut rest, mut commands) = (bytes, false);
    while let Some(record) = next(&mut rest) {
        match record {
            Ok(Record { command: None, .. }) => {}
            Ok(Record { command: Some(COLOR_CHANGE | JUMP | TRIM), .. }) => commands = true,
            _ => return false,
        }
    }
    commands
}

/// Reads an EXP file of at most [`MAX_RECORDS`] records.
pub fn decode(bytes: &[u8]) -> Result<Decoded, DecodeError> {
    decode_up_to(bytes, MAX_RECORDS)
}

/// Reads an EXP file of at most `max` records.
pub(crate) fn decode_up_to(bytes: &[u8], max: usize) -> Result<Decoded, DecodeError> {
    let mut blocks = 1;
    let mut recorder = Recorder::new(placeholder(blocks), max);
    let mut rest = bytes;
    while let Some(record) = next(&mut rest) {
        let Record { command, after: [right, up] } = record?;
        let delta = Delta { dx: i32::from(i8::from_le_bytes([right])), dy: -i32::from(i8::from_le_bytes([up])) };
        match command {
            None => recorder.stitch(delta)?,
            Some(JUMP) => recorder.jump(delta)?,
            Some(TRIM) => recorder.trim()?,
            Some(COLOR_CHANGE) => {
                blocks += 1;
                recorder.change_thread(placeholder(blocks))?;
                if delta != Delta::ZERO {
                    recorder.jump(delta)?;
                }
            }
            Some(byte) => return Err(DecodeError::BadRecord { format: FORMAT, at: bytes.len() - rest.len() - 3, byte }),
        }
    }
    Ok(Decoded { format: FORMAT.to_string(), palette: None, colors: false, name: String::new(), plan: recorder.finish(), warnings: Vec::new() })
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Point;
    use stitchcraft_plan::{PlanBuilder, Provenance, Rgb, Role, StitchKind, Thread};

    use super::*;

    const TOP: Provenance = Provenance::plan(Role::Top);

    fn at(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    fn builder() -> PlanBuilder {
        PlanBuilder::new(Thread::new(Rgb::new(255, 0, 0)))
    }

    #[test]
    fn req_fmt_019_an_exp_file_is_the_records_and_nothing_else() {
        let mut plan = builder();
        plan.stitch(at(0.0, 0.0), TOP);
        plan.stitch(at(3.0, -2.0), TOP);
        plan.trim(None);
        plan.jump(at(-20.0, 0.0), TOP);
        plan.jump(at(-20.0, 0.0), TOP);
        plan.stitch(at(-20.0, 0.0), TOP);
        plan.stop(None);
        plan.stitch(at(-20.0, 1.0), TOP);
        plan.change_thread(Thread::new(Rgb::new(255, 255, 255)));
        plan.stitch(at(5.4, 1.0), TOP);
        plan.stitch(at(5.4, 1.0), TOP);
        let bytes = encode(&plan.finish()).unwrap().bytes;
        let red = [0, 0, 30, 20, 0x80, 0x80, 7, 0, 0x80, 4, 0x8D, 0xF6, 0x80, 4, 0x8D, 0xF6, 0, 0];
        // The stop and the thread are one record. 25.4 mm are 2 records, of which the last sews.
        let rest = [0x80, 1, 0, 0, 0, 0xF6, 0x80, 1, 0, 0, 0x80, 4, 127, 0, 127, 0, 0, 0];
        assert_eq!(bytes, [red.as_slice(), rest.as_slice()].concat());

        let back = decode(&bytes).unwrap();
        assert_eq!((back.format.as_str(), back.palette, back.name.as_str(), back.warnings.len()), ("EXP", None, "", 0));
        let names: Vec<_> = back.plan.blocks.iter().map(|block| block.thread.name.clone().unwrap()).collect();
        assert_eq!(names, ["thread 1", "thread 2", "thread 3"]);
    }

    #[test]
    fn req_fmt_019_a_design_without_a_command_is_told_apart_too() {
        let mut plan = builder();
        plan.stitch(at(1.0, 0.0), TOP);
        plan.stitch(at(2.0, 0.0), TOP);
        let bytes = encode(&plan.finish()).unwrap().bytes;
        assert_eq!(bytes, [0x80, 4, 0, 0, 10, 0, 10, 0]);
        assert!(is_exp(&bytes) && !is_exp(&bytes[4..]));
    }

    #[test]
    fn req_fmt_019_a_thread_change_may_move() {
        let read = decode(&[10, 0, 0x80, 1, 7, 0xFF, 1, 1]).unwrap();
        let said: Vec<_> = read.plan.stitches().map(|s| (s.kind, s.at.to_tenths().unwrap())).collect();
        assert_eq!(said, [(StitchKind::Normal, (10, 0)), (StitchKind::Jump, (17, 1)), (StitchKind::Normal, (18, 0))]);
        assert_eq!(read.plan.blocks.len(), 2);
    }

    #[test]
    fn req_fmt_019_a_file_of_another_kind_is_no_exp_file() {
        for other in [
            &b""[..],
            b"A design for the quilt, 3 by 4 inches",
            "Grüße aus der Nähstube – “Rose”".as_bytes(),
            b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR",
            // A command cut short, one that isn't known, and half a stitch.
            &[1, 1, 0x80, 4],
            &[1, 1, 0x80, 4, 1],
            &[1, 1, 0x80, 2, 1, 1],
            &[0x80, 4, 1, 1, 1],
        ] {
            assert!(!is_exp(other) && crate::decode(other) == Err(DecodeError::UnknownFormat), "{other:?}");
        }
        assert!(matches!(decode(&[1, 1, 0x80, 2, 1, 1]), Err(DecodeError::BadRecord { byte: 2, at: 3, format: "EXP" })));
        assert!(matches!(decode(&[1, 1, 0x80, 2, 1, 1, 1, 1]), Err(DecodeError::BadRecord { at: 3, .. })), "with a stitch after it");
        assert_eq!(decode(&[1, 1, 0x80, 4, 1]), Err(DecodeError::Truncated { part: "EXP records" }));
        assert_eq!(decode_up_to(&[1, 1, 1, 1], 1), Err(DecodeError::TooLong { max: 1 }));
    }

    #[test]
    fn req_fmt_019_an_exp_file_takes_as_many_threads_as_the_format_and_no_more() {
        let stopped = |stops: usize| {
            let mut plan = builder();
            plan.stitch(at(0.0, 0.0), TOP);
            for _ in 0..stops {
                plan.stop(None);
                plan.stitch(at(1.0, 0.0), TOP);
            }
            encode(&plan.finish())
        };
        let max = FormatId::Exp.max_color_changes();
        assert!(stopped(max).is_ok());
        assert_eq!(stopped(max + 1).unwrap_err(), EncodeError::TooManyColorChanges { format: "EXP", changes: max + 1, max });
    }
}
