"""Pictures: for each picture in changed.json, main | switch | C (pictures/Gnn-NAME.png); and a sheet of all 76,
main | switch, 5 rows a sheet (sheets/sheet-NN.png). Realistic previews by our `stitch preview` for the reference
machine's profile, which draws every jump within a colour as a thread (a thread change and a stop cut).
  nice -n 19 python3 -I pics.py SWITCHDIR"""
import csv, json, os, subprocess, sys
from PIL import Image, ImageDraw, ImageFont
HERE = os.path.dirname(os.path.abspath(__file__))
B = f'{HERE}/bin/stitch-x4'
G = '/home/claude/work/notes/gallery-work/gallery'
J = json.load(open(f'{HERE}/jumps-main-order-hide-all-C.json'))
try: F = lambda n: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', n)
except OSError: F = lambda n: ImageFont.load_default()


def prev(pes, png):
    if not os.path.exists(png):
        subprocess.run(['nice', '-n', '19', B, 'preview', pes, '--style', 'realistic', '--scale', '8', '-p', 'brother-pe800-5x7', '-o', png], capture_output=True)
    return Image.open(png).convert('RGB')


def row(num, name, cols, maxw):
    ims = []
    for lab, pes, key in cols:
        im = prev(pes, f'{HERE}/prev/{name}-{lab}.png'); m = J[num][key]
        ims.append((f"{lab}: {m['n']} jumps, longest uncovered {m['longest']:.1f} mm, sum {m['sum']:.0f} mm", im))
    pad = 20; sc = min(1.0, (maxw - pad * (len(ims) + 1)) / sum(i.width for _, i in ims))
    ims = [(c, i.resize((max(1, round(i.width * sc)), max(1, round(i.height * sc))), Image.LANCZOS) if sc < 1 else i) for c, i in ims]
    W = sum(i.width for _, i in ims) + pad * (len(ims) + 1); H = max(i.height for _, i in ims) + 76
    o = Image.new('RGB', (max(W, 900), H), 'white'); d = ImageDraw.Draw(o); x = pad
    d.text((pad, 6), num, fill='black', font=F(28)); d.text((pad + 70, 14), name, fill=(110, 110, 110), font=F(15))
    for c, i in ims:
        d.text((x, 48), c, fill=(40, 40, 40), font=F(13)); o.paste(i, (x, 70)); x += i.width + pad
    return o


def main():
    sw = sys.argv[1]; os.makedirs(f'{HERE}/prev', exist_ok=True); os.makedirs(f'{HERE}/pictures', exist_ok=True); os.makedirs(f'{HERE}/sheets', exist_ok=True)
    idx = list(csv.DictReader(open(f'{G}/index.csv')))
    changed = {n for n, _ in json.load(open(f'{HERE}/changed.json'))}
    rows = []
    for r in idx:
        num, name = r['number'], r['set_name']
        main_pes, sw_pes, c_pes = f'{HERE}/sewn/off/{name}-main.pes', f'{HERE}/{sw}/{name}-main.pes', f'{G}/sewn/{name}-C.pes'
        if num in changed:
            row(num, name, [('main', main_pes, 'main'), ('switch', sw_pes, 'all'), ('C', c_pes, 'C')], 2400).save(f'{HERE}/pictures/{num}-{name}.png')
        rows.append(row(num, name, [('main', main_pes, 'main'), ('switch', sw_pes, 'all')], 2000))
        print(num, flush=True)
    for s in range(0, len(rows), 5):
        part = rows[s:s + 5]; W = max(p.width for p in part); H = sum(p.height for p in part) + 10 * len(part)
        o = Image.new('RGB', (W, H), 'white'); y = 0
        for p in part: o.paste(p, (0, y)); y += p.height + 10
        o.save(f'{HERE}/sheets/sheet-{s // 5 + 1:02d}.png')


if __name__ == '__main__':
    main()
