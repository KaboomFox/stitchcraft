"""Round 6 item 2: moves between pieces, on top of pieces sewn before (seen) or under pieces sewn after (hidden).
python3 -I moves6.py LABEL=BIN [LABEL=BIN...] [--list NAME...] (design logos, patches, text; never unseen)
From plan dumps (SC_X_DUMP_PLAN, out/moves6/NAME-LABEL.dump.json; typed texts with `lettering`): a move is the way from
one stitch to the next where the element changes or the needle jumps (a gap over 0.05 mm): a jump (its straight line),
or the first stitch of a piece reached by a sewn move. A piece's face: its stitches drawn 0.4 mm wide at 8 px a mm,
closed by 2 px (the gaps between its rows). Along the move every 0.05 mm: on the face of a piece whose first stitch
comes before the move and of none after = seen; under a piece sewn after = hidden. A move with more than 1 mm seen
crosses the face of a sewn piece. Per picture: such moves (all, and jumps among them), and the scorer's visible jumps."""
import json, math, os, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage
QL = '/home/claude/work/notes/quality-loop-work/sets'; K = 8; STEP = 0.05
SCORED = {'main': 'st-main', 'near': 'st5-ebn', 'r6': 'st6-r6'}
args = sys.argv[1:]; lst = []
if '--list' in args: i = args.index('--list'); lst = args[i + 1:]; args = args[:i]
builds = [a.split('=', 1) for a in args]
os.makedirs('out/moves6', exist_ok=True)


def dump(lb, binp, kind, m):
    p = f"out/moves6/{m['name']}-{lb}.dump.json"
    if not os.path.exists(p):
        if m.get('typed'):
            L = m['letter']; cmd = [binp, 'lettering', L['words'], '--font', L['font'], '--height', str(L['height'])]
        else: cmd = [binp, 'plan', f"{QL}/{kind}/design/svg/{m['name']}.svg", '--auto']
        subprocess.run(cmd + ['-o', f'out/moves6/{m["name"]}-{lb}.pes'], env=dict(os.environ, SC_X_DUMP_PLAN=p), capture_output=True)
    return json.load(open(p))


def moves(d):
    s = d['sewn']; xs = [v for q in s for v in (q[4], q[6])]; ys = [v for q in s for v in (q[5], q[7])]
    x0, y0 = min(xs) - 2, min(ys) - 2; W, H = int((max(xs) - x0 + 2) * K), int((max(ys) - y0 + 2) * K)
    first = {}
    for i, q in enumerate(s): first.setdefault(q[1], i)
    faces = {}
    for e in first:
        im = Image.new('L', (W, H), 0); dr = ImageDraw.Draw(im)
        for q in s:
            if q[1] == e: dr.line([((q[4] - x0) * K, (q[5] - y0) * K), ((q[6] - x0) * K, (q[7] - y0) * K)], fill=1, width=3)
        faces[e] = ndimage.binary_closing(np.array(im) > 0, iterations=2)
    out = []
    for i in range(1, len(s)):
        a, b = s[i - 1], s[i]
        gap = math.hypot(b[4] - a[6], b[5] - a[7])
        if gap > 0.05: p, q, kind = (a[6], a[7]), (b[4], b[5]), 'jump'
        elif a[1] != b[1]: p, q, kind = (b[4], b[5]), (b[6], b[7]), 'sewn'
        else: continue
        L = math.hypot(q[0] - p[0], q[1] - p[1]); n = max(1, int(L / STEP))
        seen = hidden = 0.0
        for k in range(n):
            t = (k + 0.5) / n; x, y = int((p[0] + (q[0] - p[0]) * t - x0) * K), int((p[1] + (q[1] - p[1]) * t - y0) * K)
            before = any(faces[e][y, x] for e, f in first.items() if f < i)
            after = any(faces[e][y, x] for e, f in first.items() if f >= i and not (e == a[1] and f < i))
            if after: hidden += L / n
            elif before: seen += L / n
        out.append(dict(i=i, kind=kind, frm=d['elements'][a[1]], to=d['elements'][b[1]], L=round(L, 2), seen=round(seen, 2), hidden=round(hidden, 2),
                        p=(round(p[0], 1), round(p[1], 1)), q=(round(q[0], 1), round(q[1], 1))))
    return out


table = {}
for kind in ('logos', 'patches', 'text'):
    for m in json.load(open(f'{QL}/{kind}/design/set.json')):
        n = m['name']
        if lst and n not in lst: continue
        row = []
        for lb, binp in builds:
            mv = moves(dump(lb, binp, kind, m))
            seen = [x for x in mv if x['seen'] > 1.0]
            rp = f'{QL}/{kind}/design-{SCORED.get(lb, "-")}/rows/{n}.json'
            vis = json.load(open(rp))['main']['jumps_visible'] if os.path.exists(rp) else None
            row.append((lb, len(seen), sum(x['kind'] == 'jump' for x in seen), vis, mv))
            if lst:
                print(f'\n#### {n} {lb}: {len(mv)} moves; {len(seen)} cross a sewn face by > 1 mm; scorer visible jumps {vis}\n')
                print('| # | kind | from | to | length mm | seen mm | hidden mm | at |\n|---|---|---|---|---|---|---|---|')
                for x in mv:
                    if x['frm'] != x['to'] or x['kind'] == 'jump':
                        print(f"| {x['i']} | {x['kind']} | {x['frm']} | {x['to']} | {x['L']} | {x['seen']}{' **' if x['seen'] > 1 else ''} | {x['hidden']} | {x['p']} -> {x['q']} |")
        table[n] = row
        if not lst: print(n, ' | '.join(f'{lb}: face-crossing {c} (jumps {j}), scorer visible {v}' for lb, c, j, v, _ in row), flush=True)
