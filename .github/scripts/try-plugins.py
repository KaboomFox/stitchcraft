#!/usr/bin/env python3
"""Install every plug-in of an unpacked download in VectorCraft, and sew a shape and a name with them.

Why this file exists: `cargo xtask compat e2e` tests the modules as they are built. A person gets them out of a packed
file, by other names and with the embroidery fonts built in or forgotten. So plugins.yml unpacks the file and starts
VectorCraft's command line with what is in it, before it publishes anything.

Usage: try-plugins.py DOWNLOAD VECTORCRAFT_CLI
"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

EFFECT = "plugin.dev.stitchcraft."


def main(download, cli):
    download = Path(download).resolve()
    modules = sorted(download.glob("*/*.wasm"))
    by_hand = {module for module in modules if module.parent.name == "install-by-hand"}
    assert by_hand and len(modules) > len(by_hand), f"the modules are {modules}"
    assert list((download / "licences" / "fonts").glob("*/*")), "no font has its licence"
    args = ["run", "--allow-plugin-grants"]

    def command(name, **params):
        args.extend(["--cmd", name, "--params", json.dumps(params)])

    for module in modules:
        command("plugin.install", path=str(module), **({"allowHeavy": True} if module in by_hand else {}))
    with tempfile.TemporaryDirectory() as folder:
        name, shape = Path(folder) / "name.pes", Path(folder) / "shape.pes"
        # The name first, on its own: were no font built in, nothing would be left to sew, and the export would fail.
        command("text.create", x=72, y=144, text="Hi there")
        command("effect.apply", effect=EFFECT + "lettering", params={})
        args.extend(["--export", str(name)])
        command("shape.rectangle", x=72, y=200, width=100, height=60)
        command("effect.apply", effect=EFFECT + "fill", params={})
        args.extend(["--export", str(shape)])
        ran = subprocess.run(
            [cli, *args], capture_output=True, encoding="utf-8", timeout=600, check=False, env={**os.environ, "VECTORCRAFT_NO_PREFS": "1"}
        )
        assert ran.returncode == 0, ran.stdout[-2000:] + ran.stderr[-2000:]
        for file in (name, shape):
            assert file.read_bytes().startswith(b"#PES"), f"{file.name} is no PES file"
        assert shape.stat().st_size > name.stat().st_size, "the shape added no stitches"
    print(f"try-plugins.py: {len(modules)} plug-ins installed, and a name and a shape sewn")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(*sys.argv[1:])
