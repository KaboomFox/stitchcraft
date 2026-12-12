"""EXPERIMENT x/point, the lead's follow-ups to part 1: the cap as C reaches (SC_X_POINT=corner), the point's last
millimetre as a running stitch (SC_X_POINT=run), and the join by the corner's angle (SC_X_CORNERS=angle). Reach is
also given net of the pull compensation: past the limit-4 stroke less past the limit-100 one (which only the
sides' pull reaches). Nothing here goes into the repository.

    python3 -I ideas.py [run] [pics]
"""
import json, os, sys
from PIL import Image, ImageDraw
import point as P

B = dict(SC_X_BEVEL='1')
POINTS = [('base', dict(B, SC_X_CORNERS='mitre')), ('point 1', dict(B, SC_X_CORNERS='mitre', SC_X_POINT='1')),
          ('point corner', dict(B, SC_X_CORNERS='mitre', SC_X_POINT='corner')), ('point run', dict(B, SC_X_CORNERS='mitre', SC_X_POINT='run')), ('C', None)]
JOINS = [('mitre', dict(B, SC_X_CORNERS='mitre', SC_X_POINT='1')), ('square', dict(B, SC_X_CORNERS='square', SC_X_POINT='1')),
         ('angle', dict(B, SC_X_CORNERS='angle', SC_X_POINT='1'))]
HERE = P.HERE

def measure(kinds, ways, tag):
    rows = []
    for kind in kinds:
        for w in P.WIDTHS:
            name = f'{kind}-w{w}'; svg = P.write(kind, w); masks = {4: P.painted(kind, w, 4), P.BIG: P.painted(kind, w, P.BIG)}
            for label, env in ways:
                out = f'{HERE}/out/{tag}-{name}-{P.slug(label)}'
                if env is None:
                    src = f'{HERE}/out/{name}-C'
                    if not os.path.exists(src + '.dst'):
                        if not P.C_BIN: continue
                        P.plan_c(svg, src)
                    pts = P.dst2json.decode(src + '.dst'); shift = P.registered(pts, masks[4])
                    os.system(f'cp {src}.dst {out}.dst; cp {src}.pes {out}.pes')
                else:
                    pts, log = P.plan(svg, out, env); shift = (0.0, 0.0)
                    if not pts: rows.append(dict(name=name, way=label, failed=True)); continue
                m, _ = P.numbers(pts, masks, shift); m.update(name=name, way=label, net=m['past4'] - m[f'past{P.BIG}'])
                rows.append(m)
                print(f"{name:14} {label:12} past4 {m['past4']:.2f} net {m['net']:.2f} out {m['outside4']:.1f} thread {m['thread']:.1f} holes {m['holes']} long {m['longest']:.2f} short {m['shortest']:.2f} st {m['stitches']} j {m['jumps']}", flush=True)
    json.dump(rows, open(f'{HERE}/rows-{tag}.json', 'w'), indent=1)
    t = ['| sample | way | past stroke (limit 4) mm | net of pull mm | thread outside the stroke mm2 | thread mm/mm2 | holes/mm2 | longest mm | shortest mm | stitches | jumps |', '|---|---|---|---|---|---|---|---|---|---|---|']
    for m in rows:
        if m.get('failed'): t.append(f"| {m['name']} | {m['way']} | failed |"); continue
        t.append(f"| {m['name']} | {m['way']} | {m['past4']:.2f} | {m['net']:.2f} | {m['outside4']:.1f} | {m['thread']:.1f} | {m['holes']} | {m['longest']:.2f} | {m['shortest']:.2f} | {m['stitches']} | {m['jumps']} |")
    open(f'{HERE}/table-{tag}.md', 'w').write('\n'.join(t) + '\n'); print('\n'.join(t))

def pics(kinds, ways, tag, widths=(2.4,)):
    for kind in kinds:
        for w in widths:
            name = f'{kind}-w{w}'; masks = {4: P.painted(kind, w, 4), P.BIG: P.painted(kind, w, P.BIG)}
            p, _ = P.shape(kind); import numpy as np; A = np.array(p); mg = 1.2 + w + 1.5
            box = (A[:, 0].min() - mg, A[:, 1].min() - mg, A[:, 0].max() + mg, A[:, 1].max() + mg)
            cells = []
            for label, env in ways:
                out = f'{HERE}/out/{tag}-{name}-{P.slug(label)}'
                if not os.path.exists(out + '.dst'): continue
                pts = P.dst2json.decode(out + '.dst'); shift = P.registered(pts, masks[4]) if env is None else (0.0, 0.0)
                m, segs = P.numbers(pts, masks, shift)
                real = P.preview(out + '.pes', out + '-real.png')
                cells.append((label, P.draw(segs, masks, 30, box), real, m))
            cw = max(c[1].width for c in cells) + 12
            reals = []
            for c in cells:
                r = c[2]; k = min(3.0, (cw - 12) / r.width) if r else 1; reals.append(r.resize((int(r.width * k), int(r.height * k)), Image.LANCZOS) if r else None)
            H = 70 + cells[0][1].height + 12 + max(r.height for r in reals if r) + 10
            S = Image.new('RGB', (cw * len(cells) + 12, H), 'white'); dr = ImageDraw.Draw(S)
            dr.text((10, 6), f'{name}: ' + ' | '.join(c[0] for c in cells) + '. Thread 0.4 mm; stroke painted with limit 4 (blue), 100 (orange); realistic preview --scale 8 (enlarged)', fill='black', font=P.F(15))
            for i, ((label, im, _, m), real) in enumerate(zip(cells, reals)):
                x = 10 + i * cw
                dr.text((x, 28), label, fill='black', font=P.F(16))
                dr.text((x, 48), f"past {m['past4']:.2f} (net {m['past4'] - m[f'past{P.BIG}']:.2f}) mm, {m['holes']} holes, {m['thread']:.0f} mm/mm2, short {m['shortest']:.2f}", fill=(80, 80, 80), font=P.F(12))
                S.paste(im, (x, 70))
                if real: S.paste(real, (x, 70 + im.height + 12))
            S.save(f'{HERE}/pics/{tag}-{name}.png'); print('pic', tag, name, S.size, flush=True)

if __name__ == '__main__':
    a = sys.argv[1:]
    if 'run' in a:
        measure(['heart', 'drop', 'crescent', 'vee'], POINTS, 'tips')
        measure(['square', 'triangle', 'diamond', 'star'], JOINS, 'joins')
    if 'pics' in a:
        pics(['heart', 'drop', 'crescent', 'vee'], POINTS, 'tips', (1.5, 2.4, 4))
        pics(['square', 'triangle', 'diamond', 'star'], JOINS, 'joins', (2.4,))
