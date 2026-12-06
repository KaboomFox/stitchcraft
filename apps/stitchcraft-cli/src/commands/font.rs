//! `stitch font sample FONT -o FILE`: a font's sample sheets and the report of its glyphs (roadmap step M15.4,
//! `REQ-FONT-043`, `REQ-FONT-044`, `docs/src/design/fonts.md` › Sample sheets).
//!
//! **Why a command of its own.** A sample is how a font is judged at the machine, and how the later steps of
//! M15 are measured: each glyph is planned alone at the font's least and greatest heights and counted, and
//! the sheets sew the glyphs, pangrams and kerning pairs together. `stitchcraft_svg::lettering::sample` makes
//! both. This module reads the font as `stitch lettering --font` reads it ([`super::lettering`]), plans each
//! sheet with the code `stitch plan` plans a design with ([`sew_design`]), writes the files and the report,
//! and sums it up.
//!
//! The report's fields that state what `stitch plan --report` and `stitch inspect --report` state are named as there: `profile`,
//! `diagnostics`, `file`, `stitches`, `jumps`, `trims`, `color_changes` and `size_mm`. M15.5 to M15.8 read
//! the others, so they change only with a pull request that says why (`REQ-FONT-044`).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use stitchcraft_core::{Budget, Diagnostic, Severity};
use stitchcraft_outlines::{Failed, Font as OutlineFont};
use stitchcraft_plan::profiles;
use stitchcraft_plan::{FormatId, MachineProfile, StitchPlan};
use stitchcraft_svg::font;
use stitchcraft_svg::lettering::glyphs;
use stitchcraft_svg::lettering::sample::{self, Embroidery, FontFile, Measured, OnSheets, Sample, Totals};

use super::plan::{Sewn, design_name, picture, sew_design};
use super::{Outcome, Status, asked_profile, describe_file, distinct, hex, output_format, render_diagnostics, write_files};
use super::{describe_plan, lettering};
use crate::cli::{FontArgs, FontCommand, SampleArgs};
use crate::craft_fonts;

/// Runs `stitch font`.
pub fn run(args: &FontArgs) -> Outcome {
    match &args.command {
        FontCommand::Sample(args) => run_sample(args),
    }
}

/// A sheet planned and written: its file's path, its bytes, its plan read back and its picture.
struct Written {
    path: PathBuf,
    bytes: Vec<u8>,
    back: StitchPlan,
    preview: Option<(PathBuf, Vec<u8>)>,
}

/// Runs `stitch font sample`.
fn run_sample(args: &SampleArgs) -> Outcome {
    let (format, profile) = match output_format(args.format, &args.output).and_then(|format| Ok((format, asked_profile(args.profile.as_deref())?))) {
        Ok((format, profile)) => (format, profile.unwrap_or(profiles::REFERENCE)),
        Err(outcome) => return outcome,
    };
    let writes: Vec<&Path> = [Some(args.output.as_path()), args.preview.as_deref(), args.report.as_deref()].into_iter().flatten().collect();
    if let Err(outcome) = distinct(&[], &writes) {
        return outcome;
    }
    let writing = profile.writing(format);
    let made = if args.font.is_dir() { embroidery(args, &writing) } else { font_file(args, &writing) };
    let (name, made) = match made {
        Ok(made) => made,
        Err(outcome) => return outcome,
    };
    let sample = match made {
        Ok(sample) => sample,
        Err(refused) => return Outcome::refuse(String::new(), &[refused]),
    };
    let mut said = sample.warnings.clone();
    let mut written = Vec::new();
    let mut planned = Vec::new();
    for (number, sheet) in sample.sheets.iter().enumerate() {
        let path = numbered(&args.output, number);
        let sewn = sew_design(&sheet.design, Vec::new(), profile, format, design_name(&path));
        let Sewn { diagnostics, file, back, .. } = sewn;
        said.extend(lettering::per_glyph(diagnostics));
        if let (Some(bytes), Some(back)) = (file, back) {
            planned.push(Some((path.clone(), bytes.len(), hex(&Sha256::digest(&bytes)), back.stats(), back.bounds())));
            let preview = args.preview.as_deref().map(|preview| (numbered(preview, number), picture(&back, profile.trims)));
            let preview = match preview {
                Some((path, Ok(image))) => Some((path, image.png)),
                Some((_, Err(undrawn))) => {
                    said.push(undrawn);
                    None
                }
                None => None,
            };
            written.push(Written { path, bytes, back, preview });
        } else {
            planned.push(None);
        }
    }
    let report = args.report.as_ref().map(|path| (path, report(&name, (profile, format), &sample, &planned, &said)));
    // A sheet that isn't written has said an error: planning it, writing it or reading it back did.
    if said.iter().any(|d| d.severity() == Severity::Error) {
        if let Some((path, text)) = &report
            && let Err(unwritten) = write_files(&[(path.as_path(), text.as_bytes())], "")
        {
            return unwritten;
        }
        return Outcome::refuse(String::new(), &said);
    }
    let mut files: Vec<(&Path, &[u8])> = Vec::new();
    for sheet in &written {
        files.push((&sheet.path, &sheet.bytes));
        files.extend(sheet.preview.as_ref().map(|(path, png)| (path.as_path(), png.as_slice())));
    }
    files.extend(report.as_ref().map(|(path, text)| (path.as_path(), text.as_bytes())));
    let stderr = render_diagnostics(&said);
    if let Err(unwritten) = write_files(&files, &stderr) {
        return unwritten;
    }
    Outcome { stdout: summary(&name, (profile, format), &sample, &written), stderr, status: Status::Done }
}

/// What a font is called and its sample, or the outcome that stops the command.
type Made = Result<(String, Result<Sample, Diagnostic>), Outcome>;

/// The sample of the embroidery font in the folder `args.font`, for `profile`.
fn embroidery(args: &SampleArgs, profile: &MachineProfile) -> Made {
    let given = [
        ("--face", args.face != 0),
        ("--instance", !args.instance.eq_ignore_ascii_case(glyphs::INSTANCE.default)),
        ("--axes", args.axes.is_some()),
        ("--least-height", args.least_height.is_some()),
        ("--greatest-height", args.greatest_height.is_some()),
    ];
    if let Some((option, _)) = given.iter().find(|(_, given)| *given) {
        return Err(Outcome::usage(format!(
            "{option} sets a font file's sample, and `{}` is an embroidery font's folder, which gives its own heights",
            args.font.display()
        )));
    }
    let files = lettering::folder(&args.font).map_err(|error| Outcome::unread(&args.font, &error))?;
    let given: Vec<(&str, &[u8])> = files.iter().map(|(path, bytes)| (path.as_str(), bytes.as_slice())).collect();
    let name = args.font.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let font = font::read(&name, &given, &Budget::DEFAULT).map_err(|unreadable| Outcome::refuse(String::new(), &[unreadable]))?;
    let mut made = sample::sample(&Embroidery(&font), &on_sheets(args), profile, &Budget::DEFAULT);
    if let Ok(sample) = &mut made {
        // What reading the font said comes first, as `stitch lettering` says it.
        sample.warnings.splice(0..0, font.warnings);
    }
    Ok((name, made))
}

/// The sample of the font file `args.font`, for `profile`.
fn font_file(args: &SampleArgs, profile: &MachineProfile) -> Made {
    let (name, bytes) = lettering::font_file(&args.font, std::env::var_os(craft_fonts::DIR))?;
    let instance = glyphs::instance_of(&args.instance, args.axes.as_deref()).map_err(|unread| Outcome::refuse(String::new(), &[unread]))?;
    let font = match OutlineFont::open(bytes, args.face, &instance, &mut Budget::DEFAULT.meter()) {
        Ok(font) => font,
        Err(Failed::Refused(unread)) => return Err(Outcome::refuse(String::new(), &[unread])),
        Err(Failed::Exhausted(_)) => {
            return Err(Outcome::refuse(String::new(), &[stitchcraft_core::budget::Exhausted::Work.diagnostic(&Budget::DEFAULT, None)]));
        }
    };
    let height = |given: Option<f64>, setting: &stitchcraft_svg::lettering::Setting| match given {
        Some(height) => Ok(height),
        None => setting.default.parse::<f64>().map_err(|_| Outcome::usage(format!("the default of --{} doesn't read as a number", setting.name))),
    };
    let heights = [height(args.least_height, &sample::LEAST_HEIGHT)?, height(args.greatest_height, &sample::GREATEST_HEIGHT)?];
    let made = sample::sample(&FontFile { font: &font, name: &name, heights }, &on_sheets(args), profile, &Budget::DEFAULT);
    Ok((name, made))
}

/// Which glyphs the sheets sew, as `args` asks: those of Basic Latin unless `--all-glyphs` or `--characters`.
fn on_sheets(args: &SampleArgs) -> OnSheets {
    match (&args.characters, args.all_glyphs) {
        (Some(text), _) => OnSheets::Named(text.clone()),
        (None, true) => OnSheets::All,
        (None, false) => OnSheets::BasicLatin,
    }
}

/// The path of the sheet `number`, from 0, beside `first`: `first` itself, then `STEM-2.EXT` and on.
fn numbered(first: &Path, number: usize) -> PathBuf {
    if number == 0 {
        return first.to_path_buf();
    }
    let stem = first.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
    let name = match first.extension() {
        Some(extension) => format!("{stem}-{}.{}", number + 1, extension.to_string_lossy()),
        None => format!("{stem}-{}", number + 1),
    };
    first.with_file_name(name)
}

/// The summary: the font, the profile and heights, each sheet's file and rows, and the totals at each height.
fn summary(name: &str, (profile, format): (&MachineProfile, FormatId), sample: &Sample, written: &[Written]) -> String {
    let mut out = String::new();
    let [least, greatest] = sample.heights;
    let _ = writeln!(out, "sample of {name}");
    let _ = writeln!(out, "  profile   {} ({})", profile.id, profile.name);
    let _ = writeln!(out, "  heights   {least:.1} and {greatest:.1} mm");
    let _ = writeln!(out, "  kerning   {} pairs sewn of {} found", sample.pairs.len(), sample.pairs_found);
    let measured = sample.glyphs.len() / 2;
    let rest = if sample.on_sheets.len() < measured { "; --all-glyphs sews every one, --characters TEXT the ones you name" } else { "" };
    let _ = writeln!(out, "  glyphs    {} of the {measured} measured on the sheets{rest}", sample.on_sheets.len());
    for (sheet, file) in sample.sheets.iter().zip(written) {
        describe_file(&mut out, &file.path, format, &file.bytes);
        describe_plan(&mut out, &file.back, Some(profile));
        let rows: Vec<String> = sheet.rows.iter().map(|row| format!("{} at {:.1} mm", row.part.id(), row.height)).collect();
        let _ = writeln!(out, "  rows      {}", rows.join(", "));
        if let Some((path, _)) = &file.preview {
            let _ = writeln!(out, "  preview   {}", path.display());
        }
    }
    for totals in sample::totals(&sample.glyphs, &sample.heights) {
        let _ = writeln!(out, "  at {:.1} mm  {}", totals.height, totals_line(&totals));
    }
    out
}

/// A height's totals in a line.
fn totals_line(totals: &Totals) -> String {
    let types: Vec<String> = totals.stitch_types.iter().map(|(id, n)| format!("{id} {n}")).collect();
    let said: Vec<String> = totals.said.iter().map(|(code, n)| format!("{code} {n}")).collect();
    format!(
        "{} glyphs, {} refused, {} of mixed stitch types ({}); {} jumps inside {} glyphs, {} trims; said: {}",
        totals.glyphs,
        totals.refused,
        totals.mixed,
        types.join(", "),
        totals.jumps_inside,
        totals.jumped,
        totals.trims,
        if said.is_empty() { "nothing".to_string() } else { said.join(", ") }
    )
}

/// A diagnostic as `stitch plan --report` gives one.
fn said(d: &Diagnostic) -> Value {
    let mut said = json!({
        "code": d.code.to_string(),
        "severity": d.severity().label(),
        "element": d.element.as_ref().map(ToString::to_string),
        "message": d.message,
    });
    if let Some(name) = &d.name {
        said["name"] = json!(name);
    }
    said
}

/// A sheet planned, as the report gives it: its file's path, size and SHA-256, and its plan's counts and size.
type Planned = Option<(PathBuf, usize, String, stitchcraft_plan::PlanStats, Option<stitchcraft_core::Rect>)>;

/// The report (`REQ-FONT-044`): the font, the profile, the heights, the pairs, each sheet, each glyph measured
/// alone and the totals at each height, and what was said.
fn report(name: &str, (profile, format): (&MachineProfile, FormatId), sample: &Sample, planned: &[Planned], diagnostics: &[Diagnostic]) -> String {
    let round = |mm: f64| (mm * 100.0).round() / 100.0;
    let sheet = |(sheet, planned): (&sample::Sheet, &Planned)| {
        let rows: Vec<Value> =
            sheet.rows.iter().map(|row| json!({ "part": row.part.id(), "height_mm": round(row.height), "text": row.text })).collect();
        let mut value = json!({ "rows": rows });
        if let Some((path, bytes, sha256, stats, bounds)) = planned {
            value["file"] = json!({ "path": path.display().to_string(), "format": format.name(), "bytes": bytes, "sha256": sha256 });
            value["stitches"] = json!(stats.stitches);
            value["jumps"] = json!(stats.jumps);
            value["trims"] = json!(stats.trims);
            value["color_changes"] = json!(stats.color_changes);
            if let Some(bounds) = bounds {
                value["size_mm"] = json!([round(bounds.width()), round(bounds.height())]);
            }
        }
        value
    };
    let glyph = |glyph: &Measured| {
        json!({
            "glyph": glyph.glyph,
            "height_mm": round(glyph.height),
            "stitch_types": glyph.stitch_types,
            "stitches": glyph.stitches,
            "jumps": glyph.jumps,
            "jumps_inside": glyph.jumps_inside,
            "trims": glyph.trims,
            "refused": glyph.refused,
            "diagnostics": glyph.diagnostics.iter().map(said).collect::<Vec<Value>>(),
        })
    };
    let totals = |totals: &Totals| {
        json!({
            "height_mm": round(totals.height),
            "glyphs": totals.glyphs,
            "refused": totals.refused,
            "mixed": totals.mixed,
            "stitch_types": totals.stitch_types,
            "stitches": totals.stitches,
            "jumps": totals.jumps,
            "jumps_inside": totals.jumps_inside,
            "glyphs_with_jumps": totals.jumped,
            "trims": totals.trims,
            "said": totals.said,
        })
    };
    let report = json!({
        "font": name,
        "profile": profile.id,
        "heights_mm": sample.heights.map(round),
        "on_sheets": sample.on_sheets,
        "kerning_pairs": {
            "found": sample.pairs_found,
            "sewn": sample.pairs.iter().map(|pair| json!({ "pair": pair.pair, "kern_mm": round(pair.kern) })).collect::<Vec<Value>>(),
        },
        "sheets": sample.sheets.iter().zip(planned).map(sheet).collect::<Vec<Value>>(),
        "glyphs": sample.glyphs.iter().map(glyph).collect::<Vec<Value>>(),
        "totals": sample::totals(&sample.glyphs, &sample.heights).iter().map(totals).collect::<Vec<Value>>(),
        "diagnostics": diagnostics.iter().map(said).collect::<Vec<Value>>(),
    });
    let mut text = serde_json::to_string_pretty(&report).unwrap_or_default();
    text.push('\n');
    text
}

#[cfg(test)]
mod tests;
