//! `cargo xtask likeness [--record] [--pictures]`: sews drawings of our own, compares the thread with each
//! drawing, and holds what differs to a record (`docs/src/design/likeness-gate.md`).
//!
//! **Why.** The cases of automatic digitizing each pin one rule, and a change can lose the dot of a letter or
//! sew the paper round a patch while every rule still holds. This gate asks the plain question of a set of
//! drawings: is what was drawn sewn, and nothing else? The drawings and the measure are the test kit's
//! (`stitchcraft_testkit::drawings`). Each drawing writes itself as an SVG file, which is read and planned as
//! `stitch plan --auto` does.
//!
//! **The records** (`conformance/likeness.toml`) hold every number of every drawing, known faults included. A
//! count above its record fails: a lost part, a shut hole and a bare ground have no margin. An area or a
//! length fails above its record by more than 3 % and a small step ([`noise`]), as much as sewing a design one
//! machine step to the side changes it. A number below its record by as much is a warning that asks to
//! tighten the record. `--record` lowers every record to today's number, adds those of a new drawing and
//! drops those of one that is gone. It never raises one: that is a hand edit, in a pull request that says why.
//!
//! **The pictures.** Each drawing that fails is written to `target/likeness/NAME.png`, as drawn, as sewn and
//! with its faults marked, side by side. CI keeps them. `--pictures` writes them all.

use std::collections::BTreeMap;
use std::path::Path;

use stitchcraft_cli::commands::plan::Source;
use stitchcraft_engine::design::Reading;
use stitchcraft_plan::Rgb;
use stitchcraft_testkit::drawings::measure::{Fault, Kind, Measured, NUMBERS, measure, threads};
use stitchcraft_testkit::drawings::{Drawing, PAPER, Truth, set};
use tiny_skia::{Pixmap, PremultipliedColorU8};

use crate::util::{self, Findings};

const RECORD: &str = "conformance/likeness.toml";
/// The kind of the docs' pictures made here, in `docs/shots.toml`.
pub const SHOT: &str = "likeness";
/// Where the pictures go.
const PICTURES: &str = "target/likeness";
/// How far above its record an area or a length may go, as a share of it.
const SLACK: f64 = 0.03;
/// Pixels of the grid to a pixel of a picture: 10 to a millimetre are left.
const STEP: usize = 2;
/// The pixels between the 3 parts of a picture.
const BETWEEN: usize = 12;
/// The colours of paper, bare fabric, and a drawn or sewn pixel without a fault, in a picture.
const WHITE: Rgb = Rgb::new(255, 255, 255);
const FABRIC: Rgb = Rgb::new(176, 184, 176);

/// The records: each drawing's numbers, by its name and theirs.
type Records = BTreeMap<String, BTreeMap<String, f64>>;

/// A drawing sewn and compared.
struct Sewn {
    truth: Truth,
    measured: Measured,
}

/// `drawing` read and planned as `stitch plan --auto` plans an SVG file, and compared with what was drawn.
fn sewn(drawing: &Drawing) -> Result<Sewn, String> {
    let (design, _) = Source::of(Path::new("drawing.svg"))
        .read(drawing.svg().as_bytes(), Reading { auto: true, ..Reading::default() })
        .map_err(|d| format!("{}: {d}", drawing.name))?;
    let truth = drawing.truth();
    let measured = measure(&truth, &threads(&design).map_err(|e| format!("{}: {e}", drawing.name))?);
    Ok(Sewn { truth, measured })
}

/// `cargo xtask likeness`.
pub fn run(record: bool, pictures: bool) -> Result<(), String> {
    let path = util::root().join(RECORD);
    let mut records: Records =
        if path.is_file() { toml::from_str(&util::read(&path)?).map_err(|e| format!("{RECORD}: {e}"))? } else { Records::new() };
    let drawings = set::all();
    let mut findings = Findings::default();
    let mut table =
        vec![format!("| Drawing | {} | loose |", NUMBERS.map(|(name, _, _)| name).join(" | ")), format!("|---|{}", "---|".repeat(NUMBERS.len() + 1))];
    let mut lowered = false;
    util::each_in_order(&drawings, sewn, |drawing, sewn| match sewn {
        Err(e) => findings.error(e),
        Ok(Sewn { truth, measured }) => {
            let numbers = NUMBERS.iter().zip(measured.numbers);
            let (loose, mm) = measured.loose;
            table.push(format!("| {} | {} | {loose} of {mm:.0} mm |", drawing.name, measured.numbers.map(|n| n.to_string()).join(" | ")));
            let mut failed = false;
            for ((name, what, kind), today) in numbers {
                let kept = records.get(drawing.name).and_then(|numbers| numbers.get(*name)).copied();
                match judged(kept, today, *kind, record) {
                    Judged::Within => {}
                    Judged::Lowered => {
                        records.entry(drawing.name.to_string()).or_default().insert((*name).to_string(), today);
                        lowered = true;
                    }
                    Judged::Worse(kept) => {
                        failed = true;
                        findings.error(format!(
                            "{}: `{name}` is {today}, {what}, and its record in {RECORD} is {kept}: see {PICTURES}/{}.png, and mend it, \
                             or raise the record to {today} by hand, saying why in the pull request",
                            drawing.name, drawing.name
                        ));
                    }
                    Judged::Better(kept) => findings.warn(format!(
                        "{}: `{name}` is {today}, {what}, better than its record of {kept}: `cargo xtask likeness --record` tightens it",
                        drawing.name
                    )),
                    Judged::Unknown => {
                        findings.error(format!("{RECORD} has no `{name}` for {}: `cargo xtask likeness --record` adds it", drawing.name));
                    }
                }
            }
            if (failed || pictures)
                && let Err(e) = picture(&truth, &measured).and_then(|png| write(&format!("{}.png", drawing.name), &png))
            {
                findings.error(e);
            }
        }
    });
    let gone: Vec<String> = records.keys().filter(|name| set::named(name).is_none()).cloned().collect();
    for name in gone {
        if record {
            records.remove(&name);
            lowered = true;
        } else {
            findings.error(format!("{RECORD} has numbers for {name}, which is no drawing: `cargo xtask likeness --record` drops them"));
        }
    }
    if lowered {
        std::fs::write(&path, render(&records)).map_err(|e| format!("{RECORD}: {e}"))?;
        println!("recorded today's numbers in {RECORD}");
    }
    println!("{}", table.join("\n"));
    if let Some(summary) = std::env::var_os("GITHUB_STEP_SUMMARY") {
        let text = std::fs::read_to_string(&summary).unwrap_or_default();
        let _ = std::fs::write(&summary, format!("{text}## Likeness of the sewn drawings\n\n{}\n", table.join("\n")));
    }
    findings.finish("likeness", &format!("{} drawings sew as well as their records", drawings.len()))
}

/// What a number says against its record.
#[derive(Debug, PartialEq)]
enum Judged {
    /// As good as the record, or recording and no better.
    Within,
    /// Worse than the record by more than the noise.
    Worse(f64),
    /// Better than the record by more than the noise.
    Better(f64),
    /// Recording, and below the record or without one: today's number is the record.
    Lowered,
    /// There is no record.
    Unknown,
}

/// How much of a change in a number of this kind that was `kept` is noise.
fn noise(kind: Kind, kept: f64) -> f64 {
    match kind {
        Kind::Count => 0.0,
        Kind::Area => kept * SLACK + 0.1,
        Kind::Length => kept * SLACK + 0.002,
    }
}

/// `today` against the `kept` record, recording when `record` is set.
fn judged(kept: Option<f64>, today: f64, kind: Kind, record: bool) -> Judged {
    let Some(kept) = kept else { return if record { Judged::Lowered } else { Judged::Unknown } };
    let noise = noise(kind, kept);
    if today > kept + noise {
        Judged::Worse(kept)
    } else if record {
        if today < kept { Judged::Lowered } else { Judged::Within }
    } else if today < kept - noise {
        Judged::Better(kept)
    } else {
        Judged::Within
    }
}

/// `conformance/likeness.toml` with `records` in it: the drawings by name, each with its numbers in the order of
/// [`NUMBERS`].
fn render(records: &Records) -> String {
    let mut out = String::from(
        "# How each drawing of the likeness gate sews (`cargo xtask likeness`, docs/src/design/likeness-gate.md), known\n\
         # faults included. Lower is better. A count above its record fails, and an area or a length more than 3 % and\n\
         # a small step above it. `cargo xtask likeness --record` lowers the records and never raises one: raise it by\n\
         # hand, in a pull request that says why.\n#\n",
    );
    for (name, what, _) in NUMBERS {
        out.push_str(&format!("# {name}: {what}\n"));
    }
    for (drawing, numbers) in records {
        out.push_str(&format!("\n[{drawing}]\n"));
        for (name, _, _) in NUMBERS {
            if let Some(number) = numbers.get(name) {
                out.push_str(&format!("{name} = {number:?}\n"));
            }
        }
    }
    out
}

/// Writes a picture into [`PICTURES`].
fn write(name: &str, png: &[u8]) -> Result<(), String> {
    let folder = util::root().join(PICTURES);
    std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(folder.join(name), png)).map_err(|e| format!("{PICTURES}/{name}: {e}"))
}

/// The colour a fault is marked in.
fn mark(fault: Fault) -> Rgb {
    match fault {
        Fault::Lost => Rgb::new(220, 0, 0),
        Fault::Shut => Rgb::new(130, 0, 0),
        Fault::Ground | Fault::Bare | Fault::Sliver => Rgb::new(0, 90, 255),
        Fault::Recoloured | Fault::Colour => Rgb::new(255, 140, 0),
        Fault::Paper => Rgb::new(230, 0, 230),
        Fault::Gap => Rgb::new(110, 0, 170),
        Fault::Thick => Rgb::new(0, 150, 110),
    }
}

/// The picture of the drawing called `name` as the docs show it.
pub fn shot(name: &str) -> Result<Vec<u8>, String> {
    let drawing = set::named(name).ok_or_else(|| format!("`{name}` is no drawing of the likeness gate"))?;
    let Sewn { truth, measured } = sewn(&drawing)?;
    picture(&truth, &measured)
}

/// The drawing, the sewn thread and the faults side by side, as PNG.
fn picture(truth: &Truth, measured: &Measured) -> Result<Vec<u8>, String> {
    let drawn = |i: usize| if truth.labels[i] == PAPER { WHITE } else { truth.colours[usize::from(truth.labels[i])] };
    let pale = |Rgb { r, g, b }: Rgb| {
        let up = |c: u8| 255 - (255 - c) / 5;
        Rgb::new(up(r), up(g), up(b))
    };
    let parts: [&dyn Fn(usize) -> Rgb; 3] =
        [&drawn, &|i| measured.sewn[i].unwrap_or(FABRIC), &|i| measured.faults[i].map_or_else(|| pale(drawn(i)), mark)];
    let (width, height) = (truth.size.width / STEP, truth.size.height / STEP);
    let side = |pixels: usize| u32::try_from(pixels).map_err(|e| e.to_string());
    let all = 3 * width + 2 * BETWEEN;
    let mut map = Pixmap::new(side(all)?, side(height)?).ok_or("the picture has no size")?;
    for (i, pixel) in map.pixels_mut().iter_mut().enumerate() {
        let (x, y) = (i % all, i / all);
        let (part, column) = (x / (width + BETWEEN), x % (width + BETWEEN));
        let Rgb { r, g, b } = if column < width { parts[part](truth.size.at(column * STEP, y * STEP)) } else { WHITE };
        if let Some(colour) = PremultipliedColorU8::from_rgba(r, g, b, 255) {
            *pixel = colour;
        }
    }
    map.encode_png().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_has_no_margin_and_an_area_a_small_one() {
        assert_eq!(judged(Some(2.0), 2.0, Kind::Count, false), Judged::Within);
        assert_eq!(judged(Some(2.0), 3.0, Kind::Count, false), Judged::Worse(2.0));
        assert_eq!(judged(Some(2.0), 1.0, Kind::Count, false), Judged::Better(2.0));
        // 3 % of 100 mm² and 0.1 mm².
        assert_eq!(judged(Some(100.0), 103.0, Kind::Area, false), Judged::Within);
        assert_eq!(judged(Some(100.0), 103.2, Kind::Area, false), Judged::Worse(100.0));
        assert_eq!(judged(Some(100.0), 97.0, Kind::Area, false), Judged::Within);
        assert_eq!(judged(Some(100.0), 96.8, Kind::Area, false), Judged::Better(100.0));
        assert_eq!(judged(Some(0.05), 0.053, Kind::Length, false), Judged::Within);
        assert_eq!(judged(Some(0.05), 0.054, Kind::Length, false), Judged::Worse(0.05));
    }

    #[test]
    fn recording_lowers_a_record_and_never_raises_it() {
        assert_eq!(judged(Some(100.0), 99.9, Kind::Area, true), Judged::Lowered);
        assert_eq!(judged(Some(100.0), 101.0, Kind::Area, true), Judged::Within);
        assert_eq!(judged(Some(0.0), 1.0, Kind::Count, true), Judged::Worse(0.0));
        assert_eq!(judged(None, 5.0, Kind::Area, true), Judged::Lowered);
        assert_eq!(judged(None, 5.0, Kind::Area, false), Judged::Unknown);
    }

    #[test]
    fn the_committed_records_are_each_drawing_s_and_written_as_recording_writes_them() {
        // Git can check the file out with Windows line endings.
        let text = util::read(&util::root().join(RECORD)).unwrap().replace("\r\n", "\n");
        let records: Records = toml::from_str(&text).unwrap();
        assert_eq!(render(&records), text);
        let names: std::collections::BTreeSet<&str> = set::all().iter().map(|drawing| drawing.name).collect();
        assert_eq!(records.keys().map(String::as_str).collect::<std::collections::BTreeSet<_>>(), names);
        for (drawing, numbers) in &records {
            assert_eq!(numbers.len(), NUMBERS.len(), "{drawing}");
        }
        // CI keeps the pictures of a failed run.
        let workflow = util::read(&util::root().join(".github/workflows/ci.yml")).unwrap();
        assert!(workflow.contains(&format!("{PICTURES}/")));
    }

    #[test]
    fn a_picture_shows_the_drawing_the_thread_and_the_faults() {
        let drawing = set::named("star").unwrap();
        let truth = drawing.truth();
        let measured = measure(&truth, &[]);
        let map = Pixmap::decode_png(&picture(&truth, &measured).unwrap()).unwrap();
        let width = u32::try_from(truth.size.width / STEP).unwrap();
        assert_eq!(map.width(), 3 * width + 2 * u32::try_from(BETWEEN).unwrap());
        let middle = |part: u32| {
            let pixel = map.pixel(part * (width + u32::try_from(BETWEEN).unwrap()) + width / 2, map.height() / 2).unwrap();
            Rgb::new(pixel.red(), pixel.green(), pixel.blue())
        };
        assert_eq!([middle(0), middle(1), middle(2)], [Rgb::new(0x1d, 0x2b, 0x53), FABRIC, mark(Fault::Ground)]);
        assert!(shot("no such drawing").is_err());
    }
}
