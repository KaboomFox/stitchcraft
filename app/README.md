# StitchCraft's simple app

A window for people who sew and don't like computers. It asks for the machine once, and names the smallest hoop that holds a design. **My hoop isn't here** asks for the size of one that `stitch` has no profile for. After that a person
opens a picture, writes a name or takes one of our designs. The window shows it sewn, and one button saves it to a USB stick. It works without
an account or a network ([ADR-0022](../docs/src/design/adr/0022-a-simple-app-around-the-command-line.md)).

## How it works

The app is a window and nothing more. It runs `stitch`, packed beside it, reads the JSON report and shows the picture
that `stitch plan` writes. The file it saves is the one `stitch` makes. A picture is traced by VectorCraft's
`vectorcraft-cli`, packed beside it too. A picture opens as large as the hoop holds, and a drawing as large as it is drawn. One that is too
large is made to fit.

A name is typed once and shown sewn in 8 letterings, and the person presses the one they like. `stitch lettering` sews it in an embroidery
font packed with the app, and `letterings.txt` names the fonts and what the app calls them. A name too long for the hoop's width is
turned to lie along it.

A design a person bought is a PES, PEC, DST, JEF, EXP or VP3 file. `stitch convert` fits it to the hoop and moves none of its stitches against the others.
It can be made a tenth larger or smaller, and no more. A DST file doesn't name its threads. The app makes up colours for them and says so.

**Arched up** and **Arched down** bend the name, in all the letterings at once (`--bend`). How far is not asked. A third of a circle suits a short name and a long one.

**Add a name** puts one with a picture. It lies under the picture, and a person drags it or presses Above, On it or Below. The picture is made
smaller when the hoop has no room for both. The name sews in one of the picture's own threads, the one that is read best where it lies, so no
spool is added. `stitch join` makes one file of the 2, and a photo isn't planned again when the name moves.

**Make it a patch** puts a satin border round the design with `stitch plan --patch`. With a name `stitch join --patch` puts it round both, and what is inside gets
the room that the border leaves in the hoop. Words and a finished design get theirs from `stitch convert --patch`, once they
have been made. The app measures that patch and makes what is inside smaller where the hoop doesn't hold it. **Put fabric under it** adds `fabric` to what `--patch` is told.

**More names like this** makes the design that is open for a whole list of names. A person types them under each other and sees all of them sewn. One
press saves a file for each. `stitch names` makes them, in the letters, the place, the threads and the border of the one that is open, and a name too long for the
hoop is set smaller. Circles and squares come out in one size. No file on the stick is replaced.

**Several sizes** does the same for a picture or a drawing: a person presses the sizes, of those the hoop has room for. `stitch plan --sizes` plans each anew. The stitches of a
finished design don't suit another size, and words change theirs with − and +.

**Hold the cloth first** sews a loose line round the design before it, with `--baste`. The size shown stays the design's, and the picture has the line.
It is put in as other threads are, so a photo isn't planned again.

**My cloth is this color, so don't sew it** is under the threads that a press on a colour offers, with `--fabric`. The picture and the hoop take the cloth's colour, and **Sew it too** undoes it.
It isn't offered for words, for a design somebody bought or for one in only 1 colour, which wouldn't sew at all.

**Made before.** Whenever a design is saved, the app keeps the work too. It copies the picture and writes down what was chosen for it. The first
page shows the last 4, and a link leads to the others. A press opens one as it was, and saved again it takes its own place. The last 40 are kept, in the app's own
folder on the computer.

**Watch it sew** plays the design stitch by stitch, with the thread that is on, Pause and a slider. `stitch preview -o FILE.json` reads the file
back and says where the needle goes. The app paints each stitch once into a picture that stays. A photo then plays as smoothly as a name.

**Print it at this size** has `stitch preview` make the page that prints the design at its real size, and opens it in the browser. The page stays in the
system's folder for temporary files.

| File | What is in it |
|---|---|
| `src/main.rs` | the window, the system's dialogs to open and save, and the machine remembered for next time |
| `src/app.rs` | the views and every word on them |
| `src/app/names.rs` | typing a name and choosing its letters |
| `src/app/list.rs` | the names of a list or the sizes of a design, and saving a file for each |
| `src/app/together.rs` | a name that goes with a picture: dragged, made larger, and taken off again |
| `src/app/sewing.rs` | watching the design sew: the needle, Pause and the slider |
| `src/watch.rs` | where the needle goes, how fast it plays, and painting the stitches |
| `src/both.rs` | where the name lies, how large the 2 are, and `stitch join` |
| `src/each.rs` | what `stitch` is told for a list of names or sizes, and what it makes |
| `src/look.rs` | the colours and letters, and what the app draws itself, such as hoops, spools and cloth |
| `designs/` | our own designs to start from, with 2 from elsewhere in the repository |
| `src/stitch.rs` | running `stitch` and reading its report |
| `icon.png` | the window's icon, a smaller copy of the one `cargo xtask extension` sews |
| `packaging/windows.iss` | how the installer for Windows asks, and what it installs |
| `src/screens.rs` | pictures of every view, taken by the app itself |

## Rules

- The sewn design is the largest thing in the window. The words round it are few and plain.
- A view has one filled button, the next thing to do. Back always works.
- It never changes a file of the person's, and says what went wrong in words that say what to do.
- The words `stitch` said are kept under "For someone who helps you".
- It is a workspace of its own. That keeps a window's many dependencies out of the engine's.

## Working on it

```sh
cargo build -p stitchcraft-cli                       # stitch
cd app
export STITCHCRAFT_STITCH=../target/debug/stitch     # the 2 programs, which a packed app has beside it
export STITCHCRAFT_VECTORCRAFT=/path/to/vectorcraft-cli
export STITCHCRAFT_FONTS=$(cargo xtask fonts)         # the fonts of the letterings
cargo run
STITCHCRAFT_SCREENS=/tmp/screens cargo run           # a picture of each view, then it closes
```

## The installers

`cargo xtask installer macos|windows` puts the app, `stitch`, VectorCraft's command line, the fonts of the letterings and every licence into
one folder.
The [`installer` workflow](../.github/workflows/installer.yml) makes `StitchCraft.dmg` and `StitchCraft-setup.exe` of it, each on its own
system. Then it installs the file, and the installed app sews a name and a picture. The setup on Windows has one page with an Install button. It runs
without an administrator and puts an icon on the desktop.

The files aren't signed with a certificate yet, so macOS and Windows warn whoever downloads one. On a Mac the way past the
warning leads through the system's settings, which is too much to ask of the people the app is for. M16.2 is done once they
are signed.

On Windows the window is drawn through Direct3D, which works without a graphics card's own driver. On macOS and Linux it is OpenGL.
