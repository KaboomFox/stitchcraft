//! `stitch plan DESIGN -o FILE.pes`: plans a design for a machine and writes the machine file, and a
//! picture of it and a report when asked. `stitch export` is the same command, by the name a VectorCraft
//! user looks for.
//!
//! **Designs.** A design is an SVG file, or a VectorCraft document, which its extension tells apart
//! ([`Source`], `REQ-VC-008`). Both are read into the engine's design model by their adapters, and all
//! that follows is the same for both: one way through the engine, so a document sews as its SVG would.
//!
//! **Pictures.** A PNG, JPEG or HEIC file is a picture, which VectorCraft's command line traces in the machine's
//! threads ([`trace`], ADR-0015). From then on the document it saves is the design: read with `--auto`, so
//! that StitchCraft chooses every shape's stitches, written with `--traced` beside the other files, and
//! kept in a bug-report bundle in the picture's place. With `--subject`, the picture's subject is cut out
//! first and VectorCraft traces the cut-out ([`subject`], ADR-0019): what was kept is said before the rest,
//! `--cutout` writes the cut-out with the other files, and a report and a bundle record its marks and models.
//!
//! The engine does the planning (`stitchcraft_engine::plan`): it fits the plan to the machine and checks
//! it, so what comes back is written as it is. This command reads the design, prints what was said about
//! the design — element by element, and what the file format adds, such as DST's cuts before long jumps
//! (`SC-I0605`) — and writes the files. Nothing is written when anything said is an error, an element left
//! out included, except the report, which says why (`REQ-CLI-003`). The machine file, the picture and the
//! report are written all or none, and when one cannot be written, what was said about the design is
//! printed before it (`REQ-CLI-006`).
//!
//! What the summary, the report and the picture describe is the machine file as written, read back as a
//! machine reads it, in the design's colours (`REQ-CLI-008`): a DST machine cuts the thread before a long
//! jump, which the plan does not hold, and a PES file has no record for a trim at its very end.
//!
//! [`sew`] is the part a bug-report bundle records and replays (`super::bug_report`), so a bundle
//! reproduces exactly what this command does. When it finds a bug in StitchCraft (`SC-E0009`, or a panic),
//! this command writes a bundle next to the machine file it was asked for, and nothing else
//! (`REQ-CLI-002`). Everything it prints and writes is made before any file is written, and the bundle says
//! whether the panic came while planning or while drawing the picture, which a replay then draws too.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use serde_json::{Value, json};
use stitchcraft_core::{Budget, Code, Diagnostic, Severity};
use stitchcraft_engine::auto::DETAILS_FIRST;
use stitchcraft_engine::design::{Design, Reading, Turn};
use stitchcraft_engine::names::Names;
use stitchcraft_engine::{Laid, PlanOutcome, Stopped as Ordered};
use stitchcraft_formats::{Encoded, read_back};
use stitchcraft_plan::profiles;
use stitchcraft_plan::{FormatId, MachineProfile, Rgb, StitchPlan, TrimSupport};
use stitchcraft_render::{Image, Settings, Style};

use super::bug_report::{self, Phase, Run};
use super::report;
use super::{
    Entries, Outcome, Status, asked_profile, bundle_free, describe_file, describe_plan, describe_threads, distinct, output_format,
    render_diagnostics, write_files,
};
use crate::aside::AtOnce;
use crate::cli::{PlanArgs, SubjectArgs};
use crate::colours;
use crate::files::{self, Scratch, Unwritten};
use crate::fonts::FolderFonts;
use crate::patch;
use crate::phone;
use crate::photo::turns::{self, Taken};
use crate::photo::{Before, Laying, MOST_CHANGES};
use crate::resize;
use crate::rethread::{self, Change};
use crate::subject::{self, Provider, Stopped, Subject};
use crate::trace;

/// What a design file is, which decides how it is read: a VectorCraft document by its extension, in any
/// case ([`stitchcraft_vectorcraft::EXTENSIONS`]), and an SVG file otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// An SVG file, read by `stitchcraft-svg`.
    Svg,
    /// A VectorCraft document, read by `stitchcraft-vectorcraft`.
    VectorCraft,
}

impl Source {
    /// What the design at `path` is, by its extension.
    pub fn of(path: &Path) -> Source {
        let extension = path.extension().and_then(|extension| extension.to_str()).unwrap_or_default();
        let document = stitchcraft_vectorcraft::EXTENSIONS.iter().any(|known| extension.eq_ignore_ascii_case(known));
        if document { Source::VectorCraft } else { Source::Svg }
    }

    /// The part of the design file `bytes` its reader reads, which reads as the file does: a VectorCraft
    /// document's JSON without the images and other data after it ([`stitchcraft_vectorcraft::read_part`]),
    /// and an SVG file whole. A bug-report bundle keeps it.
    pub fn read_part(self, bytes: &[u8]) -> &[u8] {
        match self {
            Source::Svg => bytes,
            Source::VectorCraft => stitchcraft_vectorcraft::read_part(bytes),
        }
    }

    /// The machine the design file `bytes` keeps for itself: a VectorCraft document's, which StitchCraft's
    /// Design Settings filter keeps with it (`REQ-VC-013`). An SVG file keeps none.
    pub fn machine(self, bytes: &[u8]) -> Option<&'static MachineProfile> {
        match self {
            Source::Svg => None,
            Source::VectorCraft => stitchcraft_vectorcraft::machine(bytes, &Budget::DEFAULT),
        }
    }

    /// The design in `bytes`, read as this kind of file as `reading` asks, with what its reader said; or why
    /// it can't be read. A VectorCraft document's texts that have StitchCraft's Lettering effect sew in the fonts of
    /// the folder `STITCHCRAFT_FONTS` names ([`crate::fonts`], `REQ-VC-026`), and so do the text objects of
    /// either kind of file that automatic digitizing letters (`REQ-AUTO-069`).
    pub fn read(self, bytes: &[u8], reading: Reading) -> Result<(Design, Vec<Diagnostic>), Diagnostic> {
        match self {
            // An SVG file's reader has no fonts, so its text markers are read here (`REQ-SVG-016`).
            Source::Svg => {
                let svg = stitchcraft_svg::read_with(bytes, &Budget::DEFAULT, reading)?;
                // Nor has it fonts for the text objects automatic digitizing sews as lettering (`REQ-SVG-017`).
                let mut fonts = FolderFonts::from_env();
                let (design, lettered) = crate::text::lettered(svg.design, &svg.texts, &mut fonts)?;
                let (design, said) = crate::text::replaced(design, &[], &mut fonts)?;
                Ok((design, svg.warnings.into_iter().chain(lettered).chain(said).collect()))
            }
            Source::VectorCraft => self.read_counted(bytes, reading).map(|(design, warnings, _)| (design, warnings)),
        }
    }

    /// As [`Source::read`], with how many of the design's shapes the reading's `auto` alone digitized and how
    /// many sew as their settings say: none and none of an SVG file, which is digitized by default nowhere.
    pub fn read_counted(self, bytes: &[u8], reading: Reading) -> Result<(Design, Vec<Diagnostic>, Counted), Diagnostic> {
        match self {
            Source::Svg => self.read(bytes, reading).map(|(design, warnings)| (design, warnings, Counted::default())),
            Source::VectorCraft => stitchcraft_vectorcraft::read_in(bytes, &Budget::DEFAULT, reading, &mut FolderFonts::from_env()).map(|read| {
                let set = read.design.elements().iter().filter(|element| !element.automatic).count();
                (read.design, read.warnings, Counted { by_default: read.by_default, set })
            }),
        }
    }
}

/// How many shapes of a VectorCraft document the reading's `auto` alone digitized automatically, and how many
/// sew as their settings say, which the notice of the default gives (`REQ-AUTO-165`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    /// The shapes automatic only because the reading asked.
    pub by_default: usize,
    /// The shapes that sew as their settings say.
    pub set: usize,
}

impl Counted {
    /// `SC-I0924`, said when the default digitized a shape: how many it digitized, how many are set by hand,
    /// with StitchCraft effects or with markers, and the switch that sews them as drawn.
    pub fn notice(self) -> Option<Diagnostic> {
        let Counted { by_default, set } = self;
        let digitized = match by_default {
            0 => return None,
            1 => "1 shape without StitchCraft effects is".to_string(),
            many => format!("{many} shapes without StitchCraft effects are"),
        };
        let kept = match set {
            0 => String::new(),
            1 => ", and 1 shape is set by hand".to_string(),
            many => format!(", and {many} shapes are set by hand"),
        };
        let them = if by_default == 1 { "it" } else { "them" };
        let message = format!(
            "{digitized} digitized automatically, as a VectorCraft document is by default{kept}: plan it with --no-auto to sew {them} as drawn."
        );
        Some(Diagnostic::new(Code::AutoByDefault, message))
    }
}

/// A design planned for a machine and written in a format: what `stitch plan` writes, and what a
/// bug-report bundle records and replays.
#[derive(Debug)]
pub struct Sewn {
    /// Everything said: the reader's warnings, then the engine's diagnostics, then the format's notes.
    pub diagnostics: Vec<Diagnostic>,
    /// The plan, when the engine returned one.
    pub plan: Option<StitchPlan>,
    /// The machine file, when the plan could be written in the format.
    pub file: Option<Vec<u8>>,
    /// The machine file read back, with the plan's threads ([`read_back`]): what it sews.
    pub back: Option<StitchPlan>,
    /// The design's shapes, named and placed in the sewing order as the engine planned them.
    pub names: Names,
    /// Where the design lies in the hoop, when there is a plan.
    pub laid: Option<Laid>,
    /// How many shapes the reading's `auto` alone digitized, and how many sew as their settings say.
    pub counted: Counted,
    /// The box round the shapes of the design file as they are drawn, across and down, which `--size` scales.
    pub drawn: Option<[f64; 2]>,
    /// The fabric's colour, when the options or the document name it: its picture lies on it.
    pub fabric: Option<Rgb>,
}

impl Sewn {
    /// Whether StitchCraft found a bug in itself: a failed plan check (`SC-E0009`).
    pub fn found_a_bug(&self) -> bool {
        self.diagnostics.iter().any(|d| d.code == Code::InternalCheckFailed)
    }
}

/// The design file `design`, of the kind `source`, read as `reading` asks, planned for `profile` and written in
/// `format`, with `name` as the design name machines show, and the file read back.
pub fn sew(
    source: Source,
    design: &[u8],
    (reading, rules): (Reading, &[(String, String)]),
    profile: &MachineProfile,
    format: FormatId,
    name: &str,
) -> Sewn {
    let profile = profile.writing(format);
    let planned = |design: &Design| Ok::<_, Infallible>(stitchcraft_engine::plan(design, &profile, &Budget::DEFAULT));
    let Ok(sewn) = sew_by(source, design, (reading, rules), (format, name, profile.trims), planned);
    sewn
}

/// [`sew`], planned by `planned`, whose error is that it stopped.
fn sew_by<E>(
    source: Source,
    design: &[u8],
    (reading, rules): (Reading, &[(String, String)]),
    (format, name, trims): (FormatId, &str, TrimSupport),
    planned: impl FnOnce(&Design) -> Result<PlanOutcome, E>,
) -> Result<Sewn, E> {
    let (design, warnings, counted) = match read_counted(source, design, (reading, rules)) {
        Ok(read) => read,
        Err(unreadable) => {
            let names = Names::default();
            return Ok(Sewn {
                diagnostics: vec![unreadable],
                plan: None,
                file: None,
                back: None,
                names,
                laid: None,
                counted: Counted::default(),
                drawn: None,
                fabric: None,
            });
        }
    };
    let drawn = design.drawn().map(|drawn| [drawn.width(), drawn.height()]);
    let fabric = design.settings.fabric;
    Ok(Sewn { counted, drawn, fabric, ..written_as(planned(&design)?, warnings, format, name, (&rethread::among(rules), trims)) })
}

/// The design file `design`, of the kind `source`, read as `reading` asks, with the marks, guides and texts
/// `rules` gives and the rules' settings set on its automatic shapes, and what was said of it: what `stitch
/// plan` sews, and `stitch expand` expands. The error is the reader's, a file that can't be read.
pub fn read_design(source: Source, design: &[u8], (reading, rules): (Reading, &[(String, String)])) -> Result<(Design, Vec<Diagnostic>), Diagnostic> {
    read_counted(source, design, (reading, rules)).map(|(design, warnings, _)| (design, warnings))
}

/// As [`read_design`], with the [`Counted`] shapes of the design as read.
fn read_counted(
    source: Source,
    design: &[u8],
    (reading, rules): (Reading, &[(String, String)]),
) -> Result<(Design, Vec<Diagnostic>, Counted), Diagnostic> {
    // The marks of `--text` came with the rules (`REQ-CLI-020`): their letters are replaced before the
    // rules' settings are set on what is left.
    // So did the marks of `--keep` (`REQ-CLI-021`), given to the design as read, in percent of its box.
    let (marks, rules): (Vec<_>, Vec<_>) = rules.iter().cloned().partition(|(key, _)| key == crate::text::KEY);
    let (keeps, rules): (Vec<_>, Vec<_>) = rules.into_iter().partition(|(key, _)| key == crate::keep::KEY);
    // And the guides of `--guide` (`REQ-CLI-022`), after the design's own.
    let (guides, rules): (Vec<_>, Vec<_>) = rules.into_iter().partition(|(key, _)| key == crate::guide::KEY);
    // And how large and which way round the design sews (`REQ-CLI-056`, `REQ-CLI-057`), last, when all of it is there.
    let (sizes, rules): (Vec<_>, Vec<_>) = rules.into_iter().partition(|(key, _)| key == resize::SIZE);
    let (turns, rules): (Vec<_>, Vec<_>) = rules.into_iter().partition(|(key, _)| key == resize::TURN);
    let (basted, rules): (Vec<_>, Vec<_>) = rules.into_iter().partition(|(key, _)| key == resize::BASTE);
    let (fabrics, rules): (Vec<_>, Vec<_>) = rules.into_iter().partition(|(key, _)| key == colours::FABRIC);
    // And its border, if it is a patch (`REQ-CLI-072`).
    let (patches, rules): (Vec<_>, Vec<_>) = rules.into_iter().partition(|(key, _)| key == patch::PATCH);
    let patch = patch::read(&patches.iter().map(|(_, patch)| patch.as_str()).collect::<Vec<_>>())?;
    // The threads of `--thread` (`REQ-CLI-068`) are the plan's, not the design's: `sew_by` changes them.
    let rules: Vec<_> = rules.into_iter().filter(|(key, _)| key != rethread::THREAD).collect();
    let marks: Vec<&str> = marks.iter().map(|(_, mark)| mark.as_str()).collect();
    let keeps: Vec<&str> = keeps.iter().map(|(_, mark)| mark.as_str()).collect();
    let guides: Vec<&str> = guides.iter().map(|(_, guide)| guide.as_str()).collect();
    let sizes: Vec<&str> = sizes.iter().map(|(_, size)| size.as_str()).collect();
    let turns: Vec<&str> = turns.iter().map(|(_, turn)| turn.as_str()).collect();
    source.read_counted(design, reading).and_then(|(design, mut warnings, counted)| {
        let design = crate::guide::guided(crate::keep::kept(design, &keeps), &guides);
        let (design, said) =
            if marks.is_empty() { (design, Vec::new()) } else { crate::text::replaced(design, &marks, &mut FolderFonts::from_env())? };
        warnings.extend(said);
        let mut design = design.automatic_with(&rules);
        design.patch = patch;
        // A document may ask for its own basting line.
        design.settings.basting |= !basted.is_empty();
        // The fabric named here goes before the document's own.
        design.settings.fabric = fabrics.iter().find_map(|(_, fabric)| colours::fabric(fabric).ok()).or(design.settings.fabric);
        Ok((resize::resized(design, &sizes, &turns)?, warnings, counted))
    })
}

/// `design`, of which `warnings` were said, planned for `profile` and written in `format`, with `name` as the
/// design name machines show, and the file read back: what [`sew`] does with a design file read, and
/// `stitch lettering` with a text set.
pub fn sew_design(design: &Design, warnings: Vec<Diagnostic>, profile: &MachineProfile, format: FormatId, name: &str) -> Sewn {
    sew_design_in(design, warnings, profile, format, name, &[])
}

/// [`sew_design`] with the threads that `changes` give it.
pub fn sew_design_in(design: &Design, warnings: Vec<Diagnostic>, profile: &MachineProfile, format: FormatId, name: &str, changes: &[Change]) -> Sewn {
    // Planned for the format it is written in, whose limits the file then keeps.
    written_as(stitchcraft_engine::plan(design, &profile.writing(format), &Budget::DEFAULT), warnings, format, name, (changes, profile.trims))
}

/// What planning a design gave, `outcome`, written in `format` as [`sew_design`] does.
fn written_as(outcome: PlanOutcome, warnings: Vec<Diagnostic>, format: FormatId, name: &str, (changes, trims): (&[Change], TrimSupport)) -> Sewn {
    let (names, laid) = (outcome.names, outcome.laid);
    // The reader's warnings name the shapes they are about too (`REQ-AUTO-127`).
    let mut diagnostics = warnings;
    names.tell(&mut diagnostics);
    diagnostics.extend(outcome.diagnostics);
    let counted = Counted::default();
    let Some(plan) = outcome.plan else {
        return Sewn { diagnostics, plan: None, file: None, back: None, names, laid, counted, drawn: None, fabric: None };
    };
    let (plan, said) = rethread::rethreaded(plan, changes, trims);
    diagnostics.extend(said);
    match stitchcraft_formats::encode(&plan, format, name) {
        Ok(Encoded { bytes, notes }) => {
            diagnostics.extend(notes);
            let back = read_back(&bytes, &plan).map_err(|bug| diagnostics.push(bug)).ok();
            Sewn { diagnostics, plan: Some(plan), file: Some(bytes), back, names, laid, counted, drawn: None, fabric: None }
        }
        Err(e) => {
            diagnostics.push(e.diagnostic());
            Sewn { diagnostics, plan: Some(plan), file: None, back: None, names, laid, counted, drawn: None, fabric: None }
        }
    }
}

/// The picture `stitch plan --preview` draws of the file read back, `back`, on a machine that cuts as
/// `trims` says, the profile's: the realistic style at the default scale, on cloth of the colour `fabric` when it is named.
pub fn picture(back: &StitchPlan, trims: TrimSupport, fabric: Option<Rgb>) -> Result<Image, Diagnostic> {
    let settings = Settings::new(Style::Realistic, Settings::DEFAULT_SCALE)
        .ok_or_else(|| Diagnostic::new(Code::InternalCheckFailed, "The picture's default settings are out of range."))?;
    let settings = fabric.map_or(settings, |fabric| settings.on(fabric));
    stitchcraft_render::preview(back, trims, settings, &mut Budget::DEFAULT.meter()).map_err(|e| e.diagnostic())
}

/// The design name machines show for the design at `path`: its file name without the extension.
pub fn design_name(path: &Path) -> &str {
    path.file_stem().and_then(|s| s.to_str()).unwrap_or("design")
}

/// The machine the design file `design`, of the kind `source`, is planned for: the one `--profile` names,
/// `asked`, or else the one the file keeps, or else the reference machine.
pub fn machine_for(asked: Option<&'static MachineProfile>, source: Source, design: &[u8]) -> &'static MachineProfile {
    asked.or_else(|| source.machine(design)).unwrap_or(profiles::REFERENCE)
}

/// Runs `stitch plan`, a picture's subject cut out by the models built in when `--subject` asks.
pub fn run(args: &PlanArgs) -> Outcome {
    run_with(args, &subject::built_in)
}

/// Why the cut-out's options don't fit the design `stitch plan` is given: they are for a picture, and the
/// marks and `--cutout` take `--subject` (`REQ-CLI-015`).
fn subject_options(picture: bool, subject: &SubjectArgs) -> Result<(), &'static str> {
    if !picture && subject.given() {
        return Err("--subject and its options are for a picture, a PNG, JPEG or HEIC file");
    }
    if !subject.subject && subject.given() {
        return Err("--subject-box, --subject-point, --not-subject and --cutout take --subject");
    }
    Ok(())
}

/// Runs `stitch plan`, a picture's subject cut out by the models `models` gives when `--subject` asks.
pub fn run_with(args: &PlanArgs, models: &Provider) -> Outcome {
    if !args.sizes.is_empty() {
        return super::sizes::run(args, models);
    }
    let asked = match asked_profile(args.profile.as_deref()) {
        Ok(asked) => asked,
        Err(outcome) => return outcome,
    };
    let format = match output_format(args.format, &args.output) {
        Ok(format) => format,
        Err(outcome) => return outcome,
    };
    let picture = trace::is_picture(&args.design);
    if picture && args.reading.no_auto {
        return Outcome::usage("--no-auto is for a VectorCraft document: a picture is traced to be digitized automatically");
    }
    if !picture && args.tracing.given() {
        return Outcome::usage("--vectorcraft-cli, --colours, --keep-colour, --drop-colour and --traced are for a picture, a PNG, JPEG or HEIC file");
    }
    if let Err(why) = subject_options(picture, &args.subject) {
        return Outcome::usage(why);
    }
    let writes = [Some(&args.output), args.preview.as_ref(), args.report.as_ref(), args.tracing.traced.as_ref(), args.subject.cutout.as_ref()];
    let writes: Vec<&Path> = writes.into_iter().flatten().map(|p| p.as_path()).collect();
    if let Err(outcome) = distinct(&[&args.design], &writes) {
        return outcome;
    }
    if let Err(outcome) = bundle_free(&args.output, &args.design, writes.get(1..).unwrap_or_default()) {
        return outcome;
    }
    let bytes = match files::read_capped(&args.design) {
        Ok(bytes) => bytes,
        Err(e) => {
            return Outcome { stdout: String::new(), stderr: format!("stitch: cannot read {}: {e}\n", args.design.display()), status: Status::Io };
        }
    };
    let reading = args.reading.reading(Source::of(&args.design));
    // With `--subject`, the picture's subject is cut out, and VectorCraft traces the cut-out.
    // Turned, the picture lies in the hoop turned back.
    let tracing_for = &resize::turned_back(asked.unwrap_or(profiles::REFERENCE), args.turn.unwrap_or(Turn::NONE));
    let bytes = match if picture { phone::opened(bytes) } else { Ok(bytes) } {
        Ok(bytes) => bytes,
        Err(unopened) => return refuse(args, tracing_for, None, (&[unopened], None)),
    };
    // The colours a person keeps are read before anything runs: a mistake costs no cut-out and no trace.
    let tracing = match picture.then(|| trace::Tracing::asked(&args.tracing, &bytes, tracing_for, args.reading.told())).transpose() {
        Ok(tracing) => tracing,
        Err(why) => return Outcome::usage(why),
    };
    // So are the threads a person sews in place of others.
    let threads_of = if picture { tracing_for } else { machine_for(asked, Source::of(&args.design), &bytes) };
    let changes = match rethread::on(&args.thread, threads_of.palette.palette()) {
        Ok(changes) => changes,
        Err(why) => return Outcome::usage(why),
    };
    let bordered = match args.patch.as_ref().map(|patch| patch.rule(threads_of.palette.palette())).transpose() {
        Ok(rule) => rule,
        Err(why) => return Outcome::usage(why),
    };
    let cut = if args.subject.subject {
        match subject::cut(&bytes, &args.subject.marks.marks(), models) {
            Ok(cut) => Some(cut),
            Err(Stopped::Usage(why)) => return Outcome::usage(why),
            Err(Stopped::Said(said)) => return refuse(args, tracing_for, None, (&[said], None)),
        }
    } else {
        None
    };
    // What laying a photo finds that laying it again needs too.
    let before = RefCell::new(Before::default());
    // The models that find a photo's subject. Cut out, it is all there is of the picture.
    let finders = cut.is_none().then_some(models);
    // A picture is the document VectorCraft traces it into, every shape of it digitized automatically.
    let (source, design, reading, traced_said) = if let Some(tracing) = &tracing {
        let placed = cut.as_ref().map_or(bytes.as_slice(), |cut| cut.png.as_slice());
        match traced(args, tracing_for, (tracing, &mut before.borrow_mut(), finders), placed, cut.as_ref()) {
            Ok((document, said)) => (Source::VectorCraft, Cow::Owned(document), Reading { auto: true, ..reading }, said),
            Err(outcome) => return outcome,
        }
    } else {
        (Source::of(&args.design), Cow::Borrowed(bytes.as_slice()), reading, Vec::new())
    };
    let profile = machine_for(asked, source, &design);
    // The picture traced: the subject cut out of it, or itself.
    let placed = cut.as_ref().map_or(bytes.as_slice(), |cut| cut.png.as_slice());
    let mut rules = args.reading.rules_of(&traced_said, tracing.is_some() && trace::is_cut_out(placed));
    // A picture is traced at its size, a drawing scaled to it. A patch of either is as large as asked, or fits the hoop.
    let size =
        if args.patch.is_some() { args.tracing.size.or(picture.then_some(resize::Size::Hoop)) } else { args.tracing.size.filter(|_| !picture) };
    rules.extend(size.map(|size| size.rule(profile)));
    rules.extend(bordered);
    rules.extend(args.turn.map(resize::turn_rule));
    rules.extend(args.baste.then(|| (resize::BASTE.to_string(), "true".to_string())));
    rules.extend(changes.iter().map(Change::rule));
    let subject = cut.as_ref().map(|cut| &cut.record);
    let run = Run {
        design_path: &args.design,
        source,
        reading,
        rules: &rules,
        name: design_name(&args.design),
        design: &design,
        profile,
        format,
        says: None,
        subject,
    };
    // A panic is a bug in StitchCraft: with the design's bytes in hand, and where it came, a bundle can
    // reproduce it (`REQ-CLI-002`).
    let phase = Cell::new(Phase::Plan);
    // The picture traced again, laid as said.
    let again = |laying| {
        let tracing = trace::Tracing { laying, ..tracing.clone()? };
        Some(traced(args, tracing_for, (&tracing, &mut before.borrow_mut(), finders), placed, cut.as_ref()))
    };
    // The areas of the photo that take a neighbour's thread, and its document with them. A search that runs out of work
    // finds none, and the photo is laid again, which is said.
    let share = |ordered: &Ordered, document: &[u8]| {
        let (before, middle) = (before.borrow(), trace::middle(tracing.as_ref()?.size, tracing_for));
        let taken = turns::taken(ordered, before.seen.as_ref()?, middle, &mut Budget::DEFAULT.meter()).ok()??;
        let threads = taken.iter().map(|taken| (taken.shape, taken.thread)).collect();
        Some(stitchcraft_vectorcraft::recoloured(document, &threads, &Budget::DEFAULT).map(|document| (document, taken)))
    };
    catch_unwind(AssertUnwindSafe(|| planned(args, &run, &phase, (cut.as_ref(), &traced_said), (&share, &again)))).unwrap_or_else(|payload| {
        let message = bug_report::panic_message(payload.as_ref());
        let stopped =
            Outcome { stdout: String::new(), stderr: format!("stitch: StitchCraft stopped on a bug in itself: {message}\n"), status: Status::Bug };
        bug_report::beside(&args.output, &run, Err((&message, phase.get())), stopped)
    })
}

/// The document VectorCraft's command line traces the picture `bytes` into, for `profile`, as `tracing`
/// asks ([`trace::picture`]), with what was said of its kept threads; or what `stitch plan` ends with when
/// it doesn't: `SC-E0815` or `SC-E0816` and the report, or the folder VectorCraft saves into that can't be
/// made beside the machine file. What laying the same photo before found comes with `tracing`, and the models that find
/// its subject. `cut` is the subject the picture was cut out to, if it was.
fn traced(
    args: &PlanArgs,
    profile: &MachineProfile,
    tracing: (&trace::Tracing<'_>, &mut Before, Option<&Provider>),
    bytes: &[u8],
    cut: Option<&Subject>,
) -> Result<(Vec<u8>, Vec<Diagnostic>), Outcome> {
    let name = args.design.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let scratch = Scratch::beside(&args.output)
        .map_err(|error| Outcome::unwritten("", &Unwritten { path: args.output.clone(), error, written: Vec::new() }))?;
    trace::picture(&name, bytes, profile, tracing, &scratch).map_err(|untraced| refuse(args, profile, cut, (&[untraced], None)))
}

/// The thread changes of a design laid again when they are fewer than the `now` of the one before, which stays otherwise:
/// it is laid less simply. `next` is none for one that doesn't sew.
fn fewer(next: Option<usize>, now: usize) -> Option<usize> {
    next.filter(|next| *next < now)
}

/// The most thread changes that a design laid again is planned whole with, when the one before takes `now` and it can be laid
/// `left` more times: no more than a photo may take while there is another way to lay it, and then fewer than before.
fn most(left: usize, now: usize) -> usize {
    if left == 0 { now.saturating_sub(1) } else { MOST_CHANGES }
}

/// The document of a photo ordered as said, a few areas of which take a neighbour's thread for it to sew in
/// [`MOST_CHANGES`] thread changes, and those areas; nothing when none do, or for another design.
type Share<'a> = dyn Fn(&Ordered, &[u8]) -> Option<Result<(Vec<u8>, Vec<Taken>), Diagnostic>> + 'a;

/// A picture traced again, laid as said, and what was said of it, as [`traced`]; nothing for another design.
type Again<'a> = dyn Fn(Laying) -> Option<Result<(Vec<u8>, Vec<Diagnostic>), Outcome>> + 'a;

/// `stitch plan` once the design is read: planned and, unless StitchCraft found a bug in itself, written.
/// `phase` follows where it is, for a bundle, `cut` is the subject a picture was cut out to, and `traced`
/// what was said of the threads a picture keeps, which is said first.
/// A picture's traced document is written, and bundled, with the names its shapes were planned with
/// (`REQ-VC-033`): planned again, it gives them the same names and sews the same stitches.
/// A photo that takes more than [`MOST_CHANGES`] thread changes gives a few areas a neighbour's thread, `share`
/// (`REQ-CLI-036`), and where that doesn't do is traced `again`, laid more simply (`REQ-CLI-034`), unless `--colours` is
/// given. A laying that sews in more changes than it may is planned no further than its
/// order, which says how many it takes (`REQ-CLI-035`).
fn planned(
    args: &PlanArgs,
    run: &Run,
    phase: &Cell<Phase>,
    (cut, traced): (Option<&Subject>, &[Diagnostic]),
    (share, again): (&Share<'_>, &Again<'_>),
) -> Outcome {
    // A picture is planned with its details first too, where loose thread shows (`REQ-AUTO-274`). A document sews by its settings
    // alone, as the plug-in sews it.
    let picture = trace::is_picture(&args.design);
    let sewn = |design: &[u8]| {
        if !picture {
            return sew(run.source, design, (run.reading, run.rules), run.profile, run.format, run.name);
        }
        let planned =
            |design: &Design| Ok::<_, Infallible>(stitchcraft_engine::plan_tidy(design, &run.profile.writing(run.format), &Budget::DEFAULT, &AtOnce));
        let Ok(sewn) = sew_by(run.source, design, (run.reading, run.rules), (run.format, run.name, run.profile.trims), planned);
        sewn
    };
    // The error is the order of a design that takes more than `most` thread changes.
    let within = |design: &[u8], most: usize| {
        let planned = |design: &Design| stitchcraft_engine::plan_within(design, &run.profile.writing(run.format), &Budget::DEFAULT, most, &AtOnce);
        sew_by(run.source, design, (run.reading, run.rules), (run.format, run.name, run.profile.trims), planned)
    };
    // Nothing of a design that doesn't sew.
    let changes = |sewn: &Result<Sewn, Ordered>| match sewn {
        Ok(sewn) => {
            let sews = !sewn.diagnostics.iter().any(|said| said.severity() == Severity::Error);
            sewn.plan.as_ref().filter(|_| sews).map(|plan| plan.stats().color_changes)
        }
        Err(ordered) => Some(ordered.changes()),
    };
    let is = |code: Code| args.tracing.colours.is_none() && traced.iter().any(|said| said.code == code);
    let (photo, lays) = (is(Code::PhotoLaid), is(Code::PhotoLaid) || is(Code::PatchLaid));
    let mut kept = if photo { within(run.design, MOST_CHANGES) } else { Ok(sewn(run.design)) };
    let (mut document, mut traced) = (Cow::Borrowed(run.design), traced.to_vec());
    if let Err(ordered) = &kept
        && let Some(shared) = share(ordered, run.design)
    {
        match shared {
            Ok((design, taken)) => {
                let next = within(&design, MOST_CHANGES);
                if let Some(now) = changes(&next).filter(|now| *now <= MOST_CHANGES) {
                    traced.push(trace::threads_shared(ordered.changes(), now, &taken));
                    (kept, document) = (next, Cow::Owned(design));
                }
            }
            Err(said) => traced.push(said),
        }
    }
    let first = changes(&kept).filter(|first| lays && *first > MOST_CHANGES);
    let mut now = first.unwrap_or_default();
    for (left, laying) in (0..Laying::AGAIN.len()).rev().zip(Laying::AGAIN) {
        if now <= MOST_CHANGES {
            break;
        }
        match again(laying) {
            // The one before stays, unless this one sews with fewer.
            Some(Ok((design, said))) => {
                let next = within(&design, most(left, now));
                if let Some(fewer) = fewer(changes(&next), now) {
                    (kept, document, traced, now) = (next, Cow::Owned(design), said, fewer);
                }
            }
            Some(Err(outcome)) => return outcome,
            None => break,
        }
    }
    let mut sewn = kept.unwrap_or_else(|_| sewn(&document));
    if let Some(first) = first {
        traced.push(trace::laid_again(first, sewn.plan.as_ref().map_or(now, |plan| plan.stats().color_changes)));
    }
    let run = &Run { design: &document, says: run.says.clone(), ..*run };
    sewn.diagnostics.splice(0..0, traced);
    // A VectorCraft document digitized by default says so first, and how to sew it as drawn (`REQ-AUTO-165`).
    let notice = (!picture && args.reading.by_default(run.source)).then(|| sewn.counted.notice()).flatten();
    sewn.diagnostics.splice(0..0, notice);
    let named = match picture.then(|| stitchcraft_vectorcraft::named(run.design, &nodes(&sewn.names), &Budget::DEFAULT)) {
        Some(Ok(named)) => Some(named),
        Some(Err(said)) => {
            sewn.diagnostics.push(said);
            None
        }
        None => None,
    };
    // A bundle's replay sews the document in the order that was taken.
    let rules = in_order(run.rules, &sewn.diagnostics);
    let run = &run.of(named.as_deref().unwrap_or(run.design), &rules);
    if sewn.found_a_bug() {
        let refused = refuse(args, run.profile, cut, (&sewn.diagnostics, Some(&sewn.names)));
        return bug_report::beside(&args.output, run, Ok(&sewn), refused);
    }
    written(args, run, sewn, phase, cut)
}

/// `rules` with the order of the plan that `said` tells of: its details first, where it says so (`REQ-AUTO-274`).
fn in_order(rules: &[(String, String)], said: &[Diagnostic]) -> Vec<(String, String)> {
    let first = said.iter().any(|said| said.code == Code::AutoDetailsFirst);
    rules.iter().cloned().chain(first.then(|| (DETAILS_FIRST.to_string(), "true".to_string()))).collect()
}

/// The name of each shape of a VectorCraft document that `names` names, by its object's id: the shapes
/// whose ids are `vc:` and a number.
fn nodes(names: &Names) -> BTreeMap<u64, String> {
    let node = |element: &str| element.strip_prefix("vc:").and_then(|id| id.parse().ok());
    names.sewing_order().into_iter().filter_map(|shape| Some((node(&shape.element)?, shape.name.clone()?))).collect()
}

/// What `stitch plan` writes for the design `sewn`, of `run`: the machine file, and the picture, the report,
/// the traced document and the cut-out `cut` asked for, all or none (`REQ-CLI-006`), each made, with what is
/// printed, before any is written. When anything said is an error, only the report (`REQ-CLI-003`).
fn written(args: &PlanArgs, run: &Run, sewn: Sewn, phase: &Cell<Phase>, cut: Option<&Subject>) -> Outcome {
    let (profile, format) = (run.profile, run.format);
    let Sewn { mut diagnostics, plan: Some(plan), file: Some(machine_file), back: Some(back), names, drawn, fabric, .. } = sewn else {
        return refuse(args, profile, cut, (&sewn.diagnostics, Some(&sewn.names)));
    };
    // The picture is drawn before anything is written, so that one that cannot be drawn stops the rest too.
    phase.set(Phase::Picture);
    let image = match args.preview.as_ref().map(|path| (path, picture(&back, profile.trims, fabric))) {
        Some((path, Ok(image))) => Some((path, image)),
        Some((_, Err(e))) => {
            diagnostics.push(e);
            None
        }
        None => None,
    };
    phase.set(Phase::Writing);
    // An element left out with an error leaves the rest of the design planned (`REQ-GEN-002`), but a machine
    // file without it is not the design: Ink/Stitch writes no file when an element fails, and neither does
    // this command.
    if diagnostics.iter().any(|d| d.severity() == Severity::Error) {
        return refuse(args, profile, cut, (&diagnostics, Some(&names)));
    }
    // What the cut-out kept is said first, as it came first.
    let diagnostics: Vec<Diagnostic> = cut.iter().map(|cut| cut.said.clone()).chain(diagnostics).collect();
    let made = Made { file: Some((format, &machine_file)), planned: Some((&plan, &back)), subject: run.subject, names: Some(&names), drawn };
    let report = args.report.as_ref().map(|path| (path, report(args, profile, &made, &diagnostics)));
    let mut stdout = summary(args, profile, format, (&plan, &back), &machine_file);
    if let Some((path, image)) = &image {
        let _ = writeln!(stdout, "  preview   {} ({} × {} pixels)", path.display(), image.width, image.height);
    }
    if let Some((path, _)) = &report {
        let _ = writeln!(stdout, "  report    {}", path.display());
    }
    // Only a picture takes `--traced`, and its design is the document VectorCraft traced it into.
    let traced = args.tracing.traced.as_ref().map(|path| (path.as_path(), run.design));
    if let Some((path, _)) = traced {
        let _ = writeln!(stdout, "  traced    {}", path.display());
    }
    let cutout = args.subject.cutout.as_ref().zip(cut).map(|(path, cut)| (path.as_path(), cut.png.as_slice()));
    if let (Some((path, _)), Some(cut)) = (cutout, cut) {
        let [width, height] = cut.cropped;
        let _ = writeln!(stdout, "  cutout    {} ({width} × {height} pixels)", path.display());
    }
    let mut files: Vec<(&Path, &[u8])> = vec![(&args.output, &machine_file)];
    files.extend(image.as_ref().map(|(path, image)| (path.as_path(), image.png.as_slice())));
    files.extend(report.as_ref().map(|(path, text)| (path.as_path(), text.as_bytes())));
    files.extend(traced);
    files.extend(cutout);
    let said = render_diagnostics(&diagnostics);
    if let Err(unwritten) = write_files(&files, &said) {
        return unwritten;
    }
    Outcome { stdout, stderr: said, status: Status::Done }
}

/// Nothing is written but the report, which says why: what the cut-out `cut` kept, if a picture was cut out,
/// and `diagnostics`, with the design's shapes, `names`, when it was planned.
fn refuse(args: &PlanArgs, profile: &MachineProfile, cut: Option<&Subject>, (diagnostics, names): (&[Diagnostic], Option<&Names>)) -> Outcome {
    let diagnostics: Vec<Diagnostic> = cut.iter().map(|cut| cut.said.clone()).chain(diagnostics.iter().cloned()).collect();
    let made = Made { file: None, planned: None, subject: cut.map(|cut| &cut.record), names, drawn: None };
    if let Some(path) = &args.report
        && let Err(unwritten) = write_files(&[(path, report(args, profile, &made, &diagnostics).as_bytes())], &render_diagnostics(&diagnostics))
    {
        return unwritten;
    }
    Outcome::refuse(String::new(), &diagnostics)
}

/// What a report describes besides what was said: the machine file written, the plan and the file read back,
/// the record of a picture's cut-out, and the design's shapes when it was planned.
#[derive(Clone, Copy)]
struct Made<'a> {
    file: Option<(FormatId, &'a [u8])>,
    planned: Option<(&'a StitchPlan, &'a StitchPlan)>,
    subject: Option<&'a subject::Record>,
    names: Option<&'a Names>,
    drawn: Option<[f64; 2]>,
}

/// What is written and what the machine will ask for: the file's size and counts, read `back`, and the
/// threads of the `plan`.
fn summary(args: &PlanArgs, profile: &MachineProfile, format: FormatId, (plan, back): (&StitchPlan, &StitchPlan), machine_file: &[u8]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{}", args.design.display());
    describe_file(&mut out, &args.output, format, machine_file);
    let _ = writeln!(out, "  profile   {} ({})", profile.id, profile.name);
    describe_plan(&mut out, back, Some(profile));
    describe_threads(&mut out, plan, format.palette().map(|id| Entries::Written(id.palette())));
    shares::describe(&mut out, &shares::shares(plan));
    out
}

/// The report: the design, the machine file if one was written, its counts and size, read back, the plan's
/// threads, the record of a picture's cut-out, every diagnostic with its element and its shape's name, and
/// the shapes in their sewing order (`REQ-CLI-023`).
fn report(args: &PlanArgs, profile: &MachineProfile, made: &Made, diagnostics: &[Diagnostic]) -> String {
    let Made { file, planned, subject, names, drawn } = *made;
    let mut report = json!({
        "design": report::text(&args.design),
        "profile": profile.id,
        "diagnostics": diagnostics.iter().map(report::diagnostic).collect::<Vec<Value>>(),
    });
    if let Some(names) = names {
        let shape = |shape: &&stitchcraft_engine::names::Shape| json!({ "name": shape.name, "element": shape.element, "thread": shape.thread.to_string(), "kind": shape.kind.label(), "place": shape.place });
        report["shapes"] = names.sewing_order().iter().map(shape).collect();
    }
    if let Some((format, bytes)) = file {
        report["file"] = report::file(&args.output, format.name(), bytes);
    }
    if let Some((plan, back)) = planned {
        for (key, value) in report::counts(back, Some(profile)) {
            report[key] = value;
        }
        report["threads"] = report::threads(plan);
        let share = |share: &shares::Share<'_>| json!({ "color": share.thread.color.to_string(), "name": share.thread.name, "stitches": share.stitches, "percent": share.percent(), "threaded": share.threaded });
        report["shares"] = shares::shares(plan).iter().map(share).collect();
    }
    if let Some(drawn) = drawn {
        report["drawn_mm"] = json!(drawn.map(report::tenth));
    }
    if let Some(subject) = subject {
        report["subject"] = serde_json::to_value(subject).unwrap_or_default();
    }
    let mut text = serde_json::to_string_pretty(&report).unwrap_or_default();
    text.push('\n');
    text
}

mod shares;

#[cfg(test)]
mod tests;
