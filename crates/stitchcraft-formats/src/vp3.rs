//! Husqvarna Viking and PFAFF VP3: threads by colour and name, and stitches of any length.
//!
//! **Sources.** The layout is as pyembroidery (MIT) reads and writes it, with its notes on what other writers put. The code here is our own.
//! Numbers are big-endian. Lengths in the header are in 0.001 mm and stitches in 0.1 mm. The header's y is up and a stitch's is down.
//!
//! A file is `%vsm%`, a zero byte, a text, and one section in another. A section is `00 kind 00`, its length in 4 bytes, and what is in it:
//!
//! | Section | What is in it |
//! |---|---|
//! | 2, the file | a note, how far the design reaches right, up, left and down, the number of records, of threads and of designs, and each design |
//! | 3, a design | its middle, half its size on each side, its size, a note, a matrix that turns nothing, `xxPP`, a text, the number of threads, and each thread |
//! | 5, a thread | where the needle is, counted from the middle; colour, catalogue number, name and brand; how far the needle gets; its stitches |
//! | 1, stitches | `0A F6 00` and the records |
//!
//! | Bytes | Record |
//! |---|---|
//! | `x y` | a stitch, 2 signed bytes of at most 127 |
//! | `80 01 xx yy 80 02` | a longer one, 2 bytes each way |
//! | `80 03` | a trim |
//!
//! **There are no jumps.** The needle goes from one hole to the next in one record, however far, and a machine moves there without sewing
//! when it is more than [`LONGEST_SEWN`]. The thread lies the same. So a jump is a part of the stitch after it.
//!
//! **A stop** is the same thread again, as in PES. **The end** has a trim, as other writers put it, for a machine doesn't trim there by itself.

use stitchcraft_plan::palette::words;
use stitchcraft_plan::{FormatId, Rgb, StitchPlan, Thread};

use crate::Encoded;
use crate::decode::{Decoded, MAX_RECORDS, Recorder};
use crate::error::{DecodeError, EncodeError};
use crate::lower::{Op, lower};
use crate::quantize::{Delta, Units};

/// The longest stitch a machine sews, in 0.1 mm on each side. It moves over a longer one without sewing.
pub const LONGEST_SEWN: i32 = 255;
/// The largest move of a stitch in 2 bytes.
const SHORT: i32 = 127;
/// What a file starts with.
pub(crate) const MAGIC: &[u8; 6] = b"%vsm%\0";
/// The text every writer the sources know puts where a program's name would be.
const PRODUCED_BY: &str = "Produced by     Software Ltd";
const FILE: u8 = 2;
const DESIGN: u8 = 3;
const THREAD: u8 = 5;
const STITCHES: u8 = 1;
/// What the stitches start with.
const FIRST: [u8; 3] = [0x0A, 0xF6, 0x00];
const COMMAND: u8 = 0x80;
const LONG: u8 = 0x01;
const LONG_ENDS: u8 = 0x02;
const TRIM: u8 = 0x03;
/// The most letters of a thread's name that are written.
const NAME: usize = 60;

const FORMAT: &str = "VP3";

/// The records of one thread, from where the needle is to where it gets.
struct Block {
    from: Units,
    to: Units,
    records: Vec<u8>,
}

/// `plan` as a VP3 file. The format has no place for a name.
pub fn encode(plan: &StitchPlan) -> Result<Encoded, EncodeError> {
    let format = FormatId::Vp3;
    let lowered = lower(plan, format.name())?;
    let max = format.max_color_changes();
    if lowered.changes() > max {
        return Err(EncodeError::TooManyColorChanges { format: format.name(), changes: lowered.changes(), max });
    }
    let too_large = |what: &str| EncodeError::TooLarge { format: format.name(), what: what.to_string() };

    let (mut needle, mut down) = (Units::default(), Units::default());
    let mut block = Block { from: down, to: down, records: Vec::new() };
    let (mut blocks, mut records, mut cut) = (Vec::new(), 0_i32, false);
    for op in &lowered.ops {
        match *op {
            Op::Jump(delta) => needle = Units { x: needle.x + delta.dx, y: needle.y + delta.dy },
            Op::Stitch(delta) => {
                needle = Units { x: needle.x + delta.dx, y: needle.y + delta.dy };
                let moved = [needle.x - down.x, needle.y - down.y];
                if moved.iter().all(|side| side.abs() <= SHORT) {
                    block.records.extend(moved.map(|side| i8::try_from(side).unwrap_or_default().to_be_bytes()).as_flattened());
                } else {
                    let [x, y] = moved.map(i16::try_from);
                    let (Ok(x), Ok(y)) = (x, y) else { return Err(too_large("a move of more than 3.2 m")) };
                    block.records.extend([COMMAND, LONG]);
                    block.records.extend([x.to_be_bytes(), y.to_be_bytes()].as_flattened());
                    block.records.extend([COMMAND, LONG_ENDS]);
                }
                (down, block.to, cut) = (needle, needle, false);
                records += 1;
            }
            Op::Trim => {
                block.records.extend([COMMAND, TRIM]);
                cut = true;
                records += 1;
            }
            Op::Stop | Op::ColorChange => {
                blocks.push(std::mem::replace(&mut block, Block { from: down, to: down, records: Vec::new() }));
                cut = false;
            }
            Op::End => {
                if !cut {
                    block.records.extend([COMMAND, TRIM]);
                    records += 1;
                }
            }
        }
    }
    blocks.push(block);

    let mut bytes = MAGIC.to_vec();
    text(&mut bytes, PRODUCED_BY);
    let (min, max) = lowered.bounds;
    section(&mut bytes, FILE, |out| {
        text(out, "");
        numbers(out, &[max.x * 100, -min.y * 100, min.x * 100, -max.y * 100, records]);
        // The number of threads, a 12 nobody explains, and the number of designs.
        out.extend([0, u8::try_from(blocks.len()).map_err(|_| too_large("the number of threads"))?, 12, 0, 1]);
        section(out, DESIGN, |out| design(out, (min, max), &blocks, &lowered.entries, &too_large))
    })?;
    Ok(Encoded { bytes, notes: Vec::new() })
}

/// The design in `blocks` of the threads `threads`, which lies within the extremes `min` and `max`.
fn design(
    out: &mut Vec<u8>,
    (min, max): (Units, Units),
    blocks: &[Block],
    threads: &[Thread],
    too_large: &impl Fn(&str) -> EncodeError,
) -> Result<(), EncodeError> {
    // Halves of 0.1 mm are whole here.
    let middle = [(min.x + max.x) * 50, -(min.y + max.y) * 50];
    let size = [(max.x - min.x) * 100, (max.y - min.y) * 100];
    numbers(out, &middle);
    out.extend([0; 3]);
    let [across, down] = size.map(|side| side / 2);
    numbers(out, &[-across, across, -down, down]);
    numbers(out, &size);
    text(out, "");
    out.extend([100, 100]);
    numbers(out, &[4096, 0, 0, 4096]);
    out.extend(b"xxPP\x01\0");
    text(out, PRODUCED_BY);
    out.extend(u16::try_from(blocks.len()).map_err(|_| too_large("the number of threads"))?.to_be_bytes());
    for (Block { from, to, records }, thread) in blocks.iter().zip(threads) {
        section(out, THREAD, |out| {
            numbers(out, &[from.x * 100 - middle[0], -from.y * 100 - middle[1]]);
            let Rgb { r, g, b } = thread.color;
            // One colour that doesn't change along the thread, of no length told, and rayon of weight 40, as other writers put it.
            out.extend([1, 0, r, g, b, 0, 0, 0, 5, 40]);
            let name = thread.name.clone().unwrap_or_else(|| words(thread.color));
            for part in ["", &name.chars().take(NAME).collect::<String>(), ""] {
                out.extend(u16::try_from(part.len()).unwrap_or_default().to_be_bytes());
                out.extend(part.as_bytes());
            }
            numbers(out, &[(to.x - from.x) * 100, -(to.y - from.y) * 100]);
            section(out, STITCHES, |out| {
                out.extend(FIRST);
                out.extend(records);
                Ok(())
            })?;
            out.push(0);
            Ok(())
        })?;
    }
    Ok(())
}

fn numbers(out: &mut Vec<u8>, numbers: &[i32]) {
    numbers.iter().for_each(|number| out.extend(number.to_be_bytes()));
}

/// `text` as the header has one: its length in bytes, and 2 bytes a letter.
fn text(out: &mut Vec<u8>, text: &str) {
    let letters: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
    out.extend(u16::try_from(letters.len()).unwrap_or_default().to_be_bytes());
    out.extend(letters);
}

/// The section `kind`, with what `inside` writes in it.
fn section(out: &mut Vec<u8>, kind: u8, inside: impl FnOnce(&mut Vec<u8>) -> Result<(), EncodeError>) -> Result<(), EncodeError> {
    let mut held = Vec::new();
    inside(&mut held)?;
    let long = u32::try_from(held.len()).map_err(|_| EncodeError::TooLarge { format: FORMAT, what: "the number of stitches".to_string() })?;
    out.extend([0, kind, 0]);
    out.extend(long.to_be_bytes());
    out.extend(held);
    Ok(())
}

/// What is left to read of a file.
#[derive(Clone, Copy)]
struct Rest<'a>(&'a [u8]);

impl<'a> Rest<'a> {
    fn take(&mut self, count: usize, part: &'static str) -> Result<&'a [u8], DecodeError> {
        let (taken, rest) = self.0.split_at_checked(count).ok_or(DecodeError::Truncated { part })?;
        self.0 = rest;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self, part: &'static str) -> Result<[u8; N], DecodeError> {
        <[u8; N]>::try_from(self.take(N, part)?).map_err(|_| DecodeError::Truncated { part })
    }

    /// The bytes behind a length of 2 bytes.
    fn told(&mut self, part: &'static str) -> Result<&'a [u8], DecodeError> {
        let long = usize::from(u16::from_be_bytes(self.array(part)?));
        self.take(long, part)
    }

    /// A length of the header, in 0.001 mm.
    fn number(&mut self, part: &'static str) -> Result<i64, DecodeError> {
        Ok(i64::from(i32::from_be_bytes(self.array(part)?)))
    }
}

/// Reads a VP3 file of at most [`MAX_RECORDS`] records.
pub fn decode(bytes: &[u8]) -> Result<Decoded, DecodeError> {
    decode_up_to(bytes, MAX_RECORDS)
}

/// Reads a VP3 file of at most `max` records. Of several designs in one file it reads the first.
pub(crate) fn decode_up_to(bytes: &[u8], max: usize) -> Result<Decoded, DecodeError> {
    const HEADER: &str = "VP3 header";
    let mut rest = Rest(bytes.strip_prefix(MAGIC).ok_or(DecodeError::UnknownFormat)?);
    rest.told(HEADER)?;
    rest.take(7, HEADER)?;
    rest.told(HEADER)?;
    // Extents, records, threads; the number of designs; the start of the first.
    rest.take(24, HEADER)?;
    let [designs] = rest.array(HEADER)?;
    rest.take(7, HEADER)?;
    let middle = [rest.number(HEADER)?, rest.number(HEADER)?];
    rest.take(27, HEADER)?;
    rest.told(HEADER)?;
    rest.take(24, HEADER)?;
    rest.told(HEADER)?;
    let threads = u16::from_be_bytes(rest.array(HEADER)?);
    let mut warnings = Vec::new();
    if designs > 1 {
        warnings.push(format!("The file holds {designs} designs, and the first is read."));
    }

    let mut on: Option<(Thread, Recorder)> = None;
    let mut at = [0_i64; 2];
    // A trim waits for the next stitch, so that the one at the end, which cuts nothing that stays, is left out.
    let mut trims = 0_usize;
    for _ in 0..threads {
        const PART: &str = "VP3 thread";
        let [_, _, _, a, b, c, d] = rest.array(PART)?;
        let long = usize::try_from(u32::from_be_bytes([a, b, c, d])).map_err(|_| DecodeError::Truncated { part: PART })?;
        let mut block = Rest(rest.take(long, PART)?);
        let from = [block.number(PART)?, block.number(PART)?];
        let thread = thread(&mut block)?;
        block.take(15, PART)?;
        block.take(FIRST.len(), PART)?;

        let mut recorder = match on.take() {
            None => Recorder::new(thread.clone(), max),
            Some((before, mut recorder)) => {
                for _ in 0..std::mem::take(&mut trims) {
                    recorder.trim()?;
                }
                if before == thread {
                    recorder.stop()?;
                } else {
                    recorder.change_thread(thread.clone())?;
                }
                recorder
            }
        };
        // Where the block starts, y down, in 0.1 mm. The needle is there already in a file of ours.
        let start = [from[0] + middle[0], -(from[1] + middle[1])].map(|side| (side + side.signum() * 50) / 100);
        let away = [start[0] - at[0], start[1] - at[1]];
        let mut to_start = delta(away)?;
        at = start;
        let mut loose = true;
        let mut records = block.0;
        while let Some(([x, y], after)) = records.split_first_chunk::<2>() {
            records = after;
            let (moved, sewn) = match (*x, *y) {
                (COMMAND, LONG) => {
                    let Some(([a, b, c, d], after)) = records.split_first_chunk::<4>() else {
                        return Err(DecodeError::Truncated { part: "VP3 stitches" });
                    };
                    records = after.strip_prefix(&[COMMAND, LONG_ENDS]).unwrap_or(after);
                    let moved = [i16::from_be_bytes([*a, *b]), i16::from_be_bytes([*c, *d])].map(i32::from);
                    (moved, moved.iter().all(|side| side.abs() <= LONGEST_SEWN))
                }
                (COMMAND, LONG_ENDS) => continue,
                (COMMAND, TRIM) => {
                    trims += 1;
                    loose = true;
                    if trims > recorder.max() {
                        return Err(DecodeError::TooLong { max: recorder.max() });
                    }
                    continue;
                }
                (COMMAND, byte) => return Err(DecodeError::BadRecord { format: FORMAT, at: bytes.len() - rest.0.len() - records.len() - 1, byte }),
                (x, y) => ([x, y].map(|side| i32::from(i8::from_be_bytes([side]))), true),
            };
            for _ in 0..std::mem::take(&mut trims) {
                recorder.trim()?;
            }
            at = [at[0] + i64::from(moved[0]), at[1] + i64::from(moved[1])];
            let moved = Delta { dx: moved[0] + to_start.dx, dy: moved[1] + to_start.dy };
            // Nothing is sewn on the way to the first hole of a thread, or after a cut.
            if (loose || !sewn || to_start != Delta::ZERO) && moved != Delta::ZERO {
                recorder.jump(moved)?;
                recorder.stitch(Delta::ZERO)?;
            } else {
                recorder.stitch(moved)?;
            }
            (loose, to_start) = (false, Delta::ZERO);
        }
        // A thread that sews nothing leaves the needle where it was.
        at = [at[0] - i64::from(to_start.dx), at[1] - i64::from(to_start.dy)];
        on = Some((thread, recorder));
    }
    let (_, recorder) = on.ok_or(DecodeError::Truncated { part: "VP3 threads" })?;
    Ok(Decoded { format: FORMAT.to_string(), palette: None, colors: true, name: String::new(), plan: recorder.finish(), warnings })
}

/// A move of `away`, if it is within reach of a machine.
fn delta(away: [i64; 2]) -> Result<Delta, DecodeError> {
    let [dx, dy] = away.map(|side| i32::try_from(side).map_err(|_| DecodeError::OutOfRange));
    Ok(Delta { dx: dx?, dy: dy? })
}

/// The next thread: its first colour, and its name with its brand and number, where the file has them.
fn thread(block: &mut Rest<'_>) -> Result<Thread, DecodeError> {
    const PART: &str = "VP3 thread";
    let [colours, _] = block.array(PART)?;
    let mut first = None;
    for _ in 0..colours {
        let [r, g, b, _, _, _] = block.array(PART)?;
        first.get_or_insert(Rgb::new(r, g, b));
    }
    block.take(2, PART)?;
    let mut said = || Ok::<_, DecodeError>(String::from_utf8_lossy(block.told(PART)?).trim().to_string());
    let (number, name, brand) = (said()?, said()?, said()?);
    let from = [brand, number].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
    let named = match (name.is_empty(), from.is_empty()) {
        (_, true) => name,
        (true, false) => from,
        (false, false) => format!("{name} ({from})"),
    };
    let color = first.unwrap_or(Rgb::new(0, 0, 0));
    Ok(if named.is_empty() { Thread::new(color) } else { Thread::named(color, named) })
}

#[cfg(test)]
mod tests;
