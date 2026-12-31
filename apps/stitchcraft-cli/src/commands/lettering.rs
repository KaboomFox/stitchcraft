//! `stitch lettering TEXT --font FONT -o FILE`: a text set in an embroidery font or in a font file, planned
//! for a machine and written as a machine file (roadmap steps M14.2 and M15.3, `REQ-FONT-014`,
//! `REQ-FONT-038`, `docs/src/design/fonts.md` › Lettering and Glyphs digitized).
//!
//! **Why a command of its own.** A font is a folder, never a design file, and lettering makes the design:
//! the command reads the folder's files, lets `stitchcraft_svg::lettering` set the text, and then plans and
//! writes the design with the code `stitch plan` plans and writes one with ([`sew_design_in`]), so that a text
//! sews as any design does, with the same checks. Nothing here lays out a glyph.
//!
//! A font's files are those directly in its folder and directly in the folders in it, as a direction's
//! glyph files lie. A font file is read whole and set by `stitchcraft_svg::lettering::glyphs`, whose glyphs
//! the rules of automatic digitizing sew, and a name that is neither a folder nor a file is a font of
//! craft-fonts ([`crate::craft_fonts`]). What reading the font and setting the text said is printed with what planning says, and
//! when anything said is an error nothing is written, as with `stitch plan`.

use std::fmt::Write as _;
use std::io;
use std::path::Path;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;
use stitchcraft_core::{Budget, Code, Diagnostic, Severity};
use stitchcraft_engine::design::{Path as Outline, Turn};
use stitchcraft_outlines::{Failed, Font as OutlineFont};
use stitchcraft_plan::profiles;
use stitchcraft_plan::{FormatId, MachineProfile};
use stitchcraft_svg::font::{self, Font};
use stitchcraft_svg::lettering::{self, Along, ColourSort, Lettering, glyphs};

use super::plan::{Sewn, design_name, picture, sew_design_in};
use super::render_diagnostics;
use super::report::{self, Report};
use super::{Entries, Outcome, Status, asked_profile, describe_file, describe_plan, describe_threads, distinct, output_format};
use crate::cli::LetteringArgs;
use crate::{craft_fonts, files, resize, rethread};

/// Runs `stitch lettering`.
pub fn run(args: &LetteringArgs) -> Outcome {
    let (format, profile) = &match output_format(args.format, &args.output).and_then(|format| Ok((format, asked_profile(args.profile.as_deref())?))) {
        Ok((format, profile)) => (format, profile.unwrap_or(*profiles::REFERENCE)),
        Err(outcome) => return outcome,
    };
    let format = *format;
    let mut report = Report::new(args.report.report.as_deref());
    let writes: Vec<&Path> = std::iter::once(args.output.as_path()).chain(args.preview.as_deref()).collect();
    if let Err(outcome) = distinct(&[], &report.among(&writes)) {
        return outcome;
    }
    report.say("text", json!(args.text));
    report.say("font", json!(report::text(&args.font)));
    report.say("profile", json!(profile.id()));
    if !args.font.is_dir() {
        return match font_file(&args.font, std::env::var_os(craft_fonts::DIR), &report) {
            Ok((name, bytes)) => outlined(args, &name, bytes, (format, profile), report),
            Err(outcome) => outcome,
        };
    }
    if let Some(given) = file_only(args) {
        return Outcome::usage(format!("{given} sets a font file, and `{}` is an embroidery font's folder", args.font.display()));
    }
    let files = match folder(&args.font) {
        Ok(files) => files,
        Err(error) => return Outcome::unread(&args.font, &error),
    };
    let given: Vec<(&str, &[u8])> = files.iter().map(|(path, bytes)| (path.as_str(), bytes.as_slice())).collect();
    let name = args.font.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let font = match font::read(&name, &given, &Budget::DEFAULT) {
        Ok(font) => font,
        Err(unreadable) => return report.refuse(String::new(), &[unreadable]),
    };
    let scale = match (args.height, font.settings.size) {
        (Some(_), size) if size <= 0.0 => {
            return Outcome::usage(format!("the font `{name}` gives no size in its font.json, so --height can't be told: use --scale"));
        }
        (Some(height), size) => height / size * 100.0,
        (None, _) => args.scale.unwrap_or(100.0),
    };
    let how = Lettering { scale, ..lettering_of(args) };
    let mut said = font.warnings.clone();
    let along = match args.path.as_deref().map(|file| outline(file, &mut said, &report)).transpose() {
        Ok(along) => along,
        Err(outcome) => return outcome,
    };
    let text = args.text.replace("\\n", "\n");
    let set = match &along {
        Some((_, path)) => {
            let along = Along { path: path.clone(), position: args.text_position, vertical: args.vertical_text_position };
            lettering::set_along(&font, &text, &how, &along, &Budget::DEFAULT)
        }
        None => fitted(args, profile, scale, |scale| {
            let set = lettering::set_bent(&font, &text, &Lettering { scale, ..how }, args.bend, &Budget::DEFAULT)?;
            Ok((set.scale, set))
        })
        .map(|(_, set)| set),
    };
    let set = match set {
        Ok(set) => set,
        Err(unset) => {
            said.push(unset);
            return report.refuse(String::new(), &said);
        }
    };
    let size = scale_line(&font, set.scale);
    let settings = &font.settings;
    if settings.size > 0.0 {
        report.say("height_mm", hundredths(settings.size * set.scale / 100.0));
        report.say("heights_mm", json!([settings.min_scale, settings.max_scale].map(|scale| hundredths(scale * settings.size))));
    }
    let path = args.path.as_ref().zip(along.as_ref()).map(|(file, (named, _))| format!("{named} of {}", file.display()));
    written(args, (set, said, false), (format, profile), (described(&font, &name), ("scale", size), path), report)
}

/// The text of `args` set in the font file `bytes`, called `name`, planned for `profile` and written in
/// `format`, as [`run`] writes an embroidery font's.
fn outlined(args: &LetteringArgs, name: &str, bytes: Vec<u8>, (format, profile): (FormatId, &MachineProfile), mut report: Report<'_>) -> Outcome {
    if let Some(given) = embroidery_only(args) {
        return Outcome::usage(format!("{given} belongs to an embroidery font's folder, and `{}` is a font file", args.font.display()));
    }
    let Some(height) = args.height else {
        return Outcome::usage(format!("a font file is set at a height: give --height, the capitals' height in millimetres, for `{name}`"));
    };
    let instance = match glyphs::instance_of(&args.instance, args.axes.as_deref()) {
        Ok(instance) => instance,
        Err(unread) => return report.refuse(String::new(), &[unread]),
    };
    let font = match OutlineFont::open(bytes, args.face, &instance, &mut Budget::DEFAULT.meter()) {
        Ok(font) => font,
        Err(Failed::Refused(unread)) => return report.refuse(String::new(), &[unread]),
        Err(Failed::Exhausted(_)) => {
            return report.refuse(String::new(), &[stitchcraft_core::budget::Exhausted::Work.diagnostic(&Budget::DEFAULT, None)]);
        }
    };
    let how = lettering_of(args);
    let text = args.text.replace("\\n", "\n");
    let set = |height| glyphs::set(&font, name, &text, height, &how, &Budget::DEFAULT).map(|set| (height, set));
    let (height, set) = match fitted(args, profile, height, set) {
        Ok(set) => set,
        Err(unset) => return report.refuse(String::new(), &[unset]),
    };
    report.say("height_mm", hundredths(height));
    written(args, (set, Vec::new(), true), (format, profile), (name.to_string(), ("height", format!("{height:.1} mm, the capitals'")), None), report)
}

/// `mm` as the report has it, to hundredths of a millimetre.
fn hundredths(mm: f64) -> serde_json::Value {
    json!((mm * 100.0).round() / 100.0)
}

/// The text as `set` sets it at `size`, and with `--fit` again at the size at which the hoop holds it, when it is too large. `set` gives
/// the size it set it at too, which a font may keep within its own range.
fn fitted(
    args: &LetteringArgs,
    profile: &MachineProfile,
    size: f64,
    set: impl Fn(f64) -> Result<(f64, lettering::Set), Diagnostic>,
) -> Result<(f64, lettering::Set), Diagnostic> {
    let (size, text) = set(size)?;
    let factor = args.fit.then(|| resize::shrunk(&text.design, profile, args.turn.unwrap_or(Turn::NONE))).flatten();
    match factor {
        Some(factor) => set(size * factor),
        None => Ok((size, text)),
    }
}

/// `design` with the rules' settings `set` (`--set`) on each of its elements digitized automatically, the last
/// of a key counting, or why it can't be made again.
fn ruled(
    design: &stitchcraft_engine::design::Design,
    set: &[(String, String)],
) -> Result<stitchcraft_engine::design::Design, stitchcraft_core::Diagnostic> {
    let elements = design.elements().iter().cloned().map(|mut element| {
        if element.automatic {
            for (key, value) in set {
                element.params.set(key.as_str(), value.as_str());
            }
        }
        element
    });
    design.with_elements(elements.collect())
}

/// `set`, with `said` before it, planned for `profile`, written in `format` and summed up: the font as
/// `described`, the size line `size` names, and the path the text lies along, when it does. With `per_glyph`,
/// what a glyph says several times is said once with its count ([`per_glyph`]).
fn written(
    args: &LetteringArgs,
    (set, mut said, fold): (stitchcraft_svg::lettering::Set, Vec<stitchcraft_core::Diagnostic>, bool),
    (format, profile): (FormatId, &MachineProfile),
    (described, (size_label, size), path): (String, (&str, String), Option<String>),
    mut report: Report<'_>,
) -> Outcome {
    said.extend(set.warnings.iter().cloned());
    let mut design = match ruled(&set.design, &args.set) {
        Ok(design) => design,
        Err(refused) => return report.refuse(String::new(), &[refused]),
    };
    design.settings.basting = args.baste;
    if let Some(turn) = args.turn {
        design.settings.rotate_on_export = turn;
    }
    let changes = match rethread::on(&args.thread, profile.palette.palette()) {
        Ok(changes) => changes,
        Err(why) => return Outcome::usage(why),
    };
    let sewn = sew_design_in(&design, said, profile, format, design_name(&args.output), &changes);
    let Sewn { mut diagnostics, plan: Some(plan), file: Some(machine_file), back: Some(back), .. } = sewn else {
        let said = if fold { per_glyph(sewn.diagnostics) } else { sewn.diagnostics };
        return report.refuse(String::new(), &said);
    };
    let image = match args.preview.as_ref().map(|path| (path, picture(&back, profile.trims, args.cloth.fabric))) {
        Some((path, Ok(image))) => Some((path, image)),
        Some((_, Err(undrawn))) => {
            diagnostics.push(undrawn);
            None
        }
        None => None,
    };
    if fold {
        diagnostics = per_glyph(diagnostics);
    }
    if diagnostics.iter().any(|d| d.severity() == Severity::Error) {
        return report.refuse(String::new(), &diagnostics);
    }
    let mut stdout = String::new();
    let _ = writeln!(stdout, "{} · {described}", args.text);
    describe_file(&mut stdout, &args.output, format, &machine_file);
    let _ = writeln!(stdout, "  profile   {} ({})", profile.id(), profile.name());
    let _ = writeln!(stdout, "  {size_label:<9} {size}");
    if let Some(path) = path {
        let _ = writeln!(stdout, "  path      {path}");
    }
    describe_plan(&mut stdout, &back, Some(profile));
    describe_threads(&mut stdout, &plan, format.palette().map(|id| Entries::Written(id.palette())));
    if let Some((path, image)) = &image {
        let _ = writeln!(stdout, "  preview   {} ({} × {} pixels)", path.display(), image.width, image.height);
    }
    let mut written: Vec<(&Path, &[u8])> = vec![(&args.output, &machine_file)];
    written.extend(image.as_ref().map(|(path, image)| (path.as_path(), image.png.as_slice())));
    let said = render_diagnostics(&diagnostics);
    report.sews((&args.output, format, &machine_file), (&plan, &back), Some(profile));
    if let Some((path, image)) = &image {
        report.say("preview", json!({ "path": report::text(path), "width": image.width, "height": image.height }));
    }
    if let Err(unwritten) = report.write(&written, &diagnostics, &said) {
        return unwritten;
    }
    Outcome { stdout, stderr: said, status: Status::Done }
}

/// The settings of `args` that set the text, at 100 %.
fn lettering_of(args: &LetteringArgs) -> Lettering {
    Lettering {
        scale: 100.0,
        letter_spacing: args.letter_spacing,
        word_spacing: args.word_spacing,
        line_height: args.line_height,
        align: args.align,
        back_and_forth: args.back_and_forth,
        trim: args.trim,
        color_sort: args.color_sort,
        widen_percent: args.widen_percent,
    }
}

/// `diagnostics` with what a glyph of a font file says several times said once, at the first time, with how
/// many times it said it: a letter whose tails each say `SC-E0009` says it once with its count, and a line of
/// text doesn't print thousands of lines. A glyph is its element and the parts digitizing made of it
/// (`glyph-3`, `glyph-3#12`). Nothing is left out of the count.
pub(crate) fn per_glyph(diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let glyph = |d: &Diagnostic| d.element.as_ref().map(|id| id.as_str().split('#').next().unwrap_or_default().to_string());
    let mut counts: BTreeMap<(Code, Option<String>), usize> = BTreeMap::new();
    for d in &diagnostics {
        *counts.entry((d.code, glyph(d))).or_default() += 1;
    }
    let mut out = Vec::with_capacity(diagnostics.len());
    let mut seen = BTreeSet::new();
    for d in diagnostics {
        let key = (d.code, glyph(&d));
        let times = counts.get(&key).copied().unwrap_or(1);
        if key.1.is_none() || times == 1 {
            out.push(d);
        } else if seen.insert(key) {
            let message = format!("{} This letter says it {times} times.", d.message);
            out.push(Diagnostic { message, ..d });
        }
    }
    out
}

/// The font file `font` names, with what it is called: the file itself, or a font of the craft-fonts checkout
/// `checkout`, the value of `CRAFT_FONTS_DIR`, by its family and style.
pub(crate) fn font_file(font: &Path, checkout: Option<std::ffi::OsString>, report: &Report<'_>) -> Result<(String, Vec<u8>), Outcome> {
    if font.is_file() {
        let name = font.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        return files::read_capped(font).map(|bytes| (name, bytes)).map_err(|error| Outcome::unread(font, &error));
    }
    let named = font.to_string_lossy();
    // Without a checkout of craft-fonts, a name that is no file is a path that can't be read, as before.
    let Some(dir) = checkout.filter(|dir| !dir.is_empty()) else {
        return Err(Outcome::unread(font, &io::Error::from(io::ErrorKind::NotFound)));
    };
    match craft_fonts::read(Path::new(&dir), &named) {
        Ok(Some(found)) => Ok(found),
        Ok(None) => Err(Outcome::usage(format!("`{named}` is no font file, no folder, and no font that craft-fonts' manifests list"))),
        Err(craft_fonts::Unread::Differs(differs)) => Err(report.refuse(String::new(), &[differs])),
        Err(craft_fonts::Unread::File(unread)) => Err(Outcome::usage(unread)),
    }
}

/// The first option of `args` given that sets an embroidery font alone: `--scale`, `--color-sort`,
/// `--back-and-forth`, `--widen-percent` or `--path`, each when it differs from its default.
fn embroidery_only(args: &LetteringArgs) -> Option<&'static str> {
    [
        ("--scale", args.scale.is_some()),
        ("--color-sort", args.color_sort != ColourSort::Off),
        ("--back-and-forth", !args.back_and_forth),
        ("--widen-percent", args.widen_percent != 0.0),
        ("--path", args.path.is_some()),
        ("--bend", args.bend != 0.0),
    ]
    .into_iter()
    .find_map(|(option, given)| given.then_some(option))
}

/// The first option of `args` given that sets a font file alone: `--face`, `--instance` or `--axes`, each
/// when it differs from its default.
fn file_only(args: &LetteringArgs) -> Option<&'static str> {
    [("--face", args.face != 0), ("--instance", !args.instance.eq_ignore_ascii_case(glyphs::INSTANCE.default)), ("--axes", args.axes.is_some())]
        .into_iter()
        .find_map(|(option, given)| given.then_some(option))
}

/// The label of the path Ink/Stitch's batch lettering sets its text along.
const BATCH_LETTERING: &str = "batch lettering";

/// The path of the SVG file `file` that a text is set along, with what the summary calls it: the path
/// labelled `batch lettering`, or else the first that paints. What reading the file said goes to `said`.
fn outline(file: &Path, said: &mut Vec<stitchcraft_core::Diagnostic>, report: &Report<'_>) -> Result<(String, Outline), Outcome> {
    let bytes = files::read_capped(file).map_err(|error| Outcome::unread(file, &error))?;
    let svg = stitchcraft_svg::read(&bytes, &Budget::DEFAULT).map_err(|unread| report.refuse(String::new(), &[unread]))?;
    said.extend(svg.warnings);
    let elements = svg.design.elements();
    let labelled = elements.iter().find(|element| element.name.as_deref() == Some(BATCH_LETTERING));
    let Some(element) = labelled.or_else(|| elements.first()) else {
        return Err(Outcome::usage(format!("{} has no path that paints to set the text along: give one a stroke", file.display())));
    };
    let named = if labelled.is_some() { format!("the path labelled `{BATCH_LETTERING}`") } else { format!("the first path, `{}`", element.id) };
    Ok((named, element.shape.path().clone()))
}

/// The font as the summary names it: its name, and its folder when that differs.
fn described(font: &Font, folder: &str) -> String {
    let name = &font.settings.name;
    if name.is_empty() || name == folder { folder.to_string() } else { format!("{name} ({folder})") }
}

/// The scale the text is set at, with the height that makes of the font's size when it gives one.
fn scale_line(font: &Font, scale: f64) -> String {
    let size = font.settings.size;
    if size > 0.0 { format!("{scale:.0} % ({:.1} mm tall)", size * scale / 100.0) } else { format!("{scale:.0} %") }
}

/// The files of the font in the folder `path`, each by its path in the folder with `/` between its parts:
/// those directly in it and directly in the folders in it, in the order of their paths.
pub(crate) fn folder(path: &Path) -> io::Result<Vec<(String, Vec<u8>)>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_dir() {
            for inner in std::fs::read_dir(entry.path())? {
                let inner = inner?;
                if inner.file_type()?.is_file() {
                    files.push((format!("{name}/{}", inner.file_name().to_string_lossy()), files::read_capped(&inner.path())?));
                }
            }
        } else {
            files.push((name, files::read_capped(&entry.path())?));
        }
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
pub(super) mod tests;
