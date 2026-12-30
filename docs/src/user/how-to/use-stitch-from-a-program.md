# Use stitch from a program or an agent

A script or an AI agent can run `stitch` as you do. It asks the program what it can do, and reads each
command's answer as JSON.

<!-- shot: badge -->
![A red star inside a blue ring, as the badge will sew](../../images/generated/badge.png)
<!-- /shot -->

## Ask what it can do

`stitch describe` prints JSON about the program you run. It lists the commands with their arguments, the
exit statuses, the embroidery parameters as a JSON Schema, the diagnostics and the machine profiles. Name one
part to get that part alone, as in `stitch describe commands`. The [command line](../reference/cli.md#stitch-describe)
page lists the parts.

## Reports as JSON

Add `--report OUT.json` to any other command. The report gives the facts the command found, and `diagnostics` lists
everything it said about the design, each with its code and severity. A machine file, its counts and its threads are named
alike in every report. `stitch explain CODE` tells what a code means.

To see how a design sews, plan it with `--preview OUT.png` and open the picture. For a person, `stitch preview FILE -o OUT.html` makes a page that
[plays it stitch by stitch](watch-a-design-sew.md).

## When something is wrong

The exit status says how the command ended. With status 1 the design or the file has errors. The report is
then the one file written, and its diagnostics say why:

```console
{{#include ../reference/generated/convert-junk-report.txt}}
```

With status 2 the command line is wrong, and with status 3 a file can't be read or written. Neither gives a report,
and standard error says what happened.

## Give an agent the tools

`stitch mcp` serves the same commands to an AI agent over MCP, the Model Context Protocol. For each design it
plans, the agent gets the facts back with a picture of the stitches, so it can see a fault and plan again with
another setting.

### Claude's desktop app

An extension adds the tools to Claude on macOS and Windows, with VectorCraft's command line inside for tracing pictures.
There is no release to download yet. Each run of the `extension` workflow keeps one file for each system for 2 weeks.

1. Open the `.mcpb` file for your system. Claude shows what it adds.
2. Choose the folder with your designs, and an empty one for the finished files.
3. Ask for what you want: "Make my logo into a patch 80 mm wide for a Brother PE800."

The programs in it aren't signed yet, so your system may ask before it lets them run.

### Any other program

Tell your agent's program to start the server with the folders it may use. Most take a JSON entry like this one:

```json
{
  "mcpServers": {
    "stitchcraft": {
      "command": "stitch",
      "args": ["mcp", "--read-root", "/embroidery/designs", "--write-root", "/embroidery/sewn"]
    }
  }
}
```

- **`--read-root`** names a folder with your designs, pictures and fonts, and **`--write-root`** one for what the agent makes.
  It reaches no file outside them. Of the second folder it reads back only what it made since it started. A file in the second is replaced when the agent gives its name again, so keep your own files out of it.
- **`--vectorcraft-cli`** names VectorCraft's command line when it isn't on the `PATH`. Tracing a PNG or JPEG picture needs it.

### Draw and sew through one server

Add `--vectorcraft` and the agent has VectorCraft's own tools too. It can draw a shape, change it and see how it sews, without
saving a file in between:

```json
"args": ["mcp", "--read-root", "/embroidery/designs", "--write-root", "/embroidery/sewn", "--vectorcraft", "headless"]
```

- **`headless`** runs a VectorCraft without a window, which keeps to the same folders. It has no plug-ins, and the shapes sew by the rules of
  [automatic digitizing](embroider-a-vectorcraft-design.md).
- **`window`** uses the VectorCraft you have open, and you watch the agent draw. It needs VectorCraft 0.26 or later. Turn on
  **Let AI agents use this window** under **Edit › Preferences › AI Integrations** first. The same page names the folders agents may use there. With no window open to agents, the server says so and doesn't start.

The tool `see_open_design` answers with a picture of the open design's stitches, its threads and its problems. It
doesn't save anything, and your design keeps its name and its unsaved changes. The tool `see_open_objects` shows the same design
[object by object](look-at-one-object.md).

The tool `set_open_stitches` gives objects their stitches, or changes a setting of them. It answers whether the design sews better or
worse for it, with a picture of [both](judge-a-file.md#compare-with-an-earlier-version). One undo takes the change back. It needs StitchCraft's plug-ins in that VectorCraft.

The server doesn't use the network. What your agent's program does with a design is up to that program.
Clients that speak only the protocol's revision of 2026-07-28 can't use it yet.
