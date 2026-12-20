"""Dense sheets of every corpus text that changes between two labels: A | B | C per cell, needle stitches only from
the DST files (jumps as thin orange lines), each panel at the same scale. python3 -I sheets.py A B [SCALE]
Writes pics/sheet-A-B-NN.png; the cell's label: index, face, height, text and the three thickest readings."""
import json, os, sys
from PIL import Image, ImageDraw
sys.path.insert(0, '/home/claude/work/notes/quality-loop-work')
import cut_sheets as C
QL = '/home/claude/work/notes/quality-loop-work'
A, B = sys.argv[1], sys.argv[2]; SC = float(sys.argv[3]) if len(sys.argv) > 3 else 9.0
a = json.load(open(f'corpus/{A}.json')); b = json.load(open(f'corpus/{B}.json')); crow = json.load(open(f'{QL}/corpus-look/c-rows.json'))
HS = {int(h) for h in os.environ.get('SHEET_H', '').split(',') if h}  # only these heights (mm), when set
changed = [i for i in range(len(a)) if a[i].get('hash') != b[i].get('hash') and (not HS or crow[i]['h'] in HS)]
COLS = [(30, 50, 120), (20, 110, 60), (120, 40, 40)]
def draw(dst, col):
    seg = C.read(dst) if os.path.exists(dst) else []
    if not seg: return Image.new('RGB', (60, 30), (255, 220, 220))
    xs = [v for q in seg for v in (q[0], q[2])]; ys = [v for q in seg for v in (q[1], q[3])]
    x0, y0 = min(xs), min(ys)
    im = Image.new('RGB', (int((max(xs) - x0) / 10 * SC) + 10, int((max(ys) - y0) / 10 * SC) + 10), (244, 240, 232)); dr = ImageDraw.Draw(im)
    f = lambda x, y: ((x - x0) / 10 * SC + 5, (y - y0) / 10 * SC + 5)
    for q in seg:
        if q[4]: dr.line([f(q[0], q[1]), f(q[2], q[3])], fill=(240, 150, 90), width=1)
    for q in seg:
        if not q[4]: dr.line([f(q[0], q[1]), f(q[2], q[3])], fill=col, width=1)
    return im
cells = []
for i in changed:
    ps = [draw(f'corpus/{A}/{i:04d}.dst', COLS[0]), draw(f'corpus/{B}/{i:04d}.dst', COLS[1]), draw(f'{QL}/corpus-look/c/{i:04d}.dst', COLS[2])]
    r = crow[i]; ct = r['c']['thick'] if r['c'] else 0
    im = Image.new('RGB', (sum(p.width for p in ps) + 12, max(p.height for p in ps) + 14), 'white'); dr = ImageDraw.Draw(im)
    dr.text((2, 1), f"{i} {r['fam']} {r['h']}mm {r['text']}  {a[i]['thick']:.2f} | {b[i]['thick']:.2f} | C {ct:.2f}", fill=(60, 60, 60))
    x = 0
    for p in ps: im.paste(p, (x, 14)); x += p.width + 6
    cells.append(im)
W, H = 1800, 2000; page = Image.new('RGB', (W, H), 'white'); x = y = rowh = 0; n = 1
def save():
    global n
    p = f'pics/sheet-{A}-{B}-{n:02d}.png'; page.crop((0, 0, W, max(1, y + rowh))).save(p); print(p); n += 1
for im in cells:
    if x + im.width > W: x = 0; y += rowh + 6; rowh = 0
    if y + im.height > H: save(); page = Image.new('RGB', (W, H), 'white'); x = y = rowh = 0
    page.paste(im, (x, y)); x += im.width + 14; rowh = max(rowh, im.height)
save()
