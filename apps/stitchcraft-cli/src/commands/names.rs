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
//! letters are set a little smaller each time (`STEP`) until the hoop holds the whole, or the font sews no smaller.
//!
//! **Patches alike.** A circle goes round its own name, so the badges of a team would each have a size of their own. Once all are made, the
//! smaller ones get their border again, as large as the largest (`Work::alike`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use clap::Parser as _;
use serde_json::{Value, json};
use stitchcraft_core::{Code, Diagnostic};
use stitchcraft_formats::Decoded;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{FormatId, MachineProfile, StitchPlan};

use super::many::{All, One, no_folder, of, refusal, told};
use super::report::{self, Report};
use super::{Outcome, Status, asked_profile, distinct, read_machine_file};
use crate::cli::{Cli, NamesArgs};
use crate::files::{self, Scratch};
use crate::join::sewn_box;

/// The most names of one list.
const MOST: usize = 1000;
/// The most characters of a name that its file's name has.
const LONGEST: usize = 60;
/// How much smaller the letters get each time the whole doesn't fit.
const STEP: f64 = 0.95;
/// How many times they get smaller: to a third of their size.
const TRIES: usize = 21;
/// How much smaller than the largest a patch may be, in millimetres: the grid of a machine file, so that none is rounded out of the hoop.
const ALIKE: f64 = 0.1;
/// Names Windows keeps for its devices, whatever their extension: a file can't have one.
const DEVICES: [&str; 4] = ["con", "prn", "aux", "nul"];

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
    if let Some(refused) = refusal(&report, refused) {
        return refused;
    }
    let made = match work.alike(made) {
        Ok(made) => made,
        Err(Failed::Name(why)) => return report.refuse(String::new(), &why),
        Err(Failed::All(outcome)) => return outcome,
    };
    // Without a height asked for, the font's own is that of the names that fitted as they were.
    let usual = args.height.unwrap_or_else(|| made.iter().filter_map(height_of).fold(0.0, f64::max));
    let facts = |one: &One| {
        let mut facts = one.facts(format, profile);
        facts.insert("smaller".to_string(), json!(smaller(one, usual).is_some()));
        facts.insert("height_mm".to_string(), json!(height_of(one)));
        Value::Object(facts)
    };
    report.say("names", made.iter().map(facts).collect());
    let more = |one: &One| smaller(one, usual).map(|height| format!(", its letters smaller to fit: {height:.1} mm")).unwrap_or_default();
    let all =
        All { made: &made, folder: &args.folder, preview: args.preview.as_deref(), profile, fabric: args.cloth.fabric, called: ["name", "names"] };
    all.written(&report, more)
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
    fn made(&self, name: String, path: PathBuf) -> Result<One, Failed> {
        let (mut height, mut smallest, mut tries) = (self.args.height, f64::INFINITY, 0);
        loop {
            tries += 1;
            let letters = self.lettered(&name, &path, height).map_err(|why| self.advised(why))?;
            let set = letters["height_mm"].as_f64();
            match self.whole(&name, &path, &letters, (self.args.patch.as_deref(), false)) {
                Ok((bytes, plan, whole)) => return Ok(One { name, path, bytes, plan, reports: std::iter::once(letters).chain(whole).collect() }),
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

    /// `made`, with each circle or rectangle as large as the largest of them, across and down, and the basting line asked for round each.
    fn alike(&self, made: Vec<One>) -> Result<Vec<One>, Failed> {
        let patch = self.args.patch.as_deref().filter(|patch| crate::patch::asked(patch).is_ok_and(|patch| patch.takes_a_least()));
        let size = |one: &One| sewn_box(&one.plan).map_or([0.0; 2], |sewn| [sewn.width(), sewn.height()]);
        let [across, down] = made.iter().map(size).fold([0.0_f64; 2], |[across, down], [wide, tall]| [across.max(wide), down.max(tall)]);
        let least = [across - ALIKE, down - ALIKE].map(|side| side.max(0.0));
        // Beside a design the border goes round before the whole is turned.
        let is_on_its_side = self.args.design.is_some() && self.args.turn.is_some_and(|turn| turn.degrees().rem_euclid(180.0) == 90.0);
        let [first, second] = if is_on_its_side { [least[1], least[0]] } else { least };
        let one = |one: One| {
            let [wide, tall] = size(&one);
            let larger = patch.filter(|_| wide < least[0] || tall < least[1]).map(|patch| format!("{patch},least={first:.1}x{second:.1}"));
            // A basting line goes round all of it, so it comes when the size of that is known.
            let Some(letters) = one.reports.first().filter(|_| larger.is_some() || self.args.baste) else { return Ok(one) };
            let patch = larger.as_deref().or(self.args.patch.as_deref());
            let (bytes, plan, whole) = self.whole(&one.name, &one.path, letters, (patch, self.args.baste))?;
            let reports = std::iter::once(letters.clone()).chain(whole).collect();
            Ok(One { bytes, plan, reports, ..one })
        };
        made.into_iter().map(one).collect()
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

    /// The letters `set` for `path`, with the design asked for, the border `patch` and a basting line where one goes round it: the machine file, its plan and its report.
    fn whole(
        &self,
        name: &str,
        path: &Path,
        set: &Value,
        (patch, baste): (Option<&str>, bool),
    ) -> Result<(Vec<u8>, StitchPlan, Option<Value>), Failed> {
        let args = self.args;
        let letters = self.at("letters", path);
        let bordered = patch.iter().map(|patch| format!("--patch={patch}"));
        let line = baste.then(|| "--baste".to_string());
        let (file, report) = if let Some(design) = &args.design {
            let mut words = vec!["join".to_string()];
            words.extend(bordered.chain(line));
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
            (file, Some(report))
        } else if patch.is_some() || baste {
            let file = self.at("whole", path);
            let words = std::iter::once("convert".to_string()).chain(bordered).chain(line).chain(self.threads_of(set)).collect();
            let report = self.command(name, words, &file, &[letters.display().to_string()])?;
            (file, Some(report))
        } else {
            (letters, None)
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

/// How tall the capitals of `one` are, in millimetres. A font that says no size has none.
fn height_of(one: &One) -> Option<f64> {
    one.reports.first()?["height_mm"].as_f64()
}

/// How tall the letters of `one` are, when that is less than the `usual`.
fn smaller(one: &One, usual: f64) -> Option<f64> {
    height_of(one).filter(|height| *height < usual - 0.05)
}

#[cfg(test)]
mod tests;
