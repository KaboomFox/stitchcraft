//! The settings of automatic digitizing's rules (`REQ-AUTO-020`): StitchCraft's own parameters, registered
//! as any other (`docs/src/design/params.md`), which no stitch type reads.
//!
//! Each rule goes by a value (`docs/src/design/image-to-embroidery.md` › Settings), in 3 tiers. A shape says
//! which stitch it sews as, or leaves the choice to the rules ([`STITCH`]). A design leans the rules towards
//! satin columns or towards fills, fills its uneven parts or not, and gives its fills one angle, beside
//! the overlap, the extra width, the background and the base layer. The bounds themselves are the
//! advanced settings ([`ADVANCED`]): the widest satin column, the narrowest triple run, the least slenderness,
//! the most a width varies, the farthest a column reaches from its line, the narrowest piece of a fill, the smallest area, and the 2 limits of what the top
//! thread may leave to the base layer. MC-8 confirms the values on the machine or changes them, and a picture
//! can need others, so each is a parameter of the shape it digitizes, read when the shape is digitized
//! ([`AutoParams`]). A shape that sets none takes the defaults, as every shape does with `--auto`, and the
//! requirements give the defaults as their numbers. VectorCraft's Auto effect (M13.7) sets them from its
//! dialog, for the object it is on and the paths inside the group or the layer it is on, but for the advanced
//! ones, which `stitch plan --set` sets on every automatic shape.
//!
//! They apply to no stitch type ([`AUTOMATIC`]): an automatic element reads them before it is sewn as any,
//! and the elements it becomes don't, so no stitch family's dialog shows them. The registry's audit keeps
//! them StitchCraft's own, since Ink/Stitch digitizes nothing automatically.

use stitchcraft_params::{AUTOMATIC, Origin, Stability, params};

use crate::design::DesignSettings;

/// The key of the stitch a shape asks for.
pub const STITCH: &str = "auto_stitch";
/// The key of the choice between satin columns and fills.
pub const PREFER: &str = "auto_prefer";
/// The key of the switch that fills uneven parts.
pub const FILL_UNEVEN: &str = "auto_fill_uneven";
/// The key of the switch that sews an outline round each fill.
pub const FILL_OUTLINE: &str = "auto_fill_outline";
/// The key of the switch that orders the shapes of each turn of a thread together (`REQ-AUTO-240`).
pub const TOUR: &str = "auto_tour";
/// The key of the switch that sews the narrow parts of an area as rows (`REQ-AUTO-226`).
pub const NARROW_ROWS: &str = "auto_narrow_rows";
/// The key of the switch that keeps the needle points of the rows of the pieces sewn as rows clear of their
/// ends (`REQ-AUTO-230`).
pub const ROW_ENDS: &str = "auto_clear_row_ends";
/// The key of the switch that sews each piece of a letter sewn as rows onward, from the letter before to the next
/// (`REQ-FONT-070`).
pub const ROWS_ONWARD: &str = "auto_rows_onward";
/// The key of the switch that keeps the openings of small letters open (`REQ-AUTO-249`).
pub const OPEN_LETTERS: &str = "auto_open_letters";
/// The key of the height up to which the letters of a word sew as lines (`REQ-AUTO-276`).
pub const LINE_LETTERS: &str = "auto_line_letters_mm";
/// The key of the switch that sews small letters drawn in 2 shades in one (`REQ-AUTO-277`).
pub const WHOLE_LETTERS: &str = "auto_whole_letters";
/// The key of the switch that sews the frames of a picture as satin (`REQ-AUTO-250`).
pub const SATIN_FRAMES: &str = "auto_satin_frames";
/// The key of the switch that joins the letters of a word at their foot (`REQ-AUTO-253`, `REQ-FONT-071`).
pub const JOIN_LETTERS: &str = "auto_join_letters";
/// The key of the switch that keeps the thin letters of a picture and the dots of its letters (`REQ-AUTO-255`).
pub const KEEP_LETTERS: &str = "auto_keep_letters";
/// The key of the switch that sews a drawing's lines clean (`REQ-AUTO-258` to `REQ-AUTO-260`).
pub const CLEAN_LINES: &str = "auto_clean_lines";
/// The key of the switch that sews the details last.
pub const DETAILS_LAST: &str = "auto_details_last";
/// The key of the switch that sews the details before the area round them (`REQ-AUTO-274`).
pub const DETAILS_FIRST: &str = "auto_details_first";
/// The key of the switch that threads each thread once where the shapes allow it.
pub const THREAD_ONCE: &str = "auto_thread_once";
/// The key of whether a glyph of a font file is routed inside it (`REQ-FONT-051`).
pub const GLYPH_ROUTE: &str = "auto_glyph_route";
/// The key of the narrowest lettering column (`REQ-FONT-060`).
pub const LETTERING_COLUMN: &str = "auto_min_lettering_column_mm";
/// The key of the fills' angle.
pub const FILL_ANGLE: &str = "auto_fill_angle";
/// The key of the switch that turns the rows of areas that touch apart (`REQ-AUTO-280`).
pub const TURN_FILLS: &str = "auto_turn_fills";
/// The key of the widest satin column.
pub const MAX_SATIN_WIDTH: &str = "auto_max_satin_width_mm";
/// The key of the widest split satin column.
pub const MAX_SPLIT_SATIN_WIDTH: &str = "auto_max_split_satin_width_mm";
/// The key of the narrowest triple run.
pub const MIN_TRIPLE_RUN_WIDTH: &str = "auto_min_triple_run_width_mm";
/// The key of the least slenderness of a column.
pub const MIN_SLENDERNESS: &str = "auto_min_slenderness";
/// The key of the most a column's width varies.
pub const MAX_UNEVENNESS: &str = "auto_max_unevenness";
/// The key of the least a thin line's width varies for it to merge into its neighbour.
pub const MIN_LINE_UNEVENNESS: &str = "auto_min_line_unevenness";
/// The key of the least likeness of the picture that merging thin lines keeps.
pub const MIN_LIKENESS: &str = "auto_min_likeness";
/// The key of the farthest a column reaches from its centre line.
pub const MAX_REACH: &str = "auto_max_reach";
/// The key of the narrowest piece that stays in a fill.
pub const MIN_FILL_WIDTH: &str = "auto_min_fill_width_mm";
/// The key of the overlap.
pub const OVERLAP: &str = "auto_overlap_mm";
/// The key of how far past its drawn edge a shape sews, [`AutoParams::auto_extra_width_mm`].
pub const EXTRA_WIDTH: &str = "auto_extra_width_mm";
/// The key of the warning's limit of thread on a spot, in fills: what `stitch inspect` judges a file's
/// thickest spot by.
pub const THICK_WARN_FILLS: &str = "auto_thick_warn_fills";
/// The key of the most thread on a spot that planning aims at, the cap's level, in fills.
pub const THICK_CAP_FILLS: &str = "auto_thick_cap_fills";
/// The key of the shortest uncovered jump that a stop goes before (`REQ-AUTO-231`).
pub const STOP_JUMP: &str = "auto_stop_jump_mm";
/// The key of the most stops before jumps (`REQ-AUTO-231`).
pub const STOPS: &str = "auto_stops";
/// The key of the overlap under a part's satin column.
pub const COLUMN_OVERLAP: &str = "auto_column_overlap_mm";
/// The key of how far a satin column reaches under a later satin column.
pub const COLUMN_REACH: &str = "auto_column_reach_mm";
/// The key of the smallest area.
pub const MIN_AREA: &str = "auto_min_area_mm2";
/// The key of how far before a point a satin column's pull compensation tapers (`REQ-AUTO-183`).
pub const TAPER: &str = "auto_point_taper_mm";
/// The key of the width below which an automatic satin column sews as an even zigzag (`REQ-AUTO-219`).
pub const EVEN_BELOW: &str = "auto_even_zigzag_below_mm";
/// The key of the choice that sews open satin columns as an even zigzag too (`REQ-AUTO-219`).
pub const EVEN_OPEN: &str = "auto_even_zigzag_open";
/// The key of the switch that mitres a satin line's sharp corners (`REQ-AUTO-233`).
pub const CORNERS_MITRED: &str = "auto_mitred_corners";
/// The key of the choice of where a satin column's crowded needle points move in.
pub const SHORT_STITCHES: &str = "auto_short_stitches";
/// The value of [`SHORT_STITCHES`] that moves a column's crowded points in as it is made (`REQ-AUTO-173`).
pub const CROWDED: &str = "crowded";
/// The value of [`SHORT_STITCHES`] with which the cap pulls a column's crowded points in below the warning's
/// limit too, at its tight turns and where a later shape covers the new end (`REQ-AUTO-195`).
pub const KNOTS: &str = "knots";
/// The key of the switch that leaves the background out.
pub const IGNORE_BACKGROUND: &str = "auto_ignore_background";

/// The key of the choice of how much of a picture's plain paper is left out.
pub const PAPER: &str = "auto_paper";
/// The value of [`PAPER`] that leaves out the paper a drawn outline encloses too.
pub const PAPER_INSIDE: &str = "inside";
/// The value of [`PAPER`] that leaves out a ground of any colour, with all of its colour that outlines enclose: the cloth has it.
pub const PAPER_ANY: &str = "any";
/// The value of [`PAPER`] that leaves out no paper but the lowest shape, as of a picture cut out of its paper already.
pub const PAPER_LOWEST: &str = "lowest";

/// The section of the settings that no dialog shows: the bounds of the rules, set on the command line
/// (`stitch plan --set`) or in a document. The Auto effect's dialog leaves its parameters out.
pub const ADVANCED: &str = "Advanced";

/// The longest satin stitch a machine sews well, in millimetres, and so the widest satin column a shape can
/// ask for: longer satin stitches lie loose and snag. It is the machine's limit, the same for every machine
/// profile so far, so a design may set its widest satin column lower and never higher. MC-8 confirms it.
pub const LONGEST_SATIN_STITCH: f64 = 7.0;

/// The widest a person may set a split satin column, in millimetres (`auto_max_split_satin_width_mm`). The
/// trade sews satin up to about 10 mm wide with split stitches, and the reference profile's longest stitch is
/// 12 mm: a column any wider is a fill.
pub const WIDEST_SPLIT_SATIN: f64 = 12.0;

params! {
    /// Automatic digitizing: the settings of the rules that choose the stitches of a shape without settings
    /// from its geometry. Each rule goes by the settings of the shape it digitizes, and a shape that sets none
    /// takes the defaults, as every shape does with `--auto`. The machine checkpoint MC-8 confirms the
    /// defaults or changes them. The settings of the last section, Advanced, are the rules' bounds: no dialog
    /// shows them, and `stitch plan --set` sets them.
    pub struct AutoParams for AUTOMATIC;

    "Stitches by shape" {
        /// The stitch the shape sews as. Left at `auto`, each part of it sews by the first rule that it
        /// matches, from its geometry. `run` sews every part as a running stitch along its centre lines,
        /// `satin` sews each part no wider than the widest satin column as satin columns along them, and
        /// `fill` fills the shape whole. A part that can't sew as asked goes by the rules: a speck, a part
        /// without a centre line, and for `satin` a part too narrow or too wide for a column.
        auto_stitch: Choice = "auto", label "Stitch",
            options ["auto" => "Chosen by the rules", "run" => "Running stitch", "satin" => "Satin columns", "fill" => "Tatami fill"],
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Which way the rules lean where a part could sew as satin columns or as a fill. `satin` moves 3
        /// bounds together by half, so that more parts sew as columns: the least slenderness is divided by
        /// 1.5, and the most a width varies and the narrowest piece that stays in a fill are multiplied by
        /// it. `fill` moves them the other way, and `balanced` leaves them as they are set.
        auto_prefer: Choice = "balanced", label "Satin or fill",
            options ["satin" => "Prefer satin columns", "balanced" => "Balanced", "fill" => "Prefer fills"],
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether a part of several centre lines whose width varies along them is filled. On, such a part
        /// is a tatami fill: the ragged patches of a traced photo sew flat, and a ragged thin line merges
        /// into the area beside it. Off, it sews a satin column along each line, and a thin line runs along
        /// its middle, as a drawing made of strokes of changing width may want.
        auto_fill_uneven: Toggle = "true", label "Fill uneven parts",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The angle of the rows of every fill that automatic digitizing makes, as a fill's `angle` gives
        /// it. At 0, the default, areas that touch are turned apart from there (`auto_turn_fills`). Any other angle is
        /// kept as it is set, on every fill of the shape.
        auto_fill_angle: Angle = "0", label "Fill angle",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether each fill that automatic digitizing makes sews an outline: a running stitch round its
        /// edge, after its rows, in its own thread. The outline draws the edge of a small shape as one
        /// line, where the ends of its rows would leave its points blunt. It sews only where the edge
        /// shows: not where a shape sewn after the fill covers the edge. The design goes by the setting of
        /// its lowest automatic shape.
        auto_fill_outline: Toggle = "true", label "Outline round fills",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether the parts of an area narrow enough for satin columns or a running stitch sew as rows
        /// instead, as a glyph's do. On, each connected piece of such a shape, a letter or a dot, is a plain
        /// tatami fill of its own, edge to edge, with no outline, no underlay of its own and 0.2 mm of pull
        /// compensation at each row's end, and the pieces sew nearest next. Off, such a part sews satin
        /// columns, or a running stitch along its middle, as the rules choose. A shape that names its stitch
        /// with `auto_stitch` sews as named either way.
        auto_narrow_rows: Toggle = "true", label "Narrow parts as rows",
            origin Origin::StitchCraft, stability Stability::Experimental;
    }

    "Neighbours" {
        /// How far an area reaches under each shape sewn after it that it touches, and how far inside the
        /// edge of an area, or of a part sewn as a line or a column, that is sewn after it and covers it the
        /// area is cut away. The thread pulls stitches in
        /// from the edges of their shape, and without the overlap fabric shows between shapes that only
        /// meet. A satin column reaches as far past a rail that a shape sewn after it runs along.
        auto_overlap_mm: Length = "1", label "Overlap", range (0.0, 2.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How far past its drawn edge the thread of every shape ends, on each side, for what the cloth pulls it
        /// in. Rows, satin columns and the runs round fills all go by it. At 0.2 mm, half a thread's width, the
        /// needle goes down on the drawn edge.
        auto_extra_width_mm: Length = "0.1", label "Extra width", range (0.0, 2.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// What `auto_extra_width_mm` was before it: how far a satin column's needle points lay past its edge. A
        /// document that sets it and not that one sews with the extra width it comes to, and is told so.
        auto_pull_compensation_mm: OptionalLengthWithZero = "", label "Pull compensation", range (0.0, 2.0),
            origin Origin::StitchCraft, stability Stability::Deprecated { use_instead: Some(EXTRA_WIDTH) };

        /// Over how many millimetres before a point a satin column's pull compensation falls to 0, so that a
        /// shape that tapers to a point, such as a sun's ray, sews to a point. Each satin column gets it as its
        /// `point_taper_mm` unless its shape sets that. At 0 a point keeps the whole compensation and ends
        /// blunt, as wide as twice the pull compensation.
        auto_point_taper_mm: Length = "2", label "Point taper", range (0.0, 5.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether the lowest shape is left out when it is the picture's background: an area under the
        /// other shapes that covers the whole design, in white, cream or light grey, as paper is. Sewing the paper
        /// doubles the stitches and stiffens the design. A background in another colour sews, unless `auto_paper` is `any`. What shows of it inside the picture sews
        /// still, as a white disc on a badge traced with its colours stacked does. Off, all of it that shows
        /// sews, as of any area.
        auto_ignore_background: Toggle = "true", label "Leave out the background",
            origin Origin::StitchCraft, stability Stability::Experimental;
    }

    "Base layer" {
        /// Whether one base layer sews first under the whole design: an open fill under what the
        /// automatic shapes paint together, every stitch of it underlay. On fabric of another
        /// colour than the design, thread of one colour then lies under a slit between 2 shapes. The fills
        /// on it sew no underlay of their own. Off, each fill sews the underlay of its settings. The design
        /// goes by the settings its lowest automatic shape has for the base layer.
        auto_base_layer: Toggle = "true", label "Base layer",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How long the base layer's stitches are. Its rows lie this length times 0.866 apart, so that
        /// its needle points make triangles with sides this long, as the stitches of Ink/Stitch's
        /// Knockdown Fill do. Shorter stitches hide more of the fabric and sew longer.
        auto_base_stitch_length_mm: Length = "3", label "Base layer's stitch length", range (1.0, 6.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether the base layer keeps the holes of the design's outer shape. Off, it sews across them.
        auto_base_keep_holes: Toggle = "true", label "Base layer keeps holes",
            origin Origin::StitchCraft, stability Stability::Experimental;
    }

    "Advanced" {
        /// The widest a line or a part of an area sews as a satin column, and the longest stitch such a
        /// column sews between its rails: satin stitches any longer lie loose. A line up to this wide is a
        /// satin column as wide as the line, and a wider one fills the area it paints. A part of an area
        /// wider than this somewhere is filled. As a traced picture's layers are flattened, an area that
        /// is filled is filled whole under the areas that fill its holes. The value is the machine's
        /// longest satin stitch, so a shape may set it lower and never higher.
        auto_max_satin_width_mm: Length = "7", label "Widest satin column",
            range (DesignSettings::MIN_SATIN_STROKE_WIDTH.get(), LONGEST_SATIN_STITCH),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The widest a part of an area, or a line, sews as one satin column whose stitches are split, when it
        /// is wider than the widest satin column. Such a part has one centre line, and its width varies by no
        /// more than `auto_max_unevenness`: a border, a ring or a bar. Its stitches split into pieces no
        /// longer than the widest satin column, at random places, so that their needle holes don't line up.
        /// At its default, the widest satin column, no part is split, and every part that wide is filled.
        /// The trade sews satin up to about 10 mm wide so. A split column keeps satin's sheen where a fill
        /// reads flat, but it sews thicker than a fill and with about half as much thread again. Off by
        /// default until a sew-out confirms it.
        auto_max_split_satin_width_mm: Length = "7", label "Widest split satin column",
            range (LONGEST_SATIN_STITCH, WIDEST_SPLIT_SATIN),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The narrowest running stitch sewn as a triple run, each stitch sewn 3 times (bean stitch 1). A
        /// line no wider than the design's narrowest satin stroke runs, and from this width it sews bolder
        /// than one stitch, which is as fine as the thread. A narrow part of an area is as wide as the
        /// circles that fit inside it along its centre line.
        auto_min_triple_run_width_mm: Length = "0.5", label "Narrowest triple run", range (0.0, 10.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How long for its width a part is, at the least, to sew as satin columns: its area divided by
        /// its width squared. A part less slender is compact, a blob with no way to run, and is filled. A
        /// rectangle is as slender as it is long for its width, and a disc measures 0.8.
        auto_min_slenderness: Number = "3", label "Least slenderness of a column", range (0.0, 20.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How much the width of a part of several centre lines varies along them, at the most, for it to
        /// sew as satin columns: the standard deviation of its width divided by its width. A part more
        /// uneven is filled, unless `auto_fill_uneven` is off. A part of one centre line isn't held to it:
        /// a leaf and a tapering stroke sew well as one column.
        auto_max_unevenness: Number = "0.3", label "Most a column's width varies", range (0.0, 5.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How much the width of a thin line varies along it, at the least, for it to merge into the shape
        /// beside it (`auto_fill_uneven`): the standard deviation of its width divided by its width. A thin
        /// line is a part narrower than the narrowest satin stroke everywhere. The ragged strands that soft
        /// shading and fur trace into vary by 0.09 to 0.46, and merge. A line drawn with an even pen varies
        /// by less, and sews as a line.
        auto_min_line_unevenness: Number = "0.05", label "Least a merged line's width varies", range (0.0, 5.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The least likeness of the picture that merging thin lines keeps. A part is a piece of one colour of
        /// 1 mm² or more in which a disc a thread across fits, and the likeness is the mean over the colours
        /// of the share of their parts kept. A thin line that touches no other piece of its colour is a part
        /// of its own, and merged into a neighbour of another colour it is a part lost: a twig, the rim of a
        /// petal, a shadow. Such lines merge, those of the colours with the most parts and the smallest first,
        /// while the picture keeps this likeness, and the others sew as lines. At 0 every thin line merges,
        /// and at 1 none that is a part does. Keeping lines adds running stitches and jump threads, and it
        /// changes the order the blocks sew in: the cap (`auto_thick_cap_fills`) keeps the spots that order
        /// piles up within it. Lower it for fewer jump threads where the detail matters less.
        auto_min_likeness: Number = "0.85", label "Least likeness kept when lines merge", range (0.0, 1.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How far a part reaches from one of its centre lines on both sides of the line, at the most, for
        /// it to sew as satin columns: the distance, divided by the radius of the widest circle that fits
        /// inside the part centred on its lines. A column's edges lie as far from its line as that circle
        /// reaches, so it measures 1, on one side or the other. A star measures 1.6 to 2.6: its centre line
        /// runs from one point to another, and its other points lie far from the line on both sides. One
        /// column along that line would sew them as bumps, so a part that reaches farther is filled. A
        /// sharp corner reaches far on one side only, and stays a column.
        auto_max_reach: Number = "1.4", label "Farthest a column reaches from its line", range (1.0, 20.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The narrowest piece of an area that stays in its fill. A piece narrower than this leaves the
        /// fill of an area wider than a satin column and sews by the rules, as a line or as columns. A
        /// piece as wide or wider stays, so that a wing 6 mm wide isn't cut from the fill of its body.
        auto_min_fill_width_mm: Length = "4", label "Narrowest piece of a fill",
            range (DesignSettings::MIN_SATIN_STROKE_WIDTH.get(), LONGEST_SATIN_STITCH),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The smallest area sewn. An area, or a part of one, smaller than this is a speck, which would sew a
        /// knot: it is merged into the area beside it that it shares the longest edge with, or left out
        /// when it shares none.
        auto_min_area_mm2: Area = "1", label "Smallest area", range (0.0, 10.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How far outside the design's outer shape the base layer's edge lies: inside it when negative, so
        /// that no base stitch shows beside a shape once the thread has pulled the shape's edge in. By
        /// default it lies 0.4 mm inside, about as far as the thread pulls an edge in.
        auto_base_offset_mm: Length = "-0.4", label "Base layer's offset", range (-3.0, 3.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Which way the base layer's rows run. `across` sews one layer, its rows across those of the
        /// fills on it, `auto_fill_angle` turned by 90°: the underlay a fill is usually given, once under
        /// the whole design. `lattice` sews 3 layers 60° apart, as Ink/Stitch's Knockdown Fill does. That
        /// holds down the pile of a towel or a fleece, and lays 3 times the thread under the design.
        auto_base_rows: Choice = "across", label "Base layer's rows",
            options ["across" => "Across the fills' rows", "lattice" => "In 3 directions"],
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The largest gap in the top thread that is left to the base layer: a sliver. Where thin shapes
        /// meet, the top thread can leave a place this small bare, and the base layer's thread shows there
        /// in place of the fabric. Nothing sews differently by this value. It is a limit of the check of a
        /// design's cover: a larger gap fails the check, and so does a gap with no base layer under it.
        auto_base_sliver_mm2: Area = "0.4", label "Largest sliver", range (0.0, 2.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The most of the design's area that the top thread may leave bare over the base layer, the
        /// slivers and the places narrower than a thread together. Nothing sews differently by this value.
        /// It is the other limit of the check of a design's cover. A design without a base layer is held to
        /// 0.15 % and to no gap at all.
        auto_base_bare_percent: Percent = "0.5", label "Most left to the base layer", range (0.0, 5.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How many fills of thread over one spot make the design sew thick. A fill is what rows 0.25 mm
        /// apart lay, the default spacing of a fill's rows. Nothing sews differently by this value: planning
        /// warns of a place of 1 mm² or more with as much thread, which a person should look at. One layer of satin
        /// over a fill lays 2 to 3 fills and sews well, and 2 dense layers on a fill, 4, risk broken needles.
        /// It is a starting value for a 75/11 needle and 40-weight polyester thread, which a sew-out has to
        /// confirm. The design goes by the settings its
        /// lowest automatic shape has for the 4 limits of its thickness.
        auto_thick_warn_fills: Number = "4", label "Thread that warns, in fills", range (0.5, 50.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How many fills of thread over one spot fail: the warning gives the area with as much, and the
        /// heat map draws it in its last colour. A value under the warning's limit reads as that limit.
        auto_thick_fail_fills: Number = "6", label "Thread that fails, in fills", range (0.5, 50.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How many needle points to a square millimetre make the design sew thick, the locks left out.
        /// Planning warns of a place of 1 mm² or more with as many. The rows of a fill end at its edge, 5 to
        /// a square millimetre there, so this is what the edges of 3 fills on each other make. A starting
        /// value, as the limit of thread.
        auto_thick_warn_points: Number = "15", label "Needle points that warn, per mm²", range (0.5, 200.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How many needle points to a square millimetre fail, what the edges of 6 fills on each other
        /// make: the warning gives the area with as many. A value under the warning's limit reads as that
        /// limit.
        auto_thick_fail_points: Number = "30", label "Needle points that fail, per mm²", range (0.5, 200.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The most fills of thread a spot of a millimetre sews: what planning aims at. Where a spot sews
        /// more once the design is planned, a last pass and then the cap take thread there that other
        /// stitches cover: travel, the base layer, a shape's thread under later shapes, and a shape's own top
        /// stitches where they are doubled. The cap leaves a satin column's top stitches as they are, adds no
        /// jump thread, and what shows keeps its colour. A note says what is left above the cap, and the
        /// warning comes only at its own limit. A starting value for a 75/11 needle and 40-weight polyester
        /// thread, which a sew-out has to confirm. The design goes by the setting of its lowest automatic
        /// shape.
        auto_thick_cap_fills: Number = "3.25", label "Most thread on a spot, in fills", range (1.0, 50.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Where a satin column's crowded needle points move in. Each stitch runs from rail to rail as it
        /// is made, and a bend keeps its spacing on the inside and opens its outside by a quarter at the
        /// most (`bend_open_percent` 25). `above_limit`: the cap pulls crowded points in only where a spot
        /// would sew above the warning's limit. `knots`, the default: as well, below the limit and down to the
        /// cap, it pulls in only the points of a tight turn, closer than half the spacing to the next point on
        /// their rail, and points whose new end a later shape covers, each by a quarter of its stitch, so that
        /// an edge that shows keeps one row of stitch ends. Above the limit the cap then goes on past a spot
        /// it can't lower, to the others.
        /// `crowded`: as before M13.58, the outside keeps the spacing, and every point closer than 0.35 mm
        /// to the one before it on its rail moves in, by a quarter of its stitch and then by half. A shape
        /// that sets its own short-stitch settings keeps them in each case.
        auto_short_stitches: Choice = "knots", label "Short stitches",
            options ["above_limit" => "Only above the limit", "knots" => "At tight turns", "crowded" => "Where points crowd"],
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether a detail sews after the larger areas round it, where that costs no thread change: an
        /// automatic area that the shapes round it close in on, smaller than an area it meets, as an eye is in
        /// the fur round it. Sewn last, the detail keeps the later fills' rows off its edge. Off by default:
        /// a fill that moves for a detail can wait for a later batch of its thread, which adds jump threads
        /// to cut by hand, and on traced photos it shows no more of the picture. Turn it on where an eye or a
        /// mark must keep its edge clear. The design goes by the setting of its lowest automatic shape.
        auto_details_last: Toggle = "false", label "Details sew last",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether a mark, an eye or a nose sews before the larger area round it, which then covers the threads that
        /// jump from one detail to the next. Small letters stay on top. The area is sewn round the detail, so
        /// that the detail shows as it is drawn. Off by default, since the area's own thread may have to jump
        /// more then. `stitch plan` plans a picture both ways and takes this one where it leaves clearly less
        /// loose thread in sight and no colour goes under. A document sews as this setting says. With
        /// `auto_details_last` on it does nothing. The design goes by the setting of its lowest automatic shape.
        auto_details_first: Toggle = "false", label "Details sew first",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether each thread is threaded once wherever the shapes as drawn allow it. On, the default, a line
        /// that borders a fill sews after it only where that costs no thread change, and otherwise with its
        /// thread, before the fill, whose rows then end on it: a design of 6 threads is threaded 6 times. Off, a
        /// line sews after every fill it borders and covers the fill's edge, even where its thread is then
        /// threaded again, as a machine with several needles that changes thread by itself allows. Where a
        /// shade is drawn both under and over another, no order threads each thread once, and `SC-W0925` names
        /// the shapes. Thickness comes first: where threading once leaves a spot above the warning's limit and
        /// the order with each line after its fills doesn't, the design sews in that order, and `SC-W0927` says
        /// how many more times its threads are threaded. The design goes by the setting of its lowest automatic
        /// shape.
        auto_thread_once: Toggle = "true", label "Thread each colour once",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether areas that touch sew their rows at angles 30° or more apart. Two areas of like colour then stand
        /// apart, and the fills don't all pull the cloth one way. Of the angles left an area takes the one that breaks
        /// its rows least. Areas of one colour on the same ground share an angle, and parts with strokes up to 3 mm
        /// wide on average, such as small letters, keep their rows. Where the broader parts make up less than 40 % of
        /// the fills, none is turned. It applies to shapes whose `auto_fill_angle` is 0.
        /// Off, every fill sews at that angle. The photo style turns it off, since a photo's many patches look calmer
        /// in level rows.
        auto_turn_fills: Toggle = "true", label "Turn fills that touch apart",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether the shapes that a thread sews one after another are put in order together. The gaps between the
        /// shapes themselves count, a run hidden under shapes sewn later is known, and each fill starts and ends
        /// where it serves the shapes before and after it. That leaves about 4 in 10 fewer loose threads to cut
        /// by hand on a traced photo. Off, the default, the shape whose box is nearest sews next, as on a logo or
        /// a patch, where the few threads gained are not worth letters sewn to and fro between 2 lines. The photo
        /// style turns it on. A fill that would then lay more than 3.25 fills of its own thread on a spot starts
        /// and ends elsewhere, and a design over the warning's limit keeps the nearest next where that sews
        /// thinner. The design goes by the setting of its lowest automatic shape.
        auto_tour: Toggle = "false", label "Order each thread's shapes together",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How far above the warning's limit of thread (`auto_thick_warn_fills`), in fills, a design threaded
        /// once may sew its thickest spot and stay threaded once. Further above, a design whose order with each
        /// line after its fills sews at the limit or under it sews in that order, with more threadings
        /// (`SC-W0927`). Within it the design is not planned again, and `SC-W0928` says so. The thickest spot
        /// reads differently by 0.7 fills in the median design when the measure's grid of 0.5 mm is laid elsewhere,
        /// so an order that reads a little thinner is not known to be. 0.25 fills is one row of a fill more
        /// across a spot of 1 mm. 0 takes the second order whenever it reads at the limit or under it. The
        /// design goes by the setting of its lowest automatic shape.
        auto_thread_once_tolerance_fills: Number = "0.25", label "Kept threaded once above the limit, in fills", range (0.0, 2.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How far a point of an area's outline may move when the outline is smoothed, before anything is
        /// digitized. A traced outline wobbles by less than a thread is wide, and the wobble sews short
        /// stitches and ragged edges. Corners stay, an edge 2 areas share is smoothed once so that no gap
        /// opens, and a ring's area changes by a tenth at most. 0, the default, sews every outline as drawn.
        /// 0.2 mm, half a thread, cut short stitches on every traced picture measured, but it also changes
        /// which parts sew as satin columns, and not always for the better.
        auto_smooth_mm: Length = "0", label "Smooth outlines", range (0.0, 1.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How far an area stays under a satin column that digitizing makes of a part of another shape and
        /// sews after it: the area is cut away that far inside the column's edge, and reaches that far under
        /// it where they meet. Left empty, the default, it is the overlap, as everywhere else, but under a frame
        /// that touches another it is 0.4 mm. A column's
        /// thread pulls its stitches in by up to about 0.4 mm, so less than that may show
        /// fabric between the fill and the column. Less overlap sews thinner where a column edges a fill, but
        /// only a sew-out shows how little is enough. A value above the overlap reads as the overlap. Under
        /// an area, a running line or a satin column drawn as a stroke, lettering's too, the overlap stays.
        auto_column_overlap_mm: OptionalLengthWithZero = "", label "Overlap under a column", range (0.0, 2.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How far a satin column that digitizing makes reaches past its edge where a satin column sewn after
        /// it lies along that edge. The default, 0.4 mm, keeps 2 columns' stitches from lying on each other the whole overlap
        /// wide, which sewed the thickest spots of designs with many columns. 1 mm, the overlap's default,
        /// sews as before. Only a sew-out shows how little is enough: set it higher if fabric shows between 2
        /// columns. A value above the overlap reads as the overlap. Along a fill, or along a line, the column
        /// reaches the overlap as before.
        auto_column_reach_mm: Length = "0.4", label "Reach under a column", range (0.0, 2.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether each glyph of a font file is routed inside it, so that its columns and lines join by runs
        /// under the columns sewn after them instead of by jumps. On, the default, a glyph that jumps inside it
        /// as digitized is planned alone, routed, and keeps its route only where it jumps fewer times and sews
        /// no thicker; a run that would lay too much thread is left out, and `SC-W1131` says so. Off, each
        /// glyph sews as digitized, each jump inside it locked at both ends, as a font sews whose digitizing
        /// is trusted as it is. Each glyph goes by its own setting.
        auto_glyph_route: Toggle = "true", label "Route inside glyphs",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The narrowest satin column a glyph of a font file sews: a 75/11 needle is 0.75 mm across, and a
        /// narrower column sews its stitches into each other's holes. A word whose median stroke is at least
        /// three quarters of this sews all its strokes as satin columns, each stretch narrower than this
        /// widened to it by its pull compensation. A word whose median stroke is narrower sews its strokes
        /// as rows of a plain fill, and `SC-W1133` gives the height from which it sews columns. `SC-W1134` names
        /// a glyph whose strokes are drawn nearer each other than this. Each text goes by its first
        /// glyph's setting.
        auto_min_lettering_column_mm: Length = "0.8", label "Narrowest lettering column", range (0.3, 3.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Below what width a closed satin column, a ring, sews as an even zigzag: each ring narrower than this
        /// gets `even_zigzag` on unless its shape sets it, a picture's and a glyph's alike. It then no longer
        /// sews its first stitch twice where it closes: measured, rings narrower than 5 mm sew thinner there.
        /// At 0, the default, none does, and every column sews as Ink/Stitch sews it: a ring sewn so leaves
        /// the needle on its other edge, and a test sheet jumped twice more.
        auto_even_zigzag_below_mm: Length = "0", label "Even zigzag below", range (0.0, 10.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Sew open satin columns narrower than `auto_even_zigzag_below_mm` as an even zigzag too. Off, only
        /// rings do. An open column sewn so ends on its first rail, where Ink/Stitch's ends on its second, and
        /// the order of a text's columns, chosen for those ends, leaves more jump threads. For a sew-out that
        /// compares the 2 edges of small letters.
        auto_even_zigzag_open: Toggle = "false", label "Even zigzag on open columns",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether each piece sewn as rows, a letter of a text or a picture's narrow part (`auto_narrow_rows`),
        /// keeps its rows' needle points clear of their ends, as a fill's `clear_row_ends` does: a quarter of the
        /// longest stitch, and at most 0.5 mm, from a row's first and last point. A needle point just inside a
        /// row's end makes a stitch of a few hundredths of a millimetre there, and the needle holes of such
        /// stitches crowd along the edges of the letters. Off, the pieces take every needle point of their rows,
        /// as Ink/Stitch's fills do. The other fills that digitizing makes take every needle point either way.
        auto_clear_row_ends: Toggle = "true", label "Clear row ends",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The shortest jump thread that a stop is put before, in millimetres of it that no later stitch
        /// covers. A machine that cuts the thread only at a thread change or a stop leaves a thread on the cloth
        /// at every jump inside a colour. At a stop in the same thread it cuts, waits, and sews on when the start
        /// button is pressed. Shorter jump threads stay, to be cut by hand. A machine that cuts jumps gets no
        /// such stop. The design goes by the setting of its lowest automatic shape.
        auto_stop_jump_mm: Length = "10", label "Shortest jump to stop before", range (1.0, 300.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How many stops a design gets at the most before its longest jump threads (`auto_stop_jump_mm`), the
        /// longest first. Each saves a long thread to cut by hand and costs one press of the start button. At 0
        /// there are none. The design goes by the setting of its lowest automatic shape.
        auto_stops: Count = "3", label "Most stops before jumps", range (0, 20),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether each piece of a letter of a font file sewn as rows is sewn onward (`rows_order` onward): from
        /// near the letter before to near the next, so that few jump threads lie between the letters and hardly
        /// any across one. Of 3 ways each piece takes the one that leaves the least thread showing: its rows in
        /// sections or as Ink/Stitch routes them, both from letter to letter, or routed alone in its letter. A
        /// way that sews thick, or farther past the outline, isn't taken. Off, each piece sews its rows as the
        /// route does, alone in its letter, as every other fill does. Pictures' narrow parts sew as the route
        /// does either way.
        auto_rows_onward: Toggle = "true", label "Letters sewn onward",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether a line sewn as a satin column has its sharp corners mitred. On, the stitches stay square to each
        /// side of a corner that turns by 29° or more and get shorter into it, in one column, and a closed line's
        /// column stops 0.3 mm short of its start, so that its last stitches don't lie on its first. Its bends lie
        /// as closed outside as its straight parts (`closed_bends`). Corners that can't be made so sew as with the
        /// setting off, and `SC-W0219` says why. Off, the stitches turn
        /// round a corner in a fan, long and open outside and crowded inside. An open line whose corners are sharp
        /// and turn by more than 60° then sews a column to each side of the corner.
        auto_mitred_corners: Toggle = "true", label "Mitred corners",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether the letters of a small word sewn as rows turn their rows upright where level ones would close more
        /// of their openings: a hole, a slot or the gap to the next letter under 1 mm wide. All letters of the word turn
        /// together, and the thread goes on to the next letter at the foot of both. A word that lies on several colours
        /// keeps its rows, and so do the letters of a font file. Off, every word sews level rows.
        auto_open_letters: Toggle = "true", label "Open small letters",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// The height of the tallest letters of a word that sew as lines, in millimetres. The strokes of letters so small are about as
        /// wide as a thread, and rows would close their openings. Each letter sews as one line along the middle of its strokes,
        /// there and back, with the arms of a `t` and the serifs. A letter with strokes that a thread doesn't cover, a dot and a
        /// word that lies on several colours keep their rows, as do the letters of a font file. At 0 no letter sews as a line.
        auto_line_letters_mm: Length = "3.4", label "Letters as lines up to", range (0.0, 10.0),
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether the small letters of a word drawn in 2 shades of a colour, a thin line of one round strokes of the other,
        /// sew whole in the shade that stands out most from the ground. Each shade is narrower than a thread, and scraps
        /// of the letters would be lost in the ground. A word has 3 such letters or more. Letters whose strokes are wider
        /// than 1.2 mm keep both shades. In a flat drawing, letters up to 5 mm high sew without the thin line, which would
        /// close their openings. Off, each shade sews as it is drawn.
        auto_whole_letters: Toggle = "true", label "Small letters in one shade",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether a frame, the border round a patch or a badge, sews as a satin column along its middle, its corners mitred.
        /// A frame is a ring 0.8 to 5.5 mm wide, about as wide all along, with a room of 15 mm or more inside. A ring that
        /// scraps of other colours lie along, one whose satin stitches would lean, and one that touches such a ring sew as
        /// rows, and `SC-I0932` says why. A shape with `auto_narrow_rows` off sews no rows, and this doesn't matter to it.
        /// Off, every frame sews as rows, as the other narrow parts of a picture do.
        auto_satin_frames: Toggle = "true", label "Satin frames",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether the thread goes on from letter to letter at the foot of both, or at their head where they come nearer there. On, the
        /// default, a thread of up to 2.5 mm is sewn on so in place of a jump, the dot of an `i` in a font file's text
        /// is reached from the letter's foot, under its rows, and a jump across a word space in such a text goes from foot to
        /// foot. Letters less than 0.6 mm apart sew on where they come nearest: their own thread hides the join. Off,
        /// every thread between letters lies where they come nearest, often at half their height, where it reads as a line struck
        /// through the word, and most of those over 1 mm are jumps to cut by hand.
        auto_join_letters: Toggle = "true", label "Join letters at their foot",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether the small pieces of a picture's letters are sewn: a light `I`, the dot of an `i`, an accent. On, the default, a part
        /// smaller than `auto_min_area_mm2` is kept when it stands in a word of 3 or more pieces of one thread, or nearer to a
        /// letter of one than half its height, or between 2 letters at most as far away as they are high, as a colon with a space on
        /// each side does. On a coloured ground it must stand off the ground and be 0.2 mm wide or more.
        /// It sews as rows, right before its letter, and the thread reaches it up the letter's stem. Off, such a piece is
        /// a speck like any other: it merges into the area beside it, or is left out unless it lies within 1 mm of its shape.
        /// Turn it off where scraps beside the letters of a JPEG file sew.
        auto_keep_letters: Toggle = "true", label "Keep thin letters and dots",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// Whether the lines of a drawing are sewn clean. On, the default, a line sews only where it shows, and 0.6 mm on under
        /// the shape or the line that hides it. Where it goes back over itself it sews once. A border in the fill's own
        /// colour becomes part of the fill. A fill is cut away under a line drawn on it, and stays 0.6 mm under its edge. Off, each line sews
        /// whole, on the fill and on other lines, so that planning may have to take thread out of it.
        auto_clean_lines: Toggle = "true", label "Clean lines",
            origin Origin::StitchCraft, stability Stability::Experimental;

        /// How much of a picture's plain paper is left out with its background: the white, cream or light grey
        /// round a drawing, wherever it lies among the shapes. `around` leaves out the paper round the picture
        /// and what shows of it in the holes of letters and rings on it. White that a drawn outline encloses with
        /// words or a drawing in it, as in a seal, is sewn. `inside` leaves that white out as well. A ground of
        /// another colour is part of the picture and sews. `any` leaves that out too, for cloth of the
        /// ground's colour: white on black for a black shirt. `lowest`
        /// leaves out the background only when it is the lowest shape, which suits a picture cut out of its
        /// paper already. The design goes by the setting of its lowest automatic shape. With
        /// `auto_ignore_background` off, as in the `photo` style, all of it is sewn, unless this is `any`.
        auto_paper: Choice = "around", label "Plain paper left out",
            options ["around" => "Round the picture", "inside" => "Inside outlines too", "any" => "A ground of any colour", "lowest" => "Only as the lowest shape"],
            origin Origin::StitchCraft, stability Stability::Experimental;
    }
}

impl AutoParams {
    /// Whether the shape may be left out as the picture's paper or ground: asked for in any colour, it is in every style.
    pub(super) fn leaves_ground(&self) -> bool {
        self.auto_ignore_background || self.auto_paper == PAPER_ANY
    }
}

#[cfg(test)]
impl AutoParams {
    /// The settings of a shape that sets none of the rules', each its default.
    pub(crate) fn defaults() -> AutoParams {
        AutoParams::from_set(&stitchcraft_params::ParamSet::new()).unwrap().params
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The key of the tolerance of one threading (`REQ-AUTO-215`).
    const TOLERANCE: &str = "auto_thread_once_tolerance_fills";

    #[test]
    fn each_key_names_a_setting_in_the_order_they_are_declared() {
        let keys: Vec<&str> = AutoParams::SPECS.iter().map(|spec| spec.key).collect();
        let shape = [STITCH, PREFER, FILL_UNEVEN, FILL_ANGLE, FILL_OUTLINE, NARROW_ROWS];
        let neighbours = [OVERLAP, EXTRA_WIDTH, "auto_pull_compensation_mm", TAPER, IGNORE_BACKGROUND];
        let base = ["auto_base_layer", "auto_base_stitch_length_mm", "auto_base_keep_holes"];
        let bounds = [
            MAX_SATIN_WIDTH,
            MAX_SPLIT_SATIN_WIDTH,
            MIN_TRIPLE_RUN_WIDTH,
            MIN_SLENDERNESS,
            MAX_UNEVENNESS,
            MIN_LINE_UNEVENNESS,
            MIN_LIKENESS,
            MAX_REACH,
            MIN_FILL_WIDTH,
            MIN_AREA,
        ];
        let cover = ["auto_base_offset_mm", "auto_base_rows", "auto_base_sliver_mm2", "auto_base_bare_percent"];
        let thick = [
            "auto_thick_warn_fills",
            "auto_thick_fail_fills",
            "auto_thick_warn_points",
            "auto_thick_fail_points",
            "auto_thick_cap_fills",
            SHORT_STITCHES,
        ];
        assert_eq!(
            keys,
            [
                &shape[..],
                &neighbours[..],
                &base[..],
                &bounds[..],
                &cover[..],
                &thick[..],
                &[
                    DETAILS_LAST,
                    DETAILS_FIRST,
                    THREAD_ONCE,
                    TURN_FILLS,
                    TOUR,
                    TOLERANCE,
                    "auto_smooth_mm",
                    COLUMN_OVERLAP,
                    COLUMN_REACH,
                    GLYPH_ROUTE,
                    LETTERING_COLUMN,
                    EVEN_BELOW,
                    EVEN_OPEN,
                    ROW_ENDS,
                    STOP_JUMP,
                    STOPS,
                    ROWS_ONWARD,
                    CORNERS_MITRED,
                    OPEN_LETTERS,
                    LINE_LETTERS,
                    WHOLE_LETTERS,
                    SATIN_FRAMES,
                    JOIN_LETTERS,
                    KEEP_LETTERS,
                    CLEAN_LINES,
                    PAPER
                ]
            ]
            .concat()
        );
        // The bounds, the base layer's offset and rows, the 2 limits of the cover's check, the 4 limits of the thickness and its cap, the switches of the details and of one threading, the tolerance of one threading, the fills turned apart, the turns ordered whole, the smoothing, the overlap under a column and the reach under one, the row ends kept clear, the stops before jumps, letters sewn onward, the corners mitred, small letters kept open, the smallest sewn as lines, those in 2 shades whole, frames in satin, letters joined at their foot, and thin letters kept,
        // are the advanced settings, which no dialog shows.
        let advanced: Vec<&str> = AutoParams::SPECS.iter().filter(|spec| spec.group == ADVANCED).map(|spec| spec.key).collect();
        assert_eq!(
            advanced,
            [
                &bounds[..],
                &cover[..],
                &thick[..],
                &[
                    DETAILS_LAST,
                    DETAILS_FIRST,
                    THREAD_ONCE,
                    TURN_FILLS,
                    TOUR,
                    TOLERANCE,
                    "auto_smooth_mm",
                    COLUMN_OVERLAP,
                    COLUMN_REACH,
                    GLYPH_ROUTE,
                    LETTERING_COLUMN,
                    EVEN_BELOW,
                    EVEN_OPEN,
                    ROW_ENDS,
                    STOP_JUMP,
                    STOPS,
                    ROWS_ONWARD,
                    CORNERS_MITRED,
                    OPEN_LETTERS,
                    LINE_LETTERS,
                    WHOLE_LETTERS,
                    SATIN_FRAMES,
                    JOIN_LETTERS,
                    KEEP_LETTERS,
                    CLEAN_LINES,
                    PAPER
                ]
            ]
            .concat()
        );
    }

    #[test]
    fn the_widest_satin_column_is_the_machines_longest_satin_stitch_at_the_most() {
        // A shape may set it lower, never higher: a higher value reads as the longest satin stitch.
        let read = |text: &str| AutoParams::from_set(&[(MAX_SATIN_WIDTH, text)].into_iter().collect()).unwrap();
        assert_eq!(read("5").params.auto_max_satin_width_mm.get(), 5.0);
        let raised = read("9");
        assert_eq!((raised.params.auto_max_satin_width_mm.get(), raised.warnings.len()), (LONGEST_SATIN_STITCH, 1));
        assert_eq!(AutoParams::defaults().auto_max_satin_width_mm.get(), LONGEST_SATIN_STITCH);
    }
}
