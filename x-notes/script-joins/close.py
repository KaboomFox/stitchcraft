"""Close views: for each corpus index, main | join | C, realistic (top) and thickness (bottom), at SCALE px/mm.
python3 -I close.py OUT.png SCALE IDX..."""
import subprocess, sys
from PIL import Image, ImageDraw
QL = '/home/claude/work/notes/quality-loop-work'
out, sc, idx = sys.argv[1], sys.argv[2], [int(x) for x in sys.argv[3:]]
import os; B2 = os.environ.get('CLOSE_B', 'join')
B = 'bin/stitch-main'
rows = []
for i in idx:
    srcs = [('main', f'corpus/main/{i:04d}.dst'), (B2, f'corpus/{B2}/{i:04d}.dst'), ('C', f'{QL}/corpus-look/c/{i:04d}.dst')]
    for style in ('realistic', 'thickness'):
        ims = []
        for name, p in srcs:
            o = f'prev/{i:04d}-{name}-{style}-{sc}.png'
            subprocess.run([B, 'preview', p, '--style', style, '--scale', sc, '-o', o], capture_output=True)
            ims.append((name, Image.open(o).convert('RGB')))
        w = sum(im.width for _, im in ims) + 20; h = max(im.height for _, im in ims) + 16
        row = Image.new('RGB', (w, h), 'white'); d = ImageDraw.Draw(row); x = 0
        for name, im in ims:
            row.paste(im, (x, 16)); d.text((x + 2, 2), f'{i} {name} {style}', fill=(0, 0, 0)); x += im.width + 10
        rows.append(row)
W = max(r.width for r in rows); H = sum(r.height for r in rows)
page = Image.new('RGB', (W, H), 'white'); y = 0
for r in rows: page.paste(r, (0, y)); y += r.height
page.save(out); print(out, page.size)
