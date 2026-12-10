"""Writes generic test drawings (invented, no source) as SVG, in millimetres: shapes whose parts auto-digitizing
sews as satin columns, to see what the order choosing each column's end does outside lettering."""
import math
def svg(name, body, size=80):
    open(f'svg/{name}.svg', 'w').write(
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}mm" height="{size}mm" viewBox="0 0 {size} {size}">\n{body}\n</svg>\n')
P = lambda x, y: f'{x:.2f},{y:.2f}'
def stroke(d, w, colour): return f'<path d="{d}" fill="none" stroke="{colour}" stroke-width="{w}" stroke-linecap="butt"/>'
def fill(d, colour): return f'<path d="{d}" fill="{colour}"/>'
def bar(x0, y0, x1, y1, w, colour):
    dx, dy = x1 - x0, y1 - y0; L = math.hypot(dx, dy); nx, ny = -dy / L * w / 2, dx / L * w / 2
    return fill(f'M{P(x0+nx,y0+ny)} L{P(x1+nx,y1+ny)} L{P(x1-nx,y1-ny)} L{P(x0-nx,y0-ny)} Z', colour)

# 1. snowflake: six arms, each with two side twigs, as filled bars in one colour
b = []
for k in range(6):
    a = math.radians(60 * k - 90); c, s = math.cos(a), math.sin(a)
    b.append(bar(40 + 6 * c, 40 + 6 * s, 40 + 34 * c, 40 + 34 * s, 3, '#2a6fb0'))
    for side in (-1, 1):
        t = a + side * math.radians(55); bx, by = 40 + 22 * c, 40 + 22 * s
        b.append(bar(bx + 2 * math.cos(t), by + 2 * math.sin(t), bx + 10 * math.cos(t), by + 10 * math.sin(t), 2.4, '#2a6fb0'))
svg('snowflake', '\n'.join(b))

# 2. stripes: seven parallel bars
svg('stripes', '\n'.join(bar(12, 12 + 9 * i, 68, 12 + 9 * i, 4, '#b03030') for i in range(7)))

# 3. fence: two rails and eight pickets
b = [bar(8, 30, 72, 30, 3, '#7a5230'), bar(8, 55, 72, 55, 3, '#7a5230')]
b += [bar(12 + 8 * i, 14, 12 + 8 * i, 70, 3.5, '#7a5230') for i in range(8)]
svg('fence', '\n'.join(b))

# 4. flower: a centre disc, eight petals, a stem and two leaves
b = []
for k in range(8):
    a = math.radians(45 * k); c, s = math.cos(a), math.sin(a)
    cx, cy = 40 + 14 * c, 28 + 14 * s; r1, r2 = 8, 2.6; deg = 45 * k
    b.append(f'<ellipse cx="{cx:.2f}" cy="{cy:.2f}" rx="{r1}" ry="{r2}" transform="rotate({deg} {cx:.2f} {cy:.2f})" fill="#d4508a"/>')
b.append('<circle cx="40" cy="28" r="6" fill="#e8c020"/>')
b.append(bar(40, 52, 40, 76, 3, '#3a8a3a'))
b.append(bar(41, 64, 54, 56, 3, '#3a8a3a')); b.append(bar(39, 68, 26, 60, 3, '#3a8a3a'))
svg('flower', '\n'.join(b))

# 5. tree: a trunk and branches as strokes of one path
d = 'M40,76 L40,20 M40,60 L58,46 M40,60 L22,46 M40,46 L54,34 M40,46 L26,34 M40,32 L50,22 M40,32 L30,22'
svg('tree', stroke(d, 3.2, '#5a3a1a'))

# 6. chevrons: five separate V shapes, strokes of one path
d = ' '.join(f'M14,{14+13*i} L40,{26+13*i} L66,{14+13*i}' for i in range(5))
svg('chevrons', stroke(d, 3, '#6a3ab0'))

# 7. web: eight spokes and three rings, strokes
d = ' '.join(f'M40,40 L{P(40+34*math.cos(math.radians(45*k)), 40+34*math.sin(math.radians(45*k)))}' for k in range(8))
rings = ' '.join('M' + ' L'.join(P(40 + r * math.cos(math.radians(45 * k)), 40 + r * math.sin(math.radians(45 * k))) for k in range(8)) + ' Z' for r in (12, 22, 32))
svg('web', stroke(d, 2.4, '#404040') + '\n' + stroke(rings, 2, '#404040'))

# 8. anchor: a ring, a shaft, a crossbar and two curved arms
b = ['<circle cx="40" cy="14" r="5" fill="none" stroke="#1a3a6a" stroke-width="2.6"/>',
     bar(40, 19, 40, 70, 3.4, '#1a3a6a'), bar(26, 28, 54, 28, 3, '#1a3a6a'),
     stroke('M14,50 C16,66 28,72 40,70', 3.2, '#1a3a6a'), stroke('M66,50 C64,66 52,72 40,70', 3.2, '#1a3a6a')]
svg('anchor', '\n'.join(b))

# 9. letters drawn as shapes, not from a font: a block E, H and N of bars
b = [bar(10, 20, 10, 60, 4, '#202020'), bar(10, 22, 26, 22, 4, '#202020'), bar(10, 40, 23, 40, 4, '#202020'), bar(10, 58, 26, 58, 4, '#202020'),
     bar(34, 20, 34, 60, 4, '#202020'), bar(50, 20, 50, 60, 4, '#202020'), bar(34, 40, 50, 40, 4, '#202020'),
     bar(58, 20, 58, 60, 4, '#202020'), bar(74, 20, 74, 60, 4, '#202020'), bar(58, 21, 74, 59, 4, '#202020')]
svg('block-letters', '\n'.join(b))

# 10. scattered dashes: twelve short bars at mixed angles (rain or confetti)
import random
r = random.Random(7); b = []
for i in range(12):
    x, y = 14 + (i % 4) * 17 + r.uniform(-3, 3), 16 + (i // 4) * 22 + r.uniform(-3, 3); a = r.uniform(0, math.pi)
    b.append(bar(x - 6 * math.cos(a), y - 6 * math.sin(a), x + 6 * math.cos(a), y + 6 * math.sin(a), 3, '#208a8a'))
svg('dashes', '\n'.join(b))
