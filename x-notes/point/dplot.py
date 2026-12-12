"""Draws dumped sides: rails (blue, orange), rungs (green), stitches (grey). python3 dplot.py JSONL DST OUT X0 Y0 X1 Y1 K"""
import json, sys
import numpy as np
from PIL import Image, ImageDraw
import os; sys.path.insert(0, '/home/claude/work/notes/x-letters-stack-work'); sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'retest')); import dst2json
js, dst, out = sys.argv[1:4]; x0, y0, x1, y1, k = map(float, sys.argv[4:9]); c = 30
pts = np.array(dst2json.decode(dst), float); pts[:, :2] /= 10
im = Image.new('RGB', (int((x1 - x0) * k), int((y1 - y0) * k)), 'white'); dr = ImageDraw.Draw(im); to = lambda p: ((p[0] - x0) * k, (p[1] - y0) * k)
for p, q in zip(pts, pts[1:]):
    if not q[2]: dr.line([to(p[:2] + c), to(q[:2] + c)], fill=(190, 190, 190), width=1)
for l in open(js):
    d = json.loads(l)
    if not d['id'].endswith('~side'): continue
    for r in d['rungs']: dr.line([to(r[0]), to(r[1])], fill=(40, 160, 40), width=2)
    for col, rail in zip([(30, 90, 230), (240, 140, 20)], d['rails']):
        dr.line([to(p) for p in rail], fill=col, width=2)
im.save(out)
