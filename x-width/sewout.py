"""sewout.py: the sew-out of 4 margins -> sewout/margins.svg .pes .png"""
"""dst(FILE) reads a machine file's needle points; see HANDOFF.md"""
from lib import *
from shapely.geometry import box,Polygon
from shapely.affinity import translate,scale
from shapely.ops import unary_union
from fontTools.ttLib import TTFont
from fontTools.pens.recordingPen import DecomposingRecordingPen
F=TTFont('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf'); GS=F.getGlyphSet(); CM=F.getBestCmap(); EM=F['head'].unitsPerEm; CAP=1493/2048
def glyph(ch):
    p=DecomposingRecordingPen(GS); GS[CM[ord(ch)]].draw(p); rings=[];cur=[]
    for op,a in p.value:
        if op=='moveTo': cur=[a[0]]
        elif op=='lineTo': cur.append(a[0])
        elif op=='qCurveTo':
            pts=[cur[-1],*a]; ctrl=pts[1:-1]; p0=pts[0]
            for i,c in enumerate(ctrl):
                e=pts[-1] if i==len(ctrl)-1 else ((c[0]+ctrl[i+1][0])/2,(c[1]+ctrl[i+1][1])/2)
                for t in np.linspace(0,1,9)[1:]: cur.append(((1-t)**2*p0[0]+2*t*(1-t)*c[0]+t*t*e[0],(1-t)**2*p0[1]+2*t*(1-t)*c[1]+t*t*e[1]))
                p0=e
        elif op in('closePath','endPath'): rings.append(Polygon(cur).buffer(0))
    g=rings[0]
    for r in rings[1:]: g=g.symmetric_difference(r)
    return g,GS[CM[ord(ch)]].width/EM
def word(t,h,x,y):  # y = the line the letters stand on
    out=[]
    for ch in t:
        g,w=glyph(ch); s=h/CAP/EM; out.append(translate(scale(g,s,-s,origin=(0,0)),x,y)); x+=w*h/CAP
    return out,x
def d(g):
    gs=g.geoms if hasattr(g,'geoms') else [g]
    return ' '.join('M'+' L'.join(f'{x:.3f},{y:.3f}' for x,y in r.coords[:-1])+'Z' for p in gs for r in [p.exterior,*p.interiors])
FILL=dict(clear_row_ends='true',expand_mm='0',fill_method='tatami_fill',fill_underlay='false',pull_compensation_mm='0',rows_order='onward',turn_stitches='true',lock_start='back_forth',lock_end='back_forth',lock_start_scale_mm='0.3',lock_end_scale_mm='0.3')
RUN=dict(stroke_method='running_stitch',running_stitch_length_mm='2',bean_stitch_repeats='1')
at=lambda A:' '.join(f'inkstitch:{k}="{v}"' for k,v in A.items())
C='#101060'; el=[]; drawn=[]
def put(g,m): drawn.append(g); e=g.buffer(m,join_style=2); el.append(f'<path fill="{C}" stroke="none" {at(FILL)} d="{d(e)}"/>')
def line(pts,rep=1):
    el.append(f'<path fill="none" stroke="{C}" stroke-width="0.4" {at({**RUN,"bean_stitch_repeats":str(rep)})} d="M'+' L'.join(f'{x:.2f},{y:.2f}' for x,y in pts)+'"/>')
L=dict(A=[(0,8),(1.5,4),(3,0),(4.5,4),(6,8),None,(1.5,5),(4.5,5)],B=[(0,8),(0,4),(0,0),(4,0),(5,1),(5,3),(4,4),(0,4),(4.5,4),(5.5,5),(5.5,7),(4.5,8),(0,8)],C=[(5.5,1.5),(4,0),(1.5,0),(0,1.5),(0,6.5),(1.5,8),(4,8),(5.5,6.5)],D=[(0,8),(0,0),(3.5,0),(5.5,2),(5.5,6),(3.5,8),(0,8)])
def quad(n,m,X,Y):
    part=[];parts=[part]
    for p in L[n]:
        if p is None: part=[];parts.append(part)
        else: part.append((X+p[0],Y+p[1]))
    for p in parts: line(p,3)
    x=X+11
    for w in(1,2,4): put(box(x,Y,x+w,Y+12),m); x+=w+4       # upright bars
    x=X+33
    for g in(.5,.8,1.2,0): put(box(x,Y,x+3,Y+12),m); x+=3+g  # upright gaps, 14.5 wide
    y=Y+17
    for w in(1,2,4): put(box(X+11,y,X+23,y+w),m); y+=w+3.5   # level bars, 14 high
    y=Y+16.5
    for g in(.5,.8,1.2,0): put(box(X+33,y,X+45,y+3),m); y+=3+g
    for h,yy in((9,Y+43),(6,Y+55)):
        for g in word('Camp',h,X+9,yy)[0]: put(g,m)
M_=dict(A=.2,B=0,C=-.1,D=-.2)
if __name__=='__main__':
    # down the left side, the square, up the right side: no thread between parts crosses another part
    quad('A',M_['A'],1,1); quad('C',M_['C'],1,64); line([(43,126),(43,146),(63,146),(63,126),(43,126)],1)
    for n,X,Y in(('D',56,64),('B',56,1)):
        k=len(el); quad(n,M_[n],X,Y); lab=2 if n in 'A' else 1; bars=el[k+lab:-8]; big=el[-8:-4]; small=el[-4:]; el[k:]=small+big+bars[::-1]+el[k:k+lab]
    open('sewout/margins.svg','w').write('<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkstitch="http://inkstitch.org/namespace" width="108mm" height="148mm" viewBox="0 0 108 148"><metadata><inkstitch:inkstitch_svg_version>4</inkstitch:inkstitch_svg_version></metadata>'+'\n'.join(el)+'</svg>')
    r=subprocess.run(['./W0','plan','sewout/margins.svg','-o','sewout/margins.pes','--preview','sewout/margins.png','--report','sewout/margins.json'],capture_output=True,text=True); print((r.stdout+r.stderr)[-1500:])
    a=dst('sewout/margins.pes'); n=a[a[:,2]==0]; print('stitches',len(n),'size',np.ptp(n[:,0]),np.ptp(n[:,1]))
