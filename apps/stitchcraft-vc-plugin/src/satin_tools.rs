//! The Satin Tools filter: Object › Plug-ins › StitchCraft Satin Tools changes how the selected satin columns are drawn (`REQ-VC-047`), as 3 of
//! Ink/Stitch's satin tools do. Its dialog asks for one of them:
//!
//! - **Cut**: each selected column is cut wherever a line selected with it crosses its middle. The pieces take its place, and the lines that cut
//!   are deleted. A line is a path with a stroke and no fill, and no satin effect of its own.
//! - **Columns**: each filled shape becomes the satin columns that sew it, in the colour of its fill. A shape with a part too wide or too narrow
//!   for a column stays as it is.
//! - **Lines**: each column becomes the line along its middle, as wide as it, with the effect it had. It still sews as a column, and its
//!   stroke's weight now says how wide that is.
//!
//! The work is the engine's ([`satin_tools`]). A column is a path whose first StitchCraft effect that is on is the satin effect, as for
//! Auto-Route Satin Columns ([`crate::route_satins`]). Everything else selected stays as it is.
//!
//! **What it refuses** (`SC-E0830`): a selection in which it changes nothing, with why the first object that it looked at doesn't fit. Before
//! VectorCraft 0.15, which keeps no effect record a filter gives, it declines with `SC-E0813`. It is a heavy filter, as Stroke to Satin is.

use std::collections::BTreeSet;

use serde_json::{Map, Value};
use stitchcraft_core::{Code, Diagnostic, ElementId, Exhausted, Fix, Meter, Mm};
use stitchcraft_engine::design::{Cap, DesignSettings, Element, FillRule, Hints, Join, Path, Shape};
use stitchcraft_engine::generators::satin::SATIN_COLUMN;
use stitchcraft_engine::satin_tools::{self, Unfit};
use stitchcraft_params::{Family, ParamSet};
use stitchcraft_plan::{Rgb, Thread};
use stitchcraft_vectorcraft::effect_error;
use stitchcraft_vectorcraft::filter::{self, Json, Object, Out, Record, solid, stroke};

use crate::Module;
use crate::dialog::own;
use crate::effect::{RunError, too_old};
use crate::manifest::{Param, Schema, record_schemas};
use crate::preview::{HEAVY_FUEL, spendable, work};
use crate::stroke_to_satin::in_place_of_ours;
use crate::testsheet::record_params;

/// The filter's name: its module's, and its plug-in id's last part.
pub const SATIN_TOOLS: &str = "satin-tools";

/// The page that says how to use the tools, which the dialog's help links to.
const PAGE: &str = "user/how-to/change-satin-columns.html";

/// The instructions a unit of the engine's work is priced at, as Stroke to Satin prices it: most of the work is reading and making rails.
const PER_UNIT: u64 = 450;

/// The dialog's row.
const TOOL: &str = "tool";

/// What the filter does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    /// Cuts columns where lines cross them.
    Cut,
    /// Makes columns of filled shapes.
    Columns,
    /// Makes lines of columns.
    Lines,
}

impl Tool {
    /// Each tool as the dialog names it, the first by default.
    const NAMED: [(&'static str, Tool); 3] =
        [("Cut columns where a line crosses", Tool::Cut), ("Filled shapes to columns", Tool::Columns), ("Columns to lines", Tool::Lines)];
}

/// The filter's dialog: which tool.
pub(crate) fn options() -> Vec<(&'static str, Param)> {
    let [(first, _), ..] = Tool::NAMED;
    let help = "Cut columns where a line crosses: select the columns and lines drawn across them. Filled shapes to columns: each narrow filled \
                shape becomes the satin columns that sew it. Columns to lines: each column becomes the line along its middle, whose stroke weight \
                says how wide it sews.";
    vec![(TOOL, own(Schema::Choice { options: Tool::NAMED.iter().map(|(name, _)| *name).collect(), default: first }, "Tool", help, PAGE))]
}

/// The filter's run on `input`, the selected objects, with `params`, its dialog's: the selection as the tool changes it, or why it changes
/// nothing. Parameters that aren't JSON are [`RunError::BadInput`]; a row left out is at its default.
pub fn run(input: &[u8], params: &[u8]) -> Result<Vec<u8>, RunError> {
    let named: Value = serde_json::from_slice(params).map_err(|_| RunError::BadInput)?;
    let asked = named.get(TOOL).and_then(Value::as_str);
    let tool = Tool::NAMED.iter().find(|(name, _)| Some(*name) == asked).map_or(Tool::Cut, |(_, tool)| *tool);
    let spend = spendable(HEAVY_FUEL, input.len(), params.len());
    match filter::read(input, params).and_then(|given| changed(&given.objects, tool, spend)) {
        Ok(objects) => filter::output(&objects).map_err(|_| RunError::Encode),
        Err(why) => Ok(effect_error(&why)),
    }
}

/// `objects`, the selection, as `tool` changes them within `spend` instructions; or why nothing changes.
fn changed(objects: &[Object], tool: Tool, spend: u64) -> Result<Vec<Out>, Diagnostic> {
    if objects.first().is_some_and(|object| object.effects().is_none()) {
        let message = "This VectorCraft keeps no effect record a filter gives the objects it makes, as VectorCraft does from 0.15, so nothing was \
                       changed.";
        return Err(too_old(message, "0.17"));
    }
    let settings = DesignSettings::default();
    let mut meter = work(spend, 9, PER_UNIT).meter();
    let lines = if tool == Tool::Cut { lines(objects, &mut meter).map_err(|_| exhausted())? } else { Vec::new() };
    let paths: Vec<Path> = lines.iter().map(|(_, path)| path.clone()).collect();
    let declared = record_schemas(Module::Family(Family::Satin));
    let (mut out, mut cutting, mut why, mut count) = (Vec::with_capacity(objects.len()), BTreeSet::new(), None, 0_usize);
    for (n, object) in objects.iter().enumerate() {
        out.push((n, Out::given(object)));
        let Some(element) = element(object, tool, &mut meter).map_err(|_| exhausted())? else { continue };
        let made = match tool {
            Tool::Cut => satin_tools::cut(&element, &paths, &settings, &mut meter).map(|made| {
                made.map(|cut| {
                    cutting.extend(cut.by.iter().filter_map(|line| lines.get(*line)).map(|(n, _)| *n));
                    cut.pieces
                })
            }),
            // Each shape has its share of the work, so that a run of many shapes ends in time.
            Tool::Columns => satin_tools::columns(&element, &settings, &work(spend / objects.len().max(1) as u64, 9, PER_UNIT)),
            Tool::Lines => satin_tools::line(&element, &settings, &mut meter).map(|made| made.map(|line| vec![line])),
        };
        let made = match made.map_err(|_| exhausted())? {
            Ok(made) => made,
            Err(unfit) => {
                why.get_or_insert((object, unfit));
                continue;
            }
        };
        count += 1;
        out.pop();
        for (k, element) in made.iter().enumerate() {
            let whose =
                if k == 0 { Out::given(object) } else { Out::default().with_opacity_of(object).with_name(object.name.clone().unwrap_or_default()) };
            out.push((n, drawn(whose, element, object, tool, &declared)?));
        }
    }
    if count == 0 {
        return Err(nothing(tool, why, objects.len()));
    }
    Ok(out.into_iter().filter(|(n, _)| !cutting.contains(n)).map(|(_, out)| out).collect())
}

/// The lines of `objects` that may cut a column, each with its place in the selection.
fn lines(objects: &[Object], meter: &mut Meter) -> Result<Vec<(usize, Path)>, Exhausted> {
    let mut lines = Vec::new();
    for (n, object) in objects.iter().enumerate() {
        if object.is_filled() || object.stroke().is_none() || satin(object).is_some() {
            continue;
        }
        if let Ok(path) = object.path(meter)? {
            lines.push((n, path));
        }
    }
    Ok(lines)
}

/// The satin effect that `object` sews by: the first of its own StitchCraft effects that is on, when that is the satin effect.
fn satin(object: &Object) -> Option<Record> {
    object.effects()?.into_iter().find(|record| record.visible && record.is_stitchcraft()).filter(|record| record.family() == Some(Family::Satin))
}

/// `object` as `tool` takes it: a filled shape as an area, or a satin column with its settings. None for anything else, which stays as it is.
fn element(object: &Object, tool: Tool, meter: &mut Meter) -> Result<Option<Element>, Exhausted> {
    let record = satin(object);
    if if tool == Tool::Columns { !object.is_filled() } else { record.is_none() } {
        return Ok(None);
    }
    let Ok(path) = object.path(meter)? else { return Ok(None) };
    let Ok(id) = ElementId::new(format!("vc:{}", object.id)) else { return Ok(None) };
    let (shape, params) = if tool == Tool::Columns {
        (Shape::Fill { path, rule: FillRule::NonZero, gradient: None }, ParamSet::new())
    } else {
        let (width, join, cap) = object.stroke().map_or((Mm::ZERO, Join::UNSET, Cap::Butt), |stroke| (stroke.width, stroke.join, stroke.cap));
        let mut params = record.map(|record| record.settings()).unwrap_or_default();
        params.set(SATIN_COLUMN, "true");
        (Shape::Stroke { path, width, join, cap }, params)
    };
    let thread = Thread::new(object.colors().first().copied().unwrap_or(Rgb::new(0, 0, 0)));
    Ok(Some(Element { id, name: None, shape, thread, params, automatic: false, lettered: None, hints: Hints::default(), clips: Vec::new() }))
}

/// `made` drawn as `element`, which `tool` made of `from`: its path, its stroke and its satin effect, whose settings are those `declared`.
fn drawn(made: Out, element: &Element, from: &Object, tool: Tool, declared: &[(&'static str, Schema)]) -> Result<Out, Diagnostic> {
    let Shape::Stroke { path, width, join, cap } = &element.shape else { return Err(bug("it is no line")) };
    let weight = if tool == Tool::Lines { *width } else { Mm::SVG_PX };
    let color = |color: Rgb| stroke(&solid(color), weight, *join, *cap);
    let paint: Json = match from.stroke().filter(|_| tool != Tool::Columns) {
        Some(followed) => followed.as_wide_as(weight),
        None => color(element.thread.color),
    };
    let params: Map<String, Value> = record_params(Module::Family(Family::Satin), &element.params, declared).map_err(bug)?;
    let effects = in_place_of_ours(from.effects().unwrap_or_default(), Record::ours(Family::Satin.id(), &params));
    Ok(made.with_path(path, path.subpaths.len() > 1).with_fills(Vec::new()).with_strokes(vec![paint]).with_effects(effects))
}

/// `SC-E0830`: `tool` changes none of the `count` objects selected. `why` says of the first that it looked at what doesn't fit.
fn nothing(tool: Tool, why: Option<(&Object, Unfit)>, count: usize) -> Diagnostic {
    let (nothing, hint) = match tool {
        Tool::Cut => ("No satin column is selected to cut", "Select a satin column and a line that you drew across it, from side to side."),
        Tool::Columns => (
            "No filled shape is selected to make into satin columns",
            "Select filled shapes that are 1 to 7 mm wide, such as a stem or a letter's strokes.",
        ),
        Tool::Lines => (
            "No satin column is selected to make into a line",
            "Select paths with the satin effect on the paths themselves rather than on their group.",
        ),
    };
    let message = match why {
        None if count == 0 => "Nothing is selected.".to_string(),
        None => format!("{nothing}."),
        Some((object, unfit)) => {
            format!("{} {unfit}.", object.quoted_name().map_or_else(|| "The shape".to_string(), |name| format!("The shape {name}")))
        }
    };
    Diagnostic::new(Code::VcSatinUnchanged, message).with_fix(Fix::Hint(hint.to_string()))
}

/// `SC-E0004`: the selection needs more work than the filter may do.
fn exhausted() -> Diagnostic {
    Diagnostic::new(Code::BudgetExhausted, "Changing the selected shapes needs more work than VectorCraft lets a filter do.")
        .with_fix(Fix::Hint("Select fewer shapes at a time.".into()))
}

/// `SC-E0009` for what the filter can't write, because of `why`, which the engine never makes.
fn bug(why: impl std::fmt::Display) -> Diagnostic {
    Diagnostic::new(Code::InternalCheckFailed, format!("The satin column could not be written: {why}."))
}

#[cfg(test)]
mod tests;
