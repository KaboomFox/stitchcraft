//! The quality section of `stitch inspect` (`REQ-FMT-013`): what a machine file sews, judged from its
//! stitches alone, so that a file from another program and StitchCraft's own are judged alike.
//!
//! **Why only the stitches.** A machine file keeps no shapes, roles or settings, so nothing here may ask
//! for them: a lock is not marked, an underlay is a stitch like any other. Each fact is counted from the
//! plan the reader makes of the file, and the same function counts a plan StitchCraft made before it was
//! written. The conformance suite compares the 2 for every golden file (`REQ-FMT-014`), so a writer, a
//! reader or a measure that drifts fails there.
//!
//! **No number of our own.** Every value a fact is judged against comes from a machine profile or from a
//! registered parameter's default, and the output names it: the profile's shortest and longest stitch, the
//! thickness limit `auto_thick_warn_fills` and the cap's level `auto_thick_cap_fills`, and the collapse
//! length `collapse_len_mm`, below which StitchCraft sews a move on rather than jumping. Thickness is the
//! engine's own measure ([`Thickness`]), imported, not copied. The one count by a fixed length, stitches
//! shorter than 1 mm, judges nothing: it is a bucket of the distribution, the same for every file.
//!
//! **The thickness measure moves with its grid** (roadmap finding 13). Its cells are 0.5 mm across and
//! laid from the first needle point, so the same stitches shifted by a fraction of a cell read up to about
//! half a fill differently at their thickest spot. 2 files are compared by their thickest spots only to
//! within that.

use serde_json::{Value, json};
use std::borrow::Cow;
use stitchcraft_core::{Exhausted, Meter, Point, Rect};
use stitchcraft_engine::auto::{AutoParams, THICK_CAP_FILLS, THICK_WARN_FILLS};
use stitchcraft_engine::design::{DesignSettings, SETTINGS};
use stitchcraft_plan::invariants::LOCK_MIN_STITCH;
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{MachineProfile, PlanStats, StitchKind, StitchPlan, profiles};

/// The length below which a stitch is counted as shorter than 1 mm, a bucket of the distribution.
pub const SHORT_MM: f64 = 1.0;

/// The key of the design setting [`Judge::collapse`] comes from.
pub const COLLAPSE_KEY: &str = "collapse_len_mm";

/// How far 2 lengths may differ and count as the same: a stitch exactly at a profile's limit is within it.
const SAME: f64 = 1e-9;

/// The registered values a file is judged against, each the default of the parameter it is named by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Judge {
    /// The warning's limit of thread on a spot, in fills ([`THICK_WARN_FILLS`]).
    pub limit: f64,
    /// The cap's level, in fills ([`THICK_CAP_FILLS`]).
    pub cap: f64,
    /// The collapse length, in millimetres ([`COLLAPSE_KEY`]).
    pub collapse: f64,
}

impl Judge {
    /// The registered defaults; `None` only if the registry lost one of the 2 thickness parameters, or its
    /// default stopped reading as a number, or the design settings lost the collapse length.
    pub fn defaults() -> Option<Judge> {
        let default = |key: &str| AutoParams::SPECS.iter().find(|spec| spec.key == key).and_then(|spec| spec.default.parse::<f64>().ok());
        let collapse = SETTINGS.iter().find(|setting| setting.name == COLLAPSE_KEY)?.get(&DesignSettings::default());
        Some(Judge { limit: default(THICK_WARN_FILLS)?, cap: default(THICK_CAP_FILLS)?, collapse: collapse.get() })
    }
}

/// The lengths of the stitches that lay thread.
#[derive(Clone, Debug, PartialEq)]
pub struct Lengths {
    /// Every stitch that lays thread between 2 needle holes, those in place among them.
    pub count: usize,
    /// Those that don't move: the needle goes down where it came up.
    pub in_place: usize,
    /// The shortest of those that move.
    pub shortest: f64,
    /// The median of those that move: the lower middle one when there are an even number.
    pub median: f64,
    /// The 95th percentile of those that move, by nearest rank: 95 % of them are this long or shorter.
    pub p95: f64,
    /// The longest.
    pub longest: f64,
    /// Those that move less than [`SHORT_MM`].
    pub under_1mm: usize,
}

/// The stitches outside a profile's limits.
#[derive(Clone, Debug, PartialEq)]
pub struct Outside {
    /// The profile's id.
    pub profile: Cow<'static, str>,
    /// Its shortest stitch, in millimetres.
    pub min: f64,
    /// Its longest stitch, in millimetres.
    pub max: f64,
    /// Stitches that move but less than `min`.
    pub shorter: usize,
    /// Of those, the ones [`LOCK_MIN_STITCH`] or longer, as a lock stitch may be: a file doesn't mark its
    /// locks.
    pub lock_sized: usize,
    /// Stitches longer than `max`.
    pub longer: usize,
}

/// The moves the frame makes without sewing: each run of jumps and the commands among them, from where the
/// needle was before it to where the last one ends.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Travel {
    /// How many runs of jumps.
    pub moves: usize,
    /// Their lengths added, in millimetres, each measured straight.
    pub total: f64,
    /// The longest, in millimetres.
    pub longest: f64,
    /// Those no longer than the collapse length ([`Judge::collapse`]), which StitchCraft sews on, the
    /// moves that go nowhere among them.
    pub within_collapse: usize,
    /// Those that end where they start: a machine file keeps such a jump only to carry a command.
    pub nowhere: usize,
}

/// The engine's thickness measure of the stitches.
#[derive(Clone, Debug, PartialEq)]
pub struct Thick {
    /// The thread at the thickest spot, in fills.
    pub thickest: f64,
    /// Where it is.
    pub at: Point,
    /// The area at the limit ([`Judge::limit`]) or above, in pieces of a square millimetre or more, as the
    /// engine's warning counts it, in mm².
    pub area: f64,
    /// How many such pieces.
    pub pieces: usize,
    /// Of the spots with thread, the share at the cap's level ([`Judge::cap`]) or above, from 0 to 1.
    pub share_at_cap: f64,
}

/// The quality section: what [`Quality::of`] finds in a plan read from a machine file, or made by the
/// engine.
#[derive(Clone, Debug, PartialEq)]
pub struct Quality {
    /// The plan's counts: stitches, jumps, trims, stops and colour changes, as `PlanStats` counts entries.
    pub stats: PlanStats,
    /// The box round every position; `None` for a plan without entries.
    pub extent: Option<Rect>,
    /// The lengths; `None` when no stitch lays thread.
    pub lengths: Option<Lengths>,
    /// What a profile's limits say of them, when one was given and a stitch lays thread.
    pub outside: Option<Outside>,
    /// The moves without sewing.
    pub travel: Travel,
    /// The thickness; `None` when no stitch lays thread.
    pub thick: Option<Thick>,
    /// The built-in profiles whose hoop holds the design, by id.
    pub hoops: Vec<&'static str>,
}

impl Quality {
    /// Judges `plan` by `judge`, and by `profile`'s limits when one is given. The work is the thickness
    /// measure's and a unit for each entry and each stitch.
    pub fn of(plan: &StitchPlan, profile: Option<&MachineProfile>, judge: &Judge, meter: &mut Meter) -> Result<Quality, Exhausted> {
        let sewn = plan.sewn_stitches();
        meter.charge(units(sewn.len()))?;
        let all: Vec<f64> = sewn.iter().map(|stitch| stitch.length()).collect();
        let lengths = lengths(&all);
        let outside = profile.filter(|_| lengths.is_some()).map(|profile| outside(&all, profile));
        let travel = travel(plan, judge, meter)?;
        let thick = match Thickness::of(plan, meter)? {
            Some(thickness) => {
                let most = thickness.most(Measure::Fills);
                let over = thickness.over(Measure::Fills, judge.limit, meter)?;
                let values = thickness.values(Measure::Fills);
                meter.charge(units(values.len()))?;
                let covered = values.iter().filter(|value| **value > 0.0).count();
                let at_cap = values.iter().filter(|value| **value >= judge.cap).count();
                let share_at_cap = if covered == 0 { 0.0 } else { at_cap as f64 / covered as f64 };
                Some(Thick { thickest: most.value, at: most.at, area: over.area, pieces: over.pieces, share_at_cap })
            }
            None => None,
        };
        let extent = plan.bounds();
        let hoops =
            extent.map_or_else(Vec::new, |b| profiles::BUILTIN.iter().filter(|p| p.hoop.holds(b.width(), b.height())).map(|p| p.listed_id).collect());
        Ok(Quality { stats: plan.stats(), extent, lengths, outside, travel, thick, hoops })
    }

    /// The section as `stitch inspect` prints it, a line each, after the file's size and threads.
    pub fn describe(&self, judge: &Judge) -> String {
        let mut lines = Vec::new();
        match &self.lengths {
            Some(l) if l.count == l.in_place => lines.push(("lengths", format!("{} stitches in place, none that moves", l.in_place))),
            Some(l) => {
                let and = if l.in_place == 0 { String::new() } else { format!(", and {} in place", l.in_place) };
                lines.push(("lengths", format!("{} stitches from {:.2} to {:.2} mm{and}", l.count, l.shortest, l.longest)));
                lines.push(("", format!("median {:.2} mm, 95 % at most {:.2} mm, {} shorter than {SHORT_MM} mm", l.median, l.p95, l.under_1mm)));
            }
            None => lines.push(("lengths", "no stitch lays thread".to_string())),
        }
        if let Some(o) = &self.outside {
            let locks = if o.lock_sized == 0 {
                String::new()
            } else {
                format!(", {} of them {} mm or longer, as a lock stitch may be", o.lock_sized, LOCK_MIN_STITCH.get())
            };
            lines.push(("", format!("{} longer than {} mm, {} shorter than {} mm{locks} ({})", o.longer, o.max, o.shorter, o.min, o.profile)));
        }
        let t = &self.travel;
        lines.push((
            "travel",
            format!(
                "{} {} without sewing, {:.1} mm in all, the longest {:.1} mm; {} no longer than {} mm ({COLLAPSE_KEY}), which StitchCraft sews on",
                t.moves,
                if t.moves == 1 { "move" } else { "moves" },
                t.total,
                t.longest,
                t.within_collapse,
                judge.collapse
            ),
        ));
        match &self.thick {
            Some(k) => {
                lines.push(("thickness", format!("thickest {:.2} fills, at x {:.1}, y {:.1} mm", k.thickest, k.at.x(), k.at.y())));
                lines.push(("", format!("{:.1} mm² in {} pieces at {} fills or more ({THICK_WARN_FILLS})", k.area, k.pieces, judge.limit)));
                lines.push((
                    "",
                    format!("{:.1} % of the spots with thread at {} fills or more ({THICK_CAP_FILLS})", k.share_at_cap * 100.0, judge.cap),
                ));
            }
            None => lines.push(("thickness", "no thread to measure".to_string())),
        }
        // The report lists them all. The smallest says how small a hoop may be.
        let fields = self.hoops.iter().filter_map(|id| profiles::find(id)).map(|profile| [profile.hoop.width.get(), profile.hoop.height.get()]);
        let smallest = fields.min_by(|a, b| (a[0] * a[1]).total_cmp(&(b[0] * b[1])));
        let hoops = smallest.map_or("no built-in profile's hoop holds it".to_string(), |[width, height]| {
            format!("{width} × {height} mm or larger, {} of {} profiles", self.hoops.len(), profiles::BUILTIN.len())
        });
        lines.push(("hoops", hoops));
        lines.into_iter().map(|(label, text)| format!("  {label:<10}{text}\n")).collect()
    }

    /// The section as `--report` writes it: the counts by the names `stitch plan --report` gives them, and
    /// each value judged against with the parameter or profile it comes from.
    pub fn json(&self, judge: &Judge) -> Value {
        let mut report = json!({
            "stitches": self.stats.stitches,
            "jumps": self.stats.jumps,
            "trims": self.stats.trims,
            "stops": self.stats.stops,
            "color_changes": self.stats.color_changes,
            "hoops": self.hoops,
        });
        if let Some(b) = self.extent {
            report["size_mm"] = json!([round(b.width(), 10.0), round(b.height(), 10.0)]);
            report["extent_mm"] =
                json!({ "min": [round(b.min().x(), 10.0), round(b.min().y(), 10.0)], "max": [round(b.max().x(), 10.0), round(b.max().y(), 10.0)] });
        }
        report["lengths"] = self.lengths.as_ref().map_or(Value::Null, |l| {
            json!({
                "count": l.count, "in_place": l.in_place, "shortest_mm": mm(l.shortest), "median_mm": mm(l.median), "p95_mm": mm(l.p95),
                "longest_mm": mm(l.longest), "under_1mm": l.under_1mm,
            })
        });
        if let Some(o) = &self.outside {
            report["outside"] = json!({
                "profile": o.profile, "min_stitch_mm": o.min, "max_stitch_mm": o.max, "shorter": o.shorter, "lock_sized": o.lock_sized, "longer": o.longer,
            });
        }
        let t = &self.travel;
        report["travel"] = json!({
            "moves": t.moves, "total_mm": mm(t.total), "longest_mm": mm(t.longest),
            "within_collapse": t.within_collapse, "nowhere": t.nowhere, "collapse": { "param": COLLAPSE_KEY, "mm": judge.collapse },
        });
        report["thickness"] = self.thick.as_ref().map_or(Value::Null, |k| {
            json!({
                "thickest_fills": mm(k.thickest), "thickest_at_mm": [round(k.at.x(), 10.0), round(k.at.y(), 10.0)],
                "limit": { "param": THICK_WARN_FILLS, "fills": judge.limit }, "area_at_limit_mm2": mm(k.area), "pieces_at_limit": k.pieces,
                "cap": { "param": THICK_CAP_FILLS, "fills": judge.cap }, "share_at_cap": mm(k.share_at_cap),
            })
        });
        report
    }
}

/// The lengths of `all`, each stitch's; `None` when there are none.
fn lengths(all: &[f64]) -> Option<Lengths> {
    let mut moving: Vec<f64> = all.iter().copied().filter(|length| *length > 0.0).collect();
    moving.sort_by(f64::total_cmp);
    let in_place = all.len() - moving.len();
    let rank = |percent: usize| moving.get((moving.len() * percent).div_ceil(100).saturating_sub(1)).copied();
    let (Some(shortest), Some(longest), Some(median), Some(p95)) = (moving.first().copied(), moving.last().copied(), rank(50), rank(95)) else {
        return (in_place > 0).then_some(Lengths { count: all.len(), in_place, shortest: 0.0, median: 0.0, p95: 0.0, longest: 0.0, under_1mm: 0 });
    };
    let under_1mm = moving.iter().filter(|length| **length < SHORT_MM - SAME).count();
    Some(Lengths { count: all.len(), in_place, shortest, median, p95, longest, under_1mm })
}

/// The stitches of `all` that move and lie outside `profile`'s limits.
fn outside(all: &[f64], profile: &MachineProfile) -> Outside {
    let (min, max) = (profile.min_stitch.get(), profile.max_stitch.get());
    let short: Vec<f64> = all.iter().copied().filter(|length| *length > 0.0 && *length < min - SAME).collect();
    let lock_sized = short.iter().filter(|length| **length >= LOCK_MIN_STITCH.get() - SAME).count();
    let longer = all.iter().filter(|length| **length > max + SAME).count();
    Outside { profile: profile.id(), min, max, shorter: short.len(), lock_sized, longer }
}

/// The runs of jumps in `plan`: a run starts where the needle was before its first jump, or where the
/// machine starts when nothing came before it, and ends at the next stitch. A trim or a stop among its jumps doesn't end it:
/// PES carries a trim on a jump, where a plan has it as an entry of its own.
fn travel(plan: &StitchPlan, judge: &Judge, meter: &mut Meter) -> Result<Travel, Exhausted> {
    let mut travel = Travel::default();
    let (mut last, mut start): (Point, Option<Point>) = (Point::ORIGIN, None);
    let moved = |travel: &mut Travel, from: Point, to: Point| {
        let length = from.distance(to);
        travel.moves += 1;
        travel.total += length;
        travel.longest = travel.longest.max(length);
        travel.within_collapse += usize::from(length <= judge.collapse + SAME);
        travel.nowhere += usize::from(length <= 0.0);
    };
    for stitch in plan.stitches() {
        meter.charge(1)?;
        match (stitch.kind, start) {
            (StitchKind::Jump, None) => start = Some(last),
            (StitchKind::Normal, Some(from)) => {
                moved(&mut travel, from, last);
                start = None;
            }
            _ => {}
        }
        last = stitch.at;
    }
    if let Some(from) = start {
        moved(&mut travel, from, last);
    }
    Ok(travel)
}

/// How far a plan's thickest spot and its file's may differ, in fills: roadmap finding 13 measured 0.1 to 0.5
/// fills between a plan's own measure and the same design read back from its PES file.
pub const READ_BACK_FILLS: f64 = 0.5;

/// How a machine file read back compares with the plan it was written from (`REQ-FMT-014`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Compared {
    /// The facts both state that differ: each fails the comparison.
    pub differ: Vec<String>,
    /// The counts a format records otherwise than a plan holds them, jumps and trims, where they differ:
    /// listed, not failed. PES flags every jump after its first record as a trim and keeps no jump that goes
    /// nowhere unless a trim rides on it (`REQ-FMT-010`), and DST splits a long move into records of
    /// 12.1 mm at most and cuts before 3 jump records in a row (`REQ-FMT-008`).
    pub recorded: Vec<String>,
}

/// `plan` with each needle point where a machine file puts it, on the grid of 0.1 mm (`Point::to_tenths`):
/// what [`compare`] judges a plan's own facts on. A jump of a few hundredths of a millimetre goes nowhere
/// there. A point too far out for the grid stays where it is.
pub fn on_grid(plan: &StitchPlan) -> StitchPlan {
    let mut placed = plan.clone();
    for stitch in placed.blocks.iter_mut().flat_map(|block| block.stitches.iter_mut()) {
        if let Some(at) = stitch.at.to_tenths().and_then(|(x, y)| Point::new(f64::from(x) / 10.0, f64::from(y) / 10.0).ok()) {
            stitch.at = at;
        }
    }
    placed
}

/// Compares `file`, the quality of a machine file read back, with `plan`'s, the quality of the plan it was
/// written from. The stitches, stops, colour changes and the moves that go somewhere must be the same, the
/// sizes within a tenth of a millimetre, the file's grid, and the thickest spots within
/// [`READ_BACK_FILLS`].
pub fn compare(plan: &Quality, file: &Quality) -> Compared {
    let mut compared = Compared::default();
    let moving = |quality: &Quality| quality.travel.moves - quality.travel.nowhere;
    let counts = [
        ("stitches", plan.stats.stitches, file.stats.stitches),
        ("stops", plan.stats.stops, file.stats.stops),
        ("colour changes", plan.stats.color_changes, file.stats.color_changes),
        ("moves that go somewhere", moving(plan), moving(file)),
    ];
    for (what, planned, read) in counts {
        if planned != read {
            compared.differ.push(format!("{what}: the plan has {planned}, the file {read}"));
        }
    }
    for (what, planned, read) in [("jumps", plan.stats.jumps, file.stats.jumps), ("trims", plan.stats.trims, file.stats.trims)] {
        if planned != read {
            compared.recorded.push(format!("{what}: the plan has {planned}, the file {read}"));
        }
    }
    let size = |quality: &Quality| quality.extent.map(|b| [b.width(), b.height()]);
    match (size(plan), size(file)) {
        (Some(planned), Some(read)) if planned.iter().zip(read).all(|(p, r)| (p - r).abs() <= 0.1 + SAME) => {}
        (None, None) => {}
        (planned, read) => compared.differ.push(format!("size: the plan is {planned:?} mm, the file {read:?} mm")),
    }
    let thickest = |quality: &Quality| quality.thick.as_ref().map(|thick| thick.thickest);
    match (thickest(plan), thickest(file)) {
        (Some(planned), Some(read)) if (planned - read).abs() <= READ_BACK_FILLS + SAME => {}
        (None, None) => {}
        (planned, read) => compared.differ.push(format!("thickest spot: the plan's {planned:?} fills, the file's {read:?}")),
    }
    compared
}

/// `count` as units of work.
fn units(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// `value` to a thousandth, as the report gives lengths, fills and shares.
fn mm(value: f64) -> f64 {
    round(value, 1000.0)
}

/// `value` to the nearest 1 / `per`.
fn round(value: f64, per: f64) -> f64 {
    (value * per).round() / per
}

#[cfg(test)]
mod tests;
