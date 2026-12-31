//! The tools of `stitch mcp`: each command of `stitch`, as an agent is shown it and calls it (`REQ-CLI-053`).
//!
//! A tool's arguments are its command's, by the names the grammar gives them. The server keeps back those that aren't an agent's to give:
//! `--report`, which it asks for itself, and `--vectorcraft-cli`, which names a program to run. `stitch
//! mcp` is no tool, and `stitch bug-report` is none either: it writes beside the design, where an agent may only read, and what it is for
//! is a person's report.

use std::path::{Path, PathBuf};

use clap::builder::ValueParser;
use clap::{Arg, ArgAction, CommandFactory, Parser};
use serde_json::{Map, Value, json};

use super::Reach;
use crate::cli::{Cli, Command};
use crate::files::{self, Scratch};

/// The commands that are no tools.
const NO_TOOLS: [&str; 2] = ["mcp", "bug-report"];
/// The arguments an agent isn't shown.
const KEPT_BACK: [&str; 2] = ["report", "vectorcraft_cli"];
/// The arguments that name a file or folder the command reads. Every other path is one it writes, so that a path nobody
/// thought of here is held to the stricter folders.
const READ: [&str; 10] = ["design", "list", "file", "picture", "font", "path", "before", "after", "first", "added"];

/// Why a call isn't made.
#[derive(Debug)]
pub struct Refused(pub String);

/// A command as a tool.
pub struct Tool {
    /// The tool's name: the command's words joined by `_`.
    pub name: String,
    /// The command's words.
    words: Vec<String>,
    about: String,
    arguments: Vec<Arg>,
    /// Whether the command takes `--report`, and `--vectorcraft-cli`.
    kept_back: Vec<String>,
}

/// A command line ready to run.
pub struct Call {
    /// The command.
    pub command: Command,
    /// The file whose picture goes with the answer.
    pub picture: Option<PathBuf>,
    /// The files it writes for the agent.
    pub written: Vec<PathBuf>,
    /// The folder the report is written to, which goes when the call does.
    scratch: Option<Scratch>,
}

impl Call {
    /// The report the command wrote, if it wrote one.
    pub fn report(&self) -> Option<Vec<u8>> {
        files::read_capped(&report_in(self.scratch.as_ref()?)).ok()
    }
}

fn report_in(scratch: &Scratch) -> PathBuf {
    scratch.path().join("report.json")
}

/// Every tool, in the grammar's order.
pub fn all() -> Vec<Tool> {
    let mut tools = Vec::new();
    gather(&Cli::command(), &[], &mut tools);
    tools
}

/// Adds the commands inside `command`, whose words are `words`, to `tools`.
fn gather(command: &clap::Command, words: &[String], tools: &mut Vec<Tool>) {
    for sub in command.get_subcommands().filter(|sub| !NO_TOOLS.contains(&sub.get_name())) {
        let words: Vec<String> = words.iter().cloned().chain([sub.get_name().to_string()]).collect();
        if sub.has_subcommands() {
            gather(sub, &words, tools);
            continue;
        }
        let (kept_back, arguments): (Vec<&Arg>, Vec<&Arg>) = sub.get_arguments().partition(|arg| KEPT_BACK.contains(&arg.get_id().as_str()));
        tools.push(Tool {
            name: words.join("_").replace('-', "_"),
            words,
            about: sub.get_long_about().or(sub.get_about()).map(ToString::to_string).unwrap_or_default(),
            arguments: arguments.into_iter().cloned().collect(),
            kept_back: kept_back.into_iter().map(|arg| arg.get_id().to_string()).collect(),
        });
    }
}

/// Whether `arg` takes a path.
fn is_path(arg: &Arg) -> bool {
    arg.get_action().takes_values() && arg.get_value_parser().type_id() == ValueParser::path_buf().type_id()
}

/// Whether `arg` may be given several times.
fn repeats(arg: &Arg) -> bool {
    matches!(arg.get_action(), ArgAction::Append)
}

impl Tool {
    /// The tool as `tools/list` gives it.
    pub fn json(&self) -> Value {
        let properties: Map<String, Value> = self.arguments.iter().map(|arg| (arg.get_id().to_string(), schema(arg))).collect();
        let required: Vec<&str> = self.arguments.iter().filter(|arg| arg.is_required_set()).map(|arg| arg.get_id().as_str()).collect();
        let writes = self.arguments.iter().any(|arg| is_path(arg) && !READ.contains(&arg.get_id().as_str()));
        json!({
            "name": self.name,
            "description": self.about,
            "inputSchema": { "type": "object", "properties": properties, "required": required, "additionalProperties": false },
            "annotations": { "readOnlyHint": !writes, "openWorldHint": false },
        })
    }

    /// The command line that `arguments` ask for, each path of it within `reach`.
    pub fn call(&self, arguments: &Value, reach: &Reach) -> Result<Call, Refused> {
        let none = Map::new();
        let given = match arguments {
            Value::Null => &none,
            Value::Object(given) => given,
            _ => return Err(Refused("The arguments are to be a JSON object.".to_string())),
        };
        if let Some(unknown) = given.keys().find(|key| !self.arguments.iter().any(|arg| arg.get_id() == key.as_str())) {
            return Err(Refused(format!("{} has no argument `{}`.", self.name, crate::commands::printable(unknown))));
        }
        let (mut options, mut places) = (vec!["stitch".to_string()], Vec::new());
        options.extend(self.words.iter().cloned());
        let (mut picture, mut written) = (None, Vec::new());
        for arg in &self.arguments {
            let name = arg.get_id().as_str();
            let Some(value) = given.get(name).filter(|value| !value.is_null()) else { continue };
            for value in values(arg, value)? {
                if is_path(arg) {
                    let write = !READ.contains(&name);
                    within(name, Path::new(&value), write, reach)?;
                    written.extend(write.then(|| PathBuf::from(&value)));
                    // A command names the file it reads before the one it writes, whose picture is then the one shown. A page has
                    // none, and the file it plays is shown. A command that writes many files shows the picture of them all.
                    let shown = match name {
                        "output" => !given.contains_key("sizes") && !crate::commands::preview::is_page(Path::new(&value)),
                        "preview" => picture.is_none(),
                        name => name == "file",
                    };
                    if shown {
                        picture = Some(PathBuf::from(&value));
                    }
                }
                match arg.get_long() {
                    // One word, so that a value which starts with a dash is no option of its own.
                    Some(long) if arg.get_action().takes_values() => options.push(format!("--{long}={value}")),
                    Some(long) => options.push(format!("--{long}")),
                    None => places.push(value),
                }
            }
        }
        if let (Some(program), true) = (&reach.vectorcraft_cli, self.keeps_back("vectorcraft_cli")) {
            // Only a picture is traced: `stitch` refuses the option with another design.
            if given.get("design").and_then(Value::as_str).is_some_and(|design| crate::trace::is_picture(Path::new(design))) {
                options.push(format!("--vectorcraft-cli={}", program.display()));
            }
        }
        let scratch = if self.keeps_back("report") {
            let scratch =
                Scratch::beside(&std::env::temp_dir().join("stitch-mcp")).map_err(|error| Refused(format!("No report can be written: {error}")))?;
            options.push(format!("--report={}", report_in(&scratch).display()));
            Some(scratch)
        } else {
            None
        };
        options.push("--".to_string());
        options.extend(places);
        let cli = Cli::try_parse_from(options).map_err(|error| Refused(error.render().to_string()))?;
        Ok(Call { command: cli.command, picture, written, scratch })
    }

    /// Whether the argument `name` names a file or a folder.
    pub fn names_a_file(&self, name: &str) -> bool {
        self.arguments.iter().any(|arg| arg.get_id() == name && is_path(arg))
    }

    fn keeps_back(&self, name: &str) -> bool {
        self.kept_back.iter().any(|kept| kept == name)
    }
}

/// Refuses `path`, given as `name`, unless it lies in a folder the server may read, or `write`.
fn within(name: &str, path: &Path, write: bool, reach: &Reach) -> Result<(), Refused> {
    if reach.holds(path, write) {
        return Ok(());
    }
    let (does, option, folders) = if write { ("write", "--write-root", &reach.write) } else { ("read", "--read-root", &reach.read) };
    let folders: Vec<String> = folders.iter().map(|folder| folder.display().to_string()).collect();
    Err(Refused(format!(
        "`{name}`: this server may {does} no file {}, or its folder doesn't exist. It may {does} in {}, which {option} names.",
        path.display(),
        folders.join(", ")
    )))
}

/// The JSON Schema of what `arg` takes.
fn schema(arg: &Arg) -> Value {
    let one = if !arg.get_action().takes_values() {
        json!({ "type": "boolean" })
    } else {
        let choices: Vec<String> = arg.get_possible_values().iter().map(|value| value.get_name().to_string()).collect();
        if choices.is_empty() {
            json!({ "type": if is_path(arg) { json!("string") } else { json!(["string", "number"]) } })
        } else {
            json!({ "type": "string", "enum": choices })
        }
    };
    let mut schema = if repeats(arg) { json!({ "type": "array", "items": one }) } else { one };
    if let Some(help) = arg.get_long_help().or(arg.get_help()) {
        schema["description"] = json!(help.to_string());
    }
    if let Some(default) = arg.get_default_values().first().filter(|_| arg.get_action().takes_values()) {
        schema["default"] = json!(default.to_string_lossy());
    }
    schema
}

/// The words `value` gives `arg` on a command line: one, one for each entry of a list, or for a switch one when it is on.
fn values(arg: &Arg, value: &Value) -> Result<Vec<String>, Refused> {
    let name = arg.get_id();
    if !arg.get_action().takes_values() {
        return match value {
            Value::Bool(on) => Ok(on.then(String::new).into_iter().collect()),
            _ => Err(Refused(format!("`{name}` is to be true or false."))),
        };
    }
    let word = |value: &Value| match value {
        Value::String(text) => Ok(text.clone()),
        Value::Number(number) => Ok(number.to_string()),
        _ => Err(Refused(format!("`{name}` is to be text or a number."))),
    };
    match value {
        Value::Array(list) if repeats(arg) => list.iter().map(word).collect(),
        one => word(one).map(|word| vec![word]),
    }
}
