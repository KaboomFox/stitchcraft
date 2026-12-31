//! The diagnostic codes of routing, `SC-x10xx`, and of lettering, `SC-x11xx`: a part of the registry ([`super`]) in a file of its own, as
//! automatic digitizing's are, which keeps the table's file under the size limit. An entry is added here, in the order of its code, and
//! nowhere else.

/// Gives the table's entries to the macro `$registry`: those handed on, `$before`, and these. It hands them all on to `picture_codes` in `pictures.rs`, which adds
/// the last.
macro_rules! lettering_codes {
    ($registry:ident, { $($before:tt)* }) => {
        picture_codes! { $registry, {
        $($before)*

        /// Routing joins satin columns, and the running stitches among them, into one route, as Ink/Stitch's
        /// Auto-Route Satin Columns does: StitchCraft Auto-Route Satin Columns in VectorCraft, and lettering in a
        /// font whose `auto_satin` is on. It joins running stitches alone as Ink/Stitch's Auto-Route Running
        /// Stitch does, in StitchCraft Auto-Route Running Stitch. It routed nothing, because none of the elements
        /// it was given is one the tool can route (`SC-I1002`). Routing satin columns, they are fills, strokes
        /// alone, or columns left out of the route. Routing running stitches, they are fills, satin columns, or
        /// strokes left out of the route. Nothing changed.
        ///
        /// The message names the tool and counts the elements given. Give the satin columns to route, with the
        /// running stitches among them that show where the needle may travel, or the running stitches.
        RouteNothing = "SC-E1001", Error, "Nothing to route";

        /// Routing takes satin columns, and the strokes among them, which show where the needle may travel, or
        /// running stitches alone. This element is kept as it is, in its place: it is a fill, a shape digitized
        /// automatically, an element whose settings don't read, a satin column whose rails can't be made, a
        /// column or a stroke of no length, or a stroke whose first subpath ends where it starts, which shows no
        /// way between 2 places. Routing running stitches, it is also a satin column, which that tool doesn't
        /// take. Ink/Stitch's tools leave a fill as it is too, and Auto-Route Satin Columns an element of no
        /// length.
        ///
        /// The message says why. Nothing needs doing unless the element was meant to be routed: then give it
        /// settings that read, draw it as a satin column or as a stroke, as the tool takes it, or open the
        /// stroke's first subpath.
        RouteLeftOut = "SC-I1002", Info, "Element left out of the route";

        /// Routing cuts each satin column into pieces along its centre line, each drawn with its share of the
        /// column's rails and rungs and a rung more at an end where it needs one, so that it sews the pairs the
        /// column sews along it. This piece, read back as any satin column is, has other rails or pairs other
        /// points: the column's rails cross each other there, or a rung crosses a rail twice. It is kept in the
        /// route, and may sew otherwise than the column did there.
        ///
        /// The message names the column. Draw the column with rails that don't cross and rungs that cross each
        /// rail once, with more rungs where it turns sharply.
        RoutePieceReadOtherwise = "SC-W1003", Warning, "Piece of a routed satin column may sew otherwise";

        /// Routing running stitches cuts each line where it crosses or touches another, and where 2 pass within
        /// 50 CSS pixels (13.2 mm) of each other, at their nearest points, so that the route can turn there. That
        /// compares every pair of lines, so it is done for at most 1,000 lines, each subpath a line and each part
        /// of one that crosses itself another. These are more, so no line is cut by another: they are routed as
        /// drawn, each cut only where it crosses itself, as with Ink/Stitch's Add nodes at intersections off.
        /// The route joins lines that meet only at points they share, and jumps between the others.
        ///
        /// The message counts the lines. Route fewer running stitches at a time, or turn Add nodes at
        /// intersections off and draw a node of both lines wherever 2 meet.
        RouteTooManyLines = "SC-W1004", Warning, "Too many lines to cut where they cross";

        /// A font in Ink/Stitch's format is a folder. Its `font.json` gives the font's settings, and a glyph file
        /// for each direction it sews in, such as `ltr.svg`, or a folder of them, draws its glyphs. This font
        /// wasn't read: its `font.json` is missing, compressed, or doesn't hold an object of settings, it has no
        /// glyph file StitchCraft reads, or a glyph file isn't SVG that StitchCraft reads. Nothing of it can be
        /// sewn.
        ///
        /// The message names the file and says what is wrong with it. Ink/Stitch's Font Management › Generate
        /// JSON writes a `font.json`. A glyph file opened in Inkscape and saved again as Inkscape SVG reads.
        FontUnreadable = "SC-E1101", Error, "Font could not be read";

        /// A setting in the font's `font.json` has a value of another type than the setting takes, such as a
        /// text where it takes a number, or a word it doesn't take. The setting keeps Ink/Stitch's default, and
        /// the rest of the font is read. An entry of a list or a table that isn't of its type, such as a kerning
        /// pair whose value is a text, is left out, and the others are read.
        ///
        /// The message names the setting, what it takes and what the file gives. The font settings page of the
        /// user's guide lists what each setting takes. Correct the value in `font.json`, or write the file again
        /// with Ink/Stitch's Font Management › Edit JSON.
        FontSettingDefault = "SC-W1102", Warning, "Font setting not read, its default kept";

        /// A glyph file of the font is compressed with xz, as Ink/Stitch's own packages ship their fonts.
        /// StitchCraft reads glyph files of plain SVG, so the glyphs drawn in this one are left out. The font's
        /// other glyph files are read.
        ///
        /// The message names the file. Unpack it with `xz --decompress`: the fonts in Ink/Stitch's source
        /// repository are plain SVG.
        FontFileSkipped = "SC-W1103", Warning, "Font file not read";

        /// A glyph of the font is left out, as Ink/Stitch's lettering leaves it out. Lettering places each glyph
        /// by its box, the space its paths take across, and this glyph has none: its layer has no path, or a path
        /// in it draws nothing, such as one of empty path data. Or its file's baseline guide doesn't give a
        /// place, and every glyph of the file is left out. Text that needs the glyph sews the font's default
        /// glyph in its place.
        ///
        /// The message names the glyph or the file. Draw the glyph with paths and delete the paths in its layer
        /// that draw nothing, or place the baseline guide again in Inkscape.
        GlyphLeftOut = "SC-W1104", Warning, "Glyph left out";

        /// The font was read as Ink/Stitch's lettering reads it, in a way its author may not expect. A key of
        /// `font.json` that the format doesn't have changes nothing. Of 2 glyphs of one name in a direction, the
        /// later counts. A glyph file without a guide labelled `baseline` puts its glyphs' baseline at the page's
        /// top. A font without a glyph file for its `default_variant` sews its first direction by default.
        ///
        /// The message says which. Nothing needs doing when the font sews as wanted. Otherwise correct the key,
        /// delete or rename the glyph drawn twice, add the baseline guide, or set `default_variant` to a
        /// direction the font has.
        ///
        /// A text set in the font says it too, once, when the font draws shapes of its letters dashed or see-through. Fonts
        /// draw the runs between their columns so, and thread sews them without gaps and in full colour.
        FontReadAsInkStitch = "SC-I1105", Info, "Font read as Ink/Stitch reads it";

        /// Lettering sets text at a scale, in percent of the font's own size. A font in Ink/Stitch's format says
        /// how small and how large it sews well, with `min_scale` and `max_scale` in its `font.json`: its
        /// author digitized its columns for those heights. The scale asked for lies outside them, and the text
        /// is set at the nearest scale within them.
        ///
        /// The message names the scale asked for, the font's range in percent and in millimetres, and the scale
        /// the text is set at. Choose a scale within the range, or a font drawn for the size you want: small
        /// letters have fonts of their own, such as Ink/Stitch Small Font.
        LetteringScaleOutOfRange = "SC-W1106", Warning, "Scale outside the font's range";

        /// The text has a character that the font draws no glyph for. The font's default glyph, which
        /// `default_glyph` names in its `font.json`, sews in its place, as in Ink/Stitch. In a font without that
        /// glyph, the character is left as a space.
        ///
        /// The message names each such character with its Unicode number, and what sews for it. Choose a font
        /// that has the characters, or write the text without them. The 4 forms of an Arabic letter aren't
        /// chosen yet, so Arabic text sews as default glyphs.
        ///
        /// Text set in a TrueType or OpenType font leaves each such character out, and its place keeps the
        /// width of the font's glyph for a missing character, so the letters after it stand where they would.
        CharacterNotInFont = "SC-W1107", Warning, "Character not in the font";

        /// Lettering couldn't set the text, and nothing was written. No character of the text sews: the text is
        /// empty or only spaces, or the font has no glyphs. Or a glyph can't be placed: the scale or a spacing
        /// is no number, or the text is longer than the 10 m a design may span.
        ///
        /// The message says which. Give a text with a character the font draws, and spacings of a few
        /// millimetres.
        LetteringUnset = "SC-E1108", Error, "Text could not be set";

        /// A text set along a path has a line longer than the path. Nothing is left out. On an open path the
        /// line goes on straight past the path's end, the way the path ends, and before its start when the
        /// line is centred or ends at the path's end. On a closed path it goes round again, over its own
        /// start. A stretched line has its letters pushed together to fit, and they overlap.
        ///
        /// The message gives the line's length and the path's. Draw a longer path, set the text at a smaller
        /// scale, or write a shorter text.
        TextLongerThanPath = "SC-W1109", Warning, "Text longer than its path";

        /// A setting of lettering asks for something the font isn't drawn for, and the text sews without it.
        /// Lines sew back and forth only in a font that draws its glyphs for both directions and whose
        /// `font.json` doesn't say `reversible` is false: in another font every line sews the same way, and
        /// the thread jumps from each line's end to the next line's start. Colours are sorted only in a font
        /// whose `font.json` says it is `sortable`: another font sews each letter's colours before the next
        /// letter.
        ///
        /// The message names the font and the setting. Choose a font drawn for what you ask. Between lines
        /// that sew the same way, a machine that cuts its threads cuts the long one, and on another machine you
        /// cut it after sewing. Ink/Stitch Small Font and Medium Font sew both ways.
        LetteringSettingNotApplied = "SC-W1110", Warning, "Lettering setting not applied";

        /// A text object wasn't sewn: one of a VectorCraft document that has StitchCraft's Lettering effect,
        /// or one that automatic digitizing sews as lettering (`SC-I1116`), an SVG file's too. Of the second
        /// kind, the default embroidery font isn't there, or a line of the text can't be set. The rest of the document sews. The font the effect names isn't one this build of the
        /// plug-ins holds or `stitch` finds in its font folders, or the font didn't read. Or the text is
        /// area type, type on a path or vertical type, which lettering doesn't set yet. Or no character of
        /// the text is one the font draws.
        ///
        /// The message says which, and names the fonts that are there. Choose one of them in the effect's
        /// dialog, set `STITCHCRAFT_FONTS` to the folder that holds the font's folder for `stitch`, or write
        /// the text as point type on one line or more.
        TextNotLettered = "SC-W1111", Warning, "Text not sewn in its embroidery font";

        /// A shape or a line named `stitch:text` marks text in a picture, and the traced shapes inside it were
        /// replaced by lettering of the marker's text, as tall as they were.
        ///
        /// The message names the marker, counts the shapes taken out, and gives their height, the text, the
        /// font and the lettering's height. Nothing needs doing.
        TextInPictureLettered = "SC-I1112", Info, "Traced letters replaced by lettering";

        /// A shape or a line named `stitch:text` marks text in a picture, and it wasn't used, or one of its
        /// settings wasn't. A marker that isn't used is not sewn, and what lies inside it sews as it was
        /// traced. The marker has no text, or encloses no area, or no shape lies wholly inside it. Or its
        /// font isn't one this build of the plug-ins holds or `stitch` finds in its font folders, or doesn't
        /// read, or draws none of the text's characters.
        ///
        /// The message says which. Draw the marker round every letter, name it `stitch:text` and the text,
        /// and name a font that is there with `font=NAME` after the text in double quotes.
        TextMarkerNotUsed = "SC-W1113", Warning, "Text marker not used";

        /// Shapes lie more than half inside a text marker and cross its edge. Only what lies wholly inside a
        /// marker is replaced, and a letter at its edge in the thread and the row of the others. So these sew as they
        /// were traced, beside the lettering. They may be letters the tracing joined to something outside the marker,
        /// letters in another thread, or parts of the picture behind the text.
        ///
        /// The message counts them. Draw the marker round every letter of the text and round nothing else,
        /// or part the joined shapes in the drawing first.
        ShapeCrossesTextMarker = "SC-W1114", Warning, "Shape crosses a text marker's edge";

        /// The lettering that replaced a picture's traced letters isn't their size. The letters are shorter
        /// or taller than the font sews, and the text is set at the nearest height it does sew. Or the font's
        /// letters are much narrower than the traced ones, and spreading them by up to half their height didn't
        /// make the text as wide. Or they are much wider, and closing them up by a tenth wasn't enough, so the
        /// text is set smaller to fit, down to the smallest height the font sews.
        ///
        /// The message gives both heights and both widths. The lettering is centred on the traced letters,
        /// and may reach past them or leave room. Choose a font that sews at the letters' height and is about as
        /// wide, or sew the design larger.
        LetteringUnlikeTracedLetters = "SC-W1115", Warning, "Lettering not the traced letters' size";

        /// Automatic digitizing sewed a text object, an SVG file's `<text>` or a VectorCraft document's point
        /// type, as lettering in an embroidery font. A drawing keeps a text's characters and names its
        /// typeface, and StitchCraft reads no typeface's file yet, so the embroidery font's letters stand in:
        /// the word sews where the drawing has it, and doesn't look like the drawing's typeface. Each line
        /// sews 0.7 of its font size tall, which is about how tall a typeface draws its capitals, within the
        /// heights the embroidery font sews at. A line that would then be longer than its text most likely was
        /// in the drawing is set smaller to fit: an embroidery font's letters are wider than most typefaces'.
        ///
        /// The message names the text, the embroidery font, the height and why, and the longest line's length.
        /// Nothing needs doing. For the
        /// typeface's own letter shapes, convert the text to paths in the drawing program. In VectorCraft,
        /// StitchCraft's Lettering effect on the text chooses the embroidery font and its size.
        TextSewnInEmbroideryFont = "SC-I1116", Info, "Text sewn in an embroidery font";

        /// A line of a text object that automatic digitizing sewed as lettering (`SC-I1116`) is longer than
        /// its text's place in the drawing. The lettering is fitted to the length the text most likely had:
        /// the one the drawing states, or half the font size for each character. Its gaps are narrowed and
        /// then it is set smaller. Here it reached the smallest height the embroidery font sews at and is
        /// still longer, so it reaches past the place of the text, perhaps over a shape beside it.
        ///
        /// The message names the line, its length as sewn, the height and the length of its place. Make the
        /// text larger or shorter in the drawing, or convert it to paths there.
        LetteringLongerThanTextsPlace = "SC-W1117", Warning, "Lettering longer than its text's place";

        /// A text marker names no font, so the font was chosen among those the plug-ins hold: the one whose
        /// strokes are nearest in width to the traced letters', among the fonts that sew at the letters'
        /// height. A bold font sews bold letters, and a light one light letters.
        ///
        /// The message gives the letters' height and how wide their strokes are in heights, and names the font
        /// with its own width. When the nearest font in weight doesn't sew that small or that large, it says
        /// so, and from what height that font sews. When that font is too wide for the place of the letters, even
        /// at its smallest, the message says so, and the next that fits is taken. Nothing needs doing. To choose yourself, name a font with
        /// `font=NAME` after the text in double quotes.
        ///
        /// For a text object under automatic digitizing, which has no traced letters, a bold weight chooses
        /// the boldest font that sews every line at its size. The message says so, or gives the font size
        /// from which the bold font sews.
        FontChosenByWeight = "SC-I1118", Info, "Font chosen by the letters' weight";

        /// A design digitized automatically still sewed more than its cap of thread on a spot of a millimetre once it was planned, 4 fills by
        /// default (`auto_thick_cap_fills`). A last pass took thread there that is hidden or does no visible work: travel that went out and back
        /// on itself, lock stitches beyond one back and forth, and row ends that lie under shapes sewn later, moved back along their rows, the
        /// base layer's first. Where a spot was still above the cap, the cap took needle points out of the runs of the shapes digitizing made,
        /// where other stitches cover what their stitches covered: first under the shapes sewn later, and then where a shape lays its own top
        /// stitches twice over the same place. Neither made a jump thread, and what shows keeps its colour.
        ///
        /// The message gives the area that was above the cap, how much thread of each kind the pass and the cap took in how many places, the
        /// area still above, and the thickest spot left. Nothing needs doing. At a spot still above the cap no more thread may go by these rules:
        /// `SC-W0913` names what is stacked there. If the pass or the cap needs more work than the budget allows, it takes nothing, and the
        /// message says so.
        AutoThinned = "SC-I1119", Info, "Thread taken from thick spots";

        /// StitchCraft's font corpus pins each font file by the SHA-256 of its bytes: the Google fonts that
        /// Ink/Stitch's fonts were digitized from, and craft-fonts' Latin fonts by the sums its manifest gives.
        /// A file fetched for the corpus, or found in its cache, isn't the file pinned. It isn't kept, so no
        /// test reads it.
        ///
        /// The message names the file, its address, the SHA-256 it has and the one the pin gives. Run the
        /// fetch again: a file cut short in transit fetches whole. If the sum still differs, the source changed
        /// at the pinned commit, which it can't, or the pin is wrong: correct the pin with the source's own
        /// sum, as its comment says.
        ///
        /// `stitch lettering --font` says the same of a font it finds by its family and style in the checkout
        /// of craft-fonts that `CRAFT_FONTS_DIR` names, whose file isn't the one the checkout's manifest lists.
        /// It isn't read: update the checkout, or check it out again.
        FontFileNotPinned = "SC-E1120", Error, "Font file not the one pinned";

        /// StitchCraft reads TrueType and OpenType font files, and collections of them, to set text in a
        /// font's own outlines. This file isn't one it can read, so nothing was set in it.
        ///
        /// The message says why: the file isn't a font or a collection, it is larger than the 64 MiB a font
        /// may be, the collection holds fewer fonts than the face asked for, its table directory can't be
        /// read, its units per em lie outside 16 to 16,384, or the font's tables are too damaged to shape the
        /// line. Choose another font, or a file of the font from its source.
        FontNotRead = "SC-E1121", Error, "Font file not read";

        /// A variable font is set at one of its named instances, such as Bold, or at values of its axes, such
        /// as `wght` 650. The font has no instance of the name asked for, no axis of the tag asked for, or the
        /// value lies outside the axis's range. Nothing was set in it.
        ///
        /// The message names what the font has: its named instances, or its axes with their ranges. Choose one
        /// of them.
        FontInstanceNotFound = "SC-E1122", Error, "Font instance not found";

        /// A glyph of the text can't be drawn: its outline is damaged, it is made of components that never
        /// end, or it has more than the 10,000 outline commands a glyph may have. It is left out, and the
        /// letters after it keep their places.
        ///
        /// The message names the glyph, the characters it sets and why. A font that a viewer shows whole may
        /// still hold such a glyph: take the font from its source again, or choose another.
        GlyphNotDrawn = "SC-W1123", Warning, "Glyph not drawn";

        /// The line mixes letters written right to left, such as Hebrew or Arabic, with letters written left
        /// to right. It was shaped in one direction, the one its first letters take, so the words of the
        /// other direction stand in the wrong order.
        ///
        /// The message names the direction it was shaped in and the first letter of the other. Set each
        /// direction's words as a line of its own.
        TextDirectionsMixed = "SC-W1124", Warning, "Text in 2 directions";

        /// A line of text is set in a font from at most 1,000 characters. This line is longer, and nothing was
        /// set.
        ///
        /// The message gives the line's length. Break the text into several lines.
        LineTooLong = "SC-E1125", Error, "Line of text too long";

        /// Text in a font file is set at a height given as the capitals' height, which a font states in its
        /// `OS/2` table or which is measured on its flat-topped capitals, H, I, E and X. This font states none
        /// and has none of those capitals to measure, so nothing was set: a height made up for it could be far
        /// from the one asked for.
        ///
        /// The message names the font. Choose another font, or a newer version of this one.
        FontWithoutCapitalsHeight = "SC-E1126", Error, "Font has no capitals' height";

        /// A part of a letter that one satin column can't follow, because it turns a corner or bends too
        /// tightly for its width, was cut at its corners into pieces, each sewn as a satin column of its own,
        /// as a person digitizes a letter's strokes.
        ///
        /// The message names the letter and how many pieces its part was cut into. Nothing needs doing.
        GlyphPartCut = "SC-I1127", Info, "Letter cut at its corners";

        /// With `auto_narrow_rows` off, a piece of a letter cut at its corners still isn't what a satin column
        /// sews well. One that crowds on one edge sews as satin all the same, and the cap takes thread where it
        /// sews thick. One whose column can't be drawn, or would pass the widest column, runs as a triple run. A
        /// part whose cut would still crowd sews whole, named here too. Rows, the default, say nothing of it.
        ///
        /// The message names the letter, what the piece sews as and why. A larger or smaller height can change
        /// it, and so can another font.
        GlyphPieceNotColumn = "SC-W1128", Warning, "Piece of a letter not a clean satin column";

        /// A letter's part that the column rule refuses was cut at its corners, but the columns or the centre
        /// line of one of its pieces can't be found, a fault in StitchCraft that would refuse the whole text
        /// (`SC-E0009`). The part sews as it would uncut: filled, as `SC-I0902` says.
        ///
        /// The message names the letter and how many pieces its part was cut into. A larger or smaller height
        /// can change it, and so can another font.
        GlyphPartLeftUncut = "SC-W1129", Warning, "Letter left uncut at its corners";

        /// `stitch font sample` left something out of a font's sample sheets: a glyph that says an error or sews
        /// nothing when it is planned alone at a height, a glyph, word or kerning pair wider or taller than the
        /// hoop, or the characters past the most a sample sews. The rest of the sheets sew.
        ///
        /// The message names what was left out and why. The report lists each glyph with what it said alone, and
        /// a glyph refused there is marked so.
        SampleLeftOut = "SC-W1130", Warning, "Left out of a font's sample sheet";

        /// Routing inside a glyph of a font file (M15.8) would add a piece whose thread makes the glyph too
        /// thick. The piece is a run that joins 2 groups of a part, or a stretch the route runs under, never a stroke of the glyph itself
        /// (`REQ-FONT-066`). Measured on the glyph alone, on 25 grids laid from its pen point, it would bring a spot up to
        /// `auto_thick_cap_fills` where the digitized glyph's stays below, or raise a spot already there. Or a stitch of it would come
        /// within 1 mm of the glyph's outline left of its pen point or right of its advance, where a neighbouring
        /// letter sews too. The needle jumps across the piece instead, with locks at both ends, and the jump
        /// thread is cut after sewing.
        ///
        /// The message gives the glyph and how many pieces were left out. A larger height often gives the
        /// run room, and `auto_glyph_route` off sews the glyph as digitized.
        GlyphJumpKept = "SC-W1131", Warning, "Run inside a glyph refused for its thread";

        /// Text in a font file is set by the capitals' height its `OS/2` table states, unless that lies more than
        /// 5 % under the lowest top of its flat-topped capitals, H, I, E and X, or over the highest, or it states
        /// none. The text was then set by their median top, so that its capitals sew as tall as asked.
        ///
        /// The message gives both heights in font units, and how tall the capitals would have sewn by the stated
        /// height. Nothing needs doing: tell the font's makers if its table is wrong.
        CapitalsHeightMeasured = "SC-W1132", Warning, "Font's capitals' height measured";

        /// A text set in a font file is too thin for satin columns at the height it is set: its median stroke,
        /// measured along the middles of all its glyphs, is narrower than three quarters of the narrowest
        /// lettering column, `auto_min_lettering_column_mm`, 0.8 mm by default. Satin that narrow sews its
        /// stitches into each other's holes, so the text sews its strokes as rows of a plain fill instead, all
        /// of it, so that its letters match. A part too wide for a column still fills.
        ///
        /// The message gives the text, its median stroke and the height from which it sews satin columns. Set
        /// the text that tall, or choose a bolder font.
        TextRuns = "SC-W1133", Warning, "Text too thin for satin columns";

        /// Two strokes of a glyph of a font file, or the 2 sides of a counter, are drawn nearer than the
        /// narrowest lettering column, `auto_min_lettering_column_mm`. Their thread ends
        /// 0.1 mm past each edge, as every shape's does (`auto_extra_width_mm`), and
        /// the threads of both may spread into each other and close the letter.
        ///
        /// It is said once for a text, naming its letters that are drawn so, and once for a glyph outside a
        /// text with how many places and how near the nearest lies. Set the text taller, or choose a font whose
        /// counters are more open.
        LetterStrokesNear = "SC-W1134", Warning, "Strokes of a letter drawn too near";

        /// Letters of a text in a font file sew as a picture's shapes: each one that reached the warning's limit by
        /// the lettering's rules and less so, or the whole text when half its satin thread would crowd by them.
        /// Said once for a text. Set the text taller, or choose a more open or lighter font.
        LettersSewnOtherWay = "SC-W1135", Warning, "Letters sewn another way for their thread";
        } }
    };
}
