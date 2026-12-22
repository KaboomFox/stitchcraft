"""Corners of satin borders: sew, lay on the drawing, measure. Used by run.py and pics.py.
Thickness is the engine's measure replayed on the machine file's own stitches (0.5 mm cells, 2 lanes, 2x2 windows, the
most of 4 grids), the same for ours and C; the median of 4 placements of the drawing."""
import json, math, os, re, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage, signal
import shapely
from shapely.geometry import Polygon, LineString, Point as SP
W='/home/claude/work/notes/border-corners-work'; Q='/home/claude/work/notes/quality-loop-work/sets'
sys.path.insert(0,'/home/claude/work/notes/jump-threads-work'); sys.path.insert(0,'/home/claude/work/notes/gallery-work'); sys.path.insert(0,W)
import jumps, census
from score_fixed import with_origin
MAINB='/home/claude/work/notes/best-way-work/bin/stitch-main'; READER='/home/claude/work/targets/x-fixes-rel/release/stitch'
C_BIN=open(f'{W}/c_bin.txt').read().strip()
OFFSETS=[(0,0),(0.03,0.05),(0.05,0.08),(0.08,0.03)]; PX=20; TH=0.4
DESIGN=[('logos','dl3-arc-seal'),('logos','dl7-hex-leaf'),('logos','ql12-seal'),('logos','ql13-badge-outline'),('patches','dp1-round-stroke'),('patches','dp3-rect-bigword'),
        ('patches','dp4-banner-smile'),('patches','qp08-pill-two-lines'),('patches','qp10-chamferedrectangle-motif-word'),('patches','qp13-arcbanner-arcs'),('patches','qp15-oval-motif-word')]
def svg_of(name):
    for k,n in DESIGN:
        if n==name: return f'{Q}/{k}/design/svg/{n}.svg'
    return f'{W}/svg/{name}.svg'
def run(a,env=None):
    r=subprocess.run(a,capture_output=True,text=True,env=dict(os.environ,**(env or {})),timeout=600); return r.returncode,r.stdout+r.stderr
def moved(src,out,dx,dy):
    t=open(src).read(); h=re.search(r'<svg[^>]*>',t); w=float(re.search(r'width="([\d.]+)mm"',t).group(1)); vb=[float(v) for v in re.search(r'viewBox="([^"]+)"',t).group(1).split()]; u=vb[2]/w
    open(out,'w').write(t[:h.end()]+f'<g transform="translate({dx*u:.4f} {dy*u:.4f})">'+t[h.end():].replace('</svg>','</g></svg>')); return out
def builds(): return json.load(open(f'{W}/builds.json'))
def sew(name,who,k,force=False):
    """The path of the PES of drawing `name` at placement k by build `who` ('C' or a key of builds.json), with a DST beside it."""
    d=f'{W}/sewn/{who}'; os.makedirs(d,exist_ok=True); o=f'{d}/{name}-{k}'
    if os.path.exists(o+'.dst') and not force: return o
    src=svg_of(name); tmp=f'{W}/scratch-{os.getpid()}'
    p=moved(src,tmp+'-m.svg',*OFFSETS[k])
    if who=='C': rc,log=run([C_BIN,'convert',p,'-o',o+'.pes'])
    else:
        b=builds()[who]; with_origin(p,tmp+'-o.svg'); rc,log=run([b['bin'],'plan',tmp+'-o.svg','--auto','-o',o+'.pes'],b.get('env'))
    if rc: raise RuntimeError(f'{name} {who}: {log[-300:]}')
    open(o+'.log','w').write(log); run([READER,'convert',o+'.pes','-o',o+'.dst'])
    for s in ('-m.svg','-o.svg'):
        if os.path.exists(tmp+s): os.remove(tmp+s)
    return o
def strokes(name):
    """The drawing's strokes sewn as satin by width (1 mm and more): polyline in mm, closed, width, join, colour, page size."""
    t=open(svg_of(name)).read(); w,h=[float(v) for v in re.search(r'width="([\d.]+)mm" height="([\d.]+)mm"',t).groups()]; vb=[float(v) for v in re.search(r'viewBox="([^"]+)"',t).group(1).split()]; u=w/vb[2]
    out=[]
    for e,a in re.findall(r'<(path|circle)\b([^>]*)>',t):
        g=lambda k: (re.search(rf'\b{k}="([^"]+)"',a) or [None,None])[1]
        s=g('stroke')
        if not s or s=='none': continue
        sw=float(g('stroke-width') or 1)*u
        if sw<=1.0001: continue
        if e=='circle': cx,cy,r=float(g('cx')),float(g('cy')),float(g('r')); sp=[dict(pts=[(cx+r*math.cos(i*math.pi/90),cy+r*math.sin(i*math.pi/90)) for i in range(180)],closed=True)]
        else: sp=paths(re.search(r'\bd="([^"]+)"',a)[1])
        for q in sp: out.append(dict(line=census.clean([((x-vb[0])*u,(y-vb[1])*u) for x,y in q['pts']],q['closed']),closed=q['closed'],width=sw,join=g('stroke-linejoin') or 'miter',colour=s.lower()))
    return out,(w,h)
def paths(d):
    """M L H V A Z absolute only: what the drawings use."""
    out=[]; toks=re.findall(r'[A-Za-z]|-?[\d.]+(?:e-?\d+)?',d); i=0; cmd=None; cur=None
    while i<len(toks):
        if toks[i].isalpha(): cmd=toks[i]; i+=1
        if cmd=='Z': cur['closed']=True; cmd=None; continue
        n=dict(M=2,L=2,H=1,V=1,A=7,C=6)[cmd]; v=[float(x) for x in toks[i:i+n]]; i+=n
        if cmd=='M': cur=dict(pts=[tuple(v)],closed=False); out.append(cur); cmd='L'; continue
        x0,y0=cur['pts'][-1]
        if cmd=='L': cur['pts'].append(tuple(v))
        elif cmd=='H': cur['pts'].append((v[0],y0))
        elif cmd=='V': cur['pts'].append((x0,v[0]))
        elif cmd=='C':
            for s in range(1,17):
                q=[(x0,y0)]+[(v[k],v[k+1]) for k in (0,2,4)]; t=s/16
                while len(q)>1: q=[(a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t) for a,b in zip(q,q[1:])]
                cur['pts'].append(q[0])
        else:   # circular arc
            r,_,_,big,sweep,x,y=v; dx,dy=(x-x0)/2,(y-y0)/2; d2=dx*dx+dy*dy; r=max(r,math.sqrt(d2)); c=math.sqrt(max(0,r*r/d2-1))*(1 if big!=sweep else -1)
            cx,cy=(x0+x)/2-c*dy,(y0+y)/2+c*dx; a0=math.atan2(y0-cy,x0-cx); a1=math.atan2(y-cy,x-cx); da=a1-a0
            if sweep and da<0: da+=2*math.pi
            if not sweep and da>0: da-=2*math.pi
            for s in range(1,25): cur['pts'].append((cx+r*math.cos(a0+da*s/24),cy+r*math.sin(a0+da*s/24)))
    return out
def painted(s,limit=4.0):
    p=[q for q in s['line']]; h=s['width']/2; n=len(p)
    base=(Polygon(p).exterior if s['closed'] else LineString(p)).buffer(h,join_style=1 if s['join']=='round' else 3,cap_style=2,quad_segs=16)
    if s['join']!='miter': return base
    add=[base]
    for k in (range(n) if s['closed'] else range(1,n-1)):
        a,b,c=np.array(p[k-1]),np.array(p[k]),np.array(p[(k+1)%n]); u=(b-a)/np.linalg.norm(b-a); v=(c-b)/np.linalg.norm(c-b); o=u-v
        if np.linalg.norm(o)<1e-6: continue
        nr=lambda t:(lambda q:q if q@o>0 else -q)(np.array([-t[1],t[0]])); n1,n2=nr(u),nr(v); sh=np.linalg.norm(u+v)/2
        if sh<=0 or 1/sh>limit: continue
        add.append(Polygon([tuple(b),tuple(b+h*n1),tuple(b+h*(n1+n2)/(1+n1@n2)),tuple(b+h*n2)]))
    return shapely.unary_union(add)
def mask(area,size):
    im=Image.new('1',(int(size[0]*PX)+1,int(size[1]*PX)+1),0); d=ImageDraw.Draw(im)
    for g in getattr(area,'geoms',[area]):
        d.polygon([(x*PX,y*PX) for x,y in g.exterior.coords],fill=1)
        for r in g.interiors: d.polygon([(x*PX,y*PX) for x,y in r.coords],fill=0)
    return np.array(im,bool)
def threads(log,who):
    pat=r'color \d+: #([0-9a-fA-F]{6})' if who=='C' else r'\d+\. [^\n]*?\(#([0-9a-fA-F]{6})\), shown as'
    return ['#'+h.lower() for h in re.findall(pat,log)]
def near_colour(cs,c):
    f=lambda h:np.array([int(h[i:i+2],16) for i in (1,3,5)]); return [int(np.abs(f(x)-f(c)).sum()) for x in cs]
def lay(a,shift,size,blocks=None):
    """Which record's stitch lies on top at each pixel, -1 none."""
    im=Image.new('I',(int(size[0]*PX)+1,int(size[1]*PX)+1),-1); d=ImageDraw.Draw(im); w=round(TH*PX); r=w/2
    for i in range(1,len(a)):
        if a[i,2]: continue
        p,q=[((v[0]+shift[0])*PX,(v[1]+shift[1])*PX) for v in (a[i-1],a[i])]; d.line([p,q],fill=i,width=w)
        for e in (p,q): d.ellipse([e[0]-r,e[1]-r,e[0]+r,e[1]+r],fill=i)
    return np.array(im)
_shift={}
def laid(name,who,k):
    """The needle path in the drawing's frame (mm), the border's thread block."""
    o=sew(name,who,k); a=jumps.decode(o+'.dst'); st,size=strokes(name); main=max(st,key=lambda s:s['width'])
    cs=threads(open(o+'.log').read(),who); nb=int(a[:,3].max())+1
    if len(cs)!=nb: raise RuntimeError(f'{name} {who}: {len(cs)} threads named, {nb} blocks')
    d=near_colour(cs,main['colour']); blk=[i for i,x in enumerate(d) if x==min(d)]
    if who!='C': b=np.array(size)/2-np.array(OFFSETS[k])
    else:
        f=f'{W}/sewn/C/{name}.shift.json'
        if (name,) not in _shift and os.path.exists(f): _shift[(name,)]=json.load(open(f))
        if (name,) not in _shift:
            a0=jumps.decode(sew(name,'C',0)+'.dst'); m=mask(shapely.unary_union([painted(s) for s in st]),size); s0=a0[a0[:,2]==0]
            c0=np.array(size)/2-(s0[:,:2].max(0)+s0[:,:2].min(0))/2; keep=a0.copy(); keep[~np.isin(keep[:,3],blk),2]=1
            t=lay(keep,c0,size)>=0; R=int(2.5*PX); M=np.pad(m.astype(float),R); c=signal.fftconvolve(M,t[::-1,::-1].astype(float),mode='valid')
            ys,xs=np.nonzero(c>=0.9985*c.max()); _shift[(name,)]=[float(c0[0]+(xs.mean()-R)/PX),float(c0[1]+(ys.mean()-R)/PX)]; json.dump(_shift[(name,)],open(f,'w'))
        b0=np.array(_shift[(name,)]); s0=jumps.decode(sew(name,'C',0)+'.dst'); f=lambda z:(lambda q:(q[:,:2].max(0)+q[:,:2].min(0))/2)(z[z[:,2]==0]); b=b0+f(s0)-f(a)
    a=a.copy(); a[:,:2]+=b; return a,blk,st,size
def windows(a):
    """[(spots' centres, fills)] over 4 grids."""
    s=a[1:][a[1:,2]==0]; p=a[:-1][a[1:,2]==0]; d=s[:,:2]-p[:,:2]; L=np.hypot(*d.T); ok=L>0; p,d,L=p[ok,:2],d[ok],L[ok]
    n=np.maximum(1,np.ceil(L/0.05).astype(int)); idx=np.repeat(np.arange(len(L)),n); t=np.concatenate([(np.arange(m)+.5)/m for m in n]); q=p[idx]+d[idx]*t[:,None]; nr=np.c_[-d[:,1],d[:,0]]/L[:,None]; w=(L/n)[idx]/2
    q=np.r_[q+nr[idx]*0.1,q-nr[idx]*0.1]; w=np.r_[w,w]; first=a[a[:,2]==0][0,:2]; out=[]
    for sx,sy in ((0,0),(.25,0),(0,.25),(.25,.25)):
        o=np.floor((q.min(0)-first-[sx,sy])/0.5)-2; c=(np.floor((q-first-[sx,sy])/0.5)-o).astype(int); g=np.zeros(c.max(0)+3); np.add.at(g,(c[:,0],c[:,1]),w)
        f=(g[:-1,:-1]+g[1:,:-1]+g[:-1,1:]+g[1:,1:])*0.25; I,J=np.nonzero(f>0); out.append((np.c_[(I+1+o[0])*0.5+first[0]+sx,(J+1+o[1])*0.5+first[1]+sy],f[I,J]))
    return np.vstack([x for x,_ in out]),np.concatenate([f for _,f in out])
def corner_list(s,least=28):
    """The stroke's corners with their arms' turn, over half a width (and 0.6 mm at least) each way."""
    return census.corners(s['line'],s['closed'],s['width'],least)
def holes(a,at,R):
    n=a[a[:,2]==0][:,:2]; n=n[np.hypot(*(n-at).T)<=R+1]; best=0
    for ox in range(5):
        for oy in range(5):
            c=np.floor(n+[ox/5,oy/5]); 
            if len(c): 
                u,m=np.unique(c,axis=0,return_counts=True); mid=u+.5-[ox/5,oy/5]; v=m[np.hypot(*(mid-at).T)<=R]
                if len(v): best=max(best,int(v.max()))
    return best
def finish(a,blk,s):
    """Where the border's column starts and ends: the last border stitch in the stroke's band before a move, a cut or the end, longest run."""
    band=painted(s).buffer(0.4); idx=[i for i in range(1,len(a)) if a[i,2]==0 and a[i,3] in blk]; 
    if not idx: return None
    inb=shapely.contains_xy(band,a[idx,0],a[idx,1]); runs=[]; cur=[]
    for i,b in zip(idx,inb):
        if b and (not cur or i-cur[-1]<=1): cur.append(i)
        else:
            if cur: runs.append(cur)
            cur=[i] if b else []
    if cur: runs.append(cur)
    r=max(runs,key=len); return a[r[-1],:2],a[r[0],:2],len(r)
def pulled(a,blk,by):
    """The path with each border stitch shortened by `by` at an end where the thread turns 10 degrees or more: the fabric's pull."""
    out=[]; n=len(a); u=np.zeros((n,2)); u[1:]=a[1:,:2]-a[:-1,:2]; L=np.hypot(*u.T); ok=(a[:,2]==0)&(L>0)&np.isin(a[:,3],blk); ok[0]=False
    for i in np.nonzero(ok)[0]:
        d=u[i]/L[i]; st=lambda j: 0<j<n and ok[j] and (u[j]/L[j])@d>=math.cos(math.radians(10)); f=0 if st(i-1) else by; g=0 if st(i+1) else by
        if L[i]>f+g: p=a[i-1,:2]+d*f; q=a[i,:2]-d*g; out+= [[*p,1,0],[*q,0,0]]
    return np.array(out)
def measure(name,who):
    """Per corner of the widest stroke, and the place the border starts and ends."""
    reads=[]; 
    for k in range(4):
        a,blk,st,size=laid(name,who,k); s=max(st,key=lambda s:s['width']); cs=corner_list(s); C,f=windows(a); w=s['width']
        off=np.array(OFFSETS[k])*0   # laid() already takes the placement off
        reads.append(dict(c=[float(f[np.hypot(*(C-c['at']).T)<=max(w,0.8)].max(initial=0)) for c in cs],fin=None))
        fin=finish(a,blk,s); band=painted(s); inb=shapely.contains_xy(band,C[:,0],C[:,1])
        far=inb.copy()
        for c in cs: far&=np.hypot(*(C-c['at']).T)>1.5*w+1
        if fin is not None:
            nearf=np.minimum(np.hypot(*(C-fin[0]).T),np.hypot(*(C-fin[1]).T))<=max(w,1.5); reads[-1]['fin']=float(f[nearf&inb].max(initial=0)); rest=f[far&~nearf]; reads[-1]['plain']=float(np.percentile(rest,95)) if len(rest) else None
        if k==0: a0,blk0,fin0=a,blk,fin
    a=a0; blk=blk0; P=painted(s); m=mask(P,size); top=lay(a,(0,0),size); any_=top>=0; border=any_&np.isin(a[np.maximum(top,0),3],blk)
    held=lay(pulled(a,blk,0.3),(0,0),size)>=0; dist=ndimage.distance_transform_edt(~m)/PX; yy,xx=np.mgrid[:m.shape[0],:m.shape[1]]; rows=[]; seg=np.c_[a[:-1,:2],a[1:,:2]]; ok=(a[1:,2]==0)&np.isin(a[1:,3],blk); L=np.hypot(seg[:,2]-seg[:,0],seg[:,3]-seg[:,1])
    for i,c in enumerate(cs):
        at=np.array(c['at']); R=max(w,0.8); reg=np.hypot(xx/PX-at[0],yy/PX-at[1])<=1.5*R; on=reg&m
        mid=(seg[:,:2]+seg[:,2:])/2; nearby=ok&(np.hypot(*(mid-at).T)<=R); out=reg&border&~m
        rows.append(dict(name=name,who=who,at=[round(float(v),2) for v in at],width=round(w,2),join=s['join'],turn=c['turn'],vertex=c['vertex'],closed=s['closed'],
            thick=round(float(np.median([r['c'][i] for r in reads])),2),thick_all=[round(r['c'][i],2) for r in reads],holes=holes(a,at,R),longest=round(float(L[nearby].max(initial=0)),2),
            bare=round(100*float((on&~any_).sum()/on.sum()),1),notborder=round(100*float((on&~border).sum()/on.sum()),1),pbare=round(100*float((on&~held).sum()/on.sum()),1),out=round(float(out.sum())/PX/PX,2),past=round(float(dist[out].max(initial=0)),2)))
    b=a[np.isin(a[:,3],blk)]
    return dict(name=name,who=who,width=round(w,2),corners=rows,fin=None if fin0 is None else dict(at=[round(float(v),2) for v in fin0[0]],thick=round(float(np.median([r['fin'] for r in reads])),2),plain=None if reads[0].get('plain') is None else round(float(np.median([r['plain'] for r in reads])),2)),
        stitches=int((a[:,2]==0).sum()),border=int((b[:,2]==0).sum()),jumps=len(jumps.jump_runs(a)),jump_sum=round(float(jumps.measure(a)['sum']),1))
