"""Round 6 pictures: realistic previews (jump threads left to cut drawn) main | near (r5) | round 6 | C for every
design logo, patch and text whose threads to cut or visible jumps differ from main's, or past the drawn edge by more than
0.1 mm, or thickest by more than 0.1 (round 6 against round 5), and the 13 the brief names. python3 -I pics5.py SCALE -> pics/r6/real-NAME.png; with --sheet: pics/r6/sheet-all-K.png,
main | near, every one of the 45 pictures, small."""
import json, os, subprocess, sys
from PIL import Image, ImageDraw
QL = '/home/claude/work/notes/quality-loop-work/sets'; BIN = 'bin/stitch-x6'
sc = sys.argv[1]; sheet = '--sheet' in sys.argv
os.makedirs('pics/r6', exist_ok=True); os.makedirs('prev/r6', exist_ok=True)
row = lambda kind, lab, n: json.load(open(f'{QL}/{kind}/design-{lab}/rows/{n}.json'))['main']


def prev(p, o):
    if not os.path.exists(o): subprocess.run([BIN, 'preview', p, '--style', 'realistic', '--scale', sc, '-o', o], capture_output=True)
    return Image.open(o).convert('RGB')


def strip(n, srcs):
    ims = [(lab, prev(p, f'prev/r6/{n}-{lab}-{sc}.png')) for lab, p in srcs]
    w = sum(im.width for _, im in ims) + 10 * len(ims); h = max(im.height for _, im in ims) + 16
    r = Image.new('RGB', (w, h), 'white'); d = ImageDraw.Draw(r); x = 0
    for lab, im in ims: r.paste(im, (x, 16)); d.text((x + 2, 2), f'{n} {lab}', fill=(0, 0, 0)); x += im.width + 10
    return r


strips = []
for kind in ('logos', 'patches', 'text'):
    for m in json.load(open(f'{QL}/{kind}/design/set.json')):
        n = m['name']; S = lambda lab, who='main': f'{QL}/{kind}/design-{lab}/sewn/{n}-{who}-0.pes'
        if sheet:
            strips.append(strip(n, [('main', S('st-main')), ('r6', S('st6-r6'))])); continue
        a, b = row(kind, 'st5-ebn', n), row(kind, 'st6-r6', n)
        LIST = ('ql09', 'ql10', 'ql11', 'qp10', 'qt02', 'qt07', 'dp5', 'qp12', 'qt05', 'qt10', 'qt14', 'ql08', 'dl6')
        if n.split('-')[0] not in LIST and a['moves'] == b['moves'] and a['jumps_visible'] == b['jumps_visible'] and abs(a['past'] - b['past']) <= 0.1 and abs(a['thick'] - b['thick']) <= 0.1: continue
        s = strip(n, [('main', S('st-main')), ('r5', S('st5-ebn')), ('r6', S('st6-r6')), ('C', S('st-main', 'C'))])
        s.save(f'pics/r6/real-{n}.png'); print(f'pics/r6/real-{n}.png', s.size, f"cuts {a['moves']}->{b['moves']} jumps {a['jumps_visible']}->{b['jumps_visible']} past {a['past']:.2f}->{b['past']:.2f}", flush=True)
if sheet:
    k, page, y = 1, [], 0
    for s in strips:
        page.append(s); y += s.height
        if y > 2400 or s is strips[-1]:
            W = max(p.width for p in page); im = Image.new('RGB', (W, sum(p.height for p in page)), 'white'); yy = 0
            for p in page: im.paste(p, (0, yy)); yy += p.height
            im.save(f'pics/r6/sheet-all-{k}.png'); print(f'pics/r6/sheet-all-{k}.png', im.size); k += 1; page, y = [], 0
