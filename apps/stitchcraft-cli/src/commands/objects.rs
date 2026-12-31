//! `stitch objects DESIGN`: a design object by object, and its stitches close up (`REQ-CLI-064`, `REQ-CLI-065`).
//!
//! **Why.** `stitch plan` says how the whole design sews. Whoever puts a problem right, a person or an agent, works on one
//! object: which one it is, what its settings are, what its stitches do and where it lies. All of it is known while
//! the design is planned, and a machine file keeps none of it. So this command plans the design as `stitch plan` does,
//! and writes no machine file.
//!
//! **What an object is.** A shape as the names have it ([`Names`]): what a person selects in VectorCraft, and an SVG
//! file's element, with the parts automatic digitizing makes of it. The base layer is of no shape and stands as an
//! object of its own, for its stitches are under all the others.
//!
//! **Where places are.** In millimetres from the hoop's centre, y down, as `stitch inspect` gives them. A
//! diagnostic's place is on the design's canvas, and planning says how the design lies in the hoop
//! ([`stitchcraft_engine::Laid`]). The report says it too, so that a place can be found again in the drawing.
//!
//! **An object alone.** The picture of named objects has no other object's stitches, not even the thread between:
//! what the needle sews after another object starts a new thread (`alone`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde_json::{Map, Value, json};
use stitchcraft_core::{Budget, Code, Diagnostic, Exhausted, Meter, Point, Rect, Severity};
use stitchcraft_engine::Laid;
use stitchcraft_engine::design::Design;
use stitchcraft_engine::names::{Kind, Names};
use stitchcraft_engine::registry::PARAMETERS;
use stitchcraft_params::Family;
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{ColorBlock, MachineProfile, StitchKind, StitchPlan, Thread};
use stitchcraft_render::{Image, Scene, Settings};

use super::inspect::quality::Judge;
use super::plan::{Sewn, Source, design_name, machine_for, read_design, sew_design};
use super::preview::settings;
use super::report::{self, Report};
use super::{Outcome, Status, asked_profile, distinct, render_diagnostics};
use crate::cli::{ObjectsArgs, Region};
use crate::files;
use crate::{resize, trace};

/// The longest side a picture is drawn at without `--scale`, in pixels, when that is closer than a preview's own scale.
const SIDE: f64 = 1000.0;
/// What an object that is of no shape is called: the base layer under a design digitized automatically.
const BASE: &str = "base layer";

/// One object, and what is known of it.
#[derive(Debug, Default)]
struct Object {
    name: Option<String>,
    id: String,
    kind: &'static str,
    place: Option<usize>,
    /// Its threads, in the order it sews them.
    threads: Vec<Thread>,
    stitches: usize,
    jumps: usize,
    trims: usize,
    longest: f64,
    /// Its needle points.
    points: Vec<Point>,
    /// Its elements' settings that aren't their defaults ([`is_default`]), by element, and whether each is digitized automatically.
    settings: Vec<(String, bool, Map<String, Value>)>,
    said: Vec<Diagnostic>,
}

impl Object {
    /// Whether `asked` names it: by its name, its id, or the id of one of its elements.
    fn is(&self, asked: &str) -> bool {
        self.name.as_deref() == Some(asked) || self.id == asked || self.settings.iter().any(|(element, ..)| element == asked)
    }

    /// What it is called in a sentence.
    fn called(&self) -> String {
        self.name.as_ref().map_or_else(|| self.id.clone(), |name| format!("{name:?} ({})", self.id))
    }

    fn problems(&self) -> impl Iterator<Item = &Diagnostic> {
        self.said.iter().filter(|said| said.severity() != Severity::Info)
    }

    fn json(&self, laid: Option<&Laid>) -> Value {
        let (notes, problems): (Vec<_>, Vec<_>) = self.said.iter().partition(|said| said.severity() == Severity::Info);
        let listed = |said: Vec<&Diagnostic>| said.into_iter().map(|said| told(said, laid)).collect::<Vec<Value>>();
        json!({
            "name": self.name,
            "element": self.id,
            "kind": self.kind,
            "place": self.place,
            "threads": self.threads.iter().map(|thread| json!({ "color": thread.color.to_string(), "name": thread.name })).collect::<Vec<_>>(),
            "stitches": self.stitches,
            "jumps": self.jumps,
            "trims": self.trims,
            "longest_mm": report::tenth(self.longest),
            "box_mm": Rect::around(self.points.iter().copied()).map(corners),
            "parts": self.settings.iter().map(|(id, automatic, set)| json!({ "element": id, "automatic": automatic, "settings": set })).collect::<Vec<_>>(),
            "problems": listed(problems),
            "notes": listed(notes),
        })
    }
}

/// The thickest spot, and whose thread lies there.
struct Thickest {
    fills: f64,
    at: Point,
    /// Each object there by its index, with its thread in fills, the most first.
    of: Vec<(usize, f64)>,
}

/// Runs `stitch objects`.
pub fn run(args: &ObjectsArgs) -> Outcome {
    let asked = match asked_profile(args.profile.as_deref()) {
        Ok(asked) => asked,
        Err(outcome) => return outcome,
    };
    if trace::is_picture(&args.design) {
        return Outcome::usage(
            "stitch objects takes a drawing: trace the picture first, with `stitch plan --traced`, and give it the document that writes",
        );
    }
    if let Some(Err(outcome)) = args.scale.map(|scale| settings(args.look, scale)) {
        return outcome;
    }
    let mut report = Report::new(args.report.report.as_deref());
    let writes: Vec<&Path> = args.output.iter().map(std::path::PathBuf::as_path).collect();
    if let Err(outcome) = distinct(&[&args.design], &report.among(&writes)) {
        return outcome;
    }
    let bytes = match files::read_capped(&args.design) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Outcome {
                stdout: String::new(),
                stderr: format!("stitch: cannot read {}: {error}\n", args.design.display()),
                status: Status::Io,
            };
        }
    };
    let source = Source::of(&args.design);
    let profile = &machine_for(asked, source, &bytes);
    let reading = args.reading.reading(source);
    let mut rules = args.reading.rules_of((source, reading.auto), &[], false);
    rules.extend(args.size.map(|size| size.rule(profile)));
    rules.extend(args.turn.map(resize::turn_rule));
    report.say("design", json!(report::text(&args.design)));
    report.say("profile", json!(profile.id()));
    let (design, said) = match read_design(source, &bytes, (reading, &rules)) {
        Ok(read) => read,
        Err(unread) => return report.refuse(String::new(), &[unread]),
    };
    let Sewn { diagnostics, plan, names, laid, .. } = sew_design(&design, said, profile, profile.format, design_name(&args.design));
    let plan = plan.unwrap_or_default();
    let meter = &mut Budget::DEFAULT.meter();
    let found = gathered(&design, &plan, &names, &diagnostics, meter).and_then(|objects| Ok((thickest(&plan, &objects, meter)?, objects)));
    let (thickest, objects) = match found {
        Ok(found) => found,
        Err(exhausted) => return report.refuse(render_diagnostics(&diagnostics), &[exhausted.diagnostic(&Budget::DEFAULT, None)]),
    };
    if let Some(unknown) = args.object.iter().find(|asked| !objects.iter().any(|object| object.is(asked))) {
        let known: Vec<String> = objects.iter().take(20).map(Object::called).collect();
        let more = objects.len().saturating_sub(known.len());
        let more = if more == 0 { String::new() } else { format!(" and {more} more") };
        return Outcome::usage(format!("the design has no object `{}`. It has {}{more}", super::printable(unknown), known.join(", ")));
    }
    let chosen: BTreeSet<usize> = objects
        .iter()
        .enumerate()
        .filter(|(_, object)| args.object.is_empty() || args.object.iter().any(|asked| object.is(asked)))
        .filter(|(_, object)| args.region.is_none_or(|region| object.points.iter().any(|at| region.holds(*at))))
        .map(|(at, _)| at)
        .collect();
    // What concerns an object that wasn't asked for isn't said.
    let whole = args.object.is_empty() && args.region.is_none();
    let mine = |said: &Diagnostic| match owner(&objects, &names, said.element.as_ref().map(|id| id.as_str())) {
        Some(at) => chosen.contains(&at),
        None => whole || said.severity() != Severity::Info,
    };
    let shown: Vec<Diagnostic> = diagnostics.iter().filter(|said| mine(said)).cloned().collect();
    let said = render_diagnostics(&shown);
    report.say("objects", chosen.iter().filter_map(|at| objects.get(*at)).map(|object| object.json(laid.as_ref())).collect());
    let of_the_design = shown.iter().filter(|said| said.element.is_none() && said.severity() != Severity::Info);
    report.say("problems", of_the_design.map(|said| told(said, laid.as_ref())).collect());
    report.say("thickest", thickest.as_ref().map_or(Value::Null, |thickest| thick(thickest, &objects)));
    if let Some((middle, laid)) = laid.as_ref().and_then(|laid| Some((laid.on_canvas(Point::ORIGIN)?, laid))) {
        report.say("hoop", json!({ "centre_on_canvas_mm": pair(middle), "turned_degrees": laid.turn().degrees() }));
    }
    let mut out = described(args, profile, &objects, &chosen, thickest.as_ref());
    if diagnostics.iter().any(|said| said.severity() == Severity::Error) {
        let refused = report.refuse(String::new(), &shown);
        return Outcome { stdout: out, ..refused };
    }
    let image = match args.output.as_ref().map(|path| (path, drawn(args, profile, &plan, &objects, &chosen))) {
        Some((path, Ok(image))) => Some((path, image)),
        Some((_, Err(said))) => return report.refuse(render_diagnostics(&shown), &[*said]),
        None => None,
    };
    let files: Vec<(&Path, &[u8])> = image.iter().map(|(path, image)| (path.as_path(), image.png.as_slice())).collect();
    if let Err(unwritten) = report.write(&files, &shown, &said) {
        return unwritten;
    }
    if let Some((path, image)) = &image {
        let _ = writeln!(out, "  picture   {} ({} × {} pixels)", path.display(), image.width, image.height);
    }
    if let Some(path) = &args.report.report {
        let _ = writeln!(out, "  report    {}", path.display());
    }
    Outcome { stdout: out, stderr: said, status: Status::Done }
}

/// The objects of `design`, in the order they sew, with what `plan` sews of each and what is said of it. An object that sews
/// nothing comes last.
fn gathered(design: &Design, plan: &StitchPlan, names: &Names, said: &[Diagnostic], meter: &mut Meter) -> Result<Vec<Object>, Exhausted> {
    let shape = |shape: &stitchcraft_engine::names::Shape| Object {
        name: shape.name.clone(),
        id: shape.element.clone(),
        kind: shape.kind.label(),
        place: shape.place,
        ..Object::default()
    };
    let mut objects: Vec<Object> = names.sewing_order().into_iter().map(shape).collect();
    let by_id: BTreeMap<String, usize> = objects.iter().enumerate().map(|(at, object)| (object.id.clone(), at)).collect();
    let of_shape = |id: &str| names.of(id).and_then(|shape| by_id.get(&shape.element)).copied();
    // The object of each of the plan's elements: a piece of the base layer is of no shape.
    let mut owners = Vec::with_capacity(plan.elements.len());
    for id in &plan.elements {
        meter.charge(1)?;
        owners.push(of_shape(id.as_str()).unwrap_or_else(|| {
            objects.push(Object { id: id.to_string(), kind: BASE, ..Object::default() });
            objects.len() - 1
        }));
    }
    for element in design.elements() {
        meter.charge(1)?;
        if let Some(object) = of_shape(element.id.as_str()).and_then(|at| objects.get_mut(at)) {
            let own = element.params.iter().filter(|(key, value)| !is_default(key, value, family(object.kind)));
            let settings = own.map(|(key, value)| (key.to_string(), json!(value))).collect();
            object.settings.push((element.id.to_string(), element.automatic, settings));
        }
    }
    for block in &plan.blocks {
        for stitch in &block.stitches {
            meter.charge(1)?;
            let owner = stitch.origin.element.and_then(|element| owners.get(element.index()));
            let Some(object) = owner.and_then(|at| objects.get_mut(*at)) else { continue };
            match stitch.kind {
                StitchKind::Normal => {
                    object.stitches += 1;
                    object.points.push(stitch.at);
                    if !object.threads.contains(&block.thread) {
                        object.threads.push(block.thread.clone());
                    }
                }
                StitchKind::Jump => object.jumps += 1,
                StitchKind::Trim => object.trims += 1,
                StitchKind::Stop => {}
            }
        }
    }
    for sewn in plan.sewn_stitches() {
        meter.charge(1)?;
        let entry = plan.blocks.get(sewn.block).and_then(|block| block.stitches.get(sewn.index));
        let owner = entry.and_then(|entry| entry.origin.element).and_then(|element| owners.get(element.index()));
        if let Some(object) = owner.and_then(|at| objects.get_mut(*at)) {
            object.longest = object.longest.max(sewn.length());
        }
    }
    for said in said {
        if let Some(at) = owner(&objects, names, said.element.as_ref().map(|id| id.as_str()))
            && let Some(object) = objects.get_mut(at)
        {
            object.said.push(said.clone());
        }
    }
    Ok(objects)
}

/// Whether `value` is what the setting `key` has in an object that sews as `family` when a design doesn't set it. VectorCraft stores
/// every setting of an effect, and the few that were changed are what tells an object from another.
fn is_default(key: &str, value: &str, family: Family) -> bool {
    let Some(spec) = PARAMETERS.iter().flat_map(|group| group.specs).find(|spec| spec.key == key) else { return false };
    let (default, value) = (spec.in_family(family).default, value.trim());
    match (default.parse::<f64>(), value.parse::<f64>()) {
        (Ok(default), Ok(value)) => default == value,
        // A length that may be left out is, at 0.
        (Err(_), Ok(value)) if default.is_empty() => value == 0.0,
        _ => default.eq_ignore_ascii_case(value),
    }
}

/// The stitch family of an object of `kind`; a fill's for one that sews nothing.
fn family(kind: &str) -> Family {
    if kind == Kind::Column.label() {
        Family::Satin
    } else if kind == Kind::Line.label() {
        Family::Stroke
    } else {
        Family::Fill
    }
}

/// Which of `objects` the element `id` is of.
fn owner(objects: &[Object], names: &Names, id: Option<&str>) -> Option<usize> {
    let id = id?;
    let of = names.of(id).map_or(id, |shape| shape.element.as_str());
    objects.iter().position(|object| object.id == of)
}

/// The thickest spot of `plan`, if it sews anything.
fn thickest(plan: &StitchPlan, objects: &[Object], meter: &mut Meter) -> Result<Option<Thickest>, Exhausted> {
    let Some(thickness) = Thickness::of(plan, meter)? else { return Ok(None) };
    let most = thickness.most(Measure::Fills);
    let mut of: BTreeMap<usize, f64> = BTreeMap::new();
    for layer in thickness.stack(plan, most.at, meter)? {
        let id = layer.element.and_then(|element| plan.element(element)).map(|id| id.as_str());
        let owner = id.and_then(|id| objects.iter().position(|object| object.id == id || object.settings.iter().any(|(part, ..)| is_part(id, part))));
        if let Some(at) = owner {
            *of.entry(at).or_default() += layer.top + layer.under;
        }
    }
    let mut of: Vec<(usize, f64)> = of.into_iter().collect();
    of.sort_by(|a, b| b.1.total_cmp(&a.1));
    Ok(Some(Thickest { fills: most.value, at: most.at, of }))
}

/// Whether `id` is the element `of`, or a part digitizing made of it.
fn is_part(id: &str, of: &str) -> bool {
    id.strip_prefix(of).is_some_and(|rest| rest.is_empty() || rest.starts_with(['#', '~']))
}

/// `plan` with the stitches `kept` alone. What is sewn after something left out starts a new thread, so that no thread is
/// drawn across to it.
fn alone(plan: &StitchPlan, kept: impl Fn(&str) -> bool) -> StitchPlan {
    let kept: Vec<bool> = plan.elements.iter().map(|id| kept(id.as_str())).collect();
    let mut blocks = Vec::new();
    for block in &plan.blocks {
        let mut run = Vec::new();
        let mut end = |run: &mut Vec<_>| {
            if !run.is_empty() {
                blocks.push(ColorBlock { thread: block.thread.clone(), stitches: std::mem::take(run) });
            }
        };
        for stitch in &block.stitches {
            if stitch.origin.element.is_some_and(|element| kept.get(element.index()) == Some(&true)) {
                run.push(*stitch);
            } else {
                end(&mut run);
            }
        }
        end(&mut run);
    }
    StitchPlan { blocks, elements: plan.elements.clone() }
}

/// The picture `args` asks for of `plan`: the `chosen` objects alone when objects are named, and the region's stitches
/// when one is given.
fn drawn(
    args: &ObjectsArgs,
    profile: &MachineProfile,
    plan: &StitchPlan,
    objects: &[Object],
    chosen: &BTreeSet<usize>,
) -> Result<Image, Box<Diagnostic>> {
    let meter = &mut Budget::DEFAULT.meter();
    let named: Vec<&Object> = chosen.iter().filter_map(|at| objects.get(*at)).collect();
    let mine = |id: &str| named.iter().any(|object| object.id == id || object.settings.iter().any(|(part, ..)| is_part(id, part)));
    let part = (!args.object.is_empty()).then(|| alone(plan, mine));
    let plan = part.as_ref().unwrap_or(plan);
    let box_of = args.region.map(|region| region.0).or_else(|| plan.bounds());
    let longest = box_of.map_or(1.0, |b| b.width().max(b.height()).max(1.0));
    // Truncation is what is wanted: a whole number of pixels a millimetre, within the scales there are.
    #[allow(clippy::cast_possible_truncation)]
    let close = (SIDE / longest).floor().min(f64::from(Settings::MAX_SCALE)) as f32;
    let scale = args.scale.unwrap_or(close.max(Settings::DEFAULT_SCALE));
    let settings = Settings::new(args.look.into(), scale)
        .ok_or_else(|| Box::new(Diagnostic::new(Code::InternalCheckFailed, "The picture's scale is out of range.")))?;
    let scene = Scene::of(plan, profile.trims, meter).and_then(|scene| match args.region {
        Some(region) => scene.framed(region.0),
        None => Ok(scene),
    });
    scene.and_then(|scene| scene.render(settings, meter)).map_err(|error| Box::new(error.diagnostic()))
}

/// What is printed: a paragraph for each of the `chosen` objects.
fn described(args: &ObjectsArgs, profile: &MachineProfile, objects: &[Object], chosen: &BTreeSet<usize>, thickest: Option<&Thickest>) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{}", args.design.display());
    let _ = writeln!(out, "  profile   {} ({})", profile.id(), profile.name());
    let _ = writeln!(out, "  objects   {} of {}", chosen.len(), objects.len());
    for object in chosen.iter().filter_map(|at| objects.get(*at)) {
        let place = object.place.map_or_else(|| "–".to_string(), |place| place.to_string());
        let _ = writeln!(out, "{place:>4}. {}, {}", object.called(), object.kind);
        let Some(b) = Rect::around(object.points.iter().copied()) else { continue };
        let threads: Vec<String> = object.threads.iter().map(|thread| thread.color.to_string()).collect();
        let count = |n: usize, one: &str| {
            format!(
                "{n} {one}{}",
                if n == 1 {
                    ""
                } else if one.ends_with("ch") {
                    "es"
                } else {
                    "s"
                }
            )
        };
        let counts = [count(object.stitches, "stitch"), count(object.jumps, "jump"), count(object.trims, "trim")].join(", ");
        let _ = writeln!(out, "      {counts}, the longest stitch {:.1} mm, in {}", object.longest, threads.join(", "));
        let ([left, top], [right, bottom]) = (pair(b.min()), pair(b.max()));
        let _ = writeln!(out, "      x {left:.1} to {right:.1} mm, y {top:.1} to {bottom:.1} mm");
        for (id, automatic, set) in &object.settings {
            let set: Vec<String> = set.iter().map(|(key, value)| format!("{key}={}", value.as_str().unwrap_or_default())).collect();
            let how = if *automatic { "digitized automatically" } else { "set by hand" };
            let set = if set.is_empty() { String::new() } else { format!(": {}", set.join(", ")) };
            let _ = writeln!(out, "      {id} {how}{set}");
        }
        let problems = object.problems().count();
        if problems > 0 {
            let _ = writeln!(out, "      {}", count(problems, "problem"));
        }
    }
    if let Some(thickest) = thickest {
        let of: Vec<String> = thickest.of.iter().filter_map(|(at, fills)| Some(format!("{} {fills:.1}", objects.get(*at)?.called()))).collect();
        let [x, y] = pair(thickest.at);
        let _ = writeln!(out, "  thickest  {:.1} fills at x {x:.1}, y {y:.1} mm: {}", thickest.fills, of.join(", "));
    }
    out
}

/// The thickest spot as the report gives it, beside the limit it is judged by.
fn thick(thickest: &Thickest, objects: &[Object]) -> Value {
    let of: Vec<Value> = thickest
        .of
        .iter()
        .filter_map(|(at, fills)| objects.get(*at).map(|object| json!({ "name": object.name, "element": object.id, "fills": report::tenth(*fills) })))
        .collect();
    json!({ "fills": report::tenth(thickest.fills), "at_mm": pair(thickest.at), "limit_fills": Judge::defaults().map(|judge| judge.limit), "objects": of })
}

/// A diagnostic as a report gives it, with its hint and its place in the hoop.
fn told(said: &Diagnostic, laid: Option<&Laid>) -> Value {
    let mut told = report::diagnostic(said);
    told["hint"] = json!(said.fix.as_ref().map(stitchcraft_core::Fix::describe));
    told["at_mm"] = json!(said.at.zip(laid).and_then(|(at, laid)| laid.in_hoop(at)).map(pair));
    told
}

fn pair(at: Point) -> [f64; 2] {
    // Adding 0 makes a -0 a 0.
    [report::tenth(at.x()) + 0.0, report::tenth(at.y()) + 0.0]
}

fn corners(b: Rect) -> Value {
    json!({ "min": pair(b.min()), "max": pair(b.max()) })
}

/// Reads `--region`: LEFT,TOP,WIDTH,HEIGHT in millimetres from the hoop's centre.
pub fn region(text: &str) -> Result<Region, String> {
    let sides: Option<Vec<f64>> = text.split(',').map(|side| side.trim().parse::<f64>().ok().filter(|side| side.is_finite())).collect();
    let read = match sides.as_deref() {
        Some(&[left, top, width, height]) if width > 0.0 && height > 0.0 => {
            Point::new(left, top).ok().zip(Point::new(left + width, top + height).ok()).and_then(|(min, max)| Rect::around([min, max]))
        }
        _ => None,
    };
    read.map(Region)
        .ok_or_else(|| format!("`{text}` isn't LEFT,TOP,WIDTH,HEIGHT, an area in millimetres from the hoop's centre, such as -10,-5,20,10"))
}

#[cfg(test)]
mod tests;
