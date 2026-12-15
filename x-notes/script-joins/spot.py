"""Stitches near a corpus text's thickest spot, from cause_split's dump: python3 -I spot.py LABEL IDX OUT.png [R] [GRID]
Coloured by the order they are sewn (blue first, red last), locks black, jumps not drawn; the spot is a circle."""
import json, sys, math
from PIL import Image, ImageDraw
label, i, outp = sys.argv[1], int(sys.argv[2]), sys.argv[3]; R = float(sys.argv[4]) if len(sys.argv) > 4 else 1.5; G = int(sys.argv[5]) if len(sys.argv) > 5 else 0
d = json.load(open(f'out/{label}/{i:04d}.dump.json')); row = json.load(open(f'out/{label}/{i:04d}.json'))
ox, oy = d['origin']; ax, ay = row['grids'][G]['at']
# cause_split's 'at' is in the dump's frame, origin-relative min shifted; find the spot as engine says if given
eng = (d.get('engine') or {}).get('at')
cx, cy = eng if eng and G < 0 else (ax, ay)
S = 200; W = int(2 * R * S)
im = Image.new('RGB', (W, W), (250, 248, 240)); dr = ImageDraw.Draw(im)
sewn = d['sewn']; n = len(sewn)
f = lambda x, y: ((x - cx + R) * S, (y - cy + R) * S)
for k, s in enumerate(sewn):
    x0, y0, x1, y1 = s[4:8]
    if max(abs(x0 - cx), abs(x1 - cx)) > R + 3 or max(abs(y0 - cy), abs(y1 - cy)) > R + 3: continue
    t = k / max(1, n - 1)
    col = (0, 0, 0) if s[2] == 'Lock' else (int(255 * t), 60, int(255 * (1 - t)))
    dr.line([f(x0, y0), f(x1, y1)], fill=col, width=3)
    dr.ellipse([f(x1, y1)[0] - 3, f(x1, y1)[1] - 3, f(x1, y1)[0] + 3, f(x1, y1)[1] + 3], fill=col)
dr.ellipse([R * S - S, R * S - S, R * S + S, R * S + S], outline=(0, 160, 0), width=3)
im.save(outp); print(outp, 'spot', cx, cy)
