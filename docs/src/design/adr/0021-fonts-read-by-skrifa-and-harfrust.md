# ADR-0021: Font files are read by skrifa and shaped by harfrust, and the fonts they are tested on are pinned file by file

<!-- The status line, a label and its value, which the ADR index is checked against. -->
<!-- vale ai-tells.ColonUsage = NO -->
**Status:** Accepted · 2026-11-30, after spike M15.1 · amends decision 6 of [ADR-0020](0020-fonts-from-a-repository-of-their-own.md)
<!-- vale ai-tells.ColonUsage = YES -->

## Context

M15 sews text in an ordinary TrueType or OpenType font: it reads each glyph's outline and digitizes it
([fonts](../fonts.md#font-files)). Step M15.1 chooses the crates that read font files and turn text into placed glyphs, and
pins the fonts the next steps are measured on. The roadmap names 2 pairs: skrifa with harfrust, which
VectorCraft's text uses, and ttf-parser with rustybuzz. The owner asked on 2026-11-29 whether StitchCraft
can sew lettering in the fonts of [storytold/craft-fonts](https://github.com/storytold/craft-fonts), the open
fonts VectorCraft's users have. Those fonts join the corpus too.

What was measured on 2026-11-30, in a workspace of its own outside the repository, which isn't kept:

- **The code each pair needs** to read a font, shape the line `Lakeside AVA Camp, 0123456789.` with the
  font's default features, kerning among them, and outline its 30 glyphs unhinted in font units. It was built
  for `wasm32-unknown-unknown` with this repository's release profile (thin link-time optimization, 1
  codegen unit), stripped, beside an empty module for the module's own size.
- **Instructions** counted by wasmi 2.0.4 with the fuel costs of VectorCraft's host: a unit for each
  instruction and for each 64 bytes a bulk instruction copies, as step M13.72 counted the plug-in's
  exports. Rust 1.97 built the modules here, and CI's 1.99 may count a few percent otherwise.
- **The fonts**: 5 of craft-fonts' Latin set from the corpus below (Roboto and Montserrat, variable, and
  Liberation Sans, Lato and Source Serif 4), and a font of 6 letters built in code. Source Serif 4 is one of
  the 2 test fonts the owner allowed.
- **`cargo deny check`** 0.20.2, the version CI pins, with this repository's `deny.toml`, on each pair alone.
- **Hostile input**, natively at opt-level 2. 13 fonts were built in code with one table wrong in each. Each
  of the 5 font files was cut at 556 lengths, and 2,000 copies of each had 1 to 16 bytes changed at random
  by a fixed seed. That makes about 13,000 fonts for each pair, and each call ran under `catch_unwind` to
  count panics.

The investigation of 2026-11-29 found that today's automatic digitizing sews legible lettering from the
outlines of craft-fonts' sans faces at capitals 12 mm tall and more. Its findings led to the changes of M15.3 and M15.7 in the roadmap.

## Decision

### 1. The crates

1. **skrifa 0.50 and harfrust 0.16**, which read the font through one read-fonts, 0.47. M15.2's crate,
   `stitchcraft-outlines`, depends on them, and no other crate does. Tests build their fonts in code with
   write-fonts 0.56, which reads through the same read-fonts.
2. **One `Font` for shaping and for outlines.** skrifa 0.50 gives read-fonts' `Font`, which harfrust's
   `ShaperFont` shapes with and whose `outline_glyphs` draws each glyph. A font's tables are read once, and an
   instance of a variable font is one value, set by axis values or by a named instance, which both use.
   `stitchcraft-outlines` hands the font its bytes as an owned buffer.
3. **VectorCraft's versions.** VectorCraft 0.24 uses skrifa 0.47 and harfrust 0.13.3, which read through 2
   versions of read-fonts. StitchCraft takes the newest pair that shares one read-fonts. Both pairs placed
   every glyph of the 5 fonts alike, and harfrust 0.13 wasn't measured. M15.13 checks a line against the
   one VectorCraft shows, and the versions move on to VectorCraft's once those share one read-fonts.
4. **How it fails.** skrifa reads a table only when it is used. A font cut short or damaged still opens,
   and its broken glyphs have no outline or fail to draw. So `stitchcraft-outlines` checks each glyph and
   names a glyph that can't be drawn with a coded warning, never leaving it out unsaid. None of the crates'
   loops charges StitchCraft's budget. M15.2 charges a unit for each glyph and each outline command, and caps
   the font file's size, the text's length and a glyph's commands.

### 2. What decided it

| Measure | skrifa 0.50 and harfrust 0.16 | ttf-parser 0.25 and rustybuzz 0.20 |
|---|---|---|
| Instructions to read a font, of the 5 | 58,000 to 76,000 | 381,000 to 761,000 |
| Instructions to read, shape and outline the line, at the default | Roboto 2.44 M, Liberation Sans 1.46 M, Lato 6.37 M, Source Serif 4 2.33 M, Montserrat 2.80 M | Roboto 3.90 M, Liberation Sans 2.74 M, Lato 4.27 M, Source Serif 4 3.95 M, Montserrat 4.04 M |
| The same at `wght` 700 | Roboto 2.88 M, Montserrat 3.36 M | Roboto 4.66 M, Montserrat 5.37 M |
| The font built in code, 11 glyphs | 457,000 | 413,000 |
| Size the pair adds to a module | 1,099,041 bytes | 712,109 bytes |
| `cargo deny check` | passes: advisories, bans, licences and sources | fails: both crates are unmaintained, [RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192) (ttf-parser) and [RUSTSEC-2026-0206](https://rustsec.org/advisories/RUSTSEC-2026-0206) (rustybuzz) |
| Crates added to `Cargo.lock` | 11, with no version held twice | 7, and no crate in 2 versions |
| Build for `wasm32-unknown-unknown` | builds | builds |
| `unsafe` | `forbid(unsafe_code)` in skrifa, read-fonts and harfrust. font-types has 4 lines of it, for bytemuck | `forbid(unsafe_code)` in ttf-parser. rustybuzz has 14 lines of it, all for bytemuck |
| Determinism | a search of the crates' code found clocks, randomness and hash maps only in tests and in code StitchCraft doesn't call. The wasm module and the native build gave the same digest of every line | the same |
| Truncated and hostile fonts | no panic. A file opens unless its table directory is unreadable, and a broken glyph's draw says why | no panic. 301 of the 556 cut lengths are refused as the font opens, and ttf-parser can't tell a glyph it can't read from an empty one |
| Variable fonts | axis values and named instances, Roboto's 18 among them | axis values. ttf-parser gives the axes only, and reading the instances that `fvar` lists took about 20 lines of StitchCraft's own |
| Collections | each font of a collection built in code, by its index | the same |

The line costs 3 to 13 % of the 50 million instructions VectorCraft gives a live effect. Both pairs placed the
same glyphs at the same advances and offsets in every font, with kerning and without. At the default the
outlines enclose the same areas within 0.1 % and the same boxes. At `wght` 700 and at Roboto's named
instances their points differ by less than 1 font unit, about 0.01 mm at capitals 8 mm tall: skrifa rounds a varied
point to a whole unit, and ttf-parser keeps the fraction. Lato's line costs skrifa and harfrust more than the
other pair. Why wasn't looked into: M15.2's crate gets a performance record of its own.

The picture shows the chosen pair at work on the font built in code, its glyphs placed without the font's
kerning and with it.

<!-- shot: kerned-word -->
![The words LAVA VALLEY twice, in plain capitals 12 mm tall made of straight strokes, with a triangular counter in each A. Above, in grey, each letter stands at its advance, and wide gaps open between A and V and between V and A. Below, in blue, the same glyphs with the font's kerning: each V and A move 1.5 mm closer, so the line is 4.6 mm shorter.](../../images/generated/kerned-word.png)
<!-- /shot -->

The picture is drawn from that font, and not from a fetched one, so that no gate needs the network and no
outline of anyone else's font is committed.

### 3. The corpus of font files

1. **2 pins beside `conformance/inkstitch/fonts.toml`.** `source-fonts.toml` names the 28 OFL families on
   Google Fonts that 38 of Ink/Stitch's fonts were digitized from, by the links to fonts.google.com in those
   fonts' files at `c7e3a05`. Each family names the Ink/Stitch fonts made from it, and each of its 45 font
   files and its `OFL.txt` has a SHA-256, at a commit of google/fonts. `craft-fonts.toml` names a commit of
   craft-fonts and the SHA-256 of its `fonts/latin-manifest.txt`, which lists 52 files of 17 families and
   gives each file's SHA-256.
2. **Fetched file by file** by `cargo xtask corpus --font-files`, from GitHub's raw files at the commit,
   into the corpus cache outside the repository: google/fonts holds thousands of families, and most of
   craft-fonts is its CJK fonts. The manifest is checked first, and each file before it is kept
   (`REQ-FONT-025`). A file whose sum differs isn't kept, and the fetch fails with `SC-E1120`. Without the
   network the fetch removes what it began and says it skipped, and in CI that fails (`REQ-FONT-026`). A case that
   needs a font skips without it and says so.
3. **Test fonts.** Source Sans 3 and Source Serif 4, Adobe's fonts under the OFL, are in the manifest. The
   owner allowed them as test fonts on 2026-11-29, and `craft-fonts.toml` lists them under `test-only`: tests
   and measures may read them, and nothing ported from them is released.
4. **In CI** the `font files` workflow fetches and checks both pins every night and on a pull request that
   changes the pins or the fetch. The 125 files take about 39 MB, which the Actions cache keeps under the pins'
   hash. Every other job leaves them alone until a step's cases need them.

### 4. craft-fonts for users

`stitch` finds craft-fonts' fonts as VectorCraft's build finds them. `CRAFT_FONTS_DIR` names a checkout of
craft-fonts, and `stitch` reads its `fonts/manifest.txt`, and `fonts/latin-manifest.txt` by choice. It checks a
file against the manifest's SHA-256 before it reads the file, and `SC-E1120` names one that differs. A font is
found by its family and style. craft-fonts is never a Cargo dependency: StitchCraft builds and tests without
it. M15.12 and M15.13 build this, and the plug-in, which can't read files, waits for VectorCraft to give it
type as outlines (P9 of the [ABI v2 RFC](../rfc-vectorcraft-abi-v2.md#p9-type-as-glyph-outlines)).
Docs pictures of real fonts use craft-fonts' fonts and never a font installed on the computer, as craft-fonts'
rules ask.

### 5. Reserved Font Names

A font ported into an embroidery font (M15.11) is a Modified Version under the OFL and doesn't use the font's
Reserved Font Names ([licences of ported fonts](../fonts.md#licences-of-ported-fonts)). In craft-fonts' Latin
set they are Carlito, Lato, Liberation (with Arimo, Tinos and Cousine), Merriweather, Playfair Display and
Source. Inter, Roboto, Open Sans, Montserrat, Nunito Sans, Poppins and Caladea have none. In the Google
families, by a search of each fetched `OFL.txt` for "Reserved Font Name", 15 of the 28 have them, from
Abril and Baumans to Shojumaru and Spicy Rice. M15.11 reads the names from the font's own licence file.

### 6. ADR-0020

Decision 6 of ADR-0020 said that every CI job that runs `cargo xtask ci` fetches the corpus. That is still so
for Ink/Stitch's fonts, and the font files of decision 3 above are fetched by their own workflow. The rest of
ADR-0020 stands: no font file is committed, tests build their fonts in code, and embroidery fonts, ported ones
included, live in `KaboomFox/stitchcraft-fonts`. craft-fonts' rules ask that new fonts go to craft-fonts.
Ported embroidery fonts are folders of designs, not font files, which ADR-0020 kept out of craft-fonts, so the
owner decides when M15.11 comes whether its fonts may go there.

## Consequences

- M15.2 adds `stitchcraft-outlines` on skrifa and harfrust, with a fuzz target and a case that reads every
  file of the corpus. It names a variable font's Regular instance when it has one, since Montserrat's default
  is its Thin and Nunito Sans' is ExtraLight.
- The cases of M15.3 and after read the corpus's fonts, and skip without them.
- `SC-E1120` joins the codes of fonts and lettering.

## Alternatives considered

- **ttf-parser and rustybuzz.** Rejected: both are unmaintained by their authors' own word, which
  `deny.toml` turns into a failure, and reading a font costs 5 to 10 times as many instructions. The pair
  adds 0.39 MB less to a module, and the font built in code cost it 10 % less.
- **VectorCraft's exact versions,** skrifa 0.47 and harfrust 0.13.3. Rejected: 2 versions of read-fonts, each
  read separately, and the font read once for shaping and again for outlines.
- **Each repository fetched whole,** as Ink/Stitch's fonts are. Rejected: google/fonts is far larger than
  the 28 families, and most of craft-fonts is CJK fonts that M15 doesn't read yet.
- **The fonts committed, or a subset of them.** Rejected by ADR-0001's decision 4 and ADR-0020, and by
  craft-fonts' rule that the apps' fonts are kept there.
