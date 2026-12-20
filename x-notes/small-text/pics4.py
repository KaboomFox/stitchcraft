"""Round 4 pictures: for each design logo and patch, main | ends,best,all | C, realistic (top) and thickness (bottom),
at SCALE px/mm (placement 0, the scorer's own files). python3 -I pics4.py SCALE [names...] -> pics/r4/sheet-NAME.png"""
import json, os, subprocess, sys
from PIL import Image, ImageDraw
QL = '/home/claude/work/notes/quality-loop-work/sets'; BIN = 'bin/stitch-x4'
sc = sys.argv[1]; want = sys.argv[2:]
os.makedirs('pics/r4', exist_ok=True); os.makedirs('prev/r4', exist_ok=True)
for kind in ('logos', 'patches'):
    for m in json.load(open(f'{QL}/{kind}/design/set.json')):
        n = m['name']
        if want and n not in want: continue
        srcs = [('main', f'{QL}/{kind}/design-st-main/sewn/{n}-main-0.pes'), ('ends,best,all', f'{QL}/{kind}/design-st4-eba/sewn/{n}-main-0.pes'),
                ('C', f'{QL}/{kind}/design-st-main/sewn/{n}-C-0.pes')]
        rows = []
        for style in ('realistic', 'thickness'):
            ims = []
            for lab, p in srcs:
                o = f'prev/r4/{n}-{lab}-{style}-{sc}.png'
                subprocess.run([BIN, 'preview', p, '--style', style, '--scale', sc, '-o', o], capture_output=True)
                ims.append((lab, Image.open(o).convert('RGB')))
            w = sum(im.width for _, im in ims) + 20; h = max(im.height for _, im in ims) + 16
            row = Image.new('RGB', (w, h), 'white'); d = ImageDraw.Draw(row); x = 0
            for lab, im in ims:
                row.paste(im, (x, 16)); d.text((x + 2, 2), f'{n} {lab} {style}', fill=(0, 0, 0)); x += im.width + 10
            rows.append(row)
        W = max(r.width for r in rows); H = sum(r.height for r in rows)
        page = Image.new('RGB', (W, H), 'white'); y = 0
        for r in rows: page.paste(r, (0, y)); y += r.height
        page.save(f'pics/r4/sheet-{n}.png'); print(f'pics/r4/sheet-{n}.png', page.size, flush=True)
