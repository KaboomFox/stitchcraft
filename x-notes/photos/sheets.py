"""Draws each case three ways: the flat-colour picture, ours and C, each stitch a line of thread in the picture's
colour for its thread, shaded a little by its direction so the texture shows; moves without sewing in red."""
import json, sys, numpy as np, cv2
from PIL import Image, ImageDraw, ImageFont
import os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import photos
F = lambda k: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', k)
K = 10
def sewn_look(name, who, labels, palette):
    a, threads, _ = photos.sewn(f'out/{name}-{who}.pes')
    H, W = labels.shape[0] / photos.PX_MM, labels.shape[1] / photos.PX_MM
    target = cv2.resize(labels.astype(np.uint8), (int(W * 8), int(H * 8)), interpolation=cv2.INTER_NEAREST).astype(int)
    s = a[a[:, 2] == 0]; c = (s[:, :2].max(0) + s[:, :2].min(0)) / 2; blocks = int(a[:, 3].max()) + 1
    px = np.clip(((s[:, 0] + W / 2 - c[0]) * 8).astype(int), 0, target.shape[1] - 1); py = np.clip(((s[:, 1] + H / 2 - c[1]) * 8).astype(int), 0, target.shape[0] - 1)
    colour = photos.block_colours(who, name, threads, palette, blocks)
    im = Image.new('RGB', (int(W * K), int(H * K)), (246, 243, 236)); d = ImageDraw.Draw(im); cx, cy = W / 2 - c[0], H / 2 - c[1]
    started = False
    for p, q in zip(a, a[1:]):
        P = ((p[0] + cx) * K, (p[1] + cy) * K); Q = ((q[0] + cx) * K, (q[1] + cy) * K)
        if q[2]:
            if started: d.line([P, Q], fill=(215, 40, 30), width=2)
            continue
        started = True
        ang = np.arctan2(q[1] - p[1], q[0] - p[0]); shade = 0.86 + 0.14 * np.cos(2 * ang)
        col = tuple(int(min(255, v * shade)) for v in palette[colour[int(q[3])]])
        d.line([P, Q], fill=col, width=max(1, round(0.4 * K)))
    return im
def row(r):
    name = r['name']
    if '-traced-' in name: labels, palette, _ = photos.traced_labels(name)
    else: labels, palette = photos.posterize(dict((n, i) for n, i, _ in photos.sources())[name.removesuffix('-stacked')], r['colours'])
    flat = Image.fromarray(palette[labels].astype(np.uint8)).resize((labels.shape[1] * K // photos.PX_MM, labels.shape[0] * K // photos.PX_MM), Image.NEAREST)
    return flat, sewn_look(name, 'us', labels, palette), sewn_look(name, 'c', labels, palette)
def sheet(rows, out, width=560):
    cells = []
    for r in rows:
        ims = [i.resize((width, int(i.height * width / i.width)), Image.LANCZOS) for i in row(r)]
        cells.append((r, ims))
    H = sum(ims[0].height + 62 for _, ims in cells) + 10
    o = Image.new('RGB', (3 * width + 40, H), 'white'); d = ImageDraw.Draw(o); y = 6
    for r, ims in cells:
        u, z = r['us'], r['c']
        caps = [f"{r['name']}: the picture in {r['colours']} colours, {r['shapes']} shapes",
                f"Ours: right thread on top {u['right']:.1f} %, {u['moves']} threads to cut, thickest {u['thick']:.2f}",
                f"C: right thread on top {z['right']:.1f} %, {z['moves']} threads to cut, thickest {z['thick']:.2f}"]
        subs = ['', f"{u['stitches']} stitches, {u['changes']} thread changes, {u['travel']:.0f} mm travel", f"{z['stitches']} stitches, {z['changes']} thread changes, {z['travel']:.0f} mm travel"]
        for k, im in enumerate(ims):
            x = 10 + k * (width + 10); d.text((x, y), caps[k], fill='black', font=F(15)); d.text((x, y + 20), subs[k], fill=(110, 110, 110), font=F(13)); o.paste(im, (x, y + 40))
        y += ims[0].height + 62
    o.save(out); print(out, o.size)
def thick_sheet(names, out, width=700, rows='out/rows-stacked.json'):
    """Thickness pictures (grey thread, yellow from 2 fills over one spot, orange from 4, red from 6), ours beside C."""
    by = {r['name']: r for r in json.load(open(rows))}
    cells = [(by[n], [Image.open(f'out/{n}-{w}-thick.png').convert('RGB') for w in ('us', 'c')]) for n in names]
    cells = [(r, [i.resize((width, int(i.height * width / i.width)), Image.NEAREST) for i in ims]) for r, ims in cells]
    o = Image.new('RGB', (2 * width + 30, sum(ims[0].height + 44 for _, ims in cells) + 34), 'white'); d = ImageDraw.Draw(o); y = 6
    d.text((10, y), 'How thick it sews: grey = thread, yellow = 2 fills or more over one spot, orange = 4 or more, red = 6 or more', fill='black', font=F(15)); y += 28
    for r, ims in cells:
        for k, (im, who, x) in enumerate(zip(ims, ('Ours', 'C'), (r['us'], r['c']))):
            d.text((10 + k * (width + 10), y), f"{who}, {r['name']}: thickest {x['thick']:.2f} fills, {x['stitches']} stitches", fill='black', font=F(15)); o.paste(im, (10 + k * (width + 10), y + 22))
        y += ims[0].height + 44
    o.save(out); print(out, o.size)
if __name__ == '__main__':
    if 'traced' in sys.argv:
        st = {r['name']: r for r in json.load(open('out/rows-traced-stacked.json'))}; cu = {r['name']: r for r in json.load(open('out/rows-traced-cutout.json'))}
        sheet([st[n + '-traced-stacked'] for n in ('cat-8', 'coffee-6', 'flower-10')], 'pics/traced-stacked-1.png')
        sheet([cu[n + '-traced-cutout'] for n in ('cat-8', 'coffee-6', 'flower-10')], 'pics/traced-cutout-1.png')
        US = photos.US
        import subprocess
        for n in ('cat-8', 'coffee-6', 'flower-10'):
            for w in ('us', 'c'): subprocess.run([US, 'preview', '--style', 'thickness', '--scale', '6', '-o', f'out/{n}-traced-stacked-{w}-thick.png', f'out/{n}-traced-stacked-{w}.pes'], capture_output=True)
        thick_sheet([n + '-traced-stacked' for n in ('cat-8', 'coffee-6', 'flower-10')], 'pics/traced-stacked-thick.png', rows='out/rows-traced-stacked.json'); sys.exit()
    if 'stacked' in sys.argv:
        by = {r['name'][:-8]: r for r in json.load(open('out/rows-stacked.json'))}
        sheet([by[n] for n in ('cat-8', 'coffee-10', 'temple-8')], 'pics/stacked-1.png')
        sheet([by[n] for n in ('motorcycle-7', 'flower-10', 'rocket-5')], 'pics/stacked-2.png')
        sheet([by[n] for n in ('cat-4', 'coffee-6', 'flower-4')], 'pics/stacked-3.png')
        thick_sheet(['cat-8-stacked', 'coffee-10-stacked', 'temple-8-stacked'], 'pics/stacked-thick.png'); sys.exit()
    rows = json.load(open('out/rows.json')); by = {r['name']: r for r in rows}
    sheet([by[n] for n in ('cat-8', 'coffee-6', 'flower-10')], 'pics/photos-1.png')
    sheet([by[n] for n in ('cat-4', 'rocket-5', 'temple-8')], 'pics/photos-2.png')
    sheet([by[n] for n in ('motorcycle-7', 'coffee-10', 'flower-4')], 'pics/photos-3.png')
