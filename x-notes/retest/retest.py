"""EXPERIMENT: the retest of 2026-12-12. The drawings and words of the first comparison again, three ways: ours
before the fixes (the build of m13.83-column-ends, no switch), ours with the fixes (the build of x/fixes with the
experiments' switches on), and C. One renderer draws all: thread 0.4 mm wide in grey, moves without sewing in red.
Nothing here goes into the repository as it is.

    python3 -I retest.py [outlines] [text] [shapes]
"""
import json, os, subprocess, sys
from PIL import Image, ImageDraw
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import compare as c

BEFORE = 'stitch-before'
FIXED = os.environ.get('RETEST_US', 'stitch')
C_BIN = c.C_BIN
# The fixes that are switches of the experiment branches (the photo fixes are in the branch's photo style).
FIXES = dict(SC_X_RUN_TOL='0.1', SC_X_RUN_JUMP='0.5', SC_X_RUNS_OWN='1', SC_X_DOTS='1', SC_X_TEXT_WEIGHT='1', SC_X_BEVEL='1')
EXTRA = dict(kv.split('=', 1) for kv in os.environ.get('RETEST_SWITCHES', '').split() if '=' in kv)  # e.g. the agent's switches
F = c.F

def env(more=None):
    return dict(os.environ, **FIXES, **EXTRA, **(more or {}))

def sheet(name, cols, k, note=''):
    """`cols`: (label, pes file). Draws them side by side with their numbers; returns the numbers."""
    out = []
    for label, pes in cols:
        pts = c.decode(pes) if os.path.exists(pes) else None
        if not pts or sum(1 for p in pts if not p[2]) < 2:
            im = Image.new('RGB', (300, 200), (246, 243, 236)); ImageDraw.Draw(im).text((20, 90), 'no stitches', fill=(160, 0, 0), font=F(22)); out.append((label, im, None)); continue
        out.append((label, c.draw(pts, k), c.numbers(pts)))
    cw = max(max(im.width for _, im, _ in out), 520)
    W = len(out) * (cw + 10) + 10; H = max(im.height for _, im, _ in out) + 84
    im0 = Image.new('RGB', (W, H), 'white'); dr = ImageDraw.Draw(im0); x = 10
    dr.text((10, 6), name + (('   ' + note) if note else ''), fill='black', font=F(22))
    for label, im, n in out:
        dr.text((x, 34), f"{label}: " + (f"{n['stitches']} stitches, {n['moves']} threads to cut, {n['travel']:.0f} mm travel" if n else 'failed'), fill=(70, 70, 70), font=F(15))
        dr.text((x, 56), (f"most thread in 1 mm² {n['thread']:.0f} mm, needle holes up to {n['holes']}, longest stitch {n['longest']:.1f} mm" if n else ''), fill=(120, 120, 120), font=F(13))
        im0.paste(im, (x, 80)); x += cw + 10
    im0.save(f'pics/{name}.png')
    return {label: n for label, _, n in out}

def shape(name, svg, k, corners=('mitre',)):
    c.run([BEFORE, 'plan', svg, '--auto', '-o', f'us0/{name}.pes'])
    cols = [('Ours before', f'us0/{name}.pes')]
    for way in corners:
        c.run([FIXED, 'plan', svg, '--auto', '-o', f'us1/{name}-{way}.pes'], env=env({'SC_X_CORNERS': way} if way != 'none' else None))
        cols.append((f'Ours with fixes ({way} corners)' if way != 'none' else 'Ours with fixes', f'us1/{name}-{way}.pes'))
    rc, out = c.run([C_BIN, 'convert', svg, '-o', f'c/{name}.pes']); open(f'c/{name}.log', 'w').write(out)
    return sheet(name, cols + [('C', f'c/{name}.pes')], k)

def text(face, word, height, k):
    fam, path, cap = c.FACES[face]; name = f'text-{face}-{height}'
    c.run([BEFORE, 'lettering', '--font', path, '--height', str(height), '-o', f'us0/{name}.pes', word])
    c.run([FIXED, 'lettering', '--font', path, '--height', str(height), '-o', f'us1/{name}.pes', word], env=env())
    size = height / cap; w = len(word) * size * 0.75 + 10; h = size * 1.8; svg = f'svg/{name}.svg'
    open(svg, 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w:.1f}mm" height="{h:.1f}mm" viewBox="0 0 {w:.1f} {h:.1f}"><text x="4" y="{size*1.15:.2f}" font-family="{fam}" font-size="{size:.3f}" fill="#000000">{word}</text></svg>\n')
    rc, out = c.run([C_BIN, 'convert', svg, '-o', f'c/{name}.pes']); open(f'c/{name}.log', 'w').write(out)
    return sheet(name, [('Ours before', f'us0/{name}.pes'), ('Ours with fixes', f'us1/{name}.pes'), ('C', f'c/{name}.pes')], k, f'"{word}", capitals {height} mm')

if __name__ == '__main__':
    todo = sys.argv[1:] or ['outlines', 'text', 'shapes']; rows = {}
    if 'outlines' in todo:
        D = 'notes/x-rings-work/svg'
        for n in ['star-w2.4', 'heart-w2.4', 'triangle-w2.4', 'square-w2.4', 'd12-w1.0']:
            rows['outline-' + n] = shape('outline-' + n, f'{D}/{n}.svg', 14, corners=('mitre', 'square'))
    if 'thin' in todo:
        D = 'notes/x-rings-work/svg'
        for n in ['d12-w1.0', 'd6-w1.2', 'd12-w1.5']:
            rows['thin-' + n] = shape('thin-' + n, f'{D}/{n}.svg', 20, corners=('none',))
    if 'text' in todo:
        for face in ('sans', 'serif'):
            for h, k, word in ((5, 20, 'Camp Elk fjord'), (8, 14, 'Camp Elk fjord'), (16, 10, 'Camp Elk')):
                rows[f'text-{face}-{h}'] = text(face, word, h, k)
    if 'shapes' in todo:
        D = 'notes/x-shapes-work/svg'
        for n in ['tree', 'snowflake', 'stripes', 'chevrons', 'web']:
            rows[n] = shape(n, f'{D}/{n}.svg', 7, corners=('mitre',))
    json.dump(rows, open('rows-' + '-'.join(todo) + '.json', 'w'), indent=1)
    for n, r in rows.items():
        print(n + ': ' + ' | '.join(f"{l}: " + (f"{m['stitches']} st, {m['moves']} cut, {m['travel']:.0f} mm, thread {m['thread']:.0f}, holes {m['holes']}, longest {m['longest']:.1f}" if m else 'FAILED') for l, m in r.items()))
