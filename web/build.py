#!/usr/bin/env python3
"""Build the browser demo: VectorCraft's web editor at the pinned release, with StitchCraft's plug-ins.

Why this file exists: the demo is 2 folders that are published apart, and one script must make both from
one build, or a preview's plug-ins would not be the ones its checks ran
(docs/src/design/vectorcraft-integration.md, Browser distribution).

- `target/web/demo` holds what a pull request changes: the plug-ins' modules, the loader's scripts, the
  starter drawing, its finished example and StitchCraft's licence texts. A preview publishes this folder.
- `target/web/app` holds the editor with a copy of that folder's files. Main publishes it as `/app/`.

The editor is the one VectorCraft publishes with its release, `vectorcraft-web-<version>.zip`, which
`compat/vectorcraft.toml` names by its SHA-256. Nothing else is downloaded, and the archive is kept in
`target/web` for the next run. Until M6.20 this script built the editor from source, in most of an hour. The build of 0.27.0
ended unfinished on GitHub's runner after 39 minutes, and the published editor needs none.
"""
import argparse
import gzip
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import time
import tomllib
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[1]
WEB = ROOT / 'web'
PINS = ROOT / 'compat/vectorcraft.toml'
OUT = ROOT / 'target/web'
# The filters that ask for a heavy budget, which VectorCraft installs only once a person allows it. The page
# offers them as downloads. The browser check installs every other module, so a wrong entry fails it.
HEAVY = ('stroke-to-satin', 'route-satins', 'route-runs', 'patch-border', 'satin-tools')
# The scripts a preview brings with it. `start.mjs` belongs to the editor's page alone.
SCRIPTS = ('boot.mjs', 'loader.mjs', 'starter.mjs', 'exports.mjs', 'engine.mjs', 'engine-worker.mjs')
TITLE = 'StitchCraft in VectorCraft'
# GitHub refuses a push that holds a file of 100 MB or more, so the publisher could never publish one.
LARGEST_FILE = 100 * 1000 * 1000
# What the names of the packed editor's pieces end in, before their number. Not `.gz`, for which a server may name a content
# encoding, and the browser would then unpack a piece before the page puts them together.
PACKED = '.packed'
# The most bytes in a piece, so that an editor that grows makes more pieces and none too large for GitHub.
PIECE = 45 * 1000 * 1000
# How VectorCraft's page starts the editor, with the address of its module.
START = re.compile(r"await init\(\{ module_or_path: '\./([\w-]+_bg\.wasm)' \}\)")
# The page's own way to the module: the pieces are asked for at once, put together in order and unpacked as they arrive, and
# the browser compiles the module as it is unpacked.
UNPACK = """const unpacked = (addresses) => {
  const pieces = addresses.map(async (address) => {
    const piece = await fetch(address);
    if (!piece.ok) throw new Error(`${address}: HTTP ${piece.status}`);
    return piece.body;
  });
  const {readable, writable} = new TransformStream();
  (async () => {
    for (const piece of pieces) await (await piece).pipeTo(writable, {preventClose: true});
    await writable.close();
  })().catch((error) => writable.abort(error));
  return new Response(readable.pipeThrough(new DecompressionStream('gzip')), {headers: {'Content-Type': 'application/wasm'}});
};
"""
# The fonts built into the exporters when STITCHCRAFT_FONTS_DIR names a folder of fonts for their build.
FONTS = ROOT / 'apps/stitchcraft-vc-plugin/built-in-fonts.txt'
# VectorCraft's texts that a copy of the editor carries.
LICENCES = ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE')
# What the archive brings for a person who hosts it: settings for 2 kinds of server that Pages isn't, and 2 pages to read. The
# README shows ArtCraft's logo, which a site of ours doesn't carry (docs/brand/LICENSE-brand.txt in VectorCraft's source).
UNUSED = ('_headers', '.htaccess', 'HOSTING.md', 'README.md')


def pin(pins=PINS):
    """The demo's release: its tag, the commit the tag names, and the SHA-256 of its web editor's archive."""
    web = tomllib.loads(pins.read_text())['web']
    return web['tag'], web['revision'], web['sha256']


def behind(tag, stable, held):
    """What is wrong with the demo's release `tag` beside the gate's `stable` one, or None. The demo's
    editor is older than the stable release only while `held`, the pins' own sentence, says why, and a
    reason that no longer holds is an error too, so that the hold ends with its cause."""
    number = lambda text: tuple(int(part) for part in text.removeprefix('v').split('.'))
    older, reason = number(tag) < number(stable), (held or '').strip()
    if older and not reason:
        return f'the demo\'s editor, {tag}, is older than the stable release, {stable}: name it too, or say why in `held`'
    if reason and not older:
        return f'the demo\'s editor, {tag}, is not older than the stable release, {stable}: remove `held`'
    return None


def editor(tag, sha256, repository, folder=OUT):
    """The web editor of the release `tag`, unpacked in `folder` from the archive VectorCraft publishes. An archive whose bytes are
    not the ones `sha256` names is never unpacked, and one kept from an earlier run is checked as a new one is."""
    name = f'vectorcraft-web-{tag.removeprefix("v")}'
    archive = folder / f'{name}.zip'
    digest = lambda: hashlib.sha256(archive.read_bytes()).hexdigest()
    if not archive.is_file() or digest() != sha256:
        folder.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(f'{repository}/releases/download/{tag}/{name}.zip', timeout=60) as sent, archive.open('wb') as kept:
            shutil.copyfileobj(sent, kept)
        if (found := digest()) != sha256:
            archive.unlink()
            raise SystemExit(f'{name}.zip has the SHA-256 {found}, and {PINS.name} records {sha256}')
    unpacked = folder / 'editor'
    shutil.rmtree(unpacked, ignore_errors=True)
    with zipfile.ZipFile(archive) as files:
        files.extractall(unpacked)
    return unpacked / name


def modules(manifest=ROOT / 'apps/stitchcraft-vc-plugin/Cargo.toml'):
    """The plug-in's modules, one for each feature of its crate: those the page installs, and the heavy ones."""
    features = list(tomllib.loads(manifest.read_text())['features'])
    unknown = [name for name in HEAVY if name not in features]
    if unknown:
        raise ValueError(f'HEAVY names features the plug-in does not have: {unknown}')
    return [name for name in features if name not in HEAVY], list(HEAVY)


def version(folder):
    """A name for this build of the scripts, the drawing and its finished example, so a browser never mixes 2 builds' files."""
    digest = hashlib.sha256()
    for name in (*SCRIPTS, 'start.mjs', 'templates/alpine-night.svg', 'templates/alpine-night.vctemplate'):
        digest.update((folder / name).read_bytes())
    return digest.hexdigest()[:16]


def page(html, start_version):
    """The editor's page with our title and the script that starts the loader. A page we can't change fails."""
    for old, new in (('<title>VectorCraft</title>', f'<title>{TITLE}</title>'),
                     ('</body>', f'<script type="module" src="./start.mjs?v={start_version}"></script>\n</body>')):
        if html.count(old) != 1:
            raise ValueError(f'The editor\'s page must hold {old!r} once')
        html = html.replace(old, new)
    return html


def pack(folder):
    """Pack the editor's module in `folder` and have the page there unpack it, since GitHub refuses the module as it is
    (`LARGEST_FILE`). Without a module that the page starts, it fails."""
    index = folder / 'index.html'
    html = index.read_text()
    started = START.findall(html)
    if len(started) != 1:
        raise ValueError(f'The editor\'s page must start one module, and starts {started}')
    module = folder / started[0]
    # No time of its own in the packed module, so that one module always gives the same bytes.
    packed = gzip.compress(module.read_bytes(), 9, mtime=0)
    names = []
    for start in range(0, len(packed), PIECE):
        names.append(f'{module.name}{PACKED}-{len(names) + 1}')
        (folder / names[-1]).write_bytes(packed[start:start + PIECE])
    module.unlink()
    # The page has the browser fetch the module ahead of the script, by its name and checksum. Both have changed.
    html = re.sub(rf'<link rel="preload" href="\./{re.escape(module.name)}"[^>]*>', '', html)
    listed = ', '.join(f"'./{name}'" for name in names)
    html = START.sub(lambda _: f'await init({{ module_or_path: unpacked([{listed}]) }})', html)
    if html.count('import init') != 1:
        raise ValueError('The editor\'s page must import the module\'s start once')
    index.write_text(html.replace('import init', UNPACK + 'import init'))


def fonts(folder, listed=FONTS):
    """The embroidery fonts built into the exporters, each with its licence file: those the plug-in's list
    names, in `folder`, the one STITCHCRAFT_FONTS_DIR names for the build. Without a folder none is built in."""
    if not folder:
        return []
    names = [line.strip() for line in listed.read_text().splitlines() if line.strip() and not line.startswith('#')]
    found = []
    for name in names:
        licences = sorted(path for path in (Path(folder) / name).iterdir() if path.is_file()
                          and path.stem.lower() in ('license', 'licence') and path.suffix.lower() in ('', '.txt', '.md'))
        if not licences:
            raise ValueError(f'the font {name} has no licence file, so the site cannot publish a module that holds it')
        found.append((name, licences[0]))
    return found


def demo(out, built, tag, revision, built_in=()):
    """Write the folder a preview publishes, from the modules built in `built`, with the licence of each font
    in `built_in`, which the exporters' modules hold a copy of."""
    light, heavy = modules()
    shutil.rmtree(out, ignore_errors=True)
    (out / 'plugins').mkdir(parents=True)
    for name in light + heavy:
        shutil.copyfile(built / f'{name}.wasm', out / 'plugins' / f'{name}.wasm')
    for name in SCRIPTS:
        shutil.copyfile(WEB / name, out / name)
    shutil.copytree(WEB / 'templates', out / 'templates')
    for name in LICENCES:
        shutil.copyfile(ROOT / name, out / f'StitchCraft-{name}.txt')
    listed = {'plugins': light, 'optionalPlugins': heavy, 'version': version(WEB),
              'vectorcraft': {'tag': tag, 'revision': revision}}
    # A font's licence asks that its text go with every copy (the OFL's condition 2).
    for name, licence in built_in:
        (out / 'fonts' / name).mkdir(parents=True)
        shutil.copyfile(licence, out / 'fonts' / name / licence.name)
        listed.setdefault('fonts', []).append({'folder': name, 'licence': f'fonts/{name}/{licence.name}'})
    (out / 'plugins.json').write_text(json.dumps(listed, indent=1) + '\n')


def app(out, editor, demo_folder):
    """Write the folder main publishes: VectorCraft's web editor in `editor`, our page, and the demo folder's files."""
    shutil.rmtree(out, ignore_errors=True)
    shutil.copytree(editor, out)
    for name in UNUSED:
        (out / name).unlink(missing_ok=True)
    # VectorCraft's licence asks that copies carry its texts and notice (MIT, Apache-2.0 section 4). They say whose they are, for
    # StitchCraft's are beside them.
    for name in LICENCES:
        (out / name).rename(out / f'VectorCraft-{name}.txt')
    pack(out)
    shutil.copytree(demo_folder, out, dirs_exist_ok=True)
    shutil.copyfile(WEB / 'start.mjs', out / 'start.mjs')
    start_version = hashlib.sha256((WEB / 'start.mjs').read_bytes()).hexdigest()[:16]
    (out / 'index.html').write_text(page((out / 'index.html').read_text(), start_version))


def sizes(folder):
    """A table of the folder's size as stored and as gzip sends it, with each file of 1 MB or more."""
    rows, total, total_sent = [], 0, 0
    for path in sorted(p for p in folder.rglob('*') if p.is_file()):
        data = path.read_bytes()
        sent = len(gzip.compress(data, 6))
        total, total_sent = total + len(data), total_sent + sent
        if len(data) >= LARGEST_FILE:
            raise ValueError(f'{path} has {len(data)} bytes: GitHub refuses a file of 100 MB or more')
        if len(data) >= 1000 * 1000:
            rows.append(f'| `{path.relative_to(folder)}` | {len(data):,} | {sent:,} |')
    return '\n'.join([f'| {folder.name}/ | bytes | bytes, gzip -6 |', '|---|---:|---:|', *rows,
                      f'| **all files** | {total:,} | {total_sent:,} |'])


def run(*args, cwd=ROOT, **more):
    return subprocess.run(args, cwd=cwd, check=True, **more)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--sizes', action='store_true', help='print the sizes of what an earlier run built')
    args = parser.parse_args()
    if args.sizes:
        print('\n\n'.join(sizes(OUT / name) for name in ('app', 'demo')))
        return
    os.environ['RUSTUP_TOOLCHAIN'] = tomllib.loads((ROOT / 'rust-toolchain.toml').read_text())['toolchain']['channel']
    tag, revision, sha256 = pin()
    table = tomllib.loads(PINS.read_text())
    stable, held = table['tracks']['stable']['tag'], table['web'].get('held')
    if wrong := behind(tag, stable, held):
        raise SystemExit(wrong)
    started = time.monotonic()
    vectorcraft = editor(tag, sha256, table['repository'])
    editor_done = time.monotonic()
    # Cargo says where it builds: inside a VectorCraft checkout that is not this folder's target/ (ADR-0011).
    metadata = run('cargo', 'metadata', '--no-deps', '--format-version', '1', text=True, capture_output=True)
    target = Path(json.loads(metadata.stdout)['target_directory'])
    built = OUT / 'modules'
    built.mkdir(parents=True, exist_ok=True)
    light, heavy = modules()
    for name in light + heavy:
        run('cargo', 'build', '--locked', '--release', '--target', 'wasm32-unknown-unknown',
            '-p', 'stitchcraft-vc-plugin', '--no-default-features', '--features', name)
        shutil.copyfile(target / 'wasm32-unknown-unknown/release/stitchcraft_vc_plugin.wasm', built / f'{name}.wasm')
    demo(OUT / 'demo', built, tag, revision, fonts(os.environ.get('STITCHCRAFT_FONTS_DIR')))
    app(OUT / 'app', vectorcraft, OUT / 'demo')
    took = (f'the editor of {tag} fetched and checked in {editor_done - started:.0f} s, '
            f'the {len(light) + len(heavy)} plug-in modules in {time.monotonic() - editor_done:.0f} s')
    if held:
        # Said on every build, so that the older editor is never a silent state.
        took += f'; the editor stays at {tag}, behind the stable release {stable}: {held.strip()}'
    print(f'Built {OUT / "app"} and {OUT / "demo"}: {took}')
    if os.environ.get('GITHUB_ACTIONS'):
        # A notice shows on the run's page and through the checks API, where a log does not.
        print(f'::notice title=web build::{took}')


if __name__ == '__main__':
    main()
