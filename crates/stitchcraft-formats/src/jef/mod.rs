//! Janome JEF: the format of Janome's home machines.
//!
//! **Sources.** Janome publishes none of it. The layout is as the EduTech Wiki and the KDE Liberty project describe it, and as
//! pyembroidery (MIT) reads and writes it, where they agree. The code here is our own. Numbers are little-endian, 4 bytes each:
//!
//! | At | Field |
//! |---|---|
//! | 0 | where the stitches start: 116 and 8 for each colour |
//! | 4 | 20, a flag nobody explains |
//! | 8 | the date and time, 14 digits, then 2 zero bytes. Ours is always the same: a design makes the same file on any day |
//! | 24 | the number of colours, a stop counted as one more |
//! | 28 | the length of the stitches in 2-byte steps, the end included |
//! | 32 | the hoop ([`HOOPS`]) |
//! | 36 | how far the design reaches left, up, right and down from the hoop's centre, in 0.1 mm |
//! | 52 | the room left on those sides in 4 hoops, 16 bytes each, or 4 times -1 where it doesn't fit |
//! | 116 | each colour's index in the [Janome palette](stitchcraft_plan::palette::JANOME), then 13 for each, the thread's kind |
//!
//! The stitches are 2 signed bytes each, right and **up** in 0.1 mm, of at most 127. A first byte of 0x80 starts a command: 0x01 is the
//! next colour and 0x02 a jump, each with a move after it, and 0x10 the end. A stop is a change to the same colour, as in PES.
//!
//! **Trims.** A jump that goes nowhere is a trim, on a machine a person has set to obey them. Such a machine may want several in a
//! row, 3 as pyembroidery writes them, so a trim is [`JUMPS_FOR_TRIM`] of them. A machine that isn't set so moves nowhere.
//!
//! **Hoops.** The sources know 5 hoops, the largest of 200 × 200 mm. How a file names a larger one isn't known, so a design that reaches out of
//! that hoop is refused (`SC-E0602`) rather than written with the name of one it hits.

mod read;

pub use read::decode;
pub(crate) use read::{decode_up_to, is_jef};
use stitchcraft_plan::{FormatId, StitchPlan};

use crate::Encoded;
use crate::error::EncodeError;
use crate::lower::{Op, lower, split};
use crate::quantize::{Delta, Units};

/// The largest move one record makes along an axis.
pub const RECORD_LIMIT: i32 = 127;
/// Jumps to nowhere in a row that make a trim (module docs).
pub const JUMPS_FOR_TRIM: usize = 3;
/// Where the colours start, and so the length of the header before them.
pub(crate) const HEADER_LEN: usize = 116;
/// The bytes each colour takes: its index, and its thread's kind.
pub(crate) const COLOR_LEN: usize = 8;
/// The hoops a file can name: the code, and its field in 0.1 mm, the smaller first.
pub const HOOPS: [(i32, i32, i32); 5] = [(1, 500, 500), (0, 1100, 1100), (3, 1260, 1100), (2, 1400, 2000), (4, 2000, 2000)];
/// The hoops whose room is told, in 0.1 mm: 110 × 110, 50 × 50, 140 × 200 and, as pyembroidery writes a person's own, 140 × 200 again.
const TOLD: [(i32, i32); 4] = [(1100, 1100), (500, 500), (1400, 2000), (1400, 2000)];
/// The date and time every file has.
const DATE: &[u8; 16] = b"20260101000000\0\0";
/// What a command's first byte is, which no move is.
pub(crate) const COMMAND: u8 = 0x80;
pub(crate) const COLOR_CHANGE: u8 = 0x01;
pub(crate) const JUMP: u8 = 0x02;
pub(crate) const END: u8 = 0x10;

/// `plan` as a JEF file. The format has no place for a name.
pub fn encode(plan: &StitchPlan) -> Result<Encoded, EncodeError> {
    let format = FormatId::Jef;
    let lowered = lower(plan, format.name())?;
    if lowered.changes() > format.max_color_changes() {
        return Err(EncodeError::TooManyColorChanges { format: format.name(), changes: lowered.changes(), max: format.max_color_changes() });
    }
    let palette = format.palette().ok_or(EncodeError::NoPaletteMatch { palette: "Janome" })?.palette();
    let colours = palette.assign_plan(plan).ok_or(EncodeError::NoPaletteMatch { palette: palette.name })?.entries;

    let mut stitches = Vec::new();
    let mut moving = |command: &[u8], delta: Delta| {
        stitches.extend_from_slice(command);
        stitches.extend([delta.dx, -delta.dy].map(|d| i8::try_from(d).unwrap_or_default().to_le_bytes()).as_flattened());
    };
    for op in &lowered.ops {
        match *op {
            Op::Stitch(delta) => {
                let pieces = split(delta, RECORD_LIMIT);
                let last = pieces.len().saturating_sub(1);
                for (i, piece) in pieces.enumerate() {
                    moving(if i < last { &[COMMAND, JUMP] } else { &[] }, piece);
                }
            }
            // A jump that goes nowhere would be a trim.
            Op::Jump(delta) if delta == Delta::ZERO => {}
            Op::Jump(delta) => split(delta, RECORD_LIMIT).for_each(|piece| moving(&[COMMAND, JUMP], piece)),
            Op::Trim => (0..JUMPS_FOR_TRIM).for_each(|_| moving(&[COMMAND, JUMP], Delta::ZERO)),
            Op::Stop | Op::ColorChange => moving(&[COMMAND, COLOR_CHANGE], Delta::ZERO),
            Op::End => {}
        }
    }
    stitches.extend([COMMAND, END]);

    let reach = reach(lowered.bounds);
    let hoop = HOOPS.iter().find(|(_, across, down)| room(reach, (*across, *down)).is_some()).ok_or_else(|| {
        let what = "a design that reaches out of a hoop of 200 × 200 mm, the largest hoop we know its name for,".to_string();
        EncodeError::TooLarge { format: format.name(), what }
    })?;
    let count = |n: usize, what: &str| i32::try_from(n).map_err(|_| EncodeError::TooLarge { format: format.name(), what: what.to_string() });
    let mut bytes = Vec::with_capacity(HEADER_LEN + colours.len() * COLOR_LEN + stitches.len());
    let mut say = |numbers: &[i32]| numbers.iter().for_each(|n| bytes.extend_from_slice(&n.to_le_bytes()));
    say(&[count(HEADER_LEN + colours.len() * COLOR_LEN, "the number of colours")?, 20]);
    bytes.extend_from_slice(DATE);
    let mut say = |numbers: &[i32]| numbers.iter().for_each(|n| bytes.extend_from_slice(&n.to_le_bytes()));
    say(&[count(colours.len(), "the number of colours")?, count(stitches.len() / 2, "the number of stitches")?, hoop.0]);
    say(&reach);
    TOLD.iter().for_each(|told| say(&room(reach, *told).unwrap_or([-1; 4])));
    colours.iter().for_each(|entry| say(&[i32::from(entry.index)]));
    colours.iter().for_each(|_| say(&[13]));
    bytes.extend(stitches);
    Ok(Encoded { bytes, notes: Vec::new() })
}

/// How far a design with the extremes `bounds` reaches left, up, right and down from the hoop's centre: 0 where it doesn't come to it.
fn reach((min, max): (Units, Units)) -> [i32; 4] {
    [-min.x, -min.y, max.x, max.y].map(|side| side.max(0))
}

/// The room a hoop of `across` by `down` leaves on each side of a design that reaches `reach`, or nothing when it reaches out of it.
fn room(reach: [i32; 4], (across, down): (i32, i32)) -> Option<[i32; 4]> {
    let [left, up, right, below] = reach;
    let room = [across / 2 - left, down / 2 - up, across / 2 - right, down / 2 - below];
    room.iter().all(|side| *side >= 0).then_some(room)
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Point;
    use stitchcraft_plan::palette::JANOME;
    use stitchcraft_plan::{PlanBuilder, Provenance, Rgb, Role, StitchKind, Thread};

    use super::*;

    const TOP: Provenance = Provenance::plan(Role::Top);

    fn at(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    fn number(bytes: &[u8], at: usize) -> i32 {
        i32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }

    /// A red line, a trim, a jump, a stop and a white line.
    fn small() -> StitchPlan {
        let mut plan = PlanBuilder::new(Thread::new(Rgb::new(255, 0, 0)));
        plan.stitch(at(0.0, 0.0), TOP);
        plan.stitch(at(3.0, -2.0), TOP);
        plan.trim(None);
        plan.jump(at(-20.0, 0.0), TOP);
        plan.stitch(at(-20.0, 0.0), TOP);
        plan.stop(None);
        plan.stitch(at(-20.0, 1.0), TOP);
        plan.change_thread(Thread::new(Rgb::new(255, 255, 255)));
        plan.stitch(at(-19.0, 1.0), TOP);
        plan.finish()
    }

    #[test]
    fn req_fmt_017_a_jef_file_says_its_colours_its_hoop_and_its_stitches() {
        let bytes = encode(&small()).unwrap().bytes;
        let start = HEADER_LEN + 3 * COLOR_LEN;
        assert_eq!([0, 4, 24, 32].map(|field| number(&bytes, field)), [i32::try_from(start).unwrap(), 20, 3, 1], "3 colours in the 50 × 50 mm hoop");
        assert_eq!(&bytes[8..24], b"20260101000000\0\0");
        // Left, up, right and down, and the room in each hoop.
        assert_eq!([36, 40, 44, 48].map(|field| number(&bytes, field)), [200, 20, 30, 10]);
        assert_eq!([52, 56, 60, 64].map(|field| number(&bytes, field)), [350, 530, 520, 540]);
        // The stop is the red again.
        assert_eq!([116, 120, 124, 128, 132, 136].map(|field| number(&bytes, field)), [10, 10, 2, 13, 13, 13]);
        let nowhere = [0x80, 0x02, 0, 0];
        let red = [&[0, 0, 30, 20][..], &nowhere, &nowhere, &nowhere, &[0x80, 0x02, 0x8D, 0xF6, 0x80, 0x02, 0x8D, 0xF6, 0, 0]].concat();
        let rest = [0x80, 0x01, 0, 0, 0, 0xF6, 0x80, 0x01, 0, 0, 10, 0, 0x80, 0x10];
        assert_eq!(bytes[start..], [red, rest.to_vec()].concat());
        assert_eq!(number(&bytes, 28), i32::try_from((bytes.len() - start) / 2).unwrap());
    }

    #[test]
    fn req_fmt_017_a_jef_file_names_the_smallest_hoop_that_holds_the_design_and_none_larger_than_it_knows() {
        let hoop = |across: f64, down: f64| {
            let mut plan = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
            plan.jump(at(-across / 2.0, -down / 2.0), TOP);
            plan.stitch(at(across / 2.0, down / 2.0), TOP);
            encode(&plan.finish()).map(|encoded| number(&encoded.bytes, 32))
        };
        for (field, code) in
            [((50.0, 50.0), 1), ((50.2, 50.0), 0), ((110.2, 110.0), 3), ((110.0, 110.2), 2), ((140.2, 140.0), 4), ((200.0, 200.0), 4)]
        {
            assert_eq!(hoop(field.0, field.1), Ok(code), "{field:?}");
        }
        for (across, down) in [(200.2, 10.0), (10.0, 200.2)] {
            let refused = hoop(across, down).unwrap_err();
            assert!(refused.diagnostic().message.contains("200 × 200 mm"), "{refused}");
        }
    }

    #[test]
    fn req_fmt_017_a_jef_file_takes_as_many_threads_as_the_format_and_no_more() {
        let stopped = |stops: usize| {
            let mut plan = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
            plan.stitch(at(0.0, 0.0), TOP);
            for _ in 0..stops {
                plan.stop(None);
                plan.stitch(at(1.0, 0.0), TOP);
            }
            encode(&plan.finish())
        };
        let max = FormatId::Jef.max_color_changes();
        assert!(stopped(max).is_ok());
        for changes in [max + 1, max + 2] {
            assert_eq!(stopped(changes).unwrap_err(), EncodeError::TooManyColorChanges { format: "JEF", changes, max });
        }
    }

    #[test]
    fn req_fmt_017_a_jump_that_goes_nowhere_is_no_trim() {
        let bytes = |jumps: usize| {
            let mut plan = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
            plan.stitch(at(1.0, 0.0), TOP);
            (0..jumps).for_each(|_| plan.jump(at(1.0, 0.0), TOP));
            plan.stitch(at(2.0, 0.0), TOP);
            encode(&plan.finish()).unwrap().bytes
        };
        assert_eq!(bytes(3), bytes(0));
    }

    #[test]
    fn req_fmt_017_a_jef_file_reads_back_as_it_was_written() {
        let plan = small();
        let back = decode(&encode(&plan).unwrap().bytes).unwrap();
        assert_eq!((back.format.as_str(), back.palette, back.name.as_str()), ("JEF", FormatId::Jef.palette(), ""));
        assert!(back.warnings.is_empty(), "{:?}", back.warnings);
        let threads: Vec<_> = back.plan.blocks.iter().map(|block| JANOME.entry_of(&block.thread).map(|entry| entry.name)).collect();
        assert_eq!(threads, [Some("Red"), Some("White")]);
        let kinds = |plan: &StitchPlan| plan.stitches().filter(|s| s.kind != StitchKind::Jump).map(|s| (s.kind, s.at)).collect::<Vec<_>>();
        assert_eq!(kinds(&back.plan), kinds(&plan));
    }
}
