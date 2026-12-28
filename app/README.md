# StitchCraft's simple app

A window for people who sew and don't like computers. It asks for the hoop once. After that a person
opens a picture or one of our designs. The window shows it sewn, and one button saves it to a USB stick. It works without
an account or a network ([ADR-0022](../docs/src/design/adr/0022-a-simple-app-around-the-command-line.md)).

## How it works

The app is a window and nothing more. It runs `stitch`, packed beside it, reads the JSON report and shows the picture
that `stitch plan` writes. The file it saves is the one `stitch` makes. A picture is traced by VectorCraft's
`vectorcraft-cli`, packed beside it too. A picture opens as large as the hoop holds, and a drawing as large as it is drawn. One that is too
large is made to fit.

| File | What is in it |
|---|---|
| `src/main.rs` | the window, the system's dialogs to open and save, and the machine remembered for next time |
| `src/app.rs` | the views and every word on them |
| `src/look.rs` | the colours and letters, and what the app draws itself, such as hoops, spools and cloth |
| `designs/` | our own designs to start from, with 2 from elsewhere in the repository |
| `src/stitch.rs` | running `stitch` and reading its report |
| `src/screens.rs` | pictures of every view, taken by the app itself |

## Rules

- The sewn design is the largest thing in the window. The words round it are few and plain.
- A view has one filled button, the next thing to do. Back always works.
- It never changes a file of the person's, and says what went wrong in words that say what to do.
- The words `stitch` said are kept under "Show this to someone who helps you".
- It is a workspace of its own. That keeps a window's many dependencies out of the engine's.

## Working on it

```sh
cargo build -p stitchcraft-cli                       # stitch
cd app
export STITCHCRAFT_STITCH=../target/debug/stitch     # the 2 programs, which a packed app has beside it
export STITCHCRAFT_VECTORCRAFT=/path/to/vectorcraft-cli
cargo run
STITCHCRAFT_SCREENS=/tmp/screens cargo run           # a picture of each view, then it closes
```
