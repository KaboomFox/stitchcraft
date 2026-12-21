"""The simple drawings of this experiment (invented). python3 -I drawings.py -> svg/*.svg, drawings.json
rh:    rhombi, whose 4 corners turn by T and 180 - T degrees, 5 T x 5 widths x 2 joins
xp:    the shapes of the earlier experiment (heart, drop, diamond, star, crescent, vee, square, triangle), 3 widths
patch: patch outlines with a ground under them, sides straight or curved into the corner, corners in and out"""
import json, math, sys
sys.path.insert(0, '/home/claude/work/notes/x-point-work')
import point as P
W='/home/claude/work/notes/border-corners-work'; out=[]
def write(name, group, d, w, join, size, ground=None, limit=None):
    a=f'<path d="{d}" fill="{ground or "none"}" stroke="#1e3a8a" stroke-width="{w}" stroke-linejoin="{join}"'+(f' stroke-miterlimit="{limit}"' if limit else '')+'/>'
    open(f'{W}/svg/{name}.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}mm" height="{size}mm" viewBox="0 0 {size} {size}">{a}</svg>\n')
    out.append(dict(name=name,group=group,width=w,join=join,size=size,ground=bool(ground)))
def poly(p,c): return 'M'+' L'.join(f'{x+c:.4f},{y+c:.4f}' for x,y in p)+' Z'
for T in (30,45,60,75,90):
    for w in (1.2,1.6,2.4,3.5,5.0):
        L=max(16,5*w); a=math.radians(180-T)/2      # the sharp corners' half angle is (T)/2 at left/right ...
        x,y=L*math.sin(a),L*math.cos(a)
        for j in ('miter','round'): write(f'rh-t{T}-w{w}-{j}','rh',poly([(0,-y),(x,0),(0,y),(-x,0)],36),w,j,72)
for k in ('heart','drop','diamond','star','crescent','vee','square','triangle'):
    for w in (1.5,2.4,4): write(f'xp-{k}-w{w}','xp',P.d_of(k),w,'miter',P.SIZE)
def arc(cx,cy,r,a0,a1,n=24): return [(cx+r*math.cos(math.radians(a0+(a1-a0)*i/n)),cy+r*math.sin(math.radians(a0+(a1-a0)*i/n))) for i in range(n+1)]
shield=[(-20,-22),(20,-22),(20,2)]+arc(-6,2,26,0,62)[1:]+[(0,27)]+[(-x,y) for x,y in arc(-6,2,26,62,0)[:-1]]+[(-20,2)]
S={'shield':shield,
 'house':[(0,-24),(20,-6),(20,20),(-20,20),(-20,-6)],
 'arrow':[(-24,-9),(4,-9),(4,-22),(26,0),(4,22),(4,9),(-24,9)],
 'cross':[(-8,-24),(8,-24),(8,-8),(24,-8),(24,8),(8,8),(8,24),(-8,24),(-8,8),(-24,8),(-24,-8),(-8,-8)],
 'pennant':[(-26,-14),(26,-14),(16,0),(26,14),(-26,14)],
 'leaf':arc(0,18,30,-150,-30)+arc(0,-12,30,30,150)[1:-1],
 'fan':[(0,20)]+arc(0,20,40,-140,-40),
 'sawtooth':[(-24,14),(-24,-8),(-16,-18),(-8,-8),(0,-18),(8,-8),(16,-18),(24,-8),(24,14)]}
for n,p in S.items():
    for w,j in ((2.4,'miter'),(3.0,'round'),(4.0,'miter')): write(f'patch-{n}-w{w}-{j}','patch',poly(p,36),w,j,72,'#fde68a')
json.dump(out,open(f'{W}/drawings.json','w'),indent=0); print(len(out))
