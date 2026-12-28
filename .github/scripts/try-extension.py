#!/usr/bin/env python3
"""Start the server of an unpacked desktop extension as Claude's app does, and sew a drawing and a picture with it.

Why this file exists: the programs in an extension are built on 3 machines, packed on one and run on a person's.
A program that lost its permission to run, or a path the manifest gets wrong, shows only when the packed file is
unpacked and started. So extension.yml does that on macOS and on Windows, with this script.

Usage: try-extension.py EXTENSION DRAWING.svg. The picture it traces is the extension's own icon.
"""
import base64
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

PLATFORM = {"darwin": "darwin", "win32": "win32"}.get(sys.platform)


def main(extension, drawing):
    extension = Path(extension).resolve()
    manifest = json.loads((extension / "manifest.json").read_text(encoding="utf-8"))
    platforms = manifest["compatibility"]["platforms"]
    assert PLATFORM is None or platforms == [PLATFORM], f"built for {platforms}, and this is {sys.platform}"
    with tempfile.TemporaryDirectory() as home:
        # A space, as in a person's folder names.
        chosen = {name: Path(home).resolve() / f"my {name}" for name in manifest["user_config"]}
        for folder in chosen.values():
            folder.mkdir()
        shutil.copy(drawing, chosen["designs"] / "drawing.svg")
        shutil.copy(extension / "icon.png", chosen["designs"] / "picture.png")

        def filled(text):
            for name, folder in chosen.items():
                text = text.replace("${user_config." + name + "}", str(folder))
            return text.replace("${__dirname}", str(extension))

        config = manifest["server"]["mcp_config"]
        requests = [("initialize", {"protocolVersion": "2025-06-18"}), ("tools/list", {}), ("tools/call", {"name": "folders"})]
        # Only a picture is given a size: a drawing has its own.
        for design, size in (("drawing.svg", {}), ("picture.png", {"size": 60})):
            arguments = {"design": str(chosen["designs"] / design), "output": str(chosen["sewn"] / f"{design}.pes"), **size}
            requests.append(("tools/call", {"name": "plan", "arguments": arguments}))
        lines = [json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}) for i, (method, params) in enumerate(requests)]
        server = subprocess.run(
            [filled(config["command"]), *map(filled, config["args"])],
            input="".join(f"{line}\n" for line in lines), capture_output=True, encoding="utf-8", timeout=600, check=False,
        )
        assert server.returncode == 0, f"the server ended with {server.returncode}: {server.stderr}"
        hello, tools, folders, *planned = [json.loads(line)["result"] for line in server.stdout.splitlines()]
        assert hello["serverInfo"]["name"] == manifest["name"]
        listed = [tool["name"] for tool in tools["tools"]]
        assert listed == [tool["name"] for tool in manifest["tools"]], listed
        assert len(folders["structuredContent"]["files"]) == 2, folders
        for result in planned:
            text = result["content"][0]["text"]
            assert not result["isError"], text
            picture = next(content for content in result["content"] if content["type"] == "image")
            assert base64.b64decode(picture["data"]).startswith(b"\x89PNG")
            print(text)
        assert len(list(chosen["sewn"].iterdir())) == 2
    print("try-extension.py: ok")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(*sys.argv[1:])
