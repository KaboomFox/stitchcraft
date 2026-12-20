"""Close views with the stitch order of drawn letters (round 5, from order4.py): python3 -I order5.py OUT.png NAME:ELEMENT...
Each row: main | ends,best,all (r4) | ends,best,all,near | C, the region of the element (a piece sewn as rows of a design logo or patch, placement
0) and 0.8 mm round it, at 40 px a mm. Ours from the plan dumps (out/q1s-main, out/q1s-eba, out/q1s-ebn): the element's stitches
coloured by their order (blue first, red last), the stitch into it and out of it grey, other elements' stitches light,
locks black, jumps (gaps between sewn stitches) orange. C from its DST, laid on the drawing by its box's centre as
q1sets.py lays both: every stitch in the region coloured by its order in the file, jumps orange."""
import json, math, sys
from PIL import Image, ImageDraw
sys.path.insert(0, '/home/claude/work/notes/small-text-work'); sys.path.insert(0, '/home/claude/work/notes/quality-loop-work')
import q1sets as Q
import cut_sheets as CS
S, M = 40, 0.8


def kind_of(name): return 'patches' if name[:2] in ('dp', 'qp') else 'logos'


def ours(label, name, el, box=None):
    d = json.load(open(f'out/q1s-{label}/{name}.dump.json')); kind = kind_of(name)
    m = [x for x in json.load(open(f'{Q.QL}/{kind}/design/set.json')) if x['name'] == name][0]
    centre, _ = Q.drawing(kind, m); s = d['sewn']
    xs = [v for q in s for v in (q[4], q[6])]; ys = [v for q in s for v in (q[5], q[7])]
    off = (centre[0] - (min(xs) + max(xs)) / 2, centre[1] - (min(ys) + max(ys)) / 2)
    idx = [i for i, q in enumerate(s) if q[1] is not None and d['elements'][q[1]] == el]
    if box is None:
        px = [v + off[0] for i in idx for v in (s[i][4], s[i][6])]; py = [v + off[1] for i in idx for v in (s[i][5], s[i][7])]
        box = (min(px) - M, min(py) - M, max(px) + M, max(py) + M)
    segs = []
    first, last = min(idx), max(idx)
    for i, q in enumerate(s):
        a = (q[4] + off[0], q[5] + off[1]); b = (q[6] + off[0], q[7] + off[1])
        if i > 0 and math.dist((s[i - 1][6], s[i - 1][7]), (q[4], q[5])) > 0.05:
            segs.append(('jump', (s[i - 1][6] + off[0], s[i - 1][7] + off[1]), a, 0))
        if q[2] == 'Lock': kindq = 'lock'
        elif first <= i <= last and d['elements'][q[1]] == el: kindq = 'own'
        elif i in (first - 1, last + 1): kindq = 'link'
        else: kindq = 'other'
        segs.append((kindq, a, b, (i - first) / max(1, last - first)))
    return box, segs, len(idx)


def c_segs(name, box):
    kind = kind_of(name); m = [x for x in json.load(open(f'{Q.QL}/{kind}/design/set.json')) if x['name'] == name][0]
    centre, _ = Q.drawing(kind, m)
    seg = CS.read(f'{Q.QL}/{kind}/design-st-main/sewn/{name}-C-0.dst')
    pts = [(s[0] / 10, s[1] / 10, s[2] / 10, s[3] / 10, s[4]) for s in seg]
    sewn = [p for p in pts if not p[4]]
    xs = [v for p in sewn for v in (p[0], p[2])]; ys = [v for p in sewn for v in (p[1], p[3])]
    off = (centre[0] - (min(xs) + max(xs)) / 2, centre[1] - (min(ys) + max(ys)) / 2)
    inb = lambda x, y: box[0] <= x <= box[2] and box[1] <= y <= box[3]
    sel = [k for k, p in enumerate(pts) if inb(p[2] + off[0], p[3] + off[1]) or inb(p[0] + off[0], p[1] + off[1])]
    lo, hi = (min(sel), max(sel)) if sel else (0, 1)
    return [('jump' if p[4] else 'own', (p[0] + off[0], p[1] + off[1]), (p[2] + off[0], p[3] + off[1]), (k - lo) / max(1, hi - lo)) for k, p in enumerate(pts) if k in set(sel)]


def panel(box, segs, title):
    W, H = int((box[2] - box[0]) * S), int((box[3] - box[1]) * S)
    im = Image.new('RGB', (W, H + 16), (250, 248, 240)); d = ImageDraw.Draw(im)
    f = lambda p: ((p[0] - box[0]) * S, (p[1] - box[1]) * S + 16)
    for k, a, b, t in segs:
        if k == 'other': d.line([f(a), f(b)], fill=(205, 205, 210), width=2)
    for k, a, b, t in segs:
        if k == 'own': d.line([f(a), f(b)], fill=(int(230 * t), 50, int(230 * (1 - t))), width=2)
        elif k == 'link': d.line([f(a), f(b)], fill=(120, 120, 120), width=2)
        elif k == 'lock': d.line([f(a), f(b)], fill=(0, 0, 0), width=3)
        elif k == 'jump': d.line([f(a), f(b)], fill=(245, 150, 40), width=2)
    d.rectangle((0, 0, W, 15), fill=(255, 255, 255)); d.text((2, 2), title, fill=(0, 0, 0))
    return im


rows = []
out = sys.argv[1]
for spec in sys.argv[2:]:
    name, el = spec.split(':', 1)
    box, sm, nm = ours('main', name, el)
    _, se, ne = ours('eba', name, el, box)
    _, sn, nn = ours('ebn', name, el, box)
    ims = [panel(box, sm, f'{name} {el} main ({nm} st)'), panel(box, se, f'r4 ends,best,all ({ne} st)'), panel(box, sn, f'near ({nn} st)'),
           panel(box, c_segs(name, box), 'C (region)')]
    w = sum(i.width for i in ims) + 20; h = max(i.height for i in ims)
    row = Image.new('RGB', (w, h + 6), 'white'); x = 0
    for i in ims: row.paste(i, (x, 0)); x += i.width + 10
    rows.append(row)
W = max(r.width for r in rows); page = Image.new('RGB', (W, sum(r.height for r in rows)), 'white'); y = 0
for r in rows: page.paste(r, (0, y)); y += r.height
page.save(out); print(out, page.size)
