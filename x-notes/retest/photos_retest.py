"""EXPERIMENT: the photo cases before and after the fixes of x/fixes, beside C. Run in x-photos-work, after
`PHOTOS_US=… PHOTOS_TAG=-fx python3 -I photos.py [stacked | vt cutout | vt stacked]`."""
import json, re, subprocess, sys
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'photos'))
import photos, sheets
from PIL import Image, ImageDraw
F = sheets.F
SETS = [('flat, by the script', 'rows', ''), ('layers, by the script', 'rows-stacked', '-stacked'), ('side by side, by the tracer', 'rows-traced-cutout', '-traced-cutout'), ('layers, by the tracer', 'rows-traced-stacked', '-traced-stacked')]

def over4(pes):
    m = re.search(r'([\d.]+) mm² in \d+ pieces at 4 fills', subprocess.run([photos.US, 'inspect', pes], capture_output=True, text=True).stdout)
    return float(m.group(1)) if m else 0.0

def summary():
    print('set\twho\tright thread on top % (mean)\tthreads to cut (sum)\tstitches (sum)\tthread changes (sum)\tthickest (least to most)\tmm² at 4 fills or more (sum)\tpictures over 4 fills')
    for title, rows, _ in SETS:
        b = json.load(open(f'out/{rows}.json')); a = json.load(open(f'out/{rows}-fx.json'))
        for who, rs, key, suffix in (('ours before', b, 'us', ''), ('ours with fixes', a, 'us', ''), ('C', b, 'c', '')):
            x = [r[key] for r in rs]; names = [r['name'] for r in rs]
            area = [over4(f'out/{n}-{key}.pes') for n in names]
            print(f"{title}\t{who}\t{np.mean([v['right'] for v in x]):.1f}\t{sum(v['moves'] for v in x)}\t{sum(v['stitches'] for v in x)}\t{sum(v['changes'] for v in x)}\t{min(v['thick'] for v in x):.2f} to {max(v['thick'] for v in x):.2f}\t{sum(area):.1f}\t{sum(1 for v in area if v > 0)}")

def sheet(rows, suffix, names, out, width=560):
    b = {r['name']: r for r in json.load(open(f'out/{rows}.json'))}; a = {r['name']: r for r in json.load(open(f'out/{rows}-fx.json'))}; cells = []
    for n in names:
        name = n + suffix
        labels, palette = (photos.traced_labels(name)[:2] if '-traced-' in name else photos.posterize(dict((m, i) for m, i, _ in photos.sources())[n], b[name]['colours']))
        ims = [sheets.sewn_look(name, 'us', labels, palette), sheets.sewn_look(name + '-fx', 'us', labels, palette), sheets.sewn_look(name, 'c', labels, palette)]
        cells.append((name, [i.resize((width, int(i.height * width / i.width)), Image.LANCZOS) for i in ims]))
    o = Image.new('RGB', (3 * width + 40, sum(i[0].height + 62 for _, i in cells) + 10), 'white'); d = ImageDraw.Draw(o); y = 6
    for name, ims in cells:
        for k, (im, (cap, x)) in enumerate(zip(ims, (('Ours before', b[name]['us']), ('Ours with fixes', a[name + '-fx']['us']), ('C', b[name]['c'])))):
            X = 10 + k * (width + 10); d.text((X, y), f"{name.replace('-traced-', ' traced ')}: {cap}", fill='black', font=F(15))
            d.text((X, y + 20), f"right thread on top {x['right']:.1f} %, {x['moves']} threads to cut, {x['stitches']} stitches, thickest {x['thick']:.2f}", fill=(110, 110, 110), font=F(13)); o.paste(im, (X, y + 40))
        y += ims[0].height + 62
    o.save(out); print(out, o.size)

if __name__ == '__main__':
    summary()
    sheet('rows-traced-stacked', '-traced-stacked', ('cat-8', 'coffee-6', 'flower-10'), 'pics/retest-photos-traced-layers.png')
    sheet('rows-traced-cutout', '-traced-cutout', ('motorcycle-7', 'temple-8', 'rocket-5'), 'pics/retest-photos-traced-side.png')
