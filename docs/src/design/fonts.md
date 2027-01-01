# Fonts

<!-- implements: crates/stitchcraft-outlines/src/**, crates/stitchcraft-svg/src/font/**, crates/stitchcraft-svg/src/lettering/**, apps/stitchcraft-cli/src/commands/lettering.rs, apps/stitchcraft-cli/src/commands/lettering/**, apps/stitchcraft-cli/src/commands/font.rs, apps/stitchcraft-cli/src/commands/font/** -->

Lettering sews text in a font. M14 sets text in embroidery fonts, digitized glyph by glyph in Ink/Stitch's
font format. M15 ports an ordinary TrueType or OpenType font automatically. It reads each glyph's outline at
the height the text is set and works out how the glyph sews ([roadmap](../plan/roadmap.md)). This page
records the research both milestones rest on, counted and read on 2026-11-02. The sources are listed at the
end. Since M8.6, Ink/Stitch's fonts are a corpus of the differential, each glyph sewn in both programs
([the corpus](#the-corpus)).

## Ink/Stitch's fonts

Ink/Stitch's fonts are a repository of their own,
[inkstitch/embroidery-fonts](https://github.com/inkstitch/embroidery-fonts), which Ink/Stitch includes as its
`fonts` folder. At commit `c7e3a05` it has 142 fonts. Ink/Stitch's tutorial on making a font and its page on
the font tools document the format. The numbers below were counted from the font files.

- **A font is a folder.** `font.json` gives the font's settings, and a glyph file gives its glyphs for each
  direction it sews in. 137 fonts sew left to right (`ltr.svg`) and 17 right to left (`rtl.svg`), 12 of
  them both ways. One font also sews top to bottom and bottom to top. 5 large fonts split a direction into
  several files, in a folder of that name. The folder also has a licence file and a preview picture.
- **A glyph file** has a layer for each glyph, labelled `GlyphLayer-` followed by the character, and a guide
  named `baseline`. A layer can be named for several characters, as for a ligature. An Arabic letter has a
  layer for each of its forms.
- **The settings** name the font, its licence and the font it was made from, with that font's address.
  `size` is the height of a reference capital in millimetres, and `min_scale` and `max_scale` bound the
  heights the font sews at. `horiz_adv_x` gives each glyph's advance, with a default and the space's.
  `kerning_pairs` gives each pair's adjustment, which is subtracted from the advance. Further keys force
  upper or lower case, name the glyph sewn for a missing one, and say whether the font sews lines back and
  forth, sorts its colours or is routed by auto-satin.
- **Heights.** A font sews from `size` × `min_scale` to `size` × `max_scale`. The least heights range from
  2.8 mm (Glacial Tiny) to 144 mm and the greatest from 6.9 to 468 mm. Their medians are 20 and 45 mm. 21
  fonts are tagged `tiny`.
- **Stitch types.** 94 fonts sew satin columns, 73,422 of them. 119 fonts sew running stitches, 67 tatami
  fills and 25 cross stitch.

**How they are made.** 134 of the fonts name the font they were made from, 36 of them from Google Fonts. The
tutorial starts from a TrueType or OpenType file. FontForge writes it as an SVG font, and an Ink/Stitch tool
splits that into glyph layers at a chosen height. Each glyph is then digitized by hand, with its satin
columns and rungs, where it starts and ends, its trims and its settings. The tutorial calls each letter "a
small embroidery in itself" and ends with "real stitchouts are the ultimate test".

**Small sizes** are separate fonts. Pacificlo tiny sews Pacifico from 4.2 to 9.4 mm, and Pacificlo from 13.6
to 23.8 mm. Pacificlo tiny, Amitaclo small and Chicken Little KOR Small keep their larger fonts' columns with
lighter settings. Their satin spacing is 0.25 mm, without a zigzag underlay, and their pull compensation is
0.05 to 0.1 mm in place of 0.2 to 0.3 mm. Venezia small also sews satin columns where Venezia sews running
stitches. At their least heights, the median satin column of 4 small fonts is 0.47 to 0.61 mm wide, and a
tenth of their columns are narrower than 0.3 to 0.5 mm. The 4 are Ink/Stitch Small Font, Glacial Tiny,
Pacificlo tiny and Venezia small. Automatic digitizing sews a line narrower than 1 mm
(`min_satin_stroke_width_mm`) as a run.

**Licences.** By their licence files, 102 fonts are under the OFL, 25 under CC BY-SA, 1 under CC BY, and 3
in the public domain or under CC0. 8 are under CC BY-NC-SA, 1 under CC Attribution-NoDerivatives and 1 under
the GPL-3.0. NickAinley, the 142nd, is under a free font's licence, with its authors' permission for
Ink/Stitch. The licence field of `font.json` disagrees with the licence file for 3 fonts. It names the OFL
for `precious`, whose licence file is the GPL-3.0 with a ban on selling the font. It names CC BY-SA for
`cogs_KOR`, under CC BY, and for `nick_ainley`. Ink/Stitch 3.3.0 renamed 14 fonts to respect the OFL's
Reserved Font Names.

**Lettering.** Ink/Stitch's lettering (`lib/lettering` at `d59c9ab`) advances each glyph by its own advance,
less the kerning of its pair, and each word by the space's advance. The user can widen the spacing of
letters, of words and of lines by a number of millimetres. Lines align left, centre or right, or are
justified as a block. A trim
can follow each letter, word or line. Lines sew back and forth in a font with a variant for the other
direction, and a sortable font's colours sew in order. Batch lettering clamps the scale to the font's range.
In a font whose `auto_satin` is on, Auto-Route Satin Columns routes the satin columns and strokes of the
whole text, their order kept and without trims, before the trims are added and the colours sorted. Each
piece goes to the end of the group its element was in. The key is on when `font.json` leaves it out, and
at `c7e3a05` every font sets it, Ink/Stitch Small Font and Medium Font on and the other 140 off.
StitchCraft's lettering routes such a font's text with M10.4's function ([routing tools](routing.md)).

## The corpus

M8.6 makes Ink/Stitch's fonts a corpus of the [differential](conformance.md#l3--inkstitch-differential-nightly).
`cargo xtask corpus` fetches the archive GitHub makes of `c7e3a05`, the commit
`conformance/inkstitch/fonts.toml` pins, and checks its SHA-256 before it unpacks it. The fonts stay in a
cache outside the repository: the folder `STITCHCRAFT_CORPUS` names, or `stitchcraft/corpus` in the user's
cache folder. No font file is committed. Outside the repository the gates leave them alone, where the
clean-room check would find the GPL in one font's licence. `cargo clean` keeps them, and every worktree
shares them.

**The fonts it takes.** A licence file names the font's own licence first, in a sentence such as "This font
has been adapted for Ink/Stitch and is licensed under the SIL Open Font License". It often names the licence
of the font it was made from after it, or quotes it. So of the licences a file names, the first is the
font's. The corpus takes the fonts under the OFL, CC0 or the public domain, CC BY and CC BY-SA, whose
adaptations may be shared for any use: 131 fonts, with 167 glyph files and 21,179 glyphs. The report names the
other 11, which are never sewn.

**A glyph as a design.** Ink/Stitch's lettering takes every group labelled `GlyphLayer-`, wherever it lies in
the file, and so does the differential: of the 21,616 glyphs of the 142 fonts, 3,030 lie inside other groups.
Each glyph is cut out of its glyph file as a design of its own. Its group is shown, as lettering shows it, and
every other drawn element is left out, in the groups round it too. The rest of the file stays as it was
written, its version and definitions with the symbols of Ink/Stitch's commands among them, and so do the
transforms and styles of the groups round the glyph. Both programs sew that file. StitchCraft plans it for the reference machine with a
hoop 400 mm a side, since a glyph file is drawn at its font's height and a glyph can be wider than the
reference hoop.

**The sample.** Every night the differential sews 4 glyphs of each font, 524 in all, and every Sunday all
21,179, in 6 parts. A font's glyphs are taken in the order of its files, sorted by path, and in each file in
its order. The sample takes the glyphs at the places 0, n/4, n/2 and 3n/4 of n, rounded down. It spreads over
each font, from its first glyph, and moves only when the pin does. Run from its checkout, Ink/Stitch logs at
its debug level, and a glyph took it 10 seconds, against 1.6 with the log turned off. On 2 cores the sample
then takes 12 minutes, and a twentieth of every glyph 22.

**What differs.** These counts are from runs on 3 November 2026, before M10.1 brought simple crosses. Of
the sample's 524 glyphs, 357 agree by every measure. 98 were of stitch types StitchCraft didn't sew then,
which the report listed, 66 of them in cross stitch and the rest in tartan fills, ripples and guided fills.
They joined the comparison with M10's steps, the simple crosses with M10.1 and Jersey 15's double crosses
with M10.2. Sewn alone with M10.2, every one of Jersey 15's 162 glyphs agrees, the 2 programs' threads
overlapping by 1.000 in each. Ripples joined with M10.8, and guided ripples with M10.11. Of the 324 glyphs of
the 3 Ondulamarif fonts, sewn alone on 8 November 2026, 144 agree and 180 differ as the ledger explains,
most of them by where each program's running stitch places the needle points of a ripple's lines. Medium
has 57 that agree and 51 excused, S 46 and 62, and XL 41 and 67. The sample's other 69 differ as the
ledger explains,
`conformance/inkstitch/glyphs.toml` naming the glyphs each excuse is for. A glyph may differ in more than
one way. A twentieth of every glyph, the seventh of 20 parts, holds 1,059 glyphs. Of them 699 agree, 238
are listed and 122 differ as the ledger explains. It found the last 3 rows of the table, which the sample
has none of, and a glyph neither program wrote a file of, which agreed: the U of Apex simple small, whose
satin column neither could sew then.

| Difference | Sample | Twentieth | Explained by |
|---|---|---|---|
| The threads named by other entries of Brother's palette, both files changing thread at the same blocks | 34 | 29 | `DEV-THREAD-001`, checked |
| Running stitches placed otherwise, more of them on tight curves, within 0.3 mm of each other | 14 | 28 | `DEV-RUN-002`, checked |
| Elements whose settings StitchCraft can't read, left out, such as a `repeats` of `0 2` in Neon blinking | 6 | 38 | `DEV-PRM-001` |
| Stitch patterns, which StitchCraft doesn't apply, in Initials XL and Mai en fleur | 5 | 6 | `DEV-SVG-026` |
| Random satin widths, and a negative width decrease raised to 0, in Magnolia bicolor and Cats | 4 | 7 | `DEV-SAT-002`, `DEV-PRM-002` |
| Meander tiles of StitchCraft's own, in Barstitch textured | 4 | 8 | `DEV-FILL-018` |
| Cooper Marif's fills in a viewBox of another shape than its page, which StitchCraft centres and Ink/Stitch doesn't | 4 | 6 | `DEV-SVG-025` |
| Satin stitches longer than the machine's 12 mm, split, in Hebrew simple rounded small, whose pull compensation is 10 mm | 2 | 1 | `DEV-FIN-001`, checked |
| Needle points nearer the one before than the machine's shortest stitch, 0.3 mm, left out, in Honoka's underlays of 0.2 mm stitches and DejaVu's full stop | 0 | 3 | `DEV-FIN-001`, checked |
| A needle point Ink/Stitch sews where a path ends with a move-to that draws nothing, 24 mm above Kum Tsoan relief's V | 0 | 1 | `DEV-SVG-011`, checked |
| A jump that goes nowhere in Ink/Stitch's file, which pystitch writes | 0 | 1 | `DEV-FMT-001`, checked |

A checked excuse counts only where the differential undoes the deviation in Ink/Stitch's file and the measure
then agrees, or where each program's thread lies within 0.3 mm of the other's. Without its 6 stitch patterns,
Ink/Stitch sews Initials XL's B in 9,804 stitches, against StitchCraft's 9,805 and its own 12,158. In a page
of its viewBox's shape, Cooper Marif's 7 overlaps by 0.999, against 0.573. Without its needle points nearer
the one before than 0.3 mm, Ink/Stitch sews Honoka's 服 in 1,889 stitches, against StitchCraft's 1,935 and its
own 3,101.

**Every glyph.** The first run of every glyph, on 3 November 2026 at `c31df0d4`, found 56 glyphs that differ
by more than the ledger explained and 11 that didn't sew, in 20 fonts. The 11 are glyphs of one empty path,
such as Egyptian's spaces and Noble's tilde. Ink/Stitch doesn't write a file of them and says it didn't
find an element to sew, and StitchCraft writes none with `SC-E0010`, so they agree now. `--font` sews the 20
fonts' 4,961 glyphs alone, and M8.6 sorted the 56 by their causes:

| Cause | Glyphs | What M8.6 did |
|---|---|---|
| Running stitch outlines whose needle points set the bounds the files are aligned by, round the fills of 22 of Western Light's glyphs and beside satin columns in 3 glyphs of other fonts | 25 | Excused by `DEV-RUN-002`, checked within 0.3 mm |
| Corners of 2 subpaths that meet but for rounding, 2e-15 to 7e-15 CSS pixels apart, so shapely repairs the shape, in 14 cross stitch glyphs of Egyptian's 2 sizes and in Jaquarda Bastarda 9's ® | 15 | Excused by `DEV-FILL-001`, for the glyphs named |
| A rung that rounding leaves a hair short of a rail, which Ink/Stitch takes for a rail, in 3 glyphs of AGS Garamond and in Apex simple's q in both its sizes | 5 | The V, which StitchCraft didn't sew, is fixed and agrees now. `DEV-SAT-013` excuses the other 4 |
| Fills that run along their own edges (`SC-I0313`), in Califragilistic | 3 | Excused by `DEV-FILL-001` |
| Cross stitch parts that reach equally far left after the repair, in Egyptian small's ǘ and ӳ | 2 | Excused by `DEV-FILL-029` |
| Satin rings that start apart, in Initials XL's comma and Alchemy's 🜂 | 2 | Excused by `DEV-SAT-009` |
| The second of 2 satin rings started past a rung, its stitches leaning up to 89°, in Emilio 20 tricolore's E | 1 | Fixed: it starts at its nearest node that no rung lies before |
| Travel under a tatami fill's rows, in Alchemy's ¯ | 1 | Excused by `DEV-FILL-007` |
| Jumps that go nowhere after lock stitches 2 satin columns force, in DejaVu's Ä | 1 | `DEV-FMT-001`, now undone within colour blocks too |
| Top stitches that Ink/Stitch's plan drops beside the underlay's last point, 0.4 mm off each tip of Manga Impact's & | 1 | Excused by `DEV-RUN-003` |

Run again on 8 November 2026 with these changes, the 20 fonts' glyphs give 4,644 that agree and 317 that
differ as the ledger explains. None differ otherwise or are known follow-up work, and every one sews.
The rung fix also lets StitchCraft sew the x and the U of Apex simple, in both its sizes, which neither
program sewed before. Ink/Stitch still calls their columns not stitchable, and `DEV-SAT-013` excuses them.
A scan of every glyph file's satin columns found 5 more fonts with columns the 2 fixes could change. Run
again too, their 562 glyphs agree, but for 2 that excuses made before M8.6 explain.

## Licences in the font repository

[ADR-0020](adr/0020-fonts-from-a-repository-of-their-own.md) sets which licences StitchCraft's
font repository takes and how a font's licence is checked when it joins. Read on 8 November 2026, each of
the 131 licence files the corpus takes at `c7e3a05` names an allowed licence first. 32 of them also point
at the terms of the font each was made from, or at a permission its author gave:

- 15 point at an original under the OFL or in the public domain, such as Magnolia Script, Linux Libertine
  and Apex Lake, or under DejaVu's licence.
- 7 point at an original that its author's own terms let anyone use, without a word on shared
  adaptations, and at its author's leave to use it for Ink/Stitch. Aventurina, Bluenesia Satin, Cherry for
  inkstitch, Cherry for Kaalleen, DinoMouse72, Learning curve and Monicha are these 7.
- 7 are the Emilio 20 fonts, whose original the files name as under CC BY-SA and "used and distributed with
  permission from the author".
- 3 draw animals of the Emoji Embroidery Project, whose author allowed their use in fonts for Ink/Stitch.
  The 3 are Animals Alphabet, Alphabet des animaux and Tieralphabet.

The ADR keeps the 7 of the second kind out until their authors allow sharing beyond Ink/Stitch, and a person
reads the 10 of the last 2 kinds before they join.

## The reader

`stitchcraft_svg::font::read` reads a font in Ink/Stitch's format from the files of its folder, as
Ink/Stitch's lettering reads it at `d59c9ab` (`lib/lettering/font.py`, `font_variant.py` and `glyph.py`),
run as a black box on fonts drawn for it ([ADR-0020](adr/0020-fonts-from-a-repository-of-their-own.md)). M14.2's lettering sets text with what it reads, as `REQ-FONT-002` to `REQ-FONT-008` say.

- **Settings.** `font.json` is UTF-8 text, with or without a byte order mark, and holds an object of
  settings. Each key that Ink/Stitch reads is read at Ink/Stitch's default where the file lacks it, as the
  [font settings](../user/reference/font-settings.md) page gives them. A value of another type keeps the
  default (`SC-W1102`), and a key Ink/Stitch doesn't read is ignored (`SC-I1105`). A font without a
  `font.json` that holds an object isn't read (`SC-E1101`). Ink/Stitch loads such a font with every setting
  at its default and leaves it out of its list of fonts, as it has no name.
- **Directions.** A direction's glyph files are `ltr.svg`, then the SVG files directly in a folder `ltr`
  by their names, and the same for `rtl`, `ttb` and `btt`. An older font names its files `→.svg`, `←.svg`,
  `↓.svg` and `↑.svg`, as Ink/Stitch Small Font's README describes them. Ink/Stitch takes a folder's files
  in the order the system lists them in, which differs from system to system. 2 fonts at `c7e3a05` draw a
  glyph in 2 files of a direction. Roman bicolor AGS draws 66 glyphs in its `mono.svg` and again in its
  `zbi.svg`, whose name sorts after it, and AGS Garamond's full stop is in both its files. A file
  compressed with xz isn't read (`SC-W1103`).
- **Glyphs.** Each group labelled `GlyphLayer-` and a name is a glyph, wherever it lies. Its name is its
  label in Unicode's NFC, so the ohm sign is the Greek omega, and of 2 glyphs of one name in a direction the
  later counts (`SC-I1105`). Its design is the one the glyph differential cuts and sews
  ([the corpus](#the-corpus)), read by the SVG reader with what the reader says of it.
- **The box.** A glyph's box spans the x of the points that its `<path>` elements reach, connectors'
  aside. A subpath reaches its ends and its curves' turning points, and a move-to that draws nothing
  reaches its place. Hidden paths count,
  and so does a glyph inside the glyph. Ink/Stitch's lettering places each glyph by its box's left edge,
  and advances a glyph without an advance of its own to its right edge. A path whose transform doesn't
  read counts where it lies without it, where the SVG reader leaves it out of the design (`SC-W0804`).
  Ink/Stitch leaves a glyph out when its group has no path, or when a path in it draws nothing, such as one
  of empty path data. StitchCraft leaves it out too (`SC-W1104`). 12 glyphs at `c7e3a05` are left out so,
  11 of them of one empty path.
- **The baseline.** A glyph file's baseline is its first guide labelled `baseline`. Inkscape writes the
  guide's y up from the page's bottom, and the baseline lies the page's height in user units less that y
  below the top. The page's height is the viewBox's, or else the root's height in pixels, and 0 when the
  root has no height in a unit, as 2 of Ink/Stitch's glyph files have none. Without the guide the
  baseline is the page's top (`SC-I1105`).
- **Lengths.** The reader gives every length in millimetres. The box and the baseline lie on the glyph
  file's page, as the glyph's design does, and the advances, the kerning, the space and the leading are
  converted from `font.json`'s CSS pixels. A pair's kerning is the value for its 2 labels with a space
  between them, or else joined, as older fonts write 195,269 of the 1,816,358 pairs at `c7e3a05`. A
  glyph's advance is its own, or else `horiz_adv_x_default`, or else its box's right edge.
- **The licence.** The licence file, and the licence it names first, as the corpus reads it.

**Measured against Ink/Stitch.** On 8 November 2026 both programs read the 142 fonts of `c7e3a05`. They
found the same 21,502 glyphs in the same directions, and the same default direction for each font. 21,132
glyphs have the same left edge, width and baseline within a micrometre. The numbers from Ink/Stitch have
6 digits, such as 11.3386 for StitchCraft's 11.338584. The other 370 differ for 2 causes:

- 303 are the glyphs of the 3 fonts whose glyph files draw a viewBox of another shape than the page, which
  StitchCraft centres and Ink/Stitch doesn't (`DEV-SVG-025`). Their boxes lie right of Ink/Stitch's, as their
  designs do: 30.0 mm in Califragilistic, 16.5 mm in Cooper Marif and 24.8 mm in InfiniPicto.
- 67 are the glyphs drawn in 2 files of a direction, which Ink/Stitch took in the system's order.

Ink/Stitch Small Font, under the OFL, is the corpus's case of a real font (`REQ-FONT-008`). Its 98
left-to-right and 89 right-to-left glyphs read with nothing said, and plan in 17,890 stitches for the
reference machine with a hoop 400 mm a side.

## Lettering

`stitchcraft_svg::lettering::set` sets a text in a font the reader read, and `stitch lettering` is its first
host (M14.2, `REQ-FONT-009` to `REQ-FONT-014`). `set_along` sets it along a path (M14.3, `REQ-FONT-015` to
`REQ-FONT-020`). Both follow Ink/Stitch's lettering, read at `d59c9ab` (`lib/lettering/font.py`,
`font_variant.py`, `lib/extensions/batch_lettering.py` and `lettering_along_path.py`) and run as a black box.
The text becomes a design, which every host plans as it plans any other. Its elements are marked
`Lettered::Set`, and the passes of automatic digitizing that place lettering mark theirs
`Lettered::Digitized` ([the cap and lettering](image-to-embroidery.md#the-cap-and-lettering)).

Ink/Stitch's fonts draw the runs between their columns dashed, to tell them from the columns. The reader names each such shape of a
file a person drew (`SC-W0802`). Of a font's glyphs it counts them, and the text says the count once, as `SC-I1105` (`REQ-FONT-073`).

`--fit` (`REQ-FONT-072`, M16.5) sets a text a second time when the hoop doesn't hold it, at the scale at which it does. The text's drawn
lines are measured, as for `--size hoop`, because planning refuses a text that is too large before it has a size to measure. A font's
letters change in proportion to the scale, and one more setting is enough. The font keeps the scale in its range, and a text too long
at the smallest is refused as any design is. The simple app then turns it. `--thread` (`REQ-CLI-068`) changes the threads of the text once
it is planned, as it does a design's.

- **Lines and words.** The text is read in Unicode's NFC, as glyphs are named. A line ends at a line feed
  and loses the spaces at its ends. Its words lie between its spaces, and between 2 spaces in a row lies an
  empty word. A word is set in the case `letter_case` forces.
- **Glyphs.** At each character of a word, the glyph with the longest name that the rest of the word starts
  with sews, and the text goes on after that name. A ligature's glyph, named by its letters, sews for them.
- **A missing character** sews as the glyph `default_glyph` names, and `SC-W1107` names the character. In a
  font without that glyph the pen moves on by a space, and the warning says that instead.
- **Places.** A word's first glyph has its box's left edge at the pen, which starts each line at 0. Each
  later glyph's origin lies its predecessor's advance after that glyph's origin. The pair's kerning is
  taken from that distance and the letter spacing added to it. Its box lies its own left edge after its origin. After a word the pen lies the
  last glyph's advance after its origin, plus a space's advance and the word spacing. Ink/Stitch adds a
  glyph's left edge to its place for every glyph but a word's first, which is the same rule told from the
  pen.
- **Lines.** Each line's baseline lies `leading` plus the line height below the line before. An empty line
  takes its height too.
- **Alignment.** A line's width spans its glyphs' boxes. Left-aligned lines stay. Centred, a line moves left by
  half its width, and right-aligned by all of it. The first line's start is then the text's centre or its
  right edge. A block moves each word of a line right by its place in the line times an equal share of
  what the line lacks to the widest line. Ink/Stitch's `letterspacing` does the same to the glyphs of a line
  of one word.
- **The scale.** The text is set at `scale` percent of the font's size, kept within `min_scale` and
  `max_scale`, as Ink/Stitch's batch lettering keeps it. Outside them the text is set at the nearer end, and
  `SC-W1106` names the range in percent and in millimetres of height. The elements are scaled about the first
  line's start on its baseline, each with its stroke's width. The spacings are scaled with the text, as
  Ink/Stitch scales the group it sets the text in: 1 mm of letter spacing at 50 percent is 0.5 mm. An
  element's stitch settings aren't scaled, in either program.
- **Right to left.** In a font whose `text_direction` is `rtl`, a line's words and each word's glyphs are
  laid in the reverse of their order in the text, and a pair's kerning is looked up with the glyph that
  comes first in the text first. The glyphs of an `rtl` direction are drawn to sew from the right, and a
  line in them sews from its last glyph to its first.
- **Back and forth.** A font's author can digitize each glyph twice, to sew from the left and from the
  right. With `back_and_forth` on, which is the default as in Ink/Stitch, the lines of a text in such a font
  take their glyphs from the font's default direction and from its reverse, one line from each. The lines are counted
  from 0, the empty ones too. A line then starts where the line before it ended, and the thread between
  them is short. The glyphs lie where they lie one way, within the difference between a glyph's 2 drawings.
  A font needs glyph files for both directions, and its `reversible` must not be off: 12 of the 142 fonts at
  `c7e3a05` have both. In another font every line sews the default way. Ink/Stitch does that in silence.
  StitchCraft says it with `SC-W1110` when the text has a line to sew back, since the thread then crosses the
  text from each line's end to the next line's start. A character that the reverse direction lacks sews
  as the default glyph, as any missing character does.
- **Trims.** `trim` chooses where lettering adds a trim, and `off` is the default, as in Ink/Stitch. With
  `glyph` a trim follows each glyph. With `word` it follows the last glyph sewn of each word, and with `line`
  of each line, but never the text's last glyph. A trim is the setting `trim_after` on the last element the
  glyph sews, which the planner reads as it reads any element's. A glyph's own trims stay with every choice.
  The planner joins or jumps between 2 letters without a trim as it does between any 2 elements, for the
  machine's profile.
- **Sorted colours.** A multicolour font sews each letter in several threads, and its author numbers each
  element's colour with `color_sort_index`. In a font whose `sortable` is on, `color_sort` sews the elements
  in the order of those numbers, and those of one number in the order they sewed in. `all` sorts the whole
  text's elements, and `line` and `word` sort each line's or each word's. An element without a number sorts as number 404,
  after the others, as in Ink/Stitch. The elements of a number that `combine_at_sort_indices` lists become
  one element, the first, with the subpaths of the others. A tartan or a linear gradient fill made so gets
  `stop_at_ending_point`, as Ink/Stitch sets it. Sorting moves no glyph. A glyph's colours no longer sew
  together once sorted, and a trim then follows the last element of each of them. In a font
  that doesn't sort, the text sews as it is drawn and `SC-W1110` says so. The numbers are lettering's to
  read, and it takes them off the design's elements, sorted or not: the planner has no setting of that name
  and would warn of it on every element.
- **Auto-satin.** In a font whose `auto_satin` is on, when the text has a satin column, the text's satin
  columns and strokes are routed before the trims are added and the colours sorted. They are routed by `stitchcraft_engine::route` as Auto-Route Satin Columns routes them with
  Preserve order on and trims off ([routing tools](routing.md)). The route's elements replace them. Each
  sews at the end of the glyph its element was in, after the glyph's fills, where Ink/Stitch puts it at the
  end of the group it was in. A text without a satin column sews as its glyphs draw it. The routing's
  warnings are passed on, and its notes aren't.
- **Widened.** `widen_percent` widens every satin column of the text by that percent of its width on each
  side, by adding to its pull compensation (`REQ-FONT-024`). It is 0 by default. Then a font sews as its
  author digitized it ([bold letters under the bold font's heights](image-to-embroidery.md#bold-letters-under-the-bold-fonts-heights)).
- **Bounded.** Any text, any path and any numbers give a design or `SC-E1108`, never a panic. The layout,
  the seats on a path, the placing, the trims and the sort charge one meter of the budget, and the routing
  has the budget again.

**The settings** are named as Ink/Stitch names them. Its batch lettering has `scale`, `color_sort`, `trim`,
`text_align`, `letter_spacing`, `word_spacing`, `line_height`, `text_position` and `vertical_text_position`,
and its lettering window has `back_and_forth`. `widen_percent` is StitchCraft's own (M14.9). `lettering::SETTINGS` declares each once with its help, and
the options of `stitch lettering` take their help from it ([command line](../user/reference/cli.md)).

### Along a path

`lettering::set_along` sets a text along a path. Each glyph is moved to a seat on the path and turned, and
the text lies in the path's millimetres.

- **The path** is the first subpath of the path given, followed within 0.01 mm. Ink/Stitch takes the first
  subpath too. A closed path is followed from its start, round to its start again.
- **A glyph is never bent.** It is a small embroidery, with satin columns whose stitches were set
  square to them, and it is moved and turned as a whole. The point where its box's left edge meets its
  baseline lies on the path. The glyph is turned about that point, the way the path runs from there to the
  point its box's width further along. Its baseline is then the chord of the path under it. On a straight
  stretch the glyph stands on the path. On a bend its ends touch the path, and across a sharp corner it
  bridges the corner. The glyphs before and after a sharp corner can overlap on the corner's inner side.
  Both programs leave them so: round the corner, or space the letters.
- **Along the path** the glyphs of a line keep the distances the layout gives them, measured from the
  line's leftmost box. `text_position` says where the line starts. With `left` it starts at the path's
  start. With `center` it is centred on the path's length, and with `right` it ends at the path's end.
- **Stretched.** With `stretch` the line starts at the path's start, and what the path is longer than the
  line is shared out equally: one share between 2 glyphs of a word, and 2 between 2 words.
- **Across the path.** `vertical_text_position` says which part of the text lies on the path. With `top`,
  the default, the text stands on the path by its lowest point, a descender's end if it has one. With
  `baseline` the first line's baseline lies on the path. With `bottom` the text hangs from the path by its
  highest point. The text's lowest and highest points are measured on the points of its glyphs' paths.
- **Lines.** Each later line lies `leading` plus `line_height` further across the path, at the places along
  the path it would have as the first line. On a straight path that is a parallel line. On a bend, the
  letters of a line on the bend's inner side lie closer together and can touch, and those on its outer side
  lie further apart. Lines sew back and forth along a path as they do off it.
- **A line longer than its path** is set whole. On an open path it goes on straight past the end, the way
  the path ends, and before the start when the line is centred or ends at the path's end. On a closed path
  it goes round again, over its own start. A stretched line has its letters pushed together to fit. Each
  time `SC-W1109` gives the line's length and the path's.
- **A path without length** has nothing to follow, and the text is refused with `SC-E1108`.
- **From the command line** `--path FILE` names an SVG file. The path is the one labelled `batch lettering`,
  the label Ink/Stitch's batch lettering looks for. In a file without that label it is the first path that
  paints, and the summary names the path taken. The text lies where the path lies on the file's page.

**How Ink/Stitch does each**, from running its batch lettering at `d59c9ab` on paths drawn for it:

- It seats and turns a glyph the same way, by the chord under its box. A word on an arc, on a line and
  across a right angle has the same size in both programs to 0.1 mm, in each position
  ([measured](#measured-against-inkstitchs-lettering-along-a-path)).
- A line longer than its path has every glyph past the end at the path's end, unturned, one over the other.
  A centred line that would start before the path's start is counted from the path's end. StitchCraft sets
  the line on and warns (`DEV-FONT-004`).
- A text of 2 lines comes out with its first line only. The code moves each later line onto a curve parallel
  to the path, which no file it wrote showed. Along a path Ink/Stitch sorts no colours (`DEV-FONT-005`).
- A closed path is followed from its start, as an open one.

**What M14.2 chose.**

- *Advances and kerning by the whole label.* Ink/Stitch's lettering looks a glyph's advance and kerning up
  by its label, and takes a label longer than 11 characters from its 12th character on. It looks the advance
  of Allegria 55's glyph `Inkscape_logo` up as `go`. StitchCraft looks it up by the whole label
  (`DEV-FONT-001`).
- *The 3 fonts whose glyph files are centred.* The reader's boxes of Califragilistic, Cooper Marif and
  InfiniPicto lie right of Ink/Stitch's (`DEV-SVG-025`), and the layout adds a glyph's left edge for every
  glyph but a word's first. Their words are set wider than in Ink/Stitch by that offset between the first
  2 letters of each word. No lettering case covers them, and the step leaves them so.
- *Arabic forms wait.* A glyph named with `.isol`, `.init`, `.medi` or `.fina` is a form of an Arabic
  letter, which Ink/Stitch chooses by the letter's neighbours. StitchCraft chooses none yet. The letter
  is then a missing character and is named so, which keeps the gap loud.
- *Where the code lies.* The layout is in `stitchcraft-svg` beside the reader, since it needs the reader's
  fonts and the engine's routing and nothing else. `Path::map` of the engine became public for it.
- *Design settings.* The text's design has the default design settings, as Ink/Stitch's batch lettering
  sets a text in an empty document. A glyph file's own settings aren't the text's.

**Measured against Ink/Stitch's lettering.** On 16 November 2026 both programs set words in Ink/Stitch
Small Font and Medium Font. Ink/Stitch at `d59c9ab` ran as a black box. Its batch lettering runs without
a window and wrote each text as an SVG file and as a PES file. StitchCraft wrote its PES file with `stitch lettering`
for the Brother PE800.

- *Places.* The 11 glyphs of `Stitch Craft` lie at the same places in both fonts within 0.0001 mm, the last
  digit Ink/Stitch writes. Ink/Stitch's places are the translations of its glyph groups. A tolerance of
  0.001 mm is a hundredth of a machine file's unit.
- *Stitches.* The table gives each file's size, stitches, jumps and trims, read back from the PES file.
  The sizes agree to the file's 0.1 mm, and the jumps and trims are the same. The stitch counts differ by
  1.5 percent at most. Each program leaves out needle points closer than the shortest stitch in its own
  way, which the glyph differential records for single glyphs.

| Font | Scale | Text | StitchCraft | Ink/Stitch |
|---|---|---|---|---|
| Small Font | 70 % | `Hello` | 14.2 × 3.8 mm, 297 stitches, 1 jump, 0 trims | 14.2 × 3.8 mm, 293, 1, 0 |
| Small Font | 100 % | `Hello` | 20.2 × 5.4 mm, 401, 1, 0 | 20.2 × 5.4 mm, 407, 1, 0 |
| Small Font | 300 % | `Hello` | 59.8 × 15.6 mm, 1,113, 5, 4 | 59.8 × 15.6 mm, 1,116, 5, 4 |
| Small Font | 100 % | `Stitch Craft` | 51.4 × 6.2 mm, 875, 4, 3 | 51.4 × 6.2 mm, 874, 4, 3 |
| Medium Font | 75 % | `Hello` | 44.0 × 11.8 mm, 792, 5, 4 | 44.0 × 11.8 mm, 800, 5, 4 |
| Medium Font | 150 % | `Hello` | 87.6 × 23.4 mm, 1,473, 5, 4 | 87.6 × 23.4 mm, 1,459, 5, 4 |

`Stitch Craft` in Small Font at 300 percent is 153.6 mm wide in both programs, wider than the PE800's hoop,
and `stitch lettering` refuses it with `SC-E0701`. The comparison was run by hand, and the 3 differences
the step leaves are in the ledger (`DEV-FONT-001` to `DEV-FONT-003`).

**What M14.3 chose.**

- *Trims by the glyphs' words.* Ink/Stitch finds a word's end by counting the glyphs against the text's
  characters, and a ligature, one glyph for 2 characters, shifts its trims. StitchCraft goes by the words the
  layout laid (`DEV-FONT-006`).
- *Lines across the path.* A later line is pushed across the path glyph by glyph, where Ink/Stitch's code
  means to follow a parallel curve. The parallel of a path with corners needs its joins and its loops cut,
  and Ink/Stitch's own batch lettering never showed a second line to compare with.
- *The warning for one direction.* `back_and_forth` is on by default, as in Ink/Stitch, and most fonts sew
  one way. A text of several lines in such a font is warned of each time. The thread across the text is
  what the owner of a machine without a cutter has to cut, and the warning is where she learns of it.
- *A fill's angle isn't turned.* A glyph's elements keep their settings on a path, as they do when scaled.
  A fill's `angle` is among them, and its rows keep their direction on the fabric while the glyph turns.
  Ink/Stitch Small Font and Medium Font have no fills. A font with fills along a bend waits for a later step.
- *No case in the nightly differential.* The differential runs one Ink/Stitch extension, the one that
  writes a stitch plan from a design, on files in the repository. Lettering needs another extension and a
  font, and fonts aren't in this repository (ADR-0020). A case would need the font corpus fetched in that
  job and a second runner. The comparison stays by hand, with the commands in the hand-off notes.

#### Measured against Ink/Stitch's lettering along a path

On 16 November 2026 both programs set texts in Ink/Stitch Small Font at 300 percent along paths, as in the
measurement above. The arc is half a circle of radius 50 mm, from its left end over the top. The line is
100 mm long, and the corner is 30 mm across and then 40 mm down. Each cell gives the file's size, stitches,
jumps and trims.

| Path | Text | Position | StitchCraft | Ink/Stitch |
|---|---|---|---|---|
| arc | `Hello` | left, top | 46.4 × 56.2 mm, 1,121, 5, 4 | 46.4 × 56.2 mm, 1,114, 5, 4 |
| arc | `Hello` | centre, baseline | 66.8 × 23.4 mm, 1,119, 5, 4 | 66.8 × 23.4 mm, 1,117, 5, 4 |
| arc | `Hello` | right, bottom | 36.2 × 47.8 mm, 1,122, 5, 4 | 36.2 × 47.8 mm, 1,121, 5, 4 |
| arc | `He llo` | stretch, top | 129.2 × 62.0 mm, 1,114, 5, 4 | 129.2 × 62.0 mm, 1,119, 5, 4 |
| line | `Help` | left, top | 51.6 × 19.4 mm, 1,037, 4, 3 | 51.6 × 19.4 mm, 1,041, 4, 3 |
| line | `Help` | left, bottom | 51.6 × 19.4 mm, 1,037, 4, 3 | 51.6 × 19.4 mm, 1,042, 4, 3 |
| corner | `Hello` | left, top | 46.0 × 47.0 mm, 1,134, 5, 4 | 46.0 × 47.0 mm, 1,115, 5, 4 |

The other settings were measured off a path. Magnolia bicolor is a font of 2 colours that sorts.

| Font | Scale | Text | Setting | StitchCraft | Ink/Stitch |
|---|---|---|---|---|---|
| Small Font | 300 % | `Hello`, `World` | back and forth | 70.4 × 39.4 mm, 2,415, 10, 9 | 70.4 × 39.4 mm, 2,426, 10, 9 |
| Small Font | 100 % | `Hi yo`, `We` | no trim | 21.4 × 14.0 mm, 625, 4, 3 | 21.4 × 14.0 mm, 628, 4, 3 |
| Small Font | 100 % | `Hi yo`, `We` | trim after lines | 625, 4, 3 | 628, 4, 3 |
| Small Font | 100 % | `Hi yo`, `We` | trim after words | 625, 4, 3 | 628, 4, 3 |
| Small Font | 100 % | `Hi yo`, `We` | trim after letters | 641, 6, 5 | 643, 6, 5 |
| Magnolia bicolor | 100 % | `Ab cd` | unsorted | 7 colour changes | 7 |
| Magnolia bicolor | 100 % | `Ab cd` | sorted, all | 1 colour change | 1 |
| Magnolia bicolor | 100 % | `Ab cd` | sorted by word | 3 colour changes | 3 |

A trim after each line or word changes nothing in that text: its words and lines lie more than 3 mm apart,
and the planner jumps between them with or without a trim. A trim after each letter cuts the 2 joins
that auto-satin made inside `Hi` and `yo`. Magnolia bicolor's text is 106.8 × 33.6 mm here and
107.0 × 34.2 mm in Ink/Stitch, with one jump fewer, sorted or not. The glyphs differ so before any sort,
as the glyph differential records, and the sort doesn't change it.

**Jumps between letters.** With auto-satin, the letters of a word are joined by the shortest way from one
to the next. As in Ink/Stitch, a way shorter than the design's `collapse_len`, 3 mm, sews as a stitch on
the fabric between the letters. Small Font is drawn for that, and at its small sizes a word
sews without a jump. At large sizes the gaps grow past 3 mm and become jumps, whose threads the PE800
leaves to cut by hand.


## Lettering in the place of a picture's text

From M14.5, `stitchcraft_svg::lettering::pictures` sets a text where a picture's traced letters were, at
their height, or smaller to fit their width, and along their line, with [`set`](#lettering) and [`set_along`](#along-a-path) as they are.
[Text in pictures](image-to-embroidery.md#text-in-pictures) describes it. It asks a host for a font by
name, as a text object does, and the empty name is the default font.

## Text objects in automatic digitizing

M14.7 sews a text object that automatic digitizing meets (`REQ-AUTO-069`, `REQ-AUTO-070`). A text object
is what a drawing keeps of a text someone typed. It has the text's characters and the name of its
typeface, with its size and its place. An SVG file's `<text>` element is one, and so is a VectorCraft document's point type. Until
M14.7 automatic digitizing left both out with a warning. Text that was made into paths before it reached
StitchCraft is shapes, and [text in pictures](image-to-embroidery.md#text-in-pictures) handles those.

**An embroidery font is used in the typeface's place.** The outlines of a text object's letters aren't in
the drawing. They are in the typeface's font file, and StitchCraft doesn't read font files before
[M15.2](../plan/roadmap.md#m15--fonts-ported-automatically), nor does VectorCraft give
a plug-in a text's glyphs. So the text is set by [lettering](#lettering), in the host's default embroidery
font, which is Ink/Stitch Small Font where the fonts are Ink/Stitch's. The word sews cleanly, where the
drawing has it and about as tall. Its letters have the embroidery font's shapes and widths, not the
typeface's: a display face and a script both come out as Small Font's light upright letters. A note
says so for each text object (`SC-I1116`). Roadmap step M15.13 sews a text in its own typeface.

**A bold text sews in the bold font** (M14.8, `REQ-AUTO-082`). A text object has no traced letters to
measure. Its weight comes from what the drawing says of it. It is bold when its first line that shows
has an SVG `font-weight` of `bold`, `bolder` or 700 and above. In a VectorCraft document it is bold when the
run's style name says Bold, Black or Heavy, and not Semi Bold or Demi Bold, or when a variable typeface's
`wght` axis is 700 or more. A bold text sews in the boldest font the host offers that sews every line's capitals
at 0.7 of its font size. That is Barstitch Bold from 17.9 to 46.5 mm of font size, 51 to 131 points, and since M13.151
Glacial Tiny from 4.0 to 12.0 mm, 11 to 34 points. `SC-I1118` says so. The lightest font offered is never the bold
one. A bold text of another size sews in Small Font, and `SC-I1118` gives the font
size from which the next bold font sews. A text that isn't bold sews in Small Font, as before. The typeface's
name doesn't choose one. Arial or Georgia isn't the name of an embroidery font, and matching names would choose by accident.
`objects::font_of` is the one place a text object's font is chosen, and `letter_among` asks the host for it
with the text's characters, so that only their glyphs are read.

`stitchcraft_svg::lettering::objects` does it. Each reader gives what it read as a `TextObject`, which is
lines, and `letter` sets each line with [`set`](#lettering). There is no second layout.

**How tall.** A font size is the height of the box a typeface is drawn in, and no letter is that tall. An
embroidery font's `size` is the height of its letters. How tall a typeface draws its capitals is written
in its font file, which isn't read. In the 7 fonts measured below it is between 0.64 and 0.73 of the font size. So a line is set so
that the embroidery font's letters are 0.7 of its font size tall (`objects::CAPITALS`), to a tenth of a
percent. For those fonts the lettering is within 0.06 of the font size of the capitals it replaces,
which is 1.2 mm for a text 20 mm in size, unless its line is fitted to a shorter place. The scale stays within the heights the font sews at, and
outside them `SC-W1106` gives the height the text is set at. Small Font sews from 3.6 to 15.2 mm, so text
from 5.1 to 21.7 mm in font size, 14.6 to 61.5 points, sews at its height.

**Where.** These hold exactly:

- A line's baseline is the text's, and the lines are turned as the text's baseline is.
- A line starts, is centred or ends at its anchor, as the drawing aligns it.
- Each line of a text of several lines is placed on its own, where the drawing has it.

The note gives the height each text sewed at and why: 0.7 of its font size, or made smaller to fit a
length, which it names as stated or estimated. It also gives the longest line's length as sewn.

**How long.** The embroidery font's letters are as wide as it draws them, and Small Font is a wide font.
On a badge drawn for the step, a title of 8 characters at a font size of 18 mm was 98.7 mm long
at 12.6 mm tall, which is 0.69 of the font size for each character. The badge left the line 73 mm, and
the lettering ran over the badge's border. A design sewn so is wrong, and worse than one without its text.
So a line is fitted to the length its text most likely had in the drawing (`objects::fit`):

1. **That length** is the one the drawing states, where it states one, as an SVG file's `textLength`
   does. A VectorCraft document states none. VectorCraft measures a text object's box and doesn't save it:
   `cached_bounds` is marked `#[serde(skip)]` in `crates/doc/src/text.rs`, read at v0.24.1. Without
   a stated length it is estimated at half the font size for each character of the line, spaces included
   (`objects::WIDTH`).
2. **A line that is no longer than that** is left as it is. It isn't stretched.
3. **A longer line has its gaps narrowed first,** each by up to a tenth of the letters' height, the limit
   by which [lettering closes up to traced letters](image-to-embroidery.md#text-in-pictures).
4. **Then it is set smaller,** with its gaps as narrow for its height, at the scale that makes it as long
   as its place, cut to a tenth of a percent.
5. **It is never set smaller than the font sews.** A line that is still longer at the font's smallest
   height is set at that height, and `SC-W1117` gives its length and its place's.

The anchor and the baseline are the same through all of it, and a centred line is centred on its anchor
still. On the badge, the title now sews 10.0 mm tall and 72.0 mm long, inside the badge.

The estimate is for the proportional typefaces text is commonly set in. It was measured on 7 fonts
installed on the build machine, with their own advances and kerning, as a line's length over its font size
and its count of characters. None of the fonts is in the repository.

| Font | Capitals' height | 4 lines of small letters | A line of capitals |
|---|---|---|---|
| FreeSans, with Helvetica's widths | 0.73 | 0.44 to 0.56 | 0.61 |
| FreeSerif, with Times's widths | 0.66 | 0.41 to 0.52 | 0.61 |
| Carlito, with Calibri's widths | 0.64 | 0.42 to 0.49 | 0.50 |
| Caladea, with Cambria's widths | 0.67 | 0.42 to 0.50 | 0.54 |
| DejaVu Sans | 0.73 | 0.52 to 0.62 | 0.61 |
| DejaVu Serif | 0.73 | 0.53 to 0.63 | 0.68 |
| Inter | 0.73 | 0.49 to 0.59 | 0.62 |

The lines were 4 short lines of 2 or 3 words and a pangram, and
the capitals "HAPPY BIRTHDAY". Half the font size lies in the middle of the small letters' range. It is
short for capitals and for wide faces, where a line comes out up to a quarter shorter than it was drawn,
and smaller with it. A line too short is inside its place, and a line too long is over its neighbours, so
the estimate errs short. The same fonts' capitals are 0.64 to 0.73 of the font size tall.

**The thread** is the text's fill colour when the font sews in one thread, as it is for a text with the
Lettering effect. A font of several threads keeps its own.

**What sews.** The letters keep the settings the font's author gave them. They aren't automatic elements,
so the rules for shapes don't touch them, and they sew at the text's place in the stitching order, cut to
the clips around it.

**What each reader reads.** [The SVG adapter](svg-input.md#text-objects) reads a `<text>` element, and
[the VectorCraft adapter](vectorcraft-integration.md#text-without-the-lettering-effect) reads point type.
Each page says what its reader leaves out.

**All or nothing.** A text object sews every line or none. It sews nothing when the host has no default
font, when the font doesn't read, when a line can't be set, or when its letters would lie beyond the
design's reach. `SC-W1111` then says why, and names the fonts the host has. A text object without a
visible character sews nothing and nothing is said, since a viewer doesn't show it either.

**No setting turns it off.** A design sews without its text when the text is hidden or deleted in the
drawing, as any shape is left out. A setting would be one more row in the Auto effect's dialog for
something the drawing already says.

**A text with the Lettering effect** (M14.4) keeps the font and the settings a person chose for it.
Automatic digitizing doesn't set it again, and `SC-I1116` isn't said of it.

## Fonts built into the plug-ins

A plug-in can't read files. The fonts that a VectorCraft document's texts sew in are built into the
exporters (M14.4, `REQ-FONT-021`, [lettering in VectorCraft](vectorcraft-integration.md#lettering)).

- **The build option.** The plug-in's build script reads `STITCHCRAFT_FONTS_DIR`, which names a folder
  of fonts, the one `cargo xtask fonts` prints or another. For each font that
  `apps/stitchcraft-vc-plugin/built-in-fonts.txt` lists, it includes the font's `font.json`, its glyph
  files and its licence file from where they lie. A preview picture and a README are left out. Without the option no
  font is built in, and everything builds, tests and runs. A case that needs a font built in says it is
  skipped. A font that the list names and the folder lacks stops the build, since a plug-in that silently
  lacked it would leave texts out.
- **Only the exporters contain them.** The modules are built from the same code, and the linker leaves out
  of each what its run doesn't use. Only an exporter's run uses the fonts.
- **Where `stitch` finds them.** In the folder `STITCHCRAFT_FONTS` names, where each folder that has a
  `font.json` is a font. A font is found by the same names there, so `stitch export` writes the file the
  exporter writes. The option `--fonts` and the user's data folder, which
  [ADR-0020](adr/0020-fonts-from-a-repository-of-their-own.md) plans, aren't built yet.
- **Where every build finds them.** `fonts.toml` pins StitchCraft's font repository by a commit and the SHA-256 of its
  archive. `cargo xtask fonts` fetches it, and the jobs that build the modules do so through `.github/actions/fonts`. The
  fonts there are whole copies from Ink/Stitch's repository, so a build no longer needs that one to stay where it is.

**Which fonts.** The browser demo publishes the modules, and a published exporter shares the fonts in it.
So a font is listed only when its licence lets a copy be shared with the licence's text beside it and
asks for nothing more: the SIL Open Font License, and CC0 or the public domain. 12 fonts are listed
(`REQ-FONT-022`):

| Font | Folder | Licence | Its files | What it adds to each exporter, as stored | Compressed with gzip |
|---|---|---|---|---|---|
| Ink/Stitch Small Font, copyright 2017 Lex Neva | `small_font` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `rtl.svg`, `LICENSE` | 829,061 bytes | 78,486 bytes |
| Barstitch Bold, copyright 2017 The Barlow Project Authors | `barstitch_bold` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `LICENSE` | 1,432,433 bytes | 175,882 bytes |
| Glacial Tiny 60 AGS, adapted by Françoise Lapierre Baillet, copyright 2021 Alfredo Marco Pradil | `glacial_tiny` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `rtl.svg`, `LICENSE` | 2,334,978 bytes | 246,622 bytes |
| Barstitch Regular, copyright 2017 The Barlow Project Authors | `barstitch_regular` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `LICENSE` | 1,678,064 bytes | 196,141 bytes |
| Pacificlo, copyright 2021 Claudette Venneugues-Aminot and 2018 The Pacifico Project Authors | `pacificlo` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `LICENSE` | 728,128 bytes | 119,145 bytes |
| Pacificlo Tiny, copyright as Pacificlo | `pacificlo_tiny` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `LICENSE` | 798,070 bytes | 121,073 bytes |
| Allegria 55, copyright 2012 Typesenses | `allegria55` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `LICENSE` | 1,230,671 bytes | 257,980 bytes |
| Auberge Small, copyright 2022 Marie-Françoise Bris and 2012 Brian J. Bonislawsky and Jim Lyles | `auberge_small` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `LICENSE` | 1,510,734 bytes | 224,385 bytes |
| Excalibur KOR, by Corinne Renaud | `excalibur_KOR` | public domain | `font.json`, `ltr.svg`, `LICENSE` | 1,653,381 bytes | 274,790 bytes |
| Roaring Twenties KOR, copyright 2011 Sorkin Type Co | `roaring_twenties_KOR` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `LICENSE` | 1,089,182 bytes | 152,012 bytes |
| Venezia, copyright 2011 The Andada Pro Project Authors | `venezia` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `LICENSE` | 3,732,603 bytes | 507,664 bytes |
| Initials Medium, copyright 2014 gluk | `initials_medium` | SIL Open Font License 1.1 | `font.json`, `ltr.svg`, `LICENSE` | 961,584 bytes | 166,209 bytes |

Small Font is the default font: 5.08 mm tall at 100 percent, sewn from 70 to 300 percent, with glyphs for both
directions. Its lines sew back and forth. Barstitch Bold is the bold font (M14.8): block letters with
strokes half again as wide for their height, 23 mm at 100 percent and sewn from 50 to 130 percent, with
157 glyphs for one direction. A third of its bytes are the kerning pairs of its `font.json`. A text
marker without a font name is set in the one of these 2 and Glacial Tiny that is nearest in weight to the letters
it replaces and fits their place
([the font chosen by the letters' weight](image-to-embroidery.md#the-font-chosen-by-the-letters-weight)).
The glyph files are text, which a web server sends
compressed. With the font, and with the SVG reader and lettering that read it, the demo's PES exporter
grew from 3.5 to 5.4 MB as stored, and from 1.2 to 1.7 MB as sent. Barstitch Bold made it 7,027,008 bytes
as stored, from 5,581,963, and 1,901,059 bytes as sent, from 1,713,566 (CI's web build of 2026-11-16).

**Glacial Tiny is for the smallest words** (M13.151). It sews capital letters from 2.8 to 8.4 mm, where Small Font starts
at 3.8, and its letters are narrower. Its strokes are 0.21 of their height wide, the boldest of the 3. Of the
fonts with Latin letters, only it and Small Font sew capitals under 4 mm. Its `font.json` says it needs thread of 60 weight and
a needle of size 8/60. Measured with the PE800's thread of 40 weight on 4 texts 3 to 7 mm tall, it is 3.5 to
4.9 fills thick at its thickest, where Small Font is 3.2 to 3.9. 2 of the 16 had 4 fills or more over
1 mm². So it sews in ordinary thread by the numbers. A sew-out
that compares both threads is [on the list](../plan/machine-testing.md).

Its `LICENSE` names the SIL Open Font License 1.1, the font it was adapted from and the reserved name "glacial-indifference",
which "Glacial Tiny" doesn't use. It has no copyright line. The licence file of
[a copy of Glacial Indifference](https://github.com/fontalternative/glacial-indifference/blob/main/LICENCE.md) has one, read on
2026-12-29: "Copyright 2021 Alfredo Marco Pradil (https://hanken.co/)". So the table above gives it.

**The other 9** (M17.13) sew only what names them. `lettering::HELD` holds the first 3 alone, so a font added for its looks
never changes what a design made before it sews. The 9 were chosen from the 102 fonts whose licence allows it, for
kinds of lettering Small Font and Barstitch Bold don't have. Each was sewn from VectorCraft and looked at. With the 11 of then, the PES exporter was
22,813,931 bytes as stored and 4,704,778 compressed, from 9,413,977 and 2,668,017 with 2. With Glacial Tiny it is 25,276,179
and 4,973,017. VectorCraft installs a module
of up to 32 MiB, which leaves room for a few more.

Montecarlo was chosen first and then left out. Its glyph file has no guide labelled `baseline`, and its letters sew 30 mm
below where a text is placed. Ink/Stitch puts them there too, by the [reader's rule](#the-reader). One other font of the 102, `inkstitch_masego`, lacks the
guide too.

**What was checked,** on 16 November 2026, for Small Font at `c7e3a05`:

- Its `LICENSE` names the SIL Open Font License 1.1 first, with Lex Neva's copyright, and has the
  licence's whole text. It doesn't name a Reserved Font Name.
- The files are built in as they are, so the copy isn't a modified version.
- The OFL lets the font be bundled and redistributed with any software, when each copy has the copyright
  notice and the licence. The licence file is built into the module beside the glyph files. The demo's
  build also copies it to `fonts/small_font/LICENSE` on the site and lists it in `plugins.json`, and it
  fails for a font without a licence file.
- The test `req_font_021_…` reads every font built in, and fails for one whose licence file names
  another licence first.

The same was checked for Barstitch Bold at `c7e3a05`, on the same day:

- Its `LICENSE` says the font was adapted for Ink/Stitch from Barlow and is under the SIL Open Font
  License 1.1. It has Barlow's copyright line, "Copyright 2017 The Barlow Project Authors
  (https://github.com/jpt/barlow)", and the licence's whole text. It doesn't declare a Reserved Font Name. The
  words stand only in the licence's own text.
- Its 3 files are built in as the corpus has them, so the copy isn't a modified version.

**Only what a text needs is read** (M14.8, `REQ-FONT-023`). An exporter reads its fonts on every run,
within the instructions VectorCraft allows an export. Before this step, a font was read only when a text named it.
Reading it cut every glyph out of its glyph file and read each as a design, which was most of the cost,
and a text uses a few glyphs of a hundred or more. So:

- `font::read_for` reads a font for a text. It keeps the glyphs whose names are made of the text's
  characters, as written and in Unicode's NFC, in upper and in lower case, since a font's `letter_case` may
  turn them. It keeps the font's `default_glyph` too. A ligature is kept when the text has all its
  characters. A glyph named with a form after a dot goes by what stands before the dot. Every other glyph
  is passed over before it is measured, cut out or read, and nothing is said of it.
- A host keeps each font as far as the texts so far need it (`lettering::Kept`). A text whose characters
  the kept font was read for is served by it. Another has the font read again for the characters of both.
  `Fonts::font_for` asks so, and a text object's effect and a text marker both ask with their text.
- A font built in is found by its folder's name without any `font.json` being read. The `name` in a
  `font.json` is looked for only when no folder is so named. Barstitch Bold's `font.json` is 517 KB.
- `stitch` reads its fonts the same way, so it says of a document what an exporter says.

A document's reader gathers the texts of all its Lettering effects before it reads an object
(`document::written`). The first text that names a font then has it read for all that name it, so that a page of
names doesn't have a glyph file read once for each.

The glyph file itself is still read whole as XML, once for each direction, to find the glyphs in it. A glyph cut
out of it keeps the file's definitions, but leaves out an SVG `<font>` among them. Inkscape keeps the typeface there that the
glyphs were drawn from. It never sews, and 71 of 104 glyph files have one. A
font that no text names isn't read at all. [The counts](#what-reading-a-font-costs) are below.

**CC BY and CC BY-SA fonts** are left to the owner. Either licence requires a credit where a person who
gets the module can see it. The credit names the author and the licence, with the licence's address, and
says what was changed. The site would publish it beside the licence file. An export would have to say it
too, as `stitch lettering` is to print it (ADR-0020). CC BY-SA also requires that an adaptation be shared
under the same licence. A module with the font's files unchanged in it is a collection by the licence's own
terms, and a collection is no adaptation, and whether a sewn design is one is for the owner to decide before such a font
joins. Geneva Rounded, for one, is under CC BY-SA 2.5 and would add 716 KB.

### Fonts packed for the plug-ins

From M17.10 the fonts in a module are packed (`stitchcraft_svg::font::packed`, `REQ-FONT-075`). The Letters generator draws a name while a person types it, with a 200th of the instructions that an export has, and
finding 4 letters in the XML of Small Font's glyph file takes more than that.

- The build script reads each glyph file once and writes its glyphs as numbers, each found by its label. A glyph file is packed when every glyph comes back unchanged. Any other is kept
  whole and read as before.
- The kerning is kept as numbers by the first glyph of the pair, and the glyphs' names once beside it. A pair whose glyphs a text doesn't need is passed over by its
  number. Venezia has 103,003 pairs, and looking at their names was most of what a name in it cost.
- The columns of a font are mostly set alike. Settings written alike are read once, and the copies share them.

A test reads each font built in both ways and compares them whole. `stitch` reads its fonts from their folders. The modules got smaller, too: the PES exporter is 18.0 MB, from 25.3.

### What reading a font costs

Measured on 2026-11-16 with callgrind, on the native debug build of `stitch`, in instructions:

| What is read | Small Font | Barstitch Bold |
|---|---|---|
| The whole font, by `stitch lettering MATCH` | 345 M | 1,468 M |
| The font for the text MATCH, by `stitch plan` of a marked patch | not measured | 263 M |

So reading Barstitch Bold for one word costs 18 percent of reading it whole. Of the whole read, 64 M is
its `font.json`, whose kerning table is long: it is read once, when the font is. In the compatibility gate's `lettering` scenario, with both fonts built
in, an export of one word ran 2,013 M of the 10,002 M instructions VectorCraft allows, as it did with Small Font
alone (2.01 G, M14.4), and one of 4 lines of 2 words ran 2,449 M. The second font costs an export nothing until a
text is set in it.

**The Lettering effect** read the whole font until M17.13, though this page said that it asked with its text. The words
`Hi there`, exported by VectorCraft 0.25.2 on 2026-12-29, took this long, with VectorCraft's start in it:

| Font | Before | After |
|---|---|---|
| Small Font | 1.1 s | 0.5 s |
| Barstitch Regular | 4.4 s | 0.9 s |
| Auberge Small | 5.0 s | 0.7 s |
| Venezia | refused after 6.4 s | 2.1 s |

Venezia's export ran past the instructions VectorCraft allows. Most of what it still costs is its `font.json`, 2.5 MB with
103,003 kerning pairs.

## Fonts ported by other programs

| Program | With a TrueType or OpenType font | Reported results |
|---|---|---|
| Wilcom EmbroideryStudio | Converts an installed font as text is typed, or a whole font into an embroidery font. It cuts letters into column objects and sets their stitch angles. It finds where strokes overlap and the order they sew in. Turning strokes follow each stroke, and a complex fill sews at one angle. Options turn stitches parallel to slanted ends (K, X, Y), make serifs broader than 0.8 mm strokes of their own, cap sharp angles (A, V) and overlap strokes at T and O junctions. Converted letters can be edited and the font saved | Comparable to fonts digitized by hand, though "the quality may not be quite as good". Narrower serif fonts convert better than blocked ones |
| BERNINA Embroidery Software | Stitches text in the TrueType and OpenType fonts installed on the computer | "Not all TrueType fonts are suitable" |
| Hatch Embroidery | Generates stitches from an installed font's outlines | Test-stitch each, since not all suit embroidery. Its digitized fonts state ranges, such as 6 to 30 mm for a serif, 12 to 50 mm for a script and 4 to 6 mm for a block font in running stitch |
| Embird Font Engine | Fills letters with satin columns ("auto column") or fills, from about 5 mm to 30 cm tall. It replaces each satin stitch longer than 12 mm | Its maker claims lettering "almost as if it was digitized by a human digitizer" |
| SewWhat-Pro, Stitch Era | Convert text in installed fonts | A reviewer found SewWhat-Pro's results "abysmal". A test of Stitch Era found its TrueType lettering best at 8 to 10 mm, and smaller letters poor |
| Brother PE-Design 11, Embrilliance | Tools to digitize letters by hand. Embrilliance's BX fonts are digitized letters | None |

Trade articles on small lettering ask for capitals at least 6.4 mm tall, mixed case at least 5 mm and all
capitals at least 3.8 mm ([PI World](https://www.piworld.com/embroidery-digitizing-tips-on-creating-designs-with-letters/all)).
Its other minimums are 0.8 mm for a column's width, 0.9 mm across a counter and 0.5 mm between letters.
Another article puts small letters on a centre walk with pull compensation, and satin columns at least as
wide as the needle. It advises against serifs and strokes of varying width under about half an inch
([ASI](https://members.asicentral.com/news/how-to/may-2018/keep-your-small-letters-crisp/)).

**Published methods.** VSM's patent US 6,934,599 (priority 2002, expired 2023) describes porting a font
automatically. A glyph's contours are grouped and cut at sharp corners and at nodes of a thinned skeleton
until each part is simple. Each part sews as a straight or curved satin column or as a running stitch, its
stitches square to the skeleton. The parts are ordered by how they connect. Neighbouring columns are merged,
with jumps between the rest. M13's [centre lines](algorithms/centre-lines.md) and columns are a pipeline of
that kind. Brother's US 5,559,711 (expired 2014) chooses satin or another stitch by a region's roundness, its
area over its perimeter squared. StrokeStyles (Berio and others, 2022) splits glyphs of many scripts into
overlapping strokes, from the medial axis, the outline's convex and concave parts and 7 kinds of junction,
without training data. Balashova and others (2019) fit a model of strokes to existing fonts. A thesis of 1998
at National Taiwan Normal University digitized embroidery from medial axes, a neural network classifying the
junctions.

## Font files

| Crate | Licence | What it gives |
|---|---|---|
| skrifa 0.50 | MIT OR Apache-2.0 | Glyph outlines of TrueType and CFF fonts, unhinted at any size or hinted, at any point of a variable font's axes. VectorCraft's text uses 0.47 |
| read-fonts 0.47 | MIT OR Apache-2.0 | The tables, and the `Font` that skrifa outlines and harfrust shapes |
| harfrust 0.16 | MIT | HarfBuzz's shaping in Rust, with advances, kerning from `kern` and GPOS, ligatures, marks and Arabic forms. VectorCraft's text uses 0.13 |
| write-fonts 0.56 | MIT OR Apache-2.0 | Fonts built in code for tests, as VectorCraft's tests build theirs |
| ttf-parser 0.25 and rustybuzz 0.20 | MIT OR Apache-2.0, and MIT | The older pair, which RustSec lists as unmaintained |
| fontdb 0.24 or fontique 0.12 | MIT, and Apache-2.0 OR MIT | Installed fonts found by family name, for the command line |

M15.1 measured both pairs, and [ADR-0021](adr/0021-fonts-read-by-skrifa-and-harfrust.md) chose skrifa and
harfrust, with the instructions, sizes and failures that decided it. Their licences are on the allow-list of
`deny.toml`, and skrifa, read-fonts and harfrust forbid `unsafe` code. A font file is never committed to
StitchCraft. Tests build their fonts in code with write-fonts. The cases of real fonts read the corpus's font
files, which `cargo xtask corpus --font-files` fetches file by file and checks. They are the Google fonts that
Ink/Stitch's fonts were digitized from and craft-fonts' Latin fonts. Without them those cases skip.

- **Hinting** moves an outline's points onto a screen's pixels at small sizes, which means nothing to a
  needle. A port reads outlines unhinted, in font units, and scales them with StitchCraft's own arithmetic
  ([determinism](determinism.md)).
- **Composite glyphs**, such as most accented letters, are placed from their components. A port can
  digitize a base letter once for every glyph made from it.
- **Overlapping contours** are common in composites and in variable fonts, where each stroke is often a
  contour of its own. A viewer fills a glyph by the nonzero rule, and so does the region code of M5.1. Text
  typed in an installed font fails in Ink/Stitch as a fill whose border crosses itself
  ([how people use Ink/Stitch](../plan/inkstitch-usage.md)).
- **Variable fonts** are set at a named instance or at axis values. A weight axis can thicken a font's
  strokes at small heights, and an optical size axis gives the font's design for small text.

**Stroke widths.** In Source Sans 3 Regular, a stem is 83 units at a cap height of 660 (12.6 %). At capitals
8.0 mm tall its stems are 1 mm wide, the narrowest satin column of automatic digitizing. At 4.0 mm they are
0.5 mm wide, where a run is tripled. Inter Regular's stems are 1 mm wide at 7.8 mm, and Source Sans 3 Bold's
at 4.5 mm. Source Serif 4 Regular's stems are 1 mm wide at 7.1 mm and its hairlines at 14.9 mm. Between
those heights its letters mix satin columns and runs. A stem is 7 mm wide, where automatic digitizing fills,
at capitals 56 mm tall in Source Sans 3 Regular and 31 mm tall in its Bold.

**Dots.** At capitals 6 mm tall, Source Sans 3 Regular's i-dot covers 0.79 mm², its full stop 0.99 mm² and
each dot of an ä 0.65 mm². Inter Regular's i-dot covers 0.76 mm². M13 takes a part under 1 mm² for a speck,
and merges it into a neighbour or leaves it out.

## Glyph outlines

`stitchcraft-outlines` (M15.2) reads a font file and sets a line of text in it. It is the one crate that
depends on skrifa and harfrust, at layer 1 beside `stitchcraft-plan`, and it depends on `stitchcraft-core`
alone. The crates that digitize glyphs then get placed glyphs and closed contours, and never a font file.
A plug-in that doesn't set type doesn't link the font crates. The crate builds for
`wasm32-unknown-unknown`.

- **Opening a font.** `Font::open` takes the file's bytes, the index of a font in a collection, and an
  instance. It may be `Instance::Regular`, the default, an instance that `fvar` lists, by its name, or values
  of axes by their tags. `Instance::Regular` takes the instance whose name is Regular when the font lists
  one, and the default otherwise
  (`REQ-FONT-028`). A name, a tag or a value the font doesn't have is refused with `SC-E1122`, which lists
  what the font has. A file that can't be used is refused with `SC-E1121`, which says why
  (`REQ-FONT-027`).
- **Shaping.** `Font::line` shapes the text with harfrust and the font's default features. Each glyph is
  placed at the pen's position plus its offset in font units, with its advance and the byte where its
  characters begin (`REQ-FONT-029`). harfrust gives each glyph of a kerned pair half the kerning, and moves
  the second back by its half, as HarfBuzz does. A mark's cluster is merged into its base's, and a base
  with its mark becomes the font's composed character when the font has one.
- **Missing characters.** A character the font lacks is shaped as glyph 0, which is left out with its
  advance kept, and `SC-W1107` names it (`REQ-FONT-030`). harfrust puts a mark in its base's cluster, so the
  warning names those of its characters that the font's character map lacks, a missing accent rather than
  the letter under it. A cluster whose characters the map has each, but which the font's tables still make
  glyph 0, is named by its place in the text.
- **Outlines.** Each glyph is drawn once a line, unhinted, in font units with y up. A composite's
  components are placed, and the curves stay as the font draws them, quadratic in a TrueType font and
  cubic in a CFF font (`REQ-FONT-031`). The engine's paths take both kinds of curve and flatten them at
  the size they sew, so flattening here would fix a tolerance before the text has a height.
- **Directions.** harfrust takes the line's direction and script from its first letters. Lettering
  doesn't reorder a line by the Unicode bidirectional algorithm yet, so a line with letters of both
  directions is shaped in the first one's, and `SC-W1124` says so (`REQ-FONT-036`).
- **Measures.** A font gives its units per em, and its capitals' height and x-height from its `OS/2`
  table at its instance, when the table states them (`REQ-FONT-034`). It also measures its capitals'
  height on its outlines (`REQ-FONT-056`). M15.3 sets text by the capitals' height.

**A damaged font.** skrifa opens a font by its table directory and reads a table when it is used. So a
font cut short or changed at random usually opens, and the damage shows when a line is shaped or a glyph
drawn. The crate promises this on top of what skrifa and harfrust do (`REQ-FONT-032`):

| Damage | Result |
|---|---|
| Not a font or a collection, a table directory that can't be read, a face past a collection's last, a file over 64 MiB, units per em outside 16 to 16,384, no glyphs | the font is refused, `SC-E1121` |
| Tables that leave harfrust out of room while it shapes the line | the line is refused, `SC-E1121` |
| A glyph with no outline: a composite made of itself, nested 200 deep or of 16,000 components, or `loca` past the end of `glyf` | the glyph is left out with its advance kept, `SC-W1123` |
| A glyph whose data is cut short, or with more than 10,000 outline commands | the same, `SC-W1123`, with why |
| A damaged `cmap` | its characters are missing, `SC-W1107` |
| A damaged `kern`, `GSUB` or `GPOS`, or `hhea` without metrics | harfrust skips what it can't read, and the line is set without it |

The fonts with one thing wrong in each are built in code, and `REQ-FONT-032` pins what each gives. The fuzz
target `read_font` runs on them and on random damage ([conformance](conformance.md#fuzzing)). On
2026-11-30 its body ran on 20,000 damaged fonts with a fresh seed, with no panic.

**Budget and caps.** Opening a font charges a unit for each instance of `fvar` and each axis it looks at,
and for each character of their names. Setting a line charges a unit for each character, each glyph and
each outline command of each glyph it draws (`REQ-FONT-033`). Text has at most 1,000 characters a line (`SC-E1125`) and a
glyph at most 10,000 outline commands. The same line gives the same glyphs and points on every computer,
and a digest of 3 lines in the fonts built in code is pinned (`REQ-FONT-035`).

**Size and instructions in wasm.** Measured on 2026-11-30 with the crate itself, in a module built for
`wasm32-unknown-unknown` with this repository's release profile by Rust 1.97, and counted by wasmi 2.0.4 with
the fuel costs of VectorCraft's host, as ADR-0021 counted its stand-in. With the crate a module grows by
1,165,878 bytes, 66,837 more than with the stand-in, and the plug-ins, which don't depend on it until M15.12
sets type in them, keep their size. Opening a font at its Regular takes 57,000 to 138,000 instructions, more
in a variable font, whose named instances are looked through for Regular. Opening the font and setting the
line `Lakeside AVA Camp, 0123456789.` in it takes:

| Font | At Regular | At `wght` 700 |
|---|---|---|
| Roboto | 2.62 M | 3.02 M |
| Liberation Sans | 1.69 M | no such axis |
| Lato | 6.50 M | no such axis |
| Source Serif 4 | 2.44 M | no such axis |
| Montserrat | 3.36 M | 3.49 M |
| The word font built in code, `LEVEL VALLEY` | 0.54 M | no such axis |

The line takes 3 to 13 % of the 50 million instructions VectorCraft gives a live effect, as the stand-in did.

**Fonts built in code.** `stitchcraft_testkit::fonts` writes the cases' fonts byte by byte: the word font
of M15.1's picture with a `kern` table, a ligature of L and E in `GSUB`, an accent that `GPOS` places on V,
a composite Á and an O of quadratic curves. It also builds the same font with a weight axis and 3 named
instances, a font with `CFF` outlines, a collection of 2 fonts, and the damaged fonts above. ADR-0021
planned write-fonts for them. The builder is about 600 lines of the specification's layouts instead, which
doesn't add a crate to the build, and it makes a damaged table a change of 2 bytes.

The picture is the line set by the crate in the word font, each glyph's outline drawn as it comes. It
shows the ligature LE, the kerned pairs VA, AV and LY, the accent placed on V in red, the composite Á and
the O's curves. The lines are the baseline and the capitals' height.

<!-- shot: outlined-word -->
![The line LEVEL VÁLLEY ÁO in blue capitals 12 mm tall drawn from a font's outlines, between a grey baseline and a pale line at the capitals' height. L and E of LEVEL are one glyph, the ligature. A red accent stands over the first V, placed on it. The pairs VA, AV and LY stand closer than their glyphs' widths. Á is A with the accent, and O is a smooth ring with a round hole.](../images/generated/outlined-word.png)
<!-- /shot -->

**The corpus.** `cargo xtask corpus --font-files` reads each font file in place once it has fetched them
(`REQ-FONT-037`). It opens each face at its Regular and at every instance that `fvar` lists, sets a line of capitals,
small letters, digits and punctuation, and outlines its glyphs. On 2026-11-30 it read the 97 files of
both pins, 97 faces at 268 instances, and placed 15,804 glyphs with nothing said and nothing refused, in 5 s
natively.

## Glyphs digitized

M15.3 sews text set in a font file: `stitch lettering TEXT --font Font.ttf --height MM`. Each glyph is an
automatic element that M13's rules digitize at the height it sews, with 2 changes for letters. Every
contour sews, and a part the column rule refuses for its turns is cut at its corners into columns
(`REQ-FONT-038` to `REQ-FONT-042`).

**The crates.** The layout of a line, its spacing, alignment and trims are lettering's, in
`stitchcraft_svg::lettering`, as the [architecture](architecture.md#where-does-my-code-go) puts them. A new
module there, `lettering::glyphs`, sets text in a font file. It shapes each line with
`stitchcraft-outlines`, places the glyphs with M14.2's functions, which take a glyph's advance and box
whatever font it comes from, and makes one automatic element for each glyph with an outline. The module
and its dependency on `stitchcraft-outlines` are behind the crate feature `font-files`, which `stitch`
turns on and the plug-ins leave off, so that they link no font crate. Their modules are built one at a time,
`cargo build -p stitchcraft-vc-plugin` alone in `web/build.py` and in the compatibility gate, so no build
of a module turns the feature on with `stitch`. Builds of the workspace's tests and of `xtask` do turn it
on for the plug-in's native library, which isn't published. The command reads the file, since a library
built for wasm can't open a file. The rules for glyphs are digitizing's, in `stitchcraft_engine::auto`. A
glyph element is marked `Lettered::Glyph`, beside `Set` and `Digitized`, and the rules read the mark. The
glyph's frame is part of the mark: it is where the glyph is digitized ([below](#a-glyph-sews-the-same-wherever-it-stands)).

**The command.** `--font PATH` takes a font file where it took an embroidery font's folder, and the folder
still works as it did. A name that is neither is a font of the craft-fonts checkout `CRAFT_FONTS_DIR`
names, found by family and style in its manifests and checked against their SHA-256, as
[ADR-0021](adr/0021-fonts-read-by-skrifa-and-harfrust.md#4-craft-fonts-for-users) says. A file whose sum
differs isn't read, with `SC-E1120`. A font file's own settings are declared in `lettering::glyphs`
(`FACE`, `INSTANCE`, `AXES`), in the style of `lettering::SETTINGS`, and the help is written from them.

| Option | Takes | Default |
|---|---|---|
| `--height` | the capitals' height in millimetres, as the font states it or as its capitals measure | none, and a font file needs it |
| `--face` | which font of a collection, from 0 | 0 |
| `--instance` | `regular`, `default`, or a named instance such as `Bold` | `regular` |
| `--axes` | values of axes by their tags, such as `wght=650,wdth=90` | none |

**The capitals' height** (M15.17, `REQ-FONT-056`, `REQ-FONT-057`). A font states its capitals' height
in its `OS/2` table, and a font can state it wrong. A script font of a test states 312 units of 1,000
where its H stands 660 to 694 units tall, so text asked 8 mm tall sewed 23.6 mm tall, and at 16 mm it
didn't fit the hoop. So lettering also measures the height on the outlines. H, I, E and X have flat tops,
which end at the capitals' height, where a round or pointed capital overshoots it. Lettering takes the
highest point of each of those 4 the font has, with its control points, and a font with none of them has
no measure. The stated height is kept when it lies between 5 % under the lowest of those tops and 5 %
over the highest. Otherwise the text is set by their median, and `SC-W1132` gives both heights and how
tall the capitals would have sewn by the stated one. A font that states no height is set by the median,
with `SC-W1132`, and a font with neither is refused with `SC-E1126`. `stitch font sample` sets its rows
and kerns its pairs by the same height, and says `SC-W1132` for each height of its rows rather than for
each glyph.

The bound starts from the range of the tops, not from their median, because a font's own unevenness is
the measure's uncertainty. A font that draws its H, I, E and X at different heights has no one capitals'
height to check a stated one against, and any of them is a fair answer. A bound set around the median
would set such a font aside for being uneven, and a wider bound picked to keep the corpus's uneven fonts
would only fit this corpus. The 5 % beyond the range is room for a font drawn a little short or tall. On
2026-12-07, 96 of the 97 files of both pins stated a height from 0.7 % under their lowest top to 2.7 %
over their highest, and sew as they did. Only a hand-lettered font changes. It states 700 units where its
tops run from 502 to 638, 9.7 % over the highest. Its text is set by their median, 557.5, and now sews 25.6 %
taller, as tall as asked.

`--letter-spacing`, `--word-spacing`, `--line-height`, `--align` and `--trim` mean what
they mean for an embroidery font, and a line's step is the font's line spacing times `--line-height`.
`--scale`, `--color-sort`, `--back-and-forth`, `--widen-percent` and `--path` belong to embroidery
fonts, and a usage error names them. Text in a font file along a path is a row of its own (M15.14). What a
glyph says several times, as the narrow tails of a thick-and-thin letter can, the command says once with
its count.

**Glyphs as automatic elements.** A glyph's contours make one fill under the nonzero rule, with the
curves the font draws, which the engine flattens at the size they sew. A variable font's overlapping
contours fill as one area. Holes stay, as the counter of an O does. The rules digitize it with their
settings at their defaults, and M13's rules and defaults don't change for letters in this step, but for
specks and the background:

- **Specks.** A part under 1 mm² is a speck, merged into a neighbour or left out. An i-dot is 0.79 mm² at
  capitals 6 mm tall. A glyph's part is never a speck, and a part that sews nothing is named by `SC-W0401`.
- **The background.** M13 leaves out the lowest shape when it covers the whole design. A design of one
  glyph is such a shape.

The glyphs sew in reading order, each line from its first glyph, and not in an order of their own
(`SC-I0907`): their elements keep their order as elements with settings do.

**Refused columns today.** A part no wider than the widest satin column sews as satin
columns along its centre lines unless a rule of the table fills it ([which stitch a shape
gets](image-to-embroidery.md#which-stitch-a-shape-gets)). The rule `refused` fills it for what its column
would sew, with `SC-I0902` (`REQ-AUTO-035`). One column along a part without a hole is refused when it
would sew more than 2 mm of one rail to 1 mm of the other, as round a tight bend or into a corner
(`MOST_CROWDING`). Too long a stitch between its rails refuses a column as well, as one across a corner does. Rails that
can't be drawn round a turn too tight for the part's width leave it filled. A column whose end lies more than 20° from square to it ends at a point (`REQ-AUTO-016`):
a stroke cut on the slant crowds at its end as well.

**Cut at corners.** A part of a glyph that the column rule refuses, without a hole, is cut at its corners:

- A **corner** is a point of the part's outline at which it turns inward by 45° or more, measured
  between its directions over the part's width before and after the point. The width is the part's area
  over half its perimeter, a stroke's width for a stroke of even width. Of 2 corners closer than that width,
  the sharper counts.
- The **cut** runs straight from the corner to the nearest point of the outline that lies more than 1.5
  widths from it along the outline, inside the part, when it is no longer than 1.5 widths. A corner without
  such a point isn't cut. The outline is looked at in steps of a tenth of the width, and a cut that would
  end less than a step from one of the outline's own points ends at that point. With an edge that short
  beside a cut, the engine can't find the piece's columns.
- Each **piece** ends along its cuts, as a part cut from a broad part does (`REQ-AUTO-019`). It is a column
  if the column rule takes it: no crowding and no stitch longer than the widest satin column. The rules
  that fill a part for its shape, compact, uneven and arms, don't judge a piece, which is a stretch of a
  stroke.
- A piece that still crowds sews as a satin column all the same, and the cap at the end of planning takes
  thread where it sews thick ([the cap and lettering](image-to-embroidery.md#the-cap-and-lettering)). From
  M15.29, a glyph sewn by the lettering rules isn't cut where a piece would still crowd: the part sews as one
  satin column all the same ([a part kept whole](#a-part-kept-whole)). A
  piece whose column can't be drawn, or would sew a stitch longer than the widest satin column, runs along
  its centre line as a triple run. The rule fills no piece. `SC-W1128` names the glyph, the stitch the piece sews as
  and the reason, and `SC-I1127` names each part cut, with its pieces.
- A refused part with a hole, or without a corner to cut at, sews as M13 sews it, filled with `SC-I0902`.
- When the engine can't find the columns or the centre line of a piece, it would fill that piece with
  `SC-E0009`, an error that refuses the whole text. The part is then left uncut and sews as M13 sews it,
  filled with `SC-I0902`, and `SC-W1129` names it. The work spent on the pieces counts against the budget. Such a
  piece is a fault of the engine's column and centre-line code (roadmap finding 16).
  The budget bounds the rule's work. A part 0.1 mm wide, such as a thick-and-thin letter's tails leave,
  takes it under 100,000 units.

`auto::corners` measures the turn with `stitchcraft_core::math`. The cut then lies in the same place on
every computer. The picture is the letters font built in code at capitals 25 mm tall: its s bends round bowls
tighter than its stroke is wide. Before M15.29 it was cut into pieces whose stitches still fanned round the
bends; a piece would still crowd, so it now sews as one satin column ([a part kept whole](#a-part-kept-whole)).
The v, 7, i and H sew as satin columns without a cut.

<!-- shot: glyphs-cut -->
![The letters s, v, 7, i and H of a font built in code, capitals 25 mm tall, sewn by stitch lettering with a font file, each stitch a dark blue line on cream and each jump a thin grey line. The s sews as one satin column whose stitches fan round its 2 tight bends, kept whole since a cut would leave a piece that crowds as much. The v sews as 2 satin columns meeting at its foot, and the 7, the i and the H as a column for each of their strokes. Grey jump threads lead from each letter to the next, left to right.](../images/generated/glyphs-cut.png)
<!-- /shot -->

The numbers come from the corpus, measured on 2026-11-30 by a probe outside the repository with 2
measures of the turn and 7 bounds from 30° to 120°. Over the width before and after, a bound of 45°
turned 32 % of the 1,693 refused parts into columns. 30° turned 35 %, cutting gentle bends too, and 60°
turned 25 %. The measure over half the width turned at most 31 %. 11 % of refused parts have a hole and
aren't cut. The pieces left after the cuts are refused at the stroke's own end on the slant in 68 % of
cases, along the stroke in 15 % and for rails that can't be drawn in 15 %. A refused part is a stroke's end
cut on the slant more often than a corner: the C, c, S, s, J and j of geometric fonts, commas and brackets.
That is [ends and serifs](#ends-and-serifs) (M15.6).

The probe also sewed the refused parts as satin columns, whole and cut by the rule. Cut, their thickest
spot was 2.91 fills at the median and 3.99 at most: the cap pass keeps them under the limit of 4, and it
ran on 266 of 1,797. 111 of them kept a piece that a column can't sew, which the triple run takes. A probe's
measure of Sancreek's capitals at 25 mm didn't end: its own loop along a sliver's centre line stepped by a
tenth of a width near 0, as a debugger showed. The engine planned the same U in 0.45 s.

#### A part kept whole

M15.29 doesn't cut a glyph's part where the cut would leave a piece that still crowds (`REQ-FONT-041`). A
serif s bends tighter than its stroke is wide all along its spine. The cut finds corners only at its ends and
serifs, so it cuts off small pieces and leaves the spine, which crowds as much as before. At 5 to 8 mm those
small pieces' columns fanned across the spine. Kept whole, the part sews as one satin column all the same,
and `SC-W1128` says so. The rule is for a glyph sewn by the lettering rules alone. A glyph that a text sews as any
shape is sewn (`REQ-FONT-062`, `REQ-FONT-064`) is cut as before.

A glyph whose crowded thread lies all in parts kept whole, and whose picture digitizing sews no satin
column, no longer counts toward the text's heavy share (`REQ-FONT-064`). A thin serif s at 6 and 7 mm runs
when digitized as a picture's shape, so there was no column to set its crowding beside. On `main` such a
text flipped to a picture's digitizing at 6 and 7 mm and back to satin at 8 mm.

Measured on 2026-12-14 over the 97 font files of the corpus, at capitals 6, 12 and 25 mm, with the text
`Sages` over `eggs 2`, `main` beside M15.29. Of 286 texts, 108 sew other stitches. Their thickest spot is
lower on 55, the same on 28 and higher on 25. 4 texts come under 3.25 fills and 3 go over it, all bold at
12 mm with a capital S kept whole 2.1 to 2.3 mm wide. They have fewer jump threads on 49, as many on 54 and
more on 5. The held-out set of 60 pictures sews as before. The letters font built in code at 8 mm, as `main`
sewed it before M15.29, its s cut into pieces. M15.29 sews it as the picture of
[thin strokes and small letters](#thin-strokes-and-small-letters) shows, its s one column. At 8 mm this s
reads no better either way: its stitches fan and cross on both.

<!-- shot: small-letters-main -->
| the stitches | as they sew |
|:-:|:-:|
| ![The letters s, v, 7, i and H, capitals 8 mm tall, as main sewed them before M15.29, by the rules of small lettering. The stitches are on the left and the letters as they sew on the right. The s is cut at its corners into short satin pieces, each a small fan of stitches round its bend. The v, the 7, the i and the H are satin columns., the stitches](../images/generated/small-letters-main-1.png) | ![The letters s, v, 7, i and H, capitals 8 mm tall, as main sewed them before M15.29, by the rules of small lettering. The stitches are on the left and the letters as they sew on the right. The s is cut at its corners into short satin pieces, each a small fan of stitches round its bend. The v, the 7, the i and the H are satin columns., as they sew](../images/generated/small-letters-main-2.png) |
<!-- /shot -->

**Not in this step**, each its own row: dots and marks as one column (M15.5), flat ends (M15.6), serifs (M15.21), parts with a hole (M15.22),
thin strokes, counters and one stitch type per word (M15.7), routing inside a glyph (M15.8), joined scripts
and overlapping contours (M15.9), the range of heights (M15.10), ported font folders (M15.11), VectorCraft
(M15.12) and text objects (M15.13).

### The corpus digitized

`cargo xtask corpus --font-files --glyphs` sets capitals, small letters, digits and punctuation in each of
the 97 files of both pins, at their Regular, at capitals 6, 12 and 25 mm tall (`REQ-FONT-042`). The 3
heights are small lettering, inside the heights of Ink/Stitch's small fonts, 4.2 to 9.4 mm, middle, inside
the hand-made Кирилиця's 7.5 to 27.5 mm, and large, past 20 mm, the median of the least heights of
Ink/Stitch's fonts. At 6 mm a regular stem is under 1 mm and runs, at 12 mm it is a satin column, and at 25
mm a bold stem nears the widest satin column. Each line is set by `lettering::glyphs`, as the command sets
it, and each glyph is planned alone for the reference machine. The jumps counted then lie inside a glyph.
Each glyph is also digitized as an ordinary automatic area with specks and the background off, M13's rules
alone, for the refused parts before the corner rule. The `font-files` workflow runs it every night after
the fetch. Measured on 2026-11-30 at main `4674ec3b` with this step, pins craft-fonts `16bbfc3d` and
Google Fonts `50268007`, natively at opt-level 2, it took 3 minutes:

| Capitals | Glyphs | With a part filled | Satin columns, under 1 mm | Jumps inside glyphs | Thickest, median and most | Cut at corners | Left uncut (`SC-W1129`) | `SC-E0009` | Lines written nothing |
|---|---|---|---|---|---|---|---|---|---|
| 6 mm | 7,258 | 1,395 (19 %) | 2,412, 7 | 2,995 in 2,134 glyphs | 1.58, 3.99 | 253 | 10 | 0 | 22 of 388 |
| 12 mm | 7,258 | 2,670 (37 %) | 10,354, 11 | 10,227 in 4,499 glyphs | 2.87, 4.00 | 534 | 14 | 0 | 2 of 388 |
| 25 mm | 7,258 | 3,218 (44 %) | 11,579, 0 | 15,508 in 4,528 glyphs | 3.00, 4.00 | 499 | 18 | 0 | 0 of 388 |

The refused parts by cause, before the corner rule (M13's rules alone), and after it: the parts still filled,
and the pieces that sew as satin or a run because they still aren't clean columns. A part with a hole is
counted under the hole whatever refused it.

| Capitals | Refused by M13 alone: end, bend, corner, rails, hole | Still filled: end, bend, rails, hole | Pieces not clean columns: end, bend, rails |
|---|---|---|---|
| 6 mm | 82, 147, 14, 65, 43 (351) | 24, 14, 16, 43 (97) | 206, 23, 6 (235) |
| 12 mm | 236, 311, 25, 140, 76 (788) | 90, 43, 22, 76 (231) | 611, 42, 34 (687) |
| 25 mm | 365, 268, 29, 144, 111 (917) | 228, 48, 31, 111 (418) | 567, 13, 61 (641) |

The corner rule leaves 28 to 46 % of the refused parts filled, counting those it leaves uncut. Most of its
pieces are refused at a stroke's own end cut on the slant, which M15.6 takes on. A glyph that says an
error writes nothing for its line. Before M13.75 fixed the centre lines of narrow tails, measured at main
`99aaa396`, `SC-E0009` left 102, 177 and 201 of the 388 lines unwritten (637, 3,174 and 8,441 times). Now
no glyph says it, and 75 of the 97 files set every line at every height. The lines written nothing are
lines of punctuation too small to sew (`SC-E0010`), 22 at 6 mm and 2 at 12 mm. The parts left uncut are
those with a piece whose columns or centre line the engine can't find, an engine fault of its own (roadmap
finding 16). A cut's end less than a step from one of the outline's points ends there, which halved them.
The thickest spot stays at 4 fills at most. A part under 1 mm
wide runs, so few columns are shorter than 1 mm: a serif sews in its glyph's fill or as a run. `SC-W0401`
names the pieces that sew nothing: 4,107, 9,911 and 15,438, most of them thick-and-thin letters' tails
and, at 6 mm, dots (M15.5).

## A glyph sews the same wherever it stands

M15.15 makes a glyph of a font file sew the same stitches wherever it stands in a text, alone, twice in a
line or turned along a path (`REQ-FONT-047` to `REQ-FONT-049`). M15.3 digitized each glyph where lettering
placed it, as an area of a picture is digitized, and M15.8 found that the same letter then sewed otherwise
at each place. Measured on Liberation Serif's a at capitals 25 mm tall, alone, in aa and in Ca:

- **Rounding.** Lettering places a glyph's outline in the text's millimetres, and digitizing works in the
  design's. The same a was flattened and cut into 61, 63 or 62 parts, and its fill had other segments.
- **Rows.** A fill's rows lie on a grid that hangs on the design's origin, so they fell elsewhere on the
  letter at each place.
- **Neighbours.** A text went through the passes that weigh a design's shapes together. The base layer, an
  underlay under a picture's shapes, takes the underlay from every automatic area once any piece of it is
  made. In Ca the C is wide enough for a piece, and the a lost its fill's underlay.

So a decision made for a glyph alone, as a sample sheet measures it, didn't hold in a text, and the work of
planning a text grew with its length.

**The frame.** Lettering gives each glyph a frame, `Frame` in `stitchcraft_engine::design`, carried by its
mark, `Lettered::Glyph(Frame)`. The frame's origin is the pen point lettering places the glyph from, on its
baseline, and its x runs along the baseline with y down, as the design's. A frame turned as a glyph along a
path turns its x with it (M15.14). The frame also stores the glyph's outline in its own coordinates, the
numbers lettering made from the font before placing the glyph. Every instance of a glyph shares that
outline, and lettering places the outline in the design from it.

**Why the frame stores the outline.** A placed outline taken back into the frame comes back with its last
bits changed by where the glyph stands, and digitizing breaks a symmetric outline's ties on such a change
([finding 18 of M13](../plan/roadmap.md)). Rounding the outline in the frame to a grid would hide the
change in most places, but it changes the glyph itself. Measured on 2026-12-06 on the Basic Latin of 13
font files at capitals 6 and 25 mm, each glyph alone, a rounding to 2^-20 mm changed the stitches of 640 of
the 2,444 glyphs and heights. The outline the frame stores is exact: each of the 2,444 sews alone as it did
before M15.15.

**Digitized once, alone.** Planning digitizes each glyph from the outline its frame stores, as it is.
Glyphs with equal outlines and equal settings, their thread included, are one glyph, but for a trim or a stop after them,
which goes on the last element each makes. Each distinct glyph is digitized once, alone, by the rules for
glyphs, as a sample sheet digitizes it, and every glyph like it takes the elements it made, moved into its
place and named after it (`auto::glyphs`). A text of N glyphs, D of them distinct, digitizes D. The glyphs
are kept for one planning of the design.

**Generated in the frame.** Planning generates each element of a glyph in the glyph's frame and moves its
stitches into the design. A fill's rows then hang on the glyph. A glyph starts and ends where it does
alone, whatever sews before and after it, as its elements see only the glyph's own: the first has no needle
before it, and the last no next element to end toward. The stitches of the same glyph are then the same, moved rigidly, to
within the rounding of the move. The cases compare their counts and kinds, and each needle point to 0.1 mm,
a machine file's grid. They also compare the outline each instance digitizes, bit for bit.

**What leaves the glyphs.** A glyph goes through the passes a design of that one glyph goes through. Its
parts are each other's neighbours, and its own parts decide its base layer and the cap. Other glyphs and
elements of the design change neither its elements nor its underlay. Between glyphs there stays the order they were set
in, M14.2's trims, the moves and locks of assembly, and the cap's check of the whole plan, which only acts
where glyphs overlap. The design's other elements are digitized as before, and its glyphs sew after them. An embroidery font's glyphs (M14) are
elements with settings, placed by lettering, and don't change.

**Overlapping glyphs.** Where the glyphs of a joined script overlap, each is now digitized alone, and the
overlap sews both glyphs' thread. It sews thinner than when the text went through the passes: on the
41-character line at capitals 25 mm, Pacifico's spots at the cap's level go from 179 to 150 and Kaushan
Script's from 22 to 18, with none at the warning's limit either way. M15.9 decides how such glyphs join.

**The base layer's own fault.** The base layer takes the underlay from areas no piece of it lies under, in
pictures too: a small square apart from a large one loses its underlay. Inside a glyph it does the same, as
the glyph's base layer is its own. `REQ-AUTO-217` is planned, with its failing case, for a step of its own,
M13.76, since the fix changes what pictures sew.

## Routing inside a glyph

Digitized one part at a time, a glyph sews its columns and lines in the order the rules made them, and the
needle jumps from the end of one to the start of the next. Each jump is a thread cut by hand after sewing.
M15.8 joins them by runs inside the glyph wherever it can (`REQ-FONT-050` to
`REQ-FONT-055`). The setting `auto_glyph_route` turns it on, the default.

**What is routed.** A glyph is routed once, alone in its frame, from the elements digitizing made of it, so
it still sews the same wherever it stands. In each connected part of its outline, the pieces that meet end
to end are groups, and the shortest set of runs inside the part joins the groups. The engine's one routing
function (ADR-0017) then routes each part without trims, Auto-Route Satin Columns where the part has a column
and Auto-Route Running Stitch where it has none. A piece the route passes twice sews first under what sews
after it, then on top. The parts sew from the glyph's lower left to its lower right, in the order whose jumps are the
shortest.

<!-- shot: glyphs-routed -->
![2 letters H of a font built in code sewn twice in dark blue on cream. Their capitals are 6 mm tall, and their strokes are narrow satin columns. Above, as digitized, a thin grey jump thread crosses the foot of each H from stem to stem, and one goes from the top of the first H to the bar of the second. Below, routed inside each glyph, the needle goes back along the stems. No jump thread shows inside an H, and a run joins the 2 Hs along their feet.](../images/generated/glyphs-routed.png)
<!-- /shot -->

**The guard.** A run lays thread on the stitches around it. Measured on 13 unlike fonts at capitals 25 mm,
the runs alone raised the spots at the cap's level from 5,839 to 9,144. So each piece the route adds, a run
joining 2 groups or a stretch it runs under, is measured in the plan of the glyph alone, in the order it sews.
It is refused when it brings a spot up to `auto_thick_cap_fills` where the digitized glyph's stays below,
or raises a spot that is already there. A piece refused is left out, and the needle jumps across it.

**Why 25 grids.** The same stitches read differently on grids laid elsewhere, and a line of text lays its grid
where the glyph's own does not lie ([finding 13](../plan/roadmap.md#m13--image-to-embroidery)). So the routed
glyph and its digitized stitches are read on the same 25 grids, laid from the glyph's pen point every 0.1 mm
across and up a spot's spacing of 0.5 mm. A grid a line lays anywhere then lies within 0.05 mm of one of them.

**The overhang.** A script letter reaches into its neighbours, left of its pen point or right of its advance,
where the letter before it or after it sews too. In a line of Pacifico 25 mm tall, 38 of the 47 spots a route
raised to the cap lay where 2 glyphs overlap. So a piece is also refused when a stitch of it comes within
1 mm of the outline there, and a route that sews more stitch length within that 1 mm than the digitized glyph
is not kept. The pen point and the advance are the glyph's own, before kerning.

**What is kept.** A glyph whose plan alone has no jump inside it keeps its stitches exactly. A routed glyph
keeps its route only when it jumps fewer times than as digitized and sews no more near the overhang. On each of
the 25 grids it must also have no more spots at the cap's level, and no higher thickest spot at or above it.
Else it sews as digitized. A glyph is planned at most 3 times. With M15.19's even zigzag on the open columns of Poppins at capitals 8 mm, the figure 4 lost its route by the rule of the 25 grids, and the needle jumped twice more inside it. That is read from the pieces its plan sews, and the decision itself was not traced.

**What stays a jump.** A part apart from its letter, such as an accent or a dot, is reached by a jump across
bare fabric, locked at both ends as every jump is. A piece the guard or the overhang refuses also stays
a jump, and `SC-W1131` names the glyph and how many pieces were left out.

**A line's own stitches** (`REQ-FONT-066`, M15.23). The route adds the pieces it runs under and the runs that
join groups. A piece on top is the glyph's own stitches, even where its element sewed before. Before M15.23,
every piece of a glyph sewn as lines after its first counted as added, since such a glyph is one element of
several centre lines. The guard and the overhang then left strokes of the letter out, and `SC-W1131` was
the one message. Measured on 2026-12-13 on Liberation Serif and Playfair Display at capitals 4, 5 and 6 mm,
Poppins at 4 mm and Noto Sans Condensed SemiBold at 5 and 8 mm, each set as lines, A to Z, a to z, 0 to 9 and é:
16 glyphs lost a piece before, and none after. Playfair's V lost 79 % of its outline at 5 mm and 81 % at 6 mm,
its v half, and the condensed f its hook, so that fjord read rjord. A glyph loses a piece here when 2 % of its
outline or more lies farther from its stitches than half its thickest stroke and 0.5 mm. Below 2 % lie the tips
of serifs that a line stops short of.

**Measured.** 13 fonts, each glyph of Basic Latin and Latin-1 alone (1,222 glyphs) and the line "Camp Elk at
Lakeside: jöurney, façade & 9", on 2026-12-06, the branch against main:

| Measure | 6 mm, main | 6 mm, routed | 25 mm, main | 25 mm, routed |
| --- | --- | --- | --- | --- |
| Jumps inside the glyphs alone | 634 | 369 | 3,108 | 2,165 |
| Glyphs alone with a jump | 410 | 225 | 778 | 669 |
| Routes kept | | 200 | | 205 |
| Jumps in the 13 lines | 624 | 507 | 1,782 | 1,309 |
| The lines' spots at the cap, summed over the 25 grids | 993 | 923 | 17,638 | 17,620 |
| Planning the 13 lines, in seconds | 2.8 | 4.0 | 8.8 | 19.7 |
| Planning the glyphs alone, in seconds | 8.5 | 12.9 | 23.1 | 57.6 |

No line's thickest spot at or above the cap, over all 25 grids, rose. On single grids, 5 rises came, by 0.008 to
0.26 fills. Sancreek's line rose on 2 grids at 6 mm and on one at 25 mm, and Abril Fatface's and
Shojumaru's on one each at 6 mm. Each stays under that line's thickest spot over all the grids, and the grid a line reads worst moves as
its counts move. No font's rise per grid is above main's own spread between the grids. Below the cap, Open
Sans's and Roboto's lines at 6 mm read up to 0.26 fills thicker at their thickest. Alone at 25 mm, Abril
Fatface's 4, Abril Fatface's question mark, Liberation Serif's 6 and Shojumaru's percent sign read worse
on one of the grids a line lays between the 25. Routing makes a line 1.43 times as slow to plan at 6 mm and
2.25 times at 25 mm, measured in a debug build here. M15.12 measures it inside VectorCraft's export budget.

## Thin strokes and small letters

A glyph's satin columns once sewed as a picture's do: 0.4 mm of pull compensation on each side, the full
density and an underlay by width, whatever the column's width. A part no wider than a satin column ran along
its centre line, and a part whose width varied filled. At capitals 6 to 8 mm, a stem 1.5 mm wide then sewed
2.3 mm wide, some letters of a word sewed as satin beside others sewn as hollow outlines, and an e or an a
closed. M15.7 holds the glyphs of a text set from a font file to 6 rules (`REQ-FONT-059` to `REQ-FONT-064`).
The code is `stitchcraft_engine::auto::letters` and `auto::glyphs::least`. Since M13.137 letters have no margin of their own.
Their thread ends [where any shape's does](image-to-embroidery.md#the-sewn-edge).

<!-- shot: small-letters-shapes -->
| the stitches | as they sew |
|:-:|:-:|
| ![The letters s, v, 7, i and H of a font built in code, capitals 8 mm tall, sewn as a picture's shapes, as glyphs sewed before M15.7, in black on cream. The stitches are on the left and the letters as they sew on the right. The s is filled. The v is a thin run round its outline, hollow. The 7, the i and the H are satin columns with 0.4 mm of pull compensation on each side. Their stems stand wide and dense. Jump threads join the letters., the stitches](../images/generated/small-letters-shapes-1.png) | ![The letters s, v, 7, i and H of a font built in code, capitals 8 mm tall, sewn as a picture's shapes, as glyphs sewed before M15.7, in black on cream. The stitches are on the left and the letters as they sew on the right. The s is filled. The v is a thin run round its outline, hollow. The 7, the i and the H are satin columns with 0.4 mm of pull compensation on each side. Their stems stand wide and dense. Jump threads join the letters., as they sew](../images/generated/small-letters-shapes-2.png) |
<!-- /shot -->

<!-- shot: small-letters -->
| the stitches | as they sew |
|:-:|:-:|
| ![The same letters s, v, 7, i and H, capitals 8 mm tall, sewn as glyphs by the rules of small lettering. The stitches are on the left and the letters as they sew on the right. Every letter is satin. The s sews as one satin column whose stitches fan round its bends and cross each other along its spine, and the v is 2 satin columns meeting at its foot. The stems of the 7, the i and the H are slimmer than as a picture's shapes and their stitches further apart. Jump threads join the letters., the stitches](../images/generated/small-letters-1.png) | ![The same letters s, v, 7, i and H, capitals 8 mm tall, sewn as glyphs by the rules of small lettering. The stitches are on the left and the letters as they sew on the right. Every letter is satin. The s sews as one satin column whose stitches fan round its bends and cross each other along its spine, and the v is 2 satin columns meeting at its foot. The stems of the 7, the i and the H are slimmer than as a picture's shapes and their stitches further apart. Jump threads join the letters., as they sew](../images/generated/small-letters-2.png) |
<!-- /shot -->

**1. The settings follow the width** (`REQ-FONT-059`). A column narrower than 1.5 mm sews its stitches 1.25 times `zigzag_spacing_mm` apart, and one from 1.5 to
2.5 mm 1.1 times. A column narrower than 1.5 mm has no underlay and no walk along its middle. A narrow
column's stitches at the full density pile into each other's holes.
A small letter's walk lays as much thread under its column as the column lays on top.

**2. One stitch type for a text** (`REQ-FONT-060`, `SC-W1133`). The glyphs of a text are measured together
before they are digitized. The text's median stroke is the width at which half of its centre lines' length
is narrower. From 0.75 times `auto_min_lettering_column_mm` (0.8 mm by default) the text sews columns, and
narrower its strokes sew as rows ([small letters as rows](#small-letters-as-rows)), and `SC-W1133` says at
which heights it would sew columns. In a text of columns, a
column narrower than the setting is widened to it, by pull compensation on both sides. A hairline, a column under a
third of the text's median stroke, sews as a picture's column does: it is not widened, and it runs where it
is no wider than the design's narrowest satin stroke. Decided word by word, 4 of 13 fonts' lines 6 mm tall
sewed some words as satin and the others as runs. A widened hairline or serif laid several times its own
width of thread on the stem it meets.

**3. No fill for uneven width** (`REQ-FONT-063`). The rule that fills a part whose width varies too much
doesn't judge a glyph's part, and the part sews as columns. A font draws its strokes thick and thin on
purpose, and this rule filled 86 % of the filled letters of the corpus at 8 mm. In a small letter, a filled
stem beside satin arms reads as a blot.

**4. A text of heavy strokes keeps a picture's digitizing** (`REQ-FONT-064`, `SC-W1135`). A stroke much
wider than the bowl it turns round sews as a column whose stitches crowd inside the turn and fan outside.
The thread of a satin column is the mean length of its rails times its width. The column is crowded by
the measure that refuses a crowded column (`REQ-FONT-041`). When the crowded thread is half the text's
satin thread or more, every glyph of the text sews as a picture's shape does, and `SC-W1135` says so once,
with the share. Thread that a picture's digitizing of the same glyph crowds too doesn't count. On the test
line, the share was 71 to 95 % in the 3 heavy display fonts, whose letters read worse by the rules, and at
most 37 % in every text font.

**5. The guard at the warning's limit** (`REQ-FONT-062`, `SC-W1135`). Each glyph of a text is planned
alone and read on the 25 grids of [routing inside a glyph](#routing-inside-a-glyph). Where its thickest
spot reaches `auto_thick_warn_fills`, the glyph is digitized again as a picture's shape. It keeps that
when it reads lower there, and `SC-W1135` names it once for the text.

**6. Strokes near each other** (`REQ-FONT-061`, `SC-W1134`). Where 2 strokes of a letter are drawn nearer than
`auto_min_lettering_column_mm`, or its counter is narrower, the threads of both sides may meet and close it. `SC-W1134` names such
letters, once for a text.

**7. An even zigzag, on request** (`REQ-AUTO-219`, M15.19). Ink/Stitch's satin lays one stitch straight
across and the next slanted a whole step. The needle holes along a narrow column's edge then lie in pairs,
and an open column stops up to half a spacing short of its end. The even zigzag slants every stitch half a step,
and its holes lie evenly apart ([Even zigzag](algorithms/satin.md#even-zigzag)). Automatic digitizing sews
it on a closed column, a ring, narrower than `auto_even_zigzag_below_mm`, and on an open column too with
`auto_even_zigzag_open`. The bound is 0 by default, so no column sews it unless a design asks.
`stitch lettering --set` asks for a font file's glyphs, for a sew-out of both edges.

<!-- shot: even-zigzag -->
| Ink/Stitch's satin | even zigzag |
|:-:|:-:|
| ![A satin column 2 mm wide and 12 mm long, sewn twice at a spacing of 0.4 mm, its needle points dotted along both edges. On the left, as Ink/Stitch sews it, every other stitch goes straight across and the next slants a whole step. Its needle holes along each edge lie in pairs, and the column stops short of its right end. On the right, the even zigzag slants every stitch half a step. Its needle holes lie evenly apart, with a stitch straight across each end., Ink/Stitch's satin](../images/generated/even-zigzag-1.png) | ![A satin column 2 mm wide and 12 mm long, sewn twice at a spacing of 0.4 mm, its needle points dotted along both edges. On the left, as Ink/Stitch sews it, every other stitch goes straight across and the next slants a whole step. Its needle holes along each edge lie in pairs, and the column stops short of its right end. On the right, the even zigzag slants every stitch half a step. Its needle holes lie evenly apart, with a stitch straight across each end., even zigzag](../images/generated/even-zigzag-2.png) |
<!-- /shot -->

A ring sewed its first pair twice where it closes. Measured at the median of 4 placements, the even zigzag
reads thinner at every width that sews satin up to 5 mm:

| Ring width | 1.5 mm | 2.0 mm | 2.5 mm | 3.0 mm | 4.0 mm | 4.5 mm | 5.0 mm | 6.0 mm |
|---|---|---|---|---|---|---|---|---|
| As Ink/Stitch sews it, fills | 3.20 | 2.48 | 2.75 | 2.69 | 3.59 | 4.89 | 4.70 | 4.27 |
| Even zigzag, fills | 2.27 | 2.35 | 2.52 | 2.67 | 2.96 | 3.99 | 4.37 | 4.37 |

At 1.5 mm the gain lies where the ring starts and ends. Away from there both read 1.63 to 1.64 fills on one
grid. Rings narrower than
1.5 mm sew as runs. Measured with a bound of 5 mm, only rings drawn as strokes sewed it: a part of an area
that closes into a ring is drawn with open rails, and it was left out until the mutation tests found that. So
the 6 texts of Liberation Serif and Poppins at 6, 8 and 16 mm, the word of `kerned-word.svg` and the test
pictures sewed as before, and their ring-shaped parts are not measured with it. A ring sewn so ends on its
first rail, where Ink/Stitch's ends on its second, and TS-13C's digitized face jumped 15 times against 13.

An open column ends on its first rail too, and the order of a text's columns was chosen for the other end.
On Poppins at 8 mm, the stem of an a twice left the needle 1.16 mm from its usual place, and a run of 2.8 mm
to the next letter became a jump of 3.97 mm. The 6 texts jumped 1 to 5 times more, and sewed no thinner.
The even zigzag waits for M15.20, after M13.83 lets the order choose a column's ends.

**8. A dot too short for its line runs round** (`REQ-FONT-067`, M15.23). A glyph's part that runs, whose centre
lines are shorter together than 2 shortest stitches, runs round its outline. The dot of an i or a j at
capitals 4 and 5 mm has a centre line shorter than the shortest stitch, 0.3 mm, so a run along it sewed nothing
and `SC-W0401` said so: the dots were 10 of the 16 glyphs that lost a piece in the measure of
[routing inside a glyph](#routing-inside-a-glyph). A picture's shapes keep their lines.

Both rules together, on the text "Camp Elk fjord", "Lakeside 1984" and "café" in the same faces and heights, each
at 4 placements:

| Text sewn as lines | Stitches | Jumps | Thickest, median of 4, fills |
|---|---|---|---|
| Liberation Serif 4 mm | 479 to 507 | 16 to 17 | 1.32 to 1.80 |
| Liberation Serif 5 mm | 614 to 640 | 20 to 20 | 2.12 to 2.25 |
| Liberation Serif 6 mm | 1,246 to 1,264 | 22 to 22 | 2.44 to 2.59 |
| Playfair Display 4 mm | 445 to 458 | 11 to 11 | 1.27 to 2.01 |
| Playfair Display 5 mm | 625 to 646 | 21 to 22 | 1.80 to 2.47 |
| Playfair Display 6 mm | 1,043 to 1,052 | 22 to 22 | 2.22 to 2.30 |
| Poppins 4 mm | 469 to 495 | 23 to 23 | 1.41 to 1.88 |
| Noto Sans Condensed 5 mm | 916 to 933 | 19 to 19 | 2.39 to 2.52 |
| Noto Sans Condensed 8 mm | 1,310 to 1,371 | 26 to 27 | 2.42 to 2.42 |

A text sews 1 to 6 % more stitches and at most one more jump. The thickest spot rises where a dot sews round:
the same text without its i and j reads as before at every height, to the hundredth. Each stays under the
cap of 3.25 fills. Noto Sans Condensed sews satin at both heights by its own measure, and was set as lines with
`auto_min_lettering_column_mm` at 3 mm. As satin, it sews as before.

**How it was measured.** 13 fonts of the corpus, each glyph of A to Z, a to z and 0 to 9 alone and the line
"Camp Elk fjord café Lakeside 1984", at capitals 6, 8, 16 and 25 mm, against main. A plan is centred on its
stitches, and the thickness grid starts at its first stitch (M13.84), so a change in one glyph moved every
other glyph against the grids. So the measuring placed each design at a pinned origin, behind a short mark
sewn first and left out of the reading, at 4 offsets 0.03 to 0.08 mm apart, and took its thickest spot over
25 grids at each. The same glyph on main then reads 0.16 fills apart at the median and 0.30 at the 90th
percentile, and a line 0.19 and 0.36. A rise under that is the reading's noise.

| Measure | Result |
|---|---|
| Glyphs no longer at 4 fills | 124 |
| Glyphs newly at 4 fills, by more than 0.30 | 12 |
| Lines thicker at 16 or 25 mm, by more than 0.36 | 0 |
| Lines newly past 4 fills | 0 |
| Planning time of a line, the largest ratio to main | 2.81 (38 to 106 ms at 6 mm) |

| A text 8 mm tall, 2 lines of 4 words | Stitches | Moves | Thickest, fills |
|---|---|---|---|
| Liberation Serif, main | 2,199 | 23 | 3.41 |
| Liberation Serif, the rules | 1,563 | 15 | 2.64 |
| Poppins, main | 1,758 | 21 | 3.79 |
| Poppins, the rules | 1,370 | 13 | 2.70 |

In the serif text, the columns' share of the thread rose from 17 to 86 %. The texts that keep a picture's
digitizing in the test set are those of the 3 heavy display fonts at 6, 8 and 16 mm, and of the brush
script at 16 and 25 mm.

**The 12 glyphs.** 3 are the figure 3 at 25 mm in 3 fonts, with the same columns as main. 6 are in one
blackletter font, where a column lies over or beside a fill. One is crowded on main too. 2 are single
letters whose crowded share is just under half. The guard's own reading, the glyph planned alone, finds
none of them at the warning's limit with main lower. The measure reads them 0.3 to 0.6 fills higher,
because its grid starts at the plan's first stitch. A grid laid from a fixed point wouldn't settle them: M13.84
measured that a design's placement moves its reading as much under any grid. They wait for the review of the
limit of 4 fills.

**Tried and dropped.** A guard at the cap, 3.25 fills, that kept the least thick of 3 results sent 25 of 62
glyphs of a serif text back to a picture's digitizing by differences under the noise, and its words mixed
hollow outlines with solid letters. A bound for hairlines read from the strokes at the thickest spots
overlapped the plain strokes of the text fonts, so the hairline is a share of the median stroke.

### Small letters as rows

M15.30 sews a text too thin for satin columns as rows (`REQ-FONT-068`). Each part of its glyphs no wider than
a satin column sews as a plain tatami fill, in straight rows at the fill's own angle and row spacing. The
fill sews straight onto the fabric and covers the part as drawn: its underlay, pull compensation and
expansion are set to none. It keeps the run along its edge that any automatic fill sews. A dot too short for its lines still runs round its outline (`REQ-FONT-067`). Before M15.30 such a
text ran along its strokes' middles. A running line lays about 0.4 mm of thread on a stroke 0.4 to 0.6 mm
wide, and at capitals 4 to 6 mm it left a quarter to a third of each letter bare. The code is
`stitchcraft_engine::auto::small_rows`.

Of 3 ways tried, the rows left the least bare, and they read best. Satin columns along the strokes fanned
round tight bends, and 2 ways of linking the rows end to end sewed diagonals across the letters. Measured
on 14 one-line texts from serif, sans, mono and display fonts, with C beside them, the median over the
texts that ran:

| capitals | texts | bare inside the letters, before | rows | C | stitches, rows over C | thickest, rows over C |
|---:|---:|---:|---:|---:|---:|---:|
| 4 mm | 14 | 25.8 % | 0.1 % | 0.5 % | 1.73 times | 0.75 fills more |
| 5 mm | 12 | 31.9 % | 0.1 % | 0.2 % | 1.61 times | 0.52 fills more |
| 6 mm | 5 | 35.6 % | 0.0 % | 0.6 % | 1.55 times | 0.34 fills more |

The rows cost more stitches and more thread on the thickest spot than C's do. Most of the stitches are the
fill's travel under its rows between the short stretches a letter cuts it into. That cost is still open on
the [roadmap](../plan/roadmap.md).

On the font corpus, 97 font files at capitals 4 to 8 mm with 3 texts, 606 of 1,455 texts sew otherwise:
every one with more stitches, 4.31 times at the median, and a thicker spot. 30 texts reach 3.25 fills
where they didn't, most of them script and display faces, the highest at 3.74. None reaches 4 fills
where it didn't, and no text fails. A text that sews columns, and a picture's shapes, sew as before.

The letters font built in code at capitals 4 mm: as it ran before M15.30, then as rows.

<!-- shot: small-rows-main -->
| the stitches | as they sew |
|:-:|:-:|
| ![The letters s, v, 7, i and H of a font built in code, capitals 4 mm tall, as main sewed them before M15.30. The text is too thin for satin. Each letter is one running line along the middle of its strokes, and jump threads join the letters. The stitches are on the left and the letters as they sew on the right., the stitches](../images/generated/small-rows-main-1.png) | ![The letters s, v, 7, i and H of a font built in code, capitals 4 mm tall, as main sewed them before M15.30. The text is too thin for satin. Each letter is one running line along the middle of its strokes, and jump threads join the letters. The stitches are on the left and the letters as they sew on the right., as they sew](../images/generated/small-rows-main-2.png) |
<!-- /shot -->

<!-- shot: small-rows -->
| the stitches | as they sew |
|:-:|:-:|
| ![The same letters, capitals 4 mm tall, sewn as rows. Each stroke is filled edge to edge with short straight rows across it and a run along its edge. The letters stand solid at their drawn width. The dot of the i runs round its outline. The stitches are on the left and the letters as they sew on the right., the stitches](../images/generated/small-rows-1.png) | ![The same letters, capitals 4 mm tall, sewn as rows. Each stroke is filled edge to edge with short straight rows across it and a run along its edge. The letters stand solid at their drawn width. The dot of the i runs round its outline. The stitches are on the left and the letters as they sew on the right., as they sew](../images/generated/small-rows-2.png) |
<!-- /shot -->

### Letters as rows

Since M13.97 a glyph's every part narrow enough for satin columns or a running stitch sews as rows, as any
automatic shape's does ([narrow parts sew as rows](image-to-embroidery.md#narrow-parts-sew-as-rows),
`REQ-AUTO-226`). Each connected piece of a glyph, a letter or a dot, is one fill of straight rows edge to
edge. The fill sews only its rows, and a run round them in a bold letter, straight onto the base
layer or the fabric. A dot too short for its
lines still runs round its outline (`REQ-FONT-067`). The rules of thin strokes and small letters above, and
[small letters as rows](#small-letters-as-rows), are what a text sews with `auto_narrow_rows` off: `stitch
lettering --set auto_narrow_rows=false`.

On the font corpus, 97 font files at capitals 4 to 8 mm with 3 texts, measured with the experiment on
2026-12-14: the thickest spot is lower on 1,277 of 1,455 texts and higher on 164, most of them script faces.
The most raised went from 2.17 to 3.39 fills. Stitches are 0.73 to 0.88 times main's at 4 and 5 mm, where
main sewed small letters as rows with an outline already, and 1.34 to 1.45 times for sans and mono faces at
6 to 8 mm. Every text sews.

The letters of the satin pictures above, capitals 8 mm tall, sewn as rows:

<!-- shot: letters-rows -->
| the stitches | as they sew |
|:-:|:-:|
| ![The same letters s, v, 7, i and H, capitals 8 mm tall, sewn as glyphs with their narrow parts as rows, the default since M13.97. The stitches are on the left and the letters as they sew on the right. Each letter is one flat fill of short straight rows edge to edge: the s lies smooth round its bends, and the v's strokes meet at its foot in one fill. The dot of the i is a fill of its own. Short sewn threads join the letters, and a jump thread runs from the 7 to the i along their foot., the stitches](../images/generated/letters-rows-1.png) | ![The same letters s, v, 7, i and H, capitals 8 mm tall, sewn as glyphs with their narrow parts as rows, the default since M13.97. The stitches are on the left and the letters as they sew on the right. Each letter is one flat fill of short straight rows edge to edge: the s lies smooth round its bends, and the v's strokes meet at its foot in one fill. The dot of the i is a fill of its own. Short sewn threads join the letters, and a jump thread runs from the 7 to the i along their foot., as they sew](../images/generated/letters-rows-2.png) |
<!-- /shot -->

### Letters sewn onward

A letter sewn alone in its frame starts and ends where its route does
([a glyph sews the same wherever it stands](#a-glyph-sews-the-same-wherever-it-stands)). So the move to the next
letter runs about an advance long. A machine that cuts no jump leaves that thread on the cloth, and one that does ties
off and ties in at it. Since M13.104 each piece of a letter sewn as rows is sewn onward, from near the letter before to
near the next, where that sews well (`REQ-FONT-070`, `stitchcraft_engine::pipeline::rows_way`):

- **The ways.** Its rows as the route sews them alone in its frame, as before. And, started near the needle and ended
  near the next letter, its rows in sections (`REQ-FILL-TAT-025`) and the route again.
- **The choice.** The way that leaves the least jump thread showing, by the covering that places the stops
  ([M13.105](image-to-embroidery.md#a-stop-before-the-longest-jump-threads)). Then the fewest cuts, the end nearest the
  next letter and the fewest stitches.
- **What it may not cost.** No way whose farthest needle point lies outside the letter more than 0.1 mm farther than
  the route's. And none that sews thick: it reads at most 2.2 fills, or no more than the route's way, or within 0.15
  fills of the thinnest. Each is read alone on the 25 shared grids of `REQ-FONT-062`, with the tie-in and the
  tie-off that assembly sews where its thread is cut.

The ways are compared by the piece's own stitches. The stops go into the finished plan alone, so no way gains by one.

Each way is generated once for the pieces like it, and the ways are read in the order of the choice, so the first that
reads at most 2.2 fills is kept and no other is read. On the font corpus planning takes 1.55 times
main's time. `auto_rows_onward` off sews each piece as the route does, alone in its letter, as before.

On the font corpus of 1,455 texts, against main and C, the other open digitizer:

| | main | onward | C |
|---|---:|---:|---:|
| jump threads | 4,340 | 787 | 5,657 |
| jump thread left uncovered, mm | 19,288 | 1,425 | 19,307 |
| uncovered jump threads that slant more than 20° | 314 | 243 | 3,042 |
| jump threads that cross a letter | 209 | 75 | 1,928 |
| thickest spot, median, fills | 1.98 | 1.82 | 1.91 |
| stitches, median | 363 | 330 | 331 |

10 texts rise by more than 0.3 fills and 369 fall. Texts over 2.5 fills go from 16 to 5. The jump
thread between 2 letters crosses one on 19 texts where main's doesn't, most of them `camp` in an italic or
a script: the ways that would join the `m` to the `p` sew too thick there. It is a known limit.

An earlier rule of the same step kept the least thick way. It sewed 0.16 fills thinner at the median, and left 6 times
as many slanting threads as main, across the letters. The thickest spot lay well under the cap before, so that rule was
dropped.

The letters font built in code at capitals 4 mm, its pieces sewn as the route sews them, then onward:

<!-- shot: letters-onward-off -->
| the stitches | as they sew |
|:-:|:-:|
| ![The letters s, v, 7, i and H of a font built in code, capitals 4 mm tall, sewn as rows with each piece as the route sews it, as main sewed them before M13.104 (auto_rows_onward off). The stitches are on the left and the letters as they sew on the right. Each letter starts and ends where its route does: jump threads run from the s to the v, from the v to the top of the 7 and from the 7 to the dot of the i. 243 stitches, 4 jumps, the thickest spot 1.84 fills., the stitches](../images/generated/letters-onward-off-1.png) | ![The letters s, v, 7, i and H of a font built in code, capitals 4 mm tall, sewn as rows with each piece as the route sews it, as main sewed them before M13.104 (auto_rows_onward off). The stitches are on the left and the letters as they sew on the right. Each letter starts and ends where its route does: jump threads run from the s to the v, from the v to the top of the 7 and from the 7 to the dot of the i. 243 stitches, 4 jumps, the thickest spot 1.84 fills., as they sew](../images/generated/letters-onward-off-2.png) |
<!-- /shot -->

<!-- shot: letters-onward -->
| the stitches | as they sew |
|:-:|:-:|
| ![The same letters, capitals 4 mm tall, each piece sewn onward, the default since M13.104. The stitches are on the left and the letters as they sew on the right. The needle goes from each letter into the next, so no jump thread lies between the s, the v and the 7, nor between the i and the H. A thread still runs from the 7 to the dot of the i. 212 stitches, 2 jumps, the thickest spot 1.63 fills., the stitches](../images/generated/letters-onward-1.png) | ![The same letters, capitals 4 mm tall, each piece sewn onward, the default since M13.104. The stitches are on the left and the letters as they sew on the right. The needle goes from each letter into the next, so no jump thread lies between the s, the v and the 7, nor between the i and the H. A thread still runs from the 7 to the dot of the i. 212 stitches, 2 jumps, the thickest spot 1.63 fills., as they sew](../images/generated/letters-onward-2.png) |
<!-- /shot -->

### Letters joined at their foot

Letters [sewn onward](#letters-sewn-onward) were joined where they come nearest each other, often at half their height. A
thread there reads as a line struck through the word, and across a word space as a dash. Since M13.122 they are joined at
their foot, as [a picture's are](image-to-embroidery.md#letters-joined-at-their-foot) (`REQ-FONT-071`,
`auto_join_letters`, on by default, `stitchcraft_engine::auto::feet`):

- **From letter to letter.** The one ends and the next starts at places up to 2.5 mm apart, as near the foot of both as
  they come so near each other, or their head where that is nearer by 0.5 mm, and the thread between them is sewn. The
  foot is the letter's own, so a text along a path is joined along its baseline. Letters nearer than 0.6 mm sew on where
  they come nearest.
- **The dot of an i.** A mark above its letter sews before it. The thread enters the letter at its foot, goes straight up
  it, and on to the mark, and the letter's rows then cover the way. Before, a thread ran to the dot at the letters' head.
  An accent over a letter that a straight way up would leave, such as an `é`, is reached as before.
- **Across a word space** the thread is still a jump, from foot to foot. It is about as many threads to cut, each about
  2 mm longer. From 10 mm on the letters are joined where they come nearest, since a longer thread would ask for
  [a stop](image-to-embroidery.md#a-stop-before-the-longest-jump-threads).
- **A letter that can't end at its place.** A letter gives up a way that sews thick, so it may end at its head whatever it
  is told. It then sews as before, and isn't joined. In the experiment the next letter had started at the foot by then,
  and a thread 7 mm long ran down the letter to it.

Measured on 2026-12-26, every jump drawn as the thread it leaves:

| Measure | before | joined | C |
|---|---:|---:|---:|
| jumps a word, 15 words 3.5 to 13 mm high | 3.87 | 1.20 | 9.13 |
| jumps a word, 136 words 3 to 8 mm high | 1.59 | 0.48 | 4.76 |
| level threads at half their height, a word, of the 136 | 1.54 | 0.39 | 1.96 |
| words read by a program that recognizes text, of 510 | 76.5 % | 81.8 % | |

Letters over 20 mm high mostly have strokes too wide for rows, and sew as before.

The letters font built in code at capitals 8 mm, with the setting off and on:

<!-- shot: letters-at-foot-off -->
| the stitches | as they sew |
|:-:|:-:|
| ![The same letters with auto_join_letters off, as they sewed before M13.122. The stitches are on the left and the letters as they sew on the right. Jump threads lie from the shoulder of the s to the v and from the head of the 7 to the dot of the i. One more joins the dot to its stem. 480 stitches, 6 jumps, the thickest spot 1.73 fills., the stitches](../images/generated/letters-at-foot-off-1.png) | ![The same letters with auto_join_letters off, as they sewed before M13.122. The stitches are on the left and the letters as they sew on the right. Jump threads lie from the shoulder of the s to the v and from the head of the 7 to the dot of the i. One more joins the dot to its stem. 480 stitches, 6 jumps, the thickest spot 1.73 fills., as they sew](../images/generated/letters-at-foot-off-2.png) |
<!-- /shot -->

<!-- shot: letters-rows -->
| the stitches | as they sew |
|:-:|:-:|
| ![The same letters s, v, 7, i and H, capitals 8 mm tall, sewn as glyphs with their narrow parts as rows, the default since M13.97. The stitches are on the left and the letters as they sew on the right. Each letter is one flat fill of short straight rows edge to edge: the s lies smooth round its bends, and the v's strokes meet at its foot in one fill. The dot of the i is a fill of its own. Short sewn threads join the letters, and a jump thread runs from the 7 to the i along their foot., the stitches](../images/generated/letters-rows-1.png) | ![The same letters s, v, 7, i and H, capitals 8 mm tall, sewn as glyphs with their narrow parts as rows, the default since M13.97. The stitches are on the left and the letters as they sew on the right. Each letter is one flat fill of short straight rows edge to edge: the s lies smooth round its bends, and the v's strokes meet at its foot in one fill. The dot of the i is a fill of its own. Short sewn threads join the letters, and a jump thread runs from the 7 to the i along their foot., as they sew](../images/generated/letters-rows-2.png) |
<!-- /shot -->

## Letters that overlap sew once

The letters of a connected script overlap where they join: one letter's stroke runs into the next. Each
glyph is digitized alone in its frame ([a glyph sews the same wherever it stands](#a-glyph-sews-the-same-wherever-it-stands)),
so both letters sewed their own rows over the join. At the thickest spot of 5 of 6 script texts measured on
2026-12-15, 2 neighbouring glyphs both laid rows there.

**Joined** (`REQ-FONT-069`). Before the glyphs are framed, `auto::joins` makes one glyph of the glyphs of a
text that overlap by more than `OVERLAP_MM2`, 0.01 mm². Only glyphs whose rules sew rows join, each with
glyphs of its own thread, settings and clips. Its area is the union of theirs. It stands in the frame of the first of
them, and the trim or stop after the last follows it. It is digitized, read and sewn as one glyph, so its
rows lie once over each join. Letters that share 0.01 mm² or less only touch, and stay apart. So do
letters of another thread, of other settings or of another text. With `auto_narrow_rows` off, or a stitch
named, each glyph sews alone.

**Whole glyphs as rows** (`REQ-AUTO-229`). A joined word often has no part narrow enough to sew along its
middle, and neither has a script's single letter at times. Such a glyph sewed as itself: a fill with a run
round its outline, 2 layers over a wide area. It now sews as rows, as its narrow parts already do. Each
connected piece is a fill of rows with no outline, and the base layer is its underlay. A shape that is no
glyph sews as before.

**Size.** A joined word is placed and scaled as its letters were. Its needle points lie within a stitch of
theirs. Each letter's own first and last stitches reached its tips, and a joined word starts and ends
once. On the 90 changed corpus texts where only the join acts, the width and height change by 0 mm at the
median and by 0.2 mm at most. A glyph that sewed whole is wider as rows. Each row is 0.2 mm longer than
the shape at both ends, where the outline run lay on the edge. It is no taller, since its top and bottom
rows lie inside the edge. On the 90 texts with such a glyph the width grows by 0.16 mm at the median, up
to 0.43 mm, and the height falls by 0.05 mm.

**What it changes.** On the font corpus, 1,455 texts, 180 change and none fails. On the 152 of them set in
the same face by C, the other open digitizer, main, the rule and C read as follows. The thickest spot is
2.60, 1.94 and 1.98 fills at the median. The stitches are 435, 360 and 347. The texts over 3.25 fills are 9,
0 and 0. Of the 180, 169 read lower than main and 8 higher by the machine file's grid. The engine reads 7
of those 8 as lower than main. The eighth, a word of Sacramento at 4 mm, reads 2.72
fills where main read 2.59. There, as at main's own thickest spots, the stitches are one shape's rows in
2 sections, and a run inside the shape that crosses them. The roadmap's row M13.101 holds it. SC-I0306 is
said on none of the changed texts, where it was on 22 with the outlines laid together. A pixel face's glyph
sews a fill for each of its squares, each under 1.4 mm², and SC-W0304 says so.

A word of the script font built in code, capitals 8 mm tall, as main sewed it and with the rule:

<!-- shot: script-joins-main -->
| the stitches | as they sew |
|:-:|:-:|
| ![The word nunu in a connected script font built in code, capitals 8 mm tall, as main sewed it before M13.100. The stitches are on the left and the word as it sews on the right. Each letter is a fill of rows of its own, and where one letter's stroke along the baseline runs into the next, the rows of both lie there. Each join sews twice, and jump threads join the letters., the stitches](../images/generated/script-joins-main-1.png) | ![The word nunu in a connected script font built in code, capitals 8 mm tall, as main sewed it before M13.100. The stitches are on the left and the word as it sews on the right. Each letter is a fill of rows of its own, and where one letter's stroke along the baseline runs into the next, the rows of both lie there. Each join sews twice, and jump threads join the letters., as they sew](../images/generated/script-joins-main-2.png) |
<!-- /shot -->

<!-- shot: script-joins -->
| the stitches | as they sew |
|:-:|:-:|
| ![The same word nunu sewn with its overlapping letters joined. The stitches are on the left and the word as it sews on the right. The 4 letters are one shape of rows. The strokes along the baseline sew as one band of rows, once under each join. The needle runs from letter to letter inside the shape., the stitches](../images/generated/script-joins-1.png) | ![The same word nunu sewn with its overlapping letters joined. The stitches are on the left and the word as it sews on the right. The 4 letters are one shape of rows. The strokes along the baseline sew as one band of rows, once under each join. The needle runs from letter to letter inside the shape., as they sew](../images/generated/script-joins-2.png) |
<!-- /shot -->

## Ends and serifs

A glyph's stroke cut on a slant ends flat along its cut. Slab serifs and parts with a hole are rows of their
own (M15.21, M15.22).

**A slanted end** (`REQ-FONT-065`). A column's own end is flat when its edge lies within 20° of square to
the column, and otherwise ends at the edge's farthest corner ([glyphs digitized](#glyphs-digitized)). The
ends of a C, an s or a comma are cut on the slant, so a letter's column crowded or was refused at its end.
`auto::flat` ends a glyph's column along such a cut:

- **Which ends.** The column's own end, not under another column, cut by a straight edge. The edge lies
  more than 20° and no more than 55° from square to the column's way there. It is at most twice the
  column's width long. The rail that ran on along the edge stops at its near corner, and the column's last stitch lies
  along the cut. An end cut more than 55° from square ends at a point as before.
- **The turn.** The stitches turn to meet the cut from the column's last rung that lies 1.5 cut-lengths or
  more back from the cut's middle, and the column's rungs past it are left out. Where a stitch so turned would
  cross a rail, the turn starts 1 and then 0.5 cut-lengths back, and with none inside, at the cut's near
  corner. A rung of its own, square to the end, met the column's rungs at an angle round a curve and crowded
  there.
- **Where it applies.** The rules that judge a part's columns see the flat end as the columns sew it, and
  the squaring of a picture's slanted ends (`REQ-AUTO-177`) leaves it.

The 20° bound stays the rule's lower edge. Taken only from 35° from square, as another open digitizer
points a cut end only past 35°, the rule leaves the sans C of the test text filled, 723 stitches in place of
436, and the sans text at 16 mm sews 6,137 stitches in place of 5,582. The open ring cut 20 and 30° from
square then ends at points.

<!-- shot: slanted-end-shape -->
| the stitches | as they sew |
|:-:|:-:|
| ![An open ring of capitals 16 mm tall built in code, like a C, its 2 ends cut 40 degrees from square, sewn as a picture's shape in dark blue on cream. The stitches are on the left and the letter as it sews on the right. It is one satin column round the ring, and each end closes to a point at the far corner of its cut., the stitches](../images/generated/slanted-end-shape-1.png) | ![An open ring of capitals 16 mm tall built in code, like a C, its 2 ends cut 40 degrees from square, sewn as a picture's shape in dark blue on cream. The stitches are on the left and the letter as it sews on the right. It is one satin column round the ring, and each end closes to a point at the far corner of its cut., as they sew](../images/generated/slanted-end-shape-2.png) |
<!-- /shot -->

<!-- shot: slanted-end -->
| the stitches | as they sew |
|:-:|:-:|
| ![The same open ring sewn as a glyph. The stitches are on the left and the letter as it sews on the right. It is one satin column round the ring, and at each end its last stitches turn to lie along the slanted cut, so the end is flat along the cut., the stitches](../images/generated/slanted-end-1.png) | ![The same open ring sewn as a glyph. The stitches are on the left and the letter as it sews on the right. It is one satin column round the ring, and at each end its last stitches turn to lie along the slanted cut, so the end is flat along the cut., as they sew](../images/generated/slanted-end-2.png) |
<!-- /shot -->

**What it changes.** Over the corpus's 97 font files at capitals 6, 8 and 16 mm, set in lines and digitized
with this rule and the hole cut of M15.22, filled parts fall from 979 to 948, 1,294 to 1,186 and 2,690 to 2,508. `SC-W1128` falls from
386 to 332, 572 to 488 and 869 to 706, and runs along serifs from 450 to 433, 474 to 434 and 1,747 to 1,625.
On the 6 texts of the test, a serif and a sans font at 6, 8 and 16 mm, stitches change by at most 0.3 % but on
the sans text at 16 mm, which sews 5,582 in place of 6,165, its C a column in place of a fill. That text
leaves one jump thread more, 33 in place of 32, with less jump travel, 746.9 mm in place of 750.6 mm. The é's
tail now ends flat away from its accent, and the needle jumps to the accent where it ran inside the glyph.
The thickest spot of a text moves by at most 0.03 fills.

## Sample sheets

M15.4 built `stitch font sample`, the tool that judges a font at the machine and measures the later steps of
M15 (M15.5 to M15.8). It makes 2 things from one font: sheets that sew it, and a report of each glyph
(`REQ-FONT-043`, `REQ-FONT-044`). The code is `stitchcraft_svg::lettering::sample`, and the command
`apps/stitchcraft-cli/src/commands/font.rs`.

**What a sample sews.** Glyphs, each once, at the font's least height and again at its greatest, then 2
pangrams at the least height, then its kerning pairs at the greatest. An embroidery font's heights are its
`size` times its `min_scale` and `max_scale`. A font file states no heights it sews at, and M15.10 measures
a range for it. Until then its sample takes 2 registered settings, `least_height` and `greatest_height`, 6
and 25 mm by default: M15.3's small and large heights. An embroidery font lists its kerning pairs. A font
file's are found by shaping: each pair of its Basic Latin letters whose advance differs from the 2 letters'
own advances, so that a `kern` table and `GPOS` pairs count alike. The 40 pairs kerned the most are sewn,
and the report counts all of them. A font file's glyphs are the characters its `cmap` maps, without control
characters and spaces, in the order of their code points, and at most 1,024, as a CJK font maps tens of
thousands. A character whose glyph draws nothing, such as a soft hyphen,
isn't a glyph to sew either. `SC-W1130` names those left out.

**Which glyphs the sheets sew** (`REQ-FONT-046`). Every glyph of a font of hundreds takes 50 to 90 sheets of
the 5 × 7 in hoop, which nobody sews: 57 at the median in the corpus. So by default the sheets sew the
glyphs of Basic Latin's printable characters, U+0020 to U+007E, that the font has, the letters, digits and
punctuation most text is set in (`lettering::sample::BASIC_LATIN`). The settings `all_glyphs` and
`characters` sew every glyph, or the glyphs of a text's characters, for a user of another script. The report
measures every glyph either way, and lists those on the sheets in `on_sheets`. `SC-W1130` and the summary
say how many glyphs the sheets sew and how to sew the rest: the
default never cuts silently.
[Machine testing](../plan/machine-testing.md#mc-10-the-kit) gives the default's sheets for 3 fonts.

**Layout.** Each row is set by lettering itself, by `lettering::set` for an embroidery
font and `lettering::glyphs::set` for a font file. A sample spaces, kerns and digitizes as a text does.
A row takes as many glyphs, words or pairs as fit the hoop's width, a space between each, and the rows
stack 3 mm apart. The room is the profile's hoop, or its comfort zone when it has one, less 3 mm at each
edge. A row that doesn't fit below the last goes onto a new sheet, and each sheet is centred on the
hoop's centre. A glyph, word or pair wider than the room, or a row taller, is left out with `SC-W1130`.

**Measures.** Each glyph is set alone at each height and planned for the profile, on the hoop's centre, as `stitch lettering` plans a text. The report lists the stitch types its elements sew as after
automatic digitizing, by their ids, and counts what `stitch plan --report` counts for a design. The jumps
inside a glyph are those between 2 of its stitches, as M15.3's baseline counts them. A glyph that says an error or
sews no stitch is refused. It is then left out of the sheets at that height, with `SC-W1130`, so that the
rest sews, and so is a pangram's word with one in it. Each glyph is planned twice, alone and on its sheet, and the
800 glyphs of Pacifico take about a minute.

**TS-15.** The engine draws the test sheets, and lettering is a layer above it. No font is built into a
library for a test sheet either (ADR-0020). The docs draw TS-15 as the sample of the word font built in code
(`stitchcraft_testkit::fonts::word`), in `xtask/src/ts15.rs`, and a case writes it to PES and reads it
back. At the machine, TS-15 is the sample of each font that MC-10 names, written by `stitch font sample`
([machine testing](../plan/machine-testing.md)), and `stitch testsheet TS-15` says so.

The [user guide](../user/how-to/sample-a-font.md) shows the sheet as it sews.

## Licences of ported fonts

A font ported into an embroidery font is a modified version of the font. A design sewn in it is a document
made with the font.

- **OFL.** A "Modified Version" includes one made "by changing formats or by porting the Font Software to a
  new environment", and the licence's site counts a conversion to SVG as one. It is distributed under the
  OFL only, never sold by itself, and named without the font's Reserved Font Names. "The requirement for
  fonts to remain under this license does not apply to any document created using the Font Software."
- **UFL 1.0**, the Ubuntu font licence, counts a change of format as a modification too. A version changed
  substantially takes a new name, and another adds "derivative" to the name. The licence "does not affect
  any document created using the Font Software".
- **Apache-2.0** allows modified versions with the licence, its NOTICE file and a note of the changes.
- **Creative Commons.** BY and BY-SA allow adaptations with credit, under the same licence for SA.
  NoDerivatives doesn't allow sharing adaptations, and NonCommercial doesn't allow commercial use.
- **Proprietary fonts** follow their licences. Rare Bird's desktop licence doesn't allow derivative works,
  and requires a supplemental licence for "embroidering or sewing machines". KG Fonts sells an embroidery
  licence for embroidery font files.

A font's name table gives its copyright notice, trademark, licence description and licence URL (name IDs 0,
7, 13 and 14), which a port can read and report. Google Fonts' fonts are under the OFL, the UFL or
Apache-2.0, in a folder for each in its repository.

**Where fonts live.** VectorCraft's shared fonts are in
[storytold/craft-fonts](https://github.com/storytold/craft-fonts), an optional build input
(`CRAFT_FONTS_DIR`), with each font's licence text beside it (VectorCraft's `docs/development.md` at
`1505384`). Embroidery fonts in Ink/Stitch's format come from a repository of their own,
`KaboomFox/stitchcraft-fonts`, as [ADR-0020](adr/0020-fonts-from-a-repository-of-their-own.md) decides. A
ported font is made on the user's computer from a font the user has. `stitch` will find craft-fonts' fonts in
the checkout `CRAFT_FONTS_DIR` names, as [ADR-0021](adr/0021-fonts-read-by-skrifa-and-harfrust.md#4-craft-fonts-for-users) says.

## Glyph rules

M13 digitizes a traced shape by its width at the size it sews ([image to embroidery](image-to-embroidery.md)).
A glyph is such a shape, and M13's rules do most of the work, from centre lines and junctions to rings and
the fills of broad parts. The table lists what glyphs need beyond them, with the step of M15 that adds it.

| Need | M13 today | Step |
|---|---|---|
| Every contour sews | A part under 1 mm² is a speck, and the lowest shape can be the background. Built in M15.3: a glyph has neither | M15.3 |
| Dots and marks | A dot's centre line has no length, and the dot is filled, or merged as a speck | M15.5 |
| Ends on the baseline, the x-height and the capitals' height | A column's end is flat when the edge lies within 20° of square to it, and pointed otherwise. Built in M15.6: a glyph's end cut up to 55° from square ends flat along its cut ([ends and serifs](#ends-and-serifs)) | M15.6 |
| Serifs | A serif is an arm with a column of its own, or a bump | M15.21 |
| Thin strokes | A part narrower than 1 mm runs along its centre line. Small fonts digitized by hand sew satin columns half as wide. Built in M15.7: by its median stroke, a text sews its strokes as columns or runs whole. A narrow column of a text of columns is widened to `auto_min_lettering_column_mm` ([thin strokes and small letters](#thin-strokes-and-small-letters)) | M15.7 |
| Counters and the settings of small letters | Columns sew 0.4 mm past a rail with nothing sewn after them beside it, at every height, and a counter that closes isn't named. Small fonts digitized by hand compensate by 0.05 to 0.1 mm. Built in M15.7: a column's spacing and underlay follow its width, and `SC-W1134` names a letter whose counter closes. Since M13.137 the thread ends 0.1 mm past the edge | M15.7, M13.137 |
| Jumps inside a glyph | Columns sew longest first, and a jump joins each 2. TS-13B's digitized letters leave 37 jump threads. Built in M15.8: runs inside the glyph join them ([routing inside a glyph](#routing-inside-a-glyph)) | M15.8 |
| Joined letters and overlapping strokes | Contours are united before their centre lines are found | M15.9 |
| Heights | A shape is digitized at the size it sews | M15.10 |

**Correcting a glyph.** A ported font can be written in Ink/Stitch's format (M15.11), with its satin columns
drawn with their rails and rungs as Stroke to Satin draws them. A user then corrects a glyph in its layer, in
VectorCraft or in Inkscape with Ink/Stitch, and M14's lettering sews the corrected font. VectorCraft keeps
`inkstitch:*` attributes from SVG import to SVG export ([RFC](rfc-vectorcraft-abi-v2.md), P7). The writer
puts the baselines at 0, where a reader puts a baseline when the file lacks a `baseline` guide. Wilcom's
converted letters are corrected the same way, as letters of the saved font.

**Testing.** 36 of Ink/Stitch's fonts were digitized by hand from fonts on Google Fonts, all 36 under the OFL.
The corpus pairs each original with the Ink/Stitch font made from it. A port at that font's heights is
measured against it, by the share of each glyph's area sewn as satin columns, fills and runs, and by jumps,
coverage and stitches. TS-15 sews 3 ported fonts beside the fonts digitized by hand from them, at MC-10
([machine testing](../plan/machine-testing.md)).

## Decisions for the owner

- **The font repository and its licences, and the reader** (M14.1): decided. The owner accepted
  [ADR-0020](adr/0020-fonts-from-a-repository-of-their-own.md) on 2026-11-08, as it was written. The owner created
  `KaboomFox/stitchcraft-fonts`, which holds 114 fonts since 2026-12-29. The 10 fonts whose licence files a person reads
  first, by the ADR, and the 7 allowed for Ink/Stitch alone aren't in it.
- **Spacing in millimetres of the text or of the font** (M14.2). `--letter-spacing 1` at a scale of 50
  percent adds 0.5 mm, as in Ink/Stitch, whose documents M14.4 reads. The recommendation, taken, is to
  keep Ink/Stitch's meaning. Millimetres as sewn are the other choice.
- **`--height`** (M14.2). `stitch lettering` takes the size as `--scale`, Ink/Stitch's setting, or as
  `--height` in millimetres over the font's `size`. The recommendation, taken, is to keep both.
- **Back and forth by default** (M14.3). `back_and_forth` is on unless it is turned off, as in Ink/Stitch.
  A text of several lines in a font drawn for one direction then gets a warning each time. The
  recommendation, taken, is to keep Ink/Stitch's default and the warning. Off by default is the other choice,
  with no warning and a long thread between the lines of every font.
- **A text longer than its path** (M14.3) is sewn on past the path's end, with a warning. The other choice
  is to refuse it, with no file written. The recommendation, taken, is to sew it: the picture shows by how much
  the text is too long.
- **Which fonts are built into the plug-ins** (M14.4, M14.8). Ink/Stitch Small Font was the one font, under
  the OFL ([fonts built into the plug-ins](#fonts-built-into-the-plug-ins)). The owner asked for a bolder
  one on 2026-11-16, and Barstitch Bold joined. Each further font adds its files to both exporters, and a
  line of `built-in-fonts.txt` and of `lettering::HELD` adds one. Fonts under CC BY or CC BY-SA wait for
  the owner's word on their credit.
- **A third font, for bold letters under 12.5 mm** (M14.8). Barstitch Bold sews capital letters from 12.5
  mm, and Small Font is the only font below that
  ([the gap](image-to-embroidery.md#the-font-chosen-by-the-letters-weight)). M14.9 measured the fonts of
  Ink/Stitch's library and found none for 9 to 12 mm by its own range. The recommendation is Small Font
  widened ([bold letters under the bold font's heights](image-to-embroidery.md#bold-letters-under-the-bold-fonts-heights)).
- **The font's name typed, or chosen from a list** (M14.4): done in M17.10. The text field was kept while one font was built in. With
  12 the dialog has a list too, the same in every build
  ([the dialog](vectorcraft-integration.md#lettering)).
- **Pinning the font repository** (M14.4): done on 2026-12-29. The owner asked for the fonts in a repository of her own, so
  that no build fails if Ink/Stitch's goes away. The glyph differential still reads Ink/Stitch's own.
- **A bold text object sews in the bold font** (M14.8). A text object has no letters to measure. The
  decision taken is that its `font-weight`, or its VectorCraft style, chooses a bold font where one sews
  at the text's size, and that the typeface's name doesn't choose one. For a text with the Lettering effect,
  the effect's font setting decides, empty for the default, whatever the text's weight, so that documents
  keep sewing as they did.
  The other choice is to let the effect's empty font follow the weight too.
- **Text objects sew in an embroidery font under automatic digitizing** (M14.7), until a typeface's
  outlines can be read (M15.13). The recommendation, taken, is to letter every text object automatic
  digitizing meets, with a note each time. The other choice leaves text out with a warning, as before, and
  a design then sews without its words.
- **How tall a text object's lettering is** (M14.7). The recommendation, taken, is 0.7 of the font size,
  about the capitals' height in most typefaces
  ([text objects in automatic digitizing](#text-objects-in-automatic-digitizing)). Small letters then come
  out a little taller than the drawing's, since an embroidery font's small letters are tall for its
  capitals. The other choice sets the whole font size as the letters' height, which sews every text about
  4 tenths larger than it is drawn.
- **Lettering longer than the drawn line** (M14.7): decided on 2026-11-16. A line is fitted to the length
  its text most likely had, a stated length or half the font size for each character
  ([text objects in automatic digitizing](#text-objects-in-automatic-digitizing)). Sewing every line at
  its full height, with its length in the note, was the other choice, and it sewed the badge's title over a
  badge's border. The estimate sews some lines smaller than they need be. M15.13 reads the real widths.
- **No setting turns text off in automatic digitizing** (M14.7). The recommendation, taken, is none: hiding
  the text in the drawing leaves it out. An `auto_text` setting is the other choice.
- **When M15 comes.** The roadmap places it after M14 and before M11 and 1.0. M15.1 and M15.2 can go ahead
  beside M14. Moving M15 after 1.0 brings 1.0 sooner.
- **Which ported fonts are written.** Text in any installed font can be sewn as a design, as Wilcom and Hatch
  sew it. The font's licence is reported. Writing a ported font is making a modified version of the font.
  The plan writes one for a font under the OFL, the UFL, Apache-2.0, CC0, CC BY or CC BY-SA, and for another
  font only when the user says they hold a licence that allows it. The owner can make that stricter or
  looser.
- **Ported fonts in the font repository.** Ports of OFL fonts, corrected by hand and sewn out, could join
  StitchCraft's font repository under new names, as Ink/Stitch's library grew from such fonts.
- **The narrowest satin column in lettering.** Automatic digitizing runs a line narrower than 1 mm, and
  Ink/Stitch's small fonts sew columns about 0.5 mm wide. TS-15 sews both, and MC-10 chooses.
- **Raising P9.** The RFC's [P9](rfc-vectorcraft-abi-v2.md#p9-type-as-glyph-outlines) proposes that
  VectorCraft give plug-ins type as glyph outlines, which its plans don't cover. Without it, the exporter
  plug-in can't sew type in the type's own font, since it can't read font files. From M14.4 it sews type in
  an embroidery font built into it. Whether to raise P9 on VectorCraft's own
  repository, and when, is the owner's choice.

## Sources

- Ink/Stitch's tutorial [Fonts for Ink/Stitch](https://inkstitch.org/tutorials/font-creation/)
- Ink/Stitch's [font tools](https://inkstitch.org/docs/font-tools/)
- Ink/Stitch's [lettering](https://inkstitch.org/docs/lettering/)
- Ink/Stitch's [satin tools](https://inkstitch.org/docs/satin-tools/) and [stroke tools](https://inkstitch.org/docs/stroke-tools/)
- The page of Ink/Stitch's [Small Font and Medium Font](https://inkstitch.org/fonts/ink_stitch)
- Ink/Stitch's release notes for [v3.3.0](https://inkstitch.org/en/2026-07-31-v3.3.0)
- The font files of [inkstitch/embroidery-fonts](https://github.com/inkstitch/embroidery-fonts) at `c7e3a05`
- Wilcom's [Converting TrueType fonts to embroidery](https://docs.wilcom.com/embroiderystudio/28/en/OnlineHelp/Lettering/lettering_custom/lettering_custom-2.htm)
  and [Convert TrueType fonts](https://docs.wilcom.com/embroiderystudio/28/en/OnlineHelp/Lettering/lettering_custom/lettering_custom-4.htm)
- Wilcom's [Experiment with conversion settings](https://docs.wilcom.com/embroiderystudio/27/en/OnlineHelp/Management/custom_fonts/custom_fonts-4.htm)
  and [Refine turning stroke options](https://docs.wilcom.com/embroiderystudio/28/en/OnlineHelp/Management/custom_fonts/custom_fonts-5.htm)
- BERNINA's [Convert fonts to embroidery](https://softwarehelp.bernina.com/en/MainHelp/PART_Lettering/special_lettering/special_lettering-4.htm)
- Hatch's [lettering sizes](https://hatchembroidery.com/resources/blog/choosing-the-right-size-embroidery-lettering-for-your-project)
  and its [note on TrueType fonts](https://help.hatchembroidery.com/portal/en/kb/hatch/tech-talk/articles/what-should-i-know-about-hatch-fonts-truetype-fonts-and-third-party-fonts)
- Embird's [Font Engine](https://embird.net/font-engine) and its [parameters](https://www.embird.net/sw/embird/tutorial/feparam/feparam.htm)
- Machine Embroidery Geek on [converting TTF fonts](https://www.machineembroiderygeek.com/?p=19511) and on
  [BX fonts](https://www.machineembroiderygeek.com/what-are-bx-fonts-for-machine-embroidery/)
- A shop's page on [Embrilliance StitchArtist Level 3](https://www.mulqueen.com/shop/Embroidery-Supplies/Software/Embrilliance-Software/p/Embrilliance-StitchArtist-Level-3.htm)
- EduTech Wiki on [Stitch Era's lettering](https://edutechwiki.unige.ch/en/Stitch_Era_-_lettering)
- Impressions on [alphabet and font options](https://impressionsmagazine.com/process-technique/understanding-alphabet-and-font-options/16203/)
- The patents [US 6,934,599](https://patents.google.com/patent/US6934599) and [US 5,559,711](https://patents.google.com/patent/US5559711)
- D. Berio and others, [StrokeStyles](https://doc.gold.ac.uk/autograff/post/papers/strokestyles_2022/), ACM
  Transactions on Graphics (2022)
- E. Balashova and others, [Learning a stroke-based representation for fonts](https://cris.tau.ac.il/en/publications/learning-a-stroke-based-representation-for-fonts/),
  Computer Graphics Forum 38 (2019)
- The thesis *Automatic embroidery digitizing based on skeletonization and backpropagation neural network*,
  National Taiwan Normal University, record `087NTNU0395026` of Taiwan's thesis library. The page of it at
  UiTM's open-access library, cited here before, answers 404 since 2026-11-16.
- The crates' pages on crates.io on 2026-11-02, and the source of skrifa 0.47, read-fonts 0.44 and harfrust 0.13
- The [OFL](https://openfontlicense.org/open-font-license-official-text/), its pages on
  [Reserved Font Names](https://openfontlicense.org/ofl-reserved-font-names/) and on
  [webfonts](https://openfontlicense.org/webfonts-and-reserved-font-names/), and an
  [OFL FAQ](https://ctan.math.washington.edu/tex-archive/fonts/cm-unicode/doc/OFL-FAQ.txt)
- The [UFL 1.0](https://spdx.org/licenses/Ubuntu-font-1.0.html)
- [Rare Bird's desktop licence](https://fontspring.com/lic/rare-bird-font-foundry/desktop) and
  [KG Fonts' licences](https://kimberlygeswein.com//kg-font-licensing-information/)
- Google Fonts' [repository guide](https://googlefonts.github.io/gf-guide/googlefonts.html)
- Stroke widths and dots measured with fontTools on the OFL fonts that VectorCraft bundles, and satin widths
  measured on Ink/Stitch's font files
