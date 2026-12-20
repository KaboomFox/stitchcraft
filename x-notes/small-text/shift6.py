"""Round 6 item 1: the scorer's `past` against the frame (ql09, ql10). python3 -I shift6.py OUT.png NAME...
Per picture, near's stitches (its scored DST) laid on the drawing two ways, 8 px a mm: with the scorer's own shift for
near (left) and in main's frame (right: main's shift, moved by the difference of the 2 files' stitch boxes, which the
plan dumps give). Painted shape light grey, thread dark grey, thread past main's worst red (crops 8 mm round the
worst pixel, 4x)."""
import json, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage
sys.path.insert(0, '/home/claude/work/notes/logo-patch-work'); sys.path.insert(0, '/home/claude/work/notes/x-photos-work')
import score_lp as S, photos
QL = '/home/claude/work/notes/quality-loop-work/sets'; K = 8
rows = []
for n in sys.argv[2:]:
    kind = 'logos'; m = [x for x in json.load(open(f'{QL}/{kind}/design/set.json')) if x['name'] == n][0]
    S.HERE = f'{QL}/{kind}/design'; lab, _, _ = S.drawn(m); painted = lab >= 0; dist = ndimage.distance_transform_edt(~painted) / K
    R = {lb: json.load(open(f'{QL}/{kind}/design-{lb}/rows/{n}.json'))['main'] for lb in ('st-main', 'st5-ebn')}
    A = {lb: photos.decode(f'{QL}/{kind}/design-{lb}/sewn/{n}-main-0.dst') for lb in R}
    D = {lb: json.load(open(f'out/past6/{n}-{k}.dump.json')) for lb, k in (('st-main', 'main'), ('st5-ebn', 'near'))}
    def u(lb):
        s = A[lb][A[lb][:, 2] == 0]; d = D[lb]['sewn']; xs = [v for q in d for v in (q[4], q[6])]; ys = [v for q in d for v in (q[5], q[7])]
        return np.array([(s[:, 0].max() + s[:, 0].min()) / 2 - (max(xs) + min(xs)) / 2, (s[:, 1].max() + s[:, 1].min()) / 2 - (max(ys) + min(ys)) / 2])
    own = np.array(R['st5-ebn']['shift']); fixed = np.array(R['st-main']['shift']) + u('st-main') - u('st5-ebn')
    bc = np.zeros(int(A['st5-ebn'][:, 3].max()) + 1, int)
    main_top = S.top_image(A['st-main'], np.zeros(int(A['st-main'][:, 3].max()) + 1, int), lab.shape, R['st-main']['shift']) >= 0
    worst = float(dist[main_top].max())
    panels = []; centre = None
    for title, sh in ((f'near, scorer shift {tuple(round(v, 3) for v in own)}', own), (f'near in main frame {tuple(round(v, 3) for v in fixed)}', fixed)):
        th = S.top_image(A['st5-ebn'], bc, lab.shape, tuple(sh)) >= 0; bad = th & (dist > worst + 1e-6)
        if centre is None:
            ys, xs = np.nonzero(bad) if bad.any() else np.nonzero(th)
            k = int(np.argmax(dist[ys, xs])); centre = (ys[k], xs[k])
        img = np.full(lab.shape + (3,), 250, np.uint8); img[painted] = (215, 215, 215); img[th] = (90, 90, 90); img[bad] = (255, 40, 40)
        y0, x0 = max(0, centre[0] - 32), max(0, centre[1] - 32)
        c = Image.fromarray(img[y0:y0 + 64, x0:x0 + 64]).resize((256, 256), Image.NEAREST)
        p = Image.new('RGB', (256, 272), 'white'); p.paste(c, (0, 16)); ImageDraw.Draw(p).text((2, 2), f'{title.split(',')[0]}: past {dist[th].max():.2f}', fill=(0, 0, 0))
        panels.append(p)
    row = Image.new('RGB', (522, 276), 'white'); row.paste(panels[0], (0, 0)); row.paste(panels[1], (266, 0)); rows.append(row)
    print(n, 'main worst', round(worst, 3), 'own shift', own, 'fixed', fixed, 'pasts', [round(float(dist[S.top_image(A['st5-ebn'], bc, lab.shape, tuple(sh)) >= 0].max()), 3) for sh in (own, fixed)])
page = Image.new('RGB', (522, 276 * len(rows)), 'white')
for i, r in enumerate(rows): page.paste(r, (0, 276 * i))
page.save(sys.argv[1]); print(sys.argv[1])
