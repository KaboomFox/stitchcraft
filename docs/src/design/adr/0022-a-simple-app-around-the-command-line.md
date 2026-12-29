# ADR-0022: A simple app around the command line, for people who don't use VectorCraft

<!-- The status line, a label and its value, which the ADR index is checked against. -->
<!-- vale ai-tells.ColonUsage = NO -->
**Status:** Accepted · 2026-12-27 · amends [ADR-0002](0002-host-agnostic-engine-plugin-first.md), which ruled out a standalone app
<!-- vale ai-tells.ColonUsage = YES -->

## Context

ADR-0002 turned a standalone app down because it would be a second editor. The owner asked for one on 2026-12-27, for
people who use other embroidery programs now and don't get on well with computers. They want to open a picture, see it sewn and
save it for the machine. VectorCraft asks too much of them, and so does a command line. An extension for an AI app
(M2.18) needs that app and an account.

## Decision

1. **The app is no editor.** A person picks the hoop once, then opens a picture, looks at it sewn and saves it. Whoever wants to change a design opens it
   in VectorCraft.
2. **It runs `stitch` and links nothing of the engine.** It reads the reports of M2.10. The files it saves are those of the command line,
   and a design that breaks `stitch` leaves the window standing.
3. **The window is egui**, through eframe, which VectorCraft uses too. The app is a workspace of its own in `app/`, so its
   dependencies stay out of the engine's lockfile and out of VectorCraft's (ADR-0011).
4. **It is packed with VectorCraft's command line**, as the extension is, because most people start from a picture.

## Consequences

- One more thing to build, sign and test on macOS and Windows. The packing is shared with the extension's (`cargo xtask extension`).
- The app offers only things the command line does. A drawing's size and a design's turn came with M16.4's options of
  `stitch plan`, and a name with M16.5's of `stitch lettering`.
- It lists only the machines that have a profile, so for now the Brother PE800 and its 3 hoops.

## Alternatives considered

- A page in the browser doesn't have to be installed, but saving to a USB stick is harder to explain there, and VectorCraft's editor for
  the web is close to 200 MB.
- A simple mode of VectorCraft would live in another project and wait on its releases.
- Linking the engine saves the start of a program, and a crash would close the window.
