//! The diagnostic codes of automatic digitizing, `SC-x09xx`: a part of the registry ([`super`]) in a file of
//! its own, since automatic digitizing adds a code with most of its steps. An entry is added here, in the order
//! of its code, and nowhere else.

/// Gives `$before`, the entries before automatic digitizing's, and these to `lettering_codes`, which adds the
/// entries after them and gives all of them to the macro `$registry`.
macro_rules! auto_codes {
    ($registry:ident, { $($before:tt)* }) => {
        lettering_codes! { $registry, {
        $($before)*

        /// `--auto`, or StitchCraft's Auto effect in VectorCraft, digitized the design's shapes that have no
        /// settings: StitchCraft chose each one's stitches by its width, measured to the micrometre. An area is a
        /// tatami fill; a part of it narrower than the design's narrowest satin stroke
        /// (`min_satin_stroke_width_mm`, 1 mm unless the design sets it) everywhere is a running stitch along its
        /// centre line, and a part nowhere wider than the widest satin column sews satin columns along its centre
        /// lines. A line no wider than that narrowest stroke is a running stitch, a line up to the widest satin
        /// column a satin column as wide as the line, and a wider line a tatami fill of the area it paints. A
        /// running stitch is tripled from the narrowest triple run. The widest satin column is 7 mm and the
        /// narrowest triple run 0.5 mm, unless the shape sets others (`auto_max_satin_width_mm`,
        /// `auto_min_triple_run_width_mm`). A line whose every part a satin column cannot follow is filled too
        /// (`SC-I0902`), and counted as a fill. An area whose every part runs is counted as a running stitch, one
        /// none of which is filled and one of whose parts sews a satin column as satin columns, and any other as a
        /// fill. A narrower part is filled too when it is compact, a blob short for its width, or uneven, a
        /// branching patch whose width varies. Each shape says which rule chose its stitches (`SC-I0912`).
        ///
        /// The message counts the shapes that sew by the stitches they sew as: an area that the areas sewn after
        /// it cover whole sews nothing (`SC-I0904`), and isn't counted. To sew a shape another way, give it
        /// settings: in VectorCraft, apply StitchCraft's Fill, Stroke or Satin effect to it. A shape with settings
        /// is not digitized automatically.
        AutoDigitized = "SC-I0901", Info, "Shapes digitized automatically";

        /// `--auto` sews a line up to the widest satin column as a satin column along its path, and a part of an
        /// area nowhere wider than that as satin columns along its centre lines, but it can't make a satin column
        /// of this one. The widest satin column is 7 mm unless the shape sets another (`auto_max_satin_width_mm`).
        /// A column cannot follow a part of a line that turns more tightly than the line is wide, so the
        /// column's edges would fold over themselves, or that is shorter than a CSS pixel, or that is a dot the
        /// line's round or square cap draws. The area it paints is filled instead, as a wider line is. A part of
        /// an area doesn't make columns where the triangles round one of its centre lines don't make a column
        /// with 2 sides, or where one of its columns, drawn with its rails and rungs, would be read back
        /// otherwise, or when a column would sew a stitch between its rails longer than the widest satin column,
        /// as at the corners of a square ring: such a stitch lies loose. The part stays in the area's fill.
        /// With `auto_max_split_satin_width_mm` raised, a wider part that could be one satin column with
        /// split stitches says so too when its column can't be drawn or crowds its stitches on one edge.
        ///
        /// The message says which. To sew it as satin columns, draw the line with gentler turns or narrower, or
        /// the part with smoother edges, or draw the columns with 2 rails each and give them settings.
        AutoSatinFilled = "SC-I0902", Info, "Satin column can't be made; filled";

        /// `--auto` fills the area a line paints when the line is wider than the widest satin column, 7 mm unless
        /// it sets another (`auto_max_satin_width_mm`), or when a satin column cannot follow it, and the area this
        /// line paints would reach more than 10 metres from the design's origin, beyond what machine files can
        /// record. It is left out. A stroke that wide is usually a mistake in the file.
        ///
        /// The message gives the line's width. Check the line's stroke width.
        AutoAreaTooLarge = "SC-W0903", Warning, "Line too wide to fill; left out";

        /// `--auto` makes each automatic area reach its overlap, 1 mm unless it sets another
        /// (`auto_overlap_mm`), under the shapes sewn after it, from where it touches them. The thread pulls
        /// stitches in from the edges of their shape, and without the overlap fabric shows between shapes that
        /// only meet. Where an area sewn after it covers part of it, as the details on an area digitized whole
        /// under them do (SC-I0908), the covered part is cut away, its overlap inside the covering area's edge,
        /// and sewn once. The running stitch or the satin column along a narrow part of an area covers that part
        /// as an area does: the areas of other shapes sewn before it are cut away under it, and when the shapes
        /// sewn after it cover the part whole it sews nothing. Under a satin column digitized from a stroke the area is cut
        /// away too, 0.6 mm inside the line's edge (`auto_clean_lines`). Under a line that runs it is sewn whole.
        ///
        /// The message counts the areas that reach under others and those cut away. An area that the areas drawn
        /// or sewn after it cover whole sews nothing, and the message names it, as it does a narrow part's line and a line
        /// that lies whole under other shapes and lines.
        /// It also
        /// names an area whose neighbours need more work to find than the budget allows it, which neither reaches
        /// under them nor is cut away, and a satin column whose area needs more, which the areas before it don't
        /// reach under, and which keeps its place in paint order beside the shapes near it. To sew a shape as it
        /// is drawn, give it settings: in VectorCraft, apply StitchCraft's Fill, Stroke or Satin effect to it.
        ///
        /// In the photo style it also says when areas reach less far, half, a quarter or not at all, near the spots
        /// where the design sewed too thick, with the thickest spot before and after.
        AutoUnder = "SC-I0904", Info, "Areas reach under the shapes sewn after them";

        /// `--auto` takes an automatic area smaller than its smallest area, 1 mm² unless it sets another
        /// (`auto_min_area_mm2`), or a part of one that small, for a speck the trace left. It is too small to
        /// sew, and would sew a knot. It is merged into the automatic area it shares the longest edge with,
        /// which may be the rest of its own area, and no hole shows where it was. A speck that shares no edge
        /// with an automatic area sews as it is drawn when it is a letter's piece, such as the dot of an i: at
        /// least 0.3 mm wide on average and within 1 mm of a part of its shape that sews. Any other is left out.
        ///
        /// A speck is also left out where the area under it is nearer its own colour than the neighbour is, and
        /// that neighbour lies along less than half of its edge. The area under it then shows. So a bit of brown hatching
        /// beside a white letter doesn't sew white.
        ///
        /// The message gives the speck's area and says where it went: into a neighbour, back to the rest of its
        /// area, into its stitches as it is drawn, or nowhere, as when finding its neighbours needs more work than the budget allows it. To sew it
        /// as it is, give it settings: in VectorCraft, apply StitchCraft's Fill, Stroke or Satin effect to it. A
        /// larger Noise in VectorCraft's Image Trace leaves such specks out of the trace.
        AutoSpeck = "SC-I0905", Info, "Speck merged into a neighbour";

        /// `--auto` takes the lowest shape of the design for the picture's background when it is an automatic
        /// area, a shape on another path than its own is drawn on it, and it covers the whole design to within
        /// 0.5 mm of each side, its holes aside, and the notches aside that the shapes drawn on it fill where
        /// they touch the picture's edge. It is left out, unless it switches `auto_ignore_background` off, as the
        /// photo style does (`--style photo`), where the lowest shape is part of a traced photo. It is left out but
        /// for what shows of it inside the picture once the layers are flattened (SC-I0908): its parts that come
        /// no nearer than 0.5 mm to the design's sides, such as a white disc on a badge traced with its colours
        /// stacked, which sew, and which the message counts. Only a background in white, cream or light grey is left out, as
        /// paper: sewing it doubles the stitches and stiffens the design. One in another colour sews (SC-I0933). A background that needs more work to find than
        /// the budget allows is sewn, and the message says so.
        ///
        /// To sew it, plan a photo with `--style photo`, or give it settings: in VectorCraft, apply StitchCraft's
        /// Fill, Stroke or Satin effect to it.
        /// Ignore White in VectorCraft's Image Trace leaves a white background out of the trace.
        AutoBackground = "SC-W0906", Warning, "Background left out";

        /// `--auto` sews the automatic elements in an order of its own, and `--sort-colours` every element.
        /// Shapes that overlap as drawn keep their paint order, the lower one first, and a satin column or a
        /// line that borders a fill sews after it, over its edge. Within those rules each thread sews as long
        /// as an element of it is free to sew, and the next element is the nearest. Elements with settings keep
        /// their order among themselves unless `--sort-colours` is given, and nothing moves across a stop.
        ///
        /// The message says how many thread changes the order has, and how many paint order has. It also names
        /// an element whose neighbours need more work to find than the budget allows, which keeps its place in
        /// paint order as an element with a stop after it does, and a line whose paint can't be found, which
        /// keeps its place beside the shapes near it. SC-I0904 names a satin column whose paint can't be found.
        /// And it names the elements left in paint order when choosing the order needs more work than the budget
        /// allows. In the photo style, which orders the shapes of each thread together, it says when that needs
        /// more work than the budget allows. To keep shapes in their paint order among themselves, give them settings and leave
        /// `--sort-colours` off: in VectorCraft, apply StitchCraft's Fill, Stroke or Satin effect to each.
        AutoOrder = "SC-I0907", Info, "Elements sewn in an order of their own";

        /// `--auto` flattens the layers of a traced picture before it digitizes them. Each automatic area sews
        /// only what shows of it: the automatic areas drawn over it are taken from it, a hairline that rounding
        /// leaves along their edges shows nothing, and one they cover whole sews nothing (SC-I0904). An automatic
        /// area that is filled (wider than a satin column somewhere, 7 mm unless `auto_max_satin_width_mm` says
        /// another, or compact, or uneven: `SC-I0912`) is digitized whole under its details, the automatic areas
        /// that fill its holes: its stitches are chosen with those holes closed, it sews before its details, and it
        /// is cut away under them, its overlap inside their edges. So a picture traced with its colours stacked
        /// sews as one traced with its colours abutting, and a broad area with details on it is one fill, not
        /// narrow columns between the details. An area that sews as satin columns, such as a letter or an
        /// outline, keeps its holes, and the shapes in them sew beside it.
        ///
        /// A line sews only what shows of it too, unless it sets `auto_clean_lines` off: not where shapes drawn after it or
        /// lines of its own colour hide it, and once where it goes back over itself.
        /// Of 2 lines of one colour drawn side by side, less than a quarter of their width apart, the later sews. A stroke in a
        /// fill's own colour along the fill's edge becomes part of the fill.
        ///
        /// The message counts the areas and the lines that sew only what shows of them, and the areas digitized whole under
        /// their details. It also names an area whose layers need more work to find than the budget allows: one whose
        /// part that shows can't be found is sewn as it is drawn, in its place, or left out whole when it is the
        /// background; one whose holes can't be found keeps them open; one that can't be moved keeps its place;
        /// and one whose region can't be given is sewn as it is drawn, and so is such a line. To sew a shape as it is drawn, give it
        /// settings: in VectorCraft, apply StitchCraft's Fill, Stroke or Satin effect to it.
        ///
        /// All the areas of a design together have 4 times that work. A photo traced in the machine's threads makes
        /// thousands of shapes and needs more. The message then says how many steps were left out, and the areas
        /// they are of sew as they are drawn, or keep their holes and their places. Plan a photo with `--style photo`,
        /// which lays it flat in a few colours first.
        AutoLayers = "SC-I0908", Info, "Layers flattened";

        /// `--auto` sews one base layer under the whole design before anything else, so that fabric of any
        /// colour shows less where 2 shapes leave a slit between them. Its shape is what the automatic shapes
        /// paint together, with the slits narrower than a thread closed, offset by -0.4 mm, which is inwards,
        /// unless the design sets another offset (`auto_base_offset_mm`). It is an open fill of stitches 3 mm
        /// long in 3 directions (`auto_base_stitch_length_mm`), in the thread that paints the largest area, and
        /// every stitch of it is underlay. The fills on it sew no underlay of their own. A piece of it that has
        /// no room for a row of those stitches is left out, as under a satin column that stands alone, which
        /// sews the underlay of its width. So is a piece that no area lies on, under stroked lines alone: a
        /// line's satin column sews the underlay of its width there too.
        ///
        /// The message gives its area, how many pieces it has and its thread, and how many pieces it left out
        /// because no area lies on them. A design with no area on a part wide enough for one has none, and
        /// the message says so. A design whose shapes all sew as lines and
        /// columns has none either, and nothing is said. To sew the design without a base layer, turn
        /// `auto_base_layer` off: each fill then sews the underlay of its settings (SC-I0911).
        ///
        /// Where thin shapes meet, the top thread can leave a sliver bare, and the base layer's thread shows
        /// there in place of the fabric. The check that StitchCraft's test pictures pass allows a sliver of up
        /// to 0.4 mm² with the base layer under it (`auto_base_sliver_mm2`), and up to 0.5 % of the design left
        /// to the base layer in all (`auto_base_bare_percent`). A larger gap fails it.
        AutoBase = "SC-I0909", Info, "Base layer sewn under the design";

        /// `--auto` could not find the shape of the design's base layer within the work budget, so the design
        /// sews without one, and every fill sews the underlay of its settings. On dark fabric the slits between
        /// shapes then show the fabric. Raise the work budget, or simplify the picture: fewer colours and less
        /// detail in VectorCraft's Image Trace give fewer shapes.
        AutoBaseLeftOut = "SC-W0910", Warning, "Base layer left out";

        /// `--auto` sews no base layer, because the design's lowest automatic shape turns `auto_base_layer`
        /// off. Each fill sews the underlay of its settings, and nothing lies under a place that the top thread
        /// leaves bare between 2 shapes. On fabric of another colour than the design, the fabric may show
        /// there. With the base layer, its thread shows in such a place (SC-I0909). This is information and no
        /// warning, because the design sews as its settings ask. To sew the base layer, turn `auto_base_layer`
        /// on, or leave it unset.
        AutoBaseOff = "SC-I0911", Info, "Base layer turned off";

        /// `--auto` chooses the stitches of each part of a shape from the part's geometry, by the first rule
        /// of one table that the part matches. The message names that rule for each part, with the measures
        /// that decided it: the part's width along its centre lines, its slenderness (its area over its width
        /// squared), how much its width varies along those lines, and how many of them it has. A shape of many
        /// parts gives the measures of its first 3 and counts the rest by rule.
        ///
        /// To sew the shape another way, set `auto_stitch` on it to `run`, `satin` or `fill`: in VectorCraft,
        /// in the dialog of StitchCraft's Auto effect. For the whole design, lean the rules with `auto_prefer`,
        /// turn `auto_fill_uneven` off, or set a bound itself with `stitch plan --set`.
        AutoRule = "SC-I0912", Info, "Rule that chose a shape's stitches";

        /// A design digitized with `--auto` puts thread on thread. Each area reaches under the shapes sewn
        /// after it, and a base layer lies under all of them. An outline lies on a fill's edge. Where too much
        /// thread lies over one spot, a needle deflects and the thread shreds or breaks. Planning measures the
        /// design in 2 ways, in the window of 1 mm² round each spot. The first is the thread, in fills: the
        /// length of thread over the spot, as a share of what a fill with rows 0.25 mm apart lays, the default
        /// spacing of a fill's rows. The second is the needle points in a square millimetre, the locks left
        /// out. The warning is given when a place of 1 mm² or more has 4 fills or more
        /// (`auto_thick_warn_fills`), or 15 needle points or more to a square millimetre
        /// (`auto_thick_warn_points`). The message gives the most of each measure and where, from the design's
        /// centre, the shapes whose thread is stacked there, and the area at each limit and at the failing
        /// limits, 6 fills (`auto_thick_fail_fills`) and 30 needle points
        /// (`auto_thick_fail_points`).
        ///
        /// The design is written all the same. The limits are starting values for a 75/11 needle and
        /// 40-weight polyester thread, from the public advice of machine and software makers, and no sew-out
        /// has confirmed them yet: sew a test piece of the thickest part before the whole design.
        /// `stitch preview --style thickness` draws where the thread is thick. Where the thickest spot is above
        /// the cap, 3.25 fills (`auto_thick_cap_fills`), the message says so: no more thread there may go. A
        /// design too large to measure, or one whose measuring needs more work than the budget allows, gets
        /// this warning too, and its message says that the design was not measured.
        AutoThick = "SC-W0913", Warning, "Design sews thick";

        /// Between 2 elements of one thread that `--auto` made, the needle sews a run under the shapes sewn
        /// later where they cover a way from one to the next, and leaves no jump thread to cut. Finding what
        /// covers, and the ways, has the work budget once for the whole design. This design needed more, so
        /// from the element named on its moves are as they were before: sewn on within the collapse length,
        /// and jumps beyond it. The design sews, with more jump threads than it need have. To have the runs,
        /// plan it with a larger work budget, or digitize fewer shapes: trace the picture in fewer colours,
        /// or raise `auto_min_area_mm2`.
        AutoRunsLeft = "SC-I0914", Info, "Jumps not looked at for a run under later shapes";

        /// `--auto` takes a part of an automatic area narrower than the design's narrowest satin stroke
        /// everywhere, a thin line such as soft shading and the strands of fur trace into, and merges it into
        /// the automatic area it shares the longest edge with, which may be the rest of its own area. Sewn on
        /// its own, such a line is a running stitch between 2 fills, and the fills beside it end their rows on
        /// it. Merged, it sews as part of the fill beside it. An area whose every part is such a line, merged,
        /// sews nothing of its own. A thin part that shares no edge with an automatic area sews as a line.
        ///
        /// A line that touches no other piece of its colour is a part of the picture of its own, such as a
        /// twig or the rim of a petal, and merged it would take its colour away. Such lines merge only while
        /// the picture keeps the likeness `auto_min_likeness` sets, and the others sew as lines, which this
        /// says too.
        ///
        /// The message gives the line's area and says where it went. To sew such lines as running stitches,
        /// turn `auto_fill_uneven` off, as the `logo` style does, or give the shape settings. `stitch` turns it
        /// off itself for an SVG file and for a picture of a flat drawing. To merge more of the lines that are
        /// parts of their own, lower `auto_min_likeness`.
        AutoLineMerged = "SC-I0915", Info, "Thin line merged into a neighbour";

        /// A mark, a shape named `stitch:keep` or an area that `stitch plan --keep` gives, holds parts of the
        /// design's automatic areas wholly inside it. `--auto` sews each of them by its width, where it would
        /// merge a speck or a thin line into a neighbour: a speck narrower than the narrowest satin stroke is
        /// a short running stitch, and a thin line a running stitch along its middle, each in its own thread.
        /// Nothing else changes, though the rest of the design may sew in another order.
        ///
        /// The message names the mark, how many parts lie wholly inside it, and how many of them sew that
        /// would have merged, as specks and as thin lines. A mark round a part of a traced photo takes in
        /// the specks of the trace's noise too, each a short stitch and maybe a jump thread: to merge them,
        /// draw the mark tighter round the part.
        AutoKept = "SC-I0916", Info, "Parts kept by a mark";

        /// A mark keeps nothing, and the design sews as it would without it. The mark encloses no area, or no
        /// part of an automatic area lies wholly inside it, or the design has no automatic shape. A part
        /// that crosses the mark's edge is decided as if there were no mark, and the message says which of
        /// these it is. Draw the mark round the whole part, a little larger than it, or remove it.
        AutoMarkUnused = "SC-W0917", Warning, "Mark not used";

        /// A guide, a line named `stitch:guide` or one that `stitch plan --guide` gives, crosses filled parts
        /// of the design's automatic areas. `--auto` sews each part it crosses as a guided fill whose rows
        /// follow the line, the parts of one area that follow one guide as one element. A part that 2 guides
        /// cross follows the one drawn last. Parts sewn along their middles, as running stitches or satin
        /// columns, keep their stitches. The overlaps, the base layer and the cap stay as they are, though
        /// the rest of the design may sew in another order.
        ///
        /// The message names the guide, how many filled parts of how many areas follow it, and how many
        /// parts sewn along their middles it crosses. A guide that crosses only a corner of a large part
        /// steers all of it: look at the preview, and draw the guide again where the rows go wrong.
        AutoGuided = "SC-I0918", Info, "Parts that follow a guide";

        /// A guide steers nothing, and the design sews as it would without it. It crosses no filled part of
        /// an automatic area, or its line has no length, or the design has no automatic shape, and the
        /// message says which of these it is. Draw the guide as a line across the filled shapes whose rows
        /// should follow it, or remove it.
        AutoGuideUnused = "SC-W0919", Warning, "Guide not used";

        /// A path or a compound path has StitchCraft's Auto effect of its own, inside a group or a layer
        /// whose Auto effect makes everything in it automatic. The nearest effects say how a path sews, so it
        /// sews by its own effect's settings alone, and none of the group's reach it. VectorCraft stores an
        /// effect with every setting, its defaults too, so the path's own effect can't leave a setting to
        /// the group.
        ///
        /// The message names the path, as the Layers panel shows it, and each setting the group changes from
        /// its default that the path's own effect sets otherwise, with both values. To sew the path by the
        /// group's settings, remove its own Auto effect. To keep it, set those settings on it too.
        AutoOwnReplaces = "SC-W0920", Warning, "Own Auto settings replace the group's";

        /// The outlines of automatic areas were smoothed before they were digitized, as their setting
        /// `auto_smooth_mm` asks. Each point moved no farther than the setting, the corners stayed, an edge 2
        /// areas share was smoothed once, and no ring's area changed by more than a tenth. Smoothing cuts short
        /// stitches at ragged edges, but it also changes which parts sew as satin columns.
        ///
        /// The message gives how many areas were smoothed, within which setting, and how many points their
        /// outlines need within 0.02 mm as drawn and as smoothed, and names any area whose smoothing needed
        /// more work than the budget allows, which keeps its outline. To sew the outlines as drawn, set
        /// `auto_smooth_mm` to 0.
        AutoSmoothed = "SC-I0921", Info, "Outlines smoothed";

        /// Expand made an automatic design the ordinary elements digitizing makes of it, and some of it
        /// couldn't stay as it was. The lettering of a text, placed for a marker or set in a font, became the
        /// columns it sews: they sew as before, but the text can't be edited as text, and lettering set in a
        /// font no longer marks its underlay as lettering does. A shape whose digitizing needed more work than
        /// the budget allows sews nothing, in the automatic design and in the expanded one.
        ///
        /// The message names each such shape, as the notices name it. To change a text, edit it in the
        /// automatic design, which stays hidden under the expanded parts, and expand it again.
        AutoExpandLost = "SC-W0922", Warning, "What Expand couldn't keep";

        /// The other style of digitizing would sew this design otherwise. `stitch plan --style logo` keeps
        /// ragged thin lines as lines and an uneven part of several strokes as satin columns, and the photo
        /// style, the defaults, merges such lines into their neighbours and fills such parts. Planning counts
        /// what the rules did to this design that the other style would do otherwise, and names that style.
        /// The style is the person's choice, because no measure of a picture tells reliably which it needs:
        /// flat art and lettering lose detail in the photo style, and a traced photo sews thick in the logo
        /// style. The notice says what was counted, never which style is right, and it changes nothing that
        /// sews. A design that both styles sew alike gets none.
        ///
        /// The message gives the counts: thin lines merged, or sewn as lines, and parts filled by a rule, or
        /// sewn as satin columns. The hint names the settings that the other style sets. To see the design in
        /// the other style, plan it with that `--style`, or set those settings in the dialog of StitchCraft's
        /// Auto effect, and compare the previews.
        AutoStyle = "SC-I0923", Info, "Style that changes how a design sews";

        /// A VectorCraft document is digitized automatically by default: each shape that no StitchCraft
        /// effect reaches, its own or a group's or a layer's around it, is read as `--auto` reads it, and the
        /// shapes with Fill, Satin or Stroke effects sew as those effects say. A document is drawn to be
        /// embroidered, and automatic digitizing chooses each part's stitch by its width, where the plain
        /// reading fills every area and runs every line.
        ///
        /// A shape without effects that a `stitch:start` or `stitch:end` marker is grouped with is set by
        /// hand too, and sews as drawn from where the marker says.
        ///
        /// The message gives both counts. To sew the shapes without effects as drawn, plan the document with
        /// `--no-auto`, or turn the exporter's Digitize automatically option off. To sew one shape as drawn,
        /// apply StitchCraft's Fill or Stroke effect to it. The notice isn't given with `--auto`, which asks
        /// for automatic digitizing, or when the default digitized no shape.
        AutoByDefault = "SC-I0924", Info, "Shapes digitized by default";

        /// `--auto` threads each thread once where the shapes as drawn allow it (`auto_thread_once`, on by
        /// default): a line that borders a fill sews after it only where that costs no thread change. Shapes
        /// that overlap keep their paint order, so where a shade is drawn both under and over another, as a roof
        /// drawn over a chimney's outline that is drawn over the chimney, their threads must each be threaded
        /// more than once. The warning is said once for each such group of threads, of a shape lying under a
        /// shape of another thread of the group. Its message names that shape and a shape of the group lying
        /// under a shape of this one's thread, and how many times each thread of the group is threaded.
        ///
        /// To thread each thread once, change the drawing so that each shade lies at one depth: cut away what the
        /// upper shape hides of the lower one, or join the shapes of one shade.
        AutoThreadedAgain = "SC-W0925", Warning, "Thread threaded more than once";

        /// With `auto_thread_once` on, as by default, a line that borders a fill of another thread sews after it
        /// only where that costs no thread change. Elsewhere it sews in the batch of its thread, before the
        /// fill, and the fill's rows end on it: their pull compensation may cover up to half the line's thread
        /// on that side, and a line with such fills on 2 sides may hardly show. The notice counts those lines and
        /// names the ones with such fills on the most sides, the smallest first, so that a person can look at
        /// them. To sew every line after the fills beside it, turn `auto_thread_once` off: some threads are then
        /// threaded more than once.
        AutoLinesFirst = "SC-I0926", Info, "Lines sewn before the fills beside them";

        /// Thickness comes before threading. With `auto_thread_once` on, as by default, a line may sew before a
        /// fill it borders so that each thread is threaded once, and the fill's rows then end on the line. Where
        /// that order leaves a spot above the warning's limit (`auto_thick_warn_fills`), the design is planned
        /// again with each line after the fills it borders, as with `auto_thread_once` off. When that plan sews
        /// at the limit or under it, it is the one that comes back, and this warning says how many more times
        /// its threads are threaded. When both plans sew above the limit, the first comes back and only the
        /// thickness warning (`SC-W0913`) is said.
        ///
        /// To thread each thread once all the same, change the drawing where the thickness warning points: what
        /// lies there sews too thick in that order.
        AutoThreadedForThickness = "SC-W0927", Warning, "Threads threaded again to stay under the thickness limit";

        /// A design threaded once whose thickest spot sews above the warning's limit (`auto_thick_warn_fills`)
        /// by `auto_thread_once_tolerance_fills` or less, 0.25 fills by default, stays threaded once. It isn't
        /// planned again with each line after the fills it borders. The thickest spot reads differently by up to
        /// 0.7 fills in the median design when the measure's grid of 0.5 mm is laid elsewhere, so a second order
        /// that reads a little under the limit is not known to sew thinner. The thickness warning (`SC-W0913`)
        /// gives the spot's place.
        ///
        /// To sew the design at the limit or under it, set `auto_thread_once_tolerance_fills` to 0: the design
        /// is then planned again with each line after the fills it borders, which may keep it under the limit
        /// with more threadings (`SC-W0927`).
        AutoThreadedOnceAbove = "SC-W0928", Warning, "Threaded once a little above the thickness limit";

        /// The order of automatic digitizing chooses where each open satin column that digitizing made starts
        /// and ends: from either end, and with either rail first, so that the needle travels less between the
        /// pieces (`REQ-AUTO-223`). Reading and weighing the columns' ways has the work budget once for the whole
        /// design. This design needed more, so from the column named on, the columns start where their settings
        /// say, as they were drawn. The design sews, with more travel and perhaps more jump threads than it need
        /// have. To have every column's ends chosen, plan it with a larger work budget.
        AutoEndsLeft = "SC-I0929", Info, "Columns sewn from their drawn ends";

        /// The letters of a text in a font file that overlap, as the letters of a connected script do, are
        /// joined into one shape before they are digitized, so that each join sews once. Joining this text's
        /// letters needed more work than the budget allows. Each letter sews alone, as without the rule, and
        /// where 2 letters overlap both sew there, which lays more thread at the joins. Set fewer letters in
        /// one text, or plan with a larger budget.
        LettersSewnApart = "SC-W0930", Warning, "Overlapping letters sewn apart";

        /// The machine cuts the thread at a thread change and at a stop, and at no jump, so each jump inside a
        /// colour leaves a thread on the cloth. Before the longest of them that no later stitch covers, planning
        /// puts a stop in the same thread. The machine cuts the thread there and waits: keep the thread,
        /// press the start button, and it sews on. In the file, and on the machine's screen, each stop is
        /// one more step in the same colour.
        ///
        /// The message says how many stops there are, and for each where the needle waits, the shape it goes on
        /// to, and how much of the jump's thread would lie uncovered. A design gets `auto_stops` of them at the
        /// most, 3 by default, for jumps that leave `auto_stop_jump_mm` uncovered or more, 10 mm by default. With
        /// `auto_stops` at 0 there are none, and every jump thread is cut by hand. A machine that cuts jumps gets
        /// none either. Where finding the jumps needs more work than the budget allows, the message says that no
        /// stop was put in.
        AutoStops = "SC-I0931", Info, "Stops before the longest jump threads";

        /// Automatic digitizing sews a frame, the border round a patch or a badge, as a satin column along its middle
        /// (`REQ-AUTO-250`). This frame sews as rows, as the other narrow parts of a picture do, and as every frame does
        /// with `auto_satin_frames` off. The message says why. Thin scraps of other colours lie along it, as the blur of a
        /// photo file leaves them between 2 colours, and would stand on the satin. Or its satin stitches would lean along
        /// it, or be too long. Or it touches a frame that keeps its rows, and would cover half of that one. Where finding
        /// the frames of a design needs more work than the budget allows, all of them sew as rows. The design sews well
        /// either way, with stairs at the edges of a slanted or round frame.
        ///
        /// A clean picture gives clean frames: trace a PNG and not a JPEG, or fewer colours. A frame drawn as a line, a
        /// stroke with a width, is a satin column in any case.
        AutoFrameRows = "SC-I0932", Info, "Frame sewn as rows";

        /// The picture has a ground of its own colour that reaches its edges, such as a logo on a blue square. It is part
        /// of the picture, so it sews, and the message names its colour. Only a ground that plain paper may look like,
        /// white, cream or light grey, is left out (`SC-W0906`).
        ///
        /// A ground takes most of the stitches of such a design. For cloth that has its colour already, such as white
        /// lettering on black for a black shirt, set `auto_paper` to `any`: `stitch plan logo.png --set auto_paper=any`.
        /// The ground is left out then, in the holes of the letters and inside outlines too.
        AutoGround = "SC-I0933", Info, "Coloured ground sewn";

        /// The details of a picture, such as eyes and marks, sew before the area round them, and that area covers the threads
        /// between them. `stitch plan` plans a picture both ways where 15 mm of loose thread or more would show, and keeps the
        /// way that shows less. The message gives both lengths. Letters and thin details stay on top.
        ///
        /// Nothing needs doing. To have the details sew after the area, run `stitch plan --set auto_details_first=false`. To
        /// sew the document that `--traced` wrote in the same order, set `auto_details_first` to `true`.
        AutoDetailsFirst = "SC-I0934", Info, "Details sewn first";

        /// The letters of a small word, up to 3.4 mm high, sew as lines of thread along the middle of their strokes, there and
        /// back. Their strokes are about as wide as a thread, and filled with rows they would run into each other. `SC-I0901`
        /// counts these letters by the stitches they were given before.
        ///
        /// Nothing needs doing. Letters from 4 mm on read better still, so make the design larger where you can. To have every
        /// letter filled, set `auto_line_letters_mm` to 0, and to have taller ones sew as lines, set it higher.
        AutoLetterLines = "SC-I0935", Info, "Small letters sewn as lines";

        /// The letters of a small word are drawn in 2 shades of a colour, such as blue with a thin dark blue line round it.
        /// Each shade is narrower than a thread, so the letters sew whole in the shade that stands out most from the ground.
        /// The smallest letters, up to 5 mm high with their line, sew without it instead: the line would close their openings.
        /// It also says so when finding such letters needed more than the work budget: then each shade sews as it is drawn.
        ///
        /// Nothing needs doing. To see both shades, make the design larger. To sew each shade as it is drawn, set
        /// `auto_whole_letters` to `false`.
        AutoLetterShades = "SC-I0936", Info, "Small letters sewn in one shade";

        /// Areas that touch sew their rows at angles 30° or more apart. Finding those angles needed more work than the
        /// budget allows, so every fill sews at the angle its shape sets, level unless `auto_fill_angle` says otherwise.
        ///
        /// Nothing needs doing: the design sews as it would with `auto_turn_fills` off. A picture traced in fewer colours
        /// has fewer shapes and needs less work.
        AutoAngles = "SC-I0937", Info, "Fills not turned apart";

        /// The design says what colour its fabric has. The shapes of the picture in that colour, or a shade off it, aren't sewn, and
        /// nothing sews under them: the fabric shows there. It also says so when nothing in the picture has the colour, or
        /// when finding it needed more work than the budget allows. Then all of the picture sews.
        ///
        /// Nothing needs doing when the design goes on fabric of that colour. To sew the whole picture, leave `--fabric`
        /// out, and the fabric's colour in StitchCraft Design Settings.
        AutoFabric = "SC-I0938", Info, "The fabric's colour not sewn";

        /// Your machine trims a jump by itself when it is longer than a length you set on it. So the letters of a word end and
        /// start far enough apart for the machine to cut the thread between them, and no thread shows from letter to letter.
        ///
        /// Before you sew, turn on the machine's trimming of jump stitches, and set its length to the one in the message. With a
        /// longer one the machine leaves these threads, and you cut them by hand. To have the letters joined by a thread at
        /// their foot instead, choose a machine profile that doesn't cut.
        AutoLettersCut = "SC-I0939", Info, "Threads between letters for the machine to cut";
        } }
    };
}
