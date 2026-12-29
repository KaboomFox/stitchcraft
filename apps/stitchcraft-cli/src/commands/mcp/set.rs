//! The tool `set_open_stitches`: gives objects of the design open in VectorCraft their stitches, and answers whether the design sews
//! better or worse for it (`REQ-CLI-067`).
//!
//! **Why one tool.** VectorCraft's own `effect.apply` and `effect.setParams` do the change. An agent had to know which of them an
//! object needs, that a second `effect.apply` adds a second effect which sews over the first, and what the design was before to
//! say whether the change helped. This tool knows all 3.
//!
//! **One undo step.** VectorCraft makes one step of one command, however many objects it is given. So a call is one command: the
//! objects either all have the effect already, and its settings change, or none has a StitchCraft effect, and they get it. A
//! call for some of each is refused with their names, since the person's undo would take back half of it.

use serde_json::{Map, Value, json};
use stitchcraft_vectorcraft::PLUGIN_NAMESPACE;

use super::tools::{Refused, Tool};
use super::vectorcraft::{Failed, VectorCraft};

/// The tool's name.
pub const NAME: &str = "set_open_stitches";
/// The effects it gives, as their ids end.
const EFFECTS: [&str; 4] = ["auto", "fill", "satin", "stroke"];
/// What a call may name.
const TAKES: [&str; 3] = ["objects", "effect", "settings"];

/// The tools a call goes through.
pub struct Through<'t> {
    /// `stitch objects`, which finds the objects.
    pub objects: &'t Tool,
    /// `stitch compare`, which judges the change.
    pub compare: &'t Tool,
}

/// The tool as `tools/list` gives it.
pub fn json() -> Value {
    json!({
        "name": NAME,
        "description": "Set the stitches of objects of the design open in VectorCraft, and see whether it sews better or worse for it. The answer \
            compares the design before and after: each measure as better, worse or same, the problems that are new or gone, and a picture \
            of both, before on the left. All objects of a call change in one undo step: run_command edit.undo takes the call back.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "objects": {
                    "type": "array", "items": { "type": "string" }, "minItems": 1,
                    "description": "The objects, by name or by element, such as vc:63, as see_open_objects lists them.",
                },
                "effect": {
                    "type": "string", "enum": EFFECTS,
                    "description": "What sews them: auto lets StitchCraft choose by their width, fill sews areas in rows, satin a column, and stroke lines.",
                },
                "settings": {
                    "type": "object",
                    "description": "The settings to change, by their keys, such as {\"row_spacing_mm\": 0.3}. describe with the part parameters lists them. \
                        Those not named stay as they are, or start at their defaults.",
                },
            },
            "required": ["objects", "effect"],
            "additionalProperties": false,
        },
        "annotations": { "readOnlyHint": false, "destructiveHint": false, "openWorldHint": false },
    })
}

/// Does what `arguments` ask in the design open in `vectorcraft`.
pub fn set(vectorcraft: &mut VectorCraft, through: &Through<'_>, arguments: &Value) -> Result<Value, Refused> {
    let refused = |why: String| Refused(why);
    let given = arguments.as_object().ok_or_else(|| refused("The arguments are to be a JSON object.".to_string()))?;
    if let Some(unknown) = given.keys().find(|key| !TAKES.contains(&key.as_str())) {
        return Err(refused(format!("{NAME} has no argument `{}`.", crate::commands::printable(unknown))));
    }
    let names: Vec<&str> = given.get("objects").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    if names.is_empty() {
        return Err(refused("`objects` is to be a list of names or elements.".to_string()));
    }
    let effect = given.get("effect").and_then(Value::as_str).filter(|effect| EFFECTS.contains(effect));
    let effect = effect.ok_or_else(|| refused(format!("`effect` is to be one of {}.", EFFECTS.join(", "))))?;
    let settings = match given.get("settings") {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(settings)) => settings.clone(),
        Some(_) => return Err(refused("`settings` is to be an object of keys and values.".to_string())),
    };
    let before = vectorcraft.copy().map_err(Refused)?;
    let found = super::vectorcraft::through(
        through.objects,
        &[("design", &before)],
        "open.png",
        &json!({ "object": names }).as_object().cloned().unwrap_or_default(),
    )?;
    let Some(objects) = found["structuredContent"]["objects"].as_array() else { return Ok(found) };
    let ids: Vec<u64> = objects.iter().filter_map(|object| object["element"].as_str()?.strip_prefix("vc:")?.parse().ok()).collect();
    if ids.is_empty() || ids.len() != objects.len() {
        return Err(refused("The base layer has no object of its own in VectorCraft: set the objects it lies under.".to_string()));
    }
    let command = changed(vectorcraft, &format!("plugin.{PLUGIN_NAMESPACE}.{effect}"), &ids, objects, &settings)?;
    vectorcraft.run(command.0, &command.1).map_err(Refused)?;
    let after = vectorcraft.copy().map_err(Refused)?;
    super::vectorcraft::through(through.compare, &[("before", &before), ("after", &after)], "open.png", &Map::new())
}

/// The one command that gives the objects `ids` the effect `effect` with `settings`.
fn changed(
    vectorcraft: &mut VectorCraft,
    effect: &str,
    ids: &[u64],
    objects: &[Value],
    settings: &Map<String, Value>,
) -> Result<(&'static str, Value), Refused> {
    let listed = vectorcraft.run("effect.list", &json!({ "ids": ids })).map_err(Refused)?;
    let ours = format!("plugin.{PLUGIN_NAMESPACE}.");
    let on = |id: u64| listed["applied"].as_array().into_iter().flatten().find(|applied| applied["id"] == id);
    // Where the effect is among each object's own, or nothing for one without a StitchCraft effect.
    let mut places = Vec::new();
    for (id, object) in ids.iter().zip(objects) {
        let called = object["name"].as_str().or(object["element"].as_str()).unwrap_or_default().to_string();
        let effects: Vec<&str> =
            on(*id).and_then(|applied| applied["effects"].as_array()).into_iter().flatten().filter_map(|effect| effect["id"].as_str()).collect();
        let on_a_paint = on(*id).is_some_and(|applied| applied["items"].to_string().contains(&format!("\"{ours}")));
        if let Some(other) = effects.iter().find(|has| has.starts_with(&ours) && **has != effect) {
            return Err(Refused(format!(
                "{called:?} sews by another effect, {other}. Take it off first with run_command effect.remove, or change that one."
            )));
        }
        if on_a_paint {
            return Err(Refused(format!(
                "{called:?} has a StitchCraft effect on one of its fills or strokes. Change it with run_command effect.setParams."
            )));
        }
        places.push((called, effects.iter().position(|has| *has == effect)));
    }
    one(&places, effect, ids, settings)
}

/// The one command that does it for objects that have the effect at `places`, each with what it is called, or the refusal when it takes 2.
fn one(places: &[(String, Option<usize>)], effect: &str, ids: &[u64], settings: &Map<String, Value>) -> Result<(&'static str, Value), Refused> {
    let first = places.first().and_then(|(_, place)| *place);
    if let Some((other, _)) = places.iter().find(|(_, place)| *place != first) {
        let called = places.first().map(|(called, _)| called.as_str()).unwrap_or_default();
        return Err(Refused(format!(
            "One call is one undo step, and {called:?} and {other:?} need a step each: one has the effect already, or has it in another place. Call once for each."
        )));
    }
    Ok(match first {
        Some(index) => ("effect.setParams", json!({ "index": index, "params": settings, "item": null, "ids": ids })),
        None => ("effect.apply", json!({ "effect": effect, "params": settings, "item": null, "ids": ids })),
    })
}

/// Why VectorCraft's server gave no answer to `command`.
pub(super) fn unanswered(command: &str, failed: &Failed) -> String {
    format!("VectorCraft didn't do {command}: {}.", failed.why())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_cli_067_objects_that_need_a_step_each_are_refused_by_name() {
        let places =
            |places: &[Option<usize>]| ["Sun", "Moon"].iter().zip(places).map(|(name, place)| (name.to_string(), *place)).collect::<Vec<_>>();
        let asked = |at: &[Option<usize>]| one(&places(at), "plugin.dev.stitchcraft.fill", &[2, 3], &Map::new());
        assert_eq!(asked(&[None, None]).unwrap().0, "effect.apply");
        let (command, params) = asked(&[Some(1), Some(1)]).unwrap();
        assert_eq!((command, &params["index"], &params["ids"]), ("effect.setParams", &json!(1), &json!([2, 3])));
        for apart in [[Some(0), None], [None, Some(0)], [Some(0), Some(1)]] {
            let Err(Refused(why)) = asked(&apart) else { panic!("{apart:?} takes 2 steps") };
            assert!(why.contains("\"Sun\" and \"Moon\"") && why.contains("one undo step"), "{why}");
        }
    }

    #[test]
    fn req_cli_067_a_command_vectorcraft_doesn_t_do_is_named_with_the_reason() {
        let failed = Failed::Answered(-32000, "no document is open".to_string());
        assert_eq!(unanswered("effect.apply", &failed), "VectorCraft didn't do effect.apply: no document is open.");
    }
}
