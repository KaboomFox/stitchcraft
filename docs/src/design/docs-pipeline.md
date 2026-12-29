# Documentation pipeline

The bar: **documentation that cannot silently drift from the code.** Hand-made screenshots, parameter
lists kept apart from the code and an unversioned site all go stale without anyone noticing. Ours are
generated where they can be, tested where they cannot, and regenerated on every pull request.

<!-- shot: badge -->
![A red star inside a blue ring, as the badge will sew](../images/generated/badge.png)
<!-- /shot -->

*A picture the pipeline makes, from `docs/fixtures/badge.svg`.*

## Structure

The site is an [mdBook](https://rust-lang.github.io/mdBook/) in `docs/`, organised by the
[Diátaxis](https://diataxis.fr/) framework so each page has one job:

| Section | Job | Examples |
|---|---|---|
| Tutorials | Learn by doing, start to finish | "Your first sew-out on a Brother", "A patch in VectorCraft" |
| How-to guides | Solve one task | "Stop a fill from puckering", "Export for a different machine" |
| Reference | Look things up (mostly generated) | parameters, diagnostics, CLI, machine profiles, formats, compatibility |
| Explanation | Understand why | embroidery basics, pull and push, underlay, how routing works |
| Design / Plan / Contributing | Build StitchCraft | this page, the roadmap, playbooks |

The `print.html` page mdBook builds is the printable manual, and mdBook's built-in search covers
everything.

## Sources of truth → generated pages

| Source (code or data) | Generated page(s) | Generator |
|---|---|---|
| Parameter registry | one page per stitch type with every parameter, its range, default, units and Ink/Stitch name; JSON Schema | `cargo xtask docs` |
| Diagnostics registry | diagnostics index, one page per code | `cargo xtask docs` |
| `clap` CLI definition | CLI reference | `cargo xtask docs` |
| Machine profiles | machine profile reference | `cargo xtask docs` |
| Format modules (limits, commands) | format reference | `cargo xtask docs` |
| `conformance/inkstitch-params.toml` + registry | [compatibility contract](inkstitch-compat-contract.md) with status | `cargo xtask docs` |
| Compatibility runs | supported VectorCraft versions | `cargo xtask compat report` (M6.6) |
| Automatic digitizing's rules and styles (`auto::rules`' `RULES` and `PRESETS`) | [automatic digitizing's rules](../user/reference/auto-rules.md) | `cargo xtask docs` |
| The font reader's keys (`stitchcraft_svg::font::KEYS`) | [font settings](../user/reference/font-settings.md) | `cargo xtask docs` |
| The test sheets and their stitch shots | [test sheets](../user/reference/test-sheets.md) | `cargo xtask docs` |
| `docs/examples.toml`, run with `stitch` | each example's output, `docs/src/user/reference/generated/<id>.txt` | `cargo xtask docs` |

Generated pages are committed (reviewers see user-facing changes in the diff) and marked with a header
comment; `cargo xtask docs --check` regenerates them in memory and fails if anything differs, or if a
file in a generated directory has lost its generator. The header is for people. The checks know
a generated page by the generator that writes it, so a page that only says it is generated is checked as
one written by hand. The conformance report is not a page of the book: `cargo xtask conformance` writes it
to `target/conformance/`, and CI shows it in the job summary.

## Images: six kinds, each reproducible

Every image in the docs is declared in `docs/shots.toml` with an id, a kind and how to make it. Pages
reference `images/generated/<id>.png`, or a photo in `images/photos/`. An image at any other path fails the
docs check, whatever its file name.

| Kind | Made by | Compared by | Notes |
|---|---|---|---|
| `stitch` | `stitchcraft-render` ([rendering](rendering.md)) from a test sheet, or from a design the engine plans, an SVG file or a VectorCraft document | **exact bytes** (rendering is deterministic) | Stitch-type illustrations, parameter comparisons, diagnostics examples. `fabric = "#000000"` draws one on fabric of that colour instead of the style's own (`REQ-RND-003`) |
| `picture` | xtask (`xtask/src/shots/picture.rs`) fills a design's areas flat in their colours. It draws a PNG file on white too, and the pear's photo in code | **exact bytes** | The pictures [automatic digitizing](../user/stitches/automatic.md) starts from |
| `likeness` | xtask (`xtask/src/likeness.rs`): a `drawing` of the [likeness gate](likeness-gate.md) as drawn, as sewn and with its faults marked | **exact bytes** | What the gate's picture of a failed drawing looks like |
| `vectorcraft-render` | `vectorcraft-cli` of the pinned stable release, with the plug-in's modules installed: the canvas after the shot's `steps`, exported as PNG at `scale` pixels per point | perceptual tolerance (≤ 0.2 % of pixels differing by more than 8/255 in a channel, and ≤ 8 of them in any square of 16 pixels a side) | How the previews look in VectorCraft's canvas, without its window |
| `vectorcraft-ui` | VectorCraft's window, of the same release, with the document `vectorcraft-cli` drew. The shot's menu path and the family's row are pressed through the accessibility tree, and the screenshot is cropped to the menus, the dialog or the panel | the same tolerance | Menus and dialogs, in a desktop without a screen ([VectorCraft's window in CI](#vectorcrafts-window-in-ci)) |
| `photo` | a person, of a real sew-out | presence + metadata record (machine, fabric, commit, checkpoint) | Never regenerated; listed with their sew-out report |

A shot declaration:

```toml
[[shot]]
id = "running-length"
kind = "stitch"
fixture = "docs/fixtures/wave.svg"   # planned by the engine for the reference machine, as `stitch plan` plans it
style = "simple"
scale = 8.0                          # pixels per millimetre
alt = "A wave in running stitch"
panels = [
  { caption = "1.5 mm", params = { running_stitch_length_mm = "1.5" } },
  { caption = "4 mm", params = { running_stitch_length_mm = "4" } },
]
```

Each panel sets its parameters on every element of the design and becomes one image, `running-length-1.png`
and so on. A test sheet is drawn as it is, so a shot of one has no panels. The plan may report only the codes the shot lists in `allow`, and a shot fails on any other:
a picture never shows a design that the engine changed without the page saying so. The `alt` text is
mandatory (accessibility), and the docs check fails on images without it.

A `stitch` shot can draw what a picture of the sewn design alone can't show. Each of these keys is off
unless the shot sets it:

- `guides = true` draws the lines of the design that aren't sewn, under the stitches. A reader then sees
  what the stitches follow. The lines are the elements' outlines, guide lines and anchor lines, with the
  design's automatic guides (`REQ-RND-005`). `ripple-guide-drawn` uses it.
- `cut_jumps = true` draws the design as it looks once the person has cut its jump threads. The
  reference machine cuts none of them. A realistic picture shows every one, and on a small picture they
  hide what the text is about. The shot's alt text must say "jump threads cut": `cargo xtask shots` fails
  on one that doesn't, and `cargo xtask docs --check` does too. No picture lets a reader think the machine
  cuts them. `auto-rules-cut` uses it.
- `key = true` draws a key under a picture in the thickness style (`REQ-RND-006`). `auto-rules-thickness`
  uses it.

A picture shot shows a picture before it is digitized:

```toml
[[shot]]
id = "auto-pear-traced"
kind = "picture"
fixture = "docs/fixtures/traced-pear.vectorcraft"   # its areas, filled flat in their threads' colours
scale = 3.5                                          # pixels per millimetre
alt = "The pear photo traced in 4 of the machine's threads…"
```

With a `fixture`, each area of the design is filled in its thread's colour, the lowest first, as a drawing
program shows it. The areas are filled 4 times larger without anti-aliasing, and each block of 4 × 4 pixels
is then averaged into one, so that the white under 2 areas doesn't show along the edge they share. A
`fixture` that is a PNG file is drawn at its own pixels, on white, as a drawing program shows a picture with
a transparent background. The owner's dog, cut out of her photo, is drawn so. With
`picture = "pear"` in place of a `fixture`, the picture is a photo xtask draws in code, with soft shading and
a little grain, so that the docs show a photo with no licence to keep. VectorCraft traced that photo once
into `docs/fixtures/traced-pear.vectorcraft`, which the shots plan without VectorCraft. A test keeps the hash
of the photo it traced, and fails once the photo changes, until it is traced again.

A VectorCraft shot draws its document with VectorCraft's own commands, as a Level B scenario does
([compatibility gate](compatibility-gate.md)), in points:

```toml
[[shot]]
id = "vectorcraft-fill-dialog"
kind = "vectorcraft-ui"
plugins = ["stroke", "satin", "fill"]   # the modules VectorCraft installs
steps = [
  { cmd = "file.new", params = { width = 144, height = 144 } },
  { cmd = "shape.ellipse", params = { x = 12, y = 12, width = 120, height = 120 } },
]
menu = ["Effect", "Plug-ins"]           # the menu bar's title, then rows
dialog = "fill"                         # the picture shows that family's dialog
alt = "The StitchCraft Fill dialog in VectorCraft…"
```

`cargo xtask shots --vectorcraft` makes these shots. `vectorcraft-cli` runs the steps and ends the run
with a drawing, which runs the live effects. Each module is asked for its last error after it, and a shot
with one fails. VectorCraft keeps a module's last error only until its next success: a shot applies each
stitch family once at most, and one that applies a family twice is an error. A render shot's picture is
that drawing. A UI shot opens the document in VectorCraft's window and needs a `menu`, and with a
`dialog` the picture shows the dialog of that family's effect.

A UI shot can show a panel instead, `panel = "Layers"`, which its menu path Window, Layers shows. The
picture is the dock column right of the canvas, at its default width, which is what a person gets.
`commands` run in the window first, over its control channel, for what a person does with a click that the
accessibility tree doesn't reach: `ui.layersExpand` opens the rows inside the layers, as their triangles
do. The probe then checks what the panel says, beside its pixels. In the tree, each row's text is its
shape's whole name as the engine's `names` gives it. A name cut short fails the shot. VectorCraft paints a row's
name without a node of its own in the tree, as read in its source at `3f8d7a0`. When the tree doesn't
hold the rows' text, the record says so and the picture is kept.

A shot's document can be a traced picture. `stitch` holds `stitch plan`'s arguments, with a picture of the
repository and `--traced FILE`. The pinned command line traces the picture as a person's would, and the
shot's run opens the traced document with its shapes' names, and then draws its `steps` on it. The
`vectorcraft-layers-names` shot traces the pear so, from its picture in 4 flat colours, and shows its names in the Layers panel.

A render shot can keep its document as a file of the repository, `document`, for the pages that sew it:
the tutorial's patch is sewn from `docs/fixtures/round-patch.vectorcraft`, which VectorCraft draws from
the shot's steps. The generator writes the file while the committed one sews otherwise than the drawing,
and `--check` fails then. Another release may save the same drawing otherwise: the file stays while it
sews the same.

A page shows a shot between the lines `<!-- shot: running-length -->` and `<!-- /shot -->`. `cargo xtask
docs` writes the figure there. Without panels the figure is one image. With panels it is a table with a
column per panel, its caption on top and its image below it. A shot with `layout = "rows"` shows its
panels one under another instead, each caption in bold above an image as wide as the page: pictures side by
side shrink to share the page's width, and a wide picture's stitches then become too small to tell apart. Each image's alternative text is the shot's,
followed by the panel's caption. The page
cannot show an image under any other text, and a stale figure fails `--check` like a stale page.

### VectorCraft's window in CI

Spike M0.8 ran VectorCraft's window in CI, as the `vectorcraft-ui` kind needs, and drove it through its
accessibility tree. Both work, and M6.7 built that kind's generator this way.

`cargo xtask compat window` runs the window probe, `compat/vc-window`, against the app VectorCraft
releases: `bin/vectorcraft` from the Linux x86_64 archive of the stable release that
`compat/vectorcraft.toml` pins, checked against the SHA-256 recorded there. The probe's tests run in a
desktop of their own, with an X server (Xvfb) and a D-Bus session that nothing else uses:

- Mesa draws the window in software, through OpenGL (`WGPU_BACKEND=gl`), with its OpenGL renderer,
  llvmpipe. Left to choose, the app would take Mesa's Vulkan renderer wherever that one is installed, and
  the pixels would depend on the runner.
- The app starts without reaching GitHub. As it starts, VectorCraft asks GitHub for its releases, and
  once one newer than the pinned release is out, it offers the update in a dialog over the window. It did
  in some starts and not in others once 0.19.0 was out. Then 2 starts' screenshots differ, the menus don't
  open under the dialog, and a picture shows it. The check takes the proxy the environment names. The
  probe names one that nothing listens on (`ALL_PROXY=http://127.0.0.1:9`), where the check fails at once,
  and a check at start that fails says nothing.
- The accessibility bus is told that a screen reader is on, since AccessKit, VectorCraft's accessibility
  layer, builds the tree only then. The flag stays in the session's memory (`GSETTINGS_BACKEND=memory`).
  Through GSettings it would reach the person's own settings, and GNOME would start a screen reader at
  their next login.

One of its tests is of the agent's server. `stitch mcp --vectorcraft window` draws a shape in the open window and looks at how the design sews
([ADR-0023](adr/0023-one-server-for-an-agent.md)). It checks that a look leaves the open document as it was.

The compat workflow's `window` job runs the command daily, and on pull requests that touch the plug-in,
the command line, `compat/`, the tooling or a manifest. It keeps the screenshots, the trees and the app's logs.

The jobs that open the window set up its desktop with `.github/actions/desktop`, whose `apt-get` can
stall without failing. On 2026-11-01 its install ran for 49 minutes until it was cancelled, where it
takes under 2. So each `apt-get` has a time limit, 3 minutes to update the package lists and 5 to
install, and an install that stalls or fails is tried again, 3 times in all. A desktop that can't be
installed fails its job with an error that says so. The jobs that use the action stop after 30 minutes,
or 45 for the refresh, where GitHub's limit is 6 hours. The window probe and `shots-ui` take the pinned
release's archive from the Actions cache when a run kept it, as the
[compatibility gate](compatibility-gate.md#level-b--end-to-end-slower-tens-of-minutes) explains.

**Screenshots: the same pixels, but for the frame timings.** The window opens at 1440 × 900 pixels, drawn
by llvmpipe, and a screenshot takes about 0.65 s. Above the status bar, screenshots of one window match
to the pixel. The screenshots of two starts of the app match there too, and so did two runs on GitHub's
runners, in all but a few runs. In 3 of the 97 runs from 1 to 3 November 2026, and in 1 on 8 November,
the second start differed from the first in 19,159 pixels above the status bar, the same number each
time. The run on 8 November showed why: `ui.inspect` gave the 2 starts the same canvas and the same middle
of the view, at zooms of 4.9812 and 4.9883. Up to 0.22 VectorCraft fitted a document's view to the canvas
of the first frame that showed it, and that canvas can still change by a pixel as the window settles. For
those releases the probe waited until 2 inspections in a row showed the canvas in one place, and then
fitted the artboard again (View › Fit Artboard in Window) before each start's screenshot. From 0.23
VectorCraft's opening fit follows the canvas until the view moves or the user acts (its
`canvas::opening_fit_follows`). The probe now takes each start's screenshot as the window opens. On
9 November 2026, under Xvfb and llvmpipe as in CI, 24 starts of 0.23.0 gave one picture above the status
bar, at a zoom of 4.9883. Taken the same way, 16 starts of 0.22.0 gave 2 pictures: 14 at a zoom of 4.9812
and 2 at 4.9883. The notice gives each start's time to its
screenshot and the fingerprint of its pixels there, and a failure says where they differ and what
`ui.inspect` shows differently. The status bar
differs, since it shows the frame timings ("render 4.4 ms · ui 1.4 ms · 24 fps"), which change with every
frame. VectorCraft's own visual fixtures record where that text is, as text that changes. So the
generator crops each picture to the menu or dialog it shows. A picture of the whole window leaves the
status bar out. The tolerance in the table stays: the runner's Mesa comes with Ubuntu's updates, and a
new one may move an anti-aliased edge.

**xa11y: AT-SPI's press and clicks both work.** xa11y finds the app by its process. AT-SPI's press, as a
screen reader uses it, opens View and chooses its row Outline. Clicks at the middle of the bounds the tree
gives View and its row Preview, as a person makes them, bring the drawing back. The control channel sees
each change. A row's name is its label after the room for a check mark, and its shortcut
(`     Outline Ctrl+Y`). With no window manager, the window opens at the screen's corner, so the tree's
bounds are the screenshot's pixels.

**The generator: VectorCraft driven to each screen.** `tests/shots.rs` of the probe takes the UI shots
that `cargo xtask shots --vectorcraft` lists in a job file, in the same desktop. The tree is used as a
person would use the app. AT-SPI's press opens the menu bar's title and each row of the shot's path,
then the row of the family's effect, and the dialog is the largest element named after the plug-in. The
window opens the document it starts with. The control channel installs the modules, which a person does
with file dialogs, all but a module with a heavy budget. From 0.23 VectorCraft's app installs
such a module only once a person has chosen OK in its window, which no request can do. So
`vectorcraft-cli`, started with `--allow-plugin-grants`, installs the module into a profile first: a
folder that `VECTORCRAFT_CONFIG_DIR` names, for that shot alone. The window starts with the profile, and
VectorCraft installs again the plug-ins a profile keeps. On 9 November 2026, 3 starts of 0.23.0 with a
new profile each showed the pixels of a start without preferences. The control channel also selects
everything and sizes the window, and it reads the app's state. A
menus' picture is cropped to the title and the rows that opened, with 10 pixels around them for the
menus' frames. A dialog's picture is cropped to the dialog.

A dialog must show a row for each parameter of its module's manifest that shows at the defaults, under
the label the manifest gives it (`REQ-VC-012`). Its control must be the one VectorCraft gives the
parameter's type. A number gets a text field and a toggle a checkbox, and a choice gets a drop-down list.
At the window's size when it opens, 1440 × 900, a dialog is too tall for it: in 0.27.0 the stroke's is
1,386 pixels tall, the fill's 2,428 and the satin's 2,630. VectorCraft gives a dialog 9 tenths of the
window's height and scrolls the rows of a taller one, and the picture would show only some of them. So a
dialog's picture is taken in a window 3,400 pixels tall, on a screen of 3000 × 3500. The probe fails on a
dialog that has a scroll bar or takes all the height it may.

A menu can be taller than the window too. A press on a row below the window's edge may then only scroll
the menu. The probe presses the row until the rows it opens are in the tree.

## Command-line examples

Pages show what a command prints by including it from `docs/src/user/reference/generated/`. The commands
are declared in `docs/examples.toml`, and `cargo xtask docs` runs each one with the `stitch` binary in an
empty directory. A declaration can copy files of the repository into that directory and run commands
that are not shown first. The output is the binary's own, standard output then standard error, with the
exit status when it is not 0. When a command prints something new, `--check` fails until the output is
written again. Pages show what the command prints today.

## What runs on every pull request

`.github/workflows/docs.yml` runs two jobs. The steps of the first, `check`:

- `cargo xtask docs --check` fails for a generated page that is stale or left over, and a page missing
  from `SUMMARY.md`. A broken relative link, `#anchor` or included file fails it, with ids made as mdBook
  makes them, smart punctuation included. So does a page of the book that links to a `README.md`. mdBook
  publishes a folder's `README.md` as its `index.html`, but leaves the link pointing at `README.html`,
  which the site doesn't have. A page links to the folder instead (`../stitches/`, `./#setting-parameters`).
  The 14 such links on the site were broken until 2026-11-01. A doc that names a `cargo xtask` subcommand that does not exist
  fails it too: we found that drift in VectorCraft's own `AGENTS.md`. Ids must be in their files, `REQ-…`
  and `DEV-…` alike, and an `SC-…` code registered once its milestone is done. An image must be one a shot
  writes, with alt text. Each stitch type the engine sews needs one page in `docs/src/user/stitches/`
  that shows at least two pictures. The page claims its types by their Ink/Stitch ids, on a line of
  its own: `<!-- stitch-types: running_stitch, manual_stitch -->`. The check plans an element of each
  stitch type, and each type the engine sews needs its page, so a new stitch type brings one. `UNSHOWN`
  in `xtask/src/stitch_pages.rs` listed the types sewn before the check. It is empty since M13.11 wrote
  their pages, so a sewn type without a page fails.
- `cargo xtask conformance --check` fails when requirements and cases disagree, or a fixture has no row
  in the fixtures index.
- `cargo xtask shots --check` fails for a declared image that is missing or has no alt text. It also
  regenerates each `stitch` and `picture` image and compares it with the committed file, which must come out
  byte for byte the same. It checks VectorCraft's shots' declarations without running VectorCraft.
- `cargo xtask book` builds the book with mdBook and reads every page it made, `print.html` included.
  It fails when a link or an image leads to no file of the book, or an `#anchor` to no id of its page.
  A link to the repository's files on GitHub, on `main`, must name a file or folder of the checkout. The
  "suggest an edit" link of each page is such a link, and until 2026-11-01 every one named
  `docs/src/src/<page>.md`, which isn't a file. The links of the 404 page start from its `<base href>`, as
  a browser's do. So the 404 page has no heading: mdBook links each heading to itself, and from the 404
  page that link would lead to the first page.
- `cargo test --doc` fails when a Rust snippet does not compile. Command-line examples are generated
  pages, which `docs --check` covers.
- `typos` fails on a misspelling (allow-list in `typos.toml`).

External links are checked nightly by lychee, not on pull requests. The check fails on a page that is gone (404, 410) or a name that no longer resolves. It accepts a 403, a 429 and a 5xx, because a host that refuses the job or is down for a moment gives those too.

The workflow's second job, `shots-ui`, runs `cargo xtask shots --vectorcraft --check` on Ubuntu, with
the desktop the window needs (`.github/actions/desktop`). It makes VectorCraft's pictures with the pinned
release and compares each with the committed file within the tolerance.

When a shot differs, `--check` writes the new image to `target/shots/` and the job keeps it as the
`stale-images` artifact, next to the committed one in the PR's diff. `shots-ui` keeps VectorCraft's as
`stale-vectorcraft-images`, with the documents, the window's screenshots and its records. An image under
`docs/src/images/generated/` that no shot declares is an error too, so renamed shots leave nothing
behind.

### Refreshing images

Changing a stitch algorithm *should* change its pictures. The PR author runs `cargo xtask shots` locally,
and `cargo xtask shots --vectorcraft` on Linux, with the packages `.github/actions/desktop` installs and
Rust's `wasm32-unknown-unknown` target, which downloads the pinned release. Or a maintainer adds the label
**`docs:refresh-shots`**, and `docs-refresh.yml` regenerates every shot, VectorCraft's first, and every
generated page. For a pull request from a branch of this repository, it pushes a commit to the branch and
removes the label. For a fork, the run keeps the files as an artifact, and its summary explains how to
apply them. When a picture can't be made, the others are still committed, and the job fails after them.
GitHub doesn't start workflows for a push made with a workflow's token, and the refresh then dispatches
`ci`, `docs` and `goldens` for the new commit itself. The refreshed images go through review like any
other change.

Pages show a shot with the shot's own alt text: the test-sheets reference is generated with one picture
per `stitch` shot of each sheet, so a new sheet gets its picture by declaring a shot.

## Publishing

- Push to `main` → build and publish to `/dev/` on GitHub Pages. The book is built with `site-url` set
  to where it is published, and its 404 page answers for every address of the site that has no page.
- Tag `vX.Y.Z` → publish to `/vX.Y/` and point `/latest/` at it. Older versions stay online.
- Every page shows the version it documents and links to the same page in `/dev/`.
- Push to `main` → the browser demo's workflow, `web.yml`, publishes the editor with the plug-ins to
  `/app/` ([browser distribution](vectorcraft-integration.md#browser-distribution)).
- A pull request from a branch of the repository → `web.yml` publishes its preview to `/pr/<number>/`.
- Push to `main` → `web.yml` also publishes main's own [before and after sheet](before-after-sheet.md) to
  `/sheet/`. A pull request's sheet is the folder `sheet/` of its preview.
- The Ink/Stitch differential's runs → `differential.yml` publishes the report with its pictures, main's
  to `/differential/` and a pull request's to the folder `differential/` of its preview, which `web.yml`
  keeps when it publishes the preview again (`conformance/inkstitch/README.md`, Pictures).

### One publisher, and a branch of one commit

The site is the `gh-pages` branch. `docs.yml` writes the book to it, `web.yml` the demo and the previews,
and `differential.yml` the differential's report. Their runs can end at the same moment. Each writes through
`.github/scripts/publish-web.py`, which does 2 things.

- It replaces the one folder it is given on the branch's newest state, and pushes only if the branch is
  still at that state. When another run pushed first, GitHub refuses the push, and the script starts again
  from that run's state. A run never removes another run's folder, and a race costs one more attempt. `web/test_publish.py` checks it with 2 publishers and a repository on disk. The second one pushes in
  the middle of the first one's push, and both folders are there afterwards.
- It writes the branch as one commit without a parent. The editor and the plug-ins are binary files that
  change from push to push, and a branch that kept each version would grow by their size every time
  ([sizes on the site](vectorcraft-integration.md#sizes-on-the-site)).

### Who may publish

A job that writes to the branch runs for a push to `main` or a release's tag. It also runs for a pull
request from a branch of this repository, when the author is its owner, a member or a collaborator. A pull request
from a fork is built and checked with read-only credentials, and nothing of it is published. Each workflow
starts with `contents: read`, and its publishing and cleanup jobs ask for write access.

### A pull request's preview

`web/site.py` builds the pull request's book for `/pr/<number>/` and puts the demo folder under its
`demo/`. That folder contains the plug-ins' modules, the loader's scripts, the starter drawing and the pictures
the browser check took. It doesn't contain the editor. The book's `demo/` page opens the editor at `/app/` and names
the preview, and the editor runs that folder's loader, which installs that folder's plug-ins. Before the
first push to `main` publishes `/app/`, the page says that the editor is not there yet.

The workflow says where the preview is in one comment on the pull request, which each push rewrites. It
removes the folder when the pull request closes.

A preview is one folder, which the build job hands to the publisher whole, and the comment is made of
sections (`.github/scripts/preview-comment.cjs`). The [before and after sheet](before-after-sheet.md), which shows a
pull request's pictures beside those of `main`, is one more folder of the preview and a section of the comment.

## Writing rules

- Every user-visible change updates the docs in the same PR (PR template checkbox; reviewers enforce;
  generated pages update themselves).
- Plain language; define embroidery terms on first use and link the glossary.
- Show, then tell: a picture or a runnable example before the paragraph.
- Never document a parameter by hand: improve its doc comment in the registry instead.
- Explanations cite sources (papers, standards, public references) where they make claims.

## Translations (M12)

UI strings use Fluent message files generated from registry labels and help; the docs use
`mdbook-i18n-helpers` (gettext catalogues). Translations are community-maintained; a translated page shows
when its source changed after the translation, so stale translations are visible instead of misleading.
