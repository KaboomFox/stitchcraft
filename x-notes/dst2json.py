"""Reads Tajima DST files and writes the needle's path as JSON for the page's player.
Each design: flat list [x, y, kind, ...] in tenths of a millimetre, y down, kind 0 = stitch, 1 = move without sewing."""
import json, sys

def decode(path):
    data = open(path, 'rb').read()[512:]
    x = y = 0
    out = []
    for i in range(0, len(data) - 2, 3):
        b0, b1, b2 = data[i], data[i + 1], data[i + 2]
        if b2 == 0xF3:
            break
        dx = (b0 & 1) - ((b0 >> 1) & 1) + 9 * ((b0 >> 2) & 1) - 9 * ((b0 >> 3) & 1)
        dx += 3 * (b1 & 1) - 3 * ((b1 >> 1) & 1) + 27 * ((b1 >> 2) & 1) - 27 * ((b1 >> 3) & 1)
        dx += 81 * ((b2 >> 2) & 1) - 81 * ((b2 >> 3) & 1)
        dy = ((b0 >> 7) & 1) - ((b0 >> 6) & 1) + 9 * ((b0 >> 5) & 1) - 9 * ((b0 >> 4) & 1)
        dy += 3 * ((b1 >> 7) & 1) - 3 * ((b1 >> 6) & 1) + 27 * ((b1 >> 5) & 1) - 27 * ((b1 >> 4) & 1)
        dy += 81 * ((b2 >> 5) & 1) - 81 * ((b2 >> 4) & 1)
        x += dx
        y -= dy
        out.append((x, y, 1 if b2 & 0x80 else 0))
    return out

def main(spec, dest):
    designs = []
    for name, a, g in spec:
        pa, pg = decode(a), decode(g)
        xs = [p[0] for p in pa + pg]; ys = [p[1] for p in pa + pg]
        x0, y0 = min(xs), min(ys)
        flat = lambda pts: [v for p in pts for v in (p[0] - x0, p[1] - y0, p[2])]
        designs.append({'name': name, 'w': max(xs) - x0, 'h': max(ys) - y0, 'today': flat(pa), 'new': flat(pg)})
        print(name, len(pa), len(pg), (max(xs) - x0) / 10, (max(ys) - y0) / 10)
    json.dump(designs, open(dest, 'w'), separators=(',', ':'))

if __name__ == '__main__':
    d = sys.argv[1]
    spec = [
        ('Camp, sans, 16 mm', f'{d}/word-sans-Camp-16-M.dst', f'{d}/word-sans-Camp-16-G.dst'),
        ('café, sans, 16 mm', f'{d}/word-sans-caf_-16-M.dst', f'{d}/word-sans-caf_-16-G.dst'),
        ('Elk, serif, 16 mm', f'{d}/word-serif-Elk-16-M.dst', f'{d}/word-serif-Elk-16-G.dst'),
        ('Lakeside, sans, 8 mm', f'{d}/word-sans-Lakeside-8-M.dst', f'{d}/word-sans-Lakeside-8-G.dst'),
        ('1984, sans, 8 mm', f'{d}/word-sans-1984-8-M.dst', f'{d}/word-sans-1984-8-G.dst'),
        ('Whole sheet, sans', f'{d}/sheet-sans-M.dst', f'{d}/sheet-sans-G.dst'),
        ('Whole sheet, serif', f'{d}/sheet-serif-M.dst', f'{d}/sheet-serif-G.dst'),
    ]
    main(spec, sys.argv[2])
