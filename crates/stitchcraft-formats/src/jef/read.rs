//! Reading JEF files.
//!
//! A JEF file has no signature. Its first number says where its stitches start, which follows from the number of colours it has, and the
//! two together tell it from anything else ([`is_jef`]). A JEF+ file, which holds several designs and has more between its colours and its
//! stitches, isn't read.
//!
//! A run of jumps to nowhere is a trim, however many there are. Colour 0 names no thread: some writers put it for a stop. So a change to
//! colour 0, or to the colour that is on, is a stop, and after a stop of the first kind a change to the colour from before goes on in it.

use stitchcraft_plan::palette::{JANOME, PaletteEntry};
use stitchcraft_plan::{PaletteId, Rgb, Thread};

use super::{COLOR_CHANGE, COLOR_LEN, COMMAND, END, HEADER_LEN, JUMP};
use crate::decode::{Decoded, MAX_RECORDS, Recorder};
use crate::error::DecodeError;
use crate::quantize::Delta;

const FORMAT: &str = "JEF";

/// The number at `at`.
fn number(bytes: &[u8], at: usize) -> Option<usize> {
    let four = <[u8; 4]>::try_from(bytes.get(at..at.checked_add(4)?)?).ok()?;
    usize::try_from(u32::from_le_bytes(four)).ok()
}

/// Where the stitches of the JEF file `bytes` start, and how many colours it has; nothing for another file.
fn layout(bytes: &[u8]) -> Option<(usize, usize)> {
    let (start, colours) = (number(bytes, 0)?, number(bytes, 24)?);
    let ours = colours > 0 && Some(start) == colours.checked_mul(COLOR_LEN).and_then(|list| list.checked_add(HEADER_LEN));
    (ours && start <= bytes.len()).then_some((start, colours))
}

/// The next 2 bytes of `records`, which go on after them.
fn next(records: &mut &[u8]) -> Option<[u8; 2]> {
    let (two, rest) = records.split_first_chunk::<2>()?;
    *records = rest;
    Some(*two)
}

/// Whether `bytes` are a JEF file's.
pub(crate) fn is_jef(bytes: &[u8]) -> bool {
    layout(bytes).is_some()
}

/// Reads a JEF file of at most [`MAX_RECORDS`] records.
pub fn decode(bytes: &[u8]) -> Result<Decoded, DecodeError> {
    decode_up_to(bytes, MAX_RECORDS)
}

/// Reads a JEF file of at most `max` records.
pub(crate) fn decode_up_to(bytes: &[u8], max: usize) -> Result<Decoded, DecodeError> {
    let (start, colours) = layout(bytes).ok_or(DecodeError::UnknownFormat)?;
    let mut warnings = Vec::new();
    let mut colour = |place: usize| -> Option<&'static PaletteEntry> {
        let index = number(bytes, HEADER_LEN + place * 4)?;
        let entry = u8::try_from(index).ok().and_then(|index| JANOME.entry(index));
        if entry.is_none() && index != 0 {
            warnings.push(format!("Colour {} is {index}, which is no Janome thread.", place + 1));
        }
        entry
    };
    let thread = |entry: Option<&PaletteEntry>| entry.map_or(Thread::new(Rgb::new(0, 0, 0)), |entry| Thread::named(entry.color, entry.name));
    let mut on = colour(0);
    let mut place = 1;
    let mut recorder = Recorder::new(thread(on), max);
    let mut records = bytes.get(start..).unwrap_or_default();
    // Whether the last record was a jump to nowhere, which a trim is made of.
    let mut trimmed = false;
    loop {
        let [first, second] = next(&mut records).ok_or(DecodeError::MissingEnd)?;
        let moved = |[right, up]: [u8; 2]| Delta { dx: i32::from(i8::from_le_bytes([right])), dy: -i32::from(i8::from_le_bytes([up])) };
        if first != COMMAND {
            recorder.stitch(moved([first, second]))?;
            trimmed = false;
            continue;
        }
        if second == END {
            break;
        }
        let delta = moved(next(&mut records).ok_or(DecodeError::Truncated { part: "JEF stitches" })?);
        match second {
            JUMP if delta == Delta::ZERO => {
                if !trimmed {
                    recorder.trim()?;
                }
                trimmed = true;
            }
            JUMP => {
                recorder.jump(delta)?;
                trimmed = false;
            }
            COLOR_CHANGE => {
                if delta != Delta::ZERO {
                    recorder.jump(delta)?;
                }
                let to = if place < colours { colour(place) } else { None };
                place += 1;
                // Colour 0, or the colour that is on: a stop.
                if to.is_none() || to == on {
                    recorder.stop()?;
                } else {
                    recorder.change_thread(thread(to))?;
                    on = to;
                }
                trimmed = false;
            }
            byte => return Err(DecodeError::BadRecord { format: FORMAT, at: bytes.len() - records.len() - 3, byte }),
        }
    }
    Ok(Decoded { format: FORMAT.to_string(), palette: Some(PaletteId::Janome), colors: true, name: String::new(), plan: recorder.finish(), warnings })
}

#[cfg(test)]
mod tests {
    use stitchcraft_plan::StitchKind;

    use super::*;

    /// A file of the `colours` and the `stitches`.
    fn file(colours: &[u32], stitches: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0; HEADER_LEN];
        let count = u32::try_from(colours.len()).unwrap();
        bytes[..4].copy_from_slice(&(116 + 8 * count).to_le_bytes());
        bytes[24..28].copy_from_slice(&count.to_le_bytes());
        colours.iter().chain(colours.iter().map(|_| &13)).for_each(|n| bytes.extend(n.to_le_bytes()));
        [bytes, stitches.to_vec()].concat()
    }

    #[test]
    fn req_fmt_017_a_stop_by_colour_0_goes_on_in_the_colour_from_before() {
        let stitches = [10, 0, 0x80, 1, 0, 0, 10, 0, 0x80, 1, 0, 0, 10, 0, 0x80, 1, 0, 0, 10, 0, 0x80, 0x10];
        let read = decode(&file(&[10, 0, 10, 2], &stitches)).unwrap();
        let names: Vec<_> = read.plan.blocks.iter().map(|block| block.thread.name.clone().unwrap()).collect();
        assert_eq!((names, read.plan.stats().stops), (vec!["Red".to_string(), "White".to_string()], 2));
        assert!(read.warnings.is_empty(), "{:?}", read.warnings);
    }

    #[test]
    fn req_fmt_017_jumps_to_nowhere_are_one_trim_and_a_change_may_move() {
        let nowhere = [0x80, 2, 0, 0];
        let stitches = [&[10, 5][..], &nowhere, &nowhere, &[0x80, 2, 100, 0, 1, 1], &nowhere, &[0x80, 1, 7, 0, 1, 1, 0x80, 0x10]].concat();
        let read = decode(&file(&[1, 2], &stitches)).unwrap();
        let said: Vec<_> = read.plan.stitches().map(|s| (s.kind, s.at.to_tenths().unwrap())).collect();
        use StitchKind::{Jump, Normal, Trim};
        assert_eq!(
            said,
            [(Normal, (10, -5)), (Trim, (10, -5)), (Jump, (110, -5)), (Normal, (111, -6)), (Trim, (111, -6)), (Jump, (118, -6)), (Normal, (119, -7))]
        );
    }

    #[test]
    fn req_fmt_017_a_damaged_jef_file_is_refused_or_told() {
        let good = file(&[1], &[1, 1, 0x80, 0x10]);
        assert!(is_jef(&good) && decode(&good).is_ok());
        for other in [&good[..100], &file(&[], &[0x80, 0x10])[..], b"#PES0001", b"", &[0xFF; 200]] {
            assert!(!is_jef(other) && decode(other) == Err(DecodeError::UnknownFormat));
        }
        assert_eq!(decode(&file(&[1], &[1, 1])), Err(DecodeError::MissingEnd));
        assert_eq!(decode(&file(&[1], &[0x80, 2, 1])), Err(DecodeError::Truncated { part: "JEF stitches" }));
        assert!(matches!(decode(&file(&[1], &[0x80, 7, 1, 1, 0x80, 0x10])), Err(DecodeError::BadRecord { byte: 7, at: 125, .. })));
        assert_eq!(decode_up_to(&file(&[1], &[1, 1, 1, 1, 0x80, 0x10]), 1), Err(DecodeError::TooLong { max: 1 }));
        // A colour the palette hasn't, and more changes than colours.
        let read = decode(&file(&[200], &[1, 1, 0x80, 1, 0, 0, 1, 1, 0x80, 0x10])).unwrap();
        assert_eq!((read.warnings.len(), read.plan.stats().stops, read.plan.blocks.len()), (1, 1, 1));
    }
}
