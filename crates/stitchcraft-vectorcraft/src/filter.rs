//! What a filter is given and gives back (VectorCraft's plug-in ABI v1): the selected paths and compound
//! paths, read as the engine reads paths, with the stroke a satin column drawn as one path would follow,
//! and the objects a filter gives back, changed or new, with their paints and effect records. StitchCraft's
//! tools are filters, Stroke to Satin and Test Sheet (roadmap step M6.12, `REQ-VC-014`, `REQ-VC-015`).
//!
//! **What a filter is given** (VectorCraft's `docs/plugins.md`, Input). Each selected path and compound
//! path, bottom first, as `{id, type, name?, path, fillRule, fills, strokes, effects, opacity, bounds}`, its
//! `effects` from VectorCraft 0.15. Beside the parameters, `_context` names the artboard under the
//! selection's centre, else the document's first, and from 0.16 holds `documentData`, which VectorCraft
//! gives every filter from then. A path reads as a document's does (`crate::geometry`), and the stroke a
//! stroke or a satin effect would follow is the one a live effect follows (`crate::effect`).
//!
//! **What is handed back unchanged stays as it was.** VectorCraft keeps a paint's swatch, and an effect
//! record as the object had it, only when a filter hands them back as it gave them, which it tells by
//! comparing their values. It reads numbers exactly, and the workspace's serde_json may read one a unit in
//! the last place off (`crate::wire`). So a paint, a record and an opacity handed back are kept as their
//! JSON text ([`RawValue`]), and written back as it.
//!
//! **What a filter makes is written once** ([`Json`]). A record, a paint, a stroke or a path's data the
//! filter makes is kept as the value it is, and written when the output is. Made into JSON text on the way,
//! it would be written twice, and serde_json from 1.0.157 parses each raw value it makes once more to check
//! it, which took the drawing of the test sheet TS-13F past a light filter's budget.
//!
//! **What it writes** (Output). An object is given back by its id, changed or not, since VectorCraft deletes
//! one a filter leaves out, or is new, and goes just above the object listed before it ([`Out`]). A path is
//! written in points, each coordinate the shortest decimal that reads back to it, and the reader turns it
//! back into millimetres to within a unit in its last place. Each subpath is its anchors, with the handles
//! of its curves, a quadratic one raised to the cubic it is. A closed subpath that ends where it starts
//! leaves its last anchor out, since VectorCraft closes a subpath back to its first ([`path_data`]). A
//! colour is an RGB paint the reader reads as the same colour ([`solid`]), a linear gradient a gradient paint
//! the reader places where it was ([`gradient`]), a stroke has its width, join and cap ([`stroke`]), and a new
//! StitchCraft effect record has its parameters ([`Record::ours`]). A record a filter changes, as StitchCraft
//! Tartan sets a fill's sett, keeps the rest of its parameters as VectorCraft gave them, written as it gave
//! them ([`Record::with`]).

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};
use stitchcraft_core::units::MM_PER_POINT;
use stitchcraft_core::{Diagnostic, Exhausted, Meter, Mm, Point};
use stitchcraft_engine::design::{Cap, FillRule, Gradient, Join, Path, Segment};
use stitchcraft_params::{Family, ParamSet};
use stitchcraft_plan::Rgb;

use crate::document::quoted;
use crate::effect::{followed, refused_plugin};
use crate::geometry::{self, Unusable};
use crate::values::settings;
use crate::wire::{EffectStroke, Paint, PathData, yes};
use crate::{color, effect_id, effect_name};

/// What a filter is given, read.
pub struct Given {
    /// The selected paths and compound paths, bottom first.
    pub objects: Vec<Object>,
    /// The centre of the artboard `_context` names, in millimetres: the one under the selection's centre,
    /// else the document's first; `None` when the document has none.
    pub artboard_centre: Option<Point>,
    /// Whether `_context` holds `documentData`, which VectorCraft gives every filter from 0.16.
    pub document_data: bool,
}

/// What VectorCraft passes a filter's `vc_run`, read: its `input`, and of its `params` the `_context`.
/// `SC-E0806` when they don't read as the ABI says.
pub fn read(input: &[u8], params: &[u8]) -> Result<Given, Diagnostic> {
    let refused = |what: &str, e: serde_json::Error| refused_plugin("filter", &format!("{what} do not read: {e}."));
    let input: Input = serde_json::from_slice(input).map_err(|e| refused("Its objects", e))?;
    let params: Params = serde_json::from_slice(params).map_err(|e| refused("Its parameters", e))?;
    let context = params.context.unwrap_or_default();
    Ok(Given { objects: input.objects, artboard_centre: context.artboard.as_ref().and_then(centre), document_data: context.document_data })
}

/// A filter's input: the selected objects.
#[derive(Deserialize)]
struct Input {
    #[serde(default)]
    objects: Vec<Object>,
}

/// A filter's parameters, of which only VectorCraft's `_context` is read here.
#[derive(Deserialize)]
struct Params {
    #[serde(rename = "_context", default)]
    context: Option<Context>,
}

/// What VectorCraft tells a filter beside its parameters.
#[derive(Default, Deserialize)]
struct Context {
    /// `[x0, y0, x1, y1]`, in points, or `null`.
    #[serde(default)]
    artboard: Option<Value>,
    #[serde(rename = "documentData", default, deserialize_with = "present")]
    document_data: bool,
}

/// `true` for whatever the key holds, `null` too: a key left out is never read, and is `false`.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    IgnoredAny::deserialize(deserializer).map(|_| true)
}

/// The centre of `rect`, `[x0, y0, x1, y1]` in points, in millimetres; `None` for anything else.
fn centre(rect: &Value) -> Option<Point> {
    let corners: Vec<f64> = rect.as_array()?.iter().map(Value::as_f64).collect::<Option<_>>()?;
    let [x0, y0, x1, y1] = <[f64; 4]>::try_from(corners).ok()?;
    Point::new((x0 + x1) / 2.0 * MM_PER_POINT, (y0 + y1) / 2.0 * MM_PER_POINT).ok()
}

/// A selected path or compound path a filter is given.
#[derive(Deserialize)]
pub struct Object {
    /// Its id, by which the filter's output names it.
    pub id: u64,
    /// Its name, if it has one.
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    path: Option<PathData>,
    /// Its fills, bottom first, each as VectorCraft gave it.
    #[serde(default)]
    fills: Vec<Box<RawValue>>,
    /// Its strokes, bottom first, each as VectorCraft gave it.
    #[serde(default)]
    strokes: Vec<Box<RawValue>>,
    /// Its effect records, in order, each as VectorCraft gave it; `None` before VectorCraft 0.15.
    #[serde(default)]
    effects: Option<Vec<Box<RawValue>>>,
    #[serde(default)]
    opacity: Option<Box<RawValue>>,
}

impl Object {
    /// Its name in quotes, as messages name an object, cut after 64 characters; `None` without one.
    pub fn quoted_name(&self) -> Option<String> {
        self.name.as_deref().map(quoted)
    }

    /// Its path in millimetres, each subpath charging `meter` as a document's path does; or why it can't be
    /// used, as the start of a sentence.
    pub fn path(&self, meter: &mut Meter) -> Result<Result<Path, &'static str>, Exhausted> {
        let Some(data) = &self.path else { return Ok(Err(Unusable::Nothing.why())) };
        Ok(geometry::path(&[data], meter)?.map_err(Unusable::why))
    }

    /// Where it marks a place as a marker (`REQ-VC-019`): the middle of the box round its path's anchors, in
    /// millimetres, as a document reads a marker's place; `None` without an anchor that reads. Each anchor
    /// charges `meter` a unit.
    pub fn middle(&self, meter: &mut Meter) -> Result<Option<Point>, Exhausted> {
        geometry::middle(&self.path.iter().collect::<Vec<_>>(), meter)
    }

    /// The stroke a stroke or a satin effect on the object would follow: the topmost of its strokes that
    /// paints and is wider than 0, as a live effect follows one; `None` without one. A stroke that doesn't
    /// read paints nothing.
    pub fn stroke(&self) -> Option<Stroke> {
        let strokes: Vec<EffectStroke> = self.strokes.iter().map(|raw| serde_json::from_str(raw.get()).unwrap_or_default()).collect();
        let (at, width, join, cap) = followed(&strokes)?;
        let painted: Painted<'_> = serde_json::from_str(self.strokes.get(at)?.get()).ok()?;
        Some(Stroke { width, join, cap, paint: Json::given(painted.paint?) })
    }

    /// The colours it is painted in, its fills' and then its strokes', bottom first. A gradient or a pattern has none.
    pub fn colors(&self) -> Vec<Rgb> {
        // A fill is its paint, and a stroke has one.
        let fills = self.fills.iter().map(|raw| Some(&**raw));
        let strokes = self.strokes.iter().map(|raw| serde_json::from_str::<Painted<'_>>(raw.get()).ok()?.paint);
        fills.chain(strokes).flatten().filter_map(|paint| color::rgb(serde_json::from_str::<Paint>(paint.get()).ok()?.color.as_ref()?)).collect()
    }

    /// Whether something fills it. A path that VectorCraft drew without a fill has one all the same, of the paint none.
    pub fn is_filled(&self) -> bool {
        self.fills.iter().any(|raw| serde_json::from_str::<Paint>(raw.get()).is_ok_and(|paint| paint.paints()))
    }

    /// Its effect records, in order; `None` when VectorCraft gave it none, as before 0.15, which keeps no
    /// record a filter gives.
    pub fn effects(&self) -> Option<Vec<Record>> {
        Some(self.effects.as_ref()?.iter().map(|raw| Record::given(raw)).collect())
    }
}

/// A stroke's paint, as VectorCraft gave it.
#[derive(Deserialize)]
struct Painted<'a> {
    #[serde(borrow, default)]
    paint: Option<&'a RawValue>,
}

/// The stroke an object's stroke or satin effect would follow: its width, join and cap as the reader takes
/// them, and its paint as VectorCraft gave it.
pub struct Stroke {
    /// How wide it is.
    pub width: Mm,
    /// How it turns its corners.
    pub join: Join,
    /// How it ends.
    pub cap: Cap,
    paint: Json,
}

impl Stroke {
    /// The stroke as a filter gives it back, `width` wide: its paint as VectorCraft gave it, which so keeps
    /// its swatch, with its join and cap.
    pub fn as_wide_as(&self, width: Mm) -> Json {
        stroke(&self.paint, width, self.join, self.cap)
    }
}

/// An effect record: one an object had, as VectorCraft gave it, or a new one of StitchCraft's.
#[derive(Clone, Debug)]
pub struct Record {
    /// The effect's id: `plugin.` and the plug-in's id for a plug-in's live effect.
    pub id: String,
    /// Whether it is on.
    pub visible: bool,
    json: Json,
}

/// What a record says of itself: its effect's id, and whether it is on.
#[derive(Deserialize)]
struct Head {
    #[serde(default)]
    id: String,
    #[serde(default = "yes")]
    visible: bool,
}

impl Record {
    /// The record VectorCraft gave as `raw`. One that doesn't read is no StitchCraft effect's, and is handed
    /// back as it is.
    fn given(raw: &RawValue) -> Record {
        let head: Head = serde_json::from_str(raw.get()).unwrap_or(Head { id: String::new(), visible: true });
        Record { id: head.id, visible: head.visible, json: Json::given(raw) }
    }

    /// A new record of StitchCraft's live effect `name`, a stitch family's id, with `params`, which
    /// VectorCraft checks against the effect's manifest and fills in with the defaults of those left out.
    pub fn ours(name: &str, params: &Map<String, Value>) -> Record {
        let id = effect_id(name);
        let json = Json::made(json!({"id": id, "params": params}));
        Record { id, visible: true, json }
    }

    /// The record with its parameters `changes` set, each to its value, and everything else as it was,
    /// written as VectorCraft gave it: its other parameters, and whether it is on. The record is read once,
    /// whatever the number of changes. Parameters that aren't names and values are replaced by `changes` alone.
    pub fn with(&self, changes: &[(&str, Value)]) -> Record {
        let mut record = self.json.fields().unwrap_or_default();
        let mut params = record.get("params").and_then(Json::fields).unwrap_or_default();
        for (key, value) in changes {
            params.insert((*key).to_string(), Json::made(value.clone()));
        }
        record.insert("params".to_string(), Json(Arc::new(Form::Fields(params))));
        Record { id: self.id.clone(), visible: self.visible, json: Json(Arc::new(Form::Fields(record))) }
    }

    /// The stitch family whose StitchCraft effect it is; `None` for any other effect.
    pub fn family(&self) -> Option<Family> {
        let name = effect_name(&self.id)?;
        Family::ALL.iter().copied().find(|family| family.id() == name)
    }

    /// Whether it is one of StitchCraft's effects: a stitch family's, or one a newer StitchCraft has.
    pub fn is_stitchcraft(&self) -> bool {
        effect_name(&self.id).is_some()
    }

    /// The settings of the element its effect sews, read from its parameters as a live effect reads them
    /// (`values::settings`). A record whose parameters aren't names and values has none.
    pub fn settings(&self) -> ParamSet {
        /// What a record holds of its parameters.
        #[derive(Deserialize)]
        struct Held {
            #[serde(default)]
            params: Map<String, Value>,
        }
        serde_json::to_value(&self.json).and_then(Held::deserialize).map(|held| settings(&held.params)).unwrap_or_default()
    }
}

/// What an object is: a path, or a compound path of a member for each subpath.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
enum Type {
    Path,
    Compound,
}

/// An object a filter gives back: one it was given, by its id, or a new one. What it leaves out stays as it
/// was, or for a new object takes VectorCraft's defaults: a path without fills or strokes, at full opacity.
#[derive(Debug, Default, Serialize)]
pub struct Out {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<u64>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    kind: Option<Type>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<Json>,
    #[serde(rename = "fillRule", skip_serializing_if = "Option::is_none")]
    fill_rule: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fills: Option<Vec<Json>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    strokes: Option<Vec<Json>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    effects: Option<Vec<Json>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    opacity: Option<Json>,
}

impl Out {
    /// `object`, given back as it is, or as the methods below change it.
    pub fn given(object: &Object) -> Out {
        Out { id: Some(object.id), ..Out::default() }
    }

    /// The geometry `path`, in millimetres: a path, or when `compound` a compound path of a member for each
    /// subpath ([`path_data`]).
    pub fn with_path(self, path: &Path, compound: bool) -> Out {
        let kind = if compound { Type::Compound } else { Type::Path };
        Out { kind: Some(kind), path: Some(path_data(path)), ..self }
    }

    /// Its fill rule, for its fills.
    pub fn with_fill_rule(self, rule: FillRule) -> Out {
        let rule = match rule {
            FillRule::NonZero => "nonzero",
            FillRule::EvenOdd => "evenodd",
        };
        Out { fill_rule: Some(rule), ..self }
    }

    /// Its fills' paints ([`solid`]), bottom first, replacing its own.
    pub fn with_fills(self, fills: Vec<Json>) -> Out {
        Out { fills: Some(fills), ..self }
    }

    /// Its strokes ([`stroke`]), bottom first, replacing its own.
    pub fn with_strokes(self, strokes: Vec<Json>) -> Out {
        Out { strokes: Some(strokes), ..self }
    }

    /// Its effect records, in order, replacing its own. VectorCraft keeps a record the object had as it
    /// was, and admits a new one as `effect.apply` would apply it.
    pub fn with_effects(self, effects: Vec<Record>) -> Out {
        Out { effects: Some(effects.into_iter().map(|record| record.json).collect()), ..self }
    }

    /// Its name.
    pub fn with_name(self, name: String) -> Out {
        Out { name: Some(name), ..self }
    }

    /// The opacity `object` has, as VectorCraft gave it.
    pub fn with_opacity_of(self, object: &Object) -> Out {
        Out { opacity: object.opacity.as_deref().map(Json::given), ..self }
    }
}

/// A filter's output: `objects`, in the order VectorCraft places new ones by.
pub fn output(objects: &[Out]) -> Result<Vec<u8>, serde_json::Error> {
    /// The output's one key.
    #[derive(Serialize)]
    struct Output<'a> {
        objects: &'a [Out],
    }
    serde_json::to_vec(&Output { objects })
}

/// A solid paint of `color`, as a filter gives one: RGB components from 0 to 1, which the reader reads as
/// `color` again.
pub fn solid(color: Rgb) -> Json {
    let c = color::component;
    Json::made(json!({"type": "solid", "color": {"model": "rgb", "r": c(color.r), "g": c(color.g), "b": c(color.b)}}))
}

/// The colour of a dialog's colour row, given as paints hold one: `None` for a value that is none.
pub fn color_of(value: &Value) -> Option<Rgb> {
    color::rgb(&serde_json::from_value(value.clone()).ok()?)
}

/// A linear gradient paint of `gradient`, as a filter gives one (M10.12): `Linear`, each stop's offset,
/// colour as [`solid`] writes one and opacity, and the gradient's start and end in points as its `geom`,
/// which the reader places where they were (`src/gradient.rs`).
pub fn gradient(gradient: &Gradient) -> Json {
    let c = color::component;
    let stops: Vec<Value> = gradient
        .stops
        .iter()
        .map(|stop| {
            let colour = stop.colour;
            json!({"offset": stop.offset, "color": {"model": "rgb", "r": c(colour.r), "g": c(colour.g), "b": c(colour.b)}, "opacity": stop.opacity})
        })
        .collect();
    let point = |p: Point| json!({"x": p.x() / MM_PER_POINT, "y": p.y() / MM_PER_POINT});
    Json::made(json!({
        "type": "gradient",
        "gradient": {"kind": "Linear", "stops": stops},
        "geom": {"start": point(gradient.start), "end": point(gradient.end)},
        "angle": 0
    }))
}

/// A stroke as a filter gives one: of `paint`, `width` wide, with `join`'s corners and `cap`'s ends, named
/// as VectorCraft names them, which the reader reads as the same.
pub fn stroke(paint: &Json, width: Mm, join: Join, cap: Cap) -> Json {
    let (join, miter_limit) = match join {
        Join::Miter { limit } => ("miter", Some(limit)),
        Join::Round => ("round", None),
        Join::Bevel => ("bevel", None),
    };
    let cap = match cap {
        Cap::Butt => "butt",
        Cap::Round => "round",
        Cap::Square => "square",
    };
    let paint = paint.clone();
    Json(Arc::new(Form::Stroke(StrokeWritten { paint, width: width.get() / MM_PER_POINT, join, cap, miter_limit })))
}

/// A stroke as a filter writes it.
#[derive(Debug, Serialize)]
struct StrokeWritten {
    paint: Json,
    width: f64,
    join: &'static str,
    cap: &'static str,
    #[serde(rename = "miterLimit", skip_serializing_if = "Option::is_none")]
    miter_limit: Option<f64>,
}

/// A path as VectorCraft's `PathData`: its subpaths.
#[derive(Debug, Serialize)]
struct Written {
    subpaths: Vec<Run>,
}

/// A subpath as VectorCraft's `PathData` holds it.
#[derive(Debug, Serialize)]
struct Run {
    closed: bool,
    anchors: Vec<Anchor>,
}

/// An anchor and its handles, in points.
#[derive(Debug, Serialize)]
struct Anchor {
    p: [f64; 2],
    #[serde(rename = "in", skip_serializing_if = "Option::is_none")]
    h_in: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    out: Option<[f64; 2]>,
}

/// `path`, in millimetres, as VectorCraft's `PathData` in points, which the reader reads as `path`, each
/// coordinate to within a unit in its last place. A subpath without segments draws nothing, and is left out.
pub fn path_data(path: &Path) -> Json {
    let at = |p: Point| geometry::in_points(p);
    let subpaths = path
        .subpaths
        .iter()
        .filter(|subpath| !subpath.segments.is_empty())
        .map(|subpath| {
            let mut anchors = vec![Anchor { p: at(subpath.start), h_in: None, out: None }];
            let mut from = subpath.start;
            for segment in &subpath.segments {
                let (out, h_in, end) = match *segment {
                    Segment::Line(end) => (None, None, end),
                    Segment::Quad(control, end) => {
                        let [a, c, b] = [at(from), at(control), at(end)];
                        let toward = |p: [f64; 2]| [p[0] + 2.0 / 3.0 * (c[0] - p[0]), p[1] + 2.0 / 3.0 * (c[1] - p[1])];
                        (Some(toward(a)), Some(toward(b)), end)
                    }
                    Segment::Cubic(first, second, end) => (Some(at(first)), Some(at(second)), end),
                };
                if let Some(last) = anchors.last_mut() {
                    last.out = out;
                }
                anchors.push(Anchor { p: at(end), h_in, out: None });
                from = end;
            }
            // VectorCraft closes a subpath back to its first anchor, which so stands for its last. A subpath
            // written has a segment, so its last anchor isn't its first.
            if subpath.closed && from == subpath.start {
                let h_in = anchors.pop().and_then(|last| last.h_in);
                if let Some(first) = anchors.first_mut() {
                    first.h_in = h_in;
                }
            }
            Run { closed: subpath.closed, anchors }
        })
        .collect();
    Json(Arc::new(Form::Path(Written { subpaths })))
}

/// JSON a filter writes: text VectorCraft gave it, handed back as it was, or a value the filter made, kept as
/// it is and written once, when the output is. Copies share it.
#[derive(Clone, Debug)]
pub struct Json(Arc<Form>);

/// What a [`Json`] holds.
#[derive(Debug, Serialize)]
#[serde(untagged)]
enum Form {
    /// Text VectorCraft gave, written as it is.
    Given(Box<RawValue>),
    /// A value the filter made.
    Made(Value),
    /// An object of names and values: a record whose parameters a filter set.
    Fields(BTreeMap<String, Json>),
    /// A path's data ([`path_data`]).
    Path(Written),
    /// A stroke ([`stroke`]).
    Stroke(StrokeWritten),
}

impl Json {
    /// `text`, as VectorCraft gave it.
    fn given(text: &RawValue) -> Json {
        Json(Arc::new(Form::Given(text.to_owned())))
    }

    /// `value`, made by the filter.
    fn made(value: Value) -> Json {
        Json(Arc::new(Form::Made(value)))
    }

    /// Its names and values, each as it was; `None` when it isn't an object.
    fn fields(&self) -> Option<BTreeMap<String, Json>> {
        match &*self.0 {
            Form::Given(text) => {
                let fields: BTreeMap<String, Box<RawValue>> = serde_json::from_str(text.get()).ok()?;
                Some(fields.into_iter().map(|(key, text)| (key, Json(Arc::new(Form::Given(text))))).collect())
            }
            Form::Made(Value::Object(fields)) => Some(fields.iter().map(|(key, value)| (key.clone(), Json::made(value.clone()))).collect()),
            Form::Fields(fields) => Some(fields.clone()),
            Form::Made(_) | Form::Path(_) | Form::Stroke(_) => None,
        }
    }
}

impl Serialize for Json {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::value::to_raw_value;
    use stitchcraft_core::Budget;
    use stitchcraft_engine::design::Subpath;

    use super::*;
    use crate::document::stroke_style;
    use crate::wire::Paint;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// `json` as the output writes it.
    fn text(json: &Json) -> String {
        serde_json::to_string(json).unwrap()
    }

    /// What a filter is given for `objects`, with `context`.
    fn given(objects: &Value, context: &Value) -> Given {
        let input = serde_json::to_vec(&json!({ "objects": objects })).unwrap();
        read(&input, &serde_json::to_vec(&json!({"sheet": "TS-03", "_context": context})).unwrap()).unwrap()
    }

    #[test]
    fn a_filter_s_objects_and_context_read_as_vectorcraft_gives_them() {
        let path = json!({"subpaths": [{"anchors": [{"p": [0, 0]}, {"p": [72, 0]}]}]});
        let objects = json!([{"id": 4, "type": "path", "name": "Stem", "path": path, "effects": []}, {"id": 7, "type": "compound", "path": path}]);
        let read = given(&objects, &json!({"mode": "filter", "bounds": null, "artboard": [0, 0, 612, 792], "documentData": null}));
        assert_eq!(read.objects.iter().map(|o| (o.id, o.quoted_name())).collect::<Vec<_>>(), [(4, Some("\"Stem\"".to_string())), (7, None)]);
        // Effects from 0.15: none at all is a VectorCraft that gives none.
        assert_eq!(read.objects.iter().map(|o| o.effects().map(|e| e.len())).collect::<Vec<_>>(), [Some(0), None]);
        let centre = read.artboard_centre.unwrap();
        assert!((centre.x() - 107.95).abs() < 1e-9 && (centre.y() - 139.7).abs() < 1e-9, "{centre:?}");
        // `documentData` is there from 0.16, `null` until the filter keeps something.
        assert!(read.document_data);
        let older = given(&objects, &json!({"mode": "filter", "bounds": null, "artboard": null}));
        assert!(!older.document_data && older.artboard_centre.is_none());
        let line = read.objects[0].path(&mut Budget::DEFAULT.meter()).unwrap().unwrap();
        assert_eq!(line.subpaths[0].segments, [Segment::Line(p(25.4, 0.0))]);
        let nothing: Object = serde_json::from_value(json!({"id": 1})).unwrap();
        assert_eq!(nothing.path(&mut Budget::DEFAULT.meter()).unwrap(), Err("It draws nothing"));
    }

    #[test]
    fn req_vc_019_a_marker_given_to_a_filter_marks_the_middle_of_the_box_round_its_anchors() {
        let dot = json!({"subpaths": [{"anchors": [{"p": [0, 0], "out": [100, 100]}, {"p": [72, 36]}]}]});
        let marker: Object = serde_json::from_str(&json!({"id": 2, "name": "stitch:route-start", "path": dot}).to_string()).unwrap();
        let middle = marker.middle(&mut Budget::DEFAULT.meter()).unwrap().unwrap();
        assert!((middle.x() - 12.7).abs() < 1e-9 && (middle.y() - 6.35).abs() < 1e-9, "{middle:?}");
        let nothing: Object = serde_json::from_value(json!({"id": 1})).unwrap();
        assert_eq!(nothing.middle(&mut Budget::DEFAULT.meter()).unwrap(), None);
        assert!(marker.middle(&mut Budget { max_work: 0, ..Budget::DEFAULT }.meter()).is_err());
    }

    #[test]
    fn diag_sc_e0806_what_a_filter_cannot_read_is_refused() {
        let refused = |input: &str, params: &str| read(input.as_bytes(), params.as_bytes()).err().unwrap().to_string();
        let start = "error SC-E0806: What VectorCraft passed the filter does not read as its plug-in ABI v1 says.";
        assert!(refused(r#"{"objects": [{"type": "path"}]}"#, "{}").starts_with(&format!("{start} Its objects do not read: missing field `id`")));
        assert!(refused(r#"{"objects": []}"#, "7").starts_with(&format!("{start} Its parameters do not read: invalid type: integer `7`")));
    }

    #[test]
    fn an_object_s_colours_are_its_fills_and_then_its_strokes_and_a_gradient_has_none() {
        let solid = |r: f64, g: f64| json!({"type": "solid", "color": {"model": "rgb", "r": r, "g": g, "b": 0.0}});
        let read = given(
            &json!([
                {"id": 1, "fills": [solid(1.0, 0.0), {"type": "gradient"}], "strokes": [{"paint": solid(0.0, 1.0), "width": 1}, {"paint": null, "width": 1}]},
                {"id": 2, "fills": [{"type": "none"}, null], "strokes": [{"paint": solid(0.0, 1.0), "width": 1}]},
            ]),
            &json!({"mode": "filter", "bounds": null, "artboard": null}),
        );
        let [both, stroked] = read.objects.as_slice() else { panic!("{} objects", read.objects.len()) };
        assert_eq!((both.colors(), both.is_filled()), (vec![Rgb::new(255, 0, 0), Rgb::new(0, 255, 0)], true));
        assert_eq!((stroked.colors(), stroked.is_filled()), (vec![Rgb::new(0, 255, 0)], false));
    }

    /// A stroke as VectorCraft gives a filter one, of `paint`, `width` points wide.
    fn stroke_of(paint: &Value, width: f64) -> Value {
        json!({"paint": paint, "width": width, "join": "round", "cap": "square", "miterLimit": 10})
    }

    #[test]
    fn the_stroke_followed_is_the_topmost_that_paints_and_keeps_its_paint_as_given() {
        // A colour component VectorCraft wrote exactly, with as many digits as one has.
        let blue = r#"{"type":"solid","color":{"model":"rgb","r":0.10196078431372549,"g":0.3058823529411765,"b":0.611764705882353},"swatch":"Navy"}"#;
        let input = format!(
            r#"{{"objects": [{{"id": 3, "strokes": [{stroke}, {stroke}, {{"paint": null, "width": 5}}, {{"paint": {blue}, "width": 0}}]}}]}}"#,
            stroke = format!(r#"{{"paint": {blue}, "width": 8.5, "join": "round", "cap": "square", "miterLimit": 10}}"#),
        );
        let read = read(input.as_bytes(), br#"{"_context": {}}"#).unwrap();
        let followed = read.objects[0].stroke().unwrap();
        assert_eq!((followed.width, followed.join, followed.cap), (Mm::from_points(8.5).unwrap(), Join::Round, Cap::Square));
        // Given back thinner, its paint is the text VectorCraft gave, which keeps the swatch.
        let back: Value = serde_json::from_str(&text(&followed.as_wide_as(Mm::SVG_PX))).unwrap();
        assert!(text(&followed.as_wide_as(Mm::SVG_PX)).contains(blue));
        assert!(back["width"].as_f64().is_some_and(|width| (width - 0.75).abs() < 1e-12), "{back}");
        assert_eq!((back["join"].as_str(), back["cap"].as_str()), (Some("round"), Some("square")));
        // A stroke without paint, without width, or that doesn't read, is none.
        for strokes in [json!([{"paint": null, "width": 2}]), json!([stroke_of(&json!({"type": "none"}), 2.0)]), json!([3]), json!([])] {
            let object: Object = serde_json::from_value(json!({"id": 1, "strokes": strokes})).unwrap();
            assert!(object.stroke().is_none(), "{strokes}");
        }
    }

    #[test]
    fn a_stroke_written_reads_back_as_it_was() {
        let black = Json::made(json!({"type": "solid", "color": {"model": "rgb", "r": 0, "g": 0, "b": 0}}));
        for join in [Join::UNSET, Join::Miter { limit: 10.0 }, Join::Round, Join::Bevel] {
            for cap in [Cap::Butt, Cap::Round, Cap::Square] {
                let written: EffectStroke = serde_json::from_str(&text(&stroke(&black, Mm::new(3.0).unwrap(), join, cap))).unwrap();
                let (width, read_join, read_cap) = stroke_style(written.width, written.join.as_deref(), written.miter_limit, written.cap.as_deref());
                assert!(width.is_some_and(|width| (width.get() - 3.0).abs() < 1e-12), "{width:?}");
                assert_eq!((read_join, read_cap), (join, cap));
            }
        }
    }

    #[test]
    fn a_colour_written_reads_back_as_itself() {
        for color in [Rgb::new(0, 0, 0), Rgb::new(255, 255, 255), Rgb::new(26, 78, 156), Rgb::new(1, 254, 128)] {
            let paint: Paint = serde_json::from_str(&text(&solid(color))).unwrap();
            assert_eq!(paint.color.as_ref().and_then(color::rgb), Some(color));
        }
    }

    #[test]
    fn a_gradient_written_reads_back_where_it_was() {
        use stitchcraft_engine::design::GradientStop;
        let stops = vec![
            GradientStop { offset: 0.0, colour: Rgb::new(26, 78, 156), opacity: 1.0 },
            GradientStop { offset: 0.375, colour: Rgb::new(255, 255, 255), opacity: 0.0 },
            GradientStop { offset: 1.0, colour: Rgb::new(237, 23, 31), opacity: 0.5 },
        ];
        let written = Gradient { start: p(10.0, 95.5), end: p(37.25, 120.0), stops };
        let paint: Paint = serde_json::from_str(&text(&gradient(&written))).unwrap();
        let square = Path { subpaths: vec![Subpath { start: p(0.0, 0.0), segments: vec![Segment::Line(p(5.0, 5.0))], closed: true }] };
        let read = crate::gradient::linear(&paint, &square, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
        assert!(read.notes.is_empty(), "{:?}", read.notes);
        let read = read.gradient.unwrap();
        assert_eq!(read.stops, written.stops);
        for (a, b) in [(read.start, written.start), (read.end, written.end)] {
            assert!(a.distance(b) < 1e-12, "{a:?} {b:?}");
        }
    }

    #[test]
    fn records_are_handed_back_as_given_and_new_ones_are_stitchcraft_s() {
        let given = [
            r#"{"id":"plugin.dev.stitchcraft.satin","params":{"zigzag_spacing_mm":0.30000000000000004},"visible":false}"#,
            r#"{"id":"distort.roughen","params":{}}"#,
            "7",
        ];
        let object: Object = serde_json::from_str(&format!(r#"{{"id": 2, "effects": [{}]}}"#, given.join(","))).unwrap();
        let records = object.effects().unwrap();
        let read: Vec<(Option<Family>, bool, bool)> = records.iter().map(|r| (r.family(), r.is_stitchcraft(), r.visible)).collect();
        assert_eq!(read, [(Some(Family::Satin), true, false), (None, false, true), (None, false, true)]);
        for (record, text) in records.iter().zip(given) {
            assert_eq!(self::text(&record.json), text);
        }
        let new = Record::ours("fill", &Map::from_iter([("angle".to_string(), json!(30))]));
        assert_eq!((new.family(), new.visible), (Some(Family::Fill), true));
        assert_eq!(serde_json::from_str::<Value>(&text(&new.json)).unwrap(), json!({"id": "plugin.dev.stitchcraft.fill", "params": {"angle": 30}}));
        // Another StitchCraft effect, from a newer StitchCraft, is StitchCraft's, of no family.
        let other = Record::given(&to_raw_value(&json!({"id": "plugin.dev.stitchcraft.auto"})).unwrap());
        assert_eq!((other.family(), other.is_stitchcraft()), (None, true));
    }

    #[test]
    fn a_record_with_changed_parameters_keeps_the_rest_as_given() {
        let given =
            r#"{"id":"plugin.dev.stitchcraft.fill","params":{"angle":0.30000000000000004,"fill_method":"auto_fill"},"visible":false,"x":[1]}"#;
        let record = Record::given(&RawValue::from_string(given.to_string()).unwrap());
        let changed = record.with(&[("fill_method", json!("tartan_fill")), ("tartan", json!("{\"palette\": \"(#ff0000)/4\"}"))]);
        // The number is written as it was given, to the last digit, and the record stays off.
        let expected = r#"{"id":"plugin.dev.stitchcraft.fill","params":{"angle":0.30000000000000004,"fill_method":"tartan_fill","tartan":"{\"palette\": \"(#ff0000)/4\"}"},"visible":false,"x":[1]}"#;
        assert_eq!(text(&changed.json), expected);
        assert_eq!((changed.family(), changed.visible, changed.id.as_str()), (Some(Family::Fill), false, "plugin.dev.stitchcraft.fill"));
        // Parameters that aren't names and values, or none, are the changes alone.
        for given in [r#"{"id":"plugin.dev.stitchcraft.fill","params":7}"#, r#"{"id":"plugin.dev.stitchcraft.fill"}"#] {
            let record = Record::given(&RawValue::from_string(given.to_string()).unwrap());
            let changed = record.with(&[("fill_method", json!("tartan_fill"))]);
            assert_eq!(text(&changed.json), r#"{"id":"plugin.dev.stitchcraft.fill","params":{"fill_method":"tartan_fill"}}"#);
        }
    }

    #[test]
    fn a_record_made_or_changed_takes_more_changes_and_keeps_the_earlier_ones() {
        let ours = Record::ours("fill", &Map::from_iter([("angle".to_string(), json!(30.25)), ("row_spacing_mm".to_string(), json!(0.35))]));
        let once = ours.with(&[("angle", json!(45.5))]);
        let twice = once.with(&[("fill_method", json!("tartan_fill"))]);
        let expected = r#"{"id":"plugin.dev.stitchcraft.fill","params":{"angle":45.5,"fill_method":"tartan_fill","row_spacing_mm":0.35}}"#;
        assert_eq!(text(&twice.json), expected);
        assert_eq!((twice.family(), twice.visible), (Some(Family::Fill), true));
        assert_eq!(twice.settings().iter().collect::<Vec<_>>(), [("angle", "45.5"), ("fill_method", "tartan_fill"), ("row_spacing_mm", "0.35")]);
        // Only an object has names and values: a number, a path's data and a stroke have none.
        let line = Path { subpaths: vec![Subpath { start: p(1.5, 2.5), segments: vec![Segment::Line(p(7.5, 3.5))], closed: false }] };
        let stroked = stroke(&solid(Rgb::new(10, 20, 30)), Mm::new(1.5).unwrap(), Join::Round, Cap::Butt);
        for json in [Json::made(json!(7)), path_data(&line), stroked] {
            assert!(json.fields().is_none(), "{}", text(&json));
        }
        let fields = solid(Rgb::new(10, 20, 30)).fields().unwrap();
        assert_eq!(fields.keys().collect::<Vec<_>>(), ["color", "type"]);
    }

    #[test]
    fn a_record_s_settings_are_its_element_s_parameters_as_text() {
        let record = |json: Value| Record::given(&to_raw_value(&json).unwrap()).settings();
        let params = json!({"_context": {"item": "object"}, "push_compensation_mm": [-1, 0], "zigzag_spacing_mm": 0.4});
        let set = record(json!({"id": "plugin.dev.stitchcraft.satin", "params": params}));
        assert_eq!(set.iter().collect::<Vec<_>>(), [("push_compensation_mm", "-1 0"), ("zigzag_spacing_mm", "0.4")]);
        // Parameters that aren't names and values, or none, are no settings.
        assert_eq!(record(json!({"id": "plugin.dev.stitchcraft.satin", "params": 7})).iter().count(), 0);
        assert_eq!(record(json!({"id": "plugin.dev.stitchcraft.satin"})).iter().count(), 0);
    }

    /// `path` written, as the reader reads it back.
    fn round_trip(path: &Path) -> Path {
        let data: PathData = serde_json::from_str(&text(&path_data(path))).unwrap();
        geometry::path(&[&data], &mut Budget::DEFAULT.meter()).unwrap().unwrap()
    }

    /// Whether `a` and `b` are the same path, each point to within a millionth of a micrometre.
    fn alike(a: &Path, b: &Path) -> bool {
        let points = |path: &Path| path.subpaths.iter().map(|s| (s.closed, s.segments.len())).collect::<Vec<_>>();
        points(a) == points(b) && a.points().zip(b.points()).all(|(a, b)| a.distance(b) < 1e-9) && a.points().count() == b.points().count()
    }

    #[test]
    fn a_path_written_reads_back_as_it_was() {
        let line = Subpath { start: p(0.0, 0.0), segments: vec![Segment::Line(p(10.0, 0.0)), Segment::Line(p(10.0, 5.0))], closed: false };
        let (r, k) = (5.0, 4.0 / 3.0 * (std::f64::consts::SQRT_2 - 1.0) * 5.0);
        let quarters = [[(r, k), (k, r), (0.0, r)], [(-k, r), (-r, k), (-r, 0.0)], [(-r, -k), (-k, -r), (0.0, -r)], [(k, -r), (r, -k), (r, 0.0)]];
        let circle = Subpath {
            start: p(r, 0.0),
            segments: quarters
                .iter()
                .map(|[a, b, c]| Segment::Cubic(p(a.0 + 108.0, a.1 - 140.0), p(b.0 + 108.0, b.1 - 140.0), p(c.0 + 108.0, c.1 - 140.0)))
                .collect(),
            closed: true,
        };
        let circle = Subpath { start: p(r + 108.0, -140.0), ..circle };
        let path = Path { subpaths: vec![line, circle.clone()] };
        assert!(alike(&round_trip(&path), &path));
        // The circle is 4 anchors: the last one is the first, whose handle in it holds.
        let written: Value = serde_json::from_str(&text(&path_data(&Path { subpaths: vec![circle] }))).unwrap();
        let anchors = written["subpaths"][0]["anchors"].as_array().unwrap();
        assert_eq!((anchors.len(), written["subpaths"][0]["closed"].as_bool()), (4, Some(true)));
        assert!(anchors[0].get("in").is_some() && anchors[0].get("out").is_some());
        // A ring closed by VectorCraft's closing line reads back with that line as its last segment, to its
        // start; a quadratic curve as the cubic it is; and a subpath without segments isn't written.
        let ring = Subpath { start: p(0.0, 0.0), segments: vec![Segment::Line(p(4.0, 0.0)), Segment::Quad(p(6.0, 2.0), p(4.0, 4.0))], closed: true };
        let dot = Subpath { start: p(1.0, 1.0), segments: Vec::new(), closed: false };
        let read = round_trip(&Path { subpaths: vec![ring, dot] });
        let [read] = read.subpaths.as_slice() else { panic!("{read:?}") };
        let [Segment::Line(_), Segment::Cubic(c1, c2, end), Segment::Line(back)] = read.segments.as_slice() else { panic!("{read:?}") };
        assert!(c1.distance(p(4.0 + 4.0 / 3.0, 4.0 / 3.0)) < 1e-9 && c2.distance(p(4.0 + 4.0 / 3.0, 4.0 - 4.0 / 3.0)) < 1e-9, "{c1:?} {c2:?}");
        assert!(end.distance(p(4.0, 4.0)) < 1e-9 && back.distance(p(0.0, 0.0)) < 1e-9);
    }

    #[test]
    fn an_object_given_back_holds_only_what_changes() {
        let object: Object = serde_json::from_value(json!({"id": 12, "opacity": 0.5, "path": {"subpaths": []}})).unwrap();
        let line = Path { subpaths: vec![Subpath { start: p(0.0, 0.0), segments: vec![Segment::Line(p(25.4, 0.0))], closed: false }] };
        let red = solid(Rgb::new(255, 0, 0));
        let new = Out::default()
            .with_path(&line, true)
            .with_fill_rule(FillRule::EvenOdd)
            .with_fills(vec![red.clone()])
            .with_strokes(Vec::new())
            .with_effects(vec![Record::ours("fill", &Map::new())])
            .with_name("ts03:a".to_string())
            .with_opacity_of(&object);
        let out: Value = serde_json::from_slice(&output(&[Out::given(&object), new]).unwrap()).unwrap();
        let red: Value = serde_json::from_str(&text(&red)).unwrap();
        assert_eq!(
            out,
            json!({"objects": [
                {"id": 12},
                {"type": "compound", "name": "ts03:a", "path": {"subpaths": [{"closed": false, "anchors": [{"p": [0.0, 0.0]}, {"p": [72.0, 0.0]}]}]},
                 "fillRule": "evenodd", "fills": [red], "strokes": [], "effects": [{"id": "plugin.dev.stitchcraft.fill", "params": {}}], "opacity": 0.5}
            ]})
        );
    }
}
