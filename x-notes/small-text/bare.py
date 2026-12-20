"""Bare-cloth check of the row ends, from DST files: python3 -I bare.py A B [HEIGHTS]. Each text's needle stitches drawn
0.4 mm wide at 20 px/mm; per text the cloth covered by A and not by B (bare with B) and by B and not by A, in mm², over
the texts of those heights. Both files start at the design origin, so they are laid on each other as they are."""
import json, sys, statistics as st
import numpy as np
from PIL import Image, ImageDraw
sys.path.insert(0, '/home/claude/work/notes/quality-loop-work'); import cut_sheets as CS
A, B = sys.argv[1], sys.argv[2]; HS = {int(h) for h in (sys.argv[3] if len(sys.argv) > 3 else '4,5').split(',')}
rows = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json')); P = 20
def cover(path, box):
    im = Image.new('1', box[2:]); d = ImageDraw.Draw(im)
    for q in CS.read(path):
        if not q[4]: d.line([((q[0] - box[0]) / 10 * P, (q[1] - box[1]) / 10 * P), ((q[2] - box[0]) / 10 * P, (q[3] - box[1]) / 10 * P)], fill=1, width=int(0.4 * P))
    return np.array(im)
lost, gained, frac = [], [], []
for i, m in enumerate(rows):
    if m['h'] not in HS: continue
    sa, sb = CS.read(f'corpus/{A}/{i:04d}.dst'), CS.read(f'corpus/{B}/{i:04d}.dst')
    xs = [v for q in sa + sb for v in (q[0], q[2])]; ys = [v for q in sa + sb for v in (q[1], q[3])]
    box = (min(xs) - 5, min(ys) - 5, int((max(xs) - min(xs) + 10) / 10 * P) + 2, int((max(ys) - min(ys) + 10) / 10 * P) + 2)
    a, b = cover(f'corpus/{A}/{i:04d}.dst', box), cover(f'corpus/{B}/{i:04d}.dst', box)
    lost.append((a & ~b).sum() / P / P); gained.append((b & ~a).sum() / P / P); frac.append((a & ~b).sum() / max(1, a.sum()))
print(f'{A} -> {B}, {len(lost)} texts at {sorted(HS)} mm: bare with {B} median {st.median(lost):.3f} mm² (max {max(lost):.3f}), '
      f'{st.median(frac) * 100:.2f} % of the cloth {A} covers (max {max(frac) * 100:.2f} %); newly covered median {st.median(gained):.3f} mm² (max {max(gained):.3f})')
