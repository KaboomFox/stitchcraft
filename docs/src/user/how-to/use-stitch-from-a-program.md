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

To see how a design sews, plan it with `--preview OUT.png` and open the picture.

## When something is wrong

The exit status says how the command ended. With status 1 the design or the file has errors. The report is
then the one file written, and its diagnostics say why:

```console
{{#include ../reference/generated/convert-junk-report.txt}}
```

With status 2 the command line is wrong, and with status 3 a file can't be read or written. Neither gives a report,
and standard error says what happened.
