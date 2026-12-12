"""EXPERIMENT x/point, part 3: SC_X_STEM_WIDER applied before the room kept between a glyph's strokes (REQ-FONT-061).
'before' is the x/fixes build (bin/stitch-base: the widening added after the room), 'after' this branch; both with
SC_X_STEM_WIDER=0.2, and base (no widening) beside them. Measures reuse x-narrow-work's letters.py and common.py.
Fonts stay outside the repository.

    python3 -I letters3.py
"""
import os, sys, json
import numpy as np
from PIL import Image, ImageDraw
import shapely, shapely.affinity
from shapely.ops import unary_union
sys.path.insert(0, '/home/claude/work/notes/x-narrow-work')
import common
HERE = '/home/claude/work/notes/x-point-work'
NEW = '/home/claude/work/targets/x-point/debug/stitch'
OLD = HERE + '/bin/stitch-base'
common.BR = NEW
import letters as L  # x-narrow's: glyphs, stems, counters, align (its own __main__ does not run)
from common import segs_of, numbers, Raster, envelope, F, run

SIZES = (5, 6, 8)
AGAIN = 'again' in sys.argv  # measure the files already sewn
WAYS = [('base', NEW, {}), ('wider 0.2 before', OLD, {'SC_X_STEM_WIDER': '0.2'}), ('wider 0.2 after', NEW, {'SC_X_STEM_WIDER': '0.2'})]


def counters(gl):
    out = []
    for ch, geom in gl:
        if ch not in 'apdoe': continue
        for poly in getattr(geom, 'geoms', [geom]):
            for ring in poly.interiors: out.append((ch, shapely.geometry.Polygon(ring)))
    return out


def e_gaps(r, e_geom):
    """The bare gaps between the E's arms: at x every 0.05 mm over the middle arm's length (0.6 mm past the stem's
    drawn edge, where its widened stitches end, to 0.3 mm in from the arm's end), the bare runs between covered ones in the E's height; the narrowest upper and lower gap."""
    x0, y0, x1, y1 = e_geom.bounds
    # the stem's right edge: the E cut across at its middle height, its first part's right end
    mid = (y0 + y1) / 2
    rights = []
    for y in np.linspace(y0 + 0.02, y1 - 0.02, 200):
        cut = e_geom.intersection(shapely.geometry.LineString([(x0 - 1, y), (x1 + 1, y)]))
        if cut.is_empty: continue
        rights.append(max(p.bounds[2] for p in getattr(cut, 'geoms', [cut])))
    stem_right = min(rights)
    arm_end = min(v for v in rights if v > stem_right + 0.5)
    ups, downs = [], []
    for x in np.arange(stem_right + 0.6, arm_end - 0.3, 0.05):
        ys = np.arange(y0 - 0.3, y1 + 0.3, 0.02)
        cov = np.array([r.at(x, y) for y in ys])
        runs = []; k = 0
        while k < len(cov):
            if not cov[k]:
                j = k
                while j < len(cov) and not cov[j]: j += 1
                if k > 0 and j < len(cov): runs.append((ys[k], (j - k) * 0.02))
                k = j
            else: k += 1
        # the gaps between the arms: bare runs in the E's upper and lower halves
        up = [g for y, g in runs if y < mid]; dn = [g for y, g in runs if y >= mid]
        ups.append(max(up) if up else 0.0); downs.append(max(dn) if dn else 0.0)
    return float(min(ups)), float(min(downs)), float(np.median(ups)), float(np.median(downs))


def main():
    rows = []; previews = {}
    for face in L.FONTS:
        for size in SIZES:
            gl, xh = L.glyphs(face, size); text = unary_union([g for _, g in gl]); st = L.stems(gl, size, xh); cs = counters(gl)
            e_geom = next(g for c, g in gl if c == 'E')
            for label, binary, env in WAYS:
                out = f'{HERE}/out/letters-{face}-{size}-{label.replace(" ", "-")}'
                if not (AGAIN and os.path.exists(out + '.dst')):
                    rc, log = run([binary, 'lettering', '--font', L.FONTS[face], '--height', str(size), '-o', out + '.pes', L.TEXT], env)
                    if rc: print('FAILED', out, log[-300:]); continue
                    run([NEW, 'convert', '-o', out + '.dst', out + '.pes'])
                pts = common.dst2json.decode(out + '.dst'); a, segs = segs_of(pts); m = numbers(pts)
                dx, dy = L.align(segs, text)
                tb = shapely.affinity.translate(text, dx, dy).bounds; r = Raster(segs, (tb[0] - 2, tb[1] - 2, tb[2] + 2, tb[3] + 2), 50)
                m['stems'] = [(ch, ow, float(np.median([envelope(r, c + [dx, dy], (1.0, 0.0), window=0.2) for c in cs_]))) for ch, cs_, ow in st]
                bare_c = []
                for ch, hole in cs:
                    h = shapely.affinity.translate(hole, dx, dy)
                    im = Image.new('1', (r.a.shape[1], r.a.shape[0]), 0); ImageDraw.Draw(im).polygon([r.to(*p) for p in h.exterior.coords], fill=1)
                    inside = np.array(im, bool); bare_c.append((ch, hole.area, float((inside & ~r.a).sum() / r.px ** 2)))
                m['counters'] = bare_c
                m['e_gaps'] = e_gaps(r, shapely.affinity.translate(e_geom, dx, dy))
                e_out = e_gaps_outline(e_geom)
                m.update(face=face, size=size, way=label, e_outline=e_out)
                rows.append(m)
                rc, plog = (0, '') if AGAIN and os.path.exists(out + '-real.png') else run([NEW, 'preview', '--style', 'realistic', '--scale', '8', '-o', out + '-real.png', out + '.pes'])
                previews[(face, size, label)] = Image.open(out + '-real.png').convert('RGB') if rc == 0 else None
                im = common.draw(pts, 30, shapely.affinity.translate(text, dx, dy)); im.save(out + '-diagram.png')
                print(face, size, label, m['stitches'], m['moves'], 'E gaps', [round(v, 2) for v in m['e_gaps']], 'outline', [round(v, 2) for v in e_out],
                      [f'{c}:{o:.2f}->{s:.2f}' for c, o, s in m['stems']], [f'{c}:{a:.2f}->{b:.2f}' for c, a, b in bare_c], flush=True)
    json.dump(rows, open(f'{HERE}/rows-letters.json', 'w'), indent=1)
    with open(f'{HERE}/table-letters.md', 'w') as f:
        f.write('E gaps: the bare gap between the E\'s arms (upper / lower), its narrowest and its median along the middle arm, mm, outline -> sewn (thread drawn 0.4 mm). Stems: outline -> sewn width (thread 0.4 mm). '
                'Counters: bare area of the hole, outline -> sewn, mm2.\n\n')
        f.write('| face | caps mm | way | E gaps up / down (narrowest; median) | E stem | l stem | d stem | counters a / p / d / o / e | stitches | jumps |\n|---|---|---|---|---|---|---|---|---|---|\n')
        for m in rows:
            s = ' | '.join(f'{o:.2f} -> {w:.2f}' for _, o, w in m['stems'])
            order = {c: (a, b) for c, a, b in m['counters']}
            c = ' / '.join(f'{order[k][0]:.2f} -> {order[k][1]:.2f}' if k in order else '-' for k in 'apdoe')
            g = m['e_gaps']; go = m['e_outline']
            f.write(f"| {m['face']} | {m['size']} | {m['way']} | {go[0]:.2f} -> {g[0]:.2f} / {go[1]:.2f} -> {g[1]:.2f}; {go[2]:.2f} -> {g[2]:.2f} / {go[3]:.2f} -> {g[3]:.2f} | {s} | {c} | {m['stitches']} | {m['moves']} |\n")
    print(open(f'{HERE}/table-letters.md').read())
    for size in SIZES:
        blocks = []
        for face in L.FONTS:
            ims = [previews.get((face, size, w[0])) for w in WAYS]
            if all(i is not None for i in ims): blocks.append((face, ims))
        W = max(sum(i.width for i in ims) + 40 * len(ims) for _, ims in blocks) + 20; H = sum(max(i.height for i in ims) + 34 for _, ims in blocks) + 50
        S = Image.new('RGB', (W, H), 'white'); dr = ImageDraw.Draw(S)
        dr.text((10, 10), f'Camp Elk fjord, capitals {size} mm, realistic preview --scale 8: ' + ' | '.join(w[0] for w in WAYS), fill='black', font=F(18)); y = 44
        for face, ims in blocks:
            x = 10
            for (label, _, _), im in zip(WAYS, ims):
                dr.text((x, y), f'{face} {label}', fill='black', font=F(14)); S.paste(im, (x, y + 20)); x += im.width + 40
            y += max(i.height for i in ims) + 34
        S.save(f'{HERE}/pics/letters-{size}mm.png'); print('pic', size, S.size)


def e_gaps_outline(e_geom):
    """The same gaps on the font's outline, drawn as a raster."""
    x0, y0, x1, y1 = e_geom.bounds
    class R: pass
    px = 50; W = int((x1 - x0 + 2) * px); H = int((y1 - y0 + 2) * px)
    im = Image.new('1', (W, H), 0); dr = ImageDraw.Draw(im); to = lambda x, y: ((x - x0 + 1) * px, (y - y0 + 1) * px)
    for g in getattr(e_geom, 'geoms', [e_geom]):
        dr.polygon([to(*p) for p in g.exterior.coords], fill=1)
        for h in g.interiors: dr.polygon([to(*p) for p in h.coords], fill=0)
    a = np.array(im, bool)
    r = R(); r.at = lambda x, y: (lambda i, j: 0 <= i < a.shape[0] and 0 <= j < a.shape[1] and bool(a[i, j]))(int(round((y - y0 + 1) * px)), int(round((x - x0 + 1) * px)))
    return e_gaps(r, e_geom)


if __name__ == '__main__':
    os.chdir(HERE); main()
