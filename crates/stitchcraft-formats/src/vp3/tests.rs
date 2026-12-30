use stitchcraft_core::Point;
use stitchcraft_plan::{PlanBuilder, Provenance, Role, StitchKind};

use super::*;

const TOP: Provenance = Provenance::plan(Role::Top);

fn at(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// 2 stitches in red, a trim, a jump of 30 mm and a stitch, a stop and a stitch, and one in a blue without a name.
fn small() -> StitchPlan {
    let mut plan = PlanBuilder::new(Thread::named(Rgb::new(200, 0, 0), "Red"));
    plan.jump(at(-10.0, 5.0), TOP);
    plan.stitch(at(-10.0, 5.0), TOP);
    plan.stitch(at(-7.0, 3.0), TOP);
    plan.trim(None);
    plan.jump(at(23.0, 3.0), TOP);
    plan.stitch(at(23.0, 3.0), TOP);
    plan.stop(None);
    plan.stitch(at(23.0, 4.5), TOP);
    plan.change_thread(Thread::new(Rgb::new(0, 0, 160)));
    plan.stitch(at(20.0, 4.5), TOP);
    plan.finish()
}

fn number(bytes: &[u8], at: usize) -> i32 {
    i32::from_be_bytes(bytes[at..at + 4].try_into().unwrap())
}

/// Where each section of `kind` starts, by its first bytes.
fn sections(bytes: &[u8], kind: u8) -> Vec<usize> {
    let ends = |at: usize| u32::from_be_bytes(bytes[at + 3..at + 7].try_into().unwrap()) as usize + at + 7;
    // Every section ends with the file but for the zero byte after stitches, so a chance match is no section.
    (0..bytes.len().saturating_sub(7)).filter(|at| bytes[*at..at + 3] == [0, kind, 0] && ends(*at) <= bytes.len() && ends(*at) > at + 10).collect()
}

#[test]
fn req_fmt_020_a_vp3_file_says_its_size_its_threads_and_its_stitches() {
    let bytes = encode(&small()).unwrap().bytes;
    assert!(bytes.starts_with(b"%vsm%\0\0\x38\0P\0r\0o"));
    // The file's section reaches to its end, and so does the design's.
    let file = 8 + 56;
    assert_eq!((&bytes[file..file + 3], number(&bytes, file + 3)), (&[0, 2, 0][..], i32::try_from(bytes.len() - file - 7).unwrap()));
    let facts = file + 9;
    // Right, up, left and down, in 0.001 mm. Then 5 stitches and 2 trims, and 3 threads.
    assert_eq!([0, 4, 8, 12, 16].map(|field| number(&bytes, facts + field)), [23000, -3000, -10000, -5000, 7]);
    assert_eq!(bytes[facts + 20..facts + 28], [0, 3, 12, 0, 1, 0, 3, 0]);
    let design = facts + 25;
    assert_eq!(number(&bytes, design + 3), i32::try_from(bytes.len() - design - 7).unwrap());
    // Its middle, half its size on each side, and its size.
    assert_eq!([7, 11].map(|field| number(&bytes, design + field)), [6500, -4000]);
    assert_eq!([18, 22, 26, 30, 34, 38].map(|field| number(&bytes, design + field)), [-16500, 16500, -1000, 1000, 33000, 2000]);

    let threads = sections(&bytes, 5);
    assert_eq!(threads.len(), 3);
    let red = threads[0] + 7;
    // From the start, seen from the middle, and the red with its name.
    assert_eq!([number(&bytes, red), number(&bytes, red + 4)], [-6500, 4000]);
    assert_eq!(bytes[red + 8..red + 27], *b"\x01\0\xC8\0\0\0\0\0\x05\x28\0\0\0\x03Red\0\0");
    assert_eq!([number(&bytes, red + 27), number(&bytes, red + 31)], [23000, -3000], "how far the needle gets");
    let stitches = red + 35;
    let records = [0x0A, 0xF6, 0, 0x9C, 50, 30, 0xEC, 0x80, 3, 0x80, 1, 1, 0x2C, 0, 0, 0x80, 2, 0];
    assert_eq!(bytes[stitches..stitches + 7], [0, 1, 0, 0, 0, 0, 17]);
    assert_eq!(bytes[stitches + 7..threads[1]], records);
    // The stop is the red again. The blue has a name in words, and the last thread ends with a trim.
    assert!(bytes[threads[1]..].windows(5).any(|part| part == b"\0\x03Red"));
    assert!(bytes[threads[2]..].windows(4).any(|part| part == b"blue"));
    assert!(bytes.ends_with(&[0x0A, 0xF6, 0, 0xE2, 0, 0x80, 3, 0]));
}

#[test]
fn req_fmt_020_a_vp3_file_reads_back_as_it_was_written() {
    let back = decode(&encode(&small()).unwrap().bytes).unwrap();
    assert_eq!((back.format.as_str(), back.palette, back.colors, back.warnings.len()), ("VP3", None, true, 0));
    let threads: Vec<_> = back.plan.blocks.iter().map(|block| (block.thread.color, block.thread.name.clone().unwrap())).collect();
    assert_eq!(threads, [(Rgb::new(200, 0, 0), "Red".to_string()), (Rgb::new(0, 0, 160), "dark blue".to_string())]);
    // The trim at the end, which cuts nothing that stays, isn't a part of the design. After a stop and a thread change the needle goes to the
    // next hole without sewing.
    let holes = |plan: &StitchPlan| plan.stitches().filter(|s| s.kind != StitchKind::Jump).map(|s| (s.kind, s.at)).collect::<Vec<_>>();
    assert_eq!(holes(&back.plan), holes(&small()));
    let jumps: Vec<_> = back.plan.stitches().filter(|s| s.kind == StitchKind::Jump).map(|s| s.at).collect();
    assert_eq!(jumps, [at(-10.0, 5.0), at(23.0, 3.0), at(23.0, 4.5), at(20.0, 4.5)]);
}

/// A file of the `threads`, each where it starts seen from the middle, in 0.001 mm and y up, its name's parts and its records.
fn file(designs: u8, threads: &[([i32; 2], [&str; 3], &[u8])]) -> Vec<u8> {
    let mut bytes = MAGIC.to_vec();
    text(&mut bytes, "x");
    section(&mut bytes, FILE, |out| {
        text(out, "a note");
        out.extend([0; 24]);
        out.push(designs);
        section(out, DESIGN, |out| {
            // The middle lies 1 mm right of and 2 mm over the start.
            numbers(out, &[1000, 2000]);
            out.extend([0; 27]);
            text(out, "");
            out.extend([0; 24]);
            text(out, "");
            out.extend(u16::try_from(threads.len()).unwrap().to_be_bytes());
            for (from, name, records) in threads {
                section(out, THREAD, |out| {
                    numbers(out, from);
                    out.extend([2, 0, 1, 2, 3, 0, 0, 0, 9, 9, 9, 0, 0, 0, 5, 40]);
                    for part in name {
                        out.extend(u16::try_from(part.len()).unwrap().to_be_bytes());
                        out.extend(part.as_bytes());
                    }
                    numbers(out, &[0, 0]);
                    section(out, STITCHES, |out| {
                        out.extend(FIRST);
                        out.extend(*records);
                        Ok(())
                    })
                })?;
            }
            Ok(())
        })
    })
    .unwrap();
    bytes
}

const HOME: [i32; 2] = [-1000, -2000];

fn said(read: &Decoded) -> Vec<(StitchKind, (i32, i32))> {
    read.plan.stitches().map(|s| (s.kind, s.at.to_tenths().unwrap())).collect()
}

#[test]
fn req_fmt_020_a_move_too_long_to_sew_is_a_jump_and_one_a_machine_sews_is_a_stitch() {
    use StitchKind::{Jump, Normal};
    let records = [0, 0, 0x80, 1, 0, 0xFF, 0, 0, 0x80, 2, 0x80, 1, 0, 0, 1, 0, 0x80, 2, 1, 1];
    let read = decode(&file(1, &[(HOME, ["", "", ""], &records)])).unwrap();
    assert_eq!(said(&read), [(Normal, (0, 0)), (Normal, (255, 0)), (Jump, (255, 256)), (Normal, (255, 256)), (Normal, (256, 257))]);
}

#[test]
fn req_fmt_020_a_thread_starts_where_the_file_says_and_has_its_name_brand_and_number() {
    use StitchKind::{Jump, Normal, Trim};
    // The first starts 3 mm right of the design's start, sews nothing on the way, and ends with a trim. The second starts 5 mm lower.
    let first = ([2000, -2000], ["1147", "Cherry", "Madeira"], &[0, 0, 10, 0, 0x80, 3][..]);
    let second = ([3000, -7000], ["1147", "", "Madeira"], &[1, 0][..]);
    let read = decode(&file(2, &[first, second, (HOME, ["", "", ""], &[])])).unwrap();
    assert_eq!(
        said(&read),
        [(Jump, (30, 0)), (Normal, (30, 0)), (Normal, (40, 0)), (Trim, (40, 0)), (Jump, (41, 50)), (Normal, (41, 50))],
        "one move to the first hole"
    );
    let names: Vec<_> = read.plan.blocks.iter().map(|block| block.thread.name.clone().unwrap_or_default()).collect();
    assert_eq!(names, ["Cherry (Madeira 1147)", "Madeira 1147", ""]);
    assert_eq!(read.plan.blocks[0].thread.color, Rgb::new(1, 2, 3), "the first of 2 colours on one thread");
    assert_eq!(read.warnings, ["The file holds 2 designs, and the first is read."]);
}

#[test]
fn req_fmt_020_a_thread_that_sews_nothing_leaves_the_needle_where_it_was() {
    use StitchKind::{Jump, Normal};
    // The first thread starts 3 mm right of the design's start and 5 mm lower, and the second at the start.
    let read = decode(&file(1, &[([2000, -7000], ["", "", ""], &[]), (HOME, ["1147", "", ""], &[1, 1])])).unwrap();
    assert_eq!(said(&read), [(Jump, (1, 1)), (Normal, (1, 1))]);
    // The first thread's start 3.06 mm to the right is the nearest tenth, 3.1 mm.
    let read = decode(&file(1, &[([2060, -2000], ["", "", ""], &[0, 0])])).unwrap();
    assert_eq!(said(&read).last(), Some(&(Normal, (31, 0))));
    // As many trims as there may be records are read.
    assert!(decode_up_to(&file(1, &[(HOME, ["", "", ""], &[0, 0, 0x80, 3])]), 1).is_ok());
}

#[test]
fn req_fmt_020_a_damaged_vp3_file_is_refused_wherever_it_ends() {
    let good = encode(&small()).unwrap().bytes;
    assert!(decode(&good).is_ok());
    for long in 0..good.len() - 1 {
        assert!(decode(&good[..long]).is_err(), "{long} of {} bytes", good.len());
    }
    let one = |records: &[u8]| decode(&file(1, &[(HOME, ["", "", ""], records)]));
    let bad = file(1, &[(HOME, ["", "", ""], &[1, 1, 0x80, 7])]);
    assert_eq!(one(&[1, 1, 0x80, 7]), Err(DecodeError::BadRecord { format: "VP3", at: bad.len() - 1, byte: 7 }));
    // Where it is counts what comes after it, in its own thread and the next.
    let early = file(1, &[(HOME, ["", "", ""], &[1, 1, 0x80, 7, 9, 9, 9, 9]), (HOME, ["", "", ""], &[1, 1])]);
    let at = early.windows(6).position(|bytes| bytes == [0x80, 7, 9, 9, 9, 9]).unwrap() + 1;
    assert_eq!(decode(&early), Err(DecodeError::BadRecord { format: "VP3", at, byte: 7 }));
    assert_eq!(one(&[0x80, 1, 0, 1, 0]), Err(DecodeError::Truncated { part: "VP3 stitches" }));
    // A stray end of a long stitch, and a byte left over, say nothing.
    assert_eq!(one(&[1, 1, 0x80, 2, 1, 1, 0]).unwrap().plan.stats().stitches, 2);
    assert_eq!(decode(&file(1, &[])), Err(DecodeError::Truncated { part: "VP3 threads" }));
    assert_eq!(decode_up_to(&file(1, &[(HOME, ["", "", ""], &[0, 0, 1, 1])]), 1), Err(DecodeError::TooLong { max: 1 }));
    assert_eq!(decode_up_to(&file(1, &[(HOME, ["", "", ""], &[0x80, 3, 0x80, 3])]), 1), Err(DecodeError::TooLong { max: 1 }));
    assert_eq!(decode(&file(1, &[([i32::MAX, 0], ["", "", ""], &[1, 1])])), Err(DecodeError::OutOfRange));
}

#[test]
fn req_fmt_020_a_vp3_file_takes_as_many_threads_and_moves_as_far_as_the_format_and_no_more() {
    let stopped = |stops: usize| {
        let mut plan = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
        plan.stitch(at(0.0, 0.0), TOP);
        for _ in 0..stops {
            plan.stop(None);
            plan.stitch(at(1.0, 0.0), TOP);
        }
        encode(&plan.finish())
    };
    let max = FormatId::Vp3.max_color_changes();
    assert_eq!(stopped(max).map(|encoded| decode(&encoded.bytes).unwrap().plan.stats().stops), Ok(max));
    assert_eq!(stopped(max + 1).unwrap_err(), EncodeError::TooManyColorChanges { format: "VP3", changes: max + 1, max });
    let moved = |far: f64| {
        let mut plan = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
        plan.stitch(at(0.0, 0.0), TOP);
        plan.jump(at(far / 2.0, 0.0), TOP);
        plan.stitch(at(far, 0.0), TOP);
        encode(&plan.finish())
    };
    assert!(moved(3276.7).is_ok() && matches!(moved(3276.8), Err(EncodeError::TooLarge { format: "VP3", .. })));
}

#[test]
fn req_fmt_020_a_long_name_is_cut_and_every_letter_of_it_is_whole() {
    let mut plan = small();
    plan.blocks[0].thread.name = Some("ü".repeat(100));
    let back = decode(&encode(&plan).unwrap().bytes).unwrap();
    assert_eq!(back.plan.blocks[0].thread.name, Some("ü".repeat(NAME)));
}
