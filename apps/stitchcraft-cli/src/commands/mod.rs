//! The subcommands. Each returns an [`Outcome`] — what to print and how to exit — instead of printing,
//! so the commands are tested without capturing the terminal.

pub mod bug_report;
pub mod compare;
pub mod convert;
pub mod cutout;
pub mod describe;
pub mod expand;
pub mod explain;
pub mod font;
pub mod inspect;
pub mod join;
pub mod lettering;
pub mod many;
pub mod mcp;
pub mod names;
pub mod objects;
pub mod palette;
pub mod plan;
pub mod preview;
pub mod profiles;
pub mod report;
pub mod sizes;
pub mod testsheet;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sha2::{Digest, Sha256};
use stitchcraft_core::{Code, Diagnostic, Fix, Severity};
use stitchcraft_formats::Decoded;
use stitchcraft_plan::palette::{Palette, PaletteEntry, words};
use stitchcraft_plan::{FormatId, MachineProfile, StitchPlan, Thread, TrimSupport, needs};

use crate::cli::Command;
use crate::files::{self, Unwritten};

/// Runs `command`.
pub fn run(command: &Command) -> Outcome {
    match command {
        Command::Plan(args) => plan::run(args),
        Command::Objects(args) => objects::run(args),
        Command::Expand(args) => expand::run(args),
        Command::Lettering(args) => lettering::run(args),
        Command::Font(args) => font::run(args),
        Command::Testsheet(args) => testsheet::run(args),
        Command::Inspect(args) => inspect::run(args),
        Command::Compare(args) => compare::run(args),
        Command::Preview(args) => preview::run(args),
        Command::Convert(args) => convert::run(args),
        Command::Join(args) => join::run(args),
        Command::Names(args) => names::run(args),
        Command::Profiles(report) => profiles::run(report),
        Command::Palette(args) => palette::run(args),
        Command::Cutout(args) => cutout::run(args),
        Command::Mcp(args) => mcp::run(args),
        Command::Describe(args) => describe::run(args),
        Command::Explain { code, report } => explain::run(code, report),
        Command::BugReport(args) => bug_report::run(args),
    }
}

/// What a command wants to say, and how the program ends.
#[derive(Debug)]
pub struct Outcome {
    /// For standard output: results.
    pub stdout: String,
    /// For standard error: diagnostics and errors.
    pub stderr: String,
    /// The exit status.
    pub status: Status,
}

/// Exit statuses. `stitch --help`, the command-line reference and `stitch describe` list them from [`Status::ALL`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Done; warnings may have been printed.
    Done = 0,
    /// The design or file has errors; nothing was written.
    DesignErrors = 1,
    /// The command line was wrong.
    Usage = 2,
    /// A file could not be read or written.
    Io = 3,
    /// StitchCraft found a bug in itself; a bug-report bundle was written where it could be.
    Bug = 4,
}

impl Status {
    /// Every status, in order.
    pub const ALL: &'static [Status] = &[Status::Done, Status::DesignErrors, Status::Usage, Status::Io, Status::Bug];

    /// What the status means, for people and for programs.
    pub const fn meaning(self) -> &'static str {
        match self {
            Status::Done => "done; warnings may have been printed",
            Status::DesignErrors => "the design or file has errors, and nothing was written but the report asked for",
            Status::Usage => "the command line is wrong",
            Status::Io => "a file could not be read or written",
            Status::Bug => "a bug in StitchCraft; a bug-report bundle is written where it can be (see `stitch bug-report`)",
        }
    }

    /// The statuses as `stitch --help` lists them.
    pub fn help() -> String {
        Status::ALL.iter().fold("Exit status:\n".to_string(), |mut help, status| {
            let _ = writeln!(help, "  {}  {}", *status as u8, status.meaning());
            help
        })
    }
}

impl From<Status> for ExitCode {
    fn from(status: Status) -> ExitCode {
        ExitCode::from(status as u8)
    }
}

impl Outcome {
    /// Success with `stdout`.
    pub fn done(stdout: String) -> Self {
        Outcome { stdout, stderr: String::new(), status: Status::Done }
    }

    /// A usage error.
    pub fn usage(message: impl AsRef<str>) -> Self {
        Outcome { stdout: String::new(), stderr: format!("stitch: {}\n", message.as_ref()), status: Status::Usage }
    }

    /// A file could not be read.
    fn unread(path: &Path, error: &std::io::Error) -> Self {
        Outcome { stdout: String::new(), stderr: format!("stitch: cannot read {}: {error}\n", path.display()), status: Status::Io }
    }

    /// Files that could not be written (`unwritten`), after `said`, what was said about the design: which
    /// file, why, and which files were written (REQ-CLI-006).
    fn unwritten(said: &str, unwritten: &Unwritten) -> Self {
        let mut stderr = format!("{said}stitch: cannot write {}: {}\n", unwritten.path.display(), unwritten.error);
        if unwritten.written.is_empty() {
            stderr.push_str("nothing was written\n");
        } else {
            let written: Vec<String> = unwritten.written.iter().map(|path| path.display().to_string()).collect();
            let _ = writeln!(stderr, "only {} written", written.join(", ") + if written.len() == 1 { " was" } else { " were" });
        }
        Outcome { stdout: String::new(), stderr, status: Status::Io }
    }

    /// Errors in the design: `stderr` (warnings found so far) and the diagnostics, and nothing written. A
    /// failed internal check (`SC-E0009`) is a bug in StitchCraft, not in the design, and ends with
    /// [`Status::Bug`].
    pub fn refuse(stderr: String, diagnostics: &[Diagnostic]) -> Self {
        let bug = diagnostics.iter().any(|d| d.code == Code::InternalCheckFailed);
        let status = if bug { Status::Bug } else { Status::DesignErrors };
        Outcome { stdout: String::new(), stderr: stderr + &render_diagnostics(diagnostics) + "nothing was written\n", status }
    }
}

/// The bytes of the machine file at `path` and what they say, or `SC-E0603` for a file that is not a machine
/// file StitchCraft reads. The outcome is that of a file that can't be read at all.
pub fn read_machine_file(path: &Path) -> Result<Result<(Vec<u8>, Decoded), Diagnostic>, Outcome> {
    let bytes = files::read_capped(path).map_err(|e| Outcome::unread(path, &e))?;
    Ok(stitchcraft_formats::decode(&bytes).map(|decoded| (bytes, decoded)).map_err(|e| e.diagnostic()))
}

/// The readers' warnings about `decoded`, one `warning:` line each.
pub fn reader_warnings(decoded: &Decoded) -> String {
    decoded.warnings.iter().map(|w| format!("warning: {w}\n")).collect()
}

/// A usage error when a file a command writes is a file it reads, or another it writes: the one written
/// last would replace the other, and a design or a file made from it would be lost (`REQ-CLI-007`). Paths
/// are compared where they lead, through links and `..`, and a file that does not exist yet by its folder.
/// One whose folder does not exist either is left to fail when it is written.
pub fn distinct(reads: &[&Path], writes: &[&Path]) -> Result<(), Outcome> {
    let writes: Vec<(&Path, Option<PathBuf>)> = writes.iter().map(|path| (*path, resolved(path))).collect();
    for (i, (path, at)) in writes.iter().enumerate() {
        let Some(at) = at else { continue };
        if let Some(read) = reads.iter().find(|read| resolved(read).as_ref() == Some(at)) {
            return Err(Outcome::usage(format!(
                "writing {} would replace {}, which it is made from: name another file",
                path.display(),
                read.display()
            )));
        }
        if let Some((other, _)) = writes.iter().take(i).find(|(_, other)| other.as_ref() == Some(at)) {
            return Err(Outcome::usage(format!("{} and {} are the same file: give each its own", other.display(), path.display())));
        }
    }
    Ok(())
}

/// A usage error when the bundle a bug in writing `output` would leave ([`bug_report::bundle_path`],
/// `REQ-CLI-002`) is `read`, the file the command reads, or one of `writes`, the other files it writes: the
/// bundle would replace it (`REQ-CLI-007`).
pub fn bundle_free(output: &Path, read: &Path, writes: &[&Path]) -> Result<(), Outcome> {
    let bundle = bug_report::bundle_path(output);
    let Some(at) = resolved(&bundle) else { return Ok(()) };
    if resolved(read).as_ref() == Some(&at) {
        return Err(Outcome::usage(format!(
            "a bug-report bundle for {} would replace {}, which it is made from: name the output another file",
            output.display(),
            read.display()
        )));
    }
    match writes.iter().find(|write| resolved(write).as_ref() == Some(&at)) {
        Some(write) => Err(Outcome::usage(format!(
            "{} is where a bug-report bundle for {} would be written: name it another file",
            write.display(),
            output.display()
        ))),
        None => Ok(()),
    }
}

/// Where `path` leads: the file itself, or a file of that name in its folder when the file does not exist.
fn resolved(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok().or_else(|| {
        let name = path.file_name()?;
        let folder = path.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
        std::fs::canonicalize(folder).ok().map(|folder| folder.join(name))
    })
}

/// Writes each of `files`, a path and its bytes, all or none ([`files::write_all`]). When one cannot be
/// written, the outcome says so after `said`, what was said about the design.
pub fn write_files(files: &[(&Path, &[u8])], said: &str) -> Result<(), Outcome> {
    files::write_all(files).map_err(|unwritten| Outcome::unwritten(said, &unwritten))
}

/// The machine profile `--profile` names, `id`, when it names one; the usage error when StitchCraft has no
/// profile of that name.
pub fn asked_profile(id: Option<&str>) -> Result<Option<MachineProfile>, Outcome> {
    id.map(|id| {
        stitchcraft_plan::profiles::find(id).ok_or_else(|| {
            let own = profiles::own_hoop();
            Outcome::usage(format!("there is no profile `{id}`; `stitch profiles` shows them, and {own}"))
        })
    })
    .transpose()
}

/// The format `--format` names, or else the one `output`'s extension names.
pub fn output_format(flag: Option<crate::cli::Format>, output: &Path) -> Result<FormatId, Outcome> {
    let extension = output.extension().and_then(|e| e.to_str()).and_then(FormatId::from_extension);
    flag.map(FormatId::from).or(extension).ok_or_else(|| {
        Outcome::usage(format!("cannot tell the format of `{}`: name it .pes, .dst, .jef, .exp or .vp3, or use --format", output.display()))
    })
}

/// A written machine file, as report lines (`  file      …`, `  sha256    …`): the checksum is how a
/// sew-out report names exactly the bytes that were sewn.
pub fn describe_file(out: &mut String, output: &Path, format: FormatId, bytes: &[u8]) {
    let _ = writeln!(out, "  file      {} ({}, {} bytes)", output.display(), format.name(), bytes.len());
    let _ = writeln!(out, "  sha256    {}", hex(&Sha256::digest(bytes)));
}

/// `bytes` in lower-case hexadecimal.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Bytes from lower- or upper-case hexadecimal, two digits each: what [`hex`] wrote.
pub fn unhex(text: &str) -> Option<Vec<u8>> {
    let digits = text.as_bytes();
    if !digits.len().is_multiple_of(2) {
        return None;
    }
    digits.chunks(2).map(|pair| std::str::from_utf8(pair).ok().and_then(|pair| u8::from_str_radix(pair, 16).ok())).collect()
}

/// The plan's size and counts, and about how long it sews, as report lines (`  size      …`, `  stitches  …`, `  time      …`). When it has trims and
/// the `machine` it is for makes none, a line that says so: PES flags every jump as a trim
/// (`REQ-FMT-010`), and such a machine, the reference PE800 among them (MC-1), sews on over each.
pub fn describe_plan(out: &mut String, plan: &StitchPlan, machine: Option<&MachineProfile>) {
    if let Some(b) = plan.bounds() {
        let _ = writeln!(out, "  size      {:.1} × {:.1} mm", b.width(), b.height());
    }
    let _ = writeln!(out, "  stitches  {}", counts(plan));
    if let Some(note) = machine.and_then(|machine| trims_unmade(plan, machine)) {
        let _ = writeln!(out, "  trims     {note}");
    }
    let minutes = needs::minutes(plan.stats().stitches, machine);
    let _ = writeln!(
        out,
        "  time      about {minutes} {} of sewing at {} stitches a minute",
        if minutes == 1 { "minute" } else { "minutes" },
        needs::speed(machine)
    );
}

/// When `plan` has trims that `machine` doesn't make, what that means for the person sewing it.
pub fn trims_unmade(plan: &StitchPlan, machine: &MachineProfile) -> Option<&'static str> {
    (machine.trims == TrimSupport::None && plan.stats().trims > 0).then_some("the machine makes none of them: cut the jump threads by hand")
}

/// "274 stitches, 7 jumps, 7 trims, 0 colour changes, 1 stop": the plan's counts, as people say them.
pub fn counts(plan: &StitchPlan) -> String {
    let stats = plan.stats();
    [(stats.stitches, "stitch", "stitches"), (stats.jumps, "jump", "jumps"), (stats.trims, "trim", "trims")]
        .into_iter()
        .chain([(stats.color_changes, "colour change", "colour changes"), (stats.stops, "stop", "stops")])
        .map(|(n, one, many)| format!("{n} {}", if n == 1 { one } else { many }))
        .collect::<Vec<_>>()
        .join(", ")
}

/// What a palette says of the threads a report lists, for a format that stores palette indices.
#[derive(Clone, Copy)]
pub enum Entries<'p> {
    /// The entries a file holds, read with this palette: a thread that is none of them, an index the
    /// palette doesn't have, is named as it is.
    Held(&'p Palette),
    /// The entries a writer gives the threads ([`Palette::assign`], `REQ-THREAD-002`).
    Written(&'p Palette),
}

/// What a list calls `thread`: its name, or else its colour in plain words.
pub fn thread_name(thread: &Thread) -> String {
    thread.name.clone().unwrap_or_else(|| words(thread.color))
}

/// The threads the machine asks for, one line each, with the palette entry a machine shows for each: the
/// entry the file has, or is written with, as `entries` says, and with about how much of it is sewn.
pub fn describe_threads(out: &mut String, plan: &StitchPlan, entries: Option<Entries<'_>>) {
    let colors = plan.color_entries();
    let assigned = match entries {
        Some(Entries::Written(palette)) => palette.assign_plan(plan),
        Some(Entries::Held(_)) | None => None,
    };
    for ((i, entry), metres) in colors.iter().enumerate().zip(needs::metres(plan)) {
        let thread = entry.thread;
        let name = thread_name(thread);
        let mut line = format!("{}. {name} ({})", i + 1, thread.color);
        let shown = |line: &mut String, palette: &Palette, entry: &PaletteEntry| {
            let _ = write!(line, ", shown as {} {} \"{}\"", palette.name, entry.index, entry.name);
        };
        match entries {
            Some(Entries::Held(palette)) => match palette.entry_of(thread) {
                Some(held) => shown(&mut line, palette, held),
                None => {
                    let _ = write!(line, ", not one of {}'s colours", palette.name);
                }
            },
            Some(Entries::Written(palette)) => {
                if let Some(written) = assigned.as_ref().and_then(|a| a.entries.get(i)) {
                    shown(&mut line, palette, written);
                }
            }
            None => {}
        }
        let _ = write!(line, ", about {}", long(metres));
        if entry.stop {
            line.push_str(" — a stop: keep the same thread");
        }
        let _ = writeln!(out, "  {:<10}{line}", if i == 0 { "threads" } else { "" });
    }
}

/// `metres` of thread as people say them: to a tenth under 10 m, and whole from there.
fn long(metres: f64) -> String {
    if metres < 9.95 { format!("{:.1} m", metres.max(0.1)) } else { format!("{metres:.0} m") }
}

/// `text` another program wrote, or a bug-report bundle holds, as it can be printed: each character a
/// terminal would act on or not show as itself (control characters, line breaks among them, and invisible
/// format characters) as its escape, `\u{1b}` (`REQ-CLI-004`).
pub fn printable(text: &str) -> String {
    text.chars()
        .map(|c| {
            let escaped = c.escape_debug().to_string();
            if c.is_control() || escaped.starts_with("\\u") { escaped } else { c.to_string() }
        })
        .collect()
}

/// How many shapes say the rule their parts sewed by (`SC-I0912`), each on a line of its own, at the most:
/// a traced photo has a hundred shapes or more, and they are counted in one line instead.
const RULES_SHOWN: usize = 3;

/// Diagnostics as people read them: each one's headline ([`Diagnostic::headline`]), then its fix indented.
/// The rules that more than `RULES_SHOWN` shapes sewed by (`SC-I0912`) are counted in one line, where the
/// first of them was said: a report lists each.
pub fn render_diagnostics(diagnostics: &[Diagnostic]) -> String {
    let rules = diagnostics.iter().filter(|d| d.code == Code::AutoRule).count();
    let mut counted = rules <= RULES_SHOWN;
    let mut out = String::new();
    for d in diagnostics {
        if d.code == Code::AutoRule && rules > RULES_SHOWN {
            if !counted {
                out.push_str(&format!("info {}: {rules} shapes each say which rule chose their stitches. A report (--report) lists them.\n", d.code));
            }
            counted = true;
            continue;
        }
        out.push_str(&d.headline());
        out.push('\n');
        if let Some(fix) = &d.fix {
            let label = if matches!(fix, Fix::Apply(_)) { "fix" } else { "hint" };
            out.push_str(&format!("  {label}: {}\n", fix.describe()));
        }
        if d.severity() == Severity::Error {
            out.push_str(&format!("  more: stitch explain {}\n", d.code));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn a_thread_s_length_has_a_tenth_under_10_metres_and_is_never_nothing() {
        assert_eq!([0.0, 0.44, 9.94, 9.95, 12.6].map(long), ["0.1 m", "0.4 m", "9.9 m", "10 m", "13 m"]);
    }

    #[test]
    fn req_auto_036_the_rules_of_many_shapes_are_counted_in_one_line() {
        let rule = |id: &str| {
            let element = stitchcraft_core::ElementId::new(id).unwrap();
            Diagnostic::new(Code::AutoRule, "This shape sews by the rule area.")
                .with_element(element)
                .with_fix(Fix::Hint("Set `auto_stitch`.".to_string()))
        };
        let digitized = Diagnostic::new(Code::AutoDigitized, "4 shapes are digitized automatically: all sew as tatami fills.");
        // Up to 3 shapes say their rule each, with its hint.
        let few = render_diagnostics(&[digitized.clone(), rule("a"), rule("b"), rule("c")]);
        assert_eq!(few.matches("info SC-I0912 (").count(), 3, "{few}");
        assert!(few.contains("info SC-I0912 (b): This shape sews by the rule area.\n  hint: Set `auto_stitch`.\n"), "{few}");
        // More are counted in one line, where the first was said, and what else was said stays.
        let order = Diagnostic::new(Code::AutoOrder, "The elements are sewn in an order of their own.");
        let many = render_diagnostics(&[digitized, rule("a"), rule("b"), order, rule("c"), rule("d")]);
        assert_eq!(
            many,
            "info SC-I0901: 4 shapes are digitized automatically: all sew as tatami fills.\n\
             info SC-I0912: 4 shapes each say which rule chose their stitches. A report (--report) lists them.\n\
             info SC-I0907: The elements are sewn in an order of their own.\n"
        );
    }

    #[test]
    fn req_cli_006_a_file_that_cannot_be_written_is_said_after_the_design_and_so_are_those_written() {
        let unwritten = |written: &[&str]| Unwritten {
            path: PathBuf::from("design.json"),
            error: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"),
            written: written.iter().map(PathBuf::from).collect(),
        };
        let said = "warning SC-W0307: Two parts.\n";
        let none = Outcome::unwritten(said, &unwritten(&[]));
        assert_eq!(
            (none.stderr.as_str(), none.status),
            ("warning SC-W0307: Two parts.\nstitch: cannot write design.json: denied\nnothing was written\n", Status::Io)
        );
        assert!(Outcome::unwritten(said, &unwritten(&["design.pes"])).stderr.ends_with("design.json: denied\nonly design.pes was written\n"));
        assert!(Outcome::unwritten("", &unwritten(&["design.pes", "design.png"])).stderr.ends_with("\nonly design.pes, design.png were written\n"));
    }

    #[test]
    fn a_report_says_so_only_of_trims_the_machine_does_not_make() {
        use stitchcraft_core::Point;
        use stitchcraft_plan::profiles::REFERENCE;
        use stitchcraft_plan::{PlanBuilder, Provenance, Rgb, Role, Thread};
        let plan = |trimmed: bool| {
            let mut b = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
            b.stitch(Point::new(1.0, 0.0).unwrap(), Provenance::plan(Role::Top));
            if trimmed {
                b.trim(None);
            }
            b.stitch(Point::new(2.0, 0.0).unwrap(), Provenance::plan(Role::Top));
            b.finish()
        };
        let obeying = MachineProfile { trims: TrimSupport::Command, ..*REFERENCE };
        // The PE800 makes no trim (MC-1): a file's trims are said to be left to the person sewing.
        assert!(trims_unmade(&plan(true), REFERENCE).is_some());
        // Nothing to say of a file without trims, or to a machine that makes them.
        assert_eq!((trims_unmade(&plan(false), REFERENCE), trims_unmade(&plan(true), &obeying)), (None, None));
        let mut out = String::new();
        describe_plan(&mut out, &plan(true), Some(&obeying));
        assert!(!out.contains("trims     "), "{out}");
    }
}
