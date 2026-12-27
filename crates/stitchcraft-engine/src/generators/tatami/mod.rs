//! Tatami fill (milestone M5): parallel rows of running stitches across a fill's area, the needle points
//! of neighbouring rows offset so that they never line up into furrows (`docs/src/design/algorithms/fills.md`).
//!
//! A fill sews the drawing's shape with Ink/Stitch's stitches: its region is the area the drawing shows
//! ([`crate::normalize::region`]), the rows across it lie where Ink/Stitch lays them ([`rows`]), and the
//! needle points along each row lie where Ink/Stitch places them ([`stitches`]). Each part's rows are sewn
//! once each, in the order Ink/Stitch routes them (`route`, on a graph kept in Ink/Stitch's order by `graph`,
//! measured along the part's rings by `rings`), part after part ([`sew`]). Between rows the needle travels
//! under the rows sewn after it (`underpath`), kept inside the part (`clamp`), or with `underpath` off along
//! the outline (`travel`). Where a point or a stitch lies against the part's rings is worked out from the
//! nearby ring sides alone (`sides`). Before its top rows each part sews its underlay: rows farther apart,
//! square to the top rows unless set otherwise, a layer for each angle, each sewn as the top rows are
//! ([`TatamiParams::underlay`]), on the part shrunk by the underlay's inset. The top rows cover the part
//! grown by `expand_mm` ([`TatamiParams::fill`]). The top rows reach past their ends by the pull compensation
//! a satin's stitches share (`generators::pull`), and where the route leaves a stretch of rows, rows past its
//! last fill the gap the fabric can open there (`gaps`).

pub(crate) mod clamp;
#[cfg(test)]
pub(crate) mod fixture;
mod gaps;
mod graph;
pub(crate) mod rings;
mod route;
pub mod rows;
pub mod sew;
pub(crate) mod sides;
pub mod stitches;
mod travel;
mod underpath;

use stitchcraft_core::Mm;
use stitchcraft_params::{Origin, Stability, StitchType, normalized_angle, params};

use crate::generators::running::RunningParams;
use crate::generators::tatami::rows::Grid;
use crate::generators::tatami::sew::{Fill, Layer, Pull, Travel};
use crate::generators::tatami::stitches::Stitching;

/// The stitch types a tatami fill's own settings apply to.
const TATAMI: &[StitchType] = &[StitchType::TatamiFill];

/// The stitch types whose turns between rows `turn_stitches` keeps: the tatami fill and the guided fill,
/// whose rows are routed as the tatami fill's are.
const TURNED: &[StitchType] = &[StitchType::TatamiFill, StitchType::GuidedFill];

/// The key of the angle of a fill's rows ([`TatamiParams::angle`]), which an SVG file's clone turns with it.
pub const ANGLE: &str = "angle";

/// The key of the switch that keeps the turns between rows as stitches ([`TatamiParams::turn_stitches`]),
/// which automatic digitizing sets on its fills and a host's dialog may leave out.
pub const TURN_STITCHES: &str = "turn_stitches";

/// The key of the switch that keeps a fill's needle points clear of its rows' ends
/// ([`TatamiParams::clear_row_ends`]), which automatic digitizing sets on its fills.
pub const CLEAR_ROW_ENDS: &str = "clear_row_ends";

/// The key of the cloth a fill's rows leave in a gap they end on ([`TatamiParams::open_gaps_mm`]), which automatic
/// digitizing sets on small letters.
pub const OPEN_GAPS: &str = "open_gaps_mm";

/// The key of the order a fill's rows are sewn in ([`TatamiParams::rows_order`]), which automatic digitizing
/// sets on the pieces it sews as rows.
pub const ROWS_ORDER: &str = "rows_order";

/// [`ROWS_ORDER`]'s value that sews the rows as the route does, its default.
pub const BY_ROUTE: &str = "route";

/// [`ROWS_ORDER`]'s value that sews the rows in sections (`sew::sections`).
pub const IN_SECTIONS: &str = "sections";

/// [`ROWS_ORDER`]'s value that sews the rows of a letter's piece from near the letter before to near
/// the next (`crate::pipeline::rows_way`, `REQ-FONT-070`); a fill that is no letter's sews its rows as `route` does.
pub const ONWARD: &str = "onward";

/// The key of the switch for a run round a fill's edge after its rows ([`TatamiParams::edge_run`]).
pub(crate) const EDGE_RUN: &str = "edge_run";

/// The stitch types whose rows the end spacing spaces: a tatami fill's own, and a circular fill's circles.
const ROUTED: &[StitchType] = &[StitchType::TatamiFill, StitchType::CircularFill];

/// The stitch types whose needle travels under their rows with `underpath`: a tatami fill's own, and a
/// circular fill's pieces of spiral and a guided fill's lines, which are routed as a tatami fill's rows are.
const TRAVELLED: &[StitchType] = &[StitchType::TatamiFill, StitchType::CircularFill, StitchType::GuidedFill];

/// The stitch types whose rows `skip_last` shortens: those [`TRAVELLED`], and a linear gradient fill's rows
/// and a tartan fill's lines, which are routed as a tatami fill's rows are, though Ink/Stitch's settings
/// window doesn't show it for a tartan.
const SKIPPED: &[StitchType] =
    &[StitchType::TatamiFill, StitchType::CircularFill, StitchType::GuidedFill, StitchType::LinearGradientFill, StitchType::TartanFill];

/// The stitch types its rows, its expand and its underlay apply to: a contour fill takes them as Ink/Stitch's
/// does, sewing its rings the row spacing apart over the part expanded, after the same underlay, a meander
/// fill sews its path over the part expanded after the same underlay, a circular fill its spiral, its
/// circles the row spacing apart, a guided fill its copies of its guide the row spacing apart, and a linear
/// gradient or tartan fill its rows, staggered as a tatami fill's are. An element of a run of underlays first
/// sews its underlay apart when it is one of them (`crate::underlays_first`).
pub(crate) const UNDERLAID: &[StitchType] = &[
    StitchType::TatamiFill,
    StitchType::ContourFill,
    StitchType::MeanderFill,
    StitchType::CircularFill,
    StitchType::GuidedFill,
    StitchType::LinearGradientFill,
    StitchType::TartanFill,
];

/// The key of the setting that turns a fill's underlay on ([`TatamiParams::fill_underlay`]), which the order
/// of a run of underlays first reads alone (`crate::underlays_first`).
pub(crate) const FILL_UNDERLAY: &str = "fill_underlay";

/// The key of how far a fill's area grows before its rows are laid ([`TatamiParams::expand_mm`]).
pub(crate) const EXPAND: &str = "expand_mm";

/// The stitch types each part of whose area grows by `expand_mm`: those [`UNDERLAID`], and a cross stitch
/// fill, whose cells the grown part covers, as in Ink/Stitch.
const EXPANDED: &[StitchType] = &[
    StitchType::TatamiFill,
    StitchType::ContourFill,
    StitchType::MeanderFill,
    StitchType::CircularFill,
    StitchType::GuidedFill,
    StitchType::LinearGradientFill,
    StitchType::TartanFill,
    StitchType::CrossStitch,
];

params! {
    /// Tatami fill: rows of running stitches across the fill's area, the needle points of neighbouring rows
    /// offset so that they never line up. Ink/Stitch's default fill. A contour fill takes its row spacing,
    /// its expand and its underlay from these settings too, a meander fill its expand and its underlay, and a
    /// circular fill all but its gap-filling rows.
    pub struct TatamiParams for UNDERLAID;

    "Rows" {
        /// The direction of the rows, in degrees counter-clockwise from horizontal: 0 sews horizontal rows
        /// and 90 upright ones. A contour fill's rings follow its outline, and a meander fill's path its tile,
        /// and their angle turns only their underlay. A circular fill's angle turns its underlay and the lines
        /// its needle travels along under its spiral.
        angle: Angle = "0", label "Angle";

        /// How far apart the rows are, measured square to them, or a contour fill's rings, or a circular
        /// fill's circles. Rows closer together cover the fabric more fully, and pull it in more. A meander
        /// fill's underlay rows lie 3 of them apart.
        row_spacing_mm: Length = "0.25", label "Row spacing", range (0.1, 100.0);

        /// The spacing of the last rows, for a fill that fades: from the first row the spacing changes
        /// steadily towards it, reaching it the part's height away, in each part of the fill. A circular
        /// fill's circles go from the row spacing at the middle to it at the part's farthest point. Empty,
        /// every row is the row spacing from the next.
        end_row_spacing_mm: OptionalLength = "", label "End row spacing", range (0.1, 100.0), applies ROUTED,
            origin Origin::InkStitchDeviates { deviation: "DEV-FILL-003" };

        /// How far past the drawn edge the top rows reach: each part is grown by this much, with round
        /// corners, before its rows, rings or path are laid, or its cross stitch's cells are chosen. The
        /// thread's pull opens gaps between fills sewn side by side, and this closes them. Negative values pull
        /// the rows in from the edge.
        expand_mm: Length = "0", label "Expand", range (-10.0, 10.0), applies EXPANDED;

        /// Rows sewn again where the fill leaves a stretch of more than 3 rows for another: that many rows
        /// past the stretch's last row, back and forth, before the needle travels on. The rows on the far
        /// side are sewn later, and the fabric between can be pulled apart by then; these close the gap.
        /// Rounded up to an even number, so the needle comes back to where the stretch ended.
        gap_fill_rows: Count = "0", label "Gap-filling rows", range (0, 100), applies TATAMI;
    }

    "Stitches" {
        /// How many rows the needle points take to come back to where they started. Along each row they lie
        /// the longest stitch (`max_stitch_length_mm`) apart, a `staggers`-th of a stitch along from the
        /// row before's, so that neighbouring rows never line them up. A fraction draws diagonals that show
        /// less than whole numbers do. A negative number staggers the rows the other way, and 0 counts as 1,
        /// which lines every row's points up, as in Ink/Stitch. A contour or meander fill staggers its
        /// underlay's rows so.
        staggers: Number = "4", label "Staggers", range (-100.0, 100.0);

        /// Leave out the needle point at the end of each row, or of each piece of a circular fill's spiral. It
        /// lies close to the start of the next, and leaving it out lowers the stitch count and the density
        /// along the fill's edge.
        skip_last: Toggle = "false", label "Skip last stitch", applies SKIPPED;

        /// Keep the turn between 2 rows as a stitch where the rows lie closer together than the shortest
        /// stitch: the turn's 2 needle points move apart along it until the stitch between them is the
        /// shortest stitch. Off, the second of them is left out, as any needle point too near the one before
        /// it is, and every second row then starts up to a stitch inside the outline, which leaves a notch
        /// in the fill's edge there. A guided fill keeps the turns between its lines so too. Automatic
        /// digitizing turns it on for its fills.
        turn_stitches: Toggle = "false", label "Keep turn stitches", applies TURNED,
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Keep the needle points of each row a quarter of the longest stitch, and at most 0.5 mm, from both
        /// ends of the row. The row still starts and ends at its ends. A first or last stitch that this
        /// leaves longer than the longest stitch is split into equal parts. Off, a needle point can lie a
        /// few hundredths of a millimetre inside a row's end, and the needle holes of those short stitches
        /// crowd along the fill's edge. Automatic digitizing turns it on for its fills
        /// (`auto_clear_row_ends`).
        clear_row_ends: Toggle = "false", label "Clear row ends", applies TATAMI,
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The cloth to leave open in a gap that rows end on from both sides, such as a letter's hole or a slot. The
        /// pull compensation takes each end past the edge, and the thread is half its width wider still, so a gap of
        /// under a millimetre closes. The ends on such a gap reach out only as far as leaves this much of it open, and
        /// not at all where it is too narrow for that. 0 lets every row reach as far as its pull compensation takes
        /// it. Automatic digitizing sets it on the letters of small words.
        open_gaps_mm: Length = "0", label "Keep gaps open", range (0.0, 10.0), applies TATAMI,
            origin Origin::StitchCraft, stability Stability::Experimental;
    }

    "Travel" {
        /// Travel between rows, or a circular fill's pieces of spiral, runs inside the fill, under those sewn
        /// after it, which hide it. Off, the needle travels along the fill's outline, where the travel can
        /// show along the edge.
        underpath: Toggle = "true", label "Underpath", applies TRAVELLED;

        /// The order the rows are sewn in. Route: as Ink/Stitch routes them, each row once, the needle
        /// travelling between stretches of rows. Sections: the rows grouped into sections, each sewn back and
        /// forth, the nearest section next, the needle travelling between sections under the rows still to
        /// sew where it can. Onward: for a piece of a letter of a font file, from near the letter before to near
        /// the next, in sections or as the route does, or as the route alone, whichever leaves the least thread
        /// showing between the letters without sewing thick; a fill that is no letter's piece sews as the route
        /// does. Automatic digitizing sets onward on the pieces it sews as rows (`auto_rows_onward`).
        rows_order: Choice = "route", label "Rows order",
            options ["route" => "Route", "sections" => "Sections", "onward" => "Onward"], applies TATAMI,
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Sew a run round the fill's edge after its rows: it draws the ends of the rows as one line, and ends where the
        /// fill is to end. Automatic digitizing sets it on the bold letters it sews as rows.
        edge_run: Toggle = "false", label "Run round the edge", applies TATAMI,
            origin Origin::StitchCraft, stability Stability::Experimental;
    }

    "Underlay" {
        /// Sew underlay before the top rows, a contour fill's rings, a meander fill's path or a circular fill's
        /// spiral: rows of stitches farther apart than the top rows, square to them unless set otherwise. It
        /// holds the fabric still while the fill is sewn and lifts the top rows, so less fabric shows between
        /// them.
        fill_underlay: Toggle = "true", label "Underlay";

        /// The direction of the underlay's rows, in degrees counter-clockwise from horizontal. Several
        /// angles separated by spaces sew a layer of underlay at each, one after another. Empty: square to
        /// the top rows, at the fill's angle plus 90°.
        fill_underlay_angle: OptionalAngleList = "", label "Underlay angle";

        /// How far apart the underlay's rows are, measured square to them. Empty: 3 times the row spacing.
        fill_underlay_row_spacing_mm: OptionalLength = "", label "Underlay row spacing", range (0.1, 100.0);

        /// How far apart the needle points along the underlay's rows are. Empty: the fill's longest stitch
        /// (`max_stitch_length_mm`).
        fill_underlay_max_stitch_length_mm: OptionalLength = "", label "Underlay longest stitch", range (0.1, 25.0);

        /// How far inside the fill's edge its underlay stops: each part is shrunk by this much, with round
        /// corners, before the underlay's rows are laid, so that none of the underlay shows beyond the top
        /// rows. Negative values let it reach past the edge.
        fill_underlay_inset_mm: Length = "0", label "Underlay inset", range (-10.0, 10.0);

        /// Leave out the needle point at the end of each underlay row, as `skip_last` does for the top rows.
        fill_underlay_skip_last: Toggle = "false", label "Skip last underlay stitch";

        /// Travel between the underlay's rows runs inside the fill, under the underlay rows sewn after it.
        /// Off, the needle travels along the fill's outline.
        underlay_underpath: Toggle = "true", label "Underlay underpath";
    }
}

impl TatamiParams {
    /// Where the rows lie.
    pub fn grid(&self) -> Grid {
        Grid { angle: self.angle, spacing: self.row_spacing_mm.get(), end_spacing: self.end_row_spacing_mm.map(Mm::get) }
    }

    /// How the rows are stitched, in stitches as long as the element's `longest`, with the random lengths
    /// its `running` settings turn on.
    pub fn stitching(&self, longest: Mm, running: &RunningParams) -> Stitching {
        Stitching {
            grid: self.grid(),
            length: longest.get(),
            staggers: self.staggers,
            skip_last: self.skip_last,
            jitter: running.enable_random_stitch_length.then_some(running.random_stitch_length_jitter_percent / 100.0),
            clear_ends: self.clear_row_ends,
            sections: self.rows_order == IN_SECTIONS,
        }
    }

    /// The fill as it is sewn: its top rows, stitched with the element's `longest` stitch and the random
    /// lengths its `running` settings turn on, lengthened by `pull` and with the gap-filling rows, over each
    /// part grown by `expand_mm`, after its underlay over each part shrunk by `fill_underlay_inset_mm`, the
    /// needle travelling as `travel` says. With `force_locks`, the element's `force_lock_stitches`, locks
    /// part the pieces of top rows `expand_mm` cuts a part into.
    pub fn fill(&self, longest: Mm, running: &RunningParams, travel: Travel, pull: Pull, force_locks: bool) -> Fill {
        let gap_rows = usize::try_from(self.gap_fill_rows.div_ceil(2) * 2).unwrap_or(usize::MAX);
        Fill {
            turns: self.turn_stitches,
            top: Layer { stitching: self.stitching(longest, running), travel, pull: Pull { open: self.open_gaps_mm.get(), ..pull }, gap_rows },
            expand: self.expand_mm.get(),
            underlay: self.underlay(longest, travel),
            inset: self.fill_underlay_inset_mm.get(),
            force_locks,
            edge_run: self.edge_run,
        }
    }

    /// The layers of underlay, one for each underlay angle in turn, or none with `fill_underlay` off, as
    /// Ink/Stitch sews them. With no angle set, one square to the top rows. A layer's rows lie evenly the
    /// underlay's row spacing apart (3 times the row spacing unless set), and are stitched on the stagger
    /// grid with the fill's staggers, in stitches of the underlay's longest stitch (the element's
    /// `longest` unless set). The needle travels as `travel` says, under the rows with
    /// `underlay_underpath`. Ink/Stitch gives underlay no pull compensation and no gap-filling rows.
    pub fn underlay(&self, longest: Mm, travel: Travel) -> Vec<Layer> {
        if !self.fill_underlay {
            return Vec::new();
        }
        let spacing = self.fill_underlay_row_spacing_mm.map_or(3.0 * self.row_spacing_mm.get(), Mm::get);
        let length = self.fill_underlay_max_stitch_length_mm.unwrap_or(longest).get();
        let angles = self.fill_underlay_angle.clone().unwrap_or_else(|| vec![normalized_angle(self.angle + 90.0)]);
        let travel = Travel { underpath: self.underlay_underpath, ..travel };
        let layer = |angle| Layer {
            stitching: Stitching {
                grid: Grid { angle, spacing, end_spacing: None },
                length,
                staggers: self.staggers,
                skip_last: self.fill_underlay_skip_last,
                jitter: None,
                clear_ends: false,
                sections: false,
            },
            travel,
            pull: Pull::default(),
            gap_rows: 0,
        };
        angles.into_iter().map(layer).collect()
    }
}

#[cfg(test)]
mod tests {
    use stitchcraft_params::ParamSet;

    use super::*;

    const TRAVEL: Travel = Travel { length: 2.5, tolerance: 0.2, min_stitch: 0.3, underpath: false, jump: 3.0 };

    /// The tatami settings `pairs` give.
    fn read(pairs: &[(&str, &str)]) -> TatamiParams {
        TatamiParams::from_set(&pairs.iter().copied().collect::<ParamSet>()).unwrap().params
    }

    #[test]
    fn req_fill_tat_011_the_underlay_s_layers_come_from_its_settings() {
        let longest = Mm::new(4.0).unwrap();
        // By default one layer, square to the top rows and 3 times as far apart, in the fill's longest stitch
        // and with its staggers, travelling under its rows whatever `underpath` says. A layer's rows are
        // evenly spaced, and stitched on the stagger grid.
        let fill = read(&[("angle", "30"), ("row_spacing_mm", "0.4"), ("staggers", "3"), ("end_row_spacing_mm", "1"), ("underpath", "false")]);
        let stitching = Stitching {
            grid: Grid { angle: 120.0, spacing: 3.0 * 0.4, end_spacing: None },
            length: 4.0,
            staggers: 3.0,
            skip_last: false,
            jitter: None,
            clear_ends: false,
            sections: false,
        };
        assert_eq!(
            fill.underlay(longest, TRAVEL),
            [Layer { stitching, travel: Travel { underpath: true, ..TRAVEL }, pull: Pull::default(), gap_rows: 0 }]
        );
        // The fill's angle plus 90°, turned into (−180, 180] as an angle typed in is.
        assert_eq!(read(&[("angle", "135")]).underlay(longest, TRAVEL)[0].stitching.grid.angle, -135.0);
        // Its own settings, a layer for each angle in turn.
        let own = read(&[
            ("fill_underlay_angle", "0 -45"),
            ("fill_underlay_row_spacing_mm", "2"),
            ("fill_underlay_max_stitch_length_mm", "3"),
            ("fill_underlay_skip_last", "true"),
            ("underlay_underpath", "false"),
        ]);
        let layers = own.underlay(longest, Travel { underpath: true, ..TRAVEL });
        assert_eq!(layers.iter().map(|layer| layer.stitching.grid.angle).collect::<Vec<_>>(), [0.0, -45.0]);
        for layer in layers {
            let Stitching { grid, length, skip_last, .. } = layer.stitching;
            assert_eq!((grid.spacing, length, skip_last, layer.travel.underpath), (2.0, 3.0, true, false));
        }
        assert_eq!(read(&[("fill_underlay", "false")]).underlay(longest, TRAVEL), Vec::new());
    }

    #[test]
    fn req_fill_tat_012_the_fill_grows_its_top_rows_and_shrinks_its_underlay_as_set() {
        let longest = Mm::new(4.0).unwrap();
        let running = RunningParams::from_set(&ParamSet::new()).unwrap().params;
        let set = [("angle", "10"), ("expand_mm", "0.5"), ("fill_underlay_inset_mm", "-0.25")];
        let fill = read(&set).fill(longest, &running, TRAVEL, Pull::default(), false);
        assert_eq!((fill.expand, fill.inset), (0.5, -0.25));
        let top = Layer { stitching: read(&set).stitching(longest, &running), travel: TRAVEL, pull: Pull::default(), gap_rows: 0 };
        assert_eq!(fill.top, top);
        assert_eq!(fill.underlay, read(&set).underlay(longest, TRAVEL));
        // Neither, by default.
        let plain = read(&[]).fill(longest, &running, TRAVEL, Pull::default(), false);
        assert_eq!((plain.expand, plain.inset), (0.0, 0.0));
    }

    #[test]
    fn req_fill_tat_007_the_top_rows_alone_get_the_pull_compensation_and_an_even_number_of_gap_rows() {
        let longest = Mm::new(4.0).unwrap();
        let running = RunningParams::from_set(&ParamSet::new()).unwrap().params;
        let pull = Pull { mm: [0.5, 0.25], share: [0.1, 0.0], open: 0.0 };
        for (rows, even) in [("0", 0), ("1", 2), ("2", 2), ("3", 4)] {
            let fill = read(&[("gap_fill_rows", rows)]).fill(longest, &running, TRAVEL, pull, false);
            assert_eq!((fill.top.pull, fill.top.gap_rows), (pull, even), "{rows}");
            assert!(fill.underlay.iter().all(|layer| layer.pull == Pull::default() && layer.gap_rows == 0), "{rows}");
        }
    }
}
