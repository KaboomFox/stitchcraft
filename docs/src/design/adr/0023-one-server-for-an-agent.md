# ADR-0023: An agent works through one server, which passes on VectorCraft's

<!-- The status line, a label and its value, which the ADR index is checked against. -->
<!-- vale ai-tells.ColonUsage = NO -->
**Status:** Accepted · 2026-12-29, after the spike of M17.2
<!-- vale ai-tells.ColonUsage = YES -->

## Context

An agent that draws and sews needed 2 MCP servers. `vectorcraft-cli mcp` draws, and `stitch mcp` plans a file. So the agent
saved the design under another name for each look, and planned that file. A person had to set up both servers with the same folders.
Milestone M17 compared this with a program whose one server does both.

What was checked on 2026-12-29, with VectorCraft 0.25.2, and in an open window with 0.27.0:

- Both servers speak revision 2025-06-18 of the protocol. VectorCraft's has 33 tools and `stitch`'s 14, and no name is in both.
- `document.serialize` gives the document in its answer, in VectorCraft's own format, with its effects. The document keeps its file, its
  name and its unsaved changes. `file.saveCopy` answers alike without a window. In an open one it shows a dialog for saving a file, as
  the window probe's test found.
- Through one server an agent drew a circle, painted it and saw it sewn in under a second.
- VectorCraft holds an agent to the folders that `--automation-read-root` and `--automation-write-root` name.
- Held to folders, it doesn't load plug-ins. There an effect of StitchCraft is unknown, and shapes sew by `auto`.

## Decision

1. **`stitch mcp` starts VectorCraft's server and passes its tools on** when a person asks for it with `--vectorcraft`. A call
   goes on as it came and its answer comes back as it is. Nothing of VectorCraft's tools is written down here.
2. **A person says which VectorCraft.** `headless` is one without a window, held to the folders of `stitch mcp`. `window` is the one open on the
   screen, which has folders and a switch for agents of its own. When no window answers, the server doesn't start, because VectorCraft
   would otherwise draw in a document nobody sees.
3. **`see_open_design` shows how the open design sews.** The server plans a copy of it as `stitch plan` plans a file. No file is left behind. `see_open_objects`, from M17.3, shows it object by object, by `stitch objects`. `set_open_stitches`, from M17.4, changes how objects
   sew by one command of VectorCraft's, and answers what `stitch compare` says of the copies before and after.
4. **Without `--vectorcraft` nothing changes.** 34 more tools cost an agent attention, and whoever plans finished files has no use for them.

## Consequences

- `stitch` still depends only on VectorCraft's documented commands: `mcp`, its 2 options for folders, `ui_inspect` and `document.serialize`.
- A tool VectorCraft adds or renames reaches the agent without a release of StitchCraft.
- If VectorCraft stops, its tools say so and `stitch`'s own go on. The agent's program starts the server again to have them back.
- VectorCraft's prompts and resources aren't passed on. For them the agent's program connects to VectorCraft's server as well.
- An agent can use an open window from VectorCraft 0.26 on, once the person allows it in VectorCraft's Preferences. Release 0.25.2 needed the
  app to be started with a port and a token.

## Alternatives considered

- Adding the stitches to VectorCraft's server needs a kind of plug-in that VectorCraft doesn't have.
- Writing tools of our own for drawing would copy what VectorCraft has, and each release of VectorCraft would ask for more of them.
- Passing on a chosen few of its tools hides the rest, and somebody has to keep the choice.
