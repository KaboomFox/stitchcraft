//! Satin columns (milestone M4): a band of stitches that swing from one rail to the other, the look of
//! lettering and borders (`docs/src/design/algorithms/satin.md`).
//!
//! An element is a satin column when its `satin_column` setting is on, as in Ink/Stitch, which shows the
//! one setting on both its satin and its stroke tabs. Its path is first recognized as rails and rungs
//! ([`crate::normalize::satin`]): a path that cannot be a satin column gets an error and no stitches, and
//! what recognition took by length, stood in for or left out is named. Then the rails are turned the way
//! they are sewn, shortened or lengthened by push compensation and cut into sections at the rungs (the
//! `column` module), and needle points are placed in pairs across the column along the sections (`pairs`),
//! each pair widened by pull compensation (`compensation`). Needle points that crowd together on a rail
//! are inset (`short`), and the pairs are sewn rail to rail, with long stitches split (`split`). An
//! E-stitch sews the same pairs as spikes from its first rail, joined by a spine along it, and an S-stitch
//! sews each once across, every other one from the second rail, joined by steps along the rails. A zigzag
//! satin places its pairs at half the spacing and sews a point of each, the rails taking turns: a zigzag
//! between the rails, every stitch slanted.
//!
//! These are the top stitches as Ink/Stitch places them. Every method then says where its stitches lean far
//! along the column, and when one is longer than 12 mm (`lie`), which Ink/Stitch does not. Before them come the underlays the element turns
//! on, sewn along the same sections (`underlay`): a centre walk, a contour and a zigzag, in that order,
//! with the needle travelling straight from each to the next, all in one run. The column starts near
//! where the elements before it left the needle, and ends near where the next element starts (`ends`).
//! A path of 1 subpath is the column's centre line, and its rails and rungs are made from it as Ink/Stitch
//! makes them (`normalize::centre_line`), then recognized like any others. [`drawn`] makes such a column
//! into one drawn with those rails and rungs, which sews as it does: what a host's Stroke to Satin makes.
//! `cut` cuts a column into pieces drawn so too, each sewing the column's pairs along it, which routing
//! sews in an order of its own (`crate::route`).

mod column;
mod compensation;
pub(crate) mod cut;
pub mod drawn;
mod ends;
mod lie;
mod mitred;
mod pairs;
pub(crate) mod round;
pub(crate) use pairs::OFF;
mod short;
mod split;
mod turn;
mod underlay;

use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::units::at_least;
use stitchcraft_core::{Code, Diagnostic, Exhausted, Fix, Meter, Mm, Point};
use stitchcraft_params::{ChoiceOption, Origin, Stability, StitchType, params};

use crate::design::{Hints, Join, Path};
use crate::generators::pull::PullParams;
use crate::generators::running::raised;
pub(crate) use crate::generators::satin::column::Section;
pub(crate) use crate::generators::satin::column::{first_point, sewn_rails};
use crate::generators::satin::compensation::Processor;
use crate::generators::satin::ends::Guides;
use crate::generators::satin::pairs::Pair;
use crate::generators::satin::split::Splitter;
pub(crate) use crate::generators::satin::turn::{Turn, ends, turned};
use crate::generators::satin::underlay::Peaks;
use crate::generators::{Layer, Neighbours, Stitched, method, mm, settled};
use crate::normalize::centre_line::{Made, rails_and_rungs};
use crate::normalize::satin::{Pairing, Recognition, Rung, Satin, Shape, recognize};
use crate::thin::thin_on;

/// The satin methods `satin_method` offers, in Ink/Stitch's order, which its files count on: Ink/Stitch
/// gives the parameter's default as the first one's place in this list.
pub const SATIN_METHODS: &[ChoiceOption] =
    &[method(StitchType::SatinColumn), method(StitchType::EStitch), method(StitchType::SStitch), method(StitchType::SatinZigzag)];

/// The key of the setting that makes a stroke a satin column. Hosts that choose it themselves set it: the
/// VectorCraft adapter sets it from which of StitchCraft's effects an object has, and the plug-in leaves
/// it out of its dialogs.
pub const SATIN_COLUMN: &str = "satin_column";
/// The key of the setting that has a border sew an appliqué (`applique.rs`).
pub const APPLIQUE: &str = "applique";
/// The key of the distance between a satin column's stitches along it.
pub(crate) const ZIGZAG_SPACING: &str = "zigzag_spacing_mm";

/// The key of the setting that has a satin column's width choose its underlay (`REQ-SAT-038`), on in VectorCraft for a new column.
pub const UNDERLAY_BY_WIDTH: &str = "underlay_by_width";

/// The keys of the settings that turn on a satin column's centre walk, contour and zigzag underlays, which
/// automatic digitizing sets by a column's width.
pub const CENTER_WALK_UNDERLAY: &str = "center_walk_underlay";
/// See [`CENTER_WALK_UNDERLAY`].
pub const CONTOUR_UNDERLAY: &str = "contour_underlay";
/// See [`CENTER_WALK_UNDERLAY`].
pub const ZIGZAG_UNDERLAY: &str = "zigzag_underlay";

/// The key of the setting that says how many times a satin column's centre walk runs its length. An odd
/// number ends the walk at the column's end, and the rest of the column then sews back to its start.
pub const CENTER_WALK_UNDERLAY_REPEATS: &str = "center_walk_underlay_repeats";

/// The key of the setting that shortens or lengthens a satin column at its start and its end, with which
/// automatic digitizing makes a column that ends under another reach under it.
pub const PUSH_COMPENSATION: &str = "push_compensation_mm";

/// The keys of the settings that move a satin column's crowded needle points in along their stitches, on the
/// inside of a tight curve: how close a point may come to the last one left in place, and by how much each is
/// moved. Automatic digitizing sets them on its columns.
pub const SHORT_STITCH_DISTANCE: &str = "short_stitch_distance_mm";
/// See [`SHORT_STITCH_DISTANCE`].
pub const SHORT_STITCH_INSET: &str = "short_stitch_inset";

/// The key of the setting that keeps a satin column's spacing on the inside of a bend, opening its outside
/// (`REQ-SAT-030`). Automatic digitizing sets it on its columns.
pub const BEND_OPEN: &str = "bend_open_percent";

/// The key of the setting that sews a satin column as an even zigzag (`REQ-SAT-033`). Automatic digitizing
/// sets it on its narrow columns.
pub const EVEN_ZIGZAG: &str = "even_zigzag";

/// The key of the setting that tapers a satin column's pull compensation into an end whose rails meet, a point
/// (`REQ-SAT-032`). Automatic digitizing sets it on its columns.
pub const POINT_TAPER: &str = "point_taper_mm";

/// The key of the setting that starts a satin column near where the needle is, which Ink/Stitch's update of
/// a file older than its version 3 turns off, as it does [`END_AT_NEAREST_POINT`].
pub const START_AT_NEAREST_POINT: &str = "start_at_nearest_point";

/// The key of the setting that sews a satin column from its end, the same needle points the other way round
/// (`REQ-SAT-034`). The order of automatic digitizing sets it on a column it starts at its end (`REQ-AUTO-223`).
pub const SEWN_FROM_END: &str = "sewn_from_end";

/// The key of the setting that closes a satin column's ends in along a half circle (`REQ-SAT-038`). Automatic
/// digitizing sets it on the column of a line drawn with round caps (`REQ-AUTO-282`).
pub const ROUND_ENDS: &str = "round_ends";

/// The key of the setting that ends a satin column near where the next element starts, which automatic
/// digitizing turns off: its order starts the next element near the column's end already.
pub const END_AT_NEAREST_POINT: &str = "end_at_nearest_point";

/// The keys of the settings that split a satin column's long stitches: how, by how much a split moves at
/// random, and whether the splits start at a random place. Automatic digitizing sets them on a wide column.
pub const SPLIT_METHOD: &str = "split_method";
/// See [`SPLIT_METHOD`].
pub const RANDOM_SPLIT_JITTER_PERCENT: &str = "random_split_jitter_percent";
/// See [`SPLIT_METHOD`].
pub const RANDOM_SPLIT_PHASE: &str = "random_split_phase";

/// The key of the setting for a column drawn with mitred corners (`REQ-SAT-035`).
pub const MITRED_CORNERS: &str = "mitred_corners";
/// The value of [`MITRED_CORNERS`] for corners that come to a point outside, as a miter join's do.
pub const SHARP_OUTSIDE: &str = "sharp";
/// The key of the setting that keeps a bend's outside closed (`REQ-SAT-038`).
pub const CLOSED_BENDS: &str = "closed_bends";
/// The value of [`MITRED_CORNERS`] for corners round or cut flat outside, as a round or a bevel join's are.
pub const ROUND_OUTSIDE: &str = "round";

/// The stitch types of satin columns, one per method.
const SATINS: &[StitchType] = &[StitchType::SatinColumn, StitchType::EStitch, StitchType::SStitch, StitchType::SatinZigzag];

/// The stitch type of the satin column method alone, the only one that reads `even_zigzag`.
const SATIN_COLUMNS: &[StitchType] = &[StitchType::SatinColumn];

/// The stitch types the `satin_column` setting chooses between: those of strokes, with it off, and those
/// of satin columns, with it on.
const STROKES_AND_SATINS: &[StitchType] = &[
    StitchType::RunningStitch,
    StitchType::ManualStitch,
    StitchType::ZigzagStitch,
    StitchType::RippleStitch,
    StitchType::SatinColumn,
    StitchType::EStitch,
    StitchType::SStitch,
    StitchType::SatinZigzag,
];

params! {
    /// Satin column: a band of stitches between two rails.
    pub struct SatinParams for SATINS;

    "Satin column" {
        /// Sew the path as a satin column. Two of its subpaths are the rails, the column's edges, and the
        /// others are rungs across both, which say which point of one rail goes with which of the other.
        /// Without rungs, the rails' nodes pair up instead. A path of 1 subpath is the column's centre
        /// line: the column is as wide as the stroke, and turns its corners as the stroke's join does.
        /// Off, the path is sewn as a stroke, by its `stroke_method`.
        satin_column: Toggle = "false", label "Satin column", applies STROKES_AND_SATINS;

        /// How the column is sewn. A satin column sews stitches straight across it, from one rail to the
        /// other and back. An E-stitch sews a spike across the column at each pair and a spine along its
        /// first rail between them, an edge for appliqué. An S-stitch sews one stitch across at each pair,
        /// every other one the other way, with a step along a rail between them: split by a longest
        /// stitch, they cover the column in rows, as a fill does. A zigzag satin sews a zigzag between the
        /// rails, every stitch slanting half the spacing along.
        satin_method: Choice = "satin_column", label "Method", choices SATIN_METHODS;

        /// The distance from one pair of needle points across the column to the next. A satin column
        /// goes across and back in one spacing, an E-stitch sews a spike every spacing, and an S-stitch a
        /// stitch across, each the other way from the one before. In a zigzag satin the needle goes across
        /// and back in one spacing too, its points on the 2 rails half a spacing apart. It is measured
        /// across the column at its outside edge. On a curve the stitches lie closer together at the inside
        /// edge.
        zigzag_spacing_mm: Length = "0.4", label "Zigzag spacing", range (0.01, 10.0);

        /// How much farther apart than the zigzag spacing the needle points on the outside of a bend may
        /// lie, in percent of the spacing, so that those on the inside lie the spacing apart. At 0 the
        /// spacing is kept on the outside, and the inside crowds by the ratio of the 2 radii. At 25 the
        /// outside opens to 1.25 times the spacing before the inside crowds, and a bend whose inside radius
        /// is 0.8 of its outside's or more doesn't crowd at all. Automatic digitizing sets 25 on its
        /// columns.
        bend_open_percent: Percent = "0", label "Open bends", range (0.0, 100.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Sew the column as an even zigzag: the stitch over and the stitch back each slant half the
        /// spacing along, so that the needle holes on each rail lie evenly apart, and one stitch goes
        /// straight across each end of a column that is not a ring. Each section between rungs is divided
        /// into the fewest equal steps no longer than the spacing, so the gaps are equal and the column
        /// reaches its end. Off, one stitch lies straight across and the next slants a whole step, as
        /// Ink/Stitch sews it. Only the satin column method sews it. Automatic digitizing turns it on for
        /// its narrow columns (`auto_even_zigzag_below_mm`).
        even_zigzag: Toggle = "false", label "Even zigzag", applies SATIN_COLUMNS,
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether the column is drawn with mitred corners, and what lies outside them. At such a corner one rail
        /// runs out along the line that divides the corner's 2 sides, and back, so that the stitches stay square to
        /// each side and get shorter into it. The underlays go round the corner without running out along that line.
        /// With `sharp`, the last millimetre before a corner's tip sews as a small fan, even on both sides, that ends
        /// in one stitch to the tip. Automatic digitizing sets it on the lines whose corners it mitres
        /// (`auto_mitred_corners`).
        mitred_corners: Choice = "none", label "Mitred corners",
            options ["none" => "None", "sharp" => "Sharp outside", "round" => "Round or flat outside"], applies SATIN_COLUMNS,
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Keep the outside of a bend closed and thin its inside. On, the needle points outside a bend lie the
        /// spacing apart where they sew, pull compensation included, or farther by `bend_open_percent` at the most. Where the
        /// points inside crowd, every other stitch stops short of the edge, every other of the rest less short, and
        /// every eighth reaches it, so that the inside lies no thicker than the outside. Off, the spacing is measured
        /// where the rails are drawn. Only the satin column method moves points in. Automatic digitizing turns it on
        /// for the lines it sews as satin columns (`auto_mitred_corners`).
        closed_bends: Toggle = "false", label "Closed bends", applies SATIN_COLUMNS,
            origin Origin::StitchCraft, stability Stability::Experimental;
    }

    "Appliqué" {
        /// Sew a piece of fabric on under this column, its border. The machine first sews a line that shows where the
        /// fabric goes, and stops: lay the fabric over the line. It sews the line again through the fabric, and
        /// stops: cut the fabric close outside the line. Then the column covers the line and the cut edge. The
        /// column has to be drawn as one closed line, the edge of the fabric. An E-stitch does as well as a satin
        /// column. Ink/Stitch doesn't read it, and sews the column alone.
        applique: Toggle = "false", label "Appliqué", origin Origin::StitchCraft;

        /// How far inside the middle of the column the 2 lines lie. Empty, it is a quarter of the column's width,
        /// so that the column covers the lines and up to 3 quarters of its width of fabric outside them.
        applique_inset_mm: OptionalLength = "", label "Lines inside by", range (0.0, 25.0), when applique == "true", origin Origin::StitchCraft;
    }

    "Rails" {
        /// Which rails are sewn against the way they are drawn, so that both run the same way. Automatic
        /// reverses the second rail when it runs against the first.
        reverse_rails: Choice = "automatic", label "Reverse rails",
            options ["automatic" => "Automatic", "none" => "Neither", "first" => "The first", "second" => "The second", "both" => "Both"];

        /// Make the second rail the first, which sews first in each pair and starts the column. An S-stitch
        /// starts on the second rail instead, and sews every other stitch from it.
        swap_satin_rails: Toggle = "false", label "Swap rails";
    }

    "Start and end" {
        /// Start near where the elements before left the needle: on the line between the rails, or on the
        /// column's edge when only that is close, then along the line under the column to its start. It
        /// saves a jump and a trim.
        start_at_nearest_point: Toggle = "true", label "Start at nearest point";

        /// End near where the next element starts: the column is sewn up to the end point, along the line
        /// under it to its end, and back, and ends on its edge nearest the next element.
        end_at_nearest_point: Toggle = "true", label "End at nearest point";

        /// Where the line the needle follows to the start and to the end runs, in percent of the way from
        /// the first rail to the second: 50 is the middle.
        running_stitch_position: Percent = "50", label "Running stitch position", range (0.0, 100.0);

        /// Sew the column from its end. Its underlays and its top stitches lay the needle points they lay sewn
        /// from its start, each part sewn the other way round, so the column is the same, mirrored, and its
        /// ties go with its ends. Drawing the column the other way, or `reverse_rails`, places its stitches
        /// from the other end instead. Only the satin column method sews it. The order of automatic digitizing
        /// turns it on for a column whose end lies nearer the needle.
        sewn_from_end: Toggle = "false", label "Sew from the end", applies SATIN_COLUMNS,
            origin Origin::StitchCraft, stability Stability::Experimental;
    }

    "Compensation" {
        /// How much shorter the column is made at its start and its end. Satin stitches push the fabric out
        /// along the column, so it comes out longer than drawn, and this makes up for it. Negative values
        /// lengthen the column. 2 values set the start, then the end.
        push_compensation_mm: LengthPair = "0", label "Push compensation", range (-10.0, 10.0);

        /// Over how many millimetres before a point the pull compensation falls to 0, so that a column that
        /// tapers to a point sews to a point. A point is an end whose rails meet, closer together than the
        /// shortest stitch. A pair of needle points nearer the point than this keeps the share of its pull
        /// compensation that its distance from the point is of this length. At 0 every pair keeps all of it,
        /// and a point sews as wide as twice the compensation. 2 values set the start, then the end.
        /// Automatic digitizing sets `auto_point_taper_mm` on its columns.
        point_taper_mm: LengthPair = "0", label "Point taper", range (0.0, 10.0),
            origin Origin::StitchCraft, stability Stability::Experimental;
    }

    "Ends" {
        /// Which ends of the column are round. A round end is a half circle: over the last half of the column's
        /// width the stitches grow shorter, down to 0.8 mm. An end stays square where the column is narrower than
        /// that, starts aslant or bends right away. Automatic digitizing sets this on a line drawn with round caps.
        round_ends: Choice = "none", label "Round ends",
            options ["none" => "None", "start" => "Start", "end" => "End", "both" => "Both"],
            origin Origin::StitchCraft, stability Stability::Experimental;
    }

    "Random variation" {
        /// How much narrower than the compensated column a stitch may come out on each side, chosen at
        /// random for each stitch, in percent of the column's width there. A ragged edge looks like fur or
        /// grass. 2 values set the first rail's side, then the second's.
        random_width_decrease_percent: PercentPair = "0", label "Random width decrease", range (0.0, 100.0);

        /// How much wider than the compensated column a stitch may come out on each side, chosen at random
        /// for each stitch, in percent of the column's width there. 2 values set the first rail's side, then
        /// the second's.
        random_width_increase_percent: PercentPair = "0", label "Random width increase", range (0.0, 100.0);

        /// How much the distance to each stitch may differ from the zigzag spacing, chosen at random, in
        /// percent of the spacing, longer or shorter.
        random_zigzag_spacing_percent: Percent = "0", label "Random zigzag spacing", range (0.0, 100.0);
    }

    "Short stitches" {
        /// How far a crowded needle point is moved in along its stitch, in percent of the stitch's width.
        /// On the inside of a tight curve the needle points of a rail crowd together, and the thread piles
        /// up there. Moving some of them in spreads them out. Points that crowd one after another take
        /// turns with several values separated by spaces.
        short_stitch_inset: PercentList = "15", label "Short stitch inset", range (0.0, 50.0);

        /// How close a needle point may come to the last one left in place on its rail before it is moved
        /// in. 0 moves none.
        short_stitch_distance_mm: Length = "0.25", label "Short stitch distance", range (0.0, 5.0);
    }

    "Split stitches" {
        /// How stitches longer than the longest stitch (`max_stitch_length_mm`) are split. Default splits
        /// each into the fewest equal parts no longer than it. Simple splits at whole multiples of it from
        /// the stitch's start. Staggered moves those splits along from one stitch to the next, so the needle
        /// holes of neighbouring stitches do not line up in a row.
        split_method: Choice = "default", label "Split method",
            options ["default" => "Default", "simple" => "Simple", "staggered" => "Staggered"];

        /// How far each split may move at random, in percent of a part, either way. With a random split
        /// phase, how much each part's length may vary instead.
        random_split_jitter_percent: Percent = "0", label "Split jitter", range (0.0, 100.0), when split_method == "default";

        /// Start each stitch's splits at a random distance from its start, and space them by the longest
        /// stitch, instead of dividing the stitch evenly. The needle holes of neighbouring stitches then
        /// fall apart, at the cost of a few more stitches.
        random_split_phase: Toggle = "false", label "Random split phase", when split_method == "default";

        /// With a random split phase, also split stitches longer than this but no longer than the longest
        /// stitch. 0 splits every stitch. Empty: the longest stitch.
        min_random_split_length_mm: OptionalLengthWithZero = "", label "Shortest split stitch", range (0.0, 25.0), when split_method == "default";

        /// How many stitches the staggered splits take to come back to where they started. A fraction draws
        /// diagonals that show less than whole numbers do.
        split_staggers: Number = "4", label "Staggers", range (0.01, 100.0), when split_method == "staggered";
    }

    "Underlay" {
        /// Sew the underlay that suits the column's width, when none of the underlays below is on: a centre walk
        /// under a column narrower than 2 mm, a contour up to 4 mm, and a contour and a zigzag under a wider one.
        /// Automatic digitizing chooses by the same widths. Turn one on below to choose for yourself. Without an
        /// underlay a satin sinks into the fabric, and its edges come out ragged.
        underlay_by_width: Toggle = "false", label "Underlay by width", applies &[StitchType::SatinColumn], origin Origin::StitchCraft;
    }

    "Centre walk underlay" {
        /// Sew a running stitch along the middle of the column first, there and back. It holds the fabric
        /// still along the column, and suits narrow columns. The other underlays and the top stitches
        /// follow it.
        center_walk_underlay: Toggle = "false", label "Centre walk underlay";

        /// How long each stitch of the centre walk is. Between corners its stitches are spread evenly, so
        /// each one is at most this long.
        center_walk_underlay_stitch_length_mm: Length = "3", label "Centre walk stitch length", range (0.1, 25.0);

        /// How far a centre walk stitch may stray from the middle of the column on a curve. A smaller
        /// tolerance follows curves more closely, with more and shorter stitches.
        center_walk_underlay_stitch_tolerance_mm: Length = "0.2", label "Centre walk tolerance", range (0.01, 5.0),
            origin Origin::InkStitchDeviates { deviation: "DEV-SAT-004" };

        /// How many times the centre walk is sewn: 2 goes there and back, 3 there, back and there again.
        /// An odd number ends at the column's end, and the rest of the column is then sewn from its end.
        center_walk_underlay_repeats: Count = "2", label "Centre walk repeats", range (1, 100);

        /// Where the centre walk runs, in percent of the way from the first rail to the second: 50 is the
        /// middle.
        center_walk_underlay_position: Percent = "50", label "Centre walk position", range (0.0, 100.0);
    }

    "Contour underlay" {
        /// Sew a running stitch along each edge of the column, a little inside it, after any centre walk.
        /// It holds the edges still and keeps them crisp.
        contour_underlay: Toggle = "false", label "Contour underlay";

        /// How long each stitch of the contour is. Between corners its stitches are spread evenly, so each
        /// one is at most this long.
        contour_underlay_stitch_length_mm: Length = "3", label "Contour stitch length", range (0.1, 25.0);

        /// How far a contour stitch may stray from its line on a curve. A smaller tolerance follows curves
        /// more closely, with more and shorter stitches.
        contour_underlay_stitch_tolerance_mm: Length = "0.2", label "Contour tolerance", range (0.01, 5.0);

        /// How far inside each rail the contour runs, so that it does not show past the top stitches. It
        /// also stops short of the column's start by the first rail's value and of its end by the
        /// second's. 2 values set the first rail's side, then the second's.
        contour_underlay_inset_mm: LengthPair = "0.4", label "Contour inset", range (-10.0, 10.0);

        /// More inset, in percent of the column's width at each point, added to the length above. 2 values
        /// set the first rail's side, then the second's.
        contour_underlay_inset_percent: PercentPair = "0", label "Contour inset (% of width)", range (-100.0, 100.0);
    }

    "Zigzag underlay" {
        /// Sew a sparse zigzag across the column, to its end and back, before the top stitches. It lifts
        /// them off the fabric and makes a wide column look fuller.
        zigzag_underlay: Toggle = "false", label "Zigzag underlay";

        /// How far apart the zigzag's points on each rail are, each way.
        zigzag_underlay_spacing_mm: Length = "3", label "Zigzag underlay spacing", range (0.01, 10.0);

        /// How far inside each rail the zigzag's points are. Empty: half the contour's inset, which puts
        /// them between the contour and the edge. 2 values set the first rail's side, then the second's.
        zigzag_underlay_inset_mm: OptionalLengthPair = "", label "Zigzag underlay inset", range (-10.0, 10.0);

        /// More inset, in percent of the column's width at each point, added to the length above. Empty:
        /// half the contour's. 2 values set the first rail's side, then the second's.
        zigzag_underlay_inset_percent: OptionalPercentPair = "", label "Zigzag underlay inset (% of width)", range (-100.0, 100.0);

        /// Split zigzag stitches longer than this into equal parts. Empty: none is split.
        zigzag_underlay_max_stitch_length_mm: OptionalLength = "", label "Zigzag underlay longest stitch", range (0.1, 25.0);
    }
}

/// A satin column's rails and what pairs them: as its `path` draws them, or made from its centre line,
/// `width` wide with `join` at its corners (`REQ-SAT-016`). What recognition took by length, stood in for
/// or left out is added to `diagnostics`; `None`, with the reason added, when the column has no rails.
pub fn rails(path: &Path, width: Mm, join: Join, diagnostics: &mut Vec<Diagnostic>, meter: &mut Meter) -> Result<Option<Satin>, Exhausted> {
    Ok(drawn_or_made(path, width, join, diagnostics, meter)?.map(|(satin, _)| satin))
}

/// [`rails`], and whether they are made from a centre line: then each pair lies square across the line, the
/// same on both sides of it.
pub(crate) fn drawn_or_made(
    path: &Path,
    width: Mm,
    join: Join,
    diagnostics: &mut Vec<Diagnostic>,
    meter: &mut Meter,
) -> Result<Option<(Satin, bool)>, Exhausted> {
    let Recognition { shape, warnings } = recognize(path, meter)?;
    diagnostics.extend(warnings);
    match shape {
        Ok(Shape::Rails(satin)) => Ok(Some((satin, false))),
        Ok(Shape::CentreLine { line, closed }) => Ok(from_centre_line(&line, closed, width, join, diagnostics, meter)?.map(|satin| (satin, true))),
        Err(error) => {
            diagnostics.push(error);
            Ok(None)
        }
    }
}

/// The rails and rungs made from the centre line `line`, with `SC-W0213` for the stretches left out;
/// `None`, with `SC-E0214`, when no part of it can be made. A column whose rungs are all left out is one
/// section, as in Ink/Stitch, which makes its rungs again from the line drawn and finds none to add.
fn from_centre_line(
    line: &[Point],
    closed: bool,
    width: Mm,
    join: Join,
    diagnostics: &mut Vec<Diagnostic>,
    meter: &mut Meter,
) -> Result<Option<Satin>, Exhausted> {
    let Some(Made { rails, rungs, left_out }) = rails_and_rungs(line, closed, width.get(), join, meter)? else {
        diagnostics.push(
            Diagnostic::new(
                Code::SatinCentreLineFailed,
                "This satin column is drawn as one path, and its rails cannot be made from it: the line is too short or turns too \
                 tightly for the stroke's width.",
            )
            .with_fix(Fix::Hint("Draw the column with 2 rails, or make the stroke narrower.".to_string())),
        );
        return Ok(None);
    };
    if left_out > 0 {
        let message = if left_out == 1 {
            "1 part of this satin column drawn as one path crosses itself or turns more tightly than the column is wide, so it is left \
             out."
                .to_string()
        } else {
            format!(
                "{left_out} parts of this satin column drawn as one path cross themselves or turn more tightly than the column is wide, \
                 so they are left out."
            )
        };
        diagnostics.push(Diagnostic::new(Code::SatinCentreLinePartsLeftOut, message).with_fix(Fix::Hint(
            "Draw the column with 2 rails where its line crosses itself or turns more tightly than the column is wide.".to_string(),
        )));
    }
    // Made from a centre line, the rails start together as made, and have no nodes drawn.
    let rungs = rungs.into_iter().map(Rung::crossing).collect();
    Ok(Some(Satin { rails, nodes: [Vec::new(), Vec::new()], pairing: Pairing::Rungs(rungs) }))
}

/// The lengths a satin column's stitches keep to that come from settings other than its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SatinLengths {
    /// The element's shortest stitch: the machine's, or the element's or the design's when longer.
    pub min_stitch: Mm,
    /// The element's longest stitch, when it sets one: longer top stitches are split.
    pub max_stitch: Option<Mm>,
    /// The longest stitch of the needle's travel between the underlays and on to the top stitches, and
    /// of the line it follows to the start and to the end: the first of the running stitch's lengths
    /// (`running_stitch_length_mm`). The column raises it to twice the shortest stitch where it is
    /// shorter, and says so (`SC-W0402`).
    pub travel: Mm,
    /// How far the line to the start and to the end may stray from its pairs: the running stitch's
    /// tolerance (`running_stitch_tolerance_mm`).
    pub tolerance: Mm,
    /// The element's jump length: its `min_jump_stitch_length_mm`, or the design's collapse length when it
    /// sets none or 0. A column starts on its outline only when that is nearer the needle than this.
    pub jump: Mm,
}

/// The satin column `satin` sewn as `params` say, with an element's stitch `lengths`, and its random
/// variation drawn from the element's `rng`: one run of needle points, its underlays first, then its top
/// stitches a pair across the column at a time, from the rails' starts to their ends, or from their ends
/// after an odd centre walk. With its `neighbours`, it starts near where the needle was left and ends near
/// the next element, as its settings say (the `ends` module). The start and end positions of its `hints`
/// take their place, whatever its settings say (`REQ-GEN-001`). Every needle point costs a stitch from
/// `meter`.
#[allow(clippy::too_many_arguments)] // The column, how it is sewn, and where: each its own input.
pub fn satin_stitch(
    satin: &Satin,
    params: &SatinParams,
    pull: &PullParams,
    lengths: SatinLengths,
    neighbours: &Neighbours,
    hints: &Hints,
    rng: &mut SplitMix64,
    meter: &mut Meter,
) -> Result<Stitched, Exhausted> {
    Ok(sewn_whole(satin, params, pull, lengths, neighbours, hints, rng, meter)?.0)
}

/// [`satin_stitch`]'s stitches, and how many of the run's first needle points come before its top stitches:
/// its underlays, which planning tags underlay (`REQ-AUTO-120`).
#[allow(clippy::too_many_arguments)] // The column, how it is sewn, and where: each its own input.
pub(crate) fn sewn_whole(
    satin: &Satin,
    params: &SatinParams,
    pull: &PullParams,
    lengths: SatinLengths,
    neighbours: &Neighbours,
    hints: &Hints,
    rng: &mut SplitMix64,
    meter: &mut Meter,
) -> Result<(Stitched, usize), Exhausted> {
    let mut under = 0;
    let stitched = settled(meter, |meter| {
        let (column, mut warnings) = Column::new(satin, params, pull, lengths, rng, meter)?;
        let (sewn, counted) = column.counted(Layer::Whole, neighbours, hints, meter)?;
        warnings.extend(sewn.warnings);
        under = counted;
        Ok(Stitched { warnings, ..sewn })
    })?;
    Ok((stitched, under))
}

/// A satin column placed once: its sections, its top stitches and its underlays, from which [`Column::sew`]
/// sews it whole, as [`satin_stitch`] does, or sews either of the 2 layers of a column in a run of underlays
/// first, each from its own neighbours (`crate::underlays_first`). Placing it draws every random number the
/// column draws, so its top stitches are the same in either case.
#[derive(Clone, Debug)]
pub(crate) struct Column {
    satin: Satin,
    params: SatinParams,
    pull: PullParams,
    lengths: SatinLengths,
    /// Its sections, empty when it has nothing to sew.
    sections: Vec<Section>,
    /// The pairs of its top stitches as placed and compensated.
    placed: Vec<Pair>,
    /// Its top stitches, from the rails' starts to their ends.
    top: Vec<Point>,
    /// Whether it sews a stitch across: a zigzag satin of a single pair doesn't.
    across: bool,
    /// Whether its centre walk ends at its end, after which the rest of it is sewn from its end.
    odd: bool,
    /// Whether it is sewn from its end, each part the other way round (`REQ-SAT-034`).
    from_end: bool,
    /// Its pairs at the zigzag spacing, with no compensation and nothing random, which places are found by.
    cuts: Vec<Pair>,
    /// Its underlays, in the order they are sewn.
    layers: Vec<underlay::Layer>,
    /// The needle's travel between its pieces, raised to keep to the shortest stitch.
    travel: f64,
    /// The generator as the top stitches found it: a zigzag satin's outline draws from a copy (`outline`).
    drawn: SplitMix64,
}

impl SatinParams {
    /// Whether the column is drawn with mitred corners.
    pub(crate) fn mitred(&self) -> bool {
        self.mitred_corners != "none"
    }

    /// Whether one of its underlays is on.
    pub(crate) fn underlaid(&self) -> bool {
        self.center_walk_underlay || self.contour_underlay || self.zigzag_underlay
    }

    /// Whether its column's width chooses its underlay (`REQ-SAT-037`): it asks for that, and has none on.
    pub(crate) fn takes_underlay_by_width(&self) -> bool {
        self.underlay_by_width && self.satin_method == StitchType::SatinColumn.id() && !self.underlaid()
    }

    /// Turns on the underlays of a column `width` wide, those automatic digitizing gives one ([`crate::auto::underlay`]).
    fn take_underlay_of(&mut self, width: Mm) {
        let on = crate::auto::underlay(width);
        self.center_walk_underlay = on.contains(&CENTER_WALK_UNDERLAY);
        self.contour_underlay = on.contains(&CONTOUR_UNDERLAY);
        self.zigzag_underlay = on.contains(&ZIGZAG_UNDERLAY);
    }
}

impl Column {
    /// The satin column `satin` placed as `params` say, with an element's stitch `lengths`, its random
    /// variation drawn from the element's `rng`, and what placing it says.
    pub(crate) fn new(
        satin: &Satin,
        params: &SatinParams,
        pull: &PullParams,
        lengths: SatinLengths,
        rng: &mut SplitMix64,
        meter: &mut Meter,
    ) -> Result<(Column, Vec<Diagnostic>), Exhausted> {
        let mut warnings = Vec::new();
        let sections = column::sections(satin, params, &mut warnings, meter)?;
        let min_stitch = lengths.min_stitch.get();
        let mut column = Column {
            satin: satin.clone(),
            params: params.clone(),
            pull: pull.clone(),
            lengths,
            sections,
            placed: Vec::new(),
            top: Vec::new(),
            across: false,
            odd: underlay::ends_at_end(params),
            from_end: params.sewn_from_end && params.satin_method == StitchType::SatinColumn.id(),
            cuts: Vec::new(),
            layers: Vec::new(),
            travel: lengths.travel.get(),
            drawn: rng.clone(),
        };
        if column.sections.is_empty() {
            warnings.push(no_section());
            return Ok((column, warnings));
        }
        let Top { placed, stitches, peaks } = top_stitches(&column.sections, params, pull, lengths, rng, meter)?;
        (column.placed, column.across, column.top) = (placed, !stitches.is_empty(), stitches);
        column.cuts = pairs::pairs(&column.sections, params.zigzag_spacing_mm.get(), &mut Processor::inset([0.0; 2], [0.0; 2]), meter)?;
        warnings.extend(lie::leaning(&column.cuts, min_stitch));
        if column.params.takes_underlay_by_width() {
            column.params.take_underlay_of(underlay::width(&column.cuts, meter)?);
            column.odd = underlay::ends_at_end(&column.params);
        }
        column.layers = underlay::underlays(&column.sections, &column.params, min_stitch, peaks, &mut warnings, meter)?;
        // The needle's travel between the pieces and the line it follows to the start and the end keep to the
        // shortest stitch alike: the length is raised once, with one warning.
        column.travel = raised("running_stitch_length_mm", lengths.travel, min_stitch, &mut warnings);
        Ok((column, warnings))
    }

    /// `SC-W0215` when the column is left out whole in a run of underlays first: when it has no stitch
    /// across, or when its own needle points, its underlays' and its top stitches', all lie within the
    /// shortest stitch of its first. Its layers then sew nothing. A column with no section to sew isn't: it
    /// has said so (`SC-E0216`), and its layers sew nothing, as it sews nothing whole.
    pub(crate) fn left_out(&self) -> Option<Diagnostic> {
        let [_, ..] = self.sections.as_slice() else { return None };
        let mut own: Vec<Point> = self.layers.iter().flat_map(underlay::Layer::points).collect();
        own.extend_from_slice(&self.top);
        too_small(self.across, &own, self.lengths.min_stitch.get())
    }

    /// The column's `layer`, sewn from where its `neighbours` leave the needle to near what the next one
    /// offers, as its settings say (the `ends` module), and what sewing it says. Whole, its underlays come
    /// first, then its top stitches, from the rails' starts to their ends, or from their ends after an odd
    /// centre walk, and the start and end positions of its `hints` take the place of its neighbours,
    /// whatever its settings say (`REQ-GEN-001`). Its underlay alone starts at its start position, and its
    /// top stitches alone, from the rails' starts, end at its end position. A column left out whole sews
    /// nothing (`SC-W0215`).
    pub(crate) fn sew(&self, layer: Layer, neighbours: &Neighbours, hints: &Hints, meter: &mut Meter) -> Result<Stitched, Exhausted> {
        Ok(self.counted(layer, neighbours, hints, meter)?.0)
    }

    /// [`Column::sew`]'s stitches, and how many of the run's first needle points come before its top
    /// stitches ([`ends::joined`]): none when it sews nothing.
    fn counted(&self, layer: Layer, neighbours: &Neighbours, hints: &Hints, meter: &mut Meter) -> Result<(Stitched, usize), Exhausted> {
        let nothing = Stitched { runs: Vec::new(), colours: Vec::new(), warnings: Vec::new() };
        let (params, min_stitch) = (&self.params, self.lengths.min_stitch.get());
        if self.sections.is_empty() {
            return Ok((nothing, 0));
        }
        // Its top stitches alone have no centre walk before them, and run from the rails' starts.
        let (layers, mut top, odd, hints) = match layer {
            Layer::Whole | Layer::Base | Layer::Kept => (self.layers.clone(), self.top.clone(), self.odd, hints.clone()),
            Layer::Underlay => (self.layers.clone(), Vec::new(), self.odd, Hints { end: None, ..hints.clone() }),
            Layer::Top => (Vec::new(), self.top.clone(), false, Hints { start: None, ..hints.clone() }),
        };
        if odd {
            top.reverse();
        }
        // Sewn from its end, each layer and the top stitches lay the same needle points the other way round
        // (`REQ-SAT-034`).
        let layers = if self.from_end {
            // A top stitch too short to sew loses its second point, as it does sewn from the start, before the
            // stitches are turned: turned first, it would lose its other point, the column's edge at a
            // pointed end.
            top = thin_on(top, |a, b| !at_least(a.distance(*b), min_stitch));
            top.reverse();
            layers.into_iter().map(underlay::Layer::mirrored).collect()
        } else {
            layers
        };
        // A start or end position takes the place of the needle or the next element, whatever the settings say.
        let needle = neighbours.needle.filter(|_| params.start_at_nearest_point && hints.start.is_none());
        let next = neighbours.next.as_ref().filter(|_| params.end_at_nearest_point && hints.end.is_none());
        let pieces = if needle.is_none() && next.is_none() && hints.start.is_none() && hints.end.is_none() {
            ends::sewn(layers, top, meter)?
        } else {
            let guides = Guides::new(&self.sections, params, self.lengths, self.travel, self.cuts.clone(), meter)?;
            let outline = outline(&self.sections, params, &self.pull, (self.placed.clone(), min_stitch), self.drawn.clone(), meter)?;
            let edges: [Vec<Point>; 2] = [outline.iter().map(|[a, _]| *a).collect(), outline.iter().map(|[_, b]| *b).collect()];
            let outline = [edges[0].as_slice(), edges[1].as_slice()];
            let start = match (hints.start, needle) {
                (Some(start), _) => Some(start),
                (None, Some(needle)) => guides.start(needle, outline, self.lengths.jump.get(), meter)?,
                (None, None) => None,
            };
            let end = match (hints.end, next) {
                (Some(end), _) => guides.end_at(end),
                (None, Some(next)) => {
                    let [first, second] = column::sewn_rails(&self.satin, params, meter)?;
                    guides.end(next, [&first, &second], outline, meter)?
                }
                (None, None) => None,
            };
            guides.pieces(layers, top, [start, end], [odd, self.from_end], meter)?
        };
        let mut warnings: Vec<Diagnostic> = lie::longest(pieces.iter().filter_map(ends::Piece::top)).into_iter().collect();
        let (run, under) = ends::joined(pieces, self.travel, min_stitch, meter)?;
        // A column in a run is left out whole or not at all (`Column::left_out`).
        if let Some(left_out) = too_small(self.across, &run, min_stitch).filter(|_| layer == Layer::Whole) {
            warnings.push(left_out);
            return Ok((Stitched { warnings, ..nothing }, 0));
        }
        Ok((Stitched { runs: vec![run], colours: Vec::new(), warnings }, under))
    }
}

/// `SC-E0216`: no section of the column has length on both rails, so it has nothing to sew.
fn no_section() -> Diagnostic {
    Diagnostic::new(Code::SatinNoSection, "Every section of this satin column has no length on one of its rails, so it has nothing to sew.")
        .with_fix(Fix::Hint("Move the rungs so that each meets both rails away from their ends, or lower `push_compensation_mm`.".to_string()))
}

/// The sections of `satin` that a ripple stitch reads (`docs/src/design/algorithms/strokes.md` › Ripple
/// stitch): its rails swapped, turned and pushed as `params` say, cut at its rungs, the column a ripple's
/// lines run along or the satin guide its copies lie across. What the reading says goes to `warnings`, and
/// `SC-E0216`, with no section, when none has length.
pub(crate) fn ripple_sections(
    satin: &Satin,
    params: &SatinParams,
    warnings: &mut Vec<Diagnostic>,
    meter: &mut Meter,
) -> Result<Vec<Section>, Exhausted> {
    let sections = column::sections(satin, params, warnings, meter)?;
    if sections.is_empty() {
        warnings.push(no_section());
    }
    Ok(sections)
}

/// The pairs of points across `sections` that a ripple stitch's lines run through, or its copies lie on:
/// every `spacing` millimetres, placed as a satin column's top stitches' pairs are, with no compensation and
/// nothing at random, each point moved in by `inset`, a share of the pair's width. An inset of 0.5 puts both
/// on the column's middle. Each pair is the first rail's point, then the second's.
pub(crate) fn ripple_pairs(sections: &[Section], spacing: f64, inset: f64, meter: &mut Meter) -> Result<Vec<[Point; 2]>, Exhausted> {
    pairs::pairs(sections, spacing, &mut Processor::inset([0.0; 2], [inset; 2]), meter)
}

/// `SC-W0215` for a column left out: one with no stitch `across`, which only a zigzag satin of a single
/// pair is, whatever underlays it has to sew under none; or one whose needle points, those of its whole
/// `run`, all lie within the shortest stitch `min` of its first, which has no stitch the machine sews well.
/// The run is as long as the stitch budget allowed its making, so this look at it charges nothing more.
fn too_small(across: bool, run: &[Point], min: f64) -> Option<Diagnostic> {
    let message = if across {
        let first = run.first()?;
        if run.iter().any(|point| at_least(first.distance(*point), min)) {
            return None;
        }
        format!("Every needle point of this satin column lies within the shortest stitch ({} mm) of its first, so it is not stitched.", mm(min))
    } else {
        "This satin column is too short for a stitch across it, so it is not stitched.".to_string()
    };
    Some(Diagnostic::new(Code::SatinTooSmall, message).with_fix(Fix::Hint("Draw the column larger, or delete it if it is a stray.".to_string())))
}

/// The pairs a column's outline runs through, which its start and end are found on: its pairs at the
/// zigzag spacing, as `placed` and compensated. A zigzag satin placed its pairs at half the spacing, and
/// places them at the spacing again, as Ink/Stitch does for every method, drawing from `drawn`, a copy of
/// the generator as the top stitches found it, so that their draws stay as they were.
fn outline(
    sections: &[Section],
    params: &SatinParams,
    pull: &PullParams,
    (placed, shortest): (Vec<Pair>, f64),
    mut drawn: SplitMix64,
    meter: &mut Meter,
) -> Result<Vec<Pair>, Exhausted> {
    if params.satin_method != StitchType::SatinZigzag.id() {
        return Ok(placed);
    }
    let mut processor = Processor::new(params, pull, &mut drawn).pointed(sections, params, shortest);
    pairs::pairs(sections, params.zigzag_spacing_mm.get(), &mut processor, meter)
}

/// A column's top stitches, with what the rest of the column takes from their making.
struct Top {
    /// The pairs as placed and compensated, before any inset: the ends of each pair lie on the column's
    /// compensated outline.
    placed: Vec<Pair>,
    /// The needle points, from the rails' starts to their ends.
    stitches: Vec<Point>,
    /// Where a zigzag satin's stitches stop on each rail, which its contour underlay stops at.
    peaks: Option<Peaks>,
}

/// The top stitches along `sections`, from the rails' starts to their ends: placed, compensated and varied
/// at random by the element's `rng`, inset where they crowd, and sewn as the satin method says, split where
/// they are long. A zigzag satin places its pairs at half the zigzag spacing and sews a point of each in
/// turn (`pairs::zigzag`).
fn top_stitches(
    sections: &[Section],
    params: &SatinParams,
    pull: &PullParams,
    lengths: SatinLengths,
    rng: &mut SplitMix64,
    meter: &mut Meter,
) -> Result<Top, Exhausted> {
    let (spacing, zigzag) = (params.zigzag_spacing_mm.get(), params.satin_method == StitchType::SatinZigzag.id());
    // No bend opens past `bend_open_percent`: as its rails are drawn, or with closed bends as it sews (`REQ-SAT-037`).
    let open = 1.0 + params.bend_open_percent / 100.0;
    let mut processor = Processor::new(params, pull, rng).pointed(sections, params, lengths.min_stitch.get());
    let insets: Vec<f64> = params.short_stitch_inset.iter().map(|percent| percent / 100.0).collect();
    if params.even_zigzag && params.satin_method == StitchType::SatinColumn.id() {
        let placed = pairs::even(sections, spacing, open, &mut processor, meter)?;
        let run = pairs::even_run(&placed, pairs::ring(sections));
        let mut splitter = Splitter::new(params, lengths.max_stitch.map(Mm::get), lengths.min_stitch.get(), rng);
        let short = short::inset_run(&run, params.short_stitch_distance_mm.get(), &insets, splitter.inset_limit());
        let stitches = splitter.sew_run(&run, &short, meter)?;
        return Ok(Top { placed, stitches, peaks: None });
    }
    let (mut placed, mut drawn) = pairs::opened(sections, if zigzag { spacing / 2.0 } else { spacing }, open, &mut processor, meter)?;
    let own;
    let sewn: &[Pair] = if zigzag {
        own = pairs::zigzag(&placed);
        &own
    } else if params.satin_method == StitchType::SatinColumn.id() {
        if params.mitred_corners == SHARP_OUTSIDE {
            (placed, drawn) = mitred::fanned(&placed, &drawn, sections, meter)?;
        }
        if params.closed_bends {
            own = short::closed(&placed, &if params.mitred() { mitred::dividers(&drawn) } else { Vec::new() });
            &own
        } else {
            &placed
        }
    } else {
        &placed
    };
    let mut splitter = Splitter::new(params, lengths.max_stitch.map(Mm::get), lengths.min_stitch.get(), rng);
    let short = short::inset(sewn, params.short_stitch_distance_mm.get(), &insets, splitter.inset_limit());
    let stitches = if params.satin_method == StitchType::EStitch.id() {
        splitter.sew_e(sewn, &short, spacing, meter)?
    } else if params.satin_method == StitchType::SStitch.id() {
        splitter.sew_s(sewn, &short, meter)?
    } else if zigzag {
        splitter.sew_zigzag(sewn, &short, meter)?
    } else {
        splitter.sew(sewn, &short, meter)?
    };
    Ok(Top { placed, stitches, peaks: zigzag.then(|| Peaks::of(&short)).flatten() })
}

#[cfg(test)]
mod tests {
    use stitchcraft_params::{Family, ParamSet};

    use super::*;

    #[test]
    fn the_setting_applies_to_every_stroke_and_satin_stitch_type() {
        let of = |families: &[Family]| -> Vec<StitchType> { StitchType::ALL.iter().copied().filter(|t| families.contains(&t.family())).collect() };
        assert_eq!(STROKES_AND_SATINS, of(&[Family::Stroke, Family::Satin]));
        assert_eq!(SATINS, of(&[Family::Satin]));
    }

    #[test]
    fn one_underlay_that_is_on_is_enough_and_none_is_not() {
        let with = |key: Option<&str>| {
            let mut params = ParamSet::new();
            for underlay in [CENTER_WALK_UNDERLAY, CONTOUR_UNDERLAY, ZIGZAG_UNDERLAY] {
                params.set(underlay, if key == Some(underlay) { "true" } else { "false" });
            }
            SatinParams::from_set(&params).unwrap().params.underlaid()
        };
        assert_eq!([CENTER_WALK_UNDERLAY, CONTOUR_UNDERLAY, ZIGZAG_UNDERLAY].map(|key| with(Some(key))), [true; 3]);
        assert!(!with(None));
    }

    #[test]
    fn the_satin_column_key_is_the_toggle_s() {
        let toggle = SatinParams::SPECS.iter().find(|spec| spec.key == SATIN_COLUMN);
        assert!(toggle.is_some_and(|spec| spec.kind == stitchcraft_params::Kind::Toggle && spec.applies_to == STROKES_AND_SATINS));
    }

    #[test]
    fn the_underlay_keys_are_toggles_and_push_compensation_a_pair_of_lengths() {
        for key in [CENTER_WALK_UNDERLAY, CONTOUR_UNDERLAY, ZIGZAG_UNDERLAY] {
            let spec = SatinParams::SPECS.iter().find(|spec| spec.key == key);
            assert!(spec.is_some_and(|spec| spec.kind == stitchcraft_params::Kind::Toggle), "{key}");
        }
        let push = SatinParams::SPECS.iter().find(|spec| spec.key == PUSH_COMPENSATION);
        assert!(push.is_some_and(|spec| matches!(spec.kind, stitchcraft_params::Kind::LengthPair { .. })));
        for key in [START_AT_NEAREST_POINT, END_AT_NEAREST_POINT] {
            let spec = SatinParams::SPECS.iter().find(|spec| spec.key == key);
            assert!(spec.is_some_and(|spec| spec.kind == stitchcraft_params::Kind::Toggle), "{key}");
        }
    }
}
