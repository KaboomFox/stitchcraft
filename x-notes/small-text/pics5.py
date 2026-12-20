"""Round 5 pictures: realistic previews (jump threads left to cut drawn) main | ends,best,all (r4) | near | C for every
design logo, patch and text whose threads to cut or visible jumps differ from main's, or past the drawn edge by more than
0.1 mm (near against main). python3 -I pics5.py SCALE -> pics/r5/real-NAME.png; with --sheet: pics/r5/sheet-all-K.png,
main | near, every one of the 45 pictures, small."""
import json, os, subprocess, sys
from PIL import Image, ImageDraw
QL = '/home/claude/work/notes/quality-loop-work/sets'; BIN = 'bin/stitch-x5'
sc = sys.argv[1]; sheet = '--sheet' in sys.argv
os.makedirs('pics/r5', exist_ok=True); os.makedirs('prev/r5', exist_ok=True)
row = lambda kind, lab, n: json.load(open(f'{QL}/{kind}/design-{lab}/rows/{n}.json'))['main']


def prev(p, o):
    if not os.path.exists(o): subprocess.run([BIN, 'preview', p, '--style', 'realistic', '--scale', sc, '-o', o], capture_output=True)
    return Image.open(o).convert('RGB')


def strip(n, srcs):
    ims = [(lab, prev(p, f'prev/r5/{n}-{lab}-{sc}.png')) for lab, p in srcs]
    w = sum(im.width for _, im in ims) + 10 * len(ims); h = max(im.height for _, im in ims) + 16
    r = Image.new('RGB', (w, h), 'white'); d = ImageDraw.Draw(r); x = 0
    for lab, im in ims: r.paste(im, (x, 16)); d.text((x + 2, 2), f'{n} {lab}', fill=(0, 0, 0)); x += im.width + 10
    return r


strips = []
for kind in ('logos', 'patches', 'text'):
    for m in json.load(open(f'{QL}/{kind}/design/set.json')):
        n = m['name']; S = lambda lab, who='main': f'{QL}/{kind}/design-{lab}/sewn/{n}-{who}-0.pes'
        if sheet:
            strips.append(strip(n, [('main', S('st-main')), ('near', S('st5-ebn'))])); continue
        a, b = row(kind, 'st-main', n), row(kind, 'st5-ebn', n)
        if a['moves'] == b['moves'] and a['jumps_visible'] == b['jumps_visible'] and abs(a['past'] - b['past']) <= 0.1: continue
        s = strip(n, [('main', S('st-main')), ('r4', S('st4-eba')), ('near', S('st5-ebn')), ('C', S('st-main', 'C'))])
        s.save(f'pics/r5/real-{n}.png'); print(f'pics/r5/real-{n}.png', s.size, f"cuts {a['moves']}->{b['moves']} jumps {a['jumps_visible']}->{b['jumps_visible']} past {a['past']:.2f}->{b['past']:.2f}", flush=True)
if sheet:
    k, page, y = 1, [], 0
    for s in strips:
        page.append(s); y += s.height
        if y > 2400 or s is strips[-1]:
            W = max(p.width for p in page); im = Image.new('RGB', (W, sum(p.height for p in page)), 'white'); yy = 0
            for p in page: im.paste(p, (0, yy)); yy += p.height
            im.save(f'pics/r5/sheet-all-{k}.png'); print(f'pics/r5/sheet-all-{k}.png', im.size); k += 1; page, y = [], 0
