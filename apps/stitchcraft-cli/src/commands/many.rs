//! What a command that writes many files at once does with them: each name of a list ([`super::names`]), or each size of a design
//! ([`super::sizes`]).
//!
//! **Why one place.** Both run another command for each file and write all or none. They say of all of them what a person can read, keep
//! the rest for the report, and draw them in one picture.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use stitchcraft_core::{Budget, Code, Diagnostic, Severity};
use stitchcraft_plan::{FormatId, MachineProfile, Rgb, StitchPlan};
use stitchcraft_render::{Image, Settings, Style};

use super::report::{self, Report};
use super::{Outcome, Status, render_diagnostics};
use crate::join::beside_each_other;
use crate::rethread;

/// The scale of the picture of all of them, in pixels a millimetre.
const SCALE: f32 = 4.0;

/// One of the files, as it was made.
pub struct One {
    /// What it is of many: a name, or a size.
    pub name: String,
    /// Where it goes.
    pub path: PathBuf,
    /// The machine file.
    pub bytes: Vec<u8>,
    /// What the file sews.
    pub plan: StitchPlan,
    /// The report of each command that it took, in their order.
    pub reports: Vec<Value>,
}

/// That the folder `at` can't be made.
pub fn no_folder(at: &Path, error: &std::io::Error) -> Outcome {
    Outcome { stdout: String::new(), stderr: format!("stitch: cannot make a folder at {}: {error}\n", at.display()), status: Status::Io }
}

/// What `report` says, each thing with its code and its message.
pub fn told(report: &Value) -> impl Iterator<Item = (Code, &str)> {
    let said = report["diagnostics"].as_array().map(Vec::as_slice).unwrap_or_default();
    said.iter().filter_map(|said| Some((*Code::ALL.iter().find(|code| said["code"] == code.id())?, said["message"].as_str()?)))
}

/// `message`, said of `name`.
pub fn of(name: &str, code: Code, message: &str) -> Diagnostic {
    Diagnostic::new(code, format!("“{name}”: {message}"))
}

/// The end of a command of which some files can't be made, for the reasons `why`: nothing is written. None when `why` has no error.
pub fn refusal(report: &Report<'_>, mut why: Vec<Diagnostic>) -> Option<Outcome> {
    // What is only a warning is of no use when nothing is written.
    why.retain(|d| d.severity() == Severity::Error);
    (!why.is_empty()).then(|| report.refuse(String::new(), &why))
}

/// The warnings of all of `made`, each code once: what it says of the first, and which others have it too. The letters of one font have
/// the same faults in every name, so a list of 30 names would say each of them 30 times. The report keeps all of it, one by one.
fn folded(made: &[One]) -> Vec<Diagnostic> {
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

impl One {
    /// What was said of it.
    fn said(&self) -> impl Iterator<Item = (Code, &str)> {
        self.reports.iter().flat_map(told)
    }

    /// What is reported of it, a file in `format` for `machine`.
    pub fn facts(&self, format: FormatId, machine: &MachineProfile) -> Map<String, Value> {
        let said = |(code, message): (Code, &str)| json!({ "code": code.id(), "severity": code.severity().label(), "message": message });
        let mut facts = report::counts(&self.plan, Some(machine));
        facts.insert("text".to_string(), json!(self.name));
        facts.insert("file".to_string(), report::file(&self.path, format.name(), &self.bytes));
        facts.insert("threads".to_string(), self.threads().into());
        facts.insert("diagnostics".to_string(), self.said().map(said).collect());
        facts
    }

    /// The threads it is sewn in, as its last command reported them.
    fn threads(&self) -> &[Value] {
        self.reports.last().and_then(|report| report["threads"].as_array()).map(Vec::as_slice).unwrap_or_default()
    }

    /// Its plan in those threads, to be drawn: its file has a machine's own or none.
    fn in_its_threads(&self, profile: &MachineProfile) -> StitchPlan {
        let asked = (1..).zip(self.threads()).filter_map(|(place, thread)| rethread::asked(&format!("{place}={}", thread["color"].as_str()?)).ok());
        let changes = rethread::on(&asked.collect::<Vec<_>>(), profile.palette.palette()).unwrap_or_default();
        rethread::changed(self.plan.clone(), &changes).0
    }

    /// It in a line.
    fn line(&self) -> String {
        let size = self.plan.bounds().map_or_else(String::new, |b| format!("{:.1} × {:.1} mm, ", b.width(), b.height()));
        format!("{} ({size}{}", self.path.file_name().unwrap_or_default().to_string_lossy(), super::counts(&self.plan))
    }
}

/// All the files, to be written.
pub struct All<'a> {
    /// The files.
    pub made: &'a [One],
    /// The folder they go in, which is made when there is none.
    pub folder: &'a Path,
    /// Where one picture of all of them goes.
    pub preview: Option<&'a Path>,
    /// The machine that sews them.
    pub profile: &'a MachineProfile,
    /// The colour of the cloth in the picture. None for the picture's own.
    pub fabric: Option<Rgb>,
    /// What one of them is called, and several.
    pub called: [&'a str; 2],
}

impl All<'_> {
    /// Writes them, the picture and the `report`, all or none, and sums them up, each in a line that ends with what `more` says of it.
    pub fn written(&self, report: &Report<'_>, more: impl Fn(&One) -> String) -> Outcome {
        let mut said = folded(self.made);
        let image = match self.preview.map(|path| (path, self.drawn())) {
            Some((path, Ok(image))) => Some((path, image)),
            Some((_, Err(undrawn))) => {
                said.push(undrawn);
                None
            }
            None => None,
        };
        if !self.folder.is_dir()
            && let Err(error) = std::fs::create_dir(self.folder)
        {
            return no_folder(self.folder, &error);
        }
        let mut files: Vec<(&Path, &[u8])> = self.made.iter().map(|one| (one.path.as_path(), one.bytes.as_slice())).collect();
        files.extend(image.as_ref().map(|(path, image)| (*path, image.png.as_slice())));
        let stderr = render_diagnostics(&said);
        if let Err(unwritten) = report.write(&files, &said, &stderr) {
            return unwritten;
        }
        let [one, several] = self.called;
        let mut stdout = String::new();
        let _ = writeln!(stdout, "{} {} in {}", self.made.len(), if self.made.len() == 1 { one } else { several }, self.folder.display());
        let _ = writeln!(stdout, "  profile   {} ({})", self.profile.id(), self.profile.name());
        for one in self.made {
            let _ = writeln!(stdout, "  {}{})", one.line(), more(one));
        }
        if let Some((path, image)) = &image {
            let _ = writeln!(stdout, "  preview   {} ({} × {} pixels)", path.display(), image.width, image.height);
        }
        Outcome { stdout, stderr, status: Status::Done }
    }

    /// The picture of all of them beside each other, as the machine sews them.
    fn drawn(&self) -> Result<Image, Diagnostic> {
        let all = beside_each_other(self.made.iter().map(|one| one.in_its_threads(self.profile)).collect());
        let settings = Settings::new(Style::Realistic, SCALE)
            .ok_or_else(|| Diagnostic::new(Code::InternalCheckFailed, "The picture's settings are out of range."))?;
        let settings = self.fabric.map_or(settings, |fabric| settings.on(fabric));
        stitchcraft_render::preview(&all, self.profile.trims, settings, &mut Budget::DEFAULT.meter()).map_err(|error| error.diagnostic())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_cli_079_what_is_said_twice_of_one_file_names_it_once() {
        let said = json!({ "diagnostics": [
            { "code": "SC-W1107", "severity": "warning", "message": "The font has no x." },
            { "code": "SC-W1107", "severity": "warning", "message": "The font has no y." },
        ] });
        let one = |name: &str| One {
            name: name.to_string(),
            path: PathBuf::new(),
            bytes: Vec::new(),
            plan: StitchPlan { blocks: Vec::new(), elements: Vec::new() },
            reports: vec![said.clone()],
        };
        let told = |made: &[One]| folded(made).into_iter().map(|d| d.message).collect::<Vec<_>>();
        assert_eq!(told(&[one("xy")]), ["“xy”: The font has no x."]);
        assert_eq!(told(&[one("xy"), one("yx")]), ["“xy”: The font has no x. It is said of yx too."]);
    }
}
