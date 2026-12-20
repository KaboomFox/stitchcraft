"""Close views with the stitch order drawn: python3 -I order.py OUT.png IDX:GLYPH [IDX:GLYPH...]
For each corpus text and glyph (plan dump element index), main | ends | rows | both: that glyph's stitches from the
plan dump at 40 px/mm, coloured by the order they are sewn (blue first, red last), locks black, travel grey, the moves
into and out of the glyph orange, the first needle point a green dot and the last a red ring; C beside them, its DST
cut to the same box (all its stitches there, same colouring by order, jumps orange)."""
import json, os, subprocess, sys, colorsys
from PIL import Image, ImageDraw
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, '/home/claude/work/notes/quality-loop-work')
import cut_sheets as CS
rows = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json')); CORPUS = '/root/.cache/stitchcraft/corpus'
QL = '/home/claude/work/notes/quality-loop-work'; S = 40; M = 0.6
VARS = [('main', ''), ('ends', 'ends'), ('rows', 'rows'), ('both', 'ends,rows')]
if os.environ.get('ORDER_VARS'):
    VARS = [(v.split('=')[0], v.split('=')[1].replace('+', ',')) for v in os.environ['ORDER_VARS'].split(';')]
col = lambda t: tuple(int(255 * v) for v in colorsys.hsv_to_rgb(0.66 * (1 - t), 0.9, 0.8))
def dump(i, var):
    m = rows[i]; p = f'{HERE}/out/order.json'
    subprocess.run([f'{HERE}/bin/stitch-x', 'lettering', m['text'], '--font', os.path.join(CORPUS, m['font']), '--height', str(m['h']), '-o', f'{HERE}/out/order.dst'],
                   env=dict(os.environ, SC_X_DUMP_PLAN=p, SC_X_SMALL=var), capture_output=True)
    return json.load(open(p))
def panel(stitches, box, title, into=None):
    x0, y0, x1, y1 = box; im = Image.new('RGB', (int((x1 - x0) * S) + 2, int((y1 - y0) * S) + 16), (246, 243, 236)); d = ImageDraw.Draw(im)
    f = lambda x, y: ((x - x0) * S, (y - y0) * S + 14); n = max(1, len(stitches) - 1)
    for k, (a, b, kind) in enumerate(stitches):
        c = {'Lock': (0, 0, 0), 'Travel': (150, 150, 150), 'move': (240, 140, 40)}.get(kind, col(k / n))
        d.line([f(*a), f(*b)], fill=c, width=3 if kind == 'move' else 2)
    sew = [s for s in stitches if s[2] != 'move']
    if sew:
        (ax, ay), (bx, by) = f(*sew[0][0]), f(*sew[-1][1])
        d.ellipse([ax - 5, ay - 5, ax + 5, ay + 5], fill=(0, 170, 0)); d.ellipse([bx - 7, by - 7, bx + 7, by + 7], outline=(220, 0, 0), width=2)
    d.text((2, 1), title, fill=(0, 0, 0)); return im
out = []
for arg in sys.argv[2:]:
    i, g = map(int, arg.split(':')); m = rows[i]; panels = []; box = None
    for name, var in VARS:
        dd = dump(i, var); s = dd['sewn']; mine = [k for k, q in enumerate(s) if q[1] == g]
        if box is None:
            xs = [v for k in mine for v in (s[k][4], s[k][6])]; ys = [v for k in mine for v in (s[k][5], s[k][7])]
            box = (min(xs) - M, min(ys) - M, max(xs) + M, max(ys) + M)
            ours_min = (min(min(q[4], q[6]) for q in s), min(min(q[5], q[7]) for q in s), max(max(q[4], q[6]) for q in s), max(max(q[5], q[7]) for q in s))
        st = [((s[k][4], s[k][5]), (s[k][6], s[k][7]), s[k][2]) for k in mine]
        before, after = mine[0] - 1, mine[-1] + 1
        if before >= 0: st.insert(0, ((s[before][6], s[before][7]), (s[mine[0]][4], s[mine[0]][5]), 'move'))
        if after < len(s): st.append(((s[mine[-1]][6], s[mine[-1]][7]), (s[after][4], s[after][5]), 'move'))
        panels.append(panel(st, box, f'{name}: {len(mine)} st'))
    seg = CS.read(f'{QL}/corpus-look/c/{i:04d}.dst')
    # C's DST is in 0.1 mm with y flipped by the reader; placed so that the centre of its needle stitches' box is ours'.
    nx = [v / 10 for q in seg if not q[4] for v in (q[0], q[2])]; ny = [v / 10 for q in seg if not q[4] for v in (q[1], q[3])]
    dx = (ours_min[0] + ours_min[2]) / 2 - (min(nx) + max(nx)) / 2; dy = (ours_min[1] + ours_min[3]) / 2 - (min(ny) + max(ny)) / 2
    c = [((q[0] / 10 + dx, q[1] / 10 + dy), (q[2] / 10 + dx, q[3] / 10 + dy), 'move' if q[4] else 'C') for q in seg]
    c = [q for q in c if all(box[0] <= p[0] <= box[2] and box[1] <= p[1] <= box[3] for p in q[:2])]
    panels.append(panel(c, box, 'C (placed by the centre of its box)'))
    w = sum(p.width for p in panels) + 8 * len(panels); h = max(p.height for p in panels) + 16
    row = Image.new('RGB', (w, h), 'white'); d = ImageDraw.Draw(row); d.text((2, 1), f"{i} {m['h']} mm {m['text']} glyph {g}", fill=(0, 0, 0)); x = 0
    for p in panels: row.paste(p, (x, 16)); x += p.width + 8
    out.append(row)
W = max(r.width for r in out); page = Image.new('RGB', (W, sum(r.height for r in out)), 'white'); y = 0
for r in out: page.paste(r, (0, y)); y += r.height
page.save(sys.argv[1]); print(sys.argv[1], page.size)
