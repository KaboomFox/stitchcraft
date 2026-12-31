"""Why this file exists: a preview must hold its book and its own plug-ins, and never the editor, whose size
is why it is published once (web/site.py). A pin that drifts from the gate's is caught here too."""
import gzip
import importlib.util
from pathlib import Path
import tempfile
import tomllib
import unittest
import unittest.mock

WEB = Path(__file__).resolve().parent


def load(name):
    spec = importlib.util.spec_from_file_location(name, WEB / f'{name}.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


site, build = load('site'), load('build')


# The editor's page as far as the build reads it, as VectorCraft publishes it.
EDITOR = """<html><head><title>VectorCraft</title>
<script type="module">
import init, * as bindings from './editor.js';
const wasm = await init({ module_or_path: './editor_bg.wasm' });
</script>
<link rel="modulepreload" href="./editor.js" crossorigin="anonymous"><link rel="preload" href="./editor_bg.wasm" crossorigin="anonymous" as="fetch" type="application/wasm"></head>
<body></body></html>"""


class SiteTest(unittest.TestCase):
    def folders(self, root):
        book, demo, out = root / 'book', root / 'demo', root / 'site'
        for path in (book / 'demo', demo / 'plugins', out):
            path.mkdir(parents=True)
        (book / 'index.html').write_text('<a href="demo/index.html">Open the browser demo</a>')
        (book / 'demo/index.html').write_text('the page that opens the editor')
        (demo / 'plugins.json').write_text('{}')
        (demo / 'plugins/fill.wasm').write_bytes(b'module')
        (out / 'old.wasm').write_bytes(b'left by an earlier build')
        return book, demo, out

    def test_a_preview_is_the_book_with_the_demo_folder_beside_its_page(self):
        with tempfile.TemporaryDirectory() as folder:
            book, demo, out = self.folders(Path(folder))
            site.assemble(book, demo, out)
            self.assertEqual((out / 'index.html').read_text(), (book / 'index.html').read_text())
            self.assertEqual((out / 'demo/index.html').read_text(), 'the page that opens the editor')
            self.assertEqual((out / 'demo/plugins/fill.wasm').read_bytes(), b'module')
            self.assertFalse((out / 'old.wasm').exists())
            self.assertTrue((out / '.nojekyll').exists())

    def test_a_preview_never_carries_the_editor(self):
        for name in ('index.html', 'vectorcraft-web-0123_bg.wasm'):
            with tempfile.TemporaryDirectory() as folder:
                book, demo, out = self.folders(Path(folder))
                (demo / name).write_bytes(b'the editor')
                with self.assertRaisesRegex(ValueError, 'carries no editor'):
                    site.assemble(book, demo, out)

    def test_a_book_without_the_page_that_opens_the_editor_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            book, demo, out = self.folders(Path(folder))
            (book / 'demo/index.html').unlink()
            with self.assertRaisesRegex(ValueError, 'Missing'):
                site.assemble(book, demo, out)


class BuildTest(unittest.TestCase):
    def test_every_feature_of_the_plug_in_is_a_module_and_the_heavy_ones_are_downloads(self):
        light, heavy = build.modules()
        features = list(tomllib.loads((WEB.parent / 'apps/stitchcraft-vc-plugin/Cargo.toml').read_text())['features'])
        self.assertEqual(sorted(light + heavy), sorted(features))
        self.assertEqual(heavy, ['stroke-to-satin', 'route-satins', 'route-runs', 'patch-border', 'satin-tools'])
        self.assertIn('auto', light)

    def test_the_demo_s_release_is_recorded_beside_the_gate_s_and_is_older_only_with_a_reason(self):
        pins = tomllib.loads(build.PINS.read_text())
        tag, revision, sha256 = build.pin()
        self.assertRegex(revision, r'^[0-9a-f]{40}$')
        self.assertRegex(sha256, r'^[0-9a-f]{64}$')
        self.assertIsNone(build.behind(tag, pins['tracks']['stable']['tag'], pins['web'].get('held')))

    def test_a_demo_behind_the_stable_release_needs_a_reason_and_a_reason_needs_a_demo_behind(self):
        # When the stable track reaches the demo's release, both must name it: set [web] to the stable tag,
        # its commit and its archive's SHA-256 in the pull request that moves the stable pin.
        reason = 'Built for the web, the editor is too large for GitHub.'
        self.assertIsNone(build.behind('v1.2.0', 'v1.2.0', None))
        self.assertIsNone(build.behind('v1.10.0', 'v1.9.3', None))
        self.assertIsNone(build.behind('v1.1.9', 'v1.2.0', reason))
        self.assertRegex(build.behind('v1.1.9', 'v1.2.0', None), 'older than the stable')
        self.assertRegex(build.behind('v1.1.9', 'v1.2.0', ' '), 'older than the stable')
        self.assertRegex(build.behind('v1.2.0', 'v1.2.0', reason), 'remove `held`')
        self.assertRegex(build.behind('v1.3.0', 'v1.2.0', reason), 'remove `held`')

    def test_the_editor_is_the_archive_the_pins_name_and_no_other_is_unpacked(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            release, out = root / 'releases/download/v1.2.3', root / 'out'
            release.mkdir(parents=True)
            sent = release / 'vectorcraft-web-1.2.3.zip'

            def publish(page):
                with build.zipfile.ZipFile(sent, 'w') as archive:
                    archive.writestr('vectorcraft-web-1.2.3/index.html', page)
                return build.hashlib.sha256(sent.read_bytes()).hexdigest()

            first = publish('the page')
            editor = build.editor('v1.2.3', first, root.as_uri(), out)
            self.assertEqual((editor / 'index.html').read_text(), 'the page')
            # Kept, it isn't fetched again, and what an earlier run left in the unpacked folder is gone.
            sent.unlink()
            (editor / 'old.wasm').write_text('left')
            self.assertEqual([path.name for path in build.editor('v1.2.3', first, root.as_uri(), out).iterdir()], ['index.html'])
            # Another archive under the same name is refused, and isn't kept to be taken for the right one.
            publish('another page')
            (out / 'vectorcraft-web-1.2.3.zip').write_bytes(b'damaged')
            with self.assertRaisesRegex(SystemExit, f'records {first}'):
                build.editor('v1.2.3', first, root.as_uri(), out)
            self.assertFalse((out / 'vectorcraft-web-1.2.3.zip').exists())

    def test_the_editor_s_page_gets_our_title_and_start_script_or_the_build_fails(self):
        html = '<head><title>VectorCraft</title></head><body><canvas></canvas></body>'
        made = build.page(html, 'abc')
        self.assertIn('<title>StitchCraft in VectorCraft</title>', made)
        self.assertIn('<script type="module" src="./start.mjs?v=abc"></script>\n</body>', made)
        self.assertNotIn('ArtCraft', made)
        for broken in ('<body></body>', '<title>VectorCraft</title>', html + html):
            with self.assertRaises(ValueError):
                build.page(broken, 'abc')

    def test_the_demo_folder_holds_each_module_the_scripts_the_starter_and_our_licences(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            built, out = root / 'built', root / 'demo'
            built.mkdir()
            light, heavy = build.modules()
            for name in light + heavy:
                (built / f'{name}.wasm').write_bytes(name.encode())
            build.demo(out, built, 'v9.9.9', 'f' * 40)
            listed = build.json.loads((out / 'plugins.json').read_text())
            self.assertEqual(listed, {'plugins': light, 'optionalPlugins': heavy, 'version': build.version(WEB),
                                      'vectorcraft': {'tag': 'v9.9.9', 'revision': 'f' * 40}})
            self.assertRegex(listed['version'], r'^[0-9a-f]{16}$')
            names = sorted(str(path.relative_to(out)) for path in out.rglob('*') if path.is_file())
            self.assertEqual(names, sorted(
                [f'plugins/{name}.wasm' for name in light + heavy] + list(build.SCRIPTS)
                + ['plugins.json', 'templates/alpine-night.svg', 'templates/alpine-night.vctemplate']
                + [f'StitchCraft-{name}.txt' for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE')]))
            self.assertEqual((out / 'plugins/auto.wasm').read_bytes(), b'auto')
            # The app is the editor with the demo folder's files and our page, and its licence texts say that they are VectorCraft's.
            editor, app = root / 'editor', root / 'app'
            editor.mkdir()
            (editor / 'index.html').write_text(EDITOR)
            module = bytes(range(256)) * 4
            (editor / 'editor_bg.wasm').write_bytes(module)
            for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE', *build.UNUSED):
                (editor / name).write_text(f'VectorCraft {name}')
            with unittest.mock.patch.object(build, 'PIECE', 100):
                build.app(app, editor, out)
            self.assertFalse(any((app / name).exists() for name in ('LICENSE-MIT', 'NOTICE', *build.UNUSED)))
            # The module is published packed, in pieces of a size GitHub takes, and the page puts them together in order.
            self.assertFalse((app / 'editor_bg.wasm').exists())
            pieces = sorted(app.glob('editor_bg.wasm.packed-*'), key=lambda path: int(path.name.rsplit('-', 1)[1]))
            self.assertGreater(len(pieces), 1)
            self.assertTrue(all(piece.stat().st_size <= 100 for piece in pieces))
            self.assertEqual(gzip.decompress(b''.join(piece.read_bytes() for piece in pieces)), module)
            html = (app / 'index.html').read_text()
            listed = ', '.join(f"'./{piece.name}'" for piece in pieces)
            self.assertIn(f'await init({{ module_or_path: unpacked([{listed}]) }})', html)
            self.assertLess(html.index('const unpacked'), html.index('import init'))
            # The browser is told to fetch neither the module by its old name nor less than the page's other files.
            self.assertNotIn('editor_bg.wasm"', html)
            self.assertIn('href="./editor.js"', html)
            self.assertEqual((app / 'plugins.json').read_text(), (out / 'plugins.json').read_text())
            self.assertEqual((app / 'VectorCraft-NOTICE.txt').read_text(), 'VectorCraft NOTICE')
            self.assertTrue((app / 'StitchCraft-NOTICE.txt').is_file())
            self.assertIn('./start.mjs?v=', (app / 'index.html').read_text())
            self.assertTrue((app / 'start.mjs').is_file())
            table = build.sizes(app)
            self.assertIn('| **all files** |', table)

    def test_a_page_that_starts_no_module_or_two_is_not_packed(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            (folder / 'editor_bg.wasm').write_bytes(b'editor')
            start = "await init({ module_or_path: './editor_bg.wasm' });"
            for html in ('<body></body>', EDITOR.replace(start, start * 2)):
                (folder / 'index.html').write_text(html)
                with self.assertRaisesRegex(ValueError, 'must start one module'):
                    build.pack(folder)
                self.assertTrue((folder / 'editor_bg.wasm').is_file())

    def test_a_font_built_into_the_exporters_is_published_with_its_licence(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            built, out, fonts, listed = root / 'built', root / 'demo', root / 'fonts', root / 'list.txt'
            built.mkdir()
            light, heavy = build.modules()
            for name in light + heavy:
                (built / f'{name}.wasm').write_bytes(name.encode())
            for name, licence in (('plain', 'LICENSE'), ('other', 'licence.txt'), ('bare', None)):
                (fonts / name).mkdir(parents=True)
                (fonts / name / 'font.json').write_text('{}')
                if licence:
                    (fonts / name / licence).write_text(f'the licence of {name}')
            listed.write_text('# The fonts built in.\nplain\n\nother\n')
            # Without a folder of fonts none is built in, and the folder is as it was before fonts.
            self.assertEqual(build.fonts(None, listed), [])
            self.assertEqual(build.fonts('', listed), [])
            found = build.fonts(fonts, listed)
            self.assertEqual(found, [('plain', fonts / 'plain/LICENSE'), ('other', fonts / 'other/licence.txt')])
            build.demo(out, built, 'v9.9.9', 'f' * 40, found)
            self.assertEqual((out / 'fonts/plain/LICENSE').read_text(), 'the licence of plain')
            self.assertEqual((out / 'fonts/other/licence.txt').read_text(), 'the licence of other')
            self.assertEqual(build.json.loads((out / 'plugins.json').read_text())['fonts'], [
                {'folder': 'plain', 'licence': 'fonts/plain/LICENSE'}, {'folder': 'other', 'licence': 'fonts/other/licence.txt'}])
            # A font without a licence file is never published.
            listed.write_text('bare\n')
            with self.assertRaisesRegex(ValueError, 'the font bare has no licence file'):
                build.fonts(fonts, listed)
            # The plug-in's own list names fonts, the default first.
            named = [line for line in build.FONTS.read_text().splitlines() if line and not line.startswith('#')]
            self.assertEqual(named[:2], ['small_font', 'barstitch_bold'])
            self.assertEqual(len(named), len(set(named)))

    def test_a_change_to_the_drawing_or_its_finished_example_names_another_build(self):
        hashed = [*build.SCRIPTS, 'start.mjs', 'templates/alpine-night.svg', 'templates/alpine-night.vctemplate']
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            (folder / 'templates').mkdir()
            for name in hashed:
                (folder / name).write_bytes((WEB / name).read_bytes())
            self.assertEqual(build.version(folder), build.version(WEB))
            for name in hashed:
                kept = (folder / name).read_bytes()
                (folder / name).write_bytes(kept + b' ')
                self.assertNotEqual(build.version(folder), build.version(WEB), name)
                (folder / name).write_bytes(kept)

    def test_a_file_github_would_refuse_fails_the_build(self):
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / 'small.bin').write_bytes(b'x' * 1000 * 1000)
            self.assertIn('| `small.bin` | 1,000,000 |', build.sizes(Path(folder)))
            with unittest.mock.patch.object(build, 'LARGEST_FILE', 1000 * 1000):
                with self.assertRaisesRegex(ValueError, 'GitHub refuses'):
                    build.sizes(Path(folder))


if __name__ == '__main__':
    unittest.main()
