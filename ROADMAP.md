# Roadmap status

This file says where the project stands. Every step, with what it does and when it is done, is in
[docs/src/plan/roadmap.md](docs/src/plan/roadmap.md). The pull request that completes a step updates both.

## Where we are (2026-12-22)

The plug-ins for VectorCraft are a
[download](https://kaboomfox.github.io/stitchcraft/dev/user/install.html#the-vectorcraft-plug-ins). You build the `stitch`
command from source, or try StitchCraft in the [browser demo](https://kaboomfox.github.io/stitchcraft/dev/browser-demo.html).

**What works today**

- `stitch plan` turns an SVG file or a VectorCraft document into a machine file, in all 17 of Ink/Stitch's
  stitch types. An Ink/Stitch file sews with its own settings, commands, clips and clones.
- Automatic digitizing chooses the stitches of a drawing or a traced picture, and the order they sew in. It
  covers the fabric under the shapes and limits how thick the thread lies. Letters and narrow parts sew as rows of fill.
- Lettering sews text in embroidery fonts of Ink/Stitch's format, and in TrueType and OpenType font files.
- In VectorCraft, plug-ins preview the stitches and export the machine file. The browser demo has them too.
- `stitch` also inspects, draws and converts PES, PEC and DST files that other programs wrote.

**What is being worked on**

- How well automatic digitizing sews: the corners of outlines, small letters, and the threads left to cut
  by hand (M13 and M15).

**What comes next**

- The sew-outs. The test sheets of 8 of the 12 machine checkpoints are ready to sew, and no checkpoint is
  closed yet. A milestone with a checkpoint closes when its sew-out report is in.
- The rest of M13, M14 and M15, then more machine formats and thread lists (M11), then release 1.0 (M12).

**What isn't there yet**

- Machine files other than PES and DST. EXP, JEF, VP3, XXX and U01 are planned (M11).
- Machines other than one. The 3 built-in profiles are the 3 hoops of the Brother PE800, and you can't
  describe a machine of your own.
- Thread lists other than one. Threads are matched to the Brother palette that PES files use.
- Proof on fabric. The defaults come from Ink/Stitch and from measured plans. MC-1 has shown how the
  reference machine cuts its threads, and the other questions wait for sew-outs.
- A download of the `stitch` command.

## Milestones

The order is the order of work. MC is a machine checkpoint, a set of test sheets to sew
([machine testing](docs/src/plan/machine-testing.md)).

| Milestone | Scope | Status | Done | Open | Checkpoint |
|---|---|---|---|---|---|
| M0 | Foundations and guardrails | 🟡 | The repository, its gates in CI, the docs site and the list of what no case checks | The code-of-conduct contact (M0.5) and 3 more checks on the test suite itself (M0.14 to M0.16) | none |
| M1 | Stitch plan, Brother profile, PES and DST writers, test sheets | 🟡 | Every step | MC-1's report | MC-1, ready to sew |
| M2 | Readers, previews, fuzzing | 🟡 | PES, PEC and DST read back, previews, `stitch inspect` with its quality facts | A command line and a server for agents, a stitch-by-stitch playback, a steadier thickness measure (M2.10 to M2.17) | none |
| M3 | Running stitch, plan assembly, SVG input | 🟡 | Every step | MC-2's report | MC-2, ready to sew |
| M4 | Satin column | 🟡 | Every step | MC-3's report | MC-3, ready to sew |
| M5 | Tatami fill | 🟡 | Every step | MC-4's report | MC-4, ready to sew |
| M6 | VectorCraft plug-ins, export from `.vectorcraft`, compatibility gate | 🟡 | The effects, filters and exporters, the browser demo, and daily tests against VectorCraft | A large fill's rows in the editor, the demo on the newest VectorCraft, empty dialog sections (M6.19 to M6.21) | MC-5 |
| M7 | Zigzag, E- and S-stitches, contour, meander and circular fills | 🟡 | Every step | MC-6's report | MC-6, ready to sew |
| M13 | Image to embroidery | 🟡 | Traced pictures and drawings digitized without settings, in VectorCraft and with `stitch plan`; a photo in 8 threads of its own and its subject cut out; marks and guides a person draws; a limit on thickness | Corners of outlines, lines that meet, hidden moves, the margins for each fabric, and the values that MC-8 sets | MC-8, ready to sew |
| M8 | Ink/Stitch files sewn with their settings, compared with Ink/Stitch every night | 🟡 | Every step before 1.0 but M8.16 | A fade sewn in a few bands (M8.16). MC-11's report. Opening Ink/Stitch files in VectorCraft (M8.12) comes after 1.0 | MC-11, ready to sew |
| M10 | Cross stitch, tartan, guided and gradient fills, ripples, routing tools, underlays first | 🟡 | Every step | MC-12's report | MC-12, ready to sew |
| M14 | Lettering in embroidery fonts, and text in pictures | 🟡 | Text in a line, along a path, in VectorCraft and in place of traced letters | Text in pictures found without a marker (M14.6), bold letters under 12.5 mm (M14.9), the sheet TS-14 | MC-9 |
| M15 | Lettering from TrueType and OpenType fonts | 🟡 | Text in a font file, sample sheets, small letters as rows, moves routed inside a letter | Dots, script fonts, text on a path, the heights a font sews at, use in VectorCraft (M15.5, M15.9 to M15.14) | MC-10 |
| M16 | A simple app for people who don't get on well with computers | 🟡 | The app, with an installer for macOS and one for Windows | Certificates for the installers, 3 people trying the app | none |
| M17 | By hand and by agent in VectorCraft, next to what other programs offer | 🟡 | The plug-ins packed for download, not public yet | One server for an agent, with tools for the open design, and 8 more steps | none |
| M11 | EXP, JEF, VP3, XXX and U01 files, thread catalogues | ⚪ | Nothing yet | All of it | none |
| M12 | Release 1.0: performance, docs audit, translations, packages | ⚪ | Nothing yet | All of it | MC-7 |
| M9 | Plug-in features proposed to VectorCraft | ⚪ | Nothing yet | Comes last, after 1.0 | none |

Legend: ⚪ not started · 🟡 in progress · 🟢 done, with its checkpoint's report. No milestone is 🟢 yet.
