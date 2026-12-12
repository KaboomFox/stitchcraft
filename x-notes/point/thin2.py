"""EXPERIMENT x/point, part 2: a thin stroke (SC_X_THIN=column) takes a column per side at its corners when
SC_X_CORNERS is on. Fan (x/narrow: one column round the corners) against sides. Nothing here goes into the repository.

    python3 -I thin2.py [run] [pics]
"""
import json, os, sys
from PIL import Image, ImageDraw
import numpy as np
import point as P

KINDS = ['square', 'triangle', 'star8']
WIDTHS = [0.8, 1.0, 1.2]
T = dict(SC_X_BEVEL='1', SC_X_THIN='column')
WAYS = [('fan', dict(T, SC_X_CORNERS='mitre', SC_X_THIN_SIDES_FROM='99')), ('sides mitre', dict(T, SC_X_CORNERS='mitre')),
        ('sides square', dict(T, SC_X_CORNERS='square'))]
HERE = P.HERE

def run():
    rows = []
    for kind in KINDS:
        for w in WIDTHS:
            name = f'{kind}-w{w}'; svg = P.write(kind, w); masks = {4: P.painted(kind, w, 4), P.BIG: P.painted(kind, w, P.BIG)}
            for label, env in WAYS:
                out = f'{HERE}/out/thin-{name}-{P.slug(label)}'
                pts, log = P.plan(svg, out, env)
                if not pts: rows.append(dict(name=name, way=label, failed=True)); continue
                m, _ = P.numbers(pts, masks); m.update(name=name, way=label); rows.append(m)
                print(f"{name:14} {label:12} past {m['past4']:.2f} bare {m['bare4']:.1f} thread {m['thread']:.1f} holes {m['holes']} short {m['shortest']:.2f} long {m['longest']:.2f} st {m['stitches']} j {m['jumps']}", flush=True)
    json.dump(rows, open(f'{HERE}/rows-thin.json', 'w'), indent=1)
    out = ['| sample | way | past stroke mm | bare % | thread mm/mm2 | holes/mm2 | shortest mm | longest mm | stitches | jumps |', '|---|---|---|---|---|---|---|---|---|---|']
    for m in rows:
        if m.get('failed'): out.append(f"| {m['name']} | {m['way']} | failed |"); continue
        out.append(f"| {m['name']} | {m['way']} | {m['past4']:.2f} | {m['bare4']:.1f} | {m['thread']:.1f} | {m['holes']} | {m['shortest']:.2f} | {m['longest']:.2f} | {m['stitches']} | {m['jumps']} |")
    open(f'{HERE}/table-thin.md', 'w').write('\n'.join(out) + '\n'); print('\n'.join(out))

CORNER = {'square': (7, -7), 'triangle': (0, -8), 'star8': (0, -8)}

def pics():
    """Per kind: widths down; fan | sides mitre | sides square across; a 5 mm window round a corner at 60 px/mm and
    the realistic preview (--scale 8) of the whole outline."""
    for kind in KINDS:
        cx, cy = CORNER[kind]; rows = []
        for w in WIDTHS:
            name = f'{kind}-w{w}'; masks = {4: P.painted(kind, w, 4), P.BIG: P.painted(kind, w, P.BIG)}; cells = []
            for label, _ in WAYS:
                out = f'{HERE}/out/thin-{name}-{P.slug(label)}'
                pts = P.dst2json.decode(out + '.dst'); m, segs = P.numbers(pts, masks)
                zoom = P.draw(segs, masks, 60, (cx - 2.5, cy - 2.5, cx + 2.5, cy + 2.5))
                real = P.preview(out + '.pes', out + '-real.png')
                cells.append((label, zoom, real, m))
            rows.append((name, cells))
        cw = 340 + 10; rw = max(c[2].width for _, cs in rows for c in cs if c[2]); rh = max(c[2].height for _, cs in rows for c in cs if c[2])
        k = 300 / max(rw, rh)
        H = 50 + len(rows) * (300 + 300 + 70)
        S = Image.new('RGB', (3 * cw + 20, H), 'white'); dr = ImageDraw.Draw(S)
        dr.text((10, 8), f'{kind}, SC_X_THIN=column: fan | sides mitre | sides square. Top: 5 mm round a corner, 60 px/mm, stroke blue (limit 4). Below: realistic preview --scale 8 (enlarged)', fill='black', font=P.F(15))
        y = 40
        for name, cells in rows:
            for i, (label, zoom, real, m) in enumerate(cells):
                x = 10 + i * cw
                dr.text((x, y), f'{name} {label}', fill='black', font=P.F(15))
                dr.text((x, y + 18), f"past {m['past4']:.2f}, {m['holes']} holes, short {m['shortest']:.2f}, {m['thread']:.0f} mm/mm2, {m['stitches']} st", fill=(80, 80, 80), font=P.F(12))
                S.paste(zoom.crop((0, 0, 300, 300)), (x, y + 38))
                if real: S.paste(real.resize((int(real.width * k), int(real.height * k)), Image.LANCZOS), (x, y + 38 + 306))
            y += 300 + 300 + 70
        S.save(f'{HERE}/pics/thin-{kind}.png'); print('pic', kind, S.size)

if __name__ == '__main__':
    if 'run' in sys.argv: run()
    if 'pics' in sys.argv: pics()
