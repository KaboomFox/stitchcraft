//! `stitch names NAME... --font FONT --folder DIR`: one machine file for each name of a list, such as the shirts of a team (roadmap
//! step M17.12, `REQ-CLI-079`, `REQ-CLI-080`).
//!
//! **Why through the other commands.** A name is set as `stitch lettering` sets it, goes with a design as `stitch join` joins the 2, and
//! gets a border as `stitch convert --patch` gives one. So each of those runs here for each name, on a command line that `clap` reads as it reads
//! a person's, and a file of the list is the file a person would have made by hand. Nothing here plans a stitch.
//!
//! **All or none.** The shirts of a team are sewn alike. When one name doesn't fit, whoever sews them picks another size for all, or lets
//! that name be smaller with `--fit`. So nothing is written until every name fits, and every name that doesn't is told at once.
//!
//! **Smaller until it fits.** `stitch lettering --fit` knows the hoop and not what else is to go in it. With a design or a border the
//! letters are set a little smaller each time ([`STEP`]) until the hoop holds the whole, or the font sews no smaller.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use clap::Parser as _;
use serde_json::{Value, json};
use stitchcraft_core::{Code, Diagnostic, Severity};
use stitchcraft_formats::Decoded;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{FormatId, MachineProfile, StitchPlan};
use stitchcraft_render::{Settings, Style};

use super::report::{self, Report};
use super::{Outcome, Status, asked_profile, distinct, read_machine_file, render_diagnostics};
use crate::cli::{Cli, NamesArgs};
use crate::files::{self, Scratch};
use crate::join::{beside_each_other, sewn_box};
use crate::rethread;

/// The most names of one list.
const MOST: usize = 1000;
/// The most characters of a name that its file's name has.
const LONGEST: usize = 60;
/// How much smaller the letters get each time the whole doesn't fit.
const STEP: f64 = 0.95;
/// How many times they get smaller: to a third of their size.
const TRIES: usize = 21;
/// The scale of the picture of all the names, in pixels a millimetre.
const SCALE: f32 = 4.0;
/// Names Windows keeps for its devices, whatever their extension: a file can't have one.
const DEVICES: [&str; 4] = ["con", "prn", "aux", "nul"];

/// A name as it was made.
struct Made {
    name: String,
    /// Its machine file.
    path: PathBuf,
    bytes: Vec<u8>,
    plan: StitchPlan,
    /// What was reported of its letters, and of the whole.
    letters: Value,
    whole: Value,
}

/// Why a name wasn't made.
enum Failed {
    /// Something is wrong with this name alone, which the next may not have.
    Name(Vec<Diagnostic>),
    /// Something is wrong with what was asked for every name.
    All(Outcome),
}

/// Runs `stitch names`.
pub fn run(args: &NamesArgs) -> Outcome {
    let profile = match asked_profile(args.profile.as_deref()) {
        Ok(asked) => asked.unwrap_or(REFERENCE),
        Err(outcome) => return outcome,
    };
    let names = match listed(args) {
        Ok(names) => names,
        Err(outcome) => return outcome,
    };
    let format = args.format.map_or(profile.format, FormatId::from);
    let files = file_names(&names);
    let paths: Vec<PathBuf> = files.iter().map(|file| args.folder.join(format!("{file}.{}", format.extension()))).collect();
    let mut report = Report::new(args.report.report.as_deref());
    let reads: Vec<&Path> = args.design.iter().chain(&args.list).map(PathBuf::as_path).collect();
    let writes: Vec<&Path> = paths.iter().map(PathBuf::as_path).chain(args.preview.as_deref()).collect();
    if let Err(outcome) = distinct(&reads, &report.among(&writes)) {
        return outcome;
    }
    report.say("font", json!(report::text(&args.font)));
    report.say("profile", json!(profile.id));
    let scratch = match Scratch::beside(&std::env::temp_dir().join("stitch-names")) {
        Ok(scratch) => scratch,
        Err(error) => return no_folder(&std::env::temp_dir(), &error),
    };

    let design_threads = match args.design.as_deref().map(|design| report.reads(design)).transpose() {
        Ok(design) => design.map_or(0, |(_, design)| design.plan.color_entries().len()),
        Err(outcome) => return outcome,
    };
    let work = Work { args, profile, format, design_threads, scratch: scratch.path() };
    let (mut made, mut refused) = (Vec::with_capacity(names.len()), Vec::new());
    for (name, path) in names.into_iter().zip(paths) {
        match work.made(name, path) {
            Ok(one) => made.push(one),
            Err(Failed::Name(why)) => refused.extend(why),
            Err(Failed::All(outcome)) => return outcome,
        }
    }
    // What is only a warning is of no use when nothing is written.
    refused.retain(|d| d.severity() == Severity::Error);
    if !refused.is_empty() {
        return report.refuse(String::new(), &refused);
    }

    let mut said = folded(&made);
    let picture = args.preview.as_ref().map(|path| (path, all_of(&made, profile)));
    let image = match picture {
        Some((path, Ok(image))) => Some((path, image)),
        Some((_, Err(undrawn))) => {
            said.push(undrawn);
            None
        }
        None => None,
    };
    if !args.folder.is_dir()
        && let Err(error) = std::fs::create_dir(&args.folder)
    {
        return no_folder(&args.folder, &error);
    }
    // Without a height asked for, the font's own is that of the names that fitted as they were.
    let usual = args.height.unwrap_or_else(|| made.iter().filter_map(|one| height_of(&one.letters)).fold(0.0, f64::max));
    report.say("names", made.iter().map(|one| one.facts(format, usual)).collect());
    let mut written: Vec<(&Path, &[u8])> = made.iter().map(|one| (one.path.as_path(), one.bytes.as_slice())).collect();
    written.extend(image.as_ref().map(|(path, image)| (path.as_path(), image.png.as_slice())));
    let stderr = render_diagnostics(&said);
    if let Err(unwritten) = report.write(&written, &said, &stderr) {
        return unwritten;
    }
    let mut stdout = String::new();
    let _ = writeln!(stdout, "{} {} in {}", made.len(), if made.len() == 1 { "name" } else { "names" }, args.folder.display());
    let _ = writeln!(stdout, "  profile   {} ({})", profile.id, profile.name);
    for one in &made {
        let _ = writeln!(stdout, "  {}", one.line(usual));
    }
    if let Some((path, image)) = &image {
        let _ = writeln!(stdout, "  preview   {} ({} × {} pixels)", path.display(), image.width, image.height);
    }
    Outcome { stdout, stderr, status: Status::Done }
}

/// That the folder `at` can't be made.
fn no_folder(at: &Path, error: &std::io::Error) -> Outcome {
    Outcome { stdout: String::new(), stderr: format!("stitch: cannot make a folder at {}: {error}\n", at.display()), status: Status::Io }
}

/// The names of `args`, those given and then those of its list, each once.
fn listed(args: &NamesArgs) -> Result<Vec<String>, Outcome> {
    let list = match &args.list {
        Some(path) => {
            let bytes = files::read_capped(path).map_err(|error| Outcome::unread(path, &error))?;
            String::from_utf8(bytes)
                .map_err(|_| Outcome::usage(format!("{} isn't a text file in UTF-8, with a name on each line", path.display())))?
        }
        None => String::new(),
    };
    let mut seen = BTreeSet::new();
    let each = args.names.iter().map(String::as_str).chain(list.trim_start_matches('\u{feff}').lines());
    let names: Vec<String> = each.map(str::trim).filter(|name| !name.is_empty() && seen.insert(*name)).map(ToString::to_string).collect();
    match names.len() {
        0 => Err(Outcome::usage("give a name, or a file with a name on each line as --list")),
        1..=MOST => Ok(names),
        many => Err(Outcome::usage(format!("{many} names are too many for one list: give at most {MOST}"))),
    }
}

/// A name for the file of each of `names`, without its extension: what every system allows of it, and a number after it where 2 would
/// have one name, on a system that takes capitals for small letters too.
fn file_names(names: &[String]) -> Vec<String> {
    let mut taken = BTreeSet::new();
    let mut free = |name: String| {
        let numbered = (2..).map(|number| format!("{name} {number}"));
        std::iter::once(name.clone()).chain(numbered).find(|name| taken.insert(name.to_lowercase())).unwrap_or(name)
    };
    names.iter().map(|name| free(file_name(name))).collect()
}

/// `name` as a file may be called.
fn file_name(name: &str) -> String {
    // `\n` ends a line of the text, as `stitch lettering` reads it.
    let text = name.replace("\\n", " ");
    let text: String = text.chars().map(|letter| if letter.is_control() || r#"\/:*?"<>|"#.contains(letter) { ' ' } else { letter }).collect();
    let text: String = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(LONGEST).collect();
    let text = text.trim_matches([' ', '.']);
    let is_device = DEVICES.iter().any(|device| text.split('.').next().is_some_and(|first| first.eq_ignore_ascii_case(device)));
    match text {
        "" => "Name".to_string(),
        text if is_device => format!("{text}_"),
        text => text.to_string(),
    }
}

/// What `report` says, each thing with its code and its message.
fn told(report: &Value) -> impl Iterator<Item = (Code, &str)> {
    let said = report["diagnostics"].as_array().map(Vec::as_slice).unwrap_or_default();
    said.iter().filter_map(|said| Some((*Code::ALL.iter().find(|code| said["code"] == code.id())?, said["message"].as_str()?)))
}

/// `message`, said of `name`.
fn of(name: &str, code: Code, message: &str) -> Diagnostic {
    Diagnostic::new(code, format!("“{name}”: {message}"))
}

/// The warnings of all of `made`, each code once: what it says of the first name, and which others have it too. The letters of one font have
/// the same faults in every name, so a list of 30 names would say each of them 30 times. The report keeps all of it, name by name.
fn folded(made: &[Made]) -> Vec<Diagnostic> {
    let mut each: Vec<(Code, Vec<(&str, &str)>)> = Vec::new();
    for one in made {
        for (code, message) in one.said().filter(|(code, _)| code.severity() != Severity::Info) {
            let place = each.iter().position(|(there, _)| *there == code);
            match place.and_then(|place| each.get_mut(place)) {
                Some((_, names)) if names.iter().any(|(name, _)| *name == one.name) => {}
                Some((_, names)) => names.push((&one.name, message)),
                None => each.push((code, vec![(&one.name, message)])),
            }
        }
    }
    let fold = |(code, names): (Code, Vec<(&str, &str)>)| {
        let (name, message) = names.first()?;
        let others: Vec<&str> = names.iter().skip(1).map(|(name, _)| *name).collect();
        let others = if others.is_empty() { String::new() } else { format!(" It is said of {} too.", others.join(", ")) };
        Some(of(name, code, &format!("{message}{others}")))
    };
    each.into_iter().filter_map(fold).collect()
}

/// All that the names are made with.
struct Work<'a> {
    args: &'a NamesArgs,
    profile: &'static MachineProfile,
    format: FormatId,
    /// How many threads the list of the design has.
    design_threads: usize,
    scratch: &'a Path,
}

impl Work<'_> {
    /// `name` made, for the file `path`.
    fn made(&self, name: String, path: PathBuf) -> Result<Made, Failed> {
        let (mut height, mut smallest, mut tries) = (self.args.height, f64::INFINITY, 0);
        loop {
            tries += 1;
            let letters = self.lettered(&name, &path, height).map_err(|why| self.advised(why))?;
            let set = height_of(&letters);
            match self.whole(&name, &path, &letters) {
                Ok((bytes, plan, whole)) => return Ok(Made { name, path, bytes, plan, letters, whole }),
                Err(Failed::Name(why)) => {
                    let too_large = why.iter().any(|d| d.code == Code::OutsideHoop);
                    match set.filter(|set| self.args.fit && too_large && tries < TRIES && *set < smallest) {
                        Some(set) => (smallest, height) = (set, Some(set * STEP)),
                        None => return Err(self.advised(Failed::Name(why))),
                    }
                }
                Err(all) => return Err(all),
            }
        }
    }

    /// `failed`, with what is left to do for a name that `--fit` made as small as it sews and the hoop still doesn't hold.
    fn advised(&self, failed: Failed) -> Failed {
        let advise = |d: Diagnostic| {
            let hint = "Its letters are as small as they sew well: put it on 2 lines with \\n, or take another font.";
            if self.args.fit && d.code == Code::OutsideHoop { Diagnostic::new(d.code, format!("{} {hint}", d.message)) } else { d }
        };
        match failed {
            Failed::Name(why) => Failed::Name(why.into_iter().map(advise).collect()),
            all => all,
        }
    }

    /// The file of the letters alone, or of the whole, for `path`: the same name in a folder of its own, since a design is called what its
    /// file is.
    fn at(&self, part: &str, path: &Path) -> PathBuf {
        self.scratch.join(part).join(path.file_name().unwrap_or_default())
    }

    /// Sets `name` alone, in letters `height` tall, and gives its report.
    fn lettered(&self, name: &str, path: &Path, height: Option<f64>) -> Result<Value, Failed> {
        let args = self.args;
        let mut words = vec!["lettering".to_string(), format!("--font={}", args.font.display())];
        words.extend(height.map(|height| format!("--height={height}")));
        words.extend(args.fit.then(|| "--fit".to_string()));
        words.extend(args.turn.map(|turn| format!("--turn={}", turn.degrees())));
        words.extend(args.thread.iter().map(|thread| format!("--thread={thread}")));
        self.command(name, words, &self.at("letters", path), &[name.to_string()])
    }

    /// The threads of the letters `set`, for the command that adds to them. A file names a machine's own threads or none, so
    /// a thread that was asked for would come out as the one nearest to it, or as any.
    fn threads_of(&self, set: &Value) -> Vec<String> {
        if self.args.thread.is_empty() && self.format.stores_colors() {
            return Vec::new();
        }
        let known = self.profile.palette.palette();
        let one = |(place, thread): (usize, &Value)| {
            let named = thread["name"].as_str().filter(|name| known.entries.iter().any(|entry| entry.name == *name));
            Some(format!("--thread={place}={}", named.or(thread["color"].as_str())?))
        };
        let threads = set["threads"].as_array().map(Vec::as_slice).unwrap_or_default();
        (self.design_threads + 1..).zip(threads).filter_map(one).collect()
    }

    /// The letters `set` for `path`, with the design and the border asked for: the machine file, its plan and its report.
    fn whole(&self, name: &str, path: &Path, set: &Value) -> Result<(Vec<u8>, StitchPlan, Value), Failed> {
        let args = self.args;
        let letters = self.at("letters", path);
        let patch = args.patch.iter().map(|patch| format!("--patch={patch}"));
        let (file, report) = if let Some(design) = &args.design {
            let mut words = vec!["join".to_string()];
            words.extend(patch);
            // The letters' first: a colour of the design's that is changed isn't to be one of theirs.
            words.extend(self.threads_of(set));
            words.extend(args.design_thread.iter().map(|thread| format!("--thread={thread}")));
            match args.at {
                Some([x, y]) => words.push(format!("--at={x},{y}")),
                None => words.extend([format!("--place={}", args.place.word()), format!("--gap={}", args.gap)]),
            }
            // The letters were turned to be fitted into the hoop as the whole lies in it. They go beside the design as it is.
            if let Some(turn) = args.turn {
                words.extend([format!("--turn-added={}", back(turn.degrees())), format!("--turn={}", turn.degrees())]);
            }
            let file = self.at("whole", path);
            let report = self.command(name, words, &file, &[design.display().to_string(), letters.display().to_string()])?;
            (file, report)
        } else if args.patch.is_some() {
            let file = self.at("whole", path);
            let words = std::iter::once("convert".to_string()).chain(patch).chain(self.threads_of(set)).collect();
            let report = self.command(name, words, &file, &[letters.display().to_string()])?;
            (file, report)
        } else {
            (letters, Value::Null)
        };
        let (bytes, Decoded { plan, .. }) = match read_machine_file(&file) {
            Ok(Ok(read)) => read,
            Ok(Err(unread)) => return Err(Failed::Name(vec![unread])),
            Err(outcome) => return Err(Failed::All(outcome)),
        };
        // `stitch convert` leaves a finished design to whoever sews it, and says nothing of a hoop.
        let unfit = sewn_box(&plan).and_then(|sewn| self.profile.check_fit(sewn)).filter(|unfit| unfit.code == Code::OutsideHoop);
        match unfit {
            Some(unfit) => Err(Failed::Name(vec![of(name, unfit.code, &unfit.message)])),
            None => Ok((bytes, plan, report)),
        }
    }

    /// Runs the command `words` for `name` on `places`, writing `output`, and gives its report.
    fn command(&self, name: &str, words: Vec<String>, output: &Path, places: &[String]) -> Result<Value, Failed> {
        if let Some(folder) = output.parent().filter(|folder| !folder.is_dir()) {
            std::fs::create_dir(folder).map_err(|error| Failed::All(no_folder(folder, &error)))?;
        }
        let kept = self.scratch.join("report.json");
        let mut line = vec!["stitch".to_string()];
        line.extend(words);
        line.push(format!("--output={}", output.display()));
        line.push(format!("--profile={}", self.profile.id));
        line.push(format!("--report={}", kept.display()));
        line.push("--".to_string());
        line.extend(places.iter().cloned());
        let cli = Cli::try_parse_from(line).map_err(|error| Failed::All(Outcome::usage(error.render().to_string().trim_end())))?;
        let outcome = super::run(&cli.command);
        if !matches!(outcome.status, Status::Done | Status::DesignErrors) {
            return Err(Failed::All(outcome));
        }
        let report = files::read_capped(&kept).map_err(|error| Failed::All(Outcome::unread(&kept, &error)))?;
        let report: Value = serde_json::from_slice(&report).unwrap_or_default();
        if outcome.status == Status::Done {
            Ok(report)
        } else {
            Err(Failed::Name(told(&report).map(|(code, message)| of(name, code, message)).collect()))
        }
    }
}

/// The turn that undoes a turn of `degrees`.
fn back(degrees: f64) -> f64 {
    // A half turn undoes itself, and is taken in one direction only.
    if degrees.rem_euclid(180.0) == 0.0 { degrees } else { (360.0 - degrees).rem_euclid(360.0) }
}

/// How tall the capitals of `letters`, a report of `stitch lettering`, are in millimetres. A font that says no size has none.
fn height_of(letters: &Value) -> Option<f64> {
    letters["height_mm"].as_f64()
}

impl Made {
    /// How tall its letters are, when that is less than the `usual`.
    fn smaller(&self, usual: f64) -> Option<f64> {
        height_of(&self.letters).filter(|height| *height < usual - 0.05)
    }

    /// What was said of its letters and of the whole.
    fn said(&self) -> impl Iterator<Item = (Code, &str)> {
        [&self.letters, &self.whole].into_iter().flat_map(told)
    }

    /// What is reported of it.
    fn facts(&self, format: FormatId, usual: f64) -> Value {
        let mut facts = report::counts(&self.plan);
        facts.insert("text".to_string(), json!(self.name));
        facts.insert("file".to_string(), report::file(&self.path, format.name(), &self.bytes));
        facts.insert("smaller".to_string(), json!(self.smaller(usual).is_some()));
        facts.insert("height_mm".to_string(), json!(height_of(&self.letters)));
        facts.insert("threads".to_string(), self.threads().clone());
        facts.insert(
            "diagnostics".to_string(),
            self.said().map(|(code, message)| json!({ "code": code.id(), "severity": code.severity().label(), "message": message })).collect(),
        );
        Value::Object(facts)
    }

    /// The threads it is sewn in, as its last command reported them.
    fn threads(&self) -> &Value {
        if self.whole.is_null() { &self.letters["threads"] } else { &self.whole["threads"] }
    }

    /// Its plan in those threads, to be drawn: its file has a machine's own or none.
    fn in_its_threads(&self, profile: &MachineProfile) -> StitchPlan {
        let threads = self.threads().as_array().map(Vec::as_slice).unwrap_or_default();
        let asked = (1..).zip(threads).filter_map(|(place, thread)| rethread::asked(&format!("{place}={}", thread["color"].as_str()?)).ok());
        let changes = rethread::on(&asked.collect::<Vec<_>>(), profile.palette.palette()).unwrap_or_default();
        rethread::changed(self.plan.clone(), &changes).0
    }

    /// It in a line.
    fn line(&self, usual: f64) -> String {
        let size = self.plan.bounds().map_or_else(String::new, |b| format!("{:.1} × {:.1} mm, ", b.width(), b.height()));
        let smaller = self.smaller(usual).map(|height| format!(", its letters smaller to fit: {height:.1} mm")).unwrap_or_default();
        let file = self.path.file_name().unwrap_or_default().to_string_lossy();
        format!("{file} ({size}{}{smaller})", super::counts(&self.plan))
    }
}

/// The picture of all of `made`, beside each other, as a machine that cuts as `profile` says sews them.
fn all_of(made: &[Made], profile: &MachineProfile) -> Result<stitchcraft_render::Image, Diagnostic> {
    let all = beside_each_other(made.iter().map(|one| one.in_its_threads(profile)).collect());
    let settings = Settings::new(Style::Realistic, SCALE)
        .ok_or_else(|| Diagnostic::new(Code::InternalCheckFailed, "The picture's settings are out of range."))?;
    stitchcraft_render::preview(&all, profile.trims, settings, &mut stitchcraft_core::Budget::DEFAULT.meter()).map_err(|error| error.diagnostic())
}

#[cfg(test)]
mod tests;
