#!/usr/bin/env python3
"""Build the browser demo: VectorCraft's web editor at the pinned release, with StitchCraft's plug-ins.

Why this file exists: the demo is 2 folders that are published apart, and one script must make both from
one build, or a preview's plug-ins would not be the ones its checks ran
(docs/src/design/vectorcraft-integration.md, Browser distribution).

- `target/web/demo` holds what a pull request changes: the plug-ins' modules, the loader's scripts, the
  starter drawing, its finished example and StitchCraft's licence texts. A preview publishes this folder.
- `target/web/app` holds the editor with a copy of that folder's files. Main publishes it as `/app/`.

Nothing here is downloaded but VectorCraft's source, at the commit `compat/vectorcraft.toml` records. Trunk
runs with `--offline`, so it uses the wasm-bindgen and wasm-opt the workflow installed by checksum
(`.github/actions/tools/action.yml`) and stops when one is missing.

The editor changes only when its pin, its compiler, its tools or this script change, and Trunk takes a
quarter of an hour to build it. So the built editor is kept in `target/web/editor` under a key made of all of
these (`editor_key`), and a later run with the same key builds the plug-ins alone. CI keeps that folder in
the Actions cache between runs (`.github/workflows/web.yml`).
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

ROOT = Path(__file__).resolve().parents[1]
WEB = ROOT / 'web'
PINS = ROOT / 'compat/vectorcraft.toml'
OUT = ROOT / 'target/web'
# The filters that ask for a heavy budget, which VectorCraft installs only once a person allows it. The page
# offers them as downloads. The browser check installs every other module, so a wrong entry fails it.
HEAVY = ('stroke-to-satin', 'route-satins', 'route-runs')
# The scripts a preview brings with it. `start.mjs` belongs to the editor's page alone.
SCRIPTS = ('boot.mjs', 'loader.mjs', 'starter.mjs', 'exports.mjs', 'engine.mjs', 'engine-worker.mjs')
TITLE = 'StitchCraft in VectorCraft'
# GitHub refuses a push that holds a file of 100 MB or more, so the publisher could never publish one.
LARGEST_FILE = 100 * 1000 * 1000
# What the packed editor's name ends in. Not `.gz`, for which a server may name a content encoding, and the browser
# would then unpack the file before the page does.
PACKED = '.packed'
# How Trunk's page starts the editor, with the address of its module.
START = re.compile(r"await init\(\{ module_or_path: '\./([\w-]+_bg\.wasm)' \}\)")
# The page's own way to the module: it unpacks the file as it arrives, and the browser compiles it as it is unpacked.
UNPACK = """const unpacked = async (address) => {
  const packed = await fetch(address);
  if (!packed.ok) throw new Error(`${address}: HTTP ${packed.status}`);
  const module = packed.body.pipeThrough(new DecompressionStream('gzip'));
  return new Response(module, {headers: {'Content-Type': 'application/wasm'}});
};
"""
# The fonts built into the exporters when STITCHCRAFT_FONTS_DIR names a folder of fonts for their build.
FONTS = ROOT / 'apps/stitchcraft-vc-plugin/built-in-fonts.txt'
# The files whose every byte the built editor depends on, besides VectorCraft's source at the pinned commit:
# the compiler's pin and this script.
EDITOR_INPUTS = ('rust-toolchain.toml', 'web/build.py')
# The tools that build the editor, whose versions `TOOLS` pins in lines such as `[trunk]=0.22.1`. Another
# tool's version there changes nothing in the editor.
EDITOR_TOOLS = ('trunk', 'wasm-bindgen', 'wasm-opt')
TOOLS = '.github/actions/tools/action.yml'
# VectorCraft's texts that a copy of the editor carries.
LICENCES = ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE')


def pin(pins=PINS):
    """The editor's source: the repository, the release's tag and the commit the tag must name."""
    table = tomllib.loads(pins.read_text())
    return table['repository'], table['web']['tag'], table['web']['revision']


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


def editor_key(pins=PINS, root=ROOT):
    """A name for the built editor: one for each pin of its source and each state of the files it is built with."""
    digest = hashlib.sha256('\n'.join(pin(pins)).encode())
    pinned = dict(re.findall(r'^\s*\[([\w-]+)\]=(\S+)\s*$', (root / TOOLS).read_text(), re.MULTILINE))
    for name in EDITOR_TOOLS:
        # A tool without a version stops the build here, as the workflow's install step would.
        digest.update(f'\n{name} {pinned[name]}'.encode())
    for name in EDITOR_INPUTS:
        data = (root / name).read_bytes()
        digest.update(f'\n{name} {len(data)}\n'.encode())
        digest.update(data)
    return digest.hexdigest()


def editor_tools(vectorcraft, root=ROOT):
    """Stop when the editor at `vectorcraft` asks Trunk for a wasm-bindgen or a wasm-opt that the workflow does
    not install. Trunk runs offline and would stop on it later, with less to go on. The editor's Cargo.lock
    names its wasm-bindgen, and from 0.25 its Trunk.toml names the Binaryen release of its wasm-opt."""
    pinned = dict(re.findall(r'^\s*\[([\w-]+)\]=(\S+)\s*$', (root / TOOLS).read_text(), re.MULTILINE))
    lock = tomllib.loads((vectorcraft / 'Cargo.lock').read_text())
    asked = {'wasm-bindgen': {package['version'] for package in lock.get('package', []) if package.get('name') == 'wasm-bindgen'}}
    trunk = vectorcraft / 'apps/vectorcraft-web/Trunk.toml'
    wasm_opt = tomllib.loads(trunk.read_text()).get('tools', {}).get('wasm_opt') if trunk.is_file() else None
    if wasm_opt:
        asked['wasm-opt'] = {wasm_opt}
    wrong = [f'{name} {sorted(versions)} (the workflow installs {pinned.get(name)})'
             for name, versions in asked.items() if versions != {pinned.get(name)}]
    if wrong:
        raise SystemExit(f'VectorCraft\'s editor asks for {", ".join(wrong)}: pin them in {TOOLS}')


def kept_editor(folder, key):
    """Whether `folder` holds an editor built under `key`, whole: its page and VectorCraft's texts are there."""
    try:
        built = json.loads((folder / 'built.json').read_text())
    except (OSError, ValueError):
        return False
    names = ['dist/index.html', *LICENCES]
    return isinstance(built, dict) and built.get('key') == key and all((folder / name).is_file() for name in names)


def keep_editor(folder, key, dist, vectorcraft, tag, revision):
    """Keep the editor Trunk built in `dist`, with VectorCraft's texts, under `key`. The key's file is written last."""
    shutil.rmtree(folder, ignore_errors=True)
    shutil.copytree(dist, folder / 'dist')
    (folder / 'dist/.trunk-lock').unlink(missing_ok=True)
    for name in LICENCES:
        shutil.copyfile(vectorcraft / name, folder / name)
    (folder / 'built.json').write_text(json.dumps({'key': key, 'tag': tag, 'revision': revision}, indent=1) + '\n')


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
    # No time of its own in the packed file, so that one module always gives the same bytes.
    (folder / (module.name + PACKED)).write_bytes(gzip.compress(module.read_bytes(), 9, mtime=0))
    module.unlink()
    # Trunk has the browser fetch the module ahead of the script, by its name and checksum. Both have changed.
    html = re.sub(rf'<link rel="preload" href="\./{re.escape(module.name)}"[^>]*>', '', html)
    html = START.sub(lambda _: f"await init({{ module_or_path: unpacked('./{module.name}{PACKED}') }})", html)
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


def app(out, editor, demo_folder, vectorcraft):
    """Write the folder main publishes: the editor Trunk built, our page, and the demo folder's files.

    `editor` is Trunk's output and `vectorcraft` the folder with VectorCraft's licence texts."""
    shutil.rmtree(out, ignore_errors=True)
    shutil.copytree(editor, out)
    (out / '.trunk-lock').unlink(missing_ok=True)
    pack(out)
    shutil.copytree(demo_folder, out, dirs_exist_ok=True)
    shutil.copyfile(WEB / 'start.mjs', out / 'start.mjs')
    start_version = hashlib.sha256((WEB / 'start.mjs').read_bytes()).hexdigest()[:16]
    (out / 'index.html').write_text(page((out / 'index.html').read_text(), start_version))
    # VectorCraft's licence asks that copies carry its texts and notice (MIT, Apache-2.0 section 4).
    for name in LICENCES:
        shutil.copyfile(vectorcraft / name, out / f'VectorCraft-{name}.txt')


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


def whole(folder):
    """Whether `folder` is the top of a git checkout of its own."""
    top = subprocess.run(('git', 'rev-parse', '--show-toplevel'), cwd=folder, text=True, capture_output=True, check=False)
    return top.returncode == 0 and Path(top.stdout.strip()).resolve() == folder.resolve()


def checkout(folder):
    """VectorCraft's source at the pinned commit, never changed. A tag that names another commit fails."""
    repository, tag, revision = pin()
    # The build cache's cleaning, after a cache of another Cargo.lock is restored, empties every folder under
    # `target/` of what it doesn't know, this checkout's files and most of its `.git` included. What is left
    # is no checkout: git then answers for the repository around it.
    if folder.exists() and not whole(folder):
        shutil.rmtree(folder)
    if not folder.exists():
        run('git', 'clone', '--depth', '1', '--branch', tag, repository, str(folder))
    found = run('git', 'rev-parse', 'HEAD', cwd=folder, text=True, capture_output=True).stdout.strip()
    if found != revision:
        raise SystemExit(f'VectorCraft {tag} must be commit {revision}, and {folder} is at {found}')
    return tag, revision


def compiler(folder):
    """The Rust release the toolchain file in `folder` pins; `None` where there is no such file."""
    pins = folder / 'rust-toolchain.toml'
    return tomllib.loads(pins.read_text())['toolchain']['channel'] if pins.is_file() else None


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--prepare', action='store_true', help='fetch the pinned editor source, and build nothing')
    parser.add_argument('--sizes', action='store_true', help='print the sizes of what an earlier run built')
    parser.add_argument('--editor-key', action='store_true', help='print the name the built editor is kept under')
    args = parser.parse_args()
    if args.editor_key:
        print(editor_key())
        return
    if args.sizes:
        print('\n\n'.join(sizes(OUT / name) for name in ('app', 'demo')))
        return
    ours = os.environ['RUSTUP_TOOLCHAIN'] = compiler(ROOT)
    vectorcraft = Path(os.environ.get('VECTORCRAFT_DIR', ROOT / 'target/vectorcraft-web'))
    if args.prepare:
        checkout(vectorcraft)
        return
    _, tag, revision = pin()
    table = tomllib.loads(PINS.read_text())
    stable, held = table['tracks']['stable']['tag'], table['web'].get('held')
    if wrong := behind(tag, stable, held):
        raise SystemExit(wrong)
    key, editor = editor_key(), OUT / 'editor'
    started = time.monotonic()
    kept = kept_editor(editor, key)
    if not kept:
        checkout(vectorcraft)
        editor_tools(vectorcraft)
        # VectorCraft builds with the compiler it pins, from 0.26, and refuses an older one. Before that it pinned none.
        theirs = compiler(vectorcraft) or ours
        run('rustup', 'toolchain', 'install', theirs, '--profile', 'minimal', '--target', 'wasm32-unknown-unknown')
        env = {**os.environ, 'RUSTUP_TOOLCHAIN': theirs}
        # Trunk passes --offline on to Cargo, so the crates are fetched first.
        run('cargo', 'fetch', '--locked', cwd=vectorcraft, env=env)
        run('trunk', 'build', '--release', '--locked', '--offline', cwd=vectorcraft / 'apps/vectorcraft-web', env=env)
        keep_editor(editor, key, vectorcraft / 'dist/web', vectorcraft, tag, revision)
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
    app(OUT / 'app', editor / 'dist', OUT / 'demo', editor)
    took = (f'the editor {"kept from an earlier build" if kept else "built"} under {key[:16]} in {editor_done - started:.0f} s, '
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
