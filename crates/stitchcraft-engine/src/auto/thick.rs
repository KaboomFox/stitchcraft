//! What planning says of a design that sews thick (`SC-W0913`, `REQ-AUTO-062`;
//! `docs/src/design/image-to-embroidery.md` › How thick a design sews).
//!
//! Automatic digitizing stacks thread on purpose: areas reach under their neighbours, a base layer lies
//! under them and an outline on their edges. The owner of a one-needle machine can't see from a picture
//! where that is too much for the needle, so the plan is measured once it is finished, as the machine
//! will sew it (`stitchcraft_plan::thickness`), and the warning names the thickest spot and what is
//! stacked there. The design is written all the same: the limits are starting values, and a design over
//! them may sew well. Only a design with an automatic shape is measured, by the limits of its lowest
//! one, as the base layer goes by that shape's settings.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::diag::called;
use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Fix, Meter, Point};
use stitchcraft_plan::thickness::{Layer, Limits, Measure, Over, Report, Spot, Thickness};
use stitchcraft_plan::{ElementRef, MachineProfile, StitchPlan};

use stitchcraft_params::ParamSet;

use super::cap::{self, Capped, Pull, Pullable};
use super::thin::{self, Thinned};
use super::{AutoParams, OVERLAP, STOP_JUMP, STOPS, THICK_CAP_FILLS, THICK_WARN_FILLS};
use crate::names::Names;

/// How many of the shapes stacked at the thickest spot the warning names at the most: those with the most
/// thread, as many as fit in [`WARNING_CHARS`].
const NAMED: usize = 3;

/// The most characters VectorCraft shows of one warning (`MAX_WARNING_CHARS` in its
/// `crates/plugins/src/export.rs`). It cuts a longer one there, in the middle of a word.
pub const WARNING_CHARS: usize = 500;

/// What to do about the warning. VectorCraft shows 500 characters of an export's warning, so the message
/// and this are kept short enough to be shown whole, the advice first.
const HINT: &str = "Sew a test piece of it first. `stitch preview --style thickness` draws the thick places.";

/// What the hint adds where a shape that leans to satin columns, as the logo style sets it, lays thread at
/// the thickest spot and the photo style would sew the design otherwise (`REQ-AUTO-169`): the logo style's
/// columns lie on each other there, and the photo style fills more of the design.
fn leaning_hint() -> String {
    let name = |fill_uneven: bool| super::style::other(fill_uneven).map_or("other", |preset| preset.name);
    let (logo, photo) = (name(true), name(false));
    format!(
        "{HINT} The {logo} style sews more of this design as satin columns, which lie on each other there: `--style {photo}` fills more of it, which often sews thinner."
    )
}

/// The names the warning gives the shapes by, and the elements whose shapes lean to satin columns
/// ([`leaning_hint`]).
pub(crate) type Told<'t> = (&'t Names, &'t BTreeSet<ElementId>);

/// The limits that `rules` set.
pub(crate) fn limits(rules: &AutoParams) -> Limits {
    Limits {
        warn_fills: rules.auto_thick_warn_fills,
        fail_fills: rules.auto_thick_fail_fills,
        warn_points: rules.auto_thick_warn_points,
        fail_points: rules.auto_thick_fail_points,
    }
}

/// What a design digitized automatically is held to: the limits of its thickness, the overlap of its areas
/// and the stops before its longest jumps, by its lowest automatic shape's settings. An expanded design keeps them as a design setting
/// ([`DesignSettings::cap`](crate::design::DesignSettings::cap)), by the names of the Auto effect's settings
/// ([`Held::KEYS`]), so that its parts are thinned, and its jumps stopped before, as the automatic design's were (`REQ-AUTO-143`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    /// The limits of its thickness.
    pub limits: Limits,
    /// How far an area reaches under its neighbours, in millimetres (`auto_overlap_mm`).
    pub overlap: f64,
    /// The most fills of thread a spot of a millimetre sews (`auto_thick_cap_fills`, `REQ-AUTO-099`).
    pub cap: f64,
    /// The shortest uncovered jump that a stop goes before, in millimetres (`auto_stop_jump_mm`, `REQ-AUTO-231`).
    pub stop_jump: f64,
    /// The most stops before jumps (`auto_stops`).
    pub stops: u32,
}

impl Held {
    /// The settings of the Auto effect that say what a design is held to, in the order [`Held::values`]
    /// gives them.
    pub const KEYS: [&str; 8] =
        [THICK_WARN_FILLS, "auto_thick_fail_fills", "auto_thick_warn_points", "auto_thick_fail_points", THICK_CAP_FILLS, OVERLAP, STOP_JUMP, STOPS];

    /// What `set` holds a design to: its settings among [`Held::KEYS`], read as the Auto effect reads them,
    /// each it leaves out at its default. The others are passed over. An error names each value that
    /// doesn't read.
    pub fn of(set: &ParamSet) -> Result<Held, Vec<Diagnostic>> {
        let own: ParamSet = set.iter().filter(|(key, _)| Held::KEYS.contains(key)).collect();
        AutoParams::from_set(&own).map(|read| held(&read.params))
    }

    /// Its values as a design keeps them, each with its key ([`Held::KEYS`]), written as the shortest
    /// decimals that read back as they are.
    pub fn values(&self) -> [(&'static str, String); 8] {
        let Limits { warn_fills, fail_fills, warn_points, fail_points } = self.limits;
        let [a, b, c, d, e, f, g, h] = Held::KEYS;
        [
            (a, warn_fills.to_string()),
            (b, fail_fills.to_string()),
            (c, warn_points.to_string()),
            (d, fail_points.to_string()),
            (e, self.cap.to_string()),
            (f, self.overlap.to_string()),
            (g, self.stop_jump.to_string()),
            (h, self.stops.to_string()),
        ]
    }
}

/// What `rules` hold a design to.
pub(crate) fn held(rules: &AutoParams) -> Held {
    Held {
        limits: limits(rules),
        overlap: rules.auto_overlap_mm.get(),
        cap: rules.auto_thick_cap_fills,
        stop_jump: rules.auto_stop_jump_mm.get(),
        stops: rules.auto_stops,
    }
}

/// The finished `plan` of a design digitized automatically, thinned where a spot sews above the cap
/// (`REQ-AUTO-074`, [`thin`]) and then capped there (`REQ-AUTO-100`, [`cap`]), and what is said of it: what
/// the pass and the cap took (`SC-I1119`) and how thick the plan sews (`SC-W0913`). It is measured once, with
/// `budget`'s work, and the pass and the cap have the work once more each. `base` names the base layer's
/// pieces, `made` the elements that digitizing made and the lettering it placed, whose needle points alone
/// the cap takes, `columns` the satin columns among them, whose top stitches it leaves (`REQ-AUTO-112`), and
/// `lettering` the lettering's columns, each with its pull (`REQ-AUTO-121`), and `pulls` the columns whose
/// crowded points the cap may pull in, each with its shares (`REQ-AUTO-171`); `profile` is the machine's,
/// whose stitches the pass keeps to. The warning names the shapes by `told`'s names, and says more of the
/// logo style where one of its leaning elements lies at the thickest spot.
// A call of its own, never inlined, so that `cargo xtask perf` counts it as a stage (`xtask/src/pictures.rs`):
// inlined, its work showed in no stage. It runs once a plan.
#[inline(never)]
pub(crate) fn finished(
    plan: &mut StitchPlan,
    held: &Held,
    (base, made, columns, lettering, pulls): Reach<'_>,
    profile: &MachineProfile,
    told_by: Told<'_>,
    budget: &Budget,
) -> (Vec<Diagnostic>, Option<Thickest>) {
    let mut meter = budget.meter();
    let mut said = Vec::new();
    let measured = Thickness::of(plan, &mut meter).map(|thickness| {
        thickness.map(|thickness| {
            if thickness.most(Measure::Fills).value <= held.cap {
                return thickness;
            }
            let refs = |of: &dyn Fn(&ElementId) -> bool| -> BTreeSet<ElementRef> {
                plan.elements.iter().enumerate().filter(|(_, id)| of(id)).filter_map(|(at, _)| ElementRef::from_index(at)).collect()
            };
            let (base, made, columns) = (refs(&|id| base.contains(id)), refs(&|id| made.contains(id)), refs(&|id| columns.contains(id)));
            let lettering: BTreeMap<ElementRef, Pull> =
                plan.elements.iter().enumerate().filter_map(|(at, id)| Some((ElementRef::from_index(at)?, *lettering.get(id)?))).collect();
            let pulls: BTreeMap<ElementRef, Pullable> =
                plan.elements.iter().enumerate().filter_map(|(at, id)| Some((ElementRef::from_index(at)?, pulls.get(id)?.clone()))).collect();
            let rules = thin::Rules {
                cap: held.cap,
                limit: held.limits.warn_fills,
                base: &base,
                columns: &columns,
                lettering: &lettering,
                pulls: &pulls,
                overlap: held.overlap,
                shortest: profile.min_stitch.get(),
                longest: profile.max_stitch.get(),
            };
            let (mut thinner, mut measure) = (plan.clone(), thickness.clone());
            let thinned = match thin::thinned(&mut thinner, &mut measure, &rules, &mut budget.meter()) {
                Ok(thinned) => thinned,
                Err(_) => {
                    said.push(Diagnostic::new(Code::AutoThinned, not_thinned(held.cap)));
                    return thickness;
                }
            };
            // The pass looks at a plan above the cap only, which this one is.
            let Some(thinned) = thinned else { return thickness };
            // The cap works on what the pass left, and keeps it when it runs out of work (`REQ-AUTO-101`).
            let (mut capped, mut kept) = (thinner.clone(), measure.clone());
            let outcome = cap::capped(&mut capped, &mut kept, &rules, &made, budget);
            let took = matches!(&outcome, Ok(Some(capped)) if capped.took());
            // What planning took, and what it left above the cap, is told whether or not it took anything:
            // the cap is what planning aims at, and the warning only what a person acts on (`REQ-AUTO-113`).
            said.push(note(&thinned, &outcome, held.cap));
            if took {
                (*plan, measure) = (capped, kept);
            } else if thinned.took() {
                *plan = thinner;
            } else {
                return thickness;
            }
            measure
        })
    });
    // The thickest spot of what comes back, as measured: the thickness guard needs no measure of its own
    // (`REQ-AUTO-189`).
    let fills = measured.as_ref().ok().and_then(Option::as_ref).map(|thickness| thickness.most(Measure::Fills).value);
    let over = measured.as_ref().ok().and_then(Option::as_ref).map(|thickness| over(thickness, aim(held.limits.warn_fills))).unwrap_or_default();
    let (warning, elements) = told(plan, measured, &held.limits, told_by, &mut meter);
    said.extend(warning);
    (said, fills.map(|fills| Thickest { fills, elements, over }))
}

/// The middles of the spots of `thickness` above `limit` fills. Few plans have any, and none but those is gone through.
fn over(thickness: &Thickness, limit: f64) -> Vec<Point> {
    if thickness.most(Measure::Fills).value <= limit {
        return Vec::new();
    }
    let spots = (0..thickness.values(Measure::Fills).len()).filter_map(|at| thickness.at_spot(Measure::Fills, at));
    spots.filter(|spot| spot.value > limit).map(|spot| spot.at).collect()
}

/// How far under the warning's limit a plan made again aims, in fills. The measure's windows lie half a millimetre apart,
/// so between 2 of them a spot sews more than either says: 0.22 more in the median of 84 plans of photos, 0.65 at the most.
const MARGIN: f64 = 0.25;

/// What a design is planned again to sew at the most, where the warning's limit is `limit` fills.
pub(crate) fn aim(limit: f64) -> f64 {
    limit - MARGIN
}

/// The thickest spot of a plan, as the cap at the end of planning measured it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Thickest {
    /// Its thread, in fills.
    pub(crate) fills: f64,
    /// The elements that lay thread there, when the plan warns of its thickness.
    pub(crate) elements: Vec<ElementId>,
    /// The middles of the spots above what planning again aims at ([`aim`]).
    pub(crate) over: Vec<Point>,
}

/// The elements the pass and the cap work with, by their ids: the base layer's pieces, the elements in the
/// cap's reach, the satin columns among them, the lettering's columns with their pull, and the columns whose
/// crowded points the cap may pull in ([`finished`]).
pub(crate) type Reach<'a> = (&'a [ElementId], &'a BTreeSet<ElementId>, &'a BTreeSet<ElementId>, &'a BTreeMap<ElementId, Pull>, &'a Pulls);

/// The satin columns whose crowded needle points the cap may pull in, by their ids, each with the shares of a
/// stitch they move in by, in turn (`REQ-AUTO-171`).
pub(crate) type Pulls = BTreeMap<ElementId, Pullable>;

/// What is said of how thick `plan` sews against the limits `held`, with nothing taken: a design whose
/// elements all sew by their own settings, a person's lettering among them (`REQ-AUTO-124`). It is measured
/// with `budget`'s work.
pub(crate) fn measured(plan: &StitchPlan, held: &Held, told_by: Told<'_>, budget: &Budget) -> Vec<Diagnostic> {
    let mut meter = budget.meter();
    let measured = Thickness::of(plan, &mut meter);
    told(plan, measured, &held.limits, told_by, &mut meter).0.into_iter().collect()
}

/// What a design holds to when no automatic shape gives its limits: the default settings of the rules
/// (`REQ-AUTO-119`, `REQ-AUTO-124`).
pub(crate) fn by_default() -> Option<Held> {
    AutoParams::from_set(&ParamSet::new()).ok().map(|read| held(&read.params))
}

/// What the note says when the pass ran out of work, for a cap of `cap` fills.
fn not_thinned(cap: f64) -> String {
    format!("No thread was taken from the spots above {cap} fills: the last pass needs more work than the budget allows.")
}

/// The note of what the pass took and what the cap took after it, or that the cap ran out of work, for a
/// cap of `cap` fills (`SC-I1119`).
fn note(thinned: &Thinned, capped: &Result<Option<Capped>, Exhausted>, cap: f64) -> Diagnostic {
    let place = |spot: &Spot| format!("({:.1}, {:.1})", spot.at.x(), spot.at.y());
    let pass = if thinned.took() { thin::kinds(thinned) } else { "nothing".to_string() };
    let (then, left, thickest) = match capped {
        Ok(Some(capped)) if capped.took() && capped.ran_out => {
            (format!(", and the cap {} before it ran out of work", cap::done(capped)), &capped.left, &capped.thickest)
        }
        Ok(Some(capped)) if capped.took() => (format!(", and the cap {}", cap::done(capped)), &capped.left, &capped.thickest),
        // A cap that ran out of work before it took any thread leaves the plan as the pass left it.
        Err(_) | Ok(Some(Capped { ran_out: true, .. })) => {
            (". The cap needs more work than the budget allows, and took nothing".to_string(), &thinned.left, &thinned.thickest)
        }
        Ok(_) => (String::new(), &thinned.left, &thinned.thickest),
    };
    let message = format!(
        "{:.1} mm² in {} sewed {cap} fills or more. The last pass took {pass} there{then}. Left: {:.1} mm² at {cap} fills or more, and the thickest spot, {:.1} fills at {} mm from the design's centre.",
        thinned.above.area,
        places(thinned.above.pieces),
        left.area,
        thickest.value,
        place(thickest),
    );
    Diagnostic::new(Code::AutoThinned, message)
}

/// What is said of how thick `plan` sews against `limits`, measured with `budget`'s work: the warning when
/// a place is at a warning's limit or over it, or when the plan could not be measured, and nothing of a
/// plan within its limits.
#[cfg(test)]
pub(crate) fn said(plan: &StitchPlan, limits: &Limits, budget: &Budget) -> Option<Diagnostic> {
    let mut meter = budget.meter();
    let measured = Thickness::of(plan, &mut meter);
    told(plan, measured, limits, (&Names::default(), &BTreeSet::new()), &mut meter).0
}

/// What is said of `plan`, `measured`, against `limits`, the report made with `meter`'s work, its shapes
/// named by `names`, and the logo style named where one of `leaning` lays thread at the thickest spot; and the
/// elements that lay thread at that spot, when the warning is said.
fn told(
    plan: &StitchPlan,
    measured: Result<Option<Thickness>, Exhausted>,
    limits: &Limits,
    (names, leaning): Told<'_>,
    meter: &mut Meter,
) -> (Option<Diagnostic>, Vec<ElementId>) {
    let mut on = Vec::new();
    let measured = measured.and_then(|thickness| thickness.map(|thickness| thickness.report(plan, limits, meter)).transpose());
    let (message, hint) = match measured {
        Ok(Some(report)) if report.warns() => {
            // A layer of the stack lays thread at the spot: the stack holds no layer without any.
            let leans = |layer: &Layer| layer.element.and_then(|element| plan.elements.get(element.index())).is_some_and(|id| leaning.contains(id));
            on.extend(report.stack.iter().filter_map(|layer| plan.elements.get(layer.element?.index()).cloned()));
            let hint = if report.stack.iter().any(leans) { leaning_hint() } else { HINT.to_string() };
            (fitted(&|named| message(plan, &report, limits, names, named), &hint, WARNING_CHARS), hint)
        }
        Ok(_) => return (None, on),
        Err(_) => (
            "How thick the design sews was not measured: it is larger than 500 mm, or measuring it needs more work than the budget allows."
                .to_string(),
            HINT.to_string(),
        ),
    };
    (Some(Diagnostic::new(Code::AutoThick, message).with_fix(Fix::Hint(hint))), on)
}

/// The warning's message that `make` makes naming as many stacked shapes as it is given, from [`NAMED`] down:
/// the first whose line, with its `hint`, has `most` characters or fewer, or else the one naming 1. Names as
/// long as the machine's threads have can make a line of 3 too long for VectorCraft.
fn fitted(make: &dyn Fn(usize) -> String, hint: &str, most: usize) -> String {
    let fits =
        |message: &String| Diagnostic::new(Code::AutoThick, message.clone()).with_fix(Fix::Hint(hint.to_string())).one_line().chars().count() <= most;
    (2..=NAMED).rev().map(make).find(fits).unwrap_or_else(|| make(1))
}

/// The warning's message for `report` of `plan`, against the limits a person acts on: the cap is told by
/// `SC-I1119` (`REQ-AUTO-113`). A place is given from the design's centre, x to the right and y down, as the
/// plan has it, and `named` of the shapes stacked there by `names`.
fn message(plan: &StitchPlan, report: &Report, limits: &Limits, names: &Names, named: usize) -> String {
    let place = |spot: &Spot| format!("({:.1}, {:.1})", spot.at.x(), spot.at.y());
    let areas = |over: &Over, failing: &Over| (format!("{:.1} mm² in {}", over.area, places(over.pieces)), format!("{:.1} mm² of it", failing.area));
    let (thick, failing) = areas(&report.thick, &report.failing);
    let (dense, pierced) = areas(&report.dense, &report.pierced);
    format!(
        "Thread is up to {:.1} fills thick at {} mm from the design's centre: {}. {thick} has {} fills or more, {failing} {} or more. Needle points: up to {:.0} per mm² at {}, {dense} at {} or more, {pierced} at {} or more.",
        report.fills.value,
        place(&report.fills),
        stacked(plan, &report.stack, names, named),
        limits.warn_fills,
        limits.fail_fills.max(limits.warn_fills),
        report.points.value,
        place(&report.points),
        limits.warn_points,
        limits.fail_points.max(limits.warn_points),
    )
}

/// `count` places, in words.
pub(super) fn places(count: usize) -> String {
    if count == 1 { "1 place".to_string() } else { format!("{count} places") }
}

/// The `named` layers of `stack` with the most thread, the most first: each element's shape's name by
/// `names` and its id in brackets ([`called`]), its thread and its fills, and how many others lie there.
fn stacked(plan: &StitchPlan, stack: &[Layer], names: &Names, named: usize) -> String {
    let mut layers: Vec<&Layer> = stack.iter().collect();
    layers.sort_by(|a, b| (b.top + b.under).total_cmp(&(a.top + a.under)));
    let name = |layer: &&Layer| {
        let id = layer
            .element
            .and_then(|element| plan.elements.get(element.index()))
            .map_or_else(|| "stitches of no shape".to_string(), |id| format!("({})", called(names.name_of(id.as_str()), id)));
        let thread = plan.blocks.get(layer.block).map(|block| block.thread.color.to_string()).unwrap_or_default();
        format!("{id} {thread} {:.1}", layer.top + layer.under)
    };
    let others = layers.len().saturating_sub(named);
    let named: Vec<String> = layers.iter().take(named).map(name).collect();
    if others == 0 { named.join(", ") } else { format!("{} and {others} more", named.join(", ")) }
}

mod under;
pub(crate) use under::under;

#[cfg(test)]
mod tests {
    use stitchcraft_core::{ElementId, Point};
    use stitchcraft_plan::{PlanBuilder, Provenance, Rgb, Role, Thread};

    use super::*;

    #[test]
    fn diag_sc_i1119_says_what_the_cap_took_before_it_ran_out_and_that_it_took_nothing_when_it_ran_out_first() {
        let spot = Spot { value: 5.0, at: Point::ORIGIN };
        let thinned = Thinned { taken: [0.0; 4], times: [0; 4], above: Over::default(), left: Over::default(), thickest: spot };
        let said = |times: usize, ran_out: bool| {
            let capped =
                Capped { taken: [0.5, 0.0, 0.0, 0.0], times: [times, 0, 0, 0], left: Over::default(), thickest: spot, ran_out, pulled: [0; 2] };
            note(&thinned, &Ok(Some(capped)), 4.0).message
        };
        let (out, whole, nothing, none) = (said(1, true), said(1, false), said(0, true), said(0, false));
        assert!(out.contains(", and the cap took 0.5 mm of underlay and travel in 1 place before it ran out of work."), "{out}");
        assert!(whole.contains(", and the cap took 0.5 mm of underlay and travel in 1 place.") && !whole.contains("ran out"), "{whole}");
        assert!(nothing.contains("The cap needs more work than the budget allows, and took nothing.") && !nothing.contains("cap took"), "{nothing}");
        assert!(!none.contains("cap") && !none.contains("ran out"), "{none}");
    }

    /// A plan of the square from (0, 0) to (10, 10) sewn `layers` times in a fill's rows, 0.25 mm apart, each
    /// time by an element of its own in a block of its own, after `under` such layers of no element.
    fn plan(layers: u8, under: u8) -> StitchPlan {
        let mut builder = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
        for layer in 0..under + layers {
            let element = (layer >= under).then(|| builder.element(ElementId::new(format!("s{layer}")).unwrap()).unwrap());
            for row in 0..41 {
                let ends = if row % 2 == 0 { [0.0, 10.0] } else { [10.0, 0.0] };
                for x in ends {
                    let origin = element.map_or(Provenance::plan(Role::Travel), |element| Provenance::new(element, Role::Top));
                    builder.stitch(Point::new(x, f64::from(row) * stitchcraft_plan::thickness::ROWS).unwrap(), origin);
                }
            }
            builder.change_thread(Thread::new(Rgb::new(layer + 1, 0, 0)));
        }
        builder.finish()
    }

    #[test]
    fn req_auto_062_the_limits_are_the_settings_of_the_lowest_automatic_shape() {
        assert_eq!(limits(&AutoParams::defaults()), Limits::DEFAULT);
        // A fill is one whose rows lie as far apart as a fill's by default.
        let spacing = crate::generators::tatami::TatamiParams::SPECS.iter().find(|spec| spec.key == "row_spacing_mm").unwrap();
        assert_eq!(spacing.default.parse(), Ok(stitchcraft_plan::thickness::ROWS));
        let set =
            [("auto_thick_warn_fills", "2.5"), ("auto_thick_fail_fills", "4"), ("auto_thick_warn_points", "7"), ("auto_thick_fail_points", "9")];
        let rules = AutoParams::from_set(&set.into_iter().collect()).unwrap().params;
        assert_eq!(limits(&rules), Limits { warn_fills: 2.5, fail_fills: 4.0, warn_points: 7.0, fail_points: 9.0 });
    }

    #[test]
    fn req_auto_248_a_plan_again_aims_a_quarter_of_a_fill_under_the_limit() {
        assert_eq!((aim(4.0), aim(2.5)), (3.75, 2.25));
    }

    #[test]
    fn req_auto_244_the_spots_over_a_limit_are_those_that_sew_more_than_it() {
        let thickness = Thickness::of(&plan(3, 0), &mut Budget::DEFAULT.meter()).unwrap().unwrap();
        let values = thickness.values(Measure::Fills);
        let most = thickness.most(Measure::Fills);
        // Of the values there are, one in the middle as the limit: the spots of just that value are not over it.
        let mut limits: Vec<f64> = values.to_vec();
        limits.sort_by(f64::total_cmp);
        let limit = limits[limits.len() / 2];
        let spots = over(&thickness, limit);
        let more = values.iter().filter(|value| **value > limit).count();
        assert!(more > 0 && values.iter().any(|value| *value < limit));
        assert_eq!(spots.len(), more);
        assert!(spots.iter().all(|spot| thickness.at(Measure::Fills, *spot) > limit) && spots.contains(&most.at));
        assert_eq!(over(&thickness, most.value), []);
    }

    /// The default of the automatic setting `key`, as the settings' reference states it.
    fn default_of(key: &str) -> &'static str {
        AutoParams::SPECS.iter().find(|spec| spec.key == key).unwrap().default
    }

    #[test]
    fn req_auto_062_the_warnings_setting_states_the_rows_of_a_fill_that_the_measure_counts_in() {
        let spec = AutoParams::SPECS.iter().find(|spec| spec.key == "auto_thick_warn_fills").unwrap();
        let help = spec.help().replace('\n', " ");
        let rows = format!("A fill is what rows {} mm apart lay", stitchcraft_plan::thickness::ROWS);
        assert!(help.contains(&rows), "{rows:?} is not in {help:?}");
    }

    #[test]
    fn the_explanation_of_sc_w0913_states_the_unit_and_the_limits_that_planning_measures_with() {
        // The limits the explanation names are the settings' defaults, which are the measure's own
        // (`req_auto_062_the_limits_are_the_settings_of_the_lowest_automatic_shape`).
        let text = Code::AutoThick.explanation().replace('\n', " ");
        let stated = [
            format!("a fill with rows {} mm apart", stitchcraft_plan::thickness::ROWS),
            format!("{} fills or more (`auto_thick_warn_fills`)", default_of("auto_thick_warn_fills")),
            format!("{} needle points or more", default_of("auto_thick_warn_points")),
            format!("{} fills (`auto_thick_fail_fills`)", default_of("auto_thick_fail_fills")),
            format!("{} needle points (`auto_thick_fail_points`)", default_of("auto_thick_fail_points")),
            format!("the cap, {} fills (`auto_thick_cap_fills`)", default_of("auto_thick_cap_fills")),
        ];
        for stated in stated {
            assert!(text.contains(&stated), "{stated:?} is not in {text:?}");
        }
    }

    #[test]
    fn req_auto_062_3_fills_never_warn_and_4_do() {
        // The rows' ends of these squares lie 2 to a row along 2 sides, which no fill sews: the cases of
        // the needle points are those of the plan's measure.
        let limits = Limits { warn_points: 99.0, fail_points: 99.0, ..Limits::DEFAULT };
        assert_eq!(said(&plan(3, 0), &limits, &Budget::DEFAULT), None);
        assert_eq!(said(&plan(1, 0), &Limits::DEFAULT, &Budget { max_work: 100_000, ..Budget::DEFAULT }), None);
        // 4 fills measure 4 but for a rounding, so the case sews 5.
        let warned = said(&plan(5, 0), &limits, &Budget::DEFAULT).unwrap();
        assert_eq!((warned.code, warned.element, warned.at), (Code::AutoThick, None, None));
        assert!(matches!(&warned.fix, Some(Fix::Hint(hint)) if hint.contains("stitch preview --style thickness")));
        // A plan without a stitch has nothing to say.
        assert_eq!(said(&StitchPlan::default(), &limits, &Budget::DEFAULT), None);
    }

    #[test]
    fn req_auto_169_the_hint_names_the_photo_style_where_a_leaning_shape_lies_at_the_thickest_spot() {
        let limits = Limits { warn_fills: 3.0, fail_fills: 4.5, warn_points: 12.0, fail_points: 16.0 };
        let plan = plan(4, 1);
        let hint = |leaning: &[&str]| {
            let leaning: BTreeSet<ElementId> = leaning.iter().map(|id| ElementId::new(*id).unwrap()).collect();
            let mut meter = Budget::DEFAULT.meter();
            let measured = Thickness::of(&plan, &mut meter);
            let warned = told(&plan, measured, &limits, (&Names::default(), &leaning), &mut meter).0.unwrap();
            let Some(Fix::Hint(hint)) = warned.fix else { return String::new() };
            hint
        };
        let named = format!(
            "{HINT} The logo style sews more of this design as satin columns, which lie on each other there: `--style photo` fills more of it, which often sews thinner."
        );
        assert_eq!(hint(&["s2"]), named);
        assert_eq!(leaning_hint(), named);
        // A leaning shape elsewhere, or none, leaves the hint as it is.
        assert_eq!(hint(&["s9"]), HINT);
        assert_eq!(hint(&[]), HINT);
    }

    #[test]
    fn diag_sc_w0913_gives_the_most_of_each_measure_and_what_is_stacked() {
        let limits = Limits { warn_fills: 3.0, fail_fills: 4.5, warn_points: 12.0, fail_points: 16.0 };
        let warned = said(&plan(4, 1), &limits, &Budget::DEFAULT).unwrap();
        assert_eq!(warned.message, EXPECTED, "{}", warned.message);
        // VectorCraft shows 500 characters of a warning. With ids as long as a traced picture's shapes have,
        // names as long as the machine's thread names make them, coordinates and areas of 5 figures and the
        // hint, the line has fewer.
        let long = EXPECTED.replace("(s1)", "(vc:1234:fill#2~2)").replace("(s2)", "(vc:1234:fill#2~3)");
        let long = long.replace("stitches of no shape", "(vc:1234:fill#2~4)");
        let long = long.replace("(9.5, 9.5)", "(-123.4, -123.4)").replace("(10.5, 9.5)", "(-123.4, -123.4)").replace("2 more", "12 more");
        let line = Diagnostic { message: long.clone(), ..warned.clone() }.one_line();
        assert!(line.ends_with(HINT) && line.chars().count() <= WARNING_CHARS, "{}: {line}", line.chars().count());
        // With names, as many shapes are named as fit, and 1 when even 2 don't.
        let named = |n: u8| format!("(\"Column 12, Wisteria Violet\", vc:1234:fill#2~{n})");
        let make = |shown: usize| {
            let shapes: Vec<String> = (2..2 + shown).map(|n| named(u8::try_from(n).unwrap())).collect();
            let more = 14 - shown;
            long.replacen(
                "(vc:1234:fill#2~2) #010000 1.1, (vc:1234:fill#2~3) #020000 1.1 and 12 more",
                &format!("{} and {more} more", shapes.join(", ")),
                1,
            )
        };
        let fit = |most: usize| fitted(&make, HINT, most).matches("Wisteria").count();
        let length = |shown: usize| Diagnostic { message: make(shown), ..warned.clone() }.one_line().chars().count();
        assert_eq!([fit(length(3)), fit(length(3) - 1), fit(length(2)), fit(length(2) - 1), fit(0)], [3, 2, 2, 1, 1]);
        // 3 names of the machine's longest thread name make a line too long to show whole.
        assert!(length(2) < length(3) && length(3) > WARNING_CHARS, "{}", length(3));
    }

    #[test]
    fn req_auto_113_the_warning_never_names_the_cap() {
        // 5 fills, above the cap of 3 and at the warning's limit: the warning gives the limits a person acts on,
        // and `SC-I1119` what is left above the cap.
        let mut sewn = plan(4, 1);
        let held = Held { limits: Limits::DEFAULT, overlap: 1.0, cap: 3.0, ..by_default().unwrap() };
        let (said, _) = finished(
            &mut sewn,
            &held,
            (&[], &BTreeSet::new(), &BTreeSet::new(), &BTreeMap::new(), &BTreeMap::new()),
            stitchcraft_plan::profiles::REFERENCE,
            (&Names::default(), &BTreeSet::new()),
            &Budget::DEFAULT,
        );
        let codes: Vec<Code> = said.iter().map(|said| said.code).collect();
        assert_eq!(codes, [Code::AutoThinned, Code::AutoThick]);
        assert!(said[0].message.contains("Left: ") && said[0].message.contains(" at 3 fills or more"), "{}", said[0].message);
        assert!(!said[1].message.contains("cap"), "{}", said[1].message);
    }

    /// The message of 4 squares on a layer of no shape: a corner where the rows turn is thickest.
    const EXPECTED: &str = "Thread is up to 5.3 fills thick at (9.5, 9.5) mm from the design's centre: stitches of no shape #000000 1.1, (s1) #010000 1.1, (s2) #020000 1.1 and 2 more. 109.2 mm² in 1 place has 3 fills or more, 90.2 mm² of it 4.5 or more. Needle points: up to 20 per mm² at (10.5, 9.5), 20.0 mm² in 2 places at 12 or more, 18.5 mm² of it at 16 or more.";

    #[test]
    fn diag_sc_w0913_says_when_the_design_was_not_measured() {
        // Without the work to measure it, and when it is too large.
        for (plan, budget) in [(plan(4, 0), Budget { max_work: 1_000, ..Budget::DEFAULT }), (wide(), Budget::DEFAULT)] {
            let warned = said(&plan, &Limits::DEFAULT, &budget).unwrap();
            assert!(warned.code == Code::AutoThick && warned.message.starts_with("How thick the design sews was not measured"), "{warned:?}");
        }
    }

    #[test]
    fn req_auto_074_a_pass_that_takes_nothing_says_what_is_left_and_one_out_of_work_says_so() {
        let held = Held { limits: Limits::DEFAULT, overlap: 1.0, cap: 4.0, ..by_default().unwrap() };
        let profile = stitchcraft_plan::profiles::REFERENCE;
        // 5 squares of rows of no shape, which no shape hides: the pass looks and takes nothing. SC-I1119 says
        // what is left above the cap (`REQ-AUTO-113`), and SC-W0913 that it sews thick.
        let sewn = plan(0, 5);
        let mut kept = sewn.clone();
        let codes = |said: &[Diagnostic]| said.iter().map(|said| said.code).collect::<Vec<_>>();
        assert_eq!(
            codes(
                &finished(
                    &mut kept,
                    &held,
                    (&[], &BTreeSet::new(), &BTreeSet::new(), &BTreeMap::new(), &BTreeMap::new()),
                    profile,
                    (&Names::default(), &BTreeSet::new()),
                    &Budget::DEFAULT
                )
                .0
            ),
            [Code::AutoThinned, Code::AutoThick]
        );
        assert_eq!(kept, sewn);
        // A plan within the cap is not gone through, and 2 fills say nothing.
        let (within, mut kept) = (plan(0, 2), plan(0, 2));
        assert!(
            finished(
                &mut kept,
                &held,
                (&[], &BTreeSet::new(), &BTreeSet::new(), &BTreeMap::new(), &BTreeMap::new()),
                profile,
                (&Names::default(), &BTreeSet::new()),
                &Budget::DEFAULT
            )
            .0
            .is_empty()
        );
        assert_eq!(kept, within);
        // With the work to measure it and not to thin it, the plan stays as it is, and SC-I1119 says so.
        let used = |work: &dyn Fn(&mut Meter) -> bool| {
            let mut meter = Budget::DEFAULT.meter();
            assert!(work(&mut meter));
            Budget::DEFAULT.max_work - meter.work_left()
        };
        let measure = used(&|meter| Thickness::of(&sewn, meter).is_ok());
        let thickness = Thickness::of(&sewn, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
        let base = BTreeSet::new();
        let rules = thin::Rules {
            cap: 4.0,
            limit: 4.0,
            base: &base,
            columns: &base,
            lettering: &BTreeMap::new(),
            pulls: &BTreeMap::new(),
            overlap: 1.0,
            shortest: 0.3,
            longest: 12.1,
        };
        let pass = used(&|meter| thin::thinned(&mut sewn.clone(), &mut thickness.clone(), &rules, meter).is_ok());
        assert!(pass > measure, "{pass} {measure}");
        let budget = Budget { max_work: measure, ..Budget::DEFAULT };
        let mut kept = sewn.clone();
        let (said, _) = finished(
            &mut kept,
            &held,
            (&[], &BTreeSet::new(), &BTreeSet::new(), &BTreeMap::new(), &BTreeMap::new()),
            profile,
            (&Names::default(), &BTreeSet::new()),
            &budget,
        );
        assert_eq!(
            said.first().map(|said| (said.code, said.message.as_str())),
            Some((Code::AutoThinned, "No thread was taken from the spots above 4 fills: the last pass needs more work than the budget allows.")),
            "{said:?}"
        );
        assert_eq!(kept, sewn);
    }

    /// A plan of one stitch 600 mm long and another across it.
    fn wide() -> StitchPlan {
        let mut builder = PlanBuilder::new(Thread::new(Rgb::new(0, 0, 0)));
        for (x, y) in [(0.0, 0.0), (600.0, 0.0), (600.0, 600.0)] {
            builder.stitch(Point::new(x, y).unwrap(), Provenance::plan(Role::Top));
        }
        builder.finish()
    }

    #[test]
    fn the_message_of_sc_w0913_names_the_3_shapes_with_the_most_thread() {
        let plan = plan(2, 0);
        let layer = |block, element, top, under| Layer { block, element: stitchcraft_plan::ElementRef::from_index(element), top, under };
        let stack = [layer(0, 0, 0.5, 0.25), layer(1, 1, 1.5, 0.0), layer(1, 0, 0.0, 1.0), layer(7, 9, 0.25, 0.0)];
        let names = Names::default();
        assert_eq!(stacked(&plan, &stack[..1], &names, NAMED), "(s0) #000000 0.8");
        assert_eq!(stacked(&plan, &stack[..3], &names, NAMED), "(s1) #010000 1.5, (s0) #010000 1.0, (s0) #000000 0.8");
        assert_eq!(stacked(&plan, &stack, &names, NAMED), "(s1) #010000 1.5, (s0) #010000 1.0, (s0) #000000 0.8 and 1 more");
        assert_eq!(stacked(&plan, &stack[3..], &names, NAMED), "stitches of no shape  0.2");
        // A shape with a name is named before its id (`REQ-AUTO-127`).
        let names = crate::names::tests::one("s1");
        let name = names.name_of("s1").unwrap();
        assert_eq!(stacked(&plan, &stack[1..2], &names, NAMED), format!("({name:?}, s1) #010000 1.5"));
        assert_eq!((places(0), places(1), places(2)), ("0 places".to_string(), "1 place".to_string(), "2 places".to_string()));
    }
}
