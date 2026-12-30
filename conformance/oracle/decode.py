"""Decode a machine file with pyembroidery and print its stitches as JSON: the REQ-FMT-005 oracle.

`cargo xtask conformance` runs this with the pinned pyembroidery from requirements.txt and compares what
it reads with what StitchCraft's own reader reads (docs/src/design/conformance.md). Only pyembroidery's
public API is used, and only its output is compared; none of its code is copied.

In a JEF file, pyembroidery by default takes any jump of more than 3 mm for a cut, which the format doesn't
say, and leaves out the jumps to nowhere that it writes for one. So a JEF file is read record by record,
without either (`JEF`), and a run of jumps to nowhere is named a trim here (docs/src/design/formats.md).

Usage: python3 -I decode.py FILE
"""

import json
import sys

import pyembroidery

COMMANDS = {
    pyembroidery.STITCH: "stitch",
    pyembroidery.JUMP: "jump",
    pyembroidery.TRIM: "trim",
    pyembroidery.STOP: "stop",
    pyembroidery.COLOR_CHANGE: "color_change",
    pyembroidery.END: "end",
}


# pyembroidery's settings that leave a JEF file's records as they are.
JEF = {"trim_at": None, "trim_distance": None, "clipping": False}


def trims(stitches):
    """`stitches` with each run of jumps to nowhere made into one trim."""
    before = (0, 0)
    for name, x, y in stitches:
        nowhere = name == "jump" and (x, y) == before
        if not nowhere:
            cut = False
        elif not cut:
            cut = True
            yield ["trim", x, y]
        if not nowhere:
            yield [name, x, y]
        before = (x, y)


def main(path):
    jef = path.lower().endswith(".jef")
    pattern = pyembroidery.read(path, JEF if jef else None)
    if pattern is None:
        print(json.dumps({"error": "pyembroidery could not read the file"}))
        return 1
    stitches = []
    for x, y, command in pattern.stitches:
        name = COMMANDS.get(command & pyembroidery.COMMAND_MASK)
        if name is None:
            print(json.dumps({"error": "unknown command %d" % command}))
            return 1
        stitches.append([name, int(round(x)), int(round(y))])
    if jef:
        stitches = list(trims(stitches))
    print(json.dumps({"version": pyembroidery.__version__ if hasattr(pyembroidery, "__version__") else "", "stitches": stitches}))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
