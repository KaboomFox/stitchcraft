# Changelog

All notable changes are listed here, newest first. Golden-file changes must be listed with their reason.

## Unreleased

### In short

What a user can do with this version, before its first release. The entries below give every step.

- `stitch plan` writes PES and DST files from SVG files, Ink/Stitch's files and VectorCraft documents, in
  the stitch types of Ink/Stitch, with their lock stitches.
- `stitch plan` chooses the stitches of a VectorCraft document's shapes without settings, such as a
  picture traced in VectorCraft, and `--auto` does so for an SVG file, and `stitch plan picture.png` traces the picture with VectorCraft's command line first,
  a photo in 8 colours picked from it and a flat drawing in its own.
  `stitch expand` makes such a design the ordinary shapes it sews as, to edit one by one.
- `stitch lettering` sets text in Ink/Stitch's embroidery fonts, and in TrueType and OpenType font files.
- `stitch inspect`, `stitch preview` and `stitch convert` read, draw and convert machine files, and
  `stitch testsheet` writes the test sheets that the machine checkpoints sew.
- In VectorCraft, StitchCraft's live effects, filters and exporters sew a document as `stitch export` does.

### Added
- M17.10: StitchCraft Letters, a new generator in VectorCraft. It draws words as they sew while they are typed. A thread, 12 fonts and a bend are in its dialog (`REQ-VC-049`).
  `stitch lettering --bend 90` bends a text along an arc (`REQ-FONT-074`), `stitch names` takes it too, and the simple app has **Arched up** and **Arched down**. The plug-ins hold their fonts packed, which makes them smaller (`REQ-FONT-075`).
- M17.7: a hoop that isn't listed, by its size. `--profile brother-pe800-5x7@120x200` names one, StitchCraft Design Settings in VectorCraft has `my own size`
  among the hoops, and the simple app has **My hoop isn't here** (`REQ-PRF-006`, `REQ-VC-048`).
- M17.8: a new filter in VectorCraft, StitchCraft Satin Tools. It cuts satin columns where a line crosses them, and turns filled shapes into columns and columns into lines
  (`REQ-VC-047`, `REQ-SAT-041` to `REQ-SAT-043`).
- M16.19: the fabric's colour isn't sewn wherever a picture has it, such as black letters on a black cap (`REQ-AUTO-284`). `--fabric` names it (`REQ-CLI-084`), and
  so do StitchCraft Design Settings in VectorCraft and a press on the colour in the simple app.
- M17.11: `stitch` says about how many minutes a design sews and about how much of each thread it takes (`REQ-PLAN-011`), in its answers and reports. The time goes by the speed the
  machine's maker gives, which `stitch profiles` lists. The playback's
  page has both, from VectorCraft too, and the simple app shows them beside the design.
- M16.11: a basting line, a loose line round the design that sews first and holds the cloth (`REQ-BASTE-001`). `--baste` asks for it (`REQ-CLI-083`), the simple app has it as
  **Hold the cloth first**, and in VectorCraft it is a tick in StitchCraft Design Settings.
- M13.167: bits of hatching beside a letter no longer sew in the letter's colour, which hung white shreds on the words of a sign (`REQ-AUTO-287`).
  The ground under them shows.
- M13.165: on a machine that cuts its jump threads by itself, the letters of a picture's words have no thread between them (`REQ-AUTO-286`). Each letter
  ends far enough from where the next one starts for the machine to cut there. `SC-I0939` says what length to set on the machine.
- M13.166: the holes in a word of joined script are left open, also where no other word is near it (`REQ-AUTO-285`).
- M13.164: the holes in the letters of a word are left open alike, also in heavy letters and joined script (`REQ-AUTO-289`).
- M13.163: a colon or a dash with a space on each side is no longer lost from a picture's small words (`REQ-AUTO-255`).
- M13.162: a faint gloss or shade over a whole logo no longer sews as one solid area that hides the logo (`REQ-SVG-028`). `SC-W0802` says
  what is left out.
- M13.161: a shape of an SVG file sews with `--auto` as its mask shows it, where it sewed whole (`REQ-SVG-027`). 12 of 68 logos with
  masks sew that were larger than the hoop. A mask that fades is still not applied, and `SC-W0802` says so.
- M13.160: the thin outlines of an SVG file sew with `--auto`, where those of uneven width went into the areas beside them (`REQ-CLI-041`).
  `--set auto_fill_uneven=true` merges them as before.
- M13.159: a photo no longer comes to 9 thread changes by sewing a large area in a wrong colour, such as the white of a seal in black
  (`REQ-CLI-036`). It is laid in fewer colours, and each time a few small areas may still take a neighbour's thread.
- M13.158: a photo that still takes more than 9 thread changes in 7 colours is laid in 6 and then in 5 (`REQ-CLI-034`). All 103 photos of the test set
  sew within 9.
- M13.157: a photo of very many colours sews, where `stitch plan` ended with `SC-E0004`. The search for its colours takes the best it found when the work
  budget ends (`REQ-CLI-031`).
- M13.156: a hairline whose colour is too rare in a drawing to be sewn no longer leaves scraps of another colour along it. Its place goes to the areas
  beside it (`REQ-CLI-042`).
- M16.17: `stitch plan --sizes 40,60,80` makes a machine file for each size (`REQ-CLI-081`), each planned with the stitches it needs. The simple app has it as **Several
  sizes**, and an agent as `sizes` of the tool `plan`.
- M17.12: `stitch names` makes a machine file for each name of a list, alone, with a design or as a patch (`REQ-CLI-079`, `REQ-CLI-080`). It writes nothing until
  each of them fits the hoop, and `--fit` sets a name smaller that is too long. An agent has it as the tool `names`, and the simple app as **More names like this**.
  The circles or rectangles of a list are all one size (`REQ-CLI-082`), and `--patch` takes the least size of one as `least=90`.
- M16.8: `stitch` and the simple app take the HEIC files that an iPhone saves (`REQ-CLI-078`). macOS and Windows open them for `stitch`. A computer that
  can't says so, and what to do on the phone.
- M16.14: the simple app keeps what a person saves, and shows it on its first page under **Made before**. A press opens it as it was, to change it or to save it again.
- M17.9: a border makes a design a patch (`REQ-PATCH-001`, `REQ-PATCH-002`). `stitch plan --patch` has it follow the design or go round it as a circle
  or a rectangle (`REQ-CLI-074`). `stitch convert --patch` and `stitch join --patch` put it round a finished file, such as a picture with a name (`REQ-CLI-075`). In VectorCraft the new filter **StitchCraft Patch Border** draws it round the selection (`REQ-VC-046`). The
  simple app has the button **Make it a patch**.
- M17.9: a border sews an appliqué (`REQ-SAT-039`). Turn on **Appliqué** in StitchCraft Satin, or set `applique` in a file. The machine sews
  a line where the fabric goes, and stops. It sews the line again through the fabric, and stops for the cut. The border covers both.
- M11.3, for owners of a Husqvarna Viking or a PFAFF: VP3 files are written and read (`REQ-FMT-020`). The simple app opens them, and VectorCraft and
  the agent do too. A VP3 file has each thread's own colour and name.
- M11.2, for owners of a BERNINA or a Melco: EXP files are written and read (`REQ-FMT-019`). The simple app opens them, and VectorCraft and the
  agent do too. An EXP file has no colours, so the exporter in VectorCraft lists the threads in order.
- M16.12: the page that plays a design prints it at its real size (`REQ-RND-010`), to lay on the cloth. Its threads and its sewing time are on the print. The
  simple app opens it with **Print it at this size**. `stitch preview --title` names it.
- M16.13: the simple app plays a design stitch by stitch with **Watch it sew**. `stitch preview -o OUT.json` gives a program the numbers for it
  (`REQ-CLI-073`).
- M2.12: a design plays stitch by stitch before it sews (`REQ-RND-008`). `stitch preview FILE -o OUT.html` writes a page that opens in any browser
  without a network (`REQ-CLI-073`). An agent makes it with its tool `preview`, and VectorCraft exports it (`REQ-VC-045`). `--until N` draws a
  picture of the first N stitches (`REQ-RND-009`).
- M17.5: a satin column drawn in VectorCraft starts with the underlay that suits its width (`REQ-VC-044`), as an automatic one has it. It had
  none before. `underlay_by_width` does it in any design (`REQ-SAT-040`), and a design that doesn't set it sews as it did.
- M17.6: VectorCraft opens a bought design with every stitch it has (`REQ-VC-043`), as a document or beside a drawing. StitchCraft Embroidery Files,
  an importer, reads PES, PEC, DST and JEF files, from VectorCraft 0.25.
  - A manual stitch can keep every stitch of a finished design, however short (`keep_stitches`, `REQ-RUN-014`). Its knots are its shortest
    stitches, and they were left out before. The design also keeps the 0.1 mm grid of machine files (`REQ-FIN-004`).
  - The threads of a DST file come in 8 made-up colours (`REQ-FMT-018`). They were all black, in pictures and in a PES file made from one.
- M13.155: thin lines between 2 areas show. The outlines, rings and stripes of a badge, 0.15 to 0.8 mm wide, were almost covered when the areas beside them sewed
  later. Now those areas keep back from them (`REQ-AUTO-283`). A thin line in a JPEG file is no longer painted over because of a false one
  beside it (`REQ-CLI-042`). The golden files of the pear and the 4 dogs change, since they hold thin strokes too.
- M13.81: a line drawn with round ends sews round ends, where it sewed square ones. A satin column has the setting `round_ends`
  for it, which a person can also set on a column of their own (`REQ-SAT-038`, `REQ-AUTO-282`). Traced pictures sew as before.
  Golden file: `testsheets/TS-13C.pes`, whose face is drawn in lines, in 9,633 stitches for 9,638.
- M13.154: `stitch plan` of a picture takes a fifth less time where it is slowest, since its 2 plans are made at once on 2 cores.
  The designs are the same (`REQ-CLI-076`).
- M11.1, for owners of a Janome. Its home machines read JEF files, and StitchCraft now writes them for hoops of up to 200 × 200 mm (`REQ-FMT-017`). It reads them too. The simple
  app and the exporters in VectorCraft have it too, and the Janome Memory Craft 500E has a profile. No Janome has sewn one yet.
- M17.14: the plug-ins' download has the machine's threads as swatches for VectorCraft, and an export of a DST file there names the
  threads in the order the machine stops for them (`SC-I0825`, `REQ-VC-042`).
- M16.16: 39 more machines have profiles, with 87 hoops. They are of Baby Lock, BERNINA, Brother, Husqvarna Viking, Janome and PFAFF. Each names the maker's page its size is from
  (`REQ-PRF-005`). None has sewn for the project yet, and each says so. In the simple app a person picks the maker and then
  the machine by its name, and is told the smallest hoop their design fits. In VectorCraft the machine and its hoop are 2 menus, in place of one of profile ids (`REQ-VC-041`). The instructions of `stitch mcp` tell the agent to find out the machine before it plans. A profile in a report names its maker, and `stitch inspect` says the smallest hoop that holds a design in place of every profile.
- M13.153: `stitch plan` takes a fifth less time over a picture, and over a third less where it took longest. The designs are the same
  (`REQ-AUTO-274`).
- M13.152: a letter that pokes out of a text marker sews once. It was sewn as it was traced and in the font as well, where the marker
  was drawn a little tight (`REQ-AUTO-063`).
- M13.151: small words of a picture sew in Glacial Tiny, a font for capital letters from 2.8 to 8.4 mm, now built into the plug-ins. A
  marked word whose font is too wide for its place even at its smallest is set in the next that fits. A bold text object 4 to
  12 mm in font size sews in Glacial Tiny, where it sewed in Small Font (`REQ-AUTO-081`, `REQ-AUTO-082`, `REQ-FONT-022`).
- M16.9: in the simple app a person presses a spool and picks another of the machine's threads. `stitch plan`, `stitch lettering` and
  `stitch convert` have `--thread` for it, which moves no stitch (`REQ-CLI-068`), and `stitch convert` has `--preview`.
- M13.150: a word of a picture that is sewn in a font stays in its place. A font wider than the picture's letters is set smaller until the
  word fits, where it ran past both ends, off the edge of a badge (`REQ-AUTO-064`).
- M17.10, its list of fonts: the dialog of StitchCraft Lettering has the 12 fonts to choose from. **Another font** takes a name, as
  **Font** did, and a document made before sews as it did (`REQ-VC-040`).
- M13.146: `stitch plan --style patch` sews a photo of a sewn patch in the few threads the patch was sewn in. It tells light and shade
  from thread and leaves out the table round the patch ([how](docs/src/user/how-to/sew-a-photo.md#a-photo-of-a-patch), `REQ-CLI-059`,
  `REQ-CLI-060`, `REQ-CLI-061`).
- M16.5: the simple app sews a name. A person types it, sees it sewn in 8 letterings at once and presses one. `stitch lettering` has
  `--fit`, which makes a text too large for the hoop smaller, and `--turn` (`REQ-FONT-072`), and its report says the letters' height
  and the heights the font sews at. The app's installers bring the fonts.
- M6.20: the browser demo's editor is VectorCraft 0.27.0, the web editor VectorCraft publishes with its release, checked against
  its SHA-256. It stayed at 0.24.1 before. Its module is published packed, and the page unpacks it as it arrives
  ([browser distribution](docs/src/design/vectorcraft-integration.md#browser-distribution)).
- M13.149: areas of a drawing that touch sew their rows at angles 30 degrees or more apart, so 2 areas of like colour are told apart.
  Letters and thin lines keep their rows, and so do photos. `--set auto_turn_fills=false` sews every fill level, as before
  (`REQ-AUTO-280`, `REQ-AUTO-281`, `SC-I0937`).
  Golden files: `testsheets/TS-13A.pes` to `TS-13D.pes` change, since the digitized halves' fills that touch are turned apart. TS-13A
  sews 23,804 stitches for 23,634, TS-13B 14,520 for 14,342, TS-13C 9,638 for 9,633 and TS-13D 19,527 for 19,518.
  The traced pear changes too, whose 3 greens touch.
- M13.144: a flat drawing with 2 yellows or 2 blacks that look the same in thread sews them in one, and needs a spool less.
  `--keep-colour` with one of them keeps both (`REQ-CLI-058`).
- M13.141: the plain paper round a photographed patch is left out when the patch fills the picture to its sides and the paper
  shows only in the corners (`REQ-CLI-047`).
- M13.131: `stitch` no longer takes a logo with grain for a photo. Programs that make pictures leave such noise, and so do scans. It is taken off, and the
  logo is traced in its own few colours. `SC-I1220` says so (`REQ-CLI-070`, [grain in a drawing](docs/src/design/image-to-embroidery.md#grain-in-a-drawing)).
- M16.4: `stitch plan --size` sews a drawing at another size too, `--size hoop` as large as the hoop holds, and `--turn` turns the
  design in the hoop (`REQ-CLI-056`, `REQ-CLI-057`). The simple app offers both for every design.
- M16.2: the simple app has a disk to install from on macOS and a setup program on Windows. The `installer` workflow makes both.
  They hold `stitch` and VectorCraft's command line, and aren't signed yet.
- M16.1: a simple app, `app/`, for people who don't get on well with computers. It opens a picture or one
  of our designs, shows it sewn as large as the window, and saves it to a USB stick ([ADR-0022](docs/src/design/adr/0022-a-simple-app-around-the-command-line.md)). It runs
  `stitch`, whose reports now give each thread's colour in words too.
- M2.18: an extension that adds `stitch mcp` to Claude's desktop app, one file for macOS and one for Windows, built by
  `cargo xtask extension` and the `extension` workflow. It asks for 2 folders and has VectorCraft's command line inside,
  which traces pictures. The server's new tool `folders` lists the designs an agent may read (`REQ-CLI-055`).
- M2.13: `stitch mcp` serves an AI agent over the Model Context Protocol (`REQ-CLI-052` to `REQ-CLI-054`). Its tools are
  `stitch`'s commands, and an answer has the command's report and a picture of the stitches. The agent reads and
  writes only in the folders named when it is started, and can't choose a program to run.
- M2.10: `stitch describe` says what `stitch` can do, as JSON, for a program or an agent that drives it (`REQ-CLI-050`):
  its commands with their arguments, its exit statuses, the embroidery parameters, the diagnostics and the machine
  profiles, each from the registry the program goes by. `stitch --help` lists the exit statuses one to a line.
  Every other command takes `--report OUT.json` (`REQ-CLI-051`), which `stitch plan`, `stitch inspect` and `stitch font sample`
  had. When a design or a file has errors, the report says why, also for a file `stitch inspect` can't read.
- M13.140: a PES file names each thread by a Brother colour that looks more like it (`REQ-THREAD-002`,
  [design](docs/src/design/data-model.md#threads-and-palettes)). Dark reds are no longer named by fuchsias, and pure
  blue no longer by Purple, and the thread that sews most goes first where 2 want one name. On 108 pictures the stitching named by a
  clearly other hue falls from 6.9 % to 0.9 %. The stitches stay the same. New: `Palette::assign_plan`, which weighs the
  threads of a plan. Golden files: `plans/patch.pes` and `plans/strokes.pes`, whose thread names change and nothing else.
- M13.142: the letters of a picture's words up to 3.4 mm high sew as lines of thread along the middle of their strokes, and
  `SC-I0935` says so (`REQ-AUTO-276`, `auto_line_letters_mm`). The rows of taller small letters lean with slanted strokes
  (`REQ-AUTO-275`).
- M13.143: small letters drawn in 2 shades of a colour sew whole. An example is blue letters with a dark blue line round them. They take the
  shade that stands out most, and `SC-I0936` says so (`REQ-AUTO-277`, `auto_whole_letters`). Scraps of them were lost before.
- M13.147: the threads between the letters of a word in a picture follow the line the word stands on, round a badge and across a word
  space, in place of the lowest places on the page (`REQ-AUTO-279`).
- M13.145: in a flat drawing, letters up to 5 mm high with a thin line round them sew without that line. It closed their openings
  (`REQ-AUTO-278`, [design](docs/src/design/image-to-embroidery.md#the-smallest-letters-sew-without-the-line-round-them)).
- M13.139: eyes, noses and marks of a picture sew before the area round them where that hides loose thread
  ([design](docs/src/design/image-to-embroidery.md#details-sewn-first), `REQ-AUTO-274`). `stitch plan` plans a picture both ways and
  keeps the plan that shows less, when each thread still shows where it did, and `SC-I0934` says so. Of 108 pictures 17 change.
  Small letters and thin lines stay on top. The new setting `auto_details_first` does the same for a document.
- M13.132: fewer jump threads show ([design](docs/src/design/image-to-embroidery.md#runs-in-place-of-jumps), `REQ-AUTO-053`). Where
  nothing sewn later hides a way from one shape to the next, and the jump thread would lie on another colour or on bare fabric, the
  needle now goes round on stitches of its own colour. On 70 pictures 17,267 mm of loose thread shows for 17,758, and none is worse.
  Golden files: `TS-13B.pes` changes, as 9 of its jump threads become such runs. It sews 14,342 stitches for 14,353.
  `conformance/golden/pictures/dog-running-9.pes` changes too: a white thread that crossed the dog's dark nose goes round it on the
  white fur. The search takes up to 3.3 % more work on the pictures of the performance budget, and TS-13D's record goes up 2.3 %.
- M13.137: a shape sews as wide as it is drawn ([design](docs/src/design/image-to-embroidery.md#the-sewn-edge), `REQ-AUTO-270` to
  `REQ-AUTO-273`, `REQ-FILL-TAT-027`). Rows, satin columns and lines each had a margin of their own, and with half a thread more
  everything sewed 0.4 to 1.2 mm wider than drawn. The thread of every shape now ends 0.1 mm past its edge. Of 330 logos and
  drawings 294 sew nearer to their picture and none farther. Gaps 0.5 to 1 mm wide keep 68 % of their cloth for 55 %, and 440 holes and
  gaps close for 741. Bold letters and areas of several parts get a run round their edge inside the fill, by a new setting of the tatami fill,
  `edge_run`. `auto_extra_width_mm`, 0.1 mm, takes the place of `auto_pull_compensation_mm`, which is still read, and
  `SC-W0107` says so. On the 24 drawings of the likeness gate 4 holes sew shut for 21, and 25 mm² of thread lies past the edges for 655. `open_gaps_mm` is gone, since rows no longer reach into a gap. Photos sew as before. This gets worse: there
  is less to spare for a stronger pull of the cloth, and `SC-W0913` warns of crowded needle points on 93 of the 330 for 50.
  Golden files: `TS-13A.pes` to `TS-13E.pes` change, as the shapes of these sheets sew as wide as drawn. The sheets are up to 0.8 mm
  smaller and sew 23,634, 14,353, 9,633, 19,518 and 5,886 stitches. The 5 files of `conformance/golden/pictures/` change too, the pear and
  the 4 traced dogs: their shapes sew as wide as drawn.
- M13.138: a coloured ground sews ([design](docs/src/design/image-to-embroidery.md#a-coloured-ground), `REQ-AUTO-009`,
  `REQ-AUTO-264`, `REQ-AUTO-269`). A logo on a blue square lost the square, and its letters lay on bare cloth. Now only
  white, cream and light grey grounds are left out as paper. Creams from eggshell to champagne count as paper, which they didn't
  round a patch. For white on black on a black shirt, the new value `any` of `auto_paper` leaves out a ground of any colour, in
  the photo style too. `SC-I0933` names the ground's colour and that choice. A design with a coloured ground takes about 71 %
  more stitches.
- M13.130: `cargo xtask likeness` sews 24 drawings of our own and compares the thread with each
  ([design](docs/src/design/likeness-gate.md)). It counts lost parts, shut holes, bare grounds and parts in another
  colour, and measures thread on paper, bare fabric, wrong colours, closed gaps, and thick and toothed edges. Each number has a
  record in `conformance/likeness.toml` that only goes down, and one that gets worse fails CI, which keeps a picture of the
  drawing, the thread and the faults. The records start from what is sewn today, known faults among it, and no stitch changes.
- M13.129: a logo's plain paper is left out wherever the tracer drew it
  ([design](docs/src/design/image-to-embroidery.md#the-paper-round-a-picture), `REQ-AUTO-264` to `REQ-AUTO-268`, `REQ-CLI-049`).
  A JPEG file of a patch sewed a white square behind it, and a white patch in each o. Of 319 such files the paper sews on 16 for 273,
  13 of them white that a drawn ring encloses, which is meant to sew. They take 22 % fewer stitches and 30 % fewer jumps. The hole
  of a letter on a coloured ground is now sewn with that ground, so PNG files have 28 % fewer jumps too. The thin white rims that a JPEG file leaves round the drawing on
  cream paper go too. A new setting, `auto_paper`: `inside`
  leaves out the white inside outlines as well, and `lowest` looks for no paper, as before. `stitch plan` sets that for a picture with
  a see-through edge. 2 things get worse. A picture whose white bars run up to 2 of its sides loses them.
  59 bold round letters on a ground, on 50 of 548 plans, lose the outline round them and about half of their hole.
- M13.127: a drawing's lines sew clean ([design](docs/src/design/image-to-embroidery.md#lines-sew-clean), `REQ-AUTO-258` to
  `REQ-AUTO-261`). People draw lines that other shapes hide, and each sewed under the line on top, which came out ragged.
  A line now sews only where it shows, and once where it goes back over itself. A border in a fill's own colour is part of the fill, a
  fill lies 0.6 mm under a line's edge, and a line sews at most 0.15 mm wider on each side than it is drawn. On 60
  drawings 90 mm large planning takes 106 mm of satin off the top where it took 8,678, and none sews over 4 fills where 9 did. 6 more
  jumps of 3 mm or longer are sewn, 261 for 255. A new setting, `auto_clean_lines`, on by default; off sews
  as before. Golden file: `testsheets/TS-13C.pes`, whose drawn lines sew slimmer, in 9,796 stitches
  for 10,052.
- M8.15: an SVG file's dashes, see-through paints, gradients and markers sew as a browser shows them
  ([what sews](docs/src/user/reference/svg-features.md), [design](docs/src/design/svg-input.md#paints-and-lines-of-an-automatic-element),
  `REQ-SVG-018` to `REQ-SVG-026`). With `--auto` a dashed line sews its dashes, where it sewed solid without a word. A
  see-through shape sews in the colour it shows over what is beneath it, where it sewed in its full colour. A gradient sews in
  the colour it shows on average, where a fade from white to green sewed white. Arrowheads sew, and a stroke of no width doesn't.
  Colours worked out a shade apart share a thread. This gets worse: a sun drawn as the bright middle of a gradient
  disappears in the average colour of its glow.
  A shape with Ink/Stitch's settings, and any shape without `--auto`, sews as before, and `SC-W0802` now says what the drawing
  shows otherwise. For every shape, a nested `<svg>`, a `transform` in a style and `transform-origin` place what they hold.
  A `<switch>` draws the child that a browser set to English shows. Blend modes are named. Of 342 sample drawings 75 change. The golden files stay as they were.
- M13.126: the thin letters of a picture and the dots of its letters are sewn
  ([design](docs/src/design/image-to-embroidery.md#thin-letters-and-the-dots-of-letters), `REQ-AUTO-255` to `REQ-AUTO-257`).
  A light I and the dot of an i are smaller than the smallest area, so they merged into the ground or were left out. A
  speck that stands in a word, or beside a letter of one, is now kept. It sews right before its letter, and the thread
  reaches it up the letter's stem. On 40 pages of small words 526 of 3,072 letters and dots were lost, and now 42. Of the dots of 229
  clean logos 77 were lost, and now 1. More threads lie between the letters of small pages, 2,061 for 1,799, because more letters sew.
  A new setting of automatic digitizing, `auto_keep_letters`, on by default; off sews as before, byte for byte. The golden
  files stay as they were.
- M13.125: 2 borders of a patch that touch sew thinner at their corners
  ([design](docs/src/design/image-to-embroidery.md#the-ground-under-frames-that-touch), `REQ-AUTO-254`). Both borders and
  the ground lay on each other there. The ground now reaches 0.4 mm under such a border, its pull compensation, and not
  its overlap of 1 mm. Read finely, 26 of 326 plans pass 4 fills somewhere for 72, and of 60 at sizes from 25 mm to the hoop none
  passes 4 by planning's own measure where one did. 129 plans change. Judged blind, 125 look the same, 3 better and 1 worse. 28 more
  moves of 3 mm or longer are sewn. A border that doesn't touch another keeps the 1 mm under it. `auto_column_overlap_mm=1` sews as before. The golden files stay as they were.
- M13.120: a photo given to `stitch plan` without a style sews as with `--style photo`
  ([design](docs/src/design/image-to-embroidery.md#a-photo-recognized-without-a-style), `REQ-CLI-046` to `REQ-CLI-048`). It was laid as a photo and
  then planned as a logo. So 43 of 122 photos lost their largest area, such as a night sky or a dog's dark head. On a spot 44 sewed over 4
  fills. Now 2 leave out an area, both of them white paper, and none sews over 4. `SC-I1216` says so, and
  `--style logo` chooses otherwise. The plain white paper round a thing is left out with its shadows (`SC-I1217`), and `--style photo` sews
  it. Fur, leaves and stone also tell a photo that passed for a drawing. A plan takes 12.4 seconds of processor time on
  average where it took 7.1. Snow now sews, and so does a pale pavement from 90 mm on.
- M13.122: letters are joined at their foot
  ([in a picture](docs/src/design/image-to-embroidery.md#letters-joined-at-their-foot),
  [in a font file's text](docs/src/design/fonts.md#letters-joined-at-their-foot), `REQ-AUTO-253`, `REQ-FONT-071`). A machine
  that cuts no jump leaves a thread between 2 letters, and at half their height it reads as a line struck through the
  word. Letters up to 2.5 mm apart are now joined by a sewn thread at their foot. In the text of a font file a word space
  is jumped from foot to foot, and the dot of an i is reached up its stem. 15 words sew 1.2 jumps each where they sewed
  3.9, and 109 logos 556 for 697. A new setting of automatic digitizing, `auto_join_letters`, on by default; off sews as
  before, byte for byte. 2 golden files change, `pictures/dog-on-turf-6.pes` and `pictures/dog-on-turf-9.pes`: a few scraps
  of one thread on these traced photos pass for a word, as in M13.117, and are joined, in 6 stitches fewer each. Their
  thickest spots stay the same.
- M13.121: the borders of patches and badges sew as satin
  ([design](docs/src/design/image-to-embroidery.md#frames-sew-as-satin), `REQ-AUTO-250` to `REQ-AUTO-252`). A traced border
  sewed as level rows, with stairs wherever it slants or bends. A ring 0.8 to 5.5 mm wide round a room of 15 mm or more now
  sews as one satin column with mitred corners. On 106 pictures looked at side by side the satin is better on 92, level on
  14 and worse on none. The thread lies thicker along the borders' edges, 3.9 fills at
  the median for 3.2. Of 326 plans none passes 4 that didn't before, and of 60 at other sizes one does, a patch of 35 mm with 4.2. A frame that scraps of a JPEG file lie along keeps
  its rows, and `SC-I0932` says why. A new setting of automatic digitizing, `auto_satin_frames`, on by default; off sews
  as before, byte for byte. The golden files stay as they were.
- M13.115: a photo given without a style is laid as a photo when it only passes for a flat drawing
  ([design](docs/src/design/image-to-embroidery.md#a-photo-that-passes-for-a-drawing), `REQ-CLI-045`). A dark tree before a white sky has a
  drawing's flat pixels, and was traced leaf by leaf. Now a picture that falls into more than 9,000 pieces is no
  drawing, and `SC-I1208` says so and how to say otherwise with `--style logo`. Of 6 large photos `main` planned 2, in 4 and 6 minutes, and ended with an error on
  the others. Each now takes 9 to 18 seconds. Pictures of drawings are traced as before, byte for byte.
- M13.118: in a photo the subject gets its share of the threads
  ([design](docs/src/design/image-to-embroidery.md#a-photo-in-its-own-colours), `REQ-CLI-043`, `REQ-CLI-044`). With
  `--style photo` a photo is laid a second time in favour of its subject, which counts 4 times as much as the
  background. In that picture small clear spots, such as eyes, are dearer to lose. It sews where no part gets a far
  worse colour and the subject's spots show better, and `SC-I1214` says so. Otherwise the photo sews as before, byte for
  byte. On 40 photos of pets that nobody had looked at, 28 change: blind, 15 are better, 2 worse and 11 alike, and none has
  fewer eyes. It costs 11 % more thread cuts, 411 MB of memory for the models, and at 90 mm 13 seconds of processor time
  where a plan took 8. `SC-I1215` says when no subject was found. A light animal on a ground of nearly its own colour can
  lose its outline, and the eyes of very dark dogs stay lost. The models that find the subject are built into `stitch`, so
  nothing is downloaded.
- M13.117: small words read as words
  ([design](docs/src/design/image-to-embroidery.md#the-openings-of-small-letters), `REQ-AUTO-249`, `REQ-FILL-TAT-026`). Level
  rows closed the gaps between small letters and the holes in them. Where upright rows keep more of the openings under
  1 mm, the letters of a word sew upright rows, all together, leave 0.2 mm of cloth in the gaps they end on, and are
  joined at their foot. A program that recognizes text reads 86 % of 680 small words, 76 before. A new
  setting of automatic digitizing, `auto_open_letters`, on by default; off sews as before, byte for byte. A tatami
  fill has the setting `open_gaps_mm`, 0 by default. 2 golden files change, `pictures/dog-running-6.pes` and
  `pictures/dog-on-turf-6.pes`: the scraps of one thread on these traced photos pass for words, and sew upright rows.
  Their thickest spots stay the same.
- M13.116: the small letters of a logo given as a PNG or JPEG file sew, each of them
  ([design](docs/src/design/image-to-embroidery.md#a-drawing-in-its-own-colours), `REQ-CLI-041`, `REQ-CLI-042`). They went
  missing one by one, merged into their ground as a photo's shading is. Of 4,935 letters in 326 pictures 408 were lost,
  and 22 are now. A flat drawing's thin parts sew as they are drawn, unless a style or `--set auto_fill_uneven=true` asks otherwise. The
  thin rims that a soft edge draws in a third colour are painted over before the trace.
- M13.119: the models of the subject cut-out come with StitchCraft
  ([ADR-0019](docs/src/design/adr/0019-subject-cut-out-before-tracing.md), `REQ-CLI-016`). `stitch plan --subject` and
  `stitch cutout` work offline from the first use, and there is nothing to download. The 3 files are committed in
  a package of their own, `stitchcraft-cutout-models`, and built into `stitch`. A clone downloads 42 MB more and is 49 MB
  bigger on disk, and `stitch` grows from 41.8 to 90.6 MB. Commands that cut nothing out start as fast as before. A build without the cut-out, the browser demo and the plug-ins don't have them.
  `STITCHCRAFT_MODELS` and the folder `stitchcraft/models` in the cache folder are no longer read, and can be
  deleted. `SC-E1201` is retired. The workflow `models.yml` no longer publishes a release, and compares the committed
  files with their authors' own.
- M13.107: a logo or another flat drawing given as a PNG or JPEG file sews in the colours it is drawn in
  ([design](docs/src/design/image-to-embroidery.md#a-drawing-in-its-own-colours), `REQ-CLI-038` to `REQ-CLI-040`).
  Traced in the machine's 61 threads, a dark brown turned pink and a navy near black. On 326 pictures of 109
  drawings the sewn picture's mean distance to the drawing fell from 25.2 to 5.0, and each came nearer. `SC-I1213`
  lists the colours, each with the machine's thread nearest it. `--colours`, `--keep-colour` and `--drop-colour` choose
  among the drawing's own, and it is traced once.
- M13.114: a photo sews thinner ([design](docs/src/design/image-to-embroidery.md#a-photos-turns-ordered-whole)). A photo
  with a spot above 3.75 fills is planned again, up to 6 times, where 4 was the limit (`REQ-AUTO-248`). Near its thick spots
  areas lie half as far under each other, then a quarter, then not at all, and spots that turn up on the way are cured
  too (`REQ-AUTO-244`). The order of its threads stays. On 363 plans of photos 6 sewed above 4 fills, and none does. A plan
  again takes a third to a half of the time it took. One of more than 60,000 stitches that sews 4 fills or less is planned
  again twice at the most (`REQ-AUTO-245`). Traced photos whose thickest spot sewed 3.75 fills or less sew as before.
- M13.113: with `--style photo` a picture is always laid as a photo
  ([design](docs/src/design/image-to-embroidery.md#a-photo-in-its-own-colours), `REQ-CLI-037`). Of 48 large photos 6 were
  taken for flat drawings and traced in up to 28,633 shapes, and 3 weren't planned after 400 seconds. `SC-I1208` says
  when the picture's pixels are a drawing's. Flattening the layers of a design has a bound for all its areas together,
  and `SC-I0908` says when it was reached (`REQ-AUTO-247`).
- M13.112: a photo over 9 thread changes keeps its 8 colours
  ([design](docs/src/design/image-to-embroidery.md#a-photo-in-its-own-colours)). In the `photo` style the cheapest areas
  take the thread of a neighbour they overlap until the photo sews in 9 changes, and `SC-I1212` says how many
  (`REQ-CLI-036`). What stands out in the photo keeps its thread. Before, such a photo was laid again more simply, and 14
  of 17 lost a colour, as the pink of a pet's ears. It is still laid again where no small areas bring it to 9.
- M13.110: photos keep their fine detail ([design](docs/src/design/image-to-embroidery.md#a-photo-in-its-own-colours)). A
  photo's 8 colours are picked together over every pixel, with more weight on what stands out (`REQ-CLI-031`). It is laid
  at 8 pixels to the millimetre, and a small patch joins a neighbour only below a price that follows the photo's contrast
  (`REQ-CLI-032`). 2 small parts that look alike, such as an animal's eyes, take one thread, and a lost one
  comes back (`REQ-CLI-033`). A photo planned with more than 9 thread changes is laid again more simply, and
  `SC-I1210` says so (`REQ-CLI-034`). On 73 photos sewn, fine detail is better on 61 and worse on none,
  and on 67 held out on 60 and on none. The colours seen from half a metre are 0.5 to 0.7 further off in the picked
  colours, and up to 0.6 in the nearest real threads.
  Where thin shapes stack above 4 fills in every order, they reach less far under each other near that spot
  (`REQ-AUTO-244`). Of 160 photos 1 sews above 4 fills, where 7 would. A design of more than 40,000 stitches is planned
  again 3 times at the most (`REQ-AUTO-245`).
  A photo is planned at every size that fits the hoop, with or without `--size`. Sewn larger than 250 cm² it is laid
  coarser, and `SC-I1211` says so (`REQ-CLI-035`).
  Of 61 faces 37 look better and 5 worse. The [how-to](docs/src/user/how-to/sew-a-photo.md) says how large a face must be.
- M13.108: a photo's turns ordered whole ([design](docs/src/design/image-to-embroidery.md#a-photos-turns-ordered-whole)).
  In the `photo` style the shapes that a thread sews one after another are put in order together, by the gaps
  between their outlines, with the runs hidden under later shapes known (`REQ-AUTO-240`, `REQ-AUTO-241`). On 73
  traced photos 39 % fewer loose threads are left to cut. A fill that crosses its own narrow neck too often sews from
  another start to another end (`REQ-AUTO-242`), and a photo above the thickness limit is planned again with less of
  the new order (`REQ-AUTO-243`). The new setting `auto_tour` turns it off. Designs in the `logo` style or without a
  style sew as before.
- M13.106: a photo in 8 threads of its own ([how](docs/src/user/how-to/sew-a-photo.md),
  [design](docs/src/design/image-to-embroidery.md#a-photo-in-its-own-colours)). `stitch plan photo.jpg` picks 8
  colours from the photo, lays it flat in them and has VectorCraft trace that picture in exactly those colours, in
  place of the machine's 61 threads (`REQ-CLI-028`, `REQ-CLI-031`, `SC-I1208`). `--colours` asks for another count, and
  `--keep-colour` and `--drop-colour` pick from the machine's threads (`REQ-CLI-030`). A flat drawing, such as a logo,
  is traced as before (`REQ-CLI-029`). Lists of threads say each colour in plain words (`REQ-THREAD-004`), and a
  PES file no longer names a grey thread by a vivid entry (`REQ-THREAD-002`). `SC-W0607` says that the machine's
  screen shows another colour, and no longer that the preview does. On 350 photos the mean distance from the
  photo falls from 19.5 to 9.9.
- M13.97: letters and narrow parts sew as rows ([automatic digitizing](docs/src/design/image-to-embroidery.md#narrow-parts-sew-as-rows),
  [fonts](docs/src/design/fonts.md#letters-as-rows)). A new setting of automatic digitizing, `auto_narrow_rows`, on by
  default, sews every part that the rules would sew as satin columns or a running stitch, a glyph's included, as
  rows of a plain tatami fill (`REQ-AUTO-226`). Each connected piece, a letter or a dot, is a fill of its own, sewn
  nearest next and reaching under none of the others (`REQ-AUTO-227`). Each row runs 0.2 mm past the edge at each
  end, and the piece sews only its rows (`REQ-AUTO-228`). Off, the parts sew as before, and a shape
  that names its stitch with `auto_stitch` sews as named. `REQ-FONT-068`, small letters as rows, is now what a text
  sews with the setting off. On the design sets of logos, text and patches the thickest spot falls from 3.19 to
  2.59, 3.00 to 2.04 and 3.70 to 3.26 fills at the median, and threads to cut from 19 to 7, 11 to 7 and 18 to 6.
  The TS-13 sheets and the cases that measure the traced pear and dogs keep their satin columns with the setting
  off. Golden files moved: `conformance/golden/pictures/` for the pear and the 4 traced dogs, exported with the
  default, whose narrow parts now sew as rows. The TS-13 sheets' golden files stay as they were. Docs pictures moved:
  the automatic digitizing pages' emblem, rules, widths, parts, pear, dog and landscape, the brush tail and the
  font sample, all sewing their narrow parts as rows; new `auto-rows` and `letters-rows`.
- M13.83: an automatic column starts at the nearer end ([automatic digitizing](docs/src/design/image-to-embroidery.md#a-columns-nearer-end),
  [satin](docs/src/design/algorithms/satin.md#sewn-from-its-end)). A satin column's new setting `sewn_from_end`,
  StitchCraft's own and off by default, sews the column from its end with the needle points it lays from its
  start, its underlay and ties included (`REQ-SAT-034`). The order of automatic digitizing chooses, for each
  open column that digitizing made and each glyph's, which end it starts at and which rail it starts on,
  weighed over each run of columns (`REQ-AUTO-223`), and `SC-I0929` says where its work budget ran out. The
  sun's rays travel 77.3 mm where they travelled 148.7, TS-13B's digitized half leaves 40 jump threads where
  it left 47, and the sample text in a sans serif at 8 mm leaves 24 where it left 23. Golden files moved:
  TS-13B, TS-13C and TS-13D, whose digitized halves sew their columns from other ends, the 5 traced pictures
  of the perf job, and the docs' fixtures `small-letters.pes`, `small-letters-shapes.pes` and `glyphs-cut.svg`.
  The routing picture `glyphs-routed.svg` shows 2 Hs of the letters font in place of the word font's ELL,
  whose glyphs no longer jump inside them.
- M15.6: ends and serifs ([fonts](docs/src/design/fonts.md#ends-and-serifs)). A glyph's stroke cut on a
  slant more than 20° and no more than 55° from square ends flat along its cut, its stitches turning to meet it
  (`REQ-FONT-065`). Over the corpus at capitals 6, 8 and 16 mm, measured with the hole cut of M15.22 that
  this step left out, filled parts fall from 979, 1,294 and
  2,690 to 948, 1,186 and 2,508, and `SC-W1128` from 386, 572 and 869 to 332, 488 and 706. The level cuts of
  slanted strokes end flat too: a case's X reads 2.696 fills where it read 2.61. Slab serifs (M15.21) and the
  hole cut (M15.22) were measured and left out.
- M15.19: an even zigzag, on request ([satin](docs/src/design/algorithms/satin.md#even-zigzag), [fonts](docs/src/design/fonts.md#thin-strokes-and-small-letters)).
  A satin column's new setting `even_zigzag`, StitchCraft's own and off by default, sews every stitch over and
  back slanted half a step, the whole column divided into equal steps measured across it, with a stitch
  straight across each end of an open column and none on a ring (`REQ-SAT-033`). Automatic digitizing turns it
  on for rings narrower than `auto_even_zigzag_below_mm`, 0 by default, and for open columns too with
  `auto_even_zigzag_open` (`REQ-AUTO-219`). `stitch lettering --set KEY=VALUE` sets a rule on a font file's
  glyphs. A ring 1.5 mm wide reads 2.27 fills at its thickest against 3.20, but sewn so it jumps more. No
  design sews otherwise by default, and no golden file changed.
- M15.7: thin strokes and small letters ([fonts](docs/src/design/fonts.md#thin-strokes-and-small-letters)). A
  glyph of a font file sews its satin columns with pull compensation of a tenth of their width, at most
  `auto_pull_compensation_mm` and at least 0.1 mm, and with wider spacing and no underlay when narrow
  (`REQ-FONT-058`, `REQ-FONT-059`). A text sews its strokes as columns or runs whole, by its median stroke against
  the new setting `auto_min_lettering_column_mm`, 0.8 mm (`REQ-FONT-060`, `SC-W1133`). A narrow column is
  widened to it, but a hairline sews as a picture's column does. Pull compensation is cut back beside a
  counter or a near stroke (`REQ-FONT-061`, `SC-W1134`). A glyph's part is no longer filled for uneven width
  (`REQ-FONT-063`). A text whose satin thread crowds by half or more keeps a picture's digitizing, as does a
  glyph at the warning's limit that reads lower that way (`REQ-FONT-064`, `REQ-FONT-062`, `SC-W1135`). On 13
  fonts, 124 glyphs no longer sew 4 fills. The docs' fixtures `glyphs-cut.svg` and `glyphs-routed.svg` and
  the pictures `glyphs-cut`, `glyphs-sewn`, `glyphs-routed` and `font-sample` changed with the rules: the
  word ELL at 6 mm and the sample's glyphs at 6 mm now sew as satin. No golden file changed.
- M15.8: routing inside a glyph ([fonts](docs/src/design/fonts.md#routing-inside-a-glyph)). A glyph of a
  font file is routed once, alone in its frame: in each connected part of it, its columns and lines are joined
  by runs inside the part and given to the engine's one routing function without trims (`REQ-FONT-050`). Each
  piece the route adds is measured on 25 grids shared with the digitized glyph, laid from its pen point, and
  left out when it brings a spot up to the cap or raises one there (`REQ-FONT-051`), or when it comes within
  1 mm of the outline past the pen point or the advance (`REQ-FONT-055`). `SC-W1131` names the glyph. A route
  is kept only when it jumps fewer times and reads at most as thick on every grid (`REQ-FONT-052`). The glyph sews
  the same wherever it stands (`REQ-FONT-053`), and a mark apart from its letter keeps its locked jump
  (`REQ-FONT-054`). `auto_glyph_route`, on by default, turns it off. On 13 fonts the jumps inside the glyphs
  alone fall from 634 to 369 at 6 mm and from 3,108 to 2,165 at 25 mm. Planning a line takes 1.43 times as
  long at 6 mm and 2.25 times at 25 mm. The golden files stay as they were.
- M15.15: a glyph of a font file sews the same wherever it stands
  ([fonts](docs/src/design/fonts.md#a-glyph-sews-the-same-wherever-it-stands)). Each glyph stands in a frame of
  its own, `Frame` on `Lettered::Glyph`, at its pen point with its x along its baseline. The frame stores the
  outline lettering made in it, exactly. Each distinct glyph is digitized once and alone from that outline, and
  every glyph like it takes its elements, moved rigidly. Planning generates them in the frame. A fill's rows
  then hang on the glyph, and the same glyph sews the same stitches at 2 places, turned and alone
  (`REQ-FONT-047`). A glyph's base layer is decided by its own parts, and a wide neighbour no longer takes its
  fill's underlay (`REQ-FONT-048`). A text digitizes each distinct glyph once (`REQ-FONT-049`). `REQ-AUTO-217`,
  the base layer's own fault, is planned for M13.76 with its failing case. Measured over 13 font files at
  capitals 6 and 25 mm, each glyph alone sews as before, all 2,444. The 41-character line's thickest spot is
  3.25 and 3.9999 fills (3.32 and 3.99 before), its spots at the cap's level 0 and 548 (1 and 927). No
  spot sews 4 fills, the warning's limit. A font's line can sew a few more spots at the cap's level, Jacquard's
  131 against 118 at 25 mm.
  No golden file of the conformance cases moves. The docs' picture of glyphs cut at their corners does.
- M2.8: cases for the mutants that the weekly mutation run of 6 December found and no test noticed (#384).
  DST's limit of 999 colour changes is tested at its edge, a DST jump to where the needle is leaves the
  file as it was, and TS-17B lays its tartans 3 to a row. The other 3 leave every result as it was and are
  listed as equivalent in `conformance/mutation.toml`.
- M0.13: what is not covered ([page](docs/src/design/not-covered.md)). `cargo xtask docs` writes it from
  `conformance/not-covered.toml` and the registries: what no case checks, and each requirement area's
  assumptions, numbered so that a requirement cites them with `assumes`. `docs --check` fails on an area
  without an entry and on an assumption cited but not listed.
- M15.4: a font's sample sheet ([fonts](docs/src/design/fonts.md#sample-sheets)). `stitch font sample FONT -o
  FILE` sews a font file's or an embroidery font's glyphs at its least and greatest heights, 2 pangrams and its
  kerning pairs, on as many sheets as the hoop of `--profile` needs (`REQ-FONT-043`). A font file's heights are
  the settings `least_height` and `greatest_height`, 6 and 25 mm by default. `--report` writes each glyph,
  planned alone at each height, with its stitch types, stitches, jumps, trims and what it said, and the font's
  totals, in fields a case pins (`REQ-FONT-044`). The sheets sew the glyphs of Basic Latin, and `--all-glyphs`
  or `--characters TEXT` the rest, while the report measures every glyph (`REQ-FONT-046`). A glyph refused alone is left out of the sheets with
  `SC-W1130`. `cargo xtask corpus --font-files --sample` gives the corpus's totals, the baseline of M15.5 to
  M15.8 (`REQ-FONT-045`). TS-15 is the sample of each font MC-10 names, which `stitch testsheet TS-15` says,
  and the docs show the sample of a font built in code. No golden file changed.
- M0.12: codes and rules every run must exercise
  ([conformance](docs/src/design/conformance.md#codes-and-rules-every-run-must-exercise)). With
  `stitchcraft-core`'s test-only feature `reach`, the whole conformance run writes down each diagnostic
  it builds and each planning rule it applies, with the test that got there. It fails on a registered
  code or a rule of `plan` and `route` that no case runs, and on a `diag_` or `req_` case that passes
  without running its own. `conformance/reach.toml` says why where no case can, and `cargo xtask
  conformance --record` rewrites `conformance/reach-witnesses.toml`. `--check` fails if a build of
  `stitch`, the plug-in or the tooling turns the feature on.
- compat: VectorCraft v0.25.2 is the stable pin. From 0.25 the window probe opens VectorCraft's control
  channel with a control token of its own, and still drives the releases before 0.25 (`REQ-VC-038`,
  [compatibility gate](docs/src/design/compatibility-gate.md#the-control-token-from-025)). The browser
  demo's editor stays at 0.24.1: built for the web, the editor of 0.25.2 is 195,583,738 bytes, and GitHub
  refuses a file of 100 MB or more. The pins record that reason as `held`, the build repeats it, and stops
  on a demo that is behind without one
  ([browser distribution](docs/src/design/vectorcraft-integration.md#browser-distribution)). The demo's
  build also stops when the editor sets a version of wasm-bindgen or wasm-opt that the workflow doesn't
  install.
- M2.9: `stitch inspect` judges a file's stitch quality
  ([formats](docs/src/design/formats.md#judging-a-file)). It gives the stitch lengths' spread, the moves
  without sewing, the thickness by the engine's own measure and the hoops the design fits, for any file
  it reads, each judged by a value a profile or a registered parameter gives and names
  (`REQ-FMT-013`). `--report OUT.json` writes the same facts with `stitch plan --report`'s field names. A
  file that sews no stitch gets `SC-I0608`. The conformance suite judges each golden file read back
  against the plan it was written from (`REQ-FMT-014`), and a property test checks that a planned design keeps
  to its profile once read back (`REQ-FMT-015`). Nothing that sews changes.
- M15.3: glyphs digitized ([fonts](docs/src/design/fonts.md#glyphs-digitized)). `stitch lettering --font
  Font.ttf --height MM` sets text in a font file, or in a font of craft-fonts by its family and style, at the
  capitals' height, with `--face`, `--instance` and `--axes` (`REQ-FONT-038` to `REQ-FONT-042`). Each glyph
  is an automatic element, `Lettered::Glyph`, that M13's rules digitize in reading order. Every contour
  sews: the rules for specks and the background don't apply to a glyph. A part the column rule refuses is cut at its corners into satin columns (`SC-I1127`), and a
  piece that still isn't a clean column sews as satin or a triple run with `SC-W1128`, never as a fill. A font
  that states no capitals' height is refused with `SC-E1126`. `cargo xtask corpus --font-files --glyphs`
  counts the corpus's glyphs at 3 heights, the baseline of M15's later steps. A part with a piece whose
  columns or centre line the engine can't find is left uncut and filled, as M13 sews it, with `SC-W1129`:
  the text is still written.
- M15.2: glyph outlines, the crate `stitchcraft-outlines` ([fonts](docs/src/design/fonts.md#glyph-outlines)).
  It opens a TrueType or OpenType font or a font of a collection, at its Regular, its default, a named
  instance or axis values, shapes a line in it with harfrust and gives each glyph's outline in font units
  (`REQ-FONT-027` to `REQ-FONT-037`). A font that can't be used is refused with `SC-E1121` or `SC-E1122`,
  a glyph that can't be drawn is named by `SC-W1123`, a missing character by `SC-W1107`, a line in 2
  directions by `SC-W1124`, and a line over 1,000 characters is refused with `SC-E1125`. The fuzz target
  `read_font` runs every night. `cargo xtask corpus --font-files` reads each font of the corpus. Nothing
  sews otherwise: `stitch lettering --font` comes with M15.3.
- M15.1: the crates that read font files, and the fonts M15 is measured on
  ([ADR-0021](docs/src/design/adr/0021-fonts-read-by-skrifa-and-harfrust.md)). skrifa 0.50 reads and outlines
  a font, and harfrust 0.16 shapes its text, through one read-fonts. The other pair, ttf-parser and
  rustybuzz, fails `cargo deny`: RustSec lists both as unmaintained. `cargo xtask corpus --font-files`
  fetches the 28 families on Google Fonts that 38 of Ink/Stitch's fonts were digitized from, and the 52 files
  of craft-fonts' Latin fonts, file by file into the corpus cache, and checks each by its SHA-256
  (`REQ-FONT-025`). A file that isn't the one pinned isn't kept, and `SC-E1120` says so. Without the network
  the fetch skips and says so, but not in CI (`REQ-FONT-026`). The `font files` workflow checks both pins
  every night. No font file is committed, and nothing sews otherwise.
- M13.64: `auto_short_stitches` `knots` (`REQ-AUTO-194` to `REQ-AUTO-196`), a value a person sets. By
  default nothing sews differently. With it, automatic digitizing also thins a satin column below 4 fills,
  down to the cap of 3.25. It pulls in the stitch ends of a tight turn, where the ends on the inside lie
  closer than half the spacing. It also pulls in ends that a shape sewn later covers. Each moves in by a
  quarter of the column. On a gentle curve the plan moves no end in. A line 5 mm wide turning by 60° sews 3.09
  fills at the turn, where it sews 3.83 by default. With it too, the cap no longer stops at the first spot
  above 4 fills that it can't lower, and goes on to the next one: on TS-13A a spot of the half set by hand
  kept it from the digitized half's spots. 2 sheets of traced letters that sew 4.44 and 4.18 fills sew 4.00
  with it. On 67 designs the area at 3.25 fills or more falls from 161.8 to 136.5 mm² under the default style
  and from 1,152.2 to 791.0 mm² under the logo style, and no design's thickest spot rises. Set
  `--set auto_short_stitches=knots` to use it. The default stays `above_limit` for now: TS-13A's export in
  VectorCraft would take 87.3 % of the instructions VectorCraft allows it with `knots`, where the
  compatibility gate stops at 85 %. The default flips in a step of its own once a test sheet has that room.
- M8.14: the Ink/Stitch differential draws pictures. Each case that both programs sew gets a picture of
  Ink/Stitch's file beside StitchCraft's, drawn by the engine's preview from the PES files the measures
  judge, at one scale, with a third panel of where their thread lies apart. The case's measures and its
  verdict are written in it. The report shows them, the failed and the excused cases first, and is
  written as a web page too, `target/conformance/differential-site/index.html`. The glyph differential draws the
  glyphs that differ, a contact sheet of those the ledger excuses, and one of its sample. CI publishes the nightly report
  with its pictures at `/differential/` on the documentation site, and a pull request's beside its preview.
  Every design sews as before, and the golden files stay as they were.
- M13.8: VectorCraft documents are digitized automatically by default (`REQ-AUTO-163` to `REQ-AUTO-166`,
  `REQ-CLI-026`, `REQ-CLI-027`, `REQ-VC-036`). `stitch plan` and `stitch export` now read a `.vectorcraft`
  file as `--auto` read it, and write the same machine file. A shape with a StitchCraft Fill, Satin or
  Stroke effect still sews as its effect says, and an expanded design sews as it is. A shape grouped with
  a `stitch:start` or `stitch:end` marker counts as set by hand and sews as drawn from the marker, unless
  `--auto` is given. One new notice, `SC-I0924`, says how many shapes the default digitized and how many
  are set by hand. To get
  the old behaviour, plan with `--no-auto`, or turn **Digitize automatically** off in the PES and DST
  exporters' dialog, whose option is now on by default. `--no-auto` is refused beside `--auto`, with a
  picture and with `stitch expand`. SVG files sew as before, and `--auto` still asks for automatic
  digitizing there. A bug-report bundle records `auto` when the run digitized automatically, so an old
  bundle replays as it was recorded. The golden files stay as they were.
- M13.20: a kept colour (`REQ-AUTO-160`). `stitch plan --keep-colour COLOUR`, and `stitch expand` with it,
  gives a colour of a picture a thread at any `--colours`: a thread by its name in any case, `#rrggbb` for
  the nearest thread, or a pixel `X,Y` of the picture for the thread nearest its colour. VectorCraft then
  traces the picture twice, first in the other threads at `--colours` less the kept ones, then in exactly
  the threads that trace used and the kept ones. A kept thread that trace leaves out is `SC-W0822`, a new
  warning. A name that is no thread, which is answered with the nearest names, a pixel outside the picture
  and more kept threads than `--colours` are usage errors before VectorCraft runs. A `stitch` built without
  its `cutout` feature doesn't read a pixel and says so. Without `--keep-colour` a picture traces as before.
- M13.20: a dropped colour (`REQ-AUTO-161`). `--drop-colour COLOUR`, read as `--keep-colour` reads it,
  leaves a thread out of a picture's trace, so that its pixels take the nearest of the others. A colour
  both kept and dropped, and dropping every thread but one, are usage errors. A merge of 2 traced colours
  into one thread, which the roadmap planned, is not built: measured, it is one thread fewer.
- M13.20: each thread's share of a design (`REQ-AUTO-162`). `stitch plan` lists each thread once under
  `shares`, in the order it is first threaded, with the stitches it sews, their share in percent to a tenth
  and how many times it is threaded, so that a person sees a thread that sews little before rethreading for
  it. The report has the same list under `shares`. A thread threaded twice is one share. The shares are
  rounded by largest remainder and add up to exactly 100.0 as shown. Every machine file sews as before, and
  no golden file changes.
- M13.55: less overlap under a part's satin column, a setting off by default (`REQ-AUTO-157`,
  `REQ-AUTO-158`). `auto_column_overlap_mm`, an advanced setting from 0 to 2 mm, is how far an automatic
  area lies under a part's satin column sewn after it, a column digitizing made of a part of a shape. The
  area is cut away that far inside the column's edge, and reaches that far under it. Empty by default, it is the overlap,
  and every design sews as before: no golden file changes. At 0.4 mm the traced patch sews 278.5 mm² at 3
  fills where it sewed 420. Under an area, a running line or a satin column drawn as a stroke the overlap
  stays. The key is `stitchcraft_engine::auto::COLUMN_OVERLAP`.
- M13.54: wide columns, a setting off by default (`REQ-AUTO-152` to `REQ-AUTO-156`).
  - `auto_max_split_satin_width_mm`, an advanced setting from 7 to 12 mm. Raised, a part of an automatic area
    wider than a satin column somewhere and no wider than the setting anywhere, within 0.05 mm, sews as one
    satin column when it has one centre line, an even width and stitches that don't crowd. A line that wide
    sews so too. Its stitches split at 7 mm at a random phase with 10 % jitter, so that their needle holes
    don't line up, and the rule `wide` (`SC-I0912`) names it. A refused wide part says why (`SC-I0902`).
  - At 7 mm, the default, the rule is off, and no style sets it. Every design sews as before, and every
    golden file stays. Raised to 10 mm, the 13 designs and the 4 local photos sew the same stitches.
    On a drawn bar, ring, arch and stroked circle 8.5 mm wide the columns sew 23.2 m of thread where the
    fills sew 15.2 m, 3.73 fills at the thickest spot against 2.63, and 146 stitches under 0.5 mm against 902.
- M13.42: the style of digitizing stays the person's choice (`REQ-AUTO-150`). Measured on 28 pictures, no
  measure of a picture or of its trace chose between `logo` and `photo` without misstyling 4 or more, so
  there is no `auto` style. A notice, `SC-I0923` (`REQ-AUTO-151`), says when the other style would sew the
  design otherwise: the thin lines merged or kept and the parts filled or sewn as satin columns that it
  would sew another way, with its name and settings. It is silent when both styles sew the design alike,
  and it changes nothing that sews: every machine file of the set is the same byte for byte, and no golden
  file changes.
- M13.26: `stitch expand DESIGN -o OUT.vectorcraft` or `.svg` writes an automatic design as the ordinary
  shapes digitizing makes of it, each with its own StitchCraft effect, to edit one by one
  (`REQ-AUTO-142` to `REQ-AUTO-144`, `REQ-CLI-025`). A VectorCraft document keeps its traced shapes hidden
  and locked under the new group. A new setting of every stitch effect, `digitized_as` (`no`, `part`, `base`
  or `lettering`), and the cap's limits kept as design settings make the expanded design sew as the
  automatic one did: bit for bit on the 13 designs of the set at the engine and through an SVG file.
  `SC-W0922` names what Expand couldn't keep. The fill effect's dialog shows `turn_stitches`, and every
  effect's `digitized_as` (`REQ-VC-035`). `stitch expand` writes an SVG file with the writer of the Ink/Stitch
  differential, moved from the test kit to `stitchcraft_svg::written`. Every design sews as before.
- M13.52: smoothed outlines, a setting off by default (`REQ-AUTO-131` to `REQ-AUTO-134`, `SC-I0921`).
  - `auto_smooth_mm`, an advanced setting from 0 to 1 mm, smooths each automatic area's outline before it
    is digitized. Each point stays within the setting of where it was drawn, and corners stay. An edge 2
    areas share is smoothed once, and an outline whose area would change by more than a tenth stays as drawn. 0, the default, sews
    every outline as drawn, so no design sews differently and no golden file changes.
  - At 0.2 mm the 4 traced photos sew 19 to 23 % fewer stitches under 0.5 mm and plan in 45 % less time,
    the lettered patch 13 % fewer, the pear 6 % and the traced dogs 3 %. The dogs sew 21 to 27 of their
    shapes by another rule, with more stitches astray. The lettered patch merges 133 thin lines into their
    neighbours, which leaves more fabric bare. The owner chose on 2026-11-20 to leave it off until the
    stitch rule is stable against how an outline is drawn (M13.53).
- M14.9: `widen_percent`, a lettering setting that widens every satin column of a text by a percent of its
  width on each side, 0 to 50 and 0 by default (`REQ-FONT-024`). `stitch lettering --widen-percent`, the
  Lettering effect's dialog and its record take it. At 0 every design sews as before. Markers and
  text objects don't set it yet: `REQ-AUTO-140` and `REQ-AUTO-141` wait for the MC-8 sew-out.
- M13.50: the thickness cap covers lettering (`REQ-AUTO-119` to `REQ-AUTO-124`, `SC-W0913`).
  - The last pass and the cap now take needle points of the lettering that automatic digitizing places,
    marked text and text objects. They keep every column's top stitch where the font puts it. The cap takes a
    column's underlay where another column covers it too. It also takes the running stitches under a column,
    which covers them as far as its own pull compensation pulls it. The last resort and the last pass leave
    lettering's columns whole. Barstitch Bold's thickest joins sew 0.5 to 1.0
    fills less, 4.13 to 4.72 alone and 5.79 to 5.96 on a field. Small Font on a field and the marked patch
    sew as before, up to 5.35 and 4.53.
  - A lettering column sewn whole tags its underlay as underlay in the plan.
  - A design of a person's own lettering is measured by the default limits and warned of, and nothing is
    taken from it.
  - The mark planning reads is `Element::lettered` (`Lettered::Set` or `Lettered::Digitized`).
  - The before and after sheet measures its row of the area at 3 fills or more at 3 fills again
    (`fabric::THICK_FILLS`). Measured at the warning's limit, which M13.46 raised to 4, it read 0 on every
    picture.
- M13.25: names of shapes (`REQ-AUTO-125` to `REQ-AUTO-127`, `REQ-VC-033`, `REQ-VC-034`, `REQ-CLI-023`,
  `SC-W0920`).
  - Each automatic shape without a name is named by its thread, how it sews and its number among the shapes
    of both from the Layers panel's top row: `Fill 3, Red`. A shape keeps a name it has, and no shape gets a
    name another shape has.
  - `stitch plan picture.png --traced` writes the names into the traced document, so VectorCraft's Layers
    panel shows them and its search finds them. A picture's bug-report bundle keeps them.
  - A notice about a shape names it before its id, `info SC-I0912 ("Fill 3, Red", vc:63:fill): …`, and so
    do the shapes of `SC-W0913`. The report gives each such notice a `name`, and lists the shapes under
    `shapes` in their sewing order, each with its place.
  - `SC-W0920` names a path whose own Auto effect inside an automatic group replaces the group's settings,
    with each setting it doesn't take, in place of `SC-W0807`.
- M13.46: the cap leaves satin columns whole, and is lower (`REQ-AUTO-112` to `REQ-AUTO-114`, `SC-I1119`,
  `SC-W0913`).
  - Below the warning's limit, 4 fills, the cap at the end of planning takes no needle point of a satin
    column's top stitches. Lowered to 3, it notched a ring's inner edge and left specks at a letter's join,
    and at 4 it changed the columns of 11 of 24 designs. A column's underlay and the fills under it are still
    the cap's to take.
  - Above the warning's limit, a column's thread hides row ends of the last pass, the cap's kinds go first
    there and judge a column as drawn, and what is still above the limit loses columns' top points as a last
    resort, of those that lower the thickest spot, the one that changes its column least (`REQ-AUTO-112`). No
    repository design or traced dog sews above 4.00 fills. Against main's cap, their columns lose 18 points
    where it took 35, with 17 notches where it made 21 and 1 leaning stitch where it made 4.
  - No change of the last pass or the cap takes a spot at the warning's limit or under it above it. The check
    read only the thickest spot along the stitches added (`REQ-AUTO-074`, `REQ-AUTO-100`).
  - Below the warning's limit, neither the last pass nor the cap takes the rows under a satin column's edge, which keep it covered when
    the fabric pulls the column in. A column's thread hides no row end of the pass, and the cap counts a
    column's stitch as covering only pulled in by the overlap at its turns (`REQ-AUTO-114`, `REQ-AUTO-007`).
  - A joined top stitch lays its thread only where its shape's or a later shape's top thread lies, and keeps
    the machine's shortest on the plan's own points, not only on the machine's grid (`REQ-AUTO-100`,
    `REQ-AUTO-026`, `REQ-PLAN-002`).
  - `auto_thick_cap_fills` is 3.25 by default, where it was 4: the lowest of 4, 3.75, 3.5, 3.25 and 3 at which
    every requirement holds. The area at 3 fills or more falls by 58 to 64 % on the traced dogs. Spots that
    satin columns hold stay above it, at 4.00 fills at the most.
  - The warning `SC-W0913` starts at 4 fills, where it started at 3, and no longer names the cap. `SC-I1119`
    says what is left above the cap whenever a spot was above it. The heat map's orange starts at 4.
  - Golden files: `TS-13A.pes` to `TS-13E.pes` change with the lower cap. The sheets sew 23,861, 14,511,
    10,235, 19,401 and 5,932 stitches.
- M13.24: a guide on one shape of an automatic design (`REQ-AUTO-109` to `REQ-AUTO-111`, `REQ-VC-032`,
  `REQ-CLI-022`, `SC-I0918`, `SC-W0919`).
  - A line named `stitch:guide`, drawn with VectorCraft's own tools or labelled so in an SVG file, or
    `stitch plan --guide X,Y,X,Y…` in percent of the design's box, is a guide. Each filled part of an
    automatic area that the line crosses sews as a guided fill whose rows follow it, and stays automatic:
    it overlaps its neighbours, keeps the base layer under it and its place in the order, and the cap on
    thickness holds. Parts sewn as satin columns or running stitches keep their stitches. A part that 2
    guides cross follows the one drawn last. The guide itself sews no stitch.
  - The readers take the guides out of the design's elements beside the marks and give them to the design
    (`Design::guides`, `design::mark::taken_out`, which now returns `Taken`). In a VectorCraft document a
    path so named still guides the shapes with settings grouped with it, and a person may draw any number
    of guides in one layer. A bug-report bundle keeps the guides of `--guide`.
  - `SC-I0918` counts the parts that follow each guide, and the parts it crosses that keep their stitches.
    `SC-W0919` names a guide that steers nothing.
- M13.39: marks that keep parts (`REQ-AUTO-104` to `REQ-AUTO-107`, `REQ-VC-031`, `REQ-CLI-021`,
  `SC-I0916`, `SC-W0917`).
  - A shape named `stitch:keep`, drawn with VectorCraft's own tools or labelled so in an SVG file, or
    `stitch plan --keep LEFT,TOP,WIDTH,HEIGHT` in percent of the design's box, marks an area. Each part of
    an automatic area wholly inside it sews by its width in its own thread, where automatic digitizing
    would merge it as a speck or a thin line. A part across the mark's edge is decided as if there were no
    mark. The mark itself sews no stitch. The marks are read each time a design is planned, so there is
    no Apply Marks command.
  - The readers take the marks out of the design's elements and give them to the design
    (`stitchcraft_engine::design::mark`). The reading of a marker's area moved there from the text pass,
    which uses it from there. A bug-report bundle keeps the marks of `--keep`.
  - `SC-I0916` counts the parts wholly inside each mark, and the specks and thin lines among them that sew.
    `SC-W0917` names a mark that doesn't keep a part.
  - Without marks nothing is tested, and every design sews as before: no golden file changes.
- M13.35: the cap at the end of planning (`REQ-AUTO-099` to `REQ-AUTO-102`, `SC-I1119`, `SC-W0913`).
  - The cap is a setting, `auto_thick_cap_fills`, 4 fills by default, until MC-8's ladder sets the real
    limits. The last pass takes thread above it as before. Where a spot is still above it, the cap
    (`auto/cap.rs`) takes needle points out of the finished plan's runs, of the elements that digitizing
    made, where other stitches cover what their stitches covered. It takes underlay and travel under
    later top stitches first. Of top stitches, it takes a shape's under later shapes before its own where
    they lie twice over the same places. It doesn't add a jump or a thread change, and it keeps every lock.
    It reuses the last pass's measure.
  - Every test design and the 4 traced dogs now sew 4.00 fills or less at their thickest spot. The dogs
    sewed 4.69, 4.80, 4.62 and 5.63, and their area at 3 fills or more fell from 141.5, 153.25, 130.5 and
    187.5 mm² to 137.25, 150.75, 129.0 and 176.5 mm².
  - `SC-I1119` says what the cap took after the last pass, and `SC-W0913` says "Above the cap." where a
    spot stays above it.
  - A shape sewn by its own settings keeps its stitches. TS-13C's face outline has a satin stitch 14° from
    square where the cap took a crowded point in a bend: REQ-AUTO-017's case plans the columns with the cap
    at 50, and MC-8 looks at it.
  - Golden files: `TS-13A.pes`, `TS-13C.pes` and `TS-13D.pes` change, as the cap takes needle points of
    their digitized halves. The sheets sew 23,890, 10,320 and 19,457 stitches.
- M13.44: line merging keeps each picture's likeness (`REQ-AUTO-095`, `SC-I0915`).
  - A thin line that doesn't touch another piece of its colour is a part of the picture by itself, such as a
    twig or the pale rim of a petal. Such lines merge, those of the colours with the most parts and the
    smallest first, only while the picture keeps `auto_min_likeness` of its likeness, counted as the
    likeness measure counts it. The others sew as lines, and `SC-I0915` says so.
  - The setting is 0 by default, and every design sews as before. Keeping lines can change the order the
    blocks sew in and make a spot elsewhere sew thicker, so it is turned on by default once M13.35's cap on
    thickness is merged. Raised to 0.85, local photos kept 0.78 to 0.85 of their likeness, where they kept 0.43 to
    0.48, with 50 to 236 more jump threads.
  - The roadmap holds the owner's decision of 2026-11-18: M13.38 closed, M13.43 added, M13.35's last pass a
    general cap, and the new order of the steps.
  - The likeness measure takes its definition of a part from `stitchcraft_engine::auto::is_part`.
  - Public API: `stitchcraft_engine::auto::is_part`, `MIN_LIKENESS` and its field of `AutoParams`.
  - The golden files stay as they are, since no test sheet has a ragged thin line.
- M13.40: details sew last (`REQ-AUTO-096` to `REQ-AUTO-098`).
  - An automatic area that the shapes round it close in on, smaller than a shape it meets, is a detail of
    that shape, as an eye is of the fur round it. It sews after that shape where that costs no thread
    change: a wish to the search for the fewest changes, as a satin column's after its fill is. It is
    known by geometry alone. A detail where 2 patches meet, or in the hole of an area that can't move
    back, sewed first before.
  - The rule is behind a new setting, `auto_details_last`, off by default, as the design's lowest automatic
    shape sets it. Off, every design sews as before. A fill that moves for a detail can make a spot
    elsewhere thicker, at a place the geometry can't predict. The setting turns on by default once
    M13.35 caps the thread at every spot. With it on, `SC-I0907` says how many details still sew before
    a larger area round them.
  - On, the marked patch sews its dot and diamond whole, and its thickest spot has 3.41 fills where it
    had 3.85. On the traced dogs the thickest spot fell on 2 and rose on 2, at spots away from any detail.
  - Off, every design writes the same machine file as before, at the same cost within 0.24 %. On, the
    traced photos measured take 8 to 14 % more instructions.
- M13.41: a likeness measure (`REQ-AUTO-093`, `REQ-AUTO-094`).
  - `stitchcraft_testkit::fabric::likeness` compares the stitches with the trace, colour by colour. Each part
    of a colour of 1 mm² or more, wide enough for a thread, counts once, and is kept when the stitches show
    its colour on half of its core. A picture's likeness is the mean of its colours' shares of parts kept.
  - The traced dogs keep 0.81, 0.78, 0.90 and 0.92 of their detail, and 0.99, 0.95, 0.97 and 0.98 with
    their thin lines sewn as lines. The pear, the lettered patch and the test sheets' digitized halves keep
    every part. The cases record each number, and the limit is 0.75.
  - The before and after sheet shows the detail lost, in percent.
  - The golden files stay as they are, since a measure changes nothing that sews.
- M13.18: thin lines merged into their neighbours (`REQ-AUTO-090`, `SC-I0915`).
  - A part of an automatic area narrower than the narrowest satin stroke everywhere, whose width varies by
    0.05 of itself or more, merges into the automatic area it shares the longest edge with, and sews as
    part of its fill. A line drawn with an even pen sews as a line. Turning `auto_fill_uneven` off turns
    merging off too, as the `logo` style does, and `auto_min_line_unevenness` is its bound.
  - The traced dogs sew 3, 4, 1 and 3 shapes as running stitches where they sewed 25, 34, 15 and 18. They
    leave 57, 58, 49 and 64 jump threads where they left 74, 85, 61 and 75, and 12 of their 18 stitches
    astray. The dogs on turf sew 4.69 and 4.80 fills at their thickest spots, where they sewed 4.53 and
    4.49, and the running dogs 4.62 and 5.63, where they sewed 5.07 and 5.63.
  - The testkit's measure of thread astray paints each merged line in its neighbour's colour.
  - Public API: `stitchcraft_engine::auto::as_merged`, `MIN_LINE_UNEVENNESS` and its field of
    `AutoParams`, and `Code::AutoLineMerged`.
  - The golden files stay as they are, since no test sheet has a ragged thin line.
- M13.32: where automatic digitizing spends its work (`REQ-AUTO-083`, `REQ-VC-015`).
  - `cargo xtask perf` counts the instructions `stitch` takes to write each traced dog and the pear with
    the Auto effect, and each TS-13 sheet, records each count in `conformance/perf.toml` and fails a count
    more than 2 % above its record. The job summary splits each count into the stages of automatic
    digitizing. `--pictures` counts the pictures alone. They are built with the new `profiling` profile.
  - The compatibility gate also fails a test sheet when the Test Sheet filter's drawing of it passes 90 %
    of a light filter's budget, where TS-13F's takes 86 %.
  - The golden files stay as they are, byte for byte.
- M14.8: a bold font built in, and the font chosen by the letters' weight (`REQ-AUTO-080`, `REQ-AUTO-081`,
  `REQ-AUTO-082`, `REQ-FONT-022`, `REQ-FONT-023`, `REQ-VC-030`).
  - Barstitch Bold, under the SIL Open Font License, is built into the PES and DST exporters beside
    Ink/Stitch Small Font. Its strokes are half again as wide for its height, and it sews capital letters
    from 12.5 to 32.5 mm. Its licence goes with the published demo.
  - A text marker without a font name is set in the font nearest in weight to the traced letters it
    replaces, among the fonts that sew at their height. `SC-I1118` names the font and says why. A marker
    with `font=NAME` keeps its font. Bold letters under 12.5 mm are set in Small Font, and the note says
    from what height the bold font sews.
  - A bold text object under automatic digitizing (`font-weight` bold or 700 and above, or a bold
    VectorCraft style) sews in Barstitch Bold when its font size is 51 points or more (`REQ-AUTO-082`).
    `SC-I1118` says so, or says from what size it would. The typeface's name chooses no font.
  - An export reads only the font a text names, and of that font only the glyphs the text can use.
  - Public API: `stitchcraft_svg::lettering::pictures` has `replace_among`, `Choice`, `chosen` and the
    module `weight`. `stitchcraft_svg::font::read_for` reads a font for a text.
    `stitchcraft_svg::lettering::objects` has `letter_among`, `lettered_among`, `bold_weight`, `bold_style`
    and `TextObject::bold`.
    `stitchcraft_vectorcraft::lettering` has `HELD`, `Held`, `Kept`, `choices`, `found_for`, and
    `Fonts::choices` and `Fonts::font_for`. `stitchcraft_core::Code` has `FontChosenByWeight`.
  - Golden files stay as they are: no case of the suite has a text marker without a font and 2 fonts.
- M14.7: a text object sews as lettering under automatic digitizing (`REQ-AUTO-069`, `REQ-AUTO-070`,
  `REQ-SVG-017`, `REQ-VC-029`).
  - An SVG file's `<text>` and a VectorCraft document's point type were left out with a warning. With
    `--auto`, or under the Auto effect, each now sews in the default embroidery font: on its baseline, from
    its anchor, 0.7 of its font size tall and in its fill's colour.
  - A line is fitted to the length its text most likely had, which is an SVG file's `textLength` or half
    the font size for each character. Its gaps are narrowed, then it sews smaller, so that a wide
    embroidery font doesn't run a word over the shapes beside it. `SC-W1117` names a line that is still
    longer at the font's smallest height.
  - The letters are the embroidery font's, not the typeface's. `SC-I1116` says so for each text, with its
    height and why, and `SC-W1111` names a text that couldn't be sewn. A text with the Lettering effect keeps its settings.
  - Text on a path, vertical text and area type are left out with a warning. So is what places letters
    one by one in an SVG file.
  - Sewing a text in its own typeface, from its outlines, is roadmap step M15.13.
  - Public API: `stitchcraft_svg::lettering::objects` is new, `stitchcraft_svg::Svg` has `texts`, and
    `stitchcraft_core::Code` has `TextSewnInEmbroideryFont` and `LetteringLongerThanTextsPlace`.
  - Golden files stay as they are: no conformance case draws a text object.
- M14.5: text in a picture sews as lettering (`REQ-AUTO-063` to `REQ-AUTO-066`, `REQ-VC-028`,
  `REQ-SVG-016`, `REQ-CLI-020`).
  - A shape named `stitch:text` and a text, in a VectorCraft document or an SVG file, marks the text of a
    traced picture. The traced outlines inside it are taken out, and the text is set there in an
    embroidery font, as tall as the letters were and in their thread. The holes the letters left in the
    background are closed. The background then sews whole under the lettering.
  - A line named so, drawn through letters on an arc with a stroke that covers them, sets the text along
    the arc.
  - `stitch plan` and `stitch export` take `--text LEFT,TOP,WIDTH,HEIGHT:TEXT`, an area in percent of the
    picture, for a picture traced by the command line.
  - New diagnostics: `SC-I1112` says what was replaced, `SC-W1113` names a marker that isn't used,
    `SC-W1114` counts shapes that cross a marker's edge, and `SC-W1115` gives the sizes when the lettering
    isn't the traced letters' size.
  - Public API: `stitchcraft_svg::lettering::pictures` is new, `stitchcraft_vectorcraft::lettering::found`
    asks a host's fonts for a marker's font, and `stitchcraft_core::Code` has the 4 codes.
  - Golden files stay as they are: a design without a marker reads as before.
- M14.4: a text object of a VectorCraft document sews in an embroidery font (`REQ-VC-026`, `REQ-VC-027`,
  `REQ-FONT-021`).
  - StitchCraft Lettering is a new live effect for text objects. Its dialog has the font's name and
    lettering's settings: size, alignment, the 3 spacings, lines back and forth, sorted colours and trims.
    The text keeps its look in VectorCraft and can still be retyped.
  - The PES and DST exporters read the text's characters and the effect's record, and sew the text where
    its first line starts, turned as it is turned. A font of one thread sews in the text's colour.
  - A plug-in can't read files. The exporters are built with their fonts in them: those
    `apps/stitchcraft-vc-plugin/built-in-fonts.txt` lists, from the folder the build option
    `STITCHCRAFT_FONTS_DIR` names. The list has Ink/Stitch Small Font, under the SIL Open Font License.
    With it and the code that reads it, each exporter's module grows from 3.5 to 5.3 MB, and an export
    of 4 lines takes a quarter of the instructions VectorCraft allows. The browser demo publishes its licence. No font file is in the
    repository.
  - `stitch export` and `stitch plan` sew such texts in the fonts of the folder `STITCHCRAFT_FONTS` names.
  - `SC-W1111` says when a text with the effect isn't sewn: its font isn't found, or it is area type, type
    on a path or vertical type. A text without the effect is left out as before, and the hint now names
    the effect.
  - VectorCraft can't show the embroidery font before the export, since an effect is given a text's
    outlines and not its characters.
  - Every design sews as before, and the golden files are unchanged.
- M13.29: how thick a design sews (`REQ-AUTO-060` to `REQ-AUTO-062`, `REQ-RND-004`). The owner asked
  whether so many overlaps are too thick for the needle after several colours. StitchCraft had no measure
  of it.
  - A finished plan is measured in the square millimetre round each spot, for its thread and for its
    needle points. The thread is counted in fills, and one fill is what a tatami fill lays by default,
    rows 0.25 mm apart.
  - `stitch plan --auto` warns with `SC-W0913` when 1 mm² or more has 3 fills or more, or 15 needle points
    or more to a square millimetre, and still writes the file. The message names the thickest spot and
    the shapes stacked there. The 4 limits are advanced settings (`auto_thick_warn_fills` and the 3
    beside it) and starting values, which MC-8 confirms with a ladder of squares.
  - `stitch preview --style thickness` draws a heat map of any machine file.
  - The before and after sheet shows each picture's thickest spot, its area at 3 fills or more and its
    most needle points.
  - Measured: every standard picture is over the warning's limit somewhere. The traced dogs have 436 to
    629 mm² at 3 fills or more, which is a quarter to a third of each. Their thickest spots have 7.9 to
    8.5 fills.
    The 1 mm that areas reach under their neighbours causes most of it
    ([the numbers](docs/src/design/image-to-embroidery.md#what-designs-measured-before-m1330)).
  - VectorCraft shows 500 characters of an export's warning. A longer one, as `SC-W0913` is, now ends at
    its last whole sentence that fits.
  - Every design sews as before, and the golden files are unchanged. TS-13's 5 sheets are told
    `SC-W0913`.
- M14.3: lettering follows a path, and the order its letters sew in can be chosen (`REQ-FONT-015` to
  `REQ-FONT-020`).
  - `stitch lettering --path FILE` sets the text along a path of an SVG file: the one labelled
    `batch lettering`, or else the first. Each glyph is placed on the path by its box's left edge and turned
    whole, the way the path runs under its box. `--text-position` takes `left`, `center`, `right` or
    `stretch`, and `--vertical-text-position` takes `top`, `baseline` or `bottom`, as Ink/Stitch's lettering
    along a path names them. A word in Ink/Stitch Small Font on an arc, a line and a corner has Ink/Stitch's
    size to 0.1 mm in each position. A line longer than its path goes on straight and is named
    (`SC-W1109`), where Ink/Stitch piles its last letters up at the path's end.
  - The lines of a text sew back and forth in a font that draws its glyphs for both directions, as
    Ink/Stitch Small Font and Medium Font do: the second line sews from where the first ended.
    `--back-and-forth false` turns it off. In a font drawn for one direction every line sews the same way,
    and `SC-W1110` says so.
  - `--trim` adds a trim after each line, word or letter, and `--color-sort` sews the colours of a
    multicolour font that sorts one after another, for the whole text, each line or each word. The trims
    and the thread changes are Ink/Stitch's with each choice, on Small Font and on Magnolia bicolor.
  - The user's page says what to choose for a machine that cuts no thread, as the Brother PE800.
  - `stitchcraft_svg::lettering` gained `set_along`, `Along`, `TextPosition`, `VerticalPosition`, `Trim` and
    `ColourSort`. `Lettering` has 3 more settings and `Placed` an angle. 2 warnings are new in the core's
    registry.
- M14.2: `stitch lettering` sets a text in an embroidery font (`REQ-FONT-009` to `REQ-FONT-014`).
  `stitch lettering "Hello" --font FOLDER -o hello.pes` reads a font in Ink/Stitch's format, sets the text
  and writes the machine file, with a picture if asked.
  - The glyphs lie by the font's advances and kerning, as Ink/Stitch's lettering places them. `--scale` or
    `--height` gives the size, and `--letter-spacing`, `--word-spacing`, `--line-height` and `--align` the
    spacing and the alignment.
  - A scale outside the heights the font sews at is set at the nearest inside them (`SC-W1106`), and a
    character the font lacks sews as its default glyph (`SC-W1107`). `SC-E1108` refuses a text of no
    glyph.
  - In a font whose `auto_satin` is on, the engine's routing joins the text's satin columns in their order,
    without trims.
  - `Hello` and `Stitch Craft` in Ink/Stitch Small Font and Medium Font have the same size, jumps and trims
    as in Ink/Stitch, and stitch counts within 1.5 percent
    ([fonts](docs/src/design/fonts.md#lettering)).
  - `stitchcraft_engine::design::Path::map` is public, for lettering to place a glyph's paths.
- M6.17: an export that finishes (`REQ-VC-025`). VectorCraft stops the PES and DST export of a traced photo
  with the Auto effect, "plug-in exceeded its instruction budget", in the browser and on the desktop alike.
  Such a design needs 51 to 69 billion instructions where an export may run 11 billion, and the exporter
  can't be made to fit or learn how much is left.
  - The browser demo's panel has Export PES, Export DST and Show the real stitches. Each runs the exporter
    plug-in's own module in a Web Worker, where nothing counts instructions. The panel shows how long the
    engine has worked. The files are the ones `stitch export` writes, byte for byte.
  - An exporter whose `_context` has the mode `picture` answers the picture `stitch export --preview`
    draws, in the file's place. VectorCraft never asks for it.
  - The before and after sheet compares the panel's PES, DST and picture of the starter drawing and the 4
    traced dogs with `stitch`'s. Level B's scenario `traced-photo` expects VectorCraft to stop its own
    export of the traced dog.
  - The user pages say what to do when VectorCraft stops an export: `stitch export FILE.vectorcraft` on
    the desktop, about a second for a traced photo. The RFC page proposes an export budget that fits
    (P10). The golden files are unchanged.
- M10.10: guided fill's parallel offset and buffer strategies, and the anchor line (`REQ-FILL-GDD-009` to
  `REQ-FILL-GDD-013`). A guided fill set to `guided_fill_strategy` `1` or `2` sews as Ink/Stitch sews it,
  where it was skipped with `SC-W0011`.
  - Parallel offset's rows are the guide's offset curves, a row spacing apart, which keep their distance
    round every bend where copies would crowd. A closed guide is offset as a ring.
  - A buffer's rows are rings round the guide, every subpath of it, half a row spacing out and then a row
    spacing apart. Its stagger counts each ring's distance from the guide.
  - A row that closes inside the fill is joined into the rows round it, and on into a row that meets the
    outline. The fill then sews as one route.
  - The anchor line, a path with Ink/Stitch's anchor-line marker in the fill's group, or one named
    `stitch:anchor` in a VectorCraft document, starts each closed row where it crosses it. A design's
    hints now have the anchor line's whole path (`Hints::anchor`), and a ripple stitch reads the ends of its
    first subpath from it (`Hints::anchor_ends`).
  - The fill dialog offers the 3 strategies and holds 65 settings. VectorCraft takes up to 256 in groups
    from 0.14, where the fill effect installs, and the manifest check follows that rule.
  - `SC-W0011` is retired: every stitch type is sewn. `SC-W0331` and `SC-W0332` speak of each strategy's
    rows. New code: `SC-W0333`, for rows the needle finds no way between and jumps to. New deviation:
    `DEV-FILL-036`.
  - TS-17B gains a fan in yellow, offset from an arc, and an egg in flesh pink, buffered round a line with
    an anchor line, beside its leaf. Golden changed: `ts-17b`, for the 2 new samples.
- M13.27: small pointed shapes, and an outline round a fill (`REQ-AUTO-050`, `REQ-AUTO-051`).
  - A part with arms is filled. One satin column along one of its 2 axes was all that a star of 4 points
    5 mm across sewed, with its other points as bumps. The new rule `arms`, after `uneven` and before
    `column`, fills a part that lies farther from a centre line, on both sides of it, than 1.4 times the
    radius of its widest circle. The bound is the advanced setting `auto_max_reach`. A letter V, a cross with square
    arms, a leaf and the letters of a patch keep their columns.
  - `auto_fill_outline`, an advanced setting of the design, off by default, sews a running stitch round
    each fill's edge where the edge shows, after the fill and in its thread. On the demo's badge it adds
    111 stitches and no jump. On a traced dog it adds 759 stitches and 23 jumps.
  - Golden files: none changed. The docs' 2 pictures of the running dog are drawn again, with its 2 blobs
    filled. The recorded numbers of the traced dogs in `tests/auto_photos.rs` moved. The
    dog on turf in 6 threads sews 2 shapes more as fills, and the running dog in 9 threads 1. Their jump
    threads fall from 77 to 71 and from 95 to 93. 19 of the dogs' stitches are astray, where 17 were. In
    both running dogs a row of the largest blob, which is a fill now, lies beside a line of fur.
- M6.15: a before and after sheet on every pull request. A page in the preview shows the standard pictures
  as the pull request sews them beside main's. Its table has the numbers the cases measure, from the
  stitches and thread changes to the bare share, and each number that got worse is marked. The preview's
  comment lists the worst and links to the sheet. Main's own sheet is published at `/sheet/`.
  - The run also checks in Chromium that the editor's exporters write the PES and DST files `stitch` writes
    of the same document, byte for byte, for the starter drawing. A traced dog is tried too, and
    VectorCraft 0.24.1 stops its export when the plug-in's instruction budget runs out. The sheet
    reports that, and no dog's files are compared until the export finishes.
  - It times the Auto effect on the traced dog in the editor and takes a picture of the result.
- M6.16: a fill's preview in VectorCraft reads as solid (`REQ-VC-024`). A live effect's geometry is painted
  with the object's own fill, and a fill's preview was thin ribbons along its stitches, rows or outline,
  so a large fill looked emptier with the effect than without. A fill now comes back as its own shape,
  with a hairline gap along each stitch, row or hatch line, at every level and in the Auto effect. The
  share of a shape that its preview covers went from 80 % to 96 % for a fill's rows and from under a tenth
  to 96 % or more for its outline. The stitches and the golden files are unchanged.
- M6.14: the browser demo starts from the drawing. An empty session opens Alpine Night as a plain drawing,
  and the panel's first button, **Turn the drawing into stitches**, gives each shape the Auto effect. The
  panel says how to do the same in the menus and how to export, and a lesser button opens the finished
  example. The preview's comment shows the drawing as it opens and after the button, and the Auto effect's
  dialog.
- M6.13: the browser demo and pull-request previews, from crowecawcaw's pull request #260. The project's site
  runs VectorCraft's web editor with StitchCraft's plug-ins at `/app/`. It opens a starter patch, Alpine
  Night, whose shapes have the Auto effect, and exports PES and DST from the page.
  - A pull request from a branch of the repository gets a preview at `/pr/<number>/`, with its book and its
    own plug-ins, and a comment that shows pictures of the demo. A fork's pull request is built and checked,
    and nothing of it is published.
  - One script now publishes every folder of the Pages site, the book's too, and keeps the branch to one
    commit. The editor is built from VectorCraft 0.24.1, which `compat/vectorcraft.toml` records.
- M13.21: automatic digitizing chooses the stitches of each part of a shape from the part's geometry, by
  the first rule of one table that it matches (`REQ-AUTO-030` to `REQ-AUTO-036`,
  `stitchcraft_engine::auto::rules`). Width alone chose before.
  - A compact part, short for its width, is filled: one whose area is less than 3 times its width squared.
    A blob as wide as a satin column sewed as a column bent into its corners. A rectangle 3 mm wide is now a
    column from 9 mm long, where it was one from 3.5 mm.
  - An uneven part is filled too: one of several centre lines whose width varies along them by more than
    0.3 of itself, as a ragged patch of a traced photo does. Its tails narrower than the narrowest satin
    stroke leave the fill as lines, and a narrow piece that joins 2 parts of the fill stays in it.
  - A part that is filled is filled whole under the shapes that fill its holes, as only an area wider than
    7 mm was. A dog's nose sews as one fill with the nostrils on it.
  - The fill of an area goes on from its broad parts as far as a disc 4 mm across fits. A piece up to 7 mm
    wide left the fill before, as a satin column.
  - No satin column of a part sews a stitch longer than 7 mm between its rails. A part whose column would is
    filled, and `SC-I0902` gives the stitch's length. `auto_max_satin_width_mm` no longer takes a value
    above 7 mm: a higher one is read as 7 mm, with `SC-W0102`.
  - `SC-I0912` (new) says, for each automatic shape, which rule each of its parts sewed by and the measures
    that decided it. `stitch plan` counts them in one line when more than 3 shapes say one, and its report
    lists each.
  - New settings, in 3 tiers. A shape names its stitch with `auto_stitch`. For a whole design,
    `auto_prefer` leans the rules, `auto_fill_uneven` turns the filling of uneven parts off and
    `auto_fill_angle` turns its fills. The bounds are advanced settings: `auto_min_slenderness`, `auto_max_unevenness` and
    `auto_min_fill_width_mm`, beside the widest satin column, the narrowest triple run and the smallest
    area. `stitch plan --set KEY=VALUE` sets a setting on every shape digitized automatically, and
    `--style logo` or `--style photo` a named set of them. A bug-report bundle records them.
  - The Auto effect's dialog in VectorCraft shows the first 2 tiers, 12 rows where it had 13 and was 3 px
    taller than its window. The bounds, and the 2 limits of the cover's measure, have no row.
  - The page [automatic digitizing's rules](docs/src/user/reference/auto-rules.md) is generated from the
    table, the styles and the settings.
  - Golden changed: `TS-13A.pes` and `TS-13C.pes`. On TS-13A the blue squares of the 2 big badges are
    filled, since their column sewed stitches of 8.05 mm at its corners. On TS-13C a star's points are
    filled up to their tips.
  - On the 4 traced dogs, 37 to 50 shapes that sewed as satin columns sew as fills. They jump 82, 94, 81
    and 112 times where they jumped 124, 143, 113 and 135 times, leave 2 slivers where they left 19, and
    0.001 to 0.097 % of their designs bare where they left 0.07 to 0.35 %. Their satin stitches that lean
    along a column (`SC-W0208`) fell from 26 to 34 each to 4 to 8. They change thread 12, 22, 16 and 28
    times where they changed 10, 12, 12 and 18 times, since a line sews after the fill it borders, and
    lay 21 stitches astray where they laid 7, the longest 4 mm where it was 7.89 mm.
- M13.14: the subject cut-out, as ADR-0019 decided (`REQ-CLI-014` to `REQ-CLI-019`). With `--subject`,
  `stitch plan` and `stitch export` cut a photo's subject out before VectorCraft traces it, and the background
  is left unsewn. The option is off by default, and every other design sews as before.
  - U²-Net-p finds the subject's box, and MobileSAM cuts the subject out inside it. `--subject-box`,
    `--subject-point` and `--not-subject` correct a cut-out, and `--cutout FILE` writes it. `stitch cutout`
    writes it alone, to place in VectorCraft. On the owner's 2 photos of her dog the cut-out keeps the dog
    at an IoU of 0.985 and 0.987.
  - tract runs the 3 models in a new crate, `stitchcraft-cutout`, which only `stitch` depends on. `stitch`
    fetches them on first use, 49 MB, and checks each against its pinned SHA-256 before each use. GitHub
    Actions builds the release that publishes them from their authors' own files, and the owner publishes
    it by starting the `models` workflow by hand.
  - New diagnostics, `SC-E1201` to `SC-E1205`, `SC-I1206` and `SC-E1207`. A bug-report bundle records the
    cut-out, and replays without the models.
  - The cut-out is `stitch`'s `cutout` feature, on by default. The release `stitch` for Linux is 33.3 MB
    with it and 6.8 MB without it.
  - A how-to, Cut a photo's subject out, and the models' place in the install page.
- M13.16: a design digitized automatically covers the fabric, whatever its colour (`REQ-AUTO-027` to
  `REQ-AUTO-029`, `REQ-FILL-TAT-014`, `REQ-RND-003`).
  - One base layer sews first under the whole design: an open fill in 3 directions with the parameters of
    Ink/Stitch's Knockdown Fill, 0.4 mm inside the design's outline, in the thread that paints the most,
    every stitch of it underlay. The fills on it sew no underlay of their own (`SC-I0909`, `SC-W0910`, and
    the settings `auto_base_layer`, `auto_base_stitch_length_mm`, `auto_base_offset_mm` and
    `auto_base_keep_holes`).
  - Neighbours overlap by 1 mm where they overlapped by 0.4 mm (`auto_overlap_mm`'s default). A satin
    column sews that far past a rail that a shape sewn after it runs along, and 0.4 mm past any other
    (`auto_pull_compensation_mm`, new). A column's end under another column reaches its pull compensation.
  - With `turn_stitches` on, a tatami fill keeps the turns between its rows as stitches. Automatic fills
    turn it on, and each of their rows then has a needle point at the outline.
  - `stitchcraft_testkit::fabric::cover` measures what shows. No fabric shows inside a design, counting the
    base layer: a gap in the top thread passes only as a sliver, at most 0.4 mm² with the base layer under
    it or in the 0.4 mm along the design's outline that the base layer leaves, and the top thread leaves at
    most 0.5 % of the design bare. Both limits
    are settings (`auto_base_sliver_mm2`, `auto_base_bare_percent`), by which nothing sews differently. A
    design that turns the base layer off is held to no gap and 0.15 %, and is told that fabric may show
    (`SC-I0911`).
  - The test pictures and the traced pear don't leave a gap. The 4 traced dogs leave 19 slivers of 0.09 to
    0.335 mm², 3 of them reaching into the 0.4 mm along the outline that the base layer leaves, and 0.07 to
    0.35 % of their designs bare, where they left 44 gaps
    and 0.28 to 0.77 %. The base layer adds 675 to 1,027 stitches to a dog, which is 5 to 11 %. The pear sews 80 fewer.
  - A preview is drawn on fabric of any colour (`Settings::on` of the renderer, and the `fabric` key of a
    docs shot). The automatic digitizing page shows the pear and the running dog on black fabric beside
    cream.
  - The roadmap's order after this step is M13.21, which stitch a shape gets, then M13.20 and M13.17.
- M10.9: guided fill with its guide copied (`REQ-FILL-GDD-001` to `REQ-FILL-GDD-008`, `REQ-SVG-015`,
  `REQ-VC-023`). `fill_method` `guided_fill` sews Ink/Stitch's guided fill with its default strategy, which
  copies the guide, where it was skipped with `SC-W0011`.
  - The guide line is a path in the fill's group whose `style` starts with Ink/Stitch's guide-line marker,
    the first that isn't a satin column. A VectorCraft document groups a path named `stitch:guide` with the
    fill, as it does for a guided ripple. The fill copies the guide's first subpath, made one open line and
    lengthened past the fill at both ends.
  - The copies move a row spacing at a time, square to the line between the guide's ends or at
    `guided_fill_angle`, outward from the guide where it meets a part and otherwise from the copy nearest the
    part's centroid. Each is smoothed by `smoothness_mm`, its needle points start a `staggers`-th of a stitch
    further along than the row before's, `stitch_position_method` places them, and the part cuts it into the
    fill's lines. These are routed as a circular fill's pieces, after the tatami fill's underlay, the needle
    travelling under the lines still to sew.
  - New settings: `guided_fill_strategy`, `guided_fill_angle`, an angle that may be left empty, and
    `stitch_position_method`. Ink/Stitch's other strategies, parallel offset and buffer, are still skipped
    with `SC-W0011` until M10.10. The fill dialog offers the stitch positions. A choice left with one option
    is no longer declared, so the strategy isn't, and neither is the copy angle, which may be empty.
  - New codes: `SC-W0331`, a guided fill without a guide it can copy, sewn as a tatami fill with its own
    settings, and `SC-W0332`, which counts the parts the copies miss, each sewn as a tatami fill at the angle
    of the guide's ends. New deviations: `DEV-FILL-033` to `DEV-FILL-035`.
  - TS-17B gains a guided leaf in a fourth row for MC-12. The Test Sheet filter can't group a guide with its
    fill, so only `stitch testsheet` draws TS-17B from now on. The differential sews the leaf in Ink/Stitch
    too, and it agrees by every measure. Of the 157 glyphs of Barstitch cloudy, an Ink/Stitch font of guided
    fills, 2 agree and 155 differ as the ledger explains. The trims and jumps between its fills differ where
    their clip path's cut outlines start (`DEV-FILL-005`), and Ink/Stitch stops with an error on 3 of them
    (`DEV-FILL-034`). A user page has pictures of guided fills.
  - Golden changed: `TS-17B.pes`, for the guided leaf below M10.12's gradients. With the leaf after it, the
    third gradient's last colour ends on its square's side nearest the leaf, and so starts on the other.
- M13.15: the owner's dog photos as test pictures (`REQ-AUTO-025`, `REQ-AUTO-026`). The owner's 2 photos of
  her dog, each cut out by a mask checked by hand, are docs fixtures, with the 4 documents VectorCraft 0.22.0
  traced from them 100 mm tall in 6 and in 9 threads (`docs/fixtures/README.md` › The traced dogs). A test
  keeps each cut-out's hash.
  - The engine's cases digitize each dog and measure what shows (`tests/auto_photos.rs`). They take too long
    in the tests' debug build, so CI's `perf` job runs them in the release build. The conformance runner
    reports such a case as run there, and `conformance --check` checks that a step of `ci.yml` runs its file
    in the release build (`docs/src/design/conformance.md` › Cases in the release build).
  - Every dog's largest bare patch is under 1 mm², 0.92 mm² at most. The case lists the 3 stitches that
    still show where they should not, each with its cause. It fails on a stitch it doesn't list, and on a
    listed one that is gone. M13.16 removes them. The dogs' 102 to 131 jump threads are recorded as the
    design's limit, and the roadmap gains M13.17, which runs the thread under shapes sewn later instead.
  - 2 fixes came from the dogs (Fixed, below): a column's width is measured inside its own outline, and a
    rail cuts across slivers narrower than a thread. Pieces of the dogs are cases of the debug suite.
  - The automatic digitizing page shows the running dog: the cut-out, its trace and its stitches. A picture
    shot draws a PNG fixture on white.
- M14.1, a spike: ADR-0020 decides where StitchCraft's embroidery fonts live and which licences they may be
  under, and the reader of Ink/Stitch's font format is built (`REQ-FONT-002` to `REQ-FONT-008`). The owner
  accepted the decision on 2026-11-08, and creates the font repository before M14.2 pins it.
  - The fonts will be kept in `KaboomFox/stitchcraft-fonts`. This repository will pin them by a commit
    and the SHA-256 of its archive, as it pins the corpus. They will be StitchCraft's own fonts and
    Ink/Stitch's fonts under the OFL, CC0, CC BY or CC BY-SA, each with its licence file and a row of the
    repository's manifest. `stitch` will find them in the folders it reads, and the VectorCraft plug-in
    will build in those a list names.
  - Of the 131 fonts the corpus takes, 7 rest on a permission their originals' authors gave for Ink/Stitch
    alone, and stay out until their authors allow more. A person reads 10 more before they join.
  - `stitchcraft_svg::font::read` reads a font from the files of its folder. It reads `font.json`, each key
    Ink/Stitch reads at Ink/Stitch's default, and the glyph files of each direction. Each glyph is a design
    of its own, with the box and the baseline lettering places it by. The user's guide lists the keys on a
    new page, Font settings.
  - Read on 8 November 2026, the reader and Ink/Stitch's lettering find the same 21,502 glyphs in the 142
    fonts of the corpus's commit. 21,132 have the same box and baseline within a micrometre. The other 370
    differ where StitchCraft centres a viewBox of another shape than its page, or takes a folder's files by
    their names.
  - A case reads Ink/Stitch Small Font from the corpus and plans each of its 187 glyphs. CI fetches the
    corpus into every job that runs `cargo xtask ci`.
  - New codes: `SC-E1101`, `SC-W1102`, `SC-W1103`, `SC-W1104` and `SC-I1105`. The glyph differential cuts
    its glyphs with the reader's code, and xtask no longer reads XML itself.
- M13.13, a spike: ADR-0019 decides to cut a photo's subject out before VectorCraft traces it, as an
  option off by default. The owner accepted it on 2026-11-08, and M13.14 builds it.
  - `--subject` on `stitch plan` and `stitch export` is to make the picture's background transparent and
    crop the picture to its subject. Image Trace leaves out transparent pixels, so the background no
    longer traces into shapes.
  - MobileSAM, under the Apache-2.0 licence, cuts the subject out of a box that U²-Net-p finds or
    `--subject-box` gives, with `--subject-point` and `--not-subject` points. On the owner's 2 photos of her
    dog it kept the dog at an IoU of 0.985 and 0.988. U²-Net-p, U²-Net and IS-Net alone kept a tyre behind
    the running dog, 18 to 20 % of the dog's area. PhotoCraft's Remove Background, which runs without a
    model, kept the dog at 0.594 and 0.233, with much of the yard round it.
  - tract runs the models in `stitch` alone. `stitch` fetches them on first use from a StitchCraft release
    and checks them against SHA-256 sums the repository pins. A bug-report bundle replays from the traced
    document without them. `deny.toml` is to let `rand` and `getrandom` in through `tract-onnx-opl` alone,
    an exception the owner accepted with the ADR.
  - M13.14's requirements are written as planned, `REQ-CLI-014` to `REQ-CLI-019`.
- M10.12: linear gradient fill (`REQ-FILL-GRD-001` to `REQ-FILL-GRD-009`, `REQ-SVG-014`, `REQ-VC-022`).
  `fill_method` `linear_gradient_fill` sews Ink/Stitch's linear gradient fill, which was skipped with
  `SC-W0011`.
  - A fill's shape keeps its linear gradient, its start and end in the design's millimetres and its stops.
    The SVG reader places it as a viewer does, through the gradients its `href` names, in user units or in
    shares of the shape's box, after its `gradientTransform`. The VectorCraft reader places a gradient paint
    by its `geom`, or fits it to the object at its angle as VectorCraft does, in `stitch export` and in the
    fill's live effect.
  - Rows square to the gradient, a row spacing apart and staggered, cover each piece. Between 2 stops they go
    to the 2 colours in Ink/Stitch's fixed pattern, and a transparent stop leaves its rows out. Each colour's
    rows are routed as a tatami fill's, after the tatami fill's underlay in the first stop's colour, each
    colour a colour block in its own thread, trimmed after with `trim_after`. With `stop_at_ending_point`
    the last 2 colours sew on to the fill's end.
  - New codes: `SC-W0329`, a linear gradient fill without a gradient, whose colour fades out along `angle`,
    and `SC-W0330`, a stop passed over. The deviations ledger gains `DEV-FILL-031`, `DEV-FILL-032` and
    `DEV-SVG-027`.
  - The Test Sheet filter draws a linear gradient fill with its gradient paint, which VectorCraft keeps, so
    it draws TS-17B's gradients too.
  - TS-17B gains 3 gradients for MC-12 in a third row, and the differential sews them and 6 files of
    gradients in Ink/Stitch too. They agree by every measure, but where the ledger excuses them. A user page
    has pictures of gradient fills. Golden changed: `TS-17B.pes`, for its new row of gradients, below M10.7's
    herringbone.
- M10.11: guided ripples (`REQ-RIP-012` to `REQ-RIP-019`). A ripple stitch with a guide sews copies of its
  line along the guide, as Ink/Stitch's guided ripple does.
  - Along a guide line, each copy moves to its place and scales from `scale_start` to `scale_end` percent
    on `scale_axis`. It turns with the guide while `rotate_ripples` is on, and `render_at_rungs` sets a copy
    at each point of the guide.
  - A satin guide, a satin column or a guide of several subpaths, sets each copy across its rails where
    `satin_guide_pattern_position` places it, evenly spaced or at the rungs. `adaptive` places each copy
    wherever it clears the last. A closed line is centred between the rails, and an anchor line says which
    points of the line lie on them. The ripple's `reverse_rails` and `swap_satin_rails` read the guide's
    rails, and a column's.
  - `grid_size_mm` adds a grid across the ripple's lines, sewn after them, or first with `grid_first`.
    `manual_pattern_placement` sews the line through its own nodes. Clip paths cut a ripple's needle
    points, and each part of their area routes the pieces as a tatami fill routes its rows.
  - The SVG reader takes Ink/Stitch's guide lines and anchor lines from the shape's group, hidden ones too,
    as Ink/Stitch finds them. A VectorCraft document marks them with paths named `stitch:guide` and
    `stitch:anchor`.
  - New settings: `manual_pattern_placement`, `reverse_rails`, `swap_satin_rails`,
    `satin_guide_pattern_position`, `scale_axis`, `scale_start`, `scale_end`, `rotate_ripples`,
    `grid_size_mm` and `grid_first`. New code: `SC-W0409` for a guide that can't place copies.
    `SC-W0406` now names only a column's `push_compensation_mm`, and `SC-W0407` also a guide's places
    beyond 1,000. New deviations: `DEV-RIP-003` to `DEV-RIP-005`.
  - TS-17C draws 5 guided ripples at its bottom for MC-12. The differential sews each in Ink/Stitch too. The
    grid and the clipped zigzag agree by every measure, and the wave, the diamond and the circle by every
    measure that `DEV-RUN-002` leaves. Every one of the 324 glyphs of the Ondulamarif fonts agrees or
    differs as the ledger explains, and the known difference M10.8 left them with is gone.
  - A user page shows guided ripples in pictures.
- M10.7: herringbone tartans and an editor for setts (`REQ-FILL-TRT-012` to `REQ-FILL-TRT-016`,
  `REQ-VC-021`).
  - With `herringbone_width_mm` above 0 a tartan's rows lie in bands that wide, each band's rows slanting at
    45° the other way from the band before, as Ink/Stitch sews them. The warp is laid band by band, and the
    weft's rows are joined into a zigzag in each band and across the bands along each stripe's edges.
    `SC-W0324` is retired: a herringbone no longer sews straight rows.
  - A sett's code can be a threadcount of colour letters, `B/24 W4`, or the threadcount the Scottish
    Register of Tartans' search gives with its palette. The letters stand for the register's shades, in a
    table of StitchCraft's own, acknowledged in `NOTICE`.
  - The editor for setts (`generators::tartan::editor`) makes a sett from a code with the width of a
    thread, and writes its palette code and its `tartan` setting as Ink/Stitch's editor does.
  - VectorCraft's fill dialog shows the sett as text, labelled Sett, for the tartan fill. A text needs
    VectorCraft 0.14, so the fill effect now installs from 0.14, as the exporters do. StitchCraft Tartan
    (`--features tartan`), a filter from VectorCraft 0.15, sets the selected paths' sett from a code, the
    width of a thread and how the sett is laid, and says why when it can't (`SC-E0821`).
  - TS-17B gains a herringbone 3 mm wide, and the Test Sheet filter draws TS-17B. The differential sews it
    and a file of 4 herringbones alike in both programs, and the glyph differential the tartan fonts' 35
    herringbone glyphs, which were known differences. `DEV-FILL-030` excuses Colorful's F. Ink/Stitch breaks
    a weft line where its geometry library finds the line meets itself, and StitchCraft doesn't.
    `DEV-SAT-009` excuses Colorful's ’. Golden changed: `TS-17B.pes`, with the herringbone.
- M10.6: tartan fill without herringbone (`REQ-FILL-TRT-001` to `REQ-FILL-TRT-011`). `fill_method`
  `tartan_fill` sews Ink/Stitch's tartan fill, which was skipped with `SC-W0011`.
  - The sett is the `tartan` setting as Ink/Stitch's tartan editor saves it, a palette code of stripes that
    gives each a colour and a width. Warp and weft have the same stripes or their own, and the sett is
    mirrored or repeated, scaled, turned and moved.
    The list the editor writes for a repeated sett reads too. Stripes no wider than `min_stripe_width` sew
    as runs along their middles, after the fills.
  - Rows at `tartan_angle` to the stripes go to the warp and the weft in turns of `rows_per_thread`, their
    needle points the longest stitch apart. Each band's rows are joined along its edges, and each colour's
    lines are routed as a tatami fill's rows, after the tatami fill's underlay in the element's own thread.
    Each colour sews in its own thread, a colour block trimmed after with `trim_after`, and with
    `stop_at_ending_point` each colour ends where the fill ends. A stripe of the element's own colour sews in
    the element's own thread, so that a PES file writes the colour once.
  - New settings: `tartan`, `tartan_angle`, `rows_per_thread`, `herringbone_width_mm` and
    `stop_at_ending_point`. A tartan also reads the tatami fill's `skip_last` as Ink/Stitch's does. Its runs
    read `bean_stitch_repeats`, and `max_stitch_length_mm` applies to it. New codes: `SC-E0323`,
    `SC-W0324`, `SC-W0325`, `SC-W0326`, `SC-W0327` and `SC-W0328`. A herringbone sews straight rows until
    M10.7, and says so.
  - VectorCraft's fill dialog offers the tartan's numbers, but no sett before M10.7, so a tartan made there
    sews Ink/Stitch's default sett. The compatibility contract lists the `tartan` attribute as registered.
  - A tartan in a run of M10.15's underlays first sews its underlay and its top as 2 layers, as the other
    fills do. Most tartans sew in several threads, and so join no run.
  - TS-17B is drawn with 5 tartans for MC-12, and the differential sews them and 4 files of tartans in
    Ink/Stitch too: they agree by every measure. Its wxPython stand-in raises `PyNoAppError` for
    `wx.Colour`, as wxPython does without an app, so Ink/Stitch reads a tartan's colours as from the
    command line. The glyph differential now sews the 5 tartan fonts' glyphs, which it listed until now.
    The 35 that set a herringbone are known differences until M10.7, and so is the S-stitch satin column of
    Colorful's ’, which starts elsewhere than Ink/Stitch's. A user page has pictures of tartan fills. Golden
    added: `TS-17B.pes`.
- M10.8: ripple stitch, between rails and towards a target point (`REQ-RIP-001` to `REQ-RIP-011`). A stroke
  whose `stroke_method` is `ripple_stitch` sews lines that spread out from it, as Ink/Stitch's ripple stitch
  does, all of them one running stitch. A stroke of 2 lines or more is a satin column's rails and rungs, and
  its lines run from the first rail to the second. Copies of a stroke's one open line shrink to its target
  point, and a closed line spirals in to it. The target point is Ink/Stitch's `target_point` command, or in
  a VectorCraft document a path named `stitch:target` grouped with the stroke, and otherwise the centroid of
  the line's hull. The settings are Ink/Stitch's, with its names and defaults: `line_count`,
  `min_line_dist_mm`, `exponent`, `flip_exponent`, `skip_start`, `skip_end`, `flip_copies`, `join_style`,
  `staggers` and `reverse`. Each line is sewn with the running stitch's length and tolerance, and the
  ripple with repeats and bean stitch.
  - New codes: `SC-W0406` for what M10.11 sews, which a ripple leaves out. `SC-W0407` for more than 1,000
    lines, and `SC-W0408` for skips that would leave out every line.
  - TS-17C draws 3 ripple stitches in green at its bottom, below M10.15's crossing columns. The differential
    sews each in Ink/Stitch too. The ripple along a column agrees by every measure. The wave and the spiral
    agree by every measure but the overlap of their threads, which `DEV-RUN-002` explains: their copies are
    made from their line's running stitch.
  - In the glyph differential, 144 of the 324 glyphs of the 3 Ondulamarif fonts agree and 141 differ as the
    ledger explains, which excuses a ripple's threads by `DEV-RUN-002`. The 39 whose ripples follow a guide
    line are known differences, left to M10.11.
  - An `inkstitch` case of a sheet may judge a part of it alone, the elements whose ids start with its
    `elements`.
  - A legacy fill still names its `reverse` (`SC-W0105`), which a ripple stitch now reads too. Ink/Stitch
    reads a fill's `reverse` for its legacy fill alone, and a fill of another method now leaves it to its
    node's stroke without a word, where `SC-W0105` named it before.
  - Golden changed: `TS-17C.pes`, for the ripple stitches at the bottom.
- M10.15: underlays first (`REQ-ASM-008` to `REQ-ASM-010`), as ADR-0018 decided. Consecutive elements in one
  thread that set `underlays_first`, a toggle every stitch type shares, StitchCraft's own and off by
  default, sew all their underlays before any of their top stitches. A trim or a stop ends a run. An element
  alone sews as it does without the setting, and the new note `SC-I0506` says so.
  - Satin columns and tatami, contour, meander and circular fills sew their underlay and their top as 2
    layers, from one reading of the element and within its work. Their top stitches take the random numbers
    they take without the setting. An element without underlay sews whole with the top stitches.
  - Each stitch family's dialog in VectorCraft shows the toggle in a section Sewing order. An SVG shape keeps
    it as `inkstitch:underlays_first`, which Ink/Stitch doesn't read, and `SC-W0802` names it on a group. A
    route's runs under a column keep it, so that the route sews its underlays along it.
  - TS-17C sews 2 red satin columns that cross, as drawn beside the same 2 with their underlays first, for
    MC-12, below its network of lines, and a how-to page shows them. The differential's file of TS-17C
    leaves that pair out, as Ink/Stitch would sew it otherwise. Golden changed: `TS-17C.pes`, for the new
    pair.
- M10.13: auto-run routing (`REQ-ROUTE-009` to `REQ-ROUTE-013`, `REQ-VC-020`). `stitchcraft_engine::route`
  routes running stitches as Ink/Stitch's Auto-Route Running Stitch does, with `Tool::Runs`. With Add nodes
  at intersections, each stroke's lines are cut where they cross themselves and each other, and where 2
  pass within 50 CSS pixels (13.2 mm) of each other, at their nearest points. The pieces are routed through
  M10.4's graph, a piece passed twice runs under the others first without repeats or bean stitch, a stretch
  on top keeps its stroke's settings with an even number of repeats lowered by 1, and with Trim jump
  stitches a jump longer than 0.75 mm trims. Each tool declares its own options, `Tool::options`. In
  VectorCraft, the heavy filter StitchCraft Auto-Route Running Stitch (`--features route-runs`) replaces the
  selected strokes with the route. New code: `SC-W1004`, for more lines than are cut. TS-17C draws a network
  of 6 lines below its letters, as drawn and routed, and the differential routes it with Ink/Stitch's tool
  with each option. Golden changed: `TS-17C.pes`, for the network below the letters. Fixed: with Preserve
  order, M10.4's route sewed a jump where a piece already joined the jump's ends.
- M8.6: the first run of every glyph of Ink/Stitch's fonts, explained (`REQ-FONT-001`). On 3 November 2026
  it found 56 glyphs that differ beyond the ledger and 11 that didn't sew, in 20 fonts. 2 were bugs, now
  fixed, and the ledger explains the others by their causes. Run again on those fonts, 4,644 of their 4,961
  glyphs agree and 317 differ as the ledger explains, and none differ otherwise or didn't sew.
  - `--font NAME` sews the glyphs of the fonts it names alone. The fonts a weekly run found differing then
    sew again in minutes.
  - A glyph of one empty path agrees. Ink/Stitch doesn't write a file of it and says it didn't find an
    element to sew, and StitchCraft writes none with `SC-E0010`. Ink/Stitch failing with another message
    still fails the glyph.
  - An excuse of `conformance/inkstitch/glyphs.toml` may name the glyphs it holds for (`glyphs`), where only
    the drawing of a few glyphs shows the cause. One that names `sewn` among its measures explains a glyph
    that only one program sews, as AGS Garamond's Đ, of which Ink/Stitch doesn't write a file.
  - `DEV-SAT-013`: a rung that rounding leaves a hair short of a rail meets it, where Ink/Stitch's exact test
    takes it for a rail. `DEV-FILL-029`: cross stitch parts that reach equally far left go in a fixed order,
    where Ink/Stitch keeps shapely's after it repairs and grows the shape. The glyphs of the run are
    evidence for `DEV-RUN-002`, `DEV-RUN-003`, `DEV-FILL-001`, `DEV-SAT-009` and `DEV-FMT-001`.
  - The differential leaves out Ink/Stitch's jumps that go nowhere within a colour block too, as many as its
    file has trims more than StitchCraft's. pystitch writes a jump after lock stitches that an element forces
    as it writes one after a trim of the plan.
- M10.4: auto-satin routing. `stitchcraft_engine::route` routes satin columns, and the strokes among them,
  as Ink/Stitch's Auto-Route Satin Columns does. Each column is cut into pieces at most 1 mm long along its
  centre line, and the groups of pieces are joined by the shortest jumps in all. A stretch passed twice is
  run under the satin that covers it, and long jumps are trimmed. Its options are Ink/Stitch's, declared once. In VectorCraft, the
  heavy filter StitchCraft Auto-Route Satin Columns (`--features route-satins`) replaces the selection
  with the route in one undo step, from the paths named `stitch:route-start` and `stitch:route-end` when
  they are selected, which `stitch export` leaves out. New codes: `SC-E1001`, `SC-I1002`, `SC-W1003` and
  `SC-E0820`. TS-17C is drawn with its letters as drawn and routed, and the differential routes them with
  Ink/Stitch's tool too. A how-to page shows the route. Golden added: `TS-17C.pes`.
- M10.2: the other cross stitch methods and the turned grid (`REQ-FILL-CRS-008` to `REQ-FILL-CRS-012`).
  `cross_stitch_method` sews each of Ink/Stitch's 12 methods, of which 10 were skipped with `SC-W0011`,
  and `cross_rotation` turns the grid.
  - An upright cross sews a `+` in each cell, its bar across and then its bar down. Dense upright crosses
    add a second grid of them half a cell left and up, whose middles are the first grid's corners. Between
    a double cross's 2 diagonals lies an upright cross, and a Smyrna cross sews one over them. Flipped,
    each bar lies where the bar a quarter turn from it lies, on the same grid.
  - Every full cross is a stack of bars, sewn as a loop from one of its ends back to it by M10.1's
    generator. The crosses that share an end sew in one run, each joining it at an end of its top bar
    where it can. A cross the run reaches only at an end of a lower bar ends with a stitch back from its
    middle, which then lies on top. `SC-W0321` names the shortest stitch of each kind of cross.
  - A half cross sews one diagonal in each cell, `\`, or `/` flipped. The diagonals that run on from cell
    to cell are rows, routed as a tatami fill's rows with underpath off. Between rows the needle is sent
    along the outline and holes of each piece of cells, and 2 cells that meet at a corner join through
    it. Each stitch of a row lies an odd number of times, and an even `cross_thread_count` sews the odd
    count above it (`SC-W0322`).
  - `cross_rotation` turns the grid clockwise for a positive angle. On the canvas's grid it turns about
    the point the offset names, as Ink/Stitch turns it. With `canvas_grid_origin` off the grid starts at
    the turned part's corner, so that a part turned with its grid sews its crosses turned with it, as
    lettering along a path will turn a glyph's (M14.3). A whole number of quarter turns is exact.
  - The ledger's entries for the row Ink/Stitch's offset leaves out (`DEV-FILL-025`), the flipped
    crosses' grid (`DEV-FILL-026`), a thread count of 1 (`DEV-FILL-027`) and the order of the crosses
    (`DEV-FILL-028`) now cover the new methods.
  - TS-17A's M10.2 part is drawn for MC-12. Squares of upright, dense upright, double and Smyrna crosses
    sew in green, and squares of half crosses, plain and flipped, and a square turned 30° with its grid in
    black. It sews in Ink/Stitch as in StitchCraft by every measure of the differential, 10,305 stitches
    against 10,303. So does a case of each full cross's flipped variant, turned grids, and half crosses
    round a hole, through cells that meet at a corner and in 2 pieces of one part, 1,077 stitches in both.
    And so does each of the 162 glyphs of Jersey 15, the font of double crosses, in the glyph differential,
    170,892 stitches in both.
  - The test harness mirrors a half cross's method with its design and turns `cross_rotation` the other
    way, so that a mirrored or turned design sews the same crosses mirrored or turned.
  - The user's guide shows each method, the half crosses and the turned grid in pictures, and the design
    page says how each is sewn.
- M10.5: several threads in one element (`REQ-ASM-006`, `REQ-ASM-007`, `REQ-AUTO-024`, `REQ-THREAD-003`),
  as the tartan fill (M10.6) and the linear gradient fill (M10.12) will need them. A generator gives each
  run of needle points a thread of its own, or leaves it in its element's, and says which runs end a
  colour block (`generators::Colour`, `Stitched::colours`, `Generated::colours`).
  - Assembly changes thread inside an element as it changes it between 2 elements, with its locks as
    `ties` allows and a jump to the new colour block. The plan's first colour block takes the thread of the
    first group sewn.
  - With `trim_after` on, each colour block is trimmed after, and the stop comes only after the element's
    last group. A tartan's underlay ends no colour block, and no trim follows it. That is Ink/Stitch's
    plan, read at `d59c9ab` and run as a black box on a gradient of 3 stops, in one part and in 2, and on a
    tartan of 3 colours.
  - The sewing order of automatic digitizing and `--sort-colours` moves such an element as one, its
    colours together and in their order. It reads the thread an element starts in and the one it ends in,
    and `SC-I0907` counts the thread changes inside it.
  - The machine files, the previews, the report and VectorCraft's exporters show each thread. A live
    effect still draws every group with its object's own paints, so a tartan's preview will show one
    colour.
  - Until a stitch type gives its groups threads of their own, the cases give assembly the groups such a
    generator will give (`stitchcraft_testkit::designs::threaded`). The golden files of
    `cargo xtask conformance` stay as they were.
- M10.14, a spike: per-layer ordering will be a setting of each element, and ADR-0018 records why.
  Consecutive elements that set `underlays_first` and sew in one thread will form a run, which sews all
  its underlays before its top stitches. Where 2 satin columns cross, both underlays then lie under both
  tops, and MC-12 will sew TS-17C's pair both ways to compare them.
  - The setting is a toggle among the settings every stitch type shares, StitchCraft's own and off by
    default. Its reference entry and its row in each stitch family's dialog in VectorCraft come from the
    registry, and a group's effect gives it to every path in the group.
  - SVG files keep it as `inkstitch:underlays_first` on each shape. Ink/Stitch, read at `d59c9ab`, doesn't
    read the attribute and sews such a file element by element, as StitchCraft sews it with the setting
    off. Its sew stack orders the layers of one element, and isn't planned.
  - A trim, a stop or another thread ends a run, and a run has one thread. The design's colour changes stay
    as they were, each a stop to rethread on a home machine. An element's underlay and top are generated
    apart, with neighbours of their own. The needle goes back from a run's last underlay to its first top
    stitch.
  - Automatic digitizing and lettering don't set it. The engine pipeline's design describes runs, and
    M10.15 builds them.
- M8.6: the fonts of Ink/Stitch as a corpus of the differential (`REQ-FONT-001`). `cargo xtask corpus`
  fetches the archive of inkstitch/embroidery-fonts at `c7e3a05`, the commit
  `conformance/inkstitch/fonts.toml` pins, checks its SHA-256 and unpacks it in a cache outside the
  repository. It takes the 131 fonts whose licence file names the OFL, CC0, CC BY or CC BY-SA first, and no
  font file is committed.
  - The differential's `fonts` case sews each glyph in both programs as a design of its own, cut out of its
    glyph file with the other glyphs left out. Every night it sews 4 glyphs of each font, and every Sunday
    all 21,179 in 6 parts (`--every-glyph`, `--shard`). The glyphs of stitch types StitchCraft doesn't sew
    yet are listed.
  - Of the sample's 524 glyphs, 357 agree by every measure, 98 are listed and 69 differ as the ledger
    explains, for the glyphs `conformance/inkstitch/glyphs.toml` names. Of a twentieth of every glyph, 1,059
    glyphs, 699 agree, 238 are listed and 122 differ as the ledger explains. A glyph neither program writes
    a file of agrees, as Apex simple small's U, whose satin column neither can sew.
  - The differential undoes 3 more deviations in Ink/Stitch's file to check their excuses: the threads named
    by other entries of Brother's palette (`DEV-THREAD-001`), the stitches fitted to the machine's longest and
    shortest (`DEV-FIN-001`) and the needle point sewn at a move-to that draws nothing (`DEV-SVG-011`). An
    excuse for running stitches counts only where the threads lie within 0.3 mm of each other (`DEV-RUN-002`).
  - `DEV-SVG-025` says that a viewBox of another shape than its page is centred, where Ink/Stitch leaves it at
    the top left corner, and `DEV-SVG-026` that Ink/Stitch's stitch patterns aren't applied.
  - The `inkstitch` action turns Ink/Stitch's debug log off, with which a glyph took 10 seconds against 1.6.
    Ink/Stitch's settings file is written only when it holds something else, and whole, so that glyphs sewn
    side by side never read it half written, which would turn the cache on.
- M10.1: cross stitch with simple crosses (`REQ-FILL-CRS-001` to `REQ-FILL-CRS-007`). A fill whose
  `fill_method` is `cross_stitch` sews a cross in each cell of a grid laid over it that it covers
  `fill_coverage` percent of, as Ink/Stitch sews its simple crosses.
  - The grid's cells are `pattern_size_mm` wide and tall. It and `cross_offset_mm` take 1 length or 2,
    which the registry's `LengthPair` kind reads, as it reads a satin's pull compensation for each side.
    The grid's lines pass through the canvas's origin, or with `canvas_grid_origin` off through each
    part's top left corner, and `cross_offset_mm` moves them left and down. A VectorCraft document's
    canvas origin is the origin of its coordinates, where a new document's first artboard has its top
    left corner.
  - Each part is grown by `expand_mm` first. The share of each cell it covers is worked out exactly, row
    by row, and a cell covered `fill_coverage` percent, less a ten-thousandth of a percent, sews a cross.
    A part that covers no cell so much sews nothing (`SC-W0319`).
  - Each cross is a loop from a corner back to it, its `\` diagonal under its `/` one, through its middle
    between them. `simple_cross_flipped` lays the `/` diagonal under, on the same grid.
    `cross_thread_count` passes lie on each half of each diagonal, an even count of 2 or more
    (`SC-W0320`). A stitch longer than `max_cross_stitch_length_mm` is split into equal stitches, and a
    grid too fine for the machine's shortest stitch is named (`SC-W0321`).
  - Crosses that share a corner sew in one run, each joining it at a corner of its top diagonal where it
    can. The group nearest the end sews last, and the others nearest the needle first. A part of one
    group first runs from the needle to its end through the middles of its crosses.
  - The 10 other methods, half, upright, dense upright, double and Smyrna crosses and their flipped
    variants, come with M10.2, and an element set to one is skipped (`SC-W0011`). `cross_rotation` stays
    planned.
  - Every cell within the part's bounds costs a unit of work before any is looked at. A row of cells, and
    each cross, must fit in the stitches left. A fine grid over a large part then ends with `SC-E0004`
    before it takes memory (`REQ-GEN-004`).
  - Where StitchCraft differs on purpose, the ledger says how, for a part that a negative `expand_mm`
    shrinks away (`DEV-FILL-024`), the row above the first line that Ink/Stitch's offset leaves out
    (`DEV-FILL-025`), Ink/Stitch's flipped crosses on a turned grid (`DEV-FILL-026`), a thread count of 1
    (`DEV-FILL-027`) and the order of the groups and crosses (`DEV-FILL-028`). `DEV-PRM-001` adds a
    fraction in `fill_coverage`, which Ink/Stitch sews at its default.
  - TS-17A's M10.1 part is drawn for MC-12. Squares of simple crosses on grids of 2 and 3 mm with 2 and 4
    threads sew plain and flipped, beside a K whose slanted edges cut their cells in half. Its samples lie
    on the canvas's grid, and VectorCraft's Test Sheet filter moves the sheet by multiples of 6 mm, which
    keep them there. It sews in Ink/Stitch as in StitchCraft by every measure of the differential, 5,299
    stitches in both, and so does a case of offset grids, cells of 2 lengths, split stitches and a disc.
  - The user's guide shows cross stitch in pictures, and its design page says how it is sewn. The
    parameter reference reads a choice's kept values as its help says, where it said that each sews as
    another, which a cross stitch method of M10.2 doesn't.
- M8.13: custom locks drawn as paths (`REQ-LCK-005`, `REQ-LCK-006`). A `lock_custom_start` or
  `lock_custom_end` written as SVG path data sews as Ink/Stitch sews it, where the half stitch was sewn with
  `SC-W0503`. The path is drawn in millimetres and scaled by `lock_*_scale_percent` about its last node but
  one, which goes where the stitching starts or ends. Its last segment is turned along the first stitch into
  the stitching and left out. A tie-in sews the nodes before it in order, and a tie-off the same lock
  backwards. Each command ends at a node. The needle sews straight to a curve's or an arc's end, and a
  closepath's node is where its subpath started.
  - The engine reads the path from the setting's text with `svgtypes`' path-data parser, which the SVG
    adapter reads a path's `d` with. A drawn lock then sews alike from an SVG file and from a VectorCraft
    document's effect. `cargo xtask layers` allows `svgtypes` in the engine.
  - The text is untrusted. It is read up to its first error, and to 100 nodes at most. Each command costs a
    unit of work. A node where the node before it is is left out. A path of fewer than 3 nodes or more than
    100, whose last segment has no length, that reaches farther than 10 m, left with no stitch, or with a
    stitch shorter than 0.2 mm even at 500 %, sews the half stitch, and `SC-W0503` says why. A lock whose
    stitches would be shorter than 0.2 mm is enlarged as a whole, as the other drawn locks are
    (`SC-W0502`). `DEV-LCK-001` says where Ink/Stitch sews a path otherwise.
  - A differential case sews 8 drawn locks of each kind of command at both ends of 4 lines, and both
    programs sew it alike by every measure.
  - TS-16 gains 2 black lines locked with drawn locks for MC-11, so it has all its parts.
- M10.3, a spike: the routing tools will come to StitchCraft as one function of the engine, and ADR-0017
  records why. The function routes as Ink/Stitch's Auto-Route Satin Columns and Auto-Route Running Stitch
  route. In VectorCraft, 2 heavy filters will call it. A filter will replace the selected paths with the
  routed objects in one undo step, as Stroke to Satin replaces a line. Each piece then previews with its
  effect and can be edited. Lettering will call the function for a font whose `auto_satin` is on, as
  Ink/Stitch's lettering routes Ink/Stitch Small Font and Medium Font. M15.8 will call it inside a ported
  glyph.
  - `stitch plan` routes no element the user drew, and a design sews in the order it is drawn. A pass of
    `stitch plan` would sew a route that VectorCraft can't show and nobody can correct.
  - Routing doesn't start from M13.3's order. It takes the order Ink/Stitch's tools take, which the
    differential checks it against.
  - Objects named `stitch:route-start` and `stitch:route-end`, selected with the paths, mark where a route
    starts and ends, as Ink/Stitch's `autoroute_start` and `autoroute_end` commands mark it.
  - A satin column is cut in 2 at one of its pairs, the kind of cut it ends at. Each piece keeps the
    column's settings and the rungs that cross both its rails, with a rung more where it would be read
    back with other rails.
  - `stitch route` waits for M8.12's document writer, after 1.0. The design pages gain a page on the
    routing tools, which M10.4 and M10.13 fill in.
- M8.7: clipping in VectorCraft documents (`REQ-VC-017`, `REQ-GEN-005`). What a clip group or a clipping
  layer holds sews only what shows inside its clipping object, as an SVG file's shapes sew inside their
  clip paths from M8.5. The VectorCraft reader makes the clipping object's area a clip of each element
  inside, however deep, and the engine cuts them.
  - VectorCraft clips to the clipping object's area whatever its paints, hidden or not. A path's area is
    the one its fill rule fills, and a compound path's is its paths' together by its own rule. A nested
    clip group's is its clipping object's, and another group's or a layer's that of its members that show,
    a Shaper group's sources left out. A guide or a symbol doesn't add to it, as in VectorCraft. Clip
    groups inside one another give one clip each.
  - A fill's area and a stroke's lines are cut, and a satin column sews whole (`SC-W0217`). Art wholly
    outside its clipping object isn't sewn (`SC-W0013`). The clipping object's own paints aren't cut to its
    clip, as VectorCraft paints its fill inside it and its stroke over its edge.
  - `SC-W0807`'s note that the clipping isn't applied is gone. It names what the reader can't read in a
    clipping object, which stays out of the clip: text, whose glyphs need VectorCraft's fonts, an image, a
    placed document and a live object. `SC-W0808` names a clipping path whose geometry can't be used.
    `SC-W0807` names a clipping object under StitchCraft's effects too, as VectorCraft clips the preview to
    the stitches they draw of it.
  - A clip's shapes are shared by the elements it cuts (`Clip::shapes`), so that a clip group of many
    objects, or an SVG group's clip path, holds them once.
  - The Level B case `clipping-mask` makes a clipping mask of a fill, a stroke and a square in their middle
    with Make Clipping Mask. Every needle point sews inside the square, and the PES and DST exporters write
    what `stitch export` writes. TS-12 asks MC-5 whether clipped art sews as VectorCraft shows it.
- M8.10: clones (`REQ-SVG-012`, `REQ-SVG-013`). The SVG adapter sews a clone, a `<use>` of an element other
  than a command's symbol, as Ink/Stitch sews it. The elements of what it shows sew in the clone's place in
  the document's order, each named after the clone (`svg:clone1/square:fill`). What it shows is drawn as a viewer
  draws it, under the use's transform, `x` and `y`, with the style it inherits from the use, and a symbol is
  fitted to the viewport the use gives it. There `context-fill` and `context-stroke` paint with the use's fill
  and stroke.
  - The commands tied to the source move with the clone. So do those in the source whose connectors are in
    it too. The clone's own `trim_after` and `stop_after`, and its trim and stop commands, trim
    or stop after the last of what it sews, and its shortest stitch and jump apply to all of it.
  - A fill's angle turns with the clone as Ink/Stitch turns it. The clone's own `angle` replaces it, and
    `flip_angle` reverses it. The compatibility contract shows these 3 clone settings as applied.
  - A clone whose `clone` setting is off sews nothing (`SC-I0805`). A clone that shows itself, directly or
    through other clones, is left out (`SC-W0804`), where Ink/Stitch fails, and so is one inside more than 16
    others (`SC-W0802`). The ledger says where Ink/Stitch sews a clone otherwise (`DEV-SVG-021` to
    `DEV-SVG-024`).
  - 6 differential cases sew clones turned, with an angle and a flip of their own, of a group, of a clone and
    of a symbol. Both programs sew each alike by every measure but a symbol's size, which Ink/Stitch doesn't
    fit to its viewport (`DEV-SVG-022`). The differential runs Ink/Stitch with its stitch-plan cache off, which
    gave a clone the stitches of an earlier file. The test kit writes a clone as a `<use>`, and each command in
    a group with its connector.
  - TS-16 gains a clone of its red fill, turned 45° right, for MC-11.
- MC-6: TS-11A, the sampler of M7's new strokes and satins, so every sheet MC-6 sews is drawn. A band to a
  thread, most samples hooks, straight and then turning a quarter circle, in rows that turn back on each
  other so the needle never comes to a sample where it would sew a jump's thread down. Zigzag strokes 1, 2
  and 4 mm wide at spacings of 0.4, 1 and 2 mm, and a line whose stitches turn 45°. E-stitches 3 and 5 mm
  wide at spacings of 2 and 3 mm round an appliqué square and 4 circles, the fabric laid at one stop and
  trimmed at the next. S-stitches 6 and 10 mm wide at spacings of 0.4 and 0.6 mm, the 10 mm ones split at
  3 mm by the default and the staggered methods. Zigzag satins 4 and 8 mm wide at spacings of 0.4 and 1 mm,
  each beside a satin column of the same width and spacing, and one over a contour underlay. The Test
  Sheet filter draws it in VectorCraft.
  - Sewn by Ink/Stitch at `d59c9ab` as a black box, the sheet agrees with StitchCraft by every measure of
    the differential (`REQ-RUN-013`, `REQ-SAT-029`): 4,632 stitches against 4,709, the same size, threads,
    trims and jumps, and footprints that overlap by 0.993.
  - The checks that sew every sheet mirrored, turned and drawn again leave out what a zigzag stroke and an
    E-stitch don't keep by design, as Ink/Stitch sews them: a zigzag mirrored or drawn from its end
    zigzags from the other side, and an E-stitch drawn from its end spikes elsewhere along it.
- M8.9: the turn on export (`REQ-ASM-005`). Ink/Stitch's design setting `rotate_on_export` turns the plan
  about the hoop's centre once the origin is there, before the hoop is checked, as Ink/Stitch turns the
  machine file it writes. 90 turns the design right and -90 left, and any other number of degrees that
  much, as Ink/Stitch's writer does. A whole number of quarter turns rounds nothing.
  - The SVG adapter reads it from the file's metadata (`REQ-SVG-005`), where `SC-W0802` named it as not
    applied, and names text that isn't a number. VectorCraft's Design Settings filter keeps it with a
    document, a choice of none, left and right (`REQ-VC-013`). The test kit writes it.
  - 2 differential cases turn a design 90 and 45 degrees about an origin off its middle, with a stop
    position. Both programs sew each alike by every measure.
  - TS-16 is written turned right for MC-11: its shapes sew 100 mm wide and 40 mm tall, the red fill at the
    right.
- M8.8: the design's origin and stop position (`REQ-ASM-005`). Ink/Stitch's `origin` command gives the
  design its origin, which goes to the hoop's centre, and its `stop_position` command the stop position,
  which the frame moves to before each stop. Each is the point where its symbol is placed, wherever it is,
  in `<defs>` and hidden layers too, as Ink/Stitch finds them (`REQ-SVG-003`). In a VectorCraft document,
  objects named `stitch:origin` and `stitch:stop-position` mark them, each at the middle of its anchors
  (`REQ-VC-009`).
  - 2 origins, or 2 stop positions in a design with a stop, end planning with `SC-E0819` (new). Ink/Stitch
    doesn't write a machine file of them either. A command or a marker whose place doesn't read is named and
    left out (`SC-W0802`, `SC-W0807`).
  - The differential measures each file's place too, within 0.5 mm each way. The place is the middle of
    the file's box, from where the machine starts. Its new case sews an origin in a moved and scaled group
    and a stop position in a hidden layer, which both programs sew alike by every measure.
  - The test kit writes a design's origin and stop position as Ink/Stitch's commands (`REQ-PRM-003`).
  - TS-16 gains its M8.8 part for MC-11. Its origin lies on the blue column's top edge, 10 mm in from its
    left end. A stop after the blue column sends the frame to a stop position 20 mm right of the fill and
    10 mm above it. Ink/Stitch sews the sheet as StitchCraft does by every measure of the differential,
    the place among them.
- M8.5: clip paths (`REQ-SVG-011`, `REQ-GEN-005`). A shape that a `clip-path` cuts sews only what shows of
  it. The SVG reader reads the clip paths of a shape and of the groups, links and switches round it, each
  a clip of its elements (`Element::clips`), and the engine cuts them for every reader.
  - A clip path is its children's areas together, each by its `clip-rule`, in the user space of what it
    clips, or in shares of a shape's box with `objectBoundingBox`. A group in one counts, as Inkscape draws
    it, and a clip path's own `clip-path` cuts it too. Children that aren't displayed are left out, as are
    lines and text, and text is named.
  - A fill's area is cut before its underlay, `expand_mm` and its method see it, as Ink/Stitch cuts it. A
    stroke's line is cut where it crosses the clip, and each piece sews on its own. Left whole, a subpath
    sews as drawn. Satin columns are sewn whole, as in Ink/Stitch, and `SC-W0217` names each. A shape
    wholly outside its clips, or under an empty clip path, isn't sewn, with `SC-W0013`. Automatic
    digitizing cuts its shapes first, so that what shows of them is digitized.
  - What isn't applied of a clip path is named (`SC-W0802`), and the note that clipping isn't applied is
    gone. An Inkscape power clip is read from its clip path, as a viewer draws it.
  - The ledger says where Ink/Stitch builds a clip otherwise. Ink/Stitch pools the children's subpaths, and
    leaves out where 2 children overlap (`DEV-SVG-016`). It drops a clip path's transform (`DEV-SVG-017`)
    and ignores a link's or a switch's clip path (`DEV-SVG-018`). A shape whose clip path is empty sews
    whole there (`DEV-SVG-019`), and a power clip goes by its settings (`DEV-SVG-020`). Each piece of a cut
    closed zigzag is closed (`DEV-RUN-009`), and a line that touches its clip at a point sews whole
    (`DEV-RUN-010`). 7 differential cases sew clip paths in both programs, 2 that agree and 5 that differ
    as the ledger says.
  - TS-16 gains its clip part for MC-11, a square cut by a circle to a green quarter disc and a black
    zigzag cut into 2 pieces. Ink/Stitch sews the sheet as StitchCraft does by every measure of the
    differential: 3,026 stitches against 3,212, the same size, threads, trims and jumps, and footprints
    that overlap by 0.99.
  - The transform harness of the sheets moves an element's positions and clips with its shape, which it
    left where they were.
- M8.4: start and end positions (`REQ-GEN-001`) and the target point (`REQ-FILL-CIR-008`). Ink/Stitch's
  `starting_point` and `ending_point` commands, and objects named `stitch:start` and `stitch:end` in a
  VectorCraft document, say where the elements of their shape start and end, in place of the needle before
  them and of what the next element offers. A fill starts nearest its start position and ends nearest its
  end position by every method, the legacy fill sewn as a tatami fill among them, but for the contour fill's
  end, which lies where its rings end. In parts, its first part starts nearest the start position, and each
  part after where the part before ended (`DEV-FILL-023`). A satin column sews a stitch at its start
  position and follows its line to its first stitch, and ends at its end position unless that lies within
  5 CSS pixels of the line's end, whatever its nearest-point settings say. Strokes start and end where they
  are drawn, as in Ink/Stitch. The element before a fill or a satin column with a start position ends nearest it
  (`DEV-SAT-012`). A circular fill turns round Ink/Stitch's `target_point` command. In a file of version 1
  or 2, a start or end command works at its connector's end on its object, as Ink/Stitch's update moves
  it, and `SC-I0818` counts the commands moved. A shape digitized automatically places its own, and the
  readers say its commands and markers aren't used.
  - The SVG reader places a command where its symbol's `<use>` is, under the transforms above it, as
    Ink/Stitch does, and the VectorCraft reader a marker at the middle of the box round its anchors. Of 2
    commands or markers of a kind, the first counts, and `SC-W0807` names a marker that isn't used.
  - TS-16, the sheet MC-11 sews beside Ink/Stitch's machine file of it, starts with M8.4's part: a fill and
    a satin column that start and end at their positions. The differential keeps Ink/Stitch's PES file of
    each sheet beside the SVG file it sewed, for a checkpoint to sew.
  - Differential cases: TS-16, and 3 squares whose start and end commands make the needle jump between
    them, with a satin column that starts and ends at commands below it. The same squares in a file of
    version 2 check the update's move, and a circular fill turns round its target point.
- M8.11, a spike: `stitch import-inkstitch` will bring Ink/Stitch files into VectorCraft as documents
  whose objects have StitchCraft's effects. ADR-0016 records why. VectorCraft keeps an SVG file's
  `inkstitch:*` attributes from import to export since 0.17, but doesn't give a filter or a live effect
  any of them. Its import drops the connectors that tie commands to objects, the design settings, the
  file's version and the settings of a clone's source, so a document opened that way would sew otherwise
  than `stitch plan` sews the file. From M8.12 the VectorCraft adapter names an object that keeps
  Ink/Stitch's attributes, with `stitch import-inkstitch` as the hint.
- M7.9: circular fill, sewn as Ink/Stitch sews it (`REQ-FILL-CIR-001` to `REQ-FILL-CIR-007`). A double
  spiral turns round each part's centroid. Its rings lie `row_spacing_mm` apart out to 2 spacings past the
  part's farthest point, or fade towards `end_row_spacing_mm` there. It turns in on every other ring and
  back out between them, and the part's outline and holes cut it into pieces, sewn after the tatami fill's
  underlay.
  - The pieces are routed as a tatami fill's rows are, each sewn once. The needle runs between them under
    the pieces sewn later, at the fill's `angle`, or along the outline with `underpath` off.
    `skip_last` leaves out each piece's last needle point, as Ink/Stitch's circular fill does though its
    settings window doesn't show it. A round part's spiral, cut once, is joined to the needle and to the
    end along the outline, the shorter way round (`DEV-FILL-022`).
  - Bean stitch leaves the travel between pieces out, and `repeats` double the stitching, as for a contour
    fill. A part within its row spacing of its middle is sewn as one circle that size (`SC-W0318`), and one
    the spiral misses round its outline (`SC-W0305`), as Ink/Stitch sews them. Past the farthest point
    fading circles stay the end spacing apart, where Ink/Stitch's can crowd without end (`DEV-FILL-021`).
  - Tatami's routing takes rows that run along lines of any shape: the route, the travel under the rows
    and the ways along the rings and rows follow a piece of spiral as they follow a straight row.
  - TS-11B gains a row of circular fills for MC-6: round a hole, on a star and fading. Sewn by Ink/Stitch
    at `d59c9ab` as a black box, the sheet agrees with StitchCraft by every measure of the differential:
    15,314 stitches against 14,535, the same size, threads, trims and jumps, and footprints that overlap by
    0.99. Its 3 circular fills take 2,132, 1,409 and 1,162 stitches against Ink/Stitch's 2,063, 1,494 and
    1,093, and the same thread within 2 %.
  - `check_params.py` finds what each fill method's own sewing reads, as well as its underlay, and the
    contract lists `skip_last` as read by the circular fill (`read_by`).
  - A circular fill's preview shows its pieces of spiral, and the user's guide has a page for it.
- M8.2: every test sheet drawn as a design in the Ink/Stitch differential (`REQ-SVG-008`). TS-02B to
  TS-09, the sheets of MC-2 to MC-4, and TS-11C, the meander fills' sheet, are cases, as TS-11B and the
  TS-13 sheets are. Sewn by Ink/Stitch at `d59c9ab`, each agrees by every measure or excuses a measure
  with the ledger entry that says why.
  - TS-04 excuses the size and the overlap with `DEV-LCK-001`. Its drawn locks are StitchCraft's own
    shapes, which lie on the line they secure. Ink/Stitch's cross and star reach past the line's end, and
    the sheet is 1.6 mm wider in Ink/Stitch.
  - TS-11C excuses the stitches and the overlap with `DEV-FILL-018`. Its tiles are StitchCraft's own, and
    Ink/Stitch sews each sample with one of its own tiles. Ink/Stitch sews 7,340 stitches to
    StitchCraft's 5,883, and the footprints overlap by 0.743. The size and threads are the same, and the
    trims and jumps within 1.
  - An overlap below the least is reported as `overlap 0.564, below 0.9`. The report gave it as a
    difference, with a blank for Ink/Stitch. The least is a constant the comparison shares
    (`LEAST_OVERLAP`).
- M8.3: the settings of older Ink/Stitch files updated as Ink/Stitch updates them (`REQ-SVG-007`). Now that
  the SVG reader reads the shapes' settings, the updates that change what they sew apply too. In a file of
  version 1 or 2, a zigzag stroke's pull compensation is halved for each side into
  `stroke_pull_compensation_mm`, and a satin column starts and ends where it is drawn. In a file of version
  1 to 3, a fill with `auto_fill` off is a legacy fill, and `fill_method` `auto_fill` is a tatami fill. A
  shape gets them over its own settings, version by version, and `SC-I0818` counts the shapes each changed.
  A differential case for each change sews a file of the older version in both programs.
- M7.8: meander fill with generated tiles (`REQ-FILL-MEA-001` to `REQ-FILL-MEA-005`). One line wanders
  through the sides of a tiling inside each part, after the tatami fill's underlay, and never passes a
  point twice, as Ink/Stitch's meander fill wanders through its tiles. It starts nearest the needle and ends
  nearest the next part or element. Between them, the way of fewest sides grows by detours drawn at random
  through points it hasn't passed. `random_seed` chooses them.
  - The tiles are StitchCraft's own, made in code: 7 of the regular and semiregular tilings, with the
    honeycomb by default. `meander_scale_percent` scales them and `meander_angle` turns them. Ink/Stitch's
    tiles are drawings StitchCraft doesn't copy. Their 75 ids are kept, and a fill set to one sews the
    honeycomb with `SC-W0316` (`DEV-FILL-018`). Dialogs and the reference offer only the 7 tiles.
  - A part too small for its tile is sewn round its outline with `SC-W0317`, where Ink/Stitch stops the
    whole fill (`DEV-FILL-019`). The path differs from Ink/Stitch's for one seed (`DEV-FILL-020`). Its
    search takes each detour the long way round, which covers more of the network than the short way.
  - `smoothness_mm` rounds the line off, `zigzag_spacing_mm` and `zigzag_width_mm` sew it as a zigzag, and
    `clip` keeps it inside the shape as drawn. Bean stitch and `repeats` work as for a contour fill, whose
    smoothing and repeats the 2 fills share (`PathFillParams`).
  - A value only a node's other stitch type reads is left to it (`REQ-PRM-006`). A meander fill on a node
    whose zigzag stroke keeps 2 spacings sews without a zigzag, and a satin column given them sews at its
    own 0.4 mm, as Ink/Stitch's do, with `SC-I0106`.
  - TS-11C, the meander fills' test sheet for MC-6, sews 6 tiles on discs and the seventh on a star, with
    a zigzag kept inside a rectangle and a leaf turned and smoothed. Its meanders wander as their
    elements' ids draw, so VectorCraft's Test Sheet filter, whose objects have ids of their own, doesn't
    draw it. A meander fill's preview shows its path, and the user's guide has a page for it.
  - Ink/Stitch's compatibility contract lists its meander tiles in the order its settings window does, and
    `check_params.py` compares them with Ink/Stitch's tiles. It finds that the underlay reads
    `row_spacing_mm` and `max_stitch_length_mm` too, where its own are not set (`read_by`).
- M8.1: the settings of Ink/Stitch files (`REQ-SVG-009`, `REQ-SVG-010`). Each `inkstitch:*` attribute of a shape in an
  SVG file is a parameter of every element the shape makes, under its own name, so an Ink/Stitch file sews
  with its stitch types, spacings, underlays, locks and the rest of its settings, where every element
  sewed at the defaults before. A shape with a fill and a stroke gives both the same settings, as in
  Ink/Stitch, and `stroke_first` sews its stroke first.
  - A setting the registry doesn't declare, such as one of a stitch type of M10, is kept, and `SC-W0105`
    names it when the design is planned. A group's settings don't change what sews, as in Ink/Stitch, and
    `SC-W0802` names them. A file's `embroider_` attributes, as early versions of Ink/Stitch wrote their
    settings, are named as unread.
  - The Ink/Stitch differential sews each test sheet from the SVG file it writes, in both programs, and
    the file reads back with every element's parameters (`REQ-PRM-003`). A new case,
    `inkstitch-settings`, sews shapes of each family with settings other than the defaults: 3,558
    stitches against Ink/Stitch's 3,550, its 5 threads in the same order.
  - The compatibility contract lists the attributes Ink/Stitch reads or writes by name outside its
    attribute list, which `check_params.py` now finds: `tartan` (M10), `lettering`, `color_sort_index`
    and `letter-group` (M14), and `path_type`, `start` and `end`, which its tools write. The legacy names
    Ink/Stitch reads only to update a file without a version are not planned.
- The degenerate corpus that the design promised (`stitchcraft_testkit::degenerate`), and
  `tests/degenerate.rs`, which runs it through every fill, stroke and satin method, the fills under both
  fill rules. Its 23 shapes include a point, a line of no length, a ring along one line, a hair-thin
  rectangle, a figure eight, a ring twice over, rails that cross and a square near the edge of where a
  design may lie. With them come a path of 10⁶ points, sewn within a thousandth of the budget, and random
  paths on a coarse grid, where points coincide and lie in line often. None may report a bug (`SC-E0009`),
  and each gives a plan or says why it doesn't. A plan keeps the machine's invariants, and planned again it
  sews the same. A method not built yet is run as soon as it is built.
- M7.7: contour fill, sewn as Ink/Stitch sews it (`REQ-FILL-CON-001` to `REQ-FILL-CON-008`). Rings follow
  each part's outline inward, a row spacing apart, with round, mitred or bevelled corners (`join_style`),
  and round its holes. One line of running stitches sews them after the tatami fill's underlay, in the
  order `contour_strategy` chooses. Inner to outer steps in to the middle and sews each ring on the way
  out. Single spiral turns in to the middle, and double spiral turns in on every other ring and back out
  between them. `avoid_self_crossing` alternates the rings' direction, `clockwise`
  turns them, and `smoothness_mm` rounds inner to outer's path off inside the shape. Bean stitch and
  random lengths work as on a stroke, and the fill's own `repeats` double the path.
  - A part too narrow for its spiral is sewn inner to outer (`SC-I0315`, `DEV-FILL-016`), rings the path
    can't reach are named (`SC-W0311`), and the grown holes are joined where they overlap
    (`DEV-FILL-015`). The smoothed path takes more stitches than Ink/Stitch's (`DEV-FILL-017`).
  - The offsetter takes a contour fill's corners, checked against shapely on 538 polygons.
  - TS-11B, the contour fills' test sheet for MC-6, sews each strategy, each join style, a hole, rings
    that part and alternate, and a smoothed leaf. Sewn by Ink/Stitch at `d59c9ab` as a black box, it
    agrees with StitchCraft by every measure of the differential: 10,611 stitches against 9,885, the
    same size, threads, trims and jumps, and footprints that overlap by 0.99. The Test Sheet filter draws
    it in VectorCraft.
  - Ink/Stitch's compatibility contract lists, for `angle`, `staggers` and `running_stitch_length_mm`, the
    fill methods that read them for their underlay without showing them (`read_by`), and
    `check_params.py` finds those methods in Ink/Stitch's code. A contour fill reads all 3.
  - A contour fill's preview shows its path round its rings, as a tatami fill's shows its rows. The user's
    guide has a page for it, with pictures of its strategies, its corners and its path.
- M13.12: traced layers flattened before digitizing. With `--auto`, the layers of a traced picture are
  flattened before anything is digitized (`REQ-AUTO-023`), so that a picture traced with its colours
  stacked sews as one traced with its colours abutting.
  - Each automatic area sews what shows of it. The automatic areas drawn after it are taken from it where
    they overlap it. A hairline that rounding leaves along their edges is dropped, and an area they cover
    whole sews nothing (`SC-I0904`). A stacked colour's stitches were
    chosen for its whole shape, most of it hidden. The stacked emblem's gold is a square under the navy, and
    it sewed as a large fill cut down to its 3 bars. It sews them as satin columns 3 mm wide now, as the
    abutting emblem does.
  - An automatic area wider than its widest satin column somewhere is digitized whole under its details,
    the automatic areas that fill its holes. Its stitches are chosen with those holes closed. It moves back
    in paint order before its details, never across a stop, and is then cut away under them, 0.4 mm inside
    their edges. Once every area has moved, a hole is opened again unless all its details sew after the
    area. Before, a broad area with details on it split into narrow columns between them, traced either
    way, as a flower's middle did round its dots, and it is one fill now. An area no wider than a satin column
    everywhere, such as a letter or an outline, keeps its holes.
  - What shows of the picture's background inside the picture is sewn (`REQ-AUTO-009`): its parts that come
    no nearer than 0.5 mm to the sides of the box round the design. A trace that stacks its colours draws a
    white disc on a badge as part of the background, and the disc was left out with it. `SC-W0906` adds
    that the part of the background that shows inside the picture is sewn, or counts the parts.
  - An automatic area is cut away under a part's line or column sewn after it that covers it, as under an
    area (`REQ-AUTO-007`). A satin column or a line digitized from a stroke still goes over an area, which is
    sewn whole under it.
  - `SC-I0908`, *Layers flattened*, counts the areas that sew only what shows of them and those digitized
    whole under their details. It also names an area whose layers need more work to find than the budget
    allows, which then does without that step. Without what shows of it, the area is sewn as it is drawn,
    in its place. Without its holes, it keeps them open, and without its move, its place.
  - The test pictures `emblem` and `button` (`stitchcraft_engine::testsheets::pictures`) are traced each
    way, as VectorCraft 0.19.0's Image Trace traces such pictures. The emblem, 60 mm wide, sews the same
    shapes with each thread either way: its navy square one tatami fill of 1,848.5 mm², sewn first, its white
    disc one fill of 380.7 mm² after it, its 3 gold bars satin columns 3.00 mm wide and its star one fill.
    The 2 traces' stitches differ by about 1 %. The button's yellow is one fill of 445.9 mm² under its 7
    dots and its black rim a satin column 2.50 mm wide, and both traces sew as many stitches.
  - A part of an area no wider than a satin column whose every centre line is shorter than half its width
    along it is a dot, and stays in the fill, as one whose line has no length does (`REQ-AUTO-016`). A
    disc's or a square's corners lie on one circle, where the triangulation ties, and how each tie broke
    depended on where the part lay and how it was drawn. Of the button's 7 dots alike, one sewed a satin
    column across and the others fills. TS-13D failed the check that each sheet sews the same stitches
    mirrored, turned and drawn again (`tests/transformed.rs`). A disc's or a square's lines are 0.4 times
    as long as it is wide, and discs and squares no wider than a satin column are fills now wherever they
    lie, as TS-13A's gold discs 6 mm across in its row of badges are. A rectangle 3 mm wide is a column
    from 3.5 mm long.
  - TS-13D, for MC-8 (`stitch testsheet`), sews pictures traced in layers. The emblem, 42 mm wide there,
    and the button, 23 mm across, are each traced abutting and stacked. They are digitized in the top half
    and sewn as drawn in the bottom half. The sheet is 115.0 × 108.4 mm, with 26,816 stitches. The bottom
    half changes thread 13 times and jumps 12 times, and the top half 7 and 18 times. As drawn it leaves 1
    jump thread, which nothing sews down. Digitized it leaves 10, and sews down 3 of them.
  - TS-13A's digitized half changes thread 3 times instead of 4, and still jumps 16 times. It leaves 12 jump
    threads, 4 of them sewn down, where it left 11 and 3. TS-13A sews 24,396 stitches, 110 more, TS-13B
    14,421, 2 more, and TS-13C 10,311, as before.
- M7.6: the offsetter meets the third criterion of ADR-0005 (NFR-PERF-3) before contour fill relies on it. A
  region 150 mm across, of 1,000 points, shrinks 300 times, each inset from the last, in 65 to 160 ms
  natively, from 141 to 356 ms: round or with 7 waves, by 0.25 mm and by 0.4 mm. Snap rounding keeps its hot
  points in a sorted list and works out each edge once, and the arrangement numbers its points by their
  places in that list and groups its edges by their lower points, where both kept tree maps and sets. The
  parts, their points and the work charged are unchanged for all 4 regions. `cargo xtask perf` measures the
  engine's new `insets` example beside `field`, with a record of its own in `conformance/perf.toml`, and
  looks for the examples where `CARGO_TARGET_DIR` puts them: it looked in `target/`, and failed when that
  was set. `normalize::offset::buffer` and `normalize::region::Unjoined` are public, for the example.
- User pages with pictures for satin columns, tatami fills and automatic digitizing (M13.11), so every
  stitch type the engine sews has a page that shows it (`UNSHOWN` in `xtask/src/stitch_pages.rs` is empty).
  The satin column's page shows a column drawn as one path, its spacing and its 3 underlays. The tatami
  fill's shows its angle, staggers and underlay, and how Ink/Stitch's legacy fill sews. The automatic
  digitizing page shows shapes sewn as drawn beside the same shapes digitized, in 3 pairs of pictures. The
  how-to for satin columns in VectorCraft shows a column of 2 rails and the Stroke to Satin menu. New
  fixtures: `docs/fixtures/fill.svg`, `widths.svg` and `parts.svg`. A VectorCraft picture installs a
  module with a heavy budget as a scenario does, with `allowHeavy` (`compat::install`). Without it
  VectorCraft refused Stroke to Satin's module, so its menu had no picture.
- The Ink/Stitch differential compares centre lines (`REQ-AUTO-022`, the `centre-lines` cases,
  `xtask/src/conformance/centre_lines.rs`). Each shape that automatic digitizing sews wholly as running
  stitches is compared with the lines Ink/Stitch's Fill to Stroke draws for it, with its threshold at the
  shape's width. No branch may be left out or added, and away from their ends the lines must lie within a
  quarter of a width of each other. TS-13B's 8 narrow shapes and 71 letters T, H and E, 3 to 10 mm tall in
  lines 0.3 to 0.9 mm wide, agree. On the code from before the T's arms were fixed (#191), the comparison
  finds 3 letters with a branch missing. The differential also runs on a pull request that changes
  automatic digitizing now.
- Changed designs are checked to sew the same stitches changed the same way (`tests/transformed.rs`,
  `stitchcraft-testkit::transformed`). A change (`Change::ALL`) moves the whole design (a mirror image or a
  half turn) or draws each of its shapes again with the same outline. The checks compare where each
  element's thread lies, within 0.3 mm (`stitchcraft-testkit::metrics::footprint_within`), so they don't
  need an expected answer. Every element of every test sheet drawn as a design is checked, and so are random
  letters digitized automatically. The checks found TS-13B's letter A sewing its legs differently.
- Each part that automatic digitizing sews along its middle is checked for reach (`tests/auto_reach.rs`,
  `REQ-AUTO-014`, `REQ-AUTO-016`). A narrow part's line must come within 1.5 times the part's width of every
  point of its outline, and the columns of a part must have all of its outline along their sides and ends.
  The check runs on the TS-13 sheets' automatic shapes, and on 256 random letters T, H and E 3 to 20 mm
  tall, in strokes 0.3 to 4 mm wide. A centre line that leaves a branch out fails it, as the small T's did.
- `cargo xtask book` builds the book with mdBook and checks the pages it made, which are what the site
  publishes. A link or an image must lead to a file of the book, and an `#anchor` to an id of its page. A link
  to the repository's files on GitHub, on `main`, must name a file of the checkout, as each page's edit link
  does. The docs workflow and the `book` gate of `cargo xtask ci` run it. On the site as published from
  ce2fcf2f it reports 104 problems, all fixed now: the edit links of the 96 pages, the links to 7 folders'
  `README.html` and the 404 page's link to its own heading.
- Each stitch type the engine sews has a page in the user's guide that shows it in at least two pictures, or
  `cargo xtask docs --check` fails. A page claims its types with `<!-- stitch-types: … -->`. The check plans
  an element of each stitch type, and each type the engine sews needs its page, so a new stitch type brings
  one. Satin columns and tatami fills, sewn before the check, wait for theirs in roadmap step M13.11, and
  the check lists them as warnings until then.
- The Ink/Stitch differential sews the TS-13 sheets (`REQ-AUTO-021`). Ink/Stitch can't choose a picture's
  stitches, but it can sew what StitchCraft chose. An `inkstitch` case may name a test sheet now. Ink/Stitch
  then sews the elements StitchCraft sews it with, written as an SVG file with their parameters
  (`stitchcraft-testkit::inkstitch`). Their PES files agree with StitchCraft's by every measure. Ink/Stitch's
  extra trims and jumps are jumps that go nowhere at thread changes, which a StitchCraft PES file has no record
  of (`DEV-FMT-001`). Where the differential can undo a deviation in Ink/Stitch's file, an excuse counts only
  if the measure then agrees. The jumps that go nowhere excuse as many trims and jumps as there are of them,
  and no more.
- MC-8's checks of the TS-13 sheets that their stitches can answer are cases now (`tests/auto_sheets.rs`),
  measured on each sheet's own plan where it draws its shapes. Where the bar runs on beside the square, each
  ends its rows at its own edge. The specks sew as the disc, and no shape sews over one drawn over it. A line
  traced as an area runs to within its width of its ends, and the smile's column ends where its caps do. The
  columns' rungs lie within 10° of square round rings, bends and a star's points, and the face's columns cover
  the edges of the areas under them. The cases also count the jump threads each half leaves on the PE800 and
  how many later stitches sew down: digitized, TS-13B leaves 37, 16 of them sewn down, where its letters as
  drawn leave 6 and none. `stitchcraft-testkit::stitches` reads the needle points, rungs and jump threads back
  from a plan.
- Random designs check the automatic sewing order's rules together (`REQ-AUTO-010`, `REQ-AUTO-012`), 256
  of them on every run. Each is 2 to 6 squares and lines that overlap and meet on a half-millimetre grid.
  Each shape sews once or is said to sew nothing, and what overlaps keeps its paint order. A line that
  borders a fill sews after it unless an overlap puts it first, and the thread changes only when none of
  its elements is free to sew. Each of these rules, dropped from the order's code, fails the test.
- The Ink/Stitch differential, conformance level L3 (`REQ-SVG-008`). `cargo xtask conformance --differential`
  sews each design of its corpus with StitchCraft and with Ink/Stitch at the commit
  `conformance/inkstitch/pin.toml` names, run as a black box, and compares the PES files by measures:
  stitches, size, threads, trims, jumps and how much the thread's footprints overlap. A case excuses a
  measure with the deviation that explains it, such as the thread named for pure red (`DEV-THREAD-001`).
  CI runs it every night, and on pull requests that change it (`differential.yml`). The corpus is the
  designs the SVG reader sews in full until M8: fills, a running stitch, colours, a trim command and a file
  of version 3.
- M13.10: `stitch plan picture.png` and `stitch export picture.png` trace a PNG or JPEG file with
  VectorCraft's command line and sew it digitized automatically (`REQ-CLI-012`, `REQ-CLI-013`).
  - `stitch` runs `vectorcraft-cli run` with 4 steps on standard input. The first loads the threads
    `stitch palette` writes for the machine as a swatch library. The next 2 place the picture and trace it
    in colour with the library's colours by the Abutting method, and Expand keeps the paths. The document
    VectorCraft saves is read with `--auto` and named after the picture, for the machine `--profile` names.
  - The picture is fitted into the machine's hoop, or into a square `--size` millimetres across. Image Trace
    keeps at most `--colours` colours, 6 unless it says otherwise, the background's included. `--traced` also
    writes the document VectorCraft traced, to correct in VectorCraft, and a bug-report bundle keeps it.
  - VectorCraft's command line is the one `--vectorcraft-cli` names, or `vectorcraft-cli` on the PATH, run
    without the user's VectorCraft preferences. One that can't be started is `SC-E0815`, and one that fails
    or doesn't save the document is `SC-E0816`, which ends with what it said. Then nothing is written but the
    report. The tracing options with another design are a usage error, and `stitch bug-report` refuses a
    picture.
  - The compatibility gate's Level B can run `stitch plan` itself. Its new `picture` case traces the badge
    through `stitch` with the `vectorcraft-cli` under test, on every track. `stitch plan`'s own tests run it
    with the test program in place of VectorCraft's command line, which saves a document VectorCraft 0.18.0
    traced.
  - The plug-in's exporters, `stitch` and the gate share one base64 encoder, the VectorCraft adapter's.
- M13.9, a spike: `stitch plan picture.png` will trace the picture with VectorCraft's command line, and
  ADR-0015 records why. `vectorcraft-cli run` runs the steps the compatibility gate's `trace` case runs on
  every track: the machine's threads as a swatch library, the picture placed and traced in their colours,
  Expand, and save. StitchCraft traces nothing itself: VectorCraft's tracer is 8,600 lines measured by a
  harness of their own, and a second tracer would sew a picture otherwise than the tutorial's flow does.
  M13.10, added to the roadmap, builds the command.
- M13.7, its third part: StitchCraft's Auto effect in VectorCraft (`REQ-VC-016`).
  - **Effect › Plug-ins › StitchCraft Auto** makes the object it is applied to, or each path inside the
    group or the layer, automatic, with or without `--auto`. Its parameters are the shapes' settings of the
    rules, and its dialog shows them as the registry declares them, with `preview_level`. The nearest
    StitchCraft effects say how a path sews. A path with a stitch effect of its own sews as that effect
    says, and an Auto effect beside one isn't used (`SC-W0807`).
  - Its live effect reads the object as `stitch export` reads it, an area when a fill paints it and a line
    along its topmost stroke, digitizes it and shows the stitches of each element it becomes: a fill's top
    rows, and a column's and a running stitch's every stitch. Measured in VectorCraft 0.18.0's host, a
    unit of digitizing's work takes from about 1,450 instructions to 2,260. A small square shows its
    stitches, and a larger one, an L, a ring and most traced letters, which digitizing alone takes most of
    a live effect's budget for, show their outlines. Without the object's paints, before VectorCraft 0.14, it leaves the object as it is
    (`SC-I0810`).
  - The Test Sheet filter draws the TS-13 sheets too, their top halves' shapes with the Auto effect, so that
    MC-8 can start from VectorCraft. The `testsheets` and `install-and-list` cases install the Auto module, and
    the `trace` case applies the effect to the traced group and sews the document without `--auto`.
  - The picture tutorial applies the Auto effect, with a picture of its dialog. The automatic codes' hints
    name the Fill, Stroke and Satin effects, since the Auto effect is a StitchCraft effect too.

- M13.7, VectorCraft, its first part: from a picture to a machine file.
  - `stitch palette` writes a machine's threads as a GIMP palette (`REQ-CLI-011`), the reference machine's
    unless `--profile` names another. VectorCraft loads it as a swatch library, and Image Trace's Document
    Library palette traces a picture in the threads' own colours, which the machine file names as those
    threads.
  - The compatibility gate's Level B has a `trace` case. With the reference machine's threads loaded,
    VectorCraft traces a badge drawn flat in 3 of them by the Abutting method, and saves its paths. Read
    with `--auto`, every shape is automatic, the white round the badge is left out as the background, and
    the badge sews its 3 threads. A parameter of a scenario's step written `{ stitchcraft = "…" }` is
    replaced by what StitchCraft makes of the name.
  - The tutorial *From a picture to a machine file* traces a picture in VectorCraft and digitizes it with
    `--auto`. A doc picture can read its design as `--auto` does (`auto = true` in `docs/shots.toml`).

- M13.7, its second part: the rules' settings. Each rule of automatic digitizing goes by the settings of the
  shape it digitizes, StitchCraft's own parameters, registered as any other (`REQ-AUTO-020`). A shape that
  sets none takes the defaults, the values the rules had. With `--auto` every shape still sews as before.
  The reference page *Auto parameters* documents the settings:
  - `auto_max_satin_width_mm`, the widest satin column, 7 mm
  - `auto_min_triple_run_width_mm`, the narrowest triple run, 0.5 mm
  - `auto_overlap_mm`, the overlap, 0.4 mm
  - `auto_min_area_mm2`, the smallest area, 1 mm²
  - `auto_ignore_background`, on, which leaves the background out

  Automatic elements read them, and the ordinary elements they become don't. Their declaration is for
  `stitchcraft_params::AUTOMATIC`, which no stitch family's dialog shows, and the audit requires each to be
  StitchCraft's own. The smallest area, in square millimetres, is a kind of parameter of its own. Each area
  reaches its own overlap under the shapes sewn after it, and `SC-I0904` gives the overlaps from the least to
  the most when they differ. The diagnostics' explanations name the settings.

- M13.6: shapes in parts. With `--auto`, a part of a shape that is wider than a satin column in places and
  narrower in others sews in parts (`REQ-AUTO-019`). Its broad parts are a tatami fill, and its narrow
  parts sew over the fill as lines and columns, each sorted by its width as a part is.
  - Its broad parts are what an opening with a disc as wide as the widest satin column, 7 mm, leaves of it,
    kept within the part (`auto::split`). The rest, in pieces, is its narrow parts. A speck stays in the
    fill, and so does a piece that reaches less than a speck beyond the disc's radius from the broad
    parts: a corner the opening rounded, or a stub too short for a column.
  - Each narrow part is cut where it meets the broad parts, at a chord across it square to the way its sides
    run on from there, and what lies past the chord goes to the fill. A column ends flat along such a cut,
    however long it is. A star's points end flat across their cuts, not in a fan.
  - The fill, the part without its narrow parts, sews first and reaches 0.4 mm under the lines and columns
    sewn over it.
  - TS-13A to TS-13C, for MC-8 (`stitch testsheet`), sew the test pictures. Each is digitized automatically
    in the top half of its sheet and sewn as drawn, in paint order, in the bottom half, which sews first and
    stops.
    TS-13A sews badges traced abutting and stacked, specks round a disc, a row of badges drawn badge by
    badge and a bar beside a square. TS-13B sews block letters 15 to 4 mm tall and lines traced as areas
    0.3 to 0.9 mm wide, and TS-13C a face drawn with lines 1 to 4 mm wide, a star and a balloon on its
    string. Each sheet's checks count its halves' thread changes and jumps, and ask which jump threads its
    shapes sew down, since the PE800 cuts none. The test pictures are drawn by
    `stitchcraft_engine::testsheets::pictures` now, which the sheets sew, and `stitchcraft_testkit::pictures`
    places them where the cases measure them. VectorCraft's Test Sheet filter doesn't draw the TS-13 sheets,
    whose shapes no object can mark automatic before the Auto effect (M13.7).

- M13.5: columns from shapes. With `--auto`, a part of a shape that isn't narrow, and is nowhere wider than
  the widest satin column, 7 mm, sews as satin columns between its own outlines (`REQ-AUTO-016`).
  - Its centre lines are found as a narrow part's are, but a branch is a bump only when it ends at a tip and
    at its junction too, as the second sharp corner of a wide square end does: each arm of a t's crossbar is
    a column of its own, where the stem's column would cover the crossbar with stitches from one end of it
    to the other. A line is cut where it turns by more than 60°, and a line that comes back to a junction it
    ran through is cut into the line up to the junction and a ring.
  - Each line sews one column over the triangles round it, its rails the part's outline on either side, a
    ring's its outer and inner outline. A column that ends where another runs on ends under it: it sews
    first and is 0.4 mm longer at that end. Otherwise it ends at its farthest point along its line's way,
    flat along the end's edge within 20° of square, or at a point.
  - Its rungs lie square to the mean of its rails' ways (`REQ-AUTO-017`). Drawn with its rails and rungs,
    as Stroke to Satin draws a column (`generators::satin::drawn::from_rails`), it must read back the same:
    a part one of whose columns doesn't stays in the fill, with `SC-I0902`.
  - A column that ends under another sews first, then the longest, then each the one nearest where the last
    ended. A column no wider than the design's narrowest satin stroke runs along its line as a triple run.
    The columns paint their part to its neighbours, and `SC-I0901` counts an area as satin columns when none
    of it is filled and one of its parts sews a satin column.
  - An automatic satin column, a stroke's as well as a shape's, has the underlay of its width
    (`REQ-AUTO-018`). Below 2 mm wide its underlay is a centre walk, and up to 4 mm a contour. A wider column
    has a contour and a zigzag. Its pull compensation is 0.4 mm, and it ends at its rails' ends.

- M13.4: centre lines. With `--auto`, a part of a shape that is narrower than the design's narrowest satin
  stroke everywhere sews as a running stitch along its centre line (`REQ-AUTO-013`).
  - A part is that narrow when nothing of it is left once it is shrunk by half the width with the polygon
    buffer. A part smaller than 1 mm² stays a speck. The rest of the shape stays a tatami fill, and each
    narrow part's line sews after it, named `#2`, `#3` and so on.
  - The centre line comes from a constrained Delaunay triangulation of the part (`REQ-AUTO-014`), built in the
    engine with exact predicates (`stitchcraft_core::exact::incircle`). Points 4 or more on one circle, as a
    square's corners are, are cut into triangles the same way whatever order they come in. It joins the
    middles of the chords, stops within a round end and runs on to a sharp point. Bumps of the outline and the
    corners past sharp turns are left out, at a junction the 2 straightest branches are one line, and no
    piece of the line is sewn twice.
  - A narrow part's line paints the part to its neighbours. It sews after a fill it borders, and the areas
    sewn before it reach under it. One that the areas sewn after it cover whole sews nothing.
  - A running stitch that automatic digitizing makes, of a stroke or a narrow part, is a triple run from
    0.5 mm wide (`REQ-AUTO-015`). A stroke 0.5 to 1 mm wide ran once before.

- M13.3: the sewing order. With `--auto`, the automatic elements sew in an order of their own, chosen after
  specks are merged and before areas reach under their neighbours (`REQ-AUTO-010`, `SC-I0907`).
  - Shapes whose paint overlaps by more than twice the shapes' tolerance keep their paint order, the lower
    first. Shapes that only meet, as abutting paths do, may sew in either order.
  - A satin column or a line that touches a fill without overlapping it sews after the fill, over its edge,
    unless shapes that overlap hold it before.
  - Within those rules each thread sews as long as an element of it is free to sew, and the next element is
    the one whose box lies nearest the last one's.
  - Elements with settings keep their order among themselves, the parts of a shape sewn as several
    elements keep theirs, and nothing moves across an element with a stop after it.
  - `--sort-colours` on `stitch plan` and `stitch export` orders the elements with settings too, with or
    without `--auto` (`REQ-AUTO-011`). A bug-report bundle records it, and its replay orders the same.
  - Each element has the work budget to itself to find how it lies beside the shapes drawn after it, and
    choosing the order has it once more. What needs more keeps paint order, and that is said
    (`REQ-AUTO-012`).
  - A row of 3 badges is drawn badge by badge, as VectorCraft's Auto Grouping draws it
    (`stitchcraft_testkit::pictures::badges`). Digitized, it changes thread twice instead of 8 times, and
    jumps 7 times instead of 9.

- M13.2: automatic areas sewn as neighbours. With `--auto`, the shapes of a traced picture are sewn where
  they meet, in 3 steps (`REQ-AUTO-007` to `REQ-AUTO-009`).
  - The lowest shape is left out as the picture's background (`SC-W0906`) when it is an automatic area with
    other shapes drawn on it, and its outlines, holes aside, cover the box around the design to within
    0.5 mm of each side.
  - An automatic area, or a part of one, smaller than 1 mm² is a speck. It is merged into the automatic
    area it shares the longest edge with, its own included, or left out when it shares none (`SC-I0905`).
    A part of a filled line that small is a speck too.
  - Each automatic area reaches 0.4 mm under each area, satin column or filled line sewn after it, from
    where it touches that shape. Where areas sewn after it cover it, it is cut away 0.4 mm inside their
    edges, and a part they cover whole sews nothing. A stacked trace then sews what an abutting one does
    (`SC-I0904`). Shapes with settings sew as they say, and a column or a line sewn after an area goes over
    it.
  - Each area has the work budget to itself and costs the work of the shapes near it. An area whose
    overlaps need more work keeps its region, and a speck that needs more is left out. When the background
    needs more, it is sewn. Each is said.
  - Test pictures drawn in code, stripes and a badge traced abutting and stacked, measure the edges where
    shapes meet with the thread pulled in 0.4 mm: the abutting badge's go from 89.1 % covered as drawn to
    98.7 % digitized (`stitchcraft_testkit::pictures`, `metrics::edge_coverage`).
- M6.12: StitchCraft's tools in VectorCraft, as 2 filters under **Object › Plug-ins**.
  - **StitchCraft Stroke to Satin** makes each selected line into a satin column drawn with its 2 rails and
    rungs, with the satin effect, as Ink/Stitch's Stroke to Satin does (`REQ-VC-014`). The rails and rungs
    are those the engine makes of a column drawn as one path when it sews it. The column sews as the line
    did, as wide as its stroke. Its rails and rungs can then be edited. The column keeps the line's stroke
    paint, one CSS pixel wide, its satin settings, or the defaults, and its other effects. Each line of a
    path makes a column of its own, and a column already drawn with rails is left as it is. When a line
    can't be made into such a column, or a path has no stroke, the run is refused with `SC-E0814`, and the
    document stays as it was. It is a heavy filter of VectorCraft 0.17, which gives it 1 billion instructions once the user
    allows it when installing it: M6.4's lines take 18 to 233 million in VectorCraft's host. The engine
    draws the column (`generators::satin::drawn`), each rung a little past both rails, and one more rung at
    the start of a column of 2 rungs or none, which Ink/Stitch's rule would read otherwise.
  - **StitchCraft Test Sheet** draws a test sheet drawn as a design, TS-02B to TS-09, into the document
    from VectorCraft 0.16, each object with its StitchCraft effect and settings (`REQ-VC-015`). The sheet is
    moved by whole millimetres to the middle of the artboard (`Design::moved`). It sews as its design moved,
    and exports within 17 % of an export's budget. `TestSheet::design` gives a sheet's design, and
    `TestSheet::designed` says whether it has one.
  - `stitchcraft_vectorcraft::filter` reads what VectorCraft gives a filter and writes what a filter gives
    back. What it hands back unchanged it writes as the text VectorCraft gave. A paint then keeps its
    swatch, and a record stays as it was.
  - The plug-in builds 9 modules, `stroke-to-satin` and `testsheet` the new ones. The tests allow a heavy
    `budget` in a filter's manifest alone, as VectorCraft 0.17 does.
  - Both filters run in VectorCraft's host in Level A. Level B's new scenarios `stroke-to-satin` and
    `testsheets` check that the columns sew as the lines did and that each sheet sews as its design moved.
    Each heavy module a scenario installs is allowed with `allowHeavy`, and the new `sheets` check names
    the sheet drawn in a document.
- M6.11: a VectorCraft document keeps its design settings and machine (`REQ-VC-013`). From VectorCraft
  0.16, **Object › Plug-ins › StitchCraft Design Settings** keeps the machine and Ink/Stitch's 3 design
  settings, the shortest jump, the shortest stitch and the narrowest satin stroke, with the document, as
  data VectorCraft keeps for a filter. A 7th plug-in module builds it (`--features settings`).
  - `stitch export` and the exporters plan the document with the settings kept, and for the machine kept,
    unless `--profile` or the export's dialog names another. The exporters' Machine option is `document`
    by default, which is that machine, or `brother-pe800-5x7` when the document keeps none.
  - What doesn't read keeps its default, with `SC-W0812`. A VectorCraft before 0.16 would drop the data,
    and there the filter declines with `SC-E0813`.
  - VectorCraft opens the filter's dialog at the defaults each time. It doesn't give a live effect what
    the document keeps, and the previews keep the defaults and the reference machine.
  - The engine lists the 3 design settings with their names, labels and help in one table,
    `stitchcraft_engine::design::SETTINGS`, which the SVG adapter, the VectorCraft adapter and the
    filter's dialog all read.
  - Level B's new `settings` scenario keeps a shortest stitch of 1.5 mm and the 4 × 4 in hoop with
    VectorCraft's command line, which changes the PES file, and checks the exports against `stitch
    export`'s. With the small hoop kept, the export of its 1 in square fails with `SC-E0701`. An export in
    a scenario that must fail names its error's code with `fails`, and ends its run.
- M6.10: VectorCraft's dialogs show the parameters as the parameter registry describes them
  (`REQ-VC-012`). From VectorCraft 0.14 each row has the registry's label and its unit, and the registry's
  groups are the dialog's sections, as they are the headings of the reference pages. Resting the pointer
  on a label shows its help, and the button after the field opens the parameter's entry in the reference
  on the docs site. A choice's help says what each option means, since the drop-down list shows the ids
  that designs store. A row shows only for the methods it applies to, and only with the values of another
  setting the registry shows it with, such as a satin's staggers for staggered splits. VectorCraft
  gives the plug-in the values of hidden rows as well, and nothing sews otherwise.
  - The preview level and the exporters' options have their own labels, help and pages. The exporters'
    `auto` is *Digitize automatically*, and `profile` is *Machine*.
  - Releases before 0.14 ignore these keys, and show the dialogs as they did.
  - `cargo xtask docs --check` finds the page and the heading of each help page a manifest links to. The
    window probe checks each dialog's rows at the defaults by label, and the pictures of the dialogs are
    new.
- M6.9: PES and DST exporters for VectorCraft (`REQ-VC-011`). From VectorCraft 0.14, File › Export ›
  Export As lists *PES embroidery (StitchCraft)* and *DST embroidery (StitchCraft)*, 2 more plug-in modules
  (`--features pes` and `--features dst`). An exporter writes the file `stitch export` writes of the
  document, with the same reader, engine, format writer and budget. Its `profile` option is the machine,
  `brother-pe800-5x7` by default, its `auto` option is `--auto`, and the design takes the file's name.
  - What `stitch export` says comes back as the export's warnings, one line each, naming the object, with
    the hint after it. VectorCraft shows 100, and of more the last counts the rest. When anything said is
    an error, the exporter doesn't write the file, and VectorCraft shows the first error.
  - The compatibility gate builds and installs the exporters. Level B's new `export` scenario exports a
    document with VectorCraft's command line, and checks the files and the warnings against `stitch
    export`'s. Level A measures exports in VectorCraft's host: a fill of the 5 × 7 in hoop's whole field
    takes 1.6 billion of the 10 billion instructions VectorCraft allows, and 63 fills of 14 mm squares 4.3
    billion.
- M6.8: live effects read their object's stroke (`REQ-VC-010`). From VectorCraft 0.14 a live effect is
  given its object's fills and strokes. A stroke or a satin effect on the object follows the topmost stroke
  that has a paint and a width: its width, and from 0.15 its join, cap and miter limit, read with the code
  that reads a document's. `stitch export` follows the topmost stroke VectorCraft draws. So a satin column
  drawn as one path and a zigzag stroke show their stitches as wide as their stroke.
  - Given no stroke, before 0.14, for an object without one, or where only a group's stroke paints it, the
    effect leaves such an object as it is, with `SC-I0810`. Its message says that VectorCraft gives no
    stroke, and how to give one.
  - An effect on one of an object's fills or strokes leaves the object as it is, with `SC-I0810`, where it
    showed the stitches of an object that `stitch export` doesn't sew: the reader doesn't use such an
    effect (`SC-W0807`).
  - A satin column drawn as one path makes its rails first, in many units of the engine's work, which the
    preview prices as dear as its stitches. So the auto level shows the outline of a centre line that bends,
    and the exact level its stitches: one bend takes 12.6 million instructions in VectorCraft's host.
  - The contract tests show both as wide as their stroke in VectorCraft's host, and run their previews on
    centre lines straight and curved at each level.
- M13.1: automatic elements. `stitch plan --auto` and `stitch export --auto` choose the stitches of each
  shape that has no settings, by its width (`REQ-AUTO-001` to `REQ-AUTO-006`): a VectorCraft object with no
  StitchCraft effect on it or on a group around it, and an SVG element with no `inkstitch:` attribute. A
  shape with settings is not digitized automatically, and without the switch nothing changes.
  - An area is a tatami fill. A line no wider than the design's narrowest satin stroke
    (`min_satin_stroke_width_mm`, 1 mm unless the design sets it) is a running stitch. A line up to 7 mm
    wide is a satin column as wide as the line, its path the column's centre line: one column for each of
    its subpaths, named `#2`, `#3` and so on after the first. A wider line is the tatami fill of the area
    it paints, its corners joined and its ends capped as the line's join and cap say. Widths are compared
    to the micrometre, so 7 mm and 1 mm written in CSS pixels sew as 7 mm and 1 mm.
  - A part of a line that a satin column cannot follow, a small traced ring, a hairpin or a line shorter
    than a CSS pixel, is filled instead, and so is a dot a round or square cap draws (`SC-I0902`). A dot
    with a butt cap draws nothing and is left out (`SC-W0401`). A line whose filled area would reach more
    than 10 m from the origin is left out (`SC-W0903`). So `--auto` doesn't add an error of its own.
  - A trim or a stop after a line sewn as several columns follows the last of them.
  - A line traced in VectorCraft sews as wide and as long as VectorCraft draws it: the readers now read a
    stroke's cap (SVG's `stroke-linecap`, VectorCraft's cap), and an automatic line's round or square caps
    reach half its width past its ends. An automatic SVG line's corners are joined as SVG draws them, a
    join not set being SVG's miter limited by `stroke-miterlimit`. Of a VectorCraft line sewn across its
    width, its alignment and width profile, which the stitches don't follow, are named (`SC-W0807`), and of
    an SVG line, transforms that stretch it more one way than the other (`SC-W0802`).
  - `SC-I0901` counts the shapes digitized automatically, by the stitches they sew as.
  - `stitch bug-report --auto` records the switch in the bundle, and a replay digitizes the same. Bundles
    without it are written and read as before.
- M7.5: the zigzag satin is sewn, as Ink/Stitch sews it (`REQ-SAT-026` to `REQ-SAT-028`). Set
  `satin_column` on and `satin_method` to `zigzag`. The pairs a satin column places are placed at half the
  zigzag spacing, and one point of each is sewn, the rails taking turns from the first: every stitch
  slants half the spacing along the column.
  - The pairs of the zigzag are inset where their points crowd, each point along its own stitch. Its long
    stitches split by the column's split method. The simple and staggered methods number the stitch back
    to pair i 2i and the stitch across it 2i + 1. The default method splits a stitch back into its own
    fewest parts, where a satin column's takes the count of the stitch across before it.
  - The contour underlay stops where the zigzag stops on each rail, as in Ink/Stitch. After an odd centre
    walk it stops at the same places, where Ink/Stitch looks for them in the turned run and cuts its sides
    elsewhere (`DEV-SAT-011`).
  - The outline the column starts and ends on is Ink/Stitch's, through pairs at the full spacing.
  - A zigzag satin 0.1 mm long or less has no stitch across, and is left out with its underlays, with
    `SC-W0215` (`REQ-SAT-018`). Ink/Stitch sews its underlays alone (`DEV-SAT-008`).
  - A user page with pictures, *Zigzag satin*, and the zigzag satin listed for MC-6. Every satin method
    is sewn now, and `SC-W0011` skips none of them.
- M7.4: the S-stitch is sewn, as Ink/Stitch sews its "S" stitch (`REQ-SAT-024`, `REQ-SAT-025`). Set
  `satin_column` on and `satin_method` to `s_stitch`. Each pair a satin column places is sewn once
  across, the first and every other one from the second rail, with a step along a rail to the next.
  - A stitch across splits as one from the first rail to the second would, and the simple and staggered
    methods number the stitches from 0, so staggered splits move along at every stitch. The steps are
    never split, as in Ink/Stitch, which works out splits for them and sews none.
  - `zigzag_spacing_mm`'s reference entry says what a spacing is for each satin method.
  - A user page with pictures, *S-stitch*, and the S-stitch listed for MC-6. `SC-W0011` no longer skips
    an S-stitch. The zigzag satin is the one satin method it still skips.
- M7.3: the E-stitch is sewn, as Ink/Stitch sews its "E" stitch (`REQ-SAT-020`, `REQ-SAT-021`). Set
  `satin_column` on and `satin_method` to `e_stitch`. A spine runs along the first rail, with a spike
  across the column at each pair, an edge for appliqué.
  - The spikes are the pairs a satin column places, compensates and insets. Each splits as a stitch
    across does, and comes back down through its own splits. The spine splits, with no randomness, where
    the zigzag spacing is longer than the longest stitch.
  - Every satin method now names stitches that lean more than 45° from square to the column, once for
    each stretch of them, where a rung would set them straight (`SC-W0208`, `REQ-SAT-022`). It also names
    its longest top stitch when that is longer than 12 mm (`SC-W0209`, `REQ-SAT-023`). Ink/Stitch gives
    neither warning.
  - A satin column places the pairs that cut it every time now, for the leaning check, and its budget
    counts their work.
  - A user page with pictures, *E-stitch*, and the E-stitch listed for MC-6.
- M7.2: zigzag strokes are sewn, as Ink/Stitch sews its zig-zag stitch (`REQ-RUN-009` to `REQ-RUN-012`).
  Set `stroke_method` to `zigzag_stitch`. The needle crosses the path from side to side, as wide as the
  stroke. Its points are spread evenly along the path in a whole number of zigs and zags.
  - Its settings are `zigzag_spacing_mm`, a stroke's own declaration of the key, which reads a list and
    sews the first value, `stroke_pull_compensation_mm` and `zigzag_angle`. Repeats and bean stitch apply,
    and a closed stroke ends on its first needle point.
  - A new kind of setting, `BoundedAngle`: an angle kept within its range rather than turned by whole
    turns, as Ink/Stitch reads the zigzag's angle. 270° reads as 89° with `SC-W0102`.
  - Ink/Stitch spreads the points along a running stitch at half the spacing, and StitchCraft along the
    path, which differs by hundredths of a millimetre (`DEV-RUN-007`).
  - A user page with pictures, *Zigzag stroke*.
  - The stroke plug-in's dialog lists the 3 settings after those a stroke shares with the other families,
    so the running stitch's stay first. Its live effect leaves a zigzag stroke as it is drawn, with
    `SC-I0810`, as VectorCraft does not tell a plug-in a stroke's width. `stitch export` sews it as wide as
    its stroke.
  - The stroke method's help no longer says the zigzag is skipped. `SC-W0011`'s case uses a ripple stitch.
- M7.1: a family of stitch types can declare a key again, with a kind and range of its own (`REQ-PRM-005`).
  Ink/Stitch's `zigzag_spacing_mm` is a list of lengths for a zigzag stroke and one length for a satin
  column, and a meander fill reads it as a length that is 0 by default. The registry's audit allows one
  declaration of a key for each family, and an element reads the key as its family's declaration says.
  - `find_for` finds the declaration a family reads, and `declarations` finds them all.
  - The JSON Schema gives a key with several declarations any of their schemas, each with the stitch types
    it applies to. The index has a row for each declaration, and the compatibility contract compares each
    declaration with Ink/Stitch's rows for its stitch types. The reference pages show a deviation that
    names the key with each of its declarations.
  - The audit reads a condition from its own declaration, and requires a deprecated parameter's
    replacement for each stitch type it applies to.
- M6.7: the docs show VectorCraft itself, made by the stable release `compat/vectorcraft.toml` pins.
  `cargo xtask shots --vectorcraft` makes the pictures, and the `shots-ui` job checks them on every pull
  request, within 2 pixels in a thousand.
  - A `vectorcraft-render` picture is the export of a document `vectorcraft-cli` draws from the shot's
    steps, the plug-ins' previews included. A `vectorcraft-ui` picture is VectorCraft's window, driven
    through its accessibility tree to the Effect › Plug-ins menu or to a family's dialog. The dialog must
    show a row for each parameter of the module's manifest, with the control of the parameter's type.
  - A tutorial, *A patch in VectorCraft*. A disc of fill, a star of running stitch and a satin border of 2
    rails are drawn and previewed in VectorCraft, then exported and sewn.
  - VectorCraft doesn't scroll a plug-in's dialog. Fill's, 1,385 pixels tall, and satin's, 1,803, run off
    the window at the size it opens, 1440 × 900. The tutorial says how to use them meanwhile, and their
    pictures are taken in a window 2,000 pixels tall.
  - The `docs:refresh-shots` label makes VectorCraft's pictures first, and commits those that could be
    made when another fails.
- M6.6: the VectorCraft compatibility gate is complete. Every day both levels run on VectorCraft's four
  tracks, the latest release and pre-release and the `release` and `main` branches (`cargo xtask compat
  track`).
  - Level B: VectorCraft's own command line draws, applies the plug-ins' effects and saves, in the
    scenarios of `compat/scenarios/`, and StitchCraft checks what it saved. A saved file must sew as its
    effects were sent. VectorCraft must list each module, whose last error must be empty after each
    drawing of the document. The scenarios include a graphic style, a compound satin column and a
    document saved without the plug-ins. A release's `vectorcraft-cli` comes from its Linux archive,
    checked by its SHA-256, and a branch's is built.
  - Each track has one issue, labelled by how much it blocks, and closed when the track passes again.
  - A new release that passes is adopted by a pull request the run opens, which pins it and adds it to
    `compat/supported.toml`. The user guide's supported-versions page is generated from that record.
- M6.5: `stitch plan` reads VectorCraft documents, `.vectorcraft`, `.drawcraft` and `.vctemplate`, as it
  reads SVG files, and `stitch export` is another name for it (`REQ-VC-008`). It writes the machine file,
  the picture and the report, and says what the reader left out. A bug-report bundle includes the part of
  the document the reader reads, its JSON without the images after it, and a replay reads it again.
  - Ink/Stitch's commands are written in an object's or a layer's name (`REQ-VC-009`). `stitch:ignore`
    leaves it out with everything in it, and the new `SC-I0811` lists it. `stitch:start` and `stitch:end`
    mark where the fill or the satin column grouped with them starts or ends, and are never stitched.
    Until the generators start and end at such hints (M8), `SC-W0807` names each marker. It also names a
    group or a layer named as a marker, and any other name that begins with `stitch:`, and reads them as
    other names.
  - The plan case `vectorcraft-patch` takes a VectorCraft document to golden machine files, and the docs'
    pictures of designs can draw one.
  - A how-to guide, *Embroider a VectorCraft design*. The install page says how to build the plug-ins and
    keep them installed in VectorCraft.
- M6.4: VectorCraft's own commands are StitchCraft's tools there, checked in its source. Make Compound
  Path joins a satin column's 2 paths, whichever way it turns them (`REQ-VC-007`), and adds rungs. Expand
  Appearance bakes a preview, and Graphic Styles keep embroidery settings as presets (`REQ-VC-006`). A
  how-to guide shows each. The tools filter the plan had is left for later. Making a line into a satin
  column took 51 to 162 million instructions in VectorCraft's host against about 52 million, and a filter
  cannot give the objects it draws effects. The ABI v2 RFC proposes both (P4, and the new P8).
  - `SC-I0810`'s hint for a satin column drawn as one path names Object › Compound Path › Make.
- M6.3: the VectorCraft plug-ins' previews have levels, and each spends at most what VectorCraft lets a
  live effect spend (`REQ-VC-003`). The dialog's `preview_level` is auto, exact, rows for a fill, or the
  outline. Auto shows a stroke's and a satin column's stitches, and a fill's top rows, one ribbon for
  each row segment. The outline shows when they cost too much. A level the user picks gets the whole
  budget, and `SC-I0810` names a cheaper one when that is not enough.
  - The plug-in prices the engine's work in instructions, which the contract tests measured in VectorCraft's
    host. The engine's work limits a preview more than the JSON does. A 7 mm square fill's exact preview
    takes 27 million of the 50 million instructions VectorCraft allows, and its rows 1.7 million.
  - `stitchcraft_engine::generate::rows` lays a fill's top rows without sewing them, as `generate` lays
    them.
  - The geometry is written by hand, to a thousandth of a point: 18 to 27 bytes an anchor instead of 40,
    and 16 instructions a byte instead of hundreds.
  - The reader leaves `preview_level` out of an element's settings.
- M6.2: VectorCraft plug-ins for the stitch families. Each is its own WebAssembly module, which a feature
  of `stitchcraft-vc-plugin` picks. A family's live effect sews the object it is applied to with the
  engine, and VectorCraft draws the stitches instead of the object's art. A stroke's stitches and a satin
  column's come back as paths, and a fill's as one thin ribbon for each stitch.
  - The parameter registry makes each dialog. A dialog has every parameter of its family that one value
    of VectorCraft's kinds can hold, with the method's group first and the settings every element shares
    last, as in Ink/Stitch (`REQ-VC-002`). A record of a dialog's defaults sews as an element without
    settings.
  - When an effect can't show stitches, VectorCraft draws the object as it is and shows why as the
    plug-in's last error. For an object that sews nothing, that is the message that says why. A satin
    column drawn as one path gets `SC-I0810`, since VectorCraft doesn't pass a live effect its width.
  - `cargo xtask compat contract` builds the four modules and notes their sizes. The contract tests
    install each in VectorCraft's host and run its effect. The command's `--wasm` option is gone.
- M6.1: `stitchcraft-vectorcraft` reads `.vectorcraft` files into designs, as the SVG adapter reads SVG.
  It reads formats 1 to 4, plain or compressed, and stops at the data format 4 keeps after its JSON.
  Layers, groups, paths and compound paths are stitched in paint order, each fill and stroke in its
  colour, CMYK, grey and Lab converted as VectorCraft draws them.
  - StitchCraft's fill, stroke and satin effects, kept in an object's appearance, say how it sews, with
    their parameters (`REQ-VC-004`). An object without them sews its fills, then its strokes.
  - What isn't stitched is named, with how to make paths of it in VectorCraft (`REQ-VC-005`). That
    includes text, images, symbols, blends and other live objects, clipping, masks and VectorCraft's own
    effects (`SC-W0807`). Geometry that can't be used is `SC-W0808`, and template layers, layers that
    don't print and guides `SC-I0809`. A file that isn't a VectorCraft document is refused (`SC-E0806`),
    and a newer format is read as far as it goes (`SC-W0803`).
  - At most 64 MiB of JSON, unpacked a piece at a time, and the budget charged for every object, anchor
    and element. The `read_vectorcraft` fuzz target runs nightly from the new VectorCraft fixtures,
    VectorCraft's own `ribbons` example among them.
  - `stitchcraft_core::Labels` gives repeated ids their suffixes, in both adapters.
- M0.8: VectorCraft's window runs in CI without a screen, and xa11y drives it. `cargo xtask compat window`
  runs the window probe (`compat/vc-window`) against the pinned stable release's app. It fetches the app
  from the release's Linux archive and checks it against the SHA-256 now in `compat/vectorcraft.toml`.
  The tests run in a desktop of their own, with Xvfb, where Mesa draws in software, and a D-Bus session
  whose accessibility bus says a screen reader is on.
  - Above the status bar, the screenshots match to the pixel: twice in one window, across two starts and
    across runs. The status bar's frame timings change with every frame, and the docs' `vectorcraft-ui`
    pictures will leave the bar out (M6.7).
  - xa11y chooses View › Outline through AT-SPI's press, and View › Preview with clicks where the tree
    places them. The control channel sees both changes.
  - The compat workflow's `window` job runs the probe daily, and on pull requests that touch the plug-in,
    `compat/`, the tooling or a manifest.
- M0.7: the geometry is the engine's own, and ADR-0005 says so. The spike checked it against the ADR's
  criteria. 10,000 random polygons with holes grow and shrink into valid parts, in a new property test
  (`any_polygon_with_holes_grows_and_shrinks_into_valid_parts`). The golden files come out the same as
  WebAssembly, and 300 insets of a large region take 218 to 448 ms, where GEOS takes 104 to 149 ms and
  the ADR asked for 200. M7 makes the offsetter fast enough before contour fill relies on it.
  - `cargo xtask wasm --goldens`, the `wasm-goldens` gate, builds `stitch` for `wasm32-wasip1` and runs it
    under wasmtime on every test-sheet and plan case. All 16 golden files come out byte for byte. The
    gates job installs the target and wasmtime 49.0.3, pinned by hash.
  - `stitch` built for WASI writes its files. It named its temporary files after its process id, which a
    WASI program lacks, and stopped at the first file. There the names count from 0.
- M0.6: what a plug-in's JSON costs in VectorCraft's host is measured. A contract test runs the *hello*
  plug-in in VectorCraft's own host and finds the instructions it spends for each byte of JSON it reads
  (512) and writes (822). An anchor of a path is 40 bytes of JSON, and the host runs about 1.9 billion
  instructions a second on GitHub's Linux runners. A live effect's 50 million instructions run out long
  before its 5 seconds, and buy about 60 KB of JSON written as *hello* writes it: M6.3 sizes its preview
  levels from that (`vectorcraft-integration.md`). The test runs on every track of the compatibility
  gate and fails if either cost rises by more than a quarter. `cargo xtask compat contract` runs the
  contract tests optimized, and shows what the tests that pass print.
- MC-4 kit: TS-07, TS-08 and TS-09, the fill test sheets, drawn as designs and sewn by the engine.
  - **TS-07** fills 3 circles 60 mm across at pull compensations of 0, 0.2 and 0.4 mm, then sews a
    running stitch along each edge, for the gap or overlap between fill and outline.
  - **TS-08** fills squares 30 mm wide at row spacings of 0.25 to 0.6 mm and angles of 0°, 45° and 90°,
    for the spacing that covers the fabric without stiffening it.
  - **TS-09** fills a rectangle with 2 holes and a bar apart, without underlay, with it, and with
    gap-filling rows, for the travel, the holes and the jump to the part apart.
- M5.9: the coverage metric (`stitchcraft_testkit::metrics`) and the performance budget.
  - Coverage rasterizes a fill's region and the thread of every stitch its plan sews, 0.4 mm wide, at
    0.05 mm. A fill covers at least 98 % of its area at spacings from the machine's shortest stitch to
    0.4 mm (`REQ-FILL-TAT-004`), for rectangles, an L, circles, rings, stars and a 5 mm bar at 5 angles.
    Below the shortest stitch, rows that meet an edge square on leave out their first needle point there
    (`DEV-FIN-001`), and a 5 mm bar at 0.25 mm on the Brother is 97 % covered. Along an edge at 45°, the
    rows' ends lie 0.35 mm apart and keep their handovers.
  - `cargo xtask perf` plans the reference hoop's whole field (`REQ-FILL-TAT-009`) with the engine's
    `field` example in release. It counts the instructions one plan takes with valgrind's callgrind,
    against a record in `conformance/perf.toml` that only goes down, and reports the time against
    NFR-PERF-1's 50 ms: 282 million instructions and 29 ms at M5.9. It has its own CI job.
  - Planning the field takes a fifth fewer instructions than before: crossings of the travel lines snap
    with 3 lookups instead of 9, and the exact orientation test knows a cross product is 0 when both its
    products are. The stitches stay as they were.
- M5.8: a tatami fill's top rows are lengthened past their ends by `pull_compensation_mm` plus
  `pull_compensation_percent` of each row's length (`REQ-FILL-TAT-006`), as Ink/Stitch lengthens them.
  `gap_fill_rows` sews rows again where the route leaves a stretch of more than 3 rows
  (`REQ-FILL-TAT-007`), as Ink/Stitch does.
  - The first value applies at the end the rows start from, the second at the other. A fill reads a value
    below 0 as 0, as Ink/Stitch does, and `SC-W0312` says so. The part keeps its holes and its pieces,
    where Ink/Stitch rebuilds it round the lengthened rows (`DEV-FILL-009`). Underlay is not compensated.
  - Each gap-fill row is the grid's next row past the stretch's last, inside the part, where Ink/Stitch
    repeats the last row, which can run outside it (`DEV-FILL-010`).
  - The 2 pull compensation settings are declared once for satin columns and fills, with a reference page
    of their own. A satin reads them as before.
  - The golden files stay as they were: every fixture keeps both settings at 0.
- M5.7: a tatami fill's underlay covers each part shrunk by `fill_underlay_inset_mm` (`REQ-FILL-TAT-012`),
  as Ink/Stitch sews it. Its top rows cover each part grown by `expand_mm`, or shrunk where that is negative.
  - A part is grown or shrunk as GEOS buffers a polygon, with round corners of 16 segments to a quarter
    circle. Each ring is offset and the offsets are cut where they cross. The area they wind round is the
    part grown or shrunk. GEOS's rules for a ring that shrinking wears away, and for a small ring's offset
    turned inside out, are followed. The polygons agree with shapely's within a nanometre for 330 random
    polygons, some at the edges of those rules (`conformance/oracle/buffer.py`).
  - Shrinking can cut a part into pieces, sewn in order of least x, GEOS's order in all but a few cases.
    Each piece gets every layer of the underlay before the next, and each piece's top rows start
    where the last ended, where Ink/Stitch starts them all near the first's start (`DEV-FILL-008`). Where
    shrinking wears a part away entirely, the part itself is sewn, and `SC-W0309` (expand) or `SC-W0310`
    (inset) says so, as Ink/Stitch warns.
  - With `underpath`, a fill starts at the node of the lines under the rows nearest the needle, as
    Ink/Stitch's does. For a needle inside a part, as after an inset underlay, that node lies inside, and
    travel stitches run from it to the route's start under the rows.
- M5.6: a tatami fill sews its underlay before its top rows (`fill_underlay`, on by default,
  `REQ-FILL-TAT-011`), as Ink/Stitch sews it.
  - Each part gets a layer of rows for each angle of `fill_underlay_angle`, in the order given, or with
    none set one square to the top rows. The rows lie 3 times the row spacing apart unless
    `fill_underlay_row_spacing_mm` says otherwise, in stitches of the fill's longest stitch unless
    `fill_underlay_max_stitch_length_mm` does, with `fill_underlay_skip_last` and `underlay_underpath` in
    place of `skip_last` and `underpath`.
  - Each layer is routed as the top rows are. It starts at the point of the part's rings nearest the
    needle and ends there, and the next layer and then the top rows start there too. A layer too thin for a row is
    sewn round the part's outline, and `SC-I0308` says so. The needle goes on to it as Ink/Stitch's stitch
    plan does: straight on within the jump length, without the locks `force_lock_stitches` adds after
    other groups.
  - A list of angles is a kind of parameter (`OptionalAngleList`), each angle normalized as an angle is.
  - `fill_underlay_inset_mm` and `expand_mm` need a polygon buffered as GEOS buffers it, which comes in a
    step of its own, M5.7. Until then they are not registered (`SC-W0105`). Pull compensation and the
    coverage and performance step move to M5.8 and M5.9.
- M5.5: between rows a tatami fill's needle travels under the rows sewn after it (`underpath`, on by
  default, `REQ-FILL-TAT-005`), as Ink/Stitch's does.
  - Travel follows 3 gratings of lines across the part, at 45° to the rows either way and square to them,
    the cheapest way. A line costs less the farther it lies from the part's rings, a stretch of ring 3
    times its length, and a line closes once a row sewn crosses it. The way is smoothed and kept inside the
    part. With `underpath` off the needle runs along the outline, as in M5.4.
  - Where no line leads, as to a hole small enough to lie between the lines, the needle runs along the
    rings and rows, where Ink/Stitch goes straight. Ties between equally cheap ways, the rings the costs
    measure from and the points a way is smoothed through follow StitchCraft's own rules
    (`DEV-FILL-007`).
- M5.4: tatami fills are sewn (`REQ-FILL-TAT-001`, `REQ-FILL-TAT-008`).
  - Each part's row segments are sewn once each, back and forth, in the order Ink/Stitch routes them. One
    walk goes through the graph of the segments and the stretches of ring between their ends, with every
    other stretch doubled, and takes a row wherever one is left. The fill starts at the point of its rings
    nearest the needle and ends at the point nearest the next element. Between rows the needle runs along
    the outline, the shorter way round, in running stitches of the running stitch's length and tolerance.
  - Nodes of odd degree are paired by the shortest way between them, and no row is sewn twice, where
    Ink/Stitch can sew one again (`DEV-FILL-006`). The route can differ from Ink/Stitch's where the 2
    start a ring at different points (`DEV-FILL-005`).
  - A fill in parts sews the part nearest the needle first, and each part ends nearest the next. A part
    too thin for a row is sewn round its outline (`SC-W0305`), and a fill that bounds no area says so
    (`SC-W0303`). A fill leaves out needle points nearer the one before than the shortest stitch by
    finalize's rule, which is now one function that both apply.
  - A tatami fill offers its rings to the element before it, which ends nearest them. `fill_method` is
    registered, and the other methods are skipped with `SC-W0011`. The running stitch's length and
    tolerance apply to tatami fills, whose tolerance is 0.2 mm when unset, as Ink/Stitch sews it
    (`DEV-SAT-006`).
  - Travel under the rows (`underpath`), underlay and compensation come in the next M5 steps. The roadmap's
    step for parts is done here, and the later M5 steps move up by one.
- M5.3: a tatami fill's needle points are placed along its rows as Ink/Stitch places them
  (`REQ-FILL-TAT-003`). Fills are still skipped (`SC-W0011`) until M5.4 routes their rows.
  - The points lie on a grid the longest stitch apart, anchored at the design's origin, each row's a
    `staggers`-th of a stitch along from the row before's, so neighbouring rows never line them up. A
    segment takes its start, the grid's points between, and its end, unless `skip_last` is on or the last
    point lies within 0.1 mm of it. With random stitch lengths the points start a random share of a stitch
    in and vary by the jitter, drawn from StitchCraft's generator (`DEV-FILL-004`).
  - `staggers` and `skip_last` are registered for tatami fills, and `max_stitch_length_mm`,
    `enable_random_stitch_length`, `random_stitch_length_jitter_percent` and `random_seed` now apply to
    them too.
  - A parameter can have a default for each family of stitch types, as Ink/Stitch gives some keys
    another default on another kind of element. `max_stitch_length_mm` is 4 mm for fills and empty for
    manual stitch and satin columns. The engine reads an element's settings with its family's defaults.
    The reference pages and the JSON Schema list them, and the contract compares each Ink/Stitch row with
    its family's default.
  - A family with a default of its own needs a value, as Ink/Stitch's fills need a longest stitch. An
    empty value there is the family's default, and a length of 0 or less is raised to the least it
    accepts, with `SC-W0102`. A fill's longest stitch is 4 mm when left empty and 0.1 mm when 0. Manual
    stitch and satin columns read both as no longest stitch.
- M5.2: a tatami fill's rows are laid as Ink/Stitch lays them. Its row settings `angle`, `row_spacing_mm`
  and `end_row_spacing_mm` are read and checked. Fills are still skipped (`SC-W0011`).
  - Rows run at the angle, a whole number of row spacings from the design's origin, so fills side by side
    share their rows (`REQ-FILL-TAT-002`). With an end row spacing the spacing changes steadily towards it
    over the part's height and keeps it beyond. Ink/Stitch's rows can pile up without end there over
    parts a few rows tall (`DEV-FILL-003`).
  - Each row is cut where it meets the outline, as GEOS cuts it for Ink/Stitch (`REQ-FILL-TAT-010`). A row
    along an edge is a segment, and a row the outline touches from inside is split there. Shapely's pieces
    of 2,511 rows across 406 random polygons, 98 of them with holes, are recorded and checked
    (`conformance/fixtures/geometry/shapely-rows.txt`).
  - The roadmap's M5 now has 9 steps: needle points get one of their own (M5.3).
- M5.1: a fill's region, the area its path shows under its fill rule (`REQ-FILL-001`). Fills are not sewn
  yet (`SC-W0011`), but their region is built and what it leaves out is said.
  - Subpaths are flattened within a tenth of a CSS pixel and closed, and cut exactly wherever they cross,
    touch or run along each other. The faces between the cuts are filled by the fill rule, `nonzero` or
    `evenodd`, and the edges between filled and empty faces become outlines and holes.
  - Ink/Stitch fills every fill as if its rule were even-odd. A part the `nonzero` rule fills and the
    even-odd rule leaves empty is filled, as the drawing shows it, and `SC-I0306` says so
    (`DEV-FILL-001`). A subpath of fewer than 3 points bounds nothing (`DEV-FILL-002`).
  - A part of 3 square CSS pixels (0.21 mm²) or less is left out, as Ink/Stitch leaves it out, but with
    `SC-W0303` (`REQ-FILL-002`). A fill under 1.4 mm² gets `SC-W0304`, and a fill in parts `SC-W0307`.
  - The rest of M5 follows Ink/Stitch's tatami fill: its rows, stagger, routing, travel, underlay and
    compensation, on this region. The roadmap and the fills design say how.
- M4.9: satin columns drawn as one path are sewn between rails made from their centre line.
  - The rails are the line offset by half the stroke's width to each side, with the stroke's join, point
    for point as shapely offsets it for Ink/Stitch (`REQ-SAT-016`). Shapely's answers for 1,050 random
    lines are recorded and checked (`conformance/fixtures/geometry/shapely-offset.txt`).
  - Rungs go beside sharp corners and at nodes, 1 mm apart or more, and each is kept when it crosses
    each rail once (`REQ-SAT-017`). A line whose offsets split is cut in half, up to 20 times.
    `SC-W0213` counts the parts left out, and `SC-E0214` says when no rails can be made. A line closed
    with `Z` first starts where a rung crosses the stroke's edge twice.
  - The rails made stay the rails, where Ink/Stitch tells rails from rungs again and can take rungs for
    rails (`DEV-SAT-007`).
  - `SC-W0011` no longer names single-path satins: they are all sewn.
- M4.8: a stroke's width and join, and single-path satins too narrow to stitch across.
  - The SVG adapter reads each stroke's width and join as Ink/Stitch reads them (`REQ-SVG-004`). The
    width is the inherited `stroke-width`, scaled by the average of how far the transforms stretch the 2
    axes. The join is `stroke-linejoin`, with `stroke-miterlimit` for a miter. A width in `%`, `em` or
    `ex`, and a join in capitals, are read as a viewer reads them (`DEV-SVG-001`).
  - It reads Ink/Stitch's design settings from the file's metadata: `collapse_len_mm`,
    `min_stitch_len_mm` and `min_satin_stroke_width_mm` (`REQ-SVG-005`). Before, a file that changed
    them was sewn with the defaults, and nothing said so.
  - Satin columns drawn as one path and no wider than the design's `min_satin_stroke_width_mm`, 1 mm by
    default, are sewn as strokes, as in Ink/Stitch, and `SC-W0212` says so (`REQ-SAT-015`). Wider ones
    are still skipped with `SC-W0011` until M4.9.
- M4.7: satin columns start and end at their nearest points, as Ink/Stitch sews them by default
  (`REQ-SAT-013`, `REQ-SAT-014`, ADR 0014).
  - Elements are generated in sewing order, each with its neighbours (`REQ-GEN-003`). It is given where
    the elements before it left the needle, whatever their thread, and what the next element offers to
    end near.
  - **Start** (`start_at_nearest_point`, on by default). A column starts on the line between its rails
    at `running_stitch_position`, nearest the needle. When only its compensated outline is within the jump
    length, it starts there. The needle then follows the line under the column to its first stitch.
  - **End** (`end_at_nearest_point`, on by default). A column ends on its outline nearest where the next
    element starts. Every part of it is cut in 2 there. The column sews the first halves and follows the
    line to its end. Then it sews the second halves back towards the cut and stitches the end last.
  - Of equally near points, a column takes the one Ink/Stitch's geometry library, shapely, takes. Its
    answers for 1,600 random cases are recorded and checked
    (`conformance/fixtures/geometry/shapely-nearest.txt`).
  - A satin's `running_stitch_tolerance_mm` defaults to 0.2 mm, which Ink/Stitch sews when a file sets
    none. Its settings window shows 0.1 mm (`DEV-SAT-006`).
  - TS-05 and TS-06 sew each column as drawn, from its top, and their goldens are unchanged.
- MC-3 kit: TS-05 and TS-06, the satin test sheets, drawn as designs and sewn by the engine.
  - **TS-05** sews columns 1 to 10 mm wide at zigzag spacings of 0.3, 0.4 and 0.5 mm, for the spacing
    that covers the fabric, the widest column that sews well, and how much the thread pulls a column in.
  - **TS-06** sews the same 6 mm column with no underlay, a centre walk, a contour, a zigzag, and a
    contour with a zigzag, for the underlay defaults.
- M4.6: underlays as Ink/Stitch sews them (`REQ-SAT-004`, `REQ-SAT-010` to `REQ-SAT-012`). Before its top
  stitches, a satin column sews the underlays it turns on, all off by default. Straight stitches no
  longer than the running stitch's length (`running_stitch_length_mm`) join them.
  - The **centre walk** runs along the column at `center_walk_underlay_position`, there and back. An odd
    number of repeats ends at the column's end, and the rest of the column is sewn from there.
  - The **contour** runs along each rail, inset by `contour_underlay_inset_mm` and its percentage, and
    stops short of the column's ends by the inset.
  - The **zigzag** goes to the column's end and back, its insets half the contour's unless set: a new
    kind of parameter, a pair that may be left empty.
  - The centre walk keeps to its own tolerance (`DEV-SAT-004`). Ink/Stitch declares that setting but
    reads the satin's running stitch tolerance in its place.
  - Where the running stitch has several lengths, the stitches that join a satin's underlays take the
    first (`DEV-SAT-005`).
  - `SC-W0206` is a contour underlay too short for its insets, which keeps its length. `SC-W0402` names
    the parameter whose length it raised.
- M4.5: split stitches, as Ink/Stitch splits them (`REQ-SAT-003`). Where an element sets a longest stitch
  (`max_stitch_length_mm`), a longer satin stitch is split as `split_method` says.
  - **Default** splits it into the fewest equal parts no longer than the longest stitch, each split moved
    at random by up to `random_split_jitter_percent` of a part. With `random_split_phase`, the splits
    start at random instead and follow at the longest stitch.
  - **Simple** splits at whole multiples of the longest stitch, which line up in rows, and **staggered**
    moves them along by a `split_staggers`-th of it from one stitch to the next.
  - With even splits, a short stitch's inset is at most a third of the longest stitch.
  - `max_stitch_length_mm` moves from manual stitch's parameters to the settings every stitch type shares,
    for manual stitch and satin columns. Designs store it under the same key as before.
- M4.4: short stitches on curves as Ink/Stitch sews them, which has them on by default (`REQ-SAT-009`).
  On each rail of a satin column, a needle point closer than `short_stitch_distance_mm` (0.25 mm) to the
  last one left in place moves in along its stitch by `short_stitch_inset` (15 %) of the stitch. Points
  that crowd one after another take turns with several insets, such as `15 30`.
- M4.3: satin compensation and random variation, as in Ink/Stitch (`REQ-SAT-001`, `REQ-SAT-006` to
  `REQ-SAT-008`).
  - **Pull compensation** moves both ends of every stitch outward along it, by `pull_compensation_mm`
    plus `pull_compensation_percent` of the column's width there. Negative values move them inward, and
    ends moved past each other meet.
  - **Push compensation** (`push_compensation_mm`) shortens the column at its start and end, or
    lengthens it where negative. A rail too short for it keeps its length, and `SC-W0211` says so.
  - **Random variation.** `random_width_decrease_percent` and `random_width_increase_percent` vary each
    stitch's width, and `random_zigzag_spacing_percent` the step to it. The element's `random_seed`
    starts them, and their values differ from Ink/Stitch's (`DEV-SAT-002`).
  - A parameter for each side takes 1 value for both or 2: for the first rail's side then the second's,
    or for the start then the end.
  - `random_seed` is now one of the settings every stitch type shares, for the types that vary at
    random. It means what it did for running stitch.
- M4.2: satin columns are sewn. Their top stitches go rail to rail, placed as Ink/Stitch places them
  (`REQ-SAT-002`). Pull compensation, short stitches on curves, split stitches and underlays follow in
  M4.3 to M4.6, and until then satins differ from Ink/Stitch's where those apply. Ink/Stitch's short
  stitches are on by default.
  - **Rails** run the same way: `reverse_rails` (`automatic` by default) turns the second rail when it
    runs against the first, and `swap_satin_rails` makes the second rail the first.
  - **Sections.** The rungs cut both rails into sections. Without rungs, the rails' nodes pair up in
    order, as in Ink/Stitch. Rails with different numbers of nodes are named (`SC-W0210`).
  - **Pairs** of needle points go across the column, `zigzag_spacing_mm` apart (0.4 mm by default),
    measured across the column at its outside edge.
  - `satin_method` picks the satin stitch. E, S and zigzag stitches are skipped with `SC-W0011` until M7.
  - An SVG's satin columns are sewn once `stitch plan` reads Ink/Stitch's settings, in M8. Until then, a
    satin is sewn where a caller of the engine sets `satin_column`.
- M4.1: satin columns are recognized. A stroke whose `satin_column` setting is on is a satin column, and
  its path is read as its rails and rungs, as Ink/Stitch reads it (`REQ-SAT-005`). Satin columns are
  skipped with `SC-W0011` until M4.2 sews them, and what recognition finds is reported now.
  - **Rails** are told from rungs by which subpaths meet, by Ink/Stitch's rule, as the design page for
    satins describes. Where the rule names other than 2 rails, the 2 longest subpaths are taken, with
    `SC-W0202`, as in the `#` of 2 rails and exactly 2 rungs. Rails may meet, as at a pointed column's
    tips.
  - **Rungs** join the points where they cross the rails. A rung that misses a rail joins its nearest
    point (`SC-W0203`), and one that crosses a rail more than once is left out (`SC-W0207`, `DEV-SAT-001`).
  - A subpath that is one point is left out (`SC-W0205`), and a path with no subpath longer than a point
    is `SC-E0201`. A path of 1 subpath is a satin's centre line, sewn from M4.8 on.
  - The `satin_column` setting has its reference page.
- **User guide.** An install page, a tutorial that turns an SVG into a PES file, and how-to guides to
  check a machine file, convert it and fit a design to the hoop. A section for each stitch type shows
  running stitch and lock stitches, with pictures of what their parameters change.
  - **Pictures and output made by the code.** Command-line examples are declared in
    `docs/examples.toml`, and `cargo xtask docs` runs them with the `stitch` binary. A picture of a
    design is declared in `docs/shots.toml`, with a panel for each set of parameters, and the engine
    plans it. CI fails when either is stale.
  - The README and the book's front page say what StitchCraft does today.
- The MC-2 kit, with 3 test sheets drawn as designs and planned by the engine. Sewing them tests the
  engine's stitches, locks and plan assembly. The MC-1 sheets, drawn stitch by stitch, test the machine
  and the formats.
  - **TS-02B** is TS-02 with the trims, stop and locks elements ask for (`trim_after`, `stop_after`):
    does the machine trim where an element asks, and do the dashes hold?
  - **TS-03** sews running stitch at 1.5 to 4 mm, bean stitch three and five times, circles at three
    tolerances, and 20 stitches placed by hand at each of 0.3, 0.4, 0.5, 0.7 and 1.0 mm: the shortest that
    sews cleanly is the machine's shortest stitch, which the profile sets to 0.3 mm until then.
  - **TS-04** sews every lock shape but custom at three sizes, at both ends of lines trimmed after, to
    pull at: which hold, and which show?
  - A sheet fails to draw if the engine reports anything about it. Each sheet sews what its checks
    describe.
- M3.10: bug-report bundles.
  - **`stitch bug-report design.svg --says "…"`** writes one JSON file that reproduces what StitchCraft
    does with a design. The file contains the design file itself, the profile, the format and the
    version. It also records the plan as a SHA-256 of each entry, bit for bit, and the machine file as
    its size and SHA-256. Each diagnostic and a panic's message go in too. The command warns that the
    bundle contains the design.
  - **`stitch bug-report --replay BUNDLE`** plans the design again through the same code as
    `stitch plan` and compares each record. With the version that wrote it, the bundle reproduces
    (`REQ-CLI-001`). The replay lists what differs, then and now, and the exit status is 1. A file it
    cannot replay is `SC-E0012`.
  - **When StitchCraft finds a bug in itself,** in a failed plan check (`SC-E0009`) or a panic that
    `main` now catches, `stitch plan` writes a bundle in place of the machine file. It says where the
    bundle is and ends with the new exit status 4 (`REQ-CLI-002`). Other commands say how to report a
    panic.
  - **Docs.** The user guide's first how-to, [Report a bug](docs/src/user/how-to/report-a-bug.md).
- M3.9: finalize, and `stitch plan`.
  - **`stitch plan design.svg -o design.pes`** plans an SVG design for a machine
    (`--profile`, `brother-200x200` by default) and writes the machine file. `--preview` adds a picture
    of what it will sew, and `--report` a JSON report: counts, size, threads and every diagnostic with
    its element. The report is written even when nothing else is, to say why. Diagnostics on the
    terminal name their element.
  - **Finalize.** `stitchcraft_engine::plan` now fits the plan to the machine and checks it, and a plan
    it returns can be written as it is. Where one element runs straight on into the next and they nearly
    touch, a needle point less than its element's shortest stitch from the one before is left out
    (`SC-I0504`). That is the shortest stitch the element's generator used, and finalize never thins what
    the generator spaced. Stitches longer than the machine's longest are split into equal parts
    (`SC-I0703`), each part counting against the stitch budget. `plan` returns no plan for too many
    colour changes (`SC-E0601`), for a design larger than the hoop, reaching past its edge from its origin
    or with its stop position past the edge (`SC-E0701`), and for a broken plan invariant (`SC-E0009`).
    Ink/Stitch only drops stitches no longer than the element's shortest stitch, else 0.1 mm
    (`DEV-FIN-001`).
  - **Lock stitches** are stitches into or out of a lock point (`SewnStitch::is_lock`), so a tie-in's
    last stitch, into the stitching's first point, may be 0.2 mm like the rest of the lock
    (`REQ-PLAN-002`).
  - **Conformance.** `REQ-FIN-001..003` are active. The new `plan` data case kind takes an SVG through
    the engine to golden machine files, as `stitch plan` does.
- M3.8: plan assembly, and the engine's entry point, `stitchcraft_engine::plan(design, profile, budget)`.
  - **Generate.** Each element goes to its stitch type's generator. `stroke_method` picks running stitch,
    the default, or manual stitch. Other stroke methods, satins and fills are skipped with the new
    `SC-W0011` until their milestones. So is an element whose parameters cannot be read (`SC-E0101`) or
    whose work budget runs out (`SC-E0004`). The rest of the design still plans, and with nothing left,
    `SC-E0010` says so. Each element sews with the larger of the machine's shortest stitch and its own.
  - **Assemble.** Elements are sewn in document order, and a new thread colour starts a new colour block.
    Threads are compared by colour, as Ink/Stitch compares them, and two names for one colour are one
    block. The needle sews straight on to the next group in the same thread within the collapse length
    (3 mm, or the element's `min_jump_stitch_length_mm`). Otherwise the group ends with its tie-off, and
    the next starts with a jump and its tie-in. `trim_after` and `stop_after` add a trim or a stop after
    the element, with locks around them. Locks go only there, as `ties` says. `force_lock_stitches` adds
    the tie-off, and manual stitch is sewn without locks unless they are forced. Ink/Stitch joins groups
    the same way. An element that sews nothing has no place for its trim or stop. Both are left out, as
    Ink/Stitch leaves them out, and the new `SC-W0505` says so.
  - **Origin.** The plan is in hoop coordinates, with the design's origin, or the centre of its stitches,
    at the hoop's centre. A stop position adds a jump to it before each stop.
  - **Design settings** (`DesignSettings`) hold the collapse length, the shortest stitch, the origin and
    the stop position, with Ink/Stitch's defaults. The SVG adapter reads them from M8.
  - **Conformance.** `REQ-ASM-001`, `-002`, `-003`, `-005`, `REQ-LCK-001` and the new `REQ-GEN-002` are
    active. Start and end hints (`REQ-GEN-001`) come with the SVG adapter's command symbols, M8.
- M3.7: lock stitches (`stitchcraft_engine::locks`), the tie-in and tie-off at either end of a group's
  stitches. Plan assembly (M3.8) sews them where `ties` says.
  - **Shapes.** Each Ink/Stitch lock id is accepted, with StitchCraft's own shapes behind the ids
    (`DEV-LCK-001`). The half stitch goes forth and back twice over half the first stitch. `back_forth`
    does the same over one step of `lock_*_scale_mm`. The drawn shapes, 7 of them, are sized by
    `lock_*_scale_percent`. Each shape lies on the stitching it secures.
  - **Custom steps.** Numbers in `lock_custom_start` and `lock_custom_end` are steps along the stitching,
    read as Ink/Stitch reads them. Locks of steps follow the stitching round its corners, as Ink/Stitch's
    custom steps do, and `DEV-LCK-002` records the 2 places where they differ. A lock drawn as an SVG
    path is not sewn yet. The half stitch is sewn in its place, and the new `SC-W0503` says so. It also
    names an empty custom lock and pieces that are not numbers.
  - **Shortest lock stitch.** A lock stitch is at least 0.2 mm long. Shorter steps are lengthened, and a
    drawn lock is enlarged. Where a sharp turn would fold a lock of steps onto itself, it is sewn straight.
    The new `SC-W0502` reports each change.
  - **Settings windows** show `lock_*_scale_mm` only for the locks it sizes, and `lock_*_scale_percent`
    only for the locks it scales. A parameter can now be shown for several values of another
    (`when key in VALUES`).
  - **Conformance.** `REQ-LCK-002` and the new `REQ-LCK-004` are active. `REQ-LCK-001` (where locks go)
    moves to plan assembly, M3.8.
- **Prose lint.** `cargo xtask prose` runs Vale on the Markdown lines that a branch adds. It checks the
  project's own style and ai-tells, a published style for phrasing that machine-written text overuses. The
  rules are in the new [writing style](docs/src/contributing/writing-style.md) page, with a glossary. CI
  builds Vale and runs the check, and locally it runs when Vale is installed.
- **Docs audit.** `cargo xtask docs --check` reports a sentence of 12 or more words that is on two pages,
  and a path of the repository in inline code that does not exist.
- **Design pages follow the code.** Each docs page that describes code names its source files in an
  `implements` comment. Every source file of a crate or app is on such a page. `cargo xtask docs for PATH`
  lists the pages for a file, and a Claude Code hook lists them after each edit. A branch that changes a
  page's files changes the page too, or a commit message records that it still holds.
- **SVG input page.** A new design page describes what the SVG adapter reads and what it reports.
- M3.6: manual stitch (`stitchcraft_engine::generators::manual`).
  - **Needle points.** A needle point goes on every node of the path, in order. A curve gives only its
    end node.
  - **Longest stitch.** Stitches longer than `max_stitch_length_mm` are split into equal parts, never
    shorter than the shortest stitch. As in Ink/Stitch, 0 or less means no maximum: an optional length
    of 0 or less now counts as empty, where it used to be clamped up with `SC-W0102`.
  - **Bean stitch** applies; repeats don't.
  - **Shortest stitch.** No hand-placed stitch is shorter than the shortest stitch. A point too close to
    the one before is left out, the last point is kept, and the new `SC-W0403` says how many. Ink/Stitch
    drops such points silently.
  - **Conformance.** `REQ-RUN-006` and the new `REQ-RUN-008` are active.
- `SC-I0605`: writing DST says at how many places its machines will cut the thread where the plan does
  not trim. `stitchcraft_formats::encode` returns the file as `Encoded`, its bytes with notes on
  what the format makes the machine do that the plan does not say; `stitch convert` and
  `stitch testsheet` print them.
- M3.5: repeats, bean stitch and random length for the running stitch.
  - **Repeats.** `repeats` sews a run several times, every other pass backwards. Each pass starts where
    the last one ended, so a turnaround is never a stitch in place.
  - **Bean stitch.** `bean_stitch_repeats` sews each stitch 2b + 1 times. A list such as `"1 0"` is taken
    in turn along the stitches and runs on across repeats, each turnaround taking one step, as in
    Ink/Stitch. With a two-value list, each stretch is sewn the same way on every pass.
  - **Random length.** `enable_random_stitch_length` draws each stitch from its length ±
    `random_stitch_length_jitter_percent` and starts each span at a random phase, still ending exactly on
    the corners. The element's own generator draws the lengths, seeded with `random_seed`, so the same
    element and seed always give the same stitches.
  - **Where it lives.** Repeats and bean stitch are in `generators::passes`, shared with manual stitch
    from M3.6.
  - **Conformance.** `REQ-RUN-004`, `REQ-RUN-005` and the new `REQ-RUN-007` are active.
- M3.4: the running stitch (`stitchcraft_engine::generators::running`).
  - **Placement.** Curves are flattened to within a tenth of `running_stitch_tolerance_mm`. Corners
    (turns of more than 30° between segments) always get a needle point. Stitches are spread evenly between
    corners, so none is longer than its length and none is a short leftover. A pattern of lengths (`"3 1"`)
    repeats along the path. A stitch that strays from the curve by more than the tolerance is split.
  - **Measured straight.** Stitch lengths are the straight line between needle points. Where a path bends
    back within less than the shortest stitch (a cusp, a tight loop, a small closed shape), needle points
    are dropped rather than sewing a stitch that short. When the rules disagree, the shortest stitch wins,
    then corners, then the tolerance.
  - **Diagnostics.** `SC-W0401` reports a part of a path too small to stitch. `SC-W0402` reports a stitch
    length below twice the shortest stitch, which is raised to it.
  - **Shared code.** Strokes are flattened by the engine itself, not with `kurbo`, whose flattening uses
    the platform's maths library. Lengths are compared with one shared slack,
    `stitchcraft_core::units::LENGTH_SLACK`, which the plan checker uses too.
  - **Conformance.** `REQ-RUN-001` to `REQ-RUN-003` are active.
- M3.3: the engine's input model and the SVG reader. A `Design` holds elements in stitching order, each a
  stroke or a fill with exact lines and curves in millimetres, a thread and its parameters; `Design::new`
  checks that ids are unique and every point lies within 10 m. `stitchcraft_svg::read` turns an SVG file
  into one: paths and the basic shapes, groups and `<switch>`, transforms, the root's size and viewBox,
  fill and stroke colours (`currentColor`, `paint-order`, gradients by their first colour) and everything
  that hides an element. Arcs become cubic curves within a micrometre, and all of it computes the same on
  every platform. What it leaves out or simplifies is reported: `SC-W0802` for SVG features it does not
  stitch (text, images, clones, style sheets, clipping, masks, filters, markers, patterns, Ink/Stitch's
  settings, which arrive in M8), `SC-W0804` for geometry it cannot use; `SC-E0801` refuses what is not
  SVG. `REQ-SVG-001` and `REQ-SVG-002` are active, and `read_svg` joins the nightly fuzzing.
- M3.2: every registered diagnostic code has a case. A test named `diag_sc_<code>_<what>` produces the
  code from real input and checks the exact text a user reads; `cargo xtask conformance` fails for a code
  without one and lists every code with its cases in the report. All 13 codes have one.
- M3.1: the parameter registry. Parameters are declared once, beside the code that uses them, with
  `params!`; the typed struct, validation (`SC-E0101` for a value that cannot be used, `SC-W0102` for one
  clamped into range, `SC-W0105` for a key StitchCraft does not know, which is kept), the reference pages
  (`docs/src/user/reference/params.md`), a JSON Schema and the Ink/Stitch contract's StitchCraft column
  are generated from the declaration. The first declaration holds the 14 settings every stitch type shares
  (locks, trims, stops, shortest stitch and jump) with Ink/Stitch's keys and defaults; they change the
  stitches from M3.7. `cargo xtask docs --check` cross-checks the registry with the Ink/Stitch contract and
  the deviations ledger, whose first entry (`DEV-LCK-001`) records that the lock shapes are StitchCraft's
  own. `REQ-PRM-001` and `REQ-PRM-002` are active.
- M2.8: quality baselines. Each library crate's public API is a committed snapshot
  (`crates/*/public-api.txt`, `cargo xtask api`), so an API change shows in the pull request's diff.
  Rustdoc builds without warnings. Line coverage per crate may not drop below its floor
  (`conformance/coverage.toml`, a CI job). Mutation testing runs weekly against recorded counts of
  mutants no test notices (`conformance/mutation.toml`). In GitHub Actions every `cargo xtask` finding
  is an annotation.
- M2.5: coverage-guided fuzzing of the readers (`fuzz/`: `read_pes`, `read_dst` and
  `read_write_preview`, which also writes, reads back and previews whatever it read), an hour every
  night with a corpus that grows from night to night; the target bodies run on every pull request
  (`stitchcraft-testkit::fuzz`). `REQ-FMT-006` is active.
- M2.7: `stitch preview FILE -o FILE.png` (`--style realistic|simple`, `--scale`) draws any PES, PEC or
  DST file as it will sew; `stitch convert FILE -o FILE` rewrites one in another format; diagnostic
  `SC-W0604` when a file stores no thread colours. Documentation images are generated by
  `cargo xtask shots` and compared byte for byte on every pull request: the test-sheets reference and the
  first-sew-out tutorial now show each sheet. The `docs:refresh-shots` label regenerates them on a pull
  request (`docs-refresh.yml`).
- M2.6: preview renderer (`stitchcraft-render`) in a realistic and a simple style, drawn from the
  positions a machine file makes (`REQ-RND-001`) and byte-identical on every platform (`REQ-RND-002`);
  diagnostic `SC-E0005` for previews larger than 4,096 pixels on a side. Writers and previews share one
  rounding function, `Point::to_tenths` in `stitchcraft-core`.
- M2.4: an independent reader, pinned pyembroidery, reads every golden machine file the way
  StitchCraft's reader does (conformance case `pyembroidery-oracle`, run in CI).
- M2.3: round-trip property tests for every writer/reader pair, judged by machine-visible behaviour
  (`stitchcraft-testkit::equivalence`), with fixed seeds per PR and fresh seeds nightly.
- M2.1–M2.2: PES/PEC and DST readers (any PES version's PEC block; trims inferred from DST jump runs)
  and `stitch inspect` for any machine file, with an optional profile check; diagnostic `SC-E0603`.
- M1 (machine checkpoint MC-1 pending): budgets and the diagnostics registry (`stitch explain`); the
  stitch plan, its invariant checker and the `brother-200x200` profile with hoop and comfort-zone
  diagnostics; the Brother PEC palette with CIEDE2000 matching; PES v1 and DST writers; test sheets
  TS-01, TS-02 and TS-10A/B/C (`stitch testsheet`); `stitch profiles`; the conformance runner and its
  report (`cargo xtask conformance`), with requirements named by Rust tests (`req_<area>_<nnn>_…`);
  reference pages generated from the code (command line, profiles, formats, test sheets, diagnostic
  codes) and the first-sew-out tutorial with real output.

### Changed
- A text in an embroidery font no longer warns of each letter's shape that the font draws dashed or see-through (`SC-W0802`). It says
  once how many there are, as `SC-I1105` (`REQ-FONT-073`). What sews is the same.
- M13.90: a line's corners sew mitred in its one satin column (`REQ-AUTO-233` to `REQ-AUTO-236`, `REQ-SAT-035` to `REQ-SAT-037`,
  [a line's corners](docs/src/design/image-to-embroidery.md#a-lines-corners)). Where an automatic stroke turns by 29° or
  more, its stitches lie square to each side and get shorter into the corner, on open and closed lines and with
  sharp, round and flat joins. A miter past its limit ends in a point one width past its bevel, where a spike 4 half
  widths long was. The tip of a sharp corner sews as a small fan that closes its edge. Where a line bends,
  its outside lies as closed as its straight parts, and its crowded inside is thinned. A closed line's column stops
  0.3 mm short of its start. Where a line's corners can't be made so they sew as before, and the new `SC-W0219`
  says why. New settings: `auto_mitred_corners` of automatic digitizing, on by default,
  and `mitred_corners` and `closed_bends` of a satin column, off by default, which digitizing sets. On 285 drawn
  corners the thickest spot falls from 2.63 to 2.38 fills at the median, corners above the cap from 61 to 13 and bare
  cloth from 2.3 to 0.1 %. Over a fill a corner reads 3.47 fills at the median where it read 3.38. `REQ-AUTO-178`, a column to each
  side of a corner, is now what an open line with sharp corners sews with the setting off. The thickness cap looks up
  fewer stitches for the same result.
  Over a fill, where the thread of both adds up, a bend may open outside to 0.46 mm between stitches (`REQ-AUTO-236`).
  In a column with closed bends the thickness cap finds a tight turn at 0.16 mm between stitch ends, where 0.2 mm is
  the measure of the others. One golden file changes, `TS-13C.pes`: the face of TS-13C is drawn in lines, and its half
  digitized automatically sews 79 stitches more, 10,052 in all, with its rings closed outside.
- M13.104: letters sewn onward (`REQ-FONT-070`, `REQ-FILL-TAT-025`, `REQ-FONT-047` restated,
  [letters sewn onward](docs/src/design/fonts.md#letters-sewn-onward)). Each piece of a letter sewn as rows goes from near
  the letter before to near the next, so that few jump threads lie between the letters and hardly any across one. A new
  setting of automatic digitizing, `auto_rows_onward`, on by default; off sews as before, byte for byte. A tatami
  fill's new setting `rows_order`, StitchCraft's own, sews its rows as the route does (`route`, the default), in
  sections, each back and forth and the nearest next (`sections`), or, for a letter's piece, onward (`onward`). On the
  font corpus, main -> this (C): jump threads 4,340 -> 787 (5,657), of them uncovered 19,288 -> 1,425 mm (19,307),
  thickest spot at the median 1.98 -> 1.82 fills (1.91). Pictures' shapes, logos and patches sew the same files. Golden
  files: the fixtures of the letters font's text (`letters-*.pes`, `script-joins.pes`) and the cases that sew rows of
  glyphs change with the pieces' new ways.
- M13.105: a stop before the longest jump threads (`REQ-AUTO-231`, `REQ-AUTO-232`,
  [a stop before the longest jump threads](docs/src/design/image-to-embroidery.md#a-stop-before-the-longest-jump-threads)).
  On a machine that cuts the thread at a thread change but at no jump, a design digitized automatically, typed text
  included, gets a stop in the same thread before each jump that leaves 10 mm or more of uncovered thread, the
  longest first and 3 at the most. The machine cuts there and waits for the start button. `SC-I0931` says where. Two
  new settings of automatic digitizing, `auto_stop_jump_mm` (10) and `auto_stops` (3, 0 for none). The stitches stay
  as they were. Machines that trim jumps get the same files as before. On 76 design pictures the uncovered jump thread falls from
  28,587 to 22,319 mm (C 37,991), and on the logos, patches and texts from 3,376 to 1,228 mm.
  Golden files of the 5 traced pictures and of TS-13A to TS-13E moved, each by its stops alone. The docs pictures
  of designs with a long jump moved too, listed in the pull request; new `auto-jump-stops`.
- M13.102: a row's needle points keep clear of its ends on the pieces sewn as rows (`REQ-FILL-TAT-024`,
  `REQ-AUTO-230`, [a row's needle points keep clear of its ends](docs/src/design/image-to-embroidery.md#a-rows-needle-points-keep-clear-of-its-ends)).
  A tatami fill's new setting `clear_row_ends`, StitchCraft's own and off by default, sews each row as before, its
  turns kept, and then leaves out the needle points nearer the row's first or last point than a quarter of the
  longest stitch, at most 0.5 mm, and splits a first or last stitch longer than the longest stitch. A new setting of
  automatic digitizing, `auto_clear_row_ends`, on by default, turns it on for the pieces sewn as rows: the letters
  of a text and a picture's narrow parts. Other fills, and every photo in the photo style, sew as before. No row
  ends short of where it ended. On the design sets, logos behind C on stitches 9 -> 4 (median 2,372 -> 2,295, C
  2,210), text 4 -> 3 (1,599 -> 1,521, C 1,524), patches 6,005 -> 5,947. The photos sew the same files. On the font
  corpus every file changes and none fails: 382 -> 363 stitches at the median (C 340), the thickest spot 1.98 as
  before, and every text within 0.3 fills of it. Golden files moved: those of the lettering and of the designs
  whose narrow parts sew as rows, listed in the pull request. Docs pictures moved: those that sew letters or narrow
  parts as rows; new `auto-row-ends`.
- M13.100: letters of a text that overlap sew once (`REQ-FONT-069`, `REQ-AUTO-229`,
  [letters that overlap sew once](docs/src/design/fonts.md#letters-that-overlap-sew-once)). The glyphs of one text
  that overlap by more than 0.01 mm², in one thread with the same settings, are one glyph, the union of their
  outlines. A script's joins then sew once. A glyph with no narrow part sews as rows, with no outline. Both follow
  `auto_narrow_rows`. On the font corpus 180 texts change: on 152 set in the same face by C, the thickest spot falls
  from 2.60 to 1.94 fills at the median, and no text is over 3.25 where 9 were. A glyph that sewed whole is up to
  0.43 mm wider, by its rows' pull. `SC-W0930` says when the join needs more work than the budget allows.
- M13.99: a letter's small piece is kept (`REQ-AUTO-008`,
  [a letter's small pieces](docs/src/design/image-to-embroidery.md#a-letters-small-pieces)). A speck that
  doesn't share an edge with an automatic area sews as it is drawn when it is at least 0.3 mm wide on average and
  lies within 1 mm of a part its own shape keeps, such as the dot of an i. Any other is left out,
  as before, and `SC-I0905` says which. A kept piece is a fill smaller than 1.4 mm², and `SC-W0304` says so.
  Specks that share an edge merge as before, so traced photos don't change.
- M13.98: a move is sewn only where its thread is hidden (`REQ-AUTO-053`,
  [runs in place of jumps](docs/src/design/image-to-embroidery.md#runs-in-place-of-jumps)). Between 2 groups
  of stitches that automatic digitizing made, a move within the collapse length is sewn on only when it is
  1 mm long at most, or lies within 0.3 mm of the stitches of the group before it or the group after it.
  Any other move is a jump with our own locks, or a run under a later shape where one is hidden. On the
  design sets the thread past the drawn edge falls from 1.01 to 0.62 mm on logos and from 0.88 to 0.62 mm on
  text at the median. Threads to cut rise from 7 to 11, 7 to 10 and 6 to 12 on logos, text and patches, and
  each new jump adds its 7 lock stitches. Ink/Stitch's files and elements with settings sew their moves as
  before.
- M13.95: the photo style sews no outline round its fills (`REQ-AUTO-224`,
  [the photo style sews no outline](docs/src/design/image-to-embroidery.md#the-photo-style-sews-no-outline)).
  `--style photo` sets `auto_fill_outline` off. On 91 traced photos the thickest spot of the fills falls from
  4.06 to 3.62 fills at the median, with 11 % fewer stitches and 45 threads to cut where there were 56, and
  no photo leaves more fabric bare. The logo style and a design without a style keep the outline, and
  `--set auto_fill_outline=true` brings it back in the photo style. The golden files stay as they were: the
  traced pictures of the perf job sew without a style.
- M15.30: small letters sew as rows ([small letters as rows](docs/src/design/fonts.md#small-letters-as-rows)).
  A text too thin for satin columns sews each narrow part of its glyphs as a plain tatami fill, with no
  underlay, no pull compensation and no expansion, where it ran along its strokes (`REQ-FONT-068`). A dot too
  short for its lines still runs round. `SC-W1133` says the text sews its strokes as rows. Bare inside the
  letters at capitals 4 to 6 mm falls from a quarter to a third to under 1 %. Of 1,455 corpus texts at 4 to
  8 mm, 606 sew otherwise, at 4.31 times the stitches at the median, and 30 reach 3.25 fills where they didn't.
- M15.29: a letter's part whose cut at its corners would still crowd sews whole
  ([a part kept whole](docs/src/design/fonts.md#a-part-kept-whole)). A glyph sewn by the rules of lettering
  keeps such a part, a serif s's spine, as one satin column with `SC-W1128`, where it was cut into pieces
  whose columns fanned across it (`REQ-FONT-041`). Such a glyph's crowding no longer counts toward its text's
  heavy share where a picture's digitizing of it sews no satin (`REQ-FONT-064`). Over the corpus at 6, 12 and
  25 mm, 108 of 286 texts sew other stitches: thickest lower on 55, higher on 25; 3 bold texts at 12 mm go
  over 3.25 fills and 4 texts come under it.
- M13.92: a line's satin column takes its pull compensation by its width (`REQ-AUTO-018`,
  [pull compensation by width](docs/src/design/image-to-embroidery.md#how-wide-a-line-sews)). A stroke
  drawn in a picture sews a tenth of its width past its sides, from 0.1 mm up to `auto_pull_compensation_mm`,
  as a glyph's column does, where it sewed 0.4 mm. Outlines 1.5 and 2.4 mm wide sew 0.32 to 0.46 mm past their
  painted edge where they sewed 0.55 to 0.60, with as many stitches. A part's column keeps 0.4 mm until a
  sew-out says (M13.93). TS-13C, whose face is drawn in lines, sews 9,953 stitches where it sewed 9,955.
  Golden file moved: TS-13C, below.
- M13.82: a piece of the base layer outside every area is left out (`REQ-AUTO-220`,
  [a piece under lines alone](docs/src/design/image-to-embroidery.md#a-piece-under-lines-alone)). Such a
  piece lay under stroked lines alone, whose satin columns sew their own underlay. A piece that an area lies
  on, wholly or in part, sews whole, also where the area sews as columns, and `SC-I0909` says how many pieces
  were left out. A sun of 8 rays round a filled disc leaves 7 jump threads where it left 14, and its thickest
  spot reads 2.93 fills where it read 3.42. The test pictures, sheets and traced dogs sew as before, and no
  golden file changes.
- M13.78: the lines of a stroke sew in a short tour (`REQ-AUTO-218`,
  [a shape's lines](docs/src/design/image-to-embroidery.md#a-shapes-lines)). Each subpath of an automatic
  stroke is a line of its own, and the lines of a shape sew the nearest next, as shapes do, where they sewed
  in the order they were drawn. A batch that holds 2 lines of a shape is also placed with them in their drawn
  order, which is kept unless the tour moves less. Drawn as one path crossing the disc, a sun of 8 rays
  travels 379 mm where it travelled 533. The test pictures, sheets and traced dogs sew as before, and no
  golden file changes.
- M0.21: a pull request's jobs find `main`'s builds in the Actions cache, where other pull requests' had taken their place
  ([guardrails](docs/src/design/guardrails.md#the-gates-in-ci)).
- M0.20: CI rounds are faster a third time, and every gate still runs on every pull request. The 41 tests of `tests/picture.rs` run on
  macOS and Windows too, where they were skipped ([guardrails](docs/src/design/guardrails.md#the-gates-in-ci)).
- M0.19: a pull request's next round of changed-line mutants leaves out those its tests have noticed already, in
  files whose code hasn't changed since ([conformance](docs/src/design/conformance.md#unit-snapshot-and-doc-tests-still-exist)).
  A round that only adds tests then tries the mutants that were missed, where every push tried all of them.
- M0.18: the integration tests of the engine, the SVG and VectorCraft readers and `stitch` are one test
  program per crate, `tests/suite/`, and a build of the engine's tests links 5 programs where it linked 84
  ([guardrails](docs/src/design/guardrails.md#the-gates-in-ci)). The same tests run. The files that a
  workflow or a tool runs by name stay programs of their own.
- M0.17: CI rounds are faster a second time, and every gate still runs on every pull request
  ([guardrails](docs/src/design/guardrails.md#the-gates-in-ci)).
  - The jobs of `ci.yml` and the Ink/Stitch differential build the workspace's own code at `opt-level` 1,
    as the mutants jobs do. The golden files are the same at both levels.
  - The changed-line mutants are counted first and run in parts of about 10, 32 parts at most. A part that
    misses a mutant fails when it ends, and one notice lists every missed mutant. GitHub keeps
    10 annotations of a kind for each step, and a round showed 10 missed mutants before.
  - `cargo xtask corpus --font-files --glyphs` and `--sample` digitize the fonts on every processor of the
    machine, and say their lines in the files' order.
- M13.74: threaded once a little above the limit (`REQ-AUTO-215`, `REQ-AUTO-216`). A design that automatic
  digitizing threads once and whose thickest spot sews above the warning's limit by 0.25 fills or less stays
  threaded once, and the new warning `SC-W0928` says how far above the limit it is. Before, the guard of
  `REQ-AUTO-189` planned it again with each line after its fills, and took that order when it read 4 fills or
  under, at more threadings. Laying the measure's grid 0.1 mm further moves a spot by more than that. The setting
  `auto_thread_once_tolerance_fills` sets the tolerance, and 0 gives the order as before. Further above the
  limit the guard works as before. On 133 designs in 711 settings 8 plans change, all of traced dog test
  pictures: the dogs in 6 threads under the logo style and with `auto_details_last`, and the running dog in 9
  threads with `auto_min_likeness` 1. They are threaded 6, 6, 6, 6 and 9 times where they were threaded 7, 8,
  9, 9 and 13 times, with 81, 65, 64, 43 and 73 jumps where they had 88, 70, 69, 65 and 90. They read 4.21,
  4.08, 4.07, 4.18 and 4.18 fills at their thickest, where they read 3.99, 3.99, 3.95, 3.96 and 3.95. No golden
  file changes.
- M13.73: the cap's knots by default. `auto_short_stitches` is `knots` by default, where it was `above_limit`:
  below the warning's limit too, the cap pulls in a column's points at tight turns and under later shapes,
  and above it goes on past a spot it can't lower (M13.64). Over 69 designs no thickest spot rises, and the
  area at 3.25 fills or more falls from 2,600.0 to 2,067.8 mm². It costs threadings on 2 designs. Under the
  logo style the 2 traced dog test pictures in 6 threads sew 3.99 fills at their thickest, where they sewed
  4.21 and 4.32. They are threaded 7 and 8 times where they were threaded 6, and sew 88 and 70 jumps where
  they sewed 81 and 65. TS-13A's export in VectorCraft takes 75.63 % of the instructions allowed, 73.35 % before. Set
  `--set auto_short_stitches=above_limit` for the columns of before.
- M1.11: a design's threads get the Brother entries of least total difference (`REQ-THREAD-002`). A PES file
  names each thread by an entry of Brother's list, and a machine shows that entry's colour. When 2 threads
  wanted one entry, the nearer one took it and the other could end far from its colour: a mid blue was named
  Silver, 18.0 away, where Sky Blue is 13.0. The threads now get the entries whose CIEDE2000 differences add
  up to the least, an exact assignment. `SC-W0607` names a thread more than 13 from its entry, such as a mid
  brown, which Brother's list has no colour near. Of 134 designs measured, 2 change entries, and nothing
  sews differently: every golden file stays as it was.
- M13.72: a fill's stitches made cheaper (`REQ-FILL-TAT-020` to `REQ-FILL-TAT-023`, `REQ-AUTO-212`), with
  every machine file the same byte for byte. The nearest ring side passes over sides whose box lies farther
  than the side found. A point is placed by a ray to the nearer edge of the grid of sides. A stitch clear of
  the rings after another takes its place in the part from it. The lines under the rows keep their lists of
  edges in one array. Inside VectorCraft TS-13A's export takes 73.4 % of its budget, against 83.5 %. The perf
  job's split counts reading, a column's stitches, and the thickness measure with the cap by the names they
  have, where they read 0.
- M13.66: a traced picture's overlaps made cheaper (`REQ-AUTO-205`, `REQ-AUTO-206`). Each step of an
  automatic area's overlaps now takes the shapes beside it only within a window round the place its result
  can be, clipped to it, so a large neighbour's far points cost no geometry. The traced dogs plan with 27 to
  35 % fewer instructions, the pear with 8.5 % and the TS-13 sheets with up to 3.8 % fewer, and every design
  sews as before: the golden files stay as they were. A dog still needs more than VectorCraft allows an
  export, so it still sews from the command line.
- M13.63: each thread threaded once (`REQ-AUTO-184` to `REQ-AUTO-189`). On a machine with one needle each
  thread change is a rethread by hand, so a design digitized automatically now threads each thread once
  wherever its shapes allow it: a design of 6 threads is threaded 6 times. A line sews after the fill it
  borders only where that costs no thread change, as a satin column does, and elsewhere with its thread,
  before the fill, whose rows end on it. The base layer sews in the thread the order starts with. A satin
  column sews after a part's running line it borders where that costs no thread change, so that it doesn't
  reach its overlap under the line. On 78 designs 74 thread each thread once, where 65 did: the 4 traced dogs
  are threaded 6, 9, 6 and 9 times, where they were 9, 13, 9 and 12, and photos traced in 9 and 12 threads
  10 and 12 times, where they were 47 and 48. A thin line sewn before the fill beside it shows less of its
  thread: on the dogs 37 fur lines newly show less than half of it, and `SC-I0926` counts such lines and names
  the ones to look at. Where a shade is drawn both under and over another, `SC-W0925` names the shapes, and
  the thread is threaded again. `--set auto_thread_once=false` sews every line after the fills beside it, as
  before. `SC-I0907` now says how many times the machine is threaded beside the thread changes. Thickness
  comes first. Where threading once leaves a spot above the warning's limit, the design is planned again with
  each line after the fills beside it. If that keeps it at the limit or under it, it sews that way, and
  `SC-W0927` says how many more times its threads are threaded. With `auto_details_last` on, 2 traced dogs
  sew that way, each threaded 3 times more.
- M13.62: points stay points (`REQ-AUTO-183`, `REQ-SAT-032`). A satin column that tapers to a point, such
  as a sun's ray, now sews to a point. Its pull compensation falls to 0 over the last 2 mm before an end whose
  rails meet, where each pair was widened by the whole 0.4 mm and the column ended in a bar about 0.85 mm
  wide. A ray drawn 0.13 mm wide 0.5 mm from its tip sews 0.30 to 0.40 mm wide there, where it sewed 0.90 to
  0.96 mm. The lock at a point lies inside the shape. A satin column's new setting `point_taper_mm`, 0 by
  default, sets the length, and automatic digitizing sets it from `auto_point_taper_mm`, 2 mm by default:
  `--set auto_point_taper_mm=0` sews the blunt ends of before. On 64 designs no design sews above 4 fills
  that sewed at 4 or under, and the area above the cap falls on every set. Several thickest spots now rest
  just under 4 fills, where the cap stops: the 2 badges and TS-13A at 3.99, where they sewed 3.96 and 3.95,
  and the running dog in 6 threads at 3.99, where it sewed 3.92. Golden files: TS-13A, TS-13B and TS-13C,
  whose digitized columns that end in points sew them narrower (TS-13B 3 stitches fewer).
- M13.57: less thread where satin columns meet (`REQ-AUTO-167` to `REQ-AUTO-169`). Where 2 satin columns
  that automatic digitizing made lie side by side, the one sewn first reached 1 mm, its whole overlap, under
  the other, and the other laid 0.4 mm back over it: 1.4 mm of 2 columns' stitches on each other along the
  join, the thickest spots of designs with many columns. Now the first reaches 0.4 mm under the other, its
  pull compensation. Along a fill or any other shape sewn after it, it still reaches the whole overlap. The
  new advanced setting `auto_column_reach_mm`, from 0 to 2 mm, sets how far the column lies under the
  other, and `--set auto_column_reach_mm=1` sews as before. Under the logo style, where a design still ends at 4 fills or
  more and a shape that prefers satin columns lies at the thickest spot, the thickness warning `SC-W0913`
  adds that `--style photo` fills more of the design, which often sews thinner. The machine checkpoint
  sews a test piece of columns meeting (`docs/src/plan/machine-testing.md`). The key is
  `stitchcraft_engine::auto::COLUMN_REACH`.
- M13.59: shapes whose width swells and tapers (`REQ-AUTO-174`, `REQ-AUTO-175`). A part of an automatic
  shape whose width swells and tapers, such as a leaf or a petal, is filled whole with its outline once it is
  4 mm wide somewhere (`auto_min_fill_width_mm`). It sewed as a satin column, or was filled when its column
  crowded, so 2 like leaves could sew 2 ways. A narrower one, such as a ray, keeps its column. A broad
  shape's points that taper, a crescent's tips or a star's, stay in its fill, where they sewed as columns
  beside it. An even stick or string still sews as a column over the fill. The white disc round TS-13D's star
  is filled whole now, and the star sews on it whole. The `satin` choice of `auto_prefer`, the `logo` style
  and a shape's `auto_stitch` keep columns as before. Letters sew as they did, and the area that sews 3.25 fills
  or more falls or stays on every set measured. A satin column that tapers to a point, as a sun's ray does,
  still ends blunt, as before.
- M13.60: clean ends of satin columns (`REQ-AUTO-177`, `REQ-AUTO-178`). Where a slanted or curved edge
  cut a column's end, as a circle cuts a band, its stitches spread like a fan along the column, over the
  shape beside it. Now they stay square to the column up to the end and grow shorter into the
  corner. A line that turns by more than 60° at a sharp corner sewed one column round it, whose stitches
  fanned round the inside of the corner. Now it sews a column for each leg, and the legs meet on the
  corner's bisector. A narrow line walks its whole length once, then sews its legs back from its far end.
- M13.58: smooth satin edges (`REQ-AUTO-170` to `REQ-AUTO-173`, `REQ-SAT-030`). A satin column that
  automatic digitizing makes sews every stitch from edge to edge, and keeps its spacing on the inside of a
  bend: the outside opens to 0.5 mm at the most, by the satin column's new setting `bend_open_percent`,
  which digitizing sets to 25. The inside edge of a curve sews as one row, where every other stitch ended
  short of it before. The plan pulls crowded ends in by a quarter of the column, and later by half, only
  at a spot above the warning's limit of 4 fills. `SC-I1119` says how many points it pulled in, and where. The new automatic-digitizing setting `auto_short_stitches` gives the
  old look with `crowded`: `--set auto_short_stitches=crowded`. A shape that sets `short_stitch_distance_mm`,
  `short_stitch_inset` or `bend_open_percent` sews by them, as before. Lettering, and satin columns drawn
  by hand, sew as before. The cost is on the outside of a tight curve, where stitches lie up to 0.5 mm
  apart. The machine checkpoint MC-8 sews a test piece both ways (`docs/src/plan/machine-testing.md`).
  `REQ-AUTO-071` is retired: its distance of 0.35 mm is the `crowded` value.
- M13.61: a small detail on top stays on top (`REQ-AUTO-182`). A small disc with a dot drawn on it, as an
  eye with its pupil, sewed as a wheel. The disc's ring round the dot was one satin column whose stitches all
  ran in to the dot, and it sewed after the dot and covered it. Now, where other shapes fill a ring's hole
  and its outer edge is more than twice as long as its inner one, the ring is filled whole under them, and
  they sew on top.
  The review set's fish shows its pupil whole, and the eye's thickest spot falls from 3.55 to 3.23 fills.
  A border round a field, as a patch's, keeps its satin column, and so does a ring set to `auto_stitch`
  satin. There is no setting. Of 63 designs only the fish and TS-13A change, with no thread change or jump
  thread added.
- M13.56: every plan the engine returns is checked after the cap, and the check knows the thread's state
  (`REQ-PLAN-008` to `REQ-PLAN-010`). The thinning pass and the cap took needle points out after finalize's
  check, and the plan went out unchecked. Now the invariants run on the plan that is returned, with 2 new
  rules: each run starts and ends with the locks its element's `ties` asks for, and each trim follows a
  stitch sewn since the thread was last cut. A plan that breaks one is reported as a bug, `SC-E0009`,
  instead of returned. From M13.56 a stop ends a run of stitches, as the machine cuts there: the length
  rules and the thickness measure no longer count a stitch across it. One model of the needle and the thread,
  `stitchcraft_plan::ThreadState`, serves every check. Nothing that sews changes, and no golden file does.
- M6.18: the editor's preview of a fill shows only what sews (`REQ-VC-024`). At the outline level,
  which VectorCraft shows for a fill too large for its rows, a fill was drawn with a line every 3 mm across
  it, which read as jump threads. It is now drawn whole, and the editor doesn't draw lines across a large fill.
  What sews is unchanged: the machine files and the golden files stay as they were. M6.19, a large fill's
  real rows in the editor, waits for VectorCraft to give live effects a heavy budget or overlays.
- M13.25: a shape's name starts with how it sews and its number, and ends with its thread: `Column 1, Russet
  Brown`, `Left out 1, White`, and Expand's `Base layer 1, Red` (`REQ-AUTO-125`). VectorCraft's Layers panel
  shows about 20 characters of a row, and the kind and the number now always fit in them. With the comma that
  ends the number, a search for `fill 1,` finds `Fill 1, Red` and not `Fill 12, Red`. A document traced
  before keeps its names, and a shape added to it later is named in the new order. Golden files stay as
  they were.
- M13.53: the stitch rule and how an outline is drawn, findings only (`REQ-AUTO-135` to `REQ-AUTO-139`,
  planned). On main the same outline drawn 2 ways within 0.02 mm sews 163 of the repository's 392 traced
  picture shapes and 324 of 1,116 letters by another rule. 3 prototypes, measured against main, each
  raised the area at 3 fills, and the owner chose on 2026-11-20 to stop the step and keep main's rule. The
  design page records the causes, the measures and 2 possible steps of their own. Every design sews as
  before, and the golden files stay.
- M13.51: fewer points from the tracer, an option off by default (`REQ-CLI-024`).
  - `stitch plan picture.png --fewer-points` asks Image Trace for Paths 0 and Corners 0, which draw the
    outlines of the pear and the 4 traced dogs with 35 to 42 % fewer anchors and half the jags, for the same
    colour error. The dogs then sew 1.5 % fewer stitches and leave 8 % fewer jump threads, but their area at
    3 fills grows by 28 %, so the option is off until M13.53. Without it `stitch plan` traces as before.
  - The smoothing pass of the same evidence, `REQ-AUTO-131` to `REQ-AUTO-134`, is step M13.52, off by
    default. Its cases are ignored as planned, a reason `cargo xtask conformance` now accepts for the case
    of a planned requirement alone.
- M13.48: details last is off by default again (`REQ-AUTO-098`).
  - `auto_details_last` is off, and `auto_min_likeness` stays 0.85. On the traced dogs details last cost
    1, 4, 7 and 7 jump threads, each cut by hand, and their likeness didn't move. It comes back on by
    default once the search for the fewest thread changes no longer sews a thread's whole batch later for it.
  - The traced dogs leave 1, 4, 7 and 7 jump threads fewer than with M13.45, and sew as with likeness
    merging alone. `REQ-AUTO-103`'s cases set both settings themselves.
  - Set `auto_details_last` to true to sew the details last, as M13.45 did.
- M13.45: likeness merging and details last are on by default (`REQ-AUTO-103`, `REQ-AUTO-108`).
  - `auto_min_likeness` is 0.85, where it was 0, and `auto_details_last` is on. Both landed off, since each
    can change the order the blocks sew in, and M13.35's cap now limits every spot to 4 fills in any order.
  - Of the repository's pictures only the traced dogs and the marked patch drawn abutting sew differently. The dogs on turf keep 3 and 4 thin
    lines more, and their likeness rises from 0.814 and 0.779 to 0.856 and 0.829. The dogs leave 4 to 8 jump
    threads more, and each sews less area at 3 fills or more.
  - A detail moves to sew after a larger area only together with its own details and columns
    (`REQ-AUTO-108`). Of 2 rows of threads with as few changes, the search prefers the one that keeps them
    on top. Without it a
    traced dog's tan patch lay under the edge of the grey area round it, which had moved.
  - Set `auto_min_likeness` to 0 for fewer jump threads, or `auto_details_last` to false, to sew as before.
- M13.37: traced letters sew as strokes (`REQ-AUTO-087`, `REQ-AUTO-088`).
  - A block letter or a logo's bars traced as an automatic area sews a satin column along each straight
    stroke. Its stitches lie square to the stroke. Its centre lines' columns ran on round its corners. The M's stitches lean at most 17° to 19° from square, where they leaned up to
    56°, and TS-13B no longer warns of leaning stitches (`SC-W0208`).
  - Where 2 strokes meet, the one the part goes on past runs through and the other stops against it and
    sews first. Of 2 that end there, the squarer end runs through, as an M's stem does. 2 that meet at a
    sharp angle, as at an A's apex, are cut along the line that halves it, and at an L's corner the longer
    runs through. Of 2 strokes that cross, the longer runs through and the other sews in 2 columns.
  - A stroke that stops has no push compensation. A stroke wider than 1.1 mm ends on the other's side,
    and the other's pull compensation covers the line where they meet. MC-8 checks that line.
  - Curved strokes, a C's, an S's and a D's bowl, keep their centre lines' columns.
  - The lettered patch is 4.00 fills thick at its thickest, where it was 4.20. TS-13D's digitized half is
    4.23 where it was 4.17, at the stacked emblem's white ring, whose frame now sews as strokes so the
    ring's column starts elsewhere. Its area at 3 fills or more fell by 16.5 mm². TS-13D's white frames sew
    as columns, where they were filled (`SC-I0902` said so twice).
- M13.36: a traced letter keeps its counters open, and its columns meet without gaps (`REQ-AUTO-084` to
  `REQ-AUTO-086`). The owner said of MC-8's traced lettered patch that the A has no white space and the
  letters have new gaps.
  - Round a hole of an automatic area that a disc 0.8 mm across fits in, and whose box no shape drawn
    later meets, a satin column's rail has no pull compensation on the hole's side, and its stitches end
    on the hole's edge. The patch's A shows 62 % of its counter, where it showed 7 %.
  - A satin column whose rails pair evenly, and one along such a hole, moves its first crowded needle
    point no farther than its edge and 0.1 mm. The notches along the M's stems are gone.
  - A satin column that walks its middle once starts at its start, not at the point nearest the needle.
    The patch's thickest spot is 4.20 fills and the traced pear's 4.20, where they were 4.33 and 4.55.
    TS-13B's digitized half leaves 44 jump threads where it left 42, and TS-13C's sews down 1 of its 13
    where it sewed down 5.
  - Public API: `auto::EDGE_REACH` and `auto::OPEN_HOLE`, so that the cases import them. The testkit
    measures what shows of each area's own shape (`fabric::shown`).
- M13.33: the largest costs of automatic digitizing brought down, with the same stitches. Every golden
  file and every traced dog's export is the same, byte for byte.
  - Snap rounding keeps the rings as places among the hot points and looks at an edge again only where it
    may pass a new hot point. Each point's edges are sorted once for the faces and the parts.
  - An intersection or a difference leaves out the groups of parts that can't reach its result, and the
    overlaps grow a line's neighbours only near the line.
  - The work charged to a budget falls with the work done.
- M13.35: no spot of an automatically digitized design sews above a cap (`REQ-AUTO-071` to `REQ-AUTO-076`).
  The owner said of the thickest spots M13.30 left, 5.5 to 7 fills, that they won't work. The cap of 4 fills
  isn't met yet: the traced dogs sew 4.5 to 5.9 fills at their thickest spots, the other designs up to 4.55.
  - An automatic satin column moves its crowded needle points in: a point closer than 0.35 mm to the last
    one left on its rail moves in by 25 % of its stitch, the next by 50 %. A straight column keeps all.
  - An automatic satin column narrower than 2 mm walks its middle once, not there and back, and sews its
    top stitches back to where it started. The next column of its part starts nearest there.
  - Everything automatic digitizing makes locks in steps of 0.3 mm, the machine's shortest stitch, where the
    half stitch went up to 1 mm.
  - Where a spot of a planned design digitized automatically still sews above 4 fills, a last pass takes
    thread there that is hidden or that the design doesn't need: travel that goes out and back, lock
    stitches beyond one back and forth, the base layer's row ends under shapes sewn later and then other
    shapes' row ends there, moved back along their rows. It keeps every top stitch that shows, and it
    doesn't make a jump thread. `SC-I1119` says what it took.
  - An outline round a fill sews through a stretch of its edge under a fill sewn after it only when the
    stretch is 12 mm or shorter. Each longer stretch is left out, and costs a jump.
  - Where a shape sets a column's short stitches or a lock, its settings are used.
  - Public API: `auto::CROWDED_CLOSER_THAN` and `CROWDED_INSETS`, the keys
    `common::LOCK_START`, `LOCK_END`, `LOCK_START_SCALE` and `LOCK_END_SCALE`, and
    `generators::satin::SHORT_STITCH_DISTANCE`, `SHORT_STITCH_INSET` and `CENTER_WALK_UNDERLAY_REPEATS`, so
    that the cases import them.
- M13.30: less thread where a design sews thick (`REQ-AUTO-067`). The owner's first concern on 2026-11-16
  was how thick her traced dogs sew along the edges between their patches, and M13.29 measured that the
  overlaps cause most of it.
  - The overlap of an area is 1 mm wide along its rows, and as wide as its pull compensation, 0.4 mm,
    across them: the thread pulls a row in at its ends and not sideways.
  - Under a part of an area narrower than 3 overlaps, the overlap is half as wide, so that the areas on
    both sides don't fill a thin part between them. It is the owner's idea.
  - Where 2 areas would both sew under a shape sewn after them, only the area sewn first does. It is the
    owner's idea too, and one overlap at the most then lies under a shape at any place.
  - Under a satin column and under the part of a line or a column, the overlap is as it was. Across
    the part of a running line, the area sewn first goes on under the area beyond, 1 mm from where it
    meets it.
  - The base layer sews one layer, its rows across the fills' rows, where it sewed 3 layers 60° apart as
    Ink/Stitch's Knockdown Fill does. The new advanced setting `auto_base_rows` at `lattice` sews the 3
    layers, for a fabric with pile. 3 in 10 of the base layer's millimetres of thread lay along its own
    edge, up to 2.3 fills under the ends of the fills' rows.
  - A part that would sew as one satin column is filled when the column would sew more than 2 mm of one
    rail to 1 mm of the other, and `SC-I0902` says so (`REQ-AUTO-068`). Such a column laid up to 6.6 fills
    where its stitches met. A part with a hole and a part of several columns sew as they did.
  - The 4 traced dogs have 55 to 64 % less area with 3 fills of thread or more. No picture has a piece of
    1 mm² with 6 fills or more, where the dogs had 6 to 12 mm². By the check of the cover they cover the
    fabric as before. They sew 6 to 8 % fewer stitches. 15 to 18 shapes of each dog that sewed as satin
    columns are fills. The dog on turf leaves 2 and 1 more jump threads, the running dog 2 and 9 fewer.
  - Worse: the dog on turf in 9 threads changes thread 13 times where it changed 12. A line sews after a
    fill it borders, and nothing made it wait for a column. With the new fills, every order within the
    rules has 13 changes or more. 16 stitches of the dogs show on another colour, where 14 did.
  - Test sheet TS-13F is the ladder of squares that MC-8 sets the limits of thickness with, 112 × 57 mm
    and 18,543 stitches. It has squares of 1 to 6 fills on each other, bare and under a satin outline 2 mm
    wide. Under them 3 fills are cut into patches 1.5, 2 and 3 mm across that overlap by 1 mm. `stitch
    testsheet TS-13F` writes it, and VectorCraft's Test Sheet filter draws it.
  - The Test Sheet filter's help gives the first part of a title once, on the first of the sheets that
    share it: TS-13B to TS-13E are listed without "Pictures digitized automatically". The 17 sheets then
    fit in the 1,000 characters VectorCraft shows. The reference page has every title whole.
  - `SC-W0913` is shorter, so that VectorCraft, which shows 500 characters of a warning, shows its hint.
    It reads "Thread is up to 5.5 fills thick at (x, y) mm from the design's centre", then the 3 shapes
    with the most thread, each with its colour and its fills, and the areas at the 4 limits. The hint is
    "Sew a test piece of it first. `stitch preview --style thickness` draws the thick places."
  - Fixed on the way: the overlap of an area went across the part of a line and then as far again where
    a column sews along the part too, or where a later area already sewed it.
  - Measured and left out: an overlap sewn with every other row, which the owner also asked about, half
    the overlap under columns, an overlap of 0.5 mm, and no outline along an edge between 2 areas
    ([design](docs/src/design/image-to-embroidery.md#less-thread-where-areas-overlap)).
- M0.11: CI rounds are faster, and every gate still runs on every pull request.
  - `web.yml` builds VectorCraft's editor once for each release, compiler, set of tools and build script,
    and keeps it in the Actions cache. Other rounds build the plug-ins alone
    ([the editor and its release](docs/src/design/vectorcraft-integration.md#the-editor-and-its-release)).
  - The gates of `cargo xtask ci` run in CI as 4 jobs side by side, one for each group. A test fails when
    a group has no job. `cargo xtask ci --group NAME` runs a group, and the summary gives each gate's time.
  - The tests on macOS and Windows run with cargo-nextest, and their doc tests with `cargo test --doc`.
  - `cargo xtask prepush` runs, before a push, the checks that most often cost a round of CI
    ([guardrails](docs/src/design/guardrails.md#before-a-push)).
- M13.31: test sheet TS-13D is 2 sheets, and the compatibility gate says when an export nears VectorCraft's
  budget.
  - TS-13D keeps its 2 emblems, now 5 mm apart (89 × 100 mm, 21,616 stitches), and the new TS-13E has its 2 buttons
    (24 × 108 mm, 6,380 stitches). Together they were 27,988 stitches on one sheet. No rule of the engine
    changed. VectorCraft ends an export after 10 billion instructions and 4,000 more for each byte of the
    document, and the one sheet's export took 10.872 of its 10.905 billion.
  - The gate's contract test fails a test sheet whose export takes more than 85 % of that budget. Its
    message names the sheet and gives its count beside the limit (`REQ-VC-015`).
  - `compat.yml` runs on pull requests that change a library crate. M13.17 changed what an export costs,
    and the gate didn't run on its pull request.
  - The Test Sheet filter's help starts "The test sheet to draw:", and the titles of TS-13D and TS-13E
    are short, so that a line for each sheet fits in the 1,000 characters VectorCraft shows.
- M13.17: the jump threads of automatic digitizing (`REQ-AUTO-053`). A machine with one needle cuts no
  thread at a jump, and a traced photo left scores of jump threads to cut by hand.
  - Between 2 shapes of one thread that automatic digitizing made, the needle sews a run where the
    stitches sewn later cover a way from one to the next, and neither ties off nor jumps. The run is
    travel stitches 2.5 mm long at most, 0.4 mm or more inside the fills and satin columns that cover it,
    or under stitches of its own colour sewn later, as a fill's outline is. It goes round what would show
    it, up to twice the move and 10 mm in length.
  - What covers is read from the stitches themselves, on a grid of 0.2 mm, so a fill with rows far apart
    covers nothing. A design routes the same on every machine.
  - The owner's traced dogs leave 69, 79, 60 and 83 jump threads where they left 76, 84, 73 and 96, and
    sew 18 to 52 stitches fewer, with 28 to 109 mm of thread in runs. The traced pear keeps its 2 jumps and
    the Alpine Night badge 5 of its 6 in one thread, which nothing sewn later covers. Measured first, every
    order of the dogs' shapes leaves 43 to 58 or more. Nothing is sewn after the last thread, or
    after the lines that follow the fills they border.
  - A move within the collapse length stays a stitch. Where it would show for 1 mm or more on another
    colour it becomes a run if a way is covered. The roadmap's row had it jump where none is. Measured,
    that left each dog 5 to 15 jump threads more. Such a move stays a stitch, and `tests/auto_photos.rs`
    keeps the dogs' 2 listed for M13.18.
  - Elements with settings keep their jumps, and the Auto effect's dialog has the rows it had.
  - `SC-I0914` says when a design needs more work than the budget allows to look for runs, and names the
    element from which its moves are as they were.
- M13.28: the outline round a fill is on by default (`REQ-AUTO-051`, `REQ-AUTO-052`). Shown the badge's
  stars with and without it, the owner preferred the outlines.
  - `auto_fill_outline` is on, and the Auto effect's dialog has a row for it, **Outline round fills**.
    The base layer's offset made room and is an advanced setting now. To sew without outlines, turn the
    row off, or pass `--set auto_fill_outline=false`.
  - An outline keeps to its edge within 0.1 mm, so that the outline of a round shape is round. A running
    stitch's own 0.2 mm outlined the badge's moon, 9.6 mm across, with 12 sides, and it has 18 now.
  - An outline costs fewer jumps. It sews through a stretch of its edge of 25 mm or less under a later
    shape, and its last line ends nearest where the next element starts. A traced dog's outlines bring 3
    to 6 jumps, where they brought 19 to 30. They add about a tenth to its stitches, and no thread change.
  - Golden files: TS-13A to TS-13D changed, since the digitized half of each sews its fills' outlines.
    TS-13A is 0.23 mm taller and TS-13C 0.25 mm, by an outline along the lowest edge. TS-13D says
    `SC-I0504` too, for the needle points left out where an outline starts at its fill's last stitch. The
    recorded numbers of `tests/auto_fabric.rs` and `tests/auto_photos.rs` moved with the outlines.
- compat: the plug-ins and the compatibility gate work with VectorCraft 0.24.1, which the gate now pins
  (0.22.0 before). VectorCraft 0.23.0 and 0.24.0 came out in between and never ran through the gate, so
  `compat/supported.toml` has no row for them.
  - From VectorCraft 0.23 a filter with a heavy budget, such as Stroke to Satin, is installed only
    once a person allows it: with **OK** in the app, or by starting `vectorcraft-cli` with
    `--allow-plugin-grants`. The install page says how. The gate's runs that install such a filter start
    with that option when the command line has it.
  - Each of the gate's runs of `vectorcraft-cli` has `VECTORCRAFT_NO_PREFS` set. It doesn't keep plug-ins
    for the next run, or leave any in the VectorCraft of whoever runs the gate.
  - The docs' pictures of VectorCraft's window get Stroke to Satin from a profile that `vectorcraft-cli`
    installed it into, since the app takes it from no request.
  - The window probe no longer fits the artboard again before a screenshot: from 0.23 VectorCraft's opening
    fit follows the canvas while the window settles.
  - The contract tests build against 0.23's `effect::apply`, which takes the document, and 0.24's paints,
    which can name the stage.
- M13.22: automatic digitizing sews the elements in the order that changes thread least (`REQ-AUTO-037`,
  `stitchcraft_engine::auto::neighbours::order`). Each change is a rethread by hand on a machine with one
  needle.
  - The elements sew in batches of one thread, and a metered search finds the row of batches with the
    fewest thread changes of any order that keeps each shape after what it lies on and each running line
    after the fills it borders. Before, each thread sewed while it lasted and the thread of the first free
    shape came next, which came back to a thread again and again.
  - A satin column that automatic digitizing made sews after the fill it borders only where that costs no
    thread change. Where it sews first, it reaches its overlap, 1 mm, under the fill. Every column sewed
    after its fill before.
  - The base layer's thread sews first of the shapes on it.
  - The owner's traced dogs change thread 8 and 12 times in 6 and in 9 threads, where they changed 12, 22,
    16 and 28 times. They jump 84, 91, 79 and 108 times, where they jumped 82, 94, 81 and 112 times, and
    leave 77, 78, 70 and 95 jump threads on the PE800, where they left 71, 73, 64 and 84: the machine cuts
    the thread at a change and not at a jump. They lay 17 stitches astray, where they laid 21. One sliver
    is left, where 2 were.
  - A search that needs more work than the budget allows sews the elements from that run on as before, and
    `SC-I0907` says so. The dogs' searches keep 87 to 3,584 rows of batches of the 500,000 that the default
    budget allows.
  - `SC-I0907` may now say that the order changes thread more often than paint order. In paint order, a
    trace drawn colour by colour sews its lines before the fills beside them.
  - No new setting. A design sews in another order than it did: write its machine file again.
- `cargo xtask docs --check` compares the Ink/Stitch contract with the parameter registry the other way
  too. A registered row of `conformance/inkstitch-params.toml` gives its key to stitch types, and each of
  those that the engine sews must be one that the key's declaration applies to, unless an `[[unapplied]]`
  entry gives the reason. M10.6's tartan fill left `max_stitch_length_mm` out at first, and no gate noticed
  it. The check found the 7 underlay settings that Ink/Stitch's settings window shows for a cross stitch,
  whose sewing reads none of them, and an entry gives the reason. The contract page lists the entries.
- Mutation testing on a pull request runs in 16 parts instead of 8. The lines M7.7 changes hold 654
  mutants, and 5 of 8 parts ran past the jobs' limit of an hour and a half.
- The machine's stitch limits hold for the plan, and a machine file's stitches are within 0.14 mm of the
  plan's (`REQ-PLAN-002`, `REQ-FMT-002`). A writer rounds each position to 0.1 mm, so 11.95 mm from
  (0.04, 0.04) to (8.49, 8.49) is 12.02 mm in the file, past the PE800's 12 mm, and 0.3 mm on half-tenths
  is 0.2 mm. The review of 2026-10-31 found it. Fitting the file's stitches again was tried. It left out 70
  needle points of one test sheet, and points of tatami fills and satin columns that their tests keep, and
  it would split stitches at the longest by where the grid falls. A test now pins the bound.
- An automatic satin column digitized from a stroke (M13.1) has the underlay of its width, a pull
  compensation of 0.4 mm and ends at its rails' ends (`REQ-AUTO-018`). It had a satin column's defaults
  before, without underlay or pull compensation. It ended at the points nearest the shapes before and after
  it, and a straight run across it joined it to them.
- `SC-I0902` is said of a part of an area that can't be sewn as satin columns as well as of a line. Its title
  is `Satin column can't be made; filled`.
- Mutation testing on a pull request runs in 8 parts instead of 4. The lines M13.5 changes hold about 590
  mutants, and 2 of 4 parts ran past the jobs' limit of an hour and a half.
- A speck that shares as long an edge with 2 areas goes into the one drawn first. It went into the one sewn
  first, which was the same until the sewing order (`REQ-AUTO-008`).
- `stitch plan`, `stitch export` and `stitch bug-report` take `--auto` and `--sort-colours` from one
  shared set of switches, and their help reads alike.
- `SC-E0813` is now *VectorCraft too old for the filter*. Each StitchCraft filter declines with it in a
  VectorCraft older than it needs, Design Settings and Test Sheet before 0.16, and Stroke to Satin before
  0.15. Its message names the version to update to.
- The compatibility gate pins VectorCraft 0.18.0, adopted from 0.17.0. Every contract case and scenario
  passes against it unchanged, and the exports, the test sheets and Stroke to Satin cost what they cost in
  0.17.0. The plug-in ABI is still v1. From 0.18.0 a run pays nothing for compiling the functions it calls.
  In 0.17.0 a first run paid, and could stop with most of its budget left. From M13.2 on, the gate found
  0.17.0's command line stopping the PES exporter so on the test sheet TS-04, which 0.18.0 exports in 34
  million of its 10 billion instructions. VectorCraft's pictures of the plug-ins menu and the effects'
  dialogs are drawn by 0.18.0, which draws a text field's value near the top of its box. The RFC's status
  and the integration page name 0.18.0.
- The compatibility gate pins VectorCraft 0.17.0, adopted from 0.16.0. Every contract case and scenario
  passes against it unchanged, and an export of a fill of the whole hoop costs what it cost in 0.16.0.
  0.17.0 adds heavy filters, which M6.12's Convert Line to Satin needs: a filter that declares
  `"budget": "heavy"` gets 1 billion instructions and 300 seconds, once the user agrees to install it. It
  also keeps other applications' SVG attributes from import to export, so an Ink/Stitch file opened in
  VectorCraft keeps its `inkstitch:*` settings. The RFC's table, the integration page and the roadmap name
  the release that adopted each.
- The workspace denies `cognitive_complexity` above 30, `too_many_arguments` and `wildcard_imports`, as
  VectorCraft's does on its `main` after 0.18.0. Joined to VectorCraft's workspace, StitchCraft's crates
  take its lints but still read StitchCraft's `clippy.toml`, which now sets VectorCraft's threshold of 30
  (ADR-0011). The one function over it, the test of what VectorCraft rejects in a plug-in's manifest, is 4
  tests now.
- The names of the parameter reference pages, `ParamGroup::slug` and `ParamGroup::title`, moved from the
  docs generator to `stitchcraft-params`, where the plug-in's dialogs name the same pages. And
  `stitchcraft_core::text::plain` gives the plain text of Markdown help, for VectorCraft's dialogs.
- `read_back`, which reads a machine file just written with its plan's threads, moved from the command line
  to `stitchcraft-formats`, and a diagnostic's first line to `Diagnostic::headline` in `stitchcraft-core`.
  The exporters check and word what they write as `stitch export` does.
- The RFC for VectorCraft's plug-ins says what VectorCraft adopted, and the roadmap plans StitchCraft's use
  of it. The RFC proposed an ABI v2. VectorCraft took 5 of its proposals into ABI v1 in 0.14.0 to 0.16.0,
  and 2 more are on its `main`: exporters, rich parameters, data kept with the document, effects and stroke
  style in filters, a live effect's paints, heavy filters and foreign SVG attributes kept from import to
  export. `vc_abi_version` still returns 1. A table on the RFC's page gives each proposal's version and
  pull request. Overlay previews are in review upstream. The page proposes the rest, heavy live effects and
  the objects beside a live effect's object.
  - M6.9 to M6.12, new in the roadmap, use them before M13.7: StitchCraft's machine formats as VectorCraft
    exporters, dialogs labelled and grouped by the parameter registry, the design settings and machine
    kept with the document, and a tools filter that makes a line into a satin column. M9 proposes the rest, still last.
  - The technical design, ADR-0002, the VectorCraft integration page, *Image to embroidery*, the
    parameters page, the new-parameter playbook and `REQ-VC-008`'s rationale say the same.
- The compatibility gate pins VectorCraft 0.16.0, adopted from 0.13.1. From 0.14, VectorCraft gives a
  live effect its object's fills and strokes beside the path, read only, and its host's `effect::apply`
  takes them as a sixth argument. The contract tests didn't compile against it, and every track failed
  from 0.14.0 on. They pass the object's paints now. A new case checks that each family's effect sews an
  object with a fill and a stroke as it sews one without, with the effect on the object or on one of its
  paints.
  - The plug-ins don't read the paints yet. `SC-I0810` now says that the effect doesn't read the stroke of
    a satin column drawn as one path or of a zigzag stroke, where it said that VectorCraft doesn't give it.
  - M6.8, new in the roadmap, makes the live effects read their object's stroke before M13.7.
- The roadmap has 2 more milestones, from a review of how people use Ink/Stitch, which is a new plan page
  (*How people use Ink/Stitch*).
  - M13, image to embroidery, comes next, after M7.5 and before M7.6. A picture traced in VectorCraft is
    to sew well with `stitch export --auto`. StitchCraft chooses the stitches of each shape by its width,
    and the shapes overlap where they meet. Specks and the background are left out, and the sewing is
    ordered for few colour changes. The new design page *Image to embroidery* says how, and TS-13 and MC-8
    test it on the machine.
  - M14, lettering in embroidery fonts, moves from after 1.0 to after M8. Its last steps set the text in a
    picture again as lettering, and TS-14 and MC-9 test it.
  - `--sort-colours` gives any design the order of M13.3, and opening machine files in VectorCraft is
    planned after 1.0.
  - The technical design's non-goals for 1.0 keep photo stitch alone, and diagnostic codes 0900 to 0999
    are automatic digitizing's.
- A fill set to Ink/Stitch's legacy fill is sewn as a tatami fill without underlay, and `SC-W0314` says so
  (`REQ-FILL-005`, `DEV-FILL-014`). It was skipped as a stitch type not sewn yet (`SC-W0011`). Legacy fill
  is off the roadmap, since the method exists for Ink/Stitch's older files. Its own settings, `flip` and
  `reverse`, are not planned, and the VectorCraft plug-in's fill dialog no longer offers it.
- The compatibility gate pins VectorCraft 0.13.1, adopted from 0.7.0 by way of 0.12.0. Pull requests are
  checked against it, and it makes the docs' pictures of VectorCraft.
- A plan case names its design with `design`, which was `svg`, as the design can be a VectorCraft
  document.
- A replay reads a bug-report bundle of up to 192 MiB, which can hold a design of 64 MiB in hexadecimal
  (`REQ-CLI-005`). It read 64 MiB, as from any path, and refused a bundle that `stitch` itself had
  written.
- A VectorCraft group's or layer's StitchCraft effects sew each path inside it that VectorCraft paints,
  as it draws them (`REQ-VC-006`). They were named with `SC-W0807` and left out.
  - Thread and stroke come from the topmost paint over the object, which is a group's own unless the
    group's Contents row is moved up. A path without paint of its own was sewn in black.
  - A clip group's clipping object, a path or a compound path, takes the group's effects and its own
    paints alone.
  - A path that StitchCraft effects reach from more than one level sews as the nearest say, and
    `SC-W0807` names it: VectorCraft runs each on the stitches of the one before.
- An effect takes its thread from the topmost fill or stroke VectorCraft draws, an opaque one first, and
  a stroke or satin effect follows that stroke. It took the first, and a stroke of paint none, which
  VectorCraft writes for an object without one, gave a satin column drawn as one path its width.
- cargo-deny accepts RUSTSEC-2026-0370 to 0372, dated 2026-10-16, which say zvariant, zbus_names
  and zvariant_derive are unmaintained since zbus 6 took them in. Only the window probe uses them, through
  zbus 5 in the xa11y it pins, and they made every pull request's gates fail. `deny.toml` gives each its
  reason.
- PES files flag every jump after their first record as a trim, as pystitch, Ink/Stitch's writer, flags
  them (`REQ-FMT-010`). A machine treats them as it treats Ink/Stitch's. StitchCraft flagged only the
  jumps after a trim in the plan. Whether a trim-flagged jump is cut is the machine's choice, and the
  reference PE800 cuts none (MC-1). A jump that goes nowhere is no longer written, since a record of it
  would be trim-flagged.
  - The round-trip checks compare a file with what its format tells the machine
    (`stitchcraft_testkit::equivalence::format_events`, `as_pes`), and a cut with nothing sewn since the
    last one counts as none (`REQ-FMT-002`, `REQ-FMT-003`).
  - TS-02, TS-02B and TS-09 had plain jumps inside a colour, and their files change with this. No other
    test sheet had any.
- Mutation testing runs each test binary with at most 4 GiB of address space. A mutant that keeps a loop
  from ending can make it take more memory than the CI runner has, which ended one part of M5.4's
  mutants without a result. At the cap the test aborts, which counts as noticed.
- The roadmap's M9, VectorCraft ABI v2 proposed upstream, comes last: after 1.0 and the work after it.
  1.0 has the ABI v1 plug-in from M6, and nothing before M9 waits on ArtCraft's answer to the RFC.
- The running stitch page's pictures show their differences plainly. Each stitch length gets the page's
  full width, the tolerance is shown on a half disc whose curve comes out round, angular or as a trapezoid,
  and random stitch length on 14 rows close together, whose needle points line up in columns or scatter.
  With `layout = "rows"` in `docs/shots.toml`, a shot's panels go one under another, each as wide as the
  page.
- A fill's subpaths and a satin column's are flattened within one tolerance, a tenth of a CSS pixel:
  `normalize::stroke::SHAPE_TOLERANCE`, which replaces `normalize::satin::TOLERANCE`.
- Mutation testing on a pull request runs in 4 parts, dealt round-robin as the weekly run deals them, and
  a fifth job adds them up. In one part, the 1,142 mutants in the lines M4.9 changes would have run past
  the job's limit of an hour and a half.
- The reference machine is a Brother PE800, as its owner says, not a Brother with an 8 × 8 in hoop
  ([ADR 0013](docs/src/design/adr/0013-brother-pe800-reference-machine.md)). Its profiles replace
  `brother-200x200`, one for each of its hoops: `brother-pe800-5x7` (130 × 180 mm, the reference and the
  default), `brother-pe800-4x4` (100 × 100 mm) and `brother-pe800-small` (20 × 60 mm). No profile has a
  comfort zone, so `SC-W0702` waits for a sew-out report that finds one.
  - **Test sheets** fit the reference hoop. TS-02 and TS-02B are 120 mm wide, their longest jump 30 mm.
    The TS-10 sheets fill each hoop's field: 100 × 100 mm (TS-10A), 130 × 180 mm (TS-10B) and 20 × 60 mm
    (TS-10C). Each sheet names the profile of the hoop it is sewn in.
  - **`stitch testsheet`** checks a sheet against its own hoop's profile unless `--profile` names another,
    and refuses a sheet larger than that hoop with `SC-E0701`. Before, its plan check would have called
    that a bug in StitchCraft (`SC-E0009`).
  - The hoop messages name the machine once: "The design is 210.0 × 0.0 mm, but the Brother PE800 with its
    5 × 7 in hoop sews at most 130 × 180 mm."
- M3.7: in the parameters' JSON Schema, `x-stitchcraft.visible_when` lists the values a parameter is shown
  for (`any_of`) in place of one (`equals`), and so does `stitchcraft_params::Condition`. The lock shapes
  list (`LOCKS`) moved from `common` to `locks`, next to the shapes it names.
- The Ink/Stitch contract is checked against Ink/Stitch's source. `conformance/inkstitch/check_params.py`
  compares every row of `inkstitch-params.toml` with the parameter declarations in an Ink/Stitch
  checkout, along with the method and lock identifiers. Ink/Stitch is parsed as text; nothing from it
  is imported or copied. At `d59c9ab`, all 145 parameters agree in name, type, unit and default. The one
  gap was four conditions: the lock scales apply only to some lock shapes (`*_scale_mm` to
  back-and-forth and custom locks, `*_scale_percent` to the drawn shapes and custom, neither to the half
  stitch), and the data now says so.
- Reading Ink/Stitch's source is allowed; copying it is not (ADR-0012, replacing decision 2 of ADR-0001).
  Behaviour still goes into the design docs in our own words and code is written from them, so the
  details its documentation leaves out (parameter edge cases, how lists repeat, the font files) can be
  checked against what Ink/Stitch does instead of guessed. This is VectorCraft's own line: its `AGENTS.md`
  forbids copying GPL code, not reading it. `cargo xtask cleanroom` still fails on GPL licence text and
  pasted Python source, and no longer on Ink/Stitch file paths, so a design doc can link what it read.
- Mutation testing on pull requests runs only the mutants in the lines a pull request changes, which
  takes minutes, and fails for any that no test notices unless it is a listed equivalent
  (`[[equivalent]]` in `conformance/mutation.toml`). The full run, with the per-crate comparison, is
  weekly and on demand; with the SVG reader it had grown to about 2,350 mutants, a quarter of an hour
  per part on every pull request that touched the baseline.
- M0.9: StitchCraft can move into VectorCraft's repository (ADR-0011). `cargo xtask compat join DIR`
  makes this folder, copied into a VectorCraft checkout, part of VectorCraft's workspace (or, with
  `--nested`, a workspace of its own that VectorCraft's crates can depend on). It edits VectorCraft's
  `Cargo.toml` in place and refuses when the two cannot merge. The tooling package is now
  `stitchcraft-xtask` (still `cargo xtask`); crates set `publish = false` themselves; every `cargo xtask`
  step works on StitchCraft's packages only, so it means the same inside VectorCraft's workspace. The
  daily `move` job in `compat.yml` rehearses both forms against VectorCraft's latest release and `main`.
- M0.10: the clean room is tighter. The two pages that reviewed Ink/Stitch are gone: one described
  Ink/Stitch's source code, which the clean room forbids even second-hand, and their lessons already live
  in StitchCraft's own requirements and decisions, which now give their own reasons. Ink/Stitch is named
  only where file compatibility needs it (its SVG attribute names, the compatibility contract, the
  deviations ledger) and in the notices saying StitchCraft is independent. `cargo xtask cleanroom` now
  scans every text file, documents included.

### Fixed
- StitchCraft Patch Border takes a line drawn in VectorCraft without a fill as a line. It went round the area between the line's ends too (`REQ-VC-046`).
- A photo that a phone took upright sews upright (`REQ-CLI-077`). A phone stores it on its side with a note that says how to turn it, and `stitch` didn't
  read that note for a photo or a cut-out.
- The compatibility gate builds its contract tests with the crates VectorCraft patches, as VectorCraft does
  ([compatibility gate](docs/src/design/compatibility-gate.md)). VectorCraft's `main` from 2026-12-26 on does not
  build without them, so the daily run failed there. The tests also fit the form in which VectorCraft's `main`
  asks which effects a filter may give, and the code passes the lints of Rust 1.101. The plug-ins did not change.
- The simple app and the window probe take zbus 5.19.3, in which a service no longer stops answering when an
  object is added while it answers a call (RUSTSEC-2026-0752, dated 2026-12-31). The gate looks at the
  probe's crates, so the advisory made every pull request fail. cargo-deny no longer accepts
  RUSTSEC-2026-0724, which zbus 5.19.1 fixed.
- M6.22: serde_json 1.0.157, for RUSTSEC-2026-0649 and RUSTSEC-2026-0650
  ([VectorCraft integration](docs/src/design/vectorcraft-integration.md#reading-vectorcraft-files-stitchcraft-vectorcraft)). A crafted
  `.vectorcraft` document that nests the JSON reader's raw-value key overflowed the stack of a small thread
  and aborted the program: a 4 KB document a thread of 256 KiB. It is refused with `SC-E0806`
  (`diag_sc_e0806_a_document_nesting_raw_values_is_refused_not_a_crash`). `stitch plan`'s 8 MiB stack
  never overflowed, since a document holds at most 64 MiB of JSON. No code here made a raw value from a map
  or a value, which RUSTSEC-2026-0649 is about. 1.0.157 parses each raw value it makes once more. So the
  filters keep what they make as values until the output is written, and a record's settings are read
  without its dialog's help. In VectorCraft's host the Test Sheet filter draws TS-13F in 35.7 of its 50.1
  million instructions, where it took 44.8 million. The filters' output is unchanged, byte for byte. The
  manifests require 1.0.157 or later, and `cargo xtask compat join` raises a requirement VectorCraft holds
  lower: inside VectorCraft's workspace, whose lockfile had 1.0.154, the crafted document still aborted.
- M15.17: a font's capital height is measured when its stated one is wrong
  ([fonts](docs/src/design/fonts.md#glyphs-digitized)). A font that stated its capitals 312 units tall where
  its H stood 694 sewed text asked 8 mm tall 23.6 mm tall. Lettering now measures the tops of the font's H,
  I, E and X (`REQ-FONT-056`), and sets text by the stated height only when it lies between 5 % under the
  lowest top and 5 % over the highest. Otherwise, and for a font that states none, it sets text by the
  median top and says so with `SC-W1132` (`REQ-FONT-057`). `SC-E1126` now refuses only a font with
  neither. `stitch font sample` sets its rows and kerns its pairs by the same height. Of the 97 font files
  of both pins, a hand-lettered font whose table is wrong now sews 25.6 % taller, as tall as asked, and the
  other 96 sew as before. The golden files
  stay as they were.
- M13.75: automatic digitizing no longer refuses a design over a thin tail with `SC-E0009`
  (`REQ-AUTO-207`). Where a part's outline passed within a cell of the region's grid of itself, a tail whose
  sides come back along each other as the cut of an uneven part leaves one, the points added along its edges
  for its centre line crossed it, and its triangulation broke. Such a part is now opened by a disc 10^-9 mm
  wide and cut into triangles again, without the stretches narrower than that
  ([centre lines](docs/src/design/algorithms/centre-lines.md#narrower-than-the-grid)). On 147 plans nothing
  changes as drawn. With specks kept, as glyphs are digitized, 68 plans that raised it 964 times and were
  refused now sew. The golden files are the same.
- compat: a picture traced by the VectorCraft that follows 0.24.1 sews with its background left out again
  (`REQ-VC-037`). Its Image Trace now draws a clip group named `Seam Fills` under an Abutting trace's
  shapes: strokes along the edges the shapes share, which hide the light hairline a screen shows there.
  The reader leaves the group out with everything in it, and `SC-I0823` names it. Sewn, the strokes were
  running stitches in the lower colour along every edge, and the lowest of them hid the background from
  the rule that leaves it out (`SC-W0906`), so the compatibility gate's `main` track failed its trace
  scenario. A document traced by 0.24.1 or earlier has no such group and reads as before.
  - VectorCraft's `main` no longer defines `workspace.package.repository`, so StitchCraft's crates no
    longer inherit it, and the `move` rehearsal joins its workspace again (ADR-0011). The contract tests
    build with the `notice` that `main`'s filter output has.
- A run that started with a group of one needle point, of an element whose `ties` sets a tie-in, sewed
  straight on into the next group. It then started without its tie-in, since a lock lies along a first
  stitch, which one point lacks. The check refused the plan as a bug (`SC-E0009`). Such a run now ends at
  its point, and the next group starts a run of its own with its tie-in. The nightly random paths found it
  in a linear gradient fill and a tartan fill of a path that crosses itself. The golden files stay the same.
- M13.56: a run of stitches that ended on one stitch, sewn straight on from the stitches before it,
  could end without its tie-off. The tie-off is now made from the whole run's stitches. The new check of
  the plan's locks found it in a random test design. None of the repository's designs sews such a run.
- Docs review A: the help and the reference state the numbers that planning measures how thick a design sews
  with. A fill is what rows 0.25 mm apart lay, not 0.4 mm (`auto_thick_warn_fills`, `SC-W0913`). `SC-W0913`
  warns from 4 fills, not 3, and names the cap as 3.25 fills, not 4. `stitch preview --style thickness`
  draws orange from 4 fills, not 3. Tests now hold these texts to the registries' defaults and to
  `stitchcraft_plan::thickness`. Designs sew as before, and the golden files stay.
- Automatic digitizing: the cap at the end of planning no longer runs out of work on a large design, and
  keeps what it took when it does (`REQ-AUTO-101`). Its last resort judged every column point near a spot
  above the warning's limit for each point it took, a work that grew with the square of the design. The
  traced dog in 9 colours in the `logo` style needed 598 million units against the budget of 500 million, and
  the cap took nothing: `SC-I1119` said so, and `SC-W0913` warned of 7.1 fills. Only the points whose
  stitches lay thread at the thickest spot can lower it, and only those are judged now: the dog takes 22.5
  million units and sews 4.6 fills thick. A cap that still runs out of work keeps the points it took, and
  `SC-I1119` says it took them before it ran out.
- Automatic digitizing: a satin column along a hole kept open sews past a shape beside it. Such a column has a
  pull compensation for each rail, none on the hole's side (`REQ-AUTO-084`). Where its other rail runs along a
  shape sewn after it, digitizing wrote the overlap in front of both values, as in "1 0.4 0", and planning
  refused the design with `SC-E0101` (`REQ-AUTO-029`). The rail along the shape now takes the overlap and
  the other keeps the length it had. Seen on traced pictures planned in the `logo` style, which sews more of
  their parts as columns. Designs that planned before sew as they did.
- M13.23: pictures that planned nothing. `stitch plan` of 2 photos in 6 colours at 100 mm stopped with
  `SC-E0004`, and of a third with `SC-E0009`. It didn't write a file for any of them.
  - The work budget ran out on each photo's background, one area of some 7,000 anchors. Automatic
    digitizing shrinks an area by half a satin column's width to find its narrow parts. The raw outline of
    the area shrunk is 85,000 short edges that lie many times over each other. Cutting it sought each
    edge's corners and crossings through everything in the edge's span along x, which took 950 million
    units against the budget of 500 million. They are now sought in a grid of buckets over the rings'
    bounds (`REQ-FILL-006`). The points found are the same, so no design that planned before changes. The
    budget is unchanged, and the work charged for a region is not what it was.
  - In the third photo, a narrow piece of an area was cut square along a chord that started 2.5e-10 mm
    before a corner of the piece and crossed the edge after that corner. The piece had no triangulation.
    A chord that crosses one of the piece's own edges anywhere is now left out (`REQ-AUTO-019`), and the
    piece keeps the arc it had there.
  - The goose now sews 35,637 stitches, the castle 27,142 and the cat 23,627.
  - The record of `cargo xtask perf` for 300 insets of a region of 1,000 points is raised from 5.46 to
    6.69 billion instructions, as CI counts them. The buckets cost such small rings up to 22 % more.
- M13.14: the encoder's export differs by machine, and the models' workflow no longer fails by chance.
  MobileSAM's encoder is exported with its pinned size on every runner and with one of 2 SHA-256 sums:
  the run on `main` at `ecdaaeb9` gave the other one and failed, where the pull request's last run had
  passed. For the encoder's other sum the build now warns, with the runner's image and processor, and the
  models' job compares that encoder's outputs with the saved ones. Only pinned files are released. When
  the publishing run's encoder has the other sum, the owner names a finished run in the new input
  `encoder_run`. The workflow takes that run's encoder once it matches the pin.
- Automatic digitizing: a column that is narrow on average sews as a satin column when it is wider than the
  narrowest satin stroke somewhere along its line, or reaches farther than that from its line. Both are
  measured inside the column's own outline (`REQ-AUTO-016`). The owner's traced dog left 38 to 81 patches of
  fabric bare, 2 to 3.6 % of the dog, the largest 2.4 to 7.4 mm². Strands of fur that widened at an end ran
  as lines beside other lines, and so did small blobs. So did a column whose line ran along one side of a
  bump 1.4 mm across, though the bump's triangles were the column's. Measured inside the part, the circle
  where 2 strokes meet depends on where the junction's triangle has its corners, and a T in strokes 0.9 mm
  wide sewed its bar as a satin column one way round and as a triple run mirrored. On TS-13B, the outer legs
  of the M 4 mm tall sew as satin columns, and the traced pear's stem sews its olive side as one too.
- Automatic digitizing: an open column's rail cuts straight across the base of each of the outline's slivers
  narrower than a thread there (`REQ-AUTO-016`). The satin's pairs followed the rail up a sliver, the next
  step grew past it, and one stitch spanned 2.3 mm of rail, so the traced dog's paw left a wedge of 1.8 mm²
  bare. The traced pear sews 4,810 stitches, 9 more with its stem's satin column, and its longest stretch
  astray is 0.95 mm, from 0.70 mm.
- Automatic digitizing: a narrow part cut from a broad one ends along its cut, its column no longer fanning
  into a corner of the cut (`REQ-AUTO-016`, `REQ-AUTO-019`). The traced pear in the docs left a wedge of
  fabric 4.6 mm² bare at its left edge, where its olive band's narrow end met the pale green. The column's
  line ran on along the cut into one of its corners, and the column sewed its stitches into a fan there,
  with a few stitches running single along the wedge's edge. The triangles beside a cut are now the
  column's end, which no line enters, and a column ends along the whole cut, however the cut lies to its
  line. A tooth of a traced outline, a step as narrow as the narrowest satin stroke, is a bump of the column
  beside it instead of a column of its own. The narrow ends of the pear's olive and dark olive bands at its
  top right, filled until now with `SC-I0902`, sew as satin columns.
  - Each of those bands then has a column at both ends, and its thread jumps to the stem between them and
    back: the pear leaves 4 jump threads on the PE800 instead of 3. Where the dark olive band's top end
    meets its fill, its rail runs round 2 steps of the trace, and one stitch leans 46.9° (`SC-W0208`).
  - New measures in `stitchcraft_testkit::fabric` take any design and its plan, a traced photo too. They
    find the fabric the top stitches leave bare where the picture has a colour, and the thread that shows
    where it should not. `REQ-AUTO-025` and `REQ-AUTO-026` hold the test pictures and the pear to them. The
    pear's long straight lines from its stem are jump threads, which the PE800 doesn't cut, and no thread
    travels on top of another colour.
- CI: the jobs that fetch VectorCraft's pinned release or wasmtime take its archive from the Actions cache,
  so that an outage of GitHub's downloads doesn't fail them. On 8 November GitHub answered release
  downloads with 504s and reset connections for an hour, and the 3 jobs that run VectorCraft's pinned
  release failed on every pull request. `gates` failed later that day on a 504 from wasmtime's release. A
  pull request takes the copy a run on `main` kept, under the pinned version and SHA-256, and checks it like
  a download. curl also tries a download again after any error, every 10 seconds for a minute. Before, it
  tried a 504 again 3 times within 7 seconds, and a reset connection not at all.
- An auto-run route's run under the others keeps its stroke's `underlays_first` (`REQ-ROUTE-011`), as a run
  under a satin column keeps its column's. It took only the stroke's running stitch length and tolerance,
  or its manual stitch. An element on top that set it could then sit alone between 2 runs that didn't, and
  `SC-I0506` named it. The runs also parted the run of underlays first of the elements around the route. Of
  a cross routed between 2 crossing columns, all in one thread and setting it, the second column's underlay
  sewed after the route's runs under the others. It now sews right after the first column's underlay. Where
  the route runs under the others along 2 strokes that differ in the setting, it makes 2 elements, each with
  its own stroke's setting. A route of strokes without the setting is as it was, TS-17C's network among them.
- Of a satin column of 2 rings, the second starts at its node nearest the first ring's start that no drawn
  rung lies before (`REQ-SAT-019`, `DEV-SAT-009`). Emilio 20 tricolore's E starts both rings of its bowl at a
  step, and the outer ring's nearest node lay past the rung across the step. Started there, each part of
  the ring between rungs paired with the inner ring's next, the stitches leaned up to 89°, and the next
  element began behind a jump that Ink/Stitch doesn't make.
- A rung that rounding leaves a hair short of a rail meets it (`REQ-SAT-005`, `DEV-SAT-013`). The meeting
  test looked first at the boxes round the 2 subpaths, exactly, and missed a rung whose end lay beside the
  box round the rail it ends on, by 1.5e-14 CSS pixels in AGS Garamond's V. With 3 subpaths the rung and
  the other rail were then taken for the rails, and the V sewed nothing (`SC-E0216`). Apex simple's x and
  U, in both its sizes, sew now too, where neither program sewed them before.
- A stitch at the very edge of what counts as long enough could fall past that edge as finalize moved the
  plan to the hoop's centre, which rounds each point. The check then refused the plan as a bug (`SC-E0009`),
  and nothing was written. The degenerate corpus's random paths found it in a satin column whose rails
  start 1e-9 mm apart. Its last stitch across is 1e-9 mm long. Once finalize left that stitch's last point
  out, the tie-off's first stitch was 1e-9 mm short of a lock stitch's 0.2 mm. Finalize now keeps a stitch only if it is still long
  enough once the plan is moved, at least 1e-10 mm past the edge.
- TS-13B's letter A, 6 mm tall, sews both legs as satin columns (`REQ-AUTO-015`, `REQ-AUTO-016`). Its legs
  are 1.08 mm wide, over the narrowest satin stroke, 1 mm. The line along one leg runs on into the corner at
  its foot, where the part is 0 mm wide, and averaged with that piece its width came out under 1 mm:
  that leg sewed as a line beside the other leg's column, and mirrored the other way round. The piece into a
  tip's corner is now left out of a line's width.
- A T 4.8 mm tall in lines 0.8 mm wide sews both arms of its bar (`REQ-AUTO-014`). Its arm was measured
  only to where its line ends, 1.01 mm from the junction, short of the cap of its square end. The
  junction's triangle leans, and its longest edge is 1.06 mm, so the arm counted as a bump of the outline
  and was left out, and the T sewed as a Γ. A branch now reaches on through its end's cap, to the cap's
  farthest corner, and this arm reaches 1.55 mm. Ts 3 and 5 mm tall in lines 0.5 and 0.8 mm wide lost an
  arm the same way. The new check of each part's outline found all three. The TS-13 sheets sew as before.
- The "suggest an edit" link of each page of the docs site opens the page's file on GitHub. mdBook puts the
  page's path from `docs/` for `{path}` in `edit-url-template`, `src/` included, and the template added
  another `src/`, so each of the 96 links named `docs/src/src/<page>.md`, which isn't a file.
- The docs site's 404 page works where it is published. Its links start from `site-url`, which was `/`, the
  root of the Pages domain, and is now set to the book's folder when the book is published. It answers for
  every address of the site without a page, not only those under `dev/`, and has no heading, whose link
  to itself would have led to the first page.
- The docs site's links to a section's first page work (14 of them, such as the user guide's links to its
  stitch types, how-tos and reference). mdBook publishes a folder's `README.md` as its `index.html` but left
  each link pointing at `README.html`. The pages link to the folder now, and `cargo xtask docs --check`
  fails a page of the book that links to a `README.md`, checking a folder's anchors against its
  `README.md`.
- A narrow part's centre line sews a short arm (`REQ-AUTO-014`). A branch from a junction to a round or a
  square end counted as a bump of the outline when it was no longer than twice the junction's longest edge,
  as each arm of the bar of a T 4 mm tall is. One arm was left out, and the T sewed as a Γ, TS-13B's among
  them. Such a branch is now a bump only when no longer than that edge, and a branch to a tip, the corner
  of a sharp turn, keeps the old limit. Found by comparing the centre lines with Ink/Stitch's Fill to Stroke
  on TS-13B's letters and lines, which agree elsewhere to within 0.2 mm on average.
- The copies of an object's path the VectorCraft reader makes, one for each of its fills and strokes, come
  to at most 32 bytes for each byte of JSON read, and a file whose copies come to more is refused with
  `SC-E0806`. The budget counted each copy as work, so 4 MB drawing 2,500 fills on a path of 200,000
  anchors could take 28 GB.
- A satin column's rung that misses a rail cuts it where the rail comes nearest the rung once push
  compensation has lengthened or shortened it, as Ink/Stitch cuts it (`REQ-SAT-008`). On rails lengthened
  2 mm at their start, a rung that ends 1 mm above the first rail's new part cut it at the rail's old start,
  0.5 mm past where Ink/Stitch at d59c9ab, run as a black box, cuts it.
- Stroke to Satin's column sews as the line did when the line's satin effect lengthens its start (`REQ-VC-014`).
  The rung it adds to tell the rails from the rungs pairs the rails' last points there, and a line
  lengthened at both ends is refused with `SC-E0814`. A rung across a lengthened start cut what push
  compensation adds off as a section of its own: the column of an L 3 mm wide, -1 mm at its start, paired
  its stitches otherwise. A column digitized automatically that reaches under another at one end takes
  the rung at its other end too.
- `stitch plan` refuses another output named as the bug-report bundle it leaves next to its output on a
  bug (`REQ-CLI-007`). With `--report x.bug-report.json` and `-o x.pes`, the bundle replaced the report.
- `stitch inspect` names a thread index outside the palette as itself, "not one of Brother PEC's
  colours" (`REQ-THREAD-002`). It said the thread was shown as the entry nearest the grey it is drawn in,
  which the file doesn't hold.
- `SC-W0405` counts a closed zigzag's stitches as they are sewn, after its last needle point moves onto its
  first. Round a 10 mm square 0.3 mm wide it said 6 stitches were short, at 0.27 mm, where 7 are, at
  0.16 mm, and of a teardrop whose only short stitch is the closing one it said nothing.
- Moved into VectorCraft's repository (ADR-0011), StitchCraft's `docs/src/plan/` would have been left out
  of git: VectorCraft's `.gitignore` leaves out every folder named `plan`. StitchCraft's `.gitignore` keeps
  it in, and the compatibility gate's move job fails on any file of ours VectorCraft's git would leave out.
- Docs and ledger: the zigzag page said VectorCraft's live effect can't show a zigzag as wide as its
  stroke, which it does from VectorCraft 0.14. `DEV-PRM-003` now says that Ink/Stitch reads a manual
  stitch's longest stitch below 0 as not set, as StitchCraft does. Only a satin column's deviates.
  `DEV-FIN-001` gives Ink/Stitch's fallback for the shortest stitch, the document's `min_stitch_len_mm`.
  The longest stitch's help no longer says an empty one sews every stitch whole, since finishing splits a
  stitch longer than the machine sews, and the locks page says which needle point Ink/Stitch's half
  stitch aims at.
- A file an older Ink/Stitch saved is read as Ink/Stitch updates it (`REQ-SVG-007`). Before its file
  version 4, a fill's stitches were 3 mm long unless it set another length; Ink/Stitch writes that into such
  a file's shapes when it opens it, and StitchCraft sewed them 4 mm long. A shape with a fill and no longest
  stitch of its own now sews 3 mm stitches in a file of version 1 to 3, and a polyline whose style sets a
  stroke is a manual stitch in a file of version 1, as Ink/Stitch updates them, with `SC-I0818`. A file
  with Ink/Stitch's settings and no version, which Ink/Stitch asks its user about, or from a newer
  Ink/Stitch, is read as it is, with `SC-W0802`.
- Ink/Stitch's command names from before its file version 3, such as `fill_start`, are its commands: they
  were taken for clones, with a hint that got the command's symbol sewn.
- Settings written as `embroider_` attributes, as Ink/Stitch's early versions wrote them, are Ink/Stitch
  settings: the note on settings not read yet names them, and `--auto` leaves such a shape as it is set.
- Ink/Stitch's design setting `rotate_on_export`, which turns the design as it is written, was ignored
  without a word. `SC-W0802` names it until it is applied (M8), and any other Ink/Stitch element in the
  metadata that StitchCraft doesn't know.
- The deviations ledger records what Ink/Stitch, run as a black box, sews otherwise. It sews gradients
  other than a fill's linear one, and patterns, in black (`DEV-SVG-013`), and the old commands as clones
  where it doesn't update the file (`DEV-SVG-014`). A tatami fill's rows on a page whose viewBox doesn't
  start at 0 lie elsewhere there (`DEV-SVG-015`). `context-fill` and `context-stroke` join `DEV-SVG-003`.
- `conformance/inkstitch/check_params.py` reported the reads of Ink/Stitch's updater and extensions as
  fallbacks that sew, 22 false differences in a full checkout. It now also checks the file version and the
  renamed commands.
- A fill's longest stitch, or its underlay's, shorter than twice the shortest stitch is raised to it with
  `SC-W0402`, as a running stitch's length is. At 0.2 mm on the reference machine, a fill sewed 0.4 mm
  stitches the plan merged, and said nothing. The review of 2026-10-31 found it.
- A legacy fill leaves out pull compensation, random stitch lengths and gap-filling rows, as Ink/Stitch's
  legacy fill does (`REQ-FILL-005`). StitchCraft applied them.
- Routing a fill's rows finds each odd node's ways to the others only as it pairs, past 16 of them, instead
  of a table of every pair: a fill with 1,600 holes peaks at 22 MB instead of 51 MB, and sews the same.
- `SC-W0307` no longer promises a jump between a fill's parts: a bow tie's halves are sewn straight on.
- The embroidery basics page and the glossary had pull and push the wrong way round. Thread pulls the fabric
  along the stitch direction, and pushes it out across it.
- A satin column of 2 rails leaves out a rung added across their nodes that meets the rails at more than 2
  points, as Ink/Stitch leaves it out (`REQ-SAT-005`). On rails `0,0 10,0 15,0 20,0` and `0,4 2,4 6,1 20,4`,
  the rung across the 2nd nodes also crosses the second rail at (7.4, 1.3), and StitchCraft cut the column
  there. Ink/Stitch at d59c9ab, run on the column with and without a drawn rung across the 3rd nodes alone,
  sews both alike. The review of 2026-10-31 found it.
- Telling a satin column's rails from its rungs costs a unit for each pair of subpaths compared. Pairs
  whose boxes didn't meet weren't charged: 2,000 subpaths took 4 s under a budget of a million units.
- `swap_satin_rails`'s help says the S-stitch starts on the second rail, and `REQ-SAT-002` says what 2 moves
  give. They bring the pairs of a smooth curve within 5 % of the spacing, and leave a pair further off round
  a sharp corner.
- Automatic digitizing sews each element once, and moves none across an element kept in its place
  (`REQ-AUTO-012`). Where finding an element's neighbours needed more work than the budget, an element after
  it that one before it freed sewed before it, and could sew twice. The review of 2026-10-31 found it.
- A trim or a stop after an automatic area that the areas sewn after it cover whole is left out with
  `SC-W0505`, as after any element that sews nothing. It was lost without a word. `SC-I0901` counts only the
  shapes that sew, where it counted such an area too.
- The readers leave out more paints a viewer doesn't show (`DEV-SVG-003`). They sewed an SVG gradient
  whose stops are all fully transparent or of `stop-opacity` 0, `currentColor` where `color` is
  transparent, and a VectorCraft gradient whose stops are all of opacity 0, in black or in the first stop's
  colour. Where a gradient fades in, its thread is the first colour it shows. The review of 2026-10-31 found
  these.
- An SVG element whose transform flattens it to a line or a point, such as `scale(0 1)`, is left out with
  everything in it, with `SC-W0804`, as a viewer doesn't show it (`DEV-SVG-012`). Its fill and stroke were
  sewn along the line.
- An SVG root with `preserveAspectRatio="none"` and a size too large to scale to is refused with
  `SC-E0801`, as with the other alignments. It was read, and every shape left out as more than 10 m away.
- Reading a compressed VectorCraft file whose JSON starts with a NUL byte refuses it with `SC-E0806`. A debug
  build, the fuzzer's and the tests', panicked there.
- Reading charges what it reads again and what it copies. An SVG `style` attribute costs a unit per 8 bytes
  each time it is read, and a gradient's stops are read for each shape it paints: 64 KiB of style on a stop
  that 5,000 shapes share took 2.8 s within a budget of a million units. A VectorCraft object's name and a
  group's StitchCraft settings go into each element they apply to. Each copy costs a unit per 64 bytes, and
  the copies come to at most 64 MiB (`SC-E0806`). A 1 MiB name on an object of 200 fills held 200 MiB.
- The Test Sheet filter declines with `SC-E0817` on an artboard so far from the origin that the sheet would
  reach more than 10 m from it. It answered with `SC-E0009`, a bug report.
- `stitch plan --format dst` and VectorCraft's DST exporter hold a design to DST's colour changes
  (`REQ-PLAN-006`). Planned for the format the machine reads, a PE800 design with 256 colour changes
  written as DST was refused with `SC-E0601`, which named PES v1 and its 255. Each plan is made for the
  format it is written in now (`MachineProfile::writing`).
- A machine file StitchCraft wrote is read back whole (`REQ-CLI-008`). A plan as large as the stitch budget
  has more records than needle points, and reading it back stopped at 2,000,000 records with `SC-E0009`, as
  a bug. A file of anyone's is still read up to 2,000,000 records.
- `stitch plan picture.png` fits the picture into the machine's hoop 0.5 mm in from each side
  (`REQ-CLI-012`). Fitted to the hoop itself, a picture whose shapes reach its sides was refused with
  `SC-E0701`. A shape along the edge sews as a satin column, whose stitches reach 0.4 mm past it, their pull
  compensation, so a picture 130 mm wide sewed 130.8 mm wide. Bars down the sides of a picture VectorCraft
  0.18.0 traced now sew 129.8 mm wide in the 130 mm hoop.
- `--auto` leaves out the background of a picture whose shapes touch its edge (`REQ-AUTO-009`). The
  Abutting method cuts a notch in the background where a shape touches the edge, and only holes were set
  aside, so the background was sewn whole around the shapes. A notch is set aside now when the shapes drawn
  on the background fill it and it runs along the background at least as far as along the picture's sides.
  The corners beside a disc or a rounded square that reaches the sides are no notches, and such a shape
  still sews as the picture.
- `--auto` sews a design of one shape with a fill and a stroke (`REQ-AUTO-009`). The readers make the fill and the
  stroke 2 elements on one path, and the stroke counted as a shape drawn on the fill, which was then left
  out as the picture's background. VectorCraft's default graphic style is a fill and a 1 pt stroke. Only
  shapes on other paths count now.
- Previews cut the thread where the machine does. A stop cuts, as a thread change does, since PES and DST
  write it as one. A trim cuts only on a machine that obeys the format's trim command, and a machine that
  cuts long jumps by itself cuts those. The 3 PE800 profiles' trim support is now none, from machine
  checkpoint MC-1's sew-out: the machine cut the thread between colours, and at no jump between places sewn
  in one colour, trim-flagged or not. Their previews of a PES file, which flags every jump as a trim
  (`REQ-FMT-010`), drew a cut at every jump. They draw the jump threads the operator cuts by hand now.
  `stitch preview` takes `--profile`, the reference machine by default, and `stitch plan --preview` draws for
  the profile it planned for. `stitch plan`, `stitch testsheet` and `stitch inspect --profile` say when the
  machine makes none of a file's trims, and so does the test-sheets page.
- TS-13A's and TS-13B's checks count the jumps their files hold. A jump that goes nowhere, which plan
  assembly adds where a part starts at the needle, has no record in a file. TS-13A's half as drawn jumps 15
  times, not 25, and its digitized half 16, once more where the check said 9 fewer. TS-13B's halves jump 16
  and 41 times, not 19 and 42. TS-13A's check says the bar, sewn first, reaches under the square, where it
  said the square reaches under the bar. The test-sheets page gives each sheet's size and counts as
  `stitch testsheet` prints them, from the file read back.
- CI: the desktop VectorCraft's window runs in is set up within time limits. Its `apt-get` ran for 49
  minutes on a pull request until the run was cancelled, and stalled again on the re-run. Each `apt-get`
  has a limit now, and a stalled install is tried 3 times. The jobs that open the window stop after 30
  minutes.
- The install page named VectorCraft's preferences pane for the plug-ins folder as it was up to 0.14,
  Performance & Storage. From 0.15 it is Plug-ins & Scratch Disks, as VectorCraft's
  `crates/engine/src/cmd/prefscmds.rs` names it at each tag.
- Where a satin column's parts meet nearer than the shortest stitch, they leave finishing no needle point
  to leave out (`REQ-SAT-004`). A zigzag underlay came back 0.2 mm in from the rail where an S-stitch
  starts, and where the top stitches start after an odd centre walk or when the column ends near the next
  element. The end's cut could fall where the zigzag underlay's 2 ways cross, and the way along the line
  could end beside where the centre walk is cut. Finishing left a point out there with `SC-I0504`, often
  the end of a top stitch. Now an underlay's last point, or the column's start, moves to the next part's
  first, and the way's points that near it are left out. Beside a top stitch's end the next part's points
  give way instead, as where a column 0.5 mm wide cuts its centre walk. The top stitches keep their ends.
  At the default pull compensation an S-stitch over a zigzag underlay got the note every time, and every
  method often did with an odd centre walk or an end near the next element.
- A satin column's end cuts each part at its own needle point when that lies within the shortest stitch of
  the cut (`REQ-SAT-014`). A part was cut where it crossed the cut, and finishing left out a needle point
  that near another, with `SC-I0504`, a note about a point the design never drew. A zigzag satin, whose
  cuts lie on its own points, got the note at every angle by default. The other methods got it in some
  places, where a centre walk's or a contour's needle points lay that near a cut, and with some pull
  compensations. The distance is measured as finishing measures it, so a cut exactly the shortest stitch
  from a point stays where it is.
- The command line's tests leave nothing in the system's temporary folder. Each run of them left 14
  folders there, about 65 MB, and mutation testing runs them hundreds of times: 5.7 GB had built up
  where this was found. Each test writes its files in a folder of its own, `stitchcraft_testkit::temp`'s
  `TempDir`, removed when the test ends.
- A tatami fill's route charges the work budget for finding the rings that rows end on (`REQ-FILL-TAT-013`).
  It looked at every node for each ring, without charging, at the fill's start and end in each layer: in
  a part of many holes and rows, millions of looks the budget never saw. It looks at each node once now,
  and charges for each.
- A zigzag stroke too narrow for the machine's shortest stitch says so (`SC-W0405`). Its stitches across
  were shorter than the shortest stitch, and finishing left out every other needle point: a zigzag 0.2 mm
  wide at the default spacing sewed as a line along one side, with only `SC-I0504`, which says nothing
  visible changes. The warning gives how many stitches are that short, and the width the zigzag needs.
- `SC-W0102` says what a list out of range is read as, where it said it is used. A zigzag sews only its
  first spacing, so for `zigzag_spacing_mm` of `0.4 500` it said 0.4 and 100 mm were used.
- The design pages describe what Ink/Stitch sews for the steps to come, as the Ink/Stitch sweep of M5
  to M7 read it.
  - The contour fill's spirals run from ring to ring and leave out the branches they don't reach, where
    the page promised spirals split at the shape's necks.
  - The meander fill's path takes random detours through a tile's graph, where the page walked an Euler
    circuit through it, and the circular fill sews a double spiral whatever its settings.
  - The satin page's rows for the S-stitch and the zigzag satin say how their stitches go.
  - A zigzag stroke's later spacings change Ink/Stitch's zigzag on curves, through the running stitch it
    follows.
  - Where the gratings miss a part, StitchCraft's travel keeps to the rings, and Ink/Stitch smooths it
    (`DEV-FILL-013`). Ink/Stitch also warns of an inset that wears a part away without an underlay.
  - A zigzag stroke with a second subpath that draws nothing still closes, and Ink/Stitch leaves its
    zigzag open (`DEV-RUN-008`).
- Gap-fill rows follow a stretch of a tatami fill's rows where Ink/Stitch's do (`REQ-FILL-TAT-007`).
  - Gap-fill rows skipped a stretch whose last row was sewn on through a joint, as a row along the bottom
    of a notch is. The way the rows went was taken from that row's 2 segments, which point no way, and is
    taken from the row sewn before them now.
  - A hop round a small hole, from one half of a row to the other, counted as leaving the stretch, and
    gap-fill rows were sewn between the halves. The edge that pairs the hole's 2 nodes stood for a way of
    several edges. Where a row or a stretch of ring joins the 2 nodes, it stands for that one edge now,
    which Ink/Stitch's graph doubles there.
- Which rows a tatami fill's part has no longer depends on rounding at its sides (`REQ-FILL-TAT-002`,
  `REQ-FILL-TAT-010`, `DEV-FILL-012`). Rows were laid by adding the spacing row by row, and a spacing
  such as 0.1 mm, which rounds in binary, added up its rounding: 10 mm held 101 rows 0.1 mm apart, the
  last a hair inside the far side, and 51 rows 0.2 mm apart. Each row now lies a whole number of spacings
  past the first, multiplied out. A side drawn on a row lies a hair off it too, once the region puts its
  corners on its grid, and the row crossed the part beside the side or missed it: the top of a notch drawn
  on a row 0.1 mm apart was cut in 1 or 2 segments, not 3. A point of the outline within 1e-9 mm of a row
  now lies on it, and a row within 1e-9 mm of a part's far side is left out.
- A satin column ending near the next element is cut at the same place wherever it lies (`REQ-SAT-014`,
  `DEV-SAT-010`). Widened by pull compensation, the stitch across at the end's cut lies along the cut
  but for rounding, and where it was cut came down to the rounding: at either rail, or part of the way
  across. On a column turned by 5.37° with 0.5 mm of pull compensation, the cut fell two thirds of the
  way across. A stitch along the cut is now cut as sides along one line meet: widened, at the cut's
  first rail point, and narrowed, at its own start.
- A VectorCraft document no longer sews differently from what VectorCraft draws without a word
  (`REQ-VC-005`). `SC-W0807` now names what VectorCraft draws of a stroke and the stitches don't follow:
  - A stroke's arrowheads aren't stitched, and a dashed stroke is stitched along all of its path.
  - A stroke painted below a fill is sewn after the fill, over it.
  - A satin column or a zigzag made of a stroke is centred on its path and as wide as the stroke all
    along. A 3 mm stroke aligned inside a closed path, say, sewed its column 1.5 mm out from what
    VectorCraft draws. The stroke's alignment, width profile and caps are named, and so is a zigzag of an
    object with no stroke, which is 0 mm wide.
  - 2 StitchCraft effects on one object or group. Each is sewn on the shape as drawn, but VectorCraft
    draws the second on the stitches of the first. The integration design said to make a fill with an
    outline that way: it now takes 2 objects, as the how-to on columns and presets says too.
- A small file can no longer make StitchCraft fill memory (`REQ-GEN-004`). Generators charged only the
  work budget, and the design's stitch limit was checked when the elements were joined, after their
  needle points were made. 10 mm of zigzag at the smallest spacing, sewn 100 times with bean stitch 10,
  made 4.2 million points, and a metre of it would make 420 million, gigabytes, before the limit refused
  them. A generator now spends a stitch for each needle point it makes and settles at the ones it gives.
  The points it lays out before sewing them must fit in the stitches left. Each element is given what the
  elements before it left, and planning stops at the first that needs more, with `SC-E0004` naming it.
  `SC-E0004`'s explanation and hint say what to change.
- The compatibility gate starts a program again while Linux says it is busy, for up to a second. Its
  tests write stand-ins for VectorCraft's command line and for GitHub's, and run them. A process another
  test forked while a stand-in was written held it open, and Linux wouldn't run it: CI's coverage job on
  `main` failed with "Text file busy".
- The window probe starts a dialog's row only at a label, a static text. VectorCraft 0.13.1 names a
  checkbox after its row's label, and the probe took the checkbox for a label as well: it read the next
  row's label as the checkbox's control, and made none of the dialogs' pictures.
- The compatibility gate's adoption test brings its own pins. It copied the repository's, which pin the
  release it adopts once the adopting pull request does, and it failed in that pull request.
- A satin column of 2 rings sews straight across, wherever each ring starts and however it is closed
  (`REQ-SAT-019`). The second ring now starts at its node nearest the first's first node, and its nodes
  too where they pair up (`DEV-SAT-009`). VectorCraft's Make Compound Path, from 0.10.0, turns the front
  of 2 rings round, which starts it at what was its last node, a quarter of the way round a circle. The
  border of the VectorCraft tutorial's patch, drawn by VectorCraft 0.12.0, sewed stitches across the
  column, 292 of them longer than 12 mm. Ink/Stitch sews such rings from their own starts, with a
  warning. A ring's start also counts once at each end of its nodes. VectorCraft closes a ring with a
  segment back to its start and `Z`, which lists the start twice. Turned round, such a ring paired its
  nodes one place apart. Beside a ring closed by `Z` alone, it got `SC-W0210`.
- The compatibility gate files an issue under a label the repository doesn't have yet. When no label
  matches its search, `gh label list --json` writes an empty output and exits with 0, and the gate read
  that as broken JSON. GitHub Actions may not open pull requests here, so the run that adopted VectorCraft
  0.12.0 had to file an issue naming its waiting branch, and failed to.
- Different threads get different Brother colours in PES files (`REQ-THREAD-002`). Each thread took its
  nearest colour on its own, so 2 threads near one Brother colour were written as one. The machine showed
  the same colour for both, and the file read back as one thread with a stop.
  - A design's threads now get their colours together, the nearest pairs first. Past the palette's 61
    thread colours, threads share, and `SC-W0606` says how many.
  - A thread read from a PES file keeps its colour, Brother's applique steps 62 to 64 included, which
    `stitch convert` turned into ordinary threads. `stitch plan`, `convert` and `inspect` name each thread
    by the colour the file has.
  - A PES file made from a DST file gives each of its black placeholder threads a colour of its own.
  - `DEV-THREAD-001` records where the colours differ from those Ink/Stitch's files name.
- A PES design whose top-left corner lies more than 204.7 mm from the start is refused (`REQ-FMT-011`,
  `SC-E0602`). Its origin field wrapped round, and the design read back elsewhere, as `stitch convert` of
  a DST file from a large frame showed.
- A PES file of a design that starts by sewing keeps its pictures' top row blank (`REQ-FMT-012`). The move
  from the start was drawn across the frame, and the byte after the stitch data's end mark was not 0.
  pyembroidery's and pystitch's readers, which end the data at `FF 00`, read on into the pictures.
- A command that cannot write one of its files writes none, and still prints what was said about the
  design (`REQ-CLI-006`). When `stitch plan` could not write its `--preview` or `--report`, it had
  written the machine file already. Only the failed write was printed, without the warnings, or a refused
  design's errors. A bug-report bundle that cannot be written says why once, where it said it twice.
- `stitch` reads no more than 64 MiB from a pipe or a device either (`REQ-CLI-005`). It took the size the
  file system gives, which is 0 for them, so `stitch inspect /dev/zero` read until memory ran out.
- `stitch bug-report --replay` prints what it takes from a bundle as text only (`REQ-CLI-004`). Control
  characters, line breaks and invisible ones among them, are written as escapes, so a bundle can no
  longer set the terminal's title, clear its screen or print a line of its own.
- `stitch bug-report --replay` reproduces a bundle whose design's file name is not UTF-8, or which was
  written on another platform (`REQ-CLI-001`). The replay took the design name from the file name, and
  the machine file's label came out otherwise. Bundles now record the name the run used.
- Style sheets set an SVG's colours and what it hides (`REQ-SVG-006`). Illustrator and CorelDRAW write a
  drawing's colours as classes in a `<style>` element, and a file read without it sewed black fills where
  the drawing shows outlines, and sewed what the sheet hides.
  - The reader applies a rule whose selector names an element or `*`, then classes and ids, or a list of
    such selectors, in the order of CSS's cascade. One `SC-W0802` names the other selectors and the
    at-rules, whose settings are not used.
  - An `!important` declaration in a `style` attribute now overrides a later one there, as in CSS.
  - A file's style sheets may have up to a million selectors and declarations. Each element is charged to
    the budget for the declarations it takes, those of its `style` attribute included.
- A circle or an ellipse starts at its top and turns left on screen, as Ink/Stitch reads it
  (`REQ-SVG-001`). It started at its right and turned the other way, which moved the tie-in and the
  direction of its running stitch. The golden `strokes` plan changes for its ring, and so does the
  tutorial's badge, whose move from the star to the ring is 7 mm where it was 27 mm.
- Ink/Stitch's `starting_point` and `ending_point` commands are noted as not applied yet (`SC-W0802`,
  `REQ-SVG-003`), where they were dropped without a word.
- An empty root `width`, `height` or `viewBox`, or a root `preserveAspectRatio` that does not read, is
  ignored as a viewer ignores it, and `SC-W0804` names it. The whole file was refused. A viewBox with no
  area says so, where the message said it was not 4 numbers.
- A fill's parts that tie at their least x are sewn in order of their least y there
  (`REQ-FILL-TAT-008`), as Ink/Stitch sews them. The drawing's order decided.
- `SC-I0313` names a fill whose rule leaves a part beside its edge empty, which subpaths running along
  each other bound, such as a notch drawn as a hole along the outline. Ink/Stitch's repair fills such a
  part, and `SC-I0306` no longer says Ink/Stitch leaves it empty. `DEV-FILL-001` describes the repair as
  it is, not as the even-odd rule.
- The roadmap plans clip paths for M8, as Ink/Stitch applies them.
- A tatami fill's rows are walked in the order Ink/Stitch walks them (`REQ-FILL-TAT-001`). Ink/Stitch
  walks a copy of its graph, and its graph library's copy lists a node's neighbours in another order, so
  where a node had several edges left the walk took another turn. The golden `strokes` plan changes, 557
  stitches where it sewed 555. So do 2 MC-4 sheets: TS-08's square at 45° and 0.5 mm, along its edges,
  and TS-09's ways under the rows and the direction of some rows.
- Before a tatami fill, a satin column ends where Ink/Stitch ends it (`REQ-SAT-014`). A fill offers its
  area, and the column ends at the start of its first rail that lies in it, or else of its second. It
  ended where its rails came nearest the fill's edge.
- Before a satin column, a fill ends at the first of the column's rail starts that lies in it, taken in
  the rails' order as Ink/Stitch takes them (`REQ-GEN-003`). It tested each part against both starts
  before the next part.
- Before another fill, a fill ends at the first start of the next fill's outlines that lies in it, or
  else at the first of its own that lies in the next, as Ink/Stitch's geometry library finds them. A
  hole's start counted, and the fill's own outlines were not tested.
- `DEV-FILL-011` records that with `underpath` off the needle travels round a ring the shorter way, where
  Ink/Stitch takes the way with fewer nodes of its graph. The docs said Ink/Stitch takes the shorter way.
- The check for changed golden files compares a pull request with its base branch as it is now. It took
  the base GitHub records when a pull request is opened, so a pull request opened before others merged
  counted their golden files, and failed without the `golden-change` label it did not need.
- The weekly mutation run fails when it measured less than it should (`cargo xtask mutants`). A part whose
  unmutated tree failed its tests looked like a part where every mutant was caught: cargo-mutants still
  writes its lists, empty, and the shard step took any exit. The step now fails on exits other than 0, 2
  and 3, as the pull request's does, and the comparison fails a part whose `outcomes.json` records a
  failed baseline, and a crate `conformance/mutation.toml` records that had no mutant tried.
- `cargo xtask cleanroom` reads every text file, licence files without an extension included. It
  matches licence text in any case and the short GPL notice of a Python module. It finds any import of
  Ink/Stitch's Inkscape and graph libraries, an import from shapely, and a module's relative imports. Of
  Ink/Stitch's 89 `lib` modules it now finds 86, where it found 39.
- `cargo xtask perf` counts the instructions of the `field` example's own `plan`, which is never inlined,
  and fails a count below half the record. Callgrind counts 0 without a word when no function has the name
  it is given, and the gate passed 0.
- An element's settings are read as Ink/Stitch reads them (`REQ-PRM-002`, `REQ-PRM-004`).
  - Empty text, or spaces alone, is not set, and the setting takes its default. Ink/Stitch's settings
    window stores a field the user clears as empty text, and an element with one was refused
    (`SC-E0101`).
  - An element reads only the settings its stitch type uses, and those its other settings show. Before,
    a running stitch was refused for a satin's or a zigzag's spacing, or for a length variation while
    random stitch length was off, none of which it uses.
  - Spaces alone separate the values of a list or a pair. A comma did too, so `3,5` sewed stitches of
    3 mm and 5 mm, where Ink/Stitch sews its default. Text with a comma is now `SC-E0101`, with a hint to
    use spaces and points (`DEV-PRM-001`). An angle of a list may still end with one comma.
  - A `min_random_split_length_mm` of 0 splits every stitch, as in Ink/Stitch. It read as empty, the
    longest stitch.
- A `random_seed` replaces the element's id as its seed, as in Ink/Stitch (`REQ-RUN-007`). It was mixed
  with the id, so elements given one seed varied apart, and a seed of 0 was no seed. `DEV-RUN-005`
  records that the random lengths still differ from Ink/Stitch's.
- A fill whose `fill` setting is off sews nothing, as in Ink/Stitch (`REQ-FILL-003`). StitchCraft did not
  know the setting, and sewed the fill.
- With `force_lock_stitches`, each piece of top rows that `expand_mm` cuts a part into is tied off and
  jumped to, as Ink/Stitch's groups are (`REQ-FILL-TAT-012`). The pieces were joined.
- `DEV-SAT-005` now records that a tatami fill's travel takes the first of a list of
  `running_stitch_length_mm`, as a satin column's does. Ink/Stitch's fill reads the key as one number.
- Where a running stitch's even stitches stray from a curve, the span is spread again in more of them,
  as long as that takes no more stitches than splitting the stray ones (`REQ-RUN-001`, `DEV-RUN-002`).
  A circle 7 mm across is sewn in 10 stitches of 2.16 mm, where it was sewn in 18 of 1.1 to 1.4 mm.
- Manual stitch's bean stitch list takes a step for every point Ink/Stitch lists, and sews nothing for
  one where the needle already is (`REQ-RUN-006`). Ink/Stitch lists the end of each stitch it splits
  twice, as it lists a node drawn twice, and a node left out for the shortest stitch keeps its step. The
  list fell on other stitches than Ink/Stitch's.
- An SVG arc is cut into curves as inkex cuts it, in equal pieces, one more than its whole quarter turns
  (`REQ-SVG-001`, `DEV-SVG-002`). It was cut into pieces of at most 30°, and manual stitch put a needle
  point at each. A circle or an ellipse is drawn as inkex draws it: from its top 3 quarters round to its
  right in one arc, and a quarter back in another. It was 4 arcs of a quarter each.
- A satin column with no section to sew says so, `SC-E0216`, as Ink/Stitch refuses it. Its rungs or its
  push compensation can take each section's length off one of its rails, and it sewed nothing without a
  word.
- A satin column drawn as one line whose rungs are all left out is one section, as in Ink/Stitch. Its
  rails' points were paired in order.
- A satin column drawn as one line is closed when its own subpath is. A point closed with `Z` after an
  open line made the line closed, and its rails looped back.
- A rung that misses a rail joins the rail where shapely's nearest points put it, of points as near. It
  took another.
- Running out of work while joining the elements and fitting them to the machine says so for the design
  (`SC-E0004`). It said that an element had been skipped, and named none.
- A design too large never reads as one that fits. `SC-E0701` and `SC-W0702` give a design's size to the
  tenth of a millimetre above, and so do `SC-E0701`'s messages for an origin or a stop position that
  reaches past the hoop's edge. A design 130.04 mm wide read as 130.0 mm, in a hoop 130 mm wide.
- The plan checker checks `REQ-PLAN-007`: every stitch and jump names an element the plan lists.
  `REQ-PLAN-004` is retired, since whether a trim is tied off depends on lock settings a plan does not
  hold, and assembly's cases check it (`REQ-ASM-003`, `REQ-LCK-001`).
- `SplitMix64::next_in` stays below its upper end. Where the floats lie far apart, the low end plus a
  share of the span rounded up to it.
- The parameter registry hashes a seed's text with `stitchcraft_core::rng::fnv1a64`, not with a copy of it.
- Docs: the core crate's README says that `exact::side` is exact far from overflow and underflow, as its
  module docs say. `Budget` says that each element has the work budget to itself.
  `SC-E0701`'s explanation covers a design placed past the hoop's edge. The data model says that entries
  62 and 63 of the PEC palette come from pystitch.
- A design exactly the hoop's size fits it. Rounding put rows of a fill's underlay at 90° a hair past the
  edge of the reference hoop's whole field, and the hoop check and the plan checker refused it, while the
  check that the design is centred allowed the hair, as every length check does (`LENGTH_SLACK`). Both now
  allow it too (`REQ-PLAN-001`, `REQ-PRF-002`).
- Planning no longer panics on a part that shrinking cuts into pieces whose least x lie in a chain of
  steps under a nanometre that spans more than one (`REQ-FILL-TAT-012`). The pieces were sorted by
  comparing 2 at a time, as level when their least x lie within a nanometre, which is no order on such
  a chain, and Rust's sort can panic on that. Now a run of pieces, each within a nanometre of the one
  before, is level and comes lowest first. Pieces that are not in such a chain come in the order they
  came before.
- With `skip_last`, a tatami fill's travel between 2 nodes that only an edge pairing them joins sews the
  row's end before it, as Ink/Stitch's does. Such an edge stands for a way of several edges
  (`DEV-FILL-006`), and Ink/Stitch never takes the 2 nodes for neighbours. The golden files stay as they
  were.
- A fill whose shapes meet at corners or share edges sews all of them, in 1 part where they share edges,
  however rounding left the points they share (review findings REG-3 and REG-7, `REQ-FILL-001`). Drawn
  with relative path data, as Inkscape writes it, such points come out a few units in the last place
  apart. The crossings near them were worked out in floating point and snapped to points nearby. That
  could leave 2 edges crossing with no point between them, and whole faces then came out filled or empty
  against the fill rule. In tests it happened to about 1 grid of squares in 8, 1 pinwheel or fan of
  triangles in 4 and 1 triangulated grid in 2. Other grids came out in several parts.
  - The rings are cut on a grid of 2⁻³⁵ mm (`normalize::region::snap`), much as Ink/Stitch puts a fill's
    shape on a grid of 10⁻¹⁰ CSS pixels. Points a rounding error apart become one, and an edge that passes
    through the cell of a corner or a crossing is bent through it, so that the edges meet only at their
    ends. Which way a ring turns is decided exactly.
  - A part grown or shrunk to an exact tangency, such as 2 squares joined by a neck and shrunk by half its
    width, keeps both squares (REG-4, `REQ-FILL-TAT-012`). One of them was lost at 33 of 180 angles.
  - An area that could not be built says only that it is a bug (`SC-E0009`), and no longer that the fill
    bounds no area (REG-8).
  - TS-07 and TS-09 change by a hair (Golden files, below).
- Building a fill's region charges the work budget for all of its work (review finding REG-5,
  `REQ-FILL-004`). Placing each ring that bounds no face found every face's bounds again for it, and
  joining each hole apart from every outline found every outline's points, bounds and area again, and
  charged nothing. In a test build, a fill of 30 × 30 discs with round holes spent 40 of its 61 seconds
  there, on 6 of the 214 million units it was charged. Each ring's bounds are found once now, and every
  point walked is charged: those steps take 2 seconds, on 11 million units.
- A negative `staggers` staggers a tatami fill's rows the other way, as in Ink/Stitch, and 0 counts as 1
  (review finding ROW-3, `REQ-FILL-TAT-003`). A negative value was raised to 0.01 with
  `SC-W0102`, which lines every row's needle points up into the furrows `staggers` is there to avoid. A
  value past 100 either way is still held at 100, with `SC-W0102`.
- A tatami fill's row that crosses a side along x or along y ends on the side exactly, as GEOS cuts it
  (ROW-4, `REQ-FILL-TAT-002`). It could end a unit in the last place off, so rows ending on one side
  compared as unequal. TS-08 and TS-09 change by a hair (Golden files, below).
- Travel that leaves a fill's part and comes back in within 0.02 CSS pixels, measured along x and y
  together, goes straight on, as Ink/Stitch's diamonds of 0.01 px round the 2 points then meet (ROW-5,
  `REQ-FILL-TAT-005`). StitchCraft measured a straight line, and called the diamonds circles. The golden
  files stay as they were.
- An SVG root with only a `width` or only a `height` takes the other from its viewBox's shape, as SVG 2
  sizes an image (review finding SVG-7, `REQ-SVG-001`, `DEV-SVG-009`). The missing side was the
  viewBox's, in pixels, which shrank or moved the drawing: a root 100 mm wide with a viewBox of 100 by
  100 was drawn 26.46 mm wide.
- A `<polyline>` or `<polygon>` whose list of points has an error is stitched up to the error with
  `SC-W0804`, as path data is (review finding SVG-8, `DEV-SVG-010`). It was cut there without a word, and
  an error before its second point was reported as an empty size or empty data.
- Docs: the deviations ledger records 8 more ways the SVG reader follows a viewer where Ink/Stitch does
  not, `DEV-SVG-003` to `DEV-SVG-010`, and the SVG design page cites each (review finding SVG-7). The
  style module and the design page no longer say that an invalid declaration of any property gives way:
  `display`, `visibility`, the opacities, `fill-rule` and `paint-order` are read as inkex reads them,
  from the declaration the cascade puts first (SVG-9). The Ink/Stitch contract plans `stroke_first` for
  M8, as the code and the changelog do (SVG-10).
- A running stitch with random length draws each span's lengths from its own stream of the element's
  generator, keyed by the span's subpath and its place there (review finding RUN-3, `REQ-RUN-007`,
  `SplitMix64::stream`). Every span drew from one stream of the element's, so a change to one span drew
  new lengths for every span after it. Ink/Stitch keys each stretch the same way, and starts its keys again
  in each subpath, so subpaths drawn alike sew alike there; StitchCraft's keys hold the subpath too, so
  lines drawn alike side by side do not line their needle points up (`DEV-RUN-005`).
- Manual stitch says when it sews stitches longer than `max_stitch_length_mm`, which it does where
  splitting them would sew stitches shorter than the shortest stitch (review finding RUN-6, `SC-W0404`,
  `REQ-RUN-006`). It did so without a word. Ink/Stitch splits such a stitch however short its parts come
  out (`DEV-RUN-006`).
- Docs: `DEV-RUN-004` gives the 3 ways Ink/Stitch sews a subpath of one point or a part too short
  (RUN-8), and `DEV-RUN-005` and the strokes page give how its random length draws and places its
  stitches (RUN-7).
  `DEV-RUN-006` records manual stitch's shortest stitch, and the docs of `passes` no longer say manual
  stitch comes in M3.6 (RUN-9).
- A design without an origin is centred on the box around its finished plan's stitches, as Ink/Stitch
  centres it (review finding PLN-5, `REQ-ASM-005`). Assembly centred the plan before finalize left out the
  points too near their neighbours, and a point left out at the box's edge left the design off centre by up
  to half the shortest stitch. Finalize centres the plan now, once it has fitted it. The golden files stay
  as they were.
- `SC-I0504` gives the shortest stitch that applied to each point left out, and says it was too near a
  needle point next to it (review finding PLN-7, `REQ-FIN-001`). The points a lock point leaves out before
  it were too near that lock point, by a lock stitch's 0.2 mm, and the message said they were less than
  the element's shortest stitch from the point before them.
- A warning about a lock's settings is given once for its element, with no place, where it was given at
  every part the lock was sewn at (review finding PLN-8, `SC-W0502`, `SC-W0503`). A lock sewn straight where
  the stitching turns is still named at each place.
- A custom lock's step of 0 is named with the pieces left out (review finding PLN-9, `SC-W0503`). It was
  dropped without a word. `DEV-LCK-002` lists all 5 ways custom steps differ from Ink/Stitch's.
- Docs: `approach` says that a stroke of a method not sewn yet still offers its first point, as
  ADR 0014 decides and Ink/Stitch's strokes all do, and which settings an offer depends on (review finding
  PLN-10). The engine pipeline page says how stitches are tagged by role, which stitches finalize splits,
  what Ink/Stitch's shortest stitch is when an element sets none, and how PES files flag jumps. The docs of
  `min_jump_stitch_length_mm` say a move that long is sewn on too, and 3 stale comments are fixed
  (PLN-11).
- The straight stitches that join a satin column's underlays to each other and to its top stitches keep
  to the shortest stitch, as its line to the start and the end does (review finding SAT-6, `REQ-SAT-004`,
  `DEV-RUN-003`). With `running_stitch_length_mm` below twice the shortest stitch, the line was sewn in
  stitches twice that long and the joins in stitches of the length set, which finalize then left out. Both
  are sewn in the raised length now, and one `SC-W0402` says so.
- Docs: a rung's place in a satin column drawn as one path is measured from the last place tried (kept or
  not), as the code and Ink/Stitch measure it (review finding SAS-4). `DEV-SVG-011` records that a path read
  from SVG has the subpaths a viewer draws. inkex keeps a move-to with nothing drawn after it as a point,
  and runs a closed subpath on, so the satin page no longer says both count them alike (SAS-6). Ink/Stitch
  takes the rungs of a short, wide column for its rails with exactly 2 rungs, not 2 or more
  (`DEV-SAT-007`, SAS-7). `SC-W0208` and `SC-W0209`, which no step registered, move to M7 with the other
  satin methods (SAT-4).
- A toggle reads Ink/Stitch's words for on, `yes`, `y`, `true`, `t` and `1`, their opposites and `off`, in
  any case (review finding PAR-7, `REQ-PRM-002`, `DEV-PRM-001`). `on` read as true, where Ink/Stitch reads
  it as off, and `y` and `t` refused the element. `on` is `SC-E0101` now, and the SVG reader's yes shares
  the words.
- A parameter's text is stripped of the white space round it before it is read, whatever its kind, as
  Ink/Stitch strips it (review findings PAR-9 and PLN-4, `REQ-PRM-002`, `REQ-LCK-004`). A custom lock's numbers with a tab,
  a line end or a no-break space round them were read as a drawn lock, and the half stitch was sewn.
- An optional length below 0 is named with `SC-W0102` when it is read as not set (review finding PLN-3,
  `DEV-PRM-003`). It was left unset without a word, and Ink/Stitch reads it as a length: a jump length
  below 0 ties off and jumps between every 2 groups there.
- A unit follows its number with no space, for every kind (review finding PAR-10). One length on its own
  read `0.3 mm`, which a list could not. No value longer than 4,096 bytes reads, a list stops at its 17th value,
  and a refused value's message quotes its first 64 characters (PAR-14). A 16 MiB list took 128 MiB to
  refuse, and its message quoted all of it.
- Docs: the deviations ledger records that ranges are StitchCraft's (`DEV-PRM-002`, PAR-11), and the size
  limits on values (`DEV-PRM-004`, PAR-10). An entry lists the parameters whose reading or effect it
  changes, and each parameter's reference entry shows those entries, where it said "same key, meaning and
  default" whatever the ledger said (PAR-13). The reference index lists how reading any value differs.
  `end_row_spacing_mm`'s help says each part of a fill fades over its own height, not the fill's (ROW-6). The
  JSON Schema gives a condition's values as JSON values, and `force_lock_stitches` says all it does. The
  design page says which generated outputs exist and which steps plan the others, and that a key's kind and
  range per family come with M7 (PAR-12).
- A command refuses outputs that name the same file as each other or as a file it reads, with exit status
  2 (review finding CLI-7, `REQ-CLI-007`). `stitch plan mine.svg -o mine.svg --format pes` replaced the
  design, and `--report` naming the machine file left the report under its name.
- Files are written under temporary names of their own, created new, and synced before they are renamed
  into place (review finding CLI-13, `REQ-CLI-006`). The temporary name was fixed, and a link planted under
  it in a shared folder steered the write to another file.
- `stitch plan`, `testsheet` and `convert` print the size and counts of the file they wrote, read back as
  `stitch inspect` reads it, and `stitch plan`'s report and picture are of it too (review findings CLI-12
  and CLI-17, `REQ-CLI-008`). They printed the plan's counts, and `convert` the input's. A DST machine's
  cut before a long jump showed as a jump thread, and the trims a PES file flags on its jumps were not
  counted.
- A closed standard output keeps a command's exit status, and any other error writing its output is said
  and ends with 3 (review finding CLI-10, `REQ-CLI-009`). A refused design piped to a reader that was gone
  ended with 0, and `stitch profiles > /dev/full` with 1 and no word.
- Help and usage errors are coloured only on a terminal, and not with `NO_COLOR` set or a `dumb` terminal
  (review finding CLI-8, `REQ-CLI-010`).
- `stitch bug-report --replay` refuses `--profile`, which it took and ignored, since a replay plans for the
  bundle's profile (review finding CLI-9).
- `stitch inspect` gives lengths to a hundredth of a millimetre and counts stitches in place (review
  finding CLI-11). Its count of short stitches says how many are 0.2 mm or longer, which a lock stitch
  may explain. It said "from 0.3 mm" beside "4 shorter than 0.3 mm", and counted no
  stitch in place at all.
- A bug-report bundle names the commit StitchCraft was built from, and `stitch --version` shows it, and a
  replay reads a bundle's format before the rest (review finding CLI-14, `REQ-CLI-001`). Every build said
  0.0.1, and a replay called a bundle of another format not a bundle. `stitch plan` makes everything it
  prints and writes before it writes a file, and a panic's bundle says whether it came while planning,
  drawing the picture or writing, which a replay reruns as far as it can (review finding CLI-16,
  `REQ-CLI-002`).
- A build names its commit only when git tracks its sources (`REQ-CLI-001`). Built from a copy inside
  another repository, as in the rehearsal of the move into VectorCraft, it named that repository's commit,
  which holds none of the sources, and the test of `REQ-CLI-001` failed there.
- The test sheets from MC-2 on sew nothing over a jump thread the reference machine leaves. It cuts no
  jump (MC-1), and TS-03, TS-04, TS-05 and TS-06 started each row or column along the thread of the jump
  to it, while TS-07's outlines crossed theirs. Stitches sewn over the thread would pin the tail a pull
  test pulls, beside the lock. Rows and columns now alternate between both directions, TS-03's circles are
  sewn right to left, TS-06's centre-walk column first, and TS-07's outlines from where their jumps arrive.
  A test checks every sheet from MC-2 on for it.
- TS-04's half stitch has 3 sizes, on first stitches of 1, 1.5 and 2.5 mm: its 2.5 and 4 mm lines both had
  the 1 mm lock. The checks `stitch testsheet` prints say which end of a TS-04 line is its start, to count
  TS-03's stitches inside the locks at their ends, and that a clean 0.3 mm line means 0.3 mm or less. The
  question whether TS-02B's jumps were cut is gone: MC-1 answered it.
- The running stitch's records say how close its stitches keep to a curve (`REQ-RUN-001`, `DEV-RUN-002`,
  `strokes.md`). The path is flattened within a tenth of `running_stitch_tolerance_mm`, and the stitches
  keep within the other nine tenths of its points, so they keep within the tolerance of the drawn path.
  The records said the whole tolerance, as Ink/Stitch measures it at its points, and so predicted 13 and 9
  stitches for TS-03's 0.1 and 0.2 mm circles, where StitchCraft sews 14 and 10 (review finding RUN2-1).
- Docs now match the code on the machine testing page's pictures, the architecture page's release profile
  and the report's contents, and in the CLI's README on `stitch convert` and the bug report guide on
  `design.svg_hex` (review finding CLI-18).
- `cargo xtask` refuses an argument a command does not take, with exit status 2 and before anything runs
  (review finding XT-14). `cargo xtask docs --checks` rewrote the pages and passed. The commands and their
  options are declared once, with `clap`, which writes the help from them.
- `cargo xtask docs --check` checks an `#anchor` against the ids mdBook writes, with smart punctuation,
  and fails for an included file that does not exist (review finding XT-11). A heading with `--` or
  emphasis in it had another id than the book's, and a heading in an indented line or a comment had one
  where the book has none. mdBook builds a page whose included file is missing. A file in a generated
  directory is an error once its generator is gone, and an image must be where its shot writes it.
- An `implements` comment in a code block is an example, and declares nothing (review finding XT-12).
- A shot of a test sheet with panels is refused (review finding XT-13). A sheet was drawn once, and the
  images its panels named were never compared.
- A code a page names must be registered once its milestone is done, and a `DEV-…` id must be in the
  deviations ledger (review finding XT-10). Any code with a row in the design's table passed, and
  deviation ids were not checked.
- Locally, `cargo xtask conformance` without pyembroidery passes, and CI still requires it (review finding
  XT-15). A requirement whose one case was skipped failed the run, which the docs said it would not.
- A page counts as generated when a generator writes it, whatever its first line says (review finding
  XT-23). The VectorCraft compatibility page said a command that does not exist yet wrote it, and the docs
  audit and the prose lint passed over it. It says now that step M6.6 will write it.
- `cargo xtask conformance --check` requires a row in the fixtures index for every fixture (review finding
  XT-17). The fixtures of shapely's buffers and rows had none.
- The page on the docs pipeline lists the steps the docs workflow runs, and the conformance page its case
  kinds and what keeps a requirement's id (review findings XT-16, XT-19). The contract page leaves its
  count of parameters to its last line, which counts them.
- CI makes each test sheet's and plan's machine files on Linux, macOS and Windows and compares them with
  their golden files (review findings XT-1 and CORE-8). The conformance suite's data cases run in `cargo
  test` now, where only the Linux job ran them. The docs promised a job that compared hashes across
  platforms, which CI never had. They describe what CI does instead, and the suite no longer writes the
  `hashes.json` that job was to read. WebAssembly is built, not run, as the docs now say.
- The oracle test of nearest points counts its 1,600 cases, as the other oracle tests do, so a fixture
  cut short fails it (review finding XT-5). The rows fixture's header says not to edit it, as the others'
  headers do.
- The nightly job on the newest Rust leaves out the API snapshots and the prose lint, which failed it every
  night (review finding XT-6). The snapshots are the pinned toolchain's output and the lint is Vale's, so
  neither says anything about a newer compiler. `cargo xtask ci --skip` takes the gates to leave out.
- `cargo xtask prose` finds the added lines whatever diff prefixes Git is configured with (review finding
  XT-7). With `diff.mnemonicPrefix` or `diff.noprefix` set, it found none and passed.
- `cargo xtask unsafe-audit` no longer takes a comment for code (review finding XT-8). A crate root's
  `#![forbid(unsafe_code)]` counts in its code only, and a character literal such as `'\"'` no longer hides
  the code after it. Each `unsafe` block needs a `// SAFETY:` comment of its own, and the compatibility
  probe's crate root must forbid unsafe code too. The checks leave out folders named `book` or `corpus`
  only where the book and the fuzz corpus are made.
- The satin cases' helpers sew a column with the element's shortest stitch where it is longer than the
  machine's, as the engine does (review finding XT-18). They took the machine's. A test compares a column
  the helpers sew with the one the engine plans.
- Clippy refuses every transcendental method of `f64` and `f32`, `powi` among them, and `RandomState`
  (review findings XT-20 and CORE-9). In library crates it refuses calls for files, threads, the
  environment and processes, which `wasm32-unknown-unknown` lacks (review finding XT-21). `deny.toml` lets
  `rand` and `getrandom` in only through proptest.
- CI installs each tool at a pinned version, from one list in `.github/actions/tools` (review finding
  XT-22). The compatibility job fails when it cannot discover VectorCraft's versions, or when the stable
  or main track is empty, where before its tracks passed untested. cargo-deny checks the fuzz targets'
  dependencies too. Changed golden files need a line added to the changelog, where any change to it
  passed, a deletion included.
- The Ink/Stitch contract records the value Ink/Stitch sews for a file that sets none where its code reads
  a missing attribute as another value than its settings window shows (review finding PAR-14). A satin's
  and a fill's `running_stitch_tolerance_mm` sew 0.2 mm, shown as 0.1 mm, and a ripple's `staggers` sews
  1, shown as 0. `check_params.py` compares every getter in Ink/Stitch's code with the contract, and the
  contract page compares the registry's defaults with the values sewn.
- Satin columns are sewn as Ink/Stitch sews them in 3 more places, which a review against Ink/Stitch
  found (`REQ-SAT-002`, `REQ-SAT-005`).
  - **Swapped rails without rungs.** With rails of different numbers of nodes, one turned and the rails
    swapped, other nodes paired, and the stitches slanted to the wrong node. Each rail's nodes are turned
    as the rail drawn in that place now, so a swap only changes which rail sews first.
  - **Flattening.** A satin's curves were flattened within 0.01 mm, where Ink/Stitch flattens them within
    a tenth of a CSS pixel (0.026 mm) by the same halving. The rails have Ink/Stitch's points now: on most
    curves the points differ, by up to 0.02 mm, and a column drawn as one path gets its rungs at the same
    points as there.
  - **Rails of 2 nodes.** The rung added across a column of 2 curved rails without rungs cut each rail
    where the point near its start lies along it. Now the rung is a tenth longer than the line between its
    points, and each rail is cut where the rung comes nearest it, as in Ink/Stitch. The first stitches of
    such a column move by up to about 0.25 mm, less and less along it.
- The SVG reader reads files as Inkscape and Illustrator write them (`REQ-SVG-001`), which a review against
  Ink/Stitch found.
  - **Colours.** An ICC colour after the sRGB one (`#cd853f icc-color(…)`, from Inkscape's colour-managed
    picker) lost the outline it painted, and turned a fill black. Keywords such as `currentcolor` were read
    in one case only. A `style` declaration that did not read hid a valid presentation attribute, where CSS
    falls back to it. Each is read as a viewer reads it now, and a paint that still does not read is named
    (`SC-W0802`). A gradient of one colour, such as an Inkscape swatch, is that colour without a note.
  - **Lengths.** A shape's length with a space after it, such as `y1="80 "`, read as 0, and nothing said
    so. Spaces are allowed now, and a length that does not read is named (`SC-W0804`).
  - **Illustrator's entities.** "Preserve Illustrator Editing Capabilities" declares its namespaces as XML
    entities, and every such file was refused. Entities of plain text are read now. A file is still
    refused when an entity's value holds markup or other entities, or when its references would expand
    it past 64 MiB.
  - **Latin-1 files.** A file whose XML declaration says ISO-8859-1 was refused at its first byte outside
    ASCII. It is turned into UTF-8 now.
  - The note about style sheets says that the fills, outlines and hidden elements they set are lost too,
    not only their colours.
- **A shape's fill is sewn before its stroke,** as Ink/Stitch sews them, where the SVG reader followed
  `paint-order`. Inkscape writes `paint-order` when a user puts the stroke under the fill for looks, and a
  stroke sewn first is covered by the fill. `SC-W0802` notes a shape whose `paint-order` paints the stroke
  first. Ink/Stitch's `stroke_first` setting, which turns the order round, is read with the other settings
  in M8.
- **PEC files without the origin field.** pyembroidery 1.4.32 to 1.5.1 write PEC stitch data without the
  4 bytes that Brother's software writes before the first record. The PES/PEC reader skipped those bytes
  in every file. A file from those versions lost its first record or failed to read. The reader now
  takes the bytes as the field only if the design after them fits the header's box, and otherwise warns
  that Brother machines expect the field (`REQ-FMT-009`). Found by reviewing pystitch's fixes.
- **Palette credits.** `NOTICE` credits pystitch for palette entries 62 and 63, the appliqué functions.
- The SVG reader no longer stitches Ink/Stitch's own objects (`REQ-SVG-003`), which a review against
  Ink/Stitch found.
  - **Commands and connectors.** Command symbols (`<use>` of an `inkstitch_*` symbol) were reported as
    clones, and the connector from each symbol to its object was sewn as a line in its own colour. Lines
    drawn with Inkscape's connector tool were sewn too. None is stitched now. A connector that ties no
    command is noted.
  - **Commands applied.** `trim` and `stop` commands set the shape's `trim_after` and `stop_after`.
  - **Leaving out.** The `ignore_object` and `ignore_layer` commands, and the `inkstitch:ignore_object`
    setting, leave out what they name, and the new `SC-I0805` lists each (`REQ-ASM-004`, now active).
  - **Not applied yet.** `origin` and `stop_position` are noted as not applied yet. A trim or stop on
    something that is not a stitched shape is noted, as is an `ignore_layer` outside every layer.
  - **Helper paths.** Paths that carry Ink/Stitch's guide-line, anchor-line or pattern start marker are
    helpers for other shapes. They are no longer stitched; each is noted, since StitchCraft does not
    apply them yet.
  - **Markers.** A marker property set to `none` no longer hides another one that names a marker, and
    each of the three inherits on its own.
  - **Work.** Reading charges two units of work per XML node: one to find ids and commands, one to read.
- DST is read as DST machines sew it (`REQ-FMT-008`). Machines count jump records in a row and cut the
  thread before three or more — a machine setting; three is the common one, and pyembroidery's reading —
  where something was sewn since the thread was last cut or changed, so a jump longer than 24.2 mm is a
  trim too. StitchCraft recognised only its own spelling of a trim (three small jumps back to where they
  started), so a DST file with a long untrimmed jump read back without the cut its machines make, and
  pyembroidery read such a file differently. Found by the pyembroidery oracle on M3.9's plan golden;
  reproduced on `main` with the new canonical plan `long-jumps`. Round trips through DST are compared
  with what DST machines do (`stitchcraft_testkit::equivalence::dst_events`), and the fuzz body now
  checks DST read-backs as well as PES.
- The compatibility contract check took the lock shape `zigzag`, listed for `lock_*_scale_percent`, for
  the satin method of the same name, and so thought those parameters applied to zigzag satins only. A
  stitch type is now named only by an id of the row's own family; the common settings have none. It
  showed once the contract check (which records the lock shapes each size is shown for) and the running
  stitch's matching by stitch type were both on `main`, and failed its CI.
- The Ink/Stitch contract page matches a registered parameter with the rows for the stitch types it
  applies to, not every row with its key. Ink/Stitch gives some keys to several elements with different
  defaults: registering the running stitch's `running_stitch_tolerance_mm` (0.2 mm) had marked the
  satin's and the fill's (0.1 mm) registered too. A declaration for a stitch type Ink/Stitch does not give
  the key is now reported.
- Mutation testing deals the mutants to its four parts round-robin. Cut into consecutive slices, one part
  held every mutant of the formats crate, whose tests are the slowest, and took 23 minutes while the
  others took 4 to 7.
- Test-sheet drawing charges the stitch budget. Mutation testing found that a sign error in the drawing
  code would make lines grow without bound and use up memory before any check ran.
- Broken and ambiguous links in the formats crate's API documentation.
- The test-sheets reference said "1 stops"; counts are now worded the way `stitch` prints them.
- DST reading: a long jump followed by a long move back could be read as a trim (their split pieces
  cancelled exactly); trims are now runs of jumps of at most 1 mm, and the writer no longer writes
  zero-length jumps.
- **Gap-fill rows stay inside a fill with holes and notches** (`REQ-FILL-TAT-007`), which a review
  found. Each gap-fill row was the stretch of its grid row beside the stretch's last row, chosen afresh
  for each, so 2 in a row could lie on either side of a hole or a notch. The needle hopped between them,
  and back, in straight stitches: on a frame at 30° with 4 gap-fill rows, one ran 0.5 mm into the hole.
  Each gap-fill row now lies beside the one before it, so they are one strip, and the hops are kept inside
  the part as travel is.
- **Pull compensation sews a row once where it meets the outline without leaving the part**
  (`REQ-FILL-TAT-006`), which the same review found. A row that touches the outline from inside, or runs
  along it, is split there into segments that meet end to end, and each was lengthened into the next. The
  needle sewed past the joint and back, 3 times over twice the compensation. A segment is now lengthened
  only where the row leaves the part, as Ink/Stitch's rebuilt part has one segment there.
- **Stretches of rows end for gap-fill rows where Ink/Stitch's end** (`REQ-FILL-TAT-007`), which the same
  review found. A stretch ended where the needle went on to a row not beside the last one. Ink/Stitch
  counts the edges of the needle's way once the loops in it are taken out, and ends a stretch at more than
  one, so a way out and back before the handover to the row beside ends one too. The fills page said the
  two counted alike.
- **Small elements sewn over each other** no longer lose the design its plan (`REQ-FIN-001`,
  `REQ-FIN-003`), which a review found. Finalizing keeps the ends of each run of stitches and its lock
  points, and leaves out the points before them that are too near. When 2 of those still came too near
  each other, the stitch between them stayed, too short for the machine: 2 strokes 0.3 mm long laid over
  each other at the default settings left a tie-off 0.05 mm from a tie-in. The plan check refused it
  (`SC-E0009`), and the whole design was lost, with a bug report. Now the later one is left out too, the
  points before it stay, and a trim or stop after a run's last point left out happens where the needle
  stops. Only a run's first point always stays.
- **A satin column too small to sew** sews nothing, and the new `SC-W0215` says so (`REQ-SAT-018`),
  which the same review found. A column whose needle points all lie within its shortest stitch of its
  first, a speck a few tenths of a millimetre across, sewed stitches all shorter than the machine sews,
  and the design was lost the same way. Ink/Stitch sews such a column (`DEV-SAT-008`). The golden files
  stay as they were.
- **Fills with many or detailed holes** are sewn instead of refused (`REQ-FILL-TAT-013`), which a review
  found. Travel under the rows placed points on the rings, weighed its lines by their distance from the
  rings and kept its way inside the part by looking at every side of every ring, for each point, line and
  stitch. A 70 mm square with 14 × 14 round holes needed 813 million units of work, more than the
  budget, and was refused with `SC-E0004`, the whole design with it. The ring sides are now filed in a
  grid, and each question looks at the sides near it alone, with the same answers: the square needs 21
  million units. The golden files stay as they were, and the hoop's whole field plans in about 1.5 % fewer
  instructions.
- To keep the needle's way between a fill's rows inside the part, StitchCraft looked at the rings 3 times
  for each stitch and charged the work budget for one of them, which the same review found. The other 2
  are now charged too, a unit for each cell and side they look at.
- **`stitch plan` refuses a design with an element left out with an error** (`REQ-CLI-003`), which the
  same review found. The engine leaves out an element it cannot sew, such as one whose planning runs past
  its work budget (`SC-E0004`), and plans the rest. The command wrote the machine file without the
  element and ended with exit status 0, though its help, its README and the diagnostics reference say
  that nothing is written after an error. Now only the report is written, and the exit status is 1, as
  Ink/Stitch writes its file only when no element fails. The picture is drawn before anything is
  written, so a picture that cannot be drawn stops the machine file too.
- **A tight bend inside a curve** is followed by a running stitch within its tolerance
  (`REQ-RUN-002`), which a review found. Where a curve turned back in a V narrower than the shortest
  stitch, the needle past the tip was dropped, and the stitch over the gap could miss the tip by more than
  a millimetre: by 1.24 mm for one cubic at the default settings, sewn 1.2 mm shorter than drawn. A
  stitch that strays is now split at its farthest point whenever both parts are at least the shortest
  stitch, and a part longer than the longest stitch is split along the path. A point nearer than the
  shortest stitch to a needle is still passed over, and strays from the stitches by less than that. The
  golden files stay as they were.
- An SVG file's entities stay within the 64 MiB limit on the file with every reference expanded, however
  they are declared (review finding SVG-1, `SC-E0801`). The limit counted each name at its last
  declaration, where XML and the parser keep the first. A long value declared first, with a short one of
  the same name after it, let a 1 MiB file expand to gigabytes and run the reader out of memory. A name
  declared twice now counts at its longer value. Declarations are looked for only in the document type's
  internal subset (`<!DOCTYPE svg [ … ]>`), so one in a comment or in character data elsewhere neither
  shortens a value nor refuses the file.

### Golden files
- Changed `conformance/golden/pictures/dog-on-turf-6.pes`, `dog-on-turf-9.pes`, `dog-running-6.pes` and
  `dog-running-9.pes`, and `conformance/golden/testsheets/TS-13B.pes`, `TS-13C.pes`, `TS-13D.pes` and `TS-13E.pes`
  (M13.98, a move sewn only where its thread is hidden). Moves longer than 1 mm across fabric or another colour
  are jumps, each with its tie-off and tie-in. The dogs leave 42, 50, 33 and 43 jump threads where they left 35,
  45, 26 and 37. No move shows, where 5, 5, 5 and 4 did. The sheets' digitized halves jump 48, 16, 16
  and 18 times where they jumped 45, 13, 13 and 6, and sew 14,378, 9,973, 19,533 and 5,918 stitches where they
  sewed 14,353, 9,953, 19,509 and 5,822. Their sizes and thread changes are as they were. The pear, TS-13A and
  TS-13F don't change.
- Changed `conformance/golden/testsheets/TS-13C.pes` (M13.92, a line's column's pull compensation by its
  width). The face's lines in the digitized half sew a tenth of their width past their edges where they sewed
  0.4 mm: 9,953 stitches where 9,955, its thickest spot 3.93 fills with `crowded` where 3.92. Its size, thread
  changes and jumps are as they were.
- Changed `conformance/golden/testsheets/TS-13A.pes`, `TS-13B.pes`, `TS-13C.pes`, `TS-13D.pes` and
  `TS-13E.pes` (M13.73, the cap's knots by default). In the digitized half of each, the cap pulls in a
  column's points at tight turns and under later shapes below the warning's limit too. TS-13A sews 23,777
  stitches where it sewed 23,779, its area at 3.25 fills or more falls from 83.75 to 64.25 mm² and at 4 or
  more from 39.50 to 35.25. TS-13C's area at 3.25 or more falls from 23.50 to 18.25 mm², TS-13D's from 865.25
  to 864.25. TS-13B and TS-13E move a needle point each. Sizes, thread changes and jumps are as they were.
- Changed `conformance/golden/pictures/dog-on-turf-6.pes`, `dog-on-turf-9.pes`, `dog-running-6.pes` and
  `dog-running-9.pes` (M13.73, the cap's knots by default). Columns' points move in at tight turns and under
  later shapes. Each dog sews as many stitches, jumps and thread changes as before. The area at 3.25 fills or
  more falls from 23.00, 10.00, 13.25 and 28.25 mm² to 19.00, 6.25, 11.50 and 21.00.
- Added `conformance/golden/pictures/` (M13.66, the overlaps made cheaper): the machine files of the 4 traced
  dogs and the traced pear that `cargo xtask perf` counts, as main f1689168 writes them, 105 KB in all
  (`REQ-AUTO-206`). The perf job now compares each traced picture's file with its golden file byte for byte,
  as it compared the sheets'. The existing golden files stay as they were, and nothing sews differently.
- Changed `conformance/golden/testsheets/TS-13B.pes` (M13.63, each thread threaded once). Its digitized half
  threads each of its 4 threads once, the base layer's red first and the black words and lines last, after
  the panes, where black was threaded twice. The sheet sews 14,415 stitches, where it sewed 14,422, and is
  110.511 mm wide, where it was 110.594.
- Changed `conformance/golden/testsheets/TS-13C.pes` and `TS-13D.pes` (M13.59, shapes whose width swells and
  tapers). In TS-13C's digitized half, the star's 5 points stay in its fill. That half jumps 9 times, where
  it jumped 13. In TS-13D's, the white disc round the abutting
  emblem's star is filled whole under the star, where it sewed as one satin column round it. The sheets sew
  9,971 and 19,534 stitches, where they sewed 10,013 and 19,237. Their sizes, thread changes and the halves
  as drawn are as they were.
- Changed `conformance/golden/testsheets/TS-13C.pes` (M13.60, clean ends of satin columns). In the digitized
  half, the balloon string's lower end, which a curved edge cuts, sews square to the string up to its end.
  The sheet sews 10,013 stitches, where it sewed 10,012, and its size, thread changes and jumps are as they
  were.
- Changed `conformance/golden/testsheets/TS-13A.pes`, `TS-13B.pes`, `TS-13C.pes`, `TS-13D.pes` and
  `TS-13E.pes` (M13.58, smooth satin edges). In the digitized half of each, a satin column keeps its
  spacing on the inside of a bend and sews each stitch full length, and the cap pulls crowded points in
  only where a spot sews above 4 fills. The sheets sew 23,779, 14,425, 10,012, 19,237 and 5,822 stitches,
  where they sewed 23,880, 14,511, 10,235, 19,401 and 5,932. TS-13C measures 111.396856 mm across, where it
  measured 111.396978, and TS-13E 23.997681 × 108.394518 mm, where it measured 23.998748 × 108.393742:
  the ends of a few columns lie a little farther out. The halves as drawn are as they were.
- Changed `conformance/golden/testsheets/TS-13A.pes` (M13.61, a small detail on top). In the digitized
  half, the abutting badge's blue square, a ring round the gold disc 2.55 times as long outside as inside,
  is filled whole under the disc instead of sewn as one satin column round it. The sheet sews 23,880
  stitches, where it sewed 23,861, and its size, thread changes and jumps are as they were.
- Changed `conformance/golden/testsheets/TS-13B.pes` and `TS-13D.pes` (M13.37, traced letters sewn as
  strokes). In the digitized half of each, a part drawn in straight strokes sews a column along each
  stroke. TS-13B's letters and TS-13D's white frames now sew so. The sheets sew 14,543 and 19,458 stitches,
  where they sewed 14,509 and 20,233. TS-13B's digitized half jumps 51 times, where it jumped 49 times.
  TS-13D measures 89.8 × 100.4 mm, where it measured 89.0 × 100.0 mm: its white frames, sewn as columns,
  reach farther out than their fills did. TS-13B's size and both bottom
  halves are as they were.
- Changed `conformance/golden/testsheets/TS-13B.pes`, `TS-13C.pes` and `TS-13E.pes` (M13.36, a traced
  letter's counters and edges). In the digitized half of each, a column along a hole kept open has no pull
  compensation on that side, an even column moves its first crowded point no farther than its edge and
  0.1 mm, and a column that walks once starts at its start. The sheets sew 14,509, 10,334 and 5,939
  stitches, where they sewed 14,524, 10,350 and 5,961. TS-13B's digitized half jumps 49 times, where it
  jumped 47 times. Their sizes and the halves in paint order are as they were.
- Changed `conformance/golden/testsheets/TS-13A.pes`, `TS-13B.pes`, `TS-13C.pes`, `TS-13D.pes` and
  `TS-13E.pes` (M13.35, the cap on the thickest spot). In the digitized half of each, a satin column moves
  its crowded needle points in and one narrower than 2 mm walks its middle once. Everything locks in steps
  of 0.3 mm, and the last pass takes thread at spots above 4 fills. The sheets sew 23,896, 14,524, 10,350, 20,233
  and 5,961 stitches, where they sewed 23,908, 14,640, 10,390, 20,259 and 6,011. TS-13B's digitized half
  jumps 47 times, where it jumped 48 times. Their sizes and the halves in paint order are as they were.
- Changed `conformance/golden/testsheets/TS-13A.pes`, `TS-13B.pes`, `TS-13C.pes`, `TS-13D.pes` and
  `TS-13E.pes`, and added `TS-13F.pes` (M13.30, less thread where a design sews thick). The digitized half
  of each of the 5 sews narrower overlaps across its rows, one overlap under a shape, one base layer where
  it sewed 3, and fills where a satin column crowded its stitches. The sheets sew 23,908, 14,640, 10,390,
  20,259 and 6,011 stitches, where they sewed 26,105, 15,930, 11,486, 21,616 and 6,380. TS-13B is
  110.594 mm wide, 0.002 mm less. The halves in paint order sew as they
  did. TS-13F is new: the ladder of squares, 112 × 57 mm and 18,543 stitches.
- Changed `conformance/golden/testsheets/TS-13D.pes` and added `TS-13E.pes` (M13.31, one sheet split in
  2). TS-13D sews its 2 emblems without the 2 buttons, the stacked one 1 mm farther right, and TS-13E sews
  the buttons one above the other. Each half of each sheet is planned alone, so the order and the jumps between the emblems and
  the buttons are gone: the digitized halves leave 11 and 4 jump threads, where the one half left 17.
- Changed `conformance/golden/testsheets/TS-13B.pes` (M13.17, runs in place of jumps). One jump of its
  digitized half is a run under a shape sewn later. The half jumps 48 times, where it jumped 49 times. It
  leaves 43 jump threads on the PE800, where it left 44. The plan sews 15,930 stitches, 5 fewer, since
  the needle sews on into the run and out of it without a lock. TS-13A, TS-13C and TS-13D sew as they did.
- Changed `conformance/golden/testsheets/TS-13A.pes`, `TS-13C.pes` and `TS-13D.pes` (M13.22, fewer thread
  changes). The digitized half of each sews in the order that changes thread least, and starts in the
  base layer's thread: TS-13A's changes thread 2 times, where it changed 5 times, TS-13C's 4 and TS-13D's
  6 times, where they changed 5 and 8 times. The plans sew 25,731, 11,323 and 27,599 stitches. The
  digitized halves leave 18, 13 and 15 jump threads on the PE800, where they left 15, 12 and 13. TS-13B
  sews as it did.
- Changed the 4 sheets `conformance/golden/testsheets/TS-13A.pes` to `TS-13D.pes` (M13.16, a design covers
  the fabric). The digitized half of each sews a base layer first, and its neighbours overlap by
  1 mm. Its fills sew without an underlay of their own, and they turn from row to row in a stitch at the
  outline. The plans sew
  25,969, 15,768, 11,273 and 27,601 stitches. The digitized halves of TS-13A, C and D change thread once
  more, since the base layer sews in the thread that paints the most. The digitized half of TS-13B leaves
  44 jump threads on the PE800, 19 of them sewn down, where it left 37 and 16: the base layer has a piece
  under each letter wide enough for one.
- Changed `conformance/golden/testsheets/TS-13B.pes` (M13.15, a column's width measured inside its own
  outline). The digitized word 4 mm tall sews the 2 outer legs of its M as satin columns instead of triple
  runs: 0.81 mm wide on average, they are 1.05 mm wide inside their own outlines where the M's middle
  strokes meet them. The plan sews 14,460 stitches, 39 more, with 57 jumps and 56 trims as before, and its
  digitized half leaves 37 jump threads on the PE800, 16 of them sewn down, one more.
- Changed `conformance/golden/testsheets/TS-17B.pes` (M10.12). The sheet gains a third row of 3 linear
  gradients 40 mm square below its tartans. They sew in 7 colour blocks, a trim after each. The plan
  spans 130 × 130 mm and sews 45,390 stitches with 35 jumps, 7,395 and 7 more. The 5 tartans and the
  herringbone's first colour sew as before, 22.5 mm higher in the file, whose middle moved down with the
  new row. The herringbone's other 4 colours are routed otherwise, now that the gradients come after them.
- Changed `conformance/golden/testsheets/TS-13C.pes` (automatic digitizing, the end of a column along its
  cut). The digitized star's right-hand point now sews from its tip to its cut, ending beside the star's
  middle, as its line now ends at the triangles that touch the cut. Its underlay runs out to the tip first.
  The last 68 needle points of the file lie in another order, and 46 of them in other places. The plan sews
  10,311 stitches with 25 jumps, as before, and every other shape as before.
- Changed `conformance/golden/testsheets/TS-17C.pes` (M10.11). The sheet gains 5 guided ripples at its
  bottom, below M10.8's ripples, in their green after a trim. The plan spans 101.1 × 175 mm, and sews 5,425
  stitches, 310 more. What the sheet sewed before sews as before, each needle point within the 0.1 mm the
  file rounds to, since the sheet's middle moved.
- Added `conformance/golden/testsheets/TS-17B.pes` (M10.6), the tartans of the new fills' sheet that MC-12
  sews: 23 colour blocks, 28,658 stitches.
- Changed `conformance/golden/testsheets/TS-17C.pes` (M10.8). The sheet gains 3 ripple stitches at its
  bottom, below M10.15's crossing columns, in green after a second colour change. The plan spans 82 × 153 mm,
  and sews 5,115 stitches, 285 more. The letters, the network and the crossing columns sew as before, but
  for the last stitches of the right-hand post, which now end on its left rail, towards the ripples.
- Changed `conformance/golden/testsheets/TS-17A.pes` (M10.2). The sheet gains 2 rows after 2 more colour
  changes. Its green row sews squares of upright and dense upright crosses, then of double and Smyrna
  crosses, and its black row squares of half crosses and a square turned 30° with its grid. The plan spans
  114 × 114 mm, and sews 10,305 stitches, 5,006 more. The first 2 rows sew as before.
- Added `conformance/golden/testsheets/TS-17A.pes` (M10.1), the simple crosses of the cross stitch sheet
  that MC-12 sews: 5,299 stitches.
- Changed `conformance/golden/testsheets/TS-16.pes` (M8.13). The sheet gains 2 black lines locked at both ends
  with custom locks drawn as paths, which sew last, after a fifth colour change, above the rest once the sheet
  is turned. The plan spans 110 × 117.2 mm, and sews 4,979 stitches, 48 more. The first 5 parts sew as before.
- Changed `conformance/golden/testsheets/TS-16.pes` (M8.10). The sheet gains a clone of its red fill, turned
  45° right, which sews last, in red after a fourth colour change, below the fill once the sheet is turned.
  It starts and ends at the corners turned from the fill's. The plan spans 110 × 97.2 mm, and sews 4,931
  stitches, 1,905 more. The first 4 parts sew as before.
- Added `conformance/golden/testsheets/TS-11A.pes` (MC-6), the new strokes and satins' test sheet that MC-6
  sews: 4,632 stitches.
- Changed `conformance/golden/plans/patch.pes` and `patch.dst` (M8.4, `REQ-GEN-001`): the patch's red fill
  starts nearest its start marker, in its top-left corner. `SC-W0807` no longer names the marker. The
  patch sews 2,483 stitches, 17 more.
- Changed `conformance/golden/testsheets/TS-16.pes` (M8.9). The sheet is turned right about its origin. The
  plan spans 110 × 60 mm, and sews the same 3,026 stitches.
- Changed `conformance/golden/testsheets/TS-16.pes` (M8.8). The sheet's origin, on the blue column's top
  edge 10 mm in from its left end, goes to the hoop's centre, and a stop after the blue column moves the
  frame to the stop position first. The plan spans 60 × 110 mm, and sews the same 3,026 stitches.
- Changed `conformance/golden/testsheets/TS-16.pes` (M8.5). The sheet gains its clip part, which makes it
  40 × 100 mm, and sews 3,026 stitches, 930 more.
- Added `conformance/golden/testsheets/TS-16.pes` (M8.4), the first part of the Ink/Stitch file MC-11
  sews: 2,096 stitches.
- Changed `conformance/golden/testsheets/TS-11B.pes` (M7.9): the sheet gains a row of 3 circular fills
  under its contour fills, and grows to 125 × 166 mm. It sews 15,314 stitches, 4,703 more, and its contour
  fills sew as before.
- Added `conformance/golden/testsheets/TS-11C.pes` (M7.8), the meander fills' test sheet that MC-6 sews:
  5,880 stitches.
- Added `conformance/golden/testsheets/TS-11B.pes` (M7.7), the contour fills' test sheet that MC-6 sews:
  10,611 stitches.
- Changed `conformance/golden/testsheets/TS-13A.pes` and `TS-13B.pes` (`REQ-AUTO-023`, `REQ-AUTO-007`,
  `REQ-AUTO-016`): their digitized halves sew each picture as its layers are flattened. TS-13A's stacked
  badge sews only what shows of each colour, and the badges' red discs are digitized whole under the
  shapes in their holes. The gold discs 6 mm across in its row of badges are dots, filled. It sews 24,396
  stitches, 110 more. TS-13B sews 14,421, 2 more, from regions rebuilt beside a line. TS-13C's file is
  unchanged: its face is digitized whole under its eyes, and sews the same 10,311 stitches.
- Added `conformance/golden/testsheets/TS-13D.pes` (M13.12), the TS-13 sheet of pictures traced in layers
  that MC-8 sews: 26,816 stitches.
- Changed `conformance/golden/testsheets/TS-13B.pes` (`REQ-AUTO-015`, `REQ-AUTO-016`): its digitized letter A
  6 mm tall sews both legs as satin columns, 18 stitches more, 14,419 in all. Nothing else on the sheet, and
  nothing on TS-13A or TS-13C, changes.
- Changed `conformance/golden/testsheets/TS-13B.pes` (`REQ-AUTO-014`): its digitized T 4 mm tall sews both
  arms of its bar, 4 stitches more, 14,401 in all.
- Changed `conformance/golden/render/sampler-simple.png` and `sampler-realistic.png` (`REQ-RND-002`): a stop
  cuts the thread, so the stitch after the sampler's stop is drawn as travel after a cut. The test sheets'
  pictures in the docs show the jump threads the PE800 leaves, and cut at their stops.
- Added `conformance/golden/testsheets/TS-13A.pes`, `TS-13B.pes` and `TS-13C.pes` (M13.6), the TS-13 sheets
  that MC-8 sews: 24,286, 14,397 and 10,311 stitches.
- Changed `conformance/golden/render/sampler-simple.png`, `sampler-realistic.png` and `TS-01-realistic.png`
  (`REQ-RND-002`), and the 55 pictures in the docs that the renderer draws. tiny-skia 0.12 encodes PNG files
  with version 0.18 of the png crate, which writes them 4 to 6 times smaller. Every pixel is as it was: each
  file decodes to the pixels of the one it replaces. The golden previews are compared byte for byte, so
  they are written again with the new encoder.
- Changed `conformance/golden/testsheets/TS-08.pes` (`REQ-FILL-TAT-002`, `REQ-FILL-TAT-010`). In the
  square at 0° and 0.4 mm, the underlay's rows, 1.2 mm apart and added up, put one 1e-14 mm inside the
  square's far side, along it. That row is left out now, and the underlay takes another way through its
  rows. The first top row, 1e-14 mm inside the near side, runs along it now. The square sews 11 stitches
  more: TS-08 has 16,248, where it had 16,237. In the square at 0° and 0.3 mm a row moves by 3e-13 mm,
  and a tie-off stitch that lies halfway between 2 tenths of a millimetre rounds the other way. MC-4 sews
  TS-08, so its kit is built from this version or a later one. Its picture in the docs changes with it.
- Added `conformance/golden/plans/patch.pes` and `.dst` (M6.5), which the `vectorcraft-patch` case plans
  from `conformance/fixtures/vectorcraft/patch.vectorcraft`. The patch sews a fill, a satin column, a
  running stitch and a group's fill effect in 2,466 stitches and 4 threads. Its placement line is left
  out by its name, and its start marker isn't stitched.
- Changed `conformance/golden/testsheets/TS-03.pes`, `TS-04.pes`, `TS-05.pes`, `TS-06.pes` and
  `TS-07.pes`. Each is sewn in a new order, so that no jump thread lies under stitching sewn after it.
  TS-04's half stitch is on first stitches of 1, 1.5 and 2.5 mm (623 stitches, where there were 600), and
  the others keep their stitches, in a new order and direction. MC-2, MC-3 and MC-4 sew these sheets, so
  their kits are built from this version or a later one.
- Changed `conformance/golden/testsheets/TS-08.pes` and `TS-09.pes` (ROW-4): rows end exactly on the
  sides of the squares and of the rectangle now, a unit in the last place from where they ended. Many
  needle points of these sheets lie halfway between 2 tenths of a millimetre, so some round the other way:
  673 stitches of TS-08 and 1,350 of TS-09 move by 0.1 mm. Their stitch counts stay as they were, and
  their pictures in the docs change with them.
- Changed `conformance/golden/testsheets/TS-09.pes`. Its bottom copy has 2 gap-filling rows, and a
  stretch of its rows beside the square hole now ends as Ink/Stitch's gap fill ends one. 2 gap-fill rows
  are sewn there, 9 stitches more (7,788 to 7,797). MC-4 sews TS-09, so its kit is built from this
  version or a later one.
- Changed `conformance/golden/plans/strokes.pes` and `.dst` (step 13 of the review's fixes). The
  fixture's ring is drawn in inkex's 2 arcs, and the design, centred by its stitches, is 4 micrometres
  narrower. Its fill's travel is spread evenly where it strayed, and the plan has a stitch fewer (557 to
  556).
- Changed `conformance/golden/testsheets/TS-03.pes`: its circles at a tolerance of 0.1 mm and 0.2 mm are
  sewn in even stitches, 23 and 19 where they were 25 each (588 stitches, where there were 596).
- Changed `conformance/golden/testsheets/TS-08.pes` and `TS-09.pes`: the travel between rows is spread
  evenly where it strayed. TS-08's square at 0° and 0.4 mm has a stitch fewer, its square at 90° and
  0.6 mm moves stitches, and TS-09's travel moves in all 3 copies.
- Changed `conformance/golden/testsheets/TS-07.pes` and `TS-09.pes` (REG-3): a fill's points lie on the
  grid now, a hair from where they were. These sheets' rows lie at multiples of 0.25 mm, so many of their
  needle points lie halfway between 2 tenths of a millimetre, where a change in the last bits changes
  which way they round, and some round the other way now: 0.1 mm. Near the edges of TS-07's circles, where its rows
  meet the edge at a slant, the travel between rows takes a point more or less in places, 5 stitches more
  of 13,522. Their pictures in the docs change with them.
- Changed `conformance/golden/testsheets/TS-02.pes` and `TS-02B.pes` (9 jumps each), `TS-09.pes` (3),
  `conformance/golden/plans/strokes.pes` (5), and `conformance/golden/formats/every-command.pes` (1) and
  `long-jumps.pes` (3): those jumps are trim-flagged now, as pystitch flags them (`REQ-FMT-010`). Only
  their flag bits change, from `0x10` to `0x20`. The DST files stay as they were.
- Changed `conformance/golden/plans/strokes.pes` and `.dst` (M5.6). Each rectangle of the `strokes`
  fixture's fill sews its underlay first: upright rows 0.75 mm apart, square to the fill's flat rows, in
  stitches of 4 mm, from its point nearest the needle and back, where its top rows then start. The plan
  has 128 stitches more (427 to 555).
- Changed `conformance/golden/plans/strokes.pes` and `.dst` (M5.5). In each rectangle of the `strokes`
  fixture's fill the needle now goes from a top corner down to the far side under the rows instead of
  along the outline. The fill sews 2 stitches more.
- Changed `conformance/golden/plans/strokes.pes` and `.dst` (M5.4): the `strokes` fixture's fill is sewn
  now. The fixture draws it as 2 rectangles, to sew a fill in parts end to end.
- Changed `conformance/golden/testsheets/TS-02.pes`, `TS-02B.pes`, `TS-10A.pes`, `TS-10B.pes` and
  `TS-10C.pes`: the sheets redrawn for the PE800's hoops (ADR 0013).
- Added `conformance/golden/testsheets/TS-02B.pes`, `TS-03.pes` and `TS-04.pes`: the exact files MC-2
  sews. The pyembroidery oracle reads them.
- Added `conformance/golden/plans/strokes.pes` and `.dst`: the `strokes` fixture planned for the
  Brother, the first golden files from an SVG design rather than from a plan drawn in code.
- Added `conformance/golden/formats/long-jumps.pes` and `.dst`: untrimmed jumps of two and three DST
  records, from the start, between stitches and after a thread change. DST machines cut before the one
  between stitches only; the pyembroidery oracle reads both files.
- Added `conformance/golden/render/`: previews of a sampler design (simple and realistic) and of TS-01
  (realistic). They pin how previews look; a change to them is a change users will see.
- Added `conformance/golden/formats/` (canonical plans `every-command` and `one-stitch`, PES and DST)
  and `conformance/golden/testsheets/` (the exact MC-1 files: TS-01 PES and DST, TS-02, TS-10A/B/C PES).
- M0 bootstrap: design documents, roadmap and machine-testing protocol; layered workspace with
  `stitchcraft-core` foundations (millimetre units, deterministic math, SplitMix64); `cargo xtask` gates
  (`ci`, `layers`, `docs --check`, `conformance --check`, `cleanroom`, `unsafe-audit`, `filesize`,
  `wasm`); GitHub Actions for CI, docs, VectorCraft compatibility discovery and nightly checks.
