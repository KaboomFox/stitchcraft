"""A close look at one spot, main | labels | C, from the scoring runs' sewn files: python3 -I zoom.py KIND NAME X0 Y0 X1 Y1 LABEL...
(X, Y as fractions of the picture). Writes pics/zoom-NAME-LABELS.png. Notes only."""
import os, subprocess, sys
from PIL import Image, ImageDraw
HERE = os.path.dirname(os.path.abspath(__file__)); QL = os.path.join(HERE, '..', 'quality-loop-work', 'sets')
kind, name, x0, y0, x1, y1, labels = sys.argv[1], sys.argv[2], *map(float, sys.argv[3:7]), sys.argv[7:]
files = [('main', f'{QL}/{kind}/design-lj-m2/sewn/{name}-main-0.pes')] + [(l, f'{QL}/{kind}/design-{l}/sewn/{name}-main-0.pes') for l in labels] + [('C', f'{QL}/{kind}/design-lj-m2/sewn/{name}-C-0.pes')]
ims = []
for who, pes in files:
    png = f'{HERE}/pics/parts/z-{name}-{who}.png'
    subprocess.run([os.path.join(HERE, 'bin', 'stitch-x3'), 'preview', pes, '--style', 'realistic', '--scale', '24', '-o', png], check=True, capture_output=True)
    im = Image.open(png).convert('RGB'); W, H = im.size
    c = im.crop((int(W * x0), int(H * y0), int(W * x1), int(H * y1))); ImageDraw.Draw(c).text((4, 4), who, fill=(255, 0, 0)); ims.append(c)
s = Image.new('RGB', (max(i.width for i in ims), sum(i.height for i in ims)), 'white'); y = 0
for i in ims: s.paste(i, (0, y)); y += i.height
out = f'{HERE}/pics/zoom-{name}-{"+".join(labels)}.png'; s.save(out); print(out, s.size)
