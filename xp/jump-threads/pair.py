"""Side-by-side realistic previews: python3 -I pair.py OUT.png NAME LABEL=DIR ... (DIR/NAME-main.pes, or C)."""
import os, subprocess, sys
from PIL import Image, ImageDraw
B = '/home/claude/work/notes/jump-threads-work/bin/stitch-x1'
G = '/home/claude/work/notes/gallery-work/gallery/sewn'
def prev(pes, png, scale=8):
    if not os.path.exists(png):
        subprocess.run(['nice', '-n', '19', B, 'preview', pes, '--style', 'realistic', '--scale', str(scale), '-p', 'brother-pe800-5x7', '-o', png], capture_output=True)
    return Image.open(png).convert('RGB')
def main():
    out, name = sys.argv[1], sys.argv[2]; ims = []
    for a in sys.argv[3:]:
        lab, d = a.split('=', 1)
        pes = f'{G}/{name}-C.pes' if d == 'C' else f'{d}/{name}-main.pes'
        os.makedirs('prev', exist_ok=True)
        ims.append((lab, prev(pes, f"prev/{name}-{lab}.png")))
    W = sum(i.width for _, i in ims) + 20 * (len(ims) + 1); H = max(i.height for _, i in ims) + 40
    o = Image.new('RGB', (W, H), 'white'); d = ImageDraw.Draw(o); x = 20
    for lab, i in ims:
        d.text((x, 8), f'{name}: {lab}', fill='black'); o.paste(i, (x, 30)); x += i.width + 20
    mx = 2400
    if o.width > mx: o = o.resize((mx, round(o.height * mx / o.width)), Image.LANCZOS)
    o.save(out)
main()
