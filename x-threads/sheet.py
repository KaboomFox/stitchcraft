"""python3 -I sheet.py OUT.png SET[,SET] SIZE LABEL... [--only a,b] : original | each label, loose threads drawn over the stitches."""
import sys
sys.dont_write_bytecode = True; sys.path.insert(0, '/home/claude/work/notes/threads-work')
from run import *
from PIL import ImageFont
CELL = 330


def shade(c, f): return tuple(int(max(0, min(255, v * f))) for v in c)


def draw(b, px=CELL, mm=None):
    a, R, cols = load(b); s = a[a[:, 2] == 0]; lo, hi = s[:, :2].min(0) - 1, s[:, :2].max(0) + 1
    k = 2 * px / max(hi - lo); im = Image.new('RGB', (2 * px, 2 * px), '#e9e6df'); d = ImageDraw.Draw(im)
    P = lambda p: tuple((p - (lo + hi) / 2) * k + px); C = lambda i: cols[min(int(a[i, 3]), len(cols) - 1)]
    runs = {j: i for i, j in jump_runs(a)}
    for i in range(1, len(a)):
        if a[i, 2]: 
            if i + 1 in runs:
                p, q = P(a[runs[i + 1] - 1, :2]), P(a[i, :2]); c = C(i); d.line([p, q], fill=shade(c, .55), width=max(2, int(k * .5))); d.line([p, q], fill=c, width=max(1, int(k * .28)))
            continue
        p, q = a[i - 1, :2], a[i, :2]; v = q - p; f = .9 + .14 * abs(np.sin(np.arctan2(v[1], v[0]) + .6)) - .1 * (i % 2)
        d.line([P(p), P(q)], fill=shade(C(i), f), width=max(1, int(np.ceil(k * .42))))
    return im.resize((px, px), Image.LANCZOS)


def original(f):
    if f.endswith('.svg'):
        import subprocess, tempfile
        t = tempfile.mktemp('.png'); subprocess.run(['rsvg-convert', '-w', '600', '-b', 'white', '-o', t, f], capture_output=True)
        if not os.path.exists(t):
            try:
                import cairosvg; cairosvg.svg2png(url=f, write_to=t, output_width=600, background_color='white')
            except Exception: return Image.new('RGB', (CELL, CELL), 'white')
        im = Image.open(t).convert('RGB')
    else:
        im = Image.open(f); im = im.convert('RGBA'); bg = Image.new('RGBA', im.size, 'white'); im = Image.alpha_composite(bg, im).convert('RGB')
    im.thumbnail((CELL, CELL)); out = Image.new('RGB', (CELL, CELL), 'white'); out.paste(im, ((CELL - im.width) // 2, (CELL - im.height) // 2)); return out


def main():
    v = sys.argv[1:]; only = v[v.index('--only') + 1].split(',') if '--only' in v else None; v = v[:v.index('--only')] if only else v
    out, sets, mm, labels = v[0], v[1], v[2], v[3:]
    F = [f for q in sets.split(',') for f in material(q) if (not only or name(f) in only) and any(True for _ in [0]) and all(os.path.exists(f'{H}/sewn/{l}/{name(f)}-{mm}.dst') for l in labels)]
    per = 2 if len(labels) <= 3 else 1; w = (len(labels) + 1) * CELL; rows = 5; font = ImageFont.load_default(15)
    for s in range(0, len(F), per * rows):
        G = F[s:s + per * rows]; im = Image.new('RGB', (w * per + 12 * (per - 1), -(-len(G) // per) * (CELL + 22)), 'white'); d = ImageDraw.Draw(im)
        for n, f in enumerate(G):
            x, y = n % per * (w + 12), n // per * (CELL + 22); d.text((x + 4, y + 2), name(f)[-22:], fill='black', font=font); im.paste(original(f), (x, y + 22))
            for i, l in enumerate(labels):
                b = f'{H}/sewn/{l}/{name(f)}-{mm}'; m = measure(b); im.paste(draw(b), (x + (i + 1) * CELL, y + 22))
                d.text((x + (i + 1) * CELL + 4, y + 2), f"{l}: over {m['over']:.0f} mm, {m['cuts']} cuts, {m['cc']} chg, gap {m['gap']:.1f}", fill='black', font=font)
        p = out.replace('.png', f'-{s // (per * rows) + 1}.png'); im.save(p); print(p, im.size)


main()
