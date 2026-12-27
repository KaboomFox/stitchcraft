//! `stitch describe`: what `stitch` can do, as JSON, for a program or an agent that drives it (`REQ-CLI-050`).
//!
//! **Why.** An agent that reads `--help` takes sentences apart, and one that relies on a page read earlier can
//! be a version behind. Here it asks the program it runs. Each part comes from the registry the program itself
//! goes by, and nothing is written for this command alone: the commands and their options from the grammar `clap`
//! parses, the exit statuses from [`Status`], the parameters from the engine's registry, the diagnostics from
//! [`Code`], and the machine profiles from the built-in ones.

use clap::{Arg, ArgAction, CommandFactory};
use serde_json::{Map, Value, json};
use stitchcraft_core::Code;
use stitchcraft_engine::registry::PARAMETERS;
use stitchcraft_plan::MachineProfile;
use stitchcraft_plan::profiles::BUILTIN;

use super::{Outcome, Status};
use crate::cli::{Cli, DescribeArgs, Part};
use crate::param_schema;

/// Runs `stitch describe`: the parts asked for, or else all of them.
pub fn run(args: &DescribeArgs) -> Outcome {
    let parts: &[Part] = if args.parts.is_empty() { Part::ALL } else { &args.parts };
    let grammar = Cli::command();
    let mut described = Map::new();
    described.insert("version".to_string(), json!(grammar.get_version()));
    for part in parts {
        let value = match part {
            Part::Commands => commands(&grammar),
            Part::ExitStatuses => Status::ALL.iter().map(|status| json!({ "status": *status as u8, "meaning": status.meaning() })).collect(),
            Part::Parameters => match param_schema::of(PARAMETERS) {
                Ok(schema) => schema,
                // The registry's audit rules this out, so one that fails is StitchCraft's own bug.
                Err(why) => {
                    return Outcome { stdout: String::new(), stderr: format!("stitch: the parameters can't be described: {why}\n"), status: Status::Bug };
                }
            },
            Part::Diagnostics => Code::ALL
                .iter()
                .map(|code| json!({ "code": code.id(), "severity": code.severity().label(), "title": code.title(), "explanation": code.explanation() }))
                .collect(),
            Part::Profiles => BUILTIN.iter().map(|profile| machine(profile)).collect(),
        };
        described.insert(part.key().to_string(), value);
    }
    Outcome::done(format!("{:#}\n", Value::Object(described)))
}

/// The subcommands of `command`, each with its arguments and its own subcommands.
fn commands(command: &clap::Command) -> Value {
    command
        .get_subcommands()
        .map(|sub| {
            json!({
                "name": sub.get_name(),
                "aliases": sub.get_visible_aliases().collect::<Vec<_>>(),
                "about": sub.get_long_about().or(sub.get_about()).map(ToString::to_string),
                "arguments": sub.get_arguments().map(argument).collect::<Vec<_>>(),
                "commands": commands(sub),
            })
        })
        .collect()
}

/// An argument of a command: a place on the command line, or an option with its `--` name.
fn argument(arg: &Arg) -> Value {
    let takes_value = arg.get_action().takes_values();
    let values: Vec<String> =
        if takes_value { arg.get_possible_values().iter().map(|value| value.get_name().to_string()).collect() } else { Vec::new() };
    json!({
        "name": arg.get_id().as_str(),
        "long": arg.get_long().map(|long| format!("--{long}")),
        "short": arg.get_short().map(|short| format!("-{short}")),
        "value": takes_value.then(|| arg.get_value_names().map(|names| names.iter().map(ToString::to_string).collect::<Vec<_>>().join(" "))).flatten(),
        "values": values,
        "default": arg.get_default_values().iter().map(|value| value.to_string_lossy()).collect::<Vec<_>>(),
        "required": arg.is_required_set(),
        "repeats": matches!(arg.get_action(), ArgAction::Append | ArgAction::Count),
        "help": arg.get_long_help().or(arg.get_help()).map(ToString::to_string),
    })
}

/// The facts of `profile`, in millimetres.
fn machine(profile: &MachineProfile) -> Value {
    let size = |size: stitchcraft_core::Size| json!([size.width.get(), size.height.get()]);
    json!({
        "id": profile.id,
        "name": profile.name,
        "hoop_mm": size(profile.hoop),
        "comfort_mm": profile.comfort.map(size),
        "format": profile.format.name(),
        "stitch_mm": [profile.min_stitch.get(), profile.max_stitch.get()],
        "trims": super::profiles::trims(profile.trims),
        "threads": profile.palette.palette().name,
        "evidence": profile.evidence,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn described(parts: Vec<Part>) -> Value {
        let out = run(&DescribeArgs { parts });
        assert_eq!((out.status, out.stderr.as_str()), (Status::Done, ""));
        serde_json::from_str(&out.stdout).unwrap()
    }

    /// The names in `list` under `key`.
    fn named<'v>(list: &'v Value, key: &str) -> BTreeSet<&'v str> {
        list.as_array().unwrap().iter().map(|one| one[key].as_str().unwrap()).collect()
    }

    #[test]
    fn req_cli_050_every_registry_is_described_whole() {
        let all = described(Vec::new());
        let grammar = Cli::command();
        let ours: BTreeSet<&str> = grammar.get_subcommands().map(clap::Command::get_name).collect();
        assert_eq!(named(&all["commands"], "name"), ours);
        assert_eq!(named(&all["diagnostics"], "code"), Code::ALL.iter().map(|code| code.id()).collect());
        assert_eq!(named(&all["profiles"], "id"), BUILTIN.iter().map(|profile| profile.id).collect());
        let keys: BTreeSet<&str> = PARAMETERS.iter().flat_map(|group| group.specs.iter().map(|spec| spec.key)).collect();
        assert_eq!(all["parameters"]["properties"].as_object().unwrap().keys().map(String::as_str).collect::<BTreeSet<_>>(), keys);
        let statuses: Vec<u64> = all["exit_statuses"].as_array().unwrap().iter().map(|one| one["status"].as_u64().unwrap()).collect();
        assert_eq!(statuses, [0, 1, 2, 3, 4]);
        assert!(all["exit_statuses"].as_array().unwrap().iter().all(|one| !one["meaning"].as_str().unwrap().is_empty()));
    }

    #[test]
    fn req_cli_050_a_command_says_what_each_argument_takes() {
        let all = described(vec![Part::Commands]);
        assert_eq!(all.as_object().unwrap().keys().collect::<Vec<_>>(), ["commands", "version"], "only the part asked for");
        let of = |list: &Value, name: &str| list.as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap();
        let plan = of(&all["commands"], "plan");
        assert_eq!(plan["aliases"], json!(["export"]));
        let (design, output) = (of(&plan["arguments"], "design"), of(&plan["arguments"], "output"));
        assert_eq!((&design["long"], &design["required"]), (&Value::Null, &json!(true)));
        assert_eq!((&output["long"], &output["short"], &output["required"]), (&json!("--output"), &json!("-o"), &json!(true)));
        let format = of(&plan["arguments"], "format");
        assert_eq!((&format["values"], &format["required"]), (&json!(["pes", "dst"]), &json!(false)));
        // An option that takes no value, one that may be given again, and one with a default.
        let auto = of(&plan["arguments"], "auto");
        assert_eq!((&auto["value"], &auto["values"]), (&Value::Null, &json!([])));
        assert_eq!(of(&plan["arguments"], "set")["repeats"], json!(true));
        assert_ne!(of(&of(&all["commands"], "preview")["arguments"], "scale")["default"], json!([]));
        // A command inside a command.
        assert_eq!(named(&of(&all["commands"], "font")["commands"], "name"), BTreeSet::from(["sample"]));
    }

    #[test]
    fn req_cli_050_help_lists_the_exit_statuses_of_the_registry() {
        let help = Cli::command().render_help().to_string();
        for status in Status::ALL {
            assert!(help.contains(&format!("  {}  {}\n", *status as u8, status.meaning())), "{status:?}\n{help}");
        }
    }
}
