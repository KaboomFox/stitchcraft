//! The Patch Border filter: Object › Plug-ins › StitchCraft Patch Border draws a satin border round everything selected, which makes a patch of it
//! (`REQ-VC-046`), as `stitch plan --patch` does round a whole design (`REQ-PATCH-001`).
//!
//! **Why a line and no effect.** A border that a person sees on the canvas can be moved, recoloured and reshaped like anything they drew. So the filter
//! draws one closed line above the selection, as wide as the border, with the StitchCraft Satin effect on it. The rest stays as it is. A design changed
//! later gets a new border by deleting this one and running the filter again.
//!
//! **What it goes round.** The areas of the paths that are filled, and the lines of those with a stroke, as wide as they are drawn
//! ([`stitchcraft_engine::patch`]). VectorCraft gives a filter no text and no picture: those become paths first.
//!
//! **Its colour** is the darkest of the selection's, as the engine's own border has, or black where there is none.
//!
//! **What it refuses** (`SC-E0827`): a selection with nothing to go round. Before VectorCraft 0.15, which keeps no effect record a filter gives, it
//! declines with `SC-E0813`. It is a heavy filter, as Stroke to Satin is: a traced picture has hundreds of paths to join.

use serde_json::{Map, Value};
use stitchcraft_core::{Code, Diagnostic, ElementId, Exhausted, Fix, Meter, Mm};
use stitchcraft_engine::design::{Element, FillRule, Hints, Shape};
use stitchcraft_engine::generators::satin::{APPLIQUE, UNDERLAY_BY_WIDTH};
use stitchcraft_engine::patch::{self, Patch, PatchShape, border};
use stitchcraft_params::{Family, ParamSet};
use stitchcraft_plan::{Rgb, Thread};
use stitchcraft_vectorcraft::effect_error;
use stitchcraft_vectorcraft::filter::{self, Object, Out, Record};

use crate::dialog::own;
use crate::effect::{RunError, too_old};
use crate::manifest::{Param, Schema};
use crate::preview::{HEAVY_FUEL, spendable, work};

/// The filter's name: its module's, and its plug-in id's last part.
pub const PATCH_BORDER: &str = "patch-border";

/// The page that says how to make a patch, which the options' help links to.
const PAGE: &str = "user/how-to/make-a-patch.html#in-vectorcraft";

/// The instructions a unit of the engine's work is priced at, as Stroke to Satin prices it. A traced photo of more than 100 shapes got its border within the
/// budget so in VectorCraft 0.25.2.
const PER_UNIT: u64 = 450;

/// The dialog's rows.
const SHAPE: &str = "shape";
const WIDTH: &str = "width_mm";
const GAP: &str = "gap_mm";
const FABRIC: &str = "fabric";

/// The filter's dialog: the border's shape, its width, its gap and whether it holds a fabric of its own.
pub(crate) fn options() -> Vec<(&'static str, Param)> {
    let mm = |mut param: Param| {
        param.ui.unit = Some("mm");
        param
    };
    let number = |[min, max]: [f64; 2], default: f64| Schema::Number { min, max, default };
    let [(first, _), ..] = PatchShape::NAMED;
    let shape = "How the border goes. One of: `outline`, which follows the selection, `circle` and `rectangle`, which go round it.";
    let fabric = "The machine first sews a line that shows where the patch's fabric goes, and stops. It sews the line again through the fabric, and stops \
                  for it to be cut. Draw the border above everything that sews on the fabric.";
    vec![
        (SHAPE, own(Schema::Choice { options: PatchShape::NAMED.iter().map(|(name, _)| *name).collect(), default: first }, "Shape", shape, PAGE)),
        (WIDTH, mm(own(number(patch::WIDTHS, patch::WIDTH), "Width", "How wide the border is.", PAGE))),
        (GAP, mm(own(number(patch::GAPS, patch::GAP), "Gap", "How much cloth shows between the selection and the border.", PAGE))),
        (FABRIC, own(Schema::Bool { default: false }, "Sew a fabric on", fabric, PAGE)),
    ]
}

/// The filter's run on `input`, the selected objects, with `params`, its dialog's: the selection with the border above it, or why there is none.
/// Parameters that aren't JSON are [`RunError::BadInput`]; a row left out is at its default.
pub fn run(input: &[u8], params: &[u8]) -> Result<Vec<u8>, RunError> {
    let named: Value = serde_json::from_slice(params).map_err(|_| RunError::BadInput)?;
    let mut meter = work(spendable(HEAVY_FUEL, input.len(), params.len()), 9, PER_UNIT).meter();
    let made = filter::read(input, params).and_then(|given| bordered(&given.objects, &asked(&named), &mut meter));
    match made {
        Ok(objects) => filter::output(&objects).map_err(|_| RunError::Encode),
        Err(why) => Ok(effect_error(&why)),
    }
}

/// The border the dialog's rows `named` ask for.
fn asked(named: &Value) -> Patch {
    let shape = named.get(SHAPE).and_then(Value::as_str);
    let mm = |key: &str, [least, most]: [f64; 2], default: f64| {
        let given = named.get(key).and_then(Value::as_f64).unwrap_or(default);
        Mm::new(given.clamp(least, most)).unwrap_or(Mm::ZERO)
    };
    Patch {
        shape: PatchShape::NAMED.iter().find(|(name, _)| Some(*name) == shape).map_or(PatchShape::Outline, |(_, shape)| *shape),
        width: mm(WIDTH, patch::WIDTHS, patch::WIDTH),
        gap: mm(GAP, patch::GAPS, patch::GAP),
        thread: None,
        fabric: named.get(FABRIC).and_then(Value::as_bool).unwrap_or_default(),
        least: None,
    }
}

/// `objects`, the selection, as they are, and the border `patch` asks for above them, charging `meter`; or why there is none.
fn bordered(objects: &[Object], patch: &Patch, meter: &mut Meter) -> Result<Vec<Out>, Diagnostic> {
    if objects.first().is_some_and(|object| object.effects().is_none()) {
        let message =
            "This VectorCraft keeps no effect record a filter gives the objects it makes, as VectorCraft does from 0.15, so no border was drawn.";
        return Err(too_old(message, "0.17"));
    }
    let drawn = elements(objects, meter).map_err(|_| exhausted())??;
    let Some(made) = border(&drawn, patch, meter).map_err(|_| exhausted())? else {
        return Err(refused("Nothing is selected that a border can go round."));
    };
    let Shape::Stroke { path, width, join, cap } = &made.shape else { return Err(refused("The border came out as no line.")) };
    let on = [(UNDERLAY_BY_WIDTH, true), (APPLIQUE, patch.fabric)];
    let params: Map<String, Value> = on.into_iter().map(|(key, on)| (key.to_string(), Value::Bool(on))).collect();
    let line = Out::default()
        .with_path(path, false)
        .with_strokes(vec![filter::stroke(&filter::solid(made.thread.color), *width, *join, *cap)])
        .with_effects(vec![Record::ours(Family::Satin.id(), &params)])
        .with_name("Patch border".to_string());
    Ok(objects.iter().map(Out::given).chain([line]).collect())
}

/// What `objects` draw: the area of each that is filled, and the line of each with a stroke, in the darkest of its colours. A path that can't be used
/// draws nothing.
fn elements(objects: &[Object], meter: &mut Meter) -> Result<Result<Vec<Element>, Diagnostic>, Exhausted> {
    let mut drawn = Vec::new();
    for object in objects {
        let Ok(path) = object.path(meter)? else { continue };
        let darkest = object.colors().into_iter().min_by_key(|color| patch::light(*color));
        let fill = object.is_filled().then(|| Shape::Fill { path: path.clone(), rule: FillRule::NonZero, gradient: None });
        let stroke = object.stroke().map(|stroke| Shape::Stroke { path, width: stroke.width, join: stroke.join, cap: stroke.cap });
        for (part, shape) in [("fill", fill), ("stroke", stroke)] {
            let Some(shape) = shape else { continue };
            let id = match ElementId::new(format!("vc:{}:{part}", object.id)) {
                Ok(id) => id,
                Err(why) => return Ok(Err(refused(&format!("An object's id can't be used: {why}.")))),
            };
            drawn.push(Element {
                id,
                name: None,
                shape,
                thread: Thread::new(darkest.unwrap_or(Rgb::new(0, 0, 0))),
                params: ParamSet::new(),
                automatic: false,
                lettered: None,
                hints: Hints::default(),
                clips: Vec::new(),
            });
        }
    }
    Ok(Ok(drawn))
}

/// `SC-E0827` for `message`.
fn refused(message: &str) -> Diagnostic {
    let hint = "Select the shapes that make the patch, and make text and pictures into paths first (Type › Create Outlines, Object › Image Trace).";
    Diagnostic::new(Code::VcPatchNotDrawn, message).with_fix(Fix::Hint(hint.to_string()))
}

/// `SC-E0004`: the selection needs more work than the filter may do.
fn exhausted() -> Diagnostic {
    Diagnostic::new(Code::BudgetExhausted, "Drawing a border round the selection needs more work than VectorCraft lets a filter do.")
        .with_fix(Fix::Hint("Select fewer shapes: those at the patch's edge are enough.".into()))
}

#[cfg(test)]
mod tests;
