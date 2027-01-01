//! The Design Settings filter: Object › Plug-ins › StitchCraft Design Settings keeps a document's design
//! settings and machine with it (`REQ-VC-013`, from VectorCraft 0.16).
//!
//! A filter returns the objects it changes, and may return `documentData`, which VectorCraft keeps with the
//! document for it (VectorCraft's `docs/plugins.md`, Output). This one changes no object: it returns each
//! object it is given as it is, by its id, since VectorCraft deletes an input object a filter leaves out.
//! Its data is its dialog's settings, as the VectorCraft adapter writes and reads them
//! ([`stitchcraft_vectorcraft::settings`]), and `stitch export` and the exporters plan the document with
//! them.
//!
//! VectorCraft opens a filter's dialog at its defaults, not at what the filter last kept, so the filter
//! keeps all of its settings each time it runs. What the cap holds an expanded design to, which `stitch
//! expand` keeps there and the dialog doesn't show, stays as it was kept. A VectorCraft before 0.16 runs a filter too, and drops
//! the `documentData` it returns, so there the filter declines with `SC-E0813` rather than seem to keep
//! them.

use serde::Deserialize;
use serde_json::{Value, json};
use stitchcraft_core::{Code, Diagnostic, Fix, Mm, Size};
use stitchcraft_engine::auto::{FABRIC_HELP, FABRIC_LABEL, FABRIC_NAME};
use stitchcraft_engine::baste;
use stitchcraft_engine::design::{DesignSettings, SETTINGS, Turn};
use stitchcraft_params::{Empty, Kind};
use stitchcraft_plan::palette;
use stitchcraft_vectorcraft::effect_error;
use stitchcraft_vectorcraft::settings::{kept_cap, kept_data};

use crate::dialog::{self, own};
use crate::effect::{RunError, too_old};
use crate::machine::{self, Asked, DOCUMENT, HOOP, MACHINE, OWN, OWN_SIDES, USUAL};
use crate::manifest::{Param, Schema};

/// The most characters the fabric's colour has: more than the longest thread's name.
const MAX_COLOUR_CHARS: usize = 40;

/// The page that says how to keep a document's settings and machine with it, which each setting's help
/// links to.
const PAGE: &str = "user/how-to/embroider-a-vectorcraft-design.html#keep-the-designs-settings-and-machine-with-it";

/// The filter's dialog: the machine and its hoop ([`crate::machine`]), the reference machine by default, the size of a hoop that isn't listed,
/// then each design setting ([`SETTINGS`]), a length from 0, at its default, and the turn on export, a
/// choice of the turns Ink/Stitch's preferences offer ([`Turn::CHOICES`]), none by default. Last the basting line ([`baste`]), off by default,
/// and the fabric's colour, a text, empty by default.
pub(crate) fn options() -> Vec<(&'static str, Param)> {
    let machine = machine::options(false, "`stitch export` and File › Export plan the document for it unless they are told another.");
    let defaults = DesignSettings::default();
    let lengths = SETTINGS.iter().map(|setting| {
        let schema = Schema::Number { min: 0.0, max: setting.max, default: setting.get(&defaults).get() };
        let mut param = own(schema, setting.label, setting.help, PAGE);
        param.ui.unit = dialog::unit(Kind::Length { min: 0.0, max: setting.max, empty: Empty::Never });
        (setting.name, param)
    });
    let [(none, _), ..] = Turn::CHOICES;
    let mut turn = own(Schema::Choice { options: Turn::CHOICES.iter().map(|(id, _)| *id).collect(), default: none }, Turn::LABEL, Turn::HELP, PAGE);
    turn.ui.unit = dialog::unit(Kind::Angle);
    let basting = own(Schema::Bool { default: false }, baste::LABEL, baste::HELP, PAGE);
    let fabric = own(Schema::Text { default: "", max_length: MAX_COLOUR_CHARS }, FABRIC_LABEL, FABRIC_HELP, PAGE);
    machine
        .into_iter()
        .chain(machine::own_sides())
        .chain(lengths)
        .chain([(Turn::NAME, turn), (baste::NAME, basting), (FABRIC_NAME, fabric)])
        .collect()
}

/// What VectorCraft gives a filter: the selected paths and compound paths, each with its id.
#[derive(Deserialize)]
struct Input {
    #[serde(default)]
    objects: Vec<Object>,
}

/// An object a filter is given, by its id: the rest is left as it is.
#[derive(Deserialize)]
struct Object {
    id: u64,
}

/// The filter's run on `input`, with its dialog's `params`: each object as it is, and the settings to keep
/// with the document. Parameters that aren't what VectorCraft passes, every length a number of 0 or more, a
/// turn and a machine its manifest offers, are [`RunError::BadInput`]. A VectorCraft before 0.16 gives the
/// filter no `documentData` in its `_context` and would drop what it returned, so there the filter
/// declines with `SC-E0813`.
pub fn run(input: &[u8], params: &[u8]) -> Result<Vec<u8>, RunError> {
    let input: Input = serde_json::from_slice(input).map_err(|_| RunError::BadInput)?;
    let params: Value = serde_json::from_slice(params).map_err(|_| RunError::BadInput)?;
    let mut settings = DesignSettings::default();
    for setting in &SETTINGS {
        let value = params.get(setting.name).and_then(Value::as_f64).filter(|v| *v >= 0.0).ok_or(RunError::BadInput)?;
        setting.set(&mut settings, Mm::new(value).map_err(|_| RunError::BadInput)?);
    }
    let turn = params.get(Turn::NAME).and_then(Value::as_str).and_then(|id| Turn::CHOICES.iter().find(|(choice, _)| *choice == id));
    settings.rotate_on_export = turn.map(|(_, turn)| *turn).ok_or(RunError::BadInput)?;
    settings.basting = params.get(baste::NAME).and_then(Value::as_bool).ok_or(RunError::BadInput)?;
    let fabric = params.get(FABRIC_NAME).and_then(Value::as_str).ok_or(RunError::BadInput)?.trim();
    settings.fabric = palette::named(fabric);
    let named = |key: &str| params.get(key).and_then(Value::as_str).filter(|name| *name != DOCUMENT).ok_or(RunError::BadInput);
    let hoop = named(HOOP)?;
    let asked = if hoop == OWN {
        let [width, height] = OWN_SIDES.map(|key| params.get(key).and_then(Value::as_f64).and_then(|side| Mm::new(side).ok()));
        let size = Size::new(width.ok_or(RunError::BadInput)?, height.ok_or(RunError::BadInput)?);
        Asked::read(Some(named(MACHINE)?), Some(USUAL))?.with_own(size)
    } else {
        Asked::read(Some(named(MACHINE)?), Some(hoop))?
    };
    let Some(kept) = params.pointer("/_context/documentData") else { return Ok(effect_error(&cannot_keep())) };
    let machine = match asked.profile(None) {
        Ok(machine) => machine,
        Err(refused) => return Ok(effect_error(&refused)),
    };
    if settings.fabric.is_none() && !fabric.is_empty() {
        return Ok(effect_error(&no_colour(fabric)));
    }
    // What the cap holds an expanded design's parts to stays as `stitch expand` kept it (`REQ-AUTO-143`).
    settings.cap = kept_cap(kept);
    let objects: Vec<Value> = input.objects.iter().map(|object| json!({"id": object.id})).collect();
    serde_json::to_vec(&json!({"objects": objects, "documentData": kept_data(&settings, &machine)})).map_err(|_| RunError::Encode)
}

/// `SC-E0829`: what was typed for the fabric's colour names none, so nothing is kept.
fn no_colour(fabric: &str) -> Diagnostic {
    let message = format!("\u{201c}{fabric}\u{201d} names no color for the fabric, so the design settings were not kept.");
    Diagnostic::new(Code::VcFabricUnknown, message)
        .with_fix(Fix::Hint("Type a thread's name, such as black or white, or #rrggbb, or leave it empty.".to_string()))
}

/// `SC-E0813`: the VectorCraft that ran the filter keeps no data with a document for it.
fn cannot_keep() -> Diagnostic {
    let message = "This VectorCraft keeps no data with a document for a filter, as VectorCraft does from 0.16, so the design settings were not kept.";
    too_old(message, "0.16")
}

#[cfg(test)]
mod tests {
    use stitchcraft_plan::Rgb;
    use stitchcraft_plan::profiles::{BROTHER_PE800_SMALL, REFERENCE};

    use super::*;
    use crate::manifest::{settings, validate};

    /// The parameters VectorCraft passes the filter at the dialog's defaults, with `set` over them.
    fn params(set: &Value) -> Vec<u8> {
        let mut params: Value = settings().params.iter().map(|(key, param)| ((*key).to_string(), param.schema.default_value())).collect();
        for (key, value) in set.as_object().unwrap() {
            params[key] = value.clone();
        }
        params["_context"] = json!({"mode": "filter", "documentData": null});
        serde_json::to_vec(&params).unwrap()
    }

    fn ran(input: &Value, set: &Value) -> Value {
        serde_json::from_slice(&run(&serde_json::to_vec(input).unwrap(), &params(set)).unwrap()).unwrap()
    }

    #[test]
    fn req_vc_013_the_filter_keeps_its_dialog_s_settings_and_changes_no_object() {
        let input = json!({"objects": [{"id": 12, "type": "path", "path": {"subpaths": []}}, {"id": 14, "type": "compound"}]});
        let out = ran(
            &input,
            &json!({"hoop": "small", "collapse_len_mm": 10.0, "rotate_on_export": "90", "basting_line": true, "fabric_colour": " Black "}),
        );
        let settings = DesignSettings {
            basting: true,
            fabric: Some(Rgb::new(0, 0, 0)),
            collapse_len: Mm::new(10.0).unwrap(),
            rotate_on_export: Turn::RIGHT,
            ..DesignSettings::default()
        };
        assert_eq!(out, json!({"objects": [{"id": 12}, {"id": 14}], "documentData": kept_data(&settings, &BROTHER_PE800_SMALL)}));
        // At the defaults, with nothing selected: the defaults, for the reference machine.
        assert_eq!(
            ran(&json!({"objects": []}), &json!({})),
            json!({"objects": [], "documentData": kept_data(&DesignSettings::default(), REFERENCE)})
        );
    }

    #[test]
    fn diag_sc_e0829_the_filter_keeps_nothing_for_a_fabric_it_does_not_know() {
        let out = ran(&json!({"objects": [{"id": 3}]}), &json!({"fabric_colour": "blackish"}));
        assert_eq!(out.as_object().map(|out| out.len()), Some(1), "only the error: {out}");
        assert!(out.to_string().contains("SC-E0829") && out.to_string().contains("blackish"), "{out}");
    }

    #[test]
    fn diag_sc_e0824_the_filter_keeps_nothing_for_a_hoop_the_machine_has_not() {
        let out = ran(&json!({"objects": [{"id": 3}]}), &json!({"machine": "Janome Memory Craft 550E", "hoop": "Midi"}));
        assert_eq!(out.as_object().map(|out| out.len()), Some(1), "only the error: {out}");
        assert!(out["error"].as_str().is_some_and(|error| error.starts_with("error SC-E0824: ")), "{out}");
        let kept = ran(&json!({"objects": []}), &json!({"machine": "Janome Memory Craft 550E"}));
        assert_eq!(kept["documentData"]["profile"], "janome-memory-craft-550e-re36b");
    }

    #[test]
    fn req_vc_048_the_filter_keeps_a_hoop_of_a_person_s_own_size() {
        let profile = |set: Value| ran(&json!({"objects": []}), &set)["documentData"]["profile"].clone();
        assert_eq!(profile(json!({"hoop": OWN, "hoop_width_mm": 150, "hoop_height_mm": 240.5})), "brother-pe800-5x7@150x240.5");
        // The 2 lengths say nothing while another hoop is chosen, when the dialog doesn't show them.
        assert_eq!(profile(json!({"hoop_width_mm": 150, "hoop_height_mm": 240.5})), REFERENCE.id().as_ref());
        for (_, param) in machine::own_sides() {
            assert_eq!(param.ui.visible_when, [(HOOP, vec![json!(OWN)])]);
        }
        let bad = params(&json!({"hoop": OWN, "hoop_width_mm": "wide"}));
        assert_eq!(run(br#"{"objects": []}"#, &bad), Err(RunError::BadInput));
    }

    #[test]
    fn req_auto_143_the_filter_keeps_what_the_cap_holds_an_expanded_design_to() {
        let held = stitchcraft_engine::auto::Held { cap: 3.5, ..stitchcraft_engine::auto::Held::of(&Default::default()).unwrap() };
        let expanded = DesignSettings { cap: Some(held), ..DesignSettings::default() };
        let mut given: Value = serde_json::from_slice(&params(&json!({}))).unwrap();
        given["_context"]["documentData"] = kept_data(&expanded, REFERENCE);
        let out: Value = serde_json::from_slice(&run(br#"{"objects": []}"#, &serde_json::to_vec(&given).unwrap()).unwrap()).unwrap();
        assert_eq!(out["documentData"], kept_data(&expanded, REFERENCE));
    }

    #[test]
    fn req_vc_013_the_settings_filter_s_manifest_is_one_vectorcraft_accepts() {
        let manifest = settings();
        assert_eq!(validate(&serde_json::to_vec(&manifest).unwrap()), Ok(()));
        assert_eq!((manifest.id.as_str(), manifest.kind), ("dev.stitchcraft.settings", "filter"));
        // The machine, the reference machine by default, then each design setting, a length at its default,
        // and the turn on export, none, left or right, none by default.
        let defaults = DesignSettings::default();
        let mut expected: Vec<(&str, Schema)> = machine::options(false, "").into_iter().map(|(key, param)| (key, param.schema)).collect();
        assert!(matches!(
            &expected[..],
            [(MACHINE, Schema::Choice { default: "Brother PE800", .. }), (HOOP, Schema::Choice { default: "usual", .. })]
        ));
        let [width, height] = [REFERENCE.hoop.width, REFERENCE.hoop.height];
        expected.push(("hoop_width_mm", Schema::Number { min: 10.0, max: 1000.0, default: width.get() }));
        expected.push(("hoop_height_mm", Schema::Number { min: 10.0, max: 1000.0, default: height.get() }));
        expected.extend(
            SETTINGS.iter().map(|setting| (setting.name, Schema::Number { min: 0.0, max: setting.max, default: setting.get(&defaults).get() })),
        );
        expected.push((Turn::NAME, Schema::Choice { options: vec!["0", "-90", "90"], default: "0" }));
        expected.push((baste::NAME, Schema::Bool { default: false }));
        expected.push((FABRIC_NAME, Schema::Text { default: "", max_length: MAX_COLOUR_CHARS }));
        let schemas: Vec<(&str, Schema)> = manifest.params.iter().map(|(key, param)| (*key, param.schema.clone())).collect();
        assert_eq!(schemas, expected);
        for (key, param) in &manifest.params {
            assert!(param.ui.label.is_some() && param.ui.help.is_some() && param.ui.help_url.is_some(), "{key}");
        }
        let units: Vec<Option<&str>> = manifest.params.iter().map(|(_, param)| param.ui.unit).collect();
        assert_eq!(units, [None, None, Some("mm"), Some("mm"), Some("mm"), Some("mm"), Some("mm"), Some("°"), None, None]);
    }

    #[test]
    fn diag_sc_e0813_a_vectorcraft_that_cannot_keep_the_settings_is_told_so() {
        // A VectorCraft before 0.16 gives a filter no `documentData` in its context, and would drop what the
        // filter returned as its own.
        let mut older: Value = serde_json::from_slice(&params(&json!({}))).unwrap();
        older["_context"] = json!({"mode": "filter", "bounds": null, "artboard": null});
        let out = run(&serde_json::to_vec(&json!({"objects": [{"id": 3}]})).unwrap(), &serde_json::to_vec(&older).unwrap()).unwrap();
        let out: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(out.as_object().map(|out| out.len()), Some(1), "only the error: {out}");
        let error = out["error"].as_str().unwrap();
        assert!(error.starts_with("error SC-E0813: ") && error.ends_with("Update VectorCraft to 0.16 or later."), "{error}");
    }

    #[test]
    fn parameters_that_are_not_what_vectorcraft_passes_are_bad_input() {
        let input = serde_json::to_vec(&json!({"objects": []})).unwrap();
        let bad = [
            json!({"machine": "singer"}),
            json!({"machine": "document"}),
            json!({"collapse_len_mm": -1.0}),
            json!({"min_stitch_len_mm": "short"}),
            json!({"rotate_on_export": "45"}),
            json!({"rotate_on_export": 90}),
            json!({"basting_line": "yes"}),
        ];
        for bad in bad {
            assert_eq!(run(&input, &params(&bad)), Err(RunError::BadInput), "{bad}");
        }
        assert_eq!(run(b"{", &params(&json!({}))), Err(RunError::BadInput));
        assert_eq!(run(&input, b"{}"), Err(RunError::BadInput));
    }
}
