"""Realistic previews at scale 8, main | tries | C, 2 by 2, from the scoring runs' sewn files (placement 0):
python3 -I pics.py LABEL[,LABEL] NAME [NAME ...]. Writes pics/side-TRY-NAME.png. Main is the label lj-m2, C its C."""
import os, subprocess, sys
from PIL import Image, ImageDraw
HERE = os.path.dirname(os.path.abspath(__file__))
QL = os.path.join(HERE, '..', 'quality-loop-work', 'sets')
BIN = os.path.join(HERE, 'bin', 'stitch-x3')
labels, names = sys.argv[1].split(','), sys.argv[2:]
label = '+'.join(labels)


def kind_of(name):
    for kind in ('logos', 'text', 'patches', 'images'):
        if os.path.isdir(f'{QL}/{kind}/design-lj-m2/sewn') and os.path.exists(f'{QL}/{kind}/design-lj-m2/sewn/{name}-main-0.pes'):
            return kind
    raise SystemExit(f'no sewn file for {name}')


def render(pes, png):
    subprocess.run([BIN, 'preview', pes, '--style', 'realistic', '--scale', '8', '-o', png], check=True, capture_output=True)
    return Image.open(png).convert('RGB')


os.makedirs(f'{HERE}/pics/parts', exist_ok=True)
for name in names:
    kind = kind_of(name)
    files = [('main', f'{QL}/{kind}/design-lj-m2/sewn/{name}-main-0.pes')] + [(l, f'{QL}/{kind}/design-{l}/sewn/{name}-main-0.pes') for l in labels] + [
             ('C', f'{QL}/{kind}/design-lj-m2/sewn/{name}-C-0.pes')]
    ims = [(who, render(pes, f'{HERE}/pics/parts/{name}-{who}.png')) for who, pes in files]
    # 2 by 2: main and try 1 above, try 2 and C below
    cw, ch = max(im.size[0] for _, im in ims), max(im.size[1] for _, im in ims) + 30
    cols = 2
    out = Image.new('RGB', (cols * cw + 20, ((len(ims) + 1) // cols) * ch), 'white')
    d = ImageDraw.Draw(out)
    for k, (who, im) in enumerate(ims):
        x, y = (k % cols) * (cw + 20), (k // cols) * ch
        d.text((x + 4, y + 6), f'{name}: {who}', fill='black')
        out.paste(im, (x, y + 30))
    out.save(f'{HERE}/pics/side-{label}-{name}.png')
    print(f'{HERE}/pics/side-{label}-{name}.png', out.size)
